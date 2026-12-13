//! External differential test driver. Stdout is a transient comparison stream.
#![forbid(unsafe_code)]

mod fixtures;

use flexion::{Analyses, Analyze, Candidate, Grammar, Inflect, Known, Label};
use std::fmt::Debug;

#[track_caller]
fn same<T: PartialEq + Debug>(actual: &T, expected: &T) {
    assert_eq!(actual, expected);
    // PartialEq equates +0 and -0; Debug distinguishes them.
    assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
}

#[cfg(feature = "research")]
fn capture<T>(cap: usize, query: impl FnOnce() -> T) -> (T, flexion::derivation::Trace) {
    let (result, trace) = flexion::derivation::capture(cap, &[], query);
    assert!(!trace.rejected_inventory && trace.attempts.is_empty());
    assert!(trace.oracle.is_none() && trace.oracle_applied == 0);
    assert!(trace.nodes.len() <= cap);
    for (id, node) in trace.nodes.iter().enumerate() {
        assert_eq!(node.id, id);
        assert!(node.parent.is_none_or(|p| p < id));
    }
    (result, trace)
}

#[track_caller]
fn differential<T: PartialEq + Debug>(expect_events: bool, query: impl Fn() -> T) -> T {
    #[cfg(not(feature = "research"))]
    let _ = expect_events;
    let plain = query();
    #[cfg(feature = "research")]
    {
        let (detail, trace) = capture(4096, &query);
        same(&detail, &plain);
        let (identity, aggregate) = capture(0, &query);
        same(&identity, &plain);
        assert_eq!(aggregate.dropped, trace.nodes.len() + trace.dropped);
        assert_eq!(!trace.nodes.is_empty(), expect_events);
    }
    plain
}

fn forward<'g, P: Label + Sync, A: Label + Sync, F: Label + Sync>(
    g: &'g Grammar<'_, P, A, F>,
    lemma: &str,
    known: &Known<'_>,
    label: &str,
) -> Vec<Vec<Candidate<'g>>> {
    eprintln!("forward {label}");
    let erased: &dyn Inflect = g;
    let n = g.cells;
    assert!(n > 0);
    assert_eq!(erased.cells(), n);
    let table = differential(true, || g.table(lemma, known));
    assert_eq!(table.len(), n);
    assert!(table.iter().flatten().all(|c| c.probability.is_finite()));
    same(&differential(true, || erased.table(lemma, known)), &table);
    let all: Vec<_> = (0..n).collect();
    let reversed: Vec<_> = all.iter().copied().rev().collect();
    let mut sparse = vec![n - 1, 0, n, n / 2, 0, usize::MAX, n - 1];
    sparse.extend(known.forms.iter().map(|&(cell, _)| cell));
    for projection in [&all[..], &reversed, &sparse, &[n, usize::MAX], &[]] {
        let expected: Vec<_> = projection
            .iter()
            .map(|&cell| table.get(cell).cloned().unwrap_or_default())
            .collect();
        same(
            &differential(true, || g.table_cells(lemma, projection, known)),
            &expected,
        );
        let top: Vec<_> = expected
            .iter()
            .map(|cs| cs.first().map(|c| c.form.clone()))
            .collect();
        assert_eq!(
            differential(true, || g.table_cells_top1(lemma, projection, known)),
            top
        );
    }
    // For large tables bound the repeated single-cell work; all cells still
    // participate in both dense projections.
    if n <= 32 {
        sparse.extend(0..n);
    }
    sparse.sort_unstable();
    sparse.dedup();
    for cell in sparse {
        let expected = table.get(cell).cloned().unwrap_or_default();
        same(
            &differential(cell < n, || g.candidates(lemma, cell, known)),
            &expected,
        );
        same(
            &differential(cell < n, || erased.candidates(lemma, cell, known)),
            &expected,
        );
    }
    println!("{label} {table:?}");
    table
}

fn reverse<P: Label + Sync, A: Label + Sync, F: Label + Sync>(
    g: &Grammar<'_, P, A, F>,
    surface: &str,
    label: &str,
    check: impl Fn(&Analyses<'_>),
) {
    eprintln!("reverse {label}");
    let erased: &dyn Analyze = g;
    // A cloned Index starts with an empty result cache; it still belongs to g.
    let concrete = g.index();
    let via_trait = erased.index();
    for limit in [usize::MAX, 1, 0] {
        let plain = concrete.clone();
        let ordinary = g.analyze(&plain, surface, limit);
        same(&g.analyze(&plain, surface, limit), &ordinary);
        same(&erased.analyze(&via_trait, surface, limit), &ordinary);
        same(&erased.analyze(&via_trait, surface, limit), &ordinary);
        assert!(ordinary.rest.is_finite());
        assert!(ordinary.readings.iter().all(|r| r.probability.is_finite()));
        if limit == usize::MAX {
            check(&ordinary);
            assert_eq!(ordinary.rest, 0.0);
        }
        #[cfg(feature = "research")]
        {
            use flexion::derivation::Event;
            let index = concrete.clone();
            let (cold, detail) = capture(4096, || g.analyze(&index, surface, limit));
            same(&cold, &ordinary);
            assert!(
                detail
                    .nodes
                    .first()
                    .is_some_and(|n| matches!(n.event, Event::Reverse { .. }))
            );
            assert!(
                !detail
                    .nodes
                    .iter()
                    .any(|n| matches!(n.event, Event::ReverseCache))
            );
            let (warm, detail) = capture(4096, || g.analyze(&index, surface, limit));
            same(&warm, &ordinary);
            assert!(
                detail
                    .nodes
                    .iter()
                    .any(|n| matches!(n.event, Event::ReverseCache))
            );
            let replay = via_trait.clone();
            let (cold, count) = capture(0, || erased.analyze(&replay, surface, limit));
            same(&cold, &ordinary);
            assert!(count.dropped > 0);
            let (warm, _) = capture(0, || erased.analyze(&replay, surface, limit));
            same(&warm, &ordinary);
        }
        println!("{label} limit={limit} {ordinary:?}");
    }
}

fn main() {
    fixtures::run();
    eprintln!("equivalence assertions passed");
}
