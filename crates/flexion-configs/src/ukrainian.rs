//! Ukrainian, from Wiktionary's generated tables (`uk-ndecl`, `uk-adecl`,
//! `uk-conj`). Stress is marked and dropped, as in Russian. A noun's gender
//! and animacy, and a verb's aspect, are tagged on the entry; the
//! conjugation's analytic rows (`бути` + past, `би` + past) are
//! `error-unrecognized-form` and dropped. The perfective future is read as
//! the present is (see [`UkrainianHooks::repair`]).

use flexion_train::features;
use flexion_train::kaikki::Entry;
use flexion_train::spec::{Hooks, Language, Spelling, TagPolicy};

pub fn language() -> Language {
    crate::with_proper_nouns(Language {
        name: "ukrainian",
        display: "Ukrainian",
        wiktionary: "uk",
        version: "0.1.0",
        description: "Ukrainian inflection for any word: declension and conjugation, with confidence scores, learned from Wiktionary",
        features: features! {
            Case "Grammatical case." {
                Nominative "nom" ["nominative"], Genitive "gen" ["genitive"],
                Dative "dat" ["dative"], Accusative "acc" ["accusative"],
                Instrumental "ins" ["instrumental"], Locative "loc" ["locative"],
                Vocative "voc" ["vocative"],
            }
            Number "Grammatical number." { Singular "sg" ["singular"], Plural "pl" ["plural"] }
            Gender "Gender of a noun." {
                Masculine "m" ["masculine"], Feminine "f" ["feminine"], Neuter "n" ["neuter"],
            }
            NounAnimacy "Animacy of a noun: a person, an animal, or neither." {
                Personal "pers" ["person"], Animal "anml" ["animal-not-person"],
                Inanimate "inan" ["inanimate"],
            }
            Agreement "What an adjective or past-tense verb agrees with: a singular gender, or the plural." (all) {
                Masculine "m" ["masculine"] !["plural"], Feminine "f" ["feminine"] !["plural"],
                Neuter "n" ["neuter"] !["plural"], Plural "pl" ["plural"],
            }
            Animacy "Animacy: an adjective's accusative follows it." (all) {
                Animate "anim" ["animate"], Inanimate "inan" ["inanimate"],
            }
            Aspect "Verbal aspect." {
                Imperfective "impf" ["imperfective"], Perfective "pf" ["perfective"],
            }
            Person "Grammatical person." {
                First "1" ["first-person"], Second "2" ["second-person"], Third "3" ["third-person"],
            }
            Participle "The adjectival participles (citation forms)." {
                PresentActive "pres.act" ["active", "present"], PastActive "past.act" ["active", "past"],
                PresentPassive "pres.pass" ["passive", "present"], PastPassive "past.pass" ["passive", "past"],
            }
            Tense "Tense of an adverbial participle." { Present "pres" ["present"], Past "past" ["past"] }
        },
        parts: crate::templated(
            crate::tables(PARTS, GROUPS),
            &[&["uk-ndecl"], &["uk-adecl"], &["uk-conj"]],
        ),
        spelling: Spelling {
            fold_case: true,
            vowels: "аеєиіїоуюя",
            strip_marks: "\u{301}\u{300}",
            ..Spelling::default()
        },
        tags: TagPolicy {
            soft: crate::SOFT.to_vec(),
            ..TagPolicy::default()
        },
        hooks: Box::new(UkrainianHooks),
        extra: None,
        readme_intro: "Cyrillic. Input may leave out the stress marks.\n",
        nonce: vec![
            ("noun", "noun", "глокость"),
            ("verb", "non_past", "будлати"),
        ],
        editions: vec![],
        sources: vec![],
    })
}

#[rustfmt::skip]
const PARTS: &[crate::Part] = &[
    ["noun", "Nouns.", "noun", "noun Nominative Singular", "noun Genitive Singular", "Gender NounAnimacy"],
    ["adjective", "Adjectives, and participles (which decline as adjectives).", "adj verb", "adjective Nominative Masculine Inanimate", "", ""],
    ["verb", "Verbs, cited by the infinitive.", "verb", "infinitive", "non_past First Singular", "Aspect"],
];

#[rustfmt::skip]
const GROUPS: &[crate::GroupLine] = &[
    ["noun", "noun", "A noun in a case and number.", "Case Number"],
    ["adjective", "adjective", "An adjective agreeing in case, gender or plural, and animacy.", "Case Agreement Animacy"],
    ["verb", "infinitive", "The infinitive.", "infinitive"],
    ["verb", "non_past", "The non-past: present for imperfective verbs, future for perfective ones (`пошлю`).", "Person Number present !adverbial !active !passive"],
    ["verb", "future", "The imperfective future (`матиму`).", "Person Number future"],
    ["verb", "past", "The past tense.", "Agreement past !adverbial !active !passive"],
    ["verb", "imperative", "The imperative.", "Person Number imperative"],
    ["verb", "participle", "An adjectival participle's citation form; decline it with `adjective`.", "Participle !adverbial"],
    ["verb", "gerund", "An adverbial participle.", "Tense adverbial"],
];

struct UkrainianHooks;

impl Hooks for UkrainianHooks {
    fn form_ok(&self, _pos: &str, _lemma: &str, form: &str) -> bool {
        crate::one_word(form)
    }

    /// The perfective future is a perfective verb's present in form
    /// (`пошлю` as `маю`): tagged `present`. A verb of both aspects
    /// (`родити`) tags none: its `future` rows (`ро́димо`) are that
    /// non-past, and its rows with no tense (`роди́тимемо`) the
    /// imperfective future.
    fn repair(&self, pos: &str, entry: &mut Entry) {
        if pos != "verb" {
            return;
        }
        for f in entry.forms.iter_mut().filter(|f| f.source.is_some()) {
            let has = |t: &str| f.tags.iter().any(|x| x == t);
            if !f.tags.iter().any(|t| t.ends_with("-person")) || has("imperative") {
                continue;
            }
            if has("future") && !has("imperfective") {
                f.tags.retain(|t| t != "future");
                f.tags.push("present".into());
            } else if !has("future") && !has("present") && !has("past") && !has("conditional") {
                f.tags.push("future".into());
            }
        }
    }
}
