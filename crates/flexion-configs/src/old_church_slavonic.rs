//! Old Church Slavonic, from Wiktionary's normalized Cyrillic tables, and the
//! Synodal Church Slavonic recension printed over the same grammar (see
//! [`synodal_recension`]). Six faults of the dump are repaired here (see
//! [`OcsHooks::repair`]).

use flexion::{Orthography, Recension};
use flexion_train::features;
use flexion_train::kaikki::Entry;
use flexion_train::spec::{Hooks, Language, Spelling, TagPolicy};

pub fn language() -> Language {
    Language {
        name: "old_church_slavonic",
        display: "Old Church Slavonic",
        wiktionary: "cu",
        version: "0.1.0",
        description: "Old Church Slavonic inflection for any word: declension and conjugation, with confidence scores, learned from Wiktionary",
        features: features! {
            Case "Grammatical case." {
                Nominative "nom" ["nominative"], Accusative "acc" ["accusative"],
                Genitive "gen" ["genitive"], Dative "dat" ["dative"],
                Instrumental "ins" ["instrumental"], Locative "loc" ["locative"],
                Vocative "voc" ["vocative"],
            }
            PronounCase "Case of a pronoun or numeral (which have no vocative)." {
                Nominative "nom" ["nominative"], Accusative "acc" ["accusative"],
                Genitive "gen" ["genitive"], Dative "dat" ["dative"],
                Instrumental "ins" ["instrumental"], Locative "loc" ["locative"],
            }
            Number "Grammatical number." {
                Singular "sg" ["singular"], Dual "du" ["dual"], Plural "pl" ["plural"],
            }
            Gender "Grammatical gender." {
                Masculine "m" ["masculine"], Feminine "f" ["feminine"], Neuter "n" ["neuter"],
            }
            PronounGender "Gender of a pronoun or numeral: a form that names none is every gender's (`азъ`)." (all) {
                Masculine "m" ["masculine"], Feminine "f" ["feminine"], Neuter "n" ["neuter"],
            }
            NumeralNumber "Number of a numeral: a form that names none is every number's." (all) {
                Singular "sg" ["singular"], Dual "du" ["dual"], Plural "pl" ["plural"],
            }
            FiniteTense "Tense of a finite verb." {
                Present "pres" ["present"], Imperfect "impf" ["imperfect"], Aorist "aor" ["aorist"],
            }
            ParticipleTense "Tense of a participle." {
                Present "pres" ["present"], Past "past" ["past"],
            }
            Person "Grammatical person." {
                First "1" ["first-person"], Second "2" ["second-person"], Third "3" ["third-person"],
            }
            PersonNumber "The imperative's persons." {
                SecondSingular "2sg" ["second-person", "singular"],
                ThirdSingular "3sg" ["third-person", "singular"],
                FirstDual "1du" ["first-person", "dual"], SecondDual "2du" ["second-person", "dual"],
                FirstPlural "1pl" ["first-person", "plural"],
                SecondPlural "2pl" ["second-person", "plural"],
            }
            Voice "Voice of a participle." { Active "act" ["active"], Passive "pass" ["passive"] }
            Aspect "Verbal aspect." {
                Imperfective "impf" ["imperfective"], Perfective "pf" ["perfective"],
            }
        },
        parts: crate::tables(PARTS, GROUPS),
        spelling: Spelling {
            fold_case: true,
            vowels: "аеиоуъьѣѧѫѩѭꙑѥїіѡꙋѹѵꙗюꙇ",
            // Palatalization hook, titlo, stress.
            strip_marks: "\u{484}\u{483}\u{301}",
            // Letters the manuscripts write interchangeably.
            fold: FOLDED.to_vec(),
            ..Spelling::default()
        },
        tags: TagPolicy {
            // Negated бꙑти (нѣсмь) is a word of its own.
            exclude: [&TagPolicy::default().exclude[..], &["negative"]].concat(),
            ..TagPolicy::default()
        },
        hooks: Box::new(OcsHooks),
        extra: None,
        readme_intro: "Cyrillic, as Wiktionary normalizes it. Input may leave out the palatalization hook (҄), titlo and stress marks; і/ї match и, ѡ matches о, and ꙋ/ѹ match оу.\n",
        nonce: vec![("noun", "noun", "глорпъ"), ("verb", "verb", "глорпати")],
        editions: vec![],
        sources: vec![],
    }
}

