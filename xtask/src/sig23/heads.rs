//! Choose a compound-head inventory per recipient POS, not per spelling.
//! Only names are shared; inflection and all exceptions remain local.
use super::{Learned, Row, learn_flat, right, script};
use std::collections::{BTreeMap, BTreeSet};

type Grammar<'a> = flexion::Grammar<'a, u16, u16, u8>;

fn splits(word: &str) -> impl Iterator<Item = (&str, &str)> {
    word.char_indices()
        .skip(flexion::FRONT_LETTERS)
        .filter_map(|(at, _)| word.split_at_checked(at))
        .filter(|(_, head)| head.chars().count() >= 4)
}

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq, Clone, Copy)]
enum Policy {
    Attested,
    Listed,
    Simplex,
}

type Names = BTreeSet<String>;

fn inventories(orth: flexion::Orthography<'_>, rows: &[&Row]) -> BTreeMap<Policy, Names> {
    let words: Names = rows
        .iter()
        .map(|r| orth.key(&orth.read(&r.lemma).letters))
        .filter(|s| s.chars().all(char::is_alphabetic))
        .collect();
    let mut attested = Names::new();
    for word in &words {
        for (_, head) in splits(word) {
            if words.contains(head) {
                attested.insert(head.to_owned());
            }
        }
    }
    let simplex: Names = words
        .into_iter()
        .filter(|w| w.chars().count() >= 4)
        .collect();
    BTreeMap::from([
        (Policy::Attested, attested),
        (Policy::Listed, simplex.clone()),
        (Policy::Simplex, simplex),
    ])
}

fn apply(g: &mut Grammar<'_>, policy: Policy, names: &Names) {
    let extra: Vec<_> = names
        .iter()
        .filter(|w| policy != Policy::Listed || g.lists(w))
        .filter(|w| !g.heads.not.iter().any(|s| s.as_ref() == w.as_str()))
        .cloned()
        .map(Into::into)
        .collect();
    let words = g.heads.words.to_mut();
    words.extend(extra);
    words.sort_unstable();
    words.dedup();
}

fn score(g: &Grammar<'_>, lemma: &str, probes: &[(usize, &Row)]) -> usize {
    let table = g.table(
        lemma,
        &flexion::Known {
            full: true,
            ..Default::default()
        },
    );
    probes
        .iter()
        .filter(|(at, r)| {
            right(
                table
                    .get(*at)
                    .and_then(|c| c.first())
                    .map(|p| p.form.as_str()),
                &r.form,
            )
        })
        .count()
}

#[derive(Default, Debug)]
struct Evidence {
    fixed_net: i64,
    winning_lemmas: usize,
    losing_lemmas: usize,
}

