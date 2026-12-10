//! Reading a dump into lexemes: for each Wiktionary entry of a configured part
//! of speech, its plain forms per cell in listing order, its inherent
//! features, and its training weight.

use crate::cells::Cells;
use crate::kaikki::{self, Entry};
use crate::spec::{FormSource, Language, PartOfSpeech};
use flexion::Orthography;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

/// The longest lemma or form read, in bytes (see the format's edit record).
const MAX_WORD: usize = 255;

/// One Wiktionary entry, reduced to what the learner needs.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Lexeme {
    /// The headword, case-folded when the language folds case.
    pub lemma: String,
    /// The headword written in full, as the dictionary writes it (with stress,
    /// macrons, ё): the table's lemma cell, else the headword.
    pub full: String,
    /// The lookup key: `full`'s letters, without stress marks.
    pub key: String,
    /// Attested forms per cell, as written, in listing order.
    pub cells: Vec<Vec<String>>,
    /// One value index per inherent feature (`u8::MAX` if unknown).
    pub inherent: Vec<u8>,
    /// Position in the dump, which orders homographs the way Wiktionary does.
    pub order: usize,
    /// How many senses the entry has: common words have many.
    #[serde(default)]
    pub senses: u16,
    /// Where the entry comes from: 0 for the main dump, `i + 1` for the
    /// language's edition `i`, then `editions + i + 1` for its custom
    /// source `i`.
    #[serde(default)]
    pub source: u8,
    /// A sense of it is vulgar or offensive: not a word to name a paradigm
    /// after.
    #[serde(default)]
    pub vulgar: bool,
    /// What the entry is: a word of its own, or another word's form or
    /// spelling (for scoring them apart).
    #[serde(default)]
    pub of: Of,
    /// The dictionary editors' own analysis of the word. **For scoring
    /// only**: the learner never reads it (the grammar must find classes,
    /// stems and features itself); `xtask` compares what was learned with it.
    #[serde(default, skip_serializing_if = "Editors::is_empty")]
    pub editors: Editors,
    /// The keys of the words the entry's `form_of` and `alt_of` links name
    /// (see [`links`]), sorted, its own aside: what joins it into a word
    /// family (see [`crate::families`]). The learner never reads them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
}

impl Lexeme {
    /// Convert this Wiktionary lexeme into a dataset-neutral [`crate::Entry`]
    /// for the learner and evaluator (dropping Wiktionary-only metadata).
    pub fn to_entry(&self) -> crate::Entry {
        crate::Entry {
            lemma: self.lemma.clone(),
            full: self.full.clone(),
            key: self.key.clone(),
            cells: self.cells.clone(),
            inherent: self.inherent.clone(),
            order: self.order,
            weight: self.senses,
            source: self.source,
            nameable: !self.vulgar,
        }
    }
}

/// Convert a sequence of Wiktionary lexemes into dataset-neutral entries.
pub fn to_entries<'a>(lexemes: impl IntoIterator<Item = &'a Lexeme>) -> Vec<crate::Entry> {
    lexemes.into_iter().map(Lexeme::to_entry).collect()
}

/// What the dictionary's editors wrote about a word's inflection: its
/// head-line and inflection templates with their arguments (Latin `la-conj`
/// `3.sigm tāgō tetig tāct`, Russian `ru-conj` `6a`, Greek `grc-conj` per
/// tense stem) and the tags of its senses (`deponent`). Carried for scoring
/// only; see [`Lexeme::editors`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Editors {
    /// `(template, arguments)`, in the entry's order: head-line templates,
    /// then inflection templates. Arguments are `(name, value)`, empty and
    /// long (over [`EDITOR_ARGUMENT`] bytes: notes) ones left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub templates: Vec<(String, Vec<(String, String)>)>,
    /// Every tag of every sense, sorted, once each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// The longest template argument kept in [`Editors`], in bytes.
pub const EDITOR_ARGUMENT: usize = 48;

impl Editors {
    pub fn is_empty(&self) -> bool {
        self.templates.is_empty() && self.tags.is_empty()
    }

    /// Read from a dump entry.
    pub fn of(entry: &Entry) -> Editors {
        let args = |a: &std::collections::BTreeMap<String, serde_json::Value>| {
            a.iter()
                .filter_map(|(k, v)| {
                    let v = match v {
                        serde_json::Value::String(s) => s.clone(),
                        serde_json::Value::Number(n) => n.to_string(),
                        _ => return None,
                    };
                    (!v.is_empty() && v.len() <= EDITOR_ARGUMENT).then(|| (k.clone(), v))
                })
                .collect::<Vec<_>>()
        };
        let templates = entry
            .head_templates
            .iter()
            .filter(|t| t.name != "head")
            .map(|t| (t.name.clone(), args(&t.args)))
            .chain(
                entry
                    .inflection_templates
                    .iter()
                    .map(|t| (t.name.clone(), args(&t.args))),
            )
            .collect();
        let tags: BTreeSet<String> = entry
            .senses
            .iter()
            .flat_map(|s| s.tags.iter().cloned())
            .collect();
        Editors {
            templates,
            tags: tags.into_iter().collect(),
        }
    }

