//! Invariant and law tests for the Phase 3 CoNLL-U reader, `cell_ud_feats`,
//! and Layer 5 `ContextualTagger` fused with Layer 2 `Morphology`.

use flexion::{
    ContextualTagger, Known, Morphology, PosAnalyzer, TagSource, TrainToken, Upos, feat_value, rule,
};
use flexion_train::extract::{Editors, Lexeme, Of};
use flexion_train::spec::{FormSource, Group, Hooks, Language, PartOfSpeech, Spelling, TagPolicy};
use flexion_train::{choose, conllu, features, learn, script, ud};

struct NoHooks;
impl Hooks for NoHooks {}

/// Minimal synthetic Slavic-like language with syncretic nouns (GenSg = NomPl
/// in `-и`, LocSg = DatSg in `-ѣ`) and a regular verb paradigm, used to test
/// Layer 2 + Layer 5 invariants cleanly without external dumps.
fn mini_lang() -> Language {
    Language {
        name: "mini",
        display: "Mini",
        wiktionary: "xx",
        version: "0.1.0",
        description: "synthetic test language",
        features: features! {
            Case "case" {
                Nominative "nom" ["nominative"],
                Genitive "gen" ["genitive"],
                Dative "dat" ["dative"],
                Locative "loc" ["locative"],
            }
            Number "number" {
                Singular "sg" ["singular"],
                Plural "pl" ["plural"],
            }
            Person "person" {
                First "1" ["first-person"],
                Third "3" ["third-person"],
            }
        },
        parts: vec![
            PartOfSpeech {
                name: "noun",
                doc: "noun",
                wiktionary: vec!["noun"],
                templates: vec![],
                forms: FormSource::All,
                groups: vec![Group {
                    name: "noun",
                    doc: "noun",
                    features: vec!["Case", "Number"],
                    all: vec![],
                    any: vec![],
                    none: vec![],
                    from_head: false,
                }],
                lemma: Some(("noun", vec!["Nominative", "Singular"])),
                citation: vec![],
                inherent: vec![],
                capitalized: false,
                lemmas_from: vec![],
                max_words: None,
                learns_from: None,
            },
            PartOfSpeech {
                name: "verb",
                doc: "verb",
                wiktionary: vec!["verb"],
                templates: vec![],
                forms: FormSource::All,
                groups: vec![Group {
                    name: "present",
                    doc: "present",
                    features: vec!["Person", "Number"],
                    all: vec!["indicative", "present"],
                    any: vec![],
                    none: vec![],
                    from_head: false,
                }],
                lemma: None,
                citation: vec![],
                inherent: vec![],
                capitalized: false,
                lemmas_from: vec![],
                max_words: None,
                learns_from: None,
            },
        ],
        spelling: Spelling {
            fold_case: true,
            vowels: "аеиоуѣ",
            ..Spelling::default()
        },
        tags: TagPolicy::default(),
        hooks: Box::new(NoHooks),
        extra: None,
        readme_intro: "",
        nonce: vec![],
        editions: vec![],
        sources: vec![],
    }
}

fn make_noun(order: usize, stem: &str) -> Lexeme {
    let lemma = format!("{stem}а");
    Lexeme {
        key: lemma.clone(),
        full: lemma.clone(),
        lemma,
        inherent: vec![],
        cells: vec![
            vec![format!("{stem}а")], // Nom Sg
            vec![format!("{stem}и")], // Nom Pl (syncretic with Gen Sg!)
            vec![format!("{stem}и")], // Gen Sg
            vec![format!("{stem}ъ")], // Gen Pl
            vec![format!("{stem}ѣ")], // Dat Sg (syncretic with Loc Sg!)
            vec![format!("{stem}амъ")],
            vec![format!("{stem}ѣ")], // Loc Sg
            vec![format!("{stem}ахъ")],
        ],
        order,
        senses: 1,
        source: 0,
        vulgar: false,
        of: Of::Own,
        editors: Editors::default(),
    }
}

