//! Compare one shared clue against the bare headword on excluded families.

use super::{cross_fit, shape};
use crate::Entry;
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
    /// Families with more complete sets rescued than broken.
    pub winning_families: usize,
    /// Families with more complete sets broken than rescued.
    pub losing_families: usize,
    /// Largest positive within-family difference (rescued minus broken).
    pub largest_gain: usize,
}

impl Effect {
    /// Would the net improvement stay positive without the strongest family?
    /// This removes its evaluation counts, not its influence on other fits.
    pub fn survives_largest_family(&self) -> bool {
        self.rescued.saturating_sub(self.broken) > self.largest_gain
    }

    fn add_family(&mut self, family: Self) {
        self.answered += family.answered;
        self.rescued += family.rescued;
        self.broken += family.broken;
        self.fixes += family.fixes;
        self.losses += family.losses;
        self.winning_families += usize::from(family.rescued > family.broken);
        self.losing_families += usize::from(family.rescued < family.broken);
        let gain = family.rescued.saturating_sub(family.broken);
        self.largest_gain = self.largest_gain.max(gain);
    }
}

/// Training evidence for a single set of desired outputs, not a test score.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Study {
    /// Words with at least one attestation for every requested output.
    pub eligible: usize,
    /// Families represented among eligible words.
    pub families: usize,
    /// Eligible words correct on all targets without a clue.
    pub bare: usize,
    /// Effect by zero-based source cell; excludes citation and targets.
    pub effects: BTreeMap<usize, Effect>,
}

