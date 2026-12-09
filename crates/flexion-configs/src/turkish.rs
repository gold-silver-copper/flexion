//! Turkish. Forms come from Wiktionary's generated tables. Nouns
//! (`tr-infl-noun-c`, `tr-infl-noun-v`): six cases in two numbers, and the
//! same cases of the possessed noun, one or many, for each of six
//! possessors; adjectives with such a table decline the same way. Verbs
//! (`tr-conj`): the dump's tags of a verb table are wrong (`gelirim`, the
//! first person, is tagged third; the negative and abilitative blocks lose
//! theirs), but its 940 places never move, so each form is read by its
//! place (see `verb_cell`): four blocks (positive, negative, abilitative,
//! impotential), each the finite tenses with their copulas, the past,
//! conditional and optative, the imperatives, and the infinitive, verbal
//! noun, participles and converbs (Göksel & Kerslake, *Turkish: A
//! Comprehensive Grammar*, ch. 8, 21, 26). Stress is not written.

use flexion_train::features;
use flexion_train::kaikki::{Entry, Form};
use flexion_train::spec::{FormSource, Group, Hooks, Language, PartOfSpeech, Spelling, TagPolicy};

pub fn language() -> Language {
    small(names(crate::with_proper_nouns(Language {
        name: "turkish",
        display: "Turkish",
        wiktionary: "tr",
        version: "0.1.0",
        description: "Turkish declension for any word, with confidence scores, learned from Wiktionary",
        features: features! {
            Case "Grammatical case." {
                Nominative "nom" ["nominative"],
                Accusative "acc" ["accusative"],
                Dative "dat" ["dative"],
                Locative "loc" ["locative"],
                Ablative "abl" ["ablative"],
                Genitive "gen" ["genitive"],
            }
            Number "Grammatical number." {
                Singular "sg" ["singular"],
                Plural "pl" ["plural"],
            }
            Possessed "How many things are possessed." {
                Single "one" ["possessed-single"],
                Many "many" ["possessed-many"],
            }
            Possessor "The possessor's person and number." {
                FirstSingular "1sg" ["first-person", "singular"],
                SecondSingular "2sg" ["second-person", "singular"],
                ThirdSingular "3sg" ["third-person", "singular"],
                FirstPlural "1pl" ["first-person", "plural"],
                SecondPlural "2pl" ["second-person", "plural"],
                ThirdPlural "3pl" ["third-person", "plural"],
            }
            Polarity "Whether a verb form is negated (`-mA-`)." {
                Positive "pos" ["polarity-positive"],
                Negative "neg" ["polarity-negative"],
            }
            Ability "Whether a verb form says one can (`-(y)Abil-`; negated, `-(y)AmA-`: can't)." {
                Plain "plain" ["ability-plain"],
                Abilitative "abil" ["ability-abilitative"],
            }
            Tense "A finite verb's tense, aspect or mood suffix." {
                Aorist "aor" ["tense-aorist"],
                Progressive "prog" ["tense-progressive"],
                Evidential "evid" ["tense-evidential"],
                Future "fut" ["tense-future"],
                Continuous "cont" ["tense-continuous"],
                Necessitative "necess" ["tense-necessitative"],
            }
            Copula "The copula after a tense: past `-(y)DI`, evidential `-(y)mIş`, conditional `-(y)sA`, or none." {
                None "-" ["copula-none"],
                Evidential "evid" ["copula-evidential"],
                Past "past" ["copula-past"],
                Conditional "cond" ["copula-conditional"],
            }
            PastCopula "The copula after the past `-DI`." {
                None "-" ["copula-none"],
                Past "past" ["copula-past"],
                Conditional "cond" ["copula-conditional"],
            }
            MoodCopula "The copula after the conditional or optative." {
                None "-" ["copula-none"],
                Evidential "evid" ["copula-evidential"],
                Past "past" ["copula-past"],
            }
            Subject "The subject's person and number." {
                FirstSingular "1sg" ["subject-1sg"],
                SecondSingular "2sg" ["subject-2sg"],
                ThirdSingular "3sg" ["subject-3sg"],
                FirstPlural "1pl" ["subject-1pl"],
                SecondPlural "2pl" ["subject-2pl"],
                ThirdPlural "3pl" ["subject-3pl"],
            }
            Addressee "Who an imperative is to: the second or third person, plain, formal (`-(y)InIz`) or urging (`-sAnA`)." {
                SecondSingular "2sg" ["addressee-2sg"],
                ThirdSingular "3sg" ["addressee-3sg"],
                SecondPlural "2pl" ["addressee-2pl"],
                ThirdPlural "3pl" ["addressee-3pl"],
                FormalSingular "2sg.formal" ["addressee-formal-sg"],
                FormalPlural "2pl.formal" ["addressee-formal-pl"],
                UrgingSingular "2sg.urging" ["addressee-urging-sg"],
                UrgingPlural "2pl.urging" ["addressee-urging-pl"],
            }
            Participle "A subject participle: imperfective `-(y)An`, perfective `-mIş`, prospective `-(y)AcAk`." {
                Imperfective "an" ["participle-imperfective"],
                Perfective "miş" ["participle-perfective"],
                Prospective "acak" ["participle-prospective"],
            }
            Relative "An object participle, with its subject's person: non-prospective `-DIk`, prospective `-(y)AcAk`." {
                NonProspective "dik" ["relative-nonprospective"],
                Prospective "acak" ["relative-prospective"],
            }
            Converb "A converb: `-(y)ken` while, `-(y)IncA` when, `-(y)Ip` and, `-(y)AlI` since, `-(y)AsIyA` until, `-DIkçA` as long as, `-(y)ArAk` by, doubled, `-(y)AsIcA` as if." {
                Ken "ken" ["converb-ken"],
                Ince "ince" ["converb-ince"],
                Ip "ip" ["converb-ip"],
                Eli "eli" ["converb-eli"],
                Esiye "esiye" ["converb-esiye"],
                Dikce "dikçe" ["converb-dikce"],
                Erek "erek" ["converb-erek"],
                Doubled "doubled" ["converb-doubled"],
                Cesine "cesine" ["converb-cesine"],
            }
        },
        parts: vec![
            part("noun", "Nouns.", "noun", "possessive"),
            part(
                "adjective",
                "Adjectives that decline as nouns.",
                "adj",
                "adjective_possessive",
            ),
            verb(),
        ],
        spelling: Spelling {
            case: Some(&[('İ', 'i'), ('I', 'ı')]),
            vowels: "aeıioöuüâîû",
            ..Spelling::default()
        },
        tags: TagPolicy {
            soft: vec![
                "archaic",
                "dated",
                "rare",
                "dialectal",
                "colloquial",
                "nonstandard",
            ],
            ..TagPolicy::default()
        },
        hooks: Box::new(TurkishHooks),
        extra: None,
        readme_intro: README,
        nonce: vec![
            ("noun", "noun", "fıştak"),
            ("noun", "noun", "gölüt"),
            ("noun", "possessive", "zerpi"),
            ("verb", "finite", "zerpemek"),
        ],
        editions: vec![],
    })))
}