fn make_verb(order: usize, stem: &str) -> Lexeme {
    let lemma = format!("{stem}ти");
    Lexeme {
        key: lemma.clone(),
        full: lemma.clone(),
        lemma,
        inherent: vec![],
        cells: vec![
            vec![format!("{stem}ѫ")],
            vec![format!("{stem}мъ")],
            vec![format!("{stem}тъ")],
            vec![format!("{stem}ѫтъ")],
        ],
        order,
        senses: 1,
        source: 0,
        vulgar: false,
        of: Of::Own,
        editors: Editors::default(),
    }
}

#[test]
fn layer2_plus_layer5_soundness_determinism_and_oov_gain() -> Result<(), String> {
    let lang = mini_lang();
    let scr = script::Script::new(&lang.spelling);
    let ortho = scr.orthography();
    let settings = choose::Settings::default();

    let noun_stems = [
        "вод",
        "жен",
        "рѣк",
        "голов",
        "стран",
        "рук",
        "ног",
        "зим",
        "весн",
        "гор",
        "сил",
        "вѣр",
        "мѣр",
        "дух",
        "книг",
        "звѣзд",
        "трав",
        "слѣз",
        "пчел",
        "рыб",
    ];
    let verb_stems = [
        "нес",
        "вед",
        "пас",
        "тряс",
        "мет",
        "плет",
        "гнет",
        "цвѣт",
        "бред",
        "клад",
        "пад",
        "крад",
        "сѣд",
        "мог",
        "берег",
        "пек",
        "тек",
        "рек",
        "сек",
        "влек",
    ];
    let nouns: Vec<Lexeme> = noun_stems
        .iter()
        .enumerate()
        .map(|(i, s)| make_noun(i, s))
        .collect();
    let verbs: Vec<Lexeme> = verb_stems
        .iter()
        .enumerate()
        .map(|(i, s)| make_verb(i, s))
        .collect();

    let n_shape = flexion_train::shape(&lang, &lang.parts[0])?;
    let v_shape = flexion_train::shape(&lang, &lang.parts[1])?;
    let n_learned = learn::learn(ortho, &n_shape, &nouns, settings);
    let v_learned = learn::learn(ortho, &v_shape, &verbs, settings);

    let n_feats = ud::cell_ud_feats(&lang, &lang.parts[0])?;
    let v_feats = ud::cell_ud_feats(&lang, &lang.parts[1])?;
    assert_eq!(n_feats.len(), n_learned.grammar.cells);
    assert_eq!(v_feats.len(), v_learned.grammar.cells);
    assert!(
        v_feats
            .iter()
            .all(|f| feat_value(f, "VerbForm") == Some("Fin"))
    );

    let morph = Morphology::new(vec![
        PosAnalyzer::new(Upos::Noun, &n_learned.grammar, n_feats),
        PosAnalyzer::new(Upos::Verb, &v_learned.grammar, v_feats),
    ]);

    // UD training corpus: only first 6 stems seen; `въ` governs Loc, `отъ` governs Gen, `къ` governs Dat.
    let mut train_text = String::new();
    for (i, stem) in noun_stems.iter().take(6).enumerate() {
        let v = verb_stems[i];
        train_text.push_str(&format!(
            "# sent_id = tr-{i}-loc\n\
             1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n\
             2\t{stem}ѣ\t{stem}а\tNOUN\t_\tCase=Loc|Number=Sing\t3\tobl\t_\t_\n\
             3\t{v}тъ\t{v}ти\tVERB\t_\tMood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin\t0\troot\t_\t_\n\n\
             # sent_id = tr-{i}-dat\n\
             1\tкъ\tкъ\tADP\t_\t_\t2\tcase\t_\t_\n\
             2\t{stem}ѣ\t{stem}а\tNOUN\t_\tCase=Dat|Number=Sing\t3\tobl\t_\t_\n\
             3\t{v}ѫ\t{v}ти\tVERB\t_\tMood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin\t0\troot\t_\t_\n\n\
             # sent_id = tr-{i}-gen\n\
             1\tотъ\tотъ\tADP\t_\t_\t2\tcase\t_\t_\n\
             2\t{stem}и\t{stem}а\tNOUN\t_\tCase=Gen|Number=Sing\t3\tobl\t_\t_\n\
             3\t{v}ѫтъ\t{v}ти\tVERB\t_\tMood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin\t0\troot\t_\t_\n\n"
        ));
    }

    // Eval corpus: unseen stems + completely novel stem `лун` not in Wiktionary either!
    let mut eval_text = String::new();
    let eval_nouns = ["сил", "вѣр", "мѣр", "книг", "трав", "рыб", "лун"];
    let eval_verbs = ["пад", "крад", "мог", "пек", "тек", "рек", "влек"];
    for (i, (n, v)) in eval_nouns.iter().zip(eval_verbs.iter()).enumerate() {
        eval_text.push_str(&format!(
            "# sent_id = ev-{i}-loc\n\
             1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n\
             2\t{n}ѣ\t{n}а\tNOUN\t_\tCase=Loc|Number=Sing\t3\tobl\t_\t_\n\
             3\t{v}тъ\t{v}ти\tVERB\t_\tMood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin\t0\troot\t_\t_\n\n\
             # sent_id = ev-{i}-dat\n\
             1\tкъ\tкъ\tADP\t_\t_\t2\tcase\t_\t_\n\
             2\t{n}ѣ\t{n}а\tNOUN\t_\tCase=Dat|Number=Sing\t3\tobl\t_\t_\n\
             3\t{v}ѫ\t{v}ти\tVERB\t_\tMood=Ind|Number=Sing|Person=1|Tense=Pres|VerbForm=Fin\t0\troot\t_\t_\n\n\
             # sent_id = ev-{i}-gen\n\
             1\tотъ\tотъ\tADP\t_\t_\t2\tcase\t_\t_\n\
             2\t{n}и\t{n}а\tNOUN\t_\tCase=Gen|Number=Sing\t3\tobl\t_\t_\n\
             3\t{v}ѫтъ\t{v}ти\tVERB\t_\tMood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin\t0\troot\t_\t_\n\n"
        ));
    }

    let train_sents = conllu::parse_str(&train_text)?;
    let eval_sents = conllu::parse_str(&eval_text)?;
    let tagger = ud::train_tagger(&train_sents, Some(&morph));

    // 1. Determinism & Soundness invariant: every `TagSource::Flexion` token
    //    must regenerate its surface key when inflected forward at `cell`.
    for sent in &eval_sents {
        let surf: Vec<&str> = sent.tokens.iter().map(|t| t.form.as_str()).collect();
        let a = tagger.tag(&surf, Some(&morph));
        let b = tagger.tag(&surf, Some(&morph));
        assert_eq!(a, b, "tagger must be strictly deterministic");
        for tok in &a {
            assert!((0.0..=1.0).contains(&tok.confidence));
            if let TagSource::Flexion {
                cell: Some(cell), ..
            } = tok.source
            {
                let g = match tok.upos {
                    Upos::Noun => &n_learned.grammar,
                    Upos::Verb => &v_learned.grammar,
                    _ => continue,
                };
                let cands = g.candidates(&tok.lemma, usize::from(cell), &Known::default());
                let want_key = ortho.key(&ortho.read(&tok.surface).letters);
                assert!(
                    cands
                        .iter()
                        .any(|c| ortho.key(&ortho.read(&c.form).letters) == want_key),
                    "soundness failed: {} cell {} did not generate {}",
                    tok.lemma,
                    cell,
                    tok.surface
                );
            }
        }
    }

    // 2. Preposition case-government disambiguates syncretic `-ѣ` (`въ лунѣ` = Loc vs `къ лунѣ` = Dat).
    let loc_tagged = tagger.tag(&["въ", "лунѣ", "влектъ"], Some(&morph));
    let dat_tagged = tagger.tag(&["къ", "лунѣ", "влекѫ"], Some(&morph));
    assert_eq!(loc_tagged[1].lemma, "луна");
    assert_eq!(feat_value(&loc_tagged[1].feats, "Case"), Some("Loc"));
    assert_eq!(dat_tagged[1].lemma, "луна");
    assert_eq!(feat_value(&dat_tagged[1].feats, "Case"), Some("Dat"));

    // 3. Full evaluation: Layer 2 + Layer 5 achieves high OOV lemma accuracy & syncretism disambiguation.
    let rep = ud::evaluate(&tagger, &eval_sents, Some(&morph), Some(&ortho));
    assert!(
        rep.open_oov_lemma_acc() >= 95.0,
        "expected >=95% OOV open lemma accuracy, got {:.2}%",
        rep.open_oov_lemma_acc()
    );
    assert!(
        rep.syncretism_acc() >= 95.0,
        "expected >=95% syncretism disambiguation accuracy, got {:.2}% ({}/{})",
        rep.syncretism_acc(),
        rep.syncretic_best_cell,
        rep.syncretic_gold
    );
    Ok(())
}

