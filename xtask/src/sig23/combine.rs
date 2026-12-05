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

use super::{Bundle, Row, answer_b, learn_all, right, wiktionary};
use flexion::Orthography;
use flexion_train::script;
use flexion_train::spec::Language;
use std::collections::{BTreeMap, BTreeSet};

/// Per part of speech, per canonical bundle: held-out rows B' and W' got
/// right.
type Counts = BTreeMap<String, BTreeMap<String, (usize, usize)>>;

/// `train` split into rows kept for B' and W', and held-out rows.
fn split<'r>(o: &Orthography<'_>, train: &'r [Row]) -> (Vec<&'r Row>, Vec<&'r Row>) {
    let fnv = |s: String| {
        (s.bytes()).fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
    };
    (train.iter()).partition(|r| fnv(wiktionary::key_of(o, &r.lemma)) % 5 != 0)
}

/// Whether a bundle takes W: W maps it, and W' did strictly better on its
/// held-out rows, or, with none, on its part's.
fn takes_w(counts: &Counts, part: &str, bundle: &str, mapped: bool) -> bool {
    let Some(bundles) = counts.get(part).filter(|_| mapped) else {
        return false;
    };
    let (b, w) = bundles
        .get(bundle)
        .copied()
        .unwrap_or_else(|| (bundles.values()).fold((0, 0), |(b, w), &(x, y)| (b + x, w + y)));
    w > b
}

/// C's answer per row of `inputs`, from B's `b` and W's `w` (`None` where
/// W can't map the bundle).
pub(super) fn run(
    lang: &Language,
    orthography: Orthography<'_>,
    train: &[Row],
    inputs: &[(String, Bundle, String)],
    b: &[Option<String>],
    w: &[Option<Option<String>>],
) -> Result<Vec<Option<String>>, String> {
    let script = script::Script::new(&lang.spelling);
    let (kept, held) = split(&script.orthography(), train);
    println!(
        "  C held out {} of {} training rows (FNV-1a of the W key, 0 mod 5)",
        held.len(),
        train.len()
    );
    let held_in: Vec<(String, Bundle, String)> = (held.iter())
        .map(|r| (r.lemma.clone(), r.bundle.clone(), r.raw.clone()))
        .collect();
    let b_held = answer_b(&learn_all(orthography, &kept)?, &held_in);
    let drop = (inputs.iter().map(|(l, _, _)| l.as_str())).chain(held.iter().map(|r| &*r.lemma));
    let w_held = wiktionary::run(lang, &kept, &held_in, drop)?;
    let mut counts = Counts::new();
    for ((r, bh), wh) in held.iter().zip(&b_held).zip(&w_held) {
        let n = (counts.entry(r.bundle.part.clone()).or_default())
            .entry(r.bundle.canonical.clone())
            .or_default();
        n.0 += usize::from(right(bh.as_deref(), &r.form));
        n.1 += usize::from(right(wh.clone().flatten().as_deref(), &r.form));
    }
    // The choice per row, and per part the bundles to W and to B.
    let mut chosen: BTreeMap<&str, (BTreeSet<&str>, BTreeSet<&str>)> = BTreeMap::new();
    let c = (inputs.iter().zip(b).zip(w))
        .map(|(((_, bd, _), b), w)| {
            let to_w = takes_w(&counts, &bd.part, &bd.canonical, w.is_some());
            let (tw, tb) = chosen.entry(&bd.part).or_default();
            if to_w { tw } else { tb }.insert(&bd.canonical);
            if to_w { w.clone().flatten() } else { b.clone() }
        })
        .collect();
    for (part, (tw, tb)) in &chosen {
        let bundles = counts.get(*part);
        let (hb, hw) = (bundles.iter().flat_map(|m| m.values()))
            .fold((0, 0), |(b, w), &(x, y)| (b + x, w + y));
        let rows = held.iter().filter(|r| r.bundle.part == *part).count();
        let (nw, nb) = (tw.len(), tb.len());
        println!("  C {part}: bundles W {nw} / B {nb} | held out {rows}: B' {hb}, W' {hw}");
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bundle_takes_w_only_where_w_maps_it_and_did_strictly_better() {
        let table = |rows: &[(&str, &str, (usize, usize))]| {
            let mut c = Counts::new();
            for &(p, b, n) in rows {
                c.entry(p.into()).or_default().insert(b.into(), n);
            }
            c
        };
        let counts = table(&[
            ("V", "better", (3, 4)),
            ("V", "tie", (4, 4)),
            ("V", "worse", (5, 1)),
            ("V", "none", (0, 0)),
            ("N", "a", (1, 3)),
            ("N", "b", (2, 2)),
            ("ADJ", "a", (2, 1)),
            ("ADJ", "b", (1, 2)),
        ]);
        let at = |p, b, mapped| takes_w(&counts, p, b, mapped);
        assert!(at("V", "better", true));
        assert!(!at("V", "better", false), "unmapped takes B");
        assert!(!at("V", "tie", true) && !at("V", "worse", true) && !at("V", "none", true));
        // No held-out rows: the part's total, B on a tie or no part.
        assert!(!at("V", "unseen", true), "V totals 12 to 9");
        assert!(at("N", "unseen", true) && !at("N", "unseen", false));
        assert!(!at("ADJ", "unseen", true), "ADJ ties 3 to 3");
        assert!(!at("ADV", "unseen", true));
    }

    #[test]
    fn the_split_is_by_key_deterministic_and_disjoint() -> Result<(), String> {
        let latin = flexion_configs::by_name("latin").ok_or("no latin")?;
        let s = script::Script::new(&latin.spelling);
        let o = s.orthography();
        let row = |lemma: String| -> Result<Row, String> {
            Ok(Row {
                form: lemma.clone(),
                lemma,
                bundle: super::super::bundle("N;SG").map_err(|e| e.to_string())?,
                raw: "N;SG".into(),
            })
        };
        let names = (0..400).flat_map(|i| [format!("lemma{i}x"), format!("Lemma{i}x")]);
        let train = names.map(row).collect::<Result<Vec<_>, _>>()?;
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
        Ok(())
    }
}
