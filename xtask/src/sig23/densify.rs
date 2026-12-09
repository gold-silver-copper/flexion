//! Self-densification: fill a part's missing training cells with its own
//! flat grammar's confident answers and learn the flat grammar again on the
//! denser tables, where 5-fold lemma-disjoint `.trn` cross-validation shows
//! every fold gaining or holding. Inside a fold, only `fit` lemmas are
//! filled, by grammars learned on `fit` alone; held rows only score.
use super::{FlatLearn, Learned, Row, bundle, flat_right, learn_flat, right, script};
use std::collections::{BTreeMap, BTreeSet};

type Grammar<'a> = flexion::Grammar<'a, u16, u16, u8>;

/// The least probability a filled-in form needs.
const MIN_P: f32 = 0.99;
/// The most cells a densified part may have: filling grows with lexemes
/// times cells, and wide tables (hundreds of cells) are slow to relearn.
const MAX_CELLS: usize = 200;

/// Who fills a lemma's missing cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Imputer {
    /// The grammar learned on every row, the lemma's own included.
    InSample,
    /// Cross-fitted: the grammar of the other half of the lemmas, so a
    /// lemma's own forms only check its fill, never shape the grammar.
    CrossFit,
}

const IMPUTERS: [Imputer; 2] = [Imputer::InSample, Imputer::CrossFit];

/// The rows `grammar` adds to `rows`: per lemma whose bare table gives every
/// form it has first (and whose every attested cell is present in `cells`),
/// each cell of `cells` it has no form in, filled with the likeliest form
/// given the forms it has, where at least `MIN_P` likely.
fn impute(grammar: &Grammar<'_>, cells: &BTreeMap<String, usize>, rows: &[&Row]) -> Vec<Row> {
    let mut tables: BTreeMap<&str, Option<Vec<(usize, &str)>>> = BTreeMap::new();
    for r in rows {
        let entry = tables.entry(&r.lemma).or_insert_with(|| Some(Vec::new()));
        if let Some(&at) = cells.get(&r.bundle.canonical) {
            if let Some(forms) = entry {
                forms.push((at, &r.form));
            }
        } else {
            // An attested cell outside `cells` cannot be checked against
            // `grammar`, so skip the entire lemma.
            *entry = None;
        }
    }
    let known = |forms| flexion::Known {
        forms,
        inherent: &[],
        full: true,
    };
    let mut out = Vec::new();
    for (lemma, maybe_forms) in &tables {
        let Some(forms) = maybe_forms else {
            continue;
        };
        let bare = grammar.table(lemma, &known(&[]));
        let first = |at: usize| {
            bare.get(at)
                .and_then(|c| c.first())
                .map(|c| c.form.as_str())
        };
        if !forms.iter().all(|&(at, f)| right(first(at), f)) {
            continue;
        }
        let table = grammar.table(lemma, &known(forms));
        for (name, &at) in cells {
            if forms.iter().any(|&(c, _)| c == at) {
                continue;
            }
            let Some(best) = table.get(at).and_then(|c| c.first()) else {
                continue;
            };
            if best.probability < MIN_P || best.form.is_empty() {
                continue;
            }
            if let Ok(b) = bundle(name) {
                out.push(Row {
                    lemma: (*lemma).to_string(),
                    bundle: b,
                    raw: name.clone(),
                    form: best.form.clone(),
                });
            }
        }
    }
    out
}

/// Build the orthography for one `CrossFit` training half: when vowels are
/// inferred, derive them strictly from `train` lemmas so fill-half spellings
/// never influence the training half's imputer.
fn half_script(infer: Option<&script::Spelling>, train: &[&Row]) -> Option<script::Script> {
    infer.map(|spelling| {
        let inf = script::infer_vowels(train.iter().map(|r| r.lemma.as_str()), false);
        script::Script::with_inferred_vowels(spelling, &inf)
    })
}

