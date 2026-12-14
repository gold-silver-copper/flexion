//! Bidirectional EM-aligned symbolic character-action transducer.
//!
//! Learns forward (L→R) and backward (R→L) atomic edit transducers (`Copy`,
//! `Del`, `Sub(c)`, `Ins(c)`, `End`) using 3-iteration unsupervised EM
//! monotonic alignment followed by Collins structured averaged perceptron over
//! purely symbolic character n-gram, vowel/consonant class, output-history,
//! and compositional UniMorph feature-atom indicators. Strictly gated per POS
//! by 5-fold canonical-key-disjoint `.trn` CV against the exact deployed fold
//! incumbent (`Plain`, `Heads`, `Densified`, `Aligned`, `Analogy`, or `Factored`).

use super::{
    Bundle, CvEvidence, FactoredOrigin, FlatOrigin, FoldFits, FoldFlatCache, Mode, PartModel, Row,
    answer_iter, bundle_atoms, carrier::Carrier, codec::Codec, learn_pre_transducer, nfc,
    partition_fold, script,
};
use flexion_learn::eval::hash;
use std::collections::{BTreeMap, BTreeSet};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

#[cfg(feature = "research")]
pub(super) mod probe;
mod rank;

const HASH_BITS: usize = 21;
const TRAIN_EPOCHS: usize = 8;
const TRAIN_BEAM: usize = 2;
const INFER_BEAM: usize = 6;
const MAX_INS_RUN: u8 = 12;
const MAX_DP_CELLS: usize = 4_000_000;

fn max_beam_steps(lemma_len: usize) -> usize {
    lemma_len.saturating_mul(2).saturating_add(24)
}

fn is_decodable_gold(lemma_len: usize, ops: &[Op]) -> bool {
    if ops.len() > max_beam_steps(lemma_len) || ops.last() != Some(&Op::End) {
        return false;
    }
    let mut i = 0usize;
    let mut ins_run = 0u8;
    let mut emitted = false;
    for (idx, &op) in ops.iter().enumerate() {
        match op {
            Op::Copy | Op::Sub(_) => {
                if i >= lemma_len {
                    return false;
                }
                i += 1;
                ins_run = 0;
                emitted = true;
            }
            Op::Del => {
                if i >= lemma_len {
                    return false;
                }
                i += 1;
                ins_run = 0;
            }
            Op::Ins(_) => {
                if ins_run >= MAX_INS_RUN {
                    return false;
                }
                ins_run = ins_run.saturating_add(1);
                emitted = true;
            }
            Op::End => return emitted && i == lemma_len && idx + 1 == ops.len(),
        }
    }
    false
}

#[inline]
pub(super) fn mix(a: u64, b: u64) -> u64 {
    let mut x = a ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Op {
    Copy,
    Del,
    Sub(char),
    Ins(char),
    End,
}

impl Op {
    #[inline]
    fn consumes(self) -> bool {
        matches!(self, Self::Copy | Self::Del | Self::Sub(_))
    }

    #[inline]
    fn tag(self) -> u64 {
        match self {
            Self::Copy => 1,
            Self::Del => 2,
            Self::End => 3,
            Self::Sub(c) => mix(4, u64::from(c)),
            Self::Ins(c) => mix(5, u64::from(c)),
        }
    }
}

pub(super) fn align_ops(
    lemma: &[char],
    form: &[char],
    costs: Option<&BTreeMap<(char, Op), f64>>,
    carrier_aware: bool,
) -> Option<Vec<Op>> {
    let n = lemma.len();
    let m = form.len();
    let stride = m.checked_add(1)?;
    let cells = n.checked_add(1)?.checked_mul(stride)?;
    if cells > MAX_DP_CELLS {
        return None;
    }
    let mark_flags = |cs: &[char]| {
        if carrier_aware {
            cs.iter()
                .copied()
                .map(is_combining_mark)
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        }
    };
    let source_marks = mark_flags(lemma);
    let target_marks = mark_flags(form);
    let mut dp = vec![f64::INFINITY; cells];
    let mut bt = vec![0u8; cells];
    if let Some(slot) = dp.get_mut(0) {
        *slot = 0.0;
    }
    for i in 0..=n {
        for j in 0..=m {
            let cur = dp.get(i * stride + j).copied().unwrap_or(f64::INFINITY);
            if !cur.is_finite() {
                continue;
            }
            if let (Some(&c), Some(&y)) = (lemma.get(i), form.get(j))
                && source_marks.get(i) == target_marks.get(j)
            {
                // A base/mark substitution is never a legal NFD alignment,
                // including during EM re-estimation.

                let op = if c == y { Op::Copy } else { Op::Sub(y) };
                let step = match costs {
                    Some(cm) => cm
                        .get(&(c, op))
                        .copied()
                        .unwrap_or(if c == y { 0.2 } else { 5.5 }),
                    None => {
                        if c == y {
                            0.0
                        } else {
                            1.15
                        }
                    }
                };
                let dst = (i + 1) * stride + (j + 1);
                if dp.get(dst).is_some_and(|&v| cur + step < v) {
                    if let Some(v) = dp.get_mut(dst) {
                        *v = cur + step;
                    }
                    if let Some(b) = bt.get_mut(dst) {
                        *b = 1;
                    }
                }
            }
            if let Some(&c) = lemma.get(i) {
                let step = match costs {
                    Some(cm) => cm.get(&(c, Op::Del)).copied().unwrap_or(4.5),
                    None => 1.0,
                };
                let dst = (i + 1) * stride + j;
                if dp.get(dst).is_some_and(|&v| cur + step < v) {
                    if let Some(v) = dp.get_mut(dst) {
                        *v = cur + step;
                    }
                    if let Some(b) = bt.get_mut(dst) {
                        *b = 2;
                    }
                }
            }
            if let Some(&y) = form.get(j) {
                let c_ctx = lemma.get(i).copied().unwrap_or('\0');
                let step = match costs {
                    Some(cm) => cm.get(&(c_ctx, Op::Ins(y))).copied().unwrap_or(4.8),
                    None => 1.0,
                };
                let dst = i * stride + (j + 1);
                if dp.get(dst).is_some_and(|&v| cur + step < v) {
                    if let Some(v) = dp.get_mut(dst) {
                        *v = cur + step;
                    }
                    if let Some(b) = bt.get_mut(dst) {
                        *b = 3;
                    }
                }
            }
        }
    }
    let mut ops = Vec::with_capacity(n + m + 1);
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        let code = bt.get(i * stride + j).copied().unwrap_or(0);
        match code {
            1 if i > 0 && j > 0 => {
                let c = lemma.get(i - 1).copied();
                let y = form.get(j - 1).copied();
                if let (Some(c), Some(y)) = (c, y) {
                    ops.push(if c == y { Op::Copy } else { Op::Sub(y) });
                }
                i -= 1;
                j -= 1;
            }
            2 if i > 0 => {
                ops.push(Op::Del);
                i -= 1;
            }
            _ if j > 0 => {
                if let Some(&y) = form.get(j - 1) {
                    ops.push(Op::Ins(y));
                }
                j -= 1;
            }
            _ => break,
        }
    }
    ops.reverse();
    ops.push(Op::End);
    Some(ops)
}

fn apply_ops(lemma: &[char], ops: &[Op]) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    for &op in ops {
        match op {
            Op::Copy => {
                if let Some(&c) = lemma.get(i) {
                    out.push(c);
                }
                i += 1;
            }
            Op::Del => i += 1,
            Op::Sub(y) => {
                out.push(y);
                i += 1;
            }
            Op::Ins(y) => out.push(y),
            Op::End => break,
        }
    }
    out
}

#[derive(Clone, Copy)]
struct State {
    score: i64,
    i: usize,
    ins_run: u8,
    prev_op: u64,
    prev2_op: u64,
    y_m3: u64,
    y_m2: u64,
    y_m1: u64,
    out_base_m2: u64,
    out_base_m1: u64,
    done: bool,
    /// Index into the beam backpointer arena (`0` = empty root).
    node: usize,
}

impl State {
    fn init() -> Self {
        Self {
            score: 0,
            i: 0,
            ins_run: 0,
            prev_op: 0,
            prev2_op: 0,
            y_m3: 1,
            y_m2: 1,
            y_m1: 1,
            out_base_m2: 1,
            out_base_m1: 1,
            done: false,
            node: 0,
        }
    }

    fn step_in_place(&mut self, lemma: &Input, op: Op) {
        self.prev2_op = self.prev_op;
        self.prev_op = op.tag();
        let emitted = match op {
            Op::Copy => lemma.scalars.get(self.i).copied(),
            Op::Sub(c) | Op::Ins(c) => Some(c),
            Op::Del | Op::End => None,
        };
        if let Some(c) = emitted {
            self.y_m3 = self.y_m2;
            self.y_m2 = self.y_m1;
            self.y_m1 = u64::from(c) + 16;
            if lemma.carriers.is_some() && !is_combining_mark(c) {
                self.out_base_m2 = self.out_base_m1;
                self.out_base_m1 = self.y_m1;
            }
        }
        if op.consumes() {
            self.i += 1;
            self.ins_run = 0;
        } else if matches!(op, Op::Ins(_)) {
            self.ins_run = self.ins_run.saturating_add(1);
        } else {
            self.done = true;
        }
    }

    fn advance(&self, lemma: &Input, op: Op, score: i64, node: usize) -> Self {
        let mut nst = *self;
        nst.score = score;
        nst.node = node;
        nst.step_in_place(lemma, op);
        nst
    }
}

