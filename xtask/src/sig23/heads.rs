//! Choose a compound-head inventory per recipient POS, not per spelling.
//! Only names are shared; inflection and all exceptions remain local.
use super::{FlatOrigin, FoldFlatCache, Mode, PartModel, Row, lemma_key, partition_fold};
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
            super::row_right(form, r)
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
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
    learned: &mut BTreeMap<&'r str, PartModel<'_>>,
    log: &mut Vec<String>,
) -> Result<(), String> {
    let div = flat_cache.div();
    let mut evidence = BTreeMap::<(&str, Policy), Evidence>::new();
    for fold in 0..5 {
        let (held, fit) = partition_fold(orth, rows, fold, div);
        let fold_orth = flat_cache.orth(fold);
        let policies = inventories(fold_orth, &fit);
        if policies.values().all(BTreeSet::is_empty) {
            continue;
        }
        for (&part, _) in learned.iter().filter(|(_, m)| m.is_plain_flat()) {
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
            let Some(flat) = flat_cache.get_mut(fold, part)? else {
                continue;
            };
            let probes: Vec<_> = probes
                .into_iter()
                .map(|(lemma, rs)| {
                    let rs: Vec<_> = rs
                        .into_iter()
                        .filter_map(|r| Some((*flat.cells.get(&r.bundle.canonical)?, r)))
                        .collect();
                    (lemma, score(&flat.grammar, lemma, &rs), rs)
                })
                .filter(|(_, _, rs)| !rs.is_empty())
                .collect();
            let original = flat.grammar.heads.clone();
            for (&policy, names) in &policies {
                apply(&mut flat.grammar, policy, names);
                let mut by_key = BTreeMap::<String, i64>::new();
                for (lemma, base, rs) in &probes {
                    let after = score(&flat.grammar, lemma, rs);
                    let delta = i64::try_from(after)
                        .unwrap_or(i64::MAX)
                        .saturating_sub(i64::try_from(*base).unwrap_or(i64::MAX));
                    if delta != 0 {
                        let entry = by_key.entry(lemma_key(fold_orth, lemma)).or_default();
                        *entry = entry.saturating_add(delta);
                    }
                }
                let e = evidence.entry((part, policy)).or_default();
                for delta in by_key.into_values() {
                    e.fixed_net = e.fixed_net.saturating_add(delta);
                    e.winning_lemmas += usize::from(delta > 0);
                    e.losing_lemmas += usize::from(delta < 0);
                }
                flat.grammar.heads = original.clone();
            }
        }
    }
    let full = inventories(orth, rows);
    for (&part, model) in learned {
        let Mode::Flat {
            origin: origin @ FlatOrigin::Plain,
            overlay: None,
            ..
        } = &mut model.mode
        else {
            continue;
        };
        let mut best = None;
        let mut gain = 0;
        for (&policy, names) in &full {
            if let Some(e) = evidence.get(&(part, policy)) {
                log.push(format!("  head CV {part} {policy:?}: {e:?}"));
                if e.winning_lemmas >= 2 && e.losing_lemmas == 0 && e.fixed_net > gain {
                    best = Some((policy, names));
                    gain = e.fixed_net;
                }
            }
        }
        if let Some((policy, names)) = best {
            log.push(format!("  head policy {part}: {policy:?} (+{gain})"));
            apply(&mut model.flat.grammar, policy, names);
            *origin = FlatOrigin::Heads(policy, gain);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{FoldOrthographies, learn_flat};
    use super::*;
    use std::borrow::Cow;

    fn run_select<'r>(
        orth: flexion::Orthography<'_>,
        rows: &[&'r Row],
        learned: &mut BTreeMap<&'r str, PartModel<'_>>,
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
                    .map(|m| m.grammar.heads.clone())
            })
            .collect();
        select(orth, rows, &mut cache, learned, &mut Vec::new()).expect("select");
        for (f, before) in (0..5u64).zip(pre_heads) {
            let after = cache
                .get(f, "N")
                .expect("post")
                .map(|m| m.grammar.heads.clone());
            assert_eq!(after, before, "fold {f} cached heads mutated");
        }
    }

    fn mk_row(lemma: &str, bundle: &str, form: &str) -> Row {
        Row {
            lemma: lemma.to_string(),
            raw: bundle.to_string(),
            bundle: super::super::bundle(bundle).expect("valid bundle"),
            form: form.to_string(),
            unencodable: false,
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
        let mut flat = learn_flat(orth, "N", &refs).expect("learn flat");
        let g = &mut flat.grammar;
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
        // with `FlatOrigin::Plain`, `Policy::Listed` wins and adds heads.
        let flat0 = learn_flat(orth, "N", &refs).expect("learn flat 0");
        let before0 = flat0.grammar.heads.words.clone();
        let mut learned0 = BTreeMap::from([("N", PartModel::from_flat(flat0, FlatOrigin::Plain))]);
        run_select(orth, &refs, &mut learned0);
        assert!(
            learned0.get("N").expect("N").flat.grammar.heads.words.len() > before0.len(),
            "positive control must promote at least one listed head"
        );

        // 2. Copy-promoted POS is skipped cleanly without mutating `heads.words`.
        let flat = learn_flat(orth, "N", &refs).expect("learn flat");
        let before_heads = flat.grammar.heads.words.clone();
        let mut learned =
            BTreeMap::from([("N", PartModel::from_flat(flat, FlatOrigin::CopySeeded))]);
        run_select(orth, &refs, &mut learned);
        assert_eq!(
            learned.get("N").expect("N").flat.grammar.heads.words,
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
        let flat2 = learn_flat(orth, "N", &refs2).expect("learn flat 2");
        let before2 = flat2.grammar.heads.words.clone();
        let mut learned2 = BTreeMap::from([("N", PartModel::from_flat(flat2, FlatOrigin::Plain))]);
        run_select(orth, &refs2, &mut learned2);
        assert_eq!(
            learned2.get("N").expect("N").flat.grammar.heads.words,
            before2
        );
    }

    #[test]
    fn two_spellings_of_one_lexeme_count_as_one_winning_lemma() {
        let rus = flexion_configs::by_name("russian").expect("russian");
        let mut spelling = rus.spelling.clone();
        spelling.case = None;
        let sc = super::super::script::Script::new(&spelling);
        let orth = sc.orthography();
        // Regular `-ов` nouns, plus one irregular head (`вода -> воды`) and two
        // orthography-equivalent spellings of a single compound (`привода` /
        // `привода́`). Both spellings share one `lemma_key`, so `winning_lemmas`
        // is 1 (< 2) and no head policy may be promoted.
        let mut owned = Vec::new();
        for stem in [
            "город",
            "завод",
            "народ",
            "поход",
            "доход",
            "выход",
            "вход",
            "свод",
            "брод",
            "взвод",
            "привод",
            "повод",
            "подвод",
            "отвод",
            "развод",
            "довод",
        ] {
            owned.push(mk_row(stem, "N;NOM(SG)", stem));
            owned.push(mk_row(stem, "N;NOM(PL)", &format!("{stem}ы")));
            owned.push(mk_row(stem, "N;GEN(PL)", &format!("{stem}ов")));
        }
        owned.push(mk_row("вода", "N;NOM(SG)", "вода"));
        owned.push(mk_row("вода", "N;NOM(PL)", "веды"));
        owned.push(mk_row("вода", "N;GEN(PL)", "вед"));
        for comp in ["привода", "привода\u{0301}"] {
            owned.push(mk_row(comp, "N;NOM(SG)", comp));
            owned.push(mk_row(comp, "N;NOM(PL)", "приведы"));
            owned.push(mk_row(comp, "N;GEN(PL)", "привед"));
        }
        assert_eq!(
            lemma_key(orth, "привода"),
            lemma_key(orth, "привода\u{0301}")
        );
        let refs: Vec<&Row> = owned.iter().collect();
        let flat = learn_flat(orth, "N", &refs).expect("learn flat");
        let before = flat.grammar.heads.words.clone();
        let mut learned = BTreeMap::from([("N", PartModel::from_flat(flat, FlatOrigin::Plain))]);
        let mut parts: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
        for &r in &refs {
            parts.entry(&r.bundle.part).or_default().push(r);
        }
        let fold_orths = FoldOrthographies::new(orth, None, &refs, 1);
        let mut cache = FoldFlatCache::new(&fold_orths, &parts, 1);
        let mut log = Vec::new();
        select(orth, &refs, &mut cache, &mut learned, &mut log).expect("select");
        assert!(
            log.iter()
                .any(|l| l.contains("Listed: Evidence { fixed_net: ")
                    && !l.contains("fixed_net: 0,")
                    && l.contains("winning_lemmas: 1, losing_lemmas: 0")),
            "both spellings must gain rows yet count as 1 canonical lexeme (log={log:?})"
        );
        assert_eq!(
            learned.get("N").expect("N").flat.grammar.heads.words,
            before
        );
    }
}
