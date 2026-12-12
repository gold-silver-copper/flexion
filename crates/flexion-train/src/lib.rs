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

pub mod bundle;
pub mod cells;
pub mod corpus;
pub mod extract;
pub mod families;
pub mod kaikki;
pub mod pipeline;
pub mod print;
pub mod report;
pub mod saved;
pub mod spec;

use spec::{Language, PartOfSpeech};
use std::collections::BTreeSet;

/// The language's marks model (see [`mod@marks`]), from the words `teach`
/// gives, of every part of speech: the rules from their lemmas, the roots
/// from every form of theirs. A form-of page (Latin `abditus`, a participle
/// of `abdō`) votes on the roots with the word whose table first lists its
/// headword (its family's, so taught with it); without one it doesn't vote,
/// and its lemma teaches the rules only.
pub fn marks(
    lang: &Language,
    orthography: &flexion::Orthography<'_>,
    teach: &corpus::Teach<'_>,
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
        .zip(teach.parts())
        .zip(&lemmas)
        .flat_map(|((part, d), &cell)| d.iter().map(move |&l| (part.name, cell, l)))
        .enumerate()
        .map(|(i, (part, cell, l))| (i, part, cell, l))
        .collect();
    // Each form-of page's word: the first whose table lists its headword as
    // a form (not as its own lemma: the noun `nexus` is no form of the
    // participle's).
    let mut owners: HashMap<String, Option<usize>> = (words.iter())
        .filter(|w| w.3.of == Of::Form)
        .map(|w| (page(w.3), None))
        .collect();
    for &(i, _, cell, l) in words.iter().filter(|w| w.3.of != Of::Form) {
        let forms = (l.cells.iter().enumerate()).filter(|&(c, _)| Some(c) != cell);
        for f in forms.flat_map(|(_, fs)| fs) {
            if let Some(owner @ None) = owners.get_mut(&orthography.key(&read(f))) {
                *owner = Some(i);
            }
        }
    }
    let mut seen = HashSet::default();
    let mut spelled: Vec<(String, String, &str)> = Vec::new();
    let mut voters: Vec<marks::Voter<'_>> = Vec::new();
    for &(i, part, cell, l) in &words {
        let owner = match l.of {
            Of::Form => owners.get(&page(l)).copied().flatten(),
            _ => Some(i),
        };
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

/// Sorted, deduplicated training keys of other parts of speech (`Of::Own`
/// entries only, excluding `part` and `part.learns_from`) from `teach`, for
/// [`flexion::CueKind::Relatives`].
pub fn relatives(lang: &Language, part: &PartOfSpeech, teach: &corpus::Teach<'_>) -> Vec<String> {
    let mut keys: Vec<String> = lang
        .parts
        .iter()
        .zip(teach.parts())
        .filter(|(other, _)| other.name != part.name && Some(other.name) != part.learns_from)
        .flat_map(|(_, lexemes)| lexemes.iter())
        .filter(|l| l.of == extract::Of::Own && !l.key.is_empty())
        .map(|l| l.key.clone())
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys
}

/// `part`'s grammar learned from the words `teach` gives, its own and those
/// of the part it learns from, with `marks`, the language's marks model
/// (see [`fn@marks`]) learned from the same words. With every word, the
/// grammar `build` ships, but for its fitted sharpness.
pub fn learn_part<'s>(
    lang: &Language,
    part: &PartOfSpeech,
    teach: &corpus::Teach<'_>,
    orthography: flexion::Orthography<'s>,
    marks: Option<&marks::LanguageMarks>,
    settings: choose::Settings,
) -> Result<learn::Learned<'s>, String> {
    let words = extract::to_entries(teach.part(lang, part));
    learn_entries(lang, part, teach, orthography, marks, settings, &words)
}

