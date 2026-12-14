//! Learn a weighted path of nonoverlapping span replacements. Unselected
//! characters copy through, so even an empty edit inventory predicts a word.

use super::{Row, Word};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};

const WIDTH: usize = 1 << 21;
const GLOBAL: u64 = 1;

type Edit = (usize, usize, Word);
type Counts = BTreeMap<u64, u32>;
type Inventory = BTreeMap<Word, BTreeMap<Word, Counts>>;

fn hash(value: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

fn tags(bundle: &str) -> Vec<u64> {
    let mut tags = BTreeSet::from([hash((0, bundle)), GLOBAL]);
    for tag in bundle.split([';', '(', ')']).filter(|a| !a.is_empty()) {
        tags.insert(hash((1, tag)));
    }
    tags.into_iter().collect()
}

/// Score a common subsequence with a one-point bonus for adjacent matches.
/// Traceback prefers matching, then skipping a source character, then a target.
#[allow(
    clippy::indexing_slicing,
    reason = "The DP table includes both terminal boundaries and traceback advances monotonically within them."
)]
fn edits(x: &[char], y: &[char]) -> Vec<Edit> {
    let (n, m) = (x.len(), y.len());
    let mut d = vec![vec![0; n + 1]; m + 1];
    for j in (0..m).rev() {
        for i in (0..n).rev() {
            d[j][i] = d[j + 1][i].max(d[j][i + 1]);
            if x[i] == y[j] {
                let adjacent = i + 1 < n && j + 1 < m && x[i + 1] == y[j + 1];
                d[j][i] = d[j][i].max(10 + d[j + 1][i + 1] + i32::from(adjacent));
            }
        }
    }
    let (mut i, mut j, mut a, mut b) = (0, 0, 0, 0);
    let mut out = vec![];
    while i < n && j < m {
        if x[i] == y[j] && d[j][i] >= d[j + 1][i + 1] + 10 {
            if i > a || j > b {
                out.push((a, i, y[b..j].to_vec()));
            }
            i += 1;
            j += 1;
            a = i;
            b = j;
        } else if d[j][i + 1] >= d[j + 1][i] {
            i += 1
        } else {
            j += 1
        }
    }
    if a < n || b < m {
        out.push((a, n, y[b..].to_vec()));
    }
    out
}

#[allow(
    clippy::indexing_slicing,
    reason = "edits returns spans of the supplied source word."
)]
fn inventory(train: &[&Row]) -> Inventory {
    let mut inv = Inventory::new();
    for row in train {
        for (i, j, y) in edits(&row.x, &row.y) {
            let counts = inv
                .entry(row.x[i..j].to_vec())
                .or_default()
                .entry(y)
                .or_default();
            for tag in tags(&row.b).into_iter().chain([hash((2, &row.b))]) {
                *counts.entry(tag).or_default() += 1;
            }
        }
    }
    inv
}

struct Edge {
    end: usize,
    word: Word,
    features: Vec<u32>,
    correct: bool,
}
type Lattice = Vec<Vec<Edge>>;

#[allow(
    clippy::indexing_slicing,
    reason = "Spans are enumerated within the word, contexts are clipped, and tags start with the bundle key."
)]
fn features(x: &[char], i: usize, j: usize, y: &[char], tags: &[u64]) -> Vec<u32> {
    let action = hash((&x[i..j], y));
    let operation = hash((j - i, y));
    let mut out = vec![];
    let left = |k| &x[i.saturating_sub(k)..i];
    let right = |k: usize| &x[j..(j + k).min(x.len())];
    let contexts = [
        0,
        hash((i == 0, j == x.len())),
        hash((1, left(1))),
        hash((2, right(1))),
        hash((left(1), right(1))),
        hash((3, left(2))),
        hash((4, right(2))),
        hash((5, left(3))),
        hash((6, right(3))),
        hash((i.min(4), (x.len() - j).min(4))),
        hash((7, &x[x.len().saturating_sub(3)..])),
        hash((8, &x[..3.min(x.len())])),
    ];
    // Keep duplicates and traversal order: collisions contribute repeatedly.
    for (k, c) in contexts.iter().enumerate() {
        for a in [action, operation] {
            for &t in tags {
                if k >= 5 && t != GLOBAL && t != tags[0] {
                    continue;
                }
                let h = a ^ c.rotate_left(23) ^ t.rotate_left(41);
                out.push((h as usize % WIDTH) as u32);
            }
        }
    }
    out
}

