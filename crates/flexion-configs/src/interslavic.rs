//! Interslavic (Medžuslovjansky), a constructed language with no Wiktionary
//! tables: its words come from the official dictionary's export (see
//! [`read_dictionary`]).
//!
//! **Seed forms are not evidence.** Where a row gives no forms, the reader
//! writes the regular paradigm its part of speech prescribes, so that the
//! grammar has something to learn from. Those forms are the grammar's own
//! rules restated: scoring the grammar on them measures nothing. Every
//! lexeme made of them is marked [`SEED_SOURCE`] (see [`is_seed`]) and must
//! be left out of held-out accuracy; only [`ATTESTED_SOURCE`] forms count.

use flexion_train::extract::Lexeme;
use flexion_train::features;
use flexion_train::kaikki::{Entry, Form, Stats, Template};
use flexion_train::spec::{CustomSource, Hooks, Language, Merge, Spelling, TagPolicy};
use std::io::BufRead;
use std::path::Path;

/// The `source` of the forms a dictionary row lists itself.
pub const ATTESTED_SOURCE: &str = "interslavic-official";

/// The `source` of forms the reader writes from a row's part of speech,
/// and the template naming the lexemes made of them (see [`is_seed`]).
pub const SEED_SOURCE: &str = "interslavic-seed";

/// Whether a lexeme's forms were written by the reader rather than given by
/// the dictionary: never held-out evidence (see the module's docs).
pub fn is_seed(lexeme: &Lexeme) -> bool {
    lexeme.editors.template(SEED_SOURCE).next().is_some()
}

pub fn language() -> Language {
    Language {
        name: "interslavic",
        display: "Interslavic",
        wiktionary: "isv",
        version: "0.1.0",
        description: "Interslavic inflection for any word: declension and conjugation, learned from the official dictionary",
        features: features! {
            Case "Grammatical case." {
                Nominative "nom" ["nominative"], Genitive "gen" ["genitive"], Dative "dat" ["dative"],
                Accusative "acc" ["accusative"], Instrumental "ins" ["instrumental"],
                Locative "loc" ["locative"], Vocative "voc" ["vocative"],
            }
            Number "Grammatical number." { Singular "sg" ["singular"], Plural "pl" ["plural"] }
            Gender "Gender, the masculine split by animacy (which the accusative follows)." {
                MasculineAnimate "manim" ["masculine", "animate"],
                MasculineInanimate "minan" ["masculine", "inanimate"], Feminine "f" ["feminine"],
                Neuter "n" ["neuter"],
            }
            Person "Grammatical person." {
                First "1" ["first-person"], Second "2" ["second-person"], Third "3" ["third-person"],
            }
            Tense "Tense: the past is the l-participle (the auxiliary `jesm` is a word of its own)." {
                Present "pres" ["present"], Past "past" ["past"],
            }
        },
        parts: crate::tables(PARTS_OF_SPEECH, GROUPS),
        spelling: Spelling {
            fold_case: true,
            vowels: "aeiouyěåęųėȯ",
            ..Spelling::default()
        },
        tags: TagPolicy::default(),
        hooks: Box::new(InterslavicHooks),
        extra: None,
        readme_intro: "Latin script, in the standard orthography (`čšžě`; the etymological letters `åęųėȯ` too).\n",
        nonce: vec![("noun", "noun", "glorp"), ("verb", "verb", "glorpati")],
        editions: vec![],
        sources: vec![official_dictionary()],
    }
}

#[rustfmt::skip]
const PARTS_OF_SPEECH: &[crate::Part] = &[
    ["noun", "Nouns.", "", "noun Nominative Singular", "", "Gender"],
    ["adjective", "Adjectives.", "", "adjective Nominative MasculineInanimate Singular", "", ""],
    ["verb", "Verbs, cited by the infinitive.", "", "infinitive", "", ""],
];

#[rustfmt::skip]
const GROUPS: &[crate::GroupLine] = &[
    ["noun", "noun", "A noun in a case and number.", "Case Number"],
    ["adjective", "adjective", "An adjective agreeing in case, gender and number.", "Case Gender Number"],
    ["verb", "infinitive", "The infinitive.", "infinitive"],
    ["verb", "verb", "A verb in a tense, person and number.", "Tense Person Number"],
];

struct InterslavicHooks;

impl Hooks for InterslavicHooks {}

