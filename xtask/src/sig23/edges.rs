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
    pub(super) fn score(&mut self, part: &'a str, before: usize, fit: &[&Row], held: &[&Row]) {
        for edge in [Edge::Suffix, Edge::Prefix] {
            let rules = CellRules::learn(edge, fit);
            let after = held
                .iter()
                .filter(|r| super::right(rules.predict(&r.bundle, &r.lemma).as_deref(), &r.form))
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

    pub(super) fn applies(&self, edge: Edge, part: &str) -> bool {
        self.0
            .get(&edge)
            .and_then(|p| p.get(part))
            .is_some_and(|g| g.len() == 5 && !g.iter().all(|&d| d < 0))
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
        trials
            .0
            .entry(Edge::Prefix)
            .or_default()
            .insert("V", vec![2; 5]);
        assert_eq!(trials.winner(), Some(Edge::Prefix));
        assert!(!trials.applies(Edge::Prefix, "N"));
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
    fn prefix_orientation_reverses_unicode_scalars_cleanly() {
        let mk = |lemma: &str, form: &str| Row {
            lemma: lemma.to_string(),
            raw: "V;PST".to_string(),
            bundle: super::super::bundle("V;PST").expect("bundle"),
            form: form.to_string(),
        };
        let owned = [
            mk("áka", "yíka"),
            mk("áta", "yíta"),
            mk("ápa", "yípa"),
            mk("áma", "yíma"),
        ];
        let refs: Vec<&Row> = owned.iter().collect();
        let rules = CellRules::learn(Edge::Prefix, &refs);
        let b = super::super::bundle("V;PST").expect("bundle");
        assert_eq!(rules.predict(&b, "ása").as_deref(), Some("yísa"));
    }
}