#[rustfmt::skip]
const PARTS: &[crate::Part] = &[
    ["noun", "Nouns.", "noun", "noun Nominative Singular", "noun Genitive Singular", "Gender"],
    ["adjective", "Adjectives, short and long.", "adj", "adjective Nominative Masculine Singular", "", ""],
    ["verb", "Verbs, cited by the infinitive.", "verb", "", "", "Aspect"],
    ["pronoun", "Pronouns.", "pron", "pronoun Nominative Masculine Singular", "", ""],
    ["numeral", "Numerals.", "num", "numeral Nominative Masculine Singular", "", ""],
];

#[rustfmt::skip]
const GROUPS: &[crate::GroupLine] = &[
    ["noun", "noun", "A noun in a case and number.", "Case Number"],
    ["adjective", "adjective", "The short (indefinite) adjective.", "Case Gender Number !long-form"],
    ["adjective", "adjective_long", "The long (definite) adjective.", "Case Gender Number long-form"],
    ["verb", "verb", "A finite verb.", "FiniteTense Person Number !imperative !participle !l-participle"],
    ["verb", "verb_imperative", "The imperative.", "PersonNumber imperative"],
    ["verb", "verb_participle", "A participle (declined as an adjective).", "Voice ParticipleTense participle"],
    ["verb", "verb_l_participle", "The resultative l-participle.", "Gender Number l-participle"],
    ["verb", "verb_supine", "The supine (used with verbs of motion).", "supine"],
    ["pronoun", "pronoun", "A declined pronoun.", "PronounCase PronounGender Number"],
    ["numeral", "numeral", "A declined numeral.", "PronounCase PronounGender NumeralNumber"],
];

/// Letters read as another, sorted by the first.
const FOLDED: &[(char, char)] = &[
    ('і', 'и'),
    ('ї', 'и'),
    ('ѡ', 'о'),
    ('ꙁ', 'з'),
    ('ꙃ', 'ѕ'),
    ('ꙇ', 'и'),
];

/// The spellings of `оу` in one letter, read as `оу` before a word's vowels
/// are counted (see [`Orthography::read_with`]).
pub const PRE_FOLD: flexion::sound_law::Program<'static> = flexion::laws! {
    classes {}
    rules { uk_monograph: "ꙋ" => "оу"; uk_digraph: "ѹ" => "оу"; }
};

fn glagolitic(c: char) -> bool {
    matches!(c, '\u{2c00}'..='\u{2c5f}' | '\u{1e000}'..='\u{1e02f}')
}

fn latin(c: char) -> bool {
    c.is_ascii_alphabetic() || ('\u{c0}'..='\u{24f}').contains(&c)
}

struct OcsHooks;

impl Hooks for OcsHooks {
    /// Glagolitic entries duplicate the Cyrillic ones.
    fn lemma_ok(&self, _pos: &str, lemma: &str) -> bool {
        !lemma.chars().any(glagolitic)
    }

