//! Train from one ordered list of cells, with the citation in cell zero.
//! Use [`crate::learn::learn`] directly for feature axes, homographs,
//! distinct written and lookup headwords, or custom learner settings.

pub mod questions;

use crate::learn::{Learned, Shape};
use crate::{Entry, choose::Settings};
use flexion::Orthography;
use std::collections::BTreeSet;

/// Learn an open class from independent tables in stable input order.
///
/// Each table has one vector per cell in `names` order. Its first cell
/// contains exactly one citation. In other cells, put variants in preference
/// order; an empty vector means unattested. Two citations that the supplied
/// orthography looks up alike are rejected rather than silently merged.
/// Errors identify positions (one-based), not the input words.
///
/// This does not split or calibrate the data. Pass training families only.
pub fn learn<'s>(
    orthography: Orthography<'s>,
    part: &str,
    names: &[impl AsRef<str>],
    tables: impl IntoIterator<Item = Vec<Vec<String>>>,
) -> Result<Learned<'s>, String> {
    let shape = shape(part, names)?;
    let entries = entries(&orthography, shape.cells, tables)?;
    crate::learn::learn(orthography, &shape, &entries, Settings::default())
}

fn shape(part: &str, names: &[impl AsRef<str>]) -> Result<Shape, String> {
    let width = names.len();
    let count = u16::try_from(width).map_err(|_| format!("too many cells: {width}"))?;
    if part.trim().is_empty() || count == 0 {
        return Err("expected a part name and at least one cell".into());
    }
    let mut seen = BTreeSet::new();
    for (i, name) in names.iter().enumerate() {
        let name = name.as_ref().trim();
        if name.is_empty() || !seen.insert(name) {
            return Err(format!("empty or duplicate name at cell {}", i + 1));
        }
    }
    Ok(Shape {
        cells: width,
        lemma_cell: Some(0),
        capitalized: false,
        inherent: vec![],
        coordinates: (0..count).map(|i| vec![0, i]).collect(),
        max_words: None,
        names: names.iter().map(|s| s.as_ref().to_owned()).collect(),
        marks: None,
        part: part.into(),
        parts: vec![],
        closed: false,
        stated_length: "",
        relatives: vec![],
    })
}

fn entries(
    orthography: &Orthography<'_>,
    width: usize,
    tables: impl IntoIterator<Item = Vec<Vec<String>>>,
) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    for (order, cells) in tables.into_iter().enumerate() {
        let row = order + 1;
        let actual = cells.len();
        if actual != width {
            return Err(format!("table {row}: expected {width} cells, got {actual}"));
        }
        let Some([lemma]) = cells.first().map(Vec::as_slice) else {
            return Err(format!("table {row}: expected one citation in cell 1"));
        };
        for (i, variants) in cells.iter().enumerate() {
            if variants
                .iter()
                .any(|s| s.trim().is_empty() || s.contains(['\t', '\n', '\r', '|']))
            {
                return Err(format!("table {row}: invalid form in cell {}", i + 1));
            }
        }
        let key = orthography.key(&orthography.read(lemma).letters);
        if key.is_empty() || !seen.insert(key.clone()) {
            return Err(format!("table {row}: empty or duplicate lookup key"));
        }
        entries.push(Entry {
            lemma: lemma.clone(),
            full: lemma.clone(),
            key,
            cells,
            order,
            ..Entry::default()
        });
    }
    if entries.is_empty() {
        return Err("expected at least one teaching table".into());
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_define_one_axis_and_row_width() {
        let s = shape("verb", &["lemma", "past", "present"]).unwrap();
        assert_eq!(s.coordinates, [vec![0, 0], vec![0, 1], vec![0, 2]]);
        assert_eq!(s.lemma_cell, Some(0));
        assert!(shape("", &["lemma"]).is_err());
        assert!(shape("verb", &["lemma", ""]).is_err());
        assert!(shape("verb", &["lemma", "lemma"]).is_err());
        let o = Orthography::default();
        assert!(entries(&o, s.cells, []).is_err());
        assert!(entries(&o, s.cells, [vec![vec!["x".into()]]]).is_err());
    }

    #[test]
    fn variants_and_gaps_are_not_delimited_strings() {
        let o = Orthography::default();
        let row = vec![vec!["x".into()], vec![], vec!["xs".into(), "xe".into()]];
        let parsed = entries(&o, 3, [row.clone()]).unwrap();
        assert_eq!(parsed[0].cells, row);
        for bad in ["", "  ", "xs|xe", "x\ts", "x\ns", "x\rs"] {
            assert!(entries(&o, 2, [vec![vec!["x".into()], vec![bad.into()]]]).is_err());
        }
        for citation in [vec![], vec!["x".into(), "y".into()]] {
            assert!(entries(&o, 2, [vec![citation, vec![]]]).is_err());
        }
    }

    #[test]
    fn duplicate_detection_uses_the_grammar_lookup_key() {
        let rows = ["café", "cafe\u{301}"].map(|x| vec![vec![x.into()], vec![]]);
        let error = learn(Orthography::default(), "noun", &["one", "many"], rows).unwrap_err();
        assert!(error.contains("table 2"));
        assert!(!error.contains("caf"));
    }
}
