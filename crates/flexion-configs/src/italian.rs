//! Italian. Verb forms come from Wiktionary's generated tables (`it-conj`,
//! and `it-conj-rfc` for reflexive verbs); nouns, adjectives and determiners
//! have none, so their forms are read from the head line (see
//! [`crate::romance`]). Past participles agree like adjectives, but the
//! conjugation table gives only the masculine singular: their other forms
//! come from the participles' own entries (`preso (feminine presa, …)`),
//! learned as a part of speech of their own.
//!
//! Wiktionary writes every Italian form the way a dictionary does, with the
//! stressed vowel and its quality marked (`prèndo`, `prendiàmo`, `và`).
//! Italian spelling writes an accent only on a final stressed vowel
//! (`città`, `perché`, `prenderò`) and on a few monosyllables (`dà`, `è`,
//! `più`), so every form is rewritten that way first (see [`standard`]).
//! The accents that remain are letters: `e` and `è` are different words, and
//! there is no stress model.
//!
//! A verb entry keeps only its first table: later ones give regional
//! conjugations (`fare`: `fone`, `fazzo`) without saying so in the tags.
//! Reflexive verbs (`lavarsi`) list their finite forms with the pronoun
//! (`mi lavo`), which goes: every verb's forms are the verb alone, and the
//! pronoun the caller's (`personal_pronoun` in `configs/extra/italian.rs` gives it).
//! Forms with attached pronouns stay as the table writes them
//! (`lavandosi`). Verbs with other attached pronouns (`andarsene`,
//! `farcela`) are idioms and left out.
//!
//! Hand-written extras (`configs/extra/italian.rs`): personal pronouns
//! (Wiktionary has no table for them), and the forms `bello`, `quello`,
//! `buono`, `santo` and `grande` take before a noun (`bel`, `begli`,
//! `buon`, `San`), which depend on how the noun begins and which Wiktionary
//! lists only for `bello`, in a table it can't read (see `table_to_head`).

use crate::romance;
use flexion_train::features;
use flexion_train::kaikki::Entry;
use flexion_train::spec::{FormSource, Group, Hooks, Language, PartOfSpeech, Spelling, TagPolicy};

/// Real but nonstandard forms: never trained on.
const SOFT: &[&str] = &[
    "alternative",
    "rare",
    "uncommon",
    "dated",
    "literary",
    "poetic",
    "nonstandard",
    "proscribed",
    "colloquial",
    "dialectal",
    "regional",
    "Tuscany",
    "Traditional",
    "traditional",
    "misspelling",
    "Internet",
];

const EXCLUDE: &[&str] = &[
    "obsolete",
    "archaic",
    "error-unknown-tag",
    "error-unrecognized-form",
];

/// Reflexive pronouns written before a verb form as separate words.
const PRONOUNS: &[&str] = &["mi", "ti", "si", "ci", "vi"];

/// Monosyllables Italian writes with an accent (to tell them from another
/// word: `dà` and `da`, `è` and `e`, or because the vowel is a final stressed
/// one after a glide: `più`, `può`).
const ACCENTED: &[&str] = &[
    "dà", "dì", "è", "là", "lì", "né", "sé", "sì", "tè", "ciò", "già", "giù", "più", "può", "piè",
    "diè", "scià", "fé", "ché",
];

