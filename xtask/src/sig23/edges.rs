//! Aligned cell rules can generalize an edge alternation even when no
//! induced paradigm builds it. Reverse both sides to condition on starts
//! rather than endings; the alignment algorithm itself stays unchanged.
use super::{Bundle, Row};
use flexion_learn::baseline::Baseline;
use std::borrow::Cow;
use std::collections::BTreeMap;

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq, Clone, Copy)]
pub(super) enum Edge {
    Prefix,
    Suffix,
}

impl Edge {
    pub(super) fn orient(self, s: &str) -> Cow<'_, str> {
        match self {
            Self::Prefix => Cow::Owned(s.chars().rev().collect()),
            Self::Suffix => Cow::Borrowed(s),
        }
    }
}

pub(super) struct CellRules {
    pub(super) edge: Edge,
    cells: BTreeMap<String, Baseline>,
}

impl CellRules {
    pub(super) fn learn(edge: Edge, rows: &[&Row]) -> Self {
        let mut cells = BTreeMap::<_, Vec<_>>::new();
        for r in rows.iter().filter(|r| !r.unencodable) {
            cells
                .entry(r.bundle.canonical.as_str())
                .or_default()
                .push((edge.orient(&r.lemma), edge.orient(&r.form)));
        }
        Self {
            edge,
            cells: cells
                .into_iter()
                .map(|(cell, pairs)| {
                    (
                        cell.to_owned(),
                        Baseline::learn(pairs.iter().map(|(a, b)| (a.as_ref(), b.as_ref()))),
                    )
                })
                .collect(),
        }
    }

    pub(super) fn predict(&self, bundle: &Bundle, lemma: &str) -> Option<String> {
        let form = self
            .cells
            .get(&bundle.canonical)?
            .inflect(&self.edge.orient(lemma));
        Some(match self.edge {
            Edge::Suffix => form,
            Edge::Prefix => form.chars().rev().collect(),
        })
    }
}

/// Per-(edge, part) 5-fold CV records: `deltas` are gains over the fold's
/// deployed `answer_b`, while `flat_deltas` are gains of `edge` (with flat
/// fallback) over the fold's pure flat grammar — matching the baseline used by
/// `heads::select`.
#[derive(Default)]
struct PartScore {
    deltas: Vec<i64>,
    flat_deltas: Vec<i64>,
}

/// Select one direction for the dataset. A POS alone may look persuasive
/// on rows from just a few large paradigms. Require a net corpus-wide win
/// on every lemma fold *before* retaining the grammar on parts where it won every fold.
#[derive(Default)]
pub(super) struct Trials<'a>(BTreeMap<Edge, BTreeMap<&'a str, PartScore>>);

impl<'a> Trials<'a> {
    /// Score both edge orientations on `held` using the exact deployed policy
    /// of `answer_b`: an edge answer overrides `base_answers[i]`, while an edge
    /// abstention (e.g. on an unseen bundle) falls back to `base_answers[i]`.
    /// Also records gains relative to `flat_answers` so parts with an installed
    /// head policy compare held-out accuracy on the exact same flat baseline.
    pub(super) fn score(
        &mut self,
        part: &'a str,
        base_answers: &[Option<String>],
        flat_answers: &[Option<String>],
        fit: &[&Row],
        held: &[&Row],
    ) {
        let before = super::count_right(base_answers, held);
        let flat_before = super::count_right(flat_answers, held);
        for edge in [Edge::Suffix, Edge::Prefix] {
            let rules = CellRules::learn(edge, fit);
            let mut after = 0usize;
            let mut flat_after = 0usize;
            for ((base, flat), r) in base_answers.iter().zip(flat_answers).zip(held) {
                let pred = rules.predict(&r.bundle, &r.lemma);
                let with_base = pred.as_deref().or(base.as_deref());
                let with_flat = pred.as_deref().or(flat.as_deref());
                after += usize::from(super::row_right(with_base, r));
                flat_after += usize::from(super::row_right(with_flat, r));
            }
            let delta = i64::try_from(after)
                .unwrap_or(i64::MAX)
                .saturating_sub(i64::try_from(before).unwrap_or(i64::MAX));
            let flat_delta = i64::try_from(flat_after)
                .unwrap_or(i64::MAX)
                .saturating_sub(i64::try_from(flat_before).unwrap_or(i64::MAX));
            let entry = self.0.entry(edge).or_default().entry(part).or_default();
            entry.deltas.push(delta);
            entry.flat_deltas.push(flat_delta);
        }
    }

