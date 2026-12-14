//! Transport inflection through other cells. A path consists of two separately
//! estimated transformations: lemma -> synthetic pivot, pivot -> requested cell.
//! The second leg is learned only from attested within-lemma pairs. Pool it
//! across contexts by the *difference* of the two bundles, not their names.

use super::{Row, Word};
use std::collections::HashMap;

/// A gap replaces literal material; intervening copied spans are variables.
/// Internal gaps may slide to accommodate a longer or shorter stem.
struct Gap {
    left: usize,
    right: usize,
    old: Word,
    new: Word,
}
type Map = Vec<Gap>;

/// Align the words by rewarding each copy and giving adjacent copies an
/// extra bonus. Each DP cell stores the best score and the best score for
/// a run of copies ending at that cell. Trace back the intervening gaps.
#[allow(
    clippy::indexing_slicing,
    reason = "Both DP axes include zero. Traceback decreases both coordinates between copies, so gaps lie within the original words."
)]
fn induce(x: &[char], y: &[char]) -> Map {
    let w = y.len() + 1;
    let mut table = vec![(0i32, -100i32); (x.len() + 1) * w];
    for i in 1..=x.len() {
        for j in 1..w {
            let p = i * w + j;
            let (best, run) = table[p - w - 1];
            let r = if x[i - 1] == y[j - 1] {
                (best + 3).max(run + 6)
            } else {
                -100
            };
            table[p] = (r.max(table[p - 1].0).max(table[p - w].0), r);
        }
    }
    let (mut i, mut j) = (x.len(), y.len());
    let mut extending = false;
    let mut gaps = Vec::new();
    let (mut a, mut b) = (i, j);
    while i > 0 && j > 0 {
        let p = i * w + j;
        if extending || table[p].0 == table[p].1 {
            if i != a || j != b {
                gaps.push(Gap {
                    left: i,
                    right: x.len() - a,
                    old: x[i..a].into(),
                    new: y[j..b].into(),
                });
            }
            i -= 1;
            j -= 1;
            (a, b) = (i, j);
            extending = table[p].1 == table[p - w - 1].1 + 6;
        } else if table[p].0 == table[p - 1].0 {
            j -= 1;
        } else {
            i -= 1;
        }
    }
    if a != 0 || b != 0 {
        gaps.push(Gap {
            left: 0,
            right: x.len() - a,
            old: x[..a].into(),
            new: y[..b].into(),
        });
    }
    gaps.reverse();
    gaps
}

/// Replay an alignment on a new source. Reject unmatched literals, crossed
/// gaps and edits too large for the new word.
#[allow(
    clippy::indexing_slicing,
    reason = "Gap starts are bounded by x.len() minus the literal length; pos is the end of the last checked match."
)]
fn project(map: &[Gap], x: &[char]) -> Option<Word> {
    let mut out = Vec::with_capacity(x.len() + 5);
    let mut pos = 0;
    for gap in map {
        let n = gap.old.len();
        let end = x.len().checked_sub(n)?;
        // When there was no shared material, require the entire input.
        if gap.left == 0 && gap.right == 0 && end != 0 {
            return None;
        }
        let at = if gap.left == 0 {
            0
        } else if gap.right == 0 {
            end
        } else {
            let lo = pos + 1;
            // Keep at least one copied character on each side of an
            // internal replacement. Prefer the more stable (nearer) anchor.
            (lo..end)
                .filter(|&k| x[k..k + n] == gap.old)
                .min_by_key(|&k| {
                    let l = k.abs_diff(gap.left);
                    let r = (end - k).abs_diff(gap.right);
                    if gap.left < gap.right {
                        2 * l + r
                    } else {
                        l + 2 * r
                    }
                })?
        };
        if x.get(at..at + n)? != gap.old {
            return None;
        }
        out.extend_from_slice(x.get(pos..at)?);
        out.extend_from_slice(&gap.new);
        pos = at + n;
    }
    out.extend_from_slice(&x[pos..]);
    Some(out)
}

