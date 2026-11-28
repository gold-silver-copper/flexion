//! Old Church Slavonic, its Synodal recension, and Interslavic: configured
//! before their dumps exist, checked on synthetic entries.

use flexion::Known;
use flexion_configs::{interslavic, old_church_slavonic as ocs};
use flexion_train::cells::Cells;
use flexion_train::choose::Settings;
use flexion_train::extract::{self, Lexeme, PosData};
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
fn both_configs_are_valid_addressable_and_outside_the_built_languages() -> R<()> {
    for name in ["old_church_slavonic", "interslavic"] {
        let lang = flexion_configs::by_name(name).ok_or(name)?;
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
    assert!("ꙋѹѣѧѫꙑ".chars().all(|c| o.is_vowel(c)));
    assert_eq!(o.key("ꙁѣло ꙃꙋ"), "зѣло ѕꙋ");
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
];

#[test]
fn the_six_dump_repairs_put_each_form_in_its_own_cell_only() -> R<()> {
    let lang = ocs::language();
    let script = Script::new(&lang.spelling);
    let data = with_file("ocs.jsonl", OCS_DUMP, |p| {
        extract::extract(&lang, &script.orthography(), p)
    })?;
    let lexemes = || data.iter().flat_map(|d| &d.lexemes);
    assert!(lexemes().all(|l| l.lemma != "ⰳⱃⰰⰴⱏ"));
    for &(part, w, form, group, values) in PLACED {
        let d = data.get(part).ok_or(w)?;
        let l = d.lexemes.iter().find(|l| l.lemma == w).ok_or(w)?;
        let want: Vec<usize> = cell(&lang, part, group, values).into_iter().collect();
        assert_eq!(cells_of(l, form), want, "{w} {form}");
    }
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
}

const DICTIONARY: &str = "id\tisv\taddition\tpartOfSpeech\tforms
1\tgrad\t\tm.inan.\t
2\tbrat\t\tm.anim.\t
3\tžena\t\tf.\t
4\tselo\t\tn.\t
5\tdobry\t\tadj.\t
6\tdělati\t\tv.\t
7\tsestra\t\tf.\t
8\tpisati\t(piše)\tv.\t
9\tkrasny\t\tadj.\t
10\tčitati\t\tv.\t
11\tmesto\t\tn.\t
12\tglup\t\tconj.\t
13\tdom\t\tm.inan.\tnominative+singular=dom;genitive+singular=doma;nominative+plural=domy
";

#[test]
fn the_interslavic_dictionary_reads_safely_and_keeps_seeds_apart() -> R<()> {
    let read = |text: &str| -> R<Vec<flexion_train::kaikki::Entry>> {
        with_file("isv.tsv", text, |p| {
            let mut out = Vec::new();
            interslavic::read_dictionary(p, &mut |e| out.push(e)).map(|_| out)
        })
    };
    assert!(read("id\tword\tpartOfSpeech\n1\tgrad\tm.inan.\n").is_err());
    assert!(read("id\tisv\tpartOfSpeech\n1\tgrad\t\n2\tdom\tm.inan.\n").is_err());
    assert!(read("isv\tpartOfSpeech\taddition\npisati\tv.\n").is_err());
    assert!(read("isv\tpartOfSpeech\n\t\t\ngrad\tm.inan.\n").is_err());
    assert!(read("isv\tpartOfSpeech\tforms\ngrad\tm.inan.\tgenitive+singular:grada\n").is_err());
    assert!(
        read("isv\tpartOfSpeech\tforms\ngrad\tm.inan.\tnominative+singular=grad;bad\n").is_err()
    );
    assert_eq!(
        read("\u{FEFF}partOfSpeech\tisv\r\nm.inan.\tgrad\r\n")?.len(),
        1
    );
    let entries = read(DICTIONARY)?;
    // Neither an unrecognized part of speech nor addition guesses a paradigm.
    let skipped = |w: &str| entries.iter().all(|e| e.word != w);
    assert!(skipped("pisati") && skipped("glup") && !skipped("grad"));
    // Table forms only: the canonical form, a noun's gender, has none.
    let sources = |w: &str| -> Vec<&str> {
        let e = entries.iter().find(|e| e.word == w);
        let forms = e.into_iter().flat_map(|e| &e.forms);
        forms.filter_map(|f| f.source.as_deref()).collect()
    };
    assert_eq!(sources("dom"), [interslavic::ATTESTED_SOURCE; 3]);
    assert_eq!(sources("grad"), [interslavic::SEED_SOURCE; 14]);
    // Learned from the dictionary, the grammar gives each form and reads
    // each back as its word's, and only as what its readings build.
    let lang = interslavic::language();
    let script = Script::new(&lang.spelling);
    let o = script.orthography();
    let mut data = vec![PosData::default(); lang.parts.len()];
    let source = interslavic::official_dictionary();
    with_file("isv-all.tsv", DICTIONARY, |p| {
        extract::add_custom_source(&lang, &o, &mut data, &source, p)
    })?;
    let seed = |w: &str| data.iter().flat_map(|d| &d.lexemes).find(|l| l.key == w);
    assert_eq!(seed("dom").map(interslavic::is_seed), Some(false));
    assert_eq!(seed("grad").map(interslavic::is_seed), Some(true));
    let key = |w: &str| o.key(&o.read(w).letters);
    let mut checked = 0;
    for (part, d) in lang.parts.iter().zip(&data) {
        let shape = flexion_train::shape(&lang, part)?;
        let learned = flexion_train::learn::learn(o, &shape, &d.lexemes, Settings::default());
        let (g, index) = (&learned.grammar, learned.grammar.index());
        for l in &d.lexemes {
            for (c, forms) in l.cells.iter().enumerate() {
                let Some(want) = forms.first() else { continue };
                let best = g.best(&l.full, c, &Known::default());
                assert_eq!(key(&best), key(want), "{} {c}", l.full);
                let a = g.analyze(&index, want, usize::MAX);
                let of = |r: &flexion::Analysis<'_>| {
                    key(&r.lemma) == l.key && r.cells.iter().any(|&x| usize::from(x) == c)
                };
                assert!(a.readings.iter().any(of), "{want}: {a:?}");
                for r in &a.readings {
                    let Some(p) = r.paradigm else { continue };
                    let built = g.built_as(&r.lemma, usize::from(p));
                    for &x in &r.cells {
                        let forms = built.get(usize::from(x)).into_iter().flatten();
                        let gives = forms.into_iter().any(|f| key(f) == key(want));
                        assert!(gives, "{want}: {r:?}");
                    }
                }
                checked += 1;
            }
        }
    }
    assert!(checked > 100, "{checked}");
    Ok(())
}
