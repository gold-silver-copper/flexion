//! Learn a two-cell grammar directly from original, in-memory tables.
//! Run from the workspace: `cargo run -p flexion-learn --example independent`.
//! No language config, extractor, or corpus cache is involved.

use flexion::{Known, Orthography};
use flexion_learn::flat;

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
    let tables = rows.map(|(bare, marked)| vec![vec![bare.into()], vec![marked.into()]]);
    let orthography = Orthography {
        vowels: "aeiou",
        ..Orthography::default()
    };
    let learned = flat::learn(orthography, "token", &["bare", "marked"], tables)?;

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
