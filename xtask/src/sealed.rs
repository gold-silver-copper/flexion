//! The sealed family-disjoint accuracy set (see `rewrite/sealed-families.md`
//! and `flexion_train::families`). [`seal`] is the custodian's `cargo xtask
//! seal <language>`, which writes a language's list; [`of`] reads it, checked
//! against its pin in `rewrite/sealed-families.pins`, for every command that
//! loads an extract; [`run`] is `cargo xtask sealed <language>`: the scored
//! grammar asked for the sealed entries, totals only.

use flexion_train::eval::{self, Input};
use flexion_train::extract::{self, Header, Lexeme, PosData};
use flexion_train::families::{self, Sealed};
use flexion_train::spec::Language;
use flexion_train::{Entry, HashSet, Split, choose, script};
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Each language's pin: its list's hash, the hash of what made the extract
/// it was made from (the extraction's code and config, and the dumps), the
/// list's file name (see [`families::pin_line`]).
pub const PINS: &str = include_str!("../../rewrite/sealed-families.pins");

/// How to make a list, for an error that lacks one.
pub const HOW: &str = "a sealed list is made by `cargo xtask seal <language> --salt-file <file> \
--to <dir>` from the dumps its pin in rewrite/sealed-families.pins names (see \
rewrite/sealed-families.md); name the lists' directory with --sealed <dir> or FLEXION_SEALED \
(default ~/.cache/flexion/sealed/families)";

/// Where the lists are: `given` (`--sealed`), else `$FLEXION_SEALED`, else
/// `~/.cache/flexion/sealed/families`.
pub fn dir(given: Option<&str>) -> PathBuf {
    given
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("FLEXION_SEALED").map(PathBuf::from))
        .unwrap_or_else(|| super::home().join(".cache/flexion/sealed/families"))
}

/// Whether `name` is a shipped language (one of `flexion_configs::all`):
/// one that must have a sealed list.
fn shipped(name: &str) -> bool {
    flexion_configs::all().iter().any(|l| l.name == name)
}

/// The language `name`'s sealed list in `dir`, read once and checked against
/// its pin in `pins`; none where it has no pin, which only a language not
/// shipped may lack.
pub fn of(name: &str, pins: &str, dir: &Path) -> Result<Option<Sealed>, String> {
    let Some(pin) = families::pin(pins, name)? else {
        if shipped(name) {
            return Err(format!(
                "{name} is shipped, yet rewrite/sealed-families.pins has no pin of its list; {HOW}"
            ));
        }
        return Ok(None);
    };
    let path = dir.join(format!("{name}.txt"));
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}; {HOW}", path.display()))?;
    let sealed =
        Sealed::read(&bytes, &pin).map_err(|e| format!("{}: {e}; {HOW}", path.display()))?;
    Ok(Some(sealed))
}

/// `extract --examples` prints words, sealed ones too: for a language with a
/// sealed list (every shipped one), only its custodian asks for them, saying
/// so with `--custodian`.
pub fn examples(name: &str, pins: &str, custodian: bool) -> Result<(), String> {
    if !custodian && (shipped(name) || families::pin(pins, name)?.is_some()) {
        return Err(format!(
            "extract --examples prints words, sealed ones too, and {name} has a sealed list: \
             only its custodian asks for them, with --custodian as well"
        ));
    }
    Ok(())
}

/// What `seal` is asked: the salt's file, the share of families sealed, and
/// the directory the list goes in.
pub struct Seal<'a> {
    pub salt_file: &'a Path,
    pub share: f64,
    pub to: &'a Path,
}

