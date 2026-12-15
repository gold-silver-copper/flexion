//! Application extension after the initial engines were frozen. No engine edits.
use super::editor::Editor;
use super::{Reply, Work, borrowed, challenges, control, fixtures, invention, replay, shared};
use flexion::derivation::{Event, capture};
use flexion::{Candidate, Inflect, Known};
use serde_json::{Value, json};

type Payload = Option<(usize, String)>;
type Fact = (usize, &'static str);

#[derive(Clone, Copy)]
pub enum Edit {
    Insert(u64, Option<Fact>),
    Replace(u64, Option<Fact>),
    Withdraw(u64),
    Top(&'static [usize]),
    Ranked(&'static [usize]),
}

pub trait Backend<'g>: Sized {
    fn new(grammar: &'g dyn Inflect, lemma: &'g str) -> Self;
    fn append(&mut self, clue: Payload);
    fn ranked(&mut self, targets: &[usize]) -> Vec<Vec<Candidate<'g>>>;
    fn top(&mut self, targets: &[usize]) -> Vec<Option<String>>;
    fn retained(&self) -> (usize, usize);
}

// Test instrument at the receiving boundary. The mirror is not available to
// the caller's decisions and is excluded from the product payload counts.
struct Observed<B> {
    engine: B,
    delivered: Vec<(usize, String)>,
}

macro_rules! bind {
    ($arm:ident) => {
        impl<'g> Backend<'g> for Observed<$arm::Engine<'g>> {
            fn new(grammar: &'g dyn Inflect, lemma: &'g str) -> Self {
                Self {
                    engine: $arm::Engine::new(grammar, lemma),
                    delivered: Vec::new(),
                }
            }
            fn append(&mut self, clue: Payload) {
                self.delivered.extend(clue.clone());
                self.engine.append(clue);
            }
            fn ranked(&mut self, targets: &[usize]) -> Vec<Vec<Candidate<'g>>> {
                self.engine.ranked(targets)
            }
            fn top(&mut self, targets: &[usize]) -> Vec<Option<String>> {
                self.engine.top(targets)
            }
            fn retained(&self) -> (usize, usize) {
                self.engine.retained()
            }
        }
    };
}

bind!(replay);
bind!(control);
bind!(invention);

// Replay only accepted edits. The independent fixture owns the verdicts.
// Enumerate insertion positions, looking backwards for each latest payload.
fn active(accepted: &[Edit]) -> Vec<Fact> {
    accepted
        .iter()
        .filter_map(|edit| {
            let Edit::Insert(id, _) = edit else {
                return None;
            };
            accepted.iter().rev().find_map(|last| match last {
                Edit::Insert(k, form) | Edit::Replace(k, form) if k == id => Some(*form),
                Edit::Withdraw(k) if k == id => Some(None),
                _ => None,
            })?
        })
        .collect()
}

fn agrees(delivered: &[(usize, String)], expected: &[Fact]) -> bool {
    delivered
        .iter()
        .map(|(i, form)| (*i, form.as_str()))
        .eq(expected.iter().copied())
}

fn owned(form: Option<Fact>) -> Payload {
    form.map(|(i, s)| (i, s.to_owned()))
}

// The same operations drive both the frozen adapters and the direct caller.
macro_rules! apply {
    ($app:ident, $op:ident) => {
        match $op {
            Edit::Insert(id, form) => (Some($app.insert(id, owned(form))), Reply::Recorded),
            Edit::Replace(id, form) => (Some($app.replace(id, owned(form))), Reply::Recorded),
            Edit::Withdraw(id) => (Some($app.withdraw(id)), Reply::Recorded),
            Edit::Top(ts) => (None, Reply::First($app.top(ts))),
            Edit::Ranked(ts) => (None, Reply::Lists($app.ranked(ts))),
        }
    };
}

#[derive(Default)]
struct Cost {
    retained: (usize, usize),
    text: usize,
    resets: usize,
    forwarded: usize,
    forwarded_bytes: usize,
    backend_bytes: usize,
}

fn check<'g, B>(
    name: &str,
    grammar: &'g dyn Inflect,
    case: &str,
    ops: &[Edit],
) -> Result<Value, String>
where
    Observed<B>: Backend<'g>,
{
    let mut app = Editor::<Observed<B>>::new(grammar, "ferō");
    grade(name, grammar, case, ops, move |op, facts| {
        let before = app.resets();
        let n = app.backend.delivered.len();
        let response = apply!(app, op);
        let journal = &app.backend.delivered;
        let skip = if before == app.resets() { n } else { 0 };
        let copies = journal.iter().skip(skip);
        let cost = Cost {
            retained: app.retained(),
            text: app.text_bytes(),
            resets: app.resets(),
            forwarded: copies.len(),
            forwarded_bytes: copies.map(|(_, s)| s.len()).sum(),
            backend_bytes: journal.iter().map(|(_, s)| s.len()).sum(),
        };
        (response, agrees(journal, facts), cost)
    })
}