#[test]
fn attested_irregular_oov_and_recension_beat_ud_baseline() -> Result<(), String> {
    let lang = mini_lang();
    let scr = script::Script::new(&lang.spelling);
    let ortho = scr.orthography();
    let settings = choose::Settings::default();

    // Include an irregular noun (`дьнь` -> LocSg `дьни`, GenSg `дьне`) alongside regular `-а` nouns.
    let mut nouns: Vec<Lexeme> = ["вод", "жен", "рѣк", "голов", "стран", "рук", "ног", "зим"]
        .iter()
        .enumerate()
        .map(|(i, s)| make_noun(i, s))
        .collect();
    nouns.push(Lexeme {
        key: "дьнь".into(),
        full: "дьнь".into(),
        lemma: "дьнь".into(),
        inherent: vec![],
        cells: vec![
            vec!["дьнь".into()],
            vec!["дьни".into()],
            vec!["дьне".into()],
            vec!["дьнии".into()],
            vec!["дьни".into()],
            vec!["дьнемъ".into()],
            vec!["дьни".into()],
            vec!["дьньхъ".into()],
        ],
        order: 99,
        senses: 10,
        source: 0,
        vulgar: false,
        of: Of::Own,
        editors: Editors::default(),
    });
    let n_shape = flexion_train::shape(&lang, &lang.parts[0])?;
    let n_learned = learn::learn(ortho, &n_shape, &nouns, settings);
    let n_feats = ud::cell_ud_feats(&lang, &lang.parts[0])?;
    let known: Vec<String> = nouns.iter().map(|l| l.lemma.clone()).collect();

    // Attach a recension folding Cyrillic Extended-B iota `ꙇ` -> `и` (as in PROIEL OCS).
    const IOTA_FOLD: flexion::sound_law::Program<'static> = flexion::laws! {
        classes {}
        rules {
            iota: "ꙇ" => "и";
        }
    };
    const EMPTY_LAWS: flexion::sound_law::Program<'static> = flexion::laws! {
        classes {}
        rules {}
    };
    let rec = flexion::Recension {
        name: "proiel-iota",
        orthography: flexion::Orthography {
            lowercase: true,
            ..flexion::Orthography::default()
        },
        to_surface: EMPTY_LAWS,
        from_surface: IOTA_FOLD,
        abbreviations: &[],
        overrides: &[],
    };
    let morph = Morphology::new(vec![
        PosAnalyzer::new(Upos::Noun, &n_learned.grammar, n_feats).with_lemmas(known.iter()),
    ])
    .with_recension(rec);

    // UD train only saw regular `-а` nouns (where `-и` -> `-а`).
    let train_sents = conllu::parse_str(
        "1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n\
         2\tводи\tвода\tNOUN\t_\tCase=Loc|Number=Sing\t0\troot\t_\t_\n\n\
         1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n\
         2\tжени\tжена\tNOUN\t_\tCase=Loc|Number=Sing\t0\troot\t_\t_\n\n\
         1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n\
         2\tрѣки\tрѣка\tNOUN\t_\tCase=Loc|Number=Sing\t0\troot\t_\t_\n",
    )?;
    let tagger = ud::train_tagger(&train_sents, Some(&morph));

    // OOV irregular token written with PROIEL iota: `ДЬНꙆ` reads through the
    // recension to the attested irregular lemma `дьнь`, in the governed case.
    let fused = tagger.tag(&["въ", "ДЬНꙆ"], Some(&morph));
    assert_eq!(fused[1].lemma, "дьнь");
    assert!(matches!(fused[1].source, TagSource::Flexion { .. }));
    assert_eq!(feat_value(&fused[1].feats, "Case"), Some("Loc"));
    Ok(())
}