type Cell = Vec<usize>;

/// Role-qualify nested atoms so that, e.g., moving the object from singular
/// to plural does not also license moving the subject.
#[allow(
    clippy::indexing_slicing,
    reason = "Bundle boundaries come from char_indices, the string end, or the byte after an ASCII delimiter."
)]
fn features(bundle: &str, ids: &mut HashMap<String, usize>) -> Cell {
    let mut atoms = vec![];
    let mut path = vec![];
    let mut start = 0;
    for (i, c) in bundle.char_indices().chain([(bundle.len(), ';')]) {
        if matches!(c, ';' | '(' | ')') {
            if start < i {
                path.push(&bundle[start..i]);
                let n = ids.len();
                atoms.push(*ids.entry(path.join("/")).or_insert(n));
                if c != '(' {
                    path.pop();
                }
            }
            if c == ')' {
                path.pop();
            }
            start = i + 1;
        }
    }
    atoms.sort_unstable();
    atoms.dedup();
    atoms
}

fn distance(a: &[usize], b: &[usize]) -> usize {
    a.len() + b.len() - 2 * a.iter().filter(|i| b.contains(i)).count()
}

/// Even IDs encode removals and odd IDs additions. Context shared by source
/// and target is absent from the key and instead affects the path weight.
fn delta(a: &[usize], b: &[usize]) -> Vec<usize> {
    a.iter()
        .filter(|i| !b.contains(i))
        .map(|i| 2 * i)
        .chain(b.iter().filter(|i| !a.contains(i)).map(|i| 2 * i + 1))
        .collect()
}

struct Pair {
    src: usize,
    map: Map,
}

struct Model<'a> {
    train: &'a [&'a Row],
    direct: Vec<Map>,
    cells: Vec<Cell>,
    cell: Vec<usize>,
    members: Vec<Vec<usize>>,
    pairs: HashMap<Vec<usize>, Vec<Pair>>,
}

struct Path<'a> {
    pivot: usize,
    prior: f32,
    pairs: Vec<(&'a Pair, f32)>,
}

