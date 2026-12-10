//! Word families, and the sealed share of them (see
//! `rewrite/sealed-families.md`): every key a language's entries have, or
//! their links name, joined with the keys of the same word's other forms
//! and spellings, all in the language's own key space (see
//! [`crate::extract::key`]). A sealed family is held out whole: no command
//! learns from, scores on or shows an entry with one of its keys.

use crate::extract::{self, Header, Lexeme, Of, PosData};
use crate::spec::Language;
use crate::{HashMap, HashSet, Hashing};
use flexion::Orthography;
use std::fmt::Write as _;

/// What [`families`] found.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// Entries, of every part of speech.
    pub entries: usize,
    /// Keys: the entries', the link-only pages' (see
    /// [`extract::Page`]) and those their links name.
    pub keys: usize,
    pub families: usize,
    /// Families of more than one key.
    pub joined: usize,
    /// The keys of the largest family.
    pub largest: usize,
}

/// A language's word families.
#[derive(Debug, Clone, Default)]
pub struct Families<'d> {
    /// Each key's family: its smallest key.
    pub family: HashMap<&'d str, &'d str>,
    pub counts: Counts,
}

/// A union-find over keys, each numbered as first met.
#[derive(Default)]
struct Joined<'d> {
    ids: HashMap<&'d str, usize>,
    keys: Vec<&'d str>,
    parent: Vec<usize>,
}

impl<'d> Joined<'d> {
    fn id(&mut self, key: &'d str) -> usize {
        let next = self.keys.len();
        let id = *self.ids.entry(key).or_insert(next);
        if id == next {
            self.keys.push(key);
            self.parent.push(id);
        }
        id
    }

    fn find(&mut self, mut x: usize) -> usize {
        loop {
            let up = self.parent.get(x).copied().unwrap_or(x);
            if up == x {
                return x;
            }
            let above = self.parent.get(up).copied().unwrap_or(up);
            if let Some(p) = self.parent.get_mut(x) {
                *p = above;
            }
            x = above;
        }
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if let Some(p) = self.parent.get_mut(a.max(b)) {
            *p = a.min(b);
        }
    }
}

/// `lang`'s word families over `data` (all its parts of speech, its entries
/// and its link-only pages): a union-find on keys joining entries with the
/// same key, an entry or page with each key its links name (see
/// [`Lexeme::links`]), and a page with every entry whose table lists the
/// page's key in a cell other than its lemma's (keyed as extraction keys a
/// headword, see [`extract::key`]). A page is a form-of or alt-of entry, any
/// entry with links, a link-only page, or a key a link names that has no
/// entry or page of its own.
pub fn families<'d>(
    lang: &Language,
    orthography: &Orthography<'_>,
    data: &'d [PosData],
) -> Result<Families<'d>, String> {
    let lemmas: Vec<Option<usize>> = (lang.parts.iter())
        .map(|p| Ok(crate::cells::ResolvedCells::new(lang, p)?.lemma))
        .collect::<Result<_, String>>()?;
    let lexemes: Vec<(Option<usize>, &Lexeme)> = (lemmas.iter().zip(data))
        .flat_map(|(&cell, d)| d.lexemes.iter().map(move |l| (cell, l)))
        .collect();
    // Every key with its links: the entries', then the link-only pages'.
    let linked: Vec<(&'d str, &'d [String])> = (lexemes.iter())
        .map(|&(_, l)| (l.key.as_str(), l.links.as_slice()))
        .chain((data.iter().flat_map(|d| &d.pages)).map(|p| (p.key.as_str(), p.links.as_slice())))
        .collect();
    let mut joined = Joined::default();
    for &(key, links) in &linked {
        let own = joined.id(key);
        for target in links {
            let t = joined.id(target);
            joined.join(own, t);
        }
    }
    let own: HashSet<&str> = linked.iter().map(|&(key, _)| key).collect();
    let pages: HashSet<&str> = (lexemes.iter())
        .filter(|(_, l)| l.of != Of::Own)
        .map(|&(_, l)| l.key.as_str())
        .chain(
            (linked.iter())
                .filter(|(_, links)| !links.is_empty())
                .map(|&(key, _)| key),
        )
        .chain(
            (linked.iter())
                .flat_map(|(_, links)| links.iter().map(String::as_str))
                .filter(|t| !own.contains(t)),
        )
        .collect();
    if !pages.is_empty() {
        for (cell, l) in &lexemes {
            let forms = (l.cells.iter().enumerate()).filter(|&(c, _)| Some(c) != *cell);
            for f in forms.flat_map(|(_, fs)| fs) {
                let key = extract::key(orthography, f);
                if let Some(&page) = pages.get(key.as_str()) {
                    let (own, page) = (joined.id(&l.key), joined.id(page));
                    joined.join(own, page);
                }
            }
        }
    }
    // Each family's smallest key, by its root.
    let roots: Vec<usize> = (0..joined.keys.len()).map(|k| joined.find(k)).collect();
    let mut smallest: HashMap<usize, &'d str> = HashMap::default();
    let mut sizes: HashMap<usize, usize> = HashMap::default();
    for (&root, &key) in roots.iter().zip(&joined.keys) {
        let s = smallest.entry(root).or_insert(key);
        *s = (*s).min(key);
        *sizes.entry(root).or_default() += 1;
    }
    let family = (roots.iter().zip(&joined.keys))
        .filter_map(|(root, &key)| Some((key, *smallest.get(root)?)))
        .collect();
    Ok(Families {
        family,
        counts: Counts {
            entries: lexemes.len(),
            keys: joined.keys.len(),
            families: sizes.len(),
            joined: sizes.values().filter(|&&n| n > 1).count(),
            largest: sizes.values().copied().max().unwrap_or(0),
        },
    })
}