#[test]
fn a_seen_form_with_an_unseen_pos_still_gets_a_layer2_lemma() -> Result<(), String> {
    let lang = mini_lang();
    let scr = script::Script::new(&lang.spelling);
    let ortho = scr.orthography();
    let nouns: Vec<Lexeme> = ["вод", "жен", "рѣк", "голов", "стран", "рук", "ног", "зим"]
        .iter()
        .enumerate()
        .map(|(i, s)| make_noun(i, s))
        .collect();
    let shape = flexion_train::shape(&lang, &lang.parts[0])?;
    let learned = learn::learn(ortho, &shape, &nouns, choose::Settings::default());
    let feats = ud::cell_ud_feats(&lang, &lang.parts[0])?;
    let known: Vec<String> = nouns.iter().map(|l| l.lemma.clone()).collect();
    let morph = Morphology::new(vec![
        PosAnalyzer::new(Upos::Noun, &learned.grammar, feats).with_lemmas(known.iter()),
    ]);

    // `руки` is seen once as a VERB, so it may also take its ending's tags
    // (NOUN); a rule makes it a NOUN after `въ`, and its lemma must then
    // come from Layer 2, not from the VERB lexicon entry or the suffix rule.
    let adp_noun = "1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n\
                    2\tводи\tвода\tNOUN\t_\tCase=Loc|Number=Sing\t0\troot\t_\t_\n\n\
                    1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n\
                    2\tжени\tжена\tNOUN\t_\tCase=Loc|Number=Sing\t0\troot\t_\t_\n\n";
    let train = conllu::parse_str(&format!(
        "1\tруки\tрукити\tVERB\t_\t_\t0\troot\t_\t_\n\n{}",
        adp_noun.repeat(600)
    ))?;
    let tagger = ud::train_tagger(&train, Some(&morph))
        .with_rules(vec![rule!(Verb => Noun if word(-1, "въ"); 0, 0)]);
    let got = tagger.tag(&["въ", "руки"], Some(&morph));
    assert_eq!(got[1].upos, Upos::Noun, "{got:?}");
    assert_eq!(got[1].lemma, "рука");
    assert!(matches!(got[1].source, TagSource::Flexion { .. }));
    Ok(())
}

