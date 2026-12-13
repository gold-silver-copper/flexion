//! Frozen-grammar counterfactuals. Actions and the observable selector only
//! see evaluator outputs. Gold is used for scoring and separately labeled
//! oracle controls, never to enumerate ordinary interventions.
use flexion::derivation::{self, Action, Event, Oracle, Site, Trace};
use flexion::{Candidate, Grammar, Known, Orthography};
use flexion_learn::{eval, learn::Learned};
use flexion_train::extract::Lexeme;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const ANALYSIS_NODES: usize = 8192;
type Table<'a> = Vec<Vec<Candidate<'a>>>;
type Model<'a> = Grammar<'a, u16, u16, u8>;

struct Question<'a> {
    cell: usize,
    gold: &'a [String],
    rank: Option<usize>,
    surface: Option<flexion_learn::measure::Kind>,
}

fn ranks(orth: &Orthography<'_>, table: &Table<'_>, qs: &[Question<'_>]) -> Vec<Option<usize>> {
    qs.iter()
        .map(|q| {
            let want = q.gold.first()?;
            table
                .get(q.cell)?
                .iter()
                .position(|c| eval::same_form(orth, &c.form, want))
        })
        .collect()
}

// Candidate's equality covers all fields, not just surfaces or rank. Also
// compare probability bits (including signed zero) for exact equivalence.
fn same(a: &Table<'_>, b: &Table<'_>) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_cell(a, b))
}

fn same_cell(a: &[Candidate<'_>], b: &[Candidate<'_>]) -> bool {
    a == b
        && a.iter()
            .zip(b)
            .all(|(a, b)| a.probability.to_bits() == b.probability.to_bits())
}

#[derive(Default, Clone, Copy)]
struct Effect {
    fixes: usize,
    breaks: usize,
    absent_to_first: usize,
    first_to_absent: usize,
}

impl Effect {
    fn of(qs: &[Question<'_>], alternate: &[Option<usize>]) -> Self {
        let mut effect = Self::default();
        for (q, rank) in qs.iter().zip(alternate) {
            effect.add(q.rank, *rank);
        }
        effect
    }

    fn add(&mut self, before: Option<usize>, after: Option<usize>) {
        self.fixes += usize::from(before != Some(0) && after == Some(0));
        self.breaks += usize::from(before == Some(0) && after != Some(0));
        self.absent_to_first += usize::from(before.is_none() && after == Some(0));
        self.first_to_absent += usize::from(before == Some(0) && after.is_none());
    }

    fn net(self) -> i64 {
        self.fixes as i64 - self.breaks as i64
    }

    fn accumulate(&mut self, other: Self) {
        self.fixes += other.fixes;
        self.breaks += other.breaks;
        self.absent_to_first += other.absent_to_first;
        self.first_to_absent += other.first_to_absent;
    }

    fn report(self) -> Value {
        json!({"fixes": self.fixes, "breaks": self.breaks, "net": self.net(),
            "absent_to_first": self.absent_to_first, "first_to_absent": self.first_to_absent})
    }
}

struct Replay<'g> {
    actions: Vec<Action>,
    table: Table<'g>,
    trace: Trace,
    ranks: Vec<Option<usize>>,
    effect: Effect,
    equivalent: Option<usize>,
}

impl Replay<'_> {
    fn applied(&self) -> bool {
        !self.trace.rejected_inventory
            && self.trace.attempts.len() == self.actions.len()
            && self
                .trace
                .attempts
                .iter()
                .all(|a| a.applied == 1 && a.incompatible.is_none())
    }

    fn report(&self, base: &Table<'_>, trace: Option<Trace>) -> Value {
        let changed_cells: Vec<_> = base
            .iter()
            .zip(&self.table)
            .enumerate()
            .filter_map(|(i, (a, b))| (!same_cell(a, b)).then_some(i))
            .collect();
        let mut report = self.effect.report();
        if let Some(fields) = report.as_object_mut() {
            fields.insert("actions".into(), json!(self.actions));
            fields.insert("trace".into(), json!(trace));
            fields.insert("attempts".into(), json!(self.trace.attempts));
            fields.insert("usable".into(), json!(self.applied()));
            fields.insert(
                "rejected_inventory".into(),
                json!(self.trace.rejected_inventory),
            );
            fields.insert("equivalent_to".into(), json!(self.equivalent));
            fields.insert("changed_cells".into(), json!(changed_cells));
            fields.insert("ranks".into(), json!(self.ranks));
        }
        report
    }
}

fn kind(action: &Action) -> &'static str {
    match action {
        Action::Spelling { .. } => "spelling",
        Action::Class { .. } => "class_selection",
        Action::Stem { .. } => "stem_binding",
        Action::Ending { .. } => "ending_block",
        Action::Parent { .. } => "parent_propagation",
        Action::Delegate { .. } => "direct_override",
        Action::WithoutLaws { .. } => "sound_law",
        Action::WithoutAccent { .. } => "accent",
    }
}

