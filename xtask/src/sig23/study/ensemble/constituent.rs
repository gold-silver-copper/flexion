//! A synchronous constituent lexicon. All contiguous cuts of a teaching
//! lemma are possible constituents. Retain their aligned realizations,
//! including those of heads embedded in longer words. Sum over segmentations
//! at decode time: a head need not have been seen with this modifier, and
//! either child may itself be a compound.
//!
//! Constituents partition the padded input in order. Monotone alignment
//! cuts ensure that concatenating the realizations from any partition of
//! one witness recovers its entire training output exactly once. The two
//! padding tokens are outside Unicode, so neither can occur inside a word.
//! Training order fixes IDs and resolves witness ties. A chart sums in a
//! fixed traversal order and sorts by mass then spelling before pruning;
//! randomized hash iteration cannot change which paths survive.

use super::{Row, Word};
use std::collections::HashMap;

// One output boundary for every cut of the padded input. Prefer attaching a
// gap to the outer side; in particular, a pure prefix/suffix can be learned
// separately from *any* input letter. No distinguished characters in words.
#[allow(
    clippy::indexing_slicing,
    reason = "The DP includes both zero axes. Guarded transitions stay inside its three states; traceback visits legal input positions plus two padding slots."
)]
fn cuts(x: &[char], y: &[char]) -> Vec<usize> {
    let w = y.len() + 1;
    let mut dp = vec![[(i32::MIN / 2, 0usize); 3]; (x.len() + 1) * w];
    dp[0][0].0 = 0;
    for i in 0..=x.len() {
        for j in 0..=y.len() {
            let p = i * w + j;
            for a in 0..3 {
                let s = dp[p][a].0;
                let mut relax = |q: usize, b: usize, gain: i32| {
                    if s + gain > dp[q][b].0 {
                        dp[q][b] = (s + gain, a);
                    }
                };
                if i < x.len() && j < y.len() {
                    relax(p + w + 1, 0, if x[i] == y[j] { 6 } else { -3 });
                }
                if i < x.len() {
                    relax(p + w, 1, if a == 1 { -2 } else { -6 });
                }
                if j < y.len() {
                    relax(p + 1, 2, if a == 2 { -2 } else { -6 });
                }
            }
        }
    }
    let (mut i, mut j) = (x.len(), y.len());
    let mut lens = vec![0usize; x.len() + 2];
    let mut a = (0..3)
        .max_by_key(|&k| dp[i * w + j][k].0)
        .unwrap_or_default();
    while i + j > 0 {
        let prev = dp[i * w + j][a].1;
        if a == 0 {
            lens[i] += 1;
        } else if a == 2 {
            lens[i + usize::from(2 * i > x.len())] += 1;
        }
        i -= usize::from(a != 2);
        j -= usize::from(a != 1);
        a = prev;
    }
    let mut result = vec![0];
    let mut end = 0;
    for n in lens {
        end += n;
        result.push(end);
    }
    result
}

fn padded(x: &[char]) -> Vec<u32> {
    std::iter::once(0x110000)
        .chain(x.iter().map(|&c| c as u32))
        .chain([0x110001])
        .collect()
}

// Inflection can factor across constituents. Learn separate transfer costs
// for changing a grammatical feature at each end and through the stem.
const Z: usize = 5;
// n includes both padding positions. For n == 2 there is no interior,
// hence no division. Zone IDs are nondecreasing and always below Z.
fn zone(i: usize, n: usize) -> usize {
    if i == 0 {
        0
    } else if i == n - 1 {
        4
    } else {
        1 + (3 * (i - 1) + 1) / (n - 2)
    }
}

