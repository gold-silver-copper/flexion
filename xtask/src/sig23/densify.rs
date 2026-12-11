//! Self-densification: fill a part's missing training cells with its own
//! flat grammar's confident answers and learn the flat grammar again on the
//! denser tables, where 5-fold canonical-key-disjoint `.trn` cross-validation shows
//! every fold gaining or holding. Inside a fold, only `fit` lemmas are
//! filled, by grammars learned on `fit` alone; held rows only score.
use super::{
    CvEvidence, FlatModel, FlatOrigin, FoldFlatCache, Mode, PartModel, Row, bundle, codec::Codec,
    flat_right, infer_script, learn_flat, lemma_key, partition_fold, right, script,
};
use std::collections::{BTreeMap, BTreeSet};

type Grammar<'a> = flexion::Grammar<'a, u16, u16, u8>;

/// The least probability a filled-in form needs.
const MIN_P: f32 = 0.99;
/// The most cells a densified part may have: filling grows with lexemes
/// times cells, and wide tables (hundreds of cells) are slow to relearn.
const MAX_CELLS: usize = 200;

/// Who fills a lemma's missing cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Imputer {
    /// The grammar learned on every row, the lemma's own included.
    InSample,
    /// Cross-fitted: the grammar of the other half of the lemmas, so a
    /// lemma's own forms only check its fill, never shape the grammar.
    CrossFit,
}

const IMPUTERS: [Imputer; 2] = [Imputer::InSample, Imputer::CrossFit];

/// Each imputer's `(base, dense, rows)` per CV fold.
pub(super) type Folds = BTreeMap<Imputer, Vec<(usize, usize, usize)>>;

/// The rows `grammar` adds to `rows`: per lemma whose bare table gives every
/// form it has first (and whose every attested cell is present in `cells`),
/// each cell of `cells` it has no form in, filled with the likeliest form
/// given the forms it has, where at least `MIN_P` likely.
fn impute(
    grammar: &Grammar<'_>,
    cells: &BTreeMap<String, usize>,
    rows: &[&Row],
    codec: Codec,
) -> Vec<Row> {
    let mut tables: BTreeMap<&str, Option<Vec<(usize, &str)>>> = BTreeMap::new();
    for r in rows {
        let entry = tables.entry(&r.lemma).or_insert_with(|| Some(Vec::new()));
        if r.unencodable {
            *entry = None;
        } else if let Some(&at) = cells.get(&r.bundle.canonical) {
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
            if best.probability < MIN_P
                || best.form.is_empty()
                || !codec.is_valid_encoded(&best.form)
            {
                continue;
            }
            if let Ok(b) = bundle(name) {
                out.push(Row {
                    lemma: (*lemma).to_string(),
                    bundle: b,
                    raw: name.clone(),
                    form: best.form.clone(),
                    unencodable: false,
                });
            }
        }
    }
    out
}

/// Assign a lemma to one of the two `CrossFit` halves using its canonical
/// orthography key so spelling variants of one lexeme stay in the same half.
fn crossfit_half(orthography: flexion::Orthography<'_>, lemma: &str, half_div: u64) -> bool {
    (flexion_learn::eval::hash(&lemma_key(orthography, lemma)) / half_div.max(1)).is_multiple_of(2)
}

/// Whether some lemma of `rows` lacks a cell of `cells`: else no imputer has
/// anything to fill.
fn has_gaps(cells: &BTreeMap<String, usize>, rows: &[&Row]) -> bool {
    let mut have: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for r in rows {
        have.entry(&r.lemma)
            .or_default()
            .insert(&r.bundle.canonical);
    }
    have.values()
        .any(|got| cells.keys().any(|c| !got.contains(c.as_str())))
}

