//! Building a language: per part of speech, the sharpness fitted on the dev
//! tenth, the grammar scored on the held-out tenth, and the shipped grammar
//! learned from every word (the README's report of all that is
//! [`crate::report`]).

use crate::choose::Settings;
use crate::eval::{self, Input, Score};
use crate::extract::{Lexeme, Of, PosData};
use crate::learn::{self, Learned};
use crate::script::Script;
use crate::spec::Language;

/// What was measured about one part of speech.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Measured {
    pub name: String,
    pub sharpness: f32,
    pub test_words: usize,
    pub full: Score,
    pub headword: Score,
    /// The 95% interval of the headword's top-1, resampling words.
    pub interval: (f64, f64),
    /// Given the dictionary's principal parts, where the part of speech has
    /// them.
    pub citation: Option<Score>,
    /// From the headword with the word's inherent features (its gender)
    /// given, where the part of speech has them.
    pub features: Option<Score>,
    /// With 1, 2 and 3 of the word's forms given, chosen at random (see
    /// [`eval::Input::Given`]).
    pub given: Vec<Score>,
    /// The longest-suffix rule's share right (see [`eval::floor`]).
    pub floor: f64,
    /// Its share right on the unseen cells (see [`eval::Score::unseen`]).
    pub floor_unseen: f64,
    /// The grammar (letters, from the headword) against the floor, word by
    /// word on the same forms.
    pub against_floor: crate::measure::Comparison,
    /// The share of the headword's forms any grammar could get right
    /// (see [`eval::ceiling`]).
    pub ceiling: f64,
    /// From the headword: the words built on a training word (see
    /// [`crate::measure::prefixed`]), and the rest.
    pub on_training: Score,
    pub new_root: Score,
    /// The shipped grammar on the dictionary's own words, typed in full.
    /// From the headword, by what the held-out entry is: a word of its own,
    /// another word's form, another word's spelling (see
    /// [`crate::extract::Of`]).
    pub by_entry: [Score; 3],
    /// From the headword, the forms the dictionary writes as phrases (the
    /// Latin perfect passive, `amātus sum`).
    pub phrases: Score,
    /// The share of the dictionary's words the shipped grammar lists a form
    /// or a stem of (an irregular line).
    pub irregular_share: f64,
    /// From the headword, the mean of each block's top-1 (see
    /// [`eval::by_block`]): none where no block has enough forms.
    pub by_block: Option<f64>,
    /// Each block of cells by name, from the headword.
    pub blocks: Vec<(String, Score)>,
    /// Where the spelling marks vowel length both ways, the scores
    /// compatible with the length the dictionary states (see
    /// [`eval::TableLength`]).
    pub compatible: Option<Compatible>,
    /// A closed class, or a part of speech with fewer than [`SMALL`]
    /// held-out words: how a new word does, each left out in turn.
    pub small: Option<Small>,
    /// The scored grammar's (learned on eight tenths) sound
    /// laws, as stated, and irregular forms: beside the shipped grammar's.
    pub scored_laws: Vec<String>,
    pub scored_irregular: usize,
    /// The shipped grammar on a sample of its own words, from the headword:
    /// how well it reproduces the dictionary's tables.
    pub reproduced: Score,
    /// On the same words, every cell: `(cells, with a form)` (see
    /// [`eval::completion`]).
    pub complete: (usize, usize),
}

/// The most of a part's own words its shipped grammar is asked for again
/// (see [`Measured::reproduced`]).
const REPRODUCED: usize = 3000;

/// The words a part's shipped grammar is asked for again (see
/// [`Measured::reproduced`]): the first [`REPRODUCED`] of the dictionary's
/// own, every entry, a homograph's each: words typed alike get one answer.
fn reproduced_words(lexemes: &[Lexeme]) -> Vec<&Lexeme> {
    lexemes
        .iter()
        .filter(|l| l.source == 0)
        .take(REPRODUCED)
        .collect()
}

/// Compatible with stated length (see [`eval::TableLength`]): the floor's
/// share, and the grammar against it, both so scored. The grammar's own is
/// [`Score::compatible`].
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Compatible {
    pub floor: f64,
    pub against_floor: crate::measure::Comparison,
}

/// A small part of speech (see [`small`]): how a word it hasn't seen does.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Small {
    pub closed: bool,
    /// Each of its words left out in turn, from the headword (see
    /// [`left_out`]).
    pub left_out: Score,
    /// Left out a tenth at a time, when more than ten words are asked.
    pub by_tenth: bool,
}

