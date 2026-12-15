//! Compare one shared clue against the bare headword on excluded families.

use super::{entries, shape};
use crate::{Entry, choose::Settings};
use flexion::{Inflect, Known, Orthography};
use std::collections::{BTreeMap, BTreeSet};

/// Counts over the same scoreable words, including unanswered requests.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Effect {
    /// Words with an attested form for the requested cell.
    pub answered: usize,
    /// Previously incomplete target sets made entirely correct.
    pub rescued: usize,
    /// Previously correct target sets made incomplete.
    pub broken: usize,
    /// Individual targets corrected, including those in still-incomplete sets.
    pub fixes: usize,
    /// Individual targets lost, including those in already-incomplete sets.
    pub losses: usize,
}

/// Training evidence for a single set of desired outputs, not a test score.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Study {
    /// Words with at least one attestation for every requested output.
    pub eligible: usize,
    /// Eligible words correct on all targets without a clue.
    pub bare: usize,
    /// Effect by zero-based source cell; excludes citation and targets.
    pub effects: BTreeMap<usize, Effect>,
}

impl Study {
    /// The source with the largest positive net gain in complete sets,
    /// breaking ties by cell order. No gain means no request. This prices
    /// each word equally and assumes no extra penalty for asking.
    pub fn recommendation(&self) -> Option<usize> {
        self.effects
            .iter()
            .filter(|(_, e)| e.rescued > e.broken)
            .min_by_key(|(_, e)| std::cmp::Reverse(e.rescued - e.broken))
            .map(|(&cell, _)| cell)
    }
}

/// Which single other form helps predict all of `targets` together?
///
/// Supply **training data only** in the format of [`super::learn`], pairing
/// each word with a caller-assigned family ID. Three inner fits exclude one
/// fold each. IDs in increasing order are assigned round-robin to the folds;
/// use stable IDs unrelated to class. The grammar never trains on the family
/// it is asked about. The resulting choice is global for this target set.
/// Use separate families to evaluate it, and train the final grammar on all
/// teaching words with [`super::learn`].
///
/// Target indices are distinct, nonzero and in range. Each other nonzero
/// cell is tried once per eligible word using its first variant. Missing
/// responses retain the bare result. Compare exact first predictions with
/// any attested variant; a gap never counts as correct. The caller cannot
/// infer human response rates from dictionary completeness.
pub fn study(
    orthography: Orthography<'_>,
    part: &str,
    names: &[impl AsRef<str>],
    tables: impl IntoIterator<Item = (u64, Vec<Vec<String>>)>,
    targets: &[usize],
) -> Result<Study, String> {
    study_many(orthography, part, names, tables, &[targets])?
        .pop()
        .ok_or_else(|| "missing study".into())
}

