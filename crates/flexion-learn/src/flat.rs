//! Train from one ordered list of cells, with the citation in cell zero.
//! Use [`crate::learn::learn`] directly for feature axes, homographs,
//! distinct written and lookup headwords, or custom learner settings.

pub mod questions;

use crate::learn::{Learned, Shape};
use crate::{Entry, choose::Settings};
use flexion::{DERIVED, Orthography, WORD_END, pattern};
use std::collections::{BTreeMap, BTreeSet};

/// Learn an open class from independent tables in stable input order.
///
/// Each table has one vector per cell in `names` order. Its first cell
/// contains exactly one citation. In other cells, put variants in preference
/// order; an empty vector means unattested. Two citations that the supplied
/// orthography looks up alike are rejected rather than silently merged.
/// Forms are literal: no control characters, `|`, `~`, `%`, `#`, `=` or
/// internal sound-law markers (see [`pattern::is_mark`]). Input errors
/// identify positions (one-based), not the input words.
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

/// Fit headword confidence on three excluded teaching folds, then learn the
/// final grammar from all teaching rows. Same tables as [`learn`], paired with
/// stable family IDs as in [`questions::study`]. Keep evaluation families out.
///
/// This costs four fits. The power and status discounts use the first listed
/// variant and the same objective as [`crate::eval::fit_sharpness`]. Applying
/// status discounts can reorder candidates. Neither better accuracy nor
/// calibration after supplying other forms is guaranteed.
pub fn learn_calibrated<'s>(
    orthography: Orthography<'s>,
    part: &str,
    names: &[impl AsRef<str>],
    tables: impl IntoIterator<Item = (u64, Vec<Vec<String>>)>,
) -> Result<Learned<'s>, String> {
    let shape = shape(part, names)?;
    let mut scores = Vec::new();
    let entries = cross_fit(orthography, &shape, tables, |fit, held| {
        let words: Vec<_> = held.iter().map(|&(_, row)| row).collect();
        let rows = crate::eval::calibration_rows(&fit.grammar, &orthography, &words);
        scores.extend(rows);
    })?;
    if scores.iter().all(Vec::is_empty) {
        return Err("no predicted forms available for calibration".into());
    }
    let (sharpness, trust) = crate::eval::fit_calibration(&scores).map_err(|e| e.to_string())?;
    drop(scores);
    let mut fit = crate::learn::learn(orthography, &shape, &entries, Settings::default())?;
    fit.grammar.sharpness = sharpness;
    fit.grammar.trust = trust;
    Ok(fit)
}

fn assign(ids: &[u64]) -> Result<Vec<usize>, String> {
    let families: BTreeSet<_> = ids.iter().copied().collect();
    if families.len() < 3 {
        return Err("expected at least three teaching families".into());
    }
    let folds: BTreeMap<_, _> = families.into_iter().zip((0..3).cycle()).collect();
    ids.iter()
        .map(|id| folds.get(id).copied().ok_or_else(|| "missing fold".into()))
        .collect()
}

fn cross_fit(
    orthography: Orthography<'_>,
    shape: &Shape,
    tables: impl IntoIterator<Item = (u64, Vec<Vec<String>>)>,
    mut observe: impl FnMut(&Learned<'_>, &[(u64, &Entry)]),
) -> Result<Vec<Entry>, String> {
    let (ids, rows): (Vec<_>, Vec<_>) = tables.into_iter().unzip();
    let entries = entries(&orthography, shape.cells, rows)?;
    let folds = assign(&ids)?;
    for held in 0..3 {
        let mut train = Vec::new();
        let mut excluded = Vec::new();
        for ((row, &fold), &family) in entries.iter().zip(&folds).zip(&ids) {
            if fold == held {
                excluded.push((family, row));
            } else {
                train.push(row.clone());
            }
        }
        let fit = crate::learn::learn(orthography, shape, &train, Settings::default())?;
        observe(&fit, &excluded);
    }
    Ok(entries)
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

// The learner emits literal fragments into patterns without escaping them.
fn literal(form: &str) -> bool {
    !form.trim().is_empty()
        && !form.contains(DERIVED)
        && !form.contains(['|', '~', pattern::COPY, WORD_END])
        && !form.chars().any(|c| c.is_control() || pattern::is_mark(c))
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
            if let Some(j) = variants.iter().position(|s| !literal(s)) {
                let (cell, variant) = (i + 1, j + 1);
                return Err(format!(
                    "table {row}: invalid literal in cell {cell}, variant {variant}"
                ));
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
    fn families_are_indivisible_and_every_entry_is_excluded_once() {
        let ids = [9, 2, 9, 7, 7, 4];
        let folds = assign(&ids).unwrap();
        assert_eq!(folds[0], folds[2]);
        assert_eq!(folds[3], folds[4]);
        assert_eq!(folds.iter().collect::<BTreeSet<_>>().len(), 3);
        assert!(assign(&[1, 2, 2]).is_err());

        let o = Orthography::default();
        let names = ["lemma", "marked"];
        let words = ["pa", "li", "nu", "ra", "me", "do"];
        let tables = || {
            let rows = words.map(|s| vec![vec![s.into()], vec![format!("{s}k")]]);
            ids.into_iter().zip(rows)
        };
        let mut held = Vec::new();
        let s = shape("token", &names).unwrap();
        cross_fit(o, &s, tables(), |fit, rows| {
            for &(family, row) in rows {
                assert_eq!(family, ids[row.order]);
                assert!(!fit.members.iter().flatten().any(|s| s == &row.lemma));
                held.push(row.order);
            }
        })
        .unwrap();
        held.sort_unstable();
        assert_eq!(held, (0..ids.len()).collect::<Vec<_>>());
        let fit = learn_calibrated(o, "token", &names, tables()).unwrap();
        let raw = learn(o, "token", &names, tables().map(|(_, r)| r)).unwrap();
        assert_eq!(fit.members, raw.members);
        assert_eq!(fit.grammar.trust, flexion::Trust::FULL);
    }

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
    fn teaching_forms_are_literals_not_pattern_programs() {
        let o = Orthography::default();
        for c in ['~', '%', '#', '+', '°', '‹', 'ˇ', '¦', '=', '\0'] {
            let row = vec![vec!["x".into()], vec!["ok".into(), format!("word{c}")]];
            let error = entries(&o, 2, [row]).expect_err("reserved character accepted");
            assert!(error.contains("table 1"));
            assert!(error.contains("cell 2, variant 2"));
            assert!(!error.contains("word"));
        }
        for form in ["l'ami", "a-b", "amātus sum", "नदी", "e\u{301}"] {
            assert!(literal(form));
        }
        let bad_citation = vec![vec!["a~b".into()], vec![]];
        assert!(entries(&o, 2, [bad_citation]).is_err());
    }

    #[test]
    fn duplicate_detection_uses_the_grammar_lookup_key() {
        let rows = ["café", "cafe\u{301}"].map(|x| vec![vec![x.into()], vec![]]);
        let error = learn(Orthography::default(), "noun", &["one", "many"], rows).unwrap_err();
        assert!(error.contains("table 2"));
        assert!(!error.contains("caf"));
    }
}