pub fn language() -> Language {
    Language {
        name: "italian",
        display: "Italian",
        wiktionary: "it",
        version: "0.1.0",
        description: "Italian inflection for any word: noun plurals, adjective and participle agreement and conjugation, with confidence scores, learned from Wiktionary",
        features: features! {
            Degree "Degree of comparison." {
                Positive "pos" ["positive"],
                Comparative "comp" ["comparative"],
                Superlative "sup" ["superlative"],
            }
            Number "Grammatical number." {
                Singular "sg" [] !["plural"],
                Plural "pl" ["plural"],
            }
            Gender "Gender, for agreement." {
                Masculine "m" ["masculine"],
                Feminine "f" ["feminine"],
            }
            NounGender "The gender of a noun: masculine, feminine, or either by sense (`il cantante`, `la cantante`)." {
                Masculine "m" ["masculine"] !["feminine"],
                Feminine "f" ["feminine"] !["masculine"],
                Both "mf" ["masculine", "feminine"],
            }
            Tense "Tense and mood of a finite verb." {
                Present "pres" ["indicative", "present"],
                Imperfect "impf" ["indicative", "imperfect"],
                PastHistoric "past" ["historic", "past"],
                Future "fut" ["indicative", "future"],
                Conditional "cond" ["conditional"],
                PresentSubjunctive "subj" ["subjunctive", "present"],
                ImperfectSubjunctive "subj-impf" ["subjunctive", "imperfect"],
            }
            Person "Grammatical person." {
                First "1" ["first-person"],
                Second "2" ["second-person"],
                Third "3" ["third-person"],
            }
            Addressee "Whom an imperative addresses (`Lei` and `Loro` are the polite forms)." {
                Tu "tu" ["second-person", "singular"],
                Lei "lei" ["third-person", "singular"],
                Noi "noi" ["first-person", "plural"],
                Voi "voi" ["second-person", "plural"],
                Loro "loro" ["third-person", "plural"],
            }
            Participle "The participles." {
                Present "pres" ["present"],
                Past "past" ["past"],
            }
            Auxiliary "The auxiliary a verb forms its compound tenses with." {
                Avere "avere" ["auxiliary-avere"],
                Essere "essere" ["auxiliary-essere"],
            }
        },
        parts: vec![
            romance::noun_part(),
            romance::adjective_part(
                &["superlative", "before-noun"],
                vec![Group::new(
                    "superlative",
                    "The absolute superlative in `-issimo` (`bellissimo`), masculine singular.",
                    &[],
                    &["superlative"],
                    &[],
                )],
            ),
            PartOfSpeech {
                name: "verb",
                doc: "Verbs, reflexive verbs (`lavarsi`) included.",
                wiktionary: vec!["verb"],
                templates: vec!["it-conj*"],
                forms: FormSource::Tables,
                groups: vec![
                    Group::new(
                        "verb",
                        "A finite form. A reflexive verb's form comes without its pronoun (`lavarsi` → `lavo`, as in `mi lavo`).",
                        &["Tense", "Person", "Number"],
                        &[],
                        &["imperative", "participle", "infinitive", "gerund"],
                    ),
                    Group::new(
                        "imperative",
                        "The affirmative imperative (`prendi`, `prenda`, `prendiamo`, `prendete`, `prendano`).",
                        &["Addressee"],
                        &["imperative"],
                        &["negative"],
                    ),
                    Group::new(
                        "negative_imperative",
                        "The negative imperative, written after `non` (`non prendere`).",
                        &["Addressee"],
                        &["imperative", "negative"],
                        &[],
                    ),
                    Group::new("infinitive", "The infinitive.", &[], &["infinitive"], &[]),
                    Group::new("gerund", "The gerund (`prendendo`).", &[], &["gerund"], &[]),
                    Group::new(
                        "participle",
                        "A participle (the past participle in the masculine singular; [`crate::agreeing_participle`] makes it agree).",
                        &["Participle"],
                        &["participle"],
                        &[],
                    ),
                ],
                lemma: Some(("infinitive", vec![])),
                citation: vec![
                    ("verb", vec!["Present", "First", "Singular"]),
                    ("verb", vec!["PastHistoric", "First", "Singular"]),
                    ("participle", vec!["Past"]),
                ],
                inherent: vec!["Auxiliary"],
                ..PartOfSpeech::default()
            },
            romance::participle_part(
                "A past participle (given in the masculine singular: `preso`) agreeing in gender and number (`prese`).",
            ),
            romance::determiner_part(
                "Determiners and numerals that agree in gender and number (`questo`, `tutto`, `mio`, `uno`).",
                &["det", "num", "article"],
                &["superlative", "before-noun"],
            ),
            crate::adverb(),
        ],
        spelling: Spelling {
            case: Some(&[]),
            vowels: "aeiouàèéìíòóùú",
            ..Spelling::default()
        },
        tags: TagPolicy {
            soft: SOFT.to_vec(),
            exclude: EXCLUDE.to_vec(),
            ..TagPolicy::default()
        },
        hooks: Box::new(ItalianHooks),
        extra: Some(include_str!("../extra/italian.rs")),
        readme_intro: README,
        nonce: vec![
            ("noun", "noun", "glorpo"),
            ("noun", "noun", "blicchessa"),
            ("noun", "noun", "flurmione"),
            ("adjective", "adjective", "glorposo"),
            ("adjective", "adjective", "blicale"),
            ("verb", "verb", "glorpare"),
            ("verb", "verb", "blicere"),
            ("verb", "verb", "fluttire"),
            ("verb", "verb", "riglorpare"),
        ],
        editions: vec![],
    }
}

