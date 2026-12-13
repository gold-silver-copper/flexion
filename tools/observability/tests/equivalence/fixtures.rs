//! Public textbook words and an owned, invented grammar; no external data.
use super::{forward, reverse};
use flexion::{Grammar, Known, Paradigm, Sharpness, Trust};

pub(super) fn run() {
    macro_rules! language {
        ($lang:ident, $noun:literal => $surface:literal @ $cell:ident, $($part:ident: $lemma:literal),+ $(,)?) => {{
            let g = &$lang::noun::GRAMMAR;
            let label = concat!(stringify!($lang), "/noun");
            let table = forward(g, $noun, &Known::default(), label);
            assert!(table.iter().any(|cell| !cell.is_empty()), "{label}");
            let cell = $lang::noun::cell::$cell;
            let given = Known { forms: &[(usize::from(cell), $surface)], ..Known::default() };
            forward(g, $noun, &given, concat!(stringify!($lang), "/noun/given"));
            reverse(g, $surface, label, |answer| {
                let erased: &dyn flexion::Analyze = g;
                assert!(answer.readings.iter().any(|r| r.cells.contains(&cell)
                    && erased.key(&r.lemma) == erased.key($noun)),
                    "{label}: missing textbook reverse reading and cell");
            });
            $(forward(&$lang::$part::GRAMMAR, $lemma, &Known::default(),
                concat!(stringify!($lang), "/", stringify!($part)));)+
        }};
    }
    language!(ancient_greek, "λόγος" => "λόγοι" @ NOM_PL, adjective: "καλός", numeral: "δύο",
        pronoun: "ἐγώ", proper_noun: "Σωκράτης", verb: "λύω");
    language!(english, "cat" => "cats" @ NOUN_PL, adjective: "big", adverb: "fast", proper_noun: "Smith", verb: "go");
    language!(finnish, "talo" => "talot" @ NOM_PL, adjective: "suuri", adverb: "nopeasti", numeral: "kaksi",
        postposition: "alla", pronoun: "minä", proper_noun: "Helsinki", verb: "puhua");
    language!(french, "cheval" => "chevaux" @ NOUN_PL, adjective: "grand", adverb: "vite", determiner: "ce",
        participle: "fait", verb: "aller");
    language!(german, "Kind" => "Kinder" @ NOM_PL, adjective: "gut", determiner: "dieser", numeral: "zwei",
        proper_noun: "Berlin", verb: "gehen");
    language!(italian, "libro" => "libri" @ NOUN_PL, adjective: "bello", adverb: "bene", determiner: "questo",
        participle: "fatto", verb: "andare");
    language!(latin, "rosa" => "rosārum" @ GEN_PL, adjective: "bonus", adverb: "bene", numeral: "duo",
        pronoun: "ego", proper_noun: "Roma", verb: "fero");
    language!(polish, "kot" => "koty" @ NOM_PL, adjective: "dobry", adverb: "dobrze", numeral: "dwa",
        pronoun: "ja", proper_noun: "Warszawa", verb: "robić");
    language!(russian, "книга" => "книги" @ NOM_PL, adjective: "новый", adverb: "хорошо", numeral: "два",
        pronoun: "я", proper_noun: "Москва", verb: "читать");
    language!(sanskrit, "देव" => "देवेन" @ INS_SG, adjective: "सुन्दर", numeral: "द्वि",
        pronoun: "अस्मद्", proper_noun: "कृष्ण", verb: "भवति");
    language!(spanish, "flor" => "flores" @ NOUN_PL, adjective: "bueno", adverb: "bien", determiner: "este", verb: "hacer");
    language!(turkish, "kitap" => "kitaplar" @ NOM_PL, adjective: "güzel", numeral: "iki", pronoun: "ben",
        proper_noun: "Ankara", verb: "gelmek");

    let perfect = usize::from(latin::verb::cell::ACT_PERF_1_SG);
    let supplied = Known {
        forms: &[(perfect, "tulī")],
        ..Known::default()
    };
    forward(&latin::verb::GRAMMAR, "fero", &supplied, "latin/verb/given");
    forward(
        &latin::verb::GRAMMAR,
        "ferō",
        &Known {
            full: true,
            ..supplied
        },
        "latin/verb/full-given",
    );
    let russian = Known {
        inherent: &[(0, 0)],
        ..Known::default()
    };
    forward(
        &russian::noun::GRAMMAR,
        "кот",
        &russian,
        "russian/noun/inherent",
    );

    owned();
}

fn owned() {
    const PERFECT: u16 = 1;
    const SECOND: u16 = 2;
    let mut grammar = Grammar::<u8> {
        orthography: Default::default(),
        cells: 4,
        lemma_cell: Some(0),
        capitalized: false,
        paradigms: vec![Paradigm {
            name: "regular".into(),
            words: 10,
            lemma: "~ō".into(),
            parent: None,
            inherent: Default::default(),
            table: "~ō\t~āvī|~uī\t=\t".into(),
            stems: Default::default(),
            reads: None,
            affix: None,
        }]
        .into(),
        paradigm: flexion::choice! { rules { "" => [0 10] regular } listed {} },
        relations: vec![
            flexion::relation!(SECOND, [PERFECT], [("~ī", "~istī")], rules {
            "" => [0 10],
        } listed {}, true, None),
        ]
        .into(),
        feature: None,
        prefixes: None,
        heads: Default::default(),
        compound: None,
        kept: Default::default(),
        accent: None,
        laws: None,
        spellings: Default::default(),
        marks: None,
        slots: Default::default(),
        tables: Default::default(),
        irregular: Default::default(),
        smoothing: 1.0,
        sharpness: Sharpness::ONE,
        trust: Trust::FULL,
    };
    let given = Known {
        forms: &[(1, "tulī")],
        ..Known::default()
    };
    let conflict = Known {
        forms: &[(1, "ferāvī"), (1, "tulī")],
        ..Known::default()
    };
    for (label, known, target) in [
        ("owned/bare", Known::default(), "ferāvistī"),
        ("owned/given", given, "tulistī"),
        ("owned/conflict", conflict, "ferāvistī"),
    ] {
        let table = forward(&grammar, "ferō", &known, label);
        assert_eq!(table[1][0].also, ["feruī"]);
        assert_eq!(table[2][0].form, target);
        assert!(table[3].is_empty());
    }
    grammar.paradigms.to_mut()[0].table = "~ō\t~āvī\t~x\t".into();
    let direct = forward(&grammar, "ferō", &given, "owned/masked");
    assert_eq!(direct[2][0].form, "ferx");
    reverse(&grammar, "ferx", "owned/direct", |answer| {
        assert!(
            answer
                .readings
                .iter()
                .any(|r| r.lemma == "ferō" && r.cells.contains(&SECOND))
        );
        assert_eq!(
            grammar.candidates("ferō", usize::from(SECOND), &Known::default())[0].form,
            "ferx"
        );
    });
    reverse(&grammar, "-", "owned/no-reading", |answer| {
        assert!(answer.readings.is_empty())
    });
}
