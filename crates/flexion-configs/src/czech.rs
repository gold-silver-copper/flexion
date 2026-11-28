//! Czech, from Wiktionary's generated tables (`cs-ndecl`, `cs-adecl`, the
//! `cs-conj-*` classes, and `inflection-box-top`, which frames the irregular
//! verbs' tables in the same tags). Gender and aspect come from the head
//! line. Adjective tables leave the masculine and the number out of some
//! plural rows (see [`CzechHooks::repair`]).

use flexion_train::features;
use flexion_train::kaikki::Entry;
use flexion_train::spec::{Hooks, Language, Spelling, TagPolicy};

pub fn language() -> Language {
    crate::with_proper_nouns(Language {
        name: "czech",
        display: "Czech",
        wiktionary: "cs",
        version: "0.1.0",
        description: "Czech inflection for any word: declension and conjugation, with confidence scores, learned from Wiktionary",
        features: features! {
            Case "Grammatical case." {
                Nominative "nom" ["nominative"], Genitive "gen" ["genitive"],
                Dative "dat" ["dative"], Accusative "acc" ["accusative"],
                Vocative "voc" ["vocative"], Locative "loc" ["locative"],
                Instrumental "ins" ["instrumental"],
            }
            Number "Grammatical number." { Singular "sg" ["singular"], Plural "pl" ["plural"] }
            Gender "Gender of a noun, the masculine animate or inanimate." {
                MasculineAnimate "manim" ["masculine", "animate"],
                MasculineInanimate "minan" ["masculine", "inanimate"],
                Feminine "f" ["feminine"], Neuter "n" ["neuter"],
            }
            Agreement "The gender an adjective or participle agrees with: a form naming no gender is every gender's." (all) {
                MasculineAnimate "manim" ["masculine"] !["inanimate"],
                MasculineInanimate "minan" ["masculine"] !["animate"],
                Feminine "f" ["feminine"], Neuter "n" ["neuter"],
            }
            Aspect "Verbal aspect." {
                Imperfective "impf" ["imperfective"], Perfective "pf" ["perfective"],
            }
            Person "Grammatical person." {
                First "1" ["first-person"], Second "2" ["second-person"], Third "3" ["third-person"],
            }
            Participle "The adjectival participles (citation forms)." {
                Active "act" ["active"], Passive "pass" ["passive"],
            }
            Tense "Tense of a transgressive." { Present "pres" ["present"], Past "past" ["past"] }
            Transgressive "What a transgressive agrees with." {
                Masculine "m" ["masculine", "singular"], FeminineNeuter "fn" ["feminine", "singular"],
                Plural "pl" ["plural"],
            }
        },
        parts: crate::templated(
            crate::tables(PARTS, GROUPS),
            &[
                &["cs-ndecl"],
                &["cs-adecl"],
                &["cs-conj-*", "inflection-box-top"],
            ],
        ),
        spelling: Spelling {
            fold_case: true,
            vowels: "aáeéěiíoóuúůyý",
            ..Spelling::default()
        },
        tags: TagPolicy {
            soft: crate::SOFT.to_vec(),
            // Short adjectives (`smuten`) are a few dozen words' bookish forms.
            exclude: [&TagPolicy::default().exclude[..], &["short-form"]].concat(),
            ..TagPolicy::default()
        },
        hooks: Box::new(CzechHooks),
        extra: None,
        readme_intro: "Czech, as written.\n",
        nonce: vec![("noun", "noun", "kuzdra"), ("verb", "present", "glokovat")],
        editions: vec![],
        sources: vec![],
    })
}

#[rustfmt::skip]
const PARTS: &[crate::Part] = &[
    ["noun", "Nouns.", "noun", "noun Nominative Singular", "noun Genitive Singular", "Gender"],
    ["adjective", "Adjectives.", "adj", "adjective Nominative MasculineInanimate Singular", "", ""],
    ["verb", "Verbs, cited by the infinitive.", "verb", "infinitive", "present First Singular", "Aspect"],
];

#[rustfmt::skip]
const GROUPS: &[crate::GroupLine] = &[
    ["noun", "noun", "A noun in a case and number.", "Case Number"],
    ["adjective", "adjective", "An adjective agreeing in case, gender and number.", "Case Agreement Number"],
    ["verb", "infinitive", "The infinitive.", "infinitive"],
    ["verb", "present", "The present (a perfective verb's is its future).", "Person Number indicative present"],
    ["verb", "imperative", "The imperative.", "Person Number imperative"],
    ["verb", "past", "The past (l-) participle.", "Agreement Number participle past !transgressive !adjectival"],
    ["verb", "passive", "The short passive participle.", "Agreement Number participle passive !adjectival"],
    ["verb", "participle", "An adjectival participle's citation form; decline it with `adjective`.", "Participle adjectival participle"],
    ["verb", "transgressive", "A transgressive (adverbial participle).", "Tense Transgressive transgressive"],
    ["verb", "verbal_noun", "The verbal noun (`prošení`).", "noun-from-verb"],
];

struct CzechHooks;

impl Hooks for CzechHooks {
    fn form_ok(&self, _pos: &str, _lemma: &str, form: &str) -> bool {
        crate::one_word(form)
    }

    /// Adjective tables write the nominative plural's masculine inanimate
    /// (and feminine) columns without `plural` (`inanimate nominative`), and
    /// the masculine's accusative plural, which is the feminine's, only as
    /// the feminine's: both are filled in.
    fn repair(&self, pos: &str, entry: &mut Entry) {
        if pos != "adjective" {
            return;
        }
        for f in entry.forms.iter_mut().filter(|f| f.source.is_some()) {
            let has = |t: &str| f.tags.iter().any(|x| x == t);
            let cased = ["nominative", "accusative"].iter().any(|t| has(t));
            if cased && !has("singular") && !has("plural") {
                f.tags.push("plural".into());
            }
            let has = |t: &str| f.tags.iter().any(|x| x == t);
            let gendered =
                has("animate") || has("inanimate") || has("accusative") && has("feminine");
            if !has("masculine") && has("plural") && gendered {
                f.tags.push("masculine".into());
            }
        }
    }

    /// Gender from the noun's head line (`cs-noun|m-in`), aspect from the
    /// verb's (`cs-verb|a=pf`).
    fn inherent_tags(&self, entry: &Entry) -> Vec<String> {
        let Some(head) = entry.head_templates.first() else {
            return vec![];
        };
        let arg = |k: &str| head.args.get(k).and_then(|v| v.as_str()).unwrap_or("");
        let tags: &[&str] = match head.name.as_str() {
            "cs-verb" => match arg("a") {
                "impf" => &["imperfective"],
                "pf" => &["perfective"],
                _ => &[],
            },
            _ => match arg("1")
                .split([',', '-'])
                .take(2)
                .collect::<Vec<_>>()
                .as_slice()
            {
                ["m", "an"] => &["masculine", "animate"],
                ["m", "in"] => &["masculine", "inanimate"],
                ["f", ..] => &["feminine"],
                ["n", ..] => &["neuter"],
                _ => &[],
            },
        };
        tags.iter().map(|t| t.to_string()).collect()
    }
}
