//! Learn a language's inflection grammar from Wiktionary (Kaikki dumps), and
//! write it as a Rust crate.

use std::cell::Cell;
use std::hash::BuildHasher;

/// Hash maps and sets with a fixed hasher of this crate's own ([`Fnv`]): no
/// toolchain changes it, and nothing the trainer writes may depend on the
/// order it fills them in (a test runs under another seed via [`with_seed`]
/// and prints the same crate).
pub type HashMap<K, V> = std::collections::HashMap<K, V, Fixed>;
pub type HashSet<K> = std::collections::HashSet<K, Fixed>;

/// FNV-1a's 64-bit offset basis.
const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

thread_local! {
    /// Where new [`Fixed`] hashers on this thread start: [`OFFSET`], unless
    /// [`with_seed`] overrides it for the duration of a call.
    static SEED: Cell<u64> = const { Cell::new(OFFSET) };
}

/// See [`HashMap`]: snapshots this thread's seed when constructed via
/// [`Default`] so an existing map's hashes never shift if [`with_seed`] runs
/// later or on another thread. [`Fixed::new`] always starts at FNV-1a's
/// offset basis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fixed(u64);

impl Fixed {
    /// A builder starting from FNV-1a's offset basis, regardless of any
    /// active [`with_seed`] scope.
    pub const fn new() -> Fixed {
        Fixed(OFFSET)
    }
}

impl Default for Fixed {
    fn default() -> Fixed {
        Fixed(current_seed())
    }
}

impl BuildHasher for Fixed {
    type Hasher = Fnv;

    fn build_hasher(&self) -> Fnv {
        Fnv(self.0)
    }
}

/// FNV-1a over the bytes hashed, its result mixed (Murmur3's finalizer) so
/// that every bit of it counts.
#[derive(Debug, Clone, Copy)]
pub struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Fnv {
        Fnv(OFFSET)
    }
}