/// The flat grammar of `rows` learned again with their missing cells filled
/// by `imputer`; `flat` is the flat grammar of `rows` (learned with
/// `orthography`). `None` where `imputer` fills nothing: the grammar learned
/// again would be `flat`.
#[allow(clippy::too_many_arguments)]
pub(super) fn relearn<'s>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    codec: Codec,
    part: &str,
    rows: &[&Row],
    flat: &FlatModel<'_>,
    imputer: Imputer,
    fold_div: u64,
) -> Result<Option<FlatModel<'s>>, String> {
    if !has_gaps(&flat.cells, rows) {
        return Ok(None);
    }
    let extra = match imputer {
        Imputer::InSample => impute(&flat.grammar, &flat.cells, rows, codec),
        Imputer::CrossFit => {
            let half_div = fold_div.saturating_mul(5).max(1);
            let (a, b): (Vec<&Row>, Vec<&Row>) = (rows.iter().copied())
                .partition(|r| crossfit_half(orthography, &r.lemma, half_div));
            let mut extra = Vec::new();
            for (train, fill) in [(&a, &b), (&b, &a)] {
                if train.is_empty() || fill.is_empty() {
                    continue;
                }
                let script = infer.map(|s| infer_script(s, train));
                let half_orth = script
                    .as_ref()
                    .map_or(orthography, script::Script::orthography);
                let half = learn_flat(half_orth, part, train)?;
                // Only cells `rows` has, so the cell set stays put.
                extra.extend(
                    impute(&half.grammar, &half.cells, fill, codec)
                        .into_iter()
                        .filter(|r| flat.cells.contains_key(&r.bundle.canonical)),
                );
            }
            extra
        }
    };
    if extra.is_empty() {
        return Ok(None);
    }
    let mut dense = rows.to_vec();
    dense.extend(extra.iter());
    learn_flat(orthography, part, &dense).map(Some)
}

fn eligible(cur: &PartModel<'_>, part_rows: &[&Row]) -> bool {
    cur.is_plain_flat() && part_rows.len() >= 200 && cur.flat.cells.len() <= MAX_CELLS
}