/// The flat grammar of `rows` learned again with their missing cells filled
/// by `imputer`; `cells` and `grammar` are the flat grammar of `rows`.
#[allow(clippy::too_many_arguments)]
fn relearn<'s>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    part: &str,
    rows: &[&Row],
    cells: &BTreeMap<String, usize>,
    grammar: &Grammar<'_>,
    imputer: Imputer,
    fold_div: u64,
) -> Result<FlatLearn<'s>, String> {
    let extra = match imputer {
        Imputer::InSample => impute(grammar, cells, rows),
        Imputer::CrossFit => {
            let half_div = fold_div.saturating_mul(5).max(1);
            let (a, b): (Vec<&Row>, Vec<&Row>) = (rows.iter().copied())
                .partition(|r| (flexion_learn::eval::hash(&r.lemma) / half_div).is_multiple_of(2));
            let mut extra = Vec::new();
            for (train, fill) in [(&a, &b), (&b, &a)] {
                if train.is_empty() || fill.is_empty() {
                    continue;
                }
                let script = half_script(infer, train);
                let half_orth = script
                    .as_ref()
                    .map_or(orthography, script::Script::orthography);
                let (c, half) = learn_flat(half_orth, part, train, false)?;
                // Only cells `rows` has, so the cell set stays put.
                extra.extend(
                    impute(&half.grammar, &c, fill)
                        .into_iter()
                        .filter(|r| cells.contains_key(&r.bundle.canonical)),
                );
            }
            extra
        }
    };
    let mut dense = rows.to_vec();
    dense.extend(extra.iter());
    let (cells, out) = learn_flat(orthography, part, &dense, false)?;
    Ok((cells, out.grammar, out.laws))
}

/// Promote only when all folds were scored, none lost a row, and together
/// they gained at least 3 rows and 0.5 pp of their `(base, dense, rows)`.
fn promote(folds: &[(usize, usize, usize)], expected: usize) -> bool {
    let sum = |f: fn(&(usize, usize, usize)) -> usize| folds.iter().map(f).sum::<usize>();
    let (base, dense, rows) = (sum(|f| f.0), sum(|f| f.1), sum(|f| f.2));
    let gain = dense.saturating_sub(base);
    folds.len() == expected
        && folds.iter().all(|&(b, d, _)| d >= b)
        && gain >= 3
        && gain.saturating_mul(200) >= rows
}

fn eligible(part: &str, cur: &Learned<'_>, part_rows: &[&Row], skip: &BTreeSet<&str>) -> bool {
    !skip.contains(part)
        && !cur.factored_primary
        && cur.edges.is_none()
        && part_rows.len() >= 200
        && cur.cells.len() <= MAX_CELLS
}

