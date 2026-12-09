//! Choose a compound-head inventory per recipient POS, not per spelling.
//! Only names are shared; inflection and all exceptions remain local.
use super::{FoldFlatCache, Learned, Row, right};
use std::collections::{BTreeMap, BTreeSet};

type Grammar<'a> = flexion::Grammar<'a, u16, u16, u8>;

fn splits(word: &str) -> impl Iterator<Item = (&str, &str)> {
    word.char_indices()
        .skip(flexion::FRONT_LETTERS)
        .filter_map(|(at, _)| word.split_at_checked(at))
        .filter(|(_, head)| head.chars().count() >= 4)
}

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq, Clone, Copy)]
pub(super) enum Policy {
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

pub(super) fn apply_for_rows(
    orth: flexion::Orthography<'_>,
    rows: &[&Row],
    policy: Policy,
    g: &mut Grammar<'_>,
) {
    if let Some(names) = inventories(orth, rows).get(&policy) {
        apply(g, policy, names);
    }
}

fn score(g: &Grammar<'_>, lemma: &str, probes: &[(usize, &Row)]) -> usize {
    let mut req: Vec<usize> = probes.iter().map(|&(at, _)| at).collect();
    req.sort_unstable();
    req.dedup();
    let forms = g.table_cells_top1(
        lemma,
        &req,
        &flexion::Known {
            full: true,
            ..Default::default()
        },
    );
    probes
        .iter()
        .filter(|(at, r)| {
            let form = req
                .binary_search(at)
                .ok()
                .and_then(|pos| forms.get(pos))
                .and_then(Option::as_deref);
            right(form, &r.form)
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
    rows: &[&'r Row],
    copy_promoted: &BTreeSet<&str>,
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
    learned: &mut BTreeMap<&'r str, Learned<'_>>,
) -> Result<BTreeMap<&'r str, (i64, Policy)>, String> {
    let div = flat_cache.div();
    let mut evidence = BTreeMap::<(&str, Policy), Evidence>::new();
    for fold in 0..5 {
        let (held, fit): (Vec<_>, Vec<_>) = rows
            .iter()
            .copied()
            .partition(|r| (flexion_learn::eval::hash(&r.lemma) / div) % 5 == fold);
        let fold_orth = flat_cache.orth(fold);
        let policies = inventories(fold_orth, &fit);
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
            if probes.is_empty() {
                continue;
            }
            let Some((cells, grammar, _)) = flat_cache.get_mut(fold, part)? else {
                continue;
            };
            let probes: Vec<_> = probes
                .into_iter()
                .map(|(lemma, rs)| {
                    let rs: Vec<_> = rs
                        .into_iter()
                        .filter_map(|r| Some((*cells.get(&r.bundle.canonical)?, r)))
                        .collect();
                    (lemma, score(grammar, lemma, &rs), rs)
                })
                .filter(|(_, _, rs)| !rs.is_empty())
                .collect();
            let original = grammar.heads.clone();
            for (&policy, names) in &policies {
                apply(grammar, policy, names);
                let e = evidence.entry((part, policy)).or_default();
                for (lemma, base, rs) in &probes {
                    let after = score(grammar, lemma, rs);
                    let delta = i64::try_from(after)
                        .unwrap_or(i64::MAX)
                        .saturating_sub(i64::try_from(*base).unwrap_or(i64::MAX));
                    e.fixed_net = e.fixed_net.saturating_add(delta);
                    e.winning_lemmas += usize::from(after > *base);
                    e.losing_lemmas += usize::from(after < *base);
                }
                grammar.heads = original.clone();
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
            gains.insert(part, (gain, policy));
        }
    }
    Ok(gains)
}

#[cfg(test)]
mod tests {
    use super::super::{FoldOrthographies, learn_flat};
    use super::*;
    use std::borrow::Cow;

    fn run_select<'r>(
        orth: flexion::Orthography<'_>,
        rows: &[&'r Row],
        copy_promoted: &BTreeSet<&str>,
        learned: &mut BTreeMap<&'r str, Learned<'_>>,
    ) {
        let mut parts: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
        for &r in rows {
            parts.entry(&r.bundle.part).or_default().push(r);
        }
        let fold_orths = FoldOrthographies::new(orth, None, rows, 1);
        let mut cache = FoldFlatCache::new(&fold_orths, &parts, 1);
        let pre_heads: Vec<_> = (0..5u64)
            .map(|f| {
                cache
                    .get(f, "N")
                    .expect("pre")
                    .map(|(_, g, _)| g.heads.clone())
            })
            .collect();
        select(orth, rows, copy_promoted, &mut cache, learned).expect("select");
        for (f, before) in (0..5u64).zip(pre_heads) {
            let after = cache
                .get(f, "N")
                .expect("post")
                .map(|(_, g, _)| g.heads.clone());
            assert_eq!(after, before, "fold {f} cached heads mutated");
        }
    }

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
        run_select(orth, &refs, &empty, &mut learned0);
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
        run_select(orth, &refs, &promoted, &mut learned);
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
        run_select(orth, &refs2, &empty, &mut learned2);
        assert_eq!(learned2.get("N").expect("N").grammar.heads.words, before2);
    }
}