#[test]
fn layer2_supplies_feature_values_but_the_treebank_decides_which_features() -> Result<(), String> {
    let lang = mini_lang();
    let scr = script::Script::new(&lang.spelling);
    let ortho = scr.orthography();
    let nouns: Vec<Lexeme> = ["вод", "жен", "рѣк", "голов", "стран", "рук", "ног", "зим"]
        .iter()
        .enumerate()
        .map(|(i, s)| make_noun(i, s))
        .collect();
    let shape = flexion_train::shape(&lang, &lang.parts[0])?;
    let learned = learn::learn(ortho, &shape, &nouns, choose::Settings::default());
    let feats = ud::cell_ud_feats(&lang, &lang.parts[0])?;
    let known: Vec<String> = nouns.iter().map(|l| l.lemma.clone()).collect();
    let morph = Morphology::new(vec![
        PosAnalyzer::new(Upos::Noun, &learned.grammar, feats).with_lemmas(known.iter()),
    ]);
    let tag = |sents: &str| -> Result<flexion::TaggedToken, String> {
        let tagger = ud::train_tagger(&conllu::parse_str(sents)?, Some(&morph));
        let got = tagger.tag(&["въ", "рукѣ"], Some(&morph));
        let tok = got.get(1).cloned().ok_or("no token")?;
        assert_eq!(tok.lemma, "рука", "{tok:?}");
        assert!(matches!(tok.source, TagSource::Flexion { .. }), "{tok:?}");
        Ok(tok)
    };
    let sent = |form: &str, lemma: &str, feats: &str| {
        format!(
            "1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n2\t{form}\t{lemma}\tNOUN\t_\t{feats}\t0\troot\t_\t_\n\n"
        )
    };

    // A treebank that writes `Number` on some nouns but not on its `-ѣ`
    // ones (as Russian GSD writes `Animacy` on some adjectives only): the
    // suffix guess for `рукѣ` has no `Number`, so Layer 2's (`рукѣ` is
    // LocSg/DatSg) is left out, though `Number=Sing` is a value the treebank
    // uses; the case is still Layer 2's.
    let case_only = sent("водѣ", "вода", "Case=Loc")
        + &sent("женѣ", "жена", "Case=Loc")
        + &sent("вода", "вода", "Case=Nom|Number=Sing");
    let tok = tag(&case_only)?;
    assert_eq!(
        tok.feats,
        vec![("Case".to_string(), "Loc".to_string())],
        "{tok:?}"
    );

    // A treebank whose `-ѣ` nouns are plural, where Layer 2 reads them as
    // singular: training sees Layer 2 contradict the treebank on `Number`
    // (its words seen once are read), so the tagger follows the treebank
    // there, and still takes Layer 2's case, which the treebank bears out.
    let plural_ending = sent("водѣ", "вода", "Case=Loc|Number=Plur")
        + &sent("женѣ", "жена", "Case=Loc|Number=Plur")
        + &sent("вода", "вода", "Case=Nom|Number=Sing");
    let tok = tag(&plural_ending)?;
    assert_eq!(feat_value(&tok.feats, "Case"), Some("Loc"), "{tok:?}");
    assert_eq!(feat_value(&tok.feats, "Number"), Some("Plur"), "{tok:?}");
    assert_eq!(tok.feats.len(), 2, "{tok:?}");

    // Training bundles given unsorted and with a key twice: the output is
    // still canonical (sorted, no pair twice).
    let pair = |k: &str, v: &str| (k.to_string(), v.to_string());
    let messy = [
        pair("Number", "Plur"),
        pair("Case", "Loc"),
        pair("Number", "Sing"),
    ];
    let nom = [pair("Case", "Nom"), pair("Number", "Sing")];
    let token = |form, lemma, upos, feats| TrainToken {
        form,
        lemma: Some(lemma),
        upos,
        feats,
    };
    let sents: Vec<Vec<TrainToken<'_>>> = ["водѣ", "женѣ"]
        .into_iter()
        .map(|form| {
            vec![
                token("въ", "въ", Upos::Adp, &[]),
                token(form, "вода", Upos::Noun, &messy),
            ]
        })
        .chain([vec![token("вода", "вода", Upos::Noun, &nom)]])
        .collect();
    let got = ContextualTagger::train(&sents, Some(&morph)).tag(&["въ", "рукѣ"], Some(&morph));
    let tok = got.get(1).ok_or("no token")?;
    assert!(matches!(tok.source, TagSource::Flexion { .. }), "{tok:?}");
    assert_eq!(feat_value(&tok.feats, "Case"), Some("Loc"), "{tok:?}");
    let mut canonical = tok.feats.clone();
    canonical.sort();
    canonical.dedup();
    assert_eq!(tok.feats, canonical, "{tok:?}");
    Ok(())
}

