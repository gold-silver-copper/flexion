//! Application extension after the initial engines were frozen. No engine edits.
use super::{Reply, Work, challenges, control, editor::Editor, fixtures, invention, replay};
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
    let mut verdicts = challenges::expected(case).into_iter();
    let mut accepted = Vec::new();
    let mut work = Work::default();
    let mut evidence = 0;
    for (i, &op) in ops.iter().enumerate() {
        let ((verdict, reply), trace) = capture(100_000, &[], || match op {
            Edit::Insert(id, form) => (Some(app.insert(id, owned(form))), Reply::Recorded),
            Edit::Replace(id, form) => (Some(app.replace(id, owned(form))), Reply::Recorded),
            Edit::Withdraw(id) => (Some(app.withdraw(id)), Reply::Recorded),
            Edit::Top(ts) => (None, Reply::First(app.top(ts))),
            Edit::Ranked(ts) => (None, Reply::Lists(app.ranked(ts))),
        });
        let failure = |what: &str| format!("{case}/{name} step {i}: {what}");
        if let Some(ok) = verdict {
            if Some(ok) != verdicts.next() {
                return Err(failure("wrong edit verdict"));
            }
            if ok {
                accepted.push(op);
            }
        }
        let facts = active(&accepted);
        let bytes = facts.iter().map(|(_, s)| s.len()).sum::<usize>();
        if !agrees(&app.backend.delivered, &facts) || app.text_bytes() != bytes {
            return Err(failure("wrong active journal"));
        }
        evidence = evidence.max(bytes);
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
        let (slots, text) = app.retained();
        work.peak_slots = work.peak_slots.max(slots);
        work.peak_bytes = work.peak_bytes.max(text);
        work.returned += reply.bytes();
    }
    if verdicts.next().is_some() {
        return Err("unused edit verdict".into());
    }
    Ok(json!({
        "arm": name, "steps": ops.len(), "queries": work.queries,
        "cells": work.cells, "builds": work.builds, "peak_slots": work.peak_slots,
        "peak_text_bytes": work.peak_bytes, "returned_text_bytes": work.returned,
        "peak_adapter_clue_bytes": evidence, "resets": app.resets(),
    }))
}

pub fn run(results: &mut serde_json::Map<String, Value>) -> Result<(), String> {
    let grammar = fixtures::listed(7);
    for (case, ops) in challenges::cases() {
        let rows = vec![
            check::<replay::Engine<'_>>("replay", &grammar, case, &ops)?,
            check::<control::Engine<'_>>("control", &grammar, case, &ops)?,
            check::<invention::Engine<'_>>("invention", &grammar, case, &ops)?,
        ];
        results.insert(format!("edit-{case}"), Value::Array(rows));
    }
    Ok(())
}
