//! English. The editorial policy (which forms count, which tags make a form
//! nonstandard, which multi-word degree forms are admissible) is carried over
//! from the hand-maintained `english` 0.4 extractor.

use flexion_train::features;
use flexion_train::kaikki::Entry;
use flexion_train::spec::{FormSource, Hooks, Language, Spelling, TagPolicy};

pub fn language() -> Language {
    crate::with_proper_nouns(Language {
        name: "english",
        display: "English",
        wiktionary: "en",
        version: "0.5.0",
        description: "English inflection for any word: noun plurals, verb forms, comparatives and superlatives, with confidence scores, learned from Wiktionary",
        features: features! {
            Number "Grammatical number." {
                Singular "sg" ["singular"],
                Plural "pl" ["plural"],
            }
            VerbForm "A verb's form." {
                Infinitive "inf" ["infinitive"],
                ThirdSingular "3sg" ["third-person", "singular", "present"] !["participle"],
                Past "past" ["past"] !["participle"],
                PresentParticiple "prp" ["participle", "present"],
                PastParticiple "pp" ["participle", "past"],
            }
            Degree "Degree of comparison." {
                Positive "pos" ["positive"],
                Comparative "comp" ["comparative"],
                Superlative "sup" ["superlative"],
            }
        },
        parts: crate::tables(FormSource::All, PARTS),
        spelling: Spelling {
            case: Some(&[]),
            vowels: "aeiouy",
            ..Spelling::default()
        },
        tags: TagPolicy {
            exclude: vec![
                "obsolete",
                "archaic",
                "error-unknown-tag",
                "error-unrecognized-form",
            ],
            soft: vec![
                "dialectal",
                "alternative",
                "nonstandard",
                "humorous",
                "feminine",
                "pronunciation-spelling",
                "rare",
                "dated",
                "informal",
                "sometimes",
                "colloquial",
            ],
            ..TagPolicy::default()
        },
        hooks: Box::new(EnglishHooks),
        extra: Some(include_str!("../extra/english.rs")),
        readme_intro: README,
        nonce: vec![
            ("noun", "noun", "glorp"),
            ("noun", "noun", "wug"),
            ("noun", "noun", "blick"),
            ("noun", "noun", "fireman"),
            ("noun", "noun", "octopus"),
            ("verb", "verb", "spling"),
            ("verb", "verb", "frobnicate"),
            ("verb", "verb", "blick"),
            ("verb", "verb", "vomit"),
            ("verb", "verb", "lie"),
            ("adjective", "adjective", "glorpy"),
            ("adjective", "adjective", "flinderish"),
            ("adverb", "adverb", "glorpily"),
        ],
        editions: vec![],
    })
}

#[rustfmt::skip]
const PARTS: &[crate::PartSpec] = &[
    (["noun", "Nouns.", "noun", "", "noun Singular", "noun Plural", ""], &[
        ["noun", "A noun in the given number.", "Number"],
    ]),
    (["verb", "Verbs.", "verb", "", "verb Infinitive", "verb Past; verb PastParticiple", ""], &[
        ["verb", "A verb form.", "VerbForm"],
    ]),
    (["adjective", "Adjectives.", "adj", "", "adjective Positive", "adjective Comparative; adjective Superlative", ""], &[
        ["adjective", "An adjective in the given degree.", "Degree"],
    ]),
    (["adverb", "Adverbs.", "adv", "", "adverb Positive", "adverb Comparative; adverb Superlative", ""], &[
        ["adverb", "An adverb in the given degree.", "Degree"],
    ]),
];

struct EnglishHooks;

/// The single-word, ASCII-letters-only lemma policy of `english` 0.4.
fn plain_word(w: &str) -> bool {
    !w.is_empty() && w.bytes().all(|b| b.is_ascii_alphabetic())
}

impl Hooks for EnglishHooks {
    fn lemma_ok(&self, _pos: &str, lemma: &str) -> bool {
        plain_word(lemma)
    }

    fn form_ok(&self, pos: &str, lemma: &str, form: &str) -> bool {
        if plain_word(form) {
            return true;
        }
        // Degree forms may be periphrastic: "more fun", locational "farther
        // downhill", participial "better known".
        matches!(pos, "adjective" | "adverb")
            && [
                "more", "most", "farther", "further", "farthest", "furthest", "better", "best",
            ]
            .iter()
            .any(|w| form.strip_prefix(w).and_then(|r| r.strip_prefix(' ')) == Some(lemma))
    }

    fn inherent_tags(&self, _entry: &Entry) -> Vec<String> {
        Vec::new()
    }
}

const README: &str = include_str!("../readme/english.md");