    /// The arguments of the templates named `name`, in order.
    pub fn template<'e>(&'e self, name: &'e str) -> impl Iterator<Item = &'e [(String, String)]> {
        self.templates
            .iter()
            .filter(move |(n, _)| n == name)
            .map(|(_, a)| a.as_slice())
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

/// A page of the language's that extraction read no entry from (of no
/// configured part of speech, with no table, or its parent's, or another
/// word's) but whose links it follows, or that is another word's form or
/// spelling: its key and those of the words it names (see [`links`]). What
/// joins word families (see [`crate::families`]), never an entry.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Page {
    pub key: String,
    pub links: Vec<String>,
}

impl Page {
    /// The page of `entry`, if it has links or is another word's form or
    /// spelling: keyed as its headword.
    fn of(spelling: &Orthography<'_>, entry: &Entry) -> Option<Page> {
        let key = key(spelling, &entry.word);
        let links = links(spelling, entry, &key);
        (!links.is_empty() || Of::of_entry(entry) != Of::Own).then_some(Page { key, links })
    }

    /// The page of a lexeme extraction drops, if it has links or is another
    /// word's form or spelling.
    fn dropped(l: &Lexeme) -> Option<Page> {
        (!l.links.is_empty() || l.of != Of::Own).then(|| Page {
            key: l.key.clone(),
            links: l.links.clone(),
        })
    }
}

/// Every lexeme of one part of speech.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PosData {
    pub lexemes: Vec<Lexeme>,
    /// The pages read for their links only (see [`Page`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<Page>,
    /// What reading the tables left out (see [`Audit`]).
    #[serde(skip)]
    pub audit: Audit,
}

/// An extract as written: what made it, then per part of speech its lexemes
/// (`Vec<PosData>`).
#[derive(serde::Serialize, serde::Deserialize)]
struct File<T> {
    header: Header,
    parts: T,
}

/// What an extract was made from. Loading checks what it can recompute
/// without the dumps (which the machines that build may not have): what
/// [`made_by`] hashes. The dumps are recorded, not checked.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Header {
    /// [`made_by`] of the extraction.
    pub made_by: u64,
    /// Each dump read, in order, the main one first: its file name, size
    /// and hash (see [`kaikki::digest`]).
    pub dumps: Vec<(String, u64, String)>,
}

/// The source of what reads a dump into lexemes, and of the family rules
/// that read them for a sealed list (whose pin binds [`made_by`], see
/// [`crate::families::made_from`]): a change to any of it makes an extract
/// stale, and its list with it.
const SOURCE: &[(&str, &str)] = &[
    ("cells.rs", include_str!("cells.rs")),
    ("extract.rs", include_str!("extract.rs")),
    ("families.rs", include_str!("families.rs")),
    ("kaikki.rs", include_str!("kaikki.rs")),
    ("spec.rs", include_str!("spec.rs")),
    (
        "../../flexion-learn/src/script.rs",
        include_str!("../../flexion-learn/src/script.rs"),
    ),
    (
        "../../flexion/src/orthography.rs",
        include_str!("../../flexion/src/orthography.rs"),
    ),
    (
        "../../flexion/src/stress.rs",
        include_str!("../../flexion/src/stress.rs"),
    ),
];

/// The hash of the extraction's `SOURCE`, of what it reads of `lang`'s
/// config (its cells, features, spelling, tag policies, editions), and of
/// `config`, the source of the configs: their hooks are code, and only their
/// text says they changed. What chooses the dumps to read (`xtask`'s) is not
/// hashed: the list of dumps read is recorded in the header instead (see
/// [`Header::dumps`]).
pub fn made_by(lang: &Language, config: &str) -> Result<u64, String> {
    use std::fmt::Write as _;
    let mut hash = crate::Hashing::new();
    for (path, text) in SOURCE {
        write!(hash, "{path}\u{1f}{text}\u{1f}").map_err(|e| e.to_string())?;
    }
    // Named one by one, so that a new field is placed in the hash or out of it.
    let Language {
        name,
        display: _,
        wiktionary,
        version: _,
        description: _,
        features,
        parts,
        spelling,
        tags,
        hooks: _,
        extra: _,
        readme_intro: _,
        nonce: _,
        editions,
    } = lang;
    write!(
        hash,
        "{name:?}{wiktionary:?}{features:?}{parts:?}{spelling:?}{tags:?}{editions:?}\u{1f}{config}"
    )
    .map_err(|e| e.to_string())?;
    Ok(hash.finish())
}

/// The header of an extraction of `lang` (the configs' source being
/// `config`) from `dumps`.
pub fn header(lang: &Language, config: &str, dumps: &[&Path]) -> Result<Header, String> {
    let dumps = dumps
        .iter()
        .map(|path| {
            let (bytes, hash) = kaikki::digest(path)?;
            let name = path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            );
            Ok((name, bytes, hash))
        })
        .collect::<Result<_, String>>()?;
    Ok(Header {
        made_by: made_by(lang, config)?,
        dumps,
    })
}

