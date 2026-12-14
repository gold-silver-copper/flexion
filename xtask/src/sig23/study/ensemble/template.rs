//! Vote for affix replacements around the longest shared contiguous stem.

use super::{Row, Word};
use std::collections::BTreeMap;

fn common(x: &[char], y: &[char]) -> usize {
    x.iter().zip(y).take_while(|(a, b)| a == b).count()
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Edit<'a> {
    left: &'a [char],
    right: &'a [char],
    prefix: &'a [char],
    suffix: &'a [char],
}

pub(super) struct Pattern<'a> {
    source: &'a [char],
    pub(super) edit: Edit<'a>,
}

impl<'a> Pattern<'a> {
    pub(super) fn learn(row: &'a Row) -> Option<Self> {
        let (x, y) = (&row.x, &row.y);
        let mut longest = 0;
        let mut best = None;
        // Strict improvement keeps the earliest source, then target, on ties.
        for i in 0..x.len() {
            let (left, rest) = x.split_at(i);
            for j in 0..y.len() {
                let (prefix, tail) = y.split_at(j);
                let n = common(rest, tail);
                if n > longest {
                    longest = n;
                    best = Some(Self {
                        source: x,
                        edit: Edit {
                            left,
                            right: rest.split_at(n).1,
                            prefix,
                            suffix: tail.split_at(n).1,
                        },
                    });
                }
            }
        }
        best
    }

    pub(super) fn vote(&self, x: &[char]) -> Option<(Word, usize)> {
        let Edit {
            left,
            right,
            prefix,
            suffix,
        } = self.edit;
        let stem = x.strip_prefix(left)?.strip_suffix(right)?;
        if stem.is_empty() {
            return None;
        }
        let z = self.source;
        let l = common(x, z);
        let r = x
            .iter()
            .rev()
            .zip(z.iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        let bigrams = x
            .windows(2)
            .filter(|p| z.windows(2).any(|u| u == *p))
            .count();
        let weight =
            (1 + 2 * r.min(6) + l.min(5) + bigrams.min(6) + usize::from(x.len() == z.len())).pow(4);
        Some(([prefix, stem, suffix].concat(), weight))
    }
}

pub(super) fn fit(train: &[&Row], test: &[Row]) -> Vec<Word> {
    let mut dict = BTreeMap::new();
    for &row in train {
        if let Some(pattern) = Pattern::learn(row) {
            dict.entry(&row.b).or_insert_with(Vec::new).push(pattern);
        }
    }
    test.iter()
        .map(|q| {
            let mut votes = BTreeMap::new();
            for pattern in dict.get(&q.b).into_iter().flatten() {
                if let Some((word, weight)) = pattern.vote(&q.x) {
                    *votes.entry(word).or_insert(0usize) += weight;
                }
            }
            // Ordered iteration and last maximum break ties toward the larger word.
            votes
                .into_iter()
                .max_by_key(|(_, v)| *v)
                .map(|(w, _)| w)
                .unwrap_or_default()
        })
        .collect()
}

#[cfg(test)]
pub(super) fn example(x: &str, y: &str) -> Row {
    Row {
        x: x.chars().collect(),
        b: "N;PL".into(),
        y: y.chars().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_both_affixes_only_around_a_nonempty_stem() {
        let train = example("xabcy", "zabcw");
        let pred = fit(&[&train], &[example("xüy", ""), example("xy", "")]);
        assert_eq!(pred, [vec!['z', 'ü', 'w'], vec![]]);
    }
}
