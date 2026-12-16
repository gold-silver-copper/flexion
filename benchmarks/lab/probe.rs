//! Outside caller included in a temporary workspace by matrix.py on Actions.
use flexion::derivation::{Event, capture};
use flexion::{Analyze, Analyzer, Candidate, Inflect, Known};
use serde_json::{Value, json};
use unicode_normalization::UnicodeNormalization;

fn builds<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let (answer, trace) = capture(200_000, &[], f);
    assert_eq!(trace.dropped, 0, "incomplete meter");
    let n = trace.nodes.iter().filter(|n| matches!(n.event, Event::Build { .. })).count();
    (answer, n)
}

fn equal(a: &[Candidate<'_>], b: &[Candidate<'_>]) -> bool {
    a == b && a.iter().zip(b).all(|(x, y)| x.probability.to_bits() == y.probability.to_bits())
}

fn first(list: &[Candidate<'_>]) -> Option<String> {
    list.first().map(|c| c.form.clone())
}

fn query(g: &dyn Inflect, x: &str, k: &Known<'_>) -> Value {
    let n = g.cells();
    assert!(n > 0);
    let requested = [n - 1, 0, n / 2, n - 1, usize::MAX];
    let (table, all_work) = builds(|| g.table(x, k));
    assert_eq!(table.len(), n);
    let (ranked, batch_work) = builds(|| g.table_cells(x, &requested, k));
    let (top, top_work) = builds(|| g.table_cells_top1(x, &requested, k));
    let (single, repeated_work) = builds(|| {
        requested.map(|t| g.table_cells_top1(x, &[t], k).pop().unwrap())
    });
    assert_eq!(ranked.len(), requested.len());
    assert_eq!(top.len(), requested.len());
    for (i, &t) in requested.iter().enumerate() {
        let expected = table.get(t).map(Vec::as_slice).unwrap_or_default();
        assert!(equal(expected, &ranked[i]), "ranked projection drift");
        assert!(first(expected) == top[i] && top[i] == single[i], "winner drift");
    }
    // Isolated lookup is a different contract on cycles. Report, don't reject.
    let isolated = g.candidates(x, 0, k);
    json!({
        "cells": n, "gaps": table.iter().filter(|v| v.is_empty()).count(),
        "multiple": table.iter().filter(|v| v.len() > 1).count(),
        "candidates": table.iter().map(Vec::len).sum::<usize>(),
        "variants": table.iter().flatten().map(|c| c.also.len()).sum::<usize>(),
        "isolated_differs": !equal(&isolated, &table[0]),
        "identity_firsts": table.iter().filter(|v| v.first().is_some_and(|c| c.form == x)).count(),
        "builds": {"table": all_work, "batch": batch_work, "top": top_work, "repeated": repeated_work}
    })
}

pub fn probe(g: &dyn Analyze, x: &str, clue: &str) -> Value {
    let k = Known::default();
    let single = [(0, clue)];
    let repeat = [(0, clue), (0, clue)];
    let clash = [(0, clue), (0, "zzz")];
    let reversed = [(0, "zzz"), (0, clue)];
    let histories = [k.forms, &single[..], &repeat, &clash, &reversed];
    let cases = histories.map(|forms| query(g, x, &Known { forms, ..k }));
    let nfd: String = x.nfd().collect();
    let bare = g.table(x, &k);
    let decomposed = g.table(&nfd, &k);
    let differences = bare.iter().zip(&decomposed).filter(|(a, b)| !equal(a, b)).count();
    let analyzer = Analyzer::new(g);
    let reading = analyzer.analyze(x, 8);
    assert!(reading == analyzer.analyze(x, 8), "reverse cache drift");
    let keys: std::collections::BTreeSet<_> = reading.readings.iter().map(|r| g.key(&r.lemma)).collect();
    let mut reverse = json!({"readings": reading.readings.len(), "lemma_keys": keys.len()});
    // Self-consistency only. Never promote a prediction to Known evidence.
    if let Some((t, form)) = bare.iter().enumerate().find_map(|(t, v)| Some((t, &v.first()?.form))) {
        let back = analyzer.analyze(form, 8);
        reverse["roundtrip"] = json!(back.readings.iter().any(|r| {
            g.key(&r.lemma) == g.key(x) && r.cells.iter().any(|&c| usize::from(c) == t)
        }));
    }
    json!({"cases": cases, "nfd_changed": nfd != x, "nfd_list_differences": differences,
           "reverse": reverse})
}