#[test]
fn an_oov_token_decoded_as_an_unlikely_pos_is_still_read_by_its_analyzer() -> Result<(), String> {
    let lang = mini_lang();
    let scr = script::Script::new(&lang.spelling);
    let ortho = scr.orthography();
    let nouns: Vec<Lexeme> = ["вод", "жен", "рѣк", "голов", "стран", "рук", "ног", "зим"]
        .iter()
        .enumerate()
        .map(|(i, s)| make_noun(i, s))
        .collect();
    let shape = flexion_train::shape(&lang, &lang.parts[0])?;
    let learned = learn::learn(ortho, &shape, &nouns, choose::Settings::default());
    let feats = ud::cell_ud_feats(&lang, &lang.parts[0])?;
    let known: Vec<String> = nouns.iter().map(|l| l.lemma.clone()).collect();
    let morph = Morphology::new(vec![
        PosAnalyzer::new(Upos::Noun, &learned.grammar, feats).with_lemmas(known.iter()),
    ]);

    // Words in `-ѣ` are verbs here, so `рукѣ` starts as a verb; a rule makes
    // it a noun after `въ` (a NOUN tag is a candidate by the word's shape),
    // and then its noun analyzer reads it for the lemma.
    let letters: Vec<char> = "бвгдзлмнпс".chars().collect();
    let verbs: String = (0..200)
        .map(|i| {
            let stem: String = [i / 100, i / 10 % 10, i % 10]
                .iter()
                .filter_map(|&d| letters.get(d))
                .collect();
            format!("1\t{stem}ѣ\tпити\tVERB\t_\t_\t0\troot\t_\t_\n\n")
        })
        .collect();
    let adp_noun = "1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n\
                    2\tвода\tвода\tNOUN\t_\tCase=Nom|Number=Sing\t0\troot\t_\t_\n\n";
    let dots: String = (1..=100)
        .map(|i| format!("{i}\t.\t.\tPUNCT\t_\t_\t0\troot\t_\t_\n"))
        .collect::<String>()
        + "\n";
    let train = verbs + &adp_noun.repeat(400) + &dots.repeat(40);
    let tagger = ud::train_tagger(&conllu::parse_str(&train)?, Some(&morph))
        .with_rules(vec![rule!(Verb => Noun if word(-1, "въ"); 0, 0)]);
    let got = tagger.tag(&["въ", "рукѣ"], Some(&morph));
    let tok = got.get(1).ok_or("no token")?;
    assert_eq!(tok.upos, Upos::Noun, "{tok:?}");
    assert_eq!(tok.lemma, "рука", "{tok:?}");
    assert!(matches!(tok.source, TagSource::Flexion { .. }), "{tok:?}");
    Ok(())
}