    /// Kaikki's Old Church Slavonic tables need seven repairs:
    /// 1. Glagolitic forms duplicate the Cyrillic ones: dropped.
    /// 2. The participles' own declension tables (`long-form`, `short-form`
    ///    on a verb) don't say which participle they decline, and every
    ///    pronoun page repeats the personal pronoun's table: both dropped.
    /// 3. An adjective's second table, its long (definite) forms, is
    ///    untagged: tagged `long-form`.
    /// 4. Table forms carry their romanization (`ѥдинъ jedinŭ`), and header
    ///    labels (`genitive`) are read as forms: the Latin words go.
    /// 5. Finite verb forms are tagged `l-participle` too, and the aorist
    ///    `error-unrecognized-form`: untagged, and tagged `aorist`.
    /// 6. Participle stems (`правѧ`, active present) lack `participle`.
    /// 7. `l-self` verb tables leave finite/imperative persons as
    ///    `error-unrecognized-form` in fixed person order (1/2/3, with 2/3
    ///    syncretic in singular imperfect/aorist/imperative): restored when
    ///    a table's `(tense, number)` group has the exact expected row count.
    fn repair(&self, pos: &str, entry: &mut Entry) {
        let (verb, adjective) = (pos == "verb", pos == "adjective");
        let has = |tags: &[String], t: &str| tags.iter().any(|x| x == t);
        entry.forms.retain(|f| {
            let t = |x: &str| has(&f.tags, x);
            !(verb && (t("long-form") || t("short-form"))
                || pos == "pronoun" && t("personal")
                || f.form.chars().any(glagolitic))
        });
        let mut table = 0;
        for f in entry.forms.iter_mut().filter(|f| f.source.is_some()) {
            if has(&f.tags, "table-tags") {
                table += 1;
            }
            if adjective && table > 1 && !has(&f.tags, "long-form") && !has(&f.tags, "short-form") {
                f.tags.push("long-form".into());
            }
            if f.form.chars().any(latin) {
                let words: Vec<&str> = f
                    .form
                    .split(' ')
                    .filter(|w| !w.chars().any(latin))
                    .collect();
                f.form = words.join(" ");
            }
            if !verb {
                continue;
            }
            if f.tags.iter().any(|t| t.ends_with("-person"))
                && !has(&f.tags, "imperative")
                && !has(&f.tags, "participle")
            {
                f.tags.retain(|t| t != "l-participle");
                if let Some(t) = f.tags.iter_mut().find(|t| *t == "error-unrecognized-form") {
                    *t = "aorist".into();
                }
            } else if (has(&f.tags, "active") || has(&f.tags, "passive"))
                && (has(&f.tags, "present") || has(&f.tags, "past"))
                && !has(&f.tags, "participle")
            {
                f.tags.push("participle".into());
            }
        }
        if verb {
            repair_untagged_persons(&mut entry.forms);
        }
    }
}

/// Restore person tags in `l-self` OCS verb tables where Wiktionary emits
/// `error-unrecognized-form` in fixed 1st/2nd/3rd row order (and 1st, 2nd+3rd
/// for singular imperfect, aorist, and imperative).
fn repair_untagged_persons(forms: &mut Vec<flexion_train::kaikki::Form>) {
    const TENSES: [&str; 4] = ["present", "imperfect", "aorist", "imperative"];
    const NUMBERS: [&str; 3] = ["singular", "dual", "plural"];
    const PERSONS: [&str; 3] = ["first-person", "second-person", "third-person"];

    let mut groups: std::collections::BTreeMap<(usize, usize, usize), Vec<usize>> =
        std::collections::BTreeMap::new();
    let mut table = 0usize;
    for (idx, f) in forms.iter().enumerate() {
        if f.source.is_none() {
            continue;
        }
        if f.tags.iter().any(|t| t == "table-tags") {
            table += 1;
            continue;
        }
        if !f.tags.iter().any(|t| t == "error-unrecognized-form")
            || f.tags.iter().any(|t| t.ends_with("-person"))
        {
            continue;
        }
        let tense = TENSES.iter().position(|&x| f.tags.iter().any(|t| t == x));
        let num = NUMBERS.iter().position(|&x| f.tags.iter().any(|t| t == x));
        if let (Some(ti), Some(ni)) = (tense, num) {
            groups.entry((table, ti, ni)).or_default().push(idx);
        }
    }
    let mut extra = Vec::new();
    for ((_, ti, ni), idxs) in groups {
        // Imperfect (1), aorist (2), and imperative (3) merge 2sg/3sg into one row.
        let syncretic_sg = ni == 0 && ti >= 1;
        let expected = if syncretic_sg { 2 } else { 3 };
        if idxs.len() != expected {
            continue;
        }
        for (row, &idx) in idxs.iter().enumerate() {
            let Some(person) = PERSONS.get(row) else {
                continue;
            };
            let Some(f) = forms.get_mut(idx) else {
                continue;
            };
            if let Some(t) = f.tags.iter_mut().find(|t| *t == "error-unrecognized-form") {
                *t = (*person).into();
            }
            if syncretic_sg && row == 1 {
                let mut third = f.clone();
                if let Some(t) = third.tags.iter_mut().find(|t| *t == "second-person") {
                    *t = "third-person".into();
                }
                extra.push(third);
            }
        }
    }
    forms.extend(extra);
}

