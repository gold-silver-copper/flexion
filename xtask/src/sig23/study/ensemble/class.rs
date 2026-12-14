//! Cluster lemmas by shared edits, then predict class from spelling to reweight
//! template votes. Both lemma and edit indices follow first observation order.

use super::template::{self, Pattern};
use super::{Row, Word};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};

const WIDTH: usize = 65_536;
type Sparse = Vec<(usize, f64)>;

fn spell(x: &[char]) -> Vec<usize> {
    let mut features = BTreeSet::from([0]);
    for k in 1..=5 {
        for (i, s) in x.windows(k).enumerate() {
            // Interior n-grams stop at three; prefixes and suffixes at five.
            for (kind, keep) in [(0, k <= 3), (1, i == 0), (2, i + k == x.len())] {
                if keep {
                    let mut h = DefaultHasher::new();
                    (kind, s).hash(&mut h);
                    features.insert(h.finish() as usize % WIDTH);
                }
            }
        }
    }
    features.into_iter().collect()
}

fn normalize(vectors: Vec<BTreeSet<usize>>, counts: &[usize]) -> Vec<Sparse> {
    let n = vectors.len() as f64;
    vectors
        .into_iter()
        .map(|set| {
            let mut v: Sparse = set
                .into_iter()
                .filter_map(|i| {
                    let count = *counts.get(i)?;
                    (count > 1).then(|| (i, (1. + n / count as f64).ln()))
                })
                .collect();
            let norm = v.iter().map(|(_, x)| x * x).sum::<f64>().sqrt();
            for (_, x) in &mut v {
                *x /= norm;
            }
            v
        })
        .collect()
}

#[allow(
    clippy::indexing_slicing,
    reason = "Edit IDs index the shared vocabulary; labels index the same k centers throughout."
)]
fn cluster(vectors: &[Sparse], width: usize, k: usize) -> Vec<usize> {
    let dot = |v: &Sparse, w: &[f64]| v.iter().map(|&(i, x)| x * w[i]).sum::<f64>();
    let mut centers = vec![vec![0.; width]; k];
    let mut nearest = vec![0f64; vectors.len()];
    // Seed with the nonempty vector least similar to any previous center.
    for center in &mut centers {
        let seed = vectors
            .iter()
            .zip(&nearest)
            .filter(|(v, _)| !v.is_empty())
            .min_by(|a, b| a.1.total_cmp(b.1))
            .map(|(v, _)| v)
            .unwrap_or(&vectors[0]);
        for &(e, x) in seed {
            center[e] = x;
        }
        for (sim, v) in nearest.iter_mut().zip(vectors) {
            *sim = sim.max(dot(v, center));
        }
    }
    let mut labels = vec![0; vectors.len()];
    for _ in 0..8 {
        for (label, v) in labels.iter_mut().zip(vectors) {
            *label = (0..k)
                .max_by(|&a, &b| dot(v, &centers[a]).total_cmp(&dot(v, &centers[b])))
                .unwrap_or_default();
        }
        for center in &mut centers {
            center.fill(0.);
        }
        for (&label, v) in labels.iter().zip(vectors) {
            for &(e, x) in v {
                centers[label][e] += x;
            }
        }
        for center in &mut centers {
            let norm = center.iter().map(|x| x * x).sum::<f64>().sqrt().max(1.);
            for x in center {
                *x /= norm;
            }
        }
    }
    labels
}

#[allow(
    clippy::indexing_slicing,
    reason = "spell reduces every feature modulo WIDTH."
)]
fn scores(features: &[usize], weights: &[Vec<f64>]) -> Vec<f64> {
    weights
        .iter()
        .map(|row| features.iter().map(|&j| row[j]).sum())
        .collect()
}

/// Multiclass perceptron averaged over epoch endpoints, not examples.
#[allow(
    clippy::indexing_slicing,
    reason = "Training indices enumerate lemmas, labels are in 0..k, and spelling indices are modulo WIDTH."
)]
fn train_classifier(features: &[Vec<usize>], labels: &[usize], k: usize) -> Vec<Vec<f64>> {
    let mut weights = vec![vec![0.; WIDTH]; k];
    let mut avg = weights.clone();
    let mut order: Vec<_> = (0..features.len()).collect();
    for epoch in 0..8 {
        order.sort_by_key(|&i| {
            ((i as u64 + 1) * 971 + epoch).wrapping_mul(11_400_714_819_323_198_485)
        });
        for &i in &order {
            let s = scores(&features[i], &weights);
            let predicted = (0..k)
                .max_by(|&a, &b| s[a].total_cmp(&s[b]))
                .unwrap_or_default();
            let gold = labels[i];
            if gold != predicted {
                for &j in &features[i] {
                    weights[gold][j] += 1.;
                    weights[predicted][j] -= 1.;
                }
            }
        }
        for (a, b) in avg.iter_mut().zip(&weights) {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y / 8.;
            }
        }
    }
    avg
}

#[allow(
    clippy::indexing_slicing,
    reason = "Each first-seen ID allocates its corresponding vector slot; cluster labels index classifier rows."
)]
pub(super) fn fit(train: &[&Row], test: &[Row]) -> Vec<Word> {
    let mut dict = BTreeMap::new();
    let mut ids = BTreeMap::new();
    let mut lex = BTreeMap::new();
    let mut counts = vec![];
    let mut vectors = vec![];
    let mut features = vec![];
    for &row in train {
        let Some(pattern) = Pattern::learn(row) else {
            continue;
        };
        let lemma = *lex.entry(&row.x).or_insert_with(|| {
            vectors.push(BTreeSet::new());
            features.push(spell(&row.x));
            vectors.len() - 1
        });
        // Count each edit at most once per lemma, both pooled and cell-specific.
        for cell in [None, Some(&row.b)] {
            let edit = *ids.entry((cell, pattern.edit)).or_insert_with(|| {
                counts.push(0usize);
                counts.len() - 1
            });
            if vectors[lemma].insert(edit) {
                counts[edit] += 1;
            }
        }
        dict.entry(&row.b)
            .or_insert_with(Vec::new)
            .push((lemma, pattern));
    }
    let n = lex.len();
    if n < 2 {
        return template::fit(train, test);
    }
    let k = (n as f64).sqrt().round().min(24.) as usize;
    let labels = cluster(&normalize(vectors, &counts), ids.len(), k);
    let avg = train_classifier(&features, &labels, k);
    test.iter()
        .map(|q| {
            let f = spell(&q.x);
            let s = scores(&f, &avg);
            let hi = s.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let mut votes = BTreeMap::new();
            for (lemma, pattern) in dict.get(&q.b).into_iter().flatten() {
                if let Some((word, weight)) = pattern.vote(&q.x) {
                    let factor = 0.03 + ((s[labels[*lemma]] - hi) * 4. / f.len() as f64).exp();
                    *votes.entry(word).or_insert(0f64) += weight as f64 * factor;
                }
            }
            votes
                .into_iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(w, _)| w)
                .unwrap_or_default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clusters_shared_edits_and_ignores_singletons() {
        let sets = [[0, 2], [0, 3], [1, 4], [1, 5]].map(BTreeSet::from);
        let vectors = normalize(sets.into(), &[2, 2, 1, 1, 1, 1]);
        let labels = cluster(&vectors, 6, 2);
        assert!(matches!(labels.as_slice(),[a,b,c,d] if a==b && c==d && a!=c));
    }
}
