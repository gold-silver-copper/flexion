//! Features of a proposed string, never of the expected answer.
//! Keep identity features sparse and separate from ordinal count features:
//! identical edits can be useful in unrelated parts of the vocabulary.

use super::{Bundle, HashMap, Lists, Op, Row, WEIGHTS, align_ops, bundle_atoms, hash, mix};

const SUPPORT_START: usize = 800;
const HASH_START: usize = 4096;
const FAMILIES: usize = 38;
const STRIDE: usize = 64;
const _: () = assert!(SUPPORT_START + FAMILIES * STRIDE <= HASH_START);

pub(super) fn rate(index: usize) -> f32 {
    if index < SUPPORT_START {
        0.14
    } else if index < HASH_START {
        0.018
    } else {
        0.036
    }
}

#[derive(Default)]
pub(super) struct Support(HashMap<u64, u32>);

impl Support {
    pub(super) fn fit<'r>(rows: impl Iterator<Item = &'r Row>) -> Self {
        let mut counts = Self::default();
        for r in rows.filter(|r| !r.unencodable) {
            let mut pattern = Pattern::default();
            pattern.extract(&r.bundle, &r.lemma, &r.form);
            for (family, key) in pattern.events {
                let count = counts.0.entry(mix(family, key)).or_default();
                *count = count.saturating_add(1);
            }
        }
        counts
    }
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }
}

#[derive(Default)]
struct Summary {
    n: usize,
    sum: usize,
    minimum: Option<usize>,
    unseen: usize,
}

#[derive(Default)]
pub(super) struct Features {
    direct: Vec<u32>,
    // A count of five should also activate the features for counts 1..4.
    // Store intervals rather than duplicating all those indices per option.
    thresholds: Vec<(u16, u16)>,
}

impl Features {
    pub(super) fn new(
        support: &Support,
        bundle: &Bundle,
        x: &str,
        y: &str,
        base: Option<&str>,
        vote: &str,
        lists: Lists<'_>,
    ) -> Self {
        let mut pattern = Pattern::default();
        pattern.confidence(bundle, x, y, base, vote, lists);
        pattern.extract(bundle, x, y);
        let mut summaries: [Summary; FAMILIES] = std::array::from_fn(|_| Summary::default());
        for (family, key) in pattern.events {
            let count = support.0.get(&mix(family, key)).copied().unwrap_or(0);
            let bucket = count.saturating_add(1).ilog2() as usize;
            if let Some(group) = summaries.get_mut(family as usize) {
                group.n += 1;
                group.sum += bucket;
                group.minimum = Some(group.minimum.map_or(bucket, |m| m.min(bucket)));
                group.unseen += usize::from(count == 0);
            }
        }
        let mut thresholds = Vec::new();
        for (family, group) in summaries.into_iter().enumerate() {
            let Some(low) = group.minimum else { continue };
            let offset = SUPPORT_START + family * STRIDE;
            for (start, value) in [
                (0, low.min(15)),
                (16, (2 * group.sum / group.n).min(31)),
                (48, group.unseen.min(15)),
            ] {
                thresholds.push(((offset + start) as u16, (offset + start + value) as u16));
            }
        }
        Self {
            direct: pattern.direct,
            thresholds,
        }
    }

    pub(super) fn visit(&self, mut f: impl FnMut(usize)) {
        for &i in &self.direct {
            f(i as usize);
        }
        for &(start, end) in &self.thresholds {
            for i in start..=end {
                f(usize::from(i));
            }
        }
    }

    pub(super) fn score(&self, weights: &[f32]) -> f32 {
        let mut score = 0.;
        self.visit(|i| score += weights.get(i).copied().unwrap_or_default());
        score
    }
}

#[derive(Default)]
struct Pattern {
    direct: Vec<u32>,
    events: Vec<(u64, u64)>,
}

fn id(template: u64, value: u64) -> u32 {
    (HASH_START + mix(template, value) as usize % (WEIGHTS - HASH_START)) as u32
}

fn text(s: &[char]) -> u64 {
    s.iter().fold(0, |h, &c| mix(h, u64::from(c)))
}

