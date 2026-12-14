//! Learn prefix, stem and suffix edits independently so a request can combine
//! changes never seen together. Minimal contrasts within training paradigms
//! bias each site's trees toward the grammatical atoms that change that site.
//! Only grammar and spelling are observed for a new lemma.

use super::{Row, Word};
use std::collections::HashMap;

/// An edit anchored at the nearer edge of the source word. An empty `old`
/// inserts at the anchor; an empty `new` deletes the matched span.
#[derive(Clone, Eq, PartialEq, Hash)]
struct Edit {
    right: bool,
    offset: usize,
    old: Word,
    new: Word,
}
type Rule = Vec<Edit>;

/// Recover the gaps between adjacent copied runs. The terminal gap owns
/// whole-word replacements, including those with no copies at all.
#[allow(
    clippy::indexing_slicing,
    reason = "Both DP axes include zero; traceback visits strictly decreasing copy positions and partitions the two words into gaps."
)]
fn align(x: &[char], y: &[char]) -> [Rule; 3] {
    // Reward runs as well as copies. This avoids explaining an affix using
    // incidental scattered copies when the stem is available intact.
    let w = y.len() + 1;
    let mut best = vec![0; (x.len() + 1) * w];
    let mut run = vec![0; best.len()];
    for i in 1..=x.len() {
        for j in 1..=y.len() {
            let p = i * w + j;
            if x[i - 1] == y[j - 1] {
                run[p] =
                    4 + best[p - w - 1].max(run[p - w - 1] + 2 * i32::from(run[p - w - 1] > 0));
            }
            best[p] = run[p].max(best[p - w]).max(best[p - 1]);
        }
    }
    let (mut i, mut j) = (x.len(), y.len());
    let mut copies = Vec::new();
    let mut extending = false;
    while i > 0 && j > 0 {
        let p = i * w + j;
        if extending || (run[p] > 0 && run[p] == best[p]) {
            i -= 1;
            j -= 1;
            copies.push((i, j));
            extending = run[p - w - 1] > 0 && run[p] == run[p - w - 1] + 6;
        } else if best[p] == best[p - 1] {
            j -= 1;
        } else {
            i -= 1;
        }
    }
    let mut parts: [Rule; 3] = Default::default();
    let (mut a, mut b) = (0, 0);
    for (i, j) in copies.into_iter().rev().chain([(x.len(), y.len())]) {
        if i != a || j != b {
            let site = if i == x.len() {
                2
            } else if a == 0 {
                0
            } else {
                1
            };
            let right = site == 2 || (site == 1 && x.len() - i < a);
            parts[site].push(Edit {
                right,
                offset: if right { x.len() - i } else { a },
                old: x[a..i].to_vec(),
                new: y[b..j].to_vec(),
            });
        }
        a = i + 1;
        b = j + 1;
    }
    parts
}

/// Compose in source coordinates. Individually legal edits can overlap on
/// a shorter lemma; reject the combination rather than silently clipping it.
fn apply(x: &[char], rules: &[&Rule]) -> Option<Word> {
    let mut y = Vec::new();
    let mut pos = 0;
    for edit in rules.iter().flat_map(|r| r.iter()) {
        let at = if edit.right {
            x.len().checked_sub(edit.offset + edit.old.len())?
        } else {
            edit.offset
        };
        y.extend_from_slice(x.get(pos..at)?);
        pos = at + edit.old.len();
        if x.get(at..pos)? != edit.old {
            return None;
        }
        y.extend_from_slice(&edit.new);
    }
    y.extend_from_slice(x.get(pos..)?);
    Some(y)
}

#[derive(Hash, Eq, PartialEq)]
enum Cue {
    Atom(String),
    Cell(String),
    Letter(bool, usize, char),
    Edge(bool, Word),
    Pair(char, char),
    Size(usize),
}