    pub(super) fn exclude(&mut self, part: &str) {
        for scores in self.0.values_mut() {
            scores.remove(part);
        }
    }

    /// Whether at least one direction still has strictly positive gains on
    /// every fold recorded so far for `part`. On a single-POS corpus, once
    /// this turns `false`, neither direction can win `winner()`.
    pub(super) fn any_positive_on(&self, part: &str) -> bool {
        [Edge::Suffix, Edge::Prefix].into_iter().any(|edge| {
            self.0
                .get(&edge)
                .and_then(|p| p.get(part))
                .is_none_or(|s| s.deltas.iter().all(|&g| g > 0))
        })
    }

    /// Return the winning direction if its pooled corpus-wide gain is strictly
    /// positive on all 5 folds. Ties in total gain favor `Edge::Suffix`
    /// (`Edge::Prefix < Edge::Suffix`).
    pub(super) fn winner(&self) -> Option<Edge> {
        self.0
            .iter()
            .filter_map(|(&edge, parts)| {
                let mut folds = [0i64; 5];
                for s in parts.values().filter(|s| s.deltas.len() == 5) {
                    for (total, &gain) in folds.iter_mut().zip(&s.deltas) {
                        *total = total.saturating_add(gain);
                    }
                }
                folds
                    .iter()
                    .all(|&g| g > 0)
                    .then_some((folds.iter().copied().fold(0i64, i64::saturating_add), edge))
            })
            .max()
            .map(|(_, edge)| edge)
    }

    /// Apply the winning direction to `part` only when `part` itself had
    /// complete folds and strictly positive gains on every fold.
    pub(super) fn applies(&self, edge: Edge, part: &str) -> bool {
        self.0
            .get(&edge)
            .and_then(|p| p.get(part))
            .is_some_and(|s| s.deltas.len() == 5 && s.deltas.iter().all(|&d| d > 0))
    }

    #[cfg(test)]
    pub(super) fn part_deltas(&self, edge: Edge, part: &str) -> Option<&[i64]> {
        self.0.get(&edge)?.get(part).map(|s| s.deltas.as_slice())
    }

