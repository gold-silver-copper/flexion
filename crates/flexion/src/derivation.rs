//! Bounded, thread-local research capture of the real evaluator. Local IDs
//! are valid only in one trace; callers own grammar, roster and run identity.
use serde::Serialize;
use std::cell::RefCell;

/// A forward reading and cell, in the frozen grammar and query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Site {
    /// Restored letters before casing and stress, as in a `spelling` node.
    pub spelling: String,
    pub paradigm: usize,
    pub cell: usize,
}

/// One explicit change to ordinary inference. Class and spelling selection
/// keep the chosen alternative's original weight. Cell edits run before
/// memoization, so descendants see the edit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Spelling {
        lemma: String,
        letters: String,
    },
    Class {
        spelling: String,
        paradigm: usize,
    },
    Stem {
        site: Site,
        piece: usize,
        donor: usize,
    },
    Ending {
        site: Site,
        table: String,
    },
    Parent {
        site: Site,
        from: usize,
    },
    Delegate {
        site: Site,
    },
    WithoutLaws {
        site: Site,
    },
    WithoutAccent {
        site: Site,
    },
}

/// Hindsight controls are deliberately unavailable through `capture`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Oracle {
    /// Replace an unlisted relation's source at the point of correction;
    /// ordinary compatibility and source mass checks still apply.
    Source {
        site: Site,
        from: usize,
        letters: String,
    },
    /// Caller must issue the query with its oracle-marked headword; sets
    /// `Known::full` for the matching table request.
    FullyMarked { lemma: String },
}

