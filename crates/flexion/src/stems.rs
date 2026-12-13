//! Stem slots and ending tables: a word whose forms no paradigm gives lists
//! a stem per slot rather than its forms (`ἀγγέλλω`, aorist `ἀγγειλ-`), and
//! each of the slot's cells is built from that stem and an ending table
//! paradigms share (Bonami & Boyé 2002, 2003).

use crate::pattern;
use std::borrow::Cow;

/// A stem slot: the cells a word builds on one of its stems (the aorist's
/// cells on `λυσ-`), learned from the words that place different stems in
/// different cells.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Slot<'a> {
    /// What every one of its cells' names has and no other cell's has all
    /// of (`aorist_pass`); else `lemma`, the slot of the lemma's cell, or
    /// `rest`.
    pub name: Cow<'a, str>,
    /// Its cells, in order.
    pub cells: Cow<'a, [u16]>,
}

impl Slot<'_> {
    /// Where `cell` is among its cells.
    pub fn position(&self, cell: usize) -> Option<usize> {
        let cell = u16::try_from(cell).ok()?;
        self.cells.binary_search(&cell).ok()
    }
}

/// An ending table: what each cell of a slot adds to the slot's stem, as a
/// pattern with one stem piece (`ἐ~ᾰ`: the augment, the stem, the ending),
/// shared by the paradigms that build the slot alike; named after its
/// commonest word.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EndingTable<'a> {
    /// The commonest word built with it (`λυω`).
    pub name: Cow<'a, str>,
    /// How many of the dictionary's words are built with it.
    pub words: u32,
    /// Its slot (its place among its part of speech's).
    pub slot: u16,
    /// Per cell of the slot, its pattern (alternatives after `|`), a tab
    /// after each; nothing where its paradigms tell the cell from another.
    pub table: Cow<'a, str>,
}

impl EndingTable<'_> {
    /// The pattern of the slot's cell at `position`, if the table has one.
    pub fn pattern(&self, position: usize) -> Option<&str> {
        self.table
            .split('\t')
            .nth(position)
            .filter(|p| !p.is_empty())
    }

    /// The forms the table builds at the slot's cell at `position` on
    /// `stem`, the usual first, each with where its ending starts, through
    /// `laws` (see [`pattern::fill_marked`]).
    pub fn build(
        &self,
        position: usize,
        stem: &str,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Vec<(String, usize)> {
        self.pattern(position)
            .map_or_else(Vec::new, |p| crate::paradigm::filled(p, laws, &[stem]))
    }
}

/// Join a literal stem and ending, exposing the seam to post-concatenation
/// laws. Neither input is interpreted as a pattern.
pub fn join(stem: &str, ending: &str, laws: Option<&sound_law::Program<'_>>) -> String {
    match laws {
        Some(laws) if !stem.chars().chain(ending.chars()).any(pattern::is_mark) => {
            let marked = format!("{stem}{}{ending}", pattern::BOUNDARY);
            pattern::unmarked(&laws.apply(&marked)).0
        }
        _ => format!("{stem}{ending}"),
    }
}

/// `pattern` (with one stem piece; alternatives after `|`) with `stem` (a
/// pattern over a word's stem pieces) in its stem piece's place: an ending
/// table's pattern and a paradigm's stem for its slot (`ἐ~ᾰ`, `~σ`) make the
/// paradigm's pattern (`ἐ~σᾰ`).
pub fn compose(stem: &str, pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len().saturating_add(stem.len()));
    for (i, variant) in pattern::variants(pattern).enumerate() {
        if i != 0 {
            out.push('|');
        }
        if let Some((front, ending)) = variant.split_once('~') {
            out.push_str(front);
            out.push_str(stem);
            out.push_str(ending);
        } else {
            out.push_str(variant);
        }
    }
    out
}

