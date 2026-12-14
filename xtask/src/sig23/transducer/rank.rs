//! Listwise selection over the two directional beams and grammar incumbent.
//! Training reuses proposals from the existing transducer CV, never a beam
//! produced by fitting its own target. Support counts obey the same split.

use super::{
    Bundle, Codec, Encoding, Op, PartModel, Row, align_ops, bundle_atoms, combine_candidates, hash,
    mix,
};
use crate::sig23::{fold_of, lemma_key};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

mod features;
use features::{Features, Support};

type Beam = Vec<(String, i64)>;
type Lists<'a> = [&'a [(String, i64)]; 2];
const WEIGHTS: usize = 1 << 19;
const PASSES: u64 = 5;
const MARGIN: f32 = 0.5;

struct Proposal<'r> {
    row: &'r Row,
    incumbent: Option<String>,
    beams: [Beam; 2],
}

/// Only allocated for `--ranked`. Keep examples separate by encoding until
/// B chooses a plan; never change its gate, fold order, or repair policy.
#[derive(Default)]
pub(super) struct Training<'r> {
    folds: BTreeMap<(u64, &'r str, Encoding), Vec<Proposal<'r>>>,
}

impl<'r> Training<'r> {
    pub(super) fn record(
        &mut self,
        part: &'r str,
        fold: u64,
        encoding: Encoding,
        held: &[&'r Row],
        incumbents: &[Option<String>],
        candidates: Vec<(Beam, Beam)>,
    ) {
        let rows = held
            .iter()
            .zip(incumbents)
            .zip(candidates)
            .map(|((&row, incumbent), (f, b))| Proposal {
                row,
                incumbent: incumbent.clone(),
                beams: [f, b],
            })
            .collect();
        self.folds.insert((fold, part, encoding), rows);
    }

    pub(super) fn install(
        mut self,
        orth: flexion::Orthography<'_>,
        rows: &[&Row],
        div: u64,
        learned: &mut BTreeMap<&'r str, PartModel<'_>>,
        log: &mut Vec<String>,
    ) {
        let start = std::time::Instant::now();
        let mut examples = BTreeMap::<_, Vec<Example>>::new();
        self.folds.retain(|&(_, part, encoding), _| {
            learned
                .get(part)
                .and_then(|m| m.transducer.as_ref())
                .and_then(|td| td.bidir.as_ref())
                .is_some_and(|t| t.fwd.encoding == encoding)
        });
        if self.folds.is_empty() {
            return;
        }
        for fold in 0..5 {
            let support = Support::fit(
                rows.iter()
                    .copied()
                    .filter(|r| fold_of(orth, &r.lemma, div) != fold),
            );
            for (&part, model) in learned.iter() {
                let Some(td) = model.transducer.as_ref().and_then(|t| t.bidir.as_ref()) else {
                    continue;
                };
                let Some(proposals) = self.folds.remove(&(fold, part, td.fwd.encoding)) else {
                    continue;
                };
                for p in proposals {
                    let [f, b] = &p.beams;
                    let base = p.incumbent.as_deref();
                    let Some(vote) = combine_candidates(td.policy, td.codec, f, b, base) else {
                        continue;
                    };
                    let forms = options([f, b], base, &vote, td.codec);
                    if forms.len() < 2 || p.row.unencodable {
                        continue;
                    }
                    let Some(correct) = forms.iter().position(|s| *s == p.row.form) else {
                        continue;
                    };
                    let choices = forms
                        .iter()
                        .map(|s| {
                            Features::new(
                                &support,
                                &p.row.bundle,
                                &p.row.lemma,
                                s,
                                base,
                                &vote,
                                [f, b],
                            )
                        })
                        .collect();
                    examples.entry(part).or_default().push(Example {
                        key: hash(&lemma_key(orth, &p.row.lemma)),
                        choices,
                        correct,
                    });
                }
            }
        }
        let support = Arc::new(Support::fit(rows.iter().copied()));
        for (part, mut data) in examples {
            if data.len() < 100 {
                continue;
            }
            if let Some(td) = learned
                .get_mut(part)
                .and_then(|m| m.transducer.as_mut())
                .and_then(|t| t.bidir.as_mut())
            {
                log.push(format!(
                    "  {part}: ranker trained on {} informative excluded rows",
                    data.len()
                ));
                td.ranker = Some(Model {
                    weights: train(&mut data),
                    support: Arc::clone(&support),
                });
            }
        }
        log.push(format!(
            "  ranker: {} support entries, fit {:?}",
            support.len(),
            start.elapsed()
        ));
    }
}

fn options<'a>(
    lists: Lists<'a>,
    base: Option<&'a str>,
    vote: &'a str,
    codec: Codec,
) -> Vec<&'a str> {
    let mut other = BTreeSet::new();
    for form in lists
        .into_iter()
        .flatten()
        .map(|(s, _)| s.as_str())
        .chain(base)
    {
        if !form.is_empty() && form != vote && codec.is_valid_encoded(form) {
            other.insert(form);
        }
    }
    std::iter::once(vote).chain(other).collect()
}