#[allow(
    clippy::indexing_slicing,
    reason = "Every edit increments GLOBAL; graph prepends the direct key to at least one ordinary tag."
)]
fn rank(counts: &Counts, tags: &[u64]) -> u64 {
    let direct = counts.get(&tags[0]).copied().unwrap_or_default();
    let count = counts[&GLOBAL];
    let similarity = tags[2..]
        .iter()
        .map(|a| u64::from(counts.get(a).copied().unwrap_or_default()))
        .sum::<u64>();
    u64::from(direct) * 1_000_000 + similarity * 100 / u64::from(count) + u64::from(count.min(100))
}

fn shortlist<'a>(options: &'a BTreeMap<Word, Counts>, keys: &[u64]) -> Vec<(u64, &'a Word)> {
    const LIMIT: usize = 8;
    let mut ranked: Vec<_> = options.iter().map(|(y, h)| (rank(h, keys), y)).collect();
    // The word is a unique secondary key, even across a tie at the cutoff.
    if ranked.len() > LIMIT {
        ranked.select_nth_unstable_by(LIMIT, |a, b| b.cmp(a));
        ranked.truncate(LIMIT);
    }
    ranked.sort_unstable_by(|a, b| b.cmp(a));
    ranked
}

/// Even nodes admit insertions and odd nodes consume characters. Training
/// retains gold replacements even when outside the top eight for a span.
#[allow(
    clippy::indexing_slicing,
    reason = "0 <= i <= j <= len, and the last insertion starts at node 2*len."
)]
fn graph(row: &Row, inv: &Inventory, training: bool) -> Lattice {
    let x = &row.x;
    let mut keys = tags(&row.b);
    keys.insert(0, hash((2, &row.b)));
    let gold = if training { edits(x, &row.y) } else { vec![] };
    // Every empty span shares its ranking. Only gold and features depend on i.
    let insertions = std::cell::OnceCell::new();
    let mut edges: Lattice = (0..=2 * x.len()).map(|_| vec![]).collect();
    for i in 0..=x.len() {
        for j in i..=x.len() {
            let Some(options) = inv.get(&x[i..j]) else {
                continue;
            };
            let replacements;
            let candidates = if i == j {
                insertions.get_or_init(|| shortlist(options, &keys))
            } else {
                replacements = shortlist(options, &keys);
                &replacements
            };
            // Traceback emits at most one edit per span. If it fell below the
            // cutoff it must follow all retained options in the original order.
            let target = gold
                .iter()
                .find(|(a, b, _)| (*a, *b) == (i, j))
                .map(|(_, _, w)| w);
            let extra = target
                .filter(|w| !candidates.iter().any(|(_, y)| y == w) && options.contains_key(*w));
            for y in candidates.iter().map(|&(_, y)| y).chain(extra) {
                let correct = target == Some(y);
                let start = 2 * i + usize::from(i != j);
                let end = if i == j { start + 1 } else { 2 * j };
                edges[start].push(Edge {
                    end,
                    word: y.clone(),
                    features: features(x, i, j, y, &keys),
                    correct,
                });
            }
        }
    }
    edges
}