fn site(action: &Action) -> Option<&Site> {
    match action {
        Action::Spelling { .. } | Action::Class { .. } => None,
        Action::Stem { site, .. }
        | Action::Ending { site, .. }
        | Action::Parent { site, .. }
        | Action::Delegate { site }
        | Action::WithoutLaws { site }
        | Action::WithoutAccent { site } => Some(site),
    }
}

// Fixed before scoring, not fitted or calibrated. Require a complete,
// unsplit incumbent. Choose only a strictly leading retained choice with
// at least twice the runner-up's raw weight. Class edits additionally need
// explicit majority rule evidence with at least three supporting examples.
fn incumbent_choice(trace: &Trace) -> Option<Action> {
    if trace.dropped > 0
        || trace
            .nodes
            .iter()
            .any(|n| matches!(n.event, Event::Segment { .. }))
    {
        return None;
    }
    let mut attempts = trace.nodes.iter().filter_map(|n| match &n.event {
        Event::SpellingAttempt { lemma } => Some((n.id, lemma)),
        _ => None,
    });
    let (root, lemma) = attempts.next()?;
    if attempts.next().is_some() {
        return None;
    }
    let children = || trace.nodes.iter().filter(|n| n.parent == Some(root));
    let mut spellings: Vec<_> = children()
        .filter_map(|n| match &n.event {
            Event::Spelling {
                letters, weight, ..
            } => Some((*weight, letters)),
            _ => None,
        })
        .collect();
    spellings.sort_by(|a, b| b.0.total_cmp(&a.0));
    let dominates =
        |a: f32, b: f32| a.is_finite() && b.is_finite() && b >= 0.0 && a > b && a >= 2.0 * b;
    let (weight, spelling) = spellings.first()?;
    if let Some((other, _)) = spellings.get(1) {
        return dominates(*weight, *other).then(|| Action::Spelling {
            lemma: lemma.clone(),
            letters: (*spelling).clone(),
        });
    }
    let mut classes: Vec<_> = children()
        .filter_map(|n| match &n.event {
            Event::Reading {
                class,
                weight,
                evidence,
                retained: true,
                ..
            } => Some((*weight, *class, evidence)),
            _ => None,
        })
        .collect();
    classes.sort_by(|a, b| b.0.total_cmp(&a.0));
    let ((weight, paradigm, evidence), (other, ..)) = (classes.first()?, classes.get(1)?);
    let (_, count, total) = evidence.as_ref()?;
    (dominates(*weight, *other) && *count >= 3 && count <= total && *count > total / 2).then(|| {
        Action::Class {
            spelling: (*spelling).clone(),
            paradigm: *paradigm,
        }
    })
}

