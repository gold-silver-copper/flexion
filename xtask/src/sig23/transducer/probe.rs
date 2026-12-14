//! Research-only audit of the fitted directional models. Reachability is not
//! a beam score, and the first legal path need not be the highest scoring one.
use super::*;
use serde_json::{Value, json};
use std::cell::Cell;
use std::collections::VecDeque;

thread_local! {
    static UPDATES: Cell<Option<(usize,usize)>> = const { Cell::new(None) };
}

pub(in crate::sig23) fn count_updates<T>(fit: impl FnOnce() -> T) -> (T, (usize, usize)) {
    struct Guard(Option<(usize, usize)>);
    impl Drop for Guard {
        fn drop(&mut self) {
            UPDATES.set(self.0);
        }
    }
    let _guard = Guard(UPDATES.replace(Some((0, 0))));
    let result = fit();
    (result, UPDATES.get().unwrap_or_default())
}

pub(super) fn update(input: &Input, pred: &[Op], gold: &[Op], encoding: Encoding, reverse: bool) {
    if let Some((total, equivalent)) = UPDATES.get() {
        let surface = |ops| encoding.decode(&apply_ops(&input.scalars, ops), reverse);
        let same = is_decodable_gold(input.scalars.len(), pred) && surface(pred) == surface(gold);
        UPDATES.set(Some((total + 1, equivalent + usize::from(same))));
    }
}

pub(in crate::sig23) fn shape(lemma: &str, form: &str) -> Option<(usize, usize)> {
    let ops = align_ops(
        &lemma.chars().collect::<Vec<_>>(),
        &form.chars().collect::<Vec<_>>(),
        None,
        false,
    )?;
    let mut spans = 0;
    let mut copied = 0;
    let mut changing = false;
    for op in ops {
        match op {
            Op::End => break,
            Op::Copy => {
                copied += 1;
                changing = false;
            }
            _ => {
                spans += usize::from(!changing);
                changing = true;
            }
        }
    }
    Some((copied, spans))
}

enum Path {
    Found(Vec<Op>),
    Impossible,
    Unknown,
}

fn follow(src: &[char], dst: &[char], i: usize, j: usize, run: u8, op: Op) -> Option<usize> {
    match op {
        Op::End if i == src.len() && j == dst.len() && j > 0 => Some(j),
        Op::Copy if i < src.len() && src.get(i) == dst.get(j) => Some(j + 1),
        Op::Sub(c) if i < src.len() && dst.get(j) == Some(&c) => Some(j + 1),
        Op::Ins(c) if run < MAX_INS_RUN && dst.get(j) == Some(&c) => Some(j + 1),
        Op::Del if i < src.len() => Some(j),
        _ => None,
    }
}

// Breadth-first visitation makes the first visit to (source, target, insert
// run) cheapest in steps. No other history affects legality. History DOES
// affect scores, so never use this equivalence for best-score search.
fn legal(model: &UniTransducer, src: &[char], dst: &[char], cap: usize) -> Path {
    let root = (0usize, 0usize, 0u8);
    let mut queue = VecDeque::from([(root, 0usize)]);
    let mut back = BTreeMap::new();
    while let Some((key @ (i, j, run), step)) = queue.pop_front() {
        if step >= max_beam_steps(src.len()) {
            continue;
        }
        for &op in allowed_ops(&model.ops_at, &model.ops_end, src, i, run) {
            let Some(k) = follow(src, dst, i, j, run, op) else {
                continue;
            };
            let next = match op {
                Op::End => {
                    let mut ops = vec![Op::End];
                    let mut at = key;
                    while let Some(&(prev, edit)) = back.get(&at) {
                        ops.push(edit);
                        at = prev;
                    }
                    ops.reverse();
                    return Path::Found(ops);
                }
                Op::Ins(_) => (i, k, run + 1),
                _ => (i + 1, k, 0),
            };
            if back.len() >= cap {
                return Path::Unknown;
            }
            if let std::collections::btree_map::Entry::Vacant(e) = back.entry(next) {
                e.insert((key, op));
                queue.push_back((next, step + 1));
            }
        }
    }
    // Different scalar sequences can normalize to the same answer. A
    // negative is proved only for a uniquely represented ASCII target.
    if dst.iter().all(|c| c.is_ascii() && *c != 'K') {
        Path::Impossible
    } else {
        Path::Unknown
    }
}