/// Run [`study`] for multiple target sets with only three fits in total.
/// Results are in request order, including repeated requests. Eligibility,
/// permitted clues and outcomes are computed separately for each set.
/// An invalid or unscoreable set fails the batch with its one-based position.
pub fn study_many(
    orthography: Orthography<'_>,
    part: &str,
    names: &[impl AsRef<str>],
    tables: impl IntoIterator<Item = (u64, Vec<Vec<String>>)>,
    requests: &[impl AsRef<[usize]>],
) -> Result<Vec<Study>, String> {
    let shape = shape(part, names)?;
    if requests.is_empty() {
        return Ok(Vec::new());
    }
    let mut studies = requests
        .iter()
        .enumerate()
        .map(|(i, request)| {
            prepare(shape.cells, request.as_ref()).map_err(|e| format!("request {}: {e}", i + 1))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (ids, rows): (Vec<_>, Vec<_>) = tables.into_iter().unzip();
    let entries = entries(&orthography, shape.cells, rows)?;
    let folds = assign(&ids)?;
    for held in 0..3 {
        let train: Vec<_> = entries
            .iter()
            .zip(&folds)
            .filter(|&(_, &fold)| fold != held)
            .map(|(row, _)| row.clone())
            .collect();
        let learned = crate::learn::learn(orthography, &shape, &train, Settings::default())?;
        for (row, &fold) in entries.iter().zip(&folds) {
            if fold == held {
                for (study, request) in studies.iter_mut().zip(requests) {
                    observe(study, &learned.grammar, row, request.as_ref());
                }
            }
        }
    }
    if let Some(i) = studies.iter().position(|s| s.eligible == 0) {
        return Err(format!("request {}: no table attests all targets", i + 1));
    }
    Ok(studies)
}

fn prepare(width: usize, targets: &[usize]) -> Result<Study, String> {
    let mut selected = BTreeSet::new();
    for &t in targets {
        if t == 0 || t >= width || !selected.insert(t) {
            return Err(format!("invalid or repeated target cell {t}"));
        }
    }
    if selected.is_empty() {
        return Err("expected at least one target cell".into());
    }
    let mut result = Study::default();
    for i in 1..width {
        if !selected.contains(&i) {
            result.effects.insert(i, Effect::default());
        }
    }
    Ok(result)
}

fn assign(ids: &[u64]) -> Result<Vec<usize>, String> {
    let families: BTreeSet<_> = ids.iter().copied().collect();
    if families.len() < 3 {
        return Err("expected at least three teaching families".into());
    }
    let folds: BTreeMap<_, _> = families.into_iter().zip((0..3).cycle()).collect();
    ids.iter()
        .map(|id| folds.get(id).copied().ok_or_else(|| "missing fold".into()))
        .collect()
}

fn observe(study: &mut Study, grammar: &dyn Inflect, row: &Entry, targets: &[usize]) {
    let forms = |i: usize| row.cells.get(i).map_or(&[][..], Vec::as_slice);
    if targets.iter().any(|&t| forms(t).is_empty()) {
        return;
    }
    let hits = |known: Known<'_>| {
        let answers = grammar.table_cells_top1(&row.lemma, targets, &known);
        targets
            .iter()
            .zip(answers)
            .map(|(&t, answer)| answer.is_some_and(|s| forms(t).contains(&s)))
            .collect::<Vec<_>>()
    };
    let bare = hits(Known::default());
    let complete = bare.iter().all(|&hit| hit);
    study.eligible += 1;
    study.bare += usize::from(complete);
    for (&cell, effect) in &mut study.effects {
        let Some(source) = forms(cell).first() else {
            continue;
        };
        let given = hits(Known {
            forms: &[(cell, source)],
            ..Known::default()
        });
        let correct = given.iter().all(|&hit| hit);
        effect.answered += 1;
        effect.rescued += usize::from(!complete && correct);
        effect.broken += usize::from(complete && !correct);
        for (&a, b) in bare.iter().zip(given) {
            effect.fixes += usize::from(!a && b);
            effect.losses += usize::from(a && !b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion::Candidate;

    struct Probe;

    impl Inflect for Probe {
        fn cells(&self) -> usize {
            5
        }
        fn words(&self) -> u32 {
            0
        }
        fn candidates(&self, _: &str, _: usize, _: &Known<'_>) -> Vec<Candidate<'_>> {
            panic!("expected a projection")
        }
        fn table(&self, _: &str, _: &Known<'_>) -> Vec<Vec<Candidate<'_>>> {
            panic!("expected a projection")
        }
        fn table_cells_top1(
            &self,
            _: &str,
            targets: &[usize],
            known: &Known<'_>,
        ) -> Vec<Option<String>> {
            assert_eq!(targets, [1, 2]);
            let second = match known.forms {
                [] => None,
                [(3, "hint")] => Some("alt".into()),
                _ => panic!("unexpected clue"),
            };
            vec![Some("same".into()), second]
        }
    }

    #[test]
    fn groups_are_indivisible_and_targets_are_not_sources() {
        let ids = [9, 2, 9, 7, 7, 4];
        let folds = assign(&ids).unwrap();
        assert_eq!(folds[0], folds[2]);
        assert_eq!(folds[3], folds[4]);
        assert_eq!(folds.into_iter().collect::<BTreeSet<_>>().len(), 3);
        assert!(assign(&[1, 2, 2]).is_err());
        for invalid in [&[][..], &[0], &[1, 1], &[2]] {
            let err = study(Orthography::default(), "v", &["x", "y"], [], invalid).unwrap_err();
            assert!(err.contains("target"));
        }
    }

    #[test]
    fn batch_preserves_order_repeats_and_per_request_eligibility() {
        let o = Orthography::default();
        let names = ["lemma", "a", "b"];
        let words = ["pax", "lun", "bot", "mir", "dal", "zin"];
        let tables = || {
            (0_u64..).zip(words).map(|(id, x)| {
                let mut b = vec![format!("{x}b")];
                if id == 0 {
                    b.clear();
                }
                (id, vec![vec![x.into()], vec![format!("{x}a")], b])
            })
        };
        let requests = [[2], [1], [2]];
        let batch = study_many(o, "v", &names, tables(), &requests).unwrap();
        assert_eq!(batch.len(), requests.len());
        assert_eq!(batch[0], batch[2]);
        assert_eq!((batch[0].eligible, batch[1].eligible), (5, 6));
        assert_eq!(batch[1].effects[&2].answered, 5);
        for (result, targets) in batch.iter().zip(requests) {
            assert_eq!(*result, study(o, "v", &names, tables(), &targets).unwrap());
        }
        let error = study_many(o, "v", &names, tables(), &[[1], [0]]).unwrap_err();
        assert!(error.contains("request 2"));
    }

    #[test]
    fn gap_variant_and_missing_response_are_distinct() {
        let mut result = Study::default();
        result.effects.insert(3, Effect::default());
        result.effects.insert(4, Effect::default());
        let mut row = Entry {
            lemma: "x".into(),
            cells: vec![
                vec!["x".into()],
                vec!["same".into()],
                vec!["x".into(), "alt".into()],
                vec!["hint".into(), "other".into()],
                vec![],
            ],
            ..Entry::default()
        };
        observe(&mut result, &Probe, &row, &[1, 2]);
        row.cells[1].clear();
        observe(&mut result, &Probe, &row, &[1, 2]);
        assert_eq!((result.eligible, result.bare), (1, 0));
        assert_eq!(result.effects[&3].rescued, 1);
        assert_eq!(result.effects[&3].fixes, 1);
        assert_eq!(result.effects[&4], Effect::default());
        assert_eq!(result.recommendation(), Some(3));
    }

    #[test]
    fn abstain_on_zero_net_and_break_positive_ties_by_cell() {
        let mut result = Study::default();
        let mut effect = Effect {
            rescued: 2,
            broken: 2,
            ..Effect::default()
        };
        result.effects.insert(2, effect);
        assert_eq!(result.recommendation(), None);
        effect.broken = 1;
        result.effects.insert(4, effect);
        result.effects.insert(3, effect);
        assert_eq!(result.recommendation(), Some(3));
    }
}