impl<'a> Model<'a> {
    /// Index direct maps by training row and paired maps by grammatical change.
    /// Limit each source to its 24 closest destinations on the same lemma.
    #[allow(
        clippy::indexing_slicing,
        reason = "Each allocated cell and lemma ID has a corresponding bucket; paired row IDs enumerate train and the parallel cell vector."
    )]
    fn new(train: &'a [&'a Row], atoms: &mut HashMap<String, usize>) -> Self {
        let mut members = vec![];
        let mut cell = vec![];
        let mut cells = vec![];
        let mut by_cell = HashMap::new();
        let mut lemmas = HashMap::new();
        let mut groups = vec![];
        for (i, r) in train.iter().enumerate() {
            let c = *by_cell.entry(&r.b).or_insert_with(|| {
                cells.push(features(&r.b, atoms));
                members.push(Vec::new());
                cells.len() - 1
            });
            members[c].push(i);
            cell.push(c);
            let g = *lemmas.entry(&r.x).or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
            groups[g].push(i);
        }
        let direct = train.iter().map(|r| induce(&r.x, &r.y)).collect();
        let mut pairs: HashMap<_, Vec<Pair>> = HashMap::new();
        for group in groups {
            for &i in &group {
                let mut targets: Vec<_> = group
                    .iter()
                    .copied()
                    .filter(|&j| cell[i] != cell[j])
                    .map(|j| (distance(&cells[cell[i]], &cells[cell[j]]), j))
                    .collect();
                if targets.len() > 24 {
                    targets.select_nth_unstable(24);
                    targets.truncate(24);
                }
                for (_, j) in targets {
                    let change = delta(&cells[cell[i]], &cells[cell[j]]);
                    pairs.entry(change).or_default().push(Pair {
                        src: i,
                        map: induce(&train[i].y, &train[j].y),
                    });
                }
            }
        }
        Self {
            train,
            direct,
            cells,
            cell,
            members,
            pairs,
        }
    }

    /// Rank pivots by support on both legs, penalizing larger changes.
    /// A requested cell need not have been seen: only the pivot and the
    /// signed change from it must have training evidence.
    #[allow(
        clippy::indexing_slicing,
        reason = "Pair sources index the training cell vector; members and cells share the same cell IDs."
    )]
    fn paths(&self, target: &[usize]) -> Vec<Path<'_>> {
        let mut routes = vec![];
        for (pivot, c) in self.cells.iter().enumerate() {
            if c == target {
                continue;
            }
            let change = delta(c, target);
            let Some(pairs) = self.pairs.get(&change) else {
                continue;
            };
            let mut evidence: Vec<_> = pairs
                .iter()
                .map(|p| {
                    let context = distance(c, &self.cells[self.cell[p.src]]);
                    (context, p)
                })
                .collect();
            if evidence.len() > 384 {
                evidence.select_nth_unstable_by_key(384, |(d, p)| (*d, p.src));
                evidence.truncate(384);
            }
            let pairs: Vec<_> = evidence
                .into_iter()
                .map(|(d, p)| (p, 1. / (1. + d as f32).powi(2)))
                .collect();
            let support = pairs.iter().map(|p| p.1).sum::<f32>();
            let size = self.members[pivot].len() as f32;
            let prior = (support / (support + 4.) * size / (size + 6.)).sqrt()
                / (1. + 0.45 * change.len() as f32).powi(2);
            routes.push(Path {
                pivot,
                prior,
                pairs,
            });
        }
        routes.sort_by(|a, b| b.prior.total_cmp(&a.prior));
        routes.truncate(10);
        routes
    }

    /// Retain several possible pivot spellings rather than propagating one
    /// irreversible mistake through every second-leg rule. Normalize within
    /// each pivot before combining surface votes from different paths.
    #[allow(
        clippy::indexing_slicing,
        reason = "Pivot IDs enumerate cells, and both member and pair indices enumerate train and its parallel direct maps."
    )]
    fn predict(&self, x: &[char], paths: &[Path<'_>]) -> Word {
        let mut answers = Votes::default();
        for path in paths {
            let mut pivots = Votes::default();
            for &i in &self.members[path.pivot] {
                if let Some(form) = project(&self.direct[i], x) {
                    pivots.add(form, near(x, &self.train[i].x));
                }
            }
            let mass = pivots.total;
            pivots.items.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (pivot, v) in pivots.items.into_iter().take(3) {
                if v < mass * 0.055 {
                    continue;
                }
                let mut next = Votes::default();
                for &(pair, context) in &path.pairs {
                    let donor = self.train[pair.src];
                    if let Some(form) = project(&pair.map, &pivot) {
                        // A donor that predicts this pivot from our lemma is
                        // evidence that the two stems inflect alike.
                        let consistent =
                            project(&self.direct[pair.src], x).as_ref() == Some(&pivot);
                        let similarity = (near(&pivot, &donor.y) * near(x, &donor.x)).sqrt();
                        next.add(
                            form,
                            context * similarity * if consistent { 3. } else { 1. },
                        );
                    }
                }
                let posterior = path.prior * (v / mass).powf(1.4) / (next.total + 0.25);
                for (form, score) in next.items {
                    answers.add(form, posterior * score);
                }
            }
        }
        answers
            .items
            .into_iter()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
            .unwrap_or_default()
    }
}

// A spelling kernel bounded in each direction so a long shared prefix
// doesn't overwhelm a productive suffix alternation (and vice versa).
fn near(a: &[char], b: &[char]) -> f32 {
    let l = a.iter().zip(b).take_while(|(x, y)| x == y).take(6).count() as f32;
    let r = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .take(7)
        .count() as f32;
    let d = a.len().abs_diff(b.len()) as f32;
    ((1. + r).powi(4) + 0.36 * (1. + l).powi(4) + 2. * l * r) / (1. + 0.36 * d)
}

