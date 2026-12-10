//! Learn a language's inflection grammar from Wiktionary (Kaikki dumps), and
//! write it as a Rust crate.
//!
//! The dataset-neutral learner and evaluator live in [`flexion_learn`] and are
//! re-exported here for callers working with Wiktionary pipelines.

// A doc comment in a file the extract's identity hashes (see `extract::made_by`) may name a private
// item: rewording it would make every extract and sealed list stale.
#![allow(rustdoc::private_intra_doc_links)]

pub use flexion_learn::{
    Entry, Fixed, Fnv, HashMap, HashSet, baseline, bits, ceiling, choose, eval, laws, learn,
    length, marks, measure, par, relations, script, skeleton, stems, trace, with_seed,
};

/// The hash a build is kept under and an extract's header is made of,
/// written to as text or bytes: [`Fnv`] from FNV's own offset basis,
/// whatever a test seeded.
pub(crate) struct Hashing(Fnv);

impl Hashing {
    pub(crate) fn new() -> Hashing {
        Hashing(Fnv::default())
    }

    pub(crate) fn finish(&self) -> u64 {
        std::hash::Hasher::finish(&self.0)
    }
}

impl std::fmt::Write for Hashing {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        std::hash::Hasher::write(&mut self.0, s.as_bytes());
        Ok(())
    }
}

impl std::io::Write for Hashing {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        std::hash::Hasher::write(&mut self.0, bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub mod cells;
pub mod extract;
pub mod families;
pub mod kaikki;
pub mod pipeline;
pub mod print;
pub mod report;
pub mod saved;
pub mod spec;

use spec::{Language, PartOfSpeech};
use std::borrow::Cow;
use std::collections::BTreeSet;

/// How a measurement divides the words, by their tenth (see
/// [`eval::bucket`]): the grammar scored learns from the training words
/// (its own, those it learns from, the marks model), its sharpness is
/// fitted on the dev words with that same grammar, and it is scored on the
/// test words. A split scoring another tenth than the READMEs'
/// ([`eval::TEST`]) never looks at that tenth: a run of it takes its data
/// through [`Split::seen`] first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Split {
    pub test: u64,
    pub dev: u64,
}

impl Split {
    /// The READMEs' split, `build`'s and `try --final`'s: eight tenths
    /// learned from.
    pub const FINAL: Split = Split {
        test: eval::TEST,
        dev: eval::DEV,
    };

    /// Scoring tenth `test`, the sharpness fitted on the next tenth (the one
    /// after, where that is [`eval::TEST`] and `test` isn't).
    pub fn new(test: u64) -> Split {
        let dev = eval::dev_of(test);
        let dev = if dev == eval::TEST && test != eval::TEST {
            eval::dev_of(dev)
        } else {
            dev
        };
        Split { test, dev }
    }

    /// Whether the split may look at `l` at all: not where another tenth
    /// than the READMEs' is scored and `l` is in theirs.
    pub fn visible(&self, l: &extract::Lexeme) -> bool {
        self.test == eval::TEST || eval::bucket(&l.key) != eval::TEST
    }

    /// The words of `data` the split may look at (see [`Split::visible`]):
    /// what a run of it learns, scores and looks anything up in, so that no
    /// word it may not see decides anything.
    pub fn seen<'d>(&self, data: &'d [extract::PosData]) -> Cow<'d, [extract::PosData]> {
        if self.test == eval::TEST {
            return Cow::Borrowed(data);
        }
        (data.iter())
            .map(|d| extract::PosData {
                lexemes: d
                    .lexemes
                    .iter()
                    .filter(|l| self.visible(l))
                    .cloned()
                    .collect(),
                pages: Vec::new(),
                audit: d.audit.clone(),
            })
            .collect()
    }

    /// Whether the scored grammar learns from `l` (the grammar the sharpness
    /// is fitted with too), of the words it sees.
    pub fn trains(&self, l: &extract::Lexeme) -> bool {
        let b = eval::bucket(&l.key);
        b != self.test && b != self.dev
    }

    /// Whether the sharpness is fitted on `l`: the dictionary's own entries
    /// of the dev tenth.
    pub fn dev(&self, l: &extract::Lexeme) -> bool {
        eval::bucket(&l.key) == self.dev && l.source == 0
    }

    /// Whether `l` is scored: the dictionary's own entries of the test tenth.
    pub fn test(&self, l: &extract::Lexeme) -> bool {
        eval::bucket(&l.key) == self.test && l.source == 0
    }
}

