//! Bulgarian, from Wiktionary's generated tables (`bg-ndecl`, `bg-adecl`,
//! `bg-conj`; the pre-1945 spelling's `bg-ndecl-pre1945` is not read). Nouns
//! and adjectives inflect for definiteness: the masculine singular's full
//! article (subjective, `градът`) and short one (objective, `града`) are two
//! cells, every other definite form one. Stress is marked and dropped. The
//! tables of adjectives that don't compare tag their positive `comparative`
//! (see [`BulgarianHooks::repair`]).

use flexion_train::features;
use flexion_train::kaikki::Entry;
use flexion_train::spec::{Hooks, Language, Spelling, TagPolicy};

pub fn language() -> Language {
    Language {
        name: "bulgarian",
        display: "Bulgarian",
        wiktionary: "bg",
        version: "0.1.0",
        description: "Bulgarian inflection for any word: definite forms and conjugation, with confidence scores, learned from Wiktionary",
        features: features! {
            Number "Grammatical number." { Singular "sg" ["singular"], Plural "pl" ["plural"] }
            Definiteness "Definiteness: the subjective (full) article, or the masculine's objective (short) one." {
                Indefinite "indef" ["indefinite"], Definite "def" ["definite"] !["objective"],
                Objective "obj" ["definite", "objective"],
            }
            Gender "Gender of a noun." {
                Masculine "m" ["masculine"], Feminine "f" ["feminine"], Neuter "n" ["neuter"],
            }
            Agreement "What an adjective or participle agrees with: a singular gender, or the plural." {
                Masculine "m" ["masculine"] !["plural"], Feminine "f" ["feminine"] !["plural"],
                Neuter "n" ["neuter"] !["plural"], Plural "pl" ["plural"],
            }
            Aspect "Verbal aspect." {
                Imperfective "impf" ["imperfective"], Perfective "pf" ["perfective"],
            }
            Person "Grammatical person." {
                First "1" ["first-person"], Second "2" ["second-person"], Third "3" ["third-person"],
            }
            Participle "The adjectival participles." {
                PresentActive "pres.act" ["active", "present"], Aorist "aor" ["active", "aorist"],
                Imperfect "impf" ["active", "imperfect"], PastPassive "past.pass" ["passive", "past"],
            }
        },
        parts: crate::templated(
            crate::tables(PARTS, GROUPS),
            &[&["bg-ndecl"], &["bg-adecl"], &["bg-conj"]],
        ),
        spelling: Spelling {
            fold_case: true,
            vowels: "аеиоуъюя",
            strip_marks: "\u{301}\u{300}",
            ..Spelling::default()
        },
        tags: TagPolicy {
            soft: crate::SOFT.to_vec(),
            // The dubitative pluperfect's empty cell reads `none`.
            sentinels: [&TagPolicy::default().sentinels[..], &["none"]].concat(),
            ..TagPolicy::default()
        },
        hooks: Box::new(BulgarianHooks),
        extra: None,
        readme_intro: "Cyrillic. Input may leave out the stress marks.\n",
        nonce: vec![("noun", "noun", "глокост"), ("verb", "aorist", "будлам")],
        editions: vec![],
        sources: vec![],
    }
}

#[rustfmt::skip]
const PARTS: &[crate::Part] = &[
    ["noun", "Nouns.", "noun", "noun Indefinite Singular", "noun Indefinite Plural", "Gender"],
    ["adjective", "Adjectives.", "adj", "adjective Masculine Indefinite", "", ""],
    ["verb", "Verbs, cited by the first person singular present.", "verb", "present First Singular", "aorist First Singular", "Aspect"],
];

#[rustfmt::skip]
const GROUPS: &[crate::GroupLine] = &[
    ["noun", "noun", "A noun, indefinite or definite.", "Definiteness Number !vocative !count-form"],
    ["noun", "vocative", "The vocative.", "Number vocative"],
    ["noun", "count_form", "The count form, after numerals (`два града`).", "count-form plural"],
    ["adjective", "adjective", "The positive, indefinite or definite.", "Agreement Definiteness !comparative !superlative !extended"],
    ["adjective", "comparative", "The comparative (`по-`).", "Agreement Definiteness comparative !extended"],
    ["adjective", "superlative", "The superlative (`най-`).", "Agreement Definiteness superlative !extended"],
    ["verb", "present", "The present.", "Person Number indicative present"],
    ["verb", "aorist", "The aorist.", "Person Number indicative aorist"],
    ["verb", "imperfect", "The imperfect.", "Person Number indicative imperfect"],
    ["verb", "imperative", "The imperative.", "Number imperative"],
    ["verb", "participle", "A participle, indefinite or definite.", "Participle Agreement Definiteness participle !adverbial"],
    ["verb", "adverbial", "The adverbial participle (`сере́йки`).", "adverbial participle"],
    ["verb", "verbal_noun", "The verbal noun (`сране́`).", "Definiteness noun-from-verb !plural"],
    ["verb", "verbal_noun_plural", "The verbal noun's plural.", "Definiteness noun-from-verb plural"],
];

struct BulgarianHooks;

impl Hooks for BulgarianHooks {
    /// One-word forms: the analytic tenses (`ще съм`, `бил съм`) are phrases.
    fn form_ok(&self, _pos: &str, _lemma: &str, form: &str) -> bool {
        crate::one_word(form)
    }

    /// An adjective that doesn't compare (`руски`, 1,018 of 2,377) has one
    /// table, its positive, tagged `comparative`: a comparative is `по-`.
    fn repair(&self, pos: &str, entry: &mut Entry) {
        if pos != "adjective" {
            return;
        }
        for f in entry.forms.iter_mut().filter(|f| f.source.is_some()) {
            let norm = f
                .form
                .trim()
                .to_lowercase()
                .replace(['\u{301}', '\u{300}'], "");
            if !norm.starts_with("по-") {
                f.tags.retain(|t| t != "comparative");
            }
        }
    }

    /// Aspect from the conjugation table's heading (`imperfective transitive`).
    fn inherent_tags(&self, entry: &Entry) -> Vec<String> {
        if entry.pos != "verb" {
            return Vec::new();
        }
        let heading = entry
            .forms
            .iter()
            .filter(|f| f.tags.iter().any(|t| t == "table-tags"));
        heading
            .flat_map(|f| f.form.split_whitespace().map(str::to_string))
            .collect()
    }
}