/// The stem `pattern` (with one stem piece) builds `form` on (letters),
/// through `laws`: what the pattern leaves of the form, or that with its
/// first letter `lemma`'s (a template before the stem may change the
/// stem's first letter: the augment's `ἀ` → `ἠ`). Whichever alternative
/// reads the stem off, the stem must build `form` as the pattern's first,
/// usual alternative: a form only a later one builds gives none
/// (`~āris|~āre` of `amāre`). That is the contract: checking every
/// alternative instead changed no score on Latin or French.
pub fn stem_of(
    pattern: &str,
    form: &str,
    lemma: &str,
    laws: Option<&sound_law::Program<'_>>,
) -> Option<String> {
    let builds = |stem: &str| {
        crate::paradigm::filled(pattern, laws, &[stem])
            .first()
            .is_some_and(|(f, _)| f == form)
    };
    for v in pattern::variants(pattern) {
        // The pattern as written, and without what comes before its stem.
        let bare = v.find('~').and_then(|at| v.get(at..)).unwrap_or(v);
        for p in [v, bare] {
            let Some(&[left]) = pattern::bind(p, form).as_deref() else {
                continue;
            };
            let initial = lemma.chars().next();
            let swapped = initial.map(|i| {
                let rest: String = left.chars().skip(1).collect();
                format!("{i}{rest}")
            });
            let tried = std::iter::once(left.to_string()).chain(swapped);
            if let Some(stem) = tried.into_iter().find(|s| builds(s)) {
                return Some(stem);
            }
        }
    }
    None
}

/// A paradigm's patterns over a slot's cells (`None` where it tells a cell
/// from another), factored into the slot's stem as a pattern over the
/// word's stem pieces (the pieces, what lies between them, and what every
/// ending begins with: `~σ` of `ἐ~σᾰ`, `~σω`) and an ending table: per
/// cell, its pattern on that stem (`ἐ~ᾰ`, `~ω`), alternatives after `|`, a
/// tab after each. `None` where no stem serves every cell.
pub fn factor(patterns: &[Option<&str>]) -> Option<(String, String)> {
    // First pass: all variants need the same core. Grow it by the common
    // prefix of their endings, stopping only at a character boundary.
    let mut common: Option<(Option<&str>, &str)> = None;
    for variant in patterns.iter().flatten().flat_map(|p| pattern::variants(p)) {
        let frame = pattern::Frame::parse(variant)?;
        common = Some(match common {
            None => (frame.interior, frame.ending),
            Some((core, ending)) if core == frame.interior => {
                let bytes = ending
                    .chars()
                    .zip(frame.ending.chars())
                    .take_while(|(a, b)| a == b)
                    .map(|(a, _)| a.len_utf8())
                    .sum::<usize>();
                (core, ending.get(..bytes)?)
            }
            Some(_) => return None,
        });
    }
    let (core, shared) = common?;
    // Emit directly into the compact table; no owned intermediate cells.
    let mut table = String::new();
    for cell in patterns {
        if let Some(p) = cell {
            for (i, variant) in pattern::variants(p).enumerate() {
                let frame = pattern::Frame::parse(variant)?;
                if i != 0 {
                    table.push('|');
                }
                table.push_str(frame.front);
                table.push('~');
                table.push_str(frame.ending.strip_prefix(shared)?);
            }
        }
        table.push('\t');
    }
    let stem = match core {
        Some(mid) => format!("~{mid}~{shared}"),
        None => format!("~{shared}"),
    };
    Some((stem, table))
}

/// What a listed word's line says of a slot: `(slot name, stem, table
/// name)`, written `slot` then `stem- like table` (see
/// [`crate::Irregular`]).
pub fn listed_stem(entry: &str) -> Option<(&str, &str)> {
    entry.split_once(LIKE)
}

