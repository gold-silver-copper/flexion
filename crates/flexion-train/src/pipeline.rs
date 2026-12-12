//! Building a language: per part of speech, the sharpness fitted on the dev
//! tenth, the grammar scored on the held-out tenth, and the shipped grammar
//! learned from every word (the README's report of all that is
//! [`crate::report`]).

use crate::bundle::{Line, PartFacts, Scope, Writer};
use crate::choose::Settings;
use crate::corpus::{Corpus, Fit};
use crate::eval::{self, Input, Score};
use crate::extract::{Lexeme, PosData};
use crate::learn::{self, Learned};
use crate::script::Script;
use crate::spec::Language;

/// The most of a part's own words its shipped grammar is asked for again
/// (see [`reproduced_words`]).
const REPRODUCED: usize = 3000;

/// The words a part's shipped grammar is asked for again, to see how well
/// it reproduces the dictionary's tables: the first [`REPRODUCED`] of the dictionary's
/// own, every entry, a homograph's each: words typed alike get one answer.
fn reproduced_words(lexemes: &[Lexeme]) -> Vec<&Lexeme> {
    lexemes
        .iter()
        .filter(|l| l.source == 0)
        .take(REPRODUCED)
        .collect()
}

/// Fewer held-out words than this make a part of speech small.
pub const SMALL: usize = 30;

/// Whether a part of speech is judged first on its own words (reproduced),
/// a new word's score beside: a closed class, or fewer than [`SMALL`]
/// held-out words (a handful of words is no score).
pub fn small(part: &crate::spec::PartOfSpeech, held_out: usize) -> bool {
    part.closed() || held_out < SMALL
}

/// How a new word of a small part of speech does: each fold (see
/// [`Corpus::folds`]) learned on and asked for its words' forms from the
/// headword. The outcomes, by place in the asked words. No sharpness is
/// fitted: it doesn't move top-1.
pub fn left_out(
    orthography: flexion::Orthography<'_>,
    stated: &str,
    shape: &learn::Shape,
    (lang, part): (&Language, &crate::spec::PartOfSpeech),
    folds: &[crate::corpus::Fold<'_>],
    settings: Settings,
) -> Result<Vec<eval::Outcome>, String> {
    let learn = |shape: &learn::Shape, rest: &[crate::Entry]| {
        learn::learn(orthography, shape, rest, settings)
    };
    left_out_by(orthography, stated, shape, (lang, part), folds, learn)
}

/// [`left_out`], each fold's grammar learned by `learn` from the fold's
/// shape (`shape` with the relatives its own teaching words give) and words.
fn left_out_by<'s>(
    orthography: flexion::Orthography<'s>,
    stated: &str,
    shape: &learn::Shape,
    (lang, part): (&Language, &crate::spec::PartOfSpeech),
    folds: &[crate::corpus::Fold<'_>],
    learn: impl Fn(&learn::Shape, &[crate::Entry]) -> Result<Learned<'s>, String> + Sync,
) -> Result<Vec<eval::Outcome>, String> {
    let folds: Vec<_> = (folds.iter())
        .map(|f| {
            (
                f.teach.part(lang, part),
                crate::relatives(lang, part, &f.teach),
                &f.asked,
            )
        })
        .collect();
    let run = |(rest, rels, words): &(Vec<&Lexeme>, Vec<String>, &Vec<(usize, &Lexeme)>)| -> Result<_, String> {
        let rest = crate::extract::to_entries(rest.iter().copied());
        let fold_shape = learn::Shape {
            relatives: rels.clone(),
            ..shape.clone()
        };
        let learned = learn(&fold_shape, &rest)?;
        let left: Vec<crate::Entry> = words.iter().map(|(_, l)| l.to_entry()).collect();
        let left_refs: Vec<&crate::Entry> = left.iter().collect();
        let outcomes = eval::outcomes(
            &learned.grammar,
            &orthography,
            stated,
            &left_refs,
            Input::Headword,
            &learned.seen,
            |_| true,
        );
        Ok(outcomes
            .into_iter()
            .filter_map(|mut o| {
                o.word = words.get(o.word)?.0;
                Some(o)
            })
            .collect::<Vec<_>>())
    };
    // Count teacher words too: each concurrent fold needs its own training set and grammar.
    let batches = if folds.iter().all(|f| f.0.len() <= 2_000) {
        crate::par::map(&folds, run)
    } else {
        folds.iter().map(run).collect()
    };
    let mut out = Vec::new();
    for batch in batches {
        out.extend(batch?);
    }
    out.sort_by_key(|o| o.word);
    Ok(out)
}

/// `lang` valid, with one part of data for each of its parts of speech.
fn check(lang: &Language, data: &[PosData]) -> Result<(), String> {
    lang.validate()?;
    if data.len() != lang.parts.len() {
        return Err(format!(
            "{}: expected {} parts of data, got {}",
            lang.name,
            lang.parts.len(),
            data.len()
        ));
    }
    Ok(())
}

/// Learn from every word without calibration or measurement (local builds).
pub fn ship<'s>(
    lang: &Language,
    script: &'s Script,
    data: &[PosData],
    settings: Settings,
) -> Result<Vec<Learned<'s>>, String> {
    check(lang, data)?;
    let corpus = Corpus::new(lang, data)?;
    let orthography = script.orthography();
    let all = corpus.all(eval::TEST);
    let marks = crate::marks(lang, &orthography, &all, settings)?;
    (lang.parts.iter())
        .map(|part| crate::learn_part(lang, part, &all, orthography, marks.as_ref(), settings))
        .collect()
}

