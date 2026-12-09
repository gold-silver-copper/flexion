//! One language description per module. A config is everything the trainer
//! knows about a language; adding a language means adding a module here.

pub mod ancient_greek;
pub mod bulgarian;
pub mod czech;
pub mod english;
pub mod finnish;
pub mod french;
pub mod german;
pub mod italian;
pub mod latin;
pub mod old_church_slavonic;
pub mod polish;
pub mod romance;
pub mod russian;
pub mod sanskrit;
pub mod spanish;
pub mod turkish;
pub mod ukrainian;

use flexion_train::spec::{FormSource, Group, Language, PartOfSpeech};

/// Adverbs in their degrees of comparison, from the head line (Latin
/// `bene`, `melius`, `optimē`): the language's `Degree` feature, the
/// positive the headword.
pub fn adverb() -> PartOfSpeech {
    part(
        FormSource::All,
        (
            [
                "adverb",
                "Adverbs that compare (`melius`, `lepiej`).",
                "adv",
                "",
                "adverb Positive",
                "adverb Comparative",
                "",
            ],
            &[["adverb", "An adverb in a degree.", "Degree"]],
        ),
    )
}

/// `lang` with a small part `name` (pronouns, numerals) read from the
/// dictionary's `wiktionary` parts in the plain cells of its part `host`
/// (the group named after it), from tables of `templates` (the host's if
/// empty), after the host.
pub fn with_small(
    mut lang: Language,
    host: &str,
    name: &'static str,
    doc: &'static str,
    wiktionary: &[&'static str],
    templates: &[&'static str],
) -> Language {
    let Some(at) = lang.parts.iter().position(|p| p.name == host) else {
        return lang;
    };
    let Some(mut part) = lang.parts.get(at).map(|h| like(h, name, doc, wiktionary)) else {
        return lang;
    };
    part.groups.retain(|g| g.name == name);
    part.citation.clear();
    if !templates.is_empty() {
        part.templates = templates.to_vec();
    }
    lang.parts.insert(at + 1, part);
    lang
}

/// `lang` with its proper nouns (see [`proper_noun`]) after its nouns.
pub fn with_proper_nouns(mut lang: Language) -> Language {
    if let Some(at) = lang.parts.iter().position(|p| p.name == "noun")
        && let Some(names) = lang.parts.get(at).map(proper_noun)
    {
        lang.parts.insert(at + 1, names);
    }
    lang
}

/// A language's proper nouns, from the dictionary's names (`name`): in the
/// cells of its nouns, always capitalized, with rules of their own (names
/// choose otherwise than nouns: English names in a consonant and `y` take
/// `-ys`, `Kennedys`, 1,418 times against `-ies` 38).
pub fn proper_noun(noun: &PartOfSpeech) -> PartOfSpeech {
    PartOfSpeech {
        capitalized: true,
        ..like(
            noun,
            "proper_noun",
            "Proper nouns: names of people, places and peoples, declined as nouns are.",
            &["name"],
        )
    }
}

/// A part of speech `name` read from the dictionary's `wiktionary` parts,
/// in the cells of `host` (whose groups it takes, the host's own renamed
/// after it), with rules of its own.
pub fn like(
    host: &PartOfSpeech,
    name: &'static str,
    doc: &'static str,
    wiktionary: &[&'static str],
) -> PartOfSpeech {
    // Group names are a crate's functions: each the new part's own
    // (`noun_second_case` → `proper_noun_second_case`, `possessive` →
    // `proper_noun_possessive`).
    let rename = |group: &'static str| -> &'static str {
        if group == host.name {
            return name;
        }
        let rest = group
            .strip_prefix(host.name)
            .and_then(|r| r.strip_prefix('_'))
            .unwrap_or(group);
        Box::leak(format!("{name}_{rest}").into_boxed_str())
    };
    PartOfSpeech {
        name,
        doc,
        wiktionary: wiktionary.to_vec(),
        groups: host
            .groups
            .iter()
            .map(|g| flexion_train::spec::Group {
                name: rename(g.name),
                ..g.clone()
            })
            .collect(),
        lemma: host.lemma.clone().map(|(g, v)| (rename(g), v)),
        citation: host
            .citation
            .iter()
            .map(|(g, v)| (rename(g), v.clone()))
            .collect(),
        lemmas_from: vec![],
        max_words: None,
        learns_from: None,
        ..host.clone()
    }
}

/// A part's group: `[name, doc, spec]`. The spec is space-separated:
/// capitalized feature names, required tags, `!tag` (absent), `?tag`
/// (at least one present), and `@head` (read from the head line).
pub(crate) type GroupSpec = [&'static str; 3];

/// A part of speech and its groups:
/// `([name, doc, wiktionary, templates, lemma, citation, inherent], groups)`.
/// Lists are space-separated; a cell is `group Value…` (empty: none), and
/// multiple citation cells are separated by `;`.
pub(crate) type PartSpec = ([&'static str; 7], &'static [GroupSpec]);

/// One part of speech described by `spec`, reading forms from `forms`.
pub(crate) fn part(
    forms: FormSource,
    (head, groups): ([&'static str; 7], &[GroupSpec]),
) -> PartOfSpeech {
    let [name, doc, wiktionary, templates, lemma, citation, inherent] = head;
    let cell = |c: &'static str| {
        let mut words = c.split_whitespace();
        Some((words.next()?, words.collect()))
    };
    let group = |&[name, doc, spec]: &GroupSpec| {
        let (mut features, mut all, mut any, mut none) = (vec![], vec![], vec![], vec![]);
        let mut from_head = false;
        for tok in spec.split_whitespace() {
            if tok == "@head" {
                from_head = true;
            } else if let Some(t) = tok.strip_prefix('!') {
                none.push(t);
            } else if let Some(t) = tok.strip_prefix('?') {
                any.push(t);
            } else if tok.starts_with(char::is_uppercase) {
                features.push(tok);
            } else {
                all.push(tok);
            }
        }
        Group {
            name,
            doc,
            features,
            all,
            any,
            none,
            from_head,
        }
    };
    let citation = if citation.trim().is_empty() {
        vec![]
    } else {
        // Preserve empty segments as ("", []) so `Language::validate` rejects
        // malformed `;`-lists instead of silently dropping them.
        citation
            .split(';')
            .map(|c| cell(c).unwrap_or(("", vec![])))
            .collect()
    };
    PartOfSpeech {
        name,
        doc,
        wiktionary: wiktionary.split_whitespace().collect(),
        templates: templates.split_whitespace().collect(),
        forms,
        groups: groups.iter().map(group).collect(),
        lemma: cell(lemma),
        citation,
        inherent: inherent.split_whitespace().collect(),
        ..PartOfSpeech::default()
    }
}

/// The parts of speech `parts` describes, all reading forms from `forms`.
pub(crate) fn tables(forms: FormSource, parts: &[PartSpec]) -> Vec<PartOfSpeech> {
    parts.iter().map(|&p| part(forms, p)).collect()
}

/// Tags of forms outside the standard language, dropped.
pub(crate) const SOFT: [&str; 10] = [
    "dated",
    "poetic",
    "colloquial",
    "uncommon",
    "nonstandard",
    "rare",
    "dialectal",
    "literary",
    "archaic",
    "obsolete",
];

/// One word: no spaces (analytic forms and table notes are no forms).
pub(crate) fn one_word(w: &str) -> bool {
    !w.is_empty() && !w.chars().any(char::is_whitespace)
}

/// The languages whose crates are built and tested.
pub fn all() -> Vec<Language> {
    vec![
        english::language(),
        russian::language(),
        latin::language(),
        ancient_greek::language(),
        sanskrit::language(),
        polish::language(),
        german::language(),
        spanish::language(),
        french::language(),
        italian::language(),
        finnish::language(),
        turkish::language(),
    ]
}

/// A configured language by crate name: one of [`all`], or a language
/// configured before its generated crate is committed (Old Church Slavonic,
/// Ukrainian, Czech, Bulgarian).
pub fn by_name(name: &str) -> Option<Language> {
    match name {
        "old_church_slavonic" => Some(old_church_slavonic::language()),
        "ukrainian" => Some(ukrainian::language()),
        "czech" => Some(czech::language()),
        "bulgarian" => Some(bulgarian::language()),
        _ => all().into_iter().find(|l| l.name == name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_parses_any_head_and_multiple_citations() {
        let p = part(
            FormSource::Tables,
            (
                [
                    "noun",
                    "Nouns.",
                    "noun",
                    "t*",
                    "noun Nom",
                    "noun Gen; noun Acc",
                    "Gender",
                ],
                &[
                    ["noun", "Plain.", "Case req ?a ?b !no"],
                    ["comp", "Head.", "comparative @head"],
                ],
            ),
        );
        assert_eq!(p.forms, FormSource::Tables);
        assert_eq!(p.lemma, Some(("noun", vec!["Nom"])));
        assert_eq!(
            p.citation,
            vec![("noun", vec!["Gen"]), ("noun", vec!["Acc"])]
        );
        assert_eq!(p.groups[0].features, vec!["Case"]);
        assert_eq!(p.groups[0].all, vec!["req"]);
        assert_eq!(p.groups[0].any, vec!["a", "b"]);
        assert_eq!(p.groups[0].none, vec!["no"]);
        assert!(!p.groups[0].from_head);
        assert!(p.groups[1].from_head);
        assert_eq!(p.groups[1].all, vec!["comparative"]);
    }

    #[test]
    fn validate_rejects_malformed_specs_duplicates_and_bad_lemmas_from() {
        let base = english::language();
        assert!(base.validate().is_ok());

        // Malformed tokens (`!`, `?`, `!!tag`, `@typo`) are caught by validate().
        for bad_spec in ["Number !", "Number ?", "Number !!foo", "Number @typo"] {
            let mut lang = english::language();
            lang.parts = vec![part(
                FormSource::All,
                (
                    ["noun", "", "noun", "", "noun Singular", "", ""],
                    &[["noun", "", bad_spec]],
                ),
            )];
            assert!(lang.validate().is_err(), "expected error for {bad_spec:?}");
        }

        // Empty `;` citation segment is not silently dropped.
        for bad_cit in [
            "noun Plural; ",
            "; noun Plural",
            "noun Plural;; noun Singular",
        ] {
            let mut lang = english::language();
            lang.parts = vec![part(
                FormSource::All,
                (
                    ["noun", "", "noun", "", "noun Singular", bad_cit, ""],
                    &[["noun", "", "Number"]],
                ),
            )];
            assert!(lang.validate().is_err(), "expected error for {bad_cit:?}");
        }

        // Duplicate part names and duplicate group names are rejected.
        let mut dup_part = english::language();
        let p0 = dup_part.parts[0].clone();
        dup_part.parts.push(p0);
        assert!(dup_part.validate().is_err());

        let mut dup_group = english::language();
        let g0 = dup_group.parts[0].groups[0].clone();
        dup_group.parts[0].groups.push(g0);
        assert!(dup_group.validate().is_err());

        // Unresolved `lemmas_from` references are rejected.
        let mut bad_ref = english::language();
        bad_ref.parts[0].lemmas_from = vec![("verb", "missing_group")];
        assert!(bad_ref.validate().is_err());
    }
}
