//! In-memory dictionary experiment. No benchmark rosters, reports or files.
use super::{
    FOLDS, GENERATORS, List, TaskRow, WITNESSES, candidate_lists, lemma_key, nfc, screen, script,
    select,
};
use crate::research::pilot::{Paradigm, Query};
use crate::sig23::{LONGEST, bundle};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn word(s: &str) -> Result<String, String> {
    let s = nfc(s);
    if s.is_empty() || s.chars().count() > LONGEST {
        return Err(format!("expected a pilot word of 1..={LONGEST} characters"));
    }
    Ok(s)
}

fn question(lemma: &str, target: usize, cells: &[String]) -> Result<TaskRow, String> {
    let raw = cells
        .get(target)
        .filter(|_| target != 0)
        .ok_or_else(|| format!("invalid pilot inflection target: {target}"))?;
    Ok(TaskRow {
        lemma: word(lemma)?,
        bundle: bundle(raw).map_err(|e| format!("pilot cell {raw}: {e}"))?,
        raw: raw.clone(),
        form: String::new(),
        unencodable: false,
    })
}

fn proposals(
    spelling: &script::Spelling,
    fit: &[TaskRow],
    held: &[TaskRow],
) -> Result<Vec<Option<List>>, String> {
    let report = screen(spelling, fit, held, false)?;
    let donors: Vec<_> = fit.iter().collect();
    let questions: Vec<_> = held.iter().collect();
    candidate_lists(spelling, &donors, &questions, &report)
}

/// The pilot caller supplies the outer family split. Only lemma and target
/// enter the question roster; differing given forms share one prediction.
pub(crate) fn pilot_predict(
    train: &[Paradigm],
    queries: &[Query],
    cells: &[String],
) -> Result<Value, String> {
    let spelling = script::Spelling::default();
    let base = script::Script::new(&spelling);
    let key = |r: &TaskRow| lemma_key(base.orthography(), &r.lemma);
    let mut rows = Vec::new();
    for p in train {
        if p.cells.len() != cells.len() {
            return Err(format!("wrong pilot cell count for {}", p.lemma));
        }
        for (target, forms) in p.cells.iter().enumerate().skip(1) {
            for form in forms {
                let mut r = question(&p.lemma, target, cells)?;
                r.form = word(form)?;
                rows.push(r);
            }
        }
    }
    let keys: BTreeSet<_> = rows.iter().map(key).collect();
    if keys.len() < FOLDS {
        return Err(format!(
            "pilot needs at least {FOLDS} distinct teaching lemmas"
        ));
    }
    let mut keys: Vec<_> = keys.into_iter().collect();
    keys.sort_by_cached_key(|k| flexion_learn::eval::hash(k));
    let folds: BTreeMap<_, _> = keys
        .into_iter()
        .enumerate()
        .map(|(i, k)| (k, i % FOLDS))
        .collect();
    let mut questions = vec![];
    let mut roster = BTreeMap::new();
    let mut order = vec![];
    for q in queries {
        let r = question(&q.lemma, q.target, cells)?;
        if folds.contains_key(&key(&r)) {
            return Err(format!("pilot query overlaps training: {}", q.lemma));
        }
        let index = roster
            .entry((r.lemma.clone(), q.target))
            .or_insert_with(|| {
                questions.push(r);
                questions.len() - 1
            });
        order.push(*index);
    }

    let mut teaching = vec![];
    for fold in 0..FOLDS {
        let (mut blank, fit): (Vec<_>, Vec<_>) = rows
            .iter()
            .cloned()
            .partition(|r| folds.get(&key(r)) == Some(&fold));
        // Join labels only after the fold's proposal lists are complete.
        let gold: Vec<_> = blank
            .iter_mut()
            .map(|r| std::mem::take(&mut r.form))
            .collect();
        let lists = proposals(&spelling, &fit, &blank)?;
        for (list, form) in lists.into_iter().zip(gold) {
            if let Some(list) = list {
                teaching.push((list, form));
            }
        }
    }
    let lists = proposals(&spelling, &rows, &questions)?;
    let held: Vec<_> = lists.iter().flatten().collect();
    let mut selectors = BTreeMap::new();
    let mut activated = false;
    let predictions = select::predict_observed(&teaching, &held, |part, ambiguous, weights| {
        activated |= weights.is_some();
        let w = weights.unwrap_or_default();
        selectors.insert(
            part.to_owned(),
            json!({
                "ambiguous_teaching_lists": ambiguous,
                "activated": weights.is_some(),
                "coefficient_slots": w.len(),
                "nonzero_coefficients": w.iter().filter(|&&v| v != 0.).count(),
            }),
        );
    });
    let mut predictions = predictions.into_iter();
    let unique = lists
        .iter()
        .map(|list| match list {
            Some(_) => predictions.next().ok_or("missing pilot decision"),
            None => Ok(String::new()), // preserve abstention as an empty answer
        })
        .collect::<Result<Vec<_>, _>>()?;
    let answers = order
        .iter()
        .map(|&i| unique.get(i).ok_or("missing pilot question"))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({
        "answers": answers,
        "size": {
            "fit_lemmas": folds.len(), "fit_observations": rows.len(),
            "teaching_lists": teaching.len(), "inner_folds": FOLDS,
            "generators": GENERATORS.len(), "witnesses": WITNESSES.len(),
            "selector_activated": activated, "selectors_by_part": selectors,
            "unique_questions": questions.len(), "unique_abstentions": unique.len() - held.len(),
        },
    }))
}