/// `part`'s scored grammar (see [`build`]): learned from the fit's training
/// words with its marks model, its sharpness and trust fitted on its
/// [`crate::corpus::Views::calibration`]; with the seconds the fit took.
pub fn scored<'s>(
    part: &crate::spec::PartOfSpeech,
    fit: &Fit<'_, '_, 's>,
) -> Result<(Learned<'s>, f64), String> {
    let train = crate::extract::to_entries(fit.views.train().part(fit.lang, part));
    let dev = crate::extract::to_entries(fit.views.calibration(fit.lang, part));
    scored_entries(part, fit, &train, &dev)
}

fn scored_entries<'s>(
    part: &crate::spec::PartOfSpeech,
    fit: &Fit<'_, '_, 's>,
    train: &[crate::Entry],
    dev: &[crate::Entry],
) -> Result<(Learned<'s>, f64), String> {
    let orthography = fit.orthography;
    let mut learned = crate::learn_entries(
        fit.lang,
        part,
        fit.views.train(),
        orthography,
        fit.marks.as_ref(),
        fit.settings,
        train,
    )?;
    // The sharpness, fitted on the dev tenth with a grammar that hasn't
    // seen it.
    let at = std::time::Instant::now();
    let dev_refs: Vec<&crate::Entry> = dev.iter().collect();
    let (sharpness, trust) = eval::fit_sharpness(&learned.grammar, &orthography, &dev_refs)
        .map_err(|e| format!("{} {}: {e}", fit.lang.name, part.name))?;
    learned.grammar.sharpness = sharpness;
    learned.grammar.trust = trust;
    Ok((learned, at.elapsed().as_secs_f64()))
}