/// The language's marks model (see [`mod@marks`]), from the words of every
/// part of speech `keep` keeps (those trained on): the rules from their
/// lemmas, the roots from every form of theirs. A form-of page (Latin
/// `abditus`, a participle of `abdō`) votes on the roots with the word
/// whose table first lists its headword, if both teach: else a held-out
/// word's forms would teach the roots it is scored with. Without such a
/// word it doesn't vote, and its lemma teaches the rules only with every
/// word kept (else its word may be a held-out one whose table doesn't list
/// it). A word teaches if `keep` keeps it and its table (a form-of page's
/// too) lists no headword of a form-of page `keep` doesn't keep (any tenth
/// not trained on, dev too): its forms spell that page's headword, which
/// may be scored. A page whose word doesn't teach teaches nothing. With
/// every word kept, every word teaches.
pub fn marks(
    lang: &Language,
    orthography: &flexion::Orthography<'_>,
    data: &[extract::PosData],
    keep: impl Fn(&extract::Lexeme) -> bool,
    settings: choose::Settings,
) -> Result<Option<marks::LanguageMarks>, String> {
    use extract::Of;
    let lemmas: Vec<Option<usize>> = (lang.parts.iter())
        .map(|part| Ok(shape(lang, part)?.lemma_cell))
        .collect::<Result<_, String>>()?;
    if orthography.folded.is_empty() {
        return Ok(None);
    }
    let read = |f: &str| orthography.read(f).letters;
    let page = |l: &extract::Lexeme| orthography.key(&read(&l.full));
    // Every word, numbered across the parts of speech.
    let words: Vec<(usize, &str, Option<usize>, &extract::Lexeme)> = (lang.parts.iter())
        .zip(data)
        .zip(&lemmas)
        .flat_map(|((part, d), &cell)| d.lexemes.iter().map(move |l| (part.name, cell, l)))
        .enumerate()
        .map(|(i, (part, cell, l))| (i, part, cell, l))
        .collect();
    // The headwords of the form-of pages not kept.
    let unkept: HashSet<String> = (words.iter())
        .filter(|w| w.3.of == Of::Form && !keep(w.3))
        .map(|w| page(w.3))
        .collect();
    // Each form-of page's word, kept or not: the first whose table lists
    // its headword as a form (not as its own lemma: the noun `nexus` is no
    // form of the participle's). And whether each word teaches.
    let mut owners: HashMap<String, Option<usize>> = (words.iter())
        .filter(|w| w.3.of == Of::Form)
        .map(|w| (page(w.3), None))
        .collect();
    let mut teaches: Vec<bool> = words.iter().map(|w| keep(w.3)).collect();
    for &(i, _, cell, l) in &words {
        let forms = (l.cells.iter().enumerate()).filter(|&(c, _)| Some(c) != cell);
        for f in forms.flat_map(|(_, fs)| fs) {
            let key = orthography.key(&read(f));
            if l.of != Of::Form
                && let Some(owner @ None) = owners.get_mut(&key)
            {
                *owner = Some(i);
            }
            if unkept.contains(&key)
                && let Some(t) = teaches.get_mut(i)
            {
                *t = false;
            }
        }
    }
    let teaches = |i: usize| teaches.get(i).copied().unwrap_or(false);
    let all_kept = words.iter().all(|w| keep(w.3));
    let mut seen = HashSet::default();
    let mut spelled: Vec<(String, String, &str)> = Vec::new();
    let mut voters: Vec<marks::Voter<'_>> = Vec::new();
    for &(i, part, cell, l) in &words {
        let owner = match l.of {
            Of::Form => owners.get(&page(l)).copied().flatten(),
            _ => Some(i),
        };
        if !teaches(i) || owner.map_or(!all_kept, |o| !teaches(o)) {
            continue;
        }
        let letters = learn::spelled(orthography, cell, &l.full, &l.cells);
        let key = orthography.key(&letters);
        if let Some(owner) = owner {
            let forms = l.cells.iter().flatten().map(|f| read(f));
            let spellings: BTreeSet<String> =
                std::iter::once(letters.clone()).chain(forms).collect();
            voters.push(marks::Voter {
                owner,
                part,
                key: key.clone(),
                lemma: letters.clone(),
                spellings: spellings.into_iter().collect(),
            });
        }
        let word = (key, letters, part);
        if seen.insert(word.clone()) {
            spelled.push(word);
        }
    }
    let spelled: Vec<(&str, &str, &str)> = (spelled.iter())
        .map(|(k, l, p)| (k.as_str(), l.as_str(), *p))
        .collect();
    Ok(marks::learn(orthography, &spelled, &voters, settings))
}