/// Synodal Church Slavonic, as the Russian Church prints it (the Elizabeth
/// Bible, the service books): the normalized Old Church Slavonic grammar's
/// forms in Synodal letters, accents and titla.
///
/// - Its accents are read as stress of three kinds: oxia (0), varia (1)
///   and kamora (2), which tells a plural from a singular (`ра̑би`).
/// - The palatalization hook and the psili are dropped; the titlo is kept,
///   so that [`Recension::normalize`] finds abbreviations by it.
pub fn synodal_recension() -> Recension<'static> {
    Recension {
        name: "synodal",
        orthography: Orthography {
            lowercase: true,
            vowels: "аеиоуъьѣѧѫѩѭꙑѥїіѡꙋѹѵꙗюᲂыєѻꙇ",
            stress_marks: "\u{301}\u{300}\u{311}",
            // NFC writes е and и with the varia as one letter.
            stressed: &[('ѐ', 'е', 1), ('ѝ', 'и', 1)],
            dropped: "\u{484}\u{486}",
            mark_monosyllables: true,
            folded: FOLDED,
            ..Orthography::default()
        },
        to_surface: flexion::laws! {
            classes {
                V = ["а", "е", "и", "і", "ї", "о", "ѡ", "у", "ꙋ", "ѣ", "ѧ", "ѫ", "ѩ", "ѭ", "ꙑ", "ѵ", "ю", "ꙗ", "ѥ"];
            }
            rules {
                // Decimal і before a vowel (`ꙗвлѥніе`, `маріа`).
                decimal_i: "и" => "і" / "" _ "{V}";
                // Uk: narrow о + у at a word's start, monograph ꙋ within it.
                initial_uk: "оу" => "ᲂу" / "#" _ "";
                medial_uk: "оу" => "ꙋ";
            }
        },
        from_surface: flexion::laws! {
            classes {}
            rules {
                uk_monograph: "ꙋ" => "оу"; uk_digraph: "ѹ" => "оу"; uk_narrow: "ᲂу" => "оу";
                decimal_i: "і" => "и"; i_diaeresis: "ї" => "и"; omega: "ѡ" => "о";
                yery: "ы" => "ꙑ"; wide_e: "є" => "е"; round_o: "ѻ" => "о";
                dzelo: "ꙃ" => "ѕ"; zemlja: "ꙁ" => "з"; iota: "ꙇ" => "и";
            }
        },
        abbreviations: SYNODAL_TITLA,
        overrides: SYNODAL_OVERRIDES,
    }
}

/// Titla of the Synodal books and what they abbreviate. A titlo the books
/// use for two words has both, the commoner first: `гл҃а` is `глагола` (he
/// said) in the text and `глава` (chapter) in its headings.
#[rustfmt::skip]
const SYNODAL_TITLA: &[(&str, &str)] = &[
    ("бг҃ъ", "богъ"), ("гс҃ь", "господь"), ("дх҃ъ", "доухъ"), ("цр҃ь", "цѣсарь"),
    ("чл҃къ", "чловѣкъ"), ("гл҃а", "глагола"), ("гл҃а", "глава"),
];

/// The cell of a noun's nominative singular in [`language`] (Case and
/// Number both first).
pub const NOMINATIVE_SINGULAR: u16 = 0;

/// Where Synodal Church Slavonic inflects otherwise than classical Old
/// Church Slavonic: morphology the Synodal books attest, not spelling (that
/// is `to_surface`'s). The old n-stems' nominative singular in `-ꙑ` is
/// remade on the accusative: `камꙑ` is `ка́мень`, `пламꙑ` `пла́мень`.
const SYNODAL_OVERRIDES: &[(&str, u16, &str)] = &[
    ("камꙑ", NOMINATIVE_SINGULAR, "ка́мень"),
    ("пламꙑ", NOMINATIVE_SINGULAR, "пла́мень"),
];
