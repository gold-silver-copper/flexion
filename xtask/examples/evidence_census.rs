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
    singles: bool,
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
        for (cell, list) in cells.into_iter().zip(union) {
            let answers = list.iter().map(|c| c.form.clone()).collect();
            if singles {
                // This comparison needs explicit slot IDs, not list identities.
                // Verify isolated winners before any lemma fallback, including gaps.
                let isolated = grammar.candidates(lemma, cell, &known);
                if isolated.first().map(|c| &c.form) != list.first().map(|c| &c.form) {
                    return Err("isolated and projected winners differ".into());
                }
                row.push((cell, answers));
                continue;
            }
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
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (singles, isolated) = match args.as_slice() {
        [] => (false, None),
        [flag] if flag == "--singles" => (true, None),
        [flag, slot] if flag == "--source" => {
            let s = slot.parse::<usize>().map_err(|_| "invalid source")?;
            if !(1..7).contains(&s) {
                return Err("source outside finite cells".into());
            }
            (true, Some(s))
        }
        _ => return Err("expected no arguments, --singles or --source N".into()),
    };
    let dimensions = if singles && isolated.is_none() {
        // An excluded teaching fold or the full teaching fit.
        tables.len() + words.len() == 300 || (tables.len() == 300 && words.len() == 80)
    } else {
        tables.len() == 300 && words.len() == 80
    };
    if names.len() != 7 || !dimensions || words.is_empty() {
        return Err("unexpected pilot dimensions".into());
    }
    let taught: BTreeSet<_> = tables.iter().filter_map(|t| t.first()?.first()).collect();
    let mut queried = BTreeSet::new();
    for (lemma, histories) in &words {
        if taught.contains(lemma) || !queried.insert(lemma) {
            return Err("overlapping census".into());
        }
        if let Some(slot) = isolated {
            let [bare, supplied] = histories.as_slice() else {
                return Err("expected one bare and one supplied query".into());
            };
            if !bare.is_empty() || !matches!(supplied.as_slice(), [(c, _)] if *c == slot) {
                return Err("unexpected observation in isolated replay".into());
            }
        } else if singles {
            let valid = |(i, h): (usize, &Clues)| match h.as_slice() {
                [] => i == 0,
                [(cell, _)] => i != 0 && i == *cell,
                _ => false,
            };
            let ordered = histories.iter().enumerate().all(valid);
            if histories.len() != names.len() || !ordered {
                return Err("expected bare then one clue per cell in order".into());
            }
        } else if histories.len() != 157 {
            return Err("incomplete census".into());
        }
    }
    let grammar = flat::learn(Orthography::default(), "verb", &names, tables)?.grammar;
    let results = words
        .iter()
        .map(|(lemma, hs)| observe(&grammar, lemma, hs, singles))
        .collect::<Result<Vec<_>, _>>()?;
    serde_json::to_writer(std::io::stdout().lock(), &results).map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "evidence_lab/fixtures.rs"]
mod fixtures;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn singles_preserve_cell_identity_gaps_and_main_spellings() {
        let mut g = fixtures::ambiguous();
        // Citation, one supplied cell and three targets, including gaps.
        g.cells = 5;
        let rows = [vec![], vec![(1, "cati".into())], vec![(1, "cata".into())]];
        let answers = observe(&g, "cat", &rows, true).unwrap();
        assert_eq!(answers[0][1].0, 2);
        assert_eq!(answers[0][1].1.len(), 2);
        assert!(answers[0][1].1.iter().all(|s| s != "catu"));
        assert_eq!(answers[0][2], (3, vec![]));
        assert_eq!(answers[1][0].1, ["cato"]);
        assert_eq!(answers[2][0].1, ["cate"]);
        let other = observe(&fixtures::dominant(), "cat", &[vec![]], false);
        assert!(other.is_err()); // fewer than three finite targets
        assert!(observe(&fixtures::listed(7), "ferō", &[vec![]], true).is_ok());
        let mut cyclic = fixtures::cycle();
        cyclic.cells = 4;
        let error = observe(&cyclic, "cat", &[vec![]], true).unwrap_err();
        assert_eq!(error, "isolated and projected winners differ");
    }
}