/// Fewer held-out words than this make a part of speech small.
pub const SMALL: usize = 30;

/// Whether a part of speech is judged first on its own words (reproduced),
/// a new word's score beside: a closed class, or fewer than [`SMALL`]
/// held-out words (a handful of words is no score).
pub fn small(part: &crate::spec::PartOfSpeech, held_out: usize) -> bool {
    part.closed() || held_out < SMALL
}

/// How a new word of a small part of speech does: each of its own words
/// (`own`) left out of `every` in turn (each tenth, where `own` has more
/// than ten words, homographs counted once), the grammar learned on the rest and asked for
/// the word's forms from the headword. Its outcomes, by place in `own`, and
/// whether a tenth was left out at a time. No sharpness is fitted: it
/// doesn't move top-1.
pub fn left_out(
    orthography: flexion::Orthography<'_>,
    stated: &str,
    shape: &learn::Shape,
    every: &[Lexeme],
    own: &[&Lexeme],
    settings: Settings,
) -> (Vec<eval::Outcome>, bool) {
    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    enum Fold<'a> {
        Tenth(u64),
        Word(&'a str),
    }
    fn fold(key: &str, by_tenth: bool) -> Fold<'_> {
        if by_tenth {
            Fold::Tenth(eval::bucket(key))
        } else {
            Fold::Word(key)
        }
    }
    let words: crate::HashSet<&str> = own.iter().map(|l| l.key.as_str()).collect();
    let by_tenth = words.len() > 10;
    let mut folds: std::collections::BTreeMap<_, Vec<usize>> = Default::default();
    for (i, l) in own.iter().enumerate() {
        folds.entry(fold(&l.key, by_tenth)).or_default().push(i);
    }
    let folds: Vec<_> = folds.into_iter().collect();
    let run = |(key, words): &(Fold<'_>, Vec<usize>)| {
        let rest: Vec<crate::Entry> = every
            .iter()
            .filter(|l| fold(&l.key, by_tenth) != *key)
            .map(Lexeme::to_entry)
            .collect();
        let learned = learn::learn(orthography, shape, &rest, settings);
        let left: Vec<crate::Entry> = words
            .iter()
            .filter_map(|&i| own.get(i).map(|l| l.to_entry()))
            .collect();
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
        outcomes
            .into_iter()
            .filter_map(|mut o| {
                o.word = *words.get(o.word)?;
                Some(o)
            })
            .collect::<Vec<_>>()
    };
    // Count teacher words too: each concurrent fold needs its own training set and grammar.
    let batches = if every.len() <= 2_000 {
        crate::par::map(&folds, run)
    } else {
        folds.iter().map(run).collect()
    };
    let mut out: Vec<_> = batches.into_iter().flatten().collect();
    out.sort_by_key(|o| o.word);
    (out, by_tenth)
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
    let orthography = script.orthography();
    let marks = crate::marks(lang, &orthography, data, |_| true, settings)?;
    lang.parts
        .iter()
        .map(|part| {
            crate::learn_part(
                lang,
                part,
                data,
                orthography,
                marks.as_ref(),
                |_| true,
                settings,
            )
        })
        .collect()
}

/// `part`'s scored grammar (see [`build`]): learned from the training words
/// of the READMEs' split with `marks`, the marks model learned from the same
/// words, its sharpness and trust fitted on `dev` (the dev tenth's entries
/// of the part and of those it learns from); with the seconds the fit took.
pub fn scored<'s>(
    lang: &Language,
    part: &crate::spec::PartOfSpeech,
    data: &[PosData],
    orthography: flexion::Orthography<'s>,
    marks: Option<&crate::marks::LanguageMarks>,
    dev: &[&Lexeme],
    settings: Settings,
) -> Result<(Learned<'s>, f64), String> {
    let split = crate::Split::FINAL;
    let training = |l: &Lexeme| split.trains(l);
    let mut learned = crate::learn_part(lang, part, data, orthography, marks, training, settings)?;
    // The sharpness, fitted on the dev tenth with a grammar that hasn't
    // seen it.
    let at = std::time::Instant::now();
    let dev_entries: Vec<crate::Entry> = dev.iter().map(|l| l.to_entry()).collect();
    let dev_refs: Vec<&crate::Entry> = dev_entries.iter().collect();
    let (sharpness, trust) = eval::fit_sharpness(&learned.grammar, &orthography, &dev_refs);
    learned.grammar.sharpness = sharpness;
    learned.grammar.trust = trust;
    Ok((learned, at.elapsed().as_secs_f64()))
}