struct UniTransducer {
    ops_at: Vec<(char, Vec<Op>)>,
    ops_end: Vec<Op>,
    vowels: Vec<char>,
    mask: usize,
    avg: Vec<i64>,
    encoding: Encoding,
    reverse: bool,
    decodable: (usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Encoding {
    Raw,
    Nfd,
}

// Reversing base-plus-mark units preserves base/mark locality. Leave any
// leading unattached marks in place so reversing twice is an involution.
fn reverse_units(cs: &[char]) -> Vec<char> {
    let lead = cs
        .iter()
        .position(|&c| !is_combining_mark(c))
        .unwrap_or(cs.len());
    let (leading, body) = cs.split_at(lead);
    let mut out = leading.to_vec();
    let mut end = body.len();
    for (i, &c) in body.iter().enumerate().rev() {
        if !is_combining_mark(c) {
            out.extend(body.get(i..end).unwrap_or_default());
            end = i;
        }
    }
    out
}

impl Encoding {
    fn orient(self, s: &str, reverse: bool) -> Vec<char> {
        match (self, reverse) {
            (Self::Raw, false) => s.chars().collect(),
            (Self::Raw, true) => s.chars().rev().collect(),
            (Self::Nfd, false) => s.nfd().collect(),
            (Self::Nfd, true) => reverse_units(&s.nfd().collect::<Vec<_>>()),
        }
    }

    fn decode(self, s: &str, reverse: bool) -> String {
        if reverse {
            nfc(&self.orient(s, true).into_iter().collect::<String>())
        } else {
            nfc(s)
        }
    }
}

struct Input {
    scalars: Vec<char>,
    vowels: Vec<bool>,
    carriers: Option<CarrierContext>,
}

impl Input {
    fn new(scalars: Vec<char>, vowels: &[char], encoding: Encoding) -> Self {
        Self {
            vowels: lemma_vowel_flags(&scalars, vowels),
            carriers: (encoding == Encoding::Nfd).then(|| CarrierContext::new(&scalars)),
            scalars,
        }
    }
}

struct CarrierContext {
    is_mark: Vec<bool>,
    host_idx: Vec<Option<usize>>,
    bases: Vec<char>,
    host_marks: Vec<u64>,
    edges: [u64; 3],
}

impl CarrierContext {
    fn new(scalars: &[char]) -> Self {
        let mut bases = Vec::new();
        let mut host_marks = Vec::new();
        let mut host_idx = Vec::with_capacity(scalars.len());
        let mut is_mark = Vec::with_capacity(scalars.len());
        for &c in scalars {
            let mark = is_combining_mark(c);
            if mark {
                if let Some(h) = host_marks.last_mut() {
                    *h = mix(*h, u64::from(c));
                }
            } else {
                bases.push(c);
                host_marks.push(1);
            }
            is_mark.push(mark);
            host_idx.push(bases.len().checked_sub(1));
        }
        let tag = |c: Option<&char>| c.map_or(2, |&c| u64::from(c) + 16);
        let mut tail = bases.iter().rev();
        let (last, prev, third) = (tag(tail.next()), tag(tail.next()), tag(tail.next()));
        let suf2 = mix(prev, last);
        let edges = [
            mix(tag(bases.first()), tag(bases.get(1))),
            suf2,
            mix(third, suf2),
        ];
        Self {
            is_mark,
            host_idx,
            bases,
            host_marks,
            edges,
        }
    }

    fn features(&self, st: &State) -> [u64; 13] {
        let n = self.bases.len();
        let i = self.host_idx.get(st.i).copied().flatten().map_or_else(
            || {
                if st.i >= self.host_idx.len() {
                    n as isize
                } else {
                    -1
                }
            },
            |i| i as isize,
        );
        let lookup = |d: isize| usize::try_from(i.saturating_add(d)).ok();
        let base = |d| {
            lookup(d)
                .and_then(|k| self.bases.get(k))
                .map_or(2, |&c| u64::from(c) + 16)
        };
        let marks = |d| {
            lookup(d)
                .and_then(|k| self.host_marks.get(k))
                .copied()
                .unwrap_or(0)
        };
        let (m2, m1, b, p1, p2) = (base(-2), base(-1), base(0), base(1), base(2));
        let k = usize::try_from(i).unwrap_or(0);
        let slot = mix(k.min(5) as u64, n.saturating_sub(k).min(5) as u64);
        let class = if st.i >= self.is_mark.len() {
            2
        } else {
            u64::from(self.is_mark.get(st.i).copied().unwrap_or(false))
        };
        let at = mix(class, slot);
        let [pref2, suf2, suf3] = self.edges;
        [
            mix(500, mix(class, mix(mix(m2, m1), b))),
            mix(501, mix(class, mix(b, mix(p1, p2)))),
            mix(502, mix(class, mix(m1, mix(b, p1)))),
            mix(503, at),
            mix(504, mix(at, b)),
            mix(505, mix(class, marks(-1))),
            mix(506, mix(at, marks(0))),
            mix(507, mix(class, marks(1))),
            mix(508, mix(at, pref2)),
            mix(509, mix(at, suf2)),
            mix(510, mix(at, suf3)),
            mix(511, mix(at, st.out_base_m1)),
            mix(512, mix(b, mix(st.out_base_m2, st.out_base_m1))),
        ]
    }
}

pub(super) fn fit_has_marks(codec: Codec, fit: &[&Row]) -> bool {
    codec == Codec::Identity
        && fit.iter().any(|r| {
            !r.unencodable
                && (r.lemma.nfd().any(is_combining_mark) || r.form.nfd().any(is_combining_mark))
        })
}

/// Sorted vowel inventory derived from `orth`: declared vowels plus any
/// precomposed stressed or folded letters whose base is a vowel. Using the
/// orthography's own mappings recognizes accented Greek vowels (`ά`, `ἄ`, …)
/// without misclassifying non-vowel NFD composites such as Russian `й`.
fn orthography_vowels(orth: flexion::Orthography<'_>) -> Vec<char> {
    let mut vowels: Vec<char> = orth.vowels.chars().collect();
    for &(stressed, base, _) in orth.stressed {
        if orth.is_vowel(base) || orth.is_vowel(orth.fold(base)) {
            vowels.push(stressed);
        }
    }
    for &(folded, plain) in orth.folded {
        if orth.is_vowel(plain) {
            vowels.push(folded);
        }
    }
    vowels.sort_unstable();
    vowels.dedup();
    vowels
}

fn lemma_vowel_flags(lemma: &[char], vowels: &[char]) -> Vec<bool> {
    lemma
        .iter()
        .map(|c| vowels.binary_search(c).is_ok())
        .collect()
}

fn extract_ctx(input: &Input, st: &State, bundle_h: u64, atom_hs: &[u64], out: &mut Vec<u64>) {
    out.clear();
    let lemma = &input.scalars;
    let n = lemma.len();
    let i = st.i;
    let ch = |idx: isize| -> u64 {
        if idx < 0 {
            1
        } else {
            usize::try_from(idx)
                .ok()
                .and_then(|u| lemma.get(u))
                .map_or(2, |&c| u64::from(c) + 16)
        }
    };
    let is_v = |idx: isize| -> u64 {
        usize::try_from(idx)
            .ok()
            .and_then(|u| input.vowels.get(u))
            .map_or(0, |&v| u64::from(v))
    };
    let ii = isize::try_from(i).unwrap_or(0);
    let (c_m3, c_m2, c_m1, c0, c_p1, c_p2, c_p3) = (
        ch(ii - 3),
        ch(ii - 2),
        ch(ii - 1),
        ch(ii),
        ch(ii + 1),
        ch(ii + 2),
        ch(ii + 3),
    );
    let v_win = (is_v(ii - 2) << 4)
        | (is_v(ii - 1) << 3)
        | (is_v(ii) << 2)
        | (is_v(ii + 1) << 1)
        | is_v(ii + 2);
    let ds = u64::try_from(i.min(5)).unwrap_or(5);
    let de = u64::try_from(n.saturating_sub(i).min(5)).unwrap_or(5);
    let zone: u64 = if i == 0 {
        0
    } else if i == n {
        3
    } else if i + 1 == n {
        2
    } else {
        1
    };
    let ir = u64::from(st.ins_run.min(6));
    let n_is = isize::try_from(n).unwrap_or(0);
    let l_pref2 = mix(ch(0), ch(1));
    let l_pref3 = mix(l_pref2, ch(2));
    let l_suf2 = mix(ch(n_is - 2), ch(n_is - 1));
    let l_suf3 = mix(ch(n_is - 3), l_suf2);
    let l_suf4 = mix(ch(n_is - 4), l_suf3);

    let f_c0 = mix(101, c0);
    let f_l1 = mix(102, mix(c_m1, c0));
    let f_r1 = mix(103, mix(c0, c_p1));
    let f_b1 = mix(104, mix(mix(c_m1, c0), c_p1));
    let f_l2 = mix(105, mix(mix(c_m2, c_m1), c0));
    let f_r2 = mix(106, mix(mix(c0, c_p1), c_p2));
    let f_l3 = mix(120, mix(mix(c_m3, c_m2), mix(c_m1, c0)));
    let f_r3 = mix(121, mix(mix(c0, c_p1), mix(c_p2, c_p3)));
    let f_pos = mix(107, mix(ds, de));
    let f_cpos = mix(108, mix(c0, mix(ds, de)));
    let f_y1 = mix(109, mix(st.y_m1, c0));
    let f_y2 = mix(110, mix(mix(st.y_m2, st.y_m1), c0));
    let f_y3 = mix(122, mix(mix(st.y_m3, st.y_m2), mix(st.y_m1, zone)));
    let f_y2z = mix(111, mix(mix(st.y_m2, st.y_m1), zone));
    let f_pop = mix(112, mix(st.prev_op, c0));
    let f_pop2 = mix(123, mix(mix(st.prev2_op, st.prev_op), c0));
    let f_pop_y = mix(113, mix(st.prev_op, st.y_m1));
    let f_ir = mix(114, mix(ir, mix(zone, st.y_m1)));
    let f_lsuf = mix(115, mix(zone, l_suf3));
    let f_lsuf4 = mix(124, mix(c0, l_suf4));
    let f_lpref = mix(116, mix(zone, l_pref3));
    let f_ends = mix(117, mix(l_pref2, l_suf2));
    let f_vw = mix(125, mix(v_win, zone));

    out.extend_from_slice(&[
        f_c0, f_l1, f_r1, f_b1, f_l2, f_r2, f_l3, f_r3, f_pos, f_cpos, f_y1, f_y2, f_y3, f_y2z,
        f_pop, f_pop2, f_pop_y, f_ir, f_lsuf, f_lsuf4, f_lpref, f_ends, f_vw,
    ]);

    out.push(mix(200, bundle_h));
    for &lf in &[
        f_c0, f_l1, f_r1, f_b1, f_l2, f_r2, f_cpos, f_y1, f_y2, f_y3, f_y2z, f_pop, f_pop2, f_ir,
        f_lsuf, f_lsuf4, f_lpref, f_ends, f_vw,
    ] {
        out.push(mix(bundle_h, lf));
    }

    for &ah in atom_hs {
        out.push(mix(300, ah));
        for &lf in &[
            f_c0, f_l1, f_r1, f_b1, f_cpos, f_y1, f_y2z, f_y3, f_pop, f_ir, f_lsuf, f_lpref, f_vw,
        ] {
            out.push(mix(ah, lf));
        }
    }

    if atom_hs.len() <= 7 {
        for (a_idx, &ah) in atom_hs.iter().enumerate() {
            for &bh in atom_hs.get(a_idx + 1..).unwrap_or_default() {
                let ph = mix(ah, bh);
                out.push(mix(400, ph));
                out.push(mix(ph, f_cpos));
                out.push(mix(ph, f_y2z));
                out.push(mix(ph, f_ir));
                out.push(mix(ph, f_lsuf));
            }
        }
    }
    if let Some(carriers) = &input.carriers {
        let fs = carriers.features(st);
        out.extend(fs);
        out.extend(fs.map(|f| mix(bundle_h, f)));
        for &ah in atom_hs {
            out.extend(fs.map(|f| mix(ah, f)));
        }
    }
}

fn allowed_ops<'a>(
    ops_at: &'a [(char, Vec<Op>)],
    ops_end: &'a [Op],
    lemma: &[char],
    i: usize,
    ins_run: u8,
) -> &'a [Op] {
    if let Some(&c) = lemma.get(i) {
        match ops_at.binary_search_by_key(&c, |(k, _)| *k) {
            Ok(pos) => ops_at
                .get(pos)
                .map_or(&[Op::Copy, Op::Del][..], |(_, v)| v.as_slice()),
            Err(_) => &[Op::Copy, Op::Del],
        }
    } else if ins_run >= MAX_INS_RUN {
        ops_end.get(..1).unwrap_or(&[Op::End])
    } else {
        ops_end
    }
}