/// The official Interslavic dictionary's export.
pub fn official_dictionary() -> CustomSource {
    CustomSource {
        id: ATTESTED_SOURCE,
        name: "Official Interslavic Dictionary",
        file: "interslavic-words.tsv",
        license: "CC BY-SA 4.0",
        merge: Merge::NewWords,
        read: read_dictionary,
    }
}

/// Stream the dictionary's TSV export: a header naming its columns (`isv`
/// and `partOfSpeech` required, `addition` and `forms` read if there), then
/// a word a row. A row's `forms` (`tag+tag=form;…`) are given as they are;
/// without them, a regular word of a part of speech read here gets its
/// paradigm as a seed (see the module's docs) when `addition` is empty. A
/// row whose part of speech isn't one read here (or whose `addition` is
/// non-empty without explicit `forms`) is skipped. A row missing a declared
/// column, lacking its word or part of speech, or carrying malformed `forms`
/// is a failure; more than 0.1% of them is an error, since it means the
/// export's schema changed.
pub fn read_dictionary(path: &Path, emit: &mut dyn FnMut(Entry)) -> Result<Stats, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = std::io::BufReader::new(file).lines();
    let header = lines.next().transpose().map_err(|e| e.to_string())?;
    let header = header.unwrap_or_default();
    let header = header.trim_start_matches('\u{FEFF}');
    let columns: Vec<&str> = header.split('\t').map(str::trim).collect();
    let column = |name: &str| columns.iter().position(|c| *c == name);
    let (Some(isv), Some(pos)) = (column("isv"), column("partOfSpeech")) else {
        return Err(format!("{}: no isv, partOfSpeech columns", path.display()));
    };
    let (addition, forms) = (column("addition"), column("forms"));
    let mut stats = Stats::default();
    for line in lines {
        let line = line.map_err(|e| format!("{}: {e}", path.display()))?;
        if line.trim_matches(['\r', '\n']).is_empty() {
            continue;
        }
        stats.lines += 1;
        let cells: Vec<&str> = line.split('\t').map(str::trim).collect();
        let req = |i: Option<usize>| match i {
            Some(idx) => cells.get(idx).copied().ok_or(()),
            None => Ok(""),
        };
        let (Ok(word), Ok(part), Ok(add), Ok(listed)) =
            (req(Some(isv)), req(Some(pos)), req(addition), req(forms))
        else {
            stats.failures += 1;
            continue;
        };
        if word.is_empty() || part.is_empty() {
            stats.failures += 1;
            continue;
        }
        match entry(word, part, add, listed) {
            Ok(Some(entry)) => emit(entry),
            Ok(None) => {}
            Err(()) => stats.failures += 1,
        }
    }
    let (n, of) = (stats.failures, stats.lines);
    if n * 1000 > of {
        return Err(format!(
            "{}: {n} of {of} rows are malformed",
            path.display()
        ));
    }
    Ok(stats)
}

/// Parse a non-empty `forms` cell (`tag+tag=form;…`), rejecting malformed items.
fn parse_forms(listed: &str) -> Result<Vec<Form>, ()> {
    let mut out = Vec::new();
    for item in listed.split(';') {
        let item = item.trim();
        let Some((tags, word)) = item.split_once('=') else {
            return Err(());
        };
        let (tags, word) = (tags.trim(), word.trim());
        if tags.is_empty() || word.is_empty() {
            return Err(());
        }
        out.push(form(word, tags, Some(ATTESTED_SOURCE)));
    }
    if out.is_empty() { Err(()) } else { Ok(out) }
}

/// A row's entry: its listed forms, else its seed paradigm. Returns `Err(())`
/// when a non-empty `forms` field is malformed.
fn entry(word: &str, part: &str, addition: &str, listed: &str) -> Result<Option<Entry>, ()> {
    let word = word.to_lowercase();
    let Some(&[_, pos, gender, ..]) = PARADIGMS.iter().find(|p| p[0] == part) else {
        return Ok(None);
    };
    let (mut forms, seed) = if listed.is_empty() {
        if !addition.is_empty() || !word.chars().all(char::is_alphabetic) {
            return Ok(None);
        }
        let Some(seed_forms) = paradigm(part, &word) else {
            return Ok(None);
        };
        (seed_forms, true)
    } else {
        (parse_forms(listed)?, false)
    };
    if !gender.is_empty() {
        forms.push(form(&word, &format!("canonical {gender}"), None));
    }
    Ok(Some(Entry {
        word,
        pos: pos.to_string(),
        lang_code: "isv".to_string(),
        forms,
        senses: vec![],
        head_templates: vec![],
        inflection_templates: vec![Template {
            name: if seed { SEED_SOURCE } else { ATTESTED_SOURCE }.to_string(),
            args: Default::default(),
        }],
        tags: vec![],
        categories: vec![],
        hyphenations: vec![],
    }))
}