/// A form in standard spelling: Wiktionary's dictionary marks (`prèndo`,
/// `prendiàmo`, `và`, `dà'`) dropped, except on a final stressed vowel of a
/// longer word (`prenderò`) and on the monosyllables written with one.
pub fn standard(form: &str) -> String {
    form.split(' ')
        .map(standard_word)
        .collect::<Vec<_>>()
        .join(" ")
}

fn standard_word(word: &str) -> String {
    use unicode_normalization::UnicodeNormalization as _;
    let word: String = word.nfc().collect();
    let plain = |c: char| match c {
        'à' => 'a',
        'è' | 'é' => 'e',
        'ì' | 'í' => 'i',
        'ò' | 'ó' => 'o',
        'ù' | 'ú' => 'u',
        'À' => 'A',
        'È' | 'É' => 'E',
        'Ì' | 'Í' => 'I',
        'Ò' | 'Ó' => 'O',
        'Ù' | 'Ú' => 'U',
        _ => c,
    };
    let is_vowel = |c: char| "aeiouAEIOU".contains(plain(c));
    let is_accented = |c: char| plain(c) != c;
    let is_high = |c: char| matches!(plain(c), 'i' | 'u' | 'I' | 'U');
    let chars: Vec<char> = word.chars().collect();
    // `u` after `q` is part of the `qu` onset (`quà`, `quì`), not a vowel nucleus.
    let is_qu = |i: usize| {
        matches!(chars.get(i), Some('u' | 'U'))
            && i.checked_sub(1)
                .and_then(|p| chars.get(p))
                .is_some_and(|&p| matches!(p, 'q' | 'Q'))
    };
    // Adjacent vowels form a hiatus (separate syllable groups) when both are
    // non-high (`creò`, `beò`) or when the second is a stressed high vowel
    // (`fluì`, `fruì`, `bruì`).
    let groups = chars
        .iter()
        .enumerate()
        .filter(|&(i, &c)| {
            if !is_vowel(c) || is_qu(i) {
                return false;
            }
            let prev = i.checked_sub(1).and_then(|p| {
                (!is_qu(p))
                    .then(|| chars.get(p).copied())
                    .flatten()
                    .filter(|&p| is_vowel(p))
            });
            match prev {
                None => true,
                Some(p) => (!is_high(p) && !is_high(c)) || (is_high(c) && is_accented(c)),
            }
        })
        .count();
    let lower = word.to_lowercase();
    let keep_final = groups > 1 || ACCENTED.contains(&lower.as_str());
    let last = chars.len().saturating_sub(1);
    chars
        .iter()
        .enumerate()
        .map(|(i, &c)| if i == last && keep_final { c } else { plain(c) })
        .collect()
}

/// `bello`, the one adjective with a table, writes its forms there, tagged
/// `error-unrecognized-form`, with the forms before a noun after the plain
/// ones (`bello`, `bel`, `bell'`): the first form of each gender and number
/// becomes a head-line form, as for every other adjective.
fn table_to_head(entry: &mut Entry) {
    let mut seen: Vec<Vec<String>> = Vec::new();
    let mut moved = Vec::new();
    for f in entry.forms.iter().filter(|f| f.source.is_some()) {
        let mut tags: Vec<String> = f
            .tags
            .iter()
            .filter(|t| matches!(t.as_str(), "masculine" | "feminine" | "plural"))
            .cloned()
            .collect();
        tags.sort();
        if tags.iter().any(|t| t != "plural") && !seen.contains(&tags) {
            seen.push(tags.clone());
            if f.form != entry.word {
                moved.push(flexion_train::kaikki::Form {
                    form: f.form.clone(),
                    tags,
                    ..Default::default()
                });
            }
        }
    }
    entry.forms.retain(|f| f.source.is_none());
    entry.forms.extend(moved);
}