fn learn_entries<'s>(
    lang: &Language,
    part: &PartOfSpeech,
    teach: &corpus::Teach<'_>,
    orthography: flexion::Orthography<'s>,
    marks: Option<&marks::LanguageMarks>,
    settings: choose::Settings,
    words: &[Entry],
) -> Result<learn::Learned<'s>, String> {
    let shape = learn::Shape {
        marks: marks.map(|m| m.of(part.name)),
        relatives: relatives(lang, part, teach),
        ..shape(lang, part)?
    };
    learn::learn(orthography, &shape, words, settings)
        .map_err(|e| format!("{} {}: {e}", lang.name, part.name))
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
        relatives: Vec::new(),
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
    fn a_form_of_page_votes_on_the_roots_with_its_word() {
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
        // lists `kos` too, and with `yor` the root `drami`. Where `nor` writes
        // `glapo` short, it and its page write it both ways and don't vote:
        // `vor` and `hor` decide it (with `tor`, the last lister, `nor` would).
        let data = |kor: &str, nos: &str, pas: &str, nor: &str| {
            let mut lexemes: Vec<extract::Lexeme> =
                ["bara", "dama", "gana", "stara", "stana", "stapa", "māre"]
                    .map(|w| word(w, Own, &[w]))
                    .into();
            lexemes.extend([
                word("kor", Own, &["kor", "kos", kor]),
                word("zor", Own, &["zor", "kos", kor]),
                word("kos", Form, &["kos"]),
                word("wor", Own, &["wor", "stālam"]),
                word("nor", Own, &["nor", "nos", nor]),
                word("tor", Own, &["tor", "nos"]),
                word("nos", Form, &["nos", nos]),
                word("vor", Own, &["vor", "glāpon"]),
                word("mor", Own, &["mor", "pas"]),
                word("pas", Form, &["pas", "kos", pas]),
                word("yor", Own, &["yor", "drāmin"]),
            ]);
            if nor != "nor" {
                lexemes.push(word("hor", Own, &["hor", "glāpos"]));
            }
            [extract::PosData {
                lexemes,
                ..extract::PosData::default()
            }]
        };
        let model = |kor: &str, nos: &str, pas: &str, nor: &str| {
            let data = data(kor, nos, pas, nor);
            let corpus = corpus::Corpus::new(&lang, &data).unwrap();
            let m = marks(
                &lang,
                &o,
                &corpus.all(eval::TEST),
                choose::Settings::default(),
            );
            format!("{:?}", m.unwrap().unwrap())
        };
        // `kor`'s forms and the page `nos`'s teach the roots, and `pas`'s
        // with its word `mor`.
        let base = model("stālas", "glāpos", "drāmis", "nor");
        assert_ne!(base, model("stalas", "glāpos", "drāmis", "nor"));
        assert_ne!(base, model("stālas", "glapos", "drāmis", "nor"));
        assert_ne!(base, model("stālas", "glāpos", "dramis", "nor"));
        let root = "(\"glapo\", 'ā')";
        assert!(base.contains(root), "{base}");
        let conflicting = model("stālas", "glāpos", "drāmis", "glapos");
        assert!(conflicting.contains(root), "{conflicting}");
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
        let corpus = corpus::Corpus::new(&lang, &data).unwrap();
        let result = marks(
            &lang,
            &o,
            &corpus.all(eval::TEST),
            choose::Settings::default(),
        );
        assert!(result.unwrap().is_none());
        lang.parts[0].lemma = Some(("missing", vec![]));
        let invalid = marks(
            &lang,
            &o,
            &corpus.all(eval::TEST),
            choose::Settings::default(),
        );
        assert!(invalid.unwrap_err().contains("no lemma cell"));
    }

    #[test]
    fn relatives_are_fold_disjoint_and_exclude_own_pos_and_form_of() {
        use extract::Of::{Form, Own, Spelling};
        let mut lang = one_part(spec::Spelling::default());
        lang.parts[0].name = "verb";
        lang.parts.push(PartOfSpeech {
            name: "noun",
            ..PartOfSpeech::default()
        });
        let verbs: Vec<extract::Lexeme> = (0..100)
            .map(|i| word(&format!("v{i}o"), Own, &[&format!("v{i}o")]))
            .collect();
        let mut nouns: Vec<extract::Lexeme> = (0..100)
            .map(|i| word(&format!("n{i}atio"), Own, &[&format!("n{i}atio")]))
            .collect();
        // A form-of noun entry must never appear in `relatives`.
        nouns.push(word("formofatio", Form, &["formofatio"]));
        // Nor an alternative spelling's, here one in a teaching tenth.
        let taught = |t: u64| t != 2 && t != corpus::dev_of(2) && t != eval::TEST;
        let respelt = (0..100)
            .map(|i| format!("alt{i}atio"))
            .find(|key| taught(eval::bucket(key)))
            .unwrap();
        nouns.push(word(&respelt, Spelling, &[&respelt]));
        let data = [
            extract::PosData {
                lexemes: verbs,
                ..extract::PosData::default()
            },
            extract::PosData {
                lexemes: nouns,
                ..extract::PosData::default()
            },
        ];
        let corpus = corpus::Corpus::new(&lang, &data).unwrap();
        let views = corpus.split(2).unwrap();
        let rels: HashSet<String> = relatives(&lang, &lang.parts[0], views.train())
            .into_iter()
            .collect();
        assert!(!rels.is_empty());
        assert!(!rels.contains("formofatio"));
        let train = views.train().own(1);
        assert!(train.iter().any(|l| l.key == respelt && l.of == Spelling));
        assert!(!rels.contains(&respelt));
        // Own-POS keys never enter `relatives`.
        for l in &data[0].lexemes {
            assert!(!rels.contains(&l.key), "own-POS leak: {}", l.key);
        }
        // Held-out fold-2, dev, and tenth-0 keys never enter `relatives`.
        for l in &data[1].lexemes {
            let t = corpus.tenth(l);
            if t == 2 || t == corpus::dev_of(2) || t == eval::TEST {
                assert!(!rels.contains(&l.key), "fold leak (tenth {t}): {}", l.key);
            }
        }
    }
}
