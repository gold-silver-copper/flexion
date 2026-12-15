//! Independent table learning. No language configuration, related word lists
//! or feature decomposition: the cell names identify values on one axis.

use super::{Paradigm, Query};
use flexion::{Known, Orthography};
use flexion_learn::{Entry, choose::Settings, learn};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[allow(
    clippy::disallowed_methods,
    reason = "independent pilot tables only; no Flexion dictionary extract or corpus split"
)]
fn fit(train: &[Paradigm], cells: &[String]) -> Result<learn::Learned<'static>, String> {
    let count =
        u16::try_from(cells.len()).map_err(|_| format!("too many cells: {}", cells.len()))?;
    let shape = learn::Shape {
        cells: cells.len(),
        lemma_cell: Some(0),
        capitalized: false,
        inherent: vec![],
        coordinates: (0..count).map(|i| vec![0, i]).collect(),
        max_words: None,
        names: cells.to_vec(),
        marks: None,
        part: "verb".into(),
        parts: vec![],
        closed: false,
        stated_length: "",
        relatives: vec![],
    };
    let entries: Vec<_> = train
        .iter()
        .enumerate()
        .map(|(order, row)| Entry {
            lemma: row.lemma.clone(),
            full: row.lemma.clone(),
            key: row.lemma.clone(),
            cells: row.cells.clone(),
            order,
            ..Entry::default()
        })
        .collect();
    learn::learn(
        Orthography::default(),
        &shape,
        &entries,
        Settings::default(),
    )
}

/// Fixed lemma-only control across all levels of supplied evidence. Each
/// attested variant votes to replace everything after the common prefix,
/// with zero to three preceding letters of context. Keep just the winning
/// replacement for each ending (most votes, then lexicographically first).
type Rules<'a> = BTreeMap<&'a str, &'a str>;

fn rules(train: &[Paradigm], cell: usize) -> Rules<'_> {
    let mut votes: BTreeMap<&str, BTreeMap<&str, usize>> = BTreeMap::new();
    for row in train {
        let lemma = row.lemma.as_str();
        for form in row.cells.get(cell).into_iter().flatten() {
            let shared: usize = lemma
                .chars()
                .zip(form.chars())
                .take_while(|(a, b)| a == b)
                .map(|(c, _)| c.len_utf8())
                .sum();
            let prefix = lemma.get(..shared).unwrap_or_default();
            let context = prefix.char_indices().rev().take(3).map(|(i, _)| i);
            for i in std::iter::once(shared).chain(context) {
                if let (Some(from), Some(to)) = (lemma.get(i..), form.get(i..)) {
                    *votes.entry(from).or_default().entry(to).or_default() += 1;
                }
            }
        }
    }
    votes
        .into_iter()
        .filter_map(|(from, outputs)| {
            let (to, _) = outputs.into_iter().rev().max_by_key(|&(_, count)| count)?;
            Some((from, to))
        })
        .collect()
}

fn transfer(lemma: &str, rules: &Rules<'_>) -> String {
    let starts = lemma.char_indices().map(|(i, _)| i);
    starts
        .chain(std::iter::once(lemma.len()))
        .find_map(|i| {
            let (stem, ending) = lemma.split_at_checked(i)?;
            let replacement = rules.get(ending)?;
            Some(format!("{stem}{replacement}"))
        })
        .unwrap_or_else(|| lemma.to_owned())
}

