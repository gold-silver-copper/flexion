//! Bidirectional EM-aligned symbolic character-action transducer.
//!
//! Learns forward (L→R) and backward (R→L) atomic edit transducers (`Copy`,
//! `Del`, `Sub(c)`, `Ins(c)`, `End`) using 3-iteration unsupervised EM
//! monotonic alignment followed by Collins structured averaged perceptron over
//! purely symbolic character n-gram, vowel/consonant class, output-history,
//! and compositional UniMorph feature-atom indicators. Strictly gated per POS
//! by 5-fold canonical-key-disjoint `.trn` CV against the exact deployed fold
//! incumbent (`Plain`, `Heads`, `Densified`, `Aligned`, or `Analogy`).

use super::{
    Bundle, CvEvidence, FactoredChoice, FactoredOrigin, FactoredRealizer, FlatFallback, FlatOrigin,
    FoldFlatCache, Mode, Overlay, PartModel, Row, TableCache, bundle_atoms, codec::Codec, edges,
    effective_fold_flat, fit_factored_kind, is_shared_law, nfc, partition_fold, predict_factored,
    predict_flat_rows, script, select_factored, table_cell,
};
use flexion_learn::eval::hash;
use std::collections::{BTreeMap, BTreeSet};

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
fn mix(a: u64, b: u64) -> u64 {
    let mut x = a ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Op {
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

fn align_ops(
    lemma: &[char],
    form: &[char],
    costs: Option<&BTreeMap<(char, Op), f64>>,
) -> Option<Vec<Op>> {
    let n = lemma.len();
    let m = form.len();
    let stride = m.checked_add(1)?;
    let cells = n.checked_add(1)?.checked_mul(stride)?;
    if cells > MAX_DP_CELLS {
        return None;
    }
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
            if let (Some(&c), Some(&y)) = (lemma.get(i), form.get(j)) {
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
            done: false,
            node: 0,
        }
    }

    fn step_in_place(&mut self, lemma: &[char], op: Op) {
        self.prev2_op = self.prev_op;
        self.prev_op = op.tag();
        match op {
            Op::Copy => {
                if let Some(&c) = lemma.get(self.i) {
                    self.y_m3 = self.y_m2;
                    self.y_m2 = self.y_m1;
                    self.y_m1 = u64::from(c) + 16;
                }
                self.i += 1;
                self.ins_run = 0;
            }
            Op::Del => {
                self.i += 1;
                self.ins_run = 0;
            }
            Op::Sub(y) => {
                self.y_m3 = self.y_m2;
                self.y_m2 = self.y_m1;
                self.y_m1 = u64::from(y) + 16;
                self.i += 1;
                self.ins_run = 0;
            }
            Op::Ins(y) => {
                self.y_m3 = self.y_m2;
                self.y_m2 = self.y_m1;
                self.y_m1 = u64::from(y) + 16;
                self.ins_run = self.ins_run.saturating_add(1);
            }
            Op::End => {
                self.done = true;
            }
        }
    }

    fn advance(&self, lemma: &[char], op: Op, score: i64, node: usize) -> Self {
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
    reverse: bool,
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

fn extract_ctx(
    lemma: &[char],
    lemma_vowels: &[bool],
    st: &State,
    bundle_h: u64,
    atom_hs: &[u64],
    out: &mut Vec<u64>,
) {
    out.clear();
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
            .and_then(|u| lemma_vowels.get(u))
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
    lemma: &[char],
    lemma_vowels: &[bool],
    bh: u64,
    ahs: &[u64],
    ops: &[Op],
    delta: i32,
) {
    let mut st = State::init();
    let mut ctx = Vec::with_capacity(320);
    let d64 = i64::from(delta).saturating_mul(step);
    for &op in ops {
        extract_ctx(lemma, lemma_vowels, &st, bh, ahs, &mut ctx);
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
        st.step_in_place(lemma, op);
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
    lemma_vowels: &[bool],
    lemma: &[char],
    bh: u64,
    ahs: &[u64],
    beam_k: usize,
    score_fn: impl Fn(&[u64], Op) -> i64,
) -> Vec<BeamResult> {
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
            extract_ctx(lemma, lemma_vowels, st, bh, ahs, &mut ctx);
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
                    next_beam.push(parent.advance(lemma, op, sc, node_id));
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
    fn train(orth: flexion::Orthography<'_>, rows: &[&Row], reverse: bool) -> Self {
        let rows: Vec<&Row> = rows.iter().copied().filter(|r| !r.unencodable).collect();
        let orient = |s: &str| -> Vec<char> {
            if reverse {
                s.chars().rev().collect()
            } else {
                s.chars().collect()
            }
        };
        let vowels = orthography_vowels(orth);
        let lems: Vec<Vec<char>> = rows.iter().map(|r| orient(&r.lemma)).collect();
        let lem_vowels: Vec<Vec<bool>> =
            lems.iter().map(|l| lemma_vowel_flags(l, &vowels)).collect();
        let forms: Vec<Vec<char>> = rows.iter().map(|r| orient(&r.form)).collect();

        // 3 EM iterations of character-action alignment; oversized pairs return
        // `None` and are skipped rather than emitting unreachable paths.
        let mut alignments: Vec<Option<Vec<Op>>> = lems
            .iter()
            .zip(&forms)
            .map(|(l, f)| align_ops(l, f, None))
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
                    let c = l.get(i).copied().unwrap_or('\0');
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
                .map(|(l, f)| align_ops(l, f, Some(&costs)))
                .collect();
        }
        // Only alignments reachable by `beam_search` (within `MAX_INS_RUN` and
        // `max_beam_steps`) populate the action inventory and perceptron updates.
        for (l, slot) in lems.iter().zip(&mut alignments) {
            if slot
                .as_deref()
                .is_some_and(|ops| !is_decodable_gold(l.len(), ops))
            {
                *slot = None;
            }
        }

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
                if let Some(&c) = l.get(i) {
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
                    let (Some(lem), Some(lv), Some(Some(gold)), Some((bh, ahs))) = (
                        lems.get(idx),
                        lem_vowels.get(idx),
                        alignments.get(idx),
                        meta.get(idx),
                    ) else {
                        continue;
                    };
                    let beam = beam_search(
                        &ops_at,
                        &ops_end,
                        lv,
                        lem,
                        *bh,
                        ahs,
                        TRAIN_BEAM,
                        |ctx, op| score_live(&w, mask, ctx, op),
                    );
                    let pred = beam.into_iter().next().map(|s| s.ops).unwrap_or_default();
                    if pred != *gold {
                        update_ops_live(&mut w, &mut acc, mask, step, lem, lv, *bh, ahs, gold, 1);
                        update_ops_live(&mut w, &mut acc, mask, step, lem, lv, *bh, ahs, &pred, -1);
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
            reverse,
        }
    }

    fn beam_candidates(&self, codec: Codec, bundle: &Bundle, lemma: &str) -> Vec<(String, i64)> {
        let lem: Vec<char> = if self.reverse {
            lemma.chars().rev().collect()
        } else {
            lemma.chars().collect()
        };
        let lv = lemma_vowel_flags(&lem, &self.vowels);
        let bh = hash(&bundle.canonical);
        let ahs: Vec<u64> = bundle_atoms(bundle).into_iter().map(|a| hash(&a)).collect();
        let beam = beam_search(
            &self.ops_at,
            &self.ops_end,
            &lv,
            &lem,
            bh,
            &ahs,
            INFER_BEAM,
            |ctx, op| score_slice(&self.avg, self.mask, ctx, op),
        );
        let mut out: Vec<(String, i64)> = Vec::new();
        for st in beam {
            let raw = apply_ops(&lem, &st.ops);
            let form = if self.reverse {
                nfc(&raw.chars().rev().collect::<String>())
            } else {
                nfc(&raw)
            };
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

pub(super) struct BidirTransducer {
    policy: Policy,
    codec: Codec,
    fwd: UniTransducer,
    bwd: UniTransducer,
}

impl BidirTransducer {
    fn train(orth: flexion::Orthography<'_>, codec: Codec, rows: &[&Row], policy: Policy) -> Self {
        Self {
            policy,
            codec,
            fwd: UniTransducer::train(orth, rows, false),
            bwd: UniTransducer::train(orth, rows, true),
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
        combine_candidates(self.policy, self.codec, &f, &b, incumbent)
    }

    pub(super) fn summary(&self) -> String {
        format!("BiDir({:?})", self.policy)
    }
}

/// Select an aligned-edge overlay strictly from `fit` via nested 5-fold CV
/// (never consulting the full-data `model.mode.aligned`), so outer held-out
/// gold labels cannot influence the replayed factored incumbent.
fn select_fold_aligned(
    orth: flexion::Orthography<'_>,
    part: &str,
    fit: &[&Row],
    inner_div: u64,
) -> Result<Option<edges::CellRules>, String> {
    use flexion_learn::factor::Factored;
    if fit.len() < 200 {
        return Ok(None);
    }
    let known = flexion::Known {
        full: true,
        ..Default::default()
    };
    let mut edge_totals = [
        (edges::Edge::Suffix, 0i64, true),
        (edges::Edge::Prefix, 0i64, true),
    ];
    for inner_fold in 0..5u64 {
        let (inner_held, inner_fit) = partition_fold(orth, fit, inner_fold, inner_div);
        if inner_held.len() < 20 || inner_fit.len() < 100 {
            return Ok(None);
        }
        let samples = super::to_samples(&inner_fit);
        let cells = super::single_word_cell_count(&inner_fit);
        let inner_primary = if let Some(decomp) = flexion_learn::factor::decompose_stems(&samples)
            && let Some(sg) = super::StemGrammar::from_decomposition(orth, part, decomp, cells)?
        {
            FactoredRealizer::StemGrammar(Box::new(sg))
        } else if let Some(direct) = Factored::candidates(&samples).into_iter().next() {
            FactoredRealizer::Direct(direct)
        } else {
            return Ok(None);
        };
        let mut tables = TableCache::new();
        let base_ans: Vec<Option<String>> = inner_held
            .iter()
            .map(|r| {
                predict_factored(
                    part,
                    &r.lemma,
                    &r.bundle,
                    &inner_primary,
                    &known,
                    &mut tables,
                )
            })
            .collect();
        let before = super::count_right(&base_ans, &inner_held);
        for (edge, total, ok) in &mut edge_totals {
            let rules = edges::CellRules::learn(*edge, &inner_fit);
            let after = base_ans
                .iter()
                .zip(&inner_held)
                .filter(|(base, r)| {
                    let pred = rules.predict(&r.bundle, &r.lemma);
                    super::row_right(pred.as_deref().or(base.as_deref()), r)
                })
                .count();
            let delta = i64::try_from(after)
                .unwrap_or(i64::MAX)
                .saturating_sub(i64::try_from(before).unwrap_or(i64::MAX));
            if delta < 0 {
                *ok = false;
            }
            *total += delta;
        }
    }
    let mut best_gain = 0i64;
    let mut best_edge = None;
    for (edge, total, ok) in edge_totals {
        if ok && total > best_gain {
            best_gain = total;
            best_edge = Some(edge);
        }
    }
    Ok(best_edge.map(|edge| edges::CellRules::learn(edge, fit)))
}

#[allow(clippy::too_many_arguments)]
fn fold_incumbent_answers<'a>(
    orth: flexion::Orthography<'a>,
    infer: Option<&script::Spelling>,
    codec: Codec,
    part: &str,
    model: &PartModel<'_>,
    fold_flat: &super::FlatModel<'a>,
    fold_donor_seeds: &[flexion_learn::laws::Change],
    corpus_fit: &[&Row],
    fit: &[&Row],
    held: &[&Row],
    div: u64,
) -> Result<Vec<Option<String>>, String> {
    match &model.mode {
        Mode::Factored {
            origin: FactoredOrigin::Selected,
            fit80: false,
            ..
        } => {
            let inner_div = div.saturating_mul(5);
            let (fold_primary, fold_fallback) =
                match select_factored(orth, infer, part, fit, inner_div)?.0 {
                    FactoredChoice::Primary(primary, _) => (Some(primary), None),
                    FactoredChoice::Flat(fb) => (None, fb),
                };
            let fold_aligned = select_fold_aligned(orth, part, fit, inner_div)?;
            let known = flexion::Known {
                full: true,
                ..Default::default()
            };
            let (mut tables, mut stem_tables) = (TableCache::new(), TableCache::new());
            Ok(held
                .iter()
                .map(|r| {
                    if let Some(form) = fold_aligned
                        .as_ref()
                        .and_then(|e| e.predict(&r.bundle, &r.lemma))
                    {
                        Some(form)
                    } else if let Some(ans) = fold_primary.as_ref().and_then(|p| {
                        predict_factored(part, &r.lemma, &r.bundle, p, &known, &mut stem_tables)
                    }) {
                        Some(ans)
                    } else {
                        match fold_flat.cells.get(&r.bundle.canonical) {
                            Some(&at) => table_cell(
                                &fold_flat.grammar,
                                part,
                                &r.lemma,
                                at,
                                &known,
                                &mut tables,
                            ),
                            None => fold_fallback.as_ref().and_then(|fb| {
                                predict_factored(
                                    part,
                                    &r.lemma,
                                    &r.bundle,
                                    fb,
                                    &known,
                                    &mut stem_tables,
                                )
                            }),
                        }
                    }
                })
                .collect())
        }
        Mode::Factored { .. } => Ok(vec![None; held.len()]),
        Mode::Flat {
            origin,
            fallback,
            overlay,
        } => {
            let effective_flat = effective_fold_flat(
                orth, infer, codec, part, fold_flat, corpus_fit, fit, div, *origin,
            )?;
            let mut base = predict_flat_rows(&effective_flat.grammar, &effective_flat.cells, held);
            if let Some(fb) = fallback
                && held
                    .iter()
                    .any(|r| !effective_flat.cells.contains_key(&r.bundle.canonical))
                && let Some(mut fold_fb) = fit_factored_kind(orth, part, fb.realizer(), fit)?
            {
                if matches!(fb, FlatFallback::SharedStem(_))
                    && !fold_donor_seeds.is_empty()
                    && let FactoredRealizer::StemGrammar(sg) = &mut fold_fb
                {
                    sg.endings.set_laws(fold_donor_seeds);
                }
                let known = flexion::Known {
                    full: true,
                    ..Default::default()
                };
                let mut stem_tables = TableCache::new();
                for (slot, r) in base.iter_mut().zip(held) {
                    if !effective_flat.cells.contains_key(&r.bundle.canonical) {
                        *slot = predict_factored(
                            part,
                            &r.lemma,
                            &r.bundle,
                            &fold_fb,
                            &known,
                            &mut stem_tables,
                        );
                    }
                }
            }
            match overlay {
                None => Ok(base),
                Some(Overlay::Aligned(e)) => {
                    let rules = edges::CellRules::learn(e.edge, fit);
                    Ok(base
                        .into_iter()
                        .zip(held)
                        .map(|(b, r)| rules.predict(&r.bundle, &r.lemma).or(b))
                        .collect())
                }
                Some(Overlay::Analogy(a)) => {
                    let fold_analogy = a.fit_fold(orth, &effective_flat, fit);
                    Ok(base
                        .into_iter()
                        .zip(held)
                        .map(|(b, r)| fold_analogy.predict(&r.bundle, &r.lemma).or(b))
                        .collect())
                }
            }
        }
    }
}

/// Collect fold-local shared donor laws for `part`, matching deployment's
/// donor-fit policy: siblings with `Mode::Factored { fit80: true, .. }`
/// contribute laws from their 80% inner split (mirroring `select_factored`),
/// while all other siblings reuse `flat_cache`.
#[allow(clippy::too_many_arguments)]
fn collect_fold_donor_seeds<'r>(
    orthography: flexion::Orthography<'_>,
    infer: Option<&script::Spelling>,
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
    fold: u64,
    recipient: &str,
    parts: &BTreeMap<&'r str, Vec<&'r Row>>,
    fit80_siblings: &BTreeSet<&str>,
    div: u64,
) -> Result<Vec<flexion_learn::laws::Change>, String> {
    let mut unique = BTreeSet::new();
    let fold_orth = flat_cache.orth(fold);
    let inner_div = div.saturating_mul(5).max(1);
    for (&other, other_rows) in parts {
        if other == recipient {
            continue;
        }
        if fit80_siblings.contains(other) {
            let (_, outer_fit) = partition_fold(orthography, other_rows, fold, div);
            let (_, inner_fit) = partition_fold(fold_orth, &outer_fit, 0, inner_div);
            if inner_fit.is_empty() {
                continue;
            }
            let inner_sc = infer.map(|s| super::infer_script(s, &inner_fit));
            let inner_orth = inner_sc
                .as_ref()
                .map_or(fold_orth, script::Script::orthography);
            let flat80 = super::learn_flat(inner_orth, other, &inner_fit)?;
            for law in flat80.laws.into_iter().filter(is_shared_law) {
                unique.insert(law.change);
            }
        } else if let Some(donor) = flat_cache.get(fold, other)? {
            for law in donor.laws.iter().filter(|l| is_shared_law(l)) {
                unique.insert(law.change.clone());
            }
        }
    }
    Ok(unique.into_iter().collect())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn select<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    codec: Codec,
    rows: &[&Row],
    parts: &BTreeMap<&'r str, Vec<&'r Row>>,
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
    learned: &mut BTreeMap<&'r str, PartModel<'s>>,
    log: &mut Vec<String>,
) -> Result<(), String> {
    let div = flat_cache.div();
    let fit80_siblings: BTreeSet<&str> = learned
        .iter()
        .filter(|(_, m)| matches!(m.mode, Mode::Factored { fit80: true, .. }))
        .map(|(&p, _)| p)
        .collect();
    for (&part, part_rows) in parts {
        let Some(cur) = learned.get(part) else {
            continue;
        };
        let eligible = match &cur.mode {
            Mode::Flat {
                origin: FlatOrigin::Plain | FlatOrigin::Heads(..) | FlatOrigin::Densified(_),
                ..
            } => true,
            // Cap Factored transducer CV at 1,000 flat cells and restrict to
            // `FactoredOrigin::Selected` so fold replay depends strictly on
            // `fit` (re-selecting both factored primary and aligned edge inside
            // each fold without inheriting outer-fold overlay decisions).
            Mode::Factored {
                fit80: false,
                origin: FactoredOrigin::Selected,
                ..
            } => cur.flat.cells.len() <= 1000,
            _ => false,
        };
        if !eligible || part_rows.len() < 200 {
            continue;
        }
        let needs_corpus = matches!(
            cur.mode,
            Mode::Flat {
                origin: FlatOrigin::Heads(..),
                ..
            }
        );
        let needs_shared_seeds = matches!(
            cur.mode,
            Mode::Flat {
                fallback: Some(FlatFallback::SharedStem(_)),
                ..
            }
        );
        let mut ev: BTreeMap<Policy, CvEvidence> = BTreeMap::new();
        let mut active: BTreeSet<Policy> = BTreeSet::from(POLICIES);
        for fold in 0..5u64 {
            if active.is_empty() {
                break;
            }
            let (held, fit) = partition_fold(orthography, part_rows, fold, div);
            if held.len() < 20 || fit.len() < 100 {
                break;
            }
            let orth = flat_cache.orth(fold);
            let fold_donor_seeds = if needs_shared_seeds {
                collect_fold_donor_seeds(
                    orthography,
                    infer,
                    flat_cache,
                    fold,
                    part,
                    parts,
                    &fit80_siblings,
                    div,
                )?
            } else {
                Vec::new()
            };
            let Some(fold_flat) = flat_cache.get(fold, part)? else {
                break;
            };
            let corpus_fit = if needs_corpus {
                partition_fold(orthography, rows, fold, div).1
            } else {
                Vec::new()
            };
            let base_ans = fold_incumbent_answers(
                orth,
                infer,
                codec,
                part,
                cur,
                fold_flat,
                &fold_donor_seeds,
                &corpus_fit,
                &fit,
                &held,
                div,
            )?;
            let base_ok: Vec<bool> = base_ans
                .iter()
                .zip(&held)
                .map(|(a, r)| super::row_right(a.as_deref(), r))
                .collect();
            let base_count = base_ok.iter().filter(|&&x| x).count();
            let fwd = UniTransducer::train(orth, &fit, false);
            let bwd = UniTransducer::train(orth, &fit, true);
            let fb_cands: Vec<_> = held
                .iter()
                .map(|r| {
                    (
                        fwd.beam_candidates(codec, &r.bundle, &r.lemma),
                        bwd.beam_candidates(codec, &r.bundle, &r.lemma),
                    )
                })
                .collect();
            for policy in active.iter().copied().collect::<Vec<_>>() {
                let kept = ev.entry(policy).or_default().record_fold(
                    orth,
                    &base_ok,
                    base_count,
                    &held,
                    |i, _| {
                        let (f_c, b_c) = fb_cands.get(i)?;
                        let b_ans = base_ans.get(i).and_then(Option::as_deref);
                        combine_candidates(policy, codec, f_c, b_c, b_ans)
                    },
                );
                if !kept {
                    active.remove(&policy);
                }
            }
        }
        for (policy, e) in &ev {
            if e.folds.len() == 5 {
                log.push(format!(
                    "  {part}: transducer CV ({policy:?}) gain={:+} winL={} loseL={} {:?}",
                    e.gain(),
                    e.winning_lemmas,
                    e.losing_lemmas,
                    e.folds
                ));
            }
        }
        let best = ev
            .iter()
            .filter(|(_, e)| e.passes(2, 3))
            .max_by_key(|(policy, e)| (e.gain(), *policy))
            .map(|(&policy, e)| (e.gain(), policy));
        if let Some((gain, policy)) = best
            && let Some(model) = learned.get_mut(part)
        {
            log.push(format!(
                "  {part}: transducer CV accepted ({policy:?}, +{gain} rows)"
            ));
            model.transducer = Some(Box::new(BidirTransducer::train(
                orthography,
                codec,
                part_rows,
                policy,
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::bundle;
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
        let td = BidirTransducer::train(orth, Codec::Identity, &rows, Policy::Replace);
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
        assert!(align_ops(&huge, &huge, None).is_none());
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
    fn fold_incumbent_answers_matches_deployed_shared_stem_fallback() -> Result<(), String> {
        use super::super::{answer_iter, learn_flat};
        use flexion_learn::laws::Change;
        let sc = script::Script::with_inferred_vowels(&Default::default(), "aeiou");
        let orth = sc.orthography();
        // 4 stem contexts x 4 endings with `V;FUT;NOM(3;PL)` held out so flat
        // grammar lacks it and the SharedStem fallback answers it.
        let roots = [
            "bhar", "gam", "pat", "vad", "car", "nam", "pac", "yaj", "han", "man", "tan", "jan",
            "kram", "bhav", "nay", "jay", "srav", "drav", "smar", "tar", "har", "kar", "dar",
            "par", "sar", "var", "mar", "gar", "cal", "gal",
        ];
        let mut owned = Vec::new();
        for (tense, st_add) in [("PRS", "a"), ("FUT", "isy"), ("PST", "ev"), ("IMP", "ak")] {
            for (nom, end) in [
                ("NOM(1;SG)", "mi"),
                ("NOM(2;SG)", "si"),
                ("NOM(3;SG)", "ti"),
                ("NOM(3;PL)", "nti"),
            ] {
                if tense == "FUT" && nom == "NOM(3;PL)" {
                    continue;
                }
                for &r in &roots {
                    owned.push(mk_row(
                        r,
                        &format!("V;{tense};{nom}"),
                        &format!("{r}{st_add}{end}"),
                    ));
                }
            }
        }
        let fit: Vec<&Row> = owned.iter().collect();
        let flat = learn_flat(orth, "V", &fit)?;
        let donor_law = Change::Tier {
            letter: 'n',
            to: 'm',
            on: vec!['y'],
            off: vec![],
            stop: vec![],
        };
        let mut deployed_sg = super::super::StemGrammar::from_decomposition(
            orth,
            "V",
            flexion_learn::factor::decompose_stems(&super::super::to_samples(&fit))
                .ok_or("decompose")?,
            super::super::single_word_cell_count(&fit),
        )?
        .ok_or("stem grammar")?;
        assert!(
            deployed_sg
                .endings
                .set_laws(std::slice::from_ref(&donor_law))
        );
        let model = PartModel {
            flat: flat.clone(),
            mode: Mode::Flat {
                origin: FlatOrigin::Plain,
                fallback: Some(FlatFallback::SharedStem(FactoredRealizer::StemGrammar(
                    Box::new(deployed_sg),
                ))),
                overlay: None,
            },
            transducer: None,
            factored_gate: None,
        };
        // Held-out cell `V;FUT;NOM(3;PL)` is absent from `flat.cells`, so both
        // deployed `answer_iter` and `fold_incumbent_answers` must agree via
        // the shared-stem fallback with `donor_law` applied (`n -> m` after `y`).
        let held_row = mk_row("khal", "V;FUT;NOM(3;PL)", "khalisymti");
        let held = [&held_row];
        let deployed = answer_iter(
            held.iter()
                .map(|r| ("V", Some(&model), r.lemma.as_str(), &r.bundle)),
        );
        let replayed = fold_incumbent_answers(
            orth,
            None,
            Codec::Identity,
            "V",
            &model,
            &flat,
            std::slice::from_ref(&donor_law),
            &[],
            &fit,
            &held,
            1,
        )?;
        let without_law = fold_incumbent_answers(
            orth,
            None,
            Codec::Identity,
            "V",
            &model,
            &flat,
            &[],
            &[],
            &fit,
            &held,
            1,
        )?;
        assert_eq!(deployed, vec![Some("khalisymti".to_string())]);
        assert_eq!(replayed, deployed);
        assert_eq!(without_law, vec![Some("khalisynti".to_string())]);

        // Also verify `collect_fold_donor_seeds` respects `fit80_siblings`:
        // build a sibling `N` (all outside outer fold 0) whose single paradigm
        // shares 3 cells (`NOM(SG)`, `GEN(SG)=+os`, `DAT(SG)=+uk`) plus a
        // non-adjacent 2-cell tier law (`n -> m` after `r` in stem: `rVC +
        // amo/ami` vs `CVC + ano/ani`). Placing 5 triggering `r`-stems in the
        // 80% inner holdout (`(hash/5)%5 == 0`) and 3 outside means full-fold
        // `flat_cache` sees 8 triggering stems (learning the tier law with
        // `words >= 5`), while `fit80_siblings` sees only 3 (`< 5`) and omits it.
        let mut inner0 = Vec::new();
        let mut inner_rest = Vec::new();
        let fold_div = 1u64;
        let outer_fold = 0u64;
        for v in ['a', 'e', 'i', 'o', 'u'] {
            for c in ['b', 'd', 'g', 'k', 'l', 'm', 'p', 's', 't'] {
                let stem = format!("r{v}{c}");
                if super::super::fold_of(orth, &stem, fold_div) == outer_fold {
                    continue;
                }
                if super::super::fold_of(orth, &stem, fold_div * 5) == 0 {
                    if inner0.len() < 5 {
                        inner0.push(stem);
                    }
                } else if inner_rest.len() < 3 {
                    inner_rest.push(stem);
                }
            }
        }
        assert_eq!((inner0.len(), inner_rest.len()), (5, 3));
        let mut donor_owned = Vec::new();
        for s in inner0.iter().chain(&inner_rest) {
            donor_owned.push(mk_row(s, "N;NOM(SG)", s));
            donor_owned.push(mk_row(s, "N;GEN(SG)", &format!("{s}os")));
            donor_owned.push(mk_row(s, "N;DAT(SG)", &format!("{s}uk")));
            donor_owned.push(mk_row(s, "N;NOM(PL)", &format!("{s}amo")));
            donor_owned.push(mk_row(s, "N;ACC(PL)", &format!("{s}ami")));
        }
        let mut non_r = 0usize;
        for c1 in ['b', 'd', 'g', 'k', 'p', 't'] {
            for v in ['a', 'e', 'i', 'o', 'u'] {
                for c2 in ['b', 'd', 'g', 'k', 'l', 'm', 'p', 's', 't'] {
                    if non_r >= 24 {
                        break;
                    }
                    let stem = format!("{c1}{v}{c2}");
                    if super::super::fold_of(orth, &stem, fold_div) != outer_fold
                        && super::super::fold_of(orth, &stem, fold_div * 5) != 0
                    {
                        donor_owned.push(mk_row(&stem, "N;NOM(SG)", &stem));
                        donor_owned.push(mk_row(&stem, "N;GEN(SG)", &format!("{stem}os")));
                        donor_owned.push(mk_row(&stem, "N;DAT(SG)", &format!("{stem}uk")));
                        donor_owned.push(mk_row(&stem, "N;NOM(PL)", &format!("{stem}ano")));
                        donor_owned.push(mk_row(&stem, "N;ACC(PL)", &format!("{stem}ani")));
                        non_r += 1;
                    }
                }
            }
        }
        let donor_refs: Vec<&Row> = donor_owned.iter().collect();
        let all_refs: Vec<&Row> = fit
            .iter()
            .copied()
            .chain(donor_refs.iter().copied())
            .collect();
        let parts = BTreeMap::from([("V", fit.clone()), ("N", donor_refs)]);
        let fold_orths = super::super::FoldOrthographies::new(orth, None, &all_refs, fold_div);
        let mut cache = FoldFlatCache::new(&fold_orths, &parts, fold_div);
        let full_seeds = collect_fold_donor_seeds(
            orth,
            None,
            &mut cache,
            outer_fold,
            "V",
            &parts,
            &BTreeSet::new(),
            fold_div,
        )?;
        let fit80_seeds = collect_fold_donor_seeds(
            orth,
            None,
            &mut cache,
            outer_fold,
            "V",
            &parts,
            &BTreeSet::from(["N"]),
            fold_div,
        )?;
        assert!(
            !full_seeds.is_empty(),
            "full-fold donor N (5 triggering stems) should contribute a shared tier law"
        );
        assert!(
            fit80_seeds.is_empty(),
            "fit80 donor N (only 4 triggering stems after inner 20% holdout) must omit the tier law"
        );
        Ok(())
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
    fn fold_incumbent_answers_matches_deployed_factored_mode() -> Result<(), String> {
        use super::super::{answer_iter, learn_flat};
        let sc = script::Script::with_inferred_vowels(&Default::default(), "aeiou");
        let orth = sc.orthography();
        let roots = [
            "bhar", "gam", "pat", "vad", "car", "nam", "pac", "yaj", "han", "man", "tan", "jan",
            "kram", "bhav", "nay", "jay", "srav", "drav", "smar", "tar", "har", "kar", "dar",
            "par", "sar", "var", "mar", "gar", "cal", "gal", "kal", "kam", "kap", "kan",
        ];
        let mut owned = Vec::new();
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
                    // Sparse grid so `select_factored` promotes `Primary` over
                    // `flat`, while every `k`-initial root keeps
                    // `V;PRS;NOM(1;SG)` = `ga{r}ami` so `CellRules(Prefix)`
                    // (`aligned`) disagrees with suffix-based `primary`.
                    let is_k_prs = tense == "PRS" && nom == "NOM(1;SG)" && r.starts_with('k');
                    if !is_k_prs && (ri + ti + ni) % 2 != 0 {
                        continue;
                    }
                    let form = if is_k_prs {
                        format!("ga{r}{st_add}{end}")
                    } else {
                        format!("{r}{st_add}{end}")
                    };
                    owned.push(mk_row(r, &format!("V;{tense};{nom}"), &form));
                }
            }
        }
        // Add one singleton cell outside the factored tense×person grid so
        // `primary` abstains on it while `flat` still answers when `aligned`
        // is absent.
        owned.push(mk_row("bhar", "V;COND;NOM(1;SG)", "bhareta"));
        let fit: Vec<&Row> = owned.iter().collect();
        let flat = learn_flat(orth, "V", &fit)?;
        let (super::super::FactoredChoice::Primary(primary, _), _) =
            super::super::select_factored(orth, None, "V", &fit, 5)?
        else {
            return Err("expected select_factored to pick Primary on sparse fixture".into());
        };
        let aligned =
            super::super::edges::CellRules::learn(super::super::edges::Edge::Prefix, &fit);
        let held_owned = [
            mk_row("khal", "V;FUT;NOM(3;PL)", "khalisynti"),
            mk_row("khal", "V;PRS;NOM(1;SG)", "gakhalami"),
            mk_row("bhar", "V;COND;NOM(1;SG)", "bhareta"),
        ];
        // Confirm `aligned` and `primary` disagree on `held[1]`, and that
        // `primary` genuinely abstains on `held[2]`.
        let primary_prs = predict_factored(
            "V",
            &held_owned[1].lemma,
            &held_owned[1].bundle,
            &primary,
            &flexion::Known::default(),
            &mut TableCache::new(),
        );
        let aligned_prs = aligned.predict(&held_owned[1].bundle, &held_owned[1].lemma);
        assert_eq!(primary_prs.as_deref(), Some("khalami"));
        assert_eq!(aligned_prs.as_deref(), Some("gakhalami"));
        assert!(
            predict_factored(
                "V",
                &held_owned[2].lemma,
                &held_owned[2].bundle,
                &primary,
                &flexion::Known::default(),
                &mut TableCache::new(),
            )
            .is_none()
        );
        let held: Vec<&Row> = held_owned.iter().collect();
        // 1. Replay selects `Edge::Prefix` (`aligned`) strictly from `fit`
        // (never reading `model.mode.aligned`), exercising `aligned` precedence
        // (`PRS;NOM(1;SG)` -> `gakhalami`) and `primary` (`FUT;NOM(3;PL)` ->
        // `khalisynti`).
        let model_aligned = PartModel {
            flat: flat.clone(),
            mode: Mode::Factored {
                primary,
                origin: FactoredOrigin::Selected,
                fit80: false,
                aligned: Some(aligned),
            },
            transducer: None,
            factored_gate: None,
        };
        let deployed_aligned = answer_iter(
            held.iter()
                .map(|r| ("V", Some(&model_aligned), r.lemma.as_str(), &r.bundle)),
        );
        let replayed_aligned = fold_incumbent_answers(
            orth,
            None,
            Codec::Identity,
            "V",
            &model_aligned,
            &flat,
            &[],
            &[],
            &fit,
            &held,
            1,
        )?;
        assert_eq!(replayed_aligned, deployed_aligned);
        assert_eq!(replayed_aligned[0].as_deref(), Some("khalisynti"));
        assert_eq!(replayed_aligned[1].as_deref(), Some("gakhalami"));
        // 2. Proves fold replay ignores the supplied model's stored `primary`,
        // stored `aligned` rules, AND stored `aligned` presence/direction:
        // pass both a stale model (`osy` primary + `zo-` aligned) and a model
        // with `aligned: None`; replay over `fit` reproduces `deployed_aligned`.
        let stale_owned: Vec<Row> = owned
            .iter()
            .map(|r| {
                let form = if r.bundle.canonical == held_owned[1].bundle.canonical
                    && r.lemma.starts_with('k')
                {
                    format!("zo{}ami", r.lemma)
                } else {
                    r.form.replace("isy", "osy")
                };
                mk_row(&r.lemma, &r.bundle.canonical, &form)
            })
            .collect();
        let stale_refs: Vec<&Row> = stale_owned.iter().collect();
        let (super::super::FactoredChoice::Primary(stale_primary, _), _) =
            super::super::select_factored(orth, None, "V", &stale_refs, 5)?
        else {
            return Err("expected stale primary".into());
        };
        let stale_aligned =
            super::super::edges::CellRules::learn(super::super::edges::Edge::Prefix, &stale_refs);
        let stale_model = PartModel {
            flat: flat.clone(),
            mode: Mode::Factored {
                primary: stale_primary,
                origin: FactoredOrigin::Selected,
                fit80: false,
                aligned: Some(stale_aligned),
            },
            transducer: None,
            factored_gate: None,
        };
        let stale_answers = answer_iter(
            held.iter()
                .map(|r| ("V", Some(&stale_model), r.lemma.as_str(), &r.bundle)),
        );
        assert_ne!(stale_answers[0], deployed_aligned[0]);
        assert_ne!(stale_answers[1], deployed_aligned[1]);
        let replayed_from_stale = fold_incumbent_answers(
            orth,
            None,
            Codec::Identity,
            "V",
            &stale_model,
            &flat,
            &[],
            &[],
            &fit,
            &held,
            1,
        )?;
        assert_eq!(replayed_from_stale, deployed_aligned);
        let Mode::Factored { primary, .. } = model_aligned.mode else {
            return Err("expected factored mode".into());
        };
        let outer_no_aligned = PartModel {
            flat: flat.clone(),
            mode: Mode::Factored {
                primary,
                origin: FactoredOrigin::Selected,
                fit80: false,
                aligned: None,
            },
            transducer: None,
            factored_gate: None,
        };
        let replayed_no_outer_aligned = fold_incumbent_answers(
            orth,
            None,
            Codec::Identity,
            "V",
            &outer_no_aligned,
            &flat,
            &[],
            &[],
            &fit,
            &held,
            1,
        )?;
        assert_eq!(replayed_no_outer_aligned, deployed_aligned);
        // 3. On a uniform sparse grid without the `ga-` prefix exception,
        // `select_fold_aligned` selects `None`, so `held[1]` uses `primary`
        // (`khalami`) and `held[2]` (`V;COND;NOM(1;SG)`) abstains in `primary`
        // and falls back to `flat` (`bhareta`).
        let uniform_owned: Vec<Row> = owned
            .iter()
            .map(|r| {
                let form = if r.bundle.canonical == held_owned[1].bundle.canonical
                    && r.lemma.starts_with('k')
                {
                    format!("{}ami", r.lemma)
                } else {
                    r.form.clone()
                };
                mk_row(&r.lemma, &r.bundle.canonical, &form)
            })
            .collect();
        let uniform_fit: Vec<&Row> = uniform_owned.iter().collect();
        let uniform_flat = learn_flat(orth, "V", &uniform_fit)?;
        let (uniform_choice, _) = super::super::select_factored(orth, None, "V", &uniform_fit, 5)?;
        let deployed_uniform_mode = match uniform_choice {
            super::super::FactoredChoice::Primary(p, _) => Mode::Factored {
                primary: p,
                origin: FactoredOrigin::Selected,
                fit80: false,
                aligned: None,
            },
            super::super::FactoredChoice::Flat(Some(fb)) => Mode::Flat {
                origin: FlatOrigin::Plain,
                fallback: Some(FlatFallback::Plain(fb)),
                overlay: None,
            },
            super::super::FactoredChoice::Flat(None) => {
                return Err("expected Primary or Flat(Some(fb)) on uniform fixture".into());
            }
        };
        let deployed_uniform_model = PartModel {
            flat: uniform_flat.clone(),
            mode: deployed_uniform_mode,
            transducer: None,
            factored_gate: None,
        };
        let deployed_uniform = answer_iter(held.iter().map(|r| {
            (
                "V",
                Some(&deployed_uniform_model),
                r.lemma.as_str(),
                &r.bundle,
            )
        }));
        let replayed_uniform = fold_incumbent_answers(
            orth,
            None,
            Codec::Identity,
            "V",
            &outer_no_aligned,
            &uniform_flat,
            &[],
            &[],
            &uniform_fit,
            &held,
            1,
        )?;
        assert_eq!(replayed_uniform, deployed_uniform);
        assert_eq!(replayed_uniform[0].as_deref(), Some("khalisynti"));
        assert_eq!(replayed_uniform[1].as_deref(), Some("khalami"));
        assert_eq!(replayed_uniform[2].as_deref(), Some("bhareta"));
        Ok(())
    }
}