/// Densify each part whose flat grammar answers first (not copy-harmony
/// seeded, not head-promoted, not factored-primary, not edge-replaced, and at
/// most `MAX_CELLS` cells), with the imputer that gains most in CV, if any
/// passes [`promote`].
#[allow(clippy::too_many_arguments)]
pub(super) fn select<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    rows: &[&Row],
    parts: &BTreeMap<&'r str, Vec<&Row>>,
    skip: &BTreeSet<&str>,
    fold_div: u64,
    inferred: &mut BTreeMap<u64, String>,
    learned: &mut BTreeMap<&'r str, Learned<'s>>,
) -> Result<BTreeSet<&'r str>, String> {
    let mut promoted = BTreeSet::new();
    let div = fold_div.max(1);
    for (&part, part_rows) in parts {
        let Some(cur) = learned.get(part) else {
            continue;
        };
        if !eligible(part, cur, part_rows, skip) {
            continue;
        }
        let mut folds = BTreeMap::<Imputer, Vec<(usize, usize, usize)>>::new();
        // A fold lost rules an imputer out, so it is not tried again.
        let mut active = BTreeSet::from(IMPUTERS);
        for fold in 0..5u64 {
            if active.is_empty() {
                break;
            }
            let in_fold = |r: &Row| (flexion_learn::eval::hash(&r.lemma) / div) % 5 == fold;
            let (held, fit): (Vec<_>, Vec<_>) = part_rows.iter().copied().partition(|r| in_fold(r));
            if held.len() < 20 || fit.len() < 100 {
                break;
            }
            let script = infer.map(|spelling| {
                let inf = inferred.entry(fold).or_insert_with(|| {
                    let lemmas = rows.iter().filter(|r| !in_fold(r));
                    script::infer_vowels(lemmas.map(|r| r.lemma.as_str()), false)
                });
                script::Script::with_inferred_vowels(spelling, inf)
            });
            let orth = (script.as_ref()).map_or(orthography, script::Script::orthography);
            let (cells, out) = learn_flat(orth, part, &fit, false)?;
            let mut dense = Vec::new();
            for &imputer in &active {
                let learned = relearn(orth, infer, part, &fit, &cells, &out.grammar, imputer, div)?;
                dense.push((imputer, flat_right(part, learned, &held)));
            }
            let base = flat_right(part, (cells, out.grammar, out.laws), &held);
            for (imputer, d) in dense {
                folds
                    .entry(imputer)
                    .or_default()
                    .push((base, d, held.len()));
                if d < base {
                    active.remove(&imputer);
                }
            }
        }
        let mut best: Option<(usize, Imputer)> = None;
        for (&imputer, f) in &folds {
            println!("  {part}: densify CV {imputer:?} {f:?} (base, dense, rows)");
            let gain: usize = f.iter().map(|&(b, d, _)| d.saturating_sub(b)).sum();
            if promote(f, 5) && best.is_none_or(|(g, _)| gain > g) {
                best = Some((gain, imputer));
            }
        }
        if let Some((gain, imputer)) = best
            && let Some(l) = learned.get_mut(part)
        {
            let (cells, grammar, laws) = relearn(
                orthography,
                infer,
                part,
                part_rows,
                &l.cells,
                &l.grammar,
                imputer,
                div,
            )?;
            println!("  {part}: densify CV accepted {imputer:?} (+{gain} rows)");
            l.cells = cells;
            l.grammar = grammar;
            l.laws = laws;
            l.flat_is_fit = false;
            promoted.insert(part);
        }
    }
    Ok(promoted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(lemma: &str, cell: &str, form: &str) -> Row {
        Row {
            lemma: lemma.into(),
            bundle: bundle(cell).unwrap(),
            raw: cell.into(),
            form: form.into(),
        }
    }

    #[test]
    fn fills_only_missing_cells_of_lemmas_the_grammar_reproduces() {
        let mut owned = Vec::new();
        for stem in [
            "mand", "sand", "tand", "vand", "band", "hand", "kand", "rand",
        ] {
            owned.push(row(stem, "N;NOM(SG)", stem));
            owned.push(row(stem, "N;NOM(PL)", &format!("{stem}en")));
            owned.push(row(stem, "N;GEN(SG)", &format!("{stem}es")));
        }
        owned.push(row("land", "N;NOM(SG)", "land"));
        owned.push(row("land", "N;GEN(SG)", "landes"));
        let rows: Vec<&Row> = owned.iter().collect();
        let (cells, out) = learn_flat(flexion::Orthography::default(), "N", &rows, false).unwrap();
        let extra = impute(&out.grammar, &cells, &rows);
        // Only the one missing cell, and nothing attested replaced.
        let filled: Vec<_> = extra.iter().map(|r| (&*r.lemma, &*r.raw)).collect();
        assert_eq!(filled, [("land", "N;NOM(PL)")]);
        // A grammar that gets a lemma's own forms wrong fills none of it.
        let other = [
            row("land", "N;NOM(SG)", "land"),
            row("land", "N;GEN(SG)", "lindo"),
        ];
        let other: Vec<&Row> = other.iter().collect();
        assert!(impute(&out.grammar, &cells, &other).is_empty());
        // Three-cell CrossFit edge case: grammar knows A (NOM;SG) and C (NOM;PL)
        // only; fill lemma has attested A and unmapped B (DAT;SG). Because B is
        // unmapped, the entire lemma must be rejected and C must not be filled.
        let mut ac_owned = Vec::new();
        for stem in [
            "mand", "sand", "tand", "vand", "band", "hand", "kand", "rand",
        ] {
            ac_owned.push(row(stem, "N;NOM(SG)", stem));
            ac_owned.push(row(stem, "N;NOM(PL)", &format!("{stem}en")));
        }
        let ac_rows: Vec<&Row> = ac_owned.iter().collect();
        let (ac_cells, ac_out) =
            learn_flat(flexion::Orthography::default(), "N", &ac_rows, false).unwrap();
        let fill_ab = [
            row("land", "N;NOM(SG)", "land"),
            row("land", "N;DAT(SG)", "lande"),
        ];
        let fill_ab_refs: Vec<&Row> = fill_ab.iter().collect();
        assert!(impute(&ac_out.grammar, &ac_cells, &fill_ab_refs).is_empty());
    }

    #[test]
    fn crossfit_half_script_uses_only_training_half_lemmas() {
        let spelling = script::Spelling {
            vowels: "",
            ..Default::default()
        };
        let train_owned = [
            row("pata", "N;NOM(SG)", "pata"),
            row("tapa", "N;NOM(SG)", "tapa"),
            row("kaba", "N;NOM(SG)", "kaba"),
            row("bada", "N;NOM(SG)", "bada"),
            row("daka", "N;NOM(SG)", "daka"),
            row("paka", "N;NOM(SG)", "paka"),
        ];
        let train: Vec<&Row> = train_owned.iter().collect();
        let script = half_script(Some(&spelling), &train).expect("inferred script");
        let orth = script.orthography();
        assert!(orth.is_vowel('a'));
        // Vowels present only in a hypothetical fill half ('o', 'u') are absent
        // because `half_script` never sees fill-half lemmas.
        assert!(!orth.is_vowel('o'));
        assert!(!orth.is_vowel('u'));
    }

    #[test]
    fn promotion_needs_every_fold_and_no_loss() {
        let fold = |d: usize| (10, d, 20);
        let ok = [fold(11), fold(11), fold(11), fold(10), fold(10)];
        assert!(promote(&ok, 5));
        // A lost fold vetoes, however large the total.
        let lost = [fold(9), fold(50), fold(10), fold(10), fold(10)];
        assert!(!promote(&lost, 5));
        // Too few rows, too small a share (3 of 1000), or a missing fold.
        let few = [fold(12), fold(10), fold(10), fold(10), fold(10)];
        assert!(!promote(&few, 5));
        let thin = [(10, 13, 1000), fold(10), fold(10), fold(10), fold(10)];
        assert!(!promote(&thin, 5));
        assert!(!promote(&ok[..4], 5));
    }

    #[test]
    fn eligibility_skips_protected_or_out_of_range_parts() {
        let r = row("mand", "N;NOM(SG)", "mand");
        let rows: Vec<&Row> = vec![&r; 200];
        let (cells, out) = learn_flat(flexion::Orthography::default(), "N", &rows[..1], false)
            .expect("learn_flat");
        let mut model = Learned {
            cells,
            grammar: out.grammar,
            laws: out.laws,
            factored: None,
            factored_primary: false,
            factored_gate: None,
            edges: None,
            analogy: None,
            flat_is_fit: false,
        };
        let empty = BTreeSet::new();
        assert!(eligible("N", &model, &rows, &empty));
        assert!(!eligible("N", &model, &rows[..199], &empty));
        assert!(!eligible("N", &model, &rows, &BTreeSet::from(["N"])));
        model.factored_primary = true;
        assert!(!eligible("N", &model, &rows, &empty));
        model.factored_primary = false;
        model.edges = Some(super::super::edges::CellRules::learn(
            super::super::edges::Edge::Suffix,
            &rows[..1],
        ));
        assert!(!eligible("N", &model, &rows, &empty));
    }
}