/// The words of the part of speech `part` learns from too (see
/// [`spec::PartOfSpeech::learns_from`]) that `keep` keeps, but those it has
/// itself.
pub fn teachers<'d>(
    lang: &Language,
    part: &PartOfSpeech,
    data: &'d [extract::PosData],
    keep: impl Fn(&extract::Lexeme) -> bool,
) -> Vec<&'d extract::Lexeme> {
    let Some((_, host)) = part
        .learns_from
        .and_then(|h| lang.parts.iter().zip(data).find(|(p, _)| p.name == h))
    else {
        return Vec::new();
    };
    let own: HashSet<&str> = lang
        .parts
        .iter()
        .zip(data)
        .find(|(p, _)| p.name == part.name)
        .map(|(_, d)| d.lexemes.iter().map(|l| l.key.as_str()).collect())
        .unwrap_or_default();
    host.lexemes
        .iter()
        .filter(|l| keep(l) && !own.contains(l.key.as_str()))
        .collect()
}

/// `part`'s grammar learned from the words `keep` takes, its own and those
/// of the part it learns from (see [`teachers`]), with `marks`, the
/// language's marks model (see [`fn@marks`]) learned from the same words. With
/// every word kept, the grammar `build` ships, but for its fitted sharpness.
pub fn learn_part<'s>(
    lang: &Language,
    part: &PartOfSpeech,
    data: &[extract::PosData],
    orthography: flexion::Orthography<'s>,
    marks: Option<&marks::LanguageMarks>,
    keep: impl Fn(&extract::Lexeme) -> bool,
    settings: choose::Settings,
) -> Result<learn::Learned<'s>, String> {
    let own = (lang.parts.iter().zip(data))
        .find(|(p, _)| p.name == part.name)
        .map_or(&[][..], |(_, d)| d.lexemes.as_slice());
    let words: Vec<Entry> = (own.iter().filter(|l| keep(l)))
        .chain(teachers(lang, part, data, &keep))
        .map(extract::Lexeme::to_entry)
        .collect();
    let shape = learn::Shape {
        marks: marks.map(|m| m.of(part.name)),
        ..shape(lang, part)?
    };
    Ok(learn::learn(orthography, &shape, &words, settings))
}

/// The cells of a part of speech's principal parts after its lemma.
pub fn parts(lang: &Language, part: &PartOfSpeech) -> Result<Vec<usize>, String> {
    Ok(cells::ResolvedCells::new(lang, part)?.citation)
}

