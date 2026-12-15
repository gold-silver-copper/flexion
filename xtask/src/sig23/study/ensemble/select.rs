//! Rank alternative inflections against the original vote. Feature order and
//! multiplicity matter: the learner accumulates scores and gradients in f32.

use crate::sig23::{
    Bundle, bundle_atoms,
    transducer::{Op, align_ops, mix},
};
use flexion_learn::eval::hash;
use std::collections::{BTreeSet, HashMap};

const N: usize = 1 << 19;
pub(super) type Beam = Vec<(String, i64)>;

#[derive(Default)]
struct Feats {
    rank: Vec<u32>,
    local: Vec<u32>,
    links: Vec<u32>,
    more: Vec<u32>,
    events: Vec<(u64, u64)>,
}

fn id(t: u64, v: u64) -> u32 {
    (mix(t, v) as usize % (N - 4096) + 4096) as u32
}

#[allow(
    clippy::indexing_slicing,
    reason = "Beam positions come from enumeration and alignment operations consume the two strings in bounds."
)]
fn build(x: &str, b: &Bundle, y: &str, base: Option<&str>, vote: &str, beams: &[Beam; 2]) -> Feats {
    let mut f = Feats::default();
    let bundle = hash(&b.canonical);
    let atoms = bundle_atoms(b);
    let mut ranks = [0; 2];
    let mut flags = u32::from(base == Some(y));
    for (j, beam) in beams.iter().enumerate() {
        let offset = j as u32 * 256;
        let Some((_, hi)) = beam.first() else {
            continue;
        };
        let lo = beam.last().map_or(*hi, |e| e.1);
        let gap = |s: i64| {
            (hi.saturating_sub(s) as f64 * (x.chars().count() + 1) as f64
                / hi.unsigned_abs().max(1) as f64)
                .max(0.)
        };
        let bucket = |g: f64| ((1. + g * 100.).log2() * 2.).min(31.) as u32;
        let r = beam.iter().position(|(s, _)| s == y);
        let rank = r.map_or(0, |k| 1 + k as u32);
        ranks[j] = rank;
        flags |= u32::from(rank == 1) << (j + 1);
        f.rank.push(offset + rank);
        if let Some(k) = r {
            let score = beam[k].1;
            f.rank.push(offset + 16 + bucket(gap(score)));
            f.rank.push(
                offset
                    + 48
                    + (16. * hi.saturating_sub(score) as f64 / hi.saturating_sub(lo).max(1) as f64)
                        .round() as u32,
            );
            if k == 0 {
                let mg = beam.get(1).map_or(31, |(_, s)| bucket(gap(*s)));
                f.rank.push(offset + 80 + mg);
            }
        }
    }
    f.rank.extend([
        520 + flags,
        540 + ranks[0] * 8 + ranks[1],
        620 + u32::from(vote == y),
    ]);
    f.local.extend([
        id(1, mix(bundle, flags.into())),
        id(2, mix(bundle, u64::from(y == vote))),
    ]);
    let src: Vec<_> = x.chars().collect();
    let dst: Vec<_> = y.chars().collect();
    let mut i = 0;
    let mut j = 0;
    let mut start = None;
    let mut prev = None;
    let mut script = 0;
    let mut edits = 0u32;
    let mut spans = 0u32;
    let Some(ops) = align_ops(&src, &dst, None, false) else {
        return f;
    };
    let mut hist = [0u64; 3];
    let mut edits_hist = [0u64; 3];
    for op in ops {
        let (src_c, dst_c) = match op {
            Op::End => (1, 1),
            Op::Copy => (src[i] as u64 + 3, src[i] as u64 + 3),
            Op::Del => (src[i] as u64 + 3, 2),
            Op::Sub(c) => (src[i] as u64 + 3, c as u64 + 3),
            Op::Ins(c) => (2, c as u64 + 3),
        };
        let tag = mix(src_c, dst_c);
        let abstract_tag = if op == Op::Copy { 1 } else { tag };
        let mut key = tag;
        let mut simple = abstract_tag;
        for k in 0..3 {
            key = mix(hist[k], key);
            simple = mix(edits_hist[k], simple);
            f.events.extend([
                (18 + k as u64, key),
                (21 + k as u64, mix(bundle, simple)),
                (24 + k as u64, mix(bundle, key)),
            ]);
        }
        hist = [tag, hist[0], hist[1]];
        edits_hist = [abstract_tag, edits_hist[0], edits_hist[1]];

        if matches!(op, Op::Copy | Op::End) {
            if let Some((a, z)) = start.take() {
                let h = |s: &[char]| s.iter().fold(0, |x, &c| mix(x, c as u64));
                let from = h(&src[a..i]);
                let to = h(&dst[z..j]);
                let edit = mix(from, to);
                let zone = 2 * u64::from(a == 0) + u64::from(i == src.len());
                let pos = mix(zone, edit);
                let left = if a == 0 { 0 } else { src[a - 1] as u64 };
                let right = src.get(i).map_or(0, |&c| c as u64);
                let l = mix(edit, left);
                let r = mix(edit, right);
                f.events.extend([
                    (0, pos),
                    (1, mix(bundle, pos)),
                    (2, l),
                    (3, r),
                    (4, mix(bundle, mix(zone, to))),
                ]);
                f.local.extend([
                    id(3, pos),
                    id(4, mix(bundle, edit)),
                    id(5, l),
                    id(6, r),
                    id(7, mix(bundle, l)),
                    id(8, mix(bundle, r)),
                ]);
                f.links.extend([
                    id(9, mix(bundle, pos)),
                    id(10, mix(u64::from(spans), pos)),
                    id(11, mix(bundle, mix(zone, to))),
                ]);
                if let Some(p) = prev {
                    let pair = mix(p, pos);
                    f.events.extend([(5, pair), (6, mix(bundle, pair))]);
                    f.links.extend([id(12, pair), id(13, mix(bundle, pair))]);
                }
                prev = Some(pos);
                script = mix(script, pos);
                for atom in &atoms {
                    let t = hash(atom);
                    f.events
                        .extend([(28, mix(t, pos)), (29, mix(t, mix(zone, to)))]);
                    f.more
                        .extend([id(14, mix(t, pos)), id(15, mix(t, mix(zone, to)))]);
                }
                for k in [2, 3, 4] {
                    let left = h(&src[a.saturating_sub(k)..a]);
                    let right = h(&src[i..src.len().min(i + k)]);
                    f.more.extend([
                        id(20 + k as u64, mix(edit, left)),
                        id(25 + k as u64, mix(edit, right)),
                    ]);
                }
                f.events.extend([
                    (30, mix(bundle, l)),
                    (31, mix(bundle, r)),
                    (32, mix(l, right)),
                    (33, mix(bundle, mix(l, right))),
                ]);
                spans += 1;
            }
        } else {
            edits += 1;
            start.get_or_insert((i, j));
        }
        i += usize::from(matches!(op, Op::Copy | Op::Del | Op::Sub(_)));
        j += usize::from(matches!(op, Op::Copy | Op::Sub(_) | Op::Ins(_)));
    }
    f.events.extend([
        (27, mix(bundle, edits as u64)),
        (7, script),
        (8, mix(bundle, script)),
        (9, mix(bundle, spans as u64)),
    ]);
    let marked: Vec<_> = std::iter::once(1u64)
        .chain(dst.iter().map(|&c| c as u64 + 3))
        .chain([2])
        .collect();
    for len in 2..=5 {
        for window in marked.windows(len) {
            let ngram = window.iter().fold(0, |h, &k| mix(h, k));
            f.events.push((8 + len as u64, ngram));
            f.events.push((32 + len as u64, mix(bundle, ngram)));
            if window[0] == 1 || window[len - 1] == 2 {
                f.events.push((12 + len as u64, mix(bundle, ngram)));
            }
        }
    }
    f.local.extend([650 + spans.min(10), 680 + edits.min(30)]);
    f.links.extend([
        id(31, script),
        id(32, mix(bundle, script)),
        id(33, mix(bundle, u64::from(spans))),
    ]);
    f
}

