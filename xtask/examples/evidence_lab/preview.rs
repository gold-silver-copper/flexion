//! Prospective application after freezing both ownership strategies.
use super::control::Engine;
use super::{Backend, Reply, Work, editor, fixtures, shared};
use flexion::derivation::{Event, capture};
use flexion::{Candidate, Inflect, Known};
use serde_json::{Value, json};
use std::collections::HashMap;

const LEMMA: &str = "ferō";
const TARGETS: &[usize] = &[2, 1, 2, usize::MAX];
type Fact = (usize, &'static str);
type Pair<'g> = (Reply<'g>, Reply<'g>);

// Bind the frozen sparse engine without the earlier delivery mirror.
impl<'g> Backend<'g> for Engine<'g> {
    fn new(g: &'g dyn Inflect, lemma: &'g str) -> Self {
        Engine::new(g, lemma)
    }
    fn append(&mut self, clue: Option<(usize, String)>) {
        self.append(clue);
    }
    fn ranked(&mut self, targets: &[usize]) -> Vec<Vec<Candidate<'g>>> {
        self.ranked(targets)
    }
    fn top(&mut self, targets: &[usize]) -> Vec<Option<String>> {
        self.top(targets)
    }
    fn retained(&self) -> (usize, usize) {
        self.retained()
    }
}

#[derive(Clone, Copy)]
enum Action {
    Insert(u64, Option<Fact>),
    Replace(u64, Fact),
    Withdraw(u64),
    Preview(u64, Fact),
    Read,
}
use Action::*;

// One adapter for both frozen public surfaces. The private backend and
// delivery mirror are deliberately unavailable to the decision logic.
macro_rules! project {
    ($app:ident) => {{
        let lists = Reply::Lists($app.ranked(TARGETS));
        (lists, Reply::First($app.top(TARGETS)))
    }};
}

macro_rules! slot {
    ($app:ident, $ids:ident, $tail:ident, $action:ident) => {{
        let owned = |(i, s): Fact| (i, s.to_owned());
        let next = $ids.len() as u64;
        match $action {
            Insert(id, fact) => {
                assert!(!$ids.contains_key(&id));
                let ok = if $tail {
                    $app.replace(next, fact.map(owned))
                } else {
                    $app.insert(next, fact.map(owned))
                };
                assert!(ok);
                $ids.insert(id, next);
                $tail = false;
                None
            }
            Replace(id, fact) => {
                let key = $ids.get(&id);
                assert!(key.is_some_and(|&k| $app.replace(k, Some(owned(fact)))));
                None
            }
            Withdraw(id) => {
                assert!($ids.get(&id).is_some_and(|&key| $app.withdraw(key)));
                None
            }
            Preview(id, _) if $ids.contains_key(&id) => None,
            Preview(_, fact) => {
                if !$tail {
                    assert!($app.insert(next, None));
                    $tail = true;
                }
                assert!($app.replace(next, Some(owned(fact))));
                let reply = project!($app);
                assert!($app.replace(next, None));
                Some(reply)
            }
            Read => Some(project!($app)),
        }
    }};
}

// The caller borrows the committed evidence; only the draft bypasses the cache.
fn draft<'g>(g: &'g dyn Inflect, app: &shared::Editor<'g>, fact: Fact) -> Pair<'g> {
    let mut forms = app.forms();
    forms.push(fact);
    let known = Known {
        forms: &forms,
        ..Known::default()
    };
    let lists = g.table_cells(LEMMA, TARGETS, &known);
    let first = lists.iter().map(|v| v.first().map(|c| c.form.clone()));
    let top = Reply::First(first.collect());
    (Reply::Lists(lists), top)
}

struct State {
    resets: usize,
    ids: usize,
    tail: bool,
    text: usize,
    retained: (usize, usize),
}