/// Learn every part of speech of `lang` (the shipped grammars) and score
/// each on its held-out tenth: the grammars, and the run's bundle, gzipped
/// (see [`crate::bundle`]).
pub fn build<'s>(
    lang: &Language,
    script: &'s Script,
    data: &[PosData],
    settings: Settings,
) -> Result<(Vec<Learned<'s>>, Vec<u8>), String> {
    check(lang, data)?;
    let corpus = Corpus::new(lang, data)?;
    let orthography = script.orthography();
    let mut grammars = Vec::new();
    let mut bundle = Writer::new(Vec::new());
    let views = corpus.split(eval::TEST)?;
    let context = crate::bundle::Context::new(eval::TEST, &views, "build".into())?;
    bundle.run(lang.name, settings, &context)?;
    let fit = views.fit(lang, orthography, settings)?;
    let all = views.all();
    let all_marks = crate::marks(lang, &orthography, all, settings)?;
    for (i, (part, d)) in lang.parts.iter().zip(data).enumerate() {
        let shape = crate::shape(lang, part)?;
        let train = views.train().part(lang, part);
        let train_entries = crate::extract::to_entries(train.iter().copied());
        let dev = crate::extract::to_entries(views.calibration(lang, part));
        let inputs = crate::bundle::Inputs::new(&train_entries, Some(&dev), &[])?;
        bundle.line(&Line::Part {
            name: part.name.to_string(),
            cells: shape.names.clone(),
            citation: shape.parts.clone(),
            inputs: Some(inputs),
        })?;
        let (evaluation, sharpening) = scored_entries(part, &fit, &train_entries, &dev)?;
        drop(dev);
        let (sharpness, trust) = (evaluation.grammar.sharpness, evaluation.grammar.trust);
        let took = |l: &Learned<'_>| {
            let (secs, peak) = l.trace.total();
            format!("{secs:.0}s, peak {} MB", peak.unwrap_or(0))
        };
        let at = std::time::Instant::now();
        let g = &evaluation.grammar;
        let test: Vec<&Lexeme> = views.test().own(i).to_vec();
        let test_entries: Vec<crate::Entry> = test.iter().map(|l| l.to_entry()).collect();
        let test_refs: Vec<&crate::Entry> = test_entries.iter().collect();
        let stated = script.stated_length.as_str();
        let on = on_training(&train, g, &test);
        bundle.line(&Line::Entries {
            own: false,
            entries: crate::bundle::roster(&corpus, &test, &test_entries, &on, true, g.lemma_cell)?,
        })?;
        let outcomes = |input| {
            eval::outcomes(
                g,
                &orthography,
                stated,
                &test_refs,
                input,
                &evaluation.seen,
                |_| true,
            )
        };
        let full = outcomes(Input::Full);
        bundle.forms(Scope::Full, &orthography, &test_refs, &full)?;
        let headword = outcomes(Input::Headword);
        let citation = (!shape.parts.is_empty()).then_some(Input::Citation(&shape.parts));
        let features = (!part.inherent.is_empty()).then_some(Input::Features);
        for input in citation
            .into_iter()
            .chain(features)
            .chain((1..=3).map(Input::Given))
        {
            bundle.forms(Scope::of(input), &orthography, &test_refs, &outcomes(input))?;
        }
        bundle.forms(Scope::Headword, &orthography, &test_refs, &headword)?;
        // The floor learns from the same words as the grammar, every edition's.
        let main: Vec<&crate::Entry> = train_entries.iter().collect();
        for f in eval::floor(&orthography, stated, &main, &test_refs, g.lemma_cell) {
            bundle.line(&Line::Floor(f))?;
        }
        let scoring = at.elapsed().as_secs_f64();
        let eval_took = took(&evaluation);
        let scored_laws: Vec<String> = evaluation.laws.iter().map(ToString::to_string).collect();
        let scored_stats = evaluation.stats.clone();
        drop(evaluation);
        let mut shipped =
            crate::learn_part(lang, part, all, orthography, all_marks.as_ref(), settings)?;
        shipped.grammar.sharpness = sharpness;
        shipped.grammar.trust = trust;
        let own = reproduced_words(&d.lexemes);
        let own_entries: Vec<crate::Entry> = own.iter().map(|l| l.to_entry()).collect();
        let own_refs: Vec<&crate::Entry> = own_entries.iter().collect();
        bundle.line(&Line::Entries {
            own: true,
            entries: crate::bundle::roster(&corpus, &own, &own_entries, &[], false, None)?,
        })?;
        let reproduced = eval::outcomes(
            &shipped.grammar,
            &orthography,
            stated,
            &own_refs,
            Input::Headword,
            &shipped.seen,
            |_| true,
        );
        bundle.forms(Scope::Reproduced, &orthography, &own_refs, &reproduced)?;
        let mut by_tenth = false;
        if small(part, test.len()) {
            // Like the grammar, the marks model must not have seen a word it
            // is asked: none of their families teaches it.
            let asked: crate::HashSet<&str> = own.iter().map(|l| corpus.family(l)).collect();
            let rest = all.only(|l| !asked.contains(corpus.family(l)));
            let unasked = crate::marks(lang, &orthography, &rest, settings)?;
            let shape = learn::Shape {
                marks: unasked.as_ref().map(|m| m.of(part.name)),
                ..shape.clone()
            };
            let (folds, tenths) = corpus.folds(all, &own);
            let outcomes = left_out(orthography, stated, &shape, (lang, part), &folds, settings)?;
            bundle.forms(Scope::LeftOut, &orthography, &own_refs, &outcomes)?;
            by_tenth = tenths;
        }
        let (all, filled, _) = eval::completion(&shipped.grammar, &own_refs);
        eprintln!(
            "{} {}: held-out top-1 {:.2}% from the headword ({:.2}% in full)",
            lang.name,
            part.name,
            100.0 * Score::of(&headword).accuracy(),
            100.0 * Score::of(&full).accuracy()
        );
        eprintln!(
            "  time: learned on eight tenths {eval_took}, sharpness {sharpening:.0}s, scored (with the floor) {:.0}s, on every word {}",
            scoring,
            took(&shipped)
        );
        eprintln!("  stages: {}", shipped.trace.line());
        eprintln!(
            "  shipped against scored: {} against {} sound laws, {} against {} irregular forms",
            shipped.laws.len(),
            scored_laws.len(),
            shipped.stats.irregular_forms,
            scored_stats.irregular_forms
        );
        let shipped_laws: Vec<String> = shipped.laws.iter().map(ToString::to_string).collect();
        for (mark, law) in law_sides(&shipped_laws, &scored_laws) {
            eprintln!("    {mark} {law}");
        }
        let cells = crate::cells::Cells::new(lang, part)?;
        bundle.line(&Line::Facts(PartFacts {
            sharpness,
            trust,
            stats: shipped.stats.clone(),
            laws: shipped_laws,
            rules: shipped.grammar.paradigm.rules.len(),
            exceptions: shipped.grammar.paradigm.exceptions.len(),
            scored_stats,
            scored_laws,
            complete: (all, filled),
            closed: part.closed(),
            citation: !shape.parts.is_empty(),
            features: !part.inherent.is_empty(),
            stated: !stated.is_empty(),
            by_tenth,
            blocks: crate::bundle::blocks(&cells),
        }))?;
        grammars.push(shipped);
    }
    Ok((grammars, bundle.finish()?))
}