/// The sorted keys of every member of every family of `families` sealed for
/// `language`: those whose hash of `salt`, `language` and the family (its
/// smallest key) falls in `share` (of 1) of the hashes.
pub fn sealed_keys(
    families: &Families<'_>,
    salt: &[u8],
    language: &str,
    share: f64,
) -> Vec<String> {
    let mut sealed: HashMap<&str, bool> = HashMap::default();
    let mut keys: Vec<String> = (families.family.iter())
        .filter(|&(_, &family)| {
            *sealed.entry(family).or_insert_with(|| {
                let mut hash = Hashing::new();
                // Writing to a hash never fails.
                let _ = std::io::Write::write_all(&mut hash, salt);
                let _ = write!(hash, "\u{1f}{language}\u{1f}{family}");
                #[allow(clippy::cast_precision_loss)]
                let drawn = hash.finish() as f64 / 18_446_744_073_709_551_616.0;
                drawn < share
            })
        })
        .map(|(key, _)| (*key).to_string())
        .collect();
    keys.sort_unstable();
    keys
}

/// The bytes of a sealed list of `keys`, one a line.
pub fn list(keys: &[String]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for k in keys {
        bytes.extend_from_slice(k.as_bytes());
        bytes.push(b'\n');
    }
    bytes
}

/// A hash of `bytes` (the crate's `Hashing`), in hex.
pub fn digest(bytes: &[u8]) -> String {
    let mut hash = Hashing::new();
    let _ = std::io::Write::write_all(&mut hash, bytes);
    format!("{:016x}", hash.finish())
}

/// A hash of what made an extract (see [`Header`]): the extraction's code
/// and config ([`Header::made_by`]) and the dumps it read, in hex. Families
/// are made from both: either changed, the keys may be others.
pub fn made_from(header: &Header) -> String {
    let mut hash = Hashing::new();
    let _ = write!(hash, "{}\u{1e}", header.made_by);
    for (name, bytes, digest) in &header.dumps {
        let _ = write!(hash, "{name}\u{1f}{bytes}\u{1f}{digest}\u{1e}");
    }
    format!("{:016x}", hash.finish())
}

/// A language's line of the pins: its list's hash, the hash of what made
/// the extract its families were made from (see [`made_from`]), and the
/// list's file name.
pub fn pin_line(language: &str, list: &[u8], header: &Header) -> String {
    format!("{} {} {language}.txt", digest(list), made_from(header))
}

/// What a language's sealed list must be (see [`pin_line`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub list: String,
    /// See [`made_from`].
    pub made_from: String,
    /// The whole line.
    pub line: String,
}

/// The pin `pins` has for `language`, if any. Blank lines and lines from `#`
/// are skipped; a line of the language's of another shape is an error.
pub fn pin(pins: &str, language: &str) -> Result<Option<Pin>, String> {
    let file = format!("{language}.txt");
    let line = (pins.lines().map(str::trim))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .find(|l| l.split_whitespace().last() == Some(file.as_str()));
    let Some(line) = line else {
        return Ok(None);
    };
    match line.split_whitespace().collect::<Vec<_>>().as_slice() {
        [list, made_from, _] => Ok(Some(Pin {
            list: (*list).to_string(),
            made_from: (*made_from).to_string(),
            line: format!("{list} {made_from} {file}"),
        })),
        _ => Err(format!(
            "the pin of {file} is not `<list hash> <extract hash> {file}`"
        )),
    }
}

/// A language's sealed list, read and checked against its pin.
#[derive(Debug, Clone)]
pub struct Sealed {
    pub keys: HashSet<String>,
    /// Its pin's line: what a build learned without it is kept under (see
    /// [`crate::saved::key`]).
    pub pin: String,
    /// What made the extract it was made from (see [`made_from`]).
    made_from: String,
}