#[inline]
fn score_slice(weights: &[i64], mask: usize, ctx: &[u64], op: Op) -> i64 {
    let oh = mix(0x517c_c1b7_2722_0a95, op.tag());
    let mut s = 0i64;
    for &f in ctx {
        let idx = (usize::try_from(mix(f, oh) & (mask as u64)).unwrap_or(0)) & mask;
        s = s.saturating_add(weights.get(idx).copied().unwrap_or(0));
    }
    s
}

#[inline]
fn score_live(weights: &[i32], mask: usize, ctx: &[u64], op: Op) -> i64 {
    let oh = mix(0x517c_c1b7_2722_0a95, op.tag());
    let mut s = 0i64;
    for &f in ctx {
        let idx = (usize::try_from(mix(f, oh) & (mask as u64)).unwrap_or(0)) & mask;
        s = s.saturating_add(i64::from(weights.get(idx).copied().unwrap_or(0)));
    }
    s
}

#[allow(clippy::too_many_arguments)]
fn update_ops_live(
    w: &mut [i32],
    acc: &mut [i64],
    mask: usize,
    step: i64,
    input: &Input,
    bh: u64,
    ahs: &[u64],
    ops: &[Op],
    delta: i32,
) {
    let mut st = State::init();
    let mut ctx = Vec::with_capacity(320);
    let d64 = i64::from(delta).saturating_mul(step);
    for &op in ops {
        extract_ctx(input, &st, bh, ahs, &mut ctx);
        let oh = mix(0x517c_c1b7_2722_0a95, op.tag());
        for &f in &ctx {
            let idx = (usize::try_from(mix(f, oh) & (mask as u64)).unwrap_or(0)) & mask;
            if let Some(slot) = w.get_mut(idx) {
                *slot = slot.saturating_add(delta);
            }
            if let Some(slot) = acc.get_mut(idx) {
                *slot = slot.saturating_add(d64);
            }
        }
        if op == Op::End {
            break;
        }
        st.step_in_place(input, op);
    }
}

struct BeamResult {
    score: i64,
    ops: Vec<Op>,
}

/// Insert `(score, parent, op)` into a `score`-descending top-`beam_k` buffer
/// without allocating beyond `beam_k + 1` entries, preserving insertion order
/// on equal scores (matching stable descending sort).
fn push_top_k(
    top: &mut Vec<(i64, usize, Option<Op>)>,
    beam_k: usize,
    item: (i64, usize, Option<Op>),
) {
    if beam_k == 0 {
        return;
    }
    if top.len() == beam_k && top.last().is_some_and(|&(last_sc, _, _)| item.0 <= last_sc) {
        return;
    }
    let pos = top
        .iter()
        .position(|&(sc, _, _)| item.0 > sc)
        .unwrap_or(top.len());
    top.insert(pos, item);
    if top.len() > beam_k {
        top.pop();
    }
}

#[allow(clippy::too_many_arguments)]
fn beam_search(
    ops_at: &[(char, Vec<Op>)],
    ops_end: &[Op],
    input: &Input,
    bh: u64,
    ahs: &[u64],
    beam_k: usize,
    score_fn: impl Fn(&[u64], Op) -> i64,
) -> Vec<BeamResult> {
    beam_with_trace(ops_at, ops_end, input, bh, ahs, beam_k, score_fn, |_| {})
}

#[allow(clippy::too_many_arguments)]
fn beam_with_trace(
    ops_at: &[(char, Vec<Op>)],
    ops_end: &[Op],
    input: &Input,
    bh: u64,
    ahs: &[u64],
    beam_k: usize,
    score_fn: impl Fn(&[u64], Op) -> i64,
    mut observe: impl FnMut(&[(i64, usize, Option<Op>)]),
) -> Vec<BeamResult> {
    let lemma = &input.scalars;
    let max_steps = max_beam_steps(lemma.len());
    let max_nodes = beam_k.saturating_mul(max_steps).saturating_add(1);
    let mut beam = vec![State::init()];
    let mut next_beam = Vec::with_capacity(beam_k);
    let mut top: Vec<(i64, usize, Option<Op>)> = Vec::with_capacity(beam_k.saturating_add(1));
    // Backpointer arena: node 0 is the empty root; only surviving top-`beam_k`
    // transitions are recorded, with capacity capped at `beam_k * max_steps + 1`.
    let mut nodes: Vec<(usize, Op)> = Vec::with_capacity(16.min(max_nodes));
    nodes.push((0, Op::End));
    let mut ctx = Vec::with_capacity(320);
    for _ in 0..max_steps {
        if beam.iter().all(|s| s.done) {
            break;
        }
        top.clear();
        for (parent_idx, st) in beam.iter().enumerate() {
            if st.done {
                push_top_k(&mut top, beam_k, (st.score, parent_idx, None));
                continue;
            }
            let cands = allowed_ops(ops_at, ops_end, lemma, st.i, st.ins_run);
            extract_ctx(input, st, bh, ahs, &mut ctx);
            for &op in cands {
                if matches!(op, Op::Ins(_)) && st.ins_run >= MAX_INS_RUN {
                    continue;
                }
                if op == Op::End && st.i < lemma.len() {
                    continue;
                }
                if op.consumes() && st.i >= lemma.len() {
                    continue;
                }
                let sc = st.score.saturating_add(score_fn(&ctx, op));
                push_top_k(&mut top, beam_k, (sc, parent_idx, Some(op)));
            }
        }
        observe(&top);
        next_beam.clear();
        for &(sc, parent_idx, maybe_op) in &top {
            let Some(&parent) = beam.get(parent_idx) else {
                continue;
            };
            match maybe_op {
                None => next_beam.push(parent),
                Some(op) => {
                    let node_id = nodes.len();
                    if nodes.len() == nodes.capacity() {
                        let remaining = max_nodes.saturating_sub(nodes.len());
                        let grow = nodes.capacity().max(16).min(remaining);
                        if grow > 0 {
                            nodes.reserve_exact(grow);
                        }
                    }
                    nodes.push((parent.node, op));
                    next_beam.push(parent.advance(input, op, sc, node_id));
                }
            }
        }
        std::mem::swap(&mut beam, &mut next_beam);
    }
    beam.into_iter()
        .filter(|s| s.done)
        .map(|s| {
            let mut ops = Vec::new();
            let mut cur = s.node;
            while cur != 0 {
                let Some(&(prev, op)) = nodes.get(cur) else {
                    break;
                };
                ops.push(op);
                cur = prev;
            }
            ops.reverse();
            BeamResult {
                score: s.score,
                ops,
            }
        })
        .collect()
}