/// Write `data`, headed `header`, to `path` as an extract: beside it, then
/// renamed, so a run reading it meanwhile reads the old one or the new one,
/// whole.
pub fn write(path: &Path, header: Header, data: &[PosData]) -> Result<(), String> {
    let json = serde_json::to_vec(&File {
        header,
        parts: data,
    })
    .map_err(|e| e.to_string())?;
    let fresh = path.with_extension("json.new");
    std::fs::write(&fresh, json).map_err(|e| format!("{}: {e}", fresh.display()))?;
    std::fs::rename(&fresh, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Read `path` as an extract file of `lang`'s, refusing a missing one, one
/// without a header or one made by other code or config.
fn read_file<T: serde::de::DeserializeOwned>(
    lang: &Language,
    config: &str,
    path: &Path,
) -> Result<File<T>, String> {
    let again = format!("run `cargo xtask extract {}`", lang.name);
    let bytes = std::fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => {
            format!("{}: no extracted data: {again} first", path.display())
        }
        _ => format!("{}: {e}", path.display()),
    })?;
    // Where it failed, never what it read: an extract holds sealed words.
    let file: File<T> = serde_json::from_slice(&bytes).map_err(|e| {
        let what = if bytes.trim_ascii_start().starts_with(b"[") {
            "has no header, so what made it is unknown"
        } else {
            "not a readable extract"
        };
        format!(
            "{}: {what} (line {}, column {}): {again}",
            path.display(),
            e.line(),
            e.column()
        )
    })?;
    if file.header.dumps.is_empty() {
        return Err(format!(
            "{}: its header names no dump it was extracted from: {again}",
            path.display()
        ));
    }
    if file.header.made_by != made_by(lang, config)? {
        return Err(format!(
            "{}: made by other extraction code or another config of {}'s: {again}",
            path.display(),
            lang.name
        ));
    }
    Ok(file)
}

/// Check `lang`'s extract at `cache` as [`load`] does, without keeping its
/// lexemes.
pub fn check(lang: &Language, config: &str, cache: &Path) -> Result<(), String> {
    read_file::<serde::de::IgnoredAny>(lang, config, cache).map(|_| ())
}

/// The lexemes an extraction of `lang` (the configs' source being `config`)
/// wrote to `cache`, per part of speech, with its header. An extract without
/// a header or made by other code or config is refused. What a build learns
/// from (see [`crate::saved::key`], which hashes the file).
pub fn load(lang: &Language, config: &str, cache: &Path) -> Result<(Header, Vec<PosData>), String> {
    let file = read_file::<Vec<PosData>>(lang, config, cache)?;
    Ok((file.header, file.parts))
}

/// The data gate on a part's repaired tables: forms that map to no cell
/// (their tags, how often, a word), and cells one table gives two forms
/// (how many, a few `word cell: a, b`). Printed after every extraction, its
/// words only when asked for examples.
#[derive(Debug, Clone, Default)]
pub struct Audit {
    pub unmapped: BTreeMap<String, (usize, String)>,
    pub doubled: (usize, Vec<String>),
}

impl Audit {
    fn report(&self, part: &str, examples: bool) -> String {
        let total: usize = self.unmapped.values().map(|(n, _)| n).sum();
        let mut tags: Vec<_> = self.unmapped.iter().collect();
        tags.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
        let tags: Vec<String> = tags
            .iter()
            .take(8)
            .map(|(t, (n, w))| {
                if examples {
                    format!("{n} [{t}] ({w})")
                } else {
                    format!("{n} [{t}]")
                }
            })
            .collect();
        let doubled = if examples {
            self.doubled.1.as_slice()
        } else {
            &[]
        };
        format!(
            "  {part}: {total} table forms in no cell{}{}; {} cells with two forms from one table{}{}",
            if tags.is_empty() { "" } else { ": " },
            tags.join(", "),
            self.doubled.0,
            if doubled.is_empty() { "" } else { ": " },
            doubled.join("; ")
        )
    }
}

/// Read every configured part of speech from a dump in one pass. What it
/// prints are counts, and words only with `examples`.
pub fn extract(
    lang: &Language,
    spelling: &Orthography<'_>,
    dump: &Path,
    examples: bool,
) -> Result<Vec<PosData>, String> {
    let (mut out, stats) = read_dump(lang, spelling, dump, 0, None)?;
    eprintln!(
        "read {} lines ({} unparsable); lexemes: {}",
        stats.lines,
        stats.failures,
        summary(lang, &out)
    );
    for (part, d) in lang.parts.iter().zip(&out) {
        eprintln!("{}", d.audit.report(part.name, examples));
    }
    foreign(lang, spelling, &mut out, &[], examples)?;
    Ok(out)
}

/// A word's letters with every mark taken off: what tells two spellings of
/// one word from two words.
fn letters_of(spelling: &Orthography<'_>, word: &str) -> String {
    let key = spelling.key(&spelling.read(word).letters);
    key.nfd()
        .filter(|&c| !unicode_normalization::char::is_combining_mark(c))
        .collect()
}

/// An entry whose table is another word's is rare noise; a convention of
/// the dictionary's (Greek verbs cited contracted, `φοβῶ` for `φοβέω`'s
/// table) is common. Below this share of a part of speech's entries, its
/// foreign tables are dropped (see [`foreign`]).
const FOREIGN: f64 = 0.02;