type Step = (Action, Option<&'static [Fact]>);

fn grade<'g>(
    name: &str,
    g: &'g dyn Inflect,
    steps: &[Step],
    mut apply: impl FnMut(Action) -> (Option<Pair<'g>>, State),
) -> Result<Value, String> {
    let mut work = Work::default();
    let mut peak = 0;
    let mut tail_used = false;
    let mut resets = 0;
    let mut ids = 0;
    let mut committed = 0;
    let mut after_preview = false;
    let mut redraw_queries = 0;
    for (i, &(action, expected)) in steps.iter().enumerate() {
        let ((reply, state), trace) = capture(100_000, &[], || apply(action));
        let failure = || format!("{name}: wrong preview, state or trace at step {i}");
        if matches!(action, Insert(..)) {
            ids += 1;
        }
        if matches!(action, Preview(..)) && state.text != committed {
            return Err(failure());
        }
        committed = state.text;
        if state.ids != ids || trace.dropped != 0 || reply.is_some() != expected.is_some() {
            return Err(failure());
        }
        for node in trace.nodes {
            match node.event {
                Event::Query { clues, cells, .. } => {
                    let actual = clues.iter().map(|(c, s)| (*c, s.as_str()));
                    if !actual.eq(expected.ok_or_else(failure)?.iter().copied()) {
                        return Err(failure());
                    }
                    if after_preview && matches!(action, Read) {
                        redraw_queries += 1;
                    }
                    work.queries += 1;
                    work.cells += cells.len();
                }
                Event::Build { .. } => work.builds += 1,
                _ => {}
            }
        }
        if let (Some((lists, first)), Some(forms)) = (reply, expected) {
            let known = Known {
                forms,
                ..Known::default()
            };
            let table = g.table(LEMMA, &known);
            let projected = TARGETS.iter().map(|&t| table.get(t));
            let top = projected.clone().map(|v| Some(v?.first()?.form.clone()));
            let all = projected.map(|v| v.cloned().unwrap_or_default());
            if !lists.identical(&Reply::Lists(all.collect()))
                || !first.identical(&Reply::First(top.collect()))
            {
                return Err(failure());
            }
            work.returned += lists.bytes() + first.bytes();
        }
        after_preview = matches!(action, Preview(..)) && expected.is_some();
        peak = peak.max(state.text);
        resets = state.resets;
        tail_used |= state.tail;
        work.peak_slots = work.peak_slots.max(state.retained.0);
        work.peak_bytes = work.peak_bytes.max(state.retained.1);
    }
    Ok(json!({
        "arm": name, "steps": steps.len(), "queries": work.queries,
        "cells": work.cells, "builds": work.builds, "peak_slots": work.peak_slots,
        "peak_text_bytes": work.peak_bytes, "returned_text_bytes": work.returned,
        "peak_adapter_clue_bytes": peak, "resets": resets, "external_ids": ids,
        "extra_tail": tail_used, "redraw_queries": redraw_queries,
    }))
}

fn compare(g: &dyn Inflect, steps: &[Step]) -> Result<Value, String> {
    let mut sparse = editor::Editor::<Engine<'_>>::new(g, LEMMA);
    let mut ids = HashMap::<u64, u64>::new();
    let mut tail = false;
    let opaque = grade("sparse-slot", g, steps, |action| {
        let reply = slot!(sparse, ids, tail, action);
        let state = State {
            resets: sparse.resets(),
            ids: ids.len(),
            tail,
            text: sparse.text_bytes(),
            retained: sparse.retained(),
        };
        (reply, state)
    })?;
    let shared = |borrow: bool| {
        let mut app = shared::Editor::new(g, LEMMA);
        let mut ids = HashMap::<u64, u64>::new();
        let mut tail = false;
        let name = if borrow { "shared-view" } else { "shared-slot" };
        grade(name, g, steps, |action| {
            let reply = match action {
                Preview(id, fact) if borrow => {
                    (!ids.contains_key(&id)).then(|| draft(g, &app, fact))
                }
                _ => slot!(app, ids, tail, action),
            };
            let state = State {
                resets: 0,
                ids: ids.len(),
                tail,
                text: app.text_bytes(),
                retained: app.retained(),
            };
            (reply, state)
        })
    };
    Ok(json!([opaque, shared(false)?, shared(true)?]))
}

pub fn run(results: &mut serde_json::Map<String, Value>) -> Result<(), String> {
    const X: Fact = (1, "tulī");
    const Y: Fact = (1, "ferāvī");
    let g = fixtures::listed(7);
    let late: &[Step] = &[
        (Insert(u64::MAX, None), None),
        (Insert(0, Some(X)), None),
        (Read, Some(&[X])),
        (Preview(u64::MAX, Y), None),
        (Preview(7, X), Some(&[X, X])),
        (Read, Some(&[X])),
        (Replace(u64::MAX, Y), None),
        (Read, Some(&[Y, X])),
        (Preview(7, X), Some(&[Y, X, X])),
        (Read, Some(&[Y, X])),
    ];
    let commit: &[Step] = &[
        (Insert(9, Some(X)), None),
        (Insert(2, Some(Y)), None),
        (Withdraw(9), None),
        (Read, Some(&[Y])),
        (Preview(9, X), None),
        (Preview(1, X), Some(&[Y, X])),
        (Read, Some(&[Y])),
        (Insert(8, Some(X)), None),
        (Insert(1, Some(Y)), None),
        (Read, Some(&[Y, X, Y])),
    ];
    let mutant = grade("reserved-id", &g, &[(Preview(7, X), Some(&[X]))], |_| {
        let reply = draft(&g, &shared::Editor::new(&g, LEMMA), X);
        let state = State {
            resets: 0,
            ids: 1,
            tail: false,
            text: 0,
            retained: (0, 0),
        };
        (Some(reply), state)
    });
    if mutant.is_ok() {
        return Err("observer missed a preview consuming an ID".into());
    }
    results.insert("preview-late".into(), compare(&g, late)?);
    results.insert("preview-commit".into(), compare(&g, commit)?);
    Ok(())
}