// Each layer has a fixed step count. For a fixed target prefix, all
// output and carrier history is fixed too. The last two action tags are
// not: different alignments can score the same continuation differently.
fn maximum(
    model: &UniTransducer,
    input: &Input,
    dst: &[char],
    bh: u64,
    atoms: &[u64],
    cap: usize,
) -> Result<Option<(i64, Vec<Op>)>, ()> {
    let src = &input.scalars;
    let mut layer = vec![(State::init(), 0usize)];
    let mut nodes = vec![(0, Op::End)];
    let mut ctx = Vec::new();
    let mut best = None;
    for _ in 0..max_beam_steps(src.len()) {
        let mut next = BTreeMap::new();
        for (st, j) in layer {
            extract_ctx(input, &st, bh, atoms, &mut ctx);
            for &op in allowed_ops(&model.ops_at, &model.ops_end, src, st.i, st.ins_run) {
                let Some(k) = follow(src, dst, st.i, j, st.ins_run, op) else {
                    continue;
                };
                let score = st
                    .score
                    .saturating_add(score_slice(&model.avg, model.mask, &ctx, op));
                if op == Op::End {
                    if best.is_none_or(|(s, _)| score > s) {
                        best = Some((score, st.node));
                    }
                    continue;
                }
                let mut child = st.advance(input, op, score, 0);
                let key = (child.i, k, child.ins_run, child.prev_op, child.prev2_op);
                let entry: &mut State = next.entry(key).or_insert(child);
                if entry.node == 0 {
                    if nodes.len() >= cap {
                        return Err(());
                    }
                    entry.node = nodes.len();
                    nodes.push((st.node, op));
                } else if score > entry.score {
                    child.node = entry.node;
                    *nodes.get_mut(child.node).ok_or(())? = (st.node, op);
                    *entry = child;
                }
            }
        }
        if next.is_empty() {
            break;
        }
        layer = next.into_iter().map(|((_, j, ..), st)| (st, j)).collect();
    }
    let Some((score, mut node)) = best else {
        return Ok(None);
    };
    let mut path = vec![Op::End];
    while node != 0 {
        let &(parent, op) = nodes.get(node).ok_or(())?;
        path.push(op);
        node = parent;
    }
    path.reverse();
    Ok(Some((score, path)))
}

// Replay the unmodified search. Ended paths can still be evicted when
// competing prefixes continue, so follow their carry transitions too.
fn pruning(model: &UniTransducer, input: &Input, bh: u64, atoms: &[u64], ops: &[Op]) -> Value {
    let mut parent = Some(0);
    let mut steps = 0;
    beam_with_trace(
        &model.ops_at,
        &model.ops_end,
        input,
        bh,
        atoms,
        INFER_BEAM,
        |ctx, op| score_slice(&model.avg, model.mask, ctx, op),
        |top| {
            if let Some(index) = parent {
                parent = top
                    .iter()
                    .position(|&(_, p, op)| p == index && op == ops.get(steps).copied());
                steps += 1;
            }
        },
    );
    json!({"step":parent.is_none().then_some(steps), "length":ops.len()})
}

