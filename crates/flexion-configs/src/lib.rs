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
    fn part_parses_all_fields_source_modes_any_head_and_multiple_citations() {
        let t = part(
            FormSource::Tables,
            (
                [
                    "noun",
                    "Nouns.",
                    "noun pron",
                    "t* u*",
                    "noun Nom",
                    "noun Gen; noun Acc",
                    "Gender Animacy",
                ],
                &[
                    ["noun", "Plain.", "Case req ?a ?b !no"],
                    ["comp", "Head.", "comparative @head"],
                ],
            ),
        );
        assert_eq!(t.name, "noun");
        assert_eq!(t.doc, "Nouns.");
        assert_eq!(t.wiktionary, vec!["noun", "pron"]);
        assert_eq!(t.templates, vec!["t*", "u*"]);
        assert_eq!(t.forms, FormSource::Tables);
        assert_eq!(t.lemma, Some(("noun", vec!["Nom"])));
        assert_eq!(
            t.citation,
            vec![("noun", vec!["Gen"]), ("noun", vec!["Acc"])]
        );
        assert_eq!(t.inherent, vec!["Gender", "Animacy"]);
        assert_eq!(t.groups[0].features, vec!["Case"]);
        assert_eq!(t.groups[0].all, vec!["req"]);
        assert_eq!(t.groups[0].any, vec!["a", "b"]);
        assert_eq!(t.groups[0].none, vec!["no"]);
        assert!(!t.groups[0].from_head);
        assert!(t.groups[1].from_head);
        assert_eq!(t.groups[1].all, vec!["comparative"]);

        let a = part(
            FormSource::All,
            (
                ["verb", "Verbs.", "verb", "", "verb Inf", "", ""],
                &[["verb", "All forms.", "VerbForm"]],
            ),
        );
        assert_eq!(a.forms, FormSource::All);
        assert_eq!(a.wiktionary, vec!["verb"]);
        assert!(a.templates.is_empty());
        assert!(a.inherent.is_empty());
    }

    #[test]
    fn validate_rejects_malformed_specs_contradictions_duplicates_and_layout_mismatches() {
        assert!(english::language().validate().is_ok());

        // Malformed tokens (`!`, `?`, `!!tag`, `@typo`) and contradictory selectors fail specifically.
        for (bad_spec, needle) in [
            ("Number !", "malformed tag"),
            ("Number ?", "malformed tag"),
            ("Number !!foo", "malformed tag"),
            ("Number @typo", "malformed tag"),
            ("Number plural !plural", "contradictory tags"),
            ("Number ?plural !plural", "contradictory tags"),
        ] {
            let mut lang = english::language();
            lang.parts = vec![part(
                FormSource::All,
                (
                    ["noun", "", "noun", "", "noun Singular", "", ""],
                    &[["noun", "", bad_spec]],
                ),
            )];
            let err = lang.validate().expect_err(bad_spec);
            assert!(err.contains(needle), "{bad_spec:?}: {err}");
        }

        // Partial overlap (`?singular ?plural !plural`) still has a satisfiable branch.
        let mut partial_any = english::language();
        partial_any.parts = vec![part(
            FormSource::All,
            (
                ["noun", "", "noun", "", "noun Singular", "", ""],
                &[["noun", "", "Number ?singular ?plural !plural"]],
            ),
        )];
        assert!(partial_any.validate().is_ok());

        // `@head` is rejected on `FormSource::All`.
        let mut head_on_all = english::language();
        head_on_all.parts = vec![part(
            FormSource::All,
            (
                ["noun", "", "noun", "", "noun Singular", "", ""],
                &[["noun", "", "Number @head"]],
            ),
        )];
        assert!(
            head_on_all
                .validate()
                .expect_err("head on all")
                .contains("from_head")
        );

        // Empty `;` citation segments fail specifically on citation resolution with valid groups.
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
            let err = lang.validate().expect_err(bad_cit);
            assert!(err.contains("citation"), "{bad_cit}: {err}");
        }

        // Invalid identifiers (empty, hyphenated, bare `_`, Rust keyword) fail specifically on
        // identifier validation (unreferenced extra group so lemma/citation cannot mask it).
        for bad_name in ["", "bad-name", "_", "match"] {
            let mut lang = english::language();
            lang.parts[0].groups.push(Group {
                name: bad_name,
                ..Group::default()
            });
            let err = lang.validate().expect_err(bad_name);
            assert!(err.contains("invalid group name"), "{bad_name:?}: {err}");
        }

        // Invalid part name fails specifically.
        let mut bad_part = english::language();
        bad_part.parts[0].name = "match";
        assert!(
            bad_part
                .validate()
                .expect_err("keyword part")
                .contains("invalid part name")
        );

        // Invalid feature/value names, duplicate values, empty value list, and contradictory value tags fail.
        for (lang, needle) in [
            (
                {
                    let mut l = english::language();
                    l.features.push(flexion_train::spec::Feature {
                        name: "match",
                        doc: "",
                        values: vec![flexion_train::spec::Value {
                            name: "A",
                            short: "a",
                            all: vec!["a"],
                            none: vec![],
                        }],
                        unspecified_means_all: false,
                    });
                    l
                },
                "invalid feature name",
            ),
            (
                {
                    let mut l = english::language();
                    l.features.push(flexion_train::spec::Feature {
                        name: "BadVal",
                        doc: "",
                        values: vec![flexion_train::spec::Value {
                            name: "type",
                            short: "t",
                            all: vec!["t"],
                            none: vec![],
                        }],
                        unspecified_means_all: false,
                    });
                    l
                },
                "invalid value name",
            ),
            (
                {
                    let mut l = english::language();
                    l.features.push(flexion_train::spec::Feature {
                        name: "DupVal",
                        doc: "",
                        values: vec![
                            flexion_train::spec::Value {
                                name: "A",
                                short: "a",
                                all: vec!["a"],
                                none: vec![],
                            },
                            flexion_train::spec::Value {
                                name: "A",
                                short: "b",
                                all: vec!["b"],
                                none: vec![],
                            },
                        ],
                        unspecified_means_all: false,
                    });
                    l
                },
                "duplicate value",
            ),
            (
                {
                    let mut l = english::language();
                    l.features.push(flexion_train::spec::Feature {
                        name: "Empty",
                        doc: "",
                        values: vec![],
                        unspecified_means_all: false,
                    });
                    l
                },
                "has no values",
            ),
            (
                {
                    let mut l = english::language();
                    l.features[0].values[1].none.push("plural");
                    l
                },
                "contradictory tags",
            ),
        ] {
            let err = lang.validate().expect_err(needle);
            assert!(err.contains(needle), "expected {needle:?}, got {err:?}");
        }

        // Empty or blank wiktionary language code / POS list and empty group list fail specifically.
        let mut blank_code = english::language();
        blank_code.wiktionary = " ";
        assert!(
            blank_code
                .validate()
                .expect_err("blank code")
                .contains("empty wiktionary language code")
        );

        for wikt in [vec![], vec![""], vec![" "]] {
            let mut lang = english::language();
            lang.parts[0].wiktionary = wikt;
            assert!(
                lang.validate()
                    .expect_err("empty wikt")
                    .contains("empty wiktionary part list")
            );
        }

        let mut no_groups = english::language();
        no_groups.parts[0].groups.clear();
        no_groups.parts[0].lemma = None;
        no_groups.parts[0].citation.clear();
        assert!(
            no_groups
                .validate()
                .expect_err("no groups")
                .contains("no groups")
        );

        // Duplicate part name with distinct group names triggers duplicate-part check specifically.
        let mut dup_part = english::language();
        dup_part.parts.push(part(
            FormSource::All,
            (
                ["noun", "", "noun", "", "", "", ""],
                &[["noun_dup", "", "Number"]],
            ),
        ));
        assert!(
            dup_part
                .validate()
                .expect_err("dup part")
                .contains("duplicate part")
        );

        let mut cross_part_dup_group = english::language();
        cross_part_dup_group.parts[0].groups.push(Group {
            name: "shared",
            ..Group::default()
        });
        cross_part_dup_group.parts[1].groups.push(Group {
            name: "shared",
            ..Group::default()
        });
        assert!(
            cross_part_dup_group
                .validate()
                .expect_err("dup group")
                .contains("duplicate group")
        );

        let mut dup_feature = english::language();
        dup_feature.features.push(flexion_train::spec::Feature {
            name: "Number",
            doc: "",
            values: vec![flexion_train::spec::Value {
                name: "Singular",
                short: "sg",
                all: vec!["singular"],
                none: vec![],
            }],
            unspecified_means_all: false,
        });
        assert!(
            dup_feature
                .validate()
                .expect_err("dup feature")
                .contains("duplicate feature")
        );

        let mut repeated_axis = english::language();
        repeated_axis.parts = vec![part(
            FormSource::All,
            (
                ["noun", "", "noun", "", "", "", ""],
                &[["noun", "", "Number Number"]],
            ),
        )];
        assert!(
            repeated_axis
                .validate()
                .expect_err("repeated axis")
                .contains("repeats feature")
        );

        // Cell-count overflow: both single-group product (> u16::MAX / usize) and multi-group sum
        // (> u16::MAX) fail cleanly without panicking or allocating.
        let binary_features = |n: usize| -> (Vec<flexion_train::spec::Feature>, Vec<&'static str>) {
            let names: Vec<&'static str> = (0..n)
                .map(|i| &*Box::leak(format!("F{i}").into_boxed_str()))
                .collect();
            let feats = names
                .iter()
                .map(|&name| flexion_train::spec::Feature {
                    name,
                    doc: "",
                    values: vec![
                        flexion_train::spec::Value {
                            name: "A",
                            short: "a",
                            all: vec!["a"],
                            none: vec![],
                        },
                        flexion_train::spec::Value {
                            name: "B",
                            short: "b",
                            all: vec!["b"],
                            none: vec![],
                        },
                    ],
                    unspecified_means_all: false,
                })
                .collect();
            (feats, names)
        };
        let (feats_mul, names_mul) = binary_features(usize::BITS as usize);
        let mut mul_overflow = english::language();
        mul_overflow.features = feats_mul;
        mul_overflow.parts = vec![PartOfSpeech {
            name: "noun",
            wiktionary: vec!["noun"],
            groups: vec![Group {
                name: "noun",
                features: names_mul,
                ..Group::default()
            }],
            ..PartOfSpeech::default()
        }];
        assert!(
            mul_overflow
                .validate()
                .expect_err("mul overflow")
                .contains("group noun cell count overflows")
        );

        let (feats_add, names_add) = binary_features(15); // 2^15 = 32768 per group; 2 * 32768 = 65536 > u16::MAX
        let mut add_overflow = english::language();
        add_overflow.features = feats_add;
        add_overflow.parts = vec![PartOfSpeech {
            name: "noun",
            wiktionary: vec!["noun"],
            groups: vec![
                Group {
                    name: "g1",
                    features: names_add.clone(),
                    ..Group::default()
                },
                Group {
                    name: "g2",
                    features: names_add,
                    ..Group::default()
                },
            ],
            ..PartOfSpeech::default()
        }];
        assert!(
            add_overflow
                .validate()
                .expect_err("add overflow")
                .contains("total cell count overflows")
        );

        // Exact u16::MAX (65,535) one-cell groups validate and build `shape` without u16 overflow.
        let max_groups: Vec<Group> = (0..usize::from(u16::MAX))
            .map(|i| Group {
                name: Box::leak(format!("g{i}").into_boxed_str()),
                ..Group::default()
            })
            .collect();
        let mut max_ok = english::language();
        max_ok.parts = vec![PartOfSpeech {
            name: "noun",
            wiktionary: vec!["noun"],
            groups: max_groups,
            ..PartOfSpeech::default()
        }];
        assert!(max_ok.validate().is_ok());
        assert_eq!(
            flexion_train::shape(&max_ok, &max_ok.parts[0])
                .expect("shape at u16::MAX")
                .cells,
            usize::from(u16::MAX)
        );

        // Inherent feature exceeding 254 values (255 collides with u8::MAX sentinel) fails.
        let mut huge_inherent = english::language();
        let vals: Vec<flexion_train::spec::Value> = (0..usize::from(u8::MAX))
            .map(|i| {
                let s: &'static str = Box::leak(format!("V{i}").into_boxed_str());
                flexion_train::spec::Value {
                    name: s,
                    short: s,
                    all: vec![s],
                    none: vec![],
                }
            })
            .collect();
        huge_inherent.features.push(flexion_train::spec::Feature {
            name: "Big",
            doc: "",
            values: vals,
            unspecified_means_all: false,
        });
        huge_inherent.parts[0].inherent = vec!["Big"];
        assert!(
            huge_inherent
                .validate()
                .expect_err("huge inherent")
                .contains("exceeds 254 values")
        );

        // Unresolved `lemmas_from` references fail.
        let mut bad_ref = english::language();
        bad_ref.parts[0].lemmas_from = vec![("verb", "missing_group")];
        assert!(
            bad_ref
                .validate()
                .expect_err("bad lemmas_from")
                .contains("lemmas_from")
        );

        // `learns_from` rejects same-size axis reordering (both via validate and cached pipeline::ship),
        // and rejects mismatches on `all`, `any`, `none`, `from_head`, and `inherent`.
        let mut bad_learns = turkish::language();
        assert!(bad_learns.validate().is_ok());
        let adj = bad_learns
            .parts
            .iter_mut()
            .find(|p| p.name == "adjective")
            .unwrap();
        adj.groups[1].features.swap(1, 2);
        assert!(
            bad_learns
                .validate()
                .expect_err("axis swap")
                .contains("whose cells differ")
        );
        let tr_script = flexion_train::script::Script::new(&bad_learns.spelling);
        let cached_err = flexion_train::pipeline::ship(
            &bad_learns,
            &tr_script,
            &[],
            flexion_train::choose::Settings::default(),
        )
        .err()
        .unwrap_or_default();
        assert!(cached_err.contains("whose cells differ"), "{cached_err}");

        // Valid config with mismatched cached PosData length fails in pipeline::build/ship.
        let valid_en = english::language();
        let en_script = flexion_train::script::Script::new(&valid_en.spelling);
        let len_err = flexion_train::pipeline::build(
            &valid_en,
            &en_script,
            &[],
            flexion_train::choose::Settings::default(),
        )
        .err()
        .unwrap_or_default();
        assert!(len_err.contains("parts of data"), "{len_err}");

        for (label, learner_spec, learner_inherent) in [
            ("all", "superlative", ""),
            ("any", "comparative ?a", ""),
            ("none", "comparative !x", ""),
            ("from_head", "comparative @head", ""),
            ("inherent", "comparative", "Number"),
        ] {
            let mut m = english::language();
            m.parts = vec![
                part(
                    FormSource::Tables,
                    (
                        ["host", "", "adj", "t", "", "", ""],
                        &[["h_g", "", "comparative"]],
                    ),
                ),
                PartOfSpeech {
                    learns_from: Some("host"),
                    ..part(
                        FormSource::Tables,
                        (
                            ["learner", "", "adj", "t", "", "", learner_inherent],
                            &[["l_g", "", learner_spec]],
                        ),
                    )
                },
            ];
            assert!(
                m.validate()
                    .expect_err(label)
                    .contains("whose cells differ"),
                "{label}"
            );
        }

        // Production extraction rejects malformed configs instead of silently dropping forms.
        let mut bad_extract = english::language();
        bad_extract.parts = vec![part(
            FormSource::All,
            (
                ["noun", "", "noun", "", "noun Singular", "", ""],
                &[["noun", "", "Number @typo"]],
            ),
        )];
        let script = flexion_train::script::Script::new(&bad_extract.spelling);
        let fixture =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/english.jsonl");
        let err =
            flexion_train::extract::extract(&bad_extract, &script.orthography(), &fixture, false)
                .err()
                .unwrap_or_default();
        assert!(err.contains("@typo"), "unexpected error: {err}");
    }
}