/// Learn every part of speech of `lang` (the shipped grammars) and measure
/// each on its held-out tenth.
pub fn build<'s>(
    lang: &Language,
    script: &'s Script,
    data: &[PosData],
    settings: Settings,
) -> Result<(Vec<Learned<'s>>, Vec<Measured>), String> {
    check(lang, data)?;
    let orthography = script.orthography();
    let mut grammars = Vec::new();
    let mut measured = Vec::new();
    let split = crate::Split::FINAL;
    let training = |l: &Lexeme| split.trains(l);
    let all_marks = crate::marks(lang, &orthography, data, |_| true, settings)?;
    let eval_marks = crate::marks(lang, &orthography, data, training, settings)?;
    for (part, d) in lang.parts.iter().zip(data) {
        let shape = crate::shape(lang, part)?;
        let taught = crate::teachers(lang, part, data, |_| true);
        let every: Vec<Lexeme> = d.lexemes.iter().chain(taught).cloned().collect();
        let train: Vec<Lexeme> = every.iter().filter(|l| training(l)).cloned().collect();
        let dev: Vec<&Lexeme> = every.iter().filter(|l| split.dev(l)).collect();
        let learned = |marks: &Option<crate::marks::LanguageMarks>,
                       keep: &dyn Fn(&Lexeme) -> bool| {
            crate::learn_part(
                lang,
                part,
                data,
                orthography,
                marks.as_ref(),
                keep,
                settings,
            )
        };
        let (evaluation, sharpening) = scored(
            lang,
            part,
            data,
            orthography,
            eval_marks.as_ref(),
            &dev,
            settings,
        )?;
        let (sharpness, trust) = (evaluation.grammar.sharpness, evaluation.grammar.trust);
        let took = |l: &Learned<'_>| {
            let (secs, peak) = l.trace.total();
            format!("{secs:.0}s, peak {} MB", peak.unwrap_or(0))
        };
        let at = std::time::Instant::now();
        let g = &evaluation.grammar;
        let test: Vec<&Lexeme> = d.lexemes.iter().filter(|l| split.test(l)).collect();
        let test_entries: Vec<crate::Entry> = test.iter().map(|l| l.to_entry()).collect();
        let test_refs: Vec<&crate::Entry> = test_entries.iter().collect();
        let stated = script.stated_length.as_str();
        let score =
            |input| eval::score(g, &orthography, stated, &test_refs, input, &evaluation.seen);
        let full = score(Input::Full);
        let outcomes = eval::outcomes(
            g,
            &orthography,
            stated,
            &test_refs,
            Input::Headword,
            &evaluation.seen,
            |_| true,
        );
        let headword = Score::of(&outcomes);
        let interval = crate::measure::interval(&eval::by_word(&outcomes));
        let citation = (!shape.parts.is_empty()).then(|| score(Input::Citation(&shape.parts)));
        let features = (!part.inherent.is_empty()).then(|| score(Input::Features));
        let given = (1..=3).map(|k| score(Input::Given(k))).collect();
        // The floor learns from the same words as the grammar, every edition's.
        let floored = {
            let train_entries = crate::extract::to_entries(&train);
            let main: Vec<&crate::Entry> = train_entries.iter().collect();
            eval::floor(&orthography, stated, &main, &test_refs, g.lemma_cell)
        };
        let (floor, floor_unseen) = eval::floor_shares(&outcomes, &floored);
        let against = |compatible| {
            crate::measure::compare(&eval::against_floor(
                &outcomes,
                &floored,
                |_| true,
                compatible,
            ))
        };
        let against_floor = against(false);
        let compatible = (!stated.is_empty()).then(|| Compatible {
            floor: eval::floor_compatible(&floored),
            against_floor: against(true),
        });
        let ceiling = eval::ceiling(&orthography, &test_refs, &outcomes);
        let (on_training, new_root) = strata(&train, g, &test, &outcomes);
        let scoring = at.elapsed().as_secs_f64();
        let eval_took = took(&evaluation);
        let scored_laws: Vec<String> = evaluation.laws.iter().map(ToString::to_string).collect();
        let scored_irregular = evaluation.stats.irregular_forms;
        drop(evaluation);
        let mut shipped = learned(&all_marks, &|_| true)?;
        shipped.grammar.sharpness = sharpness;
        shipped.grammar.trust = trust;
        let by_entry = [Of::Own, Of::Form, Of::Spelling].map(|of| {
            Score::of_filtered(&outcomes, |o| test.get(o.word).is_some_and(|l| l.of == of))
        });
        let phrases = Score::of(&eval::phrases(&outcomes, &test_refs));
        let (by_block, blocks) = crate::cells::Cells::new(lang, part)?.by_block(&outcomes);
        let own = reproduced_words(&d.lexemes);
        let own_entries: Vec<crate::Entry> = own.iter().map(|l| l.to_entry()).collect();
        let own_refs: Vec<&crate::Entry> = own_entries.iter().collect();
        let reproduced = eval::score(
            &shipped.grammar,
            &orthography,
            stated,
            &own_refs,
            Input::Headword,
            &shipped.seen,
        );
        let small = if small(part, test.len()) {
            // Like the grammar, the marks model must not have seen a word it
            // is asked: none of them teaches it.
            let asked: crate::HashSet<&str> = own.iter().map(|l| l.key.as_str()).collect();
            let unasked = crate::marks(
                lang,
                &orthography,
                data,
                |l| !asked.contains(l.key.as_str()),
                settings,
            )?;
            let shape = learn::Shape {
                marks: unasked.as_ref().map(|m| m.of(part.name)),
                ..shape.clone()
            };
            let (outcomes, by_tenth) =
                left_out(orthography, stated, &shape, &every, &own, settings);
            Some(Small {
                closed: part.closed(),
                left_out: Score::of(&outcomes),
                by_tenth,
            })
        } else {
            None
        };
        let (all, filled, _) = eval::completion(&shipped.grammar, &own_refs);
        let complete = (all, filled);
        #[allow(clippy::cast_precision_loss)]
        let irregular_share =
            shipped.stats.irregular_words as f64 / shipped.stats.words.max(1) as f64;
        eprintln!(
            "{} {}: held-out top-1 {:.2}% from the headword ({:.2}% in full)",
            lang.name,
            part.name,
            100.0 * headword.accuracy(),
            100.0 * full.accuracy()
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
            scored_irregular
        );
        let shipped_laws: Vec<String> = shipped.laws.iter().map(ToString::to_string).collect();
        for (mark, law) in law_sides(&shipped_laws, &scored_laws) {
            eprintln!("    {mark} {law}");
        }
        measured.push(Measured {
            name: part.name.to_string(),
            sharpness,
            test_words: test.len(),
            full,
            headword,
            interval,
            citation,
            features,
            given,
            floor,
            floor_unseen,
            against_floor,
            ceiling,
            on_training,
            new_root,
            by_entry,
            phrases,
            irregular_share,
            by_block,
            blocks,
            compatible,
            small,
            scored_laws,
            scored_irregular,
            reproduced,
            complete,
        });
        grammars.push(shipped);
    }
    Ok((grammars, measured))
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