/// An article's table (`il`: `il`, `lo (l')`, `i`, `gli`, `la (l')`, `le`):
/// each cell's spellings in the table's order, the citation form first
/// (`il|lo|l'`, `i|gli`), in place of the head line's. Which one a noun
/// takes is the next word's, not the article's. An entry with another
/// article's table (`lo`, `la` with `il`'s) is a form of it, and goes.
fn article_table(entry: &mut Entry) {
    let meta = |f: &flexion_train::kaikki::Form| {
        f.tags
            .iter()
            .any(|t| t == "table-tags" || t == "inflection-template")
    };
    let table: Vec<flexion_train::kaikki::Form> = entry
        .forms
        .iter()
        .filter(|f| f.source.is_some() && !meta(f))
        .flat_map(|f| {
            let spellings = f
                .form
                .split(['(', ')'])
                .map(str::trim)
                .filter(|w| !w.is_empty());
            spellings
                .map(|w| flexion_train::kaikki::Form {
                    form: w.to_string(),
                    tags: f.tags.clone(),
                    ..Default::default()
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let Some(first) = table.first() else {
        return;
    };
    if first.form != entry.word {
        entry.forms.clear();
        return;
    }
    entry
        .forms
        .retain(|f| f.source.is_none() && f.tags.iter().any(|t| t == "canonical"));
    entry.forms.extend(table);
}

struct ItalianHooks;

/// Letters, an apostrophe after a truncated imperative (`da'`, `fa'`), and
/// hyphens between letters for nouns and adjectives.
fn italian_word(pos: &str, w: &str) -> bool {
    let body = w.strip_suffix('\'').unwrap_or(w);
    !body.is_empty()
        && !body.starts_with('-')
        && !body.ends_with('-')
        && body
            .chars()
            .all(|c| c.is_alphabetic() || (c == '-' && pos != "verb"))
}

impl Hooks for ItalianHooks {
    /// Verbs end in `-re`, or `-rsi` for reflexive ones: idioms with other
    /// attached pronouns (`andarsene`, `farcela`) are left out.
    fn lemma_ok(&self, pos: &str, lemma: &str) -> bool {
        italian_word(pos, lemma)
            && !lemma.ends_with('\'')
            && (pos != "verb" || lemma.ends_with("re") || lemma.ends_with("rsi"))
    }

    fn form_ok(&self, pos: &str, _lemma: &str, form: &str) -> bool {
        italian_word(pos, form)
    }

    /// Every form in standard spelling (see [`standard`]); head lines for
    /// nouns, adjectives, participles and determiners (see
    /// [`crate::romance`]); a reflexive verb's forms without the pronoun.
    fn repair(&self, pos: &str, entry: &mut Entry) {
        for f in entry.forms.iter_mut() {
            f.form = standard(&f.form);
        }
        let register = [SOFT, EXCLUDE].concat();
        match pos {
            "noun" => romance::noun(entry, &register),
            "adjective" => {
                table_to_head(entry);
                romance::adjective(entry, &register);
            }
            // Participles Wiktionary calls invariable belong to intransitive
            // verbs, which never make them agree: they have no agreeing forms.
            "participle" => {
                if entry
                    .head_templates
                    .first()
                    .is_some_and(|h| h.name == "it-pp" && !h.expansion.contains("invariable"))
                {
                    romance::adjective(entry, &register);
                } else {
                    entry.forms.clear();
                }
            }
            "determiner" => {
                article_table(entry);
                if romance::agrees(entry) {
                    romance::adjective(entry, &register);
                } else {
                    entry.forms.clear();
                }
            }
            "verb" => {
                romance::first_table(entry);
                romance::strip_pronouns(entry, PRONOUNS);
            }
            _ => {}
        }
    }

    /// Gender from a noun's head line, the auxiliary from a verb's table.
    fn inherent_tags(&self, entry: &Entry) -> Vec<String> {
        let mut out = romance::noun_gender(entry);
        if let Some(aux) = entry
            .forms
            .iter()
            .find(|f| f.source.is_some() && f.tags.iter().any(|t| t == "auxiliary"))
            && matches!(aux.form.as_str(), "avere" | "essere")
        {
            out.push(format!("auxiliary-{}", aux.form));
        }
        out
    }
}

const README: &str = include_str!("../readme/italian.md");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_preserves_final_accent_across_hiatus_and_drops_monosyllables() {
        assert_eq!(standard("creò"), "creò");
        assert_eq!(standard("beò"), "beò");
        assert_eq!(standard("fluì"), "fluì");
        assert_eq!(standard("fruì"), "fruì");
        assert_eq!(standard("bruì"), "bruì");
        assert_eq!(standard("diè"), "diè");
        assert_eq!(standard("prenderò"), "prenderò");
        assert_eq!(standard("può"), "può");
        assert_eq!(standard("Può"), "Può");
        assert_eq!(standard("già"), "già");
        assert_eq!(standard("Già"), "Già");
        assert_eq!(standard("più"), "più");
        assert_eq!(standard("fà"), "fa");
        assert_eq!(standard("fa\u{300}"), "fa");
        assert_eq!(standard("quà"), "qua");
        assert_eq!(standard("quì"), "qui");
        assert_eq!(standard("qui\u{300}"), "qui");
        assert_eq!(standard("pàdre"), "padre");
    }
}