fn grade<'g>(
    name: &str,
    grammar: &'g dyn Inflect,
    case: &str,
    ops: &[Edit],
    mut step: impl FnMut(Edit, &[Fact]) -> ((Option<bool>, Reply<'g>), bool, Cost),
) -> Result<Value, String> {
    let mut verdicts = challenges::expected(case).into_iter();
    let mut accepted = Vec::new();
    let mut work = Work::default();
    let mut totals = Cost::default();
    let mut saved = Vec::new();
    for (i, &op) in ops.iter().enumerate() {
        let failure = |what: &str| format!("{case}/{name} step {i}: {what}");
        let expected = match op {
            Edit::Top(_) | Edit::Ranked(_) => None,
            _ => Some(verdicts.next().ok_or_else(|| failure("missing verdict"))?),
        };
        if expected == Some(true) {
            accepted.push(op);
        }
        let facts = active(&accepted);
        let (result, trace) = capture(100_000, &[], || step(op, &facts));
        let ((verdict, reply), aligned, cost) = result;
        if verdict != expected {
            return Err(failure("wrong edit verdict"));
        }
        let bytes = facts.iter().map(|(_, s)| s.len()).sum::<usize>();
        if !aligned || cost.text != bytes {
            return Err(failure("wrong active journal"));
        }
        totals.text = totals.text.max(bytes);
        totals.resets = cost.resets;
        totals.backend_bytes = totals.backend_bytes.max(cost.backend_bytes);
        totals.forwarded += cost.forwarded;
        totals.forwarded_bytes += cost.forwarded_bytes;
        work.returned += reply.bytes();
        if let Edit::Top(ts) | Edit::Ranked(ts) = op {
            let known = Known {
                forms: &facts,
                ..Known::default()
            };
            let table = grammar.table("ferō", &known);
            let lists = ts.iter().map(|&t| table.get(t));
            let want = if matches!(op, Edit::Top(_)) {
                Reply::First(lists.map(|v| Some(v?.first()?.form.clone())).collect())
            } else {
                Reply::Lists(lists.map(|v| v.cloned().unwrap_or_default()).collect())
            };
            if !reply.identical(&want) {
                return Err(failure("wrong projected reply"));
            }
            saved.push((reply, want));
        }
        if trace.dropped != 0 {
            return Err(failure("incomplete trace"));
        }
        for node in trace.nodes {
            match node.event {
                Event::Query { clues, cells, .. } => {
                    if !agrees(&clues, &facts) {
                        return Err(failure("wrong evidence reached grammar"));
                    }
                    work.queries += 1;
                    work.cells += cells.len();
                }
                Event::Build { .. } => work.builds += 1,
                _ => {}
            }
        }
        let (slots, text) = cost.retained;
        work.peak_slots = work.peak_slots.max(slots);
        work.peak_bytes = work.peak_bytes.max(text);
    }
    drop(step);
    if saved.iter().any(|(reply, want)| !reply.identical(want)) {
        return Err("reply changed after subsequent edits".into());
    }
    if verdicts.next().is_some() {
        return Err("unused edit verdict".into());
    }
    Ok(json!({
        "arm": name, "steps": ops.len(), "queries": work.queries,
        "cells": work.cells, "builds": work.builds, "peak_slots": work.peak_slots,
        "peak_text_bytes": work.peak_bytes, "returned_text_bytes": work.returned,
        "peak_adapter_clue_bytes": totals.text, "resets": totals.resets,
        "peak_backend_clue_bytes": totals.backend_bytes, "forwarded": totals.forwarded,
        "forwarded_bytes": totals.forwarded_bytes,
    }))
}

pub fn run(results: &mut serde_json::Map<String, Value>) -> Result<(), String> {
    let grammar = fixtures::listed(7);
    let mut killed = false;
    for (case, ops) in challenges::cases() {
        let mut app = borrowed::Editor::new(&grammar, "ferō");
        let direct = grade("borrowed", &grammar, case, &ops, move |op, facts| {
            let reply = apply!(app, op);
            let cost = Cost {
                text: app.text_bytes(),
                ..Cost::default()
            };
            (reply, app.forms() == facts, cost)
        })?;
        let mut combined = shared::Editor::new(&grammar, "ferō");
        let shared = grade("shared", &grammar, case, &ops, move |op, facts| {
            let reply = apply!(combined, op);
            let cost = Cost {
                text: combined.text_bytes(),
                retained: combined.retained(),
                ..Cost::default()
            };
            (reply, combined.forms() == facts, cost)
        })?;
        // An implementation that acknowledges but forgets to retire an
        // unanswered slot can still reject duplicate insertion. Replacement
        // must distinguish it from a tombstone even with no live payloads.
        if case == "withdraw-unanswered" {
            let mut mutant = borrowed::Editor::new(&grammar, "ferō");
            let bad = grade("mutant", &grammar, case, &ops, move |op, facts| {
                let reply = match op {
                    Edit::Withdraw(_) => (Some(true), Reply::Recorded),
                    _ => apply!(mutant, op),
                };
                (reply, mutant.forms() == facts, Cost::default())
            });
            killed = bad.is_err_and(|e| e.ends_with("step 2: wrong edit verdict"));
        }
        let rows = vec![
            direct,
            shared,
            check::<replay::Engine<'_>>("replay", &grammar, case, &ops)?,
            check::<control::Engine<'_>>("control", &grammar, case, &ops)?,
            check::<invention::Engine<'_>>("invention", &grammar, case, &ops)?,
        ];
        results.insert(format!("edit-{case}"), Value::Array(rows));
    }
    if !killed {
        return Err("unanswered withdrawal mutation escaped".into());
    }
    Ok(())
}