// Deliberately retain the failed policy as a negative control. Conditioning
// can raise mass simply by deleting competitors; this is not new evidence.
// It operates on
// all runtime cells (including unscored ones). Restrict to single retained
// spelling/class choices, and abstain on any mass loss or output disagreement.
fn overconfidence(base: &Table<'_>, replays: &[Replay<'_>]) -> usize {
    let mut chosen: Option<(usize, &Table<'_>)> = None;
    let mass = |cs: &[Candidate<'_>]| cs.first().map_or(0.0, |c| c.probability);
    for (i, r) in replays.iter().enumerate() {
        if !r.applied()
            || !matches!(
                &*r.actions,
                [Action::Spelling { .. } | Action::Class { .. }]
            )
        {
            continue;
        }
        let mut improved = false;
        let mut loses = false;
        for (a, b) in base.iter().zip(&r.table) {
            let different_first = a.first().map(|c| &c.form) != b.first().map(|c| &c.form);
            loses |= mass(b) < mass(a) || (different_first && mass(b) <= mass(a));
            improved |= different_first && mass(b) > mass(a);
        }
        if improved && !loses {
            match chosen {
                Some((_, t)) if !same(t, &r.table) => return 0,
                None => chosen = Some((i, &r.table)),
                _ => (),
            }
        }
    }
    chosen.map_or(0, |(i, _)| i)
}

#[derive(Default)]
struct TypedWord {
    entries: Vec<usize>,
    trials: Vec<(Vec<Action>, Option<Effect>)>,
}

impl TypedWord {
    fn add(&mut self, id: usize, replays: &[Replay<'_>]) -> Result<(), String> {
        let trial = |r: &Replay<'_>| r.applied().then_some(r.effect);
        if self.entries.is_empty() {
            self.trials = replays
                .iter()
                .map(|r| (r.actions.clone(), trial(r)))
                .collect();
        } else {
            if self
                .trials
                .iter()
                .map(|(a, e)| (a, e.is_some()))
                .ne(replays.iter().map(|r| (&r.actions, r.applied())))
            {
                return Err(format!(
                    "headword-only replay inventory drift at entry {id}"
                ));
            }
            for ((_, sum), r) in self.trials.iter_mut().zip(replays) {
                if let Some(sum) = sum {
                    sum.accumulate(r.effect);
                }
            }
        }
        self.entries.push(id);
        Ok(())
    }

    fn best(&self) -> (usize, Effect) {
        // Prefer abstention over ties; otherwise fewer breaks and fewer edits.
        self.trials
            .iter()
            .enumerate()
            .filter_map(|(i, (actions, effect))| Some((i, actions.len(), (*effect)?)))
            .max_by_key(|&(i, n, e)| (e.net(), std::cmp::Reverse((e.breaks, n, i))))
            .map_or((0, Effect::default()), |(i, _, e)| (i, e))
    }
}

fn supports(before: Option<usize>, after: Option<usize>) -> bool {
    before != Some(0) && after.is_some_and(|a| before.is_none_or(|b| a < b))
}

fn minimal_rescues(q: usize, before: Option<usize>, replays: &[Replay<'_>]) -> Vec<usize> {
    let improves =
        |r: &Replay<'_>| r.applied() && r.ranks.get(q).is_some_and(|&a| supports(before, a));
    replays
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            if !improves(r) {
                return None;
            }
            let after = r.ranks.get(q).copied().flatten()?;
            let redundant = r.actions.len() == 2
                && replays.iter().any(|s| {
                    matches!(&*s.actions, [a] if r.actions.contains(a))
                        && improves(s)
                        && s.ranks
                            .get(q)
                            .copied()
                            .flatten()
                            .is_some_and(|b| b <= after)
                });
            (!redundant).then_some(i)
        })
        .collect()
}

fn reading(trace: &Trace, mut parent: Option<usize>) -> Option<(usize, usize)> {
    let mut class = None;
    while let Some(node) = parent.and_then(|i| trace.nodes.get(i)) {
        match &node.event {
            Event::Reading { class: c, .. } => class.get_or_insert(*c),
            Event::SpellingAttempt { .. } => return Some((node.id, class?)),
            Event::EvidenceProbe => return None,
            _ => {
                parent = node.parent;
                continue;
            }
        };
        parent = node.parent;
    }
    None
}

fn oracle_site(trace: &Trace, parent: Option<usize>, cell: usize) -> Option<Site> {
    let (attempt, paradigm) = reading(trace, parent)?;
    // A whole-word attestation is not an observation of a split component.
    let mut ancestor = trace.nodes.get(attempt)?.parent;
    while let Some(node) = ancestor.and_then(|i| trace.nodes.get(i)) {
        if matches!(node.event, Event::Segment { .. }) {
            return None;
        }
        ancestor = node.parent;
    }
    let spelling = trace
        .nodes
        .get(attempt + 1..)?
        .iter()
        .find_map(|n| match &n.event {
            Event::Spelling {
                letters,
                primary: true,
                ..
            } if n.parent == Some(attempt) => Some(letters.clone()),
            _ => None,
        })?;
    Some(Site {
        spelling,
        paradigm,
        cell,
    })
}

fn observed(trace: &Trace, cell: usize) -> impl Iterator<Item = usize> + '_ {
    trace.nodes.iter().filter_map(move |n| match n.event {
        Event::Ranked { cell: c, .. }
        | Event::Gap { cell: c }
        | Event::Surface { cell: c, .. }
        | Event::Direct { cell: c, .. }
        | Event::Dependency { cell: c, .. }
        | Event::Build { cell: c }
        | Event::Cycle { cell: c }
            if c == cell =>
        {
            Some(n.id)
        }
        _ => None,
    })
}

fn links(
    ids: impl Iterator<Item = usize>,
    node_cap: usize,
    link_cap: usize,
) -> (Vec<usize>, usize) {
    let mut kept = Vec::new();
    let mut omitted = 0;
    for id in ids {
        if id < node_cap && kept.len() < link_cap {
            kept.push(id);
        } else {
            omitted += 1;
        }
    }
    (kept, omitted)
}

fn parents(trace: &Trace) -> Vec<(usize, usize)> {
    trace
        .nodes
        .iter()
        .filter_map(|n| match n.event {
            Event::Dependency {
                cell,
                from,
                followed: true,
                ..
            } if reading(trace, n.parent).is_some() => Some((cell, from)),
            _ => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn ancestors(edges: &[(usize, usize)], cell: usize) -> BTreeSet<usize> {
    let mut seen = BTreeSet::new();
    let mut todo = vec![cell];
    while let Some(cell) = todo.pop() {
        for (_, parent) in edges.iter().filter(|&&(c, _)| c == cell) {
            if seen.insert(*parent) {
                todo.push(*parent);
            }
        }
    }
    seen
}

fn oracle_controls(
    g: &Model<'_>,
    word: &Lexeme,
    qs: &[Question<'_>],
    trace: &Trace,
    deep: bool,
) -> Value {
    let known = Known::default();
    let full = Oracle::FullyMarked {
        lemma: word.full.clone(),
    };
    let mut seen = BTreeSet::new();
    let sources = trace
        .nodes
        .iter()
        .filter_map(|n| {
            let Event::Dependency {
                cell,
                from,
                followed: true,
                ..
            } = n.event
            else {
                return None;
            };
            if cell == from {
                return None;
            }
            let form = word.cells.get(from)?.first()?;
            let site = oracle_site(trace, n.parent, cell)?;
            let oracle = Oracle::Source {
                site,
                from,
                letters: g.orthography.read(form).letters,
            };
            seen.insert(oracle_key(&oracle))
                .then_some((oracle, word.lemma.as_str(), Some(from)))
        })
        .collect::<Vec<_>>();
    let cap = if deep { 8 } else { 2 };
    let omitted = sources.len().saturating_sub(cap);
    let controls = std::iter::once((full, word.full.as_str(), g.lemma_cell))
        .chain(sources.into_iter().take(cap));
    let controls: Vec<_> = controls
        .map(|(oracle, typed, excluded)| {
            let (table, path) =
                derivation::capture_oracle(ANALYSIS_NODES, &[], &oracle, || g.table(typed, &known));
            let ranks = ranks(&g.orthography, &table, qs);
            let mut effect = Effect::default();
            let mut eligible = 0;
            for (q, rank) in qs.iter().zip(ranks) {
                if Some(q.cell) != excluded {
                    eligible += 1;
                    effect.add(q.rank, rank);
                }
            }
            let mut report = effect.report();
            if let Some(fields) = report.as_object_mut() {
                fields.insert("control".into(), json!(oracle));
                fields.insert("scored_cells".into(), json!(eligible));
                fields.insert("excluded_cell".into(), json!(excluded));
                fields.insert("hook_reached".into(), json!(path.oracle_applied));
                fields.insert(
                    "used_correction_nodes".into(),
                    json!(
                        path.nodes
                            .iter()
                            .filter(|n| matches!(n.event, Event::Correction { used: true, .. }))
                            .count()
                    ),
                );
                fields.insert("analysis_nodes_dropped".into(), json!(path.dropped));
            }
            report
        })
        .collect();
    json!({"runs": controls, "omitted_source_sites_in_captured_incumbent": omitted})
}

fn oracle_key(o: &Oracle) -> (String, usize, usize, usize) {
    match o {
        Oracle::Source { site, from, .. } => {
            (site.spelling.clone(), site.paradigm, site.cell, *from)
        }
        Oracle::FullyMarked { lemma } => (lemma.clone(), 0, 0, 0),
    }
}

#[derive(Default)]
struct Count {
    cells: usize,
    entries: BTreeSet<usize>,
    families: BTreeSet<u64>,
    parent_pairs: BTreeSet<(usize, usize)>,
}

impl Count {
    fn add(&mut self, entry: usize, family: u64, parents: &BTreeSet<usize>) {
        self.cells += 1;
        self.entries.insert(entry);
        self.families.insert(family);
        self.parent_pairs
            .extend(parents.iter().map(|&p| (entry, p)));
    }

    fn report(&self) -> Value {
        json!({"cells": self.cells, "entries": self.entries.len(), "families": self.families.len(),
            "observed_entry_parent_pairs": self.parent_pairs.len()})
    }
}

#[derive(Default)]
struct Opportunity {
    effect: Effect,
    tried: usize,
    supporting: BTreeSet<u64>,
    complete: BTreeSet<u64>,
    worst_breaks: usize,
}

fn recommendations(opportunities: BTreeMap<&str, Opportunity>) -> Vec<Value> {
    let mut ladder: Vec<_> = opportunities
        .into_iter()
        .filter(|(_, o)| o.effect.fixes > 0)
        .collect();
    // One deterministic screening order, not an estimate of expected gain.
    ladder.sort_by_key(|(k, o)| {
        (
            std::cmp::Reverse((o.supporting.len(), o.effect.net(), o.complete.len())),
            o.worst_breaks,
            o.tried,
            *k,
        )
    });
    ladder.into_iter().map(|(k, o)| json!({
        "intervene_on": k, "best_single_per_entry_hindsight": o.effect.report(),
        "independent_screen_families_with_fix": o.supporting.len(), "usable_single_trials": o.tried,
        "priority": [o.supporting.len() as i64, o.effect.net(), o.complete.len() as i64, -(o.worst_breaks as i64), -(o.tried as i64)],
        "supporting_families_with_complete_incumbent":o.complete.len(), "worst_single_trial_breaks":o.worst_breaks,
        "inference": "Opportunity upper bound within tested single edits with abstention; family support is operational, not historical independence. Zero selected entries are not evidence of impossibility.",
        "next_experiment": "Freeze a headword-only trigger on a separate teaching split; retest on new excluded families with a fixed full-paradigm roster. Reject if family-resampled net gain fails to clear zero or gains concentrate in one family.",
        "risk": "Hindsight picks using gold; the signal needed to choose the edit may be unobservable. Trial count measures search cost, not modeled deployment cost."
    })).collect()
}

type Generated = Vec<Vec<Option<String>>>;

pub(super) fn inspect(
    fit: &Learned<'_>,
    test: &[(&Lexeme, u64)],
    deep: bool,
    focus: Option<usize>,
) -> Result<(Value, Generated), String> {
    let g = &fit.grammar;
    if focus.is_some_and(|c| c >= g.cells) {
        return Err("focus cell outside paradigm".into());
    }
    let orth = &g.orthography;
    let known = Known::default();
    let words: Vec<_> = test.iter().map(|(l, _)| l.to_entry()).collect();
    let refs: Vec<_> = words.iter().collect();
    // Reuse the evaluator's surface taxonomy (including homographs) and
    // validate against its *projected* roster and candidate ranks.
    let outcomes = eval::outcomes(g, orth, "", &refs, eval::Input::Headword, &fit.seen, |_| {
        true
    });
    let mut outcomes = outcomes.iter().peekable();
    let mut entries = Vec::with_capacity(test.len());
    let mut generated = Vec::with_capacity(test.len());
    let mut causes: BTreeMap<&str, Count> = BTreeMap::new();
    let mut involved: BTreeMap<&str, Count> = BTreeMap::new();
    let mut states = BTreeMap::from([("first", 0usize), ("lower", 0), ("absent", 0), ("gap", 0)]);
    let mut surfaces = BTreeMap::new();
    let mut negative = Effect::default();
    let mut opportunities: BTreeMap<&str, Opportunity> = BTreeMap::new();
    let mut typed_words: BTreeMap<&str, TypedWord> = BTreeMap::new();
    let (mut hindsight, mut coherent, mut policy) =
        (Effect::default(), Effect::default(), Effect::default());
    let (mut missing_detail, mut dropped_analysis, mut omitted_suggestions) = (0, 0, 0);
    let (
        mut runs,
        mut usable,
        mut equivalents,
        mut pair_runs,
        mut pair_only_first,
        mut policy_acts,
    ) = (0, 0, 0, 0, 0, 0);
    for (id, &(word, family)) in test.iter().enumerate() {
        if word.cells.len() != g.cells {
            return Err(format!("replay cell roster mismatch at entry {id}"));
        }
        let mut qs = Vec::new();
        while outcomes.peek().is_some_and(|o| o.word == id) {
            let Some(o) = outcomes.next() else {
                break;
            };
            let gold = word
                .cells
                .get(o.cell)
                .ok_or_else(|| format!("replay missing cell at entry {id}"))?;
            qs.push(Question {
                cell: o.cell,
                gold,
                rank: o.rank,
                surface: o.error,
            });
        }
        let roster: Vec<_> = qs.iter().map(|q| q.cell).collect();
        let query = || g.table(&word.lemma, &known);
        let plain = query();
        let (base, mut trace) = derivation::capture(ANALYSIS_NODES, &[], query);
        let selected: Table<'_> = roster
            .iter()
            .filter_map(|&i| base.get(i).cloned())
            .collect();
        if !same(&plain, &base)
            || !same(&selected, &g.table_cells(&word.lemma, &roster, &known))
            || ranks(orth, &base, &qs)
                .into_iter()
                .ne(qs.iter().map(|q| q.rank))
        {
            return Err(format!(
                "full ordered identity/projection replay mismatch at entry {id}"
            ));
        }
        generated.push(
            base.iter()
                .map(|cs| cs.first().map(|c| c.form.clone()))
                .collect(),
        );
        // A projected recording can expose a late decision hidden by the
        // full-table node cap. Never score it instead of the whole table.
        let project = |cell: usize, actions: &[Action], table: &Table<'_>, limit| {
            let (one, t) = derivation::capture(limit, actions, || {
                g.table_cells(&word.lemma, &[cell], &known)
            });
            if !one
                .first()
                .zip(table.get(cell))
                .is_some_and(|(a, b)| same_cell(a, b))
            {
                return Err(format!(
                    "focused projection mismatch at entry {id}, cell {cell}"
                ));
            }
            Ok(t)
        };
        let policy_choice = incumbent_choice(&trace);
        if let Some(c) = focus {
            trace = project(c, &[], &base, ANALYSIS_NODES)?;
        }
        let parent_edges = parents(&trace);
        dropped_analysis += trace.dropped;
        omitted_suggestions += trace.omitted_suggestions;
        let actions = trace.actions();
        let pairs = trace.pairs();
        pair_runs += pairs.len();
        let mut replays = Vec::<Replay<'_>>::new();
        for actions in std::iter::once(vec![])
            .chain(actions.into_iter().map(|a| vec![a]))
            .chain(pairs.into_iter().map(Vec::from))
        {
            let (table, replay_trace) = derivation::capture(0, &actions, query);
            if actions.is_empty() && !same(&base, &table) {
                return Err(format!("aggregate identity replay mismatch at entry {id}"));
            }
            let ranks = ranks(orth, &table, &qs);
            let effect = Effect::of(&qs, &ranks);
            let mut r = Replay {
                actions,
                table,
                trace: replay_trace,
                ranks,
                effect,
                equivalent: None,
            };
            runs += 1;
            if r.applied() {
                usable += 1;
                r.equivalent = replays
                    .iter()
                    .position(|other| other.applied() && same(&r.table, &other.table));
                equivalents += usize::from(r.equivalent.is_some());
            }
            replays.push(r);
        }
        typed_words
            .entry(&word.lemma)
            .or_default()
            .add(id, &replays)?;
        if let Some(r) = replays.get(overconfidence(&base, &replays)) {
            negative.accumulate(r.effect);
        }
        let policy_id = policy_choice
            .and_then(|action| {
                replays
                    .iter()
                    .position(|r| r.applied() && r.actions == std::slice::from_ref(&action))
            })
            .unwrap_or(0);
        if let Some(r) = replays.get(policy_id) {
            policy.accumulate(r.effect);
        }
        policy_acts += usize::from(policy_id != 0);
        let mut per_kind: BTreeMap<_, Effect> = BTreeMap::new();
        for r in replays.iter().filter(|r| r.applied()) {
            if let [a] = &*r.actions {
                let k = kind(a);
                let opportunity = opportunities.entry(k).or_default();
                opportunity.tried += 1;
                opportunity.worst_breaks = opportunity.worst_breaks.max(r.effect.breaks);
                let best = per_kind.entry(k).or_default();
                if (r.effect.net(), std::cmp::Reverse(r.effect.breaks))
                    > (best.net(), std::cmp::Reverse(best.breaks))
                {
                    *best = r.effect;
                }
            }
        }
        for (k, effect) in per_kind {
            let o = opportunities.entry(k).or_default();
            if effect.fixes > 0 {
                o.supporting.insert(family);
                if trace.dropped == 0 {
                    o.complete.insert(family);
                }
            }
            o.effect.accumulate(effect);
        }
        let retain = id < if deep { 24 } else { 8 };
        let node_cap = if deep { 4096 } else { 1536 };
        let controls = oracle_controls(g, word, &qs, &trace, deep);
        trace.dropped += trace
            .nodes
            .len()
            .saturating_sub(if retain { node_cap } else { 0 });
        let export_cap = if retain { node_cap } else { 0 };
        let mut cells = Vec::with_capacity(qs.len());
        for (i, q) in qs.iter().enumerate() {
            let state = match q.rank {
                Some(0) => "first",
                Some(_) => "lower",
                None if base.get(q.cell).is_none_or(Vec::is_empty) => "gap",
                None => "absent",
            };
            *states.entry(state).or_insert(0usize) += 1;
            if let Some(surface) = q.surface {
                *surfaces.entry(surface.to_string()).or_insert(0usize) += 1;
            }
            let rescuers = minimal_rescues(i, q.rank, &replays);
            let mut types = BTreeSet::new();
            let mut sets = BTreeSet::new();
            let mut good_single = false;
            let mut good_pair = false;
            let mut exact = q.rank == Some(0);
            for r in replays.iter().filter(|r| r.applied()) {
                if r.ranks.get(i) == Some(&Some(0)) {
                    exact = true;
                    good_single |= r.actions.len() == 1;
                    good_pair |= r.actions.len() == 2;
                }
            }
            let interaction = q.rank != Some(0) && good_pair && !good_single;
            pair_only_first += usize::from(interaction);
            hindsight.add(q.rank, if exact { Some(0) } else { q.rank });
            let ancestors = ancestors(&parent_edges, q.cell);
            for r in rescuers.iter().filter_map(|&r| replays.get(r)) {
                let mut kinds = Vec::new();
                for a in &r.actions {
                    types.insert(kind(a));
                    kinds.push(kind(a));
                }
                kinds.sort_unstable();
                sets.insert(kinds);
            }
            let only = sets.first().filter(|_| sets.len() == 1);
            let cause = match (q.rank, only.map(Vec::as_slice)) {
                (Some(0), _) => "correct",
                (Some(_), _) => "ranking",
                (None, Some([k])) => *k,
                (None, Some(_)) => "interaction",
                (None, None) if !sets.is_empty() => "overlapping",
                _ => "unresolved",
            };
            causes.entry(cause).or_default().add(id, family, &ancestors);
            for k in types {
                involved.entry(k).or_default().add(id, family, &ancestors);
            }
            let action_sites: Vec<_> = rescuers
                .iter()
                .filter_map(|&r| replays.get(r))
                .flat_map(|r| r.actions.iter().filter_map(site))
                .collect();
            let (links, omitted) = links(observed(&trace, q.cell), export_cap, 24);
            let inventory = base
                .get(q.cell)
                .map(|cs| cs.iter().map(derivation::Scored::from).collect::<Vec<_>>());
            cells.push(json!({"inventory":inventory,"cell": q.cell, "gold": q.gold, "rank": q.rank, "cause": cause,
                "state": state, "surface_kind": q.surface.map(|s| s.to_string()),
                "evidence": {"basis": match cause { "correct" | "ranking" => "observed", "unresolved" => "unknown", _ => "bounded_replay" },
                    "node_ids":links,"observed_links_omitted":omitted, "minimal_tested_replays": rescuers,
                    "action_kinds": sets, "action_sites": action_sites, "observed_parent_cells": ancestors,
                    "first_only_with_pair": interaction}}));
        }
        let mut replay_reports = Vec::new();
        let mut detailed = 0;
        for r in &replays {
            let noteworthy =
                r.applied() && r.equivalent.is_none() && r.effect.fixes + r.effect.breaks > 0;
            let detail = if noteworthy && retain && detailed < if deep { 5 } else { 2 } {
                let (repeat, t) = derivation::capture(node_cap, &r.actions, query);
                if !same(&repeat, &r.table) {
                    return Err(format!("detailed replay mismatch at entry {id}"));
                }
                detailed += 1;
                if let Some(cell) = focus {
                    Some(project(cell, &r.actions, &repeat, node_cap)?)
                } else {
                    Some(t)
                }
            } else {
                missing_detail += usize::from(!r.actions.is_empty());
                None
            };
            replay_reports.push(r.report(&base, detail));
        }
        let pre_pruning = trace
            .nodes
            .iter()
            .filter_map(|n| match &n.event {
                Event::Pruned { .. }
                | Event::BuildResult {
                    retained: false, ..
                } => Some(n.id),
                _ => None,
            })
            .collect::<Vec<_>>();
        let (pre_pruning, omitted_prunes) = links(pre_pruning.into_iter(), export_cap, export_cap);
        trace.nodes.truncate(export_cap);
        entries.push(
            json!({"id": id, "family": family, "lemma": word.lemma, "focus":focus, "trace": trace,
            "cells": cells, "replays": replay_reports, "oracle_controls": controls,
            "pre_pruning_node_ids": pre_pruning,"pruning_links_omitted":omitted_prunes, "observable_replay": policy_id}),
        );
    }
    if outcomes.next().is_some() {
        return Err("unmatched replay outcomes".into());
    }
    for word in typed_words.values() {
        let (chosen, effect) = word.best();
        coherent.accumulate(effect);
        for &id in &word.entries {
            if let Some(entry) = entries.get_mut(id) {
                entry["coherent_replay"] = json!(chosen);
            }
        }
    }
    let causes: BTreeMap<_, _> = causes.iter().map(|(k, c)| (*k, c.report())).collect();
    let involved: BTreeMap<_, _> = involved.iter().map(|(k, c)| (*k, c.report())).collect();
    let totals = json!({"cells": states.values().sum::<usize>(), "states": states,
        "surface_errors": surfaces, "exclusive_causes": causes, "nonexclusive_action_involvement": involved,
        "per_cell_hindsight": hindsight.report(), "coherent_per_typed_word_hindsight": coherent.report(),
        "overconfidence_control":negative.report(), "observable_on_excluded_families": policy.report(), "observable_entries_acted_on": policy_acts,
        "searched": {"runs_including_identity": runs, "usable": usable, "equivalent_usable_runs": equivalents,
            "pair_runs": pair_runs, "first_only_with_pair_cells": pair_only_first,
            "runtime_omitted_suggestion_events": omitted_suggestions, "analysis_nodes_dropped": dropped_analysis,
            "nonidentity_traces_omitted": missing_detail}});
    Ok((
        json!({"focus":focus,"summary": "Frozen headword replay; strict dictionary first, zero-based rank.",
        "totals": totals, "entries": entries, "recommendations": recommendations(opportunities),
        "method": {"roster": "same as headword evaluator; all runtime cells recomputed per action",
            "inventory": "identity, up to 24 singles balanced across kinds and cells and 24 nearby legal pairs; original spelling and class weights retained; total legal pairs beyond runtime cap not exposed",
            "pre_pruning": "component prunes and rejected dependency builds are observations, not proof of a corresponding whole-word candidate",
            "diagnosis": "earliest observed or replay-supported among tested alternatives; no failure cause inferred solely from the surface",
            "equivalence": "per entry, complete ordered tables, score bits, variants, statuses and evidence",
            "coherent": "one action set for the whole typed headword and all its homographs; maximize first-rank net, break ties by fewer breaks, fewer edits then encounter order; incumbent allowed",
            "observable": "Unsegmented, complete incumbent only: prefer the leading spelling or class if its mass is twice the runner-up; class must have majority evidence and at least three supports. Otherwise abstain.",
            "overconfidence_control":"Select a retained spelling/class choice with no lower first mass anywhere and a strict mass increase on changed first surfaces; abstain if edits disagree. This conditions away competitors, not independent evidence.",
            "oracle": "separate fully marked control and first 2/8 distinct followed source sites with attestation; never counted in legitimate search; source/lemma cell excluded from matched scoring",
            "parent_count": "distinct (entry, parent cell) on observed followed edges, unions across readings; lower bound under trace truncation",
            "limits": "capture 8192 incumbent analysis nodes per entry; export first 8/24 incumbent traces and first 2/5 score-changing distinct replays each, max 1536/4096 nodes per saved trace"}}),
        generated,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Learned<'static> {
        let paradigms = [
            ("regular", 4, "~o\t~avi\t~x\t~m"),
            ("competitor", 6, "~o\t~a\t~z\t~n"),
        ];
        const DERIVED: u16 = 2;
        const SOURCE: u16 = 1;
        let grammar = Grammar {
            orthography: Orthography::default(),
            cells: 4,
            lemma_cell: Some(0),
            capitalized: false,
            paradigms: paradigms
                .into_iter()
                .map(|(name, words, table)| flexion::Paradigm {
                    name: name.into(),
                    words,
                    lemma: "~o".into(),
                    parent: None,
                    reads: None,
                    affix: None,
                    stems: "".into(),
                    inherent: (&[][..]).into(),
                    table: table.into(),
                })
                .collect::<Vec<_>>()
                .into(),
            paradigm: flexion::choice! { rules {} listed {} },
            relations: vec![
                flexion::relation!(DERIVED, [SOURCE], [("~i", "~isti")], rules {
                "" => [0 10],
            } listed {}, true, None),
            ]
            .into(),
            feature: None,
            prefixes: None,
            heads: Default::default(),
            compound: None,
            kept: (&[][..]).into(),
            accent: None,
            laws: None,
            spellings: (&[][..]).into(),
            marks: None,
            slots: (&[][..]).into(),
            tables: (&[][..]).into(),
            irregular: Default::default(),
            smoothing: 1.0,
            sharpness: flexion::Sharpness::ONE,
            trust: flexion::Trust::FULL,
        };
        Learned {
            grammar,
            feature: None,
            members: vec![],
            irregular: vec![],
            seen: vec![],
            laws: vec![],
            stats: Default::default(),
            stability: 0.0,
            views: vec![],
            trace: Default::default(),
            unpruned: vec![],
        }
    }

    fn word() -> Lexeme {
        Lexeme {
            lemma: "fero".into(),
            full: "fero".into(),
            key: "fero".into(),
            cells: ["fero", "tuli", "feravisti", "fern"]
                .map(|s| vec![s.into()])
                .into(),
            inherent: vec![],
            order: 0,
            senses: 1,
            source: 0,
            vulgar: false,
            of: Default::default(),
            editors: Default::default(),
            links: vec![],
        }
    }

    #[test]
    fn real_pair_rescues_first_but_breaks_another_cell() {
        let fit = fixture();
        let word = word();
        let (report, generated) = inspect(&fit, &[(&word, 7)], false, None).unwrap();
        let (focused, projected) = inspect(&fit, &[(&word, 7)], false, Some(2)).unwrap();
        assert_eq!(generated, projected);
        assert_eq!(focused["entries"][0]["focus"], 2);
        assert!(inspect(&fit, &[(&word, 7)], false, Some(99)).is_err());
        let (again, again_generated) = inspect(&fit, &[(&word, 7)], false, None).unwrap();
        assert_eq!((report.clone(), &generated), (again, &again_generated));
        assert_eq!(generated[0][0].as_deref(), Some("fero"));
        assert_eq!(report["totals"]["cells"], 3);
        assert_eq!(report["totals"]["per_cell_hindsight"]["fixes"], 1);
        assert_eq!(
            report["totals"]["coherent_per_typed_word_hindsight"]["net"],
            0
        );
        assert_eq!(
            report["totals"]["observable_on_excluded_families"]["net"],
            0
        );
        assert_eq!(
            report["entries"][0]["cells"][1]["evidence"]["first_only_with_pair"],
            true
        );
        assert!(
            report["entries"][0]["replays"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["actions"].as_array().unwrap().len() == 2
                    && r["fixes"] == 1
                    && r["breaks"] == 1)
        );
        let exclusive: u64 = report["totals"]["exclusive_causes"]
            .as_object()
            .unwrap()
            .values()
            .map(|v| v["cells"].as_u64().unwrap())
            .sum();
        assert_eq!(report["totals"]["cells"], exclusive);
        // Observable selection and ordinary action enumeration cannot depend on changed gold.
        let mut different = word.clone();
        different.cells[2][0] = "ferz".into();
        let (changed, _) = inspect(&fit, &[(&different, 7)], false, None).unwrap();
        let a = &report["entries"][0];
        let b = &changed["entries"][0];
        assert_eq!(a["observable_replay"], b["observable_replay"]);
        assert!(
            a["replays"]
                .as_array()
                .unwrap()
                .iter()
                .zip(b["replays"].as_array().unwrap())
                .all(|(a, b)| a["actions"] == b["actions"])
        );
    }

    #[test]
    fn delegation_matches_materialized_grammar_edit() {
        let fit = fixture();
        let known = Known::default();
        let action = Action::Delegate {
            site: Site {
                spelling: "fero".into(),
                paradigm: 0,
                cell: 2,
            },
        };
        let (edited, path) =
            derivation::capture(0, &[action], || fit.grammar.table("fero", &known));
        assert!(
            path.attempts
                .iter()
                .all(|a| a.applied == 1 && a.incompatible.is_none())
        );
        let mut materialized = fit.grammar.clone();
        materialized.paradigms.to_mut()[0].table = "~o\t~avi\t=\t~m".into();
        assert!(same(&edited, &materialized.table("fero", &known)));
    }

    #[test]
    fn oracle_source_is_matched_and_separate() {
        let mut fit = fixture();
        fit.grammar.paradigms.to_mut()[0].table = "~o\t~avi\t=\t~m".into();
        let mut word = word();
        word.cells[2][0] = "tulisti".into();
        let (report, _) = inspect(&fit, &[(&word, 7)], false, None).unwrap();
        let entry = &report["entries"][0];
        assert_eq!(entry["cells"][1]["cause"], "unresolved");
        let source = &entry["oracle_controls"]["runs"][1];
        assert_eq!(source["excluded_cell"], 1);
        assert_eq!(source["scored_cells"], 2);
        assert_eq!(source["used_correction_nodes"], 1);
        let g = &fit.grammar;
        let table = g.table("fero", &Known::default());
        let reordered = g.table_cells("fero", &[3, 1, 2, 2, 0], &Known::default());
        assert!(same(
            &reordered,
            &[3, 1, 2, 2, 0].iter().map(|&c| table[c].clone()).collect()
        ));
    }
}