type Bundle = Vec<usize>;
fn bundle(name: &str, vocab: &mut HashMap<String, usize>) -> Bundle {
    let mut depth = 0;
    let mut ids: Vec<_> = name
        .split(|c| {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => (),
            }
            c == ';' && depth == 0
        })
        .map(|a| {
            let next = vocab.len();
            *vocab.entry(a.to_owned()).or_insert(next)
        })
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn differences(a: &[usize], b: &[usize]) -> Bundle {
    a.iter()
        .filter(|t| !b.contains(t))
        .chain(b.iter().filter(|t| !a.contains(t)))
        .copied()
        .collect()
}

#[derive(Default)]
struct Counts {
    total: f64,
    same: [f64; Z],
}
impl Counts {
    fn add(&mut self, same: &[bool; Z], weight: f64) {
        self.total += weight;
        for (s, &equal) in self.same.iter_mut().zip(same) {
            if equal {
                *s += weight;
            }
        }
    }
    #[allow(
        clippy::indexing_slicing,
        reason = "The caller supplies the index of a Z-element array from array::from_fn."
    )]
    fn estimate(&self, z: usize, prior: f64, smooth: f64) -> f64 {
        (self.same[z] + prior * smooth) / (self.total + smooth)
    }
}

struct Grammar {
    features: Vec<Counts>,
    cells: HashMap<(usize, usize), Counts>,
}
impl Grammar {
    #[allow(
        clippy::indexing_slicing,
        reason = "Tags and cuts parallel train. Family indices share a padded lemma, so every adjacent cut exists on both sides. Bundle and feature IDs enumerate their tables."
    )]
    fn learn(
        train: &[&Row],
        boundaries: &[Vec<usize>],
        tags: &[usize],
        bundles: &[Bundle],
        size: usize,
    ) -> Self {
        let mut model = Self {
            features: (0..size).map(|_| Counts::default()).collect(),
            cells: HashMap::new(),
        };
        let mut families: HashMap<&[char], Vec<usize>> = HashMap::new();
        for (i, row) in train.iter().enumerate() {
            let family = families.entry(row.x.as_slice()).or_default();
            let n = row.x.len() + 2;
            for &j in family.iter().take(64) {
                let (a, b) = (tags[i], tags[j]);
                if a == b {
                    continue;
                }
                let mut same = [true; Z];
                for k in 0..n {
                    let part = |r: usize| &train[r].y[boundaries[r][k]..boundaries[r][k + 1]];
                    same[zone(k, n)] &= part(i) == part(j);
                }
                model
                    .cells
                    .entry((a.min(b), a.max(b)))
                    .or_default()
                    .add(&same, 1.0);
                let diff = differences(&bundles[a], &bundles[b]);
                let w = (2.0 / diff.len().max(2) as f64).powi(4);
                for f in diff {
                    model.features[f].add(&same, w);
                }
            }
            family.push(i);
        }
        model
    }

    fn affinity(&self, a: usize, b: usize, request: &[usize], donor: &[usize]) -> [f64; Z] {
        if a == b {
            return [1.0; Z];
        }
        let diff = differences(request, donor);
        let stats = self.cells.get(&(a.min(b), a.max(b)));
        std::array::from_fn(|z| {
            let mut p = 1.0f64;
            for &f in &diff {
                p *= self
                    .features
                    .get(f)
                    .map_or(0.45, |c| c.estimate(z, 0.45, 4.0));
            }
            let prior = p.sqrt();
            let agreement = stats.map_or(prior, |c| c.estimate(z, prior, 4.0));
            0.22 * agreement.powi(5) + 0.00001 * 0.5f64.powi(diff.len() as i32)
        })
    }
}

struct Witness {
    tag: usize,
    form: usize,
    left: usize,
    right: usize,
}
#[derive(Default)]
struct Constituent {
    forms: Vec<Word>,
    witnesses: Vec<Witness>,
}
type Lexicon = HashMap<Vec<u32>, Constituent>;