/// Retain the full cell alongside atoms qualified by their path. For example,
/// NOM(PL) and ACC(PL) should not share a number cue.
#[allow(
    clippy::indexing_slicing,
    reason = "Atom boundaries are UTF-8 character indices or follow ASCII delimiters. Edge indices enumerate the word and pair windows have length two."
)]
fn cues(row: &Row, vocab: &mut HashMap<Cue, usize>) -> Vec<usize> {
    let mut ids = vec![];
    let mut push = |key| {
        let id = vocab.len();
        ids.push(*vocab.entry(key).or_insert(id));
    };
    push(Cue::Cell(row.b.clone()));
    let mut path = String::new();
    let mut start = 0;
    for (i, c) in row.b.char_indices().chain([(row.b.len(), ';')]) {
        if matches!(c, ';' | '(' | ')') {
            if start < i {
                let name = format!("{}{}", path, &row.b[start..i]);
                push(Cue::Atom(name.clone()));
                if c == '(' {
                    path = name + "/";
                }
            }
            if c == ')' {
                path.pop();
                path.truncate(path.rfind('/').map_or(0, |n| n + 1));
            }
            start = i + 1;
        }
    }
    for right in [false, true] {
        let mut x = row.x.clone();
        if right {
            x.reverse();
        }
        for (i, &c) in x.iter().take(7).enumerate() {
            push(Cue::Letter(right, i, c));
            if (1..5).contains(&i) {
                push(Cue::Edge(right, x[..=i].to_vec()));
            }
        }
    }
    for p in row.x.windows(2) {
        push(Cue::Pair(p[0], p[1]));
    }
    push(Cue::Size(row.x.len()));
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// A minimal pair changes one or two atom bits (e.g. SG -> PL). A rate
/// near zero is evidence against splitting on an accidental correlate.
/// Compare at most 80 successors per row and shrink sparse rates toward
/// a neutral multiplier of one.
#[allow(
    clippy::indexing_slicing,
    reason = "Group indices enumerate training rows, atom IDs index the shared vocabulary and at most three differences are collected."
)]
fn contrasts(groups: &[Vec<usize>], atoms: &[Vec<usize>], labels: &[usize], n: usize) -> Vec<f32> {
    let mut total = vec![0u32; n];
    let mut change = vec![0u32; n];
    for group in groups {
        for (p, &i) in group.iter().enumerate() {
            for &j in group.iter().skip(p + 1).take(80) {
                let a = &atoms[i];
                let b = &atoms[j];
                let mut delta = [0; 3];
                let differences = a
                    .iter()
                    .filter(|v| !b.contains(v))
                    .chain(b.iter().filter(|v| !a.contains(v)))
                    .copied();
                let mut used = 0;
                for (k, id) in differences.take(3).enumerate() {
                    delta[k] = id;
                    used = k + 1;
                }
                if used <= 2 {
                    for &id in &delta[..used] {
                        total[id] += 1;
                        change[id] += u32::from(labels[i] != labels[j]);
                    }
                }
            }
        }
    }
    total
        .iter()
        .zip(change)
        .map(|(&t, d)| 1.0 + (0.42 * d as f32 - 0.23 * t as f32) / (t as f32 + 12.0))
        .collect()
}

#[derive(Default, Clone, Copy)]
struct Count {
    n: usize,
    last: usize,
    same: usize,
    joint: f32,
}
struct Forest<'a> {
    rows: &'a [Vec<usize>],
    labels: &'a [usize],
    weights: Vec<f32>,
    counts: Vec<Count>,
    mass: &'a [f32],
    seed: u64,
    votes: Vec<Vec<(usize, f32)>>,
}