/// Entries whose table is another word's: none of the forms in its
/// lemma's cell has the headword's letters, whatever marks either writes
/// (Polish `zaklepywać` with `zaklepywywać`'s table; not Latin `homo` with
/// `homō̆`, its length unsure). Where they are fewer than [`FOREIGN`] of a part
/// of speech's entries (`data`'s and those `alongside` it together) they are
/// noise and `data`'s go; else a convention, and they stay. How many is
/// printed either way, and each of `data`'s with `examples`.
fn foreign(
    lang: &Language,
    spelling: &Orthography<'_>,
    data: &mut [PosData],
    alongside: &[PosData],
    examples: bool,
) -> Result<(), String> {
    let key = |s: &str| letters_of(spelling, s);
    for (i, (part, d)) in lang.parts.iter().zip(data.iter_mut()).enumerate() {
        let with = alongside.get(i).map_or(&[][..], |a| a.lexemes.as_slice());
        let Some(lemma_cell) = crate::cells::ResolvedCells::new(lang, part)?.lemma else {
            continue;
        };
        let foreign = |l: &Lexeme| {
            l.cells.get(lemma_cell).is_some_and(|forms| {
                !forms.is_empty() && !forms.iter().any(|f| key(f) == key(&l.lemma))
            })
        };
        let flagged: Vec<String> = d
            .lexemes
            .iter()
            .filter(|l| foreign(l))
            .map(|l| {
                let table = l
                    .cells
                    .get(lemma_cell)
                    .and_then(|f| f.first())
                    .map_or("", String::as_str);
                format!("{} ({table})", l.lemma)
            })
            .collect();
        if flagged.is_empty() {
            continue;
        }
        let all = flagged.len() + with.iter().filter(|l| foreign(l)).count();
        let entries = d.lexemes.len() + with.len();
        #[allow(clippy::cast_precision_loss)]
        let share = all as f64 / entries.max(1) as f64;
        let dropped = share < FOREIGN;
        eprintln!(
            "  {}: {} of {} entries have another word's table ({:.2}%): {}{}",
            part.name,
            all,
            entries,
            100.0 * share,
            if dropped {
                "dropped"
            } else {
                "kept, a convention"
            },
            if examples {
                format!("; {}", flagged.join(", "))
            } else {
                String::new()
            }
        );
        if dropped {
            let (gone, kept): (Vec<Lexeme>, Vec<Lexeme>) = std::mem::take(&mut d.lexemes)
                .into_iter()
                .partition(|l| foreign(l));
            d.lexemes = kept;
            d.pages.extend(gone.iter().filter_map(Page::dropped));
        }
    }
    Ok(())
}

/// Read edition `index` of the language (see [`Language::editions`]) from its
/// dump into `data`, which holds the main dump's lexemes, merging as the
/// edition says. No lexeme already in `data` is dropped. What it prints are
/// counts, and words only with `examples`.
pub fn add_edition(
    lang: &Language,
    spelling: &Orthography<'_>,
    data: &mut [PosData],
    index: usize,
    dump: &Path,
    examples: bool,
) -> Result<(), String> {
    let edition = lang
        .editions
        .get(index)
        .ok_or(format!("{}: no edition {index}", lang.name))?;
    let source = u8::try_from(index + 1).map_err(|_| "too many editions")?;
    // Entries order after every main-dump entry, so a word's main entries
    // stay its first.
    let order = data
        .iter()
        .flat_map(|d| d.lexemes.iter().map(|l| l.order))
        .max()
        .unwrap_or(0);
    let (mut read, stats) = read_dump(lang, spelling, dump, order, Some((source, edition.code)))?;
    // Another word's tables are judged among the main dump's entries and the
    // edition's together, and only the edition's go: what the main dump kept
    // stays.
    foreign(lang, spelling, &mut read, data, examples)?;
    // How the edition agrees with the main dump on the words both have:
    // of the cells both fill, how many have its first form among the main
    // dump's, exactly and in letters (stress and length marks aside).
    let mut report = Vec::new();
    for ((d, r), p) in data.iter_mut().zip(read).zip(&lang.parts) {
        let mut main: BTreeMap<&str, Vec<&Lexeme>> = BTreeMap::new();
        for l in d.lexemes.iter().filter(|l| l.source == 0) {
            main.entry(&l.key).or_default().push(l);
        }
        let (mut new_words, mut shared) = (BTreeSet::new(), BTreeSet::new());
        let (mut compared, mut same, mut same_letters) = (0, 0, 0);
        let mut kept = Vec::new();
        let mut pages = r.pages;
        for l in &r.lexemes {
            let Some(m) = main.get(l.key.as_str()) else {
                new_words.insert(&l.key);
                kept.push(l.clone());
                continue;
            };
            shared.insert(&l.key);
            let letters = |f: &str| spelling.read(f).letters;
            for (cell, forms) in l.cells.iter().enumerate() {
                let Some(first) = forms.first() else {
                    continue;
                };
                let theirs: Vec<&String> = m
                    .iter()
                    .flat_map(|x| x.cells.get(cell).into_iter().flatten())
                    .collect();
                if theirs.is_empty() {
                    continue;
                }
                compared += 1;
                same += usize::from(theirs.contains(&first));
                let mine = letters(first);
                same_letters += usize::from(theirs.iter().any(|t| letters(t) == mine));
            }
            if edition.merge == crate::spec::Merge::All {
                kept.push(l.clone());
            } else {
                pages.extend(Page::dropped(l));
            }
        }
        let share = |n: usize| 100.0 * n as f64 / compared.max(1) as f64;
        report.push(format!(
            "  {}: {} entries, {} new words, {} shared ({compared} cells compared: {:.1}% same, {:.1}% same letters), {} kept",
            p.name,
            r.lexemes.len(),
            new_words.len(),
            shared.len(),
            share(same),
            share(same_letters),
            kept.len()
        ));
        d.lexemes.extend(kept);
        d.pages.extend(pages);
    }
    eprintln!(
        "{}: read {} lines ({} unparsable); lexemes now: {}\n{}",
        edition.code,
        stats.lines,
        stats.failures,
        summary(lang, data),
        report.join("\n")
    );
    Ok(())
}

