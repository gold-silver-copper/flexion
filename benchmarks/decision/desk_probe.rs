//! Outside Rust probe for Wave 3 Application D (Two-Mode Lexicon Desk).
//! Exercises both concrete typed Grammar methods and erased `&dyn Inflect` / `&dyn Analyze`
//! without modifying any production crate or generated language grammar.
use flexion::{Analyze, Candidate, Inflect, Known};
use serde_json::{Value, json};

fn cand_dto(g: &dyn Analyze, rank: usize, c: &Candidate<'_>) -> Value {
    json!({
        "rank": rank,
        "form": c.form,
        "also": c.also,
        "score": c.probability,
        "score_bits": c.probability.to_bits(),
        "status": format!("{:?}", c.status),
        "paradigm": c.paradigm,
        "display": format!("{c}"),
        "folded_key": g.key(&c.form),
    })
}

fn equal_cands(a: &[Candidate<'_>], b: &[Candidate<'_>]) -> bool {
    a == b && a.iter().zip(b).all(|(x, y)| x.probability.to_bits() == y.probability.to_bits())
}

pub fn inspect_grammar<P, A, F>(
    grammar_id: &str,
    concrete: &flexion::Grammar<'_, P, A, F>,
    lemma: &str,
    clue: &str,
    extra_probes: &[(&str, &str)],
) -> Value
where
    P: flexion::Label + Sync,
    A: flexion::Label + Sync,
    F: flexion::Label + Sync,
{
    let erased_inflect: &dyn Inflect = concrete;
    let erased_analyze: &dyn Analyze = concrete;
    let n = erased_inflect.cells();
    assert!(n > 0, "{grammar_id}: empty grammar");

    let empty_known = Known::default();
    let single_forms = [(0usize, clue)];
    let repeat_forms = [(0usize, clue), (0usize, clue)];
    let single_known = Known { forms: &single_forms, ..Known::default() };
    let repeat_known = Known { forms: &repeat_forms, ..Known::default() };

    // S7: Typed vs erased &dyn Inflect parity across request orders, repeats, and histories
    let req = [n - 1, 0, n / 2, n - 1];
    let req_rev = [n - 1, n / 2, 0, n - 1];
    let mut parity_checks = 0usize;
    for k in [&empty_known, &single_known, &repeat_known] {
        let t_top = concrete.table_cells_top1(lemma, &req, k);
        let e_top = erased_inflect.table_cells_top1(lemma, &req, k);
        assert_eq!(t_top, e_top, "{grammar_id}: typed vs erased table_cells_top1 mismatch");

        let t_cells = concrete.table_cells(lemma, &req, k);
        let e_cells = erased_inflect.table_cells(lemma, &req, k);
        assert_eq!(t_cells.len(), e_cells.len());
        for (a, b) in t_cells.iter().zip(&e_cells) {
            assert!(equal_cands(a, b), "{grammar_id}: typed vs erased table_cells mismatch");
        }
        // Request-order permutation check (S3/S7)
        let e_rev = erased_inflect.table_cells_top1(lemma, &req_rev, k);
        assert_eq!(e_rev, vec![e_top[3].clone(), e_top[2].clone(), e_top[1].clone(), e_top[0].clone()]);
        parity_checks += 1;
    }

    // S6 / K12 raw boundary observation: out-of-range cell index on &dyn Inflect returns empty/None (no Err!)
    let oob_top = erased_inflect.table_cells_top1(lemma, &[n, usize::MAX], &empty_known);
    let oob_returns_none = oob_top == vec![None, None];
    let oob_cands_empty = erased_inflect.candidates(lemma, n, &empty_known).is_empty();

    // S2: Scan all valid cells for gap cells, identity cells, multi-candidate cells,
    // and table-vs-isolated divergences, plus compare against Grammar::best fallback!
    let all_idx: Vec<usize> = (0..n).collect();
    let bare_table = erased_inflect.table_cells(lemma, &all_idx, &empty_known);
    let bare_top = erased_inflect.table_cells_top1(lemma, &all_idx, &empty_known);
    let cond_table = erased_inflect.table_cells(lemma, &all_idx, &single_known);
    let cond_top = erased_inflect.table_cells_top1(lemma, &all_idx, &single_known);

    let mut gap_cells = 0usize;
    let mut identity_cells = 0usize;
    let mut multi_cand_cells = 0usize;
    let mut table_vs_isolated_diffs = 0usize;
    let mut best_masks_gap = 0usize;
    let mut sample_bare_display_has_pct = false;
    let mut sample_cond_display_has_pct = false;

    for cell in 0..n {
        let iso = erased_inflect.candidates(lemma, cell, &empty_known);
        let iso_top = iso.first().map(|c| c.form.clone());
        let tbl_top = bare_top[cell].clone();
        if tbl_top.is_none() {
            gap_cells += 1;
            // Grammar::best falls back to lemma on a gap (the I3 trap!)
            if concrete.best(lemma, cell, &empty_known) == lemma {
                best_masks_gap += 1;
            }
        } else if tbl_top.as_deref() == Some(lemma) {
            identity_cells += 1;
        }
        if bare_table[cell].len() >= 2 {
            multi_cand_cells += 1;
        }
        if iso_top != tbl_top {
            table_vs_isolated_diffs += 1;
        }
        if let Some(c) = bare_table[cell].first() {
            if format!("{c}").contains('%') {
                sample_bare_display_has_pct = true;
            }
        }
        if let Some(c) = cond_table[cell].first() {
            if format!("{c}").contains('%') {
                sample_cond_display_has_pct = true;
            }
        }
    }

    // Collect one representative cell row (prefer multi-candidate cell > 0 if available)
    let pick_cell = (1..n)
        .find(|&c| bare_table[c].len() >= 2)
        .unwrap_or(if n > 1 { 1 } else { 0 });
    let bare_dtos: Vec<Value> = bare_table[pick_cell]
        .iter()
        .enumerate()
        .map(|(i, c)| cand_dto(erased_analyze, i + 1, c))
        .collect();
    let cond_dtos: Vec<Value> = cond_table[pick_cell]
        .iter()
        .enumerate()
        .map(|(i, c)| cand_dto(erased_analyze, i + 1, c))
        .collect();
    let iso_pick = erased_inflect.candidates(lemma, pick_cell, &empty_known);

    // Extra language-specific probes (e.g. Russian елка/ёлка mark folding, real dictionary words)
    let mut extra_out = Vec::new();
    for &(w, raw_report) in extra_probes {
        let k_w = erased_analyze.key(w);
        let k_r = erased_analyze.key(raw_report);
        let t_w = erased_inflect.table_cells_top1(w, &all_idx, &empty_known);
        let gaps_w = t_w.iter().filter(|x| x.is_none()).count();
        let id_w = t_w.iter().filter(|x| x.as_deref() == Some(w)).count();
        extra_out.push(json!({
            "word": w,
            "raw_report": raw_report,
            "word_key": k_w,
            "raw_report_key": k_r,
            "keys_match": k_w == k_r,
            "gaps": gaps_w,
            "identities": id_w,
            "best_differs_on_gap": t_w.iter().enumerate().any(|(c, top)| top.is_none() && concrete.best(w, c, &empty_known) == w),
        }));
    }

    json!({
        "grammar_id": grammar_id,
        "cells": n,
        "parity_checks": parity_checks,
        "oob_returns_none": oob_returns_none,
        "oob_cands_empty": oob_cands_empty,
        "gap_cells": gap_cells,
        "identity_cells": identity_cells,
        "multi_cand_cells": multi_cand_cells,
        "table_vs_isolated_diffs": table_vs_isolated_diffs,
        "best_masks_gap": best_masks_gap,
        "sample_bare_display_has_pct": sample_bare_display_has_pct,
        "sample_cond_display_has_pct": sample_cond_display_has_pct,
        "pick_cell": pick_cell,
        "lemma": lemma,
        "clue": clue,
        "lemma_key": erased_analyze.key(lemma),
        "clue_key": erased_analyze.key(clue),
        "bare_top": bare_top[pick_cell],
        "cond_top": cond_top[pick_cell],
        "iso_top": iso_pick.first().map(|c| c.form.clone()),
        "bare_ranked": bare_dtos,
        "cond_ranked": cond_dtos,
        "extra_probes": extra_out,
    })
}
