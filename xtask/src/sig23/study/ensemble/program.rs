//! Classify two reusable edit programs rather than memorizing the whole output.
//! Each program copies arbitrary stretches between guarded replacements. Separate
//! edge classifiers let productive prefixes and suffixes combine across donors.
//!
//! Only training rows supply alignments, program counts and the feature
//! vocabulary. Predictions use averaged large-margin weights, not earlier
//! predictions. Class IDs and tie breaks follow first training observation.

use super::{Row, Word};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Clone, Hash, Eq, PartialEq)]
struct Edit {
    gap: usize, // distance from the nearer word edge, measured on the input
    old: Word,
    new: Word,
}
type Program = Vec<Edit>;

// Maximum reward monotone copies, with extra credit for continuing a run.
// The two states distinguish ending in a match from the best unrestricted path.
#[allow(
    clippy::indexing_slicing,
    reason = "Positive DP coordinates have left, upper and diagonal neighbors. Monotone copy positions bound the edit slices; the side bit indexes a pair."
)]
fn programs(x: &[char], y: &[char]) -> [Program; 2] {
    let w = y.len() + 1;
    let mut dp = vec![(0i32, -100i32); (x.len() + 1) * w];
    for i in 1..=x.len() {
        for j in 1..w {
            let k = i * w + j;
            let prev = dp[k - w - 1];
            let m = if x[i - 1] == y[j - 1] {
                5 + prev.0.max(prev.1 + 3)
            } else {
                -100
            };
            dp[k] = (m.max(dp[k - w].0).max(dp[k - 1].0), m);
        }
    }
    let (mut i, mut j) = (x.len(), y.len());
    let mut copies = vec![(i, j)];
    let mut run = false;
    while i > 0 && j > 0 {
        let k = i * w + j;
        if run || dp[k].0 == dp[k].1 {
            let prev = dp[k - w - 1];
            run = prev.1 + 3 >= prev.0;
            i -= 1;
            j -= 1;
            copies.push((i, j));
        } else if dp[k - 1].0 == dp[k].0 {
            j -= 1;
        } else {
            i -= 1;
        }
    }
    let mut out = [vec![], vec![]];
    let (mut a, mut b) = (0, 0);
    for (i, j) in copies.into_iter().rev() {
        if a != i || b != j {
            let right = x.len() - i;
            out[usize::from(right <= a)].push(Edit {
                gap: a.min(right),
                old: x[a..i].to_vec(),
                new: y[b..j].to_vec(),
            });
        }
        (a, b) = (i + 1, j + 1);
    }
    out
}

// Require the same nearest-edge assignment when transferring to a new length.
// The cursor separately rejects overlapping edits when combining halves.
fn apply(
    p: &Program,
    side: usize,
    x: &[char],
    mut dst: Option<&mut Word>,
    mut cursor: usize,
) -> Option<usize> {
    for e in p {
        let other = x.len().checked_sub(e.gap + e.old.len())?;
        let start = if side == 0 { e.gap } else { other };
        let end = start + e.old.len();
        if usize::from(x.len() - end <= start) != side
            || start < cursor
            || x.get(start..end)? != e.old
        {
            return None;
        }
        if let Some(y) = dst.as_deref_mut() {
            y.extend_from_slice(x.get(cursor..start)?);
            y.extend_from_slice(&e.new);
        }
        cursor = end;
    }
    Some(cursor)
}

fn id(t: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

// Semicolons inside an argument list belong to the enclosing grammatical atom.
fn atoms(b: &str) -> Vec<&str> {
    let mut depth = 0;
    b.split(|c| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => (),
        }
        c == ';' && depth == 0
    })
    .collect()
}

// A weighted sparse input map. Full-cell edge conjunctions specialize shared
// spelling effects, while atom conjunctions pool evidence in sparse cells.
#[allow(
    clippy::indexing_slicing,
    reason = "Both edge widths run from one through at most the word length."
)]
fn features(row: &Row, mut emit: impl FnMut(u64, f32)) {
    let x = &row.x;
    let b = id((0, &row.b));
    let tags: Vec<_> = atoms(&row.b).into_iter().map(|a| id((1, a))).collect();
    emit(id(0), 0.4);
    emit(b, 2.0);
    for &t in &tags {
        emit(t, 0.6);
    }
    let mut add = |f: u64, scale: f32, cross: bool| {
        emit(f, scale);
        emit(id((b, f)), scale * 0.85);
        if cross {
            for &t in &tags {
                emit(id((t, f)), scale * 0.25);
            }
        }
    };
    add(id((2, x.len())), 0.42, false);
    for n in 1..=x.len().min(7) {
        let weight = if n <= 4 { 1.0 } else { 0.55 };
        add(id((3, &x[..n])), weight, n <= 4);
        add(id((4, &x[x.len() - n..])), weight, n <= 4);
        if n > 1 {
            add(id((5, n, x[n - 1])), 0.48, false);
            add(id((6, n, x[x.len() - n])), 0.48, false);
        }
    }
    for n in 1..=x.len().min(2) {
        add(id((7, &x[..n], &x[x.len() - n..])), 0.65, true);
    }
    let mut grams = Vec::new();
    for n in 1..=3 {
        grams.extend(x.windows(n).map(|s| id((8, s))));
    }
    grams.sort_unstable();
    grams.dedup();
    for f in grams {
        add(f, 0.32, false);
    }
}

