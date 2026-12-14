//! Infer slot correspondences from pairs of inflections in the same cell.
//! Each training row votes using its paired relations and a weaker, single-row
//! alignment. Queries share a fitted donor bank but never supply witnesses.

use super::{Row, Word};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

// Two inflections form a proportion. A column that varies in the lemmas
// must explain variation in the inflections by the SAME ordered pair of
// letters. Infer the wiring rather than requiring monotonicity: independent
// radicals can move, double, or surround fixed material on either side.
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
struct Relation {
    variable: Vec<bool>,
    from: Vec<Option<usize>>,
}

#[allow(
    clippy::indexing_slicing,
    reason = "fit pairs equal-length lemmas; i ranges over the first lemma"
)]
fn induce(a: &Row, b: &Row) -> Option<Relation> {
    let variable: Vec<_> = a.x.iter().zip(&b.x).map(|(l, r)| l != r).collect();
    if !variable.contains(&true) {
        return None;
    }
    let mut from = Vec::with_capacity(a.y.len());
    for (j, (&l, &r)) in a.y.iter().zip(&b.y).enumerate() {
        from.push(if l == r {
            None
        } else {
            let i = (0..a.x.len())
                .filter(|&i| (a.x[i], b.x[i]) == (l, r))
                .min_by_key(|&i| i.abs_diff(j))?;
            Some(i)
        });
    }
    // Don't silently erase a varying column; unexplained alternations
    // are poor witnesses for a transferable relation.
    variable
        .iter()
        .enumerate()
        .all(|(i, &v)| !v || from.contains(&Some(i)))
        .then_some(Relation { variable, from })
}

// Sparse-cell backoff: hypothesize the wiring from just one example,
// maximizing copied letters with a small preference for adjacent copies.
#[allow(
    clippy::indexing_slicing,
    reason = "the table includes both zero borders; traceback decrements positive coordinates before indexing words"
)]
fn solo(a: &Row) -> Relation {
    let n = a.x.len();
    let m = a.y.len();
    let mut dp = vec![vec![(0usize, 0u8); m + 1]; n + 1];
    for i in 1..=n {
        for j in 1..=m {
            let mut best = (dp[i - 1][j].0, 1).max((dp[i][j - 1].0, 2));
            if a.x[i - 1] == a.y[j - 1] {
                let (score, op) = dp[i - 1][j - 1];
                best = best.max((score + 5 + usize::from(op == 3), 3));
            }
            dp[i][j] = best;
        }
    }
    let mut variable = vec![false; n];
    let mut from = vec![None; m];
    let (mut i, mut j) = (n, m);
    while i > 0 && j > 0 {
        match dp[i][j].1 {
            1 => i -= 1,
            2 => j -= 1,
            _ => {
                i -= 1;
                j -= 1;
                variable[i] = true;
                from[j] = Some(i);
            }
        }
    }
    Relation { variable, from }
}

impl Relation {
    // All routes come from this donor's input coordinates. For a resized
    // run, start < shift(end) <= x.len() implies the prefix still fits;
    // the suffix shifts by d, and no other route touches the resized run.
    #[allow(
        clippy::indexing_slicing,
        reason = "the scan stays within from and the positive-width check bounds shifted coordinates"
    )]
    fn apply(&self, a: &Row, x: &[char]) -> Option<Word> {
        let n = a.x.len();
        let d = x.len() as isize - n as isize;
        let matches = |i: usize, k: usize| self.variable[i] || a.x[i] == x[k];
        if d == 0 {
            return (0..n).all(|i| matches(i, i)).then(|| {
                self.from
                    .iter()
                    .zip(&a.y)
                    .map(|(&i, &c)| i.map_or(c, |k| x[k]))
                    .collect()
            });
        }
        // Allow one contiguous copied constituent to change width. Keep
        // all other slots (including reduplicated letters) co-indexed.
        let shift = |i: usize| (i as isize + d) as usize;
        let mut best = None;
        let mut j = 0;
        while j < self.from.len() {
            let Some(start) = self.from[j] else {
                j += 1;
                continue;
            };
            let pos = j;
            j += 1;
            while self.from.get(j) == Some(&Some(start + j - pos)) {
                j += 1;
            }
            let end = start + j - pos;
            if (end - start) as isize + d <= 0
                || !(0..start).all(|i| matches(i, i))
                || !(end..n).all(|i| matches(i, shift(i)))
                || self.from[..pos]
                    .iter()
                    .chain(&self.from[j..])
                    .flatten()
                    .any(|i| (start..end).contains(i))
            {
                continue;
            }
            best = best.max(Some((end - start, start, end, pos)));
        }
        let (width, start, end, pos) = best?;
        let mut out = Word::new();
        for (j, (&i, &c)) in self.from.iter().zip(&a.y).enumerate() {
            if j == pos {
                out.extend_from_slice(&x[start..shift(end)]);
            } else if !(pos..pos + width).contains(&j) {
                out.push(i.map_or(c, |k| x[if k >= end { shift(k) } else { k }]));
            }
        }
        Some(out)
    }
}

struct Donor<'a> {
    row: &'a Row,
    paired: BTreeSet<Relation>,
    single: Relation,
}