fn forced(
    model: &UniTransducer,
    bundle: &Bundle,
    lemma: &str,
    form: &str,
    trace: Option<&mut Value>,
) -> Result<Value, String> {
    let oriented = |s| model.encoding.orient(s, model.reverse);
    let input = Input::new(oriented(lemma), &model.vowels, model.encoding);
    let target = oriented(form);
    let atoms: Vec<_> = bundle_atoms(bundle).iter().map(|s| hash(s)).collect();
    let bh = hash(&bundle.canonical);
    let (expected, ops) = if let Some(trace) = trace {
        match maximum(model, &input, &target, bh, &atoms, 65536) {
            Err(()) => return Ok(json!("capped")),
            Ok(None) => return Ok(json!("no_path")),
            Ok(Some((score, ops))) => {
                *trace = pruning(model, &input, bh, &atoms, &ops);
                (Some(score), ops)
            }
        }
    } else {
        match legal(model, &input.scalars, &target, 65536) {
            Path::Unknown => return Ok(json!("unknown")),
            Path::Impossible => return Ok(json!("impossible")),
            Path::Found(ops) => (None, ops),
        }
    };
    if !is_decodable_gold(input.scalars.len(), &ops)
        || model
            .encoding
            .decode(&apply_ops(&input.scalars, &ops), model.reverse)
            != form
    {
        return Err("constrained candidate failed to round-trip".into());
    }
    let mut st = State::init();
    let mut ctx = Vec::new();
    let mut score = 0i64;
    for op in ops {
        extract_ctx(&input, &st, bh, &atoms, &mut ctx);
        score = score.saturating_add(score_slice(&model.avg, model.mask, &ctx, op));
        st.step_in_place(&input, op);
    }
    if expected.is_some_and(|s| s != score) {
        return Err("maximum score failed to replay".into());
    }
    Ok(json!(score))
}

pub(in crate::sig23) fn scores(
    model: &super::super::PartModel<'_>,
    bundle: &Bundle,
    lemma: &str,
    form: &str,
    trace: Option<&mut [Value; 2]>,
) -> Result<Value, String> {
    let Some(td) = model.transducer.as_ref().and_then(|t| t.bidir.as_ref()) else {
        return Ok(Value::Null);
    };
    let (fwd, bwd) = match trace {
        Some([f, b]) => (Some(f), Some(b)),
        None => (None, None),
    };
    Ok(json!([
        forced(&td.fwd, bundle, lemma, form, fwd)?,
        forced(&td.bwd, bundle, lemma, form, bwd)?
    ]))
}

pub(in crate::sig23) fn repaired(
    model: &super::super::PartModel<'_>,
    bundle: &Bundle,
    lemma: &str,
    form: &str,
) -> String {
    model
        .transducer
        .as_ref()
        .and_then(|t| t.repair.as_ref())
        .and_then(|r| r.repair(bundle, lemma, form))
        .unwrap_or_else(|| form.to_owned())
}