#[allow(
    clippy::indexing_slicing,
    reason = "Tags and cuts parallel train; every half-open padded span has two ordered cuts bounded by the output length."
)]
fn induce(train: &[&Row], boundaries: &[Vec<usize>], tags: &[usize]) -> Lexicon {
    let mut lex = Lexicon::new();
    for (i, row) in train.iter().enumerate() {
        let x = padded(&row.x);
        let cuts = &boundaries[i];
        for l in 0..x.len() {
            for r in l + 1..=x.len() {
                let node = lex.entry(x[l..r].to_vec()).or_default();
                let y = &row.y[cuts[l]..cuts[r]];
                let form = node.forms.iter().position(|v| v == y).unwrap_or_else(|| {
                    node.forms.push(y.to_vec());
                    node.forms.len() - 1
                });
                node.witnesses.push(Witness {
                    tag: tags[i],
                    form,
                    left: l,
                    right: x.len() - r,
                });
            }
        }
    }
    lex
}

// Allow a free constituent to become a bound one. Penalize moving a
// realization away from an edge, especially if neither edge remains fixed.
fn placement(dl: usize, dr: usize) -> f64 {
    match (dl.min(dr), dl.max(dr)) {
        (0, 0) => 1.0,
        (0, 1) => 0.83,
        (0, _) => 0.66,
        (1, _) => 0.23,
        _ => 0.09,
    }
}

const BEAM: usize = 8;
type Path = (Word, f64);
fn prune(paths: &mut Vec<Path>) {
    paths.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    paths.truncate(BEAM);
}

#[allow(
    clippy::indexing_slicing,
    reason = "Chart boundaries cover 0 through n. Witness IDs refer to their own form and training tag tables. Zone ranges are ordered and bounded by Z."
)]
fn decode(x: &[char], lex: &Lexicon, affinities: &[[f64; Z]]) -> Word {
    let input = padded(x);
    let n = input.len();
    let mut chart = vec![Vec::<Path>::new(); n + 1];
    chart[0].push((vec![], 1.0));
    for r in 1..=n {
        let mut totals = HashMap::<Word, f64>::new();
        for (l, paths) in chart.iter().enumerate().take(r) {
            if paths.is_empty() {
                continue;
            }
            let Some(node) = lex.get(&input[l..r]) else {
                if l + 1 == r && l > 0 && r < n {
                    for (prefix, mass) in paths {
                        let mut out = prefix.clone();
                        out.push(x[l - 1]);
                        *totals.entry(out).or_default() += mass;
                    }
                }
                continue;
            };
            let mut weights = vec![0.0; node.forms.len()];
            let lo = zone(l, n);
            let hi = zone(r - 1, n);
            for w in &node.witnesses {
                let source = &affinities[w.tag];
                let mut match_score = source[lo];
                for &p in &source[lo + 1..hi + 1] {
                    match_score = match_score.min(p);
                }
                weights[w.form] +=
                    match_score * placement(l.abs_diff(w.left), (n - r).abs_diff(w.right));
            }
            let mass: f64 = weights.iter().sum();
            if mass == 0.0 {
                continue;
            }
            let width = (r - l) as f64;
            // One cut incurs a cost. Long matches explain more context;
            // repeated evidence saturates so that letters don't overwhelm
            // longer lexicalized transformations by raw token count alone.
            // A whole word independently attested as a family member is
            // stronger evidence for the cut than a coincidental substring.
            let free = width >= 3.0 && node.witnesses.iter().any(|w| w.left <= 1 && w.right <= 1);
            let strength = (if free { 0.44 } else { 0.18 }) * width.powi(2) * (mass / (mass + 1.5));
            let mut options: Vec<_> = weights
                .into_iter()
                .enumerate()
                .map(|(i, w)| (i, w * strength / mass))
                .collect();
            options.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            for (i, prob) in options.into_iter().take(BEAM) {
                for (prefix, p) in paths {
                    let mut out = prefix.clone();
                    out.extend_from_slice(&node.forms[i]);
                    *totals.entry(out).or_default() += prob * p;
                }
            }
        }
        chart[r] = totals.into_iter().collect();
        prune(&mut chart[r]);
    }
    chart
        .pop()
        .and_then(|paths| paths.into_iter().next())
        .map(|p| p.0)
        .unwrap_or_default()
}

