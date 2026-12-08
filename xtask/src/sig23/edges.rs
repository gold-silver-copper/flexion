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
    fn orient(self, s: &str) -> Cow<'_, str> {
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
        for r in rows {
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

/// Select one direction for the dataset. A POS alone may look persuasive
/// on rows from just a few large paradigms. Require a net corpus-wide win
/// on every lemma fold *before* retaining the grammar on parts where it won every fold.
#[derive(Default)]
pub(super) struct Trials<'a>(BTreeMap<Edge, BTreeMap<&'a str, Vec<i64>>>);

impl<'a> Trials<'a> {
    /// Score both edge orientations on `held` using the exact deployed policy
    /// of `answer_b`: an edge answer overrides `base_answers[i]`, while an edge
    /// abstention (e.g. on an unseen bundle) falls back to `base_answers[i]`.
    pub(super) fn score(
        &mut self,
        part: &'a str,
        base_answers: &[Option<String>],
        fit: &[&Row],
        held: &[&Row],
    ) {
        let before = base_answers
            .iter()
            .zip(held)
            .filter(|(a, r)| super::right(a.as_deref(), &r.form))
            .count();
        for edge in [Edge::Suffix, Edge::Prefix] {
            let rules = CellRules::learn(edge, fit);
            let after = base_answers
                .iter()
                .zip(held)
                .filter(|(base, r)| {
                    let ans = rules
                        .predict(&r.bundle, &r.lemma)
                        .or_else(|| (*base).clone());
                    super::right(ans.as_deref(), &r.form)
                })
                .count();
            let delta = i64::try_from(after)
                .unwrap_or(i64::MAX)
                .saturating_sub(i64::try_from(before).unwrap_or(i64::MAX));
            self.0
                .entry(edge)
                .or_default()
                .entry(part)
                .or_default()
                .push(delta);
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
                .is_none_or(|gs| gs.iter().all(|&g| g > 0))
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
                for gains in parts.values().filter(|g| g.len() == 5) {
                    for (total, &gain) in folds.iter_mut().zip(gains) {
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
            .is_some_and(|g| g.len() == 5 && g.iter().all(|&d| d > 0))
    }

    pub(super) fn total_gain(&self, edge: Edge, part: &str) -> i64 {
        self.0
            .get(&edge)
            .and_then(|p| p.get(part))
            .map_or(0, |g| g.iter().copied().fold(0i64, i64::saturating_add))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn promotion_needs_a_win_in_each_complete_fold() {
        let mut trials = Trials::default();
        let parts = trials.0.entry(Edge::Prefix).or_default();
        parts.insert("V", vec![5, 5, 5, 5, 1]);
        parts.insert("N", vec![-1; 5]);
        parts.insert("ADJ", vec![1]);
        assert_eq!(trials.winner(), None); // One tied corpus fold.
        let parts = trials.0.entry(Edge::Prefix).or_default();
        parts.insert("V", vec![10; 5]);
        parts.insert("MIXED", vec![-4, -4, -4, -4, 0]);
        parts.insert("TIED", vec![0; 5]);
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
            .insert("N", vec![-1; 5]);
        assert!(!trials.any_positive_on("N"));
    }

    #[test]
    fn score_preserves_base_fallback_on_unseen_bundle() {
        let mk = |lemma: &str, bundle: &str, form: &str| Row {
            lemma: lemma.to_string(),
            raw: bundle.to_string(),
            bundle: super::super::bundle(bundle).expect("bundle"),
            form: form.to_string(),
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
        let mut trials = Trials::default();
        trials.score("V", &base_answers, &fit, &held);
        assert_eq!(trials.total_gain(Edge::Suffix, "V"), 1);
    }

    #[test]
    fn prefix_orientation_reverses_unicode_scalars_cleanly() {
        let mk = |lemma: &str, form: &str| Row {
            lemma: lemma.to_string(),
            raw: "V;PST".to_string(),
            bundle: super::super::bundle("V;PST").expect("bundle"),
            form: form.to_string(),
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