impl UniTransducer {
    fn train(
        orth: flexion::Orthography<'_>,
        rows: &[&Row],
        encoding: Encoding,
        reverse: bool,
    ) -> Self {
        let rows: Vec<&Row> = rows.iter().copied().filter(|r| !r.unencodable).collect();
        let orient = |s: &str| encoding.orient(s, reverse);
        let vowels = orthography_vowels(orth);
        let lems: Vec<_> = rows
            .iter()
            .map(|r| Input::new(orient(&r.lemma), &vowels, encoding))
            .collect();
        let forms: Vec<Vec<char>> = rows.iter().map(|r| orient(&r.form)).collect();
        let carrier_aware = encoding == Encoding::Nfd;

        // 3 EM iterations of character-action alignment; oversized pairs return
        // `None` and are skipped rather than emitting unreachable paths.
        let mut alignments: Vec<Option<Vec<Op>>> = lems
            .iter()
            .zip(&forms)
            .map(|(l, f)| align_ops(&l.scalars, f, None, carrier_aware))
            .collect();
        for _ in 0..2 {
            let mut counts: BTreeMap<(char, Op), f64> = BTreeMap::new();
            let mut totals: BTreeMap<char, f64> = BTreeMap::new();
            for (l, maybe_ops) in lems.iter().zip(&alignments) {
                let Some(ops) = maybe_ops else {
                    continue;
                };
                let mut i = 0usize;
                for &op in ops {
                    if op == Op::End {
                        break;
                    }
                    let c = l.scalars.get(i).copied().unwrap_or('\0');
                    *counts.entry((c, op)).or_default() += 1.0;
                    *totals.entry(c).or_default() += 1.0;
                    if op.consumes() {
                        i += 1;
                    }
                }
            }
            let costs: BTreeMap<(char, Op), f64> = counts
                .into_iter()
                .map(|((c, op), cnt)| {
                    let tot = totals.get(&c).copied().unwrap_or(1.0);
                    ((c, op), -((cnt + 0.1) / (tot + 1.0)).ln())
                })
                .collect();
            alignments = lems
                .iter()
                .zip(&forms)
                .map(|(l, f)| align_ops(&l.scalars, f, Some(&costs), carrier_aware))
                .collect();
        }
        // Only alignments reachable by `beam_search` (within `MAX_INS_RUN` and
        // `max_beam_steps`) populate the action inventory and perceptron updates.
        for (l, slot) in lems.iter().zip(&mut alignments) {
            if slot
                .as_deref()
                .is_some_and(|ops| !is_decodable_gold(l.scalars.len(), ops))
            {
                *slot = None;
            }
        }

        let decodable = (alignments.iter().flatten().count(), rows.len());
        let mut ops_map: BTreeMap<char, BTreeSet<Op>> = BTreeMap::new();
        let mut ops_end_set: BTreeSet<Op> = BTreeSet::from([Op::End]);
        for (l, maybe_ops) in lems.iter().zip(&alignments) {
            let Some(ops) = maybe_ops else {
                continue;
            };
            let mut i = 0usize;
            for &op in ops {
                if op == Op::End {
                    break;
                }
                if let Some(&c) = l.scalars.get(i) {
                    ops_map
                        .entry(c)
                        .or_insert_with(|| BTreeSet::from([Op::Copy, Op::Del]))
                        .insert(op);
                } else {
                    ops_end_set.insert(op);
                }
                if op.consumes() {
                    i += 1;
                }
            }
        }
        let ops_at: Vec<(char, Vec<Op>)> = ops_map
            .into_iter()
            .map(|(c, s)| (c, s.into_iter().collect()))
            .collect();
        let mut ops_end = vec![Op::End];
        ops_end.extend(ops_end_set.into_iter().filter(|&o| o != Op::End));

        let meta: Vec<(u64, Vec<u64>)> = rows
            .iter()
            .map(|r| {
                let bh = hash(&r.bundle.canonical);
                let ahs = bundle_atoms(&r.bundle)
                    .into_iter()
                    .map(|a| hash(&a))
                    .collect();
                (bh, ahs)
            })
            .collect();

        let size = 1usize << HASH_BITS;
        let mask = size - 1;
        let mut w = vec![0i32; size];
        let mut acc = vec![0i64; size];
        let mut step = 1i64;
        let n = rows.len();
        if n > 0 {
            let mut order: Vec<usize> = (0..n).collect();
            for epoch in 0..TRAIN_EPOCHS {
                // Deterministic Fisher-Yates permutation so every training row
                // is visited exactly once per epoch regardless of `n`.
                for j in (1..n).rev() {
                    let seed = mix(
                        u64::try_from(epoch).unwrap_or(0),
                        u64::try_from(j).unwrap_or(0),
                    );
                    let k =
                        usize::try_from(seed % (u64::try_from(j + 1).unwrap_or(1))).unwrap_or(0);
                    order.swap(j, k);
                }
                for &idx in &order {
                    let (Some(lem), Some(Some(gold)), Some((bh, ahs))) =
                        (lems.get(idx), alignments.get(idx), meta.get(idx))
                    else {
                        continue;
                    };
                    let beam =
                        beam_search(&ops_at, &ops_end, lem, *bh, ahs, TRAIN_BEAM, |ctx, op| {
                            score_live(&w, mask, ctx, op)
                        });
                    let pred = beam.into_iter().next().map(|s| s.ops).unwrap_or_default();
                    if pred != *gold {
                        #[cfg(feature = "research")]
                        probe::update(lem, &pred, gold, encoding, reverse);
                        update_ops_live(&mut w, &mut acc, mask, step, lem, *bh, ahs, gold, 1);
                        update_ops_live(&mut w, &mut acc, mask, step, lem, *bh, ahs, &pred, -1);
                    }
                    step = step.saturating_add(1);
                }
            }
        }
        for (a, &wi) in acc.iter_mut().zip(&w) {
            *a = step.saturating_mul(i64::from(wi)).saturating_sub(*a);
        }
        Self {
            ops_at,
            ops_end,
            vowels,
            mask,
            avg: acc,
            encoding,
            reverse,
            decodable,
        }
    }