// A vector preserves deterministic encounter order even on tied votes.
#[derive(Default)]
struct Votes {
    items: Vec<(Word, f32)>,
    total: f32,
}

impl Votes {
    fn add(&mut self, w: Word, v: f32) {
        self.total += v;
        if let Some((_, s)) = self.items.iter_mut().find(|(form, _)| *form == w) {
            *s += v;
        } else {
            self.items.push((w, v));
        }
    }
}

/// Return one word per query, in order. Abstain with an empty word when
/// no two-leg path supplies an applicable transformation.
pub(super) fn fit(train: &[&Row], test: &[Row]) -> Vec<Word> {
    let mut atoms = HashMap::new();
    let model = Model::new(train, &mut atoms);
    // Only route plans are cached: no held form, prediction, or spelling
    // from another query can become an intermediate state.
    let mut cache = HashMap::new();
    test.iter()
        .map(|r| {
            let paths = cache
                .entry(&r.b)
                .or_insert_with(|| model.paths(&features(&r.b, &mut atoms)));
            model.predict(&r.x, paths)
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

    fn examples() -> [Row; 3] {
        [
            row("tap", "V;PRS;SG", "tap"),
            row("tap", "V;PRS;PL", "taps"),
            row("rim", "V;PST;SG", "urim"),
        ]
    }

    #[test]
    fn unseen_cell_requires_a_paired_change_and_a_pivot() {
        // Only the present paradigm witnesses SG -> PL. The independent
        // past singular example must supply the prefix before pluralization.
        let [sg, pl, past] = examples();
        let query = [row("dot", "V;PST;PL", "")];
        let expected: Word = "udots".chars().collect();
        assert_eq!(fit(&[&sg, &pl, &past], &query), [expected]);
        let other_pl = row("kit", "V;PRS;PL", "kits");
        for train in [vec![&sg, &pl], vec![&sg, &other_pl, &past], vec![]] {
            assert_eq!(fit(&train, &query), [Word::new()]);
        }
    }

    #[test]
    fn nested_roles_and_direction_distinguish_changes() {
        let mut ids = HashMap::new();
        let [base, subject, object] = [
            "V;NOM(SG);ACC(SG)",
            "V;NOM(PL);ACC(SG)",
            "V;NOM(SG);ACC(PL)",
        ]
        .map(|b| features(b, &mut ids));
        assert_ne!(delta(&base, &subject), delta(&base, &object));
        assert_ne!(delta(&base, &subject), delta(&subject, &base));
    }

    #[test]
    fn batch_order_other_queries_and_query_labels_do_not_affect_predictions() {
        let examples = examples();
        let train = examples.each_ref();
        let mut queries = [
            row("dot", "V;PST;PL", ""),
            row("dot", "V;PST;SG", ""),
            row("雪", "N;ACC(DU)", ""),
            row("läm", "V;PST;PL", ""),
        ];
        let mut batch = fit(&train, &queries);
        let solo: Vec<_> = queries
            .iter()
            .flat_map(|q| fit(&train, std::slice::from_ref(q)))
            .collect();
        assert_eq!(batch.len(), queries.len());
        assert_eq!(batch, solo);
        queries.reverse();
        batch.reverse();
        for q in &mut queries {
            q.y = vec!['!'];
        }
        assert_eq!(fit(&train, &queries), batch);
    }

    #[test]
    fn internal_edits_slide_but_still_require_the_literal() {
        let map = induce(&['a', 'β', 'c'], &['a', 'δ', 'c']);
        assert_eq!(
            project(&map, &['x', 'y', 'β', 'z']),
            Some(vec!['x', 'y', 'δ', 'z'])
        );
        assert_eq!(project(&map, &['x', 'y', 'z']), None);
        assert_eq!(project(&map, &['β', 'z']), None);
    }
}