pub(super) fn select<'r>(
    orth: flexion::Orthography<'_>,
    infer: Option<&script::Spelling>,
    rows: &[&'r Row],
    copy_promoted: &BTreeSet<&str>,
    fold_div: u64,
    learned: &mut BTreeMap<&'r str, Learned<'_>>,
) -> Result<BTreeMap<&'r str, i64>, String> {
    let mut evidence = BTreeMap::<(&str, Policy), Evidence>::new();
    for fold in 0..5 {
        let (held, fit): (Vec<_>, Vec<_>) = rows
            .iter()
            .copied()
            .partition(|r| (flexion_learn::eval::hash(&r.lemma) / fold_div) % 5 == fold);
        let inventory = infer.map(|s| {
            script::Script::with_inferred_vowels(
                s,
                &script::infer_vowels(fit.iter().map(|r| r.lemma.as_str()), false),
            )
        });
        let orth = inventory.as_ref().map_or(orth, script::Script::orthography);
        let policies = inventories(orth, &fit);
        if policies.values().all(BTreeSet::is_empty) {
            continue;
        }
        for (&part, _) in learned.iter().filter(|&(&p, m)| {
            !m.factored_primary && m.edges.is_none() && !copy_promoted.contains(p)
        }) {
            // Score every held-out lemma (including hyphenated/multi-word
            // compounds whose components `Grammar::table` inflects recursively)
            // so no losing lemma can be masked by a whole-word suffix filter.
            let mut probes = BTreeMap::<&str, Vec<&Row>>::new();
            for r in held.iter().filter(|r| r.bundle.part == part) {
                probes.entry(&r.lemma).or_default().push(r);
            }
            let train: Vec<_> = fit
                .iter()
                .copied()
                .filter(|r| r.bundle.part == part)
                .collect();
            if train.is_empty() || probes.is_empty() {
                continue;
            }
            let (cells, mut out) = learn_flat(orth, part, &train, false)?;
            let probes: Vec<_> = probes
                .into_iter()
                .map(|(lemma, rs)| {
                    let rs: Vec<_> = rs
                        .into_iter()
                        .filter_map(|r| Some((*cells.get(&r.bundle.canonical)?, r)))
                        .collect();
                    (lemma, score(&out.grammar, lemma, &rs), rs)
                })
                .filter(|(_, _, rs)| !rs.is_empty())
                .collect();
            let original = out.grammar.heads.clone();
            for (&policy, names) in &policies {
                apply(&mut out.grammar, policy, names);
                let e = evidence.entry((part, policy)).or_default();
                for (lemma, base, rs) in &probes {
                    let after = score(&out.grammar, lemma, rs);
                    let delta = i64::try_from(after)
                        .unwrap_or(i64::MAX)
                        .saturating_sub(i64::try_from(*base).unwrap_or(i64::MAX));
                    e.fixed_net = e.fixed_net.saturating_add(delta);
                    e.winning_lemmas += usize::from(after > *base);
                    e.losing_lemmas += usize::from(after < *base);
                }
                out.grammar.heads = original.clone();
            }
        }
    }
    let full = inventories(orth, rows);
    let mut gains = BTreeMap::new();
    for (&part, model) in learned {
        if model.factored_primary || model.edges.is_some() || copy_promoted.contains(part) {
            continue;
        }
        let mut best = None;
        let mut gain = 0;
        for (&policy, names) in &full {
            if let Some(e) = evidence.get(&(part, policy)) {
                println!("  head CV {part} {policy:?}: {e:?}");
                if e.winning_lemmas >= 2 && e.losing_lemmas == 0 && e.fixed_net > gain {
                    best = Some((policy, names));
                    gain = e.fixed_net;
                }
            }
        }
        if let Some((policy, names)) = best {
            println!("  head policy {part}: {policy:?} (+{gain})");
            apply(&mut model.grammar, policy, names);
            gains.insert(part, gain);
        }
    }
    Ok(gains)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow;

    fn mk_row(lemma: &str, bundle: &str, form: &str) -> Row {
        Row {
            lemma: lemma.to_string(),
            raw: bundle.to_string(),
            bundle: super::super::bundle(bundle).expect("valid bundle"),
            form: form.to_string(),
        }
    }

    #[test]
    fn inventories_separate_attested_compounds_from_simplex_lemmas() {
        let orth = flexion::Orthography::default();
        let owned = [
            mk_row("hus", "N;NOM(SG)", "hus"),
            mk_row("land", "N;NOM(SG)", "land"),
            mk_row("sommerland", "N;NOM(SG)", "sommerland"),
            mk_row("skib", "N;NOM(SG)", "skib"),
            mk_row("non-alpha", "N;NOM(SG)", "non-alpha"),
        ];
        let refs: Vec<&Row> = owned.iter().collect();
        let inv = inventories(orth, &refs);
        let attested = inv.get(&Policy::Attested).expect("attested");
        let simplex = inv.get(&Policy::Simplex).expect("simplex");
        assert!(attested.contains("land"));
        assert!(!attested.contains("skib"));
        assert!(simplex.contains("land") && simplex.contains("skib"));
        assert!(!simplex.contains("hus"));
        assert!(!simplex.contains("non-alpha"));
    }

    #[test]
    fn apply_respects_listed_filter_and_exclusions() {
        let orth = flexion::Orthography::default();
        let owned = [
            mk_row("land", "N;NOM(SG)", "land"),
            mk_row("land", "N;NOM(PL)", "lande"),
            mk_row("skib", "N;NOM(SG)", "skib"),
            mk_row("skib", "N;NOM(PL)", "skibe"),
        ];
        let refs: Vec<&Row> = owned.iter().collect();
        let (_, mut out) = learn_flat(orth, "N", &refs, false).expect("learn flat");
        let g = &mut out.grammar;
        g.heads.not = Cow::Owned(vec![Cow::Borrowed("blocked")]);
        g.heads.words = Cow::Owned(vec![Cow::Borrowed("zebra")]);
        g.irregular = flexion::Irregular::new(&[("listed".into(), 0, "listed".into())], &[]);
        let names = BTreeSet::from([
            "listed".to_string(),
            "unlisted".to_string(),
            "blocked".to_string(),
            "zebra".to_string(),
        ]);
        apply(g, Policy::Listed, &names);
        assert_eq!(g.heads.words.as_ref(), &["listed", "zebra"]);
        apply(g, Policy::Simplex, &names);
        assert_eq!(g.heads.words.as_ref(), &["listed", "unlisted", "zebra"]);
    }

    #[test]
    fn select_skips_copy_promoted_and_scores_joined_compound_losses() {
        let orth = flexion::Orthography::default();
        // Regular `-en` nouns covering four final bigrams (`-nd`, `-ov`, `-lt`,
        // `-as`), plus space-joined compounds so `Grammar` learns the
        // `Compound::First` (` `) pattern.
        let mut owned = Vec::new();
        for (idx, stem) in [
            "mand", "sand", "tand", "vand", "band", "hand", "stov", "grov", "plov", "trov", "hrov",
            "drov", "telt", "felt", "belt", "selt", "melt", "kelt", "glas", "klas", "blas", "plas",
            "flas", "tras",
        ]
        .into_iter()
        .enumerate()
        {
            let tail = format!("p{}", char::from(b'a' + (idx as u8)));
            owned.push(mk_row(stem, "N;NOM(SG)", stem));
            owned.push(mk_row(stem, "N;NOM(PL)", &format!("{stem}en")));
            owned.push(mk_row(
                &format!("{stem} {tail}"),
                "N;NOM(SG)",
                &format!("{stem} {tail}"),
            ));
            owned.push(mk_row(
                &format!("{stem} {tail}"),
                "N;NOM(PL)",
                &format!("{stem}en {tail}"),
            ));
        }
        // Distinct irregular listed heads (each with its own irregular plural),
        // each with one compound so `learn_flat` keeps the heads listed on both
        // fold and full fits while `Policy::Listed` fixes held-out compounds.
        for (head, head_pl, comp, comp_pl) in [
            ("land", "lond", "sommerland", "sommerlond"),
            ("skov", "skuv", "vinterskov", "vinterskuv"),
            ("holt", "hult", "morgenholt", "morgenhult"),
            ("gras", "grus", "aftengras", "aftengrus"),
        ] {
            owned.push(mk_row(head, "N;NOM(SG)", head));
            owned.push(mk_row(head, "N;NOM(PL)", head_pl));
            owned.push(mk_row(comp, "N;NOM(SG)", comp));
            owned.push(mk_row(comp, "N;NOM(PL)", comp_pl));
        }
        let refs: Vec<&Row> = owned.iter().collect();

        // 1. Positive control: without conflicting hyphenated compounds and
        // without `copy_promoted`, `Policy::Listed` wins and adds heads.
        let (cells0, out0) = learn_flat(orth, "N", &refs, false).expect("learn flat 0");
        let before0 = out0.grammar.heads.words.clone();
        let mut learned0 = BTreeMap::from([(
            "N",
            Learned {
                cells: cells0,
                grammar: out0.grammar,
                laws: out0.laws,
                factored: None,
                factored_primary: false,
                factored_gate: None,
                edges: None,
                analogy: None,
                flat_is_fit: false,
            },
        )]);
        let empty = BTreeSet::new();
        select(orth, None, &refs, &empty, 1, &mut learned0).expect("select positive");
        assert!(
            learned0.get("N").expect("N").grammar.heads.words.len() > before0.len(),
            "positive control must promote at least one listed head"
        );

        // 2. Copy-promoted POS is skipped cleanly without mutating `heads.words`.
        let (cells, out) = learn_flat(orth, "N", &refs, false).expect("learn flat");
        let before_heads = out.grammar.heads.words.clone();
        let mut learned = BTreeMap::from([(
            "N",
            Learned {
                cells,
                grammar: out.grammar,
                laws: out.laws,
                factored: None,
                factored_primary: false,
                factored_gate: None,
                edges: None,
                analogy: None,
                flat_is_fit: false,
            },
        )]);
        let promoted = BTreeSet::from(["N"]);
        select(orth, None, &refs, &promoted, 1, &mut learned).expect("select skipped");
        assert_eq!(
            learned.get("N").expect("N").grammar.heads.words,
            before_heads
        );

        // 3. Adding space-joined compounds whose first member disagrees with
        // the listed heads must prevent promotion (scored across all held-out lemmas).
        for (bad, tail) in [
            ("nordland", "qa"),
            ("sydskov", "qb"),
            ("vestholt", "qc"),
            ("ostgras", "qd"),
        ] {
            let lemma = format!("{bad} {tail}");
            owned.push(mk_row(&lemma, "N;NOM(SG)", &lemma));
            owned.push(mk_row(&lemma, "N;NOM(PL)", &format!("{bad}en {tail}")));
        }
        let refs2: Vec<&Row> = owned.iter().collect();
        let (cells2, out2) = learn_flat(orth, "N", &refs2, false).expect("learn flat 2");
        let before2 = out2.grammar.heads.words.clone();
        let mut learned2 = BTreeMap::from([(
            "N",
            Learned {
                cells: cells2,
                grammar: out2.grammar,
                laws: out2.laws,
                factored: None,
                factored_primary: false,
                factored_gate: None,
                edges: None,
                analogy: None,
                flat_is_fit: false,
            },
        )]);
        select(orth, None, &refs2, &empty, 1, &mut learned2).expect("select guarded");
        assert_eq!(learned2.get("N").expect("N").grammar.heads.words, before2);
    }
}