/// Between a listed stem and its table's name in a listed word's line.
pub const LIKE: &str = "- like ";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_runs_laws_at_the_seam_without_parsing_the_tail() {
        let rules = [sound_law::Rule::new("fuse", "t+d", "+d")];
        let program = sound_law::RuleSet::new(&[], &rules)
            .compile()
            .expect("one law");
        assert_eq!(join("at", "d~", Some(&program)), "ad~");
        assert_eq!(join("at", "d~", None), "atd~");
        assert_eq!(join("a+t", "d", Some(&program)), "a+td");
    }

    #[test]
    fn factoring_and_composing_preserve_captures_variants_and_delegation() {
        for cells in [
            [Some("~о~а|~о~б"), None, Some("по~о~")],
            [Some("~а"), Some("~б"), None],
            [Some("%ε~~κα"), Some("~~κας"), None],
        ] {
            let (stem, table) = factor(&cells).expect("shared capture layout");
            let rebuilt: Vec<_> = table
                .split_terminator('\t')
                .map(|p| (!p.is_empty()).then(|| compose(&stem, p)))
                .collect();
            assert_eq!(rebuilt, cells.map(|c| c.map(str::to_owned)));
        }
        assert!(factor(&[Some("~"), Some("~~")]).is_none());
    }

    #[test]
    fn a_paradigms_slot_is_a_stem_and_an_ending_table() {
        // The aorist of `λύω`: `ἔλυσα`, `λύσω`; its stem keeps the `σ` every
        // ending begins with, and the table is what is left.
        let (stem, table) = factor(&[Some("ἐ~σα"), None, Some("~σω|~σωμι")]).expect("one stem");
        assert_eq!(stem, "~σ");
        assert_eq!(table, "ἐ~α\t\t~ω|~ωμι\t");
        // Cells whose stem pieces differ have no one stem.
        assert_eq!(factor(&[Some("~о~"), Some("~~а")]), None);
        // A listed stem builds the slot's cells; a form gives its stem back,
        // the stem's first letter the lemma's where the augment changed it.
        let t = EndingTable {
            name: Cow::Borrowed("λυω"),
            words: 1,
            slot: 0,
            table: Cow::Borrowed("ἐ~α\t\t~ω\t"),
        };
        assert_eq!(
            t.build(2, "ἀγγειλ", None),
            vec![("ἀγγειλω".to_string(), "ἀγγειλ".len())]
        );
        assert!(t.build(1, "ἀγγειλ", None).is_empty());
        let rules = [sound_law::Rule::new("augment", "ἐ‹ἀ", "ἠ")];
        let augment = sound_law::RuleSet::new(&[], &rules)
            .compile()
            .expect("a law");
        assert_eq!(
            t.build(0, "ἀγγειλ", Some(&augment))
                .first()
                .map(|f| f.0.as_str()),
            Some("ἠγγειλα")
        );
        assert_eq!(
            stem_of("ἐ~α", "ἠγγειλα", "ἀγγελλω", Some(&augment)).as_deref(),
            Some("ἀγγειλ")
        );
        assert_eq!(stem_of("ἐ~α", "ἠγγειλα", "ἀγγελλω", None), None);
        // Only the usual alternative's form fixes a stem.
        assert_eq!(
            stem_of("~āris|~āre", "amāris", "amō", None).as_deref(),
            Some("am")
        );
        assert_eq!(stem_of("~āris|~āre", "amāre", "amō", None), None);
    }

    #[test]
    fn a_paradigm_states_a_slot_with_a_stem_and_a_table() {
        let slots = [Slot {
            name: Cow::Borrowed("aorist"),
            cells: Cow::Borrowed(&[1, 2, 3]),
        }];
        let tables = [EndingTable {
            name: Cow::Borrowed("λυω"),
            words: 1,
            slot: 0,
            table: Cow::Borrowed("ἐ~α\t~ω|~ωμι\t\t"),
        }];
        let space = crate::Space {
            slots: &slots,
            tables: &tables,
        };
        let paradigm = |table: &'static str, stems: &'static str, parent| crate::Paradigm {
            name: Cow::Borrowed("λυω"),
            words: 1,
            lemma: Cow::Borrowed("~ω"),
            parent,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed(table),
            stems: Cow::Borrowed(stems),
            reads: None,
            affix: None,
        };
        let family = [
            paradigm("~ω\tἐ~ξα\t~ξω\t~ξαι\t", "", None),
            // Like the first, but its aorist on `~σ` with `λυω`'s table; its
            // own cell wins, and a cell the table leaves out is its parent's.
            paradigm("\t\t~σω\t\t", "~σ- like λυω\t", Some(0)),
        ];
        let child = family.get(1).expect("a child");
        let at = |cell| {
            child
                .pattern_in(&family, space, cell)
                .map(|p| p.into_owned())
        };
        assert_eq!(at(1).as_deref(), Some("ἐ~σα"));
        assert_eq!(at(2).as_deref(), Some("~σω"));
        assert_eq!(at(3).as_deref(), Some("~ξαι"));
        assert_eq!(at(0).as_deref(), Some("~ω"));
        assert_eq!(compose("~σ", "~ω|~ωμι"), "~σω|~σωμι");
    }
}