impl Sealed {
    /// The list of `bytes`, which must have the hash `pin` pins.
    pub fn read(bytes: &[u8], pin: &Pin) -> Result<Sealed, String> {
        let digest = digest(bytes);
        if digest != pin.list {
            return Err(format!(
                "the sealed list's hash is {digest}, not the pinned {}",
                pin.list
            ));
        }
        let text = std::str::from_utf8(bytes).map_err(|e| {
            format!(
                "the sealed list is not UTF-8 after byte {}",
                e.valid_up_to()
            )
        })?;
        Ok(Sealed {
            keys: (text.lines())
                .filter(|k| !k.is_empty())
                .map(str::to_string)
                .collect(),
            pin: pin.line.clone(),
            made_from: pin.made_from.clone(),
        })
    }

    /// `data`, an extract headed `header`, split into the entries no sealed
    /// key is the key of and those it is, part by part; its link-only pages
    /// go. An extract made by other extraction code, config or dumps than
    /// the list's is refused.
    pub fn split(
        &self,
        header: &Header,
        data: Vec<PosData>,
    ) -> Result<(Vec<PosData>, Vec<PosData>), String> {
        let made_from = made_from(header);
        if made_from != self.made_from {
            return Err(format!(
                "the extract was made by other extraction code, config or dumps ({made_from}) \
                 than the sealed list's ({}): run `cargo xtask seal` again",
                self.made_from
            ));
        }
        Ok(data
            .into_iter()
            .map(|mut d| {
                let (sealed, kept): (Vec<Lexeme>, Vec<Lexeme>) = std::mem::take(&mut d.lexemes)
                    .into_iter()
                    .partition(|l| self.keys.contains(&l.key));
                d.lexemes = kept;
                d.pages = Vec::new();
                let sealed = PosData {
                    lexemes: sealed,
                    ..PosData::default()
                };
                (d, sealed)
            })
            .unzip())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{PartOfSpeech, Spelling};

    struct Plain;
    impl crate::spec::Hooks for Plain {}

    fn plain() -> Language {
        Language {
            name: "plain",
            display: "Plain",
            wiktionary: "plain",
            version: "0.0.0",
            description: "",
            features: vec![],
            parts: vec![PartOfSpeech::default()],
            spelling: Spelling::default(),
            tags: crate::spec::TagPolicy::default(),
            hooks: Box::new(Plain),
            extra: None,
            readme_intro: "",
            nonce: vec![],
            editions: vec![],
        }
    }

    fn word(key: &str, of: Of, forms: &[&str], links: &[&str]) -> Lexeme {
        Lexeme {
            lemma: key.to_string(),
            full: key.to_string(),
            key: key.to_string(),
            cells: vec![forms.iter().map(|f| f.to_string()).collect()],
            inherent: vec![],
            order: 0,
            senses: 1,
            source: 0,
            vulgar: false,
            of,
            editors: Default::default(),
            links: links.iter().map(|l| l.to_string()).collect(),
        }
    }

    fn data(lexemes: Vec<Lexeme>) -> Vec<PosData> {
        vec![PosData {
            lexemes,
            ..PosData::default()
        }]
    }

    /// The family of each key of `data`.
    fn family_of(data: &[PosData]) -> (HashMap<String, String>, Counts) {
        let lang = plain();
        let script = crate::script::Script::new(&lang.spelling);
        let f = families(&lang, &script.orthography(), data).unwrap();
        let of = (f.family.iter())
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        (of, f.counts)
    }

    #[test]
    fn entries_join_by_key_link_and_a_page_s_place_in_a_table() {
        use Of::{Form, Own};
        let d = data(vec![
            // Two entries of one key.
            word("bank", Own, &["banks"], &[]),
            word("bank", Own, &["banked"], &[]),
            // A link, to a key no entry has too.
            word("went", Own, &["went"], &["go"]),
            word("go", Own, &["goes"], &["gone"]),
            // A form-of page listed in a table; a word of its own listed in
            // one is a homograph, not joined.
            word("sang", Form, &["sangs"], &[]),
            word("sing", Own, &["sings", "sang", "rose"], &[]),
            word("rose", Own, &["roses"], &[]),
        ]);
        let (of, counts) = family_of(&d);
        let family = |k: &str| of.get(k).cloned().unwrap();
        assert_eq!(family("bank"), "bank");
        assert_eq!(
            [family("went"), family("go"), family("gone")],
            ["go", "go", "go"]
        );
        assert_eq!(family("sing"), "sang");
        assert_eq!(family("rose"), "rose");
        assert_eq!(
            counts,
            Counts {
                entries: 7,
                keys: 7,
                families: 4,
                joined: 2,
                largest: 3,
            }
        );
    }

    #[test]
    fn an_abbreviation_s_link_and_a_word_s_link_to_a_phrase_are_not_followed() {
        let lang = plain();
        let script = crate::script::Script::new(&lang.spelling);
        let o = script.orthography();
        let entry = |json: serde_json::Value| -> crate::kaikki::Entry {
            serde_json::from_value(json).unwrap()
        };
        let bbc = entry(serde_json::json!({
            "word": "bbc",
            "senses": [
                {"tags": ["initialism"], "form_of": [{"word": "broadcaster"}]},
                {"tags": ["abbreviation"], "alt_of": [{"word": "beeb"}]},
                {"alt_of": ["bbcs"]},
            ],
        }));
        assert_eq!(crate::extract::links(&o, &bbc, "bbc"), ["bbcs"]);
        let gave = entry(serde_json::json!({
            "word": "gave",
            "form_of": [{"word": "give"}, {"word": "give up"}, {"word": "gave"}],
        }));
        assert_eq!(crate::extract::links(&o, &gave, "gave"), ["give"]);
        let gave_up = entry(serde_json::json!({
            "word": "gave up",
            "senses": [{"form_of": [{"word": "give up"}, 7]}],
        }));
        assert_eq!(crate::extract::links(&o, &gave_up, "gave up"), ["give up"]);
    }

    #[test]
    fn a_sealed_family_is_sealed_whole_and_the_same_every_time() {
        let words: Vec<Lexeme> = (0..200)
            .map(|i| word(&format!("w{i}"), Of::Own, &["x"], &[&format!("v{i}")]))
            .collect();
        let d = data(words);
        let lang = plain();
        let script = crate::script::Script::new(&lang.spelling);
        let f = families(&lang, &script.orthography(), &d).unwrap();
        let sealed = sealed_keys(&f, b"salt", "plain", 0.25);
        assert_eq!(sealed, sealed_keys(&f, b"salt", "plain", 0.25));
        assert_ne!(sealed, sealed_keys(&f, b"other", "plain", 0.25));
        let sealed: HashSet<&str> = sealed.iter().map(String::as_str).collect();
        for i in 0..200 {
            let (w, v) = (format!("w{i}"), format!("v{i}"));
            assert_eq!(
                sealed.contains(w.as_str()),
                sealed.contains(v.as_str()),
                "{i}"
            );
        }
        // About a quarter of 200 families, two keys each.
        assert!((50..150).contains(&sealed.len()), "{}", sealed.len());
        assert_eq!(sealed.len() % 2, 0);
    }

    fn header(dump: &str) -> Header {
        Header {
            made_by: 1,
            dumps: vec![(dump.to_string(), 3, "0123456789abcdef".to_string())],
        }
    }

    #[test]
    fn a_list_is_used_only_with_its_pinned_hash_and_dumps() {
        let bytes = list(&["ev".to_string(), "kedi".to_string()]);
        assert_eq!(bytes, b"ev\nkedi\n");
        let line = pin_line("turkish", &bytes, &header("Turkish.jsonl"));
        let pins = format!("# pins\n\n{line}\n");
        let pinned = pin(&pins, "turkish").unwrap().unwrap();
        assert_eq!(pin(&pins, "czech"), Ok(None));
        assert!(pin("1 turkish.txt", "turkish").is_err());
        // Another list: refused.
        assert!(Sealed::read(b"ev\n", &pinned).is_err());
        let sealed = Sealed::read(&bytes, &pinned).unwrap();
        let d = data(vec![
            word("kedi", Of::Own, &["kediler"], &[]),
            word("ev", Of::Own, &["evler"], &[]),
            word("göz", Of::Own, &["gözler"], &[]),
            word("kedi", Of::Form, &["kediye"], &[]),
        ]);
        // An extract of other dumps, or of the same by other extraction
        // code or config: refused, saying how to make a list again.
        let other_code = Header {
            made_by: 2,
            ..header("Turkish.jsonl")
        };
        for other in [header("Other.jsonl"), other_code] {
            let refused = sealed.split(&other, d.clone()).unwrap_err();
            assert!(refused.contains("xtask seal"), "{refused}");
        }
        let (kept, out) = sealed.split(&header("Turkish.jsonl"), d).unwrap();
        let keys = |d: &[PosData]| -> Vec<String> {
            (d.iter().flat_map(|d| &d.lexemes))
                .map(|l| l.key.clone())
                .collect()
        };
        assert_eq!(keys(&kept), ["göz"]);
        assert_eq!(keys(&out), ["kedi", "ev", "kedi"]);
    }
}