fn proximity(x: &[char], z: &[char]) -> usize {
    let left = x.iter().zip(z).take_while(|(a, b)| a == b).count();
    let right = x
        .iter()
        .rev()
        .zip(z.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let alike = x.iter().zip(z).filter(|(a, b)| a == b).count().max(
        x.iter()
            .rev()
            .zip(z.iter().rev())
            .filter(|(a, b)| a == b)
            .count(),
    );
    (8 * right + 5 * left + 4 * alike + 10).saturating_sub(3 * x.len().abs_diff(z.len()))
}

#[allow(
    clippy::indexing_slicing,
    reason = "near only reorders and truncates indices enumerated from cell"
)]
fn predict(cell: &[Donor<'_>], x: &[char]) -> Word {
    let mut near: Vec<_> = cell
        .iter()
        .enumerate()
        .map(|(i, donor)| (Reverse(proximity(x, &donor.row.x)), i))
        .collect();
    if near.len() > 96 {
        near.select_nth_unstable(96);
        near.truncate(96);
    }
    let mut votes = BTreeMap::<Word, f64>::new();
    for (Reverse(score), i) in near {
        let donor = &cell[i];
        let a = donor.row;
        let weight = ((score.min(120) as f64) / 9.0).exp();
        let mut choices = BTreeSet::new();
        for rule in &donor.paired {
            if let Some(y) = rule.apply(a, x) {
                choices.insert(y);
            }
        }
        // One donor, one budget: a dense neighbourhood shouldn't win
        // just because there are quadratically many ways to pair it.
        let backoff = if choices.is_empty() { 0.45 } else { 0.12 };
        if let Some(y) = donor.single.apply(a, x) {
            *votes.entry(y).or_default() += weight * backoff;
        }
        let count = choices.len();
        for y in choices {
            *votes.entry(y).or_default() += weight / count as f64;
        }
    }
    votes
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(y, _)| y)
        .unwrap_or_default()
}

/// Return one prediction per query in input order, or an empty word when
/// the requested cell has no applicable donor. Only training labels are read.
#[allow(
    clippy::indexing_slicing,
    reason = "groups retain valid cell indices and neighbours wrap modulo the nonempty group length"
)]
pub(super) fn fit(train: &[&Row], test: &[Row]) -> Vec<Word> {
    let mut cells = BTreeMap::<&str, Vec<Donor<'_>>>::new();
    for &a in train {
        cells.entry(&a.b).or_default().push(Donor {
            row: a,
            single: solo(a),
            paired: BTreeSet::new(),
        });
    }
    for cell in cells.values_mut() {
        let mut groups = BTreeMap::<_, Vec<usize>>::new();
        for (i, d) in cell.iter().enumerate() {
            groups
                .entry((d.row.x.len(), d.row.y.len()))
                .or_default()
                .push(i);
        }
        for group in groups.values_mut() {
            group.sort_by(|&i, &j| cell[i].row.x.iter().rev().cmp(cell[j].row.x.iter().rev()));
            // Local witnesses preserve suffix conditions. Distant ones
            // expose more independent variables and fewer chance literals.
            let n = group.len();
            for (k, &i) in group.iter().enumerate() {
                for step in 1..=12.min(n - 1) {
                    let offset = if n <= 13 || step <= 6 {
                        step
                    } else {
                        (step - 6) * n / 7
                    };
                    let j = group[(k + offset) % n];
                    if let Some(rule) = induce(cell[i].row, cell[j].row) {
                        cell[i].paired.insert(rule.clone());
                        cell[j].paired.insert(rule);
                    }
                }
            }
        }
    }
    test.iter()
        .map(|q| {
            cells
                .get(q.b.as_str())
                .map(|c| predict(c, &q.x))
                .unwrap_or_default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(x: &str, b: &str, y: &str) -> Row {
        Row {
            x: x.chars().collect(),
            b: b.into(),
            y: y.chars().collect(),
        }
    }

    #[test]
    fn paired_slots_can_move_and_repeat_but_literals_must_match() {
        let a = row("kat", "V", "takka");
        let b = row("ban", "V", "nabba");
        let queries = [row("sal", "V", ""), row("sil", "V", "")];
        assert_eq!(
            fit(&[&a, &b], &queries),
            [vec!['l', 'a', 's', 's', 'a'], vec![]]
        );
    }

    #[test]
    fn resizing_preserves_nonempty_copy_and_both_anchors() {
        let a = row("xabcy", "N", "zabcw");
        let queries = ["xüy", "xabcdy", "xy", "xüq", "qüy"].map(|x| row(x, "N", ""));
        assert_eq!(
            fit(&[&a], &queries),
            [
                vec!['z', 'ü', 'w'],
                vec!['z', 'a', 'b', 'c', 'd', 'w'],
                vec![],
                vec![],
                vec![]
            ]
        );
    }

    #[test]
    fn predictions_are_cell_local_and_independent_of_other_queries_and_labels() {
        let a = row("ab", "N", "ba");
        let b = row("cd", "N", "dc");
        let train = [&a, &b];
        let alone = fit(&train, &[row("pq", "N", "")]);
        assert_eq!(alone, [vec!['q', 'p']]);
        let queries = [
            row("pq", "V", ""),
            row("pq", "N", "wrong"),
            row("pq", "N", ""),
        ];
        let mut expected = vec![Word::new()];
        expected.extend_from_slice(&alone);
        expected.extend_from_slice(&alone);
        assert_eq!(fit(&train, &queries), expected);
    }
}