    fn beam_candidates(&self, codec: Codec, bundle: &Bundle, lemma: &str) -> Vec<(String, i64)> {
        let input = Input::new(
            self.encoding.orient(lemma, self.reverse),
            &self.vowels,
            self.encoding,
        );
        let bh = hash(&bundle.canonical);
        let ahs: Vec<u64> = bundle_atoms(bundle).into_iter().map(|a| hash(&a)).collect();
        let beam = beam_search(
            &self.ops_at,
            &self.ops_end,
            &input,
            bh,
            &ahs,
            INFER_BEAM,
            |ctx, op| score_slice(&self.avg, self.mask, ctx, op),
        );
        let mut out: Vec<(String, i64)> = Vec::new();
        for st in beam {
            let raw = apply_ops(&input.scalars, &st.ops);
            let form = self.encoding.decode(&raw, self.reverse);
            if !form.is_empty()
                && codec.is_valid_encoded(&form)
                && !out.iter().any(|(f, _)| *f == form)
            {
                out.push((form, st.score));
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Policy {
    Replace,
    VoteBalanced,
    VoteStrong,
    /// Strict 2-of-3 consensus: overrides a valid incumbent only when both
    /// L→R and R→L independently propose the same alternative and its combined
    /// score exceeds the incumbent's `2.2` floor.
    VoteConsensus,
}

const POLICIES: [Policy; 4] = [
    Policy::Replace,
    Policy::VoteBalanced,
    Policy::VoteStrong,
    Policy::VoteConsensus,
];

impl Policy {
    fn incumbent_weight(self) -> Option<f64> {
        match self {
            Self::Replace => None,
            Self::VoteBalanced => Some(1.1),
            Self::VoteStrong => Some(1.6),
            Self::VoteConsensus => Some(2.2),
        }
    }
}

fn combine_candidates(
    policy: Policy,
    codec: Codec,
    f_cands: &[(String, i64)],
    b_cands: &[(String, i64)],
    incumbent: Option<&str>,
) -> Option<String> {
    let mut scores: BTreeMap<String, (f64, u8)> = BTreeMap::new();
    for (dir_bit, cands) in [(1u8, f_cands), (2u8, b_cands)] {
        // Filter non-canonical / undecodable entries before computing `top`
        // and `rank` so invalid candidates can never distort score normalization.
        let valid: Vec<(&str, i64)> = cands
            .iter()
            .filter(|(form, _)| !form.is_empty() && codec.is_valid_encoded(form))
            .map(|(form, sc)| (form.as_str(), *sc))
            .collect();
        let top = valid
            .first()
            .map_or(1.0, |&(_, s)| (s as f64).abs().max(1.0));
        for (rank, (form, sc)) in valid.into_iter().enumerate() {
            let weight = (sc as f64) / top + 1.0 / ((rank + 1) as f64);
            let entry = scores.entry(form.to_string()).or_default();
            entry.0 += weight;
            entry.1 |= dir_bit;
        }
    }
    let valid_inc = incumbent
        .map(nfc)
        .filter(|k| !k.is_empty() && codec.is_valid_encoded(k));
    if let (Some(w), Some(key)) = (policy.incumbent_weight(), valid_inc.as_ref()) {
        let entry = scores.entry(key.clone()).or_default();
        entry.0 += w;
        if policy == Policy::VoteConsensus {
            // A negative beam entry must not erode the incumbent below its floor.
            entry.0 = entry.0.max(w);
        }
    }
    if policy == Policy::VoteConsensus
        && let Some(inc) = valid_inc.as_ref()
    {
        let inc_score = scores.get(inc).map_or(0.0, |&(sc, _)| sc);
        // Require a margin above `1e-12` so mathematically equal sums that
        // differ only in floating-point rounding never override the incumbent.
        scores.retain(|form, &mut (sc, mask)| {
            form == inc || (mask == 0b11 && sc > inc_score + 1e-12)
        });
    }
    scores
        .into_iter()
        .max_by(|(fa, (sa, _)), (fb, (sb, _))| sa.total_cmp(sb).then_with(|| fb.cmp(fa)))
        .map(|(f, _)| f)
        .or(valid_inc)
}

struct BidirTransducer {
    policy: Policy,
    codec: Codec,
    fwd: UniTransducer,
    bwd: UniTransducer,
    ranker: Option<rank::Model>,
}

impl BidirTransducer {
    fn train(orth: flexion::Orthography<'_>, codec: Codec, rows: &[&Row], plan: Plan) -> Self {
        Self {
            policy: plan.policy,
            codec,
            fwd: UniTransducer::train(orth, rows, plan.encoding, false),
            bwd: UniTransducer::train(orth, rows, plan.encoding, true),
            ranker: None,
        }
    }

    pub(super) fn predict(
        &self,
        bundle: &Bundle,
        lemma: &str,
        incumbent: Option<&str>,
    ) -> Option<String> {
        let f = self.fwd.beam_candidates(self.codec, bundle, lemma);
        let b = self.bwd.beam_candidates(self.codec, bundle, lemma);
        #[cfg(feature = "research")]
        super::study::beams(&f, &b);
        let vote = combine_candidates(self.policy, self.codec, &f, &b, incumbent)?;
        if let Some(ranker) = &self.ranker {
            return Some(ranker.choose(bundle, lemma, incumbent, [&f, &b], &vote, self.codec));
        }
        Some(vote)
    }
}

fn is_eligible(model: &PartModel<'_>) -> bool {
    match &model.mode {
        Mode::Flat {
            origin: FlatOrigin::Plain | FlatOrigin::Heads(..) | FlatOrigin::Densified(_),
            ..
        } => true,
        // Cap Factored transducer CV at 1,000 flat cells and restrict to
        // `FactoredOrigin::Selected` (excluding `fit80` high-cell tables and
        // stem-promoted parts).
        Mode::Factored {
            fit80: false,
            origin: FactoredOrigin::Selected,
            ..
        } => model.flat.cells.len() <= 1000,
        _ => false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Plan {
    // In a tie prefer the cheaper incumbent encoding.
    policy: Policy,
    encoding: Encoding,
}

impl Plan {
    fn label(self) -> String {
        let prefix = if self.encoding == Encoding::Nfd {
            "Nfd"
        } else {
            ""
        };
        format!("{prefix}{:?}", self.policy)
    }
}

pub(super) struct Transducer {
    bidir: Option<BidirTransducer>,
    repair: Option<Carrier>,
}

impl Transducer {
    pub(super) fn remove_ranker(&mut self) {
        if let Some(td) = &mut self.bidir {
            td.ranker = None;
        }
    }

    pub(super) fn predict(
        &self,
        b: &Bundle,
        lemma: &str,
        incumbent: Option<&str>,
    ) -> Option<String> {
        let base = match &self.bidir {
            Some(td) => td.predict(b, lemma, incumbent)?,
            None => incumbent?.to_owned(),
        };
        #[cfg(feature = "research")]
        super::study::vote(&base);
        Some(
            self.repair
                .as_ref()
                .and_then(|r| r.repair(b, lemma, &base))
                .unwrap_or(base),
        )
    }

    pub(super) fn summary(&self) -> String {
        let bidir = self.bidir.as_ref().map(|td| {
            Plan {
                encoding: td.fwd.encoding,
                policy: td.policy,
            }
            .label()
        });
        match (bidir, self.repair.is_some()) {
            (Some(label), true) => format!("CarrierRepair({label})"),
            (None, true) => "CarrierRepair(incumbent)".into(),
            (Some(label), false) => format!("BiDir({label})"),
            (None, false) => "BiDir(incumbent)".into(),
        }
    }
}

struct HeldFold<'r, 's> {
    fit: Vec<&'r Row>,
    held: Vec<&'r Row>,
    orth: flexion::Orthography<'s>,
    answers: BTreeMap<Option<Plan>, Vec<Option<String>>>,
}

fn repair_evidence(codec: Codec, folds: &[HeldFold<'_, '_>], plan: Option<Plan>) -> CvEvidence {
    let mut evidence = CvEvidence::default();
    for fold in folds {
        let (Some(carrier), Some(answers)) =
            (Carrier::fit(codec, &fold.fit), fold.answers.get(&plan))
        else {
            break;
        };
        let wins = fold
            .held
            .iter()
            .zip(answers)
            .map(|(row, ans)| super::row_right(ans.as_deref(), row))
            .collect::<Vec<_>>();
        let count = wins.iter().filter(|&&w| w).count();
        if !evidence.record_fold(fold.orth, &wins, count, &fold.held, |i, row| {
            let base = answers.get(i)?.as_deref()?;
            carrier
                .repair(&row.bundle, &row.lemma, base)
                .or_else(|| Some(base.to_owned()))
        }) {
            break;
        }
    }
    evidence
}

type FoldAnswers<'r> = BTreeMap<&'r str, (bool, Vec<Option<String>>)>;

/// Train the exact pre-transducer deployment pipeline on an outer fold's fit
/// rows across the whole corpus (`cache`: with fold-local inferred orthography
/// and inner holdout divisor `div * 5`) and return each requested part's
/// incumbent predictions on its outer-fold `held` rows, together with the
/// fold-local raw-transducer eligibility flag. The analogy gate runs for the requested parts only: no
/// other part's model is read.
///
/// Because this runs [`learn_pre_transducer`] directly on outer-fold training
/// data without consulting any full-data [`PartModel`] or held-out row, both
/// fold eligibility and fold incumbent answers have zero CV leakage and exact
/// deployment fidelity across every pre-transducer stage (copy-harmony, stem
/// CV, compound heads + `beats_head`, aligned edges, densification, and
/// residual analogy).
fn fold_incumbent_answers<'r>(
    infer: Option<&script::Spelling>,
    codec: Codec,
    cache: &mut FoldFlatCache<'_, '_, 'r>,
    held_by_part: &[(&'r str, &[&'r Row])],
) -> Result<FoldAnswers<'r>, String> {
    let fits = FoldFits::of(cache, infer);
    let wanted: Vec<&str> = held_by_part.iter().map(|&(part, _)| part).collect();
    let fold_models = learn_pre_transducer(
        cache.orths.base,
        infer,
        codec,
        cache,
        &mut fits.caches(),
        Some(&wanted),
        &mut Vec::new(),
    )?;
    Ok(held_by_part
        .iter()
        .filter_map(|&(part, held)| {
            let model = fold_models.get(part)?;
            let ans = answer_iter(
                held.iter()
                    .map(|r| (part, Some(model), r.lemma.as_str(), &r.bundle)),
            );
            Some((part, (is_eligible(model), ans)))
        })
        .collect())
}

/// Gate each part's transducer on `flat_cache`'s folds; `inner` holds the
/// caches inside them ([`super::FoldFits`]), shared with the analogy gate's
/// fold incumbents.
#[allow(clippy::too_many_arguments)]
pub(super) fn select<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    codec: Codec,
    flat_cache: &FoldFlatCache<'_, '_, 'r>,
    inner: &mut [FoldFlatCache<'_, '_, 'r>],
    learned: &mut BTreeMap<&'r str, PartModel<'s>>,
    ranked: bool,
    log: &mut Vec<String>,
) -> Result<(), String> {
    let mut proposals = ranked.then(rank::Training::default);
    let div = flat_cache.div();
    let parts = flat_cache.parts;
    // Admit parts to outer CV strictly from unlabeled row count (`>= 200`) so
    // full-data gold labels never influence CV admission; fold-local
    // `is_eligible` gates each fold (dropping `fit80` / stem-promoted /
    // `CopySeeded` parts on fold 0), and full-data `is_eligible` gates final
    // installation only.
    let candidate_parts: Vec<&'r str> = parts
        .iter()
        .filter_map(|(&part, part_rows)| (part_rows.len() >= 200).then_some(part))
        .collect();
    if candidate_parts.is_empty() {
        return Ok(());
    }
    let mut ev: BTreeMap<&'r str, BTreeMap<Plan, CvEvidence>> = BTreeMap::new();
    let mut repair_folds = BTreeMap::<&str, Vec<HeldFold<'_, '_>>>::new();
    let mut active: BTreeMap<_, BTreeSet<_>> = candidate_parts
        .iter()
        .map(|&part| {
            let plans = [Encoding::Raw, Encoding::Nfd]
                .into_iter()
                .filter(|&encoding| encoding == Encoding::Raw || codec == Codec::Identity)
                .flat_map(|encoding| POLICIES.map(|policy| Plan { encoding, policy }))
                .collect();
            (part, plans)
        })
        .collect();
    let mut can_repair = if codec == Codec::Identity {
        candidate_parts.iter().copied().collect::<BTreeSet<_>>()
    } else {
        BTreeSet::new()
    };
    for fold in 0..5u64 {
        let mut round_parts: Vec<(&'r str, Vec<&'r Row>, Vec<&'r Row>)> = Vec::new();
        for &part in &candidate_parts {
            let Some(act) = active.get_mut(part) else {
                continue;
            };
            if act.is_empty() && !can_repair.contains(part) {
                continue;
            }
            let Some(part_rows) = parts.get(part) else {
                act.clear();
                can_repair.remove(part);
                continue;
            };
            let (held, fit) = partition_fold(orthography, part_rows, fold, div);
            if held.len() < 20 || fit.len() < 100 {
                act.clear();
                can_repair.remove(part);
                continue;
            }
            round_parts.push((part, held, fit));
        }
        if round_parts.is_empty() {
            break;
        }
        let Some(cache) = usize::try_from(fold).ok().and_then(|i| inner.get_mut(i)) else {
            break;
        };
        let fold_orth = cache.orths.base;
        let held_refs: Vec<(&'r str, &[&'r Row])> = round_parts
            .iter()
            .map(|(part, held, _)| (*part, held.as_slice()))
            .collect();
        let fold_base_ans = fold_incumbent_answers(infer, codec, cache, &held_refs)?;
        for (part, held, fit) in round_parts {
            let Some((raw_ok, base_ans)) = fold_base_ans.get(part) else {
                if let Some(act) = active.get_mut(part) {
                    act.clear();
                }
                can_repair.remove(part);
                continue;
            };
            let base_ok: Vec<bool> = base_ans
                .iter()
                .zip(&held)
                .map(|(a, r)| super::row_right(a.as_deref(), r))
                .collect();
            let base_count = base_ok.iter().filter(|&&x| x).count();
            let Some(part_active) = active.get_mut(part) else {
                continue;
            };
            let marked = (can_repair.contains(part)
                || part_active.iter().any(|p| p.encoding == Encoding::Nfd))
                && fit_has_marks(codec, &fit);
            if !marked {
                part_active.retain(|p| p.encoding == Encoding::Raw);
                can_repair.remove(part);
                repair_folds.remove(part);
            }
            if !raw_ok {
                if !part_active.is_empty() {
                    log.push(format!(
                        "  {part}: BiDir ineligible on fold {fold} (fold incumbent mode)"
                    ));
                }
                part_active.clear();
            }
            let save = can_repair.contains(part);
            let mut answers = BTreeMap::new();
            if save {
                answers.insert(None, base_ans.clone());
            }
            let part_ev = ev.entry(part).or_default();
            for encoding in [Encoding::Raw, Encoding::Nfd] {
                if !part_active.iter().any(|p| p.encoding == encoding) {
                    continue;
                }
                let fwd = UniTransducer::train(fold_orth, &fit, encoding, false);
                let bwd = UniTransducer::train(fold_orth, &fit, encoding, true);
                log.push(format!(
                    "  {part}: {encoding:?} fold {fold} decodable F={}/{} B={}/{}",
                    fwd.decodable.0, fwd.decodable.1, bwd.decodable.0, bwd.decodable.1
                ));
                let candidates: Vec<_> = held
                    .iter()
                    .map(|r| {
                        (
                            fwd.beam_candidates(codec, &r.bundle, &r.lemma),
                            bwd.beam_candidates(codec, &r.bundle, &r.lemma),
                        )
                    })
                    .collect();
                for policy in POLICIES {
                    let plan = Plan { encoding, policy };
                    if !part_active.contains(&plan) {
                        continue;
                    }
                    let predicted: Vec<_> = candidates
                        .iter()
                        .zip(base_ans)
                        .map(|((f, b), base)| {
                            combine_candidates(policy, codec, f, b, base.as_deref())
                        })
                        .collect();
                    let kept = part_ev.entry(plan).or_default().record_fold(
                        fold_orth,
                        &base_ok,
                        base_count,
                        &held,
                        |i, _| predicted.get(i).cloned().flatten(),
                    );
                    if !kept {
                        part_active.remove(&plan);
                    } else if save {
                        answers.insert(Some(plan), predicted);
                    }
                }
                if let Some(training) = &mut proposals {
                    training.record(part, fold, encoding, &held, base_ans, candidates);
                }
            }
            if save {
                repair_folds.entry(part).or_default().push(HeldFold {
                    fit,
                    held,
                    orth: fold_orth,
                    answers,
                });
            }
        }
    }
    for &part in &candidate_parts {
        let (Some(part_rows), Some(part_ev), Some(model)) =
            (parts.get(part), ev.get(part), learned.get_mut(part))
        else {
            continue;
        };
        for (plan, e) in part_ev {
            if e.folds.len() == 5 {
                log.push(format!(
                    "  {part}: transducer CV ({}) gain={:+} winL={} loseL={} {:?}",
                    plan.label(),
                    e.gain(),
                    e.winning_lemmas,
                    e.losing_lemmas,
                    e.folds
                ));
            }
        }
        // In a tie, prefer the cheaper Raw encoding.
        let best = part_ev
            .iter()
            .filter(|&(_, e)| is_eligible(model) && e.passes(2, 3))
            .max_by_key(|&(p, e)| (e.gain(), p.encoding == Encoding::Raw, p.policy));
        let plan = best.map(|(&p, _)| p);
        let mut gain = best.map_or(0, |(_, e)| e.gain());
        let repair = repair_folds.remove(part).and_then(|folds| {
            if folds.len() != 5 {
                return None;
            }
            let e = repair_evidence(codec, &folds, plan);
            if e.folds.len() == 5 {
                log.push(format!(
                    "  {part}: repair CV over {} gain={:+} winL={} loseL={} {:?}",
                    plan.map_or_else(|| "incumbent".into(), Plan::label),
                    e.gain(),
                    e.winning_lemmas,
                    e.losing_lemmas,
                    e.folds
                ));
            }
            if !e.passes(2, 3) {
                return None;
            }
            let carrier = Carrier::fit(codec, part_rows)?;
            gain = gain.saturating_add(e.gain());
            Some(carrier)
        });
        if plan.is_some() || repair.is_some() {
            let td = Transducer {
                bidir: plan.map(|p| BidirTransducer::train(orthography, codec, part_rows, p)),
                repair,
            };
            log.push(format!(
                "  {part}: transducer CV accepted ({}, +{gain} rows)",
                td.summary()
            ));
            model.transducer = Some(Box::new(td));
        }
    }
    if let Some(training) = proposals {
        training.install(orthography, flat_cache.rows, div, learned, log);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{bundle, learn_pre_transducer_on, with_caches};
    use super::*;

    fn mk_row(lemma: &str, cell: &str, form: &str) -> Row {
        Row {
            lemma: lemma.into(),
            bundle: bundle(cell).expect("bundle"),
            raw: cell.into(),
            form: form.into(),
            unencodable: false,
        }
    }

    #[test]
    fn reversed_nfd_units_stay_attached_and_round_trip() {
        let word = "\u{301}báç";
        let reversed: String = Encoding::Nfd.orient(word, true).into_iter().collect();
        assert_eq!(reversed, "\u{301}c\u{327}a\u{301}b");
        assert_eq!(Encoding::Nfd.decode(&reversed, true), nfc(word));
    }

    #[test]
    fn nfd_alignment_and_beam_handle_marks_as_separate_edits() {
        let source = ['a', '\u{301}', 'b'];
        let target = ['a', 'c', 'b'];
        let ops = align_ops(&source, &target, None, true).expect("alignment");
        assert!(ops.contains(&Op::Del));
        assert!(!ops.contains(&Op::Sub('c')));
        assert_eq!(apply_ops(&source, &ops), "acb");
        let orth = flexion::Orthography::default();
        let rows: Vec<_> = ['b', 'd', 'f', 'g', 'h', 'j', 'k', 'l']
            .into_iter()
            .map(|c| mk_row(&format!("{c}at"), "V;PL", &format!("{c}át")))
            .collect();
        let fit: Vec<_> = rows.iter().collect();
        let nfd_plan = Plan {
            policy: Policy::Replace,
            encoding: Encoding::Nfd,
        };
        let raw_plan = Plan {
            policy: Policy::Replace,
            encoding: Encoding::Raw,
        };
        let nfd_td = BidirTransducer::train(orth, Codec::Identity, &fit, nfd_plan);
        let raw_td = BidirTransducer::train(orth, Codec::Identity, &fit, raw_plan);
        assert_eq!(nfd_td.fwd.encoding, Encoding::Nfd);
        assert!(
            nfd_td
                .fwd
                .ops_at
                .iter()
                .any(|(_, ops)| ops.contains(&Op::Ins('\u{301}')))
        );
        assert!(
            !nfd_td
                .fwd
                .ops_at
                .iter()
                .any(|(_, ops)| ops.contains(&Op::Sub('á')))
        );
        // Unseen vowel `'i'` copies its carrier while NFD inserts the acute mark;
        // Raw only learned `a -> Sub('á')` and cannot produce `"bít"`.
        assert_eq!(
            nfd_td.predict(&rows[0].bundle, "bit", None).as_deref(),
            Some("bít")
        );
        assert_ne!(
            raw_td.predict(&rows[0].bundle, "bit", None).as_deref(),
            Some("bít")
        );
    }

    #[test]
    fn nfd_activation_uses_only_encodable_fit_rows() {
        let orth = flexion::Orthography::default();
        let fold = super::super::fold_of(orth, "marked", 1);
        let plain = ["cat", "dog", "rat", "bat", "owl"]
            .into_iter()
            .find(|lemma| super::super::fold_of(orth, lemma, 1) != fold)
            .expect("other fold");
        let mut unenc = mk_row(plain, "V;PL", "márked");
        unenc.unencodable = true;
        let rows = [
            mk_row(plain, "V;PL", plain),
            mk_row("marked", "V;PL", "márked"),
        ];
        let all: Vec<_> = rows.iter().collect();
        let (held, fit) = partition_fold(orth, &all, fold, 1);
        assert_eq!(held.len(), 1);
        assert!(fit_has_marks(Codec::Identity, &all));
        assert!(!fit_has_marks(Codec::Identity, &fit));
        assert!(!fit_has_marks(Codec::Identity, &[&unenc]));
        assert!(!fit_has_marks(Codec::Devanagari, &all));
        assert!(!fit_has_marks(Codec::Ethiopic, &all));
    }

    #[test]
    fn repair_evidence_uses_only_fit_rows_and_predict_preserves_abstention() {
        let orth = flexion::Orthography::default();
        // Fit rows only mark `a` -> `á`; held rows carry an unseen circumflex pattern on `o`.
        let fit_rows: Vec<_> = ["ba", "da", "fa", "ga", "ha"]
            .into_iter()
            .map(|l| mk_row(l, "V;PL", &format!("{l}\u{301}")))
            .collect();
        let held_rows: Vec<_> = ["bo", "do", "fo", "go"]
            .into_iter()
            .map(|l| mk_row(l, "V;PL", &format!("{l}\u{302}")))
            .collect();
        let fit: Vec<&Row> = fit_rows.iter().collect();
        let held: Vec<&Row> = held_rows.iter().collect();
        let mut answers = BTreeMap::new();
        answers.insert(
            None,
            held_rows.iter().map(|r| Some(r.lemma.clone())).collect(),
        );
        let fold = HeldFold {
            fit: fit.clone(),
            held,
            orth,
            answers,
        };
        let ev = repair_evidence(Codec::Identity, &[fold], None);
        assert_eq!(ev.folds.len(), 1);
        assert_eq!(
            ev.gain(),
            0,
            "held-only mark pattern must not gain in repair CV"
        );

        // When `bidir` returns `None` (empty lemma yields no beam candidates and an
        // invalid Ethiopic incumbent is rejected by `combine_candidates`),
        // `Transducer::predict` must abstain rather than resurrecting `incumbent`.
        let empty_td = BidirTransducer::train(
            orth,
            Codec::Ethiopic,
            &[],
            Plan {
                policy: Policy::Replace,
                encoding: Encoding::Raw,
            },
        );
        let td = Transducer {
            bidir: Some(empty_td),
            repair: None,
        };
        assert_eq!(
            td.predict(&fit_rows[0].bundle, "", Some("\u{1248}\u{10601}")),
            None
        );
    }

    #[test]
    fn alignment_and_transducer_compose_circumfix_and_interior_change() {
        let orth = flexion::Orthography::default();
        // Synthetic circumfixal + interior vowel change:
        // V;POS;SG: C1 a C2 -> C1 a C2 + u
        // V;NEG;SG: C1 a C2 -> mu + C1 e C2 + u
        // V;NEG;PL: C1 a C2 -> mu + C1 e C2 + i
        let mut owned = Vec::new();
        for c1 in ['b', 'd', 'g', 'k', 'm', 'n', 'p', 't', 's', 'r'] {
            for c2 in ['k', 't', 'p', 'n'] {
                let lem = format!("{c1}a{c2}");
                owned.push(mk_row(&lem, "V;POS;SG", &format!("{c1}a{c2}u")));
                owned.push(mk_row(&lem, "V;POS;PL", &format!("{c1}a{c2}i")));
                owned.push(mk_row(&lem, "V;NEG;SG", &format!("mu{c1}e{c2}u")));
                if !(c1 == 'r' && c2 == 'n') {
                    owned.push(mk_row(&lem, "V;NEG;PL", &format!("mu{c1}e{c2}i")));
                }
            }
        }
        let rows: Vec<&Row> = owned.iter().collect();
        let td = BidirTransducer::train(
            orth,
            Codec::Identity,
            &rows,
            Plan {
                policy: Policy::Replace,
                encoding: Encoding::Raw,
            },
        );
        let b_neg_pl = bundle("V;NEG;PL").expect("bundle");
        // Held-out cell (`ran`, excluded from `V;NEG;PL` during training) and
        // genuinely unseen lemma (`zan`, initial `'z'` never seen in training)
        // both compose `mu-`, `a->e`, and `-i`.
        assert_eq!(
            td.predict(&b_neg_pl, "ran", None).as_deref(),
            Some("mureni")
        );
        assert_eq!(
            td.predict(&b_neg_pl, "zan", None).as_deref(),
            Some("muzeni")
        );
        // Unreachable gold paths (insertion run > MAX_INS_RUN, deletion-only
        // empty output, or oversized DP) are rejected cleanly without panicking.
        let long_ins: Vec<Op> = std::iter::repeat_n(Op::Ins('a'), usize::from(MAX_INS_RUN) + 1)
            .chain(std::iter::once(Op::End))
            .collect();
        assert!(!is_decodable_gold(0, &long_ins));
        assert!(!is_decodable_gold(1, &[Op::Del, Op::End]));
        let huge = vec!['a'; 2_500];
        assert!(align_ops(&huge, &huge, None, false).is_none());
    }

    #[test]
    fn combine_candidates_honors_incumbent_vote_and_filters_invalid_codec_forms() {
        // Exact tie between "alpha" and "beta" across forward/backward beams:
        // incumbent breaks the tie in either direction under VoteStrong.
        let f = vec![("alpha".to_string(), 100), ("beta".to_string(), 80)];
        let b = vec![("beta".to_string(), 100), ("alpha".to_string(), 80)];
        assert_eq!(
            combine_candidates(Policy::VoteStrong, Codec::Identity, &f, &b, Some("beta"))
                .as_deref(),
            Some("beta")
        );
        assert_eq!(
            combine_candidates(Policy::VoteStrong, Codec::Identity, &f, &b, Some("alpha"))
                .as_deref(),
            Some("alpha")
        );
        // Empty beams fall back to incumbent.
        assert_eq!(
            combine_candidates(Policy::Replace, Codec::Identity, &[], &[], Some("fallback"))
                .as_deref(),
            Some("fallback")
        );
        // Under Codec::Ethiopic, an invalid high-scoring hole pair (U+1248 + U+10601)
        // is dropped BEFORE computing both top score and rank so the valid runner-up
        // receives full top-1 weight (2.0) and beats a VoteStrong incumbent (1.6);
        // fixing only top score (1.5) or only rank (1.2) would lose to 1.6.
        let bad_hole = "\u{1248}\u{10601}".to_string();
        let good = "\u{1248}\u{10600}".to_string();
        let inc = "\u{1200}\u{10600}".to_string();
        let f_eth = vec![(bad_hole.clone(), 500), (good.clone(), 100)];
        let b_eth = vec![(bad_hole, 500)];
        assert_eq!(
            combine_candidates(
                Policy::VoteStrong,
                Codec::Ethiopic,
                &f_eth,
                &b_eth,
                Some(inc.as_str())
            )
            .as_deref(),
            Some(good.as_str())
        );
    }

    #[test]
    fn evidence_gate_requires_five_non_losing_folds_margin_and_lemma_precision() {
        let ok = CvEvidence {
            folds: vec![
                (80, 81, 100),
                (80, 81, 100),
                (80, 81, 100),
                (80, 80, 100),
                (80, 80, 100),
            ],
            winning_lemmas: 3,
            losing_lemmas: 2,
        };
        assert!(ok.passes(2, 3));
        // Single losing fold vetoes regardless of pooled gain.
        let mut losing_fold = ok;
        losing_fold.folds[4] = (80, 79, 100);
        losing_fold.folds[0] = (80, 99, 100);
        assert!(!losing_fold.passes(2, 3));
        // Insufficient lemma precision (< 3:2) vetoes.
        let noisy = CvEvidence {
            folds: vec![
                (80, 82, 100),
                (80, 82, 100),
                (80, 82, 100),
                (80, 82, 100),
                (80, 82, 100),
            ],
            winning_lemmas: 4,
            losing_lemmas: 3,
        };
        assert!(!noisy.passes(2, 3));
        // Fewer than 5 folds vetoes.
        let short = CvEvidence {
            folds: vec![(80, 85, 100); 4],
            winning_lemmas: 10,
            losing_lemmas: 0,
        };
        assert!(!short.passes(2, 3));
    }

    #[test]
    fn vote_consensus_requires_both_directions_to_override_incumbent() {
        let fwd = vec![("alt_f".to_string(), 100)];
        let bwd_disagree = vec![("alt_b".to_string(), 100)];
        // When L→R (`2.0`) and R→L (`2.0`) disagree, VoteConsensus holds the incumbent.
        assert_eq!(
            combine_candidates(
                Policy::VoteConsensus,
                Codec::Identity,
                &fwd,
                &bwd_disagree,
                Some("inc")
            )
            .as_deref(),
            Some("inc")
        );
        // Both beams propose the same runner-up `alt` at score `50` under
        // different top-1 candidates at `100` (giving `alt` 1.0 + 1.0 = 2.0),
        // while `inc` appears with a negative raw score `-100`. Without the
        // `2.2` floor clamp, `inc` would drop below `2.0` and lose to `alt`.
        let fwd_neg_inc = vec![
            ("x".to_string(), 100),
            ("alt".to_string(), 50),
            ("inc".to_string(), -100),
        ];
        let bwd_neg_inc = vec![("y".to_string(), 100), ("alt".to_string(), 50)];
        assert_eq!(
            combine_candidates(
                Policy::VoteConsensus,
                Codec::Identity,
                &fwd_neg_inc,
                &bwd_neg_inc,
                Some("inc")
            )
            .as_deref(),
            Some("inc")
        );
        // Exact tie at the 2.2 threshold (`1.1 + 1.1 == 2.2`), and a
        // mathematical tie (`2.34 + 1/3`) where f64 rounding favors `alt`,
        // both hold the incumbent.
        let fwd_tie = vec![("x".to_string(), 100), ("alt".to_string(), 60)];
        let bwd_tie = vec![("y".to_string(), 100), ("alt".to_string(), 60)];
        assert_eq!(
            combine_candidates(
                Policy::VoteConsensus,
                Codec::Identity,
                &fwd_tie,
                &bwd_tie,
                Some("inc")
            )
            .as_deref(),
            Some("inc")
        );
        let fwd_fp_tie = vec![
            ("f".to_string(), 100),
            ("alt".to_string(), 91),
            ("inc".to_string(), 14),
        ];
        let bwd_fp_tie = vec![
            ("b".to_string(), 100),
            ("x".to_string(), 94),
            ("alt".to_string(), 93),
        ];
        assert_eq!(
            combine_candidates(
                Policy::VoteConsensus,
                Codec::Identity,
                &fwd_fp_tie,
                &bwd_fp_tie,
                Some("inc")
            )
            .as_deref(),
            Some("inc")
        );
        // When both L→R and R→L agree on top-1 (`4.0 > 2.2`) OR on a shared
        // runner-up (`1.25 + 1.25 = 2.5 > 2.2`), VoteConsensus overrides.
        let bwd_agree = vec![("alt_f".to_string(), 100)];
        assert_eq!(
            combine_candidates(
                Policy::VoteConsensus,
                Codec::Identity,
                &fwd,
                &bwd_agree,
                Some("inc")
            )
            .as_deref(),
            Some("alt_f")
        );
        let fwd_runner = vec![("x".to_string(), 100), ("alt".to_string(), 75)];
        let bwd_runner = vec![("y".to_string(), 100), ("alt".to_string(), 75)];
        assert_eq!(
            combine_candidates(
                Policy::VoteConsensus,
                Codec::Identity,
                &fwd_runner,
                &bwd_runner,
                Some("inc")
            )
            .as_deref(),
            Some("alt")
        );
        // Orthography-derived vowel inventory recognizes accented Greek vowels
        // (`ἄ`, `ά`) without misclassifying Russian `й` (NFD `и` + breve) as a vowel.
        let grc_orth = flexion::Orthography {
            vowels: "αεηιουω",
            stressed: &[('ά', 'α', 0), ('ἄ', 'ἀ', 0)],
            folded: &[('ἀ', 'α')],
            ..flexion::Orthography::default()
        };
        let grc_vowels = orthography_vowels(grc_orth);
        assert_eq!(
            lemma_vowel_flags(&['ἄ', 'β', 'ά', 'ψ'], &grc_vowels),
            vec![true, false, true, false]
        );
        let rus_orth = flexion::Orthography {
            vowels: "аеёиоуыэюя",
            ..flexion::Orthography::default()
        };
        let rus_vowels = orthography_vowels(rus_orth);
        assert_eq!(
            lemma_vowel_flags(&['м', 'а', 'й'], &rus_vowels),
            vec![false, true, false]
        );
    }

    #[test]
    fn fold_incumbent_answers_uses_exact_pre_transducer_pipeline() -> Result<(), String> {
        use super::super::{Overlay, TableCache, edges, fold_of, predict_factored};
        let sc = script::Script::with_inferred_vowels(&Default::default(), "aeiou");
        let orth = sc.orthography();
        // No root ends in a letter of the endings (`a`, `isy`, `ev`, `ak`,
        // `mi`, `si`, `ti`, `nti`): reversed for the Prefix edge, `pat` against
        // `patati` would align its `t` and `a` with the ending's (the 2017
        // baseline takes the earliest of equal-cost alignments) and teach rules
        // that misinflect other roots.
        let mut roots = vec![
            "bhar", "gad", "bad", "vad", "car", "nal", "pac", "yaj", "hal", "mal", "tal", "jal",
            "krad", "bhaj", "nag", "jag", "srap", "drag", "smar", "tar", "har", "kar", "dar",
            "par", "sar", "var", "mar", "gar", "cal", "gal", "kal", "kab", "kap", "kad",
        ];
        for f in 0..5u64 {
            if !roots
                .iter()
                .any(|r| r.starts_with('k') && fold_of(orth, r, 5) == f)
            {
                let extra = [
                    "kag", "kaf", "kaz", "kac", "kaj", "kah", "kaw", "kax", "kaq",
                ]
                .into_iter()
                .find(|r| fold_of(orth, r, 5) == f)
                .expect("k-initial root for inner fold");
                roots.push(extra);
            }
        }
        let mut fit_owned = Vec::new();
        for (ti, (tense, st_add)) in [("PRS", "a"), ("FUT", "isy"), ("PST", "ev"), ("IMP", "ak")]
            .into_iter()
            .enumerate()
        {
            for (ni, (nom, end)) in [
                ("NOM(1;SG)", "mi"),
                ("NOM(2;SG)", "si"),
                ("NOM(3;SG)", "ti"),
                ("NOM(3;PL)", "nti"),
            ]
            .into_iter()
            .enumerate()
            {
                if tense == "FUT" && nom == "NOM(3;PL)" {
                    continue;
                }
                for (ri, &r) in roots.iter().enumerate() {
                    let is_k_prs = tense == "PRS" && nom == "NOM(1;SG)" && r.starts_with('k');
                    if !is_k_prs && (ri + ti + ni) % 2 != 0 {
                        continue;
                    }
                    let form = if is_k_prs {
                        format!("ga{r}{st_add}{end}")
                    } else {
                        format!("{r}{st_add}{end}")
                    };
                    fit_owned.push(mk_row(r, &format!("V;{tense};{nom}"), &form));
                }
            }
        }
        // Singleton cell outside the factored tense×person grid so `primary`
        // abstains on it while `flat` still answers.
        fit_owned.push(mk_row("bhar", "V;COND;NOM(1;SG)", "bhareta"));
        let held_owned = [
            mk_row("khal", "V;FUT;NOM(3;PL)", "khalisynti"),
            mk_row("khal", "V;PRS;NOM(1;SG)", "gakhalami"),
            mk_row("bhar", "V;COND;NOM(1;SG)", "bhareta"),
        ];
        let fit_refs: Vec<&Row> = fit_owned.iter().collect();
        let held_refs: Vec<&Row> = held_owned.iter().collect();

        // 1. `learn_pre_transducer` selects `Mode::Factored` with
        // `aligned: Some(Prefix)` on the sparse fixture (`gakhalami` via
        // `aligned`, `khalisynti` via `primary`, `bhareta` via `flat`).
        let deployed_models =
            learn_pre_transducer_on(orth, None, Codec::Identity, &fit_refs, 5, &mut Vec::new())?;
        let deployed_v = deployed_models.get("V").expect("deployed V model");
        assert!(
            matches!(
                &deployed_v.mode,
                Mode::Factored {
                    aligned: Some(rules),
                    ..
                } if rules.edge == edges::Edge::Prefix
            ),
            "expected learn_pre_transducer to select Factored + Prefix aligned"
        );
        let expected = answer_iter(
            held_refs
                .iter()
                .map(|r| ("V", Some(deployed_v), r.lemma.as_str(), &r.bundle)),
        );
        assert_eq!(expected[0].as_deref(), Some("khalisynti"));
        assert_eq!(expected[1].as_deref(), Some("gakhalami"));
        assert_eq!(expected[2].as_deref(), Some("bhareta"));

        // 2. Outer-fold parity & held-out gold leak invariance (multi-POS):
        // partition `fit_owned` on outer fold 0 (`div = 1`), compare
        // `fold_incumbent_answers` against `learn_pre_transducer` on the exact
        // outer-fit rows, and verify that mutating every held-out fold-0 gold
        // form (plus adding a mutated fold-0 sibling `N` row) leaves
        // `fold_incumbent_answers` bit-for-bit identical.
        let (outer_held, outer_fit) = partition_fold(orth, &fit_refs, 0, 1);
        assert!(!outer_held.is_empty());
        let direct_fold0 =
            learn_pre_transducer_on(orth, None, Codec::Identity, &outer_fit, 5, &mut Vec::new())?;
        let direct_ans = answer_iter(
            held_refs
                .iter()
                .map(|r| ("V", direct_fold0.get("V"), r.lemma.as_str(), &r.bundle)),
        );
        let fold0_answers = |rows: &[&Row]| -> Result<Option<Vec<Option<String>>>, String> {
            with_caches(orth, None, rows, 1, |_, inner| {
                let cache = inner.first_mut().ok_or("no fold 0")?;
                let held = [("V", held_refs.as_slice())];
                Ok(fold_incumbent_answers(None, Codec::Identity, cache, &held)?
                    .remove("V")
                    .map(|(_, ans)| ans))
            })
        };
        let fold_clean = fold0_answers(&fit_refs)?;
        assert_eq!(fold_clean.as_ref(), Some(&direct_ans));
        // Mutating every held-out fold-0 gold form (plus adding a fold-0
        // sibling `N` row) leaves outer-fold-0 `corpus_fit`, fold-local
        // admission, and incumbent answers bit-for-bit identical.
        let mut mutated_owned: Vec<Row> = fit_owned
            .iter()
            .map(|r| {
                let form = if fold_of(orth, &r.lemma, 1) == 0 {
                    "zzzzz"
                } else {
                    r.form.as_str()
                };
                mk_row(&r.lemma, &r.bundle.canonical, form)
            })
            .collect();
        let fold0_lemma = outer_held[0].lemma.clone();
        mutated_owned.push(mk_row(&fold0_lemma, "N;NOM(SG)", "xxxxx"));
        let mutated_refs: Vec<&Row> = mutated_owned.iter().collect();
        let fold_mut = fold0_answers(&mutated_refs)?;
        assert_eq!(fold_mut.as_ref(), Some(&direct_ans));

        // 3. Uniform sparse grid (no `ga-` exception): a 3-class suffix grid
        // where `learn_pre_transducer` strictly selects
        // `Mode::Factored { primary, aligned: None, .. }`, `primary` explicitly
        // abstains on `V;COND;NOM(1;SG)` under deployment's
        // `Known { full: true, .. }`, and `flat` supplies `bhareta`. Its roots
        // are the ones this test had before the floor port: the factored gate
        // never consults the floor, and on the roots above it isn't met.
        let uniform_roots = [
            "bhar", "gam", "pat", "vad", "car", "nam", "pac", "yaj", "han", "man", "tan", "jan",
            "kram", "bhav", "nay", "jay", "srav", "drav", "smar", "tar", "har", "kar", "dar",
            "par", "sar", "var", "mar", "gar", "cal", "gal", "kal", "kam", "kap", "kan", "kaf",
            "kac",
        ];
        let mut uniform_owned = Vec::new();
        for (ti, tense) in ["PRS", "FUT", "PST", "IMP"].into_iter().enumerate() {
            for (ni, (nom, end)) in [
                ("NOM(1;SG)", "mi"),
                ("NOM(2;SG)", "si"),
                ("NOM(3;SG)", "ti"),
                ("NOM(3;PL)", "nti"),
            ]
            .into_iter()
            .enumerate()
            {
                if tense == "FUT" && nom == "NOM(3;PL)" {
                    continue;
                }
                for (ri, &r) in uniform_roots.iter().enumerate() {
                    if (ri + ti + ni) % 2 != 0 {
                        continue;
                    }
                    let st_add = match (r.chars().last(), ti) {
                        (Some('r' | 'l'), 0) => "a",
                        (Some('r' | 'l'), 1) => "isy",
                        (Some('r' | 'l'), 2) => "ev",
                        (Some('r' | 'l'), _) => "ak",
                        (Some('m' | 'n'), 0) => "o",
                        (Some('m' | 'n'), 1) => "osy",
                        (Some('m' | 'n'), 2) => "ov",
                        (Some('m' | 'n'), _) => "ok",
                        (_, 0) => "u",
                        (_, 1) => "usy",
                        (_, 2) => "uv",
                        _ => "uk",
                    };
                    uniform_owned.push(mk_row(
                        r,
                        &format!("V;{tense};{nom}"),
                        &format!("{r}{st_add}{end}"),
                    ));
                }
            }
        }
        uniform_owned.push(mk_row("bhar", "V;COND;NOM(1;SG)", "bhareta"));
        let uniform_fit: Vec<&Row> = uniform_owned.iter().collect();
        let uniform_models = learn_pre_transducer_on(
            orth,
            None,
            Codec::Identity,
            &uniform_fit,
            5,
            &mut Vec::new(),
        )?;
        let uniform_v = uniform_models.get("V").expect("uniform V model");
        let Mode::Factored {
            primary,
            aligned: None,
            ..
        } = &uniform_v.mode
        else {
            return Err(format!(
                "expected Mode::Factored with aligned: None on uniform grid; gate={:?}",
                uniform_v.factored_gate
            ));
        };
        let deploy_known = flexion::Known {
            full: true,
            ..Default::default()
        };
        assert!(
            predict_factored(
                "V",
                &held_owned[2].lemma,
                &held_owned[2].bundle,
                primary,
                &deploy_known,
                &mut TableCache::new(),
            )
            .is_none()
        );
        let uniform_ans = answer_iter(
            held_refs
                .iter()
                .map(|r| ("V", Some(uniform_v), r.lemma.as_str(), &r.bundle)),
        );
        assert_eq!(
            uniform_ans,
            vec![
                Some("khalisynti".to_string()),
                Some("khalami".to_string()),
                Some("bhareta".to_string()),
            ]
        );

        // 4. Zero-gain fold discrimination: dense grid where `ga-` appears only
        // for `k`-initial roots in inner folds 1..5 (none in inner fold 0) has
        // exact 5-fold prefix deltas `[0, +, +, +, +]` — strictly positive
        // total and no negative fold. Deployment's `Trials::applies` requires
        // `delta > 0` on all 5 folds, so `learn_pre_transducer` installs no
        // aligned edge and predicts regular `khalami`.
        let mut zero_owned = Vec::new();
        for (tense, st_add) in [("PRS", "a"), ("FUT", "isy"), ("PST", "ev")] {
            for (nom, end) in [
                ("NOM(1;SG)", "mi"),
                ("NOM(2;SG)", "si"),
                ("NOM(3;SG)", "ti"),
            ] {
                for &r in &roots {
                    let is_k_prs = tense == "PRS" && nom == "NOM(1;SG)" && r.starts_with('k');
                    if is_k_prs && fold_of(orth, r, 5) == 0 {
                        continue;
                    }
                    let form = if is_k_prs {
                        format!("ga{r}{st_add}{end}")
                    } else {
                        format!("{r}{st_add}{end}")
                    };
                    zero_owned.push(mk_row(r, &format!("V;{tense};{nom}"), &form));
                }
            }
        }
        let zero_fit: Vec<&Row> = zero_owned.iter().collect();
        let mut check_trials = edges::Trials::default();
        for inner_fold in 0..5u64 {
            let (inner_held, inner_fit) = partition_fold(orth, &zero_fit, inner_fold, 5);
            assert!(inner_held.len() >= 20 && inner_fit.len() >= 100);
            let fold_base = super::super::learn_part(
                orth,
                None,
                "V",
                &inner_fit,
                25,
                || super::super::learn_flat(orth, "V", &inner_fit),
                &mut Vec::new(),
            )?;
            let base_ans = answer_iter(
                inner_held
                    .iter()
                    .map(|r| ("V", Some(&fold_base), r.lemma.as_str(), &r.bundle)),
            );
            check_trials.score("V", &base_ans, &base_ans, &inner_fit, &inner_held);
        }
        let p_deltas = check_trials
            .part_deltas(edges::Edge::Prefix, "V")
            .expect("prefix deltas");
        assert_eq!(p_deltas.len(), 5);
        assert_eq!(p_deltas[0], 0);
        assert!(p_deltas[1..].iter().all(|&d| d > 0));
        assert_eq!(check_trials.winner(), None);
        assert!(!check_trials.applies(edges::Edge::Prefix, "V"));
        let zero_models =
            learn_pre_transducer_on(orth, None, Codec::Identity, &zero_fit, 5, &mut Vec::new())?;
        let zero_v = zero_models.get("V").expect("zero-fold V model");
        assert!(
            !matches!(
                &zero_v.mode,
                Mode::Factored {
                    aligned: Some(_),
                    ..
                } | Mode::Flat {
                    overlay: Some(Overlay::Aligned(_)),
                    ..
                }
            ),
            "zero-gain fold must prevent aligned-edge installation"
        );
        let zero_ans = answer_iter([(
            "V",
            Some(zero_v),
            held_owned[1].lemma.as_str(),
            &held_owned[1].bundle,
        )]);
        assert_eq!(zero_ans, vec![Some("khalami".to_string())]);
        Ok(())
    }
}
