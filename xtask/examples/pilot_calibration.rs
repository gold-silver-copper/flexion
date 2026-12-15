//! Compare neutral and cross-fitted confidence in memory, without query labels.
use flexion::{Known, Orthography};
use flexion_learn::flat;
use serde_json::json;
use std::collections::BTreeSet;

type Table = (u64, Vec<Vec<String>>);
type Query = (String, usize, Vec<(usize, String)>);
type Input = (Vec<String>, Vec<Table>, Vec<Query>);

#[allow(
    clippy::disallowed_methods,
    reason = "independent pilot only, not the guarded dictionary corpus"
)]
fn main() -> Result<(), String> {
    let input = std::io::stdin().lock();
    let (names, tables, queries): Input =
        serde_json::from_reader(input).map_err(|_| "invalid calibration input")?;
    let o = Orthography::default();
    let taught: BTreeSet<_> = tables
        .iter()
        .filter_map(|(_, row)| row.first()?.first())
        .collect();
    let width = names.len();
    for (lemma, t, given) in &queries {
        if taught.contains(lemma)
            || *t == 0
            || *t >= width
            || given.len() > 1
            || given.iter().any(|(i, _)| i == t || *i == 0 || *i >= width)
        {
            return Err("invalid or overlapping query".into());
        }
    }
    let rows = tables.iter().map(|(_, row)| row.clone());
    let raw = flat::learn(o, "verb", &names, rows)?.grammar;
    let calibrated = flat::learn_calibrated(o, "verb", &names, tables)?.grammar;
    let mut results = Vec::new();
    for (lemma, t, given) in queries {
        let forms: Vec<_> = given.iter().map(|(i, s)| (*i, s.as_str())).collect();
        let known = Known {
            forms: &forms,
            ..Known::default()
        };
        let pair = [&raw, &calibrated].map(|g| {
            g.best_candidate(&lemma, t, &known)
                .map(|c| (c.form, c.probability))
        });
        results.push(pair);
    }
    let output = json!({
        "power": calibrated.sharpness.get(),
        "trust": calibrated.trust,
        "pairs": results,
    });
    serde_json::to_writer(std::io::stdout().lock(), &output).map_err(|e| e.to_string())
}