/// A chronological node or edge occurrence. The node's `parent` is the
/// active decision scope. `Reuse` links to the original memoized build.
#[derive(Debug, Clone, Serialize)]
pub struct Node {
    pub id: usize,
    pub parent: Option<usize>,
    #[serde(flatten)]
    pub event: Event,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    Query {
        lemma: String,
        cells: Vec<usize>,
        full: bool,
        clues: Vec<(usize, String)>,
        inherent: Vec<(u8, u8)>,
    },
    EvidenceProbe,
    Projection {
        cells: Vec<usize>,
        top1: bool,
    },
    ProjectionRetry,
    SpellingAttempt {
        lemma: String,
    },
    Spelling {
        letters: String,
        weight: f32,
        primary: bool,
    },
    Segment {
        method: &'static str,
        first: String,
        rest: String,
        weights: Vec<f32>,
    },
    Rejected {
        reason: &'static str,
    },
    Reading {
        class: usize,
        name: String,
        stems: Vec<String>,
        weight: f32,
        evidence: Option<(String, u32, u32)>,
        retained: bool,
    },
    Eligibility {
        class: usize,
        eligible: bool,
    },
    Build {
        cell: usize,
    },
    Cycle {
        cell: usize,
    },
    Reuse {
        cell: usize,
        target: Option<usize>,
    },
    Pattern {
        recipe: String,
        form: String,
        boundary: usize,
    },
    Direct {
        cell: usize,
        masks_relation: bool,
    },
    Listed {
        cell: usize,
    },
    Dependency {
        cell: usize,
        from: usize,
        change: u16,
        weight: f32,
        followed: bool,
    },
    Correction {
        letters: String,
        boundary: Option<usize>,
        mass: f32,
        used: bool,
    },
    Transformation {
        old: String,
        new: String,
        input: String,
        output: String,
        boundary: usize,
    },
    Laws {
        input: String,
        output: String,
    },
    BuildResult {
        forms: Vec<(String, usize)>,
        weight: f32,
        retained: bool,
    },
    Surface {
        cell: usize,
        candidate: Scored,
        stress: Option<(u8, u8)>,
    },
    Merge {
        form: String,
        incumbent: f32,
        added: f32,
    },
    Pruned {
        candidate: Scored,
    },
    Ranked {
        cell: usize,
        rank: usize,
        candidate: Scored,
    },
    Gap {
        cell: usize,
    },
    Reverse {
        surface: String,
        limit: usize,
    },
    ReverseCache,
    Verification {
        lemma: String,
        class: usize,
        cell: usize,
        mass: f32,
    },
    ReverseRank {
        lemma: String,
        class: Option<u16>,
        cells: Vec<u16>,
        rank: usize,
        weight: f32,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct Scored {
    pub form: String,
    pub variants: Vec<String>,
    pub probability: f32,
    pub status: crate::Status,
    pub paradigm: String,
    pub evidence: Option<(String, u32, u32)>,
    pub listed_stem: Option<String>,
}

impl From<&crate::Candidate<'_>> for Scored {
    fn from(c: &crate::Candidate<'_>) -> Self {
        Self {
            form: c.form.clone(),
            variants: c.also.clone(),
            probability: c.probability,
            status: c.status,
            paradigm: c.paradigm.to_owned(),
            evidence: c.evidence.map(|e| (e.ending.to_owned(), e.count, e.total)),
            listed_stem: c.stem.map(str::to_owned),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Attempt {
    pub action: Action,
    pub applied: usize,
    /// Includes `ambiguous_site` if the edit applied more than once. The
    /// resulting output is diagnostic only and must not be scored as a replay.
    pub incompatible: Option<&'static str>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Trace {
    pub schema: u16,
    pub nodes: Vec<Node>,
    /// Number of nodes visited after reaching `limit`.
    pub dropped: usize,
    pub attempts: Vec<Attempt>,
    /// Invalid action inventory (more than two or conflicting edits). In
    /// this case the query runs unmodified.
    pub rejected_inventory: bool,
    pub oracle: Option<Oracle>,
    pub oracle_applied: usize,
    /// Suggestion events discarded or evicted by the bound. Duplicates of
    /// currently retained actions are ignored; this is not a unique count.
    pub omitted_suggestions: usize,
    suggestions: Vec<Action>,
}

const SUGGESTION_LIMIT: usize = 24;
const ACTION_KINDS: usize = 8;

impl Action {
    fn stratum(&self) -> (usize, usize) {
        match self {
            Self::Spelling { .. } => (0, 0),
            Self::Class { .. } => (1, 0),
            Self::Stem { site, .. } => (2, site.cell),
            Self::Ending { site, .. } => (3, site.cell),
            Self::Parent { site, .. } => (4, site.cell),
            Self::Delegate { site } => (5, site.cell),
            Self::WithoutLaws { site } => (6, site.cell),
            Self::WithoutAccent { site } => (7, site.cell),
        }
    }
}

impl Trace {
    /// Up to 24 unique single edits, balanced across kinds and cells.
    /// An empty replay is always the incumbent; suggestions need not improve it.
    pub fn actions(&self) -> Vec<Action> {
        self.suggestions.clone()
    }

    /// Up to 24 distinct non-conflicting pairs. Consider nearby suggestions
    /// first, rather than spending the budget on pairs with the first one.
    pub fn pairs(&self) -> Vec<[Action; 2]> {
        (1..self.suggestions.len())
            .flat_map(|offset| {
                self.suggestions
                    .iter()
                    .zip(self.suggestions.iter().skip(offset))
            })
            .filter(|(a, b)| !conflicts(a, b))
            .take(SUGGESTION_LIMIT)
            .map(|(a, b)| [a.clone(), b.clone()])
            .collect()
    }

    fn offer(&mut self, action: Action) {
        let retained = &mut self.suggestions;
        if retained.contains(&action) {
            return;
        }
        if retained.len() < SUGGESTION_LIMIT {
            retained.push(action);
            return;
        }
        // Evict from the most populated kind, then the most populated cell
        // within that kind. Multiplicative hashing spreads cell ties over
        // the cell range rather than favoring the earliest cells. Exact ties
        // keep the earlier proposal. The incoming action can itself lose.
        let incoming = action.stratum();
        let strata = retained.iter().map(Action::stratum).chain([incoming]);
        let mut counts = [0; ACTION_KINDS];
        for (kind, _) in strata.clone() {
            if let Some(n) = counts.get_mut(kind) {
                *n += 1;
            }
        }
        let largest = counts.into_iter().max().unwrap_or_default();
        let victim = strata
            .clone()
            .enumerate()
            .filter(|&(_, (kind, _))| counts.get(kind) == Some(&largest))
            .max_by_key(|&(i, stratum)| {
                (
                    strata.clone().filter(|s| *s == stratum).count(),
                    (stratum.1 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15),
                    i,
                )
            });
        self.omitted_suggestions = self.omitted_suggestions.saturating_add(1);
        if let Some((i, _)) = victim
            && i < retained.len()
        {
            retained.remove(i);
            retained.push(action);
        }
    }
}

fn conflicts(a: &Action, b: &Action) -> bool {
    match (a, b) {
        (Action::Spelling { lemma: a, .. }, Action::Spelling { lemma: b, .. }) => a == b,
        (Action::Class { spelling: a, .. }, Action::Class { spelling: b, .. }) => a == b,
        (
            Action::Stem {
                site: a, piece: p, ..
            },
            Action::Stem {
                site: b, piece: q, ..
            },
        ) => a == b && p == q,
        (Action::Ending { site: a, .. }, Action::Ending { site: b, .. })
        | (Action::Parent { site: a, .. }, Action::Parent { site: b, .. })
        | (Action::Delegate { site: a }, Action::Delegate { site: b })
        | (Action::WithoutLaws { site: a }, Action::WithoutLaws { site: b })
        | (Action::WithoutAccent { site: a }, Action::WithoutAccent { site: b }) => a == b,
        (
            Action::Delegate { site: a },
            Action::Stem { site: b, .. } | Action::Ending { site: b, .. },
        )
        | (
            Action::Stem { site: b, .. } | Action::Ending { site: b, .. },
            Action::Delegate { site: a },
        )
        | (Action::Stem { site: a, .. }, Action::Ending { site: b, .. })
        | (Action::Ending { site: b, .. }, Action::Stem { site: a, .. }) => a == b,
        _ => false,
    }
}

struct Session {
    trace: Trace,
    limit: usize,
    parent: Option<usize>,
    suppressed: bool,
}

thread_local! { static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) }; }

/// Execute a synchronous query on this thread. Nested captures own their
/// traces; other threads do not inherit interventions. `limit` bounds nodes,
/// not input/record bytes. Zero records no nodes and still counts omissions.
/// To score a replay, require each action to apply exactly once without an
/// incompatibility; the return value of an incompatible replay is diagnostic.
pub fn capture<T>(limit: usize, actions: &[Action], query: impl FnOnce() -> T) -> (T, Trace) {
    run(limit, actions, None, query)
}

/// Execute a separately labeled hindsight control.
pub fn capture_oracle<T>(
    limit: usize,
    actions: &[Action],
    oracle: &Oracle,
    query: impl FnOnce() -> T,
) -> (T, Trace) {
    run(limit, actions, Some(oracle.clone()), query)
}

fn run<T>(
    limit: usize,
    actions: &[Action],
    oracle: Option<Oracle>,
    query: impl FnOnce() -> T,
) -> (T, Trace) {
    struct Restore(Option<Session>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SESSION.set(self.0.take());
        }
    }
    let rejected_inventory = actions.len() > 2 || matches!(actions, [a,b] if conflicts(a,b));
    let trace = Trace {
        schema: 1,
        nodes: Vec::new(),
        dropped: 0,
        rejected_inventory,
        oracle,
        oracle_applied: 0,
        attempts: if rejected_inventory {
            Vec::new()
        } else {
            actions
                .iter()
                .cloned()
                .map(|action| Attempt {
                    action,
                    applied: 0,
                    incompatible: None,
                })
                .collect()
        },
        suggestions: Vec::new(),
        omitted_suggestions: 0,
    };
    let _restore = Restore(SESSION.replace(Some(Session {
        trace,
        limit,
        parent: None,
        suppressed: false,
    })));
    let result = query();
    let mut trace = SESSION.take().map_or_else(Trace::default, |s| s.trace);
    for attempt in &mut trace.attempts {
        if attempt.applied > 1 {
            attempt.incompatible = Some("ambiguous_site");
        }
    }
    (result, trace)
}

fn with<R>(f: impl FnOnce(&mut Session) -> R) -> Option<R> {
    SESSION.with_borrow_mut(|s| s.as_mut().map(f))
}

pub(crate) fn active() -> bool {
    SESSION.with_borrow(|s| s.is_some())
}

pub(crate) fn event(make: impl FnOnce() -> Event) -> Option<usize> {
    with(|s| {
        let id = s.trace.nodes.len();
        if id >= s.limit {
            s.trace.dropped = s.trace.dropped.saturating_add(1);
            return None;
        }
        s.trace.nodes.push(Node {
            id,
            parent: s.parent,
            event: make(),
        });
        Some(id)
    })
    .flatten()
}

pub(crate) struct Scope {
    old: Option<Option<usize>>,
    pub id: Option<usize>,
}
impl Drop for Scope {
    fn drop(&mut self) {
        if let Some(old) = self.old {
            with(|s| s.parent = old);
        }
    }
}
pub(crate) fn under(id: Option<usize>) -> Scope {
    Scope {
        old: id.and_then(|id| with(|s| s.parent.replace(id))),
        id,
    }
}
pub(crate) fn scope(make: impl FnOnce() -> Event) -> Scope {
    if !active() {
        return Scope {
            old: None,
            id: None,
        };
    }
    let id = event(make);
    Scope {
        old: with(|s| std::mem::replace(&mut s.parent, id)),
        id,
    }
}

pub(crate) fn probe<T>(f: impl FnOnce() -> T) -> T {
    if !active() {
        return f();
    }
    struct Restore(Option<bool>);
    impl Drop for Restore {
        fn drop(&mut self) {
            if let Some(old) = self.0 {
                with(|s| s.suppressed = old);
            }
        }
    }
    let _scope = scope(|| Event::EvidenceProbe);
    let _restore = Restore(with(|s| std::mem::replace(&mut s.suppressed, true)));
    f()
}

pub(crate) fn suggest(a: impl FnOnce() -> Action) {
    with(|s| {
        if !s.suppressed && s.trace.attempts.is_empty() && s.trace.oracle.is_none() {
            s.trace.offer(a());
        }
    });
}

pub(crate) fn edits(mut f: impl FnMut(&Action) -> Option<Result<(), &'static str>>) {
    with(|s| {
        if s.suppressed {
            return;
        }
        for a in &mut s.trace.attempts {
            match f(&a.action) {
                Some(Ok(())) => a.applied = a.applied.saturating_add(1),
                Some(Err(reason)) => a.incompatible = Some(reason),
                None => (),
            }
        }
    });
}

pub(crate) fn oracle<T>(f: impl FnOnce(&Oracle) -> Option<T>) -> Option<T> {
    with(|s| {
        if s.suppressed {
            return None;
        }
        let value = f(s.trace.oracle.as_ref()?)?;
        s.trace.oracle_applied = s.trace.oracle_applied.saturating_add(1);
        Some(value)
    })
    .flatten()
}

impl Site {
    pub(crate) fn new(spelling: &str, paradigm: usize, cell: usize) -> Self {
        Self {
            spelling: spelling.into(),
            paradigm,
            cell,
        }
    }
    pub(crate) fn matches(&self, spelling: &str, paradigm: usize, cell: usize) -> bool {
        self.spelling == spelling && self.paradigm == paradigm && self.cell == cell
    }
}

pub(crate) fn spellings(
    lemma: &str,
    (mut letters, mut weight, mut rest): (String, f32, Vec<(String, f32)>),
) -> (String, f32, Vec<(String, f32)>) {
    if active() {
        event(|| Event::Spelling {
            letters: letters.clone(),
            weight,
            primary: true,
        });
        for (other, weight) in &rest {
            event(|| Event::Spelling {
                letters: other.clone(),
                weight: *weight,
                primary: false,
            });
        }
        if !rest.is_empty() {
            for candidate in std::iter::once(&letters).chain(rest.iter().map(|(s, _)| s)) {
                suggest(|| Action::Spelling {
                    lemma: lemma.into(),
                    letters: candidate.clone(),
                });
            }
        }
        edits(|a| match a {
            Action::Spelling {
                lemma: target,
                letters: chosen,
            } if target == lemma => Some(if *chosen == letters {
                rest.clear();
                Ok(())
            } else if let Some((_, prior)) = rest.iter().find(|(s, _)| s == chosen) {
                letters.clone_from(chosen);
                weight = *prior;
                rest.clear();
                Ok(())
            } else {
                Err("spelling_not_retained")
            }),
            _ => None,
        });
    }
    (letters, weight, rest)
}

pub(crate) fn choose_class<T>(
    spelling: &str,
    mut readings: Vec<T>,
    limit: usize,
    class: impl Fn(&T) -> usize,
) -> Vec<T> {
    if active() {
        if readings.len() > 1 {
            for r in readings.iter().take(limit) {
                suggest(|| Action::Class {
                    spelling: spelling.into(),
                    paradigm: class(r),
                });
            }
        }
        edits(|a| match a {
            Action::Class {
                spelling: target,
                paradigm,
            } if target == spelling => Some(
                if readings.iter().take(limit).any(|r| class(r) == *paradigm) {
                    readings.retain(|r| class(r) == *paradigm);
                    Ok(())
                } else {
                    Err("class_not_retained")
                },
            ),
            _ => None,
        });
    }
    readings
}

pub(crate) fn without_accent(spelling: &str, paradigm: usize, cell: usize) -> bool {
    suggest(|| Action::WithoutAccent {
        site: Site::new(spelling, paradigm, cell),
    });
    let mut disable = false;
    edits(|a| match a {
        Action::WithoutAccent { site } if site.matches(spelling, paradigm, cell) => {
            disable = true;
            Some(Ok(()))
        }
        _ => None,
    });
    disable
}

/// A small, public offline example. Each case contains a complete trace;
/// forward case outputs are also in its `ranked` nodes (cell/rank order).
#[derive(Debug, Clone, Serialize)]
pub struct DemoCase {
    pub name: &'static str,
    pub trace: Trace,
}

/// An ambiguous `ferō` in a deliberately tiny Latin-like grammar, not a
/// claim about a shipped language model. Compare the supplied-source replay
/// with the gap/delegation and ranked surfaces in the control cases.
pub fn demo() -> Vec<DemoCase> {
    let mut g = demo_grammar();
    let known = crate::Known {
        forms: &[(1, "tulī")],
        ..Default::default()
    };
    let class = Action::Class {
        spelling: "ferō".into(),
        paradigm: 0,
    };
    let delegate = Action::Delegate {
        site: Site::new("ferō", 0, 2),
    };
    let mut cases = Vec::new();
    for (name, actions) in [
        ("masked", &[][..]),
        ("delegate_only", std::slice::from_ref(&delegate)),
        ("class_only", std::slice::from_ref(&class)),
        ("pair", &[delegate.clone(), class.clone()]),
    ] {
        let (_, trace) = capture(1024, actions, || g.table("ferō", &known));
        cases.push(DemoCase { name, trace });
    }
    let (_, trace) = capture(1024, &[], || g.table("ferō", &crate::Known::default()));
    cases.push(DemoCase {
        name: "bare_ambiguous",
        trace,
    });
    let index = g.index();
    let (_, trace) = capture(1024, &[], || g.analyze(&index, "ferx", 8));
    cases.push(DemoCase {
        name: "reverse_verified",
        trace,
    });
    drop(index);
    if let Some(regular) = g.paradigms.to_mut().first_mut() {
        regular.table = "~ō\t~āvī\t=".into();
    }
    let (_, trace) = capture(1024, &[], || g.table("ferō", &known));
    cases.push(DemoCase {
        name: "unmasked",
        trace,
    });
    cases
}

fn demo_grammar() -> crate::Grammar<'static, u8, u8, u8> {
    let mut g = crate::Grammar::bare(3);
    g.paradigms = vec![
        crate::Paradigm {
            name: "regular".into(),
            words: 4,
            lemma: "~ō".into(),
            parent: None,
            reads: None,
            affix: None,
            stems: "".into(),
            inherent: (&[][..]).into(),
            table: "~ō\t~āvī\t~x".into(),
        },
        crate::Paradigm {
            name: "competing".into(),
            words: 6,
            lemma: "~ō".into(),
            parent: None,
            reads: None,
            affix: None,
            stems: "".into(),
            inherent: (&[][..]).into(),
            table: "~ō\t~āvī\t~z".into(),
        },
    ]
    .into();
    const SECOND: u16 = 2;
    const PERFECT: u16 = 1;
    g.relations = vec![
        crate::relation!(SECOND, [PERFECT], [("~ī", "~istī")], rules {
        "" => [0 10],
    } listed {}, true, None),
    ]
    .into();
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_pair_matches_full_recomputation_and_preserves_identity() {
        let mut g = demo_grammar();
        let known = crate::Known {
            forms: &[(1, "tulī")],
            ..Default::default()
        };
        let run = |actions: &[Action]| capture(1024, actions, || g.table("ferō", &known));
        let delegate = Action::Delegate {
            site: Site::new("ferō", 0, 2),
        };
        let class = Action::Class {
            spelling: "ferō".into(),
            paradigm: 0,
        };
        let (incumbent, trace) = run(&[]);
        let erased: &dyn crate::Inflect = &g;
        assert_eq!(incumbent, erased.table("ferō", &known));
        assert_eq!(trace.dropped, 0);
        assert!(trace.actions().contains(&delegate));
        assert!(trace.actions().contains(&class));
        assert!(
            trace
                .pairs()
                .iter()
                .any(|p| p.contains(&class) && p.contains(&delegate))
        );
        assert_eq!(
            run(std::slice::from_ref(&delegate)).0[2][0].form,
            incumbent[2][0].form
        );
        assert_ne!(run(std::slice::from_ref(&class)).0[2][0].form, "tulistī");
        let (pair, path) = run(&[class, delegate]);
        assert!(
            path.attempts
                .iter()
                .all(|a| a.applied > 0 && a.incompatible.is_none())
        );
        assert_eq!(pair[2][0].form, "tulistī");
        assert!(path.nodes.iter().any(|n| matches!(n.event, Event::Reuse { target: Some(id), .. } if id < n.id && matches!(path.nodes[id].event, Event::Build { cell: 1 }))));
        for n in &path.nodes {
            assert!(n.parent.is_none_or(|p| p < n.id));
        }
        let expected = pair
            .iter()
            .map(|cs| {
                cs.iter()
                    .map(|c| (c.form.clone(), c.also.clone(), c.probability))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        drop(pair);
        g.paradigms.to_mut()[0].table = "~ō\t~āvī\t=".into();
        // Independent recomputation of the intervention without using the
        // Delegate hook; keep both original class weights frozen.
        let (recomputed, _) = capture(
            0,
            &[Action::Class {
                spelling: "ferō".into(),
                paradigm: 0,
            }],
            || g.table("ferō", &known),
        );
        assert_eq!(
            expected,
            recomputed
                .into_iter()
                .map(|cs| cs
                    .into_iter()
                    .map(|c| (c.form, c.also, c.probability))
                    .collect::<Vec<_>>())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn duplicate_compound_sites_are_incompatible_but_probes_are_not_edits() {
        use crate::Compound::Each;
        let mut g = demo_grammar();
        g.paradigm = crate::choice! {
            rules { "" => [0 10] regular, }
            listed { 0 => ["#ferō"] }
        };
        g.compound = Some(crate::choice! { rules { "-" => [Each 10], } listed {} });
        let known = crate::Known::default();
        let delegate = Action::Delegate {
            site: Site::new("ferō", 0, 2),
        };
        let query = || g.table("ferō-ferō", &known);
        let (incumbent, _) = capture(0, &[], query);
        assert_eq!(incumbent, query());
        assert_eq!(incumbent[2][0].form, "ferx-ferx");
        let (_, trace) = capture(0, std::slice::from_ref(&delegate), query);
        assert_eq!(trace.attempts[0].applied, 2);
        assert_eq!(trace.attempts[0].incompatible, Some("ambiguous_site"));

        // For a listed word, testing whether a supplied form is informative
        // builds this same cell. That check must see the unedited answer.
        let actions = [delegate];
        let clue = crate::Known {
            forms: &[(2, "ferx")],
            ..known
        };
        let (mut replay, trace) = capture(512, &actions, || g.table("ferō", &clue));
        let (bare, _) = capture(0, &actions, || g.table("ferō", &known));
        assert!(
            replay
                .iter()
                .flatten()
                .all(|c| c.score_kind == crate::ScoreKind::Ordinal)
        );
        assert!(
            bare.iter()
                .flatten()
                .all(|c| c.score_kind == crate::ScoreKind::Calibrated)
        );
        for c in replay.iter_mut().flatten() {
            c.score_kind = crate::ScoreKind::Calibrated;
        }
        assert_eq!(replay, bare);
        assert_ne!(replay[2][0].form, "ferx");
        assert!(
            trace
                .nodes
                .iter()
                .any(|n| matches!(n.event, Event::EvidenceProbe))
        );
        assert_eq!(trace.attempts[0].applied, 1);
        assert_eq!(trace.attempts[0].incompatible, None);
    }

    #[test]
    fn spelling_selection_preserves_primary_and_alternate_mass() {
        let mut g = demo_grammar();
        g.orthography.folded = &[('ō', 'o')];
        g.orthography.vowels = "aeiouō";
        g.marks = Some(crate::Marks {
            rules: crate::choice! { starts { "l|o" => ['o' 20, 'ō' 10] } listed {} },
            roots: Default::default(),
            prefixed: Default::default(),
            short: Default::default(),
            inner: Default::default(),
            prefixes: Default::default(),
        });
        g.paradigms.to_mut().truncate(1);
        g.paradigms.to_mut()[0].lemma = "~".into();
        g.paradigms.to_mut()[0].table = "~\t~s\t~x".into();
        let known = crate::Known::default();
        let query = || g.table("log", &known);
        let (base, trace) = capture(256, &[], query);
        assert_eq!(base, query());
        assert_eq!(base[1].len(), 2);
        for spelling in ["log", "lōg"] {
            let action = Action::Spelling {
                lemma: "log".into(),
                letters: spelling.into(),
            };
            assert!(trace.actions().contains(&action));
            let (selected, trace) = capture(0, &[action], query);
            assert_eq!(trace.attempts[0].applied, 1);
            assert_eq!(trace.attempts[0].incompatible, None);
            assert_eq!(selected[1].len(), 1);
            assert_eq!(selected[1][0].form, format!("{spelling}s"));
            assert_eq!(
                selected[1][0],
                *base[1]
                    .iter()
                    .find(|c| c.form == selected[1][0].form)
                    .unwrap()
            );
        }
    }

    #[test]
    fn suggestion_budget_spans_kinds_and_cells() {
        let run = || {
            capture(0, &[], || {
                for cell in 0..64 {
                    let site = || Site::new("word", 0, cell);
                    for i in 0..40 {
                        suggest(|| Action::Ending {
                            site: site(),
                            table: i.to_string(),
                        });
                    }
                    suggest(|| Action::WithoutLaws { site: site() });
                    if cell == 63 {
                        // A rare edit on the last cell must survive the dense proposals.
                        for _ in 0..2 {
                            suggest(|| Action::Delegate { site: site() });
                        }
                    }
                }
            })
            .1
        };
        let trace = run();
        let actions = trace.actions();
        let pairs = trace.pairs();
        let again = run();
        assert_eq!(actions, again.actions());
        assert_eq!(pairs, again.pairs());
        assert_eq!(actions.len(), SUGGESTION_LIMIT);
        assert_eq!(actions.len() + trace.omitted_suggestions, 64 * 41 + 1);
        for kind in [3, 6] {
            let cells: std::collections::BTreeSet<_> = actions
                .iter()
                .map(Action::stratum)
                .filter_map(|(k, cell)| (k == kind).then_some(cell))
                .collect();
            assert!(cells.len() >= 8);
            assert!(cells.iter().any(|cell| cell % 2 == 1));
            assert!((0..4).all(|quarter| {
                cells
                    .range(quarter * 16..(quarter + 1) * 16)
                    .next()
                    .is_some()
            }));
        }
        let late = Action::Delegate {
            site: Site::new("word", 0, 63),
        };
        assert!(actions.contains(&late));
        assert!(pairs.iter().any(|p| p.contains(&late)));
        assert!(pairs.len() <= SUGGESTION_LIMIT);
        assert!(pairs.iter().all(|[a, b]| !conflicts(a, b)));
        suggest(|| panic!("no action construction outside capture"));
        capture(0, &[], || {
            probe(|| suggest(|| panic!("no suggestions in probes")))
        });
    }

    #[test]
    fn limits_nesting_and_reverse_cache_are_explicit() {
        let g = demo_grammar();
        let index = g.index();
        let query = || g.analyze(&index, "ferx", 8);
        let (cold, path) = capture(1024, &[], query);
        assert!(
            path.nodes
                .iter()
                .any(|n| matches!(n.event, Event::Verification { mass, .. } if mass > 0.0))
        );
        let ((warm, inner), outer) = capture(0, &[], || {
            query();
            capture(1024, &[], query)
        });
        assert_eq!(cold, warm);
        assert!(outer.nodes.is_empty());
        assert!(outer.dropped > 0);
        assert!(
            inner
                .nodes
                .iter()
                .any(|n| matches!(n.event, Event::ReverseCache))
        );
        for case in demo() {
            assert!(serde_json::to_value(case).is_ok());
        }
    }
}