impl Forest<'_> {
    /// Preserve label order in each child. Then the nonzero counts in the
    /// feature × label table can be streamed, not allocated or hashed.
    #[allow(
        clippy::indexing_slicing,
        reason = "Partitions preserve row IDs and vocabulary IDs. Each row has unique cues, so before counting a hit same < size <= training length, the final mass index."
    )]
    fn grow(&mut self, train: Vec<usize>, test: Vec<usize>, depth: usize) {
        if test.is_empty() {
            return;
        }
        let n = train.len();
        let mut split = None;
        if depth < 36 && n > 1 && self.labels[train[0]] != self.labels[train[n - 1]] {
            let mut touched = vec![];
            let mut end = 0;
            let mut size = 0;
            for (start, &i) in train.iter().enumerate() {
                let label = self.labels[i];
                if start == end {
                    while end < n && self.labels[train[end]] == label {
                        end += 1;
                    }
                    size = end - start;
                }
                for &id in &self.rows[i] {
                    let c = &mut self.counts[id];
                    if c.n == 0 {
                        touched.push(id);
                    }
                    if c.last != label {
                        c.last = label;
                        c.same = 0;
                    }
                    c.n += 1;
                    // Move this example from absent to present in the current
                    // label block. mass[k] = k ln k; the increments telescope.
                    c.joint += self.mass[c.same + 1] - self.mass[c.same]
                        + self.mass[size - c.same - 1]
                        - self.mass[size - c.same];
                    c.same += 1;
                }
            }
            // Information gain across both branches, randomized per node.
            let mut high = 0.;
            for id in touched {
                let c = std::mem::take(&mut self.counts[id]);
                if c.n == n {
                    continue;
                }
                let gain = self.mass[n] - self.mass[n - c.n] - self.mass[c.n] + c.joint;
                self.seed = self
                    .seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                let noise = (self.seed >> 40) as f32 / 16_777_216.;
                let score = gain * self.weights[id] * (0.38 + noise);
                if score > high {
                    high = score;
                    split = Some(id);
                }
            }
        }
        if let Some(id) = split {
            let has = |i: &usize| self.rows[*i].binary_search(&id).is_ok();
            let (a, b) = train.into_iter().partition(has);
            let (x, y) = test.into_iter().partition(has);
            // Derive both child streams from the parent: pruning a branch
            // with no queries must not change the other branch's predictions.
            let seed = self.seed;
            self.grow(a, x, depth + 1);
            self.seed = seed ^ 0x9e37_79b9_7f4a_7c15;
            self.grow(b, y, depth + 1);
        } else {
            for i in test {
                let votes = &mut self.votes[i - self.labels.len()];
                let mut j = 0;
                while j < n {
                    let label = self.labels[train[j]];
                    let start = j;
                    while j < n && self.labels[train[j]] == label {
                        j += 1;
                    }
                    votes.push((label, (j - start) as f32 / (n as f32 + 0.6)));
                }
            }
        }
    }
}