/// Read a dump's entries into every part of speech, numbered on from
/// `order`. `edition` is `(source, code)` for another edition's dump.
fn read_dump(
    lang: &Language,
    spelling: &Orthography<'_>,
    dump: &Path,
    mut order: usize,
    edition: Option<(u8, &str)>,
) -> Result<(Vec<PosData>, kaikki::Stats), String> {
    lang.validate()?;
    let cells = lang
        .parts
        .iter()
        .map(|p| crate::cells::ResolvedCells::new(lang, p))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = vec![PosData::default(); lang.parts.len()];
    let stats = kaikki::for_each_entry(dump, |entry| {
        order += 1;
        read_entry(lang, spelling, &cells, &mut out, &entry, order, edition);
    })?;
    Ok((out, stats))
}

fn summary(lang: &Language, data: &[PosData]) -> String {
    lang.parts
        .iter()
        .zip(data)
        .map(|(p, d)| format!("{} {}", p.name, d.lexemes.len()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Read one entry into every part of speech it belongs to; one of the
/// language's that a part it belongs to reads no entry from, or that no
/// part reads, is a page (see [`Page`]).
fn read_entry(
    lang: &Language,
    spelling: &Orthography<'_>,
    cells: &[crate::cells::ResolvedCells<'_>],
    out: &mut [PosData],
    entry: &Entry,
    order: usize,
    edition: Option<(u8, &str)>,
) {
    if entry.lang_code != lang.wiktionary {
        return;
    }
    let (mut parts, mut read_into) = (0, 0);
    for ((part, c), sink) in lang.parts.iter().zip(cells).zip(out.iter_mut()) {
        if !part.wiktionary.contains(&entry.pos.as_str()) {
            continue;
        }
        parts += 1;
        let mut repaired = entry.clone();
        let read = match edition {
            Some((_, code)) => lang.hooks.adapt(code, part.name, &mut repaired),
            None => {
                let template = entry
                    .forms
                    .iter()
                    .find(|f| f.tags.iter().any(|t| t == "inflection-template"));
                // A template name ending in `*` matches by prefix.
                let reads = |p: &PartOfSpeech, t: &str| {
                    p.templates.iter().any(|p| match p.strip_suffix('*') {
                        Some(prefix) => t.starts_with(prefix),
                        None => t == *p,
                    })
                };
                let matches = |t: &str| reads(part, t);
                // A table is the part's whose template it is, and the
                // language's its template is named for: not an English
                // noun's with Turkish `tr-infl-noun-c` (`zulm`), nor a
                // Spanish noun's with the verbs' `es-conj` (`bebotear`).
                let ours = |t: &str| {
                    let language = t.split_once('-').is_none_or(|(code, _)| {
                        code == lang.wiktionary
                            || !(2..=3).contains(&code.len())
                            || !code.chars().all(|c| c.is_ascii_lowercase())
                    });
                    let part_of = if part.templates.is_empty() {
                        !lang.parts.iter().any(|p| reads(p, t))
                    } else {
                        matches(t)
                    };
                    language && part_of
                };
                let read = part.templates.is_empty() || template.is_some_and(|t| matches(&t.form));
                if read {
                    // An entry may have more than one table (Polish: a Middle
                    // Polish one after the modern one): each table's forms
                    // come after its template's name; those of a template
                    // that isn't the part's go.
                    let mut reading = true;
                    repaired.forms.retain(|f| {
                        if f.tags.iter().any(|t| t == "inflection-template") {
                            reading = ours(&f.form);
                        }
                        f.source.is_none() || reading
                    });
                    lang.hooks.repair(part.name, &mut repaired);
                }
                read
            }
        };
        let read = read
            .then(|| lexeme(lang, spelling, part, c, &repaired, order, &mut sink.audit))
            .flatten();
        if let Some(mut lex) = read {
            lex.source = edition.map_or(0, |(s, _)| s);
            sink.lexemes.push(lex);
            read_into += 1;
        }
    }
    // A page a part of speech read no entry from, or of a part none reads,
    // still says whose word it is.
    if read_into < parts.max(1)
        && let Some(first) = out.first_mut()
    {
        first.pages.extend(Page::of(spelling, entry));
    }
}

fn lexeme(
    lang: &Language,
    spelling: &Orthography<'_>,
    part: &PartOfSpeech,
    resolved: &crate::cells::ResolvedCells<'_>,
    entry: &Entry,
    order: usize,
    audit: &mut Audit,
) -> Option<Lexeme> {
    let (cells, lemma_cell) = (&resolved.cells, resolved.lemma);
    let fold = |s: &str| spelling.initial_only(&spelling.lowercase_str(s));
    let lemma = fold(&entry.word);
    // The model writes an edit's strings' lengths in a byte, and no word
    // comes near 255 bytes.
    if lemma.len() > MAX_WORD || !lang.hooks.lemma_ok(part.name, &lemma) {
        return None;
    }
    let policy = &lang.tags;
    let tables = part.forms == FormSource::Tables && entry.forms.iter().any(|f| f.source.is_some());
    let mut forms: Vec<Vec<String>> = vec![Vec::new(); cells.total];
    let mut inherent_tags: Vec<String> = lang.hooks.inherent_tags(entry);
    let mut unmapped: Vec<String> = Vec::new();
    let mut doubled: Vec<String> = Vec::new();
    for f in &entry.forms {
        let has = |t: &str| f.tags.iter().any(|x| x == t);
        if f.source.is_none() && has("canonical") {
            inherent_tags.extend(f.tags.iter().cloned());
        }
        if policy.meta.iter().any(|t| has(t))
            || policy.sentinels.contains(&f.form.trim())
            || policy.exclude.iter().any(|t| has(t))
            || policy.soft.iter().any(|t| has(t))
        {
            continue;
        }
        let form = fold(f.form.trim());
        if form.len() > MAX_WORD || !lang.hooks.form_ok(part.name, &lemma, &form) {
            continue;
        }
        // With a table, table forms fill the table's groups and head-line
        // forms only the groups that come from the head line.
        let head = f.source.is_none();
        let wanted = |g: &crate::spec::Group| !tables || g.from_head == head;
        let matched = cells.match_tags(&f.tags, &wanted);
        if !head && matched.is_empty() {
            let mut tags = f.tags.clone();
            tags.sort();
            unmapped.push(tags.join(" "));
        }
        for cell in matched {
            if let Some(slot) = forms.get_mut(cell)
                && !slot.contains(&form)
            {
                if !head && !slot.is_empty() {
                    doubled.push(format!("{cell}: {}, {form}", slot.join(", ")));
                }
                slot.push(form.clone());
            }
        }
    }
    if !forms
        .iter()
        .enumerate()
        .any(|(i, f)| Some(i) != lemma_cell && !f.is_empty())
    {
        return None;
    }
    // The citation form: the lemma as the dictionary writes it in full (with
    // stress, macrons, ё): the table's lemma cell, else the canonical
    // headword form, else the headword.
    let key_of = |f: &str| key(spelling, f);
    let lemma_key = key_of(&lemma);
    let same_word = |f: &String| key_of(f) == lemma_key;
    // An inflected form with an entry of its own (`γέγονε`, the perfect's
    // third person singular of `γίγνομαι`) repeats its lemma's table: a
    // sense calls it a form of another word, and its table has it in that
    // form's cell. It is no word of its own. Marks lookup ignores don't
    // count, in the letter or written apart (`ᾰ̓μείνων` is `ἀμείνων`).
    let s = &lang.spelling;
    let marks = [s.stress_marks, s.fold_marks, s.unmark_marks, s.strip_marks];
    let bare = |f: &str| {
        let plain: String = f
            .nfd()
            .filter(|c| !marks.iter().any(|m| m.contains(*c)))
            .collect();
        key_of(&plain)
    };
    let headword = bare(&lemma);
    let has_headword = |c: usize| {
        Some(c) != lemma_cell
            && forms
                .get(c)
                .is_some_and(|fs| fs.iter().any(|f| bare(f) == headword))
    };
    if form_of_cells(entry, cells).into_iter().any(has_headword) {
        return None;
    }
    let canonical = entry
        .forms
        .iter()
        .find(|f| f.source.is_none() && f.tags.iter().any(|t| t == "canonical"))
        .map(|f| fold(f.form.trim()))
        .filter(same_word);
    let written = lemma_cell
        .and_then(|c| forms.get(c))
        .and_then(|f| f.first().cloned())
        .filter(same_word)
        .or(canonical)
        .unwrap_or_else(|| lemma.clone());
    let key = key(spelling, &written);
    let links = links(spelling, entry, &key);
    // Without a table, the lemma cell is the headword itself (English nouns
    // list only their plural).
    if !tables
        && let Some(slot) = lemma_cell.and_then(|c| forms.get_mut(c))
        && slot.is_empty()
    {
        slot.push(written.clone());
    }

    for f in &entry.forms {
        if f.source.is_some()
            && lemma_cell.is_some_and(|c| cells.match_tags(&f.tags, &|_| true).contains(&c))
        {
            inherent_tags.extend(f.tags.iter().cloned());
        }
    }
    let inherent = part
        .inherent
        .iter()
        .map(|name| {
            lang.feature(name)
                .and_then(|feat| {
                    feat.values.iter().position(|v| {
                        v.all.iter().all(|t| inherent_tags.iter().any(|x| x == t))
                            && !v.none.iter().any(|t| inherent_tags.iter().any(|x| x == t))
                    })
                })
                .and_then(|i| u8::try_from(i).ok())
                .unwrap_or(u8::MAX)
        })
        .collect();

    for tags in unmapped {
        let (n, word) = audit.unmapped.entry(tags).or_default();
        *n += 1;
        if word.is_empty() {
            word.clone_from(&lemma);
        }
    }
    audit.doubled.0 += doubled.len();
    for d in doubled {
        if audit.doubled.1.len() < 6 {
            audit.doubled.1.push(format!("{lemma} {d}"));
        }
    }
    Some(Lexeme {
        key,
        full: written,
        lemma,
        cells: forms,
        inherent,
        order,
        senses: u16::try_from(entry.senses.len()).unwrap_or(u16::MAX),
        source: 0,
        vulgar: entry.senses.iter().any(|s| {
            s.tags
                .iter()
                .any(|t| matches!(t.as_str(), "vulgar" | "offensive" | "derogatory" | "slur"))
        }),
        editors: Editors::of(entry),
        of: Of::of_entry(entry),
        links,
    })
}

/// A word's key as extraction keys a headword: case folded as the language
/// folds it, read, its letters keyed (see [`Orthography::key`]).
pub fn key(spelling: &Orthography<'_>, word: &str) -> String {
    let folded = spelling.initial_only(&spelling.lowercase_str(word.trim()));
    spelling.key(&spelling.read(&folded).letters)
}

/// Senses with these tags name another word (`BBC`, an initialism of a
/// phrase) or a nonstandard spelling, not a form of the word: their links
/// aren't followed. Followed, they chained 32,724 English words into one
/// family (816 without them).
const OTHER_WORD: &[&str] = &[
    "abbreviation",
    "acronym",
    "initialism",
    "clipping",
    "contraction",
    "ellipsis",
    "short-form",
    "misspelling",
    "pronunciation-spelling",
    "eye-dialect",
    "nonstandard",
];

/// The keys (see [`key`]) of the words `entry`'s `form_of` and `alt_of`
/// links name, at the top level and in its senses, sorted, once each, but
/// `own` (the entry's key). Not followed: links in a sense tagged one of
/// [`OTHER_WORD`], and a single word's link to a phrase (one phrase named by
/// thousands of Finnish possessive forms joined 14,591 words into one
/// family); a phrase's to a phrase (`gave up`, `give up`) is.
pub fn links(spelling: &Orthography<'_>, entry: &Entry, own: &str) -> Vec<String> {
    let phrase = |w: &str| w.trim().contains(' ');
    let word = !phrase(&entry.word);
    let top = (&entry.tags, &entry.form_of, &entry.alt_of);
    let senses = entry
        .senses
        .iter()
        .map(|s| (&s.tags, &s.form_of, &s.alt_of));
    let keys: BTreeSet<String> = std::iter::once(top)
        .chain(senses)
        .filter(|(tags, _, _)| !tags.iter().any(|t| OTHER_WORD.contains(&t.as_str())))
        .flat_map(|(_, form_of, alt_of)| form_of.iter().chain(alt_of))
        .filter_map(kaikki::Link::word)
        .filter(|w| !(word && phrase(w)))
        .map(|w| key(spelling, w))
        .filter(|k| !k.is_empty() && k != own)
        .collect();
    keys.into_iter().collect()
}

/// The cells in which, by its senses, an entry is a form of another word:
/// none unless every sense says it is one.
/// What a dictionary entry is: a word of its own, or, by every sense's tags,
/// another word's form (`form-of`: a participle, a comparative) or another
/// word's spelling (`alt-of`).
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Of {
    #[default]
    Own,
    Form,
    Spelling,
}

impl Of {
    pub fn of_entry(entry: &Entry) -> Of {
        let every = |tag: &str| {
            !entry.senses.is_empty() && entry.senses.iter().all(|s| s.tags.iter().any(|t| t == tag))
        };
        if every("form-of") {
            Of::Form
        } else if every("alt-of") {
            Of::Spelling
        } else {
            Of::Own
        }
    }
}

fn form_of_cells(entry: &Entry, cells: &Cells) -> Vec<usize> {
    let form_of = |s: &kaikki::Sense| s.tags.iter().any(|t| t == "form-of");
    if entry.senses.is_empty() || !entry.senses.iter().all(form_of) {
        return Vec::new();
    }
    entry
        .senses
        .iter()
        .flat_map(|s| cells.match_tags(&s.tags, &|_| true))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
            spelling: crate::spec::Spelling::default(),
            tags: crate::spec::TagPolicy::default(),
            hooks: Box::new(Plain),
            extra: None,
            readme_intro: "",
            nonce: vec![],
            editions: vec![],
        }
    }

    /// A scratch directory of the test's own.
    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("extract-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    const LEXEME: &str =
        r#"{"lemma":"a","full":"a","key":"a","cells":[["a"]],"inherent":[],"order":7}"#;

    fn write(path: &Path, header: &Header, parts: &str) {
        let header = serde_json::to_string(header).unwrap();
        std::fs::write(path, format!(r#"{{"header":{header},"parts":{parts}}}"#)).unwrap();
    }

    #[test]
    fn an_extract_made_by_other_code_or_config_is_refused() {
        let dir = scratch("header");
        let mut lang = plain();
        let dump = dir.join("Plain.jsonl");
        std::fs::write(&dump, "abc").unwrap();
        let header = header(&lang, "hooks", &[&dump]).unwrap();
        let [(name, bytes, hash)] = &header.dumps[..] else {
            panic!("one dump: {:?}", header.dumps)
        };
        assert_eq!((name.as_str(), *bytes, hash.len()), ("Plain.jsonl", 3, 16));
        assert_eq!(kaikki::digest(&dump).unwrap().1, *hash);
        // As long, other bytes: another hash.
        let other = dir.join("Other.jsonl");
        std::fs::write(&other, "abd").unwrap();
        let other = kaikki::digest(&other).unwrap();
        assert_eq!(other.0, 3);
        assert_ne!(other.1, *hash);
        let cache = dir.join("plain.json");
        write(&cache, &header, &format!("[{{\"lexemes\":[{LEXEME}]}}]"));
        // Loading needs no dump.
        std::fs::remove_file(&dump).unwrap();
        let (_, data) = load(&lang, "hooks", &cache).unwrap();
        assert_eq!(data.first().map(|d| d.lexemes.len()), Some(1));
        assert!(check(&lang, "hooks", &cache).is_ok());
        // The family rules are part of what made it: a list sealed by
        // other rules is refused with its extract.
        assert!(
            SOURCE
                .iter()
                .any(|&(p, t)| p == "families.rs" && t == include_str!("families.rs"))
        );
        // Another hook's source, or another tag policy: refused, by both.
        let refused = |lang: &Language, config: &str| {
            for e in [
                load(lang, config, &cache).unwrap_err(),
                check(lang, config, &cache).unwrap_err(),
            ] {
                assert!(e.contains("run `cargo xtask extract plain`"), "{e}");
            }
        };
        refused(&lang, "other hooks");
        lang.tags.exclude.push("obsolete");
        refused(&lang, "hooks");
        // A header naming no dump: refused.
        let lang = plain();
        let headless = Header {
            dumps: vec![],
            ..header
        };
        write(&cache, &headless, &format!("[{{\"lexemes\":[{LEXEME}]}}]"));
        refused(&lang, "hooks");
        // An extract from before headers: refused too.
        std::fs::write(&cache, format!("[{{\"lexemes\":[{LEXEME}]}}]")).unwrap();
        refused(&lang, "hooks");
        std::fs::remove_file(&cache).unwrap();
        refused(&lang, "hooks");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_parse_error_says_where_never_what() {
        let dir = scratch("parse");
        let lang = plain();
        let cache = dir.join("plain.json");
        let dumps = vec![("Plain.jsonl".into(), 3, "0123456789abcdef".into())];
        let made_by = made_by(&lang, "hooks").unwrap();
        // The string `canary` where a number goes: its closing quote is on
        // line 5, column 19.
        let canary = "\n[{\"lexemes\": [\n  {\"lemma\":\"a\",\"full\":\"a\",\"key\":\"a\",\"cells\":[],\n   \"inherent\":[],\n   \"order\":\"canary\"}]}]";
        write(&cache, &Header { made_by, dumps }, canary);
        let e = load(&lang, "hooks", &cache).unwrap_err();
        assert!(e.contains("not a readable extract"), "{e}");
        assert!(e.contains("(line 5, column 19)"), "{e}");
        assert!(!e.contains("canary"), "{e}");
        // Without a header too: line 3, column 10.
        std::fs::write(&cache, "[\n\n  \"canary\"\n]").unwrap();
        let e = load(&lang, "hooks", &cache).unwrap_err();
        assert!(e.contains("no header"), "{e}");
        assert!(e.contains("(line 3, column 10)"), "{e}");
        assert!(!e.contains("canary"), "{e}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_build_key_refuses_a_stale_extract() {
        let dir = scratch("key");
        let lang = plain();
        let cache = dir.join("plain.json");
        let settings = crate::choose::Settings::default();
        let key = |config: &str| crate::saved::key(&lang, config, settings, &cache, None);
        let dumps = vec![("Plain.jsonl".into(), 3, "0123456789abcdef".into())];
        let made_by = made_by(&lang, "hooks").unwrap();
        write(&cache, &Header { made_by, dumps }, "[]");
        assert!(key("hooks").is_ok());
        // Another hook's source made it: refused, though the key hashes no hook.
        let e = key("other hooks").unwrap_err();
        assert!(e.contains("run `cargo xtask extract plain`"), "{e}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