    /// Whether `edge` should be installed on `part`, given an optional 5-fold
    /// flat-baseline gain for an already-selected head policy. Because both
    /// `flat_deltas` and `head_gain` are measured relative to the same 5-fold
    /// flat grammar, `edge_flat_gain > head_gain` holds iff `edge + flat`
    /// achieved strictly more held-out exact matches than `flat + head`.
    pub(super) fn beats_head(&self, edge: Edge, part: &str, head_gain: Option<i64>) -> bool {
        if !self.applies(edge, part) {
            return false;
        }
        let Some(head_gain) = head_gain else {
            return true;
        };
        let edge_flat_gain = self.0.get(&edge).and_then(|p| p.get(part)).map_or(0, |s| {
            s.flat_deltas
                .iter()
                .copied()
                .fold(0i64, i64::saturating_add)
        });
        edge_flat_gain > head_gain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score_with(deltas: Vec<i64>, flat_deltas: Vec<i64>) -> PartScore {
        PartScore {
            deltas,
            flat_deltas,
        }
    }

    #[test]
    fn promotion_needs_a_win_in_each_complete_fold() {
        let mut trials = Trials::default();
        let parts = trials.0.entry(Edge::Prefix).or_default();
        parts.insert("V", score_with(vec![5, 5, 5, 5, 1], vec![5, 5, 5, 5, 1]));
        parts.insert("N", score_with(vec![-1; 5], vec![-1; 5]));
        parts.insert("ADJ", score_with(vec![1], vec![1]));
        assert_eq!(trials.winner(), None); // One tied corpus fold.
        let parts = trials.0.entry(Edge::Prefix).or_default();
        parts.insert("V", score_with(vec![10; 5], vec![10; 5]));
        parts.insert("MIXED", score_with(vec![-4, -4, -4, -4, 0], vec![-4; 5]));
        parts.insert("TIED", score_with(vec![0; 5], vec![0; 5]));
        assert_eq!(trials.winner(), Some(Edge::Prefix));
        assert!(trials.applies(Edge::Prefix, "V"));
        assert!(!trials.applies(Edge::Prefix, "N"));
        assert!(!trials.applies(Edge::Prefix, "MIXED"));
        assert!(!trials.applies(Edge::Prefix, "TIED"));
        assert!(!trials.applies(Edge::Prefix, "ADJ"));
        assert!(trials.any_positive_on("V"));
        trials
            .0
            .entry(Edge::Suffix)
            .or_default()
            .insert("N", score_with(vec![-1; 5], vec![-1; 5]));
        assert!(!trials.any_positive_on("N"));
    }

    #[test]
    fn edge_vs_head_compares_flat_baseline_gains_not_factored_deltas() {
        let mut trials = Trials::default();
        // Fold factored scored 60, edge+flat scored 68 (delta +8/fold = +40),
        // flat scored 70 (flat_delta -2/fold = -10), flat+head scored 76
        // (head_gain +6/fold = +30). Even though edge's factored delta (+40)
        // exceeds head_gain (+30), flat+head beats edge+flat (76 vs 68/fold),
        // so head must be retained.
        trials
            .0
            .entry(Edge::Suffix)
            .or_default()
            .insert("N", score_with(vec![8; 5], vec![-2; 5]));
        assert!(trials.beats_head(Edge::Suffix, "N", None));
        assert!(!trials.beats_head(Edge::Suffix, "N", Some(30)));
        // When edge+flat beats flat by +6/fold (+30 total): tie keeps head,
        // strictly stronger edge (+31 vs +30) wins.
        trials
            .0
            .entry(Edge::Suffix)
            .or_default()
            .insert("ADJ", score_with(vec![8; 5], vec![6; 5]));
        assert!(!trials.beats_head(Edge::Suffix, "ADJ", Some(30)));
        assert!(trials.beats_head(Edge::Suffix, "ADJ", Some(29)));
    }

    #[test]
    fn score_preserves_base_fallback_on_unseen_bundle() {
        let mk = |lemma: &str, bundle: &str, form: &str| Row {
            lemma: lemma.to_string(),
            raw: bundle.to_string(),
            bundle: super::super::bundle(bundle).expect("bundle"),
            form: form.to_string(),
            unencodable: false,
        };
        let fit_owned = [
            mk("kata", "V;PRS", "katas"),
            mk("pata", "V;PRS", "patas"),
            mk("mata", "V;PRS", "matas"),
        ];
        let held_owned = [
            mk("sata", "V;PRS", "satas"), // seen bundle: edge fixes wrong base
            mk("sata", "V;FUT", "satar"), // unseen bundle: edge abstains, base fallback is right
        ];
        let fit: Vec<&Row> = fit_owned.iter().collect();
        let held: Vec<&Row> = held_owned.iter().collect();
        let base_answers = vec![Some("satax".to_string()), Some("satar".to_string())];
        let flat_answers = vec![Some("satax".to_string()), None];
        let mut trials = Trials::default();
        trials.score("V", &base_answers, &flat_answers, &fit, &held);
        let rec = &trials.0[&Edge::Suffix]["V"];
        assert_eq!(rec.deltas, vec![1]);
        assert_eq!(rec.flat_deltas, vec![1]);
    }

    #[test]
    fn prefix_orientation_reverses_unicode_scalars_cleanly() {
        let mk = |lemma: &str, form: &str| Row {
            lemma: lemma.to_string(),
            raw: "V;PST".to_string(),
            bundle: super::super::bundle("V;PST").expect("bundle"),
            form: form.to_string(),
            unencodable: false,
        };
        // Includes both precomposed (`á`) and decomposed NFD (`e\u{0301}`) scalars.
        let owned = [
            mk("áke\u{0301}", "yíke\u{0301}"),
            mk("áte\u{0301}", "yíte\u{0301}"),
            mk("ápe\u{0301}", "yípe\u{0301}"),
            mk("áme\u{0301}", "yíme\u{0301}"),
        ];
        let refs: Vec<&Row> = owned.iter().collect();
        let rules = CellRules::learn(Edge::Prefix, &refs);
        let b = super::super::bundle("V;PST").expect("bundle");
        assert_eq!(
            rules.predict(&b, "áse\u{0301}").as_deref(),
            Some("yíse\u{0301}")
        );
    }
}