impl Study {
    // Fold a single family's counts into this study, reusing the scratch
    // study's map for the next family. Both come from the same request.
    fn drain_family(&mut self, family: &mut Self) {
        self.families += usize::from(family.eligible > 0);
        self.eligible += std::mem::take(&mut family.eligible);
        self.bare += std::mem::take(&mut family.bare);
        for (cell, effect) in &mut family.effects {
            self.effects
                .entry(*cell)
                .or_default()
                .add_family(std::mem::take(effect));
        }
    }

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
/// responses retain the bare result. Compare the first prediction with any
/// attested variant up to Unicode canonical equivalence, preserving case
/// and marks. A gap never counts as correct. The caller cannot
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
/// Each held-out word is projected once bare and at most once per available
/// source cell, no matter how many requests share that observation.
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
    let mut scratch = studies.clone();
    cross_fit(orthography, &shape, tables, |learned, held| {
        // Only reorder held rows. Every family is wholly in one fold.
        let mut grouped = held.to_vec();
        grouped.sort_unstable_by_key(|&(id, _)| id);
        for family in grouped.chunk_by(|a, b| a.0 == b.0) {
            for &(_, row) in family {
                observe(&mut scratch, &learned.grammar, row, requests);
            }
            for (study, counts) in studies.iter_mut().zip(&mut scratch) {
                study.drain_family(counts);
            }
        }
    })?;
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

// The grammar can compose a spelling that the caller supplied decomposed.
// Unlike eval::same_form, this must not discard case or language-specific marks.
fn matches_variant(answer: &str, variants: &[String]) -> bool {
    use unicode_normalization::UnicodeNormalization;
    variants
        .iter()
        .any(|v| answer == v || answer.nfd().eq(v.nfd()))
}

fn observe(
    studies: &mut [Study],
    grammar: &dyn Inflect,
    row: &Entry,
    requests: &[impl AsRef<[usize]>],
) {
    let forms = |i: usize| row.cells.get(i).map_or(&[][..], Vec::as_slice);
    let mut eligible: Vec<_> = studies
        .iter_mut()
        .zip(requests)
        .map(|(study, request)| (study, request.as_ref()))
        .filter(|(_, ts)| ts.iter().all(|&t| !forms(t).is_empty()))
        .collect();
    if eligible.is_empty() {
        return;
    }
    // Projection preserves full-table order, so the answer to a target is
    // independent of which other targets are requested with the same clue.
    let hits = |targets: BTreeSet<usize>, known: Known<'_>| {
        let cells: Vec<_> = targets.into_iter().collect();
        let answers = grammar.table_cells_top1(&row.lemma, &cells, &known);
        cells
            .into_iter()
            .zip(answers)
            .filter_map(|(t, answer)| matches_variant(&answer?, forms(t)).then_some(t))
            .collect::<BTreeSet<_>>()
    };
    let targets = eligible.iter().flat_map(|(_, ts)| ts.iter().copied());
    let bare = hits(targets.collect(), Known::default());
    for (study, ts) in &mut eligible {
        study.eligible += 1;
        study.bare += usize::from(ts.iter().all(|t| bare.contains(t)));
    }
    for (cell, variants) in row.cells.iter().enumerate().skip(1) {
        let Some(source) = variants.first() else {
            continue;
        };
        // A cell can be a target in one request and evidence for another.
        // Only project targets of requests where this source is legal.
        let targets: BTreeSet<_> = eligible
            .iter()
            .filter(|(study, _)| study.effects.contains_key(&cell))
            .flat_map(|(_, ts)| ts.iter().copied())
            .collect();
        if targets.is_empty() {
            continue;
        }
        let known = Known {
            forms: &[(cell, source)],
            ..Known::default()
        };
        let given = hits(targets, known);
        for (study, ts) in &mut eligible {
            let Some(effect) = study.effects.get_mut(&cell) else {
                continue;
            };
            let complete = ts.iter().all(|t| bare.contains(t));
            let correct = ts.iter().all(|t| given.contains(t));
            effect.answered += 1;
            effect.rescued += usize::from(!complete && correct);
            effect.broken += usize::from(complete && !correct);
            for t in ts.iter() {
                let (a, b) = (bare.contains(t), given.contains(t));
                effect.fixes += usize::from(!a && b);
                effect.losses += usize::from(a && !b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion::Candidate;

    #[derive(Default)]
    struct Probe {
        calls: std::sync::Mutex<Vec<usize>>,
    }

    impl Inflect for Probe {
        fn cells(&self) -> usize {
            7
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
            let source = match known.forms {
                [] => 0,
                [(cell, _)] => *cell,
                _ => panic!("more than one clue"),
            };
            assert!(!targets.contains(&source));
            self.calls.lock().unwrap().push(source);
            targets
                .iter()
                .map(|&t| match t {
                    1 => Some("same".into()),
                    2 if known.forms == [(3, "hint")] => Some("alt".into()),
                    _ => None,
                })
                .collect()
        }
    }

    #[test]
    fn twenty_triples_use_only_seven_projections_per_word() {
        let mut requests = Vec::new();
        for a in 1..=4 {
            for b in a + 1..=5 {
                for c in b + 1..=6 {
                    requests.push([a, b, c]);
                }
            }
        }
        let row = Entry {
            cells: vec![vec!["same".into()]; 7],
            ..Entry::default()
        };
        let grammar = Probe::default();
        let mut studies: Vec<_> = requests.iter().map(|ts| prepare(7, ts).unwrap()).collect();
        observe(&mut studies, &grammar, &row, &requests);
        let mut calls = grammar.calls.into_inner().unwrap();
        calls.sort_unstable();
        assert_eq!(calls, [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(studies.len(), 20);
        for (study, request) in studies.iter().zip(requests) {
            let mut isolated = [prepare(7, &request).unwrap()];
            observe(&mut isolated, &Probe::default(), &row, &[request]);
            assert_eq!(study, &isolated[0]);
        }
    }

    #[test]
    fn invalid_targets_are_rejected_before_fitting() {
        for invalid in [&[][..], &[0], &[1, 1], &[2]] {
            let err = study(Orthography::default(), "v", &["x", "y"], [], invalid).unwrap_err();
            assert!(err.contains("target"));
        }
    }

    #[test]
    fn equivalent_unicode_spellings_give_the_same_study() {
        let words = [
            "bav", "dal", "fom", "gez", "hup", "jex", "kil", "lom", "mun",
        ];
        let run = |ending: &str| {
            let names = ["lemma", "one", "two"];
            let rows = words.map(|x| {
                vec![
                    vec![x.into()],
                    vec![format!("{x}{ending}")],
                    vec![format!("{x}u")],
                ]
            });
            let tables = (0_u64..).zip(rows);
            study(Orthography::default(), "token", &names, tables, &[1]).unwrap()
        };
        let composed = run("é");
        assert!(composed.bare > 0);
        assert_eq!(run("e\u{301}"), composed);
    }

    #[test]
    fn canonical_equivalence_preserves_spelling_distinctions() {
        let accepted = ["other".into(), "café".into()];
        assert!(matches_variant("cafe\u{301}", &accepted));
        for different in ["cafe", "CAFÉ", "cafè", "ｃafé"] {
            assert!(!matches_variant(different, &accepted));
        }
        assert!(!matches_variant("", &[]));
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
        let grammar = Probe::default();
        let studies = std::slice::from_mut(&mut result);
        observe(studies, &grammar, &row, &[[1, 2]]);
        row.cells[1].clear();
        observe(studies, &grammar, &row, &[[1, 2]]);
        assert_eq!(grammar.calls.into_inner().unwrap(), [0, 3]);
        assert_eq!((result.eligible, result.bare), (1, 0));
        assert_eq!(result.effects[&3].rescued, 1);
        assert_eq!(result.effects[&3].fixes, 1);
        assert_eq!(result.effects[&4], Effect::default());
        assert_eq!(result.recommendation(), Some(3));
    }

    #[test]
    fn family_influence_counts_net_gains_and_resets_between_families() {
        let mut study = prepare(3, &[1]).unwrap();
        let mut scratch = study.clone();
        for (rescued, broken) in [(5, 2), (0, 1), (1, 0), (2, 2), (0, 0)] {
            scratch.eligible = rescued + broken;
            let effect = scratch.effects.get_mut(&2).unwrap();
            effect.rescued += rescued;
            effect.broken += broken;
            study.drain_family(&mut scratch);
        }
        assert_eq!(study.families, 4);
        let effect = study.effects[&2];
        assert_eq!((effect.winning_families, effect.losing_families), (2, 1));
        assert_eq!(effect.largest_gain, 3);
        assert!(!effect.survives_largest_family());
        assert_eq!(study.recommendation(), Some(2));
        scratch.eligible = 1;
        scratch.effects.get_mut(&2).unwrap().rescued = 1;
        study.drain_family(&mut scratch);
        assert!(study.effects[&2].survives_largest_family());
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