#[test]
fn possessive_tags_are_read_only_in_a_possessive_cell() -> Result<(), String> {
    let mut lang = mini_lang();
    lang.features = features! {
        Possessed "x" {
            Many "many" ["possessed-many"],
        }
        Possessor "x" {
            First "1pl" ["first-person", "plural-possessive"],
        }
    };
    let group = |name: &'static str, features: Vec<&'static str>| Group {
        name,
        doc: "x",
        features,
        all: vec![],
        any: vec![],
        none: vec![],
        from_head: false,
    };
    lang.parts.truncate(1);
    if let Some(noun) = lang.parts.first_mut() {
        noun.groups = vec![
            // Not possessive: `possessed-many` says nothing.
            group("noun", vec!["Possessed"]),
            // Possessive by its possessor's tag.
            group("possessive", vec!["Possessed", "Possessor"]),
        ];
        noun.lemma = None;
    }
    let part = lang.parts.first().ok_or("no part")?;
    let cells = ud::cell_ud_feats(&lang, part)?;
    assert_eq!(cells.len(), 2, "{cells:?}");
    assert_eq!(cells.first().map(Vec::len), Some(0), "{cells:?}");
    let mine = cells.get(1).ok_or("no cell")?;
    assert_eq!(feat_value(mine, "Number"), Some("Plur"), "{mine:?}");
    assert_eq!(feat_value(mine, "Number[psor]"), Some("Plur"), "{mine:?}");
    assert_eq!(feat_value(mine, "Person[psor]"), Some("1"), "{mine:?}");
    assert_eq!(feat_value(mine, "Person"), None, "{mine:?}");
    Ok(())
}