type Input = Vec<(usize, f32)>;
#[derive(Default)]
struct Weight {
    class: usize,
    value: f32,
    sum: f32,
}

// Sparse transposed weights: one pass over the active spelling features
// accumulates scores for all classes, even with many rare irregular programs.
#[allow(
    clippy::indexing_slicing,
    reason = "Feature IDs index the shared vocabulary. The entry position was found in this vector or just appended to it."
)]
fn update(weights: &mut [Vec<Weight>], input: &Input, class: usize, step: f32, remaining: f32) {
    for &(f, scale) in input {
        let entries = &mut weights[f];
        let pos = entries
            .iter()
            .position(|w| w.class == class)
            .unwrap_or_else(|| {
                entries.push(Weight {
                    class,
                    ..Default::default()
                });
                entries.len() - 1
            });
        let delta = step * scale;
        entries[pos].value += delta;
        entries[pos].sum += remaining * delta;
    }
}

// Each side has its own vocabulary. Train only on rows where at least two
// programs pass the input guards: the others have no competing label.
#[allow(
    clippy::indexing_slicing,
    reason = "The side bit indexes a pair; row IDs index parallel inputs and candidates, and only training IDs index gold. Feature and class IDs come from the same dense tables they index."
)]
fn side_fit(
    rows: &[&Row],
    inputs: &[Input],
    nf: usize,
    labels: &[[Program; 2]],
    side: usize,
) -> Vec<Program> {
    let mut classes = Vec::new();
    let mut ids = HashMap::new();
    let mut cells = HashMap::<&str, Vec<(usize, usize)>>::new();
    let mut gold = Vec::new();
    for (r, pair) in rows.iter().zip(labels) {
        let p = &pair[side];
        let c = *ids.entry(p).or_insert_with(|| {
            classes.push(p);
            classes.len() - 1
        });
        gold.push(c);
        let cell = cells.entry(&r.b).or_default();
        if let Some((_, count)) = cell.iter_mut().find(|(k, _)| *k == c) {
            *count += 1;
        } else {
            cell.push((c, 1));
        }
    }
    let candidates: Vec<Vec<_>> = rows
        .iter()
        .map(|r| {
            let mut options = Vec::new();
            if let Some(cell) = cells.get(r.b.as_str()) {
                for &(c, n) in cell {
                    if apply(classes[c], side, &r.x, None, 0).is_some() {
                        options.push((c, 0.18 * (n as f32).ln()));
                    }
                }
            }
            // Back off to other cells only if none of this cell's programs
            // apply. Sort before floating-point accumulation, not just after.
            if options.is_empty() {
                let t = atoms(&r.b);
                let mut counts = vec![0.0f32; classes.len()];
                let mut cells: Vec<_> = cells.iter().collect();
                cells.sort_unstable_by_key(|(b, _)| **b);
                for (b, cell) in cells {
                    let u = atoms(b);
                    let shared = t.iter().filter(|a| u.contains(a)).count();
                    let distance = t.len() + u.len() - 2 * shared;
                    let factor = 0.15f32.powi(distance as i32);
                    for &(c, n) in cell {
                        counts[c] += factor * n as f32;
                    }
                }
                for (c, n) in counts.into_iter().enumerate() {
                    if n > 0.0 && apply(classes[c], side, &r.x, None, 0).is_some() {
                        options.push((c, 0.35 * n.ln()));
                    }
                }
            }
            options
        })
        .collect();
    let mut weights: Vec<Vec<Weight>> = (0..nf).map(|_| vec![]).collect();
    let mut scores = vec![0.0f32; classes.len()];
    let mut order: Vec<_> = (0..gold.len())
        .filter(|&i| candidates[i].len() > 1)
        .collect();
    let mut seed = 13u64;
    let mut result = Vec::new();
    const PASSES: usize = 8;
    let steps = PASSES * order.len();
    let mut left = steps;
    for pass in 0..=PASSES {
        let predict = pass == PASSES;
        if predict {
            order = (gold.len()..rows.len()).collect();
        } else {
            for i in (1..order.len()).rev() {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                order.swap(i, (seed >> 32) as usize % (i + 1));
            }
        }
        for &i in &order {
            let opts = &candidates[i];
            for &(c, prior) in opts {
                scores[c] = prior;
            }
            let mut norm = 0.0;
            for &(f, scale) in &inputs[i] {
                norm += scale * scale;
                for w in &weights[f] {
                    scores[w.class] += scale * if predict { w.sum } else { w.value };
                }
            }
            let mut best = None;
            for &(c, _) in opts {
                if (predict || c != gold[i]) && best.is_none_or(|k| scores[c] > scores[k]) {
                    best = Some(c);
                }
            }
            if predict {
                result.push(best.map(|c| classes[c].clone()).unwrap_or_default());
            } else if let Some(wrong) = best {
                let target = gold[i];
                let loss = 1.0 + scores[wrong] - scores[target];
                if loss > 0.0 && norm > 0.0 {
                    let step = (loss / (2.0 * norm)).min(0.08);
                    // This delta contributes to every subsequent iterate,
                    // including this one. Accumulate its mean contribution now.
                    let remaining = left as f32 / steps as f32;
                    update(&mut weights, &inputs[i], target, step, remaining);
                    update(&mut weights, &inputs[i], wrong, -step, remaining);
                }
                left -= 1;
            }
        }
    }
    result
}