pub(super) struct Model {
    weights: Vec<f32>,
    support: Arc<Support>,
}

impl Model {
    pub(super) fn choose(
        &self,
        bundle: &Bundle,
        lemma: &str,
        base: Option<&str>,
        lists: Lists<'_>,
        vote: &str,
        codec: Codec,
    ) -> String {
        let forms = options(lists, base, vote, codec);
        let mut best = vote;
        let mut high = f32::NEG_INFINITY;
        for form in forms {
            let features = Features::new(&self.support, bundle, lemma, form, base, vote, lists);
            let score = features.score(&self.weights) + if form == vote { MARGIN } else { 0. };
            if score > high {
                high = score;
                best = form;
            }
        }
        best.to_owned()
    }
}

struct Example {
    key: u64,
    choices: Vec<Features>,
    correct: usize,
}

/// Maximize the log probability of the gold option within each list. Sum
/// residuals *before* AdaGrad scaling: a feature common to every option
/// should cancel, not acquire a preference from candidate iteration order.
fn train(rows: &mut [Example]) -> Vec<f32> {
    let mut weights = vec![0f32; WEIGHTS];
    let mut average = vec![0f32; WEIGHTS];
    let mut squares = vec![1f32; WEIGHTS];
    let mut gradient = vec![None; WEIGHTS];
    let mut touched = Vec::new();
    let mut scores = Vec::new();
    for epoch in 0..PASSES {
        rows.sort_by_key(|row| mix(row.key, epoch));
        for row in rows.iter() {
            scores.clear();
            scores.extend(row.choices.iter().map(|c| c.score(&weights)));
            let best = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            for v in &mut scores {
                *v = (*v - best).exp();
            }
            let total = scores.iter().sum::<f32>();
            for (i, (candidate, &v)) in row.choices.iter().zip(&scores).enumerate() {
                let residual = f32::from(i == row.correct) - v / total;
                candidate.visit(|index| {
                    if let Some(entry) = gradient.get_mut(index) {
                        *entry.get_or_insert_with(|| {
                            touched.push(index);
                            0f32
                        }) += residual;
                    }
                });
            }
            for index in touched.drain(..) {
                let (Some(d), Some(square), Some(w)) = (
                    gradient.get_mut(index).and_then(Option::take),
                    squares.get_mut(index),
                    weights.get_mut(index),
                ) else {
                    continue;
                };
                *square += d * d;
                *w += features::rate(index) * d / square.sqrt();
            }
        }
        for (sum, &w) in average.iter_mut().zip(&weights) {
            *sum += w / PASSES as f32;
        }
    }
    average
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sig23::bundle;

    #[test]
    fn vote_is_first_and_only_valid_distinct_options_compete() {
        let f = vec![("x".into(), 7), ("y".into(), 5)];
        let b = vec![("y".into(), 9), ("".into(), 8)];
        let lists: Lists<'_> = [&f, &b];
        assert_eq!(
            options(lists, Some("z"), "y", Codec::Identity),
            ["y", "x", "z"]
        );
        let model = Model {
            weights: vec![0.; WEIGHTS],
            support: Arc::default(),
        };
        let cell = bundle("N;PL").unwrap();
        assert_eq!(
            model.choose(&cell, "xy", Some("z"), lists, "y", Codec::Identity),
            "y"
        );
    }

    #[test]
    fn learns_a_reusable_edit_not_a_direction_or_an_incumbent_preference() {
        let cell = bundle("V;PST").unwrap();
        let support = Arc::<Support>::default();
        let mut rows = Vec::new();
        for i in 0..40 {
            // In each direction and on both sides of the vote, the correct
            // suffix depends on the stem. The test stems never occur here.
            let x = format!("stem{i}{}", if i % 2 == 0 { 'a' } else { 'b' });
            let forms = [format!("{x}x"), format!("{x}y")];
            let f = vec![(forms[0].clone(), 10)];
            let b = vec![(forms[1].clone(), 10)];
            let vote = &forms[(i / 2) % 2];
            let choices = forms
                .iter()
                .map(|y| Features::new(&support, &cell, &x, y, Some(vote), vote, [&f, &b]))
                .collect();
            rows.push(Example {
                key: hash(&x),
                choices,
                correct: i % 2,
            });
        }
        let model = Model {
            weights: train(&mut rows),
            support,
        };
        for (x, expected) in [("newa", "newax"), ("newb", "newby")] {
            let f = vec![(format!("{x}x"), 10)];
            let b = vec![(format!("{x}y"), 10)];
            for vote in [&f[0].0, &b[0].0] {
                assert_eq!(
                    model.choose(&cell, x, Some(vote), [&f, &b], vote, Codec::Identity),
                    expected
                );
            }
        }
    }
}