#[test]
fn a_layer2_lemma_is_spelled_as_the_training_treebank_spells_its_key() -> Result<(), String> {
    let lang = mini_lang();
    let scr = script::Script::new(&lang.spelling);
    let ortho = scr.orthography();
    let nouns: Vec<Lexeme> = ["вод", "жен", "рѣк", "голов", "стран", "рук", "ног", "зим"]
        .iter()
        .enumerate()
        .map(|(i, s)| make_noun(i, s))
        .collect();
    let shape = flexion_train::shape(&lang, &lang.parts[0])?;
    let learned = learn::learn(ortho, &shape, &nouns, choose::Settings::default());
    let feats = ud::cell_ud_feats(&lang, &lang.parts[0])?;
    let known: Vec<String> = nouns.iter().map(|l| l.lemma.clone()).collect();
    // The treebank writes the lemma `рука` as `РУКА` (its key is the same).
    let train = conllu::parse_str(
        "1\tвъ\tвъ\tADP\t_\t_\t2\tcase\t_\t_\n\
         2\tводѣ\tвода\tNOUN\t_\tCase=Loc|Number=Sing\t0\troot\t_\t_\n\n\
         1\tруки\tРУКА\tNOUN\t_\tCase=Gen|Number=Sing\t0\troot\t_\t_\n\n",
    )?;
    let tagger = ud::train_tagger(&train, None);
    let lemma_with = |spelled: &[&str]| -> Result<String, String> {
        let morph = Morphology::new(vec![
            PosAnalyzer::new(Upos::Noun, &learned.grammar, feats.clone())
                .with_lemmas(known.iter())
                .with_spellings(spelled.iter()),
        ]);
        let got = tagger.tag(&["въ", "рукѣ"], Some(&morph));
        let tok = got.get(1).ok_or("no token")?;
        assert!(matches!(tok.source, TagSource::Flexion { .. }), "{tok:?}");
        Ok(tok.lemma.clone())
    };
    assert_eq!(lemma_with(&["вода", "РУКА"])?, "РУКА");
    // The commonest spelling of the key; ties to the smallest string.
    assert_eq!(lemma_with(&["Рука", "РУКА", "РУКА"])?, "РУКА");
    assert_eq!(lemma_with(&["Рука", "Рука", "РУКА"])?, "Рука");
    assert_eq!(lemma_with(&["Рука", "РУКА"])?, "РУКА");
    // A spelling the corpus has as the grammar writes it is kept.
    assert_eq!(lemma_with(&["рука", "РУКА", "РУКА"])?, "рука");
    // No spelling for its key: the grammar's own.
    assert_eq!(lemma_with(&["вода"])?, "рука");
    assert_eq!(lemma_with(&[])?, "рука");
    Ok(())
}

#[test]
fn conllu_reader_enforces_limit_and_reports_bad_upos_or_head() -> Result<(), String> {
    let text = "\
1\ta\ta\tNOUN\t_\t_\t0\troot\t_\t_

1\tb\tb\tVERB\t_\t_\t0\troot\t_\t_";
    let one = conllu::read_reader(std::io::Cursor::new(text.as_bytes()), Some(1))?;
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].tokens[0].form, "a");

    let all = conllu::parse_str(text)?;
    assert_eq!(all.len(), 2);

    let bad_upos =
        conllu::parse_str("1\tx\tx\tNOTAPOS\t_\t_\t0\troot\t_\t_").expect_err("bad upos");
    assert!(bad_upos.contains("UPOS"));

    let bad_head =
        conllu::parse_str("1\tx\tx\tNOUN\t_\t_\tnope\troot\t_\t_").expect_err("bad head");
    assert!(bad_head.contains("HEAD"));
    Ok(())
}