/// The shipped grammar's sound laws beside the scored one's, each as
/// stated (its tier with it): `=` where both have it, `+` where only the
/// shipped grammar does, `−` where only the scored one does.
pub fn law_sides<'a>(shipped: &'a [String], scored: &'a [String]) -> Vec<(char, &'a str)> {
    let mine = shipped
        .iter()
        .map(|l| (if scored.contains(l) { '=' } else { '+' }, l.as_str()));
    let theirs = scored
        .iter()
        .filter(|l| !shipped.contains(l))
        .map(|l| ('−', l.as_str()));
    mine.chain(theirs).collect()
}

/// Per held-out word, whether it is a training word's root (behind a
/// prefix or not; see [`crate::measure::prefixed`]).
pub fn on_training<P: flexion::Label, A: flexion::Label, F: flexion::Label>(
    train: &[&Lexeme],
    grammar: &flexion::Grammar<'_, P, A, F>,
    test: &[&Lexeme],
) -> Vec<bool> {
    let keys: crate::HashSet<&str> = train.iter().map(|l| l.key.as_str()).collect();
    let prefixes: Vec<&str> = grammar
        .prefixes
        .iter()
        .flat_map(|p| p.prefixes.iter().map(|p| p.letters.as_ref()))
        .collect();
    test.iter()
        .map(|l| crate::measure::prefixed(&l.key, &keys, &prefixes))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::Of;

    /// Eleven nouns, `baa` to `bak`, numbered in order.
    fn eleven() -> Vec<Lexeme> {
        ('a'..='k')
            .enumerate()
            .map(|(order, ch)| {
                let key = format!("ba{ch}");
                Lexeme {
                    cells: vec![vec![key.clone()], vec![format!("{key}s")]],
                    lemma: key.clone(),
                    full: key.clone(),
                    key,
                    inherent: Vec::new(),
                    order,
                    senses: 1,
                    source: 0,
                    vulgar: false,
                    of: Of::Own,
                    editors: Default::default(),
                    links: Vec::new(),
                }
            })
            .collect()
    }

    #[test]
    fn reproduced_asks_every_entry_of_the_dictionary_s_own() {
        // A homograph's each; another edition's none.
        let mut entries = eleven();
        entries.truncate(2);
        entries.push(Lexeme {
            order: 99,
            ..entries[0].clone()
        });
        entries.push(Lexeme {
            source: 1,
            ..entries[1].clone()
        });
        let orders: Vec<usize> = reproduced_words(&entries).iter().map(|l| l.order).collect();
        assert_eq!(orders, vec![0, 1, 99]);
    }

    #[test]
    fn left_out_switches_by_asked_words_and_keeps_their_order() {
        let shape = learn::Shape {
            cells: 2,
            lemma_cell: Some(0),
            capitalized: false,
            inherent: Vec::new(),
            coordinates: vec![Vec::new(); 2],
            max_words: None,
            names: vec![String::new(); 2],
            marks: None,
            part: "noun".into(),
            parts: Vec::new(),
            closed: false,
            stated_length: "",
            relatives: Vec::new(),
        };
        let data = [PosData {
            lexemes: eleven(),
            ..PosData::default()
        }];
        let lang = crate::corpus::tests::plain();
        let corpus = Corpus::new(&lang, &data).unwrap();
        let every = corpus.all(eval::TEST);
        let own: Vec<_> = every.own(0).iter().rev().copied().collect();
        let part = lang.parts.first().unwrap();
        let run = |own: &[&Lexeme]| {
            let (folds, by_tenth) = corpus.folds(&every, own);
            let out = left_out(
                Default::default(),
                "",
                &shape,
                (&lang, part),
                &folds,
                Settings::default(),
            )
            .unwrap();
            (out, by_tenth)
        };
        assert!(!run(&own[..10]).1);
        // Eleven entries, ten words: a homograph is one word left out.
        let mut homographs = own[..10].to_vec();
        homographs.push(own[0]);
        assert!(!run(&homographs).1);
        let (out, by_tenth) = run(&own);
        assert!(by_tenth);
        assert_eq!(
            out.iter().map(|o| o.word).collect::<Vec<_>>(),
            (0..11).collect::<Vec<_>>()
        );
        // Nested maps run inline: compare the parallel folds to a serial run.
        for serial in crate::par::map(&[(), ()], |_| run(&own).0) {
            assert_eq!(out, serial);
        }
    }

    #[test]
    fn left_out_gives_each_fold_its_own_teaching_words_relatives() {
        let named = |name: &'static str| crate::spec::PartOfSpeech {
            name,
            ..Default::default()
        };
        let mut lang = crate::corpus::tests::plain();
        lang.parts = vec![named("verb"), named("noun")];
        // Twenty-six verbs `vaa` to `vaz` and as many nouns `naa` to `naz`.
        let words = |first: char| -> Vec<Lexeme> {
            let model = eleven().swap_remove(0);
            ('a'..='z')
                .enumerate()
                .map(|(order, ch)| {
                    let key = format!("{first}a{ch}");
                    Lexeme {
                        cells: vec![vec![key.clone()], vec![format!("{key}s")]],
                        lemma: key.clone(),
                        full: key.clone(),
                        key,
                        order,
                        ..model.clone()
                    }
                })
                .collect()
        };
        let data = ['v', 'n'].map(|first| PosData {
            lexemes: words(first),
            ..PosData::default()
        });
        let [verbs, nouns] = &data;
        let noun_keys = || nouns.lexemes.iter().map(|l| l.key.clone());
        // The asked part's shape comes with relatives no fold may keep: a
        // word of no part, and every noun, a fold's left-out ones too.
        let shape = learn::Shape {
            cells: 2,
            lemma_cell: Some(0),
            capitalized: false,
            inherent: Vec::new(),
            coordinates: vec![Vec::new(); 2],
            max_words: None,
            names: vec![String::new(); 2],
            marks: None,
            part: "verb".into(),
            parts: Vec::new(),
            closed: false,
            stated_length: "",
            relatives: std::iter::once("LEAK".to_string())
                .chain(noun_keys())
                .collect(),
        };
        let corpus = Corpus::new(&lang, &data).unwrap();
        let every = corpus.all(eval::TEST);
        let own = every.own(0).to_vec();
        let (folds, by_tenth) = corpus.folds(&every, &own);
        assert!(by_tenth);
        // Per fold learned: the keys it was taught and the relatives it was given.
        let seen = std::sync::Mutex::new(Vec::new());
        let orthography = flexion::Orthography::default();
        let out = left_out_by(
            orthography,
            "",
            &shape,
            (&lang, &lang.parts[0]),
            &folds,
            |shape, rest| {
                let taught: Vec<String> = rest.iter().map(|e| e.key.clone()).collect();
                seen.lock().unwrap().push((taught, shape.relatives.clone()));
                learn::learn(orthography, shape, rest, Settings::default())
            },
        )
        .unwrap();
        assert_eq!(out.len(), verbs.lexemes.len());
        let seen = seen.into_inner().unwrap();
        assert_eq!(seen.len(), folds.len());
        let mut held_back = 0;
        for (taught, relatives) in &seen {
            // The tenths of the verbs the fold asks: those it was not taught.
            let asked: Vec<u64> = (verbs.lexemes.iter())
                .filter(|l| !taught.contains(&l.key))
                .map(|l| corpus.tenth(l))
                .collect();
            assert!(!asked.is_empty());
            let (left, kept): (Vec<&Lexeme>, Vec<&Lexeme>) =
                (nouns.lexemes.iter()).partition(|l| asked.contains(&corpus.tenth(l)));
            held_back += left.len();
            assert!(!relatives.iter().any(|r| r == "LEAK"), "{relatives:?}");
            for l in left {
                assert!(!relatives.contains(&l.key), "asked family's {}", l.key);
            }
            let mut kept: Vec<&str> = kept.iter().map(|l| l.key.as_str()).collect();
            kept.sort_unstable();
            assert_eq!(relatives, &kept);
        }
        // Some fold had a noun of its asked verbs' tenth to leave out.
        assert!(held_back > 0);
    }
}
