//! Recombine the emissions of several independent predictors on one lemma.
//! Even columns are insertion gaps; odd columns consume one character.
use crate::sig23::{
    nfc,
    transducer::{Op, align_ops},
};
use std::collections::{BTreeMap, BTreeSet};

type Col = Vec<char>;
#[allow(
    clippy::indexing_slicing,
    reason = "An alignment consumes exactly x.len() input characters with one extra terminal gap."
)]
fn project(x: &[char], y: &str) -> Vec<Col> {
    let mut out = vec![vec![]; x.len() * 2 + 1];
    let mut i = 0;
    for op in align_ops(x, &y.chars().collect::<Vec<_>>(), None, false).unwrap_or_default() {
        match op {
            Op::Ins(c) => out[2 * i].push(c),
            Op::Copy => {
                out[2 * i + 1].push(x[i]);
                i += 1
            }
            Op::Sub(c) => {
                out[2 * i + 1].push(c);
                i += 1
            }
            Op::Del => i += 1,
            Op::End => break,
        }
    }
    out
}
pub(super) struct Matrix {
    src: Vec<char>,
    rows: Vec<Vec<Col>>,
}
impl Matrix {
    pub(super) fn new<'a>(lemma: &str, forms: impl Iterator<Item = &'a str>) -> Self {
        let src = lemma.chars().collect::<Vec<_>>();
        let rows = forms
            .filter(|s| !s.is_empty())
            .map(|s| project(&src, s))
            .collect();
        Self { src, rows }
    }
    pub(super) fn evidence(&self, y: &str) -> Vec<u32> {
        let cols = project(&self.src, y);
        let mut agree = vec![0; cols.len()];
        let mut out = vec![];
        for (k, row) in self.rows.iter().enumerate() {
            let mut misses = 0;
            for ((a, b), count) in cols.iter().zip(row).zip(&mut agree) {
                if a == b { *count += 1 } else { misses += 1 }
            }
            let start = 4096 + 8 * k as u32;
            for j in 0..=misses.min(7) {
                out.push(start + j);
            }
        }
        let mut low = 100;
        let mut deficit = 0;
        for a in agree {
            low = low.min(a);
            deficit += self.rows.len() as u32 - a;
        }
        out.extend([
            4200 + low.min(15),
            4220 + (deficit / cols.len() as u32).min(15),
        ]);
        out
    }
    /// Beam search: each source contributes one vote for the emission and
    /// two more for a matching adjacent pair. Keep the four best novel forms.
    #[allow(
        clippy::indexing_slicing,
        reason = "All rows are projected onto the same 2n+1 columns; predecessor read only after the first column."
    )]
    pub(super) fn generate(&self, known: &BTreeSet<&str>) -> Vec<String> {
        let mut paths = vec![(0usize, Vec::<char>::new(), Vec::<char>::new())];
        for i in 0..self.src.len() * 2 + 1 {
            let mut counts = BTreeMap::new();
            for row in &self.rows {
                *counts.entry(&row[i]).or_insert(0) += 1;
            }
            let mut next = vec![];
            for (score, word, last) in &paths {
                for (&col, n) in &counts {
                    let pair = if i == 0 {
                        0
                    } else {
                        self.rows
                            .iter()
                            .filter(|r| r[i] == *col && r[i - 1] == *last)
                            .count()
                    };
                    let mut w = word.clone();
                    w.extend(col);
                    next.push((score + n + pair * 2, w, col.clone()));
                }
            }
            next.sort_unstable_by(|a, b| b.cmp(a));
            next.dedup();
            next.truncate(10);
            paths = next;
        }
        let mut out = vec![];
        for (_, word, _) in paths {
            let form = nfc(&word.iter().collect::<String>());
            if !form.is_empty() && !known.contains(form.as_str()) && !out.contains(&form) {
                out.push(form);
            }
            if out.len() == 4 {
                break;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combines_independent_edges_without_repeating_donors() {
        let known = BTreeSet::from(["unread", "reading"]);
        let m = Matrix::new("read", known.iter().copied());
        let forms = m.generate(&known);
        assert!(forms.iter().any(|s| s == "unreading"));
        assert!(forms.iter().all(|s| !known.contains(s.as_str())));
    }
}