/// Proper nouns also from the tables of names (`tr-poss-prop-*`), which
/// keep the apostrophe before an ending as the language writes it
/// (`Nepal'in`, `Nepal'e`).
fn names(mut lang: Language) -> Language {
    if let Some(p) = lang.parts.iter_mut().find(|p| p.name == "proper_noun") {
        p.templates.push("tr-poss-prop*");
    }
    lang
}

/// The pronouns and numerals, declined in a noun's plain cells (`ben`,
/// `bana`; `iki`, `ikiye`). Adjectives decline as nouns do (Göksel &
/// Kerslake § 8.1): their few tables learn from the nouns' too.
fn small(lang: Language) -> Language {
    let lang = crate::with_small(
        lang,
        "noun",
        "pronoun",
        "Pronouns (`ben`, `bu`).",
        &["pron"],
        &["tr-decl*", "tr-infl-noun*"],
    );
    let mut lang = crate::with_small(
        lang,
        "pronoun",
        "numeral",
        "Numerals (`iki`, `bin`).",
        &["num"],
        &["tr-infl-noun*"],
    );
    for p in &mut lang.parts {
        if p.name == "adjective" {
            p.learns_from = Some("noun");
        }
    }
    lang
}

/// A part of speech read from the noun tables: the plain cases, then the
/// possessed ones (group `possessive`; a crate's groups are its functions,
/// so each part of speech names its own).
fn part(
    name: &'static str,
    doc: &'static str,
    wiktionary: &'static str,
    possessive: &'static str,
) -> PartOfSpeech {
    PartOfSpeech {
        name,
        doc,
        wiktionary: vec![wiktionary],
        templates: vec!["tr-infl-noun*"],
        forms: FormSource::Tables,
        groups: vec![
            Group {
                name,
                doc: "A word in a case and number.",
                features: vec!["Case", "Number"],
                all: vec![],
                any: vec![],
                // The table's predicative rows (`evim`, `I am a house`) have
                // a person and no case.
                none: vec![
                    "possessive",
                    "first-person",
                    "second-person",
                    "third-person",
                ],
                from_head: false,
            },
            Group {
                name: possessive,
                doc: "A possessed word in a case: one thing or many, and whose.",
                features: vec!["Case", "Possessed", "Possessor"],
                all: vec!["possessive"],
                any: vec![],
                none: vec![],
                from_head: false,
            },
        ],
        lemma: Some((name, vec!["Nominative", "Singular"])),
        // A dictionary's principal part: the accusative (`kitabı`, its
        // stem's last consonant and vowel).
        citation: vec![(name, vec!["Accusative", "Singular"])],
        inherent: vec![],
        capitalized: false,
        lemmas_from: vec![],
        max_words: None,
        learns_from: None,
    }
}

