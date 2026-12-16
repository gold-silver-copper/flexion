//! Development comparison. Invented inputs; no raw answers in the report.
mod borrowed;
mod challenges;
mod changed;
mod control;
mod editor;
mod fixtures;
mod invention;
mod preview;
mod replay;
mod shared;

use changed::{Backend, Edit};
use flexion::derivation::{Event, capture};
use flexion::{Candidate, Inflect, Known};
use serde_json::{Value, json};

fn letters(list: &[Candidate<'_>]) -> usize {
    list.iter()
        .map(|c| c.form.len() + c.also.iter().map(String::len).sum::<usize>())
        .sum()
}

#[derive(Clone, Copy)]
enum Op {
    Append(Option<(usize, &'static str)>),
    Top(&'static [usize]),
    Ranked(&'static [usize]),
}

use Op::{Append, Ranked, Top};

#[derive(PartialEq)]
enum Reply<'g> {
    Recorded,
    First(Vec<Option<String>>),
    Lists(Vec<Vec<Candidate<'g>>>),
}

impl Reply<'_> {
    fn bytes(&self) -> usize {
        match self {
            Self::Recorded => 0,
            Self::First(forms) => forms.iter().flatten().map(String::len).sum(),
            Self::Lists(lists) => lists.iter().map(|list| letters(list)).sum(),
        }
    }

    fn identical(&self, other: &Self) -> bool {
        if self != other {
            return false;
        }
        if let (Self::Lists(a), Self::Lists(b)) = (self, other) {
            let mut pairs = a.iter().flatten().zip(b.iter().flatten());
            return pairs.all(|(x, y)| x.probability.to_bits() == y.probability.to_bits());
        }
        true
    }
}

// Full table, not isolated candidates and not any engine's memo.
fn reference<'g>(grammar: &'g dyn Inflect, lemma: &str, ops: &[Op]) -> Vec<Reply<'g>> {
    let mut forms = Vec::new();
    let mut replies = Vec::new();
    for &op in ops {
        let targets = match op {
            Append(answer) => {
                forms.extend(answer);
                replies.push(Reply::Recorded);
                continue;
            }
            Top(ts) | Ranked(ts) => ts,
        };
        let known = Known {
            forms: &forms,
            ..Known::default()
        };
        let table = grammar.table(lemma, &known);
        let lists = targets.iter().map(|&t| table.get(t));
        if matches!(op, Top(_)) {
            let top = lists.map(|list| Some(list?.first()?.form.clone()));
            replies.push(Reply::First(top.collect()));
        } else {
            let projected = lists.map(|list| list.cloned().unwrap_or_default());
            replies.push(Reply::Lists(projected.collect()));
        }
    }
    replies
}

#[derive(Default)]
struct Work {
    queries: usize,
    cells: usize,
    builds: usize,
    peak_slots: usize,
    peak_bytes: usize,
    returned: usize,
}

fn measure<'g>(
    name: &str,
    ops: &[Op],
    expected: &[Reply<'g>],
    mut step: impl FnMut(Op) -> (Reply<'g>, (usize, usize)),
) -> Result<Value, String> {
    let mut work = Work::default();
    for (i, (&op, want)) in ops.iter().zip(expected).enumerate() {
        let ((reply, (slots, bytes)), trace) = capture(100_000, &[], || step(op));
        if trace.dropped != 0 || !reply.identical(want) {
            return Err(format!("{name}: mismatch or incomplete trace at step {i}"));
        }
        for node in trace.nodes {
            match node.event {
                Event::Query { cells, .. } => {
                    work.queries += 1;
                    work.cells += cells.len();
                }
                Event::Build { .. } => work.builds += 1,
                _ => {}
            }
        }
        work.peak_slots = work.peak_slots.max(slots);
        work.peak_bytes = work.peak_bytes.max(bytes);
        work.returned += reply.bytes();
    }
    Ok(json!({
        "arm": name, "steps": ops.len(), "queries": work.queries,
        "cells": work.cells, "builds": work.builds, "peak_slots": work.peak_slots,
        "peak_text_bytes": work.peak_bytes, "returned_text_bytes": work.returned,
    }))
}

fn compare(g: &dyn Inflect, lemma: &str, ops: &[Op]) -> Result<Value, String> {
    let expected = reference(g, lemma, ops);
    macro_rules! run {
        ($arm:ident) => {{
            let mut engine = $arm::Engine::new(g, lemma);
            measure(stringify!($arm), ops, &expected, |op| {
                let reply = match op {
                    Append(form) => {
                        engine.append(form.map(|(i, s)| (i, s.to_owned())));
                        Reply::Recorded
                    }
                    Ranked(ts) => Reply::Lists(engine.ranked(ts)),
                    Top(ts) => Reply::First(engine.top(ts)),
                };
                (reply, engine.retained())
            })?
        }};
    }
    let mut combined = shared::Editor::new(g, lemma);
    let mut id = 0;
    let shared = measure("shared", ops, &expected, |op| {
        let reply = match op {
            Append(form) => {
                id += 1;
                let accepted = combined.insert(id, form.map(|(i, s)| (i, s.to_owned())));
                assert!(accepted);
                Reply::Recorded
            }
            Ranked(ts) => Reply::Lists(combined.ranked(ts)),
            Top(ts) => Reply::First(combined.top(ts)),
        };
        (reply, combined.retained())
    })?;
    let rows = vec![run!(replay), run!(control), run!(invention), shared];
    Ok(Value::Array(rows))
}

fn controls() -> Result<(), String> {
    let g = fixtures::listed(7);
    let regular = Append(Some((1, "ferāvī")));
    let correction = Append(Some((1, "tulī")));
    let ask = Ranked(&[2]);
    let both = reference(&g, "ferō", &[regular, correction, ask]);
    let latest = reference(&g, "ferō", &[correction, ask]);
    if both.last() == latest.last() {
        return Err("latest-only mutation escaped".into());
    }
    let cycle = fixtures::cycle();
    let known = Known::default();
    if cycle.table_cells("cat", &[1], &known) == [cycle.candidates("cat", 1, &known)] {
        return Err("isolated-cell mutation escaped".into());
    }
    let ambiguous = fixtures::ambiguous();
    let mut wrong = ambiguous.table_cells("cat", &[2], &known);
    let original = Reply::Lists(wrong.clone());
    if let Some(first) = wrong.first_mut().and_then(|list| list.first_mut()) {
        first.probability = 0.0;
    }
    if original.identical(&Reply::Lists(wrong)) {
        return Err("score mutation escaped".into());
    }
    Ok(())
}

fn main() -> Result<(), String> {
    controls()?;
    let mut results = serde_json::Map::new();
    let redraw = [
        Top(&[2]),
        Top(&[2]),
        Append(None),
        Ranked(&[2, 1, 2, usize::MAX]),
        Top(&[1, 2]),
        Ranked(&[2, 1]),
        Ranked(&[]),
    ];
    let conflict = [
        Append(Some((1, "ferāvī"))),
        Ranked(&[2]),
        Append(Some((1, "tulī"))),
        Ranked(&[1, 2, 1, usize::MAX]),
    ];
    let corrected = [
        Append(Some((1, "tulī"))),
        Top(&[2]),
        Append(Some((1, "tuli\u{304}"))),
        Top(&[2]),
        Append(Some((1, "ferāvī"))),
        Top(&[2]),
    ];
    let browse = [Ranked(&[2]), Ranked(&[0]), Ranked(&[1]), Ranked(&[3])];
    for width in [7, 256] {
        let g = fixtures::listed(width);
        let cold = [Top(&[2])];
        for (name, ops) in [
            ("cold", cold.as_slice()),
            ("redraw", &redraw),
            ("conflict", &conflict),
            ("append", &corrected),
            ("browse", &browse),
        ] {
            results.insert(format!("{name}-{width}"), compare(&g, "ferō", ops)?);
        }
    }
    let cyclic = compare(&fixtures::cycle(), "cat", &redraw)?;
    results.insert("cycle".into(), cyclic);
    let mixed = [
        Top(&[1, usize::MAX, 1, usize::MAX]),
        Ranked(&[usize::MAX, 2, 1, usize::MAX, 1]),
        Top(&[1, 2, usize::MAX, usize::MAX]),
    ];
    let gaps = compare(&fixtures::cycle(), "cat", &mixed)?;
    results.insert("cycle-gaps".into(), gaps);
    let top_only = [Top(&[2]), Top(&[2]), Top(&[2])];
    let dominant = compare(&fixtures::dominant(), "cat", &top_only)?;
    results.insert("dominant-top".into(), dominant);
    let mut changes = redraw.to_vec();
    changes.push(Append(Some((1, "cati"))));
    changes.extend(redraw);
    let answers = compare(&fixtures::ambiguous(), "cat", &changes)?;
    results.insert("ambiguous".into(), answers);
    changed::run(&mut results)?;
    preview::run(&mut results)?;
    let sha = std::env::var("GITHUB_SHA").map_err(|e| e.to_string())?;
    let report = json!({"sha": sha, "controls": 5, "work": results});
    serde_json::to_writer_pretty(std::io::stdout().lock(), &report).map_err(|e| e.to_string())
}