/// Each imputer's `(base, dense, rows)` per fold of `part` in `flat_cache`'s
/// CV, until it loses a fold. The split, the fold grammars and the inferred
/// spelling are all the cache's own.
fn cv<'r>(
    codec: Codec,
    part: &'r str,
    part_rows: &[&Row],
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
) -> Result<Folds, String> {
    let div = flat_cache.div();
    let orths = flat_cache.orths;
    let infer = orths.infer.as_ref();
    let mut folds = Folds::new();
    // A fold lost rules an imputer out, so it is not tried again.
    let mut active = BTreeSet::from(IMPUTERS);
    for fold in 0..5u64 {
        if active.is_empty() {
            break;
        }
        let (held, fit) = partition_fold(orths.base, part_rows, fold, div);
        if held.len() < 20 || fit.len() < 100 {
            break;
        }
        let orth = orths.of(fold);
        let Some(flat) = flat_cache.get(fold, part)? else {
            break;
        };
        let base = flat_right(flat, &held);
        let mut dense = Vec::new();
        for &imputer in &active {
            let d = match relearn(orth, infer, codec, part, &fit, flat, imputer, div)? {
                Some(d_flat) => flat_right(&d_flat, &held),
                None => base,
            };
            dense.push((imputer, d));
        }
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
    Ok(folds)
}

/// Densify each plain flat part (at most `MAX_CELLS` cells) with the imputer
/// that gains most in CV, if any passes [`CvEvidence::folds_pass`]. A part's
/// CV is run once per cache and codec: a fold incumbent and the transducer's
/// fold pipeline that share the cache read the same evidence.
pub(super) fn select<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    codec: Codec,
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
    learned: &mut BTreeMap<&'r str, PartModel<'s>>,
    log: &mut Vec<String>,
) -> Result<(), String> {
    let div = flat_cache.div();
    let parts = flat_cache.parts;
    for (&part, part_rows) in parts {
        let Some(cur) = learned.get(part) else {
            continue;
        };
        if !eligible(cur, part_rows) {
            continue;
        }
        let folds = match flat_cache.densified.get(part) {
            Some((c, folds)) if *c == codec => folds.clone(),
            _ => {
                let folds = cv(codec, part, part_rows, flat_cache)?;
                flat_cache.densified.insert(part, (codec, folds.clone()));
                folds
            }
        };
        let mut best: Option<(usize, Imputer)> = None;
        for (&imputer, f) in &folds {
            log.push(format!(
                "  {part}: densify CV {imputer:?} {f:?} (base, dense, rows)"
            ));
            let gain: usize = f.iter().map(|&(b, d, _)| d.saturating_sub(b)).sum();
            if CvEvidence::folds_pass(f, 5) && best.is_none_or(|(g, _)| gain > g) {
                best = Some((gain, imputer));
            }
        }
        if let Some((gain, imputer)) = best
            && let Some(model) = learned.get_mut(part)
            && let Mode::Flat { origin, .. } = &mut model.mode
        {
            if let Some(dense) = relearn(
                orthography,
                infer,
                codec,
                part,
                part_rows,
                &model.flat,
                imputer,
                div,
            )? {
                model.flat = dense;
            }
            log.push(format!(
                "  {part}: densify CV accepted {imputer:?} (+{gain} rows)"
            ));
            *origin = FlatOrigin::Densified(imputer);
        }
    }
    Ok(())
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
            unencodable: false,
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
        let flat = learn_flat(flexion::Orthography::default(), "N", &rows).unwrap();
        let extra = impute(&flat.grammar, &flat.cells, &rows, Codec::Identity);
        // Only the one missing cell, and nothing attested replaced.
        let filled: Vec<_> = extra.iter().map(|r| (&*r.lemma, &*r.raw)).collect();
        assert_eq!(filled, [("land", "N;NOM(PL)")]);
        // A grammar that gets a lemma's own forms wrong fills none of it.
        let other = [
            row("land", "N;NOM(SG)", "land"),
            row("land", "N;GEN(SG)", "lindo"),
        ];
        let other: Vec<&Row> = other.iter().collect();
        assert!(impute(&flat.grammar, &flat.cells, &other, Codec::Identity).is_empty());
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
        let ac_flat = learn_flat(flexion::Orthography::default(), "N", &ac_rows).unwrap();
        let fill_ab = [
            row("land", "N;NOM(SG)", "land"),
            row("land", "N;DAT(SG)", "lande"),
        ];
        let fill_ab_refs: Vec<&Row> = fill_ab.iter().collect();
        assert!(
            impute(
                &ac_flat.grammar,
                &ac_flat.cells,
                &fill_ab_refs,
                Codec::Identity
            )
            .is_empty()
        );
    }

    #[test]
    fn impute_rejects_forms_invalid_under_ethiopic_codec() {
        // Train a grammar whose NOM(PL) replaces trailing vowel order 0 (U+10600)
        // with order 1 (U+10601). Valid for normal bases (U+1200..U+1238), but
        // for QWA (U+1248), order 1 (U+1249) is an unassigned Unicode hole.
        let v0 = '\u{10600}';
        let v1 = '\u{10601}';
        let mut owned = Vec::new();
        for base in [
            '\u{1200}', '\u{1208}', '\u{1210}', '\u{1218}', '\u{1220}', '\u{1228}', '\u{1230}',
            '\u{1238}',
        ] {
            let sg = format!("{base}{v0}");
            let pl = format!("{base}{v1}");
            owned.push(row(&sg, "N;NOM(SG)", &sg));
            owned.push(row(&sg, "N;NOM(PL)", &pl));
        }
        let qwa_sg = format!("\u{1248}{v0}");
        owned.push(row(&qwa_sg, "N;NOM(SG)", &qwa_sg));
        let rows: Vec<&Row> = owned.iter().collect();
        let flat = learn_flat(flexion::Orthography::default(), "N", &rows).unwrap();
        // Under Identity, the hole pair U+1248+U+10601 would be imputed.
        let id_extra = impute(&flat.grammar, &flat.cells, &rows, Codec::Identity);
        assert_eq!(id_extra.len(), 1);
        assert_eq!(id_extra[0].form, format!("\u{1248}{v1}"));
        // Under Codec::Ethiopic, the undecodable hole pair is rejected.
        let eth_extra = impute(&flat.grammar, &flat.cells, &rows, Codec::Ethiopic);
        assert!(eth_extra.is_empty());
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
        let script = infer_script(&spelling, &train);
        let orth = script.orthography();
        assert!(orth.is_vowel('a'));
        // Vowels present only in a hypothetical fill half ('o', 'u') are absent
        // because `infer_script` never sees fill-half lemmas.
        assert!(!orth.is_vowel('o'));
        assert!(!orth.is_vowel('u'));
    }

    #[test]
    fn crossfit_half_keeps_orthography_equivalent_spellings_in_one_half() {
        let rus = flexion_configs::by_name("russian").expect("russian");
        let mut spelling = rus.spelling.clone();
        spelling.case = None;
        let sc = script::Script::new(&spelling);
        let orth = sc.orthography();
        let plain = "вода";
        let stressed = "вода\u{0301}";
        // Pick divisors where raw-lemma hashes actually land in opposite halves,
        // proving `crossfit_half` uses the canonical orthography key rather than
        // matching raw hashes by coincidence.
        let diverging: Vec<u64> = (1u64..=64)
            .filter(|&d| {
                (flexion_learn::eval::hash(plain) / d).is_multiple_of(2)
                    != (flexion_learn::eval::hash(stressed) / d).is_multiple_of(2)
            })
            .collect();
        assert!(!diverging.is_empty());
        for half_div in diverging {
            assert_eq!(
                crossfit_half(orth, plain, half_div),
                crossfit_half(orth, stressed, half_div),
                "orthography-equivalent spellings must stay in the same CrossFit half (div={half_div})"
            );
        }
    }

    #[test]
    fn promotion_needs_every_fold_and_no_loss() {
        let fold = |d: usize| (10, d, 20);
        let ok = [fold(11), fold(11), fold(11), fold(10), fold(10)];
        assert!(CvEvidence::folds_pass(&ok, 5));
        // A lost fold vetoes, however large the total.
        let lost = [fold(9), fold(50), fold(10), fold(10), fold(10)];
        assert!(!CvEvidence::folds_pass(&lost, 5));
        // Too few rows, too small a share (3 of 1000), or a missing fold.
        let few = [fold(12), fold(10), fold(10), fold(10), fold(10)];
        assert!(!CvEvidence::folds_pass(&few, 5));
        let thin = [(10, 13, 1000), fold(10), fold(10), fold(10), fold(10)];
        assert!(!CvEvidence::folds_pass(&thin, 5));
        assert!(!CvEvidence::folds_pass(&ok[..4], 5));
    }

    #[test]
    fn eligibility_skips_protected_or_out_of_range_parts() {
        use super::super::{Overlay, edges, heads};
        let r = row("mand", "N;NOM(SG)", "mand");
        let rows: Vec<&Row> = vec![&r; 200];
        let flat =
            learn_flat(flexion::Orthography::default(), "N", &rows[..1]).expect("learn_flat");
        let mut model = PartModel::from_flat(flat, FlatOrigin::Plain);
        assert!(eligible(&model, &rows));
        assert!(!eligible(&model, &rows[..199]));
        model.mode = Mode::Flat {
            origin: FlatOrigin::CopySeeded,
            fallback: None,
            overlay: None,
        };
        assert!(!eligible(&model, &rows));
        model.mode = Mode::Flat {
            origin: FlatOrigin::Heads(heads::Policy::Listed, 5),
            fallback: None,
            overlay: None,
        };
        assert!(!eligible(&model, &rows));
        model.mode = Mode::Flat {
            origin: FlatOrigin::Plain,
            fallback: None,
            overlay: Some(Overlay::Aligned(edges::CellRules::learn(
                edges::Edge::Suffix,
                &rows[..1],
            ))),
        };
        assert!(!eligible(&model, &rows));
    }
}
