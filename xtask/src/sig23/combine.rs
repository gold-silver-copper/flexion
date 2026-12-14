//! System C for `cargo xtask sig23 <code> --wiktionary --combine`: per
//! bundle, B's answer or W's, chosen on held-out training lemmas.
//!
//! A fifth of the training lemmas is held out: those whose W key (see
//! [`wiktionary::key_of`]) has a 64-bit FNV-1a hash divisible by 5. B' learns
//! on the other rows; W' learns without the scored and held-out lemmas, its
//! bundles mapped from the other rows. A bundle takes W where W maps it and W'
//! got strictly more held-out rows right than B'; a bundle without held-out
//! rows follows its part of speech's held-out total. No gold of the scored
//! file is read.

use super::{
    Query, Row, codec::Codec, codec_script, encode_and_answer_b, learn_all, right, wiktionary,
};
use flexion::Orthography;
use flexion_train::extract::PosData;
use flexion_train::script;
use flexion_train::spec::Language;
use std::collections::{BTreeMap, BTreeSet};

/// Per part of speech, per canonical bundle: held-out rows B', W' got right.
type Counts<'a> = BTreeMap<&'a str, BTreeMap<&'a str, (usize, usize)>>;

/// A part's held-out rows B' and W' got right.
fn part_total(bundles: &BTreeMap<&str, (usize, usize)>) -> (usize, usize) {
    (bundles.values()).fold((0, 0), |(b, w), &(x, y)| (b + x, w + y))
}

/// `train` split into rows kept for B' and W', and held-out rows.
fn split<'r>(o: &Orthography<'_>, train: &'r [Row]) -> (Vec<&'r Row>, Vec<&'r Row>) {
    train.iter().partition(|r| {
        !flexion_learn::eval::hash(&wiktionary::key_of(o, &r.lemma)).is_multiple_of(5)
    })
}

/// Whether a bundle takes W: W maps it, and W' did strictly better on its
/// held-out rows, or, with none, on its part's.
fn takes_w(counts: &Counts<'_>, part: &str, bundle: &str, mapped: bool) -> bool {
    let Some(bundles) = counts.get(part).filter(|_| mapped) else {
        return false;
    };
    let (b, w) = (bundles.get(bundle).copied()).unwrap_or_else(|| part_total(bundles));
    w > b
}

/// Held-out rows, and the answers of B' and W' on them.
type HeldOut<'r> = (Vec<&'r Row>, Vec<Option<String>>, wiktionary::Answers);

/// The held-out rows of `train`, with the answers of B' (learned on the
/// kept rows) and W' (learned without the `scored` and held-out lemmas,
/// mapped from the kept rows).
fn held_out<'r>(
    lang: &Language,
    data: Vec<PosData>,
    train: &'r [Row],
    scored: &[Query<'_>],
    log: &mut Vec<String>,
) -> Result<HeldOut<'r>, String> {
    let script = script::Script::new(&lang.spelling);
    let (kept, held) = split(&script.orthography(), train);
    let (nh, nt) = (held.len(), train.len());
    log.push(format!(
        "  C held out {nh} of {nt} training rows (FNV-1a of the W key, 0 mod 5)"
    ));
    let held_in: Vec<Query> = (held.iter())
        .map(|r| (&*r.lemma, &r.bundle, &*r.raw))
        .collect();
    let mut spelling = lang.spelling.clone();
    spelling.case = None;
    let codec = Codec::detect(&kept);
    let enc_kept = if codec == Codec::Identity {
        Vec::new()
    } else {
        codec.encode_rows(&kept)?
    };
    let b_kept: Vec<&Row> = if codec == Codec::Identity {
        kept.clone()
    } else {
        enc_kept.iter().collect()
    };
    let (kept_script, infer_spelling) = codec_script(&spelling, codec, &b_kept);
    let kept_orth = kept_script.orthography();
    // `split` holds out lemmas whose normalized W key has `hash(key) % 5 == 0`,
    // which leaves inner fold 0 empty when lemmas equal their W key; dividing
    // the inner lemma hash by 5 shifts inner CV to a separate quotient digit.
    let learned = learn_all(kept_orth, infer_spelling, codec, &b_kept, 5, false, log)?;
    let b_held = encode_and_answer_b(codec, &learned, &held_in);
    let drop = (scored.iter().chain(&held_in)).map(|q| q.0);
    let w_held = wiktionary::run(lang, data, &kept, &held_in, drop, log)?;
    Ok((held, b_held, w_held))
}

/// Per bundle of the `held` rows, how many B' (`b`) and W' (`w`) got right.
fn tally<'r>(held: &[&'r Row], b: &[Option<String>], w: &[Option<Option<String>>]) -> Counts<'r> {
    let mut counts = Counts::new();
    for ((r, bh), wh) in held.iter().zip(b).zip(w) {
        let n = (counts.entry(&*r.bundle.part).or_default())
            .entry(&*r.bundle.canonical)
            .or_default();
        n.0 += usize::from(right(bh.as_deref(), &r.form));
        n.1 += usize::from(right(wh.as_ref().and_then(Option::as_deref), &r.form));
    }
    counts
}