/// A group of verb cells: `name`, its features, the tag every form of it
/// has (see [`verb_cell`]).
fn verb_group(name: &'static str, doc: &'static str, features: &[&'static str]) -> Group {
    Group {
        name,
        doc,
        features: features.to_vec(),
        all: vec![name],
        any: vec![],
        none: vec![],
        from_head: false,
    }
}

/// Verbs, from the `tr-conj` tables read by place (see [`verb_cell`]). The
/// lemma is the infinitive (`gelmek`); the dictionary's principal part,
/// the aorist (`gelir`), whose vowel is the word's own.
fn verb() -> PartOfSpeech {
    let blocks = ["Polarity", "Ability"];
    let with = |more: &[&'static str]| -> Vec<&'static str> {
        blocks.iter().chain(more).copied().collect()
    };
    PartOfSpeech {
        name: "verb",
        doc: "Verbs. The lemma is the infinitive (`gelmek`).",
        wiktionary: vec!["verb"],
        templates: vec!["tr-conj"],
        forms: FormSource::Tables,
        groups: vec![
            verb_group(
                "finite",
                "A finite verb: a tense, its copula, the subject.",
                &with(&["Tense", "Copula", "Subject"]),
            ),
            verb_group(
                "past",
                "The past (`-DI`), with its copula.",
                &with(&["PastCopula", "Subject"]),
            ),
            verb_group(
                "conditional",
                "The conditional (`-sA`), with its copula.",
                &with(&["MoodCopula", "Subject"]),
            ),
            verb_group(
                "optative",
                "The optative (`-(y)A`), with its copula.",
                &with(&["MoodCopula", "Subject"]),
            ),
            verb_group("imperative", "An imperative.", &with(&["Addressee"])),
            verb_group("infinitive", "The infinitive (`-mAk`).", &with(&[])),
            verb_group("verbal_noun", "The verbal noun (`-mA`).", &with(&[])),
            verb_group(
                "participle",
                "A subject participle.",
                &with(&["Participle"]),
            ),
            verb_group(
                "relative",
                "An object participle, with its subject's possessive.",
                &with(&["Relative", "Subject"]),
            ),
            verb_group("converb", "A converb.", &with(&["Converb"])),
        ],
        lemma: Some(("infinitive", vec!["Positive", "Plain"])),
        citation: vec![(
            "finite",
            vec!["Positive", "Plain", "Aorist", "None", "ThirdSingular"],
        )],
        inherent: vec![],
        capitalized: false,
        lemmas_from: vec![],
        max_words: None,
        learns_from: None,
    }
}

/// The forms of a `tr-conj` table, in order.
const VERB_TABLE: usize = 940;

/// The tags of the cell at `place` of a `tr-conj` table (none for the
/// table's blanks: the first persons of the imperative). Four blocks of
/// 235 places: positive, negative, abilitative, impotential. In each:
/// six tenses (aorist, progressive `-Iyor`, evidential `-mIş`, future,
/// continuous `-mAktA`, necessitative `-mAlI`) with four copulas each
/// (none, evidential, past, conditional), six subjects each; the past with
/// three (none, past, conditional), the conditional and the optative with
/// three (none, evidential, past); eleven imperative places; the
/// infinitive, the verbal noun, three participles, six subjects of each
/// object participle, and nine converbs.
fn verb_cell(place: usize) -> Option<Vec<&'static str>> {
    const SUBJECTS: [&str; 6] = [
        "subject-1sg",
        "subject-2sg",
        "subject-3sg",
        "subject-1pl",
        "subject-2pl",
        "subject-3pl",
    ];
    const TENSES: [&str; 6] = [
        "tense-aorist",
        "tense-progressive",
        "tense-evidential",
        "tense-future",
        "tense-continuous",
        "tense-necessitative",
    ];
    const COPULAS: [&str; 4] = [
        "copula-none",
        "copula-evidential",
        "copula-past",
        "copula-conditional",
    ];
    const PAST: [&str; 3] = ["copula-none", "copula-past", "copula-conditional"];
    const MOOD: [&str; 3] = ["copula-none", "copula-evidential", "copula-past"];
    const IMPERATIVE: [Option<&str>; 11] = [
        None,
        Some("addressee-2sg"),
        Some("addressee-3sg"),
        None,
        Some("addressee-2pl"),
        Some("addressee-3pl"),
        Some("addressee-formal-sg"),
        None,
        Some("addressee-formal-pl"),
        Some("addressee-urging-sg"),
        Some("addressee-urging-pl"),
    ];
    const PARTICIPLES: [&str; 3] = [
        "participle-imperfective",
        "participle-perfective",
        "participle-prospective",
    ];
    const RELATIVES: [&str; 2] = ["relative-nonprospective", "relative-prospective"];
    const CONVERBS: [&str; 9] = [
        "converb-ken",
        "converb-ince",
        "converb-ip",
        "converb-eli",
        "converb-esiye",
        "converb-dikce",
        "converb-erek",
        "converb-doubled",
        "converb-cesine",
    ];
    if place >= VERB_TABLE {
        return None;
    }
    let (block, at) = (place / 235, place % 235);
    let mut tags = vec![
        if block % 2 == 0 {
            "polarity-positive"
        } else {
            "polarity-negative"
        },
        if block < 2 {
            "ability-plain"
        } else {
            "ability-abilitative"
        },
    ];
    let subject = |i: usize| SUBJECTS.get(i % 6).copied();
    match at {
        0..144 => tags.extend([
            "finite",
            *TENSES.get(at / 24)?,
            *COPULAS.get(at % 24 / 6)?,
            subject(at)?,
        ]),
        144..162 => tags.extend(["past", *PAST.get((at - 144) / 6)?, subject(at)?]),
        162..180 => tags.extend(["conditional", *MOOD.get((at - 162) / 6)?, subject(at)?]),
        180..198 => tags.extend(["optative", *MOOD.get((at - 180) / 6)?, subject(at)?]),
        198..209 => tags.extend(["imperative", (*IMPERATIVE.get(at - 198)?)?]),
        209 => tags.push("infinitive"),
        210 => tags.push("verbal_noun"),
        211..214 => tags.extend(["participle", *PARTICIPLES.get(at - 211)?]),
        214..226 => tags.extend([
            "relative",
            *RELATIVES.get((at - 214) / 6)?,
            subject(at - 214)?,
        ]),
        _ => tags.extend(["converb", *CONVERBS.get(at - 226)?]),
    }
    Some(tags)
}

struct TurkishHooks;

/// Letters and hyphens only: no abbreviations (`ABD'nin`); of a verb,
/// words of them too (`Fransız kalmak`: its last word inflects).
fn turkish_word(w: &str, pos: &str) -> bool {
    let name = pos == "proper_noun";
    let spaced = name || pos == "verb";
    !w.is_empty()
        && !w.starts_with('-')
        && w.chars()
            .all(|c| c.is_alphabetic() || c == '-' || (spaced && c == ' ') || (name && c == '\''))
}

impl Hooks for TurkishHooks {
    fn lemma_ok(&self, pos: &str, lemma: &str) -> bool {
        turkish_word(lemma, pos)
    }

    fn form_ok(&self, pos: &str, _lemma: &str, form: &str) -> bool {
        turkish_word(form, pos)
    }

    /// A verb table's forms read by their places (see [`verb_cell`]); a
    /// table whose length isn't a multiple of 940 isn't read (and multi-table
    /// entries like `bilmek` select the 940-form block matching the lemma).
    /// The template writes the abilitative aorist and `-ken` converb of some
    /// verbs with their own aorist vowel (`atabilarım`, `atabilarken`): those
    /// forms, not the auxiliary's `-bilir`, go. A possessed form of no case
    /// is the nominative (the names' tables don't say so: `Nepal'im`).
    fn repair(&self, pos: &str, entry: &mut Entry) {
        if pos != "verb" {
            let cases = [
                "nominative",
                "accusative",
                "dative",
                "locative",
                "ablative",
                "genitive",
            ];
            for f in &mut entry.forms {
                let has = |t: &str| f.tags.iter().any(|x| x == t);
                if has("possessive") && !cases.iter().any(|c| has(c)) {
                    f.tags.push("nominative".to_string());
                }
            }
            return;
        }
        // Each `tr-conj` table consists of 4 sub-blocks of 235 rows
        // (positive, negative, abilitative positive, abilitative negative),
        // tagged (`no-table-tags`, `negative`, `no-table-tags`, `no-table-tags`).
        // When `inflection-template` markers are present, preserve their
        // boundaries, require every sub-block to hold exactly 235 rows, and
        // validate any present `table-tags` role sequence per 4-block table so
        // truncated or spliced blocks from distinct tables cannot merge.
        const VERB_BLOCK: usize = VERB_TABLE / 4;
        let mut saw_marker = false;
        let mut malformed_blocks = false;
        let mut current_block: Option<usize> = None;
        let mut pending_role: Option<String> = None;
        let mut block_roles: Vec<Option<String>> = Vec::new();
        let mut table: Vec<String> = Vec::new();
        for f in entry.forms.iter().filter(|f| f.source.is_some()) {
            if f.tags.iter().any(|t| t == "table-tags") {
                pending_role = Some(f.form.clone());
                continue;
            }
            if f.tags.iter().any(|t| t == "inflection-template") {
                if let Some(len) = current_block
                    && len != VERB_BLOCK
                {
                    malformed_blocks = true;
                }
                if !saw_marker && !table.is_empty() {
                    malformed_blocks = true;
                }
                saw_marker = true;
                block_roles.push(pending_role.take());
                current_block = Some(0);
                continue;
            }
            if let Some(len) = current_block.as_mut() {
                *len += 1;
            }
            table.push(f.form.clone());
        }
        if let Some(len) = current_block
            && len != VERB_BLOCK
        {
            malformed_blocks = true;
        }
        if saw_marker {
            let (role_chunks, role_rem) = block_roles.as_chunks::<4>();
            if !role_rem.is_empty()
                || role_chunks.iter().any(|roles| {
                    roles.iter().any(Option::is_some)
                        && roles.iter().map(Option::as_deref).collect::<Vec<_>>()
                            != [
                                Some("no-table-tags"),
                                Some("negative"),
                                Some("no-table-tags"),
                                Some("no-table-tags"),
                            ]
                })
            {
                malformed_blocks = true;
            }
        }
        let mut forms = Vec::new();
        // Entries with a second related table (such as `bilmek` followed by the
        // `-ebilmek` suffix table, 2 × VERB_TABLE rows) must match the lemma's
        // infinitive at place 209; non-multiple or ambiguous multi-block tables
        // are rejected.
        let same_verb_blocks = |chunk: &[String; VERB_TABLE]| -> bool {
            let block_empty = |b: usize| {
                chunk
                    .get(b * VERB_BLOCK..(b + 1) * VERB_BLOCK)
                    .is_some_and(|sl| sl.iter().all(|f| f == "-"))
            };
            let Some(inf0) = chunk.get(209) else {
                return false;
            };
            let (stem, back) = if let Some(s) = inf0.strip_suffix("mak") {
                (s, true)
            } else if let Some(s) = inf0.strip_suffix("mek") {
                (s, false)
            } else {
                return false;
            };
            let neg_exp = format!("{stem}{}", if back { "mamak" } else { "memek" });
            let Some(inf1) = chunk.get(VERB_BLOCK + 209) else {
                return false;
            };
            if inf1 != &neg_exp && !(inf1 == "-" && block_empty(1)) {
                return false;
            }
            // Abilitative stems allow stem-final `t -> d` softening (`gitmek ->
            // gidebilmek`), `de/ye -> diy/yiy` raising (`demek -> diyebilmek`),
            // and vowel-final buffer `y` (`okumak -> okuyabilmek`).
            let mut abil_stems = vec![stem.to_string()];
            if let Some(base) = stem.strip_suffix('t') {
                abil_stems.push(format!("{base}d"));
            }
            if let Some(base) = stem.strip_suffix("de").or_else(|| stem.strip_suffix("ye")) {
                let lead = stem
                    .chars()
                    .rev()
                    .nth(1)
                    .map_or("", |c| if c == 'd' { "d" } else { "y" });
                abil_stems.push(format!("{base}{lead}iy"));
            }
            if stem.chars().last().is_some_and(|c| "aeıioöuü".contains(c)) {
                abil_stems.push(format!("{stem}y"));
            }
            let pos_suf = if back { "abilmek" } else { "ebilmek" };
            let neg_suf = if back { "amamak" } else { "ememek" };
            let matches_abil = |b: usize, inf: &str, suf: &str| {
                (inf == "-" && block_empty(b))
                    || abil_stems
                        .iter()
                        .any(|st| inf.strip_prefix(st.as_str()) == Some(suf))
            };
            chunk
                .get(2 * VERB_BLOCK + 209)
                .is_some_and(|inf| matches_abil(2, inf, pos_suf))
                && chunk
                    .get(3 * VERB_BLOCK + 209)
                    .is_some_and(|inf| matches_abil(3, inf, neg_suf))
        };
        let (chunks, rem) = table.as_chunks::<VERB_TABLE>();
        let selected = if malformed_blocks {
            None
        } else {
            let mut matches = chunks.iter().filter(|chunk| {
                chunk.get(209).is_some_and(|inf| inf == &entry.word) && same_verb_blocks(chunk)
            });
            match (matches.next(), matches.next()) {
                (Some(only), None) => Some(only),
                _ => None,
            }
        };
        const SEPARATE_COPULAS: &[&str] = &[
            "idi",
            "idim",
            "idin",
            "idik",
            "idiniz",
            "idiler",
            "imiş",
            "imişim",
            "imişsin",
            "imişiz",
            "imişsiniz",
            "imişler",
            "ise",
            "isem",
            "isen",
            "isek",
            "iseniz",
            "iseler",
        ];
        if rem.is_empty()
            && let Some(chunk) = selected
        {
            for (place, form) in chunk.iter().enumerate() {
                let Some(tags) = verb_cell(place) else {
                    continue;
                };
                let last_word = form.split_whitespace().last().unwrap_or("");
                let verb_before_copula = form
                    .split_whitespace()
                    .rev()
                    .find(|w| *w != "iken" && !SEPARATE_COPULAS.contains(w))
                    .unwrap_or("");
                let valid_ken = last_word.ends_with("bilirken")
                    || (last_word == "iken" && verb_before_copula.ends_with("bilir"));
                let misbuilt = tags.contains(&"ability-abilitative")
                    && tags.contains(&"polarity-positive")
                    && ((tags.contains(&"tense-aorist") && !verb_before_copula.contains("bilir"))
                        || (tags.contains(&"converb-ken") && !valid_ken)
                        || (tags.contains(&"converb-cesine")
                            && !last_word.ends_with("bilircesine")));
                if form == "-" || misbuilt {
                    continue;
                }
                forms.push(Form {
                    form: form.clone(),
                    tags: tags.into_iter().map(String::from).collect(),
                    source: Some("conjugation".into()),
                    ..Form::default()
                });
            }
        }
        entry.forms = forms;
    }
}

const README: &str = include_str!("../readme/turkish.md");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verb_table_s_places_are_928_cells_with_the_template_s_anchors() {
        // The infinitive at 209 and the first participle at 211 (zero-based,
        // as `gelmek`'s table has `gelmek` and `gelen` there); the
        // imperative's first persons are blanks in each of the four blocks.
        let cells: Vec<Vec<&str>> = (0..VERB_TABLE).filter_map(verb_cell).collect();
        let distinct: std::collections::BTreeSet<&Vec<&str>> = cells.iter().collect();
        assert_eq!((cells.len(), distinct.len()), (928, 928));
        let has = |place: usize, tag: &str| verb_cell(place).is_some_and(|t| t.contains(&tag));
        assert!(has(209, "infinitive") && has(211, "participle-imperfective"));
        assert!(has(235 + 209, "polarity-negative") && has(235 + 209, "infinitive"));
    }

    #[test]
    fn verb_hooks_filter_misbuilt_abilitative_ken_and_select_valid_tables() {
        let mk_entry = |word: &str, forms| Entry {
            word: word.into(),
            pos: "verb".into(),
            lang_code: "tr".into(),
            forms,
            senses: Vec::new(),
            head_templates: Vec::new(),
            inflection_templates: Vec::new(),
            tags: Vec::new(),
            categories: Vec::new(),
            hyphenations: Vec::new(),
        };
        let mk_table = |fill: &str, inf: &str| {
            let (stem, back) = inf
                .strip_suffix("mak")
                .map(|s| (s, true))
                .or_else(|| inf.strip_suffix("mek").map(|s| (s, false)))
                .expect("Turkish infinitive");
            let mut rows: Vec<Form> = (0..VERB_TABLE)
                .map(|_| Form {
                    form: fill.into(),
                    source: Some("conjugation".into()),
                    ..Form::default()
                })
                .collect();
            rows[209].form = inf.into();
            rows[235 + 209].form = format!("{stem}{}", if back { "mamak" } else { "memek" });
            rows[2 * 235 + 209].form =
                format!("{stem}{}", if back { "abilmek" } else { "ebilmek" });
            rows[3 * 235 + 209].form = format!("{stem}{}", if back { "amamak" } else { "ememek" });
            rows
        };
        let ken_place = (0..VERB_TABLE)
            .find(|&p| {
                verb_cell(p).is_some_and(|t| {
                    t.contains(&"ability-abilitative")
                        && t.contains(&"polarity-positive")
                        && t.contains(&"converb-ken")
                })
            })
            .expect("abilitative positive -ken place");

        let cesine_place = (0..VERB_TABLE)
            .find(|&p| {
                verb_cell(p).is_some_and(|t| {
                    t.contains(&"ability-abilitative")
                        && t.contains(&"polarity-positive")
                        && t.contains(&"converb-cesine")
                })
            })
            .expect("abilitative positive -cesine place");

        // Misbuilt `-ken` (`atabilarken`, multiword `bilirkişi olabilurken`)
        // and `-cesine` (`atabilarcasına`) are dropped while valid forms
        // (`atabilirken`, `atabilircesine`, positive abilitative aorist 1sg
        // `atabilirim` at fixed zero-based row 470) survive.
        const AORIST_1SG_PLACE: usize = 470;
        const AORIST_PAST_3SG_PLACE: usize = 484;

        let mut bad = mk_entry("atmak", mk_table("atmaz", "atmak"));
        bad.forms[AORIST_1SG_PLACE].form = "atabilirim".into();
        bad.forms[ken_place].form = "atabilarken".into();
        bad.forms[cesine_place].form = "atabilarcasına".into();
        TurkishHooks.repair("verb", &mut bad);
        assert!(!bad.forms.iter().any(|f| f.form == "atabilarken"));
        assert!(!bad.forms.iter().any(|f| f.form == "atabilarcasına"));
        assert!(bad.forms.iter().any(|f| {
            f.form == "atabilirim"
                && f.tags.iter().any(|t| t == "finite")
                && f.tags.iter().any(|t| t == "ability-abilitative")
                && f.tags.iter().any(|t| t == "polarity-positive")
                && f.tags.iter().any(|t| t == "tense-aorist")
                && f.tags.iter().any(|t| t == "subject-1sg")
                && f.tags.iter().any(|t| t == "copula-none")
        }));

        let mut bad_multi = mk_entry("olmak", mk_table("olabilirim", "olmak"));
        bad_multi.forms[ken_place].form = "bilirkişi olabilurken".into();
        bad_multi.forms[AORIST_PAST_3SG_PLACE].form = "bilirkişi olabilur idi".into();
        TurkishHooks.repair("verb", &mut bad_multi);
        assert!(
            !bad_multi
                .forms
                .iter()
                .any(|f| f.form == "bilirkişi olabilurken")
        );
        assert!(
            !bad_multi
                .forms
                .iter()
                .any(|f| f.form == "bilirkişi olabilur idi")
        );

        let mut good_sep_ken = mk_entry("atmak", mk_table("atabilirim", "atmak"));
        good_sep_ken.forms[ken_place].form = "atabilir iken".into();
        TurkishHooks.repair("verb", &mut good_sep_ken);
        assert!(good_sep_ken.forms.iter().any(|f| f.form == "atabilir iken"));

        let mut bad_sep_ken = mk_entry("olmak", mk_table("olabilirim", "olmak"));
        bad_sep_ken.forms[ken_place].form = "bilirkişi olabilur iken".into();
        TurkishHooks.repair("verb", &mut bad_sep_ken);
        assert!(
            !bad_sep_ken
                .forms
                .iter()
                .any(|f| f.form == "bilirkişi olabilur iken")
        );

        let mut good = mk_entry("atmak", mk_table("atmaz", "atmak"));
        good.forms[ken_place].form = "atabilirken".into();
        good.forms[cesine_place].form = "atabilircesine".into();
        good.forms[AORIST_PAST_3SG_PLACE].form = "atabilir idi".into();
        TurkishHooks.repair("verb", &mut good);
        assert!(good.forms.iter().any(|f| f.form == "atabilirken"));
        assert!(good.forms.iter().any(|f| f.form == "atabilircesine"));
        assert!(good.forms.iter().any(|f| {
            f.form == "atabilir idi"
                && f.tags.iter().any(|t| t == "finite")
                && f.tags.iter().any(|t| t == "ability-abilitative")
                && f.tags.iter().any(|t| t == "polarity-positive")
                && f.tags.iter().any(|t| t == "tense-aorist")
                && f.tags.iter().any(|t| t == "subject-3sg")
                && f.tags.iter().any(|t| t == "copula-past")
        }));

        // Two complete tables (`-ebilmek` first, `bilmek` second) select the
        // matching block by lemma rather than blindly taking block 0.
        let mut two_tables = mk_table("-ebilirim", "-ebilmek");
        two_tables.extend(mk_table("bilirim", "bilmek"));
        let mut bilmek = mk_entry("bilmek", two_tables);
        TurkishHooks.repair("verb", &mut bilmek);
        assert!(bilmek.forms.iter().any(|f| f.form == "bilirim"));
        assert!(!bilmek.forms.iter().any(|f| f.form == "-ebilirim"));

        // Two complete tables where neither matches, or both match ambiguously,
        // are rejected.
        let mut mismatched_tables = mk_table("-ebilirim", "-ebilmek");
        mismatched_tables.extend(mk_table("gelirim", "gelmek"));
        let mut mismatched = mk_entry("bilmek", mismatched_tables);
        TurkishHooks.repair("verb", &mut mismatched);
        assert!(mismatched.forms.is_empty());

        let mut dup_tables = mk_table("bilirim", "bilmek");
        dup_tables.extend(mk_table("bilerim", "bilmek"));
        let mut ambiguous = mk_entry("bilmek", dup_tables);
        TurkishHooks.repair("verb", &mut ambiguous);
        assert!(ambiguous.forms.is_empty());

        // Non-multiple malformed table (VERB_TABLE + 1 rows) is rejected.
        let mut malformed = mk_table("atabilirim", "atmak");
        malformed.push(Form {
            form: "extra".into(),
            source: Some("conjugation".into()),
            ..Form::default()
        });
        let mut oversized = mk_entry("atmak", malformed);
        TurkishHooks.repair("verb", &mut oversized);
        assert!(oversized.forms.is_empty());

        // A single internally consistent `almak` table on an `atmak` entry is
        // rejected because block 0's infinitive must match `entry.word`.
        let mut wrong_single = mk_entry("atmak", mk_table("alabilirim", "almak"));
        TurkishHooks.repair("verb", &mut wrong_single);
        assert!(wrong_single.forms.is_empty());

        // Four properly tagged blocks with skewed lengths (`234, 236, 235, 235`
        // summing to 940), two 470-row marked blocks, a swapped block order,
        // role-only failure, same-prefix verb splices (`atmak`+`almak`,
        // `atmak`+`akmak`), and a populated foreign block with `"-"` anchors
        // are all rejected, while valid 4×235 tables (including documented
        // stem alternations) pass.
        let role_tag = |role: &str| Form {
            form: role.into(),
            tags: vec!["table-tags".into()],
            source: Some("conjugation".into()),
            ..Form::default()
        };
        let marker = || Form {
            form: "tr-conj".into(),
            tags: vec!["inflection-template".into()],
            source: Some("conjugation".into()),
            ..Form::default()
        };
        let mk_marked = |blocks: &[(&str, usize, &str, &str)]| -> Vec<Form> {
            let mut out = Vec::new();
            for &(role, len, inf, fill) in blocks {
                out.push(role_tag(role));
                out.push(marker());
                for i in 0..len {
                    let form = if i == 209 { inf } else { fill };
                    out.push(Form {
                        form: form.into(),
                        source: Some("conjugation".into()),
                        ..Form::default()
                    });
                }
            }
            out
        };
        let mut skewed = mk_marked(&[
            ("no-table-tags", 234, "atmak", "atabilirim"),
            ("negative", 236, "atmamak", "atabilirim"),
            ("no-table-tags", 235, "atabilmek", "atabilirim"),
            ("no-table-tags", 235, "atamamak", "atabilirim"),
        ]);
        // Place negative infinitive at the skewed offset too so only block
        // boundaries fail.
        skewed[2 + 234 + 2 + 210].form = "atmamak".into();
        let mut skewed_entry = mk_entry("atmak", skewed);
        TurkishHooks.repair("verb", &mut skewed_entry);
        assert!(skewed_entry.forms.is_empty());

        // Two 470-row marked blocks (summing to 940) are rejected.
        let mut two_470 = mk_entry(
            "atmak",
            mk_marked(&[
                ("no-table-tags", 470, "atmak", "atabilirim"),
                ("no-table-tags", 470, "atabilmek", "atabilirim"),
            ]),
        );
        TurkishHooks.repair("verb", &mut two_470);
        assert!(two_470.forms.is_empty());

        // Swapped complete blocks (negative block 0, positive block 1) fail
        // both role-sequence and block-order checks.
        let mut swapped = mk_entry(
            "atmak",
            mk_marked(&[
                ("negative", 235, "atmamak", "atmam"),
                ("no-table-tags", 235, "atmak", "atarım"),
                ("no-table-tags", 235, "atabilmek", "atabilirim"),
                ("no-table-tags", 235, "atamamak", "atamam"),
            ]),
        );
        TurkishHooks.repair("verb", &mut swapped);
        assert!(swapped.forms.is_empty());

        // Role-only failure: all four blocks have valid 235-row lengths and
        // exact `atmak` infinitives, differing ONLY in block 3's role tag.
        let mut bad_role_entry = mk_entry(
            "atmak",
            mk_marked(&[
                ("no-table-tags", 235, "atmak", "atabilirim"),
                ("negative", 235, "atmamak", "atabilirim"),
                ("no-table-tags", 235, "atabilmek", "atabilirim"),
                ("negative", 235, "atamamak", "atabilirim"),
            ]),
        );
        TurkishHooks.repair("verb", &mut bad_role_entry);
        assert!(bad_role_entry.forms.is_empty());

        // Role- and length-preserving same-prefix splices (`atmak`+`almak` and
        // `atmak`+`akmak`) are rejected by full-stem validation.
        for (pos_inf, neg_inf, fill) in [
            ("alabilmek", "alamamak", "alabilirim"),
            ("akabilmek", "akamamak", "akabilirim"),
        ] {
            let mut spliced_entry = mk_entry(
                "atmak",
                mk_marked(&[
                    ("no-table-tags", 235, "atmak", "atabilirim"),
                    ("negative", 235, "atmamak", "atabilirim"),
                    ("no-table-tags", 235, pos_inf, fill),
                    ("no-table-tags", 235, neg_inf, fill),
                ]),
            );
            TurkishHooks.repair("verb", &mut spliced_entry);
            assert!(spliced_entry.forms.is_empty(), "should reject {pos_inf}");
        }

        // Populated blocks with `"-"` at place 209 are rejected individually
        // for each of blocks 1, 2, and 3 (with all other blocks valid), while
        // an entirely empty (`"-"`) block 1 passes.
        for bad_block in 1..=3usize {
            let mut spec = [
                ("no-table-tags", 235usize, "atmak", "atarım"),
                ("negative", 235, "atmamak", "atmam"),
                ("no-table-tags", 235, "atabilmek", "atabilirim"),
                ("no-table-tags", 235, "atamamak", "atamam"),
            ];
            spec[bad_block].2 = "-";
            spec[bad_block].3 = "alabilirim";
            let mut dash_pop = mk_entry("atmak", mk_marked(&spec));
            TurkishHooks.repair("verb", &mut dash_pop);
            assert!(
                dash_pop.forms.is_empty(),
                "populated block {bad_block} with '-' anchor must be rejected"
            );
        }
        let mut empty_block_valid = mk_entry(
            "atmak",
            mk_marked(&[
                ("no-table-tags", 235, "atmak", "atarım"),
                ("negative", 235, "-", "-"),
                ("no-table-tags", 235, "atabilmek", "atabilirim"),
                ("no-table-tags", 235, "atamamak", "atamam"),
            ]),
        );
        TurkishHooks.repair("verb", &mut empty_block_valid);
        assert!(
            empty_block_valid.forms.iter().any(|f| f.form == "atarım"),
            "entirely empty '-' block 1 must be accepted"
        );

        // Valid 4×235 marked tables exercising all three documented stem
        // alternations (`t -> d` softening, `de -> diy` raising, and vowel-final
        // `y` buffer) pass all checks.
        for (word, neg, pos_ab, neg_ab, fill) in [
            (
                "gitmek",
                "gitmemek",
                "gidebilmek",
                "gidememek",
                "gidebilirim",
            ),
            ("demek", "dememek", "diyebilmek", "diyememek", "diyebilirim"),
            (
                "okumak",
                "okumamak",
                "okuyabilmek",
                "okuyamamak",
                "okuyabilirim",
            ),
        ] {
            let mut valid = mk_entry(
                word,
                mk_marked(&[
                    ("no-table-tags", 235, word, fill),
                    ("negative", 235, neg, fill),
                    ("no-table-tags", 235, pos_ab, fill),
                    ("no-table-tags", 235, neg_ab, fill),
                ]),
            );
            TurkishHooks.repair("verb", &mut valid);
            assert!(
                valid.forms.iter().any(|f| f.form == fill),
                "expected {word} alternation table to pass"
            );
        }
    }
}