pub(super) fn predict(
    train: &[Paradigm],
    queries: &[Query],
    cells: &[String],
) -> Result<Value, String> {
    if train.is_empty() || cells.is_empty() || train.iter().any(|p| p.cells.len() != cells.len()) {
        return Err(format!(
            "expected nonempty training tables of width {}",
            cells.len()
        ));
    }
    for (index, q) in queries.iter().enumerate() {
        if q.target >= cells.len()
            || q.given.len() > 3
            || q.given
                .iter()
                .any(|&(i, _)| i >= cells.len() || i == q.target)
        {
            return Err(format!("invalid pilot query {index} for cell {}", q.target));
        }
    }
    let learned = fit(train, cells)?;
    let grammar = &learned.grammar;
    let mut suffix = vec![Rules::new()]; // The lemma needs no rules.
    suffix.extend((1..cells.len()).map(|i| rules(train, i)));
    let mut flexion_answers = Vec::with_capacity(queries.len());
    let mut top_mass = Vec::with_capacity(queries.len());
    let mut bare_alternatives = Vec::new();
    let mut suffix_answers = Vec::with_capacity(queries.len());
    for q in queries {
        let forms: Vec<_> = q.given.iter().map(|(i, s)| (*i, s.as_str())).collect();
        let known = Known {
            forms: &forms,
            ..Known::default()
        };
        // Only bare queries need the rest of the ranking. The evaluator
        // compares spellings in memory; the grammar never sees the labels.
        let first = if q.given.is_empty() {
            let mut ranked = grammar.candidates(&q.lemma, q.target, &known).into_iter();
            let winner = ranked.next();
            bare_alternatives.push(ranked.map(|c| c.form).collect::<Vec<_>>());
            winner
        } else {
            grammar.best_candidate(&q.lemma, q.target, &known)
        };
        top_mass.push(first.as_ref().map(|c| c.probability));
        // Preserve Grammar::best's fallback, but distinguish gaps from identity.
        flexion_answers.push(first.map_or_else(|| q.lemma.clone(), |c| c.form));
        let rules = suffix
            .get(q.target)
            .ok_or_else(|| format!("no cell {}", q.target))?;
        suffix_answers.push(transfer(&q.lemma, rules));
    }
    // Compact JSON of inference data only, not trainer state, evidence or
    // executable code. This measures representation cost, not entropy.
    let flexion_bytes = serde_json::to_vec(grammar)
        .map_err(|e| e.to_string())?
        .len();
    let suffix_bytes = serde_json::to_vec(&suffix)
        .map_err(|e| e.to_string())?
        .len();
    Ok(json!({
        "flexion": {
            "answers": flexion_answers,
            "top_mass": top_mass,
            "bare_alternatives": bare_alternatives,
            "size": {
                "json_bytes": flexion_bytes,
                "paradigms": grammar.paradigms.len(),
                "relations": grammar.relations.len(),
                "listed_stems": learned.stats.listed_stems,
                "irregular_forms": learned.stats.irregular_forms,
            },
        },
        "suffix": {
            "answers": suffix_answers,
            "size": {
                "json_bytes": suffix_bytes,
                "rules": suffix.iter().map(BTreeMap::len).sum::<usize>(),
            },
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(lemma: &str, marked: &str) -> Paradigm {
        Paradigm {
            lemma: lemma.into(),
            cells: vec![vec![lemma.into()], vec![marked.into()]],
        }
    }

    #[test]
    fn suffix_prefers_long_context_then_votes_then_lexical_order() {
        let rows = [pair("bä", "bé"), pair("cä", "co"), pair("dä", "do")];
        let model = rules(&rows, 1);
        assert_eq!(transfer("abä", &model), "abé");
        assert_eq!(transfer("nä", &model), "no");
        assert_eq!(transfer("ni", &model), "ni");
        let tied = [pair("dä", "dé"), pair("cä", "co")];
        assert_eq!(transfer("nä", &rules(&tied, 1)), "no");
    }

    #[test]
    fn learns_unseen_words_in_query_order() -> Result<(), String> {
        let rows = ["bavek", "dalen", "fomit", "gezur", "hupad", "jexim"]
            .map(|s| pair(s, &format!("{s}ul")));
        let queries = ["nepaf", "kizel"].map(|lemma| Query {
            lemma: lemma.into(),
            target: 1,
            given: vec![],
        });
        let cells = ["lemma".into(), "marked".into()];
        let result = predict(&rows, &queries, &cells)?;
        assert_eq!(result, predict(&rows, &queries, &cells)?);
        let mass = result
            .pointer("/flexion/top_mass")
            .and_then(Value::as_array)
            .ok_or("missing confidence")?;
        assert_eq!(mass.len(), queries.len());
        assert!(mass.iter().all(Value::is_number));
        let alternatives = result
            .pointer("/flexion/bare_alternatives")
            .and_then(Value::as_array)
            .ok_or("missing bare alternatives")?;
        assert_eq!(alternatives.len(), queries.len());
        for method in ["flexion", "suffix"] {
            let answers = result.get(method).and_then(|m| m.get("answers"));
            assert_eq!(answers, Some(&json!(["nepaful", "kizelul"])));
        }
        Ok(())
    }
}
