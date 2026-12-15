//! Private, in-memory interface for the independent dictionary pilot.
//! The evaluator retains family assignments and labels outside this process.
mod grammar;

use serde_json::Value;
use std::collections::BTreeSet;

pub(crate) struct Paradigm {
    pub(crate) lemma: String,
    pub(crate) cells: Vec<Vec<String>>,
}

pub(crate) struct Query {
    pub(crate) lemma: String,
    pub(crate) target: usize,
    pub(crate) given: Vec<(usize, String)>,
}

type Input = (
    Vec<String>,
    Vec<(String, Vec<Vec<String>>)>,
    Vec<(String, usize, Vec<(usize, String)>)>,
);

fn predict((cells, tables, questions): Input) -> Result<Value, String> {
    let train: Vec<_> = tables
        .into_iter()
        .map(|(lemma, cells)| Paradigm { lemma, cells })
        .collect();
    let mut taught = BTreeSet::new();
    for p in &train {
        if !taught.insert(&p.lemma)
            || p.lemma.is_empty()
            || p.cells.len() != cells.len()
            || p.cells.first().and_then(|v| v.first()) != Some(&p.lemma)
        {
            return Err("duplicate or malformed teaching paradigm".into());
        }
    }
    let mut queries = Vec::new();
    for (lemma, target, given) in questions {
        let mut seen = BTreeSet::new();
        if taught.contains(&lemma)
            || lemma.is_empty()
            || target == 0
            || target >= cells.len()
            || given.len() > 3
            || given.iter().any(|(i, s)| {
                *i == 0 || *i == target || *i >= cells.len() || !seen.insert(*i) || s.is_empty()
            })
        {
            return Err("invalid or overlapping pilot question".into());
        }
        queries.push(Query {
            lemma,
            target,
            given,
        });
    }
    let mut result = grammar::predict(&train, &queries, &cells)?;
    let ensemble = crate::sig23::pilot_predict(&train, &queries, &cells)?;
    result
        .as_object_mut()
        .ok_or("invalid pilot report")?
        .insert("ensemble".into(), ensemble);
    Ok(result)
}

pub(super) fn run() -> Result<(), String> {
    let input = serde_json::from_reader(std::io::stdin().lock()).map_err(|e| e.to_string())?;
    let output = predict(input)?;
    serde_json::to_writer(std::io::stdout().lock(), &output).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_overlapping_or_revealed_targets() {
        let cells = vec!["lemma".into(), "marked".into()];
        let train = vec![("stem".into(), vec![vec!["stem".into()], vec![]])];
        for query in [
            ("stem".into(), 1, vec![]),
            ("new".into(), 1, vec![(1, "answer".into())]),
        ] {
            let result = predict((cells.clone(), train.clone(), vec![query]));
            assert_eq!(
                result.err().as_deref(),
                Some("invalid or overlapping pilot question")
            );
        }
    }
}
