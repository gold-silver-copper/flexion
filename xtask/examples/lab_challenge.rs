//! Lab-only bridge for the small, invented challenge paradigms.
use flexion::{Known, Orthography};

type Input = (
    Vec<String>,
    Vec<Vec<Vec<String>>>,
    String,
    usize,
    Option<(usize, String)>,
);

#[allow(clippy::disallowed_methods, reason = "invented lab fixtures only")]
fn main() -> Result<(), String> {
    let (names, tables, x, t, clue): Input =
        serde_json::from_reader(std::io::stdin().lock()).map_err(|_| "invalid fixture")?;
    let valid = names.len() == 7 && (1..7).contains(&t) && (1..=12).contains(&tables.len());
    let mut lemmas = tables.iter().filter_map(|row| row.first());
    let leaked = lemmas.any(|v| v.contains(&x));
    let allowed = |(s, _): &(usize, String)| *s != t && (1..7).contains(s);
    let hidden = clue.as_ref().is_none_or(allowed);
    if !valid || leaked || !hidden {
        return Err("invalid challenge dimensions".into());
    }
    let fit = flexion_learn::flat::learn(Orthography::default(), "verb", &names, tables)?;
    let facts: Vec<_> = clue.iter().map(|(s, form)| (*s, form.as_str())).collect();
    let known = Known {
        forms: &facts,
        ..Known::default()
    };
    let forms: Vec<_> = fit
        .grammar
        .table_cells(&x, &[t], &known)
        .into_iter()
        .flatten()
        .map(|c| c.form)
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &forms).map_err(|e| e.to_string())
}