/// The dictionary's parts of speech read and their regular paradigms:
/// `(part of speech, the part read into, a noun's gender, the lemma's
/// ending, tags every form has, endings)`, the endings in [`slots`]' order
/// (`0`: none). A part with no endings is read, but given no seed.
#[rustfmt::skip]
const PARADIGMS: &[[&str; 6]] = &[
    ["m.inan.", "noun", "masculine inanimate", "", "", "0 a u 0 om u e y ov am y ami ah y"],
    ["m.anim.", "noun", "masculine animate", "", "", "0 a u a om u e i ov am ov ami ah i"],
    ["f.", "noun", "feminine", "a", "", "a y ě u oju ě o y 0 am y ami ah y"],
    ["n.", "noun", "neuter", "o", "", "o a u o om u o a 0 am a ami ah a"],
    ["adj.", "adjective", "", "y", "masculine animate", "y ogo omu ogo ym om y i yh ym yh ymi yh i"],
    ["adj.", "adjective", "", "y", "masculine inanimate", "y ogo omu y ym om y e yh ym e ymi yh e"],
    ["adj.", "adjective", "", "y", "feminine", "a oj oj u oju oj a e yh ym e ymi yh e"],
    ["adj.", "adjective", "", "y", "neuter", "o ogo omu o ym om o e yh ym e ymi yh e"],
    ["v.", "verb", "", "ati", "", "ati am aš aje amo ate ajut al al al ali ali ali"],
];

/// The tags of each of a paradigm's endings: a verb's infinitive, present
/// and past (the l-participle), else the cases in each number.
fn slots(part: &str) -> Vec<String> {
    let numbers = ["singular", "plural"];
    if part != "v." {
        let cases = "nominative genitive dative accusative instrumental locative vocative";
        let case = |n| cases.split(' ').map(move |c| format!("{c} {n}"));
        return numbers.into_iter().flat_map(case).collect();
    }
    let person = |t, n| ["first", "second", "third"].map(|p| format!("{t} {p}-person {n}"));
    let tense = move |t| numbers.into_iter().flat_map(move |n| person(t, n));
    let finite = ["present", "past"].into_iter().flat_map(tense);
    std::iter::once("infinitive".to_string())
        .chain(finite)
        .collect()
}

/// A form, its tags separated by `+` or spaces.
fn form(form: &str, tags: &str, source: Option<&str>) -> Form {
    let tags = tags.split(['+', ' ']).filter(|t| !t.is_empty());
    Form {
        form: form.trim().into(),
        tags: tags.map(Into::into).collect(),
        source: source.map(Into::into),
        raw_tags: vec![],
    }
}

/// The regular paradigm of `word`, its forms [`SEED_SOURCE`]'s, if its ending is one
/// [`PARADIGMS`] has, after a hard consonant (`grad`, `žena`, `dobry`,
/// `dělati`); not soft or velar stems, `-ovati`, `-iti`.
fn paradigm(part: &str, word: &str) -> Option<Vec<Form>> {
    let hard = |s: &&str| {
        let suffix = part == "v." && (s.ends_with("ov") || s.ends_with("ev"));
        s.chars().count() > 1 && s.ends_with(|c| "bdflmnprstvz".contains(c)) && !suffix
    };
    let mut out = Vec::new();
    for &[_, _, _, ending, tags, endings] in PARADIGMS.iter().filter(|p| p[0] == part) {
        let stem = word.strip_suffix(ending).filter(hard)?;
        for (slot, end) in slots(part).iter().zip(endings.split(' ')) {
            let end = end.trim_start_matches('0');
            out.push(form(
                &format!("{stem}{end}"),
                &format!("{slot} {tags}"),
                Some(SEED_SOURCE),
            ));
        }
    }
    (!out.is_empty()).then_some(out)
}