/// The shape of a part of speech's cells, from its config.
pub fn shape(lang: &Language, part: &PartOfSpeech) -> Result<learn::Shape, String> {
    let resolved = cells::ResolvedCells::new(lang, part)?;
    let cells = &resolved.cells;
    // Each cell's group and feature values, on dimensions shared by name.
    let mut features: Vec<&str> = Vec::new();
    for f in cells.groups.iter().flat_map(|g| &g.features) {
        if !features.contains(&f.name) {
            features.push(f.name);
        }
    }
    let mut coordinates = vec![Vec::new(); cells.total];
    for (gi, g) in cells.groups.iter().enumerate() {
        let group = u16::try_from(gi).map_err(|_| format!("{}: too many groups", part.name))?;
        for cell in g.offset..g.offset + g.len() {
            let values = g.values(cell);
            let value = |name: &str| {
                let v = g.features.iter().zip(&values).find(|(f, _)| f.name == name);
                v.map_or(u16::MAX, |(_, &v)| u16::try_from(v).unwrap_or(u16::MAX))
            };
            let at = std::iter::once(group).chain(features.iter().map(|n| value(n)));
            if let Some(slot) = coordinates.get_mut(cell) {
                *slot = at.collect();
            }
        }
    }
    Ok(learn::Shape {
        coordinates,
        names: print::cell_names(cells)?,
        cells: cells.total,
        lemma_cell: resolved.lemma,
        capitalized: part.capitalized,
        max_words: part.max_words,
        marks: None,
        part: part.name.to_string(),
        parts: resolved.citation,
        closed: part.closed(),
        stated_length: lang.spelling.stated_length,
        inherent: part
            .inherent
            .iter()
            .map(|f| lang.feature(f).map_or(0, |f| f.values.len()))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A word of the main dump (`source` 0) or another edition's, in tenth
    /// `tenth`.
    fn in_tenth(tenth: u64, source: u8) -> extract::Lexeme {
        let key = (0..)
            .map(|i| format!("w{i}"))
            .find(|k| eval::bucket(k) == tenth)
            .unwrap();
        serde_json::from_value(serde_json::json!({
            "lemma": key, "full": key, "key": key, "cells": [[key]],
            "inherent": [], "order": 0, "source": source,
        }))
        .unwrap()
    }

    #[test]
    fn a_split_learns_from_neither_its_test_nor_its_dev_tenth() {
        assert_eq!(Split::new(eval::TEST), Split::FINAL);
        let split = Split::new(eval::DEVELOP);
        for tenth in 0..10 {
            let (main, other) = (in_tenth(tenth, 0), in_tenth(tenth, 1));
            let trains = tenth != split.test && tenth != split.dev;
            assert_eq!(split.trains(&main), trains, "tenth {tenth}");
            assert_eq!(split.trains(&other), trains, "tenth {tenth}");
            assert_eq!(split.test(&main), tenth == split.test);
            assert_eq!(split.dev(&main), tenth == split.dev);
            // Another edition's entry trains but is never scored.
            assert!(!split.test(&other) && !split.dev(&other));
        }
    }

    #[test]
    fn only_the_final_split_looks_at_the_test_tenth() {
        let zero = in_tenth(eval::TEST, 0);
        let data = [extract::PosData {
            lexemes: (0..10).map(|t| in_tenth(t, 0)).collect(),
            ..extract::PosData::default()
        }];
        let keys = |data: &[extract::PosData]| -> Vec<String> {
            (data.iter().flat_map(|d| &d.lexemes))
                .map(|l| l.key.clone())
                .collect()
        };
        assert!(Split::FINAL.visible(&zero) && Split::FINAL.test(&zero));
        assert_eq!(keys(&Split::FINAL.seen(&data)), keys(&data));
        for test in 1..10 {
            let split = Split::new(test);
            assert!(!split.visible(&zero), "{test}");
            let seen = keys(&split.seen(&data));
            assert_eq!(seen.len(), 9, "{test}");
            assert!(!seen.contains(&zero.key), "{test}");
            assert!(split.dev != eval::TEST && split.dev != test, "{test}");
        }
    }

    /// A language of one part of speech, with no lemma cell, spelled so.
    fn one_part(spelling: spec::Spelling) -> Language {
        struct Plain;
        impl spec::Hooks for Plain {}
        Language {
            name: "plain",
            display: "Plain",
            wiktionary: "plain",
            version: "0.0.0",
            description: "",
            features: vec![],
            parts: vec![PartOfSpeech::default()],
            spelling,
            tags: spec::TagPolicy::default(),
            hooks: Box::new(Plain),
            extra: None,
            readme_intro: "",
            nonce: vec![],
            editions: vec![],
        }
    }

    /// A word of its own or a form-of page, with its forms in one cell.
    fn word(full: &str, of: extract::Of, forms: &[&str]) -> extract::Lexeme {
        extract::Lexeme {
            lemma: full.to_string(),
            full: full.to_string(),
            key: full.to_string(),
            cells: vec![forms.iter().map(|f| f.to_string()).collect()],
            inherent: vec![],
            order: 0,
            senses: 0,
            source: 0,
            vulgar: false,
            of,
            editors: extract::Editors::default(),
            links: Vec::new(),
        }
    }

    #[test]
    fn a_held_out_form_of_page_teaches_the_marks_nothing() {
        use extract::Of::{Form, Own};
        let lang = one_part(spec::Spelling {
            vowels: "aeiouā",
            fold: vec![('ā', 'a')],
            ..spec::Spelling::default()
        });
        let script = script::Script::new(&lang.spelling);
        let o = script.orthography();
        // The lemmas teach the rules a short `a`. The page `kos` is a form
        // of `kor`, listed by `zor` too, `nos` of `nor`, listed by `tor`
        // too. `kor`'s and `zor`'s form `kor` and `wor`'s write the root
        // `stala`, the page `nos`'s form `nos` and `vor`'s `glapo`: two
        // words writing it long list it. The page `pas`, a form of `mor`,
        // lists `kos` too, and with `yor` the root `drami`.
        let data = |kor: &str, nos: &str, pas: &str| {
            let mut lexemes: Vec<extract::Lexeme> =
                ["bara", "dama", "gana", "stara", "stana", "stapa", "māre"]
                    .map(|w| word(w, Own, &[w]))
                    .into();
            lexemes.extend([
                word("kor", Own, &["kor", "kos", kor]),
                word("zor", Own, &["zor", "kos", kor]),
                word("kos", Form, &["kos"]),
                word("wor", Own, &["wor", "stālam"]),
                word("nor", Own, &["nor", "nos"]),
                word("tor", Own, &["tor", "nos"]),
                word("nos", Form, &["nos", nos]),
                word("vor", Own, &["vor", "glāpon"]),
                word("mor", Own, &["mor", "pas"]),
                word("pas", Form, &["pas", "kos", pas]),
                word("yor", Own, &["yor", "drāmin"]),
            ]);
            [extract::PosData {
                lexemes,
                ..extract::PosData::default()
            }]
        };
        let model = |kor: &str, nos: &str, pas: &str, keep: &dyn Fn(&extract::Lexeme) -> bool| {
            let m = marks(
                &lang,
                &o,
                &data(kor, nos, pas),
                keep,
                choose::Settings::default(),
            );
            format!("{:?}", m.unwrap().unwrap())
        };
        // Every word kept (as `build` ships): `kor`'s forms and the page
        // `nos`'s teach the roots, as before held-out pages were filtered.
        let all = |_: &extract::Lexeme| true;
        let base = model("stālas", "glāpos", "drāmis", &all);
        assert_ne!(base, model("stalas", "glāpos", "drāmis", &all));
        assert_ne!(base, model("stālas", "glapos", "drāmis", &all));
        assert_ne!(base, model("stālas", "glāpos", "dramis", &all));
        // The page `kos` and the word `nor` held out: `kor`'s and `zor`'s
        // forms spell the scored `kos` and teach nothing, nor do the page
        // `pas`'s, though its word `mor` teaches, and `nos`, whose word is
        // `nor` (not `tor`, listing it later), doesn't vote.
        let held = |l: &extract::Lexeme| l.full != "kos" && l.full != "nor";
        let base = model("stālas", "glāpos", "drāmis", &held);
        assert_eq!(
            base,
            model("stalas", "glāpos", "drāmis", &held),
            "kor taught"
        );
        assert_eq!(
            base,
            model("stālas", "glapos", "drāmis", &held),
            "nos voted"
        );
        assert_eq!(
            base,
            model("stālas", "glāpos", "dramis", &held),
            "pas taught"
        );
    }

    #[test]
    fn a_page_whose_word_is_held_out_teaches_the_rules_nothing() {
        use extract::Of::{Form, Own};
        let lang = one_part(spec::Spelling {
            vowels: "aeiouā",
            fold: vec![('ā', 'a')],
            ..spec::Spelling::default()
        });
        let script = script::Script::new(&lang.spelling);
        let o = script.orthography();
        // The page `nās`, a form of `nor`, is the only lemma writing a mark.
        let mut lexemes: Vec<extract::Lexeme> = ["bara", "dama", "gana", "stara"]
            .map(|w| word(w, Own, &[w]))
            .into();
        lexemes.extend([
            word("nor", Own, &["nor", "nas"]),
            word("nās", Form, &["nās"]),
        ]);
        let mut data = [extract::PosData {
            lexemes,
            ..extract::PosData::default()
        }];
        let model = |keep: &dyn Fn(&extract::Lexeme) -> bool| {
            marks(&lang, &o, &data, keep, choose::Settings::default()).unwrap()
        };
        assert!(model(&|_| true).is_some());
        assert!(model(&|l| l.full != "nor").is_none());
        // `nor`'s table not listing `nās`, the page has no word: with every
        // word kept its lemma still teaches the rules, as before pages were
        // filtered, but not with any word held out.
        if let Some(nor) = data[0].lexemes.iter_mut().find(|l| l.full == "nor") {
            nor.cells = vec![vec!["nor".into(), "nus".into()]];
        }
        let model = |keep: &dyn Fn(&extract::Lexeme) -> bool| {
            marks(&lang, &o, &data, keep, choose::Settings::default()).unwrap()
        };
        assert!(model(&|_| true).is_some());
        assert!(model(&|l| l.full != "nor").is_none());
    }

    #[test]
    fn marks_validates_shape_but_skips_voters_when_nothing_folds() {
        let mut lang = one_part(spec::Spelling::default());
        let data =
            [extract::PosData {
                lexemes: vec![serde_json::from_str(
                r#"{"lemma":"ā","full":"ā","key":"ā","cells":[["ā"]],"inherent":[],"order":0}"#,
            ).unwrap()],
                ..extract::PosData::default()
            }];
        let script = script::Script::new(&lang.spelling);
        let o = script.orthography();
        let result = marks(
            &lang,
            &o,
            &data,
            |_| panic!("must not visit lexemes"),
            choose::Settings::default(),
        );
        assert!(result.unwrap().is_none());
        lang.parts[0].lemma = Some(("missing", vec![]));
        let invalid = marks(
            &lang,
            &o,
            &data,
            |_| panic!("must not visit lexemes"),
            choose::Settings::default(),
        );
        assert!(invalid.unwrap_err().contains("no lemma cell"));
    }
}
