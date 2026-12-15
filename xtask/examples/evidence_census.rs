//! Private census bridge. Compare projected candidates before dropping metadata.
use flexion::{Candidate, Inflect, Known, Orthography};
use flexion_learn::flat;
use std::collections::BTreeSet;

type Table = Vec<Vec<String>>;
type Clues = Vec<(usize, String)>;
type Input = (Vec<String>, Vec<Table>, Vec<(String, Vec<Clues>)>);
type Observation = (usize, Vec<String>);

fn triples(cells: &[usize]) -> Vec<[usize; 3]> {
    let mut sets = Vec::new();
    for (i, &a) in cells.iter().enumerate() {
        for (j, &b) in cells.iter().enumerate().skip(i + 1) {
            for &c in cells.iter().skip(j + 1) {
                sets.push([a, b, c]);
            }
        }
    }
    sets
}

fn observe(
    grammar: &dyn Inflect,
    lemma: &str,
    histories: &[Clues],
) -> Result<Vec<Vec<Observation>>, String> {
    // Per-word identities compare the whole returned list, not a digest.
    let mut seen: Vec<Vec<Candidate<'_>>> = Vec::new();
    let mut observations = Vec::new();
    for history in histories {
        let mut used = BTreeSet::new();
        let mut forms = Vec::new();
        for (cell, form) in history {
            if !(1..grammar.cells()).contains(cell) || !used.insert(*cell) || form.is_empty() {
                return Err("invalid observation".into());
            }
            forms.push((*cell, form.as_str()));
        }
        let cells: Vec<_> = (1..grammar.cells()).filter(|i| !used.contains(i)).collect();
        if cells.len() < 3 {
            return Err("not enough unobserved cells".into());
        }
        let known = Known {
            forms: &forms,
            ..Known::default()
        };
        let union = grammar.table_cells(lemma, &cells, &known);
        if union.len() != cells.len() {
            return Err("incomplete projection".into());
        }
        for targets in triples(&cells) {
            let full = grammar.table_cells(lemma, &targets, &known);
            let top = grammar.table_cells_top1(lemma, &targets, &known);
            if full.len() != targets.len() || top.len() != targets.len() {
                return Err("incomplete reference".into());
            }
            for ((cell, list), winner) in targets.iter().zip(&full).zip(top) {
                let offset = cells.binary_search(cell).map_err(|_| "target lost")?;
                let first = list.first().map(|c| &c.form);
                if union.get(offset) != Some(list) || winner.as_ref() != first {
                    return Err("projection counterexample".into());
                }
            }
        }
        let mut row = Vec::new();
        for list in union {
            let answers = list.iter().map(|c| c.form.clone()).collect();
            let id = seen.iter().position(|old| old == &list).unwrap_or_else(|| {
                seen.push(list);
                seen.len() - 1
            });
            row.push((id, answers));
        }
        observations.push(row);
    }
    Ok(observations)
}

#[allow(
    clippy::disallowed_methods,
    reason = "independent morphology pilot, no guarded corpus"
)]
fn main() -> Result<(), String> {
    let input = std::io::stdin().lock();
    let (names, tables, words): Input =
        serde_json::from_reader(input).map_err(|_| "invalid census input")?;
    if names.len() != 7 || tables.len() != 300 || words.len() != 80 {
        return Err("unexpected pilot dimensions".into());
    }
    let taught: BTreeSet<_> = tables.iter().filter_map(|t| t.first()?.first()).collect();
    let invalid = |(x, hs): &(String, Vec<Clues>)| taught.contains(x) || hs.len() != 157;
    if words.iter().any(invalid) {
        return Err("overlapping or incomplete census".into());
    }
    let grammar = flat::learn(Orthography::default(), "verb", &names, tables)?.grammar;
    let results = words
        .iter()
        .map(|(lemma, hs)| observe(&grammar, lemma, hs))
        .collect::<Result<Vec<_>, _>>()?;
    serde_json::to_writer(std::io::stdout().lock(), &results).map_err(|e| e.to_string())
}