/// Return one prediction per query in input order. Within each site, sum
/// leaf votes across trees and choose the strongest applicable rule (ties
/// prefer first observation). Missing site evidence means copy; incompatible
/// sites or an empty training set yield an empty word.
#[allow(
    clippy::indexing_slicing,
    reason = "IDs are allocated alongside vocabulary, group and rule slots. Votes use these rule IDs, and exactly three sites are fitted per query."
)]
pub(super) fn fit(train: &[&Row], test: &[Row]) -> Vec<Word> {
    if train.is_empty() {
        return vec![vec![]; test.len()];
    }
    let mut vocab = HashMap::new();
    let rows: Vec<_> = train
        .iter()
        .copied()
        .chain(test)
        .map(|r| cues(r, &mut vocab))
        .collect();
    let mut grammatical = vec![false; vocab.len()];
    for (cue, &i) in &vocab {
        grammatical[i] = matches!(cue, Cue::Atom(_));
    }
    let atoms: Vec<Vec<_>> = rows
        .iter()
        .take(train.len())
        .map(|r| r.iter().copied().filter(|&id| grammatical[id]).collect())
        .collect();
    let mut groups = vec![];
    let mut keys = HashMap::new();
    let mut scripts = vec![];
    for (i, r) in train.iter().enumerate() {
        let id = *keys.entry(&r.x).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[id].push(i);
        scripts.push(align(&r.x, &r.y));
    }
    let mass: Vec<_> = (0..=train.len())
        .map(|i| i as f32 * (i.max(1) as f32).ln())
        .collect();
    let mut result: Vec<Vec<Rule>> = vec![Vec::new(); test.len()];
    for site in [0, 1, 2] {
        let mut rules = vec![];
        let mut ids = HashMap::new();
        let labels: Vec<_> = scripts
            .iter()
            .map(|s| {
                *ids.entry(&s[site]).or_insert_with(|| {
                    rules.push(&s[site]);
                    rules.len() - 1
                })
            })
            .collect();
        let mut forest = Forest {
            rows: &rows,
            labels: &labels,
            weights: contrasts(&groups, &atoms, &labels, vocab.len()),
            counts: vec![Count::default(); vocab.len()],
            mass: &mass,
            seed: 112_358,
            votes: vec![vec![]; test.len()],
        };
        let mut order: Vec<_> = (0..train.len()).collect();
        order.sort_by_key(|&i| labels[i]);
        for tree in 0..20 {
            forest.seed = 112_358 + tree;
            forest.grow(order.clone(), (train.len()..rows.len()).collect(), 0);
        }
        for ((r, parts), mut votes) in test.iter().zip(&mut result).zip(forest.votes) {
            votes.sort_unstable_by_key(|v| v.0);
            let mut best = 0.;
            let mut rule = None;
            let mut start = 0;
            while start < votes.len() {
                let id = votes[start].0;
                let mut sum = 0.;
                while start < votes.len() && votes[start].0 == id {
                    sum += votes[start].1;
                    start += 1;
                }
                if sum > best && apply(&r.x, &[rules[id]]).is_some() {
                    best = sum;
                    rule = Some(rules[id]);
                }
            }
            parts.push(rule.cloned().unwrap_or_default());
        }
    }
    test.iter()
        .zip(result)
        .map(|(r, p)| apply(&r.x, &[&p[0], &p[1], &p[2]]).unwrap_or_default())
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
    fn alignment_reconstructs_the_target() {
        let words = ["", "a", "aa", "aba", "äβ字", "preäγ字s", "ababab"]
            .map(|s| s.chars().collect::<Word>());
        for x in &words {
            for y in &words {
                let parts = align(x, y);
                assert_eq!(apply(x, &parts.each_ref()).as_ref(), Some(y));
            }
        }
    }

    #[test]
    fn incompatible_sites_abstain_even_if_both_edits_match() {
        let [prefix, _, _] = align(&['a', 'x'], &['x']);
        let [_, _, suffix] = align(&['x', 'a'], &['x']);
        assert!(apply(&['a'], &[&prefix]).is_some());
        assert!(apply(&['a'], &[&suffix]).is_some());
        assert!(apply(&['a'], &[&prefix, &suffix]).is_none());
    }

    #[test]
    fn only_within_lemma_minimal_pairs_reweight_atoms() {
        // 3 and 4 occur only in differences too large to count. The last
        // row differs by a single atom from the first, but on another lemma.
        let atoms = vec![vec![0], vec![1], vec![0, 2], vec![3, 4], vec![0, 5]];
        let groups = vec![vec![0, 1, 2, 3], vec![4]];
        let labels = [0, 1, 0, 1, 1];
        let weights = contrasts(&groups, &atoms, &labels, 6);
        let baseline = contrasts(&[], &atoms, &labels, 6);
        assert!(weights.iter().take(2).zip(&baseline).all(|(a, b)| a > b));
        assert!(weights.get(2) < baseline.get(2));
        assert_eq!(weights.get(3..), baseline.get(3..));
    }

    #[test]
    fn predictions_ignore_batch_order_other_queries_and_query_targets() {
        let examples = [
            row("tap", "V;SG;PRS", "tap"),
            row("tap", "V;PL;PRS", "taps"),
            row("tap", "V;SG;PST", "utap"),
            row("tap", "V;PL;PST", "utaps"),
            row("rim", "V;SG;PRS", "rim"),
            row("rim", "V;PL;PRS", "rimi"),
            row("rim", "V;SG;PST", "arim"),
            row("rim", "V;PL;PST", "arimi"),
        ];
        let train = examples.each_ref();
        let mut queries = [
            row("lap", "V;PL;PST", ""),
            row("dim", "V;SG;PRS", ""),
            row("ñ", "N;ACC(PL)", ""),
            row("lap", "V;PL;PRS", ""),
        ];
        let mut batch = fit(&train, &queries);
        let solo: Vec<_> = queries
            .iter()
            .flat_map(|q| fit(&train, std::slice::from_ref(q)))
            .collect();
        assert_eq!(batch, solo);
        assert_eq!(batch.len(), queries.len());
        assert!(batch.iter().all(|w| !w.is_empty()));
        assert!(batch.iter().zip(&queries).any(|(w, q)| w != &q.x));
        queries.reverse();
        batch.reverse();
        for q in &mut queries {
            q.y = vec!['!'];
        }
        assert_eq!(fit(&train, &queries), batch);
        assert_eq!(fit(&[], &queries), vec![Word::new(); queries.len()]);
    }
}