/// `outcomes` of the held-out `test` words split into those built on a
/// training word (see [`crate::measure::prefixed`]) and the rest.
pub fn strata<P: flexion::Label, A: flexion::Label, F: flexion::Label>(
    train: &[Lexeme],
    grammar: &flexion::Grammar<'_, P, A, F>,
    test: &[&Lexeme],
    outcomes: &[eval::Outcome],
) -> (Score, Score) {
    let on = on_training(train, grammar, test);
    let built = |o: &eval::Outcome| on.get(o.word).copied().unwrap_or(false);
    (
        Score::of_filtered(outcomes, built),
        Score::of_filtered(outcomes, |o| !built(o)),
    )
}

/// Per held-out word, whether it is a training word's root (behind a
/// prefix or not; see [`crate::measure::prefixed`]).
pub fn on_training<P: flexion::Label, A: flexion::Label, F: flexion::Label>(
    train: &[Lexeme],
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
        };
        let every = eleven();
        let own: Vec<_> = every.iter().rev().collect();
        let run = |n| {
            left_out(
                Default::default(),
                "",
                &shape,
                &every,
                &own[..n],
                Settings::default(),
            )
        };
        assert!(!run(10).1);
        // Eleven entries, ten words: a homograph is one word left out.
        let mut homographs = own[..10].to_vec();
        homographs.push(own[0]);
        let asked = left_out(
            Default::default(),
            "",
            &shape,
            &every,
            &homographs,
            Settings::default(),
        );
        assert!(!asked.1);
        let (out, by_tenth) = run(11);
        assert!(by_tenth);
        assert_eq!(
            out.iter().map(|o| o.word).collect::<Vec<_>>(),
            (0..11).collect::<Vec<_>>()
        );
        // Nested maps run inline: compare the parallel folds to a serial run.
        for serial in crate::par::map(&[(), ()], |_| run(11).0) {
            assert_eq!(out, serial);
        }
    }
}