impl std::hash::Hasher for Fnv {
    fn finish(&self) -> u64 {
        let mut h = self.0;
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^ (h >> 33)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

pub(crate) fn current_seed() -> u64 {
    SEED.with(Cell::get)
}

/// Run `f` with every [`HashMap`] and [`HashSet`] made on this thread (and on
/// [`crate::par::map`] worker threads it spawns) starting from `seed`: for the
/// test that the trainer's output doesn't depend on the order its hash maps
/// are filled in. Restores the previous seed on return or unwind.
#[doc(hidden)]
pub fn with_seed<R>(seed: u64, f: impl FnOnce() -> R) -> R {
    struct Restore(u64);
    impl Drop for Restore {
        fn drop(&mut self) {
            SEED.with(|s| s.set(self.0));
        }
    }
    let previous = SEED.with(|s| s.replace(seed));
    let _guard = Restore(previous);
    f()
}

/// The hash a cache is kept under, written to as text or bytes: [`Fnv`] from FNV's
/// own offset basis, whatever a test seeded.
pub(crate) struct Hashing(Fnv);

impl Hashing {
    pub(crate) fn new() -> Hashing {
        Hashing(Fnv(OFFSET))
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

pub mod baseline;
pub mod bits;
pub mod ceiling;
pub mod cells;
pub mod choose;
pub mod eval;
pub mod extract;
pub mod kaikki;
pub mod laws;
pub mod learn;
pub mod length;
pub mod marks;
pub mod measure;
pub mod par;
pub(crate) mod phrase;
pub mod pipeline;
pub mod print;
pub mod relations;
pub mod report;
pub mod saved;
pub mod script;
pub mod skeleton;
pub mod spec;
pub mod stage;
pub mod stems;
pub mod trace;

use spec::{Language, PartOfSpeech};
use std::collections::BTreeSet;

/// The language's marks model (see [`marks`]), from the words of every
/// part of speech `keep` keeps (those trained on): the rules from their
/// lemmas, the roots from every form of theirs. A form-of page (Latin
/// `abditus`, a participle of `abdō`) votes on the roots with the word
/// whose table lists its headword, if `keep` keeps both: else a held-out
/// word's forms would teach the roots it is scored with. Without such a
/// word it doesn't vote.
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
    // The words, numbered across the parts of speech.
    let words: Vec<(usize, &str, Option<usize>, &extract::Lexeme)> = (lang.parts.iter())
        .zip(data)
        .zip(&lemmas)
        .flat_map(|((part, d), &cell)| d.lexemes.iter().map(move |l| (part.name, cell, l)))
        .enumerate()
        .map(|(i, (part, cell, l))| (i, part, cell, l))
        .collect();
    // Each form-of page's word: the first whose table lists its headword
    // as a form (not as its own lemma: the noun `nexus` is no form of the
    // participle's).
    let mut owners: HashMap<String, Option<usize>> = (words.iter())
        .filter(|w| w.3.of == Of::Form)
        .map(|w| (orthography.key(&read(&w.3.full)), None))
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
    for &(i, part, cell, l) in words.iter().filter(|w| keep(w.3)) {
        let letters = learn::spelled(orthography, cell, l);
        let key = orthography.key(&letters);
        let owner = match l.of {
            Of::Form => owners
                .get(&orthography.key(&read(&l.full)))
                .copied()
                .flatten()
                .filter(|&o| words.get(o).is_some_and(|w| keep(w.3))),
            _ => Some(i),
        };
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
/// language's marks model (see [`marks`]) learned from the same words. With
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
    let words: Vec<extract::Lexeme> = (own.iter().filter(|l| keep(l)))
        .chain(teachers(lang, part, data, &keep))
        .cloned()
        .collect();
    let shape = learn::Shape {
        marks: marks.map(|m| m.of(part.name)),
        ..shape(lang, part)?
    };
    Ok(learn::learn(orthography, &shape, &words, settings))
}

/// The cells of a part of speech's principal parts after its lemma.
pub fn parts(lang: &Language, part: &PartOfSpeech) -> Result<Vec<usize>, String> {
    let cells = cells::Cells::new(lang, part)?;
    part.citation
        .iter()
        .map(|(g, v)| {
            cells
                .find(g, v)
                .ok_or(format!("{}: no principal part cell {g} {v:?}", part.name))
        })
        .collect()
}

/// The shape of a part of speech's cells, from its config.
pub fn shape(lang: &Language, part: &PartOfSpeech) -> Result<learn::Shape, String> {
    let cells = cells::Cells::new(lang, part)?;
    let lemma_cell = part
        .lemma
        .as_ref()
        .map(|(g, v)| {
            let cell = cells.find(g, v);
            cell.ok_or(format!("{}: no lemma cell {g} {v:?}", part.name))
        })
        .transpose()?;
    // Each cell's group and feature values, on dimensions shared by name.
    let mut features: Vec<&str> = Vec::new();
    for f in cells.groups.iter().flat_map(|g| &g.features) {
        if !features.contains(&f.name) {
            features.push(f.name);
        }
    }
    let mut coordinates = vec![Vec::new(); cells.total];
    for (group, g) in (0u16..).zip(&cells.groups) {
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
        names: print::cell_names(&cells),
        cells: cells.total,
        lemma_cell,
        capitalized: part.capitalized,
        max_words: part.max_words,
        marks: None,
        part: part.name.to_string(),
        parts: parts(lang, part)?,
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

    #[test]
    fn marks_validates_shape_but_skips_voters_when_nothing_folds() {
        struct Plain;
        impl spec::Hooks for Plain {}
        let mut lang = Language {
            name: "plain",
            display: "Plain",
            wiktionary: "plain",
            version: "0.0.0",
            description: "",
            features: vec![],
            parts: vec![PartOfSpeech::default()],
            spelling: spec::Spelling::default(),
            tags: spec::TagPolicy::default(),
            hooks: Box::new(Plain),
            extra: None,
            readme_intro: "",
            nonce: vec![],
            editions: vec![],
        };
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

    #[test]
    fn with_seed_is_scoped_and_never_corrupts_live_maps() {
        let mut outer: HashMap<&str, u32> = HashMap::default();
        for (i, k) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
            outer.insert(k, i as u32);
        }
        let alt = 0x9e37_79b9_7f4a_7c15;
        let inner_seed = alt ^ 0xff;
        let inner = with_seed(alt, || {
            // Existing map keeps its original seed.
            for (i, k) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
                assert_eq!(outer.get(k), Some(&(i as u32)));
            }
            // A fresh default map inside `with_seed` captures `alt` and hashes from it.
            let mut m: HashMap<&str, u32> = HashMap::default();
            assert_eq!(m.hasher(), &Fixed(alt));
            assert_eq!(m.hasher().build_hasher().0, alt);
            assert_ne!(m.hasher(), &Fixed::new());
            m.insert("k", 7);
            // A plain thread spawned while `with_seed` is active keeps `OFFSET`.
            let plain = std::thread::spawn(|| *HashMap::<&str, u32>::default().hasher())
                .join()
                .expect("plain thread");
            assert_eq!(plain, Fixed::new());
            // Worker threads spawned by `par::map` inherit `alt`.
            let workers =
                crate::par::map(&[0, 1, 2, 3], |_| *HashMap::<u8, u8>::default().hasher());
            assert_eq!(workers, vec![Fixed(alt); 4]);
            // Nested `with_seed` restores the outer seed on both return and unwind.
            with_seed(inner_seed, || {
                assert_eq!(HashMap::<u8, u8>::default().hasher(), &Fixed(inner_seed));
            });
            assert_eq!(current_seed(), alt);
            assert!(
                std::panic::catch_unwind(|| {
                    with_seed(inner_seed, || panic!("unwind"));
                })
                .is_err()
            );
            assert_eq!(current_seed(), alt);
            m
        });
        assert_eq!(current_seed(), OFFSET);
        // The map built under `alt` still resolves its keys after return.
        assert_eq!(inner.hasher(), &Fixed(alt));
        assert_eq!(inner.get("k"), Some(&7));
    }
}