/// `cargo xtask seal <language>`: `lang`'s word families over its whole
/// extract (`header`, `data`), a share of them sealed with the salt, every
/// member's key written to `<to>/<language>.txt` whole (see [`publish`]). Prints counts and the list's pin line, never a word or the salt.
pub fn seal(
    lang: &Language,
    header: &Header,
    data: &[PosData],
    ask: &Seal<'_>,
) -> Result<(), String> {
    if !(ask.share > 0.0 && ask.share < 1.0) {
        return Err("--share must be between 0 and 1".into());
    }
    let file = format!("{}.txt", lang.name);
    std::fs::create_dir_all(ask.to).map_err(|e| format!("{}: {e}", ask.to.display()))?;
    let to = std::fs::canonicalize(ask.to).map_err(|e| format!("{}: {e}", ask.to.display()))?;
    let (path, fresh) = (
        to.join(&file),
        to.join(format!(".{file}.{}.new", std::process::id())),
    );
    let salt_at = std::fs::canonicalize(ask.salt_file)
        .map_err(|e| format!("{}: {e}", ask.salt_file.display()))?;
    if salt_at == path || salt_at == fresh {
        return Err(format!(
            "{}: the salt file would be the list",
            salt_at.display()
        ));
    }
    let salt = std::fs::read(&salt_at).map_err(|e| format!("{}: {e}", salt_at.display()))?;
    let salt = salt.trim_ascii();
    if salt.is_empty() {
        return Err(format!("{}: an empty salt", salt_at.display()));
    }
    let script = script::Script::new(&lang.spelling);
    let found = families::families(lang, &script.orthography(), data)?;
    let keys = families::sealed_keys(&found, salt, lang.name, ask.share);
    let list = families::list(&keys);
    let sealed: HashSet<&str> = keys.iter().map(String::as_str).collect();
    let sealed_families: HashSet<&str> = (keys.iter())
        .filter_map(|k| found.family.get(k.as_str()).copied())
        .collect();
    let entries = (data.iter().flat_map(|d| &d.lexemes))
        .filter(|l| sealed.contains(l.key.as_str()))
        .count();
    publish(&fresh, &path, &list, |f| std::fs::remove_file(f))?;
    let c = found.counts;
    let mut out = std::io::stdout().lock();
    writeln!(
        out,
        "{}: {} entries, {} keys, {} families ({} of more than one key, the largest of {} keys); \
         sealed: {} families, {} keys, {} entries ({:.2}% of the entries)\n{}",
        lang.name,
        c.entries,
        c.keys,
        c.families,
        c.joined,
        c.largest,
        sealed_families.len(),
        keys.len(),
        entries,
        percent(entries, c.entries),
        families::pin_line(lang.name, &list, header)
    )
    .map_err(|e| format!("stdout: {e}"))
}

/// Write `bytes` to `path` whole: to `fresh`, a file this run makes new
/// (never one already there, nor through a link), then renamed over it;
/// `fresh` is removed (by `remove`) when that fails, and where it can't be,
/// the error says so and where it was left.
fn publish(
    fresh: &Path,
    path: &Path,
    bytes: &[u8],
    remove: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Result<(), String> {
    let mut file = (std::fs::OpenOptions::new().write(true).create_new(true))
        .open(fresh)
        .map_err(|e| format!("{}: {e}", fresh.display()))?;
    let written = (file.write_all(bytes).and_then(|()| file.sync_all()))
        .map_err(|e| format!("{}: {e}", fresh.display()))
        .and_then(|()| {
            std::fs::rename(fresh, path).map_err(|e| format!("{}: {e}", path.display()))
        });
    written.map_err(|e| match remove(fresh) {
        Ok(()) => e,
        Err(left) => format!(
            "{e}; and the temporary list {} could not be removed ({left}): remove it",
            fresh.display()
        ),
    })
}

/// One part of speech's totals on its sealed entries.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Totals {
    /// Sealed entries asked.
    pub words: usize,
    /// Forms scored, from the headword.
    pub forms: usize,
    /// Of them, the grammar's first candidate right.
    pub right: usize,
    /// Of the same forms, the floor's letters right.
    pub floor: usize,
}

impl std::ops::Add for Totals {
    type Output = Totals;
    fn add(self, o: Totals) -> Totals {
        Totals {
            words: self.words + o.words,
            forms: self.forms + o.forms,
            right: self.right + o.right,
            floor: self.floor + o.floor,
        }
    }
}

/// The totals of `words` entries scored: their `outcomes`, and the floor's
/// on the same forms (a form the grammar wasn't scored on doesn't count).
pub fn totals(words: usize, outcomes: &[eval::Outcome], floor: &[eval::FloorOutcome]) -> Totals {
    let scored: HashSet<(usize, usize)> = outcomes.iter().map(|o| (o.word, o.cell)).collect();
    Totals {
        words,
        forms: outcomes.len(),
        right: outcomes.iter().filter(|o| o.right()).count(),
        floor: floor
            .iter()
            .filter(|f| f.right && scored.contains(&(f.word, f.cell)))
            .count(),
    }
}