/// Generate in query order. An unsupported side copies unchanged; conflicting
/// edits abstain. Query labels are never inspected, even when supplied.
#[allow(
    clippy::indexing_slicing,
    reason = "Feature IDs are assigned by appending to counts; apply returns only input offsets within the same word."
)]
pub(super) fn fit(train: &[&Row], test: &[Row]) -> Vec<Word> {
    if train.is_empty() {
        return vec![vec![]; test.len()];
    }
    let rows: Vec<_> = train.iter().copied().chain(test).collect();
    let labels: Vec<_> = train.iter().map(|r| programs(&r.x, &r.y)).collect();
    let mut index = HashMap::new();
    let mut counts = Vec::new();
    let mut inputs = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let mut input = vec![];
        features(r, |key, scale| {
            if i < train.len() {
                let f = *index.entry(key).or_insert_with(|| {
                    counts.push(0);
                    counts.len() - 1
                });
                counts[f] += 1;
                input.push((f, scale));
            } else if let Some(&f) = index.get(&key) {
                input.push((f, scale));
            }
        });
        inputs.push(input);
    }
    for input in &mut inputs {
        input.retain(|&(f, _)| counts[f] > 1);
    }
    let left = side_fit(&rows, &inputs, counts.len(), &labels, 0);
    let right = side_fit(&rows, &inputs, counts.len(), &labels, 1);
    test.iter()
        .zip(left)
        .zip(right)
        .map(|((r, l), p)| {
            let mut y = vec![];
            let end = apply(&l, 0, &r.x, Some(&mut y), 0)
                .and_then(|i| apply(&p, 1, &r.x, Some(&mut y), i));
            match end {
                Some(i) => {
                    y.extend_from_slice(&r.x[i..]);
                    y
                }
                None => vec![],
            }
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
    fn paired_programs_reconstruct_the_training_pair() {
        // Include empty sides, repeated letters, a midpoint tie, non-ASCII
        // scalars and separated edits that require intervening copies.
        let words: Vec<Word> = ["", "a", "aa", "ab", "ba", "ababa", "ébaλa", "λabaaé"]
            .iter()
            .map(|w| w.chars().collect())
            .collect();
        for x in &words {
            for y in &words {
                let [left, right] = programs(x, y);
                let mut output = Word::new();
                let tail = apply(&left, 0, x, Some(&mut output), 0)
                    .and_then(|i| apply(&right, 1, x, Some(&mut output), i))
                    .and_then(|i| x.get(i..));
                assert!(tail.is_some(), "{x:?} -> {y:?}");
                if let Some(tail) = tail {
                    output.extend_from_slice(tail);
                }
                assert_eq!(&output, y, "source {x:?}");
            }
        }
    }

    #[test]
    fn guards_reject_mismatches_and_overlapping_halves() {
        let x = ['a', 'b', 'c'];
        let [left, _] = programs(&x, &['c']);
        let [_, right] = programs(&x, &['a']);
        assert!(apply(&left, 0, &['a', 'd', 'c'], None, 0).is_none());
        assert!(apply(&right, 1, &x, None, 0).is_some());
        let cursor = apply(&left, 0, &x, None, 0);
        assert!(cursor.is_some());
        assert!(cursor.and_then(|i| apply(&right, 1, &x, None, i)).is_none());
    }

    #[test]
    fn predictions_ignore_query_labels_and_batch_composition() {
        let cell = "N;PL";
        let rows = [
            row("kit", cell, "kits"),
            row("rat", cell, "rats"),
            row("fox", cell, "foxes"),
            row("box", cell, "boxes"),
        ];
        let train: Vec<_> = rows.iter().collect();
        let queries = [
            row("bat", cell, ""),
            row("ox", cell, ""),
            row("kit", "N;DU", ""),
        ];
        let single: Vec<_> = queries
            .iter()
            .flat_map(|q| fit(&train, std::slice::from_ref(q)))
            .collect();
        assert_eq!(single.len(), queries.len());
        assert!(
            single
                .iter()
                .zip(&queries)
                .all(|(y, q)| y.starts_with(&q.x) && y.len() > q.x.len())
        );
        let batch = queries
            .iter()
            .rev()
            .chain(queries.iter())
            .map(|q| Row {
                x: q.x.clone(),
                b: q.b.clone(),
                y: vec!['!'],
            })
            .collect::<Vec<_>>();
        let expected = single
            .iter()
            .rev()
            .chain(&single)
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(fit(&train, &batch), expected);
        assert_eq!(fit(&[], &batch), vec![Word::new(); batch.len()]);
    }
}