pub(super) struct Support(HashMap<(u64, u64), u32>);

impl Support {
    pub(super) fn fit<'a>(rows: impl Iterator<Item = (&'a str, &'a Bundle, &'a str)>) -> Self {
        let mut counts = HashMap::new();
        let empty = [vec![], vec![]];
        for (lemma, bundle, form) in rows {
            for event in build(lemma, bundle, form, None, "", &empty).events {
                *counts.entry(event).or_default() += 1;
            }
        }
        Self(counts)
    }

    #[allow(
        clippy::indexing_slicing,
        reason = "Event kinds in build are numbered 0 through 37."
    )]
    fn thresholds(&self, events: Vec<(u64, u64)>) -> Vec<u32> {
        let mut groups = [(0u32, 0u32, u32::MAX, 0u32); 38];
        for event in events {
            let n = self.0.get(&event).copied().unwrap_or(0);
            let bucket = (1 + n).ilog2();
            let (count, sum, low, zeros) = &mut groups[event.0 as usize];
            *count += 1;
            *sum += bucket;
            *low = (*low).min(bucket);
            *zeros += u32::from(n == 0);
        }
        let mut out = vec![];
        // Language model, edit frequencies, alignment paths, then roles.
        for k in (10..18).chain(0..10).chain(18..38) {
            let (n, sum, low, zeros) = groups[k];
            if let Some(mean) = (sum * 2).checked_div(n) {
                let offset = 800 + k as u32 * 64;
                out.extend([
                    offset + low,
                    offset + 16 + mean.min(31),
                    offset + 48 + zeros.min(15),
                ]);
            }
        }
        out
    }
}