fn percent(n: usize, of: usize) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let share = n as f64 / of.max(1) as f64;
    100.0 * share
}

/// `cargo xtask sealed <language>`: each part's grammar learned as `build`
/// learns the one it scores (see `flexion_train::pipeline::scored`), from
/// `kept`, asked for every form of the part's `sealed` entries from the
/// headword, beside the floor learned from the same words. Prints totals per
/// part of speech, never a word, and writes them to
/// `<out_dir>/<language>.tsv`.
pub fn run(
    lang: &Language,
    kept: &[PosData],
    sealed: &[PosData],
    out_dir: &Path,
) -> Result<(), String> {
    let script = script::Script::new(&lang.spelling);
    let orthography = script.orthography();
    let stated = script.stated_length.as_str();
    let settings = choose::Settings::default();
    let split = Split::FINAL;
    let training = |l: &Lexeme| split.trains(l);
    let marks = flexion_train::marks(lang, &orthography, kept, training, settings)?;
    let mut rows = Vec::new();
    for ((part, d), s) in lang.parts.iter().zip(kept).zip(sealed) {
        if s.lexemes.is_empty() {
            rows.push((part.name, Totals::default()));
            continue;
        }
        let taught = flexion_train::teachers(lang, part, kept, |_| true);
        let every: Vec<&Lexeme> = d.lexemes.iter().chain(taught).collect();
        let dev: Vec<&Lexeme> = every.iter().copied().filter(|l| split.dev(l)).collect();
        let (learned, _) = flexion_train::pipeline::scored(
            lang,
            part,
            kept,
            orthography,
            marks.as_ref(),
            &dev,
            settings,
        )?;
        let asked = extract::to_entries(&s.lexemes);
        let asked_refs: Vec<&Entry> = asked.iter().collect();
        let outcomes = eval::outcomes(
            &learned.grammar,
            &orthography,
            stated,
            &asked_refs,
            Input::Headword,
            &learned.seen,
            |_| true,
        );
        // The floor learns from the same words as the grammar.
        let train = extract::to_entries(every.iter().copied().filter(|l| training(l)));
        let train_refs: Vec<&Entry> = train.iter().collect();
        let floored = eval::floor(
            &orthography,
            stated,
            &train_refs,
            &asked_refs,
            learned.grammar.lemma_cell,
        );
        rows.push((part.name, totals(asked.len(), &outcomes, &floored)));
    }
    let all = rows.iter().fold(Totals::default(), |a, (_, t)| a + *t);
    let mut tsv = String::from("part\tsealed_words\tforms\ttop1_right\tfloor_letters_right\n");
    let mut out = std::io::stdout().lock();
    for (name, t) in rows.iter().chain([&("all", all)]) {
        writeln!(
            out,
            "{}: {name}: {} sealed words, {} forms, top-1 {} right ({:.2}%), the floor's letters {} right ({:.2}%)",
            lang.name,
            t.words,
            t.forms,
            t.right,
            percent(t.right, t.forms),
            t.floor,
            percent(t.floor, t.forms)
        )
        .map_err(|e| format!("stdout: {e}"))?;
        tsv.push_str(&format!(
            "{name}\t{}\t{}\t{}\t{}\n",
            t.words, t.forms, t.right, t.floor
        ));
    }
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let path = out_dir.join(format!("{}.tsv", lang.name));
    std::fs::write(&path, tsv).map_err(|e| format!("{}: {e}", path.display()))?;
    writeln!(std::io::stderr(), "wrote {}", path.display()).map_err(|e| format!("stderr: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion_train::extract::Of;
    use std::collections::{BTreeMap, BTreeSet};

    /// A scratch directory of the test's own.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-sealed-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn noun(key: &str, of: Of, links: Vec<String>) -> Lexeme {
        Lexeme {
            cells: vec![vec![key.to_string()], vec![format!("{key}s")]],
            lemma: key.to_string(),
            full: key.to_string(),
            key: key.to_string(),
            inherent: Vec::new(),
            order: 0,
            senses: 1,
            source: 0,
            vulgar: false,
            of,
            editors: Default::default(),
            links,
        }
    }

    /// Each key's family among `lines`, the entries of a dump of the
    /// language `name`'s, as `extract` reads them.
    fn families_of(name: &str, tag: &str, lines: &[serde_json::Value]) -> BTreeMap<String, String> {
        extracted(name, tag, lines).1
    }

    /// The keys of the entries `extract` reads from `lines` (see
    /// [`families_of`]), and each key's family.
    fn extracted(
        name: &str,
        tag: &str,
        lines: &[serde_json::Value],
    ) -> (BTreeSet<String>, BTreeMap<String, String>) {
        let lang = flexion_configs::by_name(name).unwrap();
        let script = script::Script::new(&lang.spelling);
        let o = script.orthography();
        let dir = scratch(tag);
        let dump = dir.join("dump.jsonl");
        let text: Vec<String> = lines.iter().map(ToString::to_string).collect();
        std::fs::write(&dump, text.join("\n")).unwrap();
        let data = extract::extract(&lang, &o, &dump, false).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let found = families::families(&lang, &o, &data).unwrap();
        let entries = (data.iter().flat_map(|d| &d.lexemes))
            .map(|l| l.key.clone())
            .collect();
        let family = (found.family.iter())
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        (entries, family)
    }

    #[test]
    fn extracted_pages_and_links_join_families() {
        use serde_json::json;
        let noun = |w: &str, plural: &str| {
            json!({"word": w, "pos": "noun", "lang_code": "en",
                "forms": [{"form": plural, "tags": ["plural"]}], "senses": [{"tags": []}]})
        };
        // A page extraction reads no entry from (it has no table).
        let page = |w: &str, tags: &[&str], to: &[&str]| {
            let to: Vec<_> = to.iter().map(|t| json!({"word": t})).collect();
            json!({"word": w, "pos": "noun", "lang_code": "en",
                "senses": [{"tags": tags, "alt_of": to}]})
        };
        let of = families_of(
            "english",
            "pages",
            &[
                // A page without a table linking two nouns joins them.
                noun("colour", "colours"),
                noun("color", "colors"),
                page("culler", &["alt-of"], &["colour", "color"]),
                // A page with a table, a link at its top and no sense tags
                // joins the entry whose table lists it.
                noun("wolf", "wolves"),
                json!({"word": "wolfs", "pos": "noun", "lang_code": "en",
                    "form_of": [{"word": "wolf"}],
                    "forms": [{"form": "wolfses", "tags": ["plural"]}], "senses": [{"tags": []}]}),
                noun("werewolf", "wolfs"),
                // A link's target with no entry joins the entry whose table
                // lists it.
                page("sangg", &["alt-of"], &["sang"]),
                noun("sing", "sang"),
                // An initialism's link to one word is not followed.
                page("bbc", &["initialism"], &["broadcaster"]),
                noun("broadcaster", "broadcasters"),
                // A page listed only in a table's lemma cell is not joined.
                json!({"word": "rose", "pos": "noun", "lang_code": "en",
                    "forms": [{"form": "rosa", "tags": ["singular"]},
                              {"form": "roses", "tags": ["plural"]}],
                    "senses": [{"tags": []}]}),
                page("rosa", &["alt-of"], &["rosalind"]),
            ],
        );
        let family = |k: &str| of.get(k).cloned();
        assert_eq!(family("culler"), Some("color".into()));
        assert_eq!(family("colour"), Some("color".into()));
        assert_eq!(family("werewolf"), family("wolf"));
        assert_eq!(family("sing"), family("sangg"));
        assert!(family("sing").is_some());
        assert_ne!(family("bbc"), family("broadcaster"));
        assert_ne!(family("rose"), family("rosa"));
        assert!(family("rosa").is_some());
    }

    #[test]
    fn pages_no_part_reads_and_forms_naming_no_word_join_families() {
        use serde_json::json;
        let noun = |w: &str, plural: &str| {
            json!({"word": w, "pos": "noun", "lang_code": "en",
                "forms": [{"form": plural, "tags": ["plural"]}], "senses": [{"tags": []}]})
        };
        for pos in ["name", "phrase"] {
            // A page of a part of speech no part of English's reads, or
            // one that reads no entry from it, linking two nouns joins them.
            let (entries, of) = extracted(
                "english",
                pos,
                &[
                    noun("colour", "colours"),
                    noun("color", "colors"),
                    json!({"word": "culler", "pos": pos, "lang_code": "en",
                        "senses": [{"tags": ["alt-of"],
                                    "alt_of": [{"word": "colour"}, {"word": "color"}]}]}),
                ],
            );
            assert!(
                entries.contains("colour") && entries.contains("color"),
                "{pos}"
            );
            assert!(of.get("colour").is_some(), "{pos}");
            assert_eq!(of.get("colour"), of.get("color"), "{pos}");
        }
        // Two nouns sharing a plural whose page, without a table, is a form
        // of a word it does not name: joined through it.
        let (entries, of) = extracted(
            "english",
            "formless",
            &[
                noun("brother", "brethren"),
                noun("brethre", "brethren"),
                json!({"word": "brethren", "pos": "noun", "lang_code": "en",
                    "senses": [{"tags": ["form-of", "plural"]}]}),
            ],
        );
        assert!(!entries.contains("brethren"), "a page, not an entry");
        assert!(of.get("brother").is_some());
        assert_eq!(of.get("brother"), of.get("brethre"));
    }

    #[test]
    fn spellings_join_through_the_language_s_own_key() {
        use serde_json::json;
        // `Irak`, its table read, keyed as Turkish folds case: `ırak`, as a
        // page naming `ırak` keys its link.
        let (entries, of) = extracted(
            "turkish",
            "irak",
            &[
                json!({"word": "Irak", "pos": "noun", "lang_code": "tr",
                    "forms": [
                        {"form": "tr-infl-noun-c", "tags": ["inflection-template"], "source": "declension"},
                        {"form": "Irakı", "tags": ["accusative", "singular"], "source": "declension"},
                    ],
                    "senses": [{"tags": []}]}),
                json!({"word": "Irakk", "pos": "noun", "lang_code": "tr",
                    "senses": [{"tags": ["alt-of"], "alt_of": [{"word": "ırak"}]}]}),
            ],
        );
        assert_eq!(entries, BTreeSet::from(["ırak".to_string()]));
        assert_eq!(of.len(), 2, "{:?}", of.keys().collect::<Vec<_>>());
        let families: BTreeSet<&String> = of.values().collect();
        assert_eq!(families.len(), 1);
        // `Iūlius`, its table read, keyed as Latin folds `ū` and `j`: one
        // key with `Julius`, which a page names.
        let (entries, of) = extracted(
            "latin",
            "iulius",
            &[
                json!({"word": "Iūlius", "pos": "noun", "lang_code": "la",
                    "forms": [
                        {"form": "la-ndecl", "tags": ["inflection-template"], "source": "declension"},
                        {"form": "Iūlius", "tags": ["nominative", "singular"], "source": "declension"},
                        {"form": "Iūliī", "tags": ["genitive", "singular"], "source": "declension"},
                    ],
                    "senses": [{"tags": []}]}),
                json!({"word": "Iulus", "pos": "noun", "lang_code": "la",
                    "senses": [{"tags": ["alt-of"], "alt_of": [{"word": "Julius"}]}]}),
            ],
        );
        let latin = flexion_configs::by_name("latin").unwrap();
        let script = script::Script::new(&latin.spelling);
        let julius = extract::key(&script.orthography(), "Julius");
        assert_eq!(entries, BTreeSet::from([julius]));
        assert_eq!(of.len(), 2, "{:?}", of.keys().collect::<Vec<_>>());
        let families: BTreeSet<&String> = of.values().collect();
        assert_eq!(families.len(), 1);
    }

    #[test]
    fn sealed_entries_never_reach_the_loaded_data() {
        // Turkish adjectives learn from its nouns too (see `teachers`).
        let lang = flexion_configs::by_name("turkish").unwrap();
        let host = lang.parts.iter().position(|p| p.name == "noun").unwrap();
        let header = |dump: &str| Header {
            made_by: 1,
            dumps: vec![(dump.to_string(), 3, "0123456789abcdef".to_string())],
        };
        let dir = scratch("load");
        let list = families::list(&["ev".to_string(), "kedi".to_string()]);
        std::fs::write(dir.join("turkish.txt"), &list).unwrap();
        let pins = families::pin_line("turkish", &list, &header("Turkish.jsonl"));
        let sealed = of("turkish", &pins, &dir).unwrap().unwrap();
        let words = ["kedi", "ev", "göz", "el", "kedi"];
        let data: Vec<PosData> = (lang.parts.iter().enumerate())
            .map(|(i, _)| PosData {
                lexemes: (words.iter())
                    .map(|w| format!("{w}{}", if i == host { "" } else { "x" }))
                    .chain((i != host).then(|| "ev".to_string()))
                    .map(|w| noun(&w, Of::Own, Vec::new()))
                    .collect(),
                ..PosData::default()
            })
            .collect();
        // Made from other dumps: refused.
        assert!(sealed.split(&header("Other.jsonl"), data.clone()).is_err());
        let (kept, out) = sealed.split(&header("Turkish.jsonl"), data).unwrap();
        let is_sealed = |l: &Lexeme| sealed.keys.contains(&l.key);
        for (part, (k, s)) in lang.parts.iter().zip(kept.iter().zip(&out)) {
            assert!(!k.lexemes.iter().any(is_sealed), "{}", part.name);
            assert!(s.lexemes.iter().all(is_sealed), "{}", part.name);
            let taught = flexion_train::teachers(&lang, part, &kept, |_| true);
            assert!(!taught.into_iter().any(is_sealed), "{}", part.name);
        }
        assert_eq!(out[host].lexemes.len(), 3, "both kedi entries and ev");
        assert_eq!(kept[host].lexemes.len(), 2);
        // Another list under the pin, or none: refused, saying how to make one.
        std::fs::write(dir.join("turkish.txt"), "ev\n").unwrap();
        let refused = of("turkish", &pins, &dir).unwrap_err();
        assert!(refused.contains("xtask seal"), "{refused}");
        std::fs::remove_file(dir.join("turkish.txt")).unwrap();
        let refused = of("turkish", &pins, &dir).unwrap_err();
        assert!(refused.contains("xtask seal"), "{refused}");
        // A language not shipped, with no pin: no list; a shipped one
        // without a pin: refused.
        assert!(of("czech", &pins, &dir).unwrap().is_none());
        let refused = of("english", &pins, &dir).unwrap_err();
        assert!(refused.contains("no pin"), "{refused}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_list_is_written_whole_never_through_the_salt() {
        fn ask<'a>(salt_file: &'a Path, share: f64, to: &'a Path) -> Seal<'a> {
            Seal {
                salt_file,
                share,
                to,
            }
        }
        let dir = scratch("salt");
        let lang = flexion_configs::by_name("latin").unwrap();
        let data = vec![PosData::default(); lang.parts.len()];
        let header = Header {
            made_by: 1,
            dumps: vec![("Latin.jsonl".to_string(), 3, "0123456789abcdef".to_string())],
        };
        // The salt file named as the list: refused, the salt as it was.
        let alias = dir.join("latin.txt");
        std::fs::write(&alias, "pepper\n").unwrap();
        assert!(seal(&lang, &header, &data, &ask(&alias, 0.05, &dir)).is_err());
        assert_eq!(std::fs::read(&alias).unwrap(), b"pepper\n");
        let (salt, to) = (dir.join("salt"), dir.join("lists"));
        std::fs::write(&salt, "pepper\n").unwrap();
        seal(&lang, &header, &data, &ask(&salt, 0.05, &to)).unwrap();
        assert!(to.join("latin.txt").is_file());
        // A file at the run's own temporary name: never written to.
        let fresh = to.join(format!(".latin.txt.{}.new", std::process::id()));
        std::fs::write(&fresh, "theirs\n").unwrap();
        assert!(seal(&lang, &header, &data, &ask(&salt, 0.05, &to)).is_err());
        assert_eq!(std::fs::read(&fresh).unwrap(), b"theirs\n");
        std::fs::remove_file(&fresh).unwrap();
        // A list that can't be renamed into place: its temporary file goes.
        std::fs::remove_file(to.join("latin.txt")).unwrap();
        std::fs::create_dir_all(to.join("latin.txt").join("in")).unwrap();
        assert!(seal(&lang, &header, &data, &ask(&salt, 0.05, &to)).is_err());
        let left: Vec<_> = (std::fs::read_dir(&to).unwrap().flatten())
            .map(|e| e.file_name())
            .filter(|n| n != "latin.txt")
            .collect();
        assert!(left.is_empty(), "{left:?}");
        // And one whose temporary file can't be removed either: both
        // failures named, and where the file was left.
        let denied =
            |_: &Path| -> std::io::Result<()> { Err(std::io::ErrorKind::PermissionDenied.into()) };
        let e = publish(&fresh, &to.join("latin.txt"), b"x\n", denied).unwrap_err();
        let rename = to.join("latin.txt").display().to_string();
        assert!(e.starts_with(&rename), "{e}");
        assert!(
            e.contains(&format!("{} could not be removed", fresh.display())),
            "{e}"
        );
        assert!(e.contains("permission denied"), "{e}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_list_is_never_written_through_a_link_at_its_temporary_name() {
        let dir = scratch("link");
        let lang = flexion_configs::by_name("latin").unwrap();
        let data = vec![PosData::default(); lang.parts.len()];
        let header = Header {
            made_by: 1,
            dumps: vec![("Latin.jsonl".to_string(), 3, "0123456789abcdef".to_string())],
        };
        let (salt, to) = (dir.join("salt"), dir.join("lists"));
        std::fs::write(&salt, "pepper\n").unwrap();
        std::fs::create_dir_all(&to).unwrap();
        // A link to the salt at the run's own temporary name.
        let fresh = to.join(format!(".latin.txt.{}.new", std::process::id()));
        std::os::unix::fs::symlink(&salt, &fresh).unwrap();
        let ask = Seal {
            salt_file: &salt,
            share: 0.05,
            to: &to,
        };
        assert!(seal(&lang, &header, &data, &ask).is_err());
        assert_eq!(std::fs::read(&salt).unwrap(), b"pepper\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_share_outside_0_to_1_is_refused() {
        let dir = scratch("share");
        let lang = flexion_configs::by_name("latin").unwrap();
        let data = vec![PosData::default(); lang.parts.len()];
        let header = Header {
            made_by: 1,
            dumps: vec![("Latin.jsonl".to_string(), 3, "0123456789abcdef".to_string())],
        };
        // A salt of its own, apart from the list.
        let (salt, to) = (dir.join("salt"), dir.join("lists"));
        std::fs::write(&salt, "pepper\n").unwrap();
        let sealing = |share: f64| {
            let ask = Seal {
                salt_file: &salt,
                share,
                to: &to,
            };
            seal(&lang, &header, &data, &ask)
        };
        for share in [f64::NAN, 0.0, 1.0] {
            let e = sealing(share).unwrap_err();
            assert_eq!(e, "--share must be between 0 and 1", "{share}");
            assert!(!to.join("latin.txt").exists(), "{share}");
        }
        assert_eq!(sealing(0.05), Ok(()));
        assert!(to.join("latin.txt").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn outcome(word: usize, cell: usize, right: bool) -> eval::Outcome {
        eval::Outcome {
            word,
            cell,
            rank: right.then_some(0).or(Some(1)),
            top: 0.5,
            probability: 0.5,
            letters: right,
            seen: true,
            lemma: false,
            any: right,
            bits: 1.0,
            error: None,
            accentless: false,
            compatible: right,
            compatible_letters: right,
        }
    }

    #[test]
    fn totals_count_the_floor_on_the_grammar_s_forms_only() {
        let outcomes = [
            outcome(0, 1, true),
            outcome(0, 2, false),
            outcome(1, 1, true),
        ];
        let floor = |word, cell, right| eval::FloorOutcome {
            word,
            cell,
            right,
            compatible: right,
        };
        let floored = [
            floor(0, 1, false),
            floor(0, 2, true),
            floor(1, 1, true),
            // A form the grammar wasn't scored on.
            floor(1, 3, true),
        ];
        let t = totals(2, &outcomes, &floored);
        assert_eq!(
            t,
            Totals {
                words: 2,
                forms: 3,
                right: 2,
                floor: 2
            }
        );
        assert_eq!((t + t).forms, 6);
    }
}