impl Pattern {
    fn confidence(
        &mut self,
        bundle: &Bundle,
        x: &str,
        y: &str,
        base: Option<&str>,
        vote: &str,
        lists: Lists<'_>,
    ) {
        let mut joint = 0u32;
        let mut flags = u32::from(base == Some(y));
        let length = (x.chars().count() + 1) as f64;
        for (direction, list) in lists.into_iter().enumerate() {
            let Some((_, hi)) = list.first() else {
                continue;
            };
            let offset = direction as u32 * 256;
            let delta = |s: i64| hi.saturating_sub(s).max(0) as f64;
            let gap = |s| {
                ((1. + 100. * delta(s) * length / hi.unsigned_abs().max(1) as f64).log2() * 2.)
                    .min(31.) as u32
            };
            let found = list.iter().enumerate().find(|(_, (s, _))| s == y);
            let rank = found.map_or(0, |(k, _)| 1 + k as u32);
            joint += rank << (3 * direction);
            flags |= u32::from(rank == 1) << (direction + 1);
            self.direct.push(offset + rank);
            if let Some((k, (_, score))) = found {
                let range = list.last().map_or(1., |(_, s)| delta(*s).max(1.));
                self.direct.extend([
                    offset + 16 + gap(*score),
                    offset + 48 + (16. * delta(*score) / range).round() as u32,
                ]);
                if k == 0 {
                    self.direct
                        .push(offset + 80 + list.get(1).map_or(31, |(_, s)| gap(*s)));
                }
            }
        }
        let b = hash(&bundle.canonical);
        self.direct.extend([
            520 + flags,
            540 + joint,
            620 + u32::from(vote == y),
            id(1, mix(b, flags.into())),
            id(2, mix(b, u64::from(vote == y))),
        ]);
    }

    // The training inventory and the candidate features share this extractor.
    // Families 0..9 cover edits and scripts, 10..17 spelling, 18..26
    // alignment history, 27..33 grammatical role, 34..37 cell spelling.
    fn extract(&mut self, bundle: &Bundle, x: &str, y: &str) {
        let b = hash(&bundle.canonical);
        let atoms: Vec<_> = bundle_atoms(bundle).iter().map(|s| hash(s)).collect();
        let src: Vec<_> = x.chars().collect();
        let dst: Vec<_> = y.chars().collect();
        let Some(ops) = align_ops(&src, &dst, None, false) else {
            return;
        };
        let (mut i, mut j) = (0usize, 0usize);
        let mut start = None;
        let mut history = [(0u64, 0u64); 3];
        let mut script = 0;
        let mut previous = None;
        let (mut edits, mut spans) = (0u32, 0u32);
        for op in ops {
            // 1 = end, 2 = epsilon. Collapse copies only on the abstract tape.
            let scalar = |c: char| u64::from(c) + 3;
            let at = src.get(i).copied().map_or(1, scalar);
            let (a, z) = match op {
                Op::Copy => (at, at),
                Op::End => (1, 1),
                Op::Del => (at, 2),
                Op::Sub(c) => (at, scalar(c)),
                Op::Ins(c) => (2, scalar(c)),
            };
            let tag = mix(a, z);
            let collapsed = if op == Op::Copy { 1 } else { tag };
            let (mut literal, mut simple) = (tag, collapsed);
            for (k, &(last, abstract_last)) in history.iter().enumerate() {
                literal = mix(last, literal);
                simple = mix(abstract_last, simple);
                let k = k as u64;
                self.events.extend([
                    (18 + k, literal),
                    (21 + k, mix(b, simple)),
                    (24 + k, mix(b, literal)),
                ]);
            }
            let [last, prior, _] = history;
            history = [(tag, collapsed), last, prior];
            if matches!(op, Op::Copy | Op::End) {
                if let Some((a, z)) = start.take() {
                    let change = Change {
                        source: &src,
                        target: &dst,
                        from: a..i,
                        to: z..j,
                    };
                    let pos = self.change(&change, b, &atoms, spans);
                    if let Some(p) = previous {
                        let pair = mix(p, pos);
                        self.events.extend([(5, pair), (6, mix(b, pair))]);
                        self.direct.extend([id(12, pair), id(13, mix(b, pair))]);
                    }
                    previous = Some(pos);
                    script = mix(script, pos);
                    spans += 1;
                }
            } else {
                edits += 1;
                start.get_or_insert((i, j));
            }
            i += usize::from(op.consumes());
            j += usize::from(matches!(op, Op::Copy | Op::Sub(_) | Op::Ins(_)));
        }
        self.events.extend([
            (27, mix(b, edits.into())),
            (7, script),
            (8, mix(b, script)),
            (9, mix(b, spans.into())),
        ]);
        self.direct.extend([
            650 + spans.min(10),
            680 + edits.min(30),
            id(31, script),
            id(32, mix(b, script)),
            id(33, mix(b, spans.into())),
        ]);
        let marked: Vec<_> = std::iter::once(1)
            .chain(dst.iter().map(|&c| u64::from(c) + 3))
            .chain([2])
            .collect();
        for n in 2..=5 {
            for window in marked.windows(n) {
                let key = window.iter().copied().fold(0, mix);
                let n = n as u64;
                self.events.extend([(8 + n, key), (32 + n, mix(b, key))]);
                if window.first() == Some(&1) || window.last() == Some(&2) {
                    self.events.push((12 + n, mix(b, key)));
                }
            }
        }
    }

