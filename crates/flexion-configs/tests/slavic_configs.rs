//! The Slavic configs outside the built languages (Old Church Slavonic and
//! its Synodal recension, Ukrainian, Czech, Bulgarian): checked offline on
//! synthetic entries shaped as the dumps' are.

use flexion_configs::old_church_slavonic as ocs;
use flexion_train::cells::Cells;
use flexion_train::extract::{self, Lexeme};
use flexion_train::script::Script;
use flexion_train::spec::Language;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

struct Clean(PathBuf);
impl Drop for Clean {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// `read` of a scratch file holding `text`, removed on drop.
fn with_file<T>(name: &str, text: &str, read: impl FnOnce(&Path) -> R<T>) -> R<T> {
    let dir = std::env::var_os("CARGO_TARGET_TMPDIR")
        .or_else(|| std::env::var_os("TMPDIR"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let path = dir.join(format!("flexion-slavic-{}-{name}", std::process::id()));
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    let _guard = Clean(path.clone());
    read(&path)
}

/// The cells of `l` that have `form`.
fn cells_of(l: &Lexeme, form: &str) -> Vec<usize> {
    let hits = l.cells.iter().map(|f| f.iter().any(|x| x == form));
    hits.enumerate()
        .filter_map(|(c, hit)| hit.then_some(c))
        .collect()
}

/// The cell of `group` with `values` (space-separated) in `lang`'s `part`.
fn cell(lang: &Language, part: usize, group: &str, values: &str) -> Option<usize> {
    let cells = Cells::new(lang, lang.parts.get(part)?).ok()?;
    cells.find(group, &values.split_whitespace().collect::<Vec<_>>())
}

#[test]
fn the_slavic_configs_are_valid_addressable_and_outside_the_built_languages() -> R<()> {
    for name in ["old_church_slavonic", "ukrainian", "czech", "bulgarian"] {
        let lang = flexion_configs::by_name(name).ok_or(name)?;
        assert_eq!(lang.name, name);
        lang.validate()?;
        assert!(flexion_configs::all().iter().all(|l| l.name != name));
    }
    assert_eq!(flexion_configs::all().len(), 12);
    let at = cell(&ocs::language(), 0, "noun", "Nominative Singular");
    assert_eq!(at, Some(usize::from(ocs::NOMINATIVE_SINGULAR)));
    Ok(())
}

#[test]
fn old_church_slavonic_reads_cyrillic_extended_and_folds_uk_first() {
    let script = Script::new(&ocs::language().spelling);
    let o = script.orthography();
    assert!("ꙋѹѣѧѫꙑꙇ".chars().all(|c| o.is_vowel(c)));
    assert_eq!(o.key("ꙁѣло ꙃꙋ"), "зѣло ѕꙋ");
    assert_eq!(o.key(&o.read("ДЬНꙆ").letters), "дьни");
    assert_eq!(o.key(&o.read("ОБꙆДѪЦѢ").letters), "обидѫцѣ");
    for w in ["ꙋчити", "ѹчити", "Ꙋчити"] {
        let read = o.read_with(w, Some(&ocs::PRE_FOLD));
        assert_eq!(read.letters, "оучити", "{w}");
        assert_eq!(o.vowel_count(&read.letters), 4, "{w}");
    }
}

const OCS_DUMP: &str = r#"{"word":"ⰳⱃⰰⰴⱏ","pos":"noun","lang_code":"cu","forms":[{"form":"ⰳⱃⰰⰴⰰ","tags":["genitive","singular"],"source":"declension"},{"form":"ⰳⱃⰰⰴⱏ","tags":["nominative","singular"],"source":"declension"},{"form":"града","tags":["genitive","singular"],"source":"declension"}]}
{"word":"градъ","pos":"noun","lang_code":"cu","forms":[{"form":"градъ","tags":["nominative","singular"],"source":"declension"},{"form":"ⰳⱃⰰⰴⰰ","tags":["genitive","singular"],"source":"declension"},{"form":"града","tags":["genitive","singular"],"source":"declension"}]}
{"word":"добръ","pos":"adj","lang_code":"cu","forms":[{"form":"t","tags":["table-tags"],"source":"declension"},{"form":"добръ","tags":["nominative","masculine","singular"],"source":"declension"},{"form":"t","tags":["table-tags"],"source":"declension"},{"form":"добрꙑи","tags":["nominative","masculine","singular"],"source":"declension"},{"form":"добра","tags":["genitive","masculine","singular","short-form"],"source":"declension"}]}
{"word":"правити","pos":"verb","lang_code":"cu","forms":[{"form":"правлю","tags":["present","first-person","singular"],"source":"conjugation"},{"form":"прави","tags":["aorist","third-person","singular","l-participle"],"source":"conjugation"},{"form":"правишѧ","tags":["error-unrecognized-form","third-person","plural"],"source":"conjugation"},{"form":"правь","tags":["imperative","second-person","singular","error-unrecognized-form"],"source":"conjugation"},{"form":"правѧ","tags":["active","present"],"source":"conjugation"},{"form":"правьнъ","tags":["error-unrecognized-form","passive","past"],"source":"conjugation"},{"form":"правѧщии","tags":["long-form","nominative","masculine","singular","active","present"],"source":"declension"},{"form":"правилъ","tags":["l-participle","masculine","singular"],"source":"conjugation"}]}
{"word":"сь","pos":"pron","lang_code":"cu","forms":[{"form":"сь","tags":["nominative","masculine","singular"],"source":"declension"},{"form":"сего","tags":["genitive","masculine","singular"],"source":"declension"},{"form":"мене","tags":["personal","genitive","singular"],"source":"declension"}]}
{"word":"ѥдинъ","pos":"num","lang_code":"cu","forms":[{"form":"ѥдинъ jedinŭ","tags":["nominative","masculine","singular"],"source":"declension"},{"form":"ѥдиного jedinogo","tags":["genitive","masculine","singular"],"source":"declension"},{"form":"genitive","tags":["genitive","feminine","singular"],"source":"declension"}]}
{"word":"пити","pos":"verb","lang_code":"cu","forms":[{"form":"no-table-tags","tags":["table-tags"],"source":"conjugation"},{"form":"l-self","tags":["inflection-template"],"source":"conjugation"},{"form":"питъ","tags":["supine"],"source":"conjugation"},{"form":"пьѭ","tags":["error-unrecognized-form","present","singular"],"source":"conjugation"},{"form":"пьѥши","tags":["error-unrecognized-form","present","singular"],"source":"conjugation"},{"form":"пьѥтъ","tags":["error-unrecognized-form","present","singular"],"source":"conjugation"},{"form":"пихъ","tags":["aorist","error-unrecognized-form","singular"],"source":"conjugation"},{"form":"пи","tags":["aorist","error-unrecognized-form","singular"],"source":"conjugation"},{"form":"-","tags":["error-unrecognized-form","imperative","singular"],"source":"conjugation"},{"form":"пьи","tags":["error-unrecognized-form","imperative","singular"],"source":"conjugation"},{"form":"плохо","tags":["error-unrecognized-form","imperfect","singular"],"source":"conjugation"},{"form":"grc-conj","tags":["inflection-template"],"source":"conjugation"},{"form":"пью","tags":["present","first-person","plural"],"source":"conjugation"}]}
"#;

/// Each repaired form and the one cell it fills (`part`, word, form, group,
/// values), by repair; a form with no group fills none.
#[rustfmt::skip]
const PLACED: &[(usize, &str, &str, &str, &str)] = &[
    (0, "градъ", "ⰳⱃⰰⰴⰰ", "", ""), // 1. Glagolitic forms go,
    (0, "градъ", "града", "noun", "Genitive Singular"),
    (2, "правити", "правѧщии", "", ""), // 2. as do participle declensions
    (3, "сь", "мене", "", ""), // and the personal pronoun's table.
    (3, "сь", "сего", "pronoun", "Genitive Masculine Singular"),
    (1, "добръ", "добръ", "adjective", "Nominative Masculine Singular"), // 3. Long and short.
    (1, "добръ", "добрꙑи", "adjective_long", "Nominative Masculine Singular"),
    (1, "добръ", "добра", "adjective", "Genitive Masculine Singular"),
    (4, "ѥдинъ", "ѥдиного", "numeral", "Genitive Masculine Singular"), // 4. Romanizations go,
    (4, "ѥдинъ", "genitive", "", ""), // as do header labels.
    (2, "правити", "прави", "verb", "Aorist Third Singular"), // 5. Finite forms,
    (2, "правити", "правишѧ", "verb", "Aorist Third Plural"),
    (2, "правити", "правилъ", "verb_l_participle", "Masculine Singular"),
    (2, "правити", "правь", "", ""), // imperative unrecognized stays dropped,
    (2, "правити", "правьнъ", "", ""), // and no non-finite unrecognized one.
    (2, "правити", "правѧ", "verb_participle", "Active Present"), // 6. Participles.
    (2, "пити", "питъ", "verb_supine", ""), // 7. l-self template + untagged persons:
    (2, "пити", "пьѭ", "verb", "Present First Singular"),
    (2, "пити", "пьѥши", "verb", "Present Second Singular"),
    (2, "пити", "пьѥтъ", "verb", "Present Third Singular"),
    (2, "пити", "пихъ", "verb", "Aorist First Singular"),
    (2, "пити", "плохо", "", ""), // wrong row count stays dropped,
    (2, "пити", "пью", "", ""),   // and 3-letter foreign template (grc-conj) stays dropped.
];

#[test]
fn the_six_dump_repairs_put_each_form_in_its_own_cell_only() -> R<()> {
    let lang = ocs::language();
    let script = Script::new(&lang.spelling);
    let data = with_file("ocs.jsonl", OCS_DUMP, |p| {
        extract::extract(&lang, &script.orthography(), p, false)
    })?;
    let lexemes = || data.iter().flat_map(|d| &d.lexemes);
    assert!(lexemes().all(|l| l.lemma != "ⰳⱃⰰⰴⱏ"));
    for &(part, w, form, group, values) in PLACED {
        let d = data.get(part).ok_or(w)?;
        let l = d.lexemes.iter().find(|l| l.lemma == w).ok_or(w)?;
        let want: Vec<usize> = cell(&lang, part, group, values).into_iter().collect();
        assert_eq!(cells_of(l, form), want, "{w} {form}");
    }
    // Syncretic 2sg/3sg rows in `l-self` tables populate BOTH second and third person.
    let d = data.get(2).ok_or("verb")?;
    let piti = d.lexemes.iter().find(|l| l.lemma == "пити").ok_or("пити")?;
    assert_eq!(
        cells_of(piti, "пи"),
        [
            cell(&lang, 2, "verb", "Aorist Second Singular").ok_or("aor 2sg")?,
            cell(&lang, 2, "verb", "Aorist Third Singular").ok_or("aor 3sg")?,
        ]
    );
    assert_eq!(
        cells_of(piti, "пьи"),
        [
            cell(&lang, 2, "verb_imperative", "SecondSingular").ok_or("imp 2sg")?,
            cell(&lang, 2, "verb_imperative", "ThirdSingular").ok_or("imp 3sg")?,
        ]
    );
    let romanized = lexemes().flat_map(|l| l.cells.iter().flatten());
    assert!(romanized.flat_map(|f| f.chars()).all(|c| !c.is_ascii()));
    Ok(())
}

#[test]
fn the_synodal_recension_round_trips_and_reads_its_marks_and_titla() {
    let r = ocs::synodal_recension();
    assert!(r.orthography.folded.is_sorted());
    for w in ["оучение", "мариа", "доухъ", "соуди", "градъ"] {
        let back = r.normalize(&r.surface(w));
        assert!(back.contains(&w.to_string()), "{w}: {back:?}");
    }
    assert_eq!(r.surface("оучение"), "ᲂученіе");
    assert_eq!(r.surface("соуди"), "сꙋди");
    let kind = |w: &str| r.read(w).stress.map(|s| s.kind);
    assert_eq!(kind("ра̑би"), Some(2));
    assert_eq!(kind("ра́би"), Some(0));
    assert_eq!(kind("рабѐ"), Some(1));
    assert_eq!(r.read("мы̀").letters, "мꙑ");
    assert_eq!(kind("мы̀"), Some(1));
    assert_eq!(r.read("є҆сѝ"), r.read("еси\u{300}"));
    assert_eq!(r.normalize("ѻнъ"), ["онъ"]);
    assert_eq!(r.normalize("бг҃ъ"), ["богъ"]);
    assert_eq!(r.normalize("Гс҃ь"), ["господь"]);
    assert_eq!(r.normalize("гл҃а"), ["глагола", "глава"]);
    assert_eq!(r.normalize("гл҃а̀"), ["глагола", "глава"]);
    assert_eq!(r.normalize("Гл\u{484}\u{483}а"), ["глагола", "глава"]);
    assert_eq!(r.normalize("Гл҃а"), r.normalize("гл\u{483}а"));
    let nom = ocs::NOMINATIVE_SINGULAR;
    assert_eq!(r.surface_for("камꙑ", nom, "камꙑ"), "ка́мень");
    let surface = r.surface("камене");
    assert_eq!(r.surface_for("камꙑ", nom + 1, "камене"), surface);
    assert_eq!(r.surface_for("доухъ", nom, "доухъ"), r.surface("доухъ"));
    assert_eq!(r.normalize("ДЬНꙆ"), ["дьни"]);
}

/// A dump line: `forms` are `(form, tags)`, tags space-separated, table
/// forms all (a `source`). No string has a quote or backslash.
fn entry(code: &str, pos: &str, word: &str, head: &str, forms: &[(&str, &str)]) -> String {
    let forms: Vec<String> = (forms.iter())
        .map(|(f, t)| {
            let tags: Vec<String> = t.split_whitespace().map(|t| format!("\"{t}\"")).collect();
            format!(
                r#"{{"form":"{f}","tags":[{}],"source":"t"}}"#,
                tags.join(",")
            )
        })
        .collect();
    format!(
        r#"{{"word":"{word}","pos":"{pos}","lang_code":"{code}","head_templates":[{head}],"forms":[{}]}}"#,
        forms.join(",")
    )
}

const T: &str = "inflection-template";

/// Ukrainian, Czech and Bulgarian entries as the dumps write them: each with
/// a foreign table to reject, and the forms each repair moves.
#[rustfmt::skip]
fn dumps() -> [(&'static str, Vec<String>); 3] {
    let cs_noun = r#"{"name":"cs-noun","args":{"1":"m-in"}}"#;
    let cs_verb = r#"{"name":"cs-verb","args":{"a":"pf"}}"#;
    let uk = vec![
        entry("uk", "noun", "кіт", "", &[("uk-ndecl", T), ("кіт", "nominative singular"), ("кота", "genitive singular"), ("ru-noun-table", T), ("котъ", "genitive singular")]),
        entry("uk", "noun", "кит", "", &[("ru-noun-table", T), ("кит", "nominative singular"), ("кита", "genitive singular")]),
        entry("uk", "verb", "послати", "", &[("uk-conj", T), ("послати", "infinitive perfective"), ("пошлю", "first-person future perfective singular"),
            ("impersonal: послано", "passive past perfective"), ("-", "first-person perfective present singular"),
            ("Past conjugation of бути + past tense", "error-unrecognized-form past perfect")]),
        entry("uk", "verb", "родити", "", &[("uk-conj", T), ("родити", "infinitive"), ("роджу", "first-person future singular"), ("родитиму", "first-person singular"),
            ("матиму", "first-person future imperfective singular"), ("писав", "first-person masculine past singular")]),
    ];
    let cs = vec![
        entry("cs", "noun", "hrad", cs_noun, &[("cs-ndecl", T), ("hrad", "nominative singular"), ("hradu", "genitive singular"), ("zlw-ocs-ndecl", T), ("hradá", "genitive singular")]),
        entry("zlw-ocs", "noun", "hrad", "", &[("zlw-ocs-ndecl", T), ("hrad", "nominative singular"), ("hradá", "genitive singular")]),
        entry("cs", "noun", "dóm", "", &[("de-ndecl", T), ("dóm", "nominative singular"), ("dómu", "genitive singular")]),
        entry("cs", "noun", "box", "", &[("inflection-box-top", T), ("box", "nominative singular"), ("boxu", "genitive singular")]),
        entry("cs", "adj", "bystrý", "", &[("cs-adecl", T), ("bystrý", "masculine nominative singular"), ("bystří", "animate masculine nominative plural"),
            ("bystré", "inanimate nominative"), ("bystré", "feminine nominative"), ("bystré", "accusative feminine plural"), ("bystra", "feminine short-form singular")]),
        entry("cs", "verb", "zout", cs_verb, &[("cs-conj-za-čít", T), ("zout", "infinitive"), ("zuji", "first-person indicative present singular"), ("The verb zout does not have present tense.", "")]),
        entry("cs", "verb", "být", "", &[("inflection-box-top", T), ("být", "infinitive"), ("jsem", "first-person indicative present singular")]),
    ];
    let bg = vec![
        entry("bg", "noun", "град", "", &[("bg-ndecl", T), ("град", "indefinite singular"), ("градът", "definite singular subjective"), ("града", "definite objective singular"),
            ("гради", "count-form plural"), ("bg-ndecl-pre1945", T), ("градъ", "indefinite singular")]),
        entry("bg", "noun", "день", "", &[("bg-ndecl-pre1945", T), ("день", "indefinite singular"), ("деня", "definite singular")]),
        entry("bg", "adj", "руски", "", &[("bg-adecl", T), ("ру́ски", "comparative indefinite masculine singular"), ("ру́ската", "comparative definite feminine singular"), ("поли́тичен", "comparative indefinite neuter singular")]),
        entry("bg", "adj", "лис", "", &[("bg-adecl", T), ("лис", "indefinite masculine singular"), ("по́-ли́са", "comparative feminine indefinite singular"), (" По́-ли́со", "comparative neuter indefinite singular")]),
        entry("bg", "verb", "сера", "", &[("imperfective transitive", "table-tags"), ("bg-conj", T), ("сера", "first-person indicative present singular"),
            ("срах", "aorist first-person indicative singular"), ("бил съм", "first-person indicative masculine perfect present singular"), ("none", "dubitative past perfect present")]),
    ];
    [("ukrainian", uk), ("czech", cs), ("bulgarian", bg)]
}

/// Each form and the cells it fills: `(language, part, word, form, group,
/// values)`, alternatives `|`-separated; no group, none. A word with no
/// form listed has no lexeme.
#[rustfmt::skip]
const SLAVIC: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("ukrainian", "noun", "кіт", "кота", "noun", "Genitive Singular"),
    ("ukrainian", "noun", "кіт", "котъ", "", ""), // a foreign table's forms go,
    ("ukrainian", "noun", "кит", "", "", ""), // and so does a word with only one.
    ("ukrainian", "verb", "послати", "пошлю", "non_past", "First Singular"), // the perfective future,
    ("ukrainian", "verb", "послати", "impersonal: послано", "", ""), // a table's note goes,
    ("ukrainian", "verb", "родити", "роджу", "non_past", "First Singular"), // two aspects' non-past
    ("ukrainian", "verb", "родити", "родитиму", "future", "First Singular"), // and future,
    ("ukrainian", "verb", "родити", "матиму", "future", "First Singular"), // imperfective future stays future,
    ("ukrainian", "verb", "родити", "писав", "past", "Masculine"), // person-tagged past never enters future.
    ("czech", "noun", "hrad", "hradu", "noun", "Genitive Singular"),
    ("czech", "noun", "hrad", "hradá", "", ""), // Old Czech's table goes,
    ("czech", "noun", "dóm", "", "", ""), // as does German's,
    ("czech", "noun", "box", "", "", ""), // and inflection-box-top on a noun.
    ("czech", "adjective", "bystrý", "bystří", "adjective", "Nominative MasculineAnimate Plural"),
    ("czech", "adjective", "bystrý", "bystré", "adjective", "Nominative MasculineInanimate Plural|Nominative Feminine Plural|Accusative MasculineAnimate Plural|Accusative MasculineInanimate Plural|Accusative Feminine Plural"),
    ("czech", "adjective", "bystrý", "bystra", "", ""), // short forms go,
    ("czech", "verb", "zout", "zuji", "present", "First Singular"),
    ("czech", "verb", "zout", "The verb zout does not have present tense.", "", ""), // as do notes,
    ("czech", "verb", "být", "jsem", "present", "First Singular"), // while irregular verbs use inflection-box-top.
    ("bulgarian", "noun", "град", "градът", "noun", "Definite Singular"),
    ("bulgarian", "noun", "град", "града", "noun", "Objective Singular"),
    ("bulgarian", "noun", "град", "гради", "count_form", ""),
    ("bulgarian", "noun", "град", "градъ", "", ""), // the pre-1945 table goes,
    ("bulgarian", "noun", "день", "", "", ""),
    ("bulgarian", "adjective", "руски", "ру́ски", "adjective", "Masculine Indefinite"), // a positive tagged comparative,
    ("bulgarian", "adjective", "руски", "ру́ската", "adjective", "Feminine Definite"),
    ("bulgarian", "adjective", "руски", "поли́тичен", "adjective", "Neuter Indefinite"), // leading `по` without hyphen stays positive,
    ("bulgarian", "adjective", "лис", "по́-ли́са", "comparative", "Feminine Indefinite"), // a comparative,
    ("bulgarian", "adjective", "лис", "по́-ли́со", "comparative", "Neuter Indefinite"), // even capitalized/trimmed.
    ("bulgarian", "verb", "сера", "срах", "aorist", "First Singular"),
    ("bulgarian", "verb", "сера", "бил съм", "", ""), // Phrases go.
];

#[test]
fn ukrainian_czech_and_bulgarian_tables_fill_their_own_cells_only() -> R<()> {
    for (name, lines) in dumps() {
        let lang = flexion_configs::by_name(name).ok_or(name)?;
        let script = Script::new(&lang.spelling);
        let data = with_file(name, &(lines.join("\n") + "\n"), |p| {
            extract::extract(&lang, &script.orthography(), p, false)
        })?;
        let part = |p: &str| {
            lang.parts
                .iter()
                .position(|x| x.name == p)
                .ok_or(p.to_string())
        };
        let lexeme = |p: usize, w: &str| data.get(p)?.lexemes.iter().find(|l| l.lemma == w);
        for &(_, p, w, form, group, values) in SLAVIC.iter().filter(|s| s.0 == name) {
            let p = part(p)?;
            if form.is_empty() {
                assert!(lexeme(p, w).is_none(), "{name} {w}");
                continue;
            }
            let l = lexeme(p, w).ok_or(format!("{name} {w}"))?;
            let mut want: Vec<usize> = if group.is_empty() {
                Vec::new()
            } else {
                values
                    .split('|')
                    .map(|v| {
                        cell(&lang, p, group, v)
                            .ok_or_else(|| format!("unknown cell {name} {group} {v}"))
                    })
                    .collect::<R<Vec<_>>>()?
            };
            want.sort();
            assert_eq!(cells_of(l, form), want, "{name} {w} {form}");
        }
        // Inherent features: from the head line (Czech gender), the table's
        // heading (Bulgarian aspect), or the tags (Ukrainian aspect).
        let (p, w, value) = match name {
            "czech" => ("noun", "hrad", "MasculineInanimate"),
            "bulgarian" => ("verb", "сера", "Imperfective"),
            _ => ("verb", "послати", "Perfective"),
        };
        let p = part(p)?;
        let l = lexeme(p, w).ok_or(w)?;
        let feature = lang
            .parts
            .get(p)
            .and_then(|x| x.inherent.first())
            .ok_or(w)?;
        let values = &lang.feature(feature).ok_or(w)?.values;
        let at = values
            .iter()
            .position(|v| v.name == value)
            .and_then(|i| u8::try_from(i).ok());
        assert_eq!(l.inherent.first().copied(), at, "{name} {w}");
    }
    Ok(())
}