struct Choice {
    answer: String,
    direct: Vec<u32>,
    thresholds: Vec<u32>,
}

impl Choice {
    fn each(&self, mut act: impl FnMut(usize)) {
        for &feat in &self.direct {
            act(feat as usize);
        }
        // Each support statistic activates all thresholds up to its bucket.
        for &feat in &self.thresholds {
            let j = feat as usize;
            let sub = (j - 800) % 64;
            let start = match sub {
                0..16 => 0,
                16..48 => 16,
                _ => 48,
            };
            for i in j - sub + start..=j {
                act(i);
            }
        }
    }

    #[allow(
        clippy::indexing_slicing,
        reason = "All direct and cumulative feature IDs are below the weight table size N."
    )]
    fn score(&self, weights: &[f32]) -> f32 {
        let mut score = 0.;
        self.each(|i| score += weights[i]);
        score
    }
}

pub(super) struct List {
    key: String,
    part: String,
    choices: Vec<Choice>,
}

impl List {
    /// Diagnostic only: count coverage before the per-part admission gate.
    pub(super) fn contains(&self, form: &str) -> bool {
        self.choices.iter().any(|c| c.answer == form)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Build one candidate list from borrowed predictions and fold-local support."
    )]
    pub(super) fn new(
        key: &str,
        lemma: &str,
        bundle: &Bundle,
        base: Option<&str>,
        vote: &str,
        beams: &[Beam; 2],
        extra: &[String],
        support: &Support,
        repair: impl Fn(&str) -> Option<String>,
    ) -> Self {
        // proposals() appends the two witnesses after the seven generators.
        let (extra, witnesses) = extra.split_at(super::GENERATORS.len());
        let matrix = super::mosaic::Matrix::new(
            lemma,
            std::iter::once(vote)
                .chain(base)
                .chain(
                    beams
                        .iter()
                        .filter_map(|beam| beam.first().map(|(form, _)| form.as_str())),
                )
                .chain(extra.iter().map(String::as_str)),
        );
        let mut universe: BTreeSet<_> = beams
            .iter()
            .flatten()
            .map(|z| z.0.as_str())
            .chain(base)
            .chain(extra.iter().map(String::as_str).filter(|s| !s.is_empty()))
            .collect();
        universe.insert(vote);
        let novel = matrix.generate(&universe);
        universe.extend(novel.iter().map(String::as_str));
        let forms = std::iter::once(vote).chain(universe.into_iter().filter(|&s| s != vote));
        let mut choices = vec![];
        for y in forms {
            let answer = repair(y).unwrap_or_else(|| y.to_owned());
            let mut f = build(lemma, bundle, y, base, vote, beams);
            // Auxiliary votes refer to the repaired answer; beam membership
            // and the incumbent vote refer to the original candidate.
            let mut flags = 0u32;
            for (i, form) in extra.iter().enumerate() {
                if form == &answer {
                    flags |= 1 << i;
                }
            }
            let offset = 1 << extra.len();
            let z = flags
                + offset * u32::from(vote == y)
                + 2 * offset * u32::from(beams.iter().flatten().any(|e| e.0 == y));
            f.rank.extend([3300 + flags, 3500 + z]);
            // Learn a contribution from each source even if this precise
            // agreement pattern has never occurred in the teaching folds.
            for i in 0..extra.len() {
                if flags & (1 << i) != 0 {
                    let start = 3260 + 5 * i as u32;
                    f.rank.extend([start, start + 1 + z / offset]);
                }
            }
            f.local
                .push(id(890, mix(hash(&bundle.canonical), z.into())));
            // Witnesses get separate indicators, not bits in the seven-way
            // agreement table. z / offset encodes vote and beam membership.
            for (i, form) in witnesses.iter().enumerate() {
                if form == &answer {
                    let start = 3232 + 5 * i as u32;
                    f.rank.extend([start, start + 1 + z / offset]);
                    f.local.push(id(
                        891 + i as u64,
                        mix(hash(&bundle.canonical), u64::from(vote == y)),
                    ));
                }
            }
            f.local.extend(matrix.evidence(y));
            let mut direct = f.rank;
            direct.extend(f.local);
            direct.extend(f.links);
            direct.extend(f.more);
            choices.push(Choice {
                answer,
                direct,
                thresholds: support.thresholds(f.events),
            });
        }
        Self {
            key: key.into(),
            part: bundle.part.clone(),
            choices,
        }
    }
}