/// Fit once on teaching rows only. Each query extends a private copy of
/// the feature vocabulary and reads only its lemma and grammatical cell.
/// Return one best form per query in order, or an empty word if no path.
pub(super) fn fit(train: &[&Row], test: &[Row]) -> Vec<Word> {
    let mut vocab = HashMap::new();
    let mut labels = HashMap::new();
    let mut bundles = Vec::new();
    let tags: Vec<_> = train
        .iter()
        .map(|row| {
            *labels.entry(row.b.as_str()).or_insert_with(|| {
                bundles.push(bundle(&row.b, &mut vocab));
                bundles.len() - 1
            })
        })
        .collect();
    let boundaries: Vec<_> = train.iter().map(|row| cuts(&row.x, &row.y)).collect();
    let grammar = Grammar::learn(train, &boundaries, &tags, &bundles, vocab.len());
    let lex = induce(train, &boundaries, &tags);
    test.iter()
        .map(|row| {
            let a = labels.get(row.b.as_str()).copied().unwrap_or(usize::MAX);
            let mut local = vocab.clone();
            let request = bundle(&row.b, &mut local);
            let affinity: Vec<_> = bundles
                .iter()
                .enumerate()
                .map(|(b, donor)| grammar.affinity(a, b, &request, donor))
                .collect();
            decode(&row.x, &lex, &affinity)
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
    fn cuts_partition_outputs_including_empty_and_inserted_material() {
        for (x, y) in [
            ("", ""),
            ("", "λ"),
            ("abc", ""),
            ("abc", "λabcδ"),
            ("abc", "aλλbc"),
            ("abc", "ac"),
        ] {
            let pair = row(x, "", y);
            let boundaries = cuts(&pair.x, &pair.y);
            assert_eq!(boundaries.len(), padded(&pair.x).len() + 1);
            assert_eq!(boundaries.first(), Some(&0));
            assert!(boundaries.is_sorted());
            assert_eq!(boundaries.last(), Some(&pair.y.len()));
        }
    }

    #[test]
    fn recombined_compounds_keep_their_heads_internal_change() {
        // Neither head occurs alone. The two modifiers are exchanged;
        // a whole-word lookup or a single suffix rule cannot solve both.
        let left = row("abcDEF", "N;PL", "abcDΩF");
        let right = row("uvwGHI", "N;PL", "uvwGΨI");
        let queries = [row("uvwDEF", "N;PL", ""), row("abcGHI", "N;PL", "")];
        let expected = ["uvwDΩF", "abcGΨI"].map(|s| s.chars().collect::<Word>());
        assert_eq!(fit(&[&left, &right], &queries), expected);
        assert_ne!(fit(&[&left], &queries), expected);
        assert_ne!(fit(&[&right], &queries), expected);
    }

    #[test]
    fn neighboring_queries_and_reference_forms_cannot_supply_evidence() {
        let singular = row("abc", "N;SG", "abc");
        let plural = row("abc", "N;PL", "aΩc");
        let train = [&singular, &plural];
        let mut queries = [
            row("abc", "N;SG", ""),
            row("abc", "N;PL", ""),
            row("abc", "N;NEW", ""),
        ];
        let mut alone: Vec<_> = queries
            .iter()
            .flat_map(|q| fit(&train, std::slice::from_ref(q)))
            .collect();
        assert_eq!(alone.first(), Some(&singular.y));
        assert_eq!(alone.get(1), Some(&plural.y));
        assert_eq!(fit(&train, &queries), alone);
        queries.reverse();
        alone.reverse();
        for query in &mut queries {
            query.y = "not evidence".chars().collect();
        }
        assert_eq!(fit(&train, &queries), alone);
        assert_eq!(fit(&[], &queries), vec![Word::new(); queries.len()]);
    }
}