/// Backward best-path DP. Copying wins ties. During training add a unit
/// margin against gold edges to expose near misses to the update.
#[allow(
    clippy::indexing_slicing,
    reason = "Edges point forward up to terminal n, feature IDs are modulo WIDTH, and choices reference their own node."
)]
fn path(graph: &[Vec<Edge>], weights: &[f32], training: bool) -> Vec<(usize, usize)> {
    let n = graph.len();
    let mut scores = vec![0.; n + 1];
    let mut best = vec![None; n];
    for i in (0..n).rev() {
        scores[i] = scores[i + 1];
        for (k, edge) in graph[i].iter().enumerate() {
            let mut score = scores[edge.end];
            for &a in &edge.features {
                score += weights[a as usize];
            }
            if training {
                score += if edge.correct { -1. } else { 1. };
            }
            if score > scores[i] {
                scores[i] = score;
                best[i] = Some(k);
            }
        }
    }
    let mut out = vec![];
    let mut i = 0;
    while i < n {
        if let Some(k) = best[i] {
            out.push((i, k));
            i = graph[i][k].end;
        } else {
            i += 1;
        }
    }
    out
}

#[allow(
    clippy::indexing_slicing,
    reason = "Order enumerates training graphs and gradient keys come from features modulo WIDTH."
)]
fn learn(graphs: &[Lattice]) -> Vec<f32> {
    let mut weights = vec![0f32; WIDTH];
    let mut avg = weights.clone();
    let mut order: Vec<_> = (0..graphs.len()).collect();
    let mut grad = HashMap::new();
    for epoch in 0..6 {
        order.sort_by_key(|i| hash((epoch, i)));
        for &a in &order {
            let graph = &graphs[a];
            let pred = path(graph, &weights, true);
            grad.clear();
            for (i, edges) in graph.iter().enumerate() {
                for (k, edge) in edges.iter().enumerate() {
                    let delta = i32::from(edge.correct) - i32::from(pred.contains(&(i, k)));
                    if delta != 0 {
                        for f in &edge.features {
                            *grad.entry(*f).or_insert(0i32) += delta;
                        }
                    }
                }
            }
            if !grad.is_empty() {
                let norm = grad.values().map(|v| v * v).sum::<i32>().max(1) as f32;
                let rate = 1. / norm.sqrt();
                for (&k, &v) in &grad {
                    weights[k as usize] += v as f32 * rate;
                }
            }
        }
        // A shared positive divisor cannot change path ranking.
        for (a, b) in avg.iter_mut().zip(&weights) {
            *a += b;
        }
    }
    avg
}

#[allow(
    clippy::indexing_slicing,
    reason = "path returns edges from this lattice in order, so halving node indices gives ordered source offsets."
)]
pub(super) fn fit(train: &[&Row], test: &[Row]) -> Vec<Word> {
    let inv = inventory(train);
    let graphs: Vec<_> = train.iter().map(|r| graph(r, &inv, true)).collect();
    let avg = learn(&graphs);
    test.iter()
        .map(|row| {
            let graph = graph(row, &inv, false);
            let mut out = vec![];
            let mut cursor = 0;
            for (i, k) in path(&graph, &avg, false) {
                let edge = &graph[i][k];
                out.extend(&row.x[cursor..i / 2]);
                out.extend(&edge.word);
                cursor = edge.end / 2;
            }
            out.extend(&row.x[cursor..]);
            out
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::template::example;
    use super::*;

    #[test]
    fn insertion_cutoff_keeps_tie_order_and_only_appends_missing_gold() {
        let options = ('a'..='k')
            .map(|c| (vec![c], Counts::from([(GLOBAL, 1)])))
            .collect();
        let inv = Inventory::from([(vec![], options)]);
        let row = example("xy", "axyk");
        for training in [false, true] {
            let graph = graph(&row, &inv, training);
            for (edges, target) in graph.iter().step_by(2).zip([Some('a'), None, Some('k')]) {
                let expected: Vec<_> = ('a'..='k')
                    .rev()
                    .enumerate()
                    .filter(|&(rank, c)| rank < 8 || (training && Some(c) == target))
                    .map(|(_, c)| (vec![c], training && Some(c) == target))
                    .collect();
                let actual: Vec<_> = edges.iter().map(|e| (e.word.clone(), e.correct)).collect();
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn separates_insertions_from_an_internal_replacement() {
        let row = example("abc", "xazcq");
        assert_eq!(
            edits(&row.x, &row.y),
            [(0, 0, vec!['x']), (1, 2, vec!['z']), (3, 3, vec!['q'])]
        );
    }
}