#[allow(
    clippy::indexing_slicing,
    reason = "All optimizer tables have N entries and touched indices come from Choice::each."
)]
fn train(mut order: Vec<&(List, String)>) -> Vec<f32> {
    let mut w = vec![0f32; N];
    let mut g2 = vec![1f32; N];
    let mut avg = vec![0f32; N];
    let mut grad = vec![0f32; N];
    let mut seen = vec![false; N];
    let mut touched = vec![];
    order.retain(|(r, gold)| r.choices.iter().any(|c| &c.answer == gold));
    for pass in 0..5 {
        order.sort_by_key(|(r, _)| mix(hash(&r.key), pass));
        for &(r, gold) in &order {
            let mut s: Vec<_> = r.choices.iter().map(|c| c.score(&w)).collect();
            let hi = s.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let mut total = 0.;
            let mut ok = 0.;
            for (v, c) in s.iter_mut().zip(&r.choices) {
                *v = (*v - hi).exp();
                total += *v;
                if &c.answer == gold {
                    ok += *v;
                }
            }
            if ok < 1e-20 {
                continue;
            }
            for (&v, c) in s.iter().zip(&r.choices) {
                let d = (if &c.answer == gold { v / ok } else { 0. }) - v / total;
                c.each(|i| {
                    if !seen[i] {
                        touched.push(i);
                        seen[i] = true;
                    }
                    grad[i] += d;
                });
            }
            for i in touched.drain(..) {
                let d = grad[i];
                grad[i] = 0.;
                seen[i] = false;
                g2[i] += d * d;
                w[i] += (if i < 800 {
                    0.14
                } else if i < 4096 {
                    0.018
                } else {
                    0.036
                }) * d
                    / g2[i].sqrt();
            }
        }
        for (a, &v) in avg.iter_mut().zip(&w) {
            *a += v / 5.;
        }
    }
    avg
}

pub(super) fn predict(rows: &[(List, String)], held: &[&List]) -> Vec<String> {
    predict_observed(rows, held, |_, _, _| {})
}

#[allow(
    clippy::indexing_slicing,
    reason = "List::new always puts the original vote first."
)]
pub(super) fn predict_observed(
    rows: &[(List, String)],
    held: &[&List],
    mut observe: impl FnMut(&str, usize, Option<&[f32]>),
) -> Vec<String> {
    let mut out: Vec<_> = held.iter().map(|r| r.choices[0].answer.clone()).collect();
    let parts: BTreeSet<_> = held
        .iter()
        .filter(|r| r.choices.len() > 1)
        .map(|r| r.part.as_str())
        .collect();
    for part in parts {
        // Count ambiguous rows before filtering on gold availability.
        let fit: Vec<_> = rows
            .iter()
            .filter(|(r, _)| r.part == part && r.choices.len() > 1)
            .collect();
        let ambiguous = fit.len();
        if ambiguous < 100 {
            observe(part, ambiguous, None);
            continue;
        }
        let w = train(fit);
        observe(part, ambiguous, Some(&w));
        for (r, answer) in held.iter().zip(&mut out) {
            if r.part != part || r.choices.len() < 2 {
                continue;
            }
            let mut best = 0.5;
            let base = r.choices[0].score(&w);
            for c in &r.choices[1..] {
                let diff = c.score(&w) - base;
                if diff > best {
                    best = diff;
                    answer.clone_from(&c.answer);
                }
            }
        }
    }
    out
}