    fn change(&mut self, change: &Change<'_>, b: u64, atoms: &[u64], order: u32) -> u64 {
        let src = change.source;
        let (a, i) = (change.from.start, change.from.end);
        let from = text(src.get(change.from.clone()).unwrap_or_default());
        let to = text(change.target.get(change.to.clone()).unwrap_or_default());
        let edit = mix(from, to);
        let zone = 2 * u64::from(a == 0) + u64::from(i == src.len());
        let pos = mix(zone, edit);
        let output = mix(zone, to);
        let left = a
            .checked_sub(1)
            .and_then(|k| src.get(k))
            .copied()
            .map_or(0, u64::from);
        let right = src.get(i).copied().map_or(0, u64::from);
        let l = mix(edit, left);
        let r = mix(edit, right);
        let both = mix(l, right);
        self.events.extend([
            (0, pos),
            (1, mix(b, pos)),
            (2, l),
            (3, r),
            (4, mix(b, output)),
            (30, mix(b, l)),
            (31, mix(b, r)),
            (32, both),
            (33, mix(b, both)),
        ]);
        self.direct.extend([
            id(3, pos),
            id(4, mix(b, edit)),
            id(5, l),
            id(6, r),
            id(7, mix(b, l)),
            id(8, mix(b, r)),
            id(9, mix(b, pos)),
            id(10, mix(order.into(), pos)),
            id(11, mix(b, output)),
        ]);
        for &atom in atoms {
            let role = mix(atom, pos);
            let emitted = mix(atom, output);
            self.events.extend([(28, role), (29, emitted)]);
            self.direct.extend([id(14, role), id(15, emitted)]);
        }
        for n in 2..=4 {
            let left = text(src.get(a.saturating_sub(n)..a).unwrap_or_default());
            let right = text(src.get(i..src.len().min(i + n)).unwrap_or_default());
            self.direct.extend([
                id(20 + n as u64, mix(edit, left)),
                id(25 + n as u64, mix(edit, right)),
            ]);
        }
        pos
    }
}

struct Change<'a> {
    source: &'a [char],
    target: &'a [char],
    from: std::ops::Range<usize>,
    to: std::ops::Range<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sig23::bundle;

    #[test]
    fn support_thresholds_are_monotone_and_links_require_separated_changes() {
        let cell = bundle("V;PST").unwrap();
        let mut support = Support::default();
        for (x, y, linked) in [
            ("a", "a", false),
            ("aa", "a", false),
            ("a", "é", false),
            ("ab", "xab\u{301}", true),
        ] {
            let mut pattern = Pattern::default();
            pattern.extract(&cell, x, y);
            assert_eq!(
                pattern.events.iter().any(|&(family, _)| family == 5),
                linked
            );
            for (family, key) in pattern.events {
                assert!(family < FAMILIES as u64);
                support.0.insert(mix(family, key), u32::MAX);
            }
            let mut features = Features::new(&support, &cell, x, y, None, y, [&[], &[]]);
            features.visit(|i| assert!(i < WEIGHTS));
            let upper = features.thresholds.clone();
            features = Features::new(&Support::default(), &cell, x, y, None, y, [&[], &[]]);
            assert_eq!(upper.len(), features.thresholds.len());
            for ((lo, a), (start, b)) in features.thresholds.into_iter().zip(upper) {
                assert_eq!(lo, start);
                // The last bucket counts unseen events; it moves in reverse.
                if (usize::from(lo) - SUPPORT_START) % STRIDE == 48 {
                    assert!(a > b);
                } else {
                    assert!(a < b);
                }
            }
        }
    }
}