pub(in crate::sig23) fn eligible(model: &super::super::PartModel<'_>) -> bool {
    is_eligible(model)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> UniTransducer {
        UniTransducer {
            ops_at: vec![('a', vec![Op::Copy, Op::Del, Op::Sub('b')])],
            ops_end: vec![Op::End, Op::Ins('s')],
            vowels: vec![],
            mask: 0,
            avg: vec![1],
            encoding: Encoding::Raw,
            reverse: false,
            decodable: (0, 0),
        }
    }

    #[test]
    fn pruning_follows_parent_indices_and_preserves_tie_order() {
        let mut model = fixture();
        model.avg.fill(0);
        let input = Input::new(vec!['a', 'a'], &[], Encoding::Raw);
        let kept = [Op::Copy, Op::Copy, Op::End];
        let lost = [Op::Sub('b'), Op::Copy, Op::End];
        // Nine tied second steps compete for six places. A copy survives
        // from the first parent, but not from the third.
        assert_eq!(pruning(&model, &input, 0, &[], &kept)["step"], Value::Null);
        assert_eq!(pruning(&model, &input, 0, &[], &lost)["step"], 2);
    }

    #[test]
    fn legal_paths_replay_and_distinguish_limits_from_impossibility() {
        let model = fixture();
        let src = ['a', 'a'];
        for target in ["a", "ba", "abs", "ss", "aa"] {
            let Path::Found(ops) = legal(&model, &src, &target.chars().collect::<Vec<_>>(), 256)
            else {
                panic!("missing {target}")
            };
            assert_eq!(apply_ops(&src, &ops), target);
            assert!(is_decodable_gold(src.len(), &ops));
        }
        assert!(matches!(legal(&model, &src, &['c'], 256), Path::Impossible));
        assert!(matches!(
            legal(&model, &src, &['s'; 13], 256),
            Path::Impossible
        ));
        assert!(matches!(legal(&model, &src, &['a'], 0), Path::Unknown));
        assert!(matches!(legal(&model, &src, &['é'], 256), Path::Unknown));
    }

    #[test]
    fn maximum_matches_exhaustive_derivations() {
        let mut model = fixture();
        model.ops_at[0].1.extend([Op::Ins('a'), Op::Sub('a')]);
        model.ops_end.push(Op::Ins('\u{301}'));
        let input = Input::new(vec!['a'; 3], &[], Encoding::Nfd);
        for weights in [vec![0; 64], (-32..32).collect()] {
            model.avg = weights;
            model.mask = 63;
            for target in ["a", "aa", "aba", "aas", "a\u{301}", "c"] {
                let dst: Vec<_> = target.chars().collect();
                let mut stack = vec![(State::init(), String::new())];
                let mut best = None;
                while let Some((st, text)) = stack.pop() {
                    let mut ctx = Vec::new();
                    extract_ctx(&input, &st, 7, &[], &mut ctx);
                    let ops = if st.i < 3 {
                        &model.ops_at[0].1
                    } else {
                        &model.ops_end
                    };
                    for &op in ops {
                        let score = st.score + score_slice(&model.avg, model.mask, &ctx, op);
                        if op == Op::End {
                            if text == target {
                                best = best.max(Some(score));
                            }
                            continue;
                        }
                        let mut out = text.clone();
                        out.push_str(&apply_ops(&input.scalars[st.i..], &[op]));
                        if target.starts_with(&out) {
                            stack.push((st.advance(&input, op, score, 0), out));
                        }
                    }
                }
                let got = maximum(&model, &input, &dst, 7, &[], 1024).unwrap();
                assert_eq!(got, maximum(&model, &input, &dst, 7, &[], 1024).unwrap());
                assert_eq!(got.as_ref().map(|p| p.0), best);
                if let Some((_, path)) = got {
                    assert_eq!(apply_ops(&input.scalars, &path), target);
                }
            }
            assert!(maximum(&model, &input, &['a'], 7, &[], 1).is_err());
        }
    }

    #[test]
    fn equivalent_scripts_and_unicode_are_counted() {
        let input = Input::new(vec!['a', 'a'], &[], Encoding::Raw);
        let (_, counts) = count_updates(|| {
            let gold = [Op::Copy, Op::Del, Op::End];
            update(
                &input,
                &[Op::Del, Op::Copy, Op::End],
                &gold,
                Encoding::Raw,
                false,
            );
            update(
                &input,
                &[Op::Copy, Op::Copy, Op::End],
                &gold,
                Encoding::Raw,
                false,
            );
        });
        assert_eq!(counts, (2, 1));
        let mut model = fixture();
        model.encoding = Encoding::Nfd;
        model.reverse = true;
        let bundle = crate::sig23::bundle("N;SG").unwrap();
        let mut trace = Value::Null;
        for mut mode in [None, Some(&mut trace)] {
            let a = forced(&model, &bundle, "éa", "éa", mode.as_deref_mut()).unwrap();
            assert!(a.is_number());
            assert_eq!(a, forced(&model, &bundle, "e\u{301}a", "éa", mode).unwrap());
        }
    }
}
