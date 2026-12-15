//! Learn a two-cell grammar directly from original, in-memory tables.
//! Run from the workspace: `cargo run -p flexion-learn --example independent`.
//! No language config, extractor, or corpus cache is involved.

use flexion::{Known, Orthography};
use flexion_learn::{Entry, choose::Settings, learn};

const BARE: usize = 0;
const MARKED: usize = 1;

fn main() -> Result<(), String> {
    let rows = [
        ("bavek", "bavekul"),
        ("dalen", "dalenul"),
        ("fomit", "fomitul"),
        ("gezur", "gezurul"),
        ("hupad", "hupadul"),
        ("jexim", "jeximul"),
    ];
    let entries: Vec<_> = rows
        .into_iter()
        .enumerate()
        .map(|(order, (bare, marked))| Entry {
            lemma: bare.into(),
            full: bare.into(),
            key: bare.into(),
            cells: vec![vec![bare.into()], vec![marked.into()]],
            order,
            ..Entry::default()
        })
        .collect();

    let shape = learn::Shape {
        cells: 2,
        lemma_cell: Some(BARE),
        capitalized: false,
        inherent: vec![],
        // One group with two values on its only feature axis.
        coordinates: vec![vec![0, 0], vec![0, 1]],
        max_words: None,
        names: vec!["bare".into(), "marked".into()],
        marks: None,
        part: "token".into(),
        parts: vec![],
        closed: false,
        stated_length: "",
        relatives: vec![],
    };
    let orthography = Orthography {
        vowels: "aeiou",
        ..Orthography::default()
    };
    let learned = learn::learn(orthography, &shape, &entries, Settings::default())?;

    // Neither the lemma nor its marked form was supplied to the learner.
    let lemma = "nepaf";
    let marked = learned
        .grammar
        .best_candidate(lemma, MARKED, &Known::default())
        .ok_or("no reading for the requested form")?
        .form;
    if marked != "nepaful" {
        return Err(format!("expected nepaful for {lemma}, got {marked:?}"));
    }
    println!("{lemma} -> {marked}");
    Ok(())
}