/// C's answer per row of `inputs`, from B's `b` and W's `w` (`None` where
/// W can't map the bundle).
#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    lang: &Language,
    data: Vec<PosData>,
    train: &[Row],
    inputs: &[Query<'_>],
    b: &[Option<String>],
    w: &[Option<Option<String>>],
    log: &mut Vec<String>,
) -> Result<Vec<Option<String>>, String> {
    let (held, b_held, (w_held, _)) = held_out(lang, data, train, inputs, log)?;
    let counts = tally(&held, &b_held, &w_held);
    // The choice per row, and per part the bundles to W and to B.
    let mut chosen: BTreeMap<&str, (BTreeSet<&str>, BTreeSet<&str>)> = BTreeMap::new();
    let c = (inputs.iter().zip(b).zip(w))
        .map(|((&(_, bd, _), b), w)| {
            let to_w = takes_w(&counts, &bd.part, &bd.canonical, w.is_some());
            let (tw, tb) = chosen.entry(&bd.part).or_default();
            if to_w { tw } else { tb }.insert(&bd.canonical);
            if to_w { w.clone().flatten() } else { b.clone() }
        })
        .collect();
    for (part, (tw, tb)) in &chosen {
        let (hb, hw) = counts.get(part).map_or((0, 0), part_total);
        let rows = held.iter().filter(|r| r.bundle.part == *part).count();
        let (nw, nb) = (tw.len(), tb.len());
        log.push(format!(
            "  C {part}: bundles W {nw} / B {nb} | held out {rows}: B' {hb}, W' {hw}"
        ));
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bundle_takes_w_only_where_w_maps_it_and_did_strictly_better() -> Result<(), String> {
        let table = |rows: &[(&'static str, &'static str, (usize, usize))]| {
            let mut c = Counts::new();
            for &(p, b, n) in rows {
                c.entry(p).or_default().insert(b, n);
            }
            c
        };
        let counts = table(&[
            ("V", "better", (3, 4)),
            ("V", "tie", (4, 4)),
            ("V", "worse", (5, 1)),
            ("N", "a", (1, 3)),
            ("N", "b", (3, 2)),
            ("N", "none", (0, 0)),
            ("ADJ", "a", (2, 1)),
            ("ADJ", "b", (1, 2)),
        ]);
        let at = |p, b, mapped| takes_w(&counts, p, b, mapped);
        assert!(at("V", "better", true));
        assert!(!at("V", "better", false), "unmapped takes B");
        assert!(!at("V", "tie", true) && !at("V", "worse", true));
        assert!(!at("N", "none", true), "both missed: B, though N favours W");
        // No held-out rows: the part's total, B on a tie or no part.
        assert!(!at("V", "unseen", true), "V totals 12 to 9");
        assert!(at("N", "unseen", true), "N totals 4 to 5; maxima would tie");
        assert!(!at("N", "unseen", false));
        assert!(!at("ADJ", "unseen", true), "ADJ ties 3 to 3");
        assert!(!at("ADV", "unseen", true));
        // A row only W' got right counts for W'.
        let r = Row {
            lemma: "l".into(),
            bundle: super::super::bundle("N;SG").map_err(|e| e.to_string())?,
            raw: "N;SG".into(),
            form: "f".into(),
            unencodable: false,
        };
        let n = tally(&[&r], &[Some("g".into())], &[Some(Some("f".into()))]);
        assert_eq!(n.get("N").and_then(|n| n.get("N;SG")), Some(&(0, 1)));
        Ok(())
    }

    #[test]
    fn the_split_is_by_key_deterministic_and_disjoint_and_b_w_prime_see_only_kept()
    -> Result<(), String> {
        let latin = flexion_configs::by_name("latin").ok_or("no latin")?;
        let s = script::Script::new(&latin.spelling);
        let o = s.orthography();
        let row = |lemma: String, raw: &str| -> Result<Row, String> {
            Ok(Row {
                form: "zzz".into(),
                lemma,
                bundle: super::super::bundle(raw).map_err(|e| e.to_string())?,
                raw: raw.into(),
                unencodable: false,
            })
        };
        let names = (0..400).flat_map(|i| [format!("lemma{i}x"), format!("Lemma{i}x")]);
        let mut train = names
            .map(|l| row(l, "N;SG"))
            .collect::<Result<Vec<_>, _>>()?;
        let (kept, held) = split(&o, &train);
        let lemmas = |rs: &[&Row]| -> Vec<String> { rs.iter().map(|r| r.lemma.clone()).collect() };
        let (k2, h2) = split(&o, &train);
        assert_eq!((lemmas(&kept), lemmas(&held)), (lemmas(&k2), lemmas(&h2)));
        assert_eq!(kept.len() + held.len(), train.len());
        assert!(
            (120..200).contains(&held.len()),
            "{} held of 800",
            held.len()
        );
        // A lemma and its capitalised spelling share a key, so a side: what
        // B' and W' train on shares no key with what is held out.
        let keys = |rs: &[&Row]| -> BTreeSet<String> {
            rs.iter().map(|r| r.lemma.to_lowercase()).collect()
        };
        assert!(keys(&kept).is_disjoint(&keys(&held)));
        assert_eq!(keys(&held).len() * 2, held.len());
        // B' and W' learn from kept rows only, W' from neither scored nor
        // held-out lexemes: a held-out verb row is unknown to both, and N
        // maps from the kept rows.
        let key = |l: &str| wiktionary::key_of(&o, l);
        let kept_keys: BTreeSet<_> = kept.iter().map(|r| key(&r.lemma)).collect();
        let verb = row(held[0].lemma.clone(), "V;PRS")?;
        let nh = held.len();
        train.push(verb);
        let scored: [Query; 1] = [("scoredx", &train[0].bundle, "N;SG")];
        let all: BTreeSet<_> = (train.iter().map(|r| &*r.lemma))
            .chain(["scoredx"])
            .map(key)
            .collect();
        let mut data = vec![PosData::default(); latin.parts.len()];
        let noun = latin
            .parts
            .iter()
            .position(|p| p.name == "noun")
            .ok_or("no noun")?;
        data[noun].lexemes = (all.iter())
            .map(|k| wiktionary::tests::lex(k, &["zzz"], flexion_train::extract::Of::Own))
            .collect();
        let (held, b, (w, data)) = held_out(&latin, data, &train, &scored, &mut Vec::new())?;
        let left: BTreeSet<_> = (data.iter().flat_map(|p| &p.lexemes))
            .map(|l| l.key.clone())
            .collect();
        assert_eq!(left, kept_keys);
        assert_eq!((held.len(), b.len()), (nh + 1, nh + 1));
        assert_eq!(b.last(), Some(&None), "B' learned no verb");
        let mapped: Vec<bool> = w.iter().map(Option::is_some).collect();
        assert_eq!(mapped, [vec![true; nh], vec![false]].concat());
        Ok(())
    }

    #[test]
    fn nested_split_populates_all_five_inner_folds_for_w_key_lemmas() -> Result<(), String> {
        let latin = flexion_configs::by_name("latin").ok_or("no latin")?;
        let s = script::Script::new(&latin.spelling);
        let o = s.orthography();
        let mut train = Vec::new();
        let alphabet: [char; 8] = ['b', 'c', 'd', 'f', 'g', 'h', 'k', 'l'];
        let rules = [('p', "pka"), ('m', "mto"), ('r', "rsu"), ('n', "nfe")];
        for i in 0..240usize {
            // Lowercase ASCII lemmas without Latin i/j or u/v folding equal
            // their normalized W keys. An infix inserted after the initial
            // consonant (conditioned on it) cannot be expressed as an outer
            // prefix/suffix by flat induction, while `Edge::Prefix` aligns and
            // learns it directly from the word start.
            let a = alphabet[i % 8];
            let b = alphabet[(i / 8) % 8];
            let c = alphabet[(i / 64) % 8];
            let (init, rep) = rules[i % rules.len()];
            let rest = format!("a{a}e{b}o{c}");
            let lemma = format!("{init}{rest}");
            assert_eq!(wiktionary::key_of(&o, &lemma), lemma);
            let pst = format!("{rep}{rest}");
            for (raw, f) in [("V;PRS", lemma.clone()), ("V;PST", pst)] {
                train.push(Row {
                    lemma: lemma.clone(),
                    raw: raw.into(),
                    bundle: super::super::bundle(raw).map_err(|e| e.to_string())?,
                    form: f,
                    unencodable: false,
                });
            }
        }
        let (kept, _held) = split(&o, &train);
        let count_folds = |div: u64| {
            let mut counts = [0usize; 5];
            for r in &kept {
                let f = usize::try_from((flexion_learn::eval::hash(&r.lemma) / div) % 5)
                    .unwrap_or_default();
                counts[f] += 1;
            }
            counts
        };
        let unshifted = count_folds(1);
        assert_eq!(
            unshifted[0], 0,
            "outer split empties unshifted inner fold 0"
        );
        let shifted = count_folds(5);
        assert!(
            shifted.iter().all(|&c| c >= 20),
            "shifted inner folds should all be populated: {shifted:?}"
        );
        // End-to-end: unshifted `learn_all(..., 1, ...)` cannot run all 5 CV
        // folds on `kept` (fold 0 is empty), whereas `learn_all(..., 5, ...)`
        // completes all 5 folds.
        let flat = learn_all(o, None, Codec::Identity, &kept, 1, false, &mut Vec::new())?;
        let nested = learn_all(o, None, Codec::Identity, &kept, 5, false, &mut Vec::new())?;
        assert!(flat["V"].aligned_edge().is_none());
        assert_eq!(
            nested["V"].aligned_edge(),
            Some(super::super::edges::Edge::Prefix)
        );
        Ok(())
    }
}
