//! Learning one part of speech's grammar from its dictionary words: its
//! paradigms, the choice of paradigm, its stress, and the forms no rule
//! gives.

use crate::Entry;
use crate::HashMap;
use crate::choose::{self, Settings};
use crate::skeleton;
use flexion::Finals;
use flexion::pattern;
use flexion::{
    Accent, AccentPattern, Compound, DERIVED, Grammar, Orthography, Paradigm, Place, Relation,
    StressClass, Written,
};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// What the learner needs to know about a part of speech.
#[derive(Debug, Clone)]
pub struct Shape {
    pub cells: usize,
    pub lemma_cell: Option<usize>,
    pub capitalized: bool,
    /// How many values each inherent feature has.
    pub inherent: Vec<usize>,
    /// Per cell, its place on each dimension the part of speech's cells vary
    /// on: its group (`present`, `future`), then each feature's value
    /// (`u16::MAX` where its group hasn't the feature).
    pub coordinates: Vec<Vec<u16>>,
    /// The most words to learn the structure from (see
    /// `PartOfSpeech::max_words`).
    pub max_words: Option<usize>,
    /// Per cell, its name (`gen_pl`), as the crate's constants are named.
    pub names: Vec<String>,
    /// How a letter typed without its mark is written, learned once for the
    /// language from every part of speech's words (see [`crate::marks`]);
    /// none: learned from this part's alone. Its `part` is this part's.
    pub marks: Option<flexion::Marks<'static>>,
    /// The part of speech's name, as the marks read it (see
    /// [`flexion::Marks`]).
    pub part: String,
    /// The dictionary's principal parts: the cells it gives a word by.
    pub parts: Vec<usize>,
    /// A closed class (pronouns, articles, numerals): its listed words give
    /// each cell's other spellings too (see `spell_out`).
    pub closed: bool,
    /// The marks of a vowel's length the dictionary may leave off (see
    /// [`crate::script::Spelling::stated_length`]): a training word's form the
    /// grammar gives but for such a mark, compatible with the length its
    /// table states, isn't listed (see [`crate::eval::TableLength`]).
    pub stated_length: &'static str,
    /// Training keys from other parts of speech (strictly from the same
    /// training split), for [`flexion::CueKind::Relatives`]; empty when none.
    pub relatives: Vec<String>,
}

/// A learned part of speech, ready to be printed.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Learned<'s> {
    pub grammar: Grammar<'s, u16, u16, u8>,
    /// The inherent feature (its place among the part of speech's) the
    /// referrals depend on.
    pub feature: Option<usize>,
    /// Per paradigm, some of its words (its name first).
    pub members: Vec<Vec<String>>,
    /// Forms the grammar doesn't give, listed: `(word, cell, form)`.
    pub irregular: Vec<(String, usize, String)>,
    /// Per paradigm, the cells its words have forms in.
    pub seen: Vec<Vec<bool>>,
    /// The sound laws at the stem's edge, with their evidence.
    pub laws: Vec<crate::laws::Law>,
    pub stats: Stats,
    /// How often the paradigm rules' productivity verdicts agree across the
    /// vocabularies they are judged on.
    pub stability: f64,
    /// The views paradigms may read their parents through (see [`View`]).
    pub views: Vec<View>,
    /// Each stage's time and peak memory.
    #[serde(skip)]
    pub trace: crate::trace::Trace,
    /// The relations before what the runtime can't read of them went (see
    /// [`Read`]): for checking that nothing it reads changed.
    pub unpruned: Vec<Relation<'s>>,
}

/// Counts for the report.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Stats {
    /// Words the relations list (their exceptions), over every relation.
    pub relation_listed: usize,
    /// Words with an irregular line: forms or stems listed.
    pub irregular_words: usize,
    pub words: usize,
    pub paradigms: usize,
    pub accent_patterns: usize,
    pub irregular_forms: usize,
    pub listed_stems: usize,
}

/// One dictionary word, read.
#[derive(Clone)]
pub(crate) struct Word {
    /// What it is looked up by: its letters, folded (`fox`).
    key: String,
    /// Its letters as the dictionary writes them (`fōx`).
    pub(crate) letters: String,
    /// Its lemma's written stress, if any.
    stress: Option<flexion::Stress>,
    /// Senses of its dictionary entry.
    senses: u16,
    /// How many of the dictionaries have the word.
    dictionaries: u8,
    /// A sense of it is vulgar or offensive.
    vulgar: bool,
    /// The dictionary has it (not the rest of a word behind a prefix, Latin
    /// `imō` of `redimō`).
    entry: bool,
    /// Per inherent feature, its value (`u8::MAX` if the dictionary doesn't
    /// say).
    inherent: Vec<u8>,
    /// Per cell, its forms (letters and stress), the usual one first.
    pub(crate) cells: Vec<Vec<Written>>,
}

#[cfg(test)]
impl Word {
    pub(crate) fn for_test(letters: String, cells: Vec<Vec<Written>>) -> Word {
        Word {
            key: letters.clone(),
            letters,
            stress: None,
            senses: 1,
            dictionaries: 1,
            vulgar: false,
            entry: true,
            inherent: Vec::new(),
            cells,
        }
    }
}

/// A word's analysis: its paradigm signature.
struct Analyzed {
    lemma: String,
    /// Per cell, the pattern of its usual form (with variants after `|`).
    cells: Vec<Option<String>>,
    /// The stem pieces.
    stems: Vec<String>,
}

pub fn learn<'s>(
    orthography: Orthography<'s>,
    shape: &Shape,
    lexemes: &[Entry],
    settings: Settings,
) -> Result<Learned<'s>, String> {
    learn_with_harmony(orthography, shape, lexemes, settings, &[])
}

pub fn learn_with_harmony<'s>(
    orthography: Orthography<'s>,
    shape: &Shape,
    lexemes: &[Entry],
    settings: Settings,
    seed_harmony: &[crate::laws::Law],
) -> Result<Learned<'s>, String> {
    let mut trace = crate::trace::Trace::default();
    // One entry per word: the first the dictionaries give (the main
    // dictionary's, in its order).
    let key = |l: &Entry| orthography.key(&orthography.read(&l.full).letters);
    let mut dictionaries: HashMap<String, std::collections::BTreeSet<u8>> = HashMap::default();
    for l in lexemes {
        dictionaries.entry(key(l)).or_default().insert(l.source);
    }
    let mut by_order: Vec<&Entry> = lexemes.iter().collect();
    by_order.sort_by_key(|l| (l.source, l.order));
    let mut seen = crate::HashSet::default();
    let unique: Vec<&Entry> = by_order
        .iter()
        .copied()
        .filter(|l| seen.insert(key(l)))
        .collect();
    // Stress homographs (`за́мок`, `замо́к`): a later word of a key whose
    // forms are stressed otherwise than every word kept of it. Their accent
    // is learned; the key's first word gives the rest.
    let mut homographs: Vec<&Entry> = Vec::new();
    if !orthography.stress_marks.is_empty() {
        type Stresses = Vec<Option<flexion::Stress>>;
        let stresses = |l: &Entry| -> Stresses {
            let first = |fs: &Vec<String>| orthography.read(fs.first()?).stress;
            l.cells.iter().map(first).collect()
        };
        let differ = |a: &Stresses, b: &Stresses| {
            a.iter()
                .zip(b)
                .any(|p| matches!(p, (Some(x), Some(y)) if x != y))
        };
        let mut per_source: HashMap<(String, u8), Vec<Stresses>> = HashMap::default();
        for &l in &by_order {
            let of = per_source.entry((key(l), l.source)).or_default();
            let mine = stresses(l);
            if of.iter().all(|s| differ(s, &mine)) {
                of.push(mine);
            }
        }
        let mut kept: HashMap<String, Vec<Stresses>> = HashMap::default();
        for &l in &unique {
            kept.entry(key(l)).or_default().push(stresses(l));
        }
        for &l in &by_order {
            let k = key(l);
            if per_source
                .get(&(k.clone(), l.source))
                .is_none_or(|v| v.len() < 2)
            {
                continue;
            }
            let of = kept.entry(k).or_default();
            let mine = stresses(l);
            if of.iter().all(|s| differ(s, &mine)) {
                homographs.push(l);
                of.push(mine);
            }
        }
    }
    // The grammar's structure (its paradigms, relations and laws, learned
    // form by form) is learned from at most so many words, the commonest;
    // every word then takes a paradigm and lists what the grammar gets
    // wrong, a word at a time. They come first, the rest after.
    let sample: crate::HashSet<usize> = match shape.max_words {
        Some(max) if unique.len() > max => {
            let mut by: Vec<usize> = (0..unique.len()).collect();
            by.sort_by_key(|&i| {
                unique
                    .get(i)
                    .map(|l| (std::cmp::Reverse(l.weight), l.source, l.order))
            });
            by.into_iter().take(max).collect()
        }
        _ => (0..unique.len()).collect(),
    };
    let (first, rest): (Vec<usize>, Vec<usize>) =
        (0..unique.len()).partition(|i| sample.contains(i));
    let learned_from = first.len();
    let every: Vec<Entry> = first
        .into_iter()
        .chain(rest)
        .filter_map(|i| unique.get(i).map(|&l| l.clone()))
        .collect();
    let letters = |l: &Entry| spelled(&orthography, shape.lemma_cell, &l.full, &l.cells);
    let stress = |l: &Entry| orthography.read(&l.full).stress;
    let to_word = |l: &Entry| Word {
        key: key(l),
        letters: letters(l),
        stress: stress(l),
        senses: l.weight,
        vulgar: !l.nameable,
        entry: true,
        dictionaries: dictionaries
            .get(&key(l))
            .map_or(1, |s| u8::try_from(s.len()).unwrap_or(1)),
        inherent: l.inherent.clone(),
        cells: (0..shape.cells)
            .map(|c| {
                l.cells
                    .get(c)
                    .map(|fs| fs.iter().map(|f| orthography.read(f)).collect())
                    .unwrap_or_default()
            })
            .collect(),
    };
    let everyone: Vec<Word> = every.iter().map(to_word).collect();
    let homographs: Vec<Word> = homographs.into_iter().map(to_word).collect();
    let (words, rest_words) = everyone.split_at(learned_from.min(everyone.len()));
    trace.mark("words");
    // Words written in parts that inflect each part, or their first only,
    // are the grammar of their parts, not paradigms of their own.
    let compounds: Vec<(String, Compound)> = words.iter().filter_map(compound).collect();
    let kept = kept_rest(words, shape.cells);
    let compound_choice = learn_compounds(&compounds, settings);
    let parted: crate::HashSet<&str> = words
        .iter()
        .filter(|w| compound(w).is_some_and(|c| c.1 != Compound::Last))
        .map(|w| w.key.as_str())
        .collect();
    let all_words = words;
    // Words that separate a particle are the grammar of the rest of them:
    // their bases are learned with the other words.
    let (prefixes, bases) = prefixes(&orthography, all_words)?;
    let separated: crate::HashSet<&str> = bases.iter().map(|(k, _)| k.as_str()).collect();
    let mut words: Vec<Word> = all_words
        .iter()
        .filter(|w| !parted.contains(w.key.as_str()) && !separated.contains(w.key.as_str()))
        .cloned()
        .collect();
    // A base the dictionary has takes the forms its particle verbs show in
    // the cells it lacks (`aufzunehmen` shows `nehmen`'s `zunehmen`).
    let mut at: HashMap<String, usize> = words
        .iter()
        .enumerate()
        .map(|(i, w)| (w.key.clone(), i))
        .collect();
    for (_, base) in bases {
        match at.get(&base.key).and_then(|&i| words.get_mut(i)) {
            Some(known) => {
                for (mine, theirs) in known.cells.iter_mut().zip(base.cells) {
                    if mine.is_empty() {
                        *mine = theirs;
                    }
                }
            }
            None => {
                at.insert(base.key.clone(), words.len());
                words.push(base);
            }
        }
    }
    let public_cells = shape.cells;
    let base = crate::phrase::needs_laws(&orthography, &words, shape)
        .then(|| (words.clone(), shape.clone(), trace.clone()));
    let mut shape = shape.clone();
    let (mut step, mut used, mut phrase_relations) = (0u8, Vec::new(), Vec::new());
    if base.is_none() {
        phrase_relations = crate::phrase::factor(&orthography, &mut words, &mut shape, None);
    }
    let (
        (found, analyses, feature_choice, evidence),
        (laws, program, paradigms, assignment, classes),
    ) = loop {
        let found = referrals(&words, &shape);
        let mut analyses: Vec<Analyzed> = words.iter().map(analyze).collect();
        reduplicate(&mut analyses, shape.cells);
        let mut feature_examples: Vec<(String, u8)> = Vec::new();
        if let Some((f, referrals)) = &found {
            for (w, a) in words.iter().zip(analyses.iter_mut()) {
                let value = w.inherent.get(*f).copied().filter(|&v| v != u8::MAX);
                let value = value.or_else(|| infer(w, referrals));
                // Learned from the words whose forms it decides: those whose
                // cells it chooses between differ.
                let decides = referrals.iter().any(|r| {
                    let forms: Option<Vec<&str>> = r
                        .from
                        .iter()
                        .map(|&c| first_form(w, usize::from(c)))
                        .collect();
                    forms.is_some_and(|f| f.windows(2).any(|p| p.first() != p.get(1)))
                });
                if let Some(v) = value {
                    if decides {
                        feature_examples.push((w.key.clone(), v));
                    }
                    refer(w, a, referrals, v);
                }
            }
        }
        let feature_choice = found
            .as_ref()
            .map(|_| choose::learn(&feature_examples, settings, |_, _| true));
        let usual: Vec<Vec<Option<&str>>> = words
            .iter()
            .map(|w| (0..shape.cells).map(|c| first_form(w, c)).collect())
            .collect();
        trace.mark("analyses");
        let (paradigms, assignment) = paradigms(&words, &analyses, &shape);
        trace.mark("paradigms");
        // Paradigms that differ only by a change where stem meets ending are
        // one paradigm and a sound law.
        let law_words: Vec<crate::laws::Word<'_>> = words
            .iter()
            .zip(&usual)
            .zip(&analyses)
            .map(|((w, forms), a)| crate::laws::Word {
                letters: &w.letters,
                forms: forms
                    .iter()
                    .zip(&a.cells)
                    .map(|(f, p)| f.filter(|_| p.as_deref() != Some(DERIVED)))
                    .collect(),
            })
            .collect();
        let (laws, program, paradigms, assignment) = crate::laws::learn_with_harmony(
            &orthography,
            &law_words,
            paradigms,
            assignment,
            &mut trace,
            seed_harmony,
        );
        let (mut paradigms, assignment) = rehome(
            &orthography,
            &law_words,
            paradigms,
            assignment,
            program.as_ref(),
        );
        inherent(&words, &assignment, &mut paradigms);
        let (paradigms, assignment) = merge_partial_paradigms(
            &orthography,
            &law_words,
            &analyses,
            &shape,
            program.as_ref(),
            paradigms,
            assignment,
        );
        trace.mark("rehome and inherent");
        // A word several paradigms fit votes by what the words ending as it
        // does have (see [`Evidence::vote`]).
        let evidence = Evidence::new(&words, &assignment);
        let (mut paradigms, assignment) = {
            let now: Vec<((&Word, &crate::laws::Word<'_>), u16)> = words
                .iter()
                .zip(&law_words)
                .zip(assignment.iter().copied())
                .collect();
            let voted = crate::par::map(&now, |&((w, forms), p)| {
                let has = forms.forms.iter().flatten().count();
                evidence.vote(w, p, |id| {
                    has > 0
                        && paradigms.get(usize::from(id)).is_some_and(|par| {
                            builds(&orthography, &paradigms, program.as_ref(), par, forms) == has
                        })
                })
            });
            crate::laws::drop_empty(paradigms, voted)
        };
        inherent(&words, &assignment, &mut paradigms);
        // Each cell's relation to the cell its form is best told from, said
        // through the laws; the referrals (by the word's feature) take their
        // cells' place.
        let classes: Vec<(char, Vec<char>)> = laws
            .iter()
            .filter_map(|l| match &l.change {
                crate::laws::Change::Harmony { map, .. } => Some(map),
                _ => None,
            })
            .flatten()
            .fold(Vec::new(), |mut classes, &(class, _, value)| {
                match classes.iter_mut().find(|(c, _)| *c == class) {
                    Some((_, values)) if !values.contains(&value) => values.push(value),
                    Some(_) => {}
                    None => classes.push((class, vec![value])),
                }
                classes
            });
        let done = base.is_none() || (step > 0 && (laws == used || step == 3));
        if !done && let Some((bw, bs, bt)) = &base {
            (words, shape, step) = (bw.clone(), bs.clone(), step + 1);
            let th = program.as_ref().map(|p| (p, classes.as_slice()));
            phrase_relations = if step < 3 {
                crate::phrase::factor(&orthography, &mut words, &mut shape, th)
            } else {
                Vec::new()
            };
            if step > 1 || !phrase_relations.is_empty() {
                step = if phrase_relations.is_empty() { 3 } else { step };
                (trace, used) = (bt.clone(), laws);
                continue;
            }
        }
        break (
            (found, analyses, feature_choice, evidence),
            (laws, program, paradigms, assignment, classes),
        );
    };
    let shape = &shape;
    let usual: Vec<Vec<Option<&str>>> = words
        .iter()
        .map(|w| (0..shape.cells).map(|c| first_form(w, c)).collect())
        .collect();
    let root = shape.lemma_cell.unwrap_or(0);
    let through = program.as_ref().map(|p| (p, classes.as_slice()));
    let mut relations = crate::relations::learn(&usual, shape.cells, root, settings, through);
    if !phrase_relations.is_empty() {
        relations.retain(|r| !phrase_relations.iter().any(|q| q.cell == r.cell));
        relations.extend(phrase_relations);
    }
    if let Some((_, referrals)) = &found {
        relations.retain(|r| !referrals.iter().any(|q| q.cell == r.cell));
        relations.extend(referrals.iter().cloned());
    }
    // The cells no relation tells (too few words have them): by analogy.
    let told = crate::relations::analogies(
        &usual,
        &shape.coordinates,
        &relations,
        root,
        settings,
        through,
    );
    relations.extend(told);
    relations.sort_by_key(|r| r.cell);
    trace.mark("relations");
    // The words the structure wasn't learned from: each takes the paradigm
    // that builds the most of its forms (none, written in parts that each
    // inflect).
    let rest_assignment = fit(
        &orthography,
        &paradigms,
        program.as_ref(),
        rest_words,
        &evidence,
    );
    trace.mark("fit");
    let assigned: Vec<(&Word, u16)> = words
        .iter()
        .zip(assignment.iter().copied())
        .chain(
            rest_words
                .iter()
                .zip(&rest_assignment)
                .filter(|(w, _)| compound(w).is_none_or(|c| c.1 == Compound::Last))
                .filter_map(|(w, p)| Some((w, (*p)?))),
        )
        .collect();
    let mut alphabet: crate::HashSet<char> = crate::HashSet::default();
    for w in &words {
        for f in w.cells.iter().flatten() {
            alphabet.extend(f.letters.chars());
        }
    }
    let prices = crate::bits::Prices::new(alphabet.len(), shape.cells);
    let mut seen = vec![vec![false; public_cells]; paradigms.len()];
    for (w, &p) in words.iter().zip(&assignment) {
        for (c, fs) in w.cells.iter().take(public_cells).enumerate() {
            if let Some(slot) = seen.get_mut(usize::from(p)).and_then(|s| s.get_mut(c)) {
                *slot |= !fs.is_empty();
            }
        }
    }
    // Read from the word's end to its start (`#lux`, not `pollux`).
    let anchored = |key: &str| format!("{}{key}", flexion::WORD_END);
    let paradigm_examples: Vec<(String, u16)> = assigned
        .iter()
        .map(|&(w, p)| (anchored(&w.key), p))
        .collect();
    let paradigm_stresses: Vec<String> = if orthography.stress_marks.is_empty() {
        Vec::new()
    } else {
        assigned
            .iter()
            .map(|&(w, _)| flexion::stress_tag(&orthography, &w.letters, w.stress))
            .collect()
    };
    let mut paradigm_choice = {
        let (group_of, groups) = competing_two_piece_groups(&paradigms);
        let letters_by_anchored: HashMap<&str, &str> = assigned
            .iter()
            .zip(&paradigm_examples)
            .map(|(&(w, _), (a, _))| (a.as_str(), w.letters.as_str()))
            .collect();
        let min_spans_by_word: HashMap<&str, Vec<Option<usize>>> = if groups.is_empty() {
            HashMap::default()
        } else {
            let unique: Vec<(&str, &str)> =
                letters_by_anchored.iter().map(|(&a, &l)| (a, l)).collect();
            let mins = crate::par::map(&unique, |&(_, letters)| {
                groups
                    .iter()
                    .map(|members| {
                        let span_of = |&i: &usize| {
                            let par = paradigms.get(i)?;
                            par.two_piece_tail_span(&par.stems(&orthography, letters)?)
                        };
                        members.iter().filter_map(span_of).min()
                    })
                    .collect::<Vec<_>>()
            });
            unique.into_iter().map(|(a, _)| a).zip(mins).collect()
        };
        let fits = |word: &str, p: u16| {
            let idx = usize::from(p);
            let Some(par) = paradigms.get(idx) else {
                return false;
            };
            let letters = letters_by_anchored
                .get(word)
                .copied()
                .unwrap_or_else(|| word.strip_prefix(flexion::WORD_END).unwrap_or(word));
            let Some(stems) = par.stems(&orthography, letters) else {
                return false;
            };
            let Some(grp) = group_of.get(idx).copied().flatten() else {
                return true;
            };
            let Some(span) = par.two_piece_tail_span(&stems) else {
                return true;
            };
            min_spans_by_word
                .get(word)
                .and_then(|v| v.get(grp).copied().flatten())
                == Some(span)
        };
        choose::learn_cued_with_relatives(
            &paradigm_examples,
            orthography.vowels,
            &paradigm_stresses,
            &shape.relatives,
            settings,
            fits,
        )
    };
    // Which rules are productive, judged on the commonest words: in the
    // most dictionaries, with the most senses.
    let mut by_commonness: Vec<usize> = (0..assigned.len()).collect();
    by_commonness.sort_by_key(|&i| {
        assigned.get(i).map(|&(w, _)| {
            (
                std::cmp::Reverse(w.dictionaries),
                std::cmp::Reverse(w.senses),
                w.key.clone(),
            )
        })
    });
    let mut rank = vec![0; assigned.len()];
    for (r, &i) in by_commonness.iter().enumerate() {
        if let Some(slot) = rank.get_mut(i) {
            *slot = r;
        }
    }
    let stability = choose::judge(&mut paradigm_choice, &paradigm_examples, &rank);
    trace.mark("choice");
    let (accent, stress_labels) = (!orthography.stress_marks.is_empty())
        .then(|| {
            let laws = program.as_ref();
            // A homograph takes its first word's paradigm if the two are
            // spelled alike, else the one that builds the most of its forms.
            // Only homographs whose primary is in `words` enter `accent()`,
            // so a secondary never stands in alone for an excluded primary.
            let first: HashMap<&str, (&Word, u16)> = words
                .iter()
                .zip(assignment.iter().copied())
                .map(|(w, p)| (w.key.as_str(), (w, p)))
                .collect();
            let best = fit(&orthography, &paradigms, laws, &homographs, &evidence);
            let same = |a: &Word, b: &Word| {
                fn first(fs: &[Written]) -> Option<&str> {
                    fs.first().map(|f| f.letters.as_str())
                }
                a.letters == b.letters
                    && a.cells
                        .iter()
                        .map(|fs| first(fs))
                        .eq(b.cells.iter().map(|fs| first(fs)))
            };
            let (mut all, mut of): (Vec<Word>, Vec<u16>) = (Vec::new(), Vec::new());
            for (h, best) in homographs.iter().zip(best) {
                let Some(&(w, p)) = first.get(h.key.as_str()) else {
                    continue;
                };
                let p = if same(w, h) { Some(p) } else { best };
                if let Some(p) = p {
                    all.push(h.clone());
                    of.push(p);
                }
            }
            let (all, of) = if all.is_empty() {
                (
                    Cow::Borrowed(words.as_slice()),
                    Cow::Borrowed(assignment.as_slice()),
                )
            } else {
                all.splice(0..0, words.iter().cloned());
                of.splice(0..0, assignment.iter().copied());
                (Cow::Owned(all), Cow::Owned(of))
            };
            accent(&orthography, &all, &of, &paradigms, laws, shape, settings)
        })
        .unzip();
    let stress_labels = stress_labels.unwrap_or_default();
    // How a letter typed without its mark is written, by what follows it.
    let marks: Option<flexion::Marks<'static>> = match &shape.marks {
        Some(marks) => Some(marks.clone()),
        None if orthography.folded.is_empty() => None,
        None => {
            let part = shape.part.as_str();
            let spelled: Vec<(&str, &str, &str)> = (words.iter())
                .map(|w| (w.key.as_str(), w.letters.as_str(), part))
                .collect();
            let voters: Vec<crate::marks::Voter<'_>> = (words.iter().enumerate())
                .map(|(owner, w)| crate::marks::Voter {
                    owner,
                    part,
                    key: w.key.clone(),
                    lemma: w.letters.clone(),
                    spellings: std::iter::once(&w.letters)
                        .chain(w.cells.iter().flatten().map(|f| &f.letters))
                        .cloned()
                        .collect(),
                })
                .collect();
            crate::marks::learn(&orthography, &spelled, &voters, settings).map(|m| m.of(part))
        }
    };
    // Rebind `'static` -> `'s` by moving owned vectors out of the invariant
    // `Cow<'static, [...]>` layers (dropping any cues).
    let marks = marks.map(|m| flexion::Marks {
        rules: flexion::Choice {
            side: m.rules.side,
            rules: Cow::Owned(m.rules.rules.into_owned()),
            exceptions: Cow::Owned(m.rules.exceptions.into_owned()),
            cues: Cow::Borrowed(&[]),
        },
        roots: Cow::Owned(m.roots.into_owned()),
        prefixed: Cow::Owned(m.prefixed.into_owned()),
        short: Cow::Owned(m.short.into_owned()),
        inner: Cow::Owned(m.inner.into_owned()),
        prefixes: Cow::Owned(m.prefixes.into_owned()),
    });
    // Spellings a key doesn't show, listed: those the marks don't give (of
    // every word, those inflecting behind a prefix too, and those whose
    // headword leaves off marks its forms have); without marks, those the
    // word's paradigm doesn't write.
    let listed: Vec<&Word> = match &marks {
        Some(marks) => everyone
            .iter()
            .zip(&every)
            .filter(|(w, l)| {
                flexion::restore(&orthography, marks, settings.smoothing, &w.key, &w.key).0
                    != w.letters
                    || orthography.read(&l.full).letters != w.letters
            })
            .map(|(w, _)| w)
            .collect(),
        None => assigned
            .iter()
            .filter(|&&(w, p)| {
                let written = paradigms.get(usize::from(p)).and_then(|par| {
                    let stems = par.stems(&orthography, &w.key)?;
                    Some(pattern::fill(&par.lemma, &stems))
                });
                w.letters != w.key && written.as_deref() != Some(w.letters.as_str())
            })
            .map(|&(w, _)| w)
            .collect(),
    };
    let mut spellings: Vec<(Cow<'s, str>, Cow<'s, str>)> = listed
        .into_iter()
        .map(|w| (Cow::Owned(w.key.clone()), Cow::Owned(w.letters.clone())))
        .collect();
    spellings.sort();
    let mut members: Vec<Vec<String>> = vec![Vec::new(); paradigms.len()];
    for (w, &p) in words.iter().zip(&assignment) {
        if let Some(m) = members.get_mut(usize::from(p))
            && m.len() < 8
        {
            m.push(w.letters.clone());
        }
    }
    trace.mark("accent and marks");
    let mut grammar = Grammar {
        orthography,
        cells: public_cells,
        lemma_cell: shape.lemma_cell,
        capitalized: shape.capitalized,
        paradigms: Cow::Owned(paradigms),
        paradigm: paradigm_choice,
        relations: Cow::Owned(relations),
        feature: found
            .as_ref()
            .and_then(|f| u8::try_from(f.0).ok())
            .zip(feature_choice),
        compound: compound_choice,
        kept: Cow::Owned(kept),
        prefixes,
        heads: flexion::Heads::default(),
        accent,
        laws: program,
        spellings: Cow::Owned(spellings),
        marks,
        slots: Cow::Borrowed(&[]),
        tables: Cow::Borrowed(&[]),
        irregular: flexion::Irregular::default(),
        smoothing: settings.smoothing,
        sharpness: flexion::Sharpness::ONE,
        trust: flexion::Trust::FULL,
    };
    // Where words inflect their last part, judged on the words ending in
    // one the rules build wrong (those whose listing a compound would
    // take); a longer one listed for its paradigm only is none where its
    // own words say so.
    let ruled_wrong: crate::HashSet<String> =
        irregular(&grammar, &every, &everyone, |_| true, shape.stated_length)
            .into_iter()
            .map(|(k, _, _)| k)
            .collect();
    let wrong = |key: &str| ruled_wrong.contains(key);
    let listed = |key: &str| wrong(key) || grammar.lists(key);
    let split = |key: &str| {
        grammar
            .prefixes
            .as_ref()
            .and_then(|p| {
                p.split_for(&grammar.orthography, key, |rest| {
                    grammar.irregular.has(rest)
                        || grammar.paradigm.listed(&anchored(rest)).next().is_some()
                })
            })
            .is_some_and(|(_, separable, inseparable)| separable + inseparable > 0.0)
    };
    // The words made of two, validated on the words alone.
    let lasts = last_members(&everyone, public_cells, &split);
    let missed = missed(&grammar, &everyone, &lasts);
    let missed = |head: &str| missed.contains(head);
    grammar.heads = heads(
        &everyone,
        public_cells,
        &wrong,
        &listed,
        &split,
        &lasts,
        &missed,
    );
    // Compounds: words ending in another (`aavameri` in `meri`), where
    // words inflect their last part.
    let keys: crate::HashSet<&str> = everyone.iter().map(|w| w.key.as_str()).collect();
    let compounds: crate::HashSet<&str> = everyone
        .iter()
        .filter(|w| {
            let n = w.key.chars().count();
            (flexion::FRONT_LETTERS..n)
                .filter_map(|i| {
                    w.key
                        .char_indices()
                        .nth(i)
                        .and_then(|(b, _)| w.key.get(b..))
                })
                .any(|h| keys.contains(h) && grammar.heads.inflects(h))
        })
        .map(|w| w.key.as_str())
        .collect();
    let compound = |w: &Word| compounds.contains(w.key.as_str());
    // Words made of others (`hineinlassen`, `диван-кровать`) are checked
    // once the words they are made of have their irregular forms.
    let made: crate::HashSet<&str> = everyone
        .iter()
        .filter(|w| w.key.contains('-') || split(&w.key))
        .map(|w| w.key.as_str())
        .collect();
    let made = |w: &Word| made.contains(w.key.as_str());
    // A word the grammar gets wrong is listed in its choices: its paradigm
    // where its letters are wrong, its stress pattern and stem vowel; a
    // word made of others, or a compound, once those are. Forms still wrong
    // are irregular.
    let mut listed_now: crate::HashSet<String> = crate::HashSet::default();
    for words_made in [false, true] {
        let rows = misbuilt(
            &grammar,
            &every,
            &everyone,
            |w| (made(w) || compound(w)) == words_made,
            shape.stated_length,
        );
        let wrong: crate::HashSet<&str> = rows.iter().map(|r| r.0.as_str()).collect();
        listed_now.extend(wrong.iter().map(|&k| k.to_owned()));
        let spelled_wrong: crate::HashSet<&str> =
            rows.iter().filter(|r| r.3).map(|r| r.0.as_str()).collect();
        for &(w, p) in &assigned {
            if !wrong.contains(w.key.as_str()) {
                continue;
            }
            if spelled_wrong.contains(w.key.as_str()) {
                let anchored = Cow::Owned(anchored(&w.key));
                grammar.paradigm.exceptions.to_mut().push((anchored, p));
            }
            if let (Some(a), Some(classes)) = (grammar.accent.as_mut(), stress_labels.get(&w.key)) {
                let key = || Cow::Owned(w.key.clone());
                (a.class.exceptions.to_mut()).extend(classes.iter().map(|&c| (key(), c)));
            }
        }
        tidy(&mut grammar.paradigm);
        if let Some(a) = grammar.accent.as_mut() {
            tidy(&mut a.class);
        }
    }
    trace.mark("heads and exceptions");
    // The words checked first, but for those that look up a word listed
    // since, were built as before: right.
    let again: crate::HashSet<&str> = (every.iter().zip(&everyone))
        .filter(|(l, w)| looks_up(&grammar, l, w, &listed_now))
        .map(|(_, w)| w.key.as_str())
        .collect();
    let checked = misbuilt(
        &grammar,
        &every,
        &everyone,
        |w| !made(w) && (compound(w) || again.contains(w.key.as_str())),
        shape.stated_length,
    );
    // The stem slots: learned from the words' own analyses, and the forms
    // the grammar builds with the wrong letters.
    let keys: Vec<&str> = words.iter().map(|w| w.key.as_str()).collect();
    let root_of = crate::stems::roots(&keys);
    let letters_wrong = letters_wrong_by_word(&checked, shape.cells);
    let evidence: Vec<crate::stems::Evidence<'_>> = words
        .iter()
        .zip(&analyses)
        .zip(&root_of)
        .map(|((w, a), &root)| crate::stems::Evidence {
            root,
            cells: (0..shape.cells)
                .map(|c| {
                    let f = first_form(w, c)?;
                    let p = a.cells.get(c)?.as_deref()?;
                    (p != DERIVED).then(|| (f, self::usual(p)))
                })
                .collect(),
            wrong: letters_wrong
                .get(w.key.as_str())
                .cloned()
                .unwrap_or_default(),
        })
        .collect();
    let slot_of = crate::stems::slots(&evidence, shape.cells, grammar.laws.as_ref(), &prices);
    trace.mark("stem slots");
    // Cells a one-change relation tells from a cell of their stem slot,
    // derived; the words then checked again. A word's listed forms are its
    // principal parts: the forms no relation tells from another listed one.
    // The forms told wrong are listed too.
    let tables = derive(&grammar, &assigned, &prices, settings.smoothing, &slot_of);
    for (paradigm, table) in grammar.paradigms.to_mut().iter_mut().zip(tables) {
        paradigm.table = Cow::Owned(table);
    }
    let checked = misbuilt(
        &grammar,
        &every,
        &everyone,
        |w| !made(w),
        shape.stated_length,
    );
    let wrong: Vec<(String, usize, String)> = checked
        .iter()
        .map(|(k, c, f, _)| (k.clone(), *c, f.clone()))
        .collect();
    let letters_wrong = letters_wrong_by_word(&checked, shape.cells);
    trace.mark("derived cells");
    let built = crate::stems::tables(
        &grammar.paradigms,
        &slot_of,
        &shape.names,
        shape.lemma_cell,
        &shape.parts,
    );
    grammar.slots = Cow::Owned(built.slots);
    grammar.tables = Cow::Owned(built.tables);
    // A word the grammar builds with the wrong letters lists the stems that
    // build more of its forms right than they cost.
    // Every word that lists something is checked again once all is listed.
    let mut unsure: crate::HashSet<String> = wrong.iter().map(|(k, _, _)| k.clone()).collect();
    let candidates = listed_stems(&grammar, &everyone, &letters_wrong, &prices);
    // Each word's listing two ways: its forms (those no relation tells from
    // another listed one, then those told wrong), and the stems worth
    // listing for it with the forms still wrong; with the forms listed for
    // the words made of it (`hineinlassen` of `lassen`: they take its
    // stems). Each word and those made of it keep the cheaper (see
    // `crate::bits`).
    // Which relations tell listed words' forms: judged on the forms wrong
    // with every candidate stem listed, the same for both listings.
    grammar.irregular = flexion::Irregular::new(&[], &candidates);
    let judged = rebuilt(&grammar, &everyone, &candidates, wrong.clone());
    for r in grammar.relations.to_mut().iter_mut() {
        r.listed = tells_listed(
            r,
            &judged,
            &everyone,
            grammar.smoothing,
            grammar.laws.as_ref(),
        );
    }
    let words_of = (every.as_slice(), everyone.as_slice());
    let stated = shape.stated_length;
    let forms_only = listing(
        &mut grammar,
        &[],
        &wrong,
        words_of,
        &made,
        &mut unsure,
        stated,
    );
    let on_stems = listing(
        &mut grammar,
        &candidates,
        &wrong,
        words_of,
        &made,
        &mut unsure,
        stated,
    );
    let base_of = |key: &str| -> String {
        let rest = grammar
            .prefixes
            .as_ref()
            .and_then(|p| p.split_for(&grammar.orthography, key, |rest| grammar.lists(rest)))
            .and_then(|(letters, ..)| key.char_indices().nth(letters))
            .and_then(|(at, _)| key.get(at..));
        rest.unwrap_or(key).to_string()
    };
    let stems = cheaper(
        &grammar,
        &forms_only,
        &on_stems,
        candidates,
        &prices,
        &base_of,
    );
    let irregular = listing(
        &mut grammar,
        &stems,
        &wrong,
        words_of,
        &made,
        &mut unsure,
        stated,
    );
    let (mut irregular, stems) = prune(&mut grammar, irregular, stems, words_of, &compound, stated);
    untie(&mut grammar, &everyone);
    if shape.closed {
        spell_out(
            &mut grammar,
            &mut irregular,
            &stems,
            &every,
            &everyone,
            stated,
        );
    }
    trace.mark("listing");
    // The ending tables listed stems are built with; paradigms stated
    // through stem slots where that pays; the tables either uses are the
    // grammar's.
    let slot_index = |name: &str| grammar.slots.iter().position(|s| s.name == name);
    let listed_tables: crate::HashSet<(u16, String)> = stems
        .iter()
        .filter_map(|(_, slot, _, table)| {
            Some((u16::try_from(slot_index(slot)?).ok()?, table.clone()))
        })
        .collect();
    let all_tables = grammar.tables.to_vec();
    let views = views(shape);
    // The cells a relation tells as a copy of another cell's form.
    let copies: HashMap<u16, u16> = grammar
        .relations
        .iter()
        .filter(|r| r.analogy.is_none() && r.change.is_none())
        .filter_map(|r| Some((r.cell, u16::try_from(r.source()?).ok()?)))
        .collect();
    let paradigms = grammar.paradigms.to_mut();
    inherit(paradigms, &grammar.relations, &views);
    let used = crate::stems::state(
        paradigms,
        &grammar.slots,
        &all_tables,
        &listed_tables,
        &prices,
        &copies,
    );
    grammar.tables = Cow::Owned(
        all_tables
            .into_iter()
            .enumerate()
            .filter(|(i, t)| {
                used.contains(i) || listed_tables.contains(&(t.slot, t.name.to_string()))
            })
            .map(|(_, t)| t)
            .collect(),
    );
    // Paradigms that are others with something added after every pattern
    // (Russian reflexives: `~я`, `~ь` after a vowel) are stated so.
    let paradigms = grammar.paradigms.to_mut();
    let space = flexion::Space {
        slots: &grammar.slots,
        tables: &grammar.tables,
    };
    layers(paradigms, space);
    rooted(paradigms, space, shape);
    unrepeated(paradigms, space);
    trace.mark("stated");
    // What the runtime can't read of the relations goes.
    let unpruned = grammar.relations.to_vec();
    let listed: crate::HashSet<&str> = irregular
        .iter()
        .map(|(k, _, _)| k.as_str())
        .chain(stems.iter().map(|(k, _, _, _)| k.as_str()))
        .collect();
    let read = unread(&grammar, &assigned, &listed);
    rename(grammar.paradigms.to_mut(), &assigned, &listed);
    for r in grammar.relations.to_mut().iter_mut() {
        read.prune(r);
    }
    let stats = Stats {
        irregular_words: listed.len(),
        relation_listed: grammar
            .relations
            .iter()
            .filter_map(|r| r.change.as_ref())
            .map(|c| c.exceptions.len())
            .sum(),
        words: everyone.len(),
        paradigms: grammar.paradigms.len(),
        accent_patterns: grammar.accent.as_ref().map_or(0, |a| a.patterns.len()),
        irregular_forms: irregular.len(),
        listed_stems: stems.len(),
    };
    Ok(Learned {
        grammar,
        feature: found.map(|f| f.0),
        members,
        irregular,
        seen,
        laws,
        stats,
        stability,
        views,
        trace,
        unpruned,
    })
}

/// A word as its table writes it (`ὑποκρῠ́πτω`, where the headword says
/// `ὑποκρύπτω`): its forms carry those marks. `lemma_cell`: its part of
/// speech's.
pub fn spelled(
    orthography: &Orthography<'_>,
    lemma_cell: Option<usize>,
    full: &str,
    cells: &[Vec<String>],
) -> String {
    let headword = orthography.read(full).letters;
    lemma_cell
        .and_then(|c| cells.get(c))
        .and_then(|fs| fs.first())
        .map(|f| orthography.read(f).letters)
        .filter(|t| orthography.key(t) == orthography.key(&headword))
        .unwrap_or(headword)
}

/// For paradigms whose lemma is a non-empty-tail 2-piece pattern sharing outer
/// `(head, tail)` with at least one other paradigm: maps each paradigm index to
/// its competing group index, and lists each group's member paradigm indices.
fn competing_two_piece_groups(paradigms: &[Paradigm<'_>]) -> (Vec<Option<usize>>, Vec<Vec<usize>>) {
    let mut by_outer: HashMap<(&str, &str), Vec<usize>> = HashMap::default();
    for (i, p) in paradigms.iter().enumerate() {
        if let Some(group) = p.two_piece_tail_group() {
            by_outer.entry(group).or_default().push(i);
        }
    }
    let mut groups: Vec<Vec<usize>> = by_outer
        .into_values()
        .filter(|members| members.len() >= 2)
        .collect();
    groups.sort_unstable_by_key(|m| m.first().copied().unwrap_or(usize::MAX));
    let mut group_of = vec![None; paradigms.len()];
    for (g, members) in groups.iter().enumerate() {
        for &i in members {
            if let Some(slot) = group_of.get_mut(i) {
                *slot = Some(g);
            }
        }
    }
    (group_of, groups)
}

/// The words the paradigm choice lists though the paradigm its rules alone
/// give builds every one of their cells as the listed one does (unattested
/// ones too), unlisted: they were listed for nothing. Not where a
/// paradigm's accent classes could tell the two apart, nor a word others
/// inflect as (see [`flexion::Heads`]).
fn untie(grammar: &mut Grammar<'_, u16, u16, u8>, words: &[Word]) {
    if grammar.accent.is_some() {
        return;
    }
    let by_key: HashMap<&str, (&str, Option<flexion::Stress>)> = words
        .iter()
        .map(|w| (w.key.as_str(), (w.letters.as_str(), w.stress)))
        .collect();
    let mut rules = grammar.paradigm.clone();
    rules.exceptions = Cow::Borrowed(&[]);
    let listed = grammar.paradigm.exceptions.as_ref();
    let mut counts: HashMap<&str, usize> = HashMap::default();
    for (anchored, _) in listed {
        *counts.entry(anchored).or_default() += 1;
    }
    let g = &*grammar;
    let (group_of, groups) = competing_two_piece_groups(&g.paradigms);
    let tied: Vec<bool> = crate::par::map(listed, |(anchored, p)| {
        let key = anchored.trim_start_matches(flexion::WORD_END);
        // A word listed with one paradigm only (homographs list more), and
        // not one others inflect as (their last part: it must stay listed).
        if counts.get(anchored.as_ref()).is_some_and(|&n| n > 1) || g.heads.inflects(key) {
            return false;
        }
        let Some(&(word, stress)) = by_key.get(key) else {
            return false;
        };
        // Nor one the runtime would inflect as its last part once unlisted:
        // its rules' paradigm wouldn't be asked.
        if g.head_unlisted(key, word).is_some() {
            return false;
        }
        let stress_tag = flexion::stress_tag(&g.orthography, word, stress);
        let min_spans: std::cell::RefCell<Vec<Option<Option<usize>>>> =
            std::cell::RefCell::new(vec![None; groups.len()]);
        let pred = |s: &str| {
            rules
                .read_cued_stressed(anchored, g.orthography.vowels, s, g.smoothing, |q| {
                    let idx = usize::from(q);
                    let Some(grp) = group_of.get(idx).copied().flatten() else {
                        return true;
                    };
                    let Some(par) = g.paradigms.get(idx) else {
                        return false;
                    };
                    let Some(stems) = par.stems(&g.orthography, word) else {
                        return false;
                    };
                    let Some(span) = par.two_piece_tail_span(&stems) else {
                        return true;
                    };
                    if span == 0 {
                        return true;
                    }
                    // The shortest of the group's, this paradigm's among them.
                    let shortest = || {
                        let span_of = |&i: &usize| {
                            let other = g.paradigms.get(i)?;
                            other.two_piece_tail_span(&other.stems(&g.orthography, word)?)
                        };
                        groups
                            .get(grp)
                            .into_iter()
                            .flatten()
                            .filter_map(span_of)
                            .min()
                    };
                    let min = match min_spans.borrow_mut().get_mut(grp) {
                        Some(slot) => *slot.get_or_insert_with(shortest),
                        None => shortest(),
                    };
                    min == Some(span)
                })
                .first()
                .map(|r| r.value)
        };
        let matches_p = |q: u16| {
            q == *p || g.built_as(word, usize::from(q)) == g.built_as(word, usize::from(*p))
        };
        let stressed = pred(&stress_tag);
        let plain = if stress_tag.is_empty() {
            stressed
        } else {
            pred("")
        };
        match (stressed, plain) {
            (Some(qs), Some(qp)) => (qs != *p || qp != *p) && matches_p(qs) && matches_p(qp),
            _ => false,
        }
    });
    let mut keep = tied.into_iter().map(|t| !t);
    grammar
        .paradigm
        .exceptions
        .to_mut()
        .retain(|_| keep.next().unwrap_or(true));
}

/// What the runtime reads of the relations, per relation (by its cell) whose
/// changes something reads: the exception keys it can look up.
/// A relation's changes are read where a paradigm derives its cell (for
/// any word of it), or where it tells listed words' forms (only theirs:
/// see [`Grammar::listed_sources`]); a relation by analogy reads another's
/// (see [`Grammar::changing`]).
#[derive(Debug, Default)]
pub struct Read {
    read: HashMap<u16, crate::HashSet<String>>,
}

impl Read {
    /// `r` with what nothing reads of it gone: its changes and rules, if
    /// nothing reads them; else the exceptions no reader looks up. The
    /// relation itself stays (that a cell has one is read).
    pub fn prune(&self, r: &mut Relation<'_>) {
        match self.read.get(&r.cell) {
            None => {
                r.changes = Cow::Owned(Vec::new());
                r.change = None;
            }
            Some(keys) => {
                if let Some(change) = r.change.as_mut() {
                    change
                        .exceptions
                        .to_mut()
                        .retain(|(word, _)| keys.contains(word.as_ref()));
                }
            }
        }
    }
}

/// What the runtime can read of `grammar`'s relations (see [`Read`]): for a
/// relation some paradigms derive the cell of, the keys the words assigned
/// to them (`assigned`) read; for one that tells listed words (`listed`,
/// their keys), the letters they read.
fn unread(
    grammar: &Grammar<'_, u16, u16, u8>,
    assigned: &[(&Word, u16)],
    listed: &crate::HashSet<&str>,
) -> Read {
    let space = grammar.space();
    let mut read = Read::default();
    for r in grammar.relations.iter() {
        let c = usize::from(r.cell);
        let deriving: Vec<u16> = (0..grammar.paradigms.len())
            .filter(|&p| {
                grammar
                    .paradigms
                    .get(p)
                    .is_some_and(|q| q.pattern_in(&grammar.paradigms, space, c).is_none())
            })
            .filter_map(|p| u16::try_from(p).ok())
            .collect();
        if deriving.is_empty() {
            continue;
        }
        // The keys the deriving paradigms' words read (their source forms).
        // A word of another paradigm reading this one second may read a key
        // that went: its first answer stays (checked by `try`), a later one
        // may move.
        let owner = grammar.changing(r).cell;
        let keys = read.read.entry(owner).or_default();
        for &(w, _) in assigned.iter().filter(|(_, p)| deriving.contains(p)) {
            for &from in r.from.iter() {
                if let Some(f) = first_form(w, usize::from(from)) {
                    keys.insert(f.to_string());
                }
            }
        }
    }
    for key in listed {
        for (owner, source) in grammar.listed_sources(key) {
            let Ok(owner) = u16::try_from(owner) else {
                continue;
            };
            read.read.entry(owner).or_default().insert(source);
        }
    }
    read
}

/// The share of a paradigm's cells another's patterns with an affix added
/// must give, for it to be stated as that one with the affix (see
/// [`layers`]).
const LAYERED: f64 = 0.75;

/// Each paradigm whose patterns are, in at least [`LAYERED`] of its cells,
/// another's with the same thing added after each (or one of two things,
/// by the letter that pattern ends in: Russian reflexives add `~я`, `~ь`
/// after a vowel), stated as like that one with it (a [`flexion::Affix`]),
/// writing only the cells it doesn't give. Every pattern stays as it was.
fn layers(paradigms: &mut [Paradigm<'_>], space: flexion::Space<'_, '_>) {
    let cells = |p: &Paradigm<'_>, family: &[Paradigm<'_>]| -> Vec<Option<String>> {
        (0..p.table.split('\t').count().saturating_sub(1))
            .map(|c| p.pattern_in(family, space, c).map(Cow::into_owned))
            .collect()
    };
    for child in 0..paradigms.len() {
        let family = paradigms.to_vec();
        let Some(me) = family.get(child) else {
            continue;
        };
        if me.reads.is_some() || me.affix.is_some() {
            continue;
        }
        let mine = cells(me, &family);
        let ancestors = |mut q: usize| {
            let mut line = vec![q];
            while let Some(up) = family.get(q).and_then(|p| p.parent) {
                q = usize::from(up);
                if line.contains(&q) {
                    break;
                }
                line.push(q);
            }
            line
        };
        let mut best: Option<(usize, usize, flexion::Affix<'static>)> = None;
        for (q, them) in family.iter().enumerate() {
            let Some(added) = me.lemma.strip_prefix(them.lemma.as_ref()) else {
                continue;
            };
            if q == child
                || added.is_empty()
                || them.affix.is_some()
                || ancestors(q).contains(&child)
            {
                continue;
            }
            let theirs = cells(them, &family);
            // Per alternative of each cell: the letter their pattern ends in
            // and what mine adds.
            let mut seen: Vec<(char, String)> = Vec::new();
            for (m, t) in mine.iter().zip(&theirs) {
                let (Some(m), Some(t)) = (m, t) else { continue };
                let (ms, ts): (Vec<&str>, Vec<&str>) =
                    (m.split('|').collect(), t.split('|').collect());
                if ms.len() != ts.len() {
                    continue;
                }
                for (m, t) in ms.iter().zip(&ts) {
                    if let (Some(end), Some(more)) = (t.chars().next_back(), m.strip_prefix(t)) {
                        seen.push((end, more.to_string()));
                    }
                }
            }
            let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
            for (_, more) in &seen {
                *counts.entry(more.as_str()).or_default() += 1;
            }
            let mut by: Vec<(&str, usize)> = counts.into_iter().collect();
            by.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            // The letters each of the two commonest follows; the one after
            // fewer letters is said by them (`~ь` after a vowel).
            let after = |more: &str| -> Vec<char> {
                let mut letters: Vec<char> = seen
                    .iter()
                    .filter(|(_, m)| m == more)
                    .map(|(end, _)| *end)
                    .collect();
                letters.sort_unstable();
                letters.dedup();
                letters
            };
            let (pattern, other, letters) = match (by.first(), by.get(1)) {
                (Some(&(a, _)), Some(&(b, _))) if after(b).len() <= after(a).len() => {
                    (a, b, after(b))
                }
                (Some(&(a, _)), Some(&(b, _))) => (b, a, after(a)),
                (Some(&(a, _)), None) => (a, a, Vec::new()),
                (None, _) => continue,
            };
            let affix = flexion::Affix {
                pattern: Cow::Owned(pattern.to_string()),
                other: Cow::Owned(other.to_string()),
                letters: Cow::Owned(letters.into_iter().collect()),
            };
            // The lemma too is theirs with the affix.
            if affix.after(&them.lemma) != me.lemma {
                continue;
            }
            let given = mine
                .iter()
                .zip(&theirs)
                .filter(|(m, t)| match (m, t) {
                    (Some(m), Some(t)) => affix.after(t) == *m,
                    (None, None) => true,
                    _ => false,
                })
                .count();
            if best.as_ref().is_none_or(|b| given > b.1) {
                best = Some((q, given, affix));
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let Some((q, _, affix)) = best.filter(|b| b.1 as f64 >= LAYERED * mine.len() as f64) else {
            continue;
        };
        let theirs = family.get(q).map(|p| cells(p, &family)).unwrap_or_default();
        let table: String = mine
            .iter()
            .zip(&theirs)
            .map(|(m, t)| {
                let given = match (m, t) {
                    (Some(m), Some(t)) => affix.after(t) == *m,
                    (None, None) => true,
                    _ => false,
                };
                let cell = match m {
                    _ if given => "",
                    Some(m) => m.as_str(),
                    None => DERIVED,
                };
                format!("{cell}\t")
            })
            .collect();
        let old = paradigms.get(child).cloned();
        let slots = me.stems.split('\t').count().saturating_sub(1);
        if let Some(p) = paradigms.get_mut(child) {
            p.parent = u16::try_from(q).ok();
            p.table = Cow::Owned(table);
            p.stems = Cow::Owned("\t".repeat(slots));
            p.affix = Some(affix);
        }
        // Every pattern as it was, else as it was.
        let family = paradigms.to_vec();
        let same = family.get(child).is_some_and(|p| cells(p, &family) == mine);
        if let (false, Some(old), Some(p)) = (same, old, paradigms.get_mut(child)) {
            *p = old;
        }
    }
}

/// How a word written in parts (by a hyphen or a space, whichever comes
/// first) inflects, keyed by its first part and what joins it: only the
/// first when the parts are words apart and every form keeps the rest,
/// after it or before it (`pyytää anteeksi`, `en pyydä anteeksi`, `anteeksi
/// pyytävä`); only the last when every form keeps the first, wherever a
/// phrase puts it (`keski-ikäistyä`, `en ole keski-ikäistynyt`); else each
/// part. A hyphened word whose first part alone changes (French
/// `arcs-en-ciel`) is each part's: as the first part's, it would pull the
/// many whose first part never changes (`coupe-coupes`, measured −0.12 on
/// French nouns). `None` for a word of one part.
fn compound(w: &Word) -> Option<(String, Compound)> {
    let (joiner, first, rest) = parts(w)?;
    let (first_key, _) = w.key.split_once(joiner)?;
    let (tail, head, front) = (
        format!("{joiner}{rest}"),
        format!("{rest}{joiner}"),
        format!("{first}{joiner}"),
    );
    let forms = || {
        w.cells
            .iter()
            .filter_map(|fs| Some(fs.first()?.letters.as_str()))
    };
    let kept = |f: &str| f.ends_with(&tail) || f.starts_with(&head);
    let how = if joiner == ' ' && forms().all(kept) && forms().any(|f| f != w.letters) {
        Compound::First
    } else if forms().all(|f| f.contains(&front)) {
        Compound::Last
    } else {
        Compound::Each
    };
    // Keyed with what joins the parts: words joined by a space and by a
    // hyphen choose apart (French `pommes de terre`, `coupe-coupe`).
    Some((format!("{first_key}{joiner}"), how))
}

/// Rules choosing how a word written in parts inflects, keyed by its first
/// part plus joiner (`-` or ` `). Each joiner is learned independently with no
/// shared empty root rule, so a space-separated phrase (e.g. reflexive
/// `se regarder`) never leaks `Compound::Each` into hyphenated compounds
/// (`entre-louer`), or vice versa.
fn learn_compounds<'a>(
    compounds: &[(String, Compound)],
    settings: Settings,
) -> Option<flexion::Choice<'a, Compound>> {
    if !compounds.iter().any(|(_, c)| *c != Compound::Last) {
        return None;
    }
    let mut rules: Vec<flexion::Rule<'a, Compound>> = Vec::new();
    let mut exceptions: Vec<(Cow<'a, str>, Compound)> = Vec::new();
    for joiner in ['-', ' '] {
        let sub: Vec<(String, Compound)> = compounds
            .iter()
            .filter_map(|(k, c)| Some((k.strip_suffix(joiner)?.to_string(), *c)))
            .collect();
        if !sub.iter().any(|(_, c)| *c != Compound::Last) {
            let count = u32::try_from(sub.len().max(1)).unwrap_or(u32::MAX);
            rules.push(flexion::Rule {
                ending: Cow::Owned(joiner.to_string()),
                counts: Cow::Owned(vec![(Compound::Last, count)]),
                regular: false,
            });
            continue;
        }
        let part = choose::learn(&sub, settings, |_, _| true);
        for r in part.rules.into_owned() {
            let mut ending = r.ending.into_owned();
            ending.push(joiner);
            rules.push(flexion::Rule {
                ending: Cow::Owned(ending),
                counts: r.counts,
                regular: r.regular,
            });
        }
        for (w, l) in part.exceptions.into_owned() {
            let mut word = w.into_owned();
            word.push(joiner);
            exceptions.push((Cow::Owned(word), l));
        }
    }
    rules.sort_by(|a, b| flexion::by_ending(&a.ending, &b.ending));
    exceptions.sort();
    Some(flexion::Choice {
        side: flexion::Side::End,
        rules: Cow::Owned(rules),
        exceptions: Cow::Owned(exceptions),
        cues: Cow::Borrowed(&[]),
    })
}

/// Where words that inflect their first part keep the rest, per cell (see
/// [`flexion::Grammar::kept`]): before it where most of them do. Empty when
/// none does.
fn kept_rest(words: &[Word], cells: usize) -> Vec<flexion::Placement> {
    let mut before = vec![(0usize, 0usize); cells];
    for w in words {
        let Some((_, Compound::First)) = compound(w) else {
            continue;
        };
        let Some((joiner, _, rest)) = parts(w) else {
            continue;
        };
        let head = format!("{rest}{joiner}");
        for (counts, f) in before.iter_mut().zip(&w.cells) {
            if let Some(f) = f.first() {
                counts.0 += usize::from(f.letters.starts_with(&head));
                counts.1 += 1;
            }
        }
    }
    if before.iter().all(|&(b, n)| 2 * b <= n) {
        return Vec::new();
    }
    before
        .into_iter()
        .map(|(b, n)| match 2 * b > n {
            true => flexion::Placement::Before,
            false => flexion::Placement::After,
        })
        .collect()
}

/// A word written in parts: what joins them (a hyphen or a space, whichever
/// comes first), its first part, and the rest.
fn parts(w: &Word) -> Option<(char, &str, &str)> {
    let (_, joiner) = ['-', ' ']
        .into_iter()
        .filter_map(|j| Some((w.letters.find(j)?, j)))
        .min()?;
    let (first, rest) = w.letters.split_once(joiner)?;
    Some((joiner, first, rest))
}

/// Each paradigm that builds nothing in the cell every other is told from
/// (none of its words has it: Sanskrit `चतुर्`, plural only) writes there
/// the pattern of its nearest cell that it builds (fewest features apart),
/// as a cell no pair of cells tells takes the nearest one's form: every word
/// has every form.
fn rooted(paradigms: &mut [Paradigm<'_>], space: flexion::Space<'_, '_>, shape: &Shape) {
    let root = shape.lemma_cell.unwrap_or(0);
    let at = |c: usize| shape.coordinates.get(c).map_or(&[][..], Vec::as_slice);
    let apart = |c: usize| {
        let (a, b) = (at(root), at(c));
        (0..a.len().max(b.len()))
            .filter(|&k| a.get(k) != b.get(k))
            .count()
    };
    for i in 0..paradigms.len() {
        let Some(par) = paradigms.get(i) else {
            continue;
        };
        if par.pattern_in(paradigms, space, root).is_some() {
            continue;
        }
        let nearest = (0..shape.cells)
            .filter(|&c| c != root)
            .filter_map(|c| Some((apart(c), c, par.pattern_in(paradigms, space, c)?)))
            .min_by_key(|(n, c, _)| (*n, *c))
            .map(|(_, _, p)| p.into_owned());
        let Some(pattern) = nearest else {
            continue;
        };
        let table: String = par
            .table
            .split('\t')
            .take(shape.cells)
            .enumerate()
            .map(|(c, field)| {
                if c == root {
                    format!("{pattern}\t")
                } else {
                    format!("{field}\t")
                }
            })
            .collect();
        if let Some(p) = paradigms.get_mut(i) {
            p.table = Cow::Owned(table);
        }
    }
}

/// Each paradigm's cells that write what it would take anyway (from its
/// stem slots, else its parent, else, like no other, derived: Greek
/// `ποιεω`'s derived `subj_pass_3` as `μελλω`'s) left to take it: the same
/// patterns, stated once.
fn unrepeated(paradigms: &mut [Paradigm<'_>], space: flexion::Space<'_, '_>) {
    for i in 0..paradigms.len() {
        let Some(par) = paradigms.get(i).filter(|p| p.affix.is_none()) else {
            continue;
        };
        let up = par.parent.and_then(|q| paradigms.get(usize::from(q)));
        let cells = par.table.split('\t').count().saturating_sub(1);
        let taken = |c: usize| {
            par.stated(space, c).or_else(|| {
                up.and_then(|u| u.pattern_in(paradigms, space, par.read(c)))
                    .map(Cow::into_owned)
            })
        };
        let table: String = (0..cells)
            .map(|c| {
                let mine = match par.own(c) {
                    None => return "\t".to_string(),
                    Some(flexion::Form::Derived) => None,
                    Some(flexion::Form::Pattern(p)) => Some(p.to_string()),
                };
                match (mine == taken(c), par.table.split('\t').nth(c)) {
                    (true, _) | (_, None) => "\t".to_string(),
                    (false, Some(field)) => format!("{field}\t"),
                }
            })
            .collect();
        if let Some(p) = paradigms.get_mut(i) {
            p.table = Cow::Owned(table);
        }
    }
}

/// A view: a cell order in which each cell reads another of the same
/// part of speech (one feature's value read as another's, `act_as_pass`),
/// named after the value names it swaps.
pub type View = (String, Vec<u16>);

/// The views one value of one of the cells' features read as another make
/// (see [`View`]): each cell with the first value reads the cell like it
/// but for that value.
fn views(shape: &Shape) -> Vec<View> {
    let at = |c: usize| shape.coordinates.get(c).map_or(&[][..], Vec::as_slice);
    let dims = shape.coordinates.iter().map(Vec::len).max().unwrap_or(0);
    let mut out: Vec<View> = Vec::new();
    for k in 0..dims {
        let mut values: Vec<u16> = (0..shape.cells)
            .filter_map(|c| at(c).get(k).copied())
            .filter(|&v| v != u16::MAX)
            .collect();
        values.sort_unstable();
        values.dedup();
        for &a in &values {
            for &b in values.iter().filter(|&&b| b != a) {
                let map: Vec<u16> = (0..shape.cells)
                    .map(|c| {
                        let mut target = at(c).to_vec();
                        if target.get(k) != Some(&a) {
                            return c;
                        }
                        if let Some(slot) = target.get_mut(k) {
                            *slot = b;
                        }
                        (0..shape.cells)
                            .find(|&d| at(d) == target.as_slice())
                            .unwrap_or(c)
                    })
                    .filter_map(|c| u16::try_from(c).ok())
                    .collect();
                // Named by the name parts the first cell it moves changes.
                let Some((from, to)) = map
                    .iter()
                    .enumerate()
                    .find(|&(c, &d)| usize::from(d) != c)
                    .and_then(|(c, &d)| {
                        Some((shape.names.get(c)?, shape.names.get(usize::from(d))?))
                    })
                else {
                    continue;
                };
                let parts = |n: &str| n.split('_').map(str::to_string).collect::<Vec<_>>();
                let (x, y) = (parts(from), parts(to));
                let name = x
                    .iter()
                    .zip(&y)
                    .find(|(p, q)| p != q)
                    .map_or_else(String::new, |(p, q)| format!("{p}_as_{q}"));
                if !name.is_empty() && !out.iter().any(|v| v.1 == map) {
                    out.push((name, map));
                }
            }
        }
    }
    out
}

/// Each paradigm made like the earlier paradigm (with as many stem pieces)
/// it shares the most cells with, read as it is or through a view (see
/// [`View`]), if that is at least half of its own: it then writes only the
/// cells that differ. Cells that are a copy of another (by a relation) are
/// derived.
fn inherit(paradigms: &mut [Paradigm<'_>], relations: &[Relation<'_>], views: &[View]) {
    let copied: Vec<(usize, usize, bool)> = relations
        .iter()
        .filter(|r| r.analogy.is_none() && r.changes.iter().all(|(old, new)| old == new))
        .filter_map(|r| Some((usize::from(r.cell), r.source()?, r.change.is_none())))
        .collect();
    let cells: Vec<Vec<String>> = paradigms
        .iter()
        .map(|p| {
            let written: Vec<&str> = p.table.split('\t').collect();
            // A copy with no changes copies every form; one read off a
            // change, the usual one only.
            let copy = |c: usize, m: &str| {
                let from = |&(cell, from, all): &(usize, usize, bool)| {
                    cell == c && written.get(from) == Some(&m) && (all || !m.contains('|'))
                };
                m != DERIVED && copied.iter().any(from)
            };
            let cells = written.iter().enumerate();
            cells
                .map(|(c, &m)| if copy(c, m) { DERIVED } else { m }.to_string())
                .collect()
        })
        .collect();
    let pieces: Vec<usize> = paradigms
        .iter()
        .map(|p| pattern::pieces(&p.lemma))
        .collect();
    for (i, paradigm) in paradigms.iter_mut().enumerate() {
        let (Some(mine), Some(&my_pieces)) = (cells.get(i), pieces.get(i)) else {
            continue;
        };
        // The parent's cell `c` reads, through view `v`.
        let read = |v: Option<usize>, c: usize| {
            v.and_then(|v| views.get(v)?.1.get(c))
                .map_or(c, |&d| usize::from(d))
        };
        // A derived cell is told from its own source: read through a view,
        // it is no other cell's.
        let like = |theirs: &[String], v: Option<usize>, c: usize, m: &String| {
            theirs.get(read(v, c)) == Some(m) && (v.is_none() || m != DERIVED)
        };
        let shared = |j: usize, v: Option<usize>| {
            cells.get(j).map_or(0, |theirs| {
                mine.iter()
                    .enumerate()
                    .filter(|&(c, a)| !a.is_empty() && like(theirs, v, c, a))
                    .count()
            })
        };
        let filled = mine.iter().filter(|c| !c.is_empty()).count();
        let ways = std::iter::once(None).chain((0..views.len()).map(Some));
        let parent = (0..i)
            .filter(|&j| pieces.get(j) == Some(&my_pieces))
            .flat_map(|j| ways.clone().map(move |v| (j, v)))
            .map(|(j, v)| (shared(j, v), v.is_none(), std::cmp::Reverse(j), v))
            .max_by_key(|&(n, plain, j, _)| (n, plain, j))
            .filter(|&(n, ..)| n > 0 && 2 * n >= filled)
            .map(|(_, _, std::cmp::Reverse(j), v)| (j, v));
        let view = parent.and_then(|(_, v)| v);
        let theirs = parent.and_then(|(j, _)| cells.get(j));
        // A cell like the parent's isn't written; like no other, nor are
        // its derived cells.
        let table: String = mine
            .iter()
            .enumerate()
            .take(mine.len().saturating_sub(1))
            .map(|(c, m)| match theirs {
                Some(t) if like(t, view, c, m) => "\t".to_string(),
                None if m == DERIVED => "\t".to_string(),
                _ => format!("{m}\t"),
            })
            .collect();
        paradigm.parent = parent.and_then(|(j, _)| u16::try_from(j).ok());
        paradigm.reads = view
            .and_then(|v| views.get(v))
            .map(|v| Cow::Owned(v.1.clone()));
        paradigm.table = Cow::Owned(table);
    }
}

/// The letters of a word's usual form in cell `c`.
fn first_form(w: &Word, c: usize) -> Option<&str> {
    w.cells
        .get(c)
        .and_then(|fs| fs.first())
        .map(|f| f.letters.as_str())
}

/// The shortest and longest prefix, in letters.
const PREFIX_LETTERS: std::ops::RangeInclusive<usize> = 2..=12;

/// What [`prefixes`] learns.
type Prefixed<'a> = (Option<flexion::Prefixes<'a>>, Vec<(String, Word)>);

/// Prefixes words inflect behind, and the words made of one with their
/// bases: `(word's key, base)`. Only where words separate prefixes, or
/// keep them in front otherwise than written before the rest's forms (the
/// augment after a Greek preverb); elsewhere a prefix kept in front is no
/// more than the start of a word.
///
/// A word separates a prefix when a form of it puts the prefix after the
/// rest, as a word of its own, the rest without it (`räuchre aus`; not
/// Latin `sitītus sit`, `sitiō`'s perfect subjunctive, whose auxiliary
/// only spells the word's start). It keeps one in front when
/// every form begins with it and the rest is a word whose forms, with what
/// the cell's inseparable prefixes take off (the participle's `ge`), are the
/// rest of its forms (`verhindern`, `hindern`); the cells' drops are learned
/// from such pairs. A word's base has its forms without the prefix (and with
/// what was taken off put back). Counts a prefix can't hold (see
/// [`prefix_counts`]) are an error.
fn prefixes<'a>(orthography: &Orthography<'_>, words: &[Word]) -> Result<Prefixed<'a>, String> {
    use flexion::Separation;
    use unicode_normalization::UnicodeNormalization;
    // Strip word-initial-only marks only from the leading word so later words
    // in a multi-word form (`ἠγμενος ἦν`) keep their legal initial marks.
    let strip_initial = |s: &str| -> String {
        if orthography.initial.is_empty() {
            return s.to_string();
        }
        let end = s
            .find(|c: char| {
                !c.is_alphabetic() && !unicode_normalization::char::is_combining_mark(c)
            })
            .unwrap_or(s.len());
        let (lead, rest) = s.split_at(end);
        lead.nfd()
            .filter(|m| !orthography.initial.contains(*m))
            .nfc()
            .chain(rest.chars())
            .collect()
    };
    let cells = words.first().map_or(0, |w| w.cells.len());
    let form = first_form;
    let by_key: HashMap<&str, &Word> = words.iter().map(|w| (w.key.as_str(), w)).collect();
    // Separable: a form with the prefix after the rest.
    let mut separable: HashMap<&str, &str> = HashMap::default();
    for w in words {
        let prefix = w.cells.iter().filter_map(|fs| fs.first()).find_map(|f| {
            let (head, tail) = f.letters.rsplit_once(' ')?;
            (!tail.is_empty()
                && w.letters.starts_with(tail)
                && w.letters.len() > tail.len()
                && !head.starts_with(tail))
            .then_some(tail)
        });
        if let Some(p) = prefix {
            separable.insert(w.key.as_str(), p);
        }
    }
    let unseparated = || {
        words
            .iter()
            .filter(|w| !separable.contains_key(w.key.as_str()))
    };
    let strip_folded = |s: &str, target: &str| -> Option<usize> {
        let mut si = s.char_indices();
        let mut ti = target.chars();
        loop {
            match ti.next() {
                None => return Some(si.next().map_or(s.len(), |(i, _)| i)),
                Some(tc) => {
                    let (_, sc) = si.next()?;
                    if orthography.fold(sc) != orthography.fold(tc) {
                        return None;
                    }
                }
            }
        }
    };
    // Words made of a prefix and a word of the dictionary.
    let mut pairs: Vec<(&Word, &str, &str, &Word)> = Vec::new();
    for w in unseparated() {
        for (p, pk, rest) in PREFIX_LETTERS.filter_map(|n| split(w, n)) {
            if let Some(&base) = by_key.get(rest) {
                pairs.push((w, p, pk, base));
            }
        }
    }
    // What an inseparable prefix takes off each cell (the participle's
    // `ge`).
    let mut drops: Vec<BTreeMap<String, u32>> = vec![BTreeMap::new(); cells];
    for (w, p, _, base) in &pairs {
        for (c, votes) in drops.iter_mut().enumerate() {
            let (Some(mine), Some(theirs)) = (form(w, c), form(base, c)) else {
                continue;
            };
            if let Some(dropped) = mine
                .strip_prefix(p)
                .and_then(|tail| theirs.strip_suffix(tail))
            {
                *votes.entry(dropped.to_string()).or_default() += 1;
            }
        }
    }
    let drops: Vec<String> = drops
        .iter()
        .map(|v| v.iter().max_by_key(|e| *e.1).map(|e| e.0.clone()))
        .map(Option::unwrap_or_default)
        .collect();
    let drop = |c: usize| drops.get(c).map_or("", String::as_str);

    // Pair-based discovery of augmenting prefixes, junctions, and proven
    // counts against a lookup map of known bases `known`. Pass 1 uses the
    // dictionary's own lemmas; when syllabic augment is present, Pass 2
    // re-runs against dictionary lemmas plus peeled sibling bases so rare
    // preverbs (`υπερ`, `αφ`, `εφ`, `καθ`, `αντ`, `εγ`, `συλ`, `συσ`) can
    // match sibling stems and restore known prefix junctions.
    struct Discovered<'a> {
        has_syllabic: bool,
        augmenting: std::collections::BTreeSet<String>,
        assim_counted: std::collections::BTreeSet<String>,
        junctions: Vec<(Cow<'a, str>, Cow<'a, str>, Cow<'a, str>)>,
        counted: std::collections::BTreeSet<String>,
        before_vowel: std::collections::BTreeSet<String>,
    }
    let mut separated: BTreeMap<String, usize> = BTreeMap::new();
    for &p in separable.values() {
        *separated.entry(p.to_string()).or_default() += 1;
    }
    let separates = separated.values().any(|&n| n >= MIN_WORDS as usize);

    let word_keeps = |w: &Word,
                      p: &str,
                      pk: &str,
                      rest: &str,
                      known: &HashMap<String, Word>,
                      joining: &flexion::Prefixes<'_>,
                      is_aug: bool,
                      check_assim_consonant: bool|
     -> bool {
        let base = known.get(rest).filter(|b| b.key != w.key);
        let mine: Vec<(usize, &str)> = (0..cells).filter_map(|c| Some((c, form(w, c)?))).collect();
        let rest_first = rest.chars().next();
        let p_first = p.chars().next().map(|c| orthography.fold(c));
        let mut ext_aug_contradicts = 0usize;
        let mut non_p_unjoined = 0usize;
        let kept = mine.iter().filter(|&&(c, mine)| {
            let starts_like_p = mine.chars().next().map(|ch| orthography.fold(ch)) == p_first;
            let Some(unjoined) = joining.unjoin_in(orthography, pk, p, mine).and_then(|r| {
                (drop(c).is_empty() || !r.starts_with(drop(c))).then(|| format!("{}{r}", drop(c)))
            }) else {
                if !starts_like_p {
                    ext_aug_contradicts += 1;
                }
                return false;
            };
            if !starts_like_p {
                non_p_unjoined += 1;
            }
            if check_assim_consonant
                && let Some(rc) = rest_first
                && !orthography.is_vowel(rc)
                && let Some(u0) = unjoined.chars().next()
                && orthography.is_vowel(u0)
                && joining
                    .junctions
                    .iter()
                    .any(|(jpk, jh, _)| jpk.as_ref() == pk && jh.starts_with(u0))
                && unjoined
                    .chars()
                    .nth(1)
                    .is_some_and(|u1| orthography.fold(u1) != rc)
            {
                return false;
            }
            base.and_then(|b| form(b, c)).is_none_or(|theirs| {
                let t = theirs.strip_prefix(drop(c)).unwrap_or(theirs);
                let built = orthography.initial_only(&joining.join(pk, p, t).0);
                orthography.key(&built) == orthography.key(mine)
                    || orthography.key(theirs) == orthography.key(&unjoined)
            })
        });
        let (kept, seen) = (kept.count(), mine.len());
        if ext_aug_contradicts > 0 && non_p_unjoined == 0 && base.is_none() {
            return false;
        }
        seen > 0
            && if is_aug {
                5 * kept >= 4 * seen
            } else {
                kept == seen
            }
    };

    let discover = |known: &HashMap<String, Word>,
                    extra_counted: &std::collections::BTreeSet<String>,
                    extra_junctions: &[(Cow<'a, str>, Cow<'a, str>, Cow<'a, str>)],
                    allow_allomorphs: bool|
     -> Discovered<'a> {
        type MetEntry<'b> = (
            crate::HashSet<&'b str>,
            BTreeMap<&'b str, crate::HashSet<&'b str>>,
        );
        let mut met: BTreeMap<(String, char), BTreeMap<String, MetEntry<'_>>> = BTreeMap::new();
        let mut syllabic_aug: BTreeMap<String, crate::HashSet<String>> = BTreeMap::new();
        let mut syllabic_heads: BTreeMap<char, crate::HashSet<String>> = BTreeMap::new();
        let mut temporal_aug: BTreeMap<String, crate::HashSet<String>> = BTreeMap::new();
        for w in unseparated() {
            for (p, pk, rest) in PREFIX_LETTERS.filter_map(|n| split(w, n)) {
                let Some(base) = known.get(rest) else {
                    continue;
                };
                if base.key == w.key {
                    continue;
                }
                for c in 0..cells {
                    let (Some(mine), Some(theirs)) = (form(w, c), form(base, c)) else {
                        continue;
                    };
                    let theirs = theirs.strip_prefix(drop(c)).unwrap_or(theirs);
                    let Some(head) = theirs.chars().next() else {
                        continue;
                    };
                    let tail = theirs.get(head.len_utf8()..).unwrap_or("");
                    let tail_inner = strip_initial(tail);
                    let Some(joined) = mine.strip_suffix(tail_inner.as_str()) else {
                        continue;
                    };
                    let mut base_chars = base.letters.chars();
                    let first_ch = base_chars.next();
                    let second_ch = base_chars.next();
                    let third_ch = base_chars.next();
                    let first = first_ch.map(|ch| strip_initial(&ch.to_string()));
                    let second = second_ch.map(|ch| strip_initial(&ch.to_string()));
                    let third = third_ch.map(|ch| strip_initial(&ch.to_string()));
                    let plain_head = strip_initial(&head.to_string());
                    let tail_first = tail_inner.chars().next().map(|ch| ch.to_string());
                    let diphthong_mut = first_ch.is_some_and(|c| orthography.is_vowel(c))
                        && second_ch.is_some_and(|c| orthography.is_vowel(c))
                        && orthography.is_vowel(head)
                        && third.is_some()
                        && tail_first == third
                        && tail_inner.chars().count() >= 2;
                    let syllabic =
                        first.as_deref() != Some(plain_head.as_str()) && tail_first == first;
                    let temporal = first.as_deref() != Some(plain_head.as_str())
                        && ((second.is_some()
                            && tail_first == second
                            && tail_inner.chars().count() >= 2)
                            || diphthong_mut);
                    if joined
                        .chars()
                        .next()
                        .zip(p.chars().next())
                        .is_some_and(|(a, b)| orthography.fold(a) == orthography.fold(b))
                    {
                        if syllabic {
                            syllabic_aug
                                .entry(pk.to_string())
                                .or_default()
                                .insert(w.key.clone());
                            if orthography.is_vowel(head) {
                                syllabic_heads
                                    .entry(head)
                                    .or_default()
                                    .insert(w.key.clone());
                            }
                        } else if temporal {
                            temporal_aug
                                .entry(pk.to_string())
                                .or_default()
                                .insert(w.key.clone());
                        }
                    }
                    let plain_join = if syllabic {
                        format!("{p}{head}")
                    } else {
                        orthography.initial_only(&format!("{p}{head}"))
                    };
                    if joined != plain_join {
                        let by = met.entry((pk.to_string(), head)).or_default();
                        let entry = by.entry(orthography.key(joined)).or_default();
                        entry.0.insert(&w.key);
                        entry.1.entry(joined).or_default().insert(&w.key);
                    }
                }
            }
        }
        let has_syllabic = syllabic_aug.values().any(|w| w.len() >= MIN_WORDS as usize);
        let mut augmented = syllabic_aug;
        if has_syllabic {
            for (pk, ws) in temporal_aug {
                augmented.entry(pk).or_default().extend(ws);
            }
        }
        // Pass 2: discover assimilated consonant-final allomorphs of already-
        // proven augmenting prefixes (`συν + ἐ → σῠνε` restored by `συσ`,
        // `συλ`, `συρ`, `συ`; `ξυν → ξυσ`; `εν → εγ`, `ελ`) directly from
        // training words whose augmented forms restore the known junction
        // before the same consonant-initial stem.
        let mut assim_junctions: BTreeMap<(String, String), String> = BTreeMap::new();
        let mut assim_counted: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        if allow_allomorphs && has_syllabic {
            // Collect Pass-1 syllabic-augment junctions `(parent_pk, head, joined)`
            // whose `parent_pk` ends in a consonant (so consonant assimilation
            // or drop applies).
            let parent_juncs: Vec<(&str, &str, &str)> = extra_junctions
                .iter()
                .filter_map(|(pk, head, joined)| {
                    let last = pk.chars().last()?;
                    let h = head.chars().next()?;
                    (!orthography.is_vowel(last) && orthography.is_vowel(h)).then_some((
                        pk.as_ref(),
                        head.as_ref(),
                        joined.as_ref(),
                    ))
                })
                .collect();
            // Per `(pk, head, joined)`: `(distinct_words, distinct_known_base_words)`.
            type VoteSets<'b> = (
                std::collections::BTreeSet<&'b str>,
                std::collections::BTreeSet<&'b str>,
            );
            let mut votes: BTreeMap<(String, String, String), VoteSets<'_>> = BTreeMap::new();
            for w in unseparated() {
                // Skip words already covered by a known Pass-1 prefix with a
                // consonant-initial rest.
                let mine: Vec<&str> = (0..cells).filter_map(|c| form(w, c)).collect();
                if mine.is_empty() {
                    continue;
                }
                for &(parent_pk, head, joined) in &parent_juncs {
                    let parent_chars: Vec<char> = parent_pk.chars().collect();
                    let plen = parent_chars.len();
                    if plen < 2 {
                        continue;
                    }
                    // Candidate lengths: substitution (`plen`) sharing first
                    // `plen - 1` chars, or final-consonant drop (`plen - 1 >= 2`).
                    let mut try_lens = vec![plen];
                    if plen >= 3 {
                        try_lens.push(plen - 1);
                    }
                    for n in try_lens {
                        let Some((p, pk, rest_key)) = split(w, n) else {
                            continue;
                        };
                        if pk == parent_pk || extra_counted.contains(pk) {
                            continue;
                        }
                        let pk_chars: Vec<char> = pk.chars().collect();
                        let shared = pk_chars
                            .iter()
                            .zip(&parent_chars)
                            .take_while(|(a, b)| a == b)
                            .count();
                        if n == plen && shared + 1 != plen {
                            continue;
                        }
                        if n + 1 == plen && shared != n {
                            continue;
                        }
                        let Some(c_init) = rest_key.chars().next() else {
                            continue;
                        };
                        if orthography.is_vowel(c_init) {
                            continue;
                        }
                        // Check internal-augment restoration: at least one form
                        // starts with folded `joined` followed by the same
                        // initial consonant `c_init`, and >= 80% of forms start
                        // with folded `p` or folded `joined`.
                        let mut restored = false;
                        let mut covered = 0usize;
                        for &f in &mine {
                            if let Some(at) = strip_folded(f, joined)
                                && let Some(tail) = f.get(at..)
                                && tail
                                    .chars()
                                    .next()
                                    .is_some_and(|c| orthography.fold(c) == c_init)
                            {
                                restored = true;
                                covered += 1;
                            } else if strip_folded(f, p).is_some() {
                                covered += 1;
                            }
                        }
                        if restored && 5 * covered >= 4 * mine.len() {
                            let entry = votes
                                .entry((pk.to_string(), head.to_string(), joined.to_string()))
                                .or_default();
                            entry.0.insert(w.key.as_str());
                            if known.contains_key(rest_key) {
                                entry.1.insert(w.key.as_str());
                            }
                            augmented
                                .entry(pk.to_string())
                                .or_default()
                                .insert(w.key.clone());
                        }
                    }
                }
            }
            // Group winning `(head, joined)` per assimilated `pk`.
            let mut best_by_pk: BTreeMap<(String, String), (String, usize, usize)> =
                BTreeMap::new();
            for ((pk, head, joined), (tot_ws, kb_ws)) in votes {
                let (tot, kb) = (tot_ws.len(), kb_ws.len());
                let keep = if extra_junctions.iter().any(|(ppk, _, j)| {
                    j.as_ref() == joined && pk.chars().count() == ppk.chars().count()
                }) {
                    // Substitution (`συσ`, `ξυσ`, `συλ`, `εγ`, `ελ`): accept
                    // with >= 2 restoring words or >= 1 with a known sibling base.
                    tot >= 2 || kb >= 1
                } else {
                    // Consonant-drop (`συ`, `ξυ`): require >= 2 restoring words.
                    tot >= 2
                };
                if keep {
                    let key = (pk, head);
                    let replace = best_by_pk
                        .get(&key)
                        .is_none_or(|(_, bt, bkb)| (tot, kb) > (*bt, *bkb));
                    if replace {
                        best_by_pk.insert(key, (joined, tot, kb));
                    }
                }
            }
            for ((pk, head), (joined, _, _)) in best_by_pk {
                assim_counted.insert(pk.clone());
                assim_junctions.insert((pk, head), joined);
            }
        }
        // Pass 2: also detect unseen-base internal syllabic augment for
        // prefixes (e.g. `υπερ` before consonant stems) using the POS's
        // dominant syllabic augment vowel inferred strictly from syllabic pairs.
        let mut unseen_aug_counted: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        if allow_allomorphs
            && has_syllabic
            && let Some((&aug_head, _)) = syllabic_heads
                .iter()
                .max_by_key(|&(&c, ws)| (ws.len(), std::cmp::Reverse(c)))
        {
            let aug_plain = orthography.fold(aug_head);
            // Per candidate `pk` (len 3..=6, not already counted):
            // `(restoring_words, known_base_words)`.
            let mut internal: BTreeMap<String, (usize, usize)> = BTreeMap::new();
            for w in unseparated() {
                let mine: Vec<&str> = (0..cells).filter_map(|c| form(w, c)).collect();
                if mine.is_empty() {
                    continue;
                }
                for n in 3..=6usize {
                    let Some((p, pk, rest_key)) = split(w, n) else {
                        break;
                    };
                    if extra_counted.contains(pk) || assim_counted.contains(pk) {
                        continue;
                    }
                    let Some(c_init) = rest_key.chars().next() else {
                        continue;
                    };
                    if orthography.is_vowel(c_init) {
                        continue;
                    }
                    // Check internal augment `p + aug_plain + c_init...`
                    let mut has_int_aug = false;
                    let mut covered = 0usize;
                    for &f in &mine {
                        if let Some(at) = strip_folded(f, p)
                            && let Some(tail) = f.get(at..)
                        {
                            covered += 1;
                            let mut tc = tail.chars();
                            if tc.next().is_some_and(|c| orthography.fold(c) == aug_plain)
                                && tc.next().is_some_and(|c| orthography.fold(c) == c_init)
                            {
                                has_int_aug = true;
                            }
                        }
                    }
                    if has_int_aug && 5 * covered >= 4 * mine.len() {
                        let e = internal.entry(pk.to_string()).or_default();
                        e.0 += 1;
                        if known.contains_key(rest_key) {
                            e.1 += 1;
                        }
                        augmented
                            .entry(pk.to_string())
                            .or_default()
                            .insert(w.key.clone());
                    }
                }
            }
            for (pk, (tot, kb)) in internal {
                if tot >= MIN_WORDS as usize && kb >= 1 {
                    unseen_aug_counted.insert(pk.clone());
                    // Ensure the breathing-restoring junction exists.
                    if !assim_junctions.contains_key(&(pk.clone(), aug_head.to_string())) {
                        // Prefer the most common surface prefix spelling from words starting with `pk`.
                        let mut surf: BTreeMap<String, usize> = BTreeMap::new();
                        let n = pk.chars().count();
                        for w in unseparated() {
                            if w.key.starts_with(pk.as_str()) {
                                let ps: String = w.letters.chars().take(n).collect();
                                *surf.entry(ps).or_default() += 1;
                            }
                        }
                        if let Some((best_p, _)) = surf
                            .into_iter()
                            .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
                        {
                            assim_junctions
                                .insert((pk, aug_head.to_string()), format!("{best_p}{aug_plain}"));
                        }
                    }
                }
            }
        }
        let augmenting = |pk: &str| {
            augmented
                .get(pk)
                .is_some_and(|w| w.len() >= MIN_WORDS as usize)
                || assim_counted.contains(pk)
                || unseen_aug_counted.contains(pk)
        };
        let mut junc_map: BTreeMap<(String, String), String> = BTreeMap::new();
        for (pk, head, joined) in extra_junctions {
            junc_map.insert((pk.to_string(), head.to_string()), joined.to_string());
        }
        for ((pk, head), joined) in met {
            if !augmenting(&pk) {
                continue;
            }
            let Some((_, (by, surfaces))) = joined.into_iter().max_by_key(|(_, (by, _))| by.len())
            else {
                continue;
            };
            if by.len() < MIN_WORDS as usize {
                continue;
            }
            let Some((surface, _)) = surfaces
                .into_iter()
                .max_by(|a, b| a.1.len().cmp(&b.1.len()).then_with(|| b.0.cmp(a.0)))
            else {
                continue;
            };
            junc_map.insert((pk, head.to_string()), surface.to_string());
        }
        for ((pk, head), joined) in assim_junctions {
            junc_map.entry((pk, head)).or_insert(joined);
        }
        let junctions: Vec<(Cow<'a, str>, Cow<'a, str>, Cow<'a, str>)> = junc_map
            .into_iter()
            .map(|((pk, head), joined)| (Cow::Owned(pk), Cow::Owned(head), Cow::Owned(joined)))
            .collect();
        let joining = flexion::Prefixes {
            prefixes: Cow::Borrowed(&[]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&junctions),
        };
        let keeps = |w: &Word, p: &str, pk: &str, rest: &str| {
            word_keeps(
                w,
                p,
                pk,
                rest,
                known,
                &joining,
                augmenting(pk),
                assim_counted.contains(pk),
            )
        };
        let mut proven: BTreeMap<String, usize> = BTreeMap::new();
        let mut proven_vowel: BTreeMap<String, usize> = BTreeMap::new();
        for w in unseparated() {
            let first = PREFIX_LETTERS
                .map_while(|n| split(w, n))
                .find(|&(p, pk, rest)| {
                    known.get(rest).is_some_and(|b| b.key != w.key) && keeps(w, p, pk, rest)
                });
            if let Some((_, pk, rest)) = first {
                *proven.entry(pk.to_string()).or_default() += 1;
                if rest.chars().next().is_some_and(|c| orthography.is_vowel(c)) {
                    *proven_vowel.entry(pk.to_string()).or_default() += 1;
                }
            }
        }
        let bare = |p: &str| separated.get(p).is_some_and(|&n| n >= 2) && !proven.contains_key(p);
        let mut counted: std::collections::BTreeSet<String> = separated
            .iter()
            .chain(&proven)
            .filter(|&(p, &n)| {
                (n >= MIN_WORDS as usize && (separates || augmenting(p))) || (separates && bare(p))
            })
            .map(|(p, _)| p.clone())
            .collect();
        counted.extend(extra_counted.iter().cloned());
        counted.extend(assim_counted.iter().cloned());
        counted.extend(unseen_aug_counted.iter().cloned());
        // Pass 2: prevocalic elided/aspirated allomorphs of vowel-final core
        // prefixes (`αντι → αντ`, `μετα → μετ`, `αμφι → αμφ`, `απο → απ → αφ`,
        // `υπο → υπ → υφ`, etc.) supported by at least one proven augmenting
        // pair whose bases all start with a vowel. Consonant mutation requires
        // both the stem's final char and `pk`'s final char to be consonants so
        // vowel diphthongs (`ευ`) are never mistaken for elided preverbs.
        let mut forced_before_vowel: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        if allow_allomorphs && has_syllabic {
            let vowel_final_stems: Vec<Vec<char>> = extra_counted
                .iter()
                .filter_map(|p| {
                    let mut chars: Vec<char> = p.chars().collect();
                    let last = chars.pop()?;
                    (chars.len() >= 2 && orthography.is_vowel(last)).then_some(chars)
                })
                .collect();
            for (pk, &n) in &proven {
                if counted.contains(pk)
                    || n == 0
                    || proven_vowel.get(pk) != Some(&n)
                    || augmented.get(pk).is_none_or(|ws| ws.is_empty())
                {
                    continue;
                }
                let pk_chars: Vec<char> = pk.chars().collect();
                let Some(&pk_last) = pk_chars.last() else {
                    continue;
                };
                let matches_parent = vowel_final_stems.iter().any(|stem| {
                    if stem.len() != pk_chars.len() {
                        return false;
                    }
                    if *stem == pk_chars {
                        return true;
                    }
                    let Some(&stem_last) = stem.last() else {
                        return false;
                    };
                    !orthography.is_vowel(stem_last)
                        && !orthography.is_vowel(pk_last)
                        && pk_chars
                            .iter()
                            .zip(stem)
                            .take(stem.len().saturating_sub(1))
                            .all(|(a, b)| a == b)
                });
                if matches_parent {
                    counted.insert(pk.clone());
                    forced_before_vowel.insert(pk.clone());
                }
            }
        }
        let before_vowel: std::collections::BTreeSet<String> = counted
            .iter()
            .filter(|pk| {
                forced_before_vowel.contains(pk.as_str())
                    || (has_syllabic
                        && !separated.contains_key(pk.as_str())
                        && proven.get(pk.as_str()).is_some_and(|&n| {
                            n > 0
                                && proven_vowel.get(pk.as_str()) == Some(&n)
                                && (n >= 5
                                    || counted.iter().any(|other| {
                                        other.len() > pk.len() && other.starts_with(pk.as_str())
                                    }))
                        }))
            })
            .cloned()
            .collect();
        let mut augmenting_set: std::collections::BTreeSet<String> = augmented
            .iter()
            .filter(|(_, ws)| ws.len() >= MIN_WORDS as usize)
            .map(|(pk, _)| pk.clone())
            .collect();
        augmenting_set.extend(assim_counted.iter().cloned());
        augmenting_set.extend(unseen_aug_counted.iter().cloned());
        augmenting_set.extend(forced_before_vowel.iter().cloned());
        Discovered {
            has_syllabic,
            augmenting: augmenting_set,
            assim_counted,
            junctions,
            counted,
            before_vowel,
        }
    };

    // Pass 1: discover core prefixes from direct dictionary pairs.
    let dict_known: HashMap<String, Word> =
        words.iter().map(|w| (w.key.clone(), w.clone())).collect();
    let empty_set = std::collections::BTreeSet::new();
    let pass1 = discover(&dict_known, &empty_set, &[], false);
    if pass1.counted.is_empty() {
        return Ok((None, Vec::new()));
    }

    // Helper to pick the best prefix for a word given a discovered set, and
    // peel it once into a base Word.
    let peel_once = |w: &Word,
                     disc: &Discovered<'a>,
                     known: &HashMap<String, Word>,
                     allow_separable: bool|
     -> Option<(String, usize, String, String, Separation, Option<Word>)> {
        let joining = flexion::Prefixes {
            prefixes: Cow::Borrowed(&[]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&disc.junctions),
        };
        let unjoin = |pk: &str, p: &str, c: usize, mine: &str| -> Option<String> {
            let rest = joining.unjoin_in(orthography, pk, p, mine)?;
            (drop(c).is_empty() || !rest.starts_with(drop(c))).then(|| format!("{}{rest}", drop(c)))
        };
        let is_bv = |pk: &str| disc.before_vowel.contains(pk);
        let is_aug = |pk: &str| disc.augmenting.contains(pk);
        let keeps = |p: &str, pk: &str, rest: &str| {
            word_keeps(
                w,
                p,
                pk,
                rest,
                known,
                &joining,
                is_aug(pk),
                disc.assim_counted.contains(pk),
            )
        };
        let best = disc
            .counted
            .iter()
            .filter_map(|pk| {
                let pk = pk.as_str();
                let rest_key = w.key.strip_prefix(pk)?;
                if rest_key.chars().count() < 3
                    || (is_bv(pk)
                        && !rest_key
                            .chars()
                            .next()
                            .is_some_and(|c| orthography.is_vowel(c)))
                {
                    return None;
                }
                // Do not let a shorter sibling prefix (`κατ`, `απ`, `συ`, `ξυ`)
                // steal a word that begins with a longer non-prevocalic prefix
                // followed by a consonant (`κατα+λεγω`, `συγ+γραφω`, `συν+τιθημι`)
                // unless its rest is itself a known base.
                if disc.has_syllabic
                    && !known.contains_key(rest_key)
                    && disc.counted.iter().any(|other| {
                        other.len() > pk.len()
                            && other.starts_with(pk)
                            && !is_bv(other)
                            && w.key.strip_prefix(other.as_str()).is_some_and(|r| {
                                r.chars().count() >= 3
                                    && !r.chars().next().is_some_and(|c| orthography.is_vowel(c))
                            })
                    })
                {
                    return None;
                }
                let hiatus = !is_bv(pk)
                    && rest_key
                        .chars()
                        .next()
                        .is_some_and(|c| orthography.is_vowel(c))
                    && disc.counted.iter().any(|shorter| {
                        is_bv(shorter)
                            && shorter.len() < pk.len()
                            && pk.starts_with(shorter.as_str())
                    });
                let n = pk.chars().count();
                let prefix: String = w.letters.chars().take(n).collect();
                let separation =
                    if allow_separable && separable.get(w.key.as_str()) == Some(&prefix.as_str()) {
                        Separation::Separable
                    } else if keeps(&prefix, pk, rest_key) {
                        Separation::Inseparable
                    } else {
                        Separation::Neither
                    };
                let rest_known = known.contains_key(rest_key)
                    || (disc.has_syllabic
                        && !is_bv(pk)
                        && disc.counted.iter().any(|p2| {
                            !is_bv(p2)
                                && rest_key.strip_prefix(p2.as_str()).is_some_and(|r2| {
                                    r2.chars().count() >= 3 && known.contains_key(r2)
                                })
                        }));
                let rank: u8 = match separation {
                    Separation::Separable => 3,
                    Separation::Inseparable if rest_known => 2,
                    Separation::Inseparable => 1,
                    Separation::Neither => 0,
                };
                Some((
                    rank,
                    !hiatus,
                    pk.len(),
                    pk.to_string(),
                    n,
                    prefix,
                    rest_key.to_string(),
                    separation,
                ))
            })
            .max_by_key(|e| (e.0, e.1, e.2))?;
        let (_, _, _, pk, n, prefix, rest_key, separation) = best;
        if separation == Separation::Neither {
            return Some((pk, n, prefix, rest_key, separation, None));
        }
        let mut base = w.clone();
        base.letters = w.letters.chars().skip(n).collect();
        base.key = rest_key.clone();
        base.stress = None;
        base.entry = false;
        for (c, forms) in base.cells.iter_mut().enumerate() {
            let rests: Option<Vec<String>> = forms
                .iter()
                .map(|f| match separation {
                    Separation::Separable => f
                        .letters
                        .strip_suffix(prefix.as_str())
                        .and_then(|s| s.strip_suffix(' '))
                        .or_else(|| f.letters.strip_prefix(prefix.as_str()))
                        .map(str::to_string),
                    _ => unjoin(&pk, &prefix, c, &f.letters),
                })
                .collect();
            match rests {
                Some(rests) => {
                    for (f, rest) in forms.iter_mut().zip(rests) {
                        (f.letters, f.stress) = (rest, None);
                    }
                }
                None => forms.clear(),
            }
        }
        Some((pk, n, prefix, rest_key, separation, Some(base)))
    };

    // Pass 2 (only in POS with syllabic augment): peel Pass-1 compounds
    // recursively to build an extended base pool (including sibling stems and
    // intermediate stacked bases), then discover rare/assimilated/prevocalic
    // preverbs against the extended pool.
    let pass1_counted = pass1.counted.clone();
    let (mut disc, extended_known) = if pass1.has_syllabic {
        let mut ext = dict_known.clone();
        let merge_base = |ext: &mut HashMap<String, Word>, b: &Word| match ext.get_mut(&b.key) {
            Some(known) => {
                for (mine, theirs) in known.cells.iter_mut().zip(&b.cells) {
                    if mine.is_empty() && !theirs.is_empty() {
                        *mine = theirs.clone();
                    }
                }
            }
            None => {
                ext.insert(b.key.clone(), b.clone());
            }
        };
        for w in words {
            if let Some((_, _, _, _, Separation::Inseparable, Some(mut base))) =
                peel_once(w, &pass1, &dict_known, true)
            {
                merge_base(&mut ext, &base);
                for _ in 0..2 {
                    let Some((_, _, _, _, Separation::Inseparable, Some(next))) =
                        peel_once(&base, &pass1, &dict_known, false)
                    else {
                        break;
                    };
                    merge_base(&mut ext, &next);
                    base = next;
                }
            }
        }
        let pass2 = discover(&ext, &pass1.counted, &pass1.junctions, true);
        (pass2, ext)
    } else {
        (pass1, dict_known)
    };

    // Prune Pass-2-only prefixes whose direct inseparable count doesn't beat
    // `Neither` (e.g. `ξυρ 0/1`, `συρ 1/3`), then do the final peel cleanly.
    if disc.has_syllabic {
        let mut p2_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for w in words {
            if let Some((pk, _, _, _, sep, _)) = peel_once(w, &disc, &extended_known, true) {
                let e = p2_counts.entry(pk).or_default();
                match sep {
                    Separation::Inseparable => e.0 += 1,
                    Separation::Neither => e.1 += 1,
                    Separation::Separable => {}
                }
            }
        }
        let drop_p2: std::collections::BTreeSet<String> = disc
            .counted
            .iter()
            .filter(|pk| {
                !pass1_counted.contains(*pk)
                    && p2_counts
                        .get(*pk)
                        .is_none_or(|&(insep, neith)| insep == 0 || insep < neith)
            })
            .cloned()
            .collect();
        if !drop_p2.is_empty() {
            disc.counted.retain(|pk| !drop_p2.contains(pk));
            disc.before_vowel.retain(|pk| !drop_p2.contains(pk));
            disc.augmenting.retain(|pk| !drop_p2.contains(pk));
            disc.assim_counted.retain(|pk| !drop_p2.contains(pk));
            disc.junctions
                .retain(|(pk, _, _)| !drop_p2.contains(pk.as_ref()));
        }
    }

    // Final peeling: record each word's direct prefix separation for counts
    // and exception listing, and recursively peel stacked inseparable prefixes
    // (up to depth 3) so stacked compounds contribute their true simplex base.
    let mut bases: Vec<(String, Word)> = Vec::new();
    let mut what: Vec<(String, &str, Separation)> = Vec::new();
    for w in words {
        let Some((pk, _, _, _, separation, base)) = peel_once(w, &disc, &extended_known, true)
        else {
            continue;
        };
        what.push((pk, &w.key, separation));
        let Some(mut base) = base else {
            continue;
        };
        if separation == Separation::Inseparable && disc.has_syllabic {
            for _ in 0..2 {
                let Some((_, _, _, _, Separation::Inseparable, Some(next))) =
                    peel_once(&base, &disc, &extended_known, false)
                else {
                    break;
                };
                base = next;
            }
        }
        bases.push((w.key.clone(), base));
    }
    // Where a separable prefix goes, cell by cell.
    let placement = (0..cells)
        .map(|c| {
            let (mut before, mut after) = (0usize, 0usize);
            for w in words {
                let (Some(p), Some(f)) = (separable.get(w.key.as_str()), form(w, c)) else {
                    continue;
                };
                if f.ends_with(&format!(" {p}")) {
                    after += 1;
                } else if f.starts_with(p) {
                    before += 1;
                }
            }
            if after > before {
                flexion::Placement::After
            } else {
                flexion::Placement::Before
            }
        })
        .collect();
    // Each prefix's counts; words that go against most are listed.
    const KINDS: [Separation; 3] = [
        Separation::Separable,
        Separation::Inseparable,
        Separation::Neither,
    ];
    let mut prefixes: Vec<flexion::Prefix<'a>> = Vec::new();
    let mut listed: Vec<(Cow<'a, str>, Separation)> = Vec::new();
    for p in &disc.counted {
        let mine = what.iter().filter(|e| e.0 == *p);
        // In `usize`, in one pass: no more than there are words.
        let (mut separable, mut inseparable, mut neither) = (0usize, 0usize, 0usize);
        for e in mine.clone() {
            *match e.2 {
                Separation::Separable => &mut separable,
                Separation::Inseparable => &mut inseparable,
                Separation::Neither => &mut neither,
            } += 1;
        }
        let n = [separable, inseparable, neither];
        let most = KINDS.into_iter().zip(n).max_by_key(|e| e.1);
        let most = most.map_or(Separation::Neither, |e| e.0);
        listed.extend(
            mine.filter(|e| e.2 != most)
                .map(|e| (Cow::Owned(e.1.to_string()), e.2)),
        );
        let mut counts = prefix_counts(p, n)?;
        if disc.before_vowel.contains(p) {
            counts = counts.before_vowel();
        }
        prefixes.push(flexion::Prefix {
            letters: Cow::Owned(p.clone()),
            counts,
        });
    }
    listed.sort();
    let prefixes = flexion::Prefixes {
        prefixes: Cow::Owned(prefixes),
        listed: Cow::Owned(listed),
        placement: Cow::Owned(placement),
        drops: Cow::Owned(drops.into_iter().map(Cow::Owned).collect()),
        junctions: Cow::Owned(disc.junctions),
    };
    Ok((Some(prefixes), bases))
}

/// Prefix `p`'s counts from how many of its words separate it, keep it and
/// do neither, as a grammar keeps them (`u32`s): more words than that is an
/// error naming the prefix, as are counts [`flexion::PrefixCounts::new`]
/// refuses.
fn prefix_counts(
    p: &str,
    [separable, inseparable, neither]: [usize; 3],
) -> Result<flexion::PrefixCounts, String> {
    let too_many = || format!("prefix {p}: more words than a grammar counts");
    let words = (separable.checked_add(inseparable)).and_then(|n| n.checked_add(neither));
    let count = |n: usize| u32::try_from(n).map_err(|_| too_many());
    let words = count(words.ok_or_else(too_many)?)?;
    flexion::PrefixCounts::new(count(separable)?, count(inseparable)?, words)
        .map_err(|e| format!("prefix {p}: {e}"))
}

/// Word `w` split after its first `n` letters: the prefix's letters and
/// key, and the rest's key. `None` unless three letters or more are left,
/// and its key has as many letters as it.
fn split(w: &Word, n: usize) -> Option<(&str, &str, &str)> {
    let at = w.letters.char_indices().nth(n)?.0;
    let key_at = w.key.char_indices().nth(n)?.0;
    let (p, rest) = w.letters.split_at(at);
    let (pk, rest_key) = w.key.split_at(key_at);
    (rest.chars().count() >= 3 && w.key.chars().count() == w.letters.chars().count())
        .then_some((p, pk, rest_key))
}

/// Of the words with each value of a feature, the share whose form of a
/// cell must be one other cell's form for the cell to be a referral.
const REFERRAL_SHARE: f64 = 0.5;

/// Referrals, and the inherent feature they depend on: cells whose form is,
/// for most words with each value of the feature, the form of one earlier
/// cell, a different cell for different values (the accusative is the genitive of
/// animate nouns and the nominative of inanimate ones).
fn referrals<'s>(words: &[Word], shape: &Shape) -> Option<(usize, Vec<Relation<'s>>)> {
    let form = first_form;
    let mut best: Option<(usize, Vec<Relation<'s>>)> = None;
    for (f, &values) in shape.inherent.iter().enumerate() {
        let mut found: Vec<Relation<'s>> = Vec::new();
        for cell in 0..shape.cells {
            // Per value, the earlier cells (themselves formed by the
            // paradigm) the cell's form is, for enough of its words, best
            // first.
            let fits: Option<Vec<Vec<u16>>> = (0..values)
                .map(|v| {
                    let with: Vec<&Word> = words
                        .iter()
                        .filter(|w| {
                            w.inherent.get(f).is_some_and(|&x| usize::from(x) == v)
                                && form(w, cell).is_some()
                        })
                        .collect();
                    let mut fit: Vec<(usize, usize)> = (0..cell)
                        .filter(|&t| !found.iter().any(|r| usize::from(r.cell) == t))
                        .map(|t| {
                            let same = with
                                .iter()
                                .filter(|w| form(w, t).is_some() && form(w, t) == form(w, cell));
                            (same.count(), t)
                        })
                        .filter(|&(n, _)| {
                            #[allow(clippy::cast_precision_loss)]
                            let share = n as f64 / with.len().max(1) as f64;
                            with.len() >= 50 && share >= REFERRAL_SHARE
                        })
                        .collect();
                    fit.sort_by_key(|&(n, t)| (std::cmp::Reverse(n), t));
                    let fit: Vec<u16> = fit
                        .into_iter()
                        .filter_map(|(_, t)| u16::try_from(t).ok())
                        .collect();
                    (!fit.is_empty()).then_some(fit)
                })
                .collect();
            // A cell one earlier cell gives for every value needs no feature
            // (Italian `parli`, the imperative's `lei`, is the subjunctive's
            // third person whatever the auxiliary).
            let shared = fits.as_ref().is_some_and(|fits| {
                fits.first()
                    .is_some_and(|first| first.iter().any(|t| fits.iter().all(|f| f.contains(t))))
            });
            let to: Option<Vec<u16>> = fits
                .filter(|_| !shared)
                .and_then(|fits| fits.iter().map(|f| f.first().copied()).collect());
            if let Some(to) = to.filter(|to| to.iter().any(|t| Some(t) != to.first())) {
                let cell = u16::try_from(cell).unwrap_or(u16::MAX);
                found.push(crate::relations::copy(cell, to, None));
            }
        }
        if best.as_ref().is_none_or(|b| found.len() > b.1.len()) && !found.is_empty() {
            best = Some((f, found));
        }
    }
    best
}

/// The value of a word the dictionary gives none for, from its forms: the
/// one whose referrals its forms follow, if just one.
fn infer(w: &Word, referrals: &[Relation<'_>]) -> Option<u8> {
    let form = |c: u16| first_form(w, usize::from(c));
    let values = referrals.first()?.from.len();
    let mut fitting = (0..values).filter(|&v| {
        referrals.iter().all(|r| {
            r.from
                .get(v)
                .is_some_and(|&t| form(r.cell).is_none() || form(r.cell) == form(t))
        })
    });
    match (fitting.next(), fitting.next()) {
        (Some(v), None) => u8::try_from(v).ok(),
        _ => None,
    }
}

/// Mark the cells of `a` the word, of value `v`, forms by referral.
fn refer(w: &Word, a: &mut Analyzed, referrals: &[Relation<'_>], v: u8) {
    let form = |c: u16| first_form(w, usize::from(c));
    for r in referrals {
        if let Some(&t) = r.from.get(usize::from(v))
            && form(r.cell).is_some()
            && form(r.cell) == form(t)
            && let Some(slot) = a.cells.get_mut(usize::from(r.cell))
        {
            *slot = Some(DERIVED.to_string());
        }
    }
}

/// A word's patterns over its own skeleton.
fn analyze(w: &Word) -> Analyzed {
    let forms: Vec<&str> = w
        .cells
        .iter()
        .flatten()
        .map(|f| f.letters.as_str())
        .collect();
    let a = skeleton::analyze(&w.letters, &forms);
    let mut patterns = a.forms.into_iter();
    let cells = w
        .cells
        .iter()
        .map(|fs| {
            let mine: Vec<String> = patterns.by_ref().take(fs.len()).flatten().collect();
            (!mine.is_empty()).then(|| mine.join("|"))
        })
        .collect();
    Analyzed {
        lemma: a.lemma,
        cells,
        stems: a.stems,
    }
}

/// A listed word's line gives its cells as the dictionary spells them, the
/// other spellings too where the grammar doesn't give them in order (the
/// Italian article: `il|lo|l'`, `i|gli`): a word already listed lists
/// those cells whole. Only of a closed class, whose spellings are few and its
/// own: an open class's (Greek verbs' contracted and open forms,
/// `ἀᾰ́ομαι|ἀῶμαι`) are many, cost 2 MB and change no answer. A cell newly listed may change what other cells of the
/// word are told from (a listed word's cells come from its listed ones,
/// English `sing`'s past participle from its past): those words are checked
/// again, every cell, until none changes.
fn spell_out(
    grammar: &mut Grammar<'_, u16, u16, u8>,
    irregular: &mut Vec<(String, usize, String)>,
    stems: &[(String, String, String, String)],
    lexemes: &[Entry],
    words: &[Word],
    stated: &str,
) {
    let listed: crate::HashSet<&str> = irregular
        .iter()
        .map(|(k, _, _)| k.as_str())
        .chain(stems.iter().map(|(k, _, _, _)| k.as_str()))
        .collect();
    let mut mine: Vec<(&Entry, &Word)> = lexemes
        .iter()
        .zip(words)
        .filter(|(l, w)| listed.contains(w.key.as_str()) && l.cells.iter().any(|f| f.len() > 1))
        .collect();
    // At most a few rounds: each lists more of the same words' cells.
    for _ in 0..4 {
        let orthography = &grammar.orthography;
        let written = |f: &str| {
            let read = orthography.read(f);
            orthography.write(&read.letters, read.stress, flexion::Casing::Lower)
        };
        let spelled: Vec<(String, usize, String)> = crate::par::map(&mine, |&(l, w)| {
            let plain = orthography.write(&w.key, None, flexion::Casing::Lower);
            let tables = [(l.full.as_str(), true), (plain.as_str(), false)].map(|(input, full)| {
                let known = flexion::Known {
                    full,
                    ..flexion::Known::default()
                };
                grammar.table(input, &known)
            });
            let unstated = crate::eval::TableLength::of(
                orthography,
                stated,
                l.cells.iter().flatten().map(String::as_str),
            );
            let same = |a: &str, b: &str| {
                let (got, want) = (orthography.read(a), orthography.read(b));
                crate::eval::same_form(orthography, a, b)
                    || (got.stress == want.stress
                        && unstated.compatible(&want.letters, &got.letters))
            };
            // Right: the first form, and where the dictionary has more, all
            // of them in order.
            let right = |cell: usize, forms: &[String]| {
                tables.iter().all(|t| {
                    t.get(cell).and_then(|c| c.first()).is_some_and(|top| {
                        let given = std::iter::once(&top.form).chain(&top.also);
                        let first = forms.first().is_some_and(|f| same(&top.form, f));
                        first
                            && (forms.len() < 2
                                || (given.clone().count() == forms.len()
                                    && given.zip(forms).all(|(g, f)| same(g, f))))
                    })
                })
            };
            l.cells
                .iter()
                .enumerate()
                .filter(|(cell, forms)| !forms.is_empty() && !right(*cell, forms))
                .map(|(cell, forms)| {
                    let whole: Vec<String> = forms.iter().map(|f| written(f)).collect();
                    (w.key.clone(), cell, whole.join("|"))
                })
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .filter(|e| !irregular.contains(e))
        .collect();
        if spelled.is_empty() {
            return;
        }
        let touched: crate::HashSet<&str> = spelled.iter().map(|(k, _, _)| k.as_str()).collect();
        mine.retain(|(_, w)| touched.contains(w.key.as_str()));
        irregular.retain(|(k, c, _)| !spelled.iter().any(|(sk, sc, _)| sk == k && sc == c));
        irregular.extend(spelled);
        irregular.sort();
        grammar.irregular = flexion::Irregular::new(irregular, stems);
    }
}

/// Minimum distinct first letters copying themselves with the same gap for a
/// cell to count as reduplicating.
const MIN_REDUPLICATE_LETTERS: usize = 3;

/// Per `~` occurrence of `pattern` (chars) after a letter that may copy its
/// stem piece's first letter, either immediately (`%~`, `between = None`, as
/// in Devanagari perfect `प~` of `पपर्च`) or with one letter between (`%ε~`,
/// `between = Some('ε')`, as in Greek `λε~` of `λυ`): the `~` occurrence
/// index, the stem piece's first letter, the copying letter's place in the
/// pattern, and the optional letter between.
///
/// When two letters precede `~` (`रु~`, `ce~`), the gapped position (`i - 2`)
/// is always emitted and the adjacent position (`i - 1`) is emitted only for
/// an exact self-copy (`mid == first`, e.g. prefixed `अनुप~` or `aa~`), so an
/// intervening vowel (`ु`, `ि`, `e`) never votes as a mapped adjacent copy.
fn before(pattern: &[char], stems: &[String]) -> Vec<(usize, char, usize, Option<char>)> {
    if stems.is_empty() {
        return Vec::new();
    }
    let letter = |at: usize| {
        let c = *pattern.get(at)?;
        (c != '~' && c != pattern::COPY && !c.is_whitespace()).then_some(c)
    };
    let mut out = Vec::new();
    let pieces = pattern.iter().enumerate().filter(|&(_, &c)| c == '~');
    for (occ, ((i, _), stem)) in pieces.zip(stems.iter().cycle()).enumerate() {
        let Some(first) = stem.chars().next() else {
            continue;
        };
        let Some(prev) = i.checked_sub(1) else {
            continue;
        };
        let Some(mid) = letter(prev) else {
            continue;
        };
        if let Some(at) = prev.checked_sub(1)
            && letter(at).is_some()
        {
            out.push((occ, first, at, Some(mid)));
            if mid == first {
                out.push((occ, first, prev, None));
            }
        } else {
            out.push((occ, first, prev, None));
        }
    }
    out
}

/// Reduplication in a cell: for each intervening letter (or `None` for
/// adjacent reduplication), the distinct first letters its words copy and the
/// distinct words copying with that gap.
#[derive(Default)]
struct Copying {
    gaps: HashMap<Option<char>, (crate::HashSet<char>, crate::HashSet<usize>)>,
}

impl Copying {
    /// Whether any gap in this cell reduplicates.
    fn any(&self) -> bool {
        self.gaps
            .values()
            .any(|(ls, _)| ls.len() >= MIN_REDUPLICATE_LETTERS)
    }

    /// Whether this cell reduplicates with `between` (at least three distinct
    /// letters copy themselves with this exact gap).
    fn copies(&self, between: Option<char>) -> bool {
        self.gaps
            .get(&between)
            .is_some_and(|(ls, _)| ls.len() >= MIN_REDUPLICATE_LETTERS)
    }

    /// Whether enough distinct words have `between` after their copy (for
    /// mapped copies like Greek `φ → π` or Sanskrit `क → च`).
    fn usual(&self, between: Option<char>) -> bool {
        self.gaps.get(&between).is_some_and(|(ls, ws)| {
            ls.len() >= MIN_REDUPLICATE_LETTERS && ws.len() >= crate::laws::MIN_WORDS
        })
    }
}

/// Reduplication in the cells that have it (words beginning with at least
/// three different letters copy them, immediately or with a letter between):
/// the letter before a stem piece that copies its first letter is written as
/// a copy ([`pattern::COPY`]); so is a letter another is copied as (Greek `φ`
/// as `π`: `πεφίληκα`, Sanskrit `क` as `च`: `चकण`), where
/// [`crate::laws::MIN_WORDS`] words copy it so and fewer copy it as itself.
/// A sound law then changes the copy (see [`pattern::COPIED`]).
fn reduplicate(analyses: &mut [Analyzed], cells: usize) {
    // Each stem piece after a letter that may copy it: its word and cell,
    // its first letter, that letter, and the optional letter between.
    let mut found: Vec<(usize, usize, char, char, Option<char>)> = Vec::new();
    for (w, a) in analyses.iter().enumerate() {
        for (c, p) in a.cells.iter().enumerate() {
            let Some(p) = p else { continue };
            let chars: Vec<char> = usual(p).chars().collect();
            for (_, first, at, between) in before(&chars, &a.stems) {
                if let Some(&y) = chars.get(at) {
                    found.push((w, c, first, y, between));
                }
            }
        }
    }
    let mut cell: Vec<Copying> = (0..cells).map(|_| Copying::default()).collect();
    for &(w, c, first, _, between) in found.iter().filter(|e| e.2 == e.3) {
        if let Some(copying) = cell.get_mut(c) {
            let entry = copying.gaps.entry(between).or_default();
            entry.0.insert(first);
            entry.1.insert(w);
        }
    }
    // The words copying each letter as itself, counted only on reduplicating
    // `(cell, gap)` pairs so unrelated literal prefixes never inflate `plain`.
    let mut plain: HashMap<char, crate::HashSet<usize>> = HashMap::default();
    for &(w, c, first, _, between) in found.iter().filter(|e| e.2 == e.3) {
        if cell.get(c).is_some_and(|k| k.copies(between)) {
            plain.entry(first).or_default().insert(w);
        }
    }
    // The letters each letter is copied as instead, and the distinct words
    // doing so. Because `Change::Copy` is a single-target rewrite, keep `x → y`
    // only when `y` is the unique strict maximum target for `x`, supported by
    // at least `MIN_WORDS` words and strictly more than `plain[x]`.
    let mut mapped_counts: HashMap<char, HashMap<char, crate::HashSet<usize>>> = HashMap::default();
    for &(w, c, first, y, between) in found.iter().filter(|e| e.2 != e.3) {
        if cell.get(c).is_some_and(|k| k.usual(between)) {
            mapped_counts
                .entry(first)
                .or_default()
                .entry(y)
                .or_default()
                .insert(w);
        }
    }
    let mut mapped: HashMap<char, char> = HashMap::default();
    for (x, targets) in mapped_counts {
        let mut best: Option<(char, usize)> = None;
        let mut tied = false;
        for (y, ws) in targets {
            let n = ws.len();
            match best {
                Some((_, bn)) if n > bn => {
                    best = Some((y, n));
                    tied = false;
                }
                Some((_, bn)) if n == bn => tied = true,
                None => best = Some((y, n)),
                _ => {}
            }
        }
        if !tied
            && let Some((y, n)) = best
            && n >= crate::laws::MIN_WORDS
            && n > plain.get(&x).map_or(0, crate::HashSet::len)
        {
            mapped.insert(x, y);
        }
    }
    for a in analyses.iter_mut() {
        for (p, copying) in a.cells.iter_mut().zip(&cell) {
            let Some(p) = p.as_mut() else { continue };
            if !copying.any() || p.contains(DERIVED) {
                continue;
            }
            let rewritten: Vec<String> = pattern::variants(p)
                .map(|v| {
                    let mut chars: Vec<char> = v.chars().collect();
                    // `before()` emits candidates grouped by `~` occurrence;
                    // mark at most one copy per occurrence.
                    let mut last_marked: Option<usize> = None;
                    for (occ, first, at, between) in before(&chars, &a.stems) {
                        if last_marked == Some(occ) {
                            continue;
                        }
                        if let Some(y) = chars.get_mut(at)
                            && ((*y == first && copying.copies(between))
                                || (mapped.get(&first) == Some(&*y) && copying.usual(between)))
                        {
                            *y = pattern::COPY;
                            last_marked = Some(occ);
                        }
                    }
                    chars.into_iter().collect()
                })
                .collect();
            *p = rewritten.join("|");
        }
    }
}

/// The usual form's pattern of a cell pattern (`~ой|~ою` → `~ой`).
fn usual(p: &str) -> &str {
    pattern::variants(p).next().unwrap_or(p)
}

/// Paradigms, most words first, and each word's paradigm.
///
/// Every distinct signature (lemma pattern and the usual pattern of each
/// cell a word has) is a candidate; compatible partial signatures of the
/// same lemma pattern are first merged into their union (see
/// [`merge_partial`]). A word goes to the fullest candidate
/// that builds every form it has; of equally full ones, to the one most
/// common among words that end like it (its last three letters, then two,
/// then one), then the most common. A cell no word of a paradigm has is
/// derived from another (see [`crate::relations`]).
fn paradigms<'s>(
    words: &[Word],
    analyses: &[Analyzed],
    shape: &Shape,
) -> (Vec<Paradigm<'s>>, Vec<u16>) {
    // Distinct signatures, and their words.
    let mut index: HashMap<Signature, usize> = HashMap::default();
    let mut signatures: Vec<Signature> = Vec::new();
    let mut own: Vec<usize> = Vec::with_capacity(words.len());
    for a in analyses {
        let sig = (
            a.lemma.clone(),
            a.cells
                .iter()
                .map(|c| c.as_deref().map(|p| usual(p).to_string()))
                .collect(),
        );
        let id = *index.entry(sig.clone()).or_insert_with(|| {
            signatures.push(sig);
            signatures.len() - 1
        });
        own.push(id);
    }
    merge_partial(words, analyses, shape, &mut signatures, &mut own);
    let fullness = |s: usize| {
        signatures
            .get(s)
            .map_or(0, |(_, c)| c.iter().flatten().count())
    };
    // Words per signature by ending.
    let mut by_ending: HashMap<(usize, String), u32> = HashMap::default();
    let mut size: Vec<u32> = vec![0; signatures.len()];
    for (w, &s) in words.iter().zip(&own) {
        if let Some(n) = size.get_mut(s) {
            *n += 1;
        }
        for n in 1..=3 {
            *by_ending.entry((s, last(&w.letters, n))).or_default() += 1;
        }
    }
    // Signatures by lemma pattern (of those `keep` takes), and lemma
    // patterns by their last literal (what a word must end in to fit them).
    let index = |keep: &dyn Fn(usize) -> bool| {
        let mut by_lemma: HashMap<&str, Vec<usize>> = HashMap::default();
        for (i, (lemma, _)) in signatures.iter().enumerate().filter(|e| keep(e.0)) {
            by_lemma.entry(lemma.as_str()).or_default().push(i);
        }
        // Each ending's patterns in the order they were found (by their first
        // signature), not the hash map's: a tie goes to the first.
        let mut found: Vec<(usize, &str)> = (by_lemma.iter())
            .filter_map(|(&lp, s)| Some((*s.first()?, lp)))
            .collect();
        found.sort_unstable();
        let mut by_last: HashMap<&str, Vec<&str>> = HashMap::default();
        for (_, lp) in found {
            by_last
                .entry(lp.rsplit('~').next().unwrap_or(""))
                .or_default()
                .push(lp);
        }
        (by_lemma, by_last)
    };
    // Whether signature `cand` builds word `i`'s form of a cell: derived
    // where the word's is.
    let builds = |cand: usize, i: usize, cell: usize, stems: &[&str]| {
        let p = signatures.get(cand).and_then(|s| s.1.get(cell)?.as_deref());
        let form = words.get(i).and_then(|w| first_form(w, cell));
        let mine = analyses.get(i).and_then(|a| a.cells.get(cell)?.as_deref());
        match (p, form) {
            (Some(DERIVED), _) => mine == Some(DERIVED),
            (Some(p), Some(f)) => pattern::fill(p, stems) == f,
            _ => false,
        }
    };
    let (mut by_lemma, by_last) = index(&|_| true);
    for list in by_lemma.values_mut() {
        list.sort_by_key(|&s| std::cmp::Reverse(fullness(s)));
    }
    let mut chosen: Vec<usize> = Vec::with_capacity(words.len());
    for (i, (w, &s)) in words.iter().zip(&own).enumerate() {
        let mine = analyses.get(i).map_or(&[][..], |a| a.cells.as_slice());
        let mut best = (fullness(s), [0u32; 3], size.get(s).copied().unwrap_or(0), s);
        for (lp, stems) in fitting(&by_last, &w.letters) {
            for &cand in by_lemma.get(lp).into_iter().flatten() {
                // Only fuller paradigms complete it.
                if fullness(cand) <= fullness(s) || fullness(cand) < best.0 {
                    break;
                }
                // It must build every form the word has.
                let mut cells = mine.iter().enumerate().filter(|(_, m)| m.is_some());
                let every = cells.all(|(c, _)| builds(cand, i, c, &stems));
                if !every {
                    continue;
                }
                let ends = [3, 2, 1].map(|n| {
                    by_ending
                        .get(&(cand, last(&w.letters, n)))
                        .copied()
                        .unwrap_or(0)
                });
                let key = (
                    fullness(cand),
                    ends,
                    size.get(cand).copied().unwrap_or(0),
                    cand,
                );
                if (key.0, key.1, key.2) > (best.0, best.1, best.2) {
                    best = key;
                }
            }
        }
        chosen.push(best.3);
    }
    // A paradigm of more than one word is kept where it pays for itself (see
    // `crate::bits`): from the one with fewest words up, its words go to the
    // paradigm that builds the most of their forms when listing the forms it
    // doesn't build costs less than stating the paradigm.
    let mut alphabet: crate::HashSet<char> = crate::HashSet::default();
    for w in words {
        for f in w.cells.iter().flatten() {
            alphabet.extend(f.letters.chars());
        }
    }
    let prices = crate::bits::Prices::new(alphabet.len(), shape.cells);
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, &c) in chosen.iter().enumerate() {
        members.entry(c).or_default().push(i);
    }
    let mut order: Vec<usize> = members.keys().copied().collect();
    order.sort_by_key(|s| (members.get(s).map_or(0, Vec::len), *s));
    let mut kept: crate::HashSet<usize> = order.iter().copied().collect();
    for s in order {
        kept.remove(&s);
        let (by_lemma, by_last) = index(&|c| kept.contains(&c));
        let mine = members.get(&s).cloned().unwrap_or_default();
        // Each word's best other paradigm, and the forms it lists there.
        let mut moves: Vec<(usize, usize)> = Vec::with_capacity(mine.len());
        let mut near = true;
        let mut listed = 0.0;
        let mut stated = crate::bits::ITEM;
        for &i in &mine {
            let Some(w) = words.get(i) else { continue };
            let mut best: Option<((usize, usize), usize, Vec<String>)> = None;
            for (lp, stems) in fitting(&by_last, &w.letters) {
                for &cand in by_lemma.get(lp).into_iter().flatten() {
                    let built = (0..shape.cells)
                        .filter(|&c| builds(cand, i, c, &stems))
                        .count();
                    let key = (built, members.get(&cand).map_or(0, Vec::len));
                    if best.as_ref().is_none_or(|b| key > b.0) {
                        let owned = stems.iter().map(|x| (*x).to_string()).collect();
                        best = Some((key, cand, owned));
                    }
                }
            }
            let stems: Vec<&str> = best
                .as_ref()
                .map_or(Vec::new(), |b| b.2.iter().map(String::as_str).collect());
            for c in 0..shape.cells {
                let Some(form) = first_form(w, c) else {
                    continue;
                };
                if best.as_ref().is_none_or(|b| !builds(b.1, i, c, &stems)) {
                    listed += prices.listed(form);
                    // What the paradigm states there instead, once.
                    if i == mine.first().copied().unwrap_or(i) {
                        let p = signatures.get(s).and_then(|x| x.1.get(c)?.as_deref());
                        stated += prices.cell + p.map_or(0.0, |p| prices.text(p));
                    }
                }
            }
            let forms = (0..shape.cells)
                .filter(|&c| first_form(w, c).is_some())
                .count();
            if let Some(b) = best {
                // Most of its forms built there, for a word moved anyway.
                near &= 2 * b.0.0 >= forms;
                moves.push((i, b.1));
            }
        }
        // One word's own table generalizes to no other: where another
        // paradigm builds most of its forms, its word is listed there.
        let alone = mine.len() < 2 && near;
        if moves.len() == mine.len() && (listed < stated || alone) {
            for (i, cand) in moves {
                if let Some(slot) = chosen.get_mut(i) {
                    *slot = cand;
                }
                members.entry(cand).or_default().push(i);
            }
            members.remove(&s);
        } else {
            kept.insert(s);
        }
    }
    // Paradigms: the chosen signatures, most words first.
    let mut count: BTreeMap<usize, u32> = BTreeMap::new();
    for &c in &chosen {
        *count.entry(c).or_default() += 1;
    }
    let mut order: Vec<(usize, u32)> = count.into_iter().collect();
    order.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    // Variants: the alternatives most of a paradigm's words list in a cell.
    let mut variants: HashMap<(usize, usize), BTreeMap<String, u32>> = HashMap::default();
    for (a, &c) in analyses.iter().zip(&chosen) {
        for (cell, p) in a.cells.iter().enumerate() {
            if let Some(p) = p {
                *variants
                    .entry((c, cell))
                    .or_default()
                    .entry(p.clone())
                    .or_default() += 1;
            }
        }
    }
    let out = order.iter().filter_map(|&(s, n)| {
        let (lemma, cells) = signatures.get(s)?;
        let table: String = cells
            .iter()
            .enumerate()
            .map(|(cell, p)| {
                // A cell none of its words has comes from another; the
                // lemma's own cell is the lemma.
                let usual_p = match p {
                    Some(p) => p.clone(),
                    None if shape.lemma_cell == Some(cell) => lemma.clone(),
                    None => DERIVED.to_string(),
                };
                // The usual pattern, with the alternatives most words list.
                let full = variants
                    .get(&(s, cell))
                    .and_then(|v| v.iter().max_by_key(|e| *e.1))
                    .filter(|e| usual(e.0) == usual_p && 2 * *e.1 > n)
                    .map_or(usual_p, |(p, _)| p.clone());
                format!("{full}\t")
            })
            .collect();
        Some(Paradigm {
            name: Cow::Owned(name(words, &chosen, s)),
            words: n,
            lemma: Cow::Owned(lemma.clone()),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Owned(table),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        })
    });
    let id = |c: usize| order.iter().position(|e| e.0 == c);
    let assignment = chosen
        .iter()
        .map(|&c| id(c).and_then(|i| u16::try_from(i).ok()).unwrap_or(0))
        .collect();
    (out.collect(), assignment)
}

/// A lemma pattern and the usual pattern of each observed cell.
type Signature = (String, Vec<Option<String>>);

/// Minority-import bar (`1/2`): importing a pattern held by at most half of the
/// cell's observers needs all real shared cells to match at most half of words
/// observing all of them; majority imports (`> 1/2`) merge without evidence.
const MERGE_HALF: usize = 2;

/// A cluster in [`merge_partial_clusters`]: cell patterns (`None` for missing),
/// fullness count, and member word indices (empty once absorbed into another).
type PartialCluster<'a> = (Vec<Option<&'a str>>, usize, Vec<usize>);

/// Core greedy union-merge of compatible partial clusters grouped by lemma
/// pattern (`{A,B} + {B,C} → {A,B,C}`), using the [`MERGE_HALF`] minority-import
/// joint-evidence bar.
///
/// `eligible(lemma_pattern, cluster_id, members)` filters which partial clusters
/// may participate; `accept(a, b, cluster_a, cluster_b)` approves each candidate
/// merge before mutating `clusters` (and records any caller-side state).
/// Returns `true` if at least one merge occurred.
fn merge_partial_clusters<'a>(
    shape: &Shape,
    orig: &[(&'a str, &[Option<String>])],
    clusters: &mut [PartialCluster<'a>],
    eligible: impl Fn(&str, usize, &[usize]) -> bool,
    mut accept: impl FnMut(usize, usize, &PartialCluster<'a>, &PartialCluster<'a>) -> bool,
) -> bool {
    use std::{cmp::Reverse, collections::BinaryHeap};

    let weights: Vec<usize> = clusters.iter().map(|cl| cl.2.len()).collect();
    let mut groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (s, &(lp, _)) in orig.iter().enumerate() {
        groups.entry(lp).or_default().push(s);
    }

    let (mut any_merged, mut shared) = (false, Vec::new());
    for (lp, group) in &groups {
        if group.len() < 2 {
            continue;
        }
        let active: Vec<usize> = group
            .iter()
            .copied()
            .filter(|&s| {
                clusters.get(s).is_some_and(|(cs, full, ms)| {
                    *full < shape.cells
                        && !ms.is_empty()
                        && !group.iter().filter_map(|&c| clusters.get(c)).any(|o| {
                            o.1 > *full && cs.iter().zip(&o.0).all(|(a, b)| a.is_none() || a == b)
                        })
                        && eligible(lp, s, ms)
                })
            })
            .collect();
        if active.len() < 2 {
            continue;
        }
        // Per-cell `(total, pattern -> count)` weighted by original cluster.
        let mut stats: Vec<(usize, HashMap<&str, usize>)> =
            vec![(0, HashMap::default()); shape.cells];
        for &s in group {
            if let (Some(&(_, cs)), Some(&w)) = (orig.get(s), weights.get(s)) {
                for ((tot, map), pat) in stats.iter_mut().zip(cs) {
                    if let Some(p) = pat.as_deref().filter(|&p| p != DERIVED) {
                        *tot += w;
                        *map.entry(p).or_default() += w;
                    }
                }
            }
        }
        // Joint `(compat, obs)` cached by `(cell, pattern)` of all real shared cells.
        let mut joint: HashMap<Vec<(usize, &str)>, (usize, usize)> = HashMap::default();
        let mut entry = |a: usize, b: usize, cls: &[PartialCluster<'a>]| {
            let (lo, hi) = (a.min(b), a.max(b));
            let (clo, chi) = (cls.get(lo)?, cls.get(hi)?);
            if clo.2.is_empty() || chi.2.is_empty() {
                return None;
            }
            shared.clear();
            let (mut lo_only, mut hi_only, mut minority) = (false, false, false);
            for (c, ((pa, pb), (tot, map))) in clo.0.iter().zip(&chi.0).zip(&stats).enumerate() {
                let real = |p: &str| shape.lemma_cell != Some(c) && p != DERIVED;
                match (*pa, *pb) {
                    (Some(a), Some(b)) if a != b => return None,
                    (Some(a), Some(_)) if real(a) => shared.push((c, a)),
                    (Some(p), None) | (None, Some(p)) if real(p) => {
                        lo_only |= pa.is_some();
                        hi_only |= pb.is_some();
                        if let Some(&cnt) = map.get(p) {
                            minority |= MERGE_HALF * cnt <= *tot;
                        }
                    }
                    _ => {} // Both empty, equal lemma/`DERIVED`, or non-real contribution.
                }
            }
            if shared.is_empty() || !lo_only || !hi_only {
                return None;
            }
            let (compat, obs) = joint.get(shared.as_slice()).copied().unwrap_or_else(|| {
                let (mut compat, mut obs) = (0, 0);
                for &s in group {
                    if let (Some(&(_, cs)), Some(&w)) = (orig.get(s), weights.get(s))
                        && let Some(ok) = shared.iter().try_fold(true, |ok, &(c, pat)| {
                            cs.get(c)
                                .and_then(Option::as_deref)
                                .filter(|&p| p != DERIVED)
                                .map(|p| ok && p == pat)
                        })
                    {
                        obs += w;
                        compat += usize::from(ok) * w;
                    }
                }
                let res = if obs == 0 { (1, 1) } else { (compat, obs) };
                joint.insert(shared.clone(), res);
                res
            });
            if minority && MERGE_HALF * compat > obs {
                return None;
            }
            let share = (compat as u128 * 1_000_000) / obs.max(1) as u128;
            let sc = (shared.len(), Reverse(share), clo.2.len() + chi.2.len());
            Some((sc, Reverse(lo), Reverse(hi), clo.1, chi.1))
        };

        let mut edges = Vec::new();
        for (idx, &a) in active.iter().enumerate() {
            for &b in active.get(idx + 1..).into_iter().flatten() {
                edges.extend(entry(a, b, clusters));
            }
        }
        let mut heap = BinaryHeap::from(edges);
        while let Some((_, Reverse(a), Reverse(b), fa, fb)) = heap.pop() {
            if let Some((l, r)) = clusters.split_at_mut_checked(b)
                && let (Some(ca), Some(cb)) = (l.get_mut(a), r.first_mut())
                && ca.1 == fa
                && cb.1 == fb
                && !ca.2.is_empty()
                && !cb.2.is_empty()
                && accept(a, b, ca, cb)
            {
                for (slot, pb) in ca.0.iter_mut().zip(&cb.0) {
                    if slot.is_none() && pb.is_some() {
                        *slot = *pb;
                        ca.1 += 1;
                    }
                }
                ca.2.append(&mut cb.2);
                any_merged = true;
                if ca.1 < shape.cells {
                    for &other in active.iter().filter(|&&o| o != a) {
                        heap.extend(entry(a, other, clusters));
                    }
                }
            }
        }
    }
    any_merged
}

/// Merge compatible partial signatures of the same lemma pattern (`{A,B} + {B,C}
/// → {A,B,C}`), leaving strict subsets to [`paradigms`]'s ending-based completion.
///
/// Per lemma group (`G` signatures, `p` partial, `k` active partial, `C` cells):
/// active filtering is `O(p·G·C)`; pair scoring does `O(k²)` checks (`O(k²·(C +
/// log k))` with the heap), and joint evidence is counted once per distinct
/// `(shared cells, patterns)` key (`O(q·G·C)`, where `q ≤ k²`).
fn merge_partial(
    words: &[Word],
    analyses: &[Analyzed],
    shape: &Shape,
    signatures: &mut Vec<Signature>,
    own: &mut [usize],
) {
    let has_gap = |(_, c): &Signature| c.iter().any(Option::is_none);
    if signatures.len() < 2 || !signatures.iter().any(has_gap) {
        return;
    }
    let orig = std::mem::take(signatures);
    let mut clusters: Vec<PartialCluster<'_>> = orig
        .iter()
        .map(|(_, cs)| {
            let cells: Vec<_> = cs.iter().map(Option::as_deref).collect();
            let full = cells.iter().flatten().count();
            (cells, full, Vec::new())
        })
        .collect();
    for (i, &s) in own.iter().enumerate() {
        if let Some(cl) = clusters.get_mut(s) {
            cl.2.push(i);
        }
    }
    let builds_sig = |lp: &str, i: usize| -> bool {
        words.get(i).zip(analyses.get(i)).is_some_and(|(w, an)| {
            pattern::bind(lp, &w.letters).is_some_and(|stems| {
                an.cells
                    .iter()
                    .enumerate()
                    .all(|(c, p)| match p.as_deref().map(usual) {
                        None => w.cells.get(c).is_none_or(Vec::is_empty),
                        Some(DERIVED) => true,
                        Some(p) => {
                            let built = pattern::fill(p, &stems);
                            w.cells.get(c).is_some_and(|fs| {
                                !fs.is_empty() && fs.iter().all(|f| built == f.letters)
                            })
                        }
                    })
            })
        })
    };
    let orig_refs: Vec<(&str, &[Option<String>])> = orig
        .iter()
        .map(|(lp, cs)| (lp.as_str(), cs.as_slice()))
        .collect();
    let any_merged = merge_partial_clusters(
        shape,
        &orig_refs,
        &mut clusters,
        |lp, _, ms| ms.iter().all(|&i| builds_sig(lp, i)),
        |_, _, _, _| true,
    );
    if !any_merged {
        *signatures = orig;
        return;
    }
    let mut seen: HashMap<Signature, usize> = HashMap::default();
    for ((cs, _, ms), (lp, _)) in clusters.into_iter().zip(&orig) {
        if !ms.is_empty() {
            let cells = cs.into_iter().map(|p| p.map(str::to_string)).collect();
            let sig = (lp.clone(), cells);
            let id = *seen.entry(sig.clone()).or_insert_with(|| {
                signatures.push(sig);
                signatures.len() - 1
            });
            for i in ms {
                if let Some(slot) = own.get_mut(i) {
                    *slot = id;
                }
            }
        }
    }
}

/// Merge compatible partial paradigms of the same lemma pattern after sound
/// laws (especially harmony) have collapsed formerly contradictory endings
/// (e.g. `~ban` / `~ben` → `~bAn`), using [`merge_partial_clusters`] while
/// preserving referral-derived (`DERIVED`) cells and verifying monotonically
/// that no member word loses a built form or gains an attested mismatch under
/// `program`.
fn merge_partial_paradigms<'s>(
    orthography: &Orthography<'_>,
    law_words: &[crate::laws::Word<'_>],
    analyses: &[Analyzed],
    shape: &Shape,
    program: Option<&sound_law::Program<'_>>,
    paradigms: Vec<Paradigm<'s>>,
    mut assignment: Vec<u16>,
) -> (Vec<Paradigm<'s>>, Vec<u16>) {
    let n_pars = paradigms.len();
    if n_pars < 2 || shape.cells == 0 {
        return (paradigms, assignment);
    }
    let mut members_by_par: Vec<Vec<usize>> = vec![Vec::new(); n_pars];
    for (w, &p) in assignment.iter().enumerate() {
        if let Some(ms) = members_by_par.get_mut(usize::from(p)) {
            ms.push(w);
        }
    }
    let raw_cells: Vec<Vec<Option<String>>> = paradigms
        .iter()
        .zip(&members_by_par)
        .map(|(p, ms)| {
            let mut cs: Vec<Option<String>> = p
                .table
                .split('\t')
                .take(shape.cells)
                .enumerate()
                .map(|(c, pat)| {
                    if pat.is_empty() {
                        None
                    } else if pat == DERIVED {
                        // Distinguish explicit referral-derived cells (which
                        // `law_words` masks out) from genuinely unobserved cells.
                        let referred = ms.iter().any(|&w| {
                            analyses
                                .get(w)
                                .and_then(|a| a.cells.get(c))
                                .and_then(Option::as_deref)
                                == Some(DERIVED)
                        });
                        referred.then(|| DERIVED.to_string())
                    } else {
                        Some(pat.to_string())
                    }
                })
                .collect();
            cs.resize(shape.cells, None);
            cs
        })
        .collect();
    if !raw_cells.iter().any(|cs| cs.iter().any(Option::is_none)) {
        return (paradigms, assignment);
    }
    let mut clusters: Vec<PartialCluster<'_>> = raw_cells
        .iter()
        .zip(members_by_par)
        .map(|(cs, ms)| {
            let cells: Vec<Option<&str>> = cs.iter().map(Option::as_deref).collect();
            let full = cells.iter().flatten().count();
            (cells, full, ms)
        })
        .collect();
    let orig_refs: Vec<(&str, &[Option<String>])> = paradigms
        .iter()
        .zip(&raw_cells)
        .map(|(par, cs)| (par.lemma.as_ref(), cs.as_slice()))
        .collect();
    let eligible = |s: usize| {
        paradigms.get(s).is_some_and(|par| {
            par.parent.is_none()
                && par.affix.is_none()
                && par.reads.is_none()
                && par.stems.is_empty()
        })
    };
    let mut current: Vec<Paradigm<'s>> = paradigms.clone();
    let any_merged = merge_partial_clusters(
        shape,
        &orig_refs,
        &mut clusters,
        |_, s, _| eligible(s),
        |a, b, ca, cb| {
            let (Some(cur_a), Some(cur_b)) = (current.get(a), current.get(b)) else {
                return false;
            };
            let table: String =
                ca.0.iter()
                    .zip(&cb.0)
                    .map(|(pa, pb)| format!("{}\t", pa.or(*pb).unwrap_or(DERIVED)))
                    .collect();
            let trial = Paradigm {
                name: cur_a.name.clone(),
                words: u32::try_from(ca.2.len() + cb.2.len()).unwrap_or(u32::MAX),
                lemma: cur_a.lemma.clone(),
                parent: None,
                inherent: Cow::Borrowed(&[]),
                table: Cow::Owned(table),
                stems: Cow::Borrowed(""),
                reads: None,
                affix: None,
            };
            let compatible = |members: &[usize], base: &Paradigm<'_>, old: &[Option<&str>]| {
                members.iter().all(|&w| {
                    let Some(lw) = law_words.get(w) else {
                        return false;
                    };
                    let added_attested = old
                        .iter()
                        .zip(&ca.0)
                        .zip(&cb.0)
                        .enumerate()
                        .filter(|&(c, ((was, pa), pb))| {
                            was.is_none()
                                && pa.or(*pb).is_some_and(|p| p != DERIVED)
                                && lw.forms.get(c).is_some_and(Option::is_some)
                        })
                        .count();
                    builds(orthography, &current, program, &trial, lw)
                        >= builds(orthography, &current, program, base, lw) + added_attested
                })
            };
            if !compatible(&ca.2, cur_a, &ca.0) || !compatible(&cb.2, cur_b, &cb.0) {
                return false;
            }
            if let Some(slot) = current.get_mut(a) {
                *slot = trial;
            }
            true
        },
    );
    if !any_merged {
        return (paradigms, assignment);
    }
    // Deduplicate surviving eligible paradigms whose independent merges
    // converged to the same `(lemma, table)`, then write each surviving
    // cluster's destination directly into `assignment`.
    let mut seen: HashMap<(&str, &str), usize> = HashMap::default();
    for (p, (_, _, ms)) in clusters.iter().enumerate() {
        if ms.is_empty() {
            continue;
        }
        let dest = if eligible(p)
            && let Some(par) = current.get(p)
        {
            *seen
                .entry((par.lemma.as_ref(), par.table.as_ref()))
                .or_insert(p)
        } else {
            p
        };
        if let Ok(d) = u16::try_from(dest) {
            for &w in ms {
                if let Some(slot) = assignment.get_mut(w) {
                    *slot = d;
                }
            }
        }
    }
    crate::laws::drop_empty(current, assignment)
}

/// The lemma patterns of `by_last` (see [`paradigms`]) that `letters`
/// fits, longest ending first, with its stems.
fn fitting<'a>(
    by_last: &'a HashMap<&'a str, Vec<&'a str>>,
    letters: &'a str,
) -> impl Iterator<Item = (&'a str, pattern::Stems<'a>)> {
    choose::endings(letters)
        .chain(std::iter::once(""))
        .filter_map(|e| by_last.get(e))
        .flatten()
        .filter_map(|&lp| Some((lp, pattern::bind(lp, letters)?)))
}

/// Per paradigm, the inherent feature values (its gender) nineteen in
/// twenty of its words that have one share (at least [`MIN_WORDS`]).
fn inherent(words: &[Word], assignment: &[u16], paradigms: &mut [Paradigm<'_>]) {
    let mut counts: BTreeMap<(u16, u8, u8), u32> = BTreeMap::new();
    for (w, &p) in words.iter().zip(assignment) {
        for (f, &v) in w.inherent.iter().enumerate() {
            if let (Ok(f), true) = (u8::try_from(f), v != u8::MAX) {
                *counts.entry((p, f, v)).or_default() += 1;
            }
        }
    }
    let features = words.first().map_or(0, |w| w.inherent.len());
    for (p, paradigm) in paradigms.iter_mut().enumerate() {
        let Ok(p) = u16::try_from(p) else { continue };
        let values = (0..features).filter_map(|f| {
            let f = u8::try_from(f).ok()?;
            let of = counts.range((p, f, 0)..=(p, f, u8::MAX));
            let total: u32 = of.clone().map(|(_, n)| n).sum();
            let (&(_, _, v), &n) = of.max_by_key(|(_, n)| **n)?;
            (20 * n >= 19 * total && n >= MIN_WORDS).then_some((f, v))
        });
        paradigm.inherent = Cow::Owned(values.collect());
    }
}

/// The stems each word of `words` the grammar builds with the wrong letters
/// (`letters`: per word, per cell) may list, as [`crate::stems::listed`]
/// finds them: `(word, slot, stem, table)`, by name.
fn listed_stems(
    grammar: &Grammar<'_, u16, u16, u8>,
    words: &[Word],
    letters: &HashMap<&str, Vec<bool>>,
    prices: &crate::bits::Prices,
) -> Vec<flexion::ListedStem> {
    let mine: Vec<(&Word, &Vec<bool>)> = words
        .iter()
        .filter_map(|w| Some((w, letters.get(w.key.as_str())?)))
        .collect();
    let mut out: Vec<flexion::ListedStem> = crate::par::map(&mine, |&(w, flags)| {
        let word = crate::stems::Wrong {
            key: &w.key,
            cells: (0..w.cells.len())
                .map(|c| {
                    let f = first_form(w, c)?;
                    Some((f, flags.get(c).copied().unwrap_or(false)))
                })
                .collect(),
        };
        crate::stems::listed(grammar, &word, prices)
            .into_iter()
            .filter_map(|(s, stem, t)| {
                let (slot, table) = (grammar.slots.get(s)?, grammar.tables.get(t)?);
                Some((
                    w.key.clone(),
                    slot.name.to_string(),
                    stem,
                    table.name.to_string(),
                ))
            })
            .collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect();
    out.sort();
    out
}

/// The forms listed for the words with `wrong` forms (`(key, cell, form)`,
/// sorted) when they list `stems`, and for the words `made` of others:
/// those no relation tells from another listed or built one, then those
/// told wrong, until none is (see [`settle`]); every word listing anything
/// added to `unsure`.
fn listing(
    grammar: &mut Grammar<'_, u16, u16, u8>,
    stems: &[flexion::ListedStem],
    wrong: &[(String, usize, String)],
    (lexemes, words): (&[Entry], &[Word]),
    made: &dyn Fn(&Word) -> bool,
    unsure: &mut crate::HashSet<String>,
    stated: &str,
) -> Vec<(String, usize, String)> {
    grammar.irregular = flexion::Irregular::new(&[], stems);
    let wrong = rebuilt(grammar, words, stems, wrong.to_vec());
    unsure.extend(wrong.iter().map(|(k, _, _)| k.clone()));
    let mut irregular = roots(grammar, &wrong);
    let converged = settle(
        grammar,
        &mut irregular,
        stems,
        lexemes,
        words,
        unsure,
        stated,
    );
    let made_wrong = self::irregular(grammar, lexemes, words, made, stated);
    if converged && made_wrong.is_empty() {
        return irregular;
    }
    unsure.extend(made_wrong.iter().map(|(k, _, _)| k.clone()));
    irregular.extend(made_wrong);
    settle(
        grammar,
        &mut irregular,
        stems,
        lexemes,
        words,
        unsure,
        stated,
    );
    irregular
}

/// The compounds (see `compound`) listed (their forms, stems or paradigm)
/// whose last part's listing builds them as well: their listing taken
/// back, as the irregular forms and stems that are left.
fn prune(
    grammar: &mut Grammar<'_, u16, u16, u8>,
    irregular: Vec<(String, usize, String)>,
    stems: Vec<flexion::ListedStem>,
    (lexemes, words): (&[Entry], &[Word]),
    compound: &dyn Fn(&Word) -> bool,
    stated: &str,
) -> (Vec<(String, usize, String)>, Vec<flexion::ListedStem>) {
    let anchored = |key: &str| format!("{}{key}", flexion::WORD_END);
    let listed: crate::HashSet<&str> = irregular
        .iter()
        .map(|(k, _, _)| k.as_str())
        .chain(stems.iter().map(|(k, _, _, _)| k.as_str()))
        .collect();
    let tried: crate::HashSet<String> = words
        .iter()
        .filter(|w| compound(w))
        .filter(|w| {
            listed.contains(w.key.as_str())
                || grammar.paradigm.listed(&anchored(&w.key)).next().is_some()
        })
        .map(|w| w.key.clone())
        .collect();
    let (back, kept): (Vec<_>, Vec<_>) = irregular
        .into_iter()
        .partition(|(k, _, _)| tried.contains(k));
    let (back_stems, kept_stems): (Vec<_>, Vec<_>) = stems
        .into_iter()
        .partition(|(k, _, _, _)| tried.contains(k));
    let exceptions = grammar.paradigm.exceptions.to_mut();
    let (back_exceptions, kept_exceptions): (Vec<_>, Vec<_>) =
        exceptions.drain(..).partition(|(k, _)| {
            k.strip_prefix(flexion::WORD_END)
                .is_some_and(|k| tried.contains(k))
        });
    *exceptions = kept_exceptions;
    grammar.irregular = flexion::Irregular::new(&kept, &kept_stems);
    // Those its last part builds wrong keep their listing.
    let wrong: crate::HashSet<String> =
        self::irregular(grammar, lexemes, words, |w| tried.contains(&w.key), stated)
            .into_iter()
            .map(|(k, _, _)| k)
            .collect();
    let mut irregular = kept;
    irregular.extend(back.into_iter().filter(|(k, _, _)| wrong.contains(k)));
    irregular.sort();
    let mut stems = kept_stems;
    stems.extend(
        back_stems
            .into_iter()
            .filter(|(k, _, _, _)| wrong.contains(k)),
    );
    stems.sort();
    grammar
        .paradigm
        .exceptions
        .to_mut()
        .extend(back_exceptions.into_iter().filter(|(k, _)| {
            k.strip_prefix(flexion::WORD_END)
                .is_some_and(|k| wrong.contains(k))
        }));
    tidy(&mut grammar.paradigm);
    grammar.irregular = flexion::Irregular::new(&irregular, &stems);
    (irregular, stems)
}

/// The stems of `stems` the words listing them keep: those whose listing on
/// them (`on_stems`: the forms still listed, `(word, cell, form)`) costs
/// fewer bits with the stems than the word's listing of `forms` only; a
/// word judged with the words made of it (`base`: the word a word is made
/// of, or itself), which take its stems. An ending table is kept where the
/// words built with it save more than stating it costs; a word using a
/// table not kept lists its forms.
fn cheaper(
    grammar: &Grammar<'_, u16, u16, u8>,
    forms: &[(String, usize, String)],
    on_stems: &[(String, usize, String)],
    stems: Vec<flexion::ListedStem>,
    prices: &crate::bits::Prices,
    base: &dyn Fn(&str) -> String,
) -> Vec<flexion::ListedStem> {
    let refs = crate::bits::log2(grammar.slots.len()) + crate::bits::log2(grammar.tables.len());
    let mut bits: HashMap<String, (f64, f64)> = HashMap::default();
    for (k, _, f) in forms {
        bits.entry(base(k)).or_default().0 += prices.listed(f);
    }
    for (k, _, f) in on_stems {
        bits.entry(base(k)).or_default().1 += prices.listed(f);
    }
    for (k, _, stem, _) in &stems {
        bits.entry(base(k)).or_default().1 += prices.text(stem) + refs;
    }
    // What stating each table costs: an item, and its patterns.
    let cost = |slot: &str, name: &str| -> f64 {
        let s = grammar.slots.iter().position(|s| s.name == slot);
        let table = grammar
            .tables
            .iter()
            .find(|t| Some(usize::from(t.slot)) == s && t.name == name);
        table.map_or(0.0, |t| {
            crate::bits::ITEM + t.table.split('\t').map(|p| prices.text(p)).sum::<f64>()
        })
    };
    let mut on: crate::HashSet<String> = bits
        .iter()
        .filter(|(_, b)| b.1 < b.0)
        .map(|(k, _)| k.clone())
        .collect();
    // Tables that don't pay go, from the one saving least, until all pay.
    loop {
        let mut saved: BTreeMap<(&str, &str), (f64, crate::HashSet<String>)> = BTreeMap::new();
        for (k, slot, _, name) in &stems {
            let group = base(k);
            if !on.contains(&group) {
                continue;
            }
            let entry = saved.entry((slot.as_str(), name.as_str())).or_default();
            if entry.1.insert(group.clone()) {
                entry.0 += bits.get(&group).map_or(0.0, |b| b.0 - b.1);
            }
        }
        let worst = saved
            .iter()
            .map(|(t, (s, groups))| (s - cost(t.0, t.1), t, groups))
            .filter(|(net, ..)| *net <= 0.0)
            .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        let Some((_, _, groups)) = worst else { break };
        for g in groups.clone() {
            on.remove(&g);
        }
    }
    stems
        .into_iter()
        .filter(|(k, ..)| on.contains(&base(k)))
        .collect()
}

/// The forms `wrong` (`(key, cell, form)`, sorted) and those of the cells
/// listed `stems` build, as the grammar now builds them: those still built
/// with the wrong letters (a form only stressed wrong is checked later).
fn rebuilt(
    grammar: &Grammar<'_, u16, u16, u8>,
    words: &[Word],
    stems: &[flexion::ListedStem],
    wrong: Vec<(String, usize, String)>,
) -> Vec<(String, usize, String)> {
    let o = &grammar.orthography;
    let by_key: HashMap<&str, &Word> = words.iter().map(|w| (w.key.as_str(), w)).collect();
    let mut out: Vec<(String, usize, String)> = wrong
        .into_iter()
        .filter(|(k, c, f)| {
            grammar
                .stem_form(k, *c)
                .is_none_or(|b| b != o.read(f).letters)
        })
        .collect();
    for (key, slot, _, _) in stems {
        let (Some(w), Some(slot)) = (
            by_key.get(key.as_str()),
            grammar.slots.iter().find(|s| &s.name == slot),
        ) else {
            continue;
        };
        for &c in slot.cells.iter() {
            let c = usize::from(c);
            let Some(form) = w.cells.get(c).and_then(|fs| fs.first()) else {
                continue;
            };
            if grammar.stem_form(key, c).is_some_and(|b| b != form.letters) {
                let written = o.write(&form.letters, form.stress, flexion::Casing::Lower);
                out.push((key.clone(), c, written));
            }
        }
    }
    out.sort();
    out.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
    out
}

/// How many times the forms derivations from listed forms get wrong are
/// listed, at most.
const ROUNDS: usize = 8;

/// List `irregular`, then add forms still built wrong for `keys` (including
/// stress). Return whether there are no further failures.
fn settle(
    grammar: &mut Grammar<'_, u16, u16, u8>,
    irregular: &mut Vec<(String, usize, String)>,
    stems: &[flexion::ListedStem],
    lexemes: &[Entry],
    words: &[Word],
    keys: &crate::HashSet<String>,
    stated: &str,
) -> bool {
    for round in 0..ROUNDS {
        irregular.sort();
        grammar.irregular = flexion::Irregular::new(irregular, stems);
        let more = self::irregular(grammar, lexemes, words, |w| keys.contains(&w.key), stated);
        if more.is_empty() {
            return true;
        }
        if more.iter().all(|row| irregular.binary_search(row).is_ok()) {
            // Irregular::new dedups by (word, cell), so every remaining round
            // finds the same failures. Keep their multiplicity for cheaper(),
            // which prices rows rather than canonical entries.
            for _ in round..ROUNDS {
                irregular.extend(more.iter().cloned());
            }
            irregular.sort();
            return false;
        }
        irregular.extend(more);
    }
    irregular.sort();
    grammar.irregular = flexion::Irregular::new(irregular, stems);
    false
}

/// Whether relation `r` tells the forms of the words whose form of the cell
/// it comes from is `wrong` (sorted) right as often as their paradigm does.
fn tells_listed(
    r: &Relation<'_>,
    wrong: &[(String, usize, String)],
    words: &[Word],
    smoothing: f32,
    laws: Option<&sound_law::Program<'_>>,
) -> bool {
    let (Some(from), cell) = (r.source(), usize::from(r.cell)) else {
        return false;
    };
    let is_wrong = |key: &str, c: usize| {
        wrong
            .binary_search_by(|(k, x, _)| (k.as_str(), *x).cmp(&(key, c)))
            .is_ok()
    };
    let (mut told, mut built) = (0usize, 0usize);
    for w in words.iter().filter(|w| is_wrong(&w.key, from)) {
        let (Some(source), Some(want)) = (first_form(w, from), first_form(w, cell)) else {
            continue;
        };
        told += usize::from(r.told(source, smoothing, laws).is_some_and(|t| t.0 == want));
        built += usize::from(!is_wrong(&w.key, cell));
    }
    told >= built
}

/// Of `listed` forms (`(word, cell, form)`, sorted), those no relation
/// tells from another listed form of the word, or one told so in turn.
fn roots(
    grammar: &Grammar<'_, u16, u16, u8>,
    listed: &[(String, usize, String)],
) -> Vec<(String, usize, String)> {
    let order = crate::relations::order(&grammar.relations, grammar.total_cells());
    let mut out = Vec::with_capacity(listed.len());
    for word in listed.chunk_by(|a, b| a.0 == b.0) {
        let Some((key, _, _)) = word.first() else {
            continue;
        };
        let forms: BTreeMap<usize, &String> = word.iter().map(|(_, c, f)| (*c, f)).collect();
        let built = |c: usize| grammar.stem_form(key, c);
        for c in word_roots(grammar, &order, &forms, &built) {
            if let Some(&form) = forms.get(&c) {
                out.push((key.clone(), c, form.clone()));
            }
        }
    }
    out.sort();
    out
}

/// Of a word's listed `forms` (by cell), the cells no relation tells from
/// another listed form of the word, or from a form `built` on a stem it
/// lists, or one told so in turn (`order`: the cells, each after the one it
/// is told from).
fn word_roots(
    grammar: &Grammar<'_, u16, u16, u8>,
    order: &[usize],
    forms: &BTreeMap<usize, &String>,
    built: &dyn Fn(usize) -> Option<String>,
) -> Vec<usize> {
    let mut out = Vec::new();
    // Per cell, the letters the word has there: listed, built, or told.
    let mut have: BTreeMap<usize, String> = BTreeMap::new();
    for &c in order {
        let told = grammar.relation(c).filter(|r| r.listed).and_then(|r| {
            let source = have.get(&r.source()?)?;
            r.told(source, grammar.smoothing, grammar.laws.as_ref())
                .map(|t| t.0)
        });
        // A form built on a listed stem is the cell's unless a form is listed
        // (relations tell no cell a stem builds); it tells others as a
        // listed one.
        let on_stem = built(c);
        let listed = forms.get(&c).map(|&form| {
            let letters = grammar.orthography.read(form).letters;
            if on_stem.is_some() || told.as_ref() != Some(&letters) {
                out.push(c);
            }
            letters
        });
        if let Some(letters) = listed.or(on_stem).or(told) {
            have.insert(c, letters);
        }
    }
    out
}

/// The fewest words a paradigm or a stress pattern is learned from.
const MIN_WORDS: u32 = 3;

/// Paradigms the laws left with fewer than MIN_WORDS words go: each of their
/// words inflects like the paradigm (of those kept) building the most of its
/// forms, the others listed.
fn rehome<'s>(
    orthography: &Orthography<'_>,
    words: &[crate::laws::Word<'_>],
    paradigms: Vec<Paradigm<'s>>,
    mut assignment: Vec<u16>,
    laws: Option<&sound_law::Program<'_>>,
) -> (Vec<Paradigm<'s>>, Vec<u16>) {
    let kept: Vec<bool> = (0..paradigms.len())
        .map(|p| assignment.iter().filter(|&&a| usize::from(a) == p).count() >= MIN_WORDS as usize)
        .collect();
    for (w, slot) in words.iter().zip(assignment.iter_mut()) {
        if kept.get(usize::from(*slot)) == Some(&true) {
            continue;
        }
        let built = |par: &Paradigm<'_>| builds(orthography, &paradigms, laws, par, w);
        let best = paradigms
            .iter()
            .zip(&kept)
            .enumerate()
            .filter(|(_, (_, kept))| **kept)
            .map(|(p, (par, _))| (built(par), std::cmp::Reverse(p)))
            .max()
            .filter(|&(n, _)| n > 0);
        if let Some((_, std::cmp::Reverse(p))) = best
            && let Ok(p) = u16::try_from(p)
        {
            *slot = p;
        }
    }
    crate::laws::drop_empty(paradigms, assignment)
}

/// Each paradigm's table, with the cells its relation tells from the
/// paradigm's own form of a cell of the same stem slot (`slot_of`) with its
/// one change derived, where the forms
/// of its words the relation tells wrong and the pattern right cost fewer
/// bits listed, less those it tells right and the pattern wrong, than the
/// pattern stated (Finnish `talossani`: `talossa` and `ni`, for every noun).
fn derive(
    grammar: &Grammar<'_, u16, u16, u8>,
    assigned: &[(&Word, u16)],
    prices: &crate::bits::Prices,
    smoothing: f32,
    slot_of: &[Option<u16>],
) -> Vec<String> {
    let (orthography, paradigms, laws) = (
        &grammar.orthography,
        &grammar.paradigms,
        grammar.laws.as_ref(),
    );
    let mut members: Vec<Vec<&Word>> = vec![Vec::new(); paradigms.len()];
    for &(w, p) in assigned {
        if let Some(m) = members.get_mut(usize::from(p)) {
            m.push(w);
        }
    }
    let mut tables = Vec::with_capacity(paradigms.len());
    for (paradigm, words) in paradigms.iter().zip(&members) {
        let mut cells: Vec<String> = paradigm.table.split('\t').map(str::to_string).collect();
        let stems: Vec<Option<pattern::Stems<'_>>> = words
            .iter()
            .map(|w| paradigm.stems(orthography, &w.letters))
            .collect();
        // A relation with one change makes every word's form the same way:
        // a held-out word's too (one choosing by ending may not).
        for r in grammar
            .relations
            .iter()
            .filter(|r| r.analogy.is_none() && r.changes.len() == 1)
        {
            let (c, Some(s)) = (usize::from(r.cell), r.source()) else {
                continue;
            };
            // A word listing a stem builds the cell on it: told from a cell
            // of another slot, it would be built on that slot's.
            if slot_of.get(c) != slot_of.get(s) {
                continue;
            }
            let Some(stated) = cells
                .get(c)
                .filter(|m| !m.is_empty() && m.as_str() != DERIVED && !m.contains('|'))
            else {
                continue;
            };
            // Per word with both forms, whether each way builds it, and
            // what listing it costs; judged on a word at least.
            let judged: Vec<(bool, bool, f64)> = words
                .iter()
                .zip(&stems)
                .filter_map(|(w, stems)| {
                    let (from, form) = (first_form(w, s)?, first_form(w, c)?);
                    let told = r.told(from, smoothing, laws);
                    let built = stems.as_ref().and_then(|stems| {
                        let built = paradigm.built(paradigms, laws, c, stems);
                        built.into_iter().next().map(|b| b.0)
                    });
                    Some((
                        told.is_some_and(|t| t.0 == form),
                        built.as_deref() == Some(form),
                        prices.listed(form),
                    ))
                })
                .collect();
            let cost: f64 = judged
                .iter()
                .map(|&(told, built, listed)| match (told, built) {
                    (false, true) => listed,
                    (true, false) => -listed,
                    _ => 0.0,
                })
                .sum();
            if !judged.is_empty()
                && cost < prices.text(stated)
                && let Some(slot) = cells.get_mut(c)
            {
                *slot = DERIVED.to_string();
            }
        }
        tables.push(cells.join("\t"));
    }
    tables
}

/// The share of the words ending in another word (behind at least
/// [`flexion::FRONT_LETTERS`] letters) that must have its forms, their
/// front kept, for words to inflect their last part.
const HEAD_SHARE: f64 = 0.9;
/// The fewest such words, for that.
const HEAD_WORDS: usize = 20;
/// The most letters a last part is required to have.
const HEAD_MOST: usize = 8;
/// The fewest words ending in a word, for it alone to be a head (see
/// [`heads`]).
const HEAD_OWN: usize = 2;

/// Which words a word ending in one inflects as (compounds, Finnish
/// `aavameri` as `meri`), of those `irregular` accepts: every one of at
/// least so many letters, the fewest for which [`HEAD_SHARE`] of the words
/// ending in a word that long have that word's forms, their front kept,
/// in every cell both have (none if no length does), but those `listed`
/// accepts whose own words, at least [`HEAD_OWN`], don't (Latin `capitālis`,
/// `digitālis`, `hospitālis` aren't `Ītalis`'s compounds); and, of the
/// shorter ones (or all, where no length does), each word that
/// [`HEAD_SHARE`] of the words ending in it, at least [`HEAD_OWN`], inflect
/// as (German `Schein`: `Fahrschein`, `Führerschein`).
///
/// Of the other last members (see [`last_members`]), those `missed` (the rules
/// would build a new compound of one wrong as a word of its own, see
/// [`missed`]) are `words` too: a word ending in one inflects as it,
/// listed or not (Finnish `arvomerkintä` as `merkintä`, its last member
/// deciding its harmony).
fn heads<'a>(
    words: &[Word],
    cells: usize,
    irregular: &dyn Fn(&str) -> bool,
    listed: &dyn Fn(&str) -> bool,
    split: &dyn Fn(&str) -> bool,
    members: &Members<'_>,
    missed: &dyn Fn(&str) -> bool,
) -> flexion::Heads<'a> {
    let by_key: HashMap<&str, &Word> = words.iter().map(|w| (w.key.as_str(), w)).collect();
    // Per word ending in a listed one: the longest such, its letters,
    // whether the word inflects as it, and whether it is one `irregular`
    // accepts.
    // A word a prefix splits isn't inflected as its last part (see
    // `flexion::Grammar::head`): it isn't counted.
    let found: Vec<(&str, usize, bool, bool)> = words
        .iter()
        .filter(|w| !w.key.contains('-') && !split(&w.key))
        .filter_map(|w| {
            let n = w.key.chars().count();
            let (at, head) = (flexion::FRONT_LETTERS..n).find_map(|i| {
                let (b, _) = w.key.char_indices().nth(i)?;
                Some((i, *by_key.get(w.key.get(b..)?)?))
            })?;
            if !listed(&head.key) {
                return None;
            }
            let same = front_kept(w, head, at, cells)?;
            Some((head.key.as_str(), n - at, same, irregular(&head.key)))
        })
        .collect();
    // Per length of the last part (the longest counted together), the words
    // and those that inflect as it.
    let mut by_length = [(0usize, 0usize); HEAD_MOST + 1];
    for &(_, letters, same, _) in found.iter().filter(|f| f.3) {
        if let Some(slot) = by_length.get_mut(letters.min(HEAD_MOST)) {
            *slot = (slot.0 + 1, slot.1 + usize::from(same));
        }
    }
    // Counts of words; exact as floats.
    #[allow(clippy::cast_precision_loss)]
    let holds = |&(n, same): &(usize, usize)| same as f64 >= HEAD_SHARE * n as f64;
    // The shortest length from which on every length's words do (those of
    // a length too few to judge, with the next).
    let least = (1..=HEAD_MOST)
        .find(|&least| {
            let mut pool = (0, 0);
            let mut all = 0;
            for &(n, same) in by_length.iter().skip(least) {
                pool = (pool.0 + n, pool.1 + same);
                all += n;
                if pool.0 >= HEAD_WORDS {
                    if !holds(&pool) {
                        return false;
                    }
                    pool = (0, 0);
                }
            }
            all >= HEAD_WORDS && holds(&pool)
        })
        .and_then(|least| u8::try_from(least).ok());
    // Each head by its own words: the shorter ones to be heads, the longer
    // ones, any listed, not to be.
    let mut by_head: BTreeMap<&str, (bool, usize, usize)> = BTreeMap::new();
    for &(head, letters, same, judged) in &found {
        let long = least.is_some_and(|least| letters >= usize::from(least));
        if !long && !judged {
            continue;
        }
        let slot = by_head.entry(head).or_insert((long, 0, 0));
        *slot = (long, slot.1 + 1, slot.2 + usize::from(same));
    }
    let (mut not, mut words) = (Vec::new(), Vec::new());
    for (head, (long, n, same)) in by_head {
        if n >= HEAD_OWN && holds(&(n, same)) != long {
            let list = if long { &mut not } else { &mut words };
            list.push(Cow::Owned(head.to_string()));
        }
    }
    let mut heads = flexion::Heads {
        least,
        not: Cow::Owned(not),
        words: Cow::Owned(words),
    };
    // The last members missed, that aren't heads already.
    // A last member is named only where it fixes more of the words ending
    // in it (those the rules build wrong, it right) than it breaks (those
    // the rules build right, it wrong).
    let helps = |head: &str| {
        members.ends.get(head).is_some_and(|ws| {
            let fixed = ws.iter().filter(|&&(w, same)| same && irregular(w)).count();
            let broken = ws
                .iter()
                .filter(|&&(w, same)| !same && !irregular(w))
                .count();
            fixed > broken
        })
    };
    let mut more: Vec<Cow<'a, str>> = (members.of.values())
        .filter(|(head, _)| {
            missed(head)
                && helps(head)
                && !(heads.inflects(head) && listed(head))
                && !heads.names(head)
        })
        .map(|(head, _)| Cow::Owned(head.to_string()))
        .collect();
    if !more.is_empty() {
        more.extend(heads.words.iter().cloned());
        more.sort();
        more.dedup();
        heads.words = Cow::Owned(more);
    }
    heads
}

/// The last members of the words made of two (compounds, Finnish
/// `arvomerkintä` of `arvo` and `merkintä`), validated on the words alone:
/// a word that words end in behind at least [`flexion::FRONT_LETTERS`]
/// letters, at least [`HEAD_OWN`] of them, [`HEAD_SHARE`] of which have
/// its forms, their front kept, in every cell both have. Not a word that
/// words only happen to end in (`isin` of superlatives, `punaisin`: theirs
/// aren't its forms).
#[derive(Debug, Default)]
pub(crate) struct Members<'w> {
    /// Per word made of one (it has its forms), by key: its last member's
    /// key (the longest), and the bytes of its front, which every form of
    /// it begins with.
    pub of: BTreeMap<&'w str, (&'w str, usize)>,
    /// The fronts most of them have (at most [`FRONTS`], the commonest
    /// first): what a new compound may begin with.
    pub fronts: Vec<&'w str>,
    /// Per validated last member, the words ending in it and whether each
    /// has its forms, its front kept.
    pub ends: BTreeMap<&'w str, Vec<(&'w str, bool)>>,
}

/// Per word key, which cells were misbuilt with wrong letters.
fn letters_wrong_by_word(
    checked: &[(String, usize, String, bool)],
    cells: usize,
) -> HashMap<&str, Vec<bool>> {
    let mut out: HashMap<&str, Vec<bool>> = HashMap::default();
    for (k, c, _, _) in checked.iter().filter(|e| e.3) {
        let flags = out.entry(k.as_str()).or_insert_with(|| vec![false; cells]);
        if let Some(f) = flags.get_mut(*c) {
            *f = true;
        }
    }
    out
}

/// Whether `w` has `head`'s forms behind its `at`-letter front; `None` if
/// the two words share no cell.
fn front_kept(w: &Word, head: &Word, at: usize, cells: usize) -> Option<bool> {
    let front: String = w.letters.chars().take(at).collect();
    let mut pairs = (0..cells)
        .filter_map(|c| Some((first_form(w, c)?, first_form(head, c)?)))
        .peekable();
    pairs.peek()?;
    Some(pairs.all(|(mine, theirs)| mine.strip_prefix(front.as_str()) == Some(theirs)))
}

/// The most fronts a last member is tried behind (see [`missed`]).
const FRONTS: usize = 8;

/// The words' last members (see [`Members`]); words a prefix splits
/// (`split`) or written in parts aren't made of them.
fn last_members<'w>(
    words: &'w [Word],
    cells: usize,
    split: &(dyn Fn(&str) -> bool + Sync),
) -> Members<'w> {
    let by_key: HashMap<&str, &Word> = words.iter().map(|w| (w.key.as_str(), w)).collect();
    // Per word, each word it ends in: its key, the letters before it, and
    // whether the word has its forms, its front kept.
    let ends: Vec<Vec<(&str, usize, bool)>> = crate::par::map(words, |w| {
        if w.key.contains(['-', ' ']) || split(&w.key) {
            return Vec::new();
        }
        let n = w.key.chars().count();
        (flexion::FRONT_LETTERS..n)
            .filter_map(|at| {
                let (b, _) = w.key.char_indices().nth(at)?;
                let head = *by_key.get(w.key.get(b..)?)?;
                let same = front_kept(w, head, at, cells).unwrap_or(false);
                Some((head.key.as_str(), at, same))
            })
            .collect()
    });
    let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for &(head, _, same) in ends.iter().flatten() {
        let slot = counts.entry(head).or_default();
        *slot = (slot.0 + 1, slot.1 + usize::from(same));
    }
    // Counts of words; exact as floats.
    #[allow(clippy::cast_precision_loss)]
    let validated = |head: &str| {
        counts
            .get(head)
            .is_some_and(|&(n, same)| n >= HEAD_OWN && same as f64 >= HEAD_SHARE * n as f64)
    };
    let of: BTreeMap<&str, (&str, usize)> = words
        .iter()
        .zip(&ends)
        .filter_map(|(w, ends)| {
            let &(head, at, _) = ends.iter().find(|e| e.2 && validated(e.0))?;
            let front = w.letters.char_indices().nth(at)?.0;
            Some((w.key.as_str(), (head, front)))
        })
        .collect();
    let mut by_head: BTreeMap<&str, Vec<(&str, bool)>> = BTreeMap::new();
    for (w, ends) in words.iter().zip(&ends) {
        for &(head, _, same) in ends.iter().filter(|e| validated(e.0)) {
            by_head
                .entry(head)
                .or_default()
                .push((w.key.as_str(), same));
        }
    }
    let mut fronts: BTreeMap<&str, usize> = BTreeMap::new();
    for (w, &(_, front)) in &of {
        if let Some(f) = by_key.get(w).and_then(|w| w.letters.get(..front)) {
            *fronts.entry(f).or_default() += 1;
        }
    }
    let mut fronts: Vec<(&str, usize)> = fronts.into_iter().collect();
    fronts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    Members {
        of,
        fronts: fronts.into_iter().take(FRONTS).map(|(f, _)| f).collect(),
        ends: by_head,
    }
}

/// The last members (see [`Members`]) whose new compounds the grammar
/// builds wrong as words of their own: behind one of the commonest fronts,
/// a form that isn't the front before the member's own. (The compounds the
/// grammar has seen tell little: its rules may name their very endings.)
fn missed<'w>(
    grammar: &Grammar<'_, u16, u16, u8>,
    words: &'w [Word],
    members: &Members<'w>,
) -> crate::HashSet<&'w str> {
    let by_key: HashMap<&str, &Word> = words.iter().map(|w| (w.key.as_str(), w)).collect();
    let heads: std::collections::BTreeSet<&str> =
        members.of.values().map(|(head, _)| *head).collect();
    let heads: Vec<&str> = heads.into_iter().collect();
    let o = &grammar.orthography;
    let wrong = crate::par::map(&heads, |head| {
        let Some(w) = by_key.get(head) else {
            return false;
        };
        members.fronts.iter().any(|front| {
            let word = format!("{front}{}", w.letters);
            let table = grammar.table(&word, &flexion::Known::default());
            (0..w.cells.len()).any(|c| {
                let top = table.get(c).and_then(|c| c.first());
                first_form(w, c).is_some_and(|form| {
                    let want = format!("{front}{form}");
                    !top.is_some_and(|t| crate::eval::same_form(o, &t.form, &want))
                })
            })
        })
    });
    heads
        .into_iter()
        .zip(wrong)
        .filter_map(|(head, wrong)| wrong.then_some(head))
        .collect()
}

/// How many of `w`'s forms `par` builds right.
fn builds(
    orthography: &Orthography<'_>,
    paradigms: &[Paradigm<'_>],
    laws: Option<&sound_law::Program<'_>>,
    par: &Paradigm<'_>,
    w: &crate::laws::Word<'_>,
) -> usize {
    let Some(stems) = par.stems(orthography, w.letters) else {
        return 0;
    };
    w.forms
        .iter()
        .enumerate()
        .filter(|&(c, f)| {
            let built = || par.built(paradigms, laws, c, &stems);
            f.is_some_and(|f| built().first().is_some_and(|(b, _)| b == f))
        })
        .count()
}

/// The training words by paradigm and by each of their endings (their last
/// letter, two, and so on to all of them), with the cells each has.
struct Evidence {
    words: HashMap<String, BTreeMap<u16, Vec<usize>>>,
    has: Vec<Vec<bool>>,
    keys: Vec<String>,
}

impl Evidence {
    fn new(words: &[Word], assignment: &[u16]) -> Self {
        let mut by: HashMap<String, BTreeMap<u16, Vec<usize>>> = HashMap::default();
        for (i, (w, &p)) in words.iter().zip(assignment).enumerate() {
            for n in 1..=w.letters.chars().count() {
                let mine = by.entry(last(&w.letters, n)).or_default();
                mine.entry(p).or_default().push(i);
            }
        }
        let has = words
            .iter()
            .map(|w| {
                (0..w.cells.len())
                    .map(|c| first_form(w, c).is_some())
                    .collect()
            })
            .collect();
        let keys = words.iter().map(|w| w.key.clone()).collect();
        Self {
            words: by,
            has,
            keys,
        }
    }

    /// The paradigm a word `w` of paradigm `now` votes for. `builds_all`
    /// checks whether a paradigm builds every observed form of `w`.
    /// Among paradigms that build those forms, prefer the one whose words
    /// sharing the longest ending with `w` most often have the cells it lacks.
    /// For example, singular-only `Monotheismus` fits both `Minderung`'s and
    /// `Chauvinismus`'s paradigms, but words like `Chauvinismus` supply the
    /// missing plural (`Chauvinismen`). With no such words, it stays.
    fn vote(&self, w: &Word, now: u16, mut builds_all: impl FnMut(u16) -> bool) -> u16 {
        let lacks: Vec<usize> = (0..w.cells.len())
            .filter(|&c| first_form(w, c).is_none())
            .collect();
        if lacks.is_empty() || !builds_all(now) {
            return now;
        }
        // How many of the cells the word lacks words `of` have.
        let cells = |of: &[usize]| -> usize {
            of.iter()
                .filter_map(|&v| self.has.get(v))
                .map(|has| lacks.iter().filter(|&&c| has.get(c) == Some(&true)).count())
                .sum()
        };
        for n in (1..=w.letters.chars().count()).rev() {
            let Some(of) = self.words.get(&last(&w.letters, n)) else {
                continue;
            };
            let mut by: Vec<(usize, u16)> = of
                .iter()
                .map(|(&p, words)| (cells(words), p))
                .filter(|&(n, _)| n > 0)
                .collect();
            by.sort_by_key(|&(n, p)| (std::cmp::Reverse(n), p));
            let mine = by.iter().find(|e| e.1 == now).map_or(0, |e| e.0);
            if let Some(&(_, p)) = by
                .iter()
                .take_while(|e| e.0 > mine)
                .find(|e| builds_all(e.1))
            {
                return p;
            }
            // Only the words ending as it does the most letters vote: a
            // shorter ending is another word's, not its.
            let others = of
                .values()
                .flatten()
                .any(|&v| self.keys.get(v).is_some_and(|k| *k != w.key));
            if mine > 0 || others {
                return now;
            }
        }
        now
    }
}

/// Per word, the paradigm that builds the most of its forms (the first of
/// those that build as many, or the one its `evidence` votes for), if any
/// builds one.
fn fit(
    orthography: &Orthography<'_>,
    paradigms: &[Paradigm<'_>],
    laws: Option<&sound_law::Program<'_>>,
    words: &[Word],
    evidence: &Evidence,
) -> Vec<Option<u16>> {
    let Some(cells) = words.iter().map(|w| w.cells.len()).max() else {
        return Vec::new();
    };
    let prepared = FitTables::new(orthography, paradigms, cells);
    crate::par::map(words, |word| {
        prepared.best(orthography, paradigms, laws, word, evidence)
    })
}

/// First resolved variants per paradigm and cell, plus a lemma suffix index
/// for finding candidate paradigms. Paradigms without an indexable suffix
/// are always candidates.
struct FitTables<'s> {
    suffixes: HashMap<String, Vec<usize>>,
    universal: Vec<usize>,
    tables: Vec<Vec<Option<usize>>>,
    patterns: Vec<Cow<'s, str>>,
}

impl<'s> FitTables<'s> {
    fn new(orthography: &Orthography<'_>, paradigms: &'s [Paradigm<'_>], cells: usize) -> Self {
        let mut suffixes: HashMap<String, Vec<usize>> = HashMap::default();
        let mut universal = Vec::new();
        let mut patterns = Vec::new();
        let mut ids: HashMap<Cow<'_, str>, usize> = HashMap::default();
        let tables = paradigms
            .iter()
            .enumerate()
            .map(|(id, par)| {
                let lemma = par
                    .lemma
                    .strip_suffix(pattern::ALTERNATES)
                    .unwrap_or(&par.lemma);
                let suffix = lemma.rsplit('~').next().unwrap_or_default();
                if suffix.is_empty() || lemma.contains(pattern::COPY) || pattern::pieces(lemma) > 1
                {
                    universal.push(id);
                } else {
                    suffixes
                        .entry(orthography.key(suffix))
                        .or_default()
                        .push(id);
                }
                (0..cells)
                    .map(|cell| {
                        // `built` resolves this with no slots, including parent reads and affixes.
                        let resolved =
                            par.pattern_in(paradigms, flexion::Space::default(), cell)?;
                        let first = match resolved {
                            Cow::Borrowed(p) => Cow::Borrowed(pattern::variants(p).next()?),
                            Cow::Owned(p) => Cow::Owned(pattern::variants(&p).next()?.to_owned()),
                        };
                        Some(*ids.entry(first).or_insert_with_key(|p| {
                            let id = patterns.len();
                            patterns.push(p.clone());
                            id
                        }))
                    })
                    .collect()
            })
            .collect();
        Self {
            suffixes,
            universal,
            tables,
            patterns,
        }
    }

    fn best(
        &self,
        orthography: &Orthography<'_>,
        paradigms: &[Paradigm<'_>],
        laws: Option<&sound_law::Program<'_>>,
        word: &Word,
        evidence: &Evidence,
    ) -> Option<u16> {
        let forms: Vec<(usize, &str)> = (0..word.cells.len())
            .filter_map(|c| Some((c, first_form(word, c)?)))
            .collect();
        let need = forms.len();
        if need == 0 {
            return None;
        }
        let folded = if orthography.folded.is_empty() {
            Cow::Borrowed(word.letters.as_str())
        } else {
            Cow::Owned(orthography.key(&word.letters))
        };
        let mut candidates = self.universal.clone();
        for (start, _) in folded.char_indices() {
            if let Some(ids) = folded.get(start..).and_then(|s| self.suffixes.get(s)) {
                candidates.extend(ids);
            }
        }
        // Ascending IDs make a tie insufficient to displace the incumbent.
        candidates.sort_unstable();
        let mut bindings: HashMap<&str, Option<(usize, pattern::Stems<'_>)>> = HashMap::default();
        let mut stem_ids: HashMap<pattern::Stems<'_>, usize> = HashMap::default();
        let mut recipes: HashMap<(usize, usize), String> = HashMap::default();
        let mut score = |id: usize, beat: usize| {
            let par = paradigms.get(id)?;
            let table = self.tables.get(id)?;
            let (stem_id, stems) = bindings
                .entry(&par.lemma)
                .or_insert_with(|| {
                    let stems = par.stems(orthography, &word.letters)?;
                    let next = stem_ids.len();
                    let stem_id = *stem_ids.entry(stems.clone()).or_insert(next);
                    Some((stem_id, stems))
                })
                .as_ref()?;
            let mut hits = 0;
            for (i, &(cell, want)) in forms.iter().enumerate() {
                if hits + (need - i) <= beat {
                    return None;
                }
                let p = table.get(cell).copied().flatten();
                if let Some((pat, pattern)) = p.and_then(|pat| Some((pat, self.patterns.get(pat)?)))
                {
                    let built = recipes
                        .entry((*stem_id, pat))
                        .or_insert_with(|| match laws {
                            None => pattern::fill(pattern, stems),
                            Some(laws) => {
                                pattern::unmarked(
                                    &laws.apply(&pattern::fill_marked(pattern, stems)),
                                )
                                .0
                            }
                        });
                    hits += usize::from(built == want);
                }
            }
            (hits > beat).then_some(hits)
        };
        let (mut hits, mut winner) = (0, None);
        for id in candidates {
            if let Some(n) = score(id, hits) {
                (hits, winner) = (n, Some(id));
                if hits == need {
                    break;
                }
            }
        }
        let winner = u16::try_from(winner?).ok()?;
        if hits < need {
            return Some(winner);
        }
        Some(evidence.vote(word, winner, |id| {
            id == winner || score(usize::from(id), need - 1).is_some()
        }))
    }
}

/// A paradigm's name: its commonest word that no sense makes vulgar or
/// offensive, judged by how many dictionaries have it and how many senses
/// its entry has (the dumps give no frequencies; then the shortest, then
/// the first alphabetically), of its plain words (letters only) of at least
/// three letters if it has any.
fn name<T: PartialEq>(words: &[Word], chosen: &[T], s: T) -> String {
    let mine: Vec<&Word> = words
        .iter()
        .zip(chosen)
        .filter(|&(_, c)| *c == s)
        .map(|(w, _)| w)
        .collect();
    commonest(&mine).unwrap_or_default()
}

/// The commonest of `words` to name a paradigm after (see [`name`]).
fn commonest(words: &[&Word]) -> Option<String> {
    use std::cmp::Reverse;
    let pick = |plain: bool| {
        words
            .iter()
            .filter(|w| {
                !plain
                    || (w.letters.chars().count() >= 3
                        && w.letters.chars().all(char::is_alphabetic))
            })
            .max_by_key(|w| {
                let length = Reverse(w.letters.chars().count());
                (
                    !w.vulgar,
                    w.entry,
                    w.dictionaries,
                    w.senses,
                    length,
                    Reverse(&w.letters),
                )
            })
            .map(|w| w.letters.clone())
    };
    pick(true).or_else(|| pick(false))
}

/// Each paradigm named after a word the grammar lists forms or stems of
/// (`listed`, keys) renamed after its commonest word that it builds whole,
/// if it has one: a paradigm is named after a word that follows it.
fn rename(
    paradigms: &mut [Paradigm<'_>],
    assigned: &[(&Word, u16)],
    listed: &crate::HashSet<&str>,
) {
    let mut members: Vec<Vec<&Word>> = vec![Vec::new(); paradigms.len()];
    for &(w, p) in assigned {
        if let Some(m) = members.get_mut(usize::from(p)) {
            m.push(w);
        }
    }
    for (p, mine) in paradigms.iter_mut().zip(&members) {
        let named = mine.iter().find(|w| w.letters == p.name.as_ref());
        if named.is_none_or(|w| !listed.contains(w.key.as_str())) {
            continue;
        }
        let regular: Vec<&Word> = mine
            .iter()
            .copied()
            .filter(|w| !listed.contains(w.key.as_str()))
            .collect();
        if let Some(name) = commonest(&regular) {
            p.name = Cow::Owned(name);
        }
    }
}

/// The last `n` letters of `word`.
fn last(word: &str, n: usize) -> String {
    let len = word.chars().count();
    word.chars().skip(len.saturating_sub(n)).collect()
}

/// The words' stress: a pattern per word (per cell, stem or ending), and the
/// stem's stressed vowel.
fn accent<'s>(
    orthography: &Orthography<'_>,
    words: &[Word],
    assignment: &[u16],
    paradigms: &[Paradigm<'s>],
    laws: Option<&sound_law::Program<'_>>,
    shape: &Shape,
    settings: Settings,
) -> (Accent<'s, u16>, HashMap<String, Vec<u16>>) {
    // Per word: its paradigm; per cell, its accent, letters and where the
    // ending starts; and where its lemma accents its stem.
    type Fact = (flexion::Stress, String, usize);
    let facts: Vec<(u16, Vec<Option<Fact>>, Option<usize>)> = words
        .iter()
        .zip(assignment)
        .map(|(w, &p)| {
            let Some(par) = paradigms.get(usize::from(p)) else {
                return (p, vec![None; shape.cells], None);
            };
            let stems = par.stems(orthography, &w.letters).unwrap_or_default();
            let form = |c: usize| w.cells.get(c).and_then(|fs| fs.first());
            let cells: Vec<Option<Fact>> = (0..shape.cells)
                .map(|c| {
                    let f = form(c)?;
                    let (_, ending) = par.built(paradigms, laws, c, &stems).into_iter().next()?;
                    Some((f.stress?, f.letters.clone(), ending))
                })
                .collect();
            // The byte where a form's accented vowel is.
            let at = |s: flexion::Stress, letters: &str| {
                let mut vowels = letters
                    .char_indices()
                    .filter(|&(_, c)| orthography.is_vowel(c));
                vowels
                    .nth(usize::from(s.vowel))
                    .map_or(letters.len(), |(i, _)| i)
            };
            // The lemma's accent where it is on the stem; else where the
            // cells accented before their ending have it most often
            // (`колесо́`, `колёса`); else the lemma's accent itself when no
            // cell is accented before its ending (Greek oxytone `-ός`).
            let lemma = shape.lemma_cell.and_then(form);
            let lemma_ending = pattern::ending_start(&par.lemma, &stems);
            let on_stem = lemma
                .and_then(|f| Some((f.stress?, &f.letters)))
                .filter(|&(s, letters)| at(s, letters) < lemma_ending);
            let stem = match on_stem {
                Some((s, letters)) => Some(flexion::stress_position(orthography, letters, s)),
                None => {
                    let mut votes: BTreeMap<usize, u32> = BTreeMap::new();
                    for (s, letters, ending) in cells.iter().flatten() {
                        if at(*s, letters) < *ending {
                            *votes
                                .entry(flexion::stress_position(orthography, letters, *s))
                                .or_default() += 1;
                        }
                    }
                    votes.iter().max_by_key(|e| *e.1).map(|e| *e.0).or_else(|| {
                        lemma
                            .and_then(|f| Some((f.stress?, &f.letters)))
                            .map(|(s, letters)| flexion::stress_position(orthography, letters, s))
                    })
                }
            };
            (p, cells, stem)
        })
        .collect();
    let explains = |fact: &Fact, finals: Finals, place: Place, stem: Option<usize>| {
        (place != Place::Stem || stem.is_some())
            && flexion::stress_place(
                orthography,
                &fact.1,
                fact.2,
                finals,
                place,
                stem.unwrap_or(0),
            ) == Some(fact.0)
    };
    // Whether some place gives the accent, with finals read so.
    let explained = |fact: &Fact, circumflex: bool, long: bool, stem: Option<usize>| {
        let finals = Finals { circumflex, long };
        Place::ALL
            .iter()
            .any(|&place| explains(fact, finals, place, stem))
    };
    let either = |fact: &Fact, long: bool, stem: Option<usize>| {
        explained(fact, false, long, stem) || explained(fact, true, long, stem)
    };
    // Cells whose final -αι, -οι is long: where reading it long explains
    // more words' accents.
    let long_finals: Vec<u16> = (0..shape.cells)
        .filter(|&c| {
            let with = facts
                .iter()
                .filter_map(|(_, cells, stem)| Some((cells.get(c)?.as_ref()?, *stem)));
            let gain =
                with.map(|(f, s)| i32::from(either(f, true, s)) - i32::from(either(f, false, s)));
            gain.sum::<i32>() > 0
        })
        .filter_map(|c| u16::try_from(c).ok())
        .collect();
    let is_long = |c: usize| u16::try_from(c).is_ok_and(|c| long_finals.binary_search(&c).is_ok());
    // Per paradigm, the cells whose ending's last syllable, accented, most
    // often takes the circumflex: of the accents the choice of kind decides.
    let mut votes: BTreeMap<(u16, usize), i32> = BTreeMap::new();
    for (p, cells, stem) in &facts {
        for (c, fact) in cells.iter().enumerate() {
            let Some(fact) = fact else { continue };
            let acute = explained(fact, false, is_long(c), *stem);
            let circ = explained(fact, true, is_long(c), *stem);
            if acute != circ {
                *votes.entry((*p, c)).or_default() += if circ { 1 } else { -1 };
            }
        }
    }
    let mut circumflex: Vec<Vec<u16>> = vec![Vec::new(); paradigms.len()];
    for (&(p, c), &n) in &votes {
        if n > 0
            && let (Some(cells), Ok(c)) = (circumflex.get_mut(usize::from(p)), u16::try_from(c))
        {
            cells.push(c);
        }
    }
    let finals = |p: u16, c: usize| Finals {
        circumflex: circumflex
            .get(usize::from(p))
            .is_some_and(|cells| u16::try_from(c).is_ok_and(|c| cells.binary_search(&c).is_ok())),
        long: is_long(c),
    };
    // Per word, per cell, the places that give its accent (a bit per place
    // of `Place::ALL`).
    let bit = |p: Place| 1u8 << Place::ALL.iter().position(|&x| x == p).unwrap_or(0);
    let seen: Vec<Vec<Option<u8>>> = facts
        .iter()
        .map(|(p, cells, stem)| {
            let places = |(c, fact): (usize, &Option<Fact>)| {
                let fact = fact.as_ref()?;
                let fit = Place::ALL
                    .iter()
                    .filter(|&&place| explains(fact, finals(*p, c), place, *stem));
                Some(fit.fold(0u8, |m, &place| m | bit(place)))
            };
            cells.iter().enumerate().map(places).collect()
        })
        .collect();
    // Per cell, how many words each place fits: of the places that fit a
    // word, it is read as the one most words share.
    let mut usual_place: Vec<[u32; Place::ALL.len()]> = vec![[0; Place::ALL.len()]; shape.cells];
    for places in &seen {
        for (m, counts) in places.iter().zip(usual_place.iter_mut()) {
            for (i, n) in counts.iter_mut().enumerate() {
                *n += u32::from(m.is_some_and(|m| m & (1 << i) != 0));
            }
        }
    }
    let read = |c: usize, mask: Option<u8>| -> Place {
        let counts = usual_place.get(c).copied().unwrap_or([0; Place::ALL.len()]);
        Place::ALL
            .iter()
            .enumerate()
            .filter(|(i, _)| mask.is_none_or(|m| m & (1 << i) != 0))
            .max_by_key(|(i, _)| (counts.get(*i).copied().unwrap_or(0), std::cmp::Reverse(*i)))
            .map_or(Place::Stem, |(_, &p)| p)
    };
    // Patterns: each word's places, its cells without a form read as most
    // words have them; kept if MIN_WORDS words have it.
    let mut vectors: BTreeMap<Vec<Place>, u32> = BTreeMap::new();
    for places in seen.iter().filter(|s| s.iter().any(Option::is_some)) {
        let pat = places.iter().enumerate().map(|(c, &m)| read(c, m));
        *vectors.entry(pat.collect()).or_default() += 1;
    }
    let mut candidates: Vec<(Vec<Place>, u32)> = vectors
        .into_iter()
        .filter(|&(_, n)| n >= MIN_WORDS)
        .collect();
    candidates.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    // Each word: the commonest pattern that fits it, else the one agreeing
    // with it on the most cells (its other cells' forms are then listed).
    let of_word: Vec<Option<usize>> = seen
        .iter()
        .map(|places| {
            if places.iter().all(Option::is_none) {
                return None;
            }
            // Per cell, whether the pattern's place gives the word's accent
            // (`None` where the word has no accent there).
            let fit = |pat: &[Place]| -> Vec<Option<bool>> {
                let cells = pat.iter().zip(places);
                cells.map(|(&pl, p)| p.map(|m| m & bit(pl) != 0)).collect()
            };
            let agreement = |pat: &[Place]| fit(pat).into_iter().flatten().filter(|&f| f).count();
            let fits = |pat: &[Place]| fit(pat).into_iter().all(|f| f != Some(false));
            let ranked = candidates.iter().enumerate();
            let first = ranked.clone().find(|(_, (pat, _))| fits(pat));
            first
                .or_else(|| ranked.max_by_key(|(_, (pat, n))| (agreement(pat), *n)))
                .map(|(k, _)| k)
        })
        .collect();
    let uses = |k: usize| {
        let n = of_word.iter().filter(|&&x| x == Some(k)).count();
        u32::try_from(n).unwrap_or(u32::MAX)
    };
    // Most common first; patterns no word follows aren't kept.
    let mut order: Vec<usize> = (0..candidates.len()).filter(|&k| uses(k) > 0).collect();
    order.sort_by_key(|&k| (std::cmp::Reverse(uses(k)), k));
    let pattern_of: Vec<Option<u16>> = of_word
        .iter()
        .map(|&k| u16::try_from(order.iter().position(|&o| Some(o) == k)?).ok())
        .collect();
    let kept: Vec<(&Vec<Place>, u32)> = order
        .iter()
        .filter_map(|&k| Some((&candidates.get(k)?.0, uses(k))))
        .collect();
    // Each pattern is like the commoner one it shares the most cells with,
    // if that is at least half of them, and writes only the cells that
    // differ.
    let accent_patterns: Vec<AccentPattern<'s>> = kept
        .iter()
        .enumerate()
        .map(|(i, &(pat, n))| {
            let shared = |j: usize| {
                kept.get(j).map_or(0, |(q, _)| {
                    q.iter().zip(pat).filter(|(a, b)| a == b).count()
                })
            };
            let parent = (0..i)
                .map(|j| (shared(j), std::cmp::Reverse(j)))
                .max()
                .filter(|&(n, _)| 2 * n >= pat.len())
                .map(|(_, std::cmp::Reverse(j))| j);
            let theirs = parent.and_then(|j| kept.get(j)).map(|(q, _)| q);
            let places: String = pat
                .iter()
                .enumerate()
                .map(|(c, p)| match theirs.and_then(|q| q.get(c)) {
                    Some(q) if q == p => "\t".to_string(),
                    _ => format!("{p:?}\t"),
                })
                .collect();
            AccentPattern {
                name: Cow::Owned(name(words, &pattern_of, u16::try_from(i).ok())),
                words: n,
                parent: parent.and_then(|j| u16::try_from(j).ok()),
                places: Cow::Owned(places),
            }
        })
        .collect();
    // Classes: a pattern and the stem's stressed vowel, from the lemma's end.
    let class_of: Vec<Option<(u16, Option<u8>)>> = words
        .iter()
        .zip(&pattern_of)
        .zip(&facts)
        .map(|((w, &pattern), (_, _, stem))| {
            let n = flexion::stress_positions(orthography, &w.letters);
            let vowel = stem
                .and_then(|k| n.checked_sub(1)?.checked_sub(k))
                .and_then(|v| u8::try_from(v).ok());
            Some((pattern?, vowel))
        })
        .collect();
    let mut counts: BTreeMap<(u16, Option<u8>), u32> = BTreeMap::new();
    for &c in class_of.iter().flatten() {
        *counts.entry(c).or_default() += 1;
    }
    let mut counts: Vec<((u16, Option<u8>), u32)> = counts.into_iter().collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let class_id: Vec<Option<u16>> = class_of
        .iter()
        .map(|&c| u16::try_from(counts.iter().position(|e| Some(e.0) == c)?).ok())
        .collect();
    let classes: Vec<StressClass<'s>> = (0u16..)
        .zip(counts)
        .map(|(i, ((pattern, vowel), n))| StressClass {
            name: Cow::Owned(name(words, &class_id, Some(i))),
            pattern,
            vowel,
            words: n,
        })
        .collect();
    let examples: Vec<(String, u16)> = words
        .iter()
        .zip(&class_id)
        .filter_map(|(w, c)| Some((w.key.clone(), (*c)?)))
        .collect();
    // A key's classes, a homograph's several (`choose::learn` lists them).
    let mut labels: HashMap<String, Vec<u16>> = HashMap::default();
    for (k, c) in &examples {
        let of = labels.entry(k.clone()).or_default();
        if !of.contains(c) {
            of.push(*c);
        }
    }
    // A class whose stem syllable the word hasn't got can't be its.
    let class = choose::learn(&examples, settings.detail(), |word, c| {
        classes.get(usize::from(c)).is_some_and(|c| {
            c.vowel
                .is_none_or(|v| usize::from(v) < flexion::stress_positions(orthography, word))
        })
    });
    let accent = Accent {
        patterns: Cow::Owned(accent_patterns),
        classes: Cow::Owned(classes),
        class,
        circumflex: Cow::Owned(circumflex.into_iter().map(Cow::Owned).collect()),
        long_finals: Cow::Owned(long_finals),
    };
    (accent, labels)
}

/// Sort a choice's listed words and drop repeats.
fn tidy<L: flexion::Label + Ord>(choice: &mut flexion::Choice<'_, L>) {
    let list = choice.exceptions.to_mut();
    list.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    list.dedup();
}

/// The dictionary's forms the grammar doesn't give, for the word typed as
/// the dictionary writes it and typed plain: `(key, cell, form)`, sorted;
/// of the words `only` accepts. Of homographs, the first word's forms.
fn irregular(
    grammar: &Grammar<'_, u16, u16, u8>,
    lexemes: &[Entry],
    words: &[Word],
    only: impl Fn(&Word) -> bool,
    stated: &str,
) -> Vec<(String, usize, String)> {
    misbuilt(grammar, lexemes, words, only, stated)
        .into_iter()
        .map(|(k, c, f, _)| (k, c, f))
        .collect()
}

/// The most words [`judge`] asks the runtime about: more are sampled, every
/// so many.
const JUDGED: usize = 20_000;

/// The dictionary's own words as the runtime answers them, judged as `try`
/// judges held-out ones, each way a word is typed (see [`judge`]).
#[derive(Debug, Clone, Default)]
pub struct Judged {
    pub words: usize,
    /// Forms scored (the lemma's aside where it is what was typed).
    pub forms: usize,
    /// Forms wrong from the headword, typed in full, and in full with the
    /// principal parts given (those cells aside).
    pub headword: usize,
    pub full: usize,
    pub given: usize,
    /// Forms right typed in full but wrong once the principal parts are
    /// given: the given path breaking what the grammar knows.
    pub broken: usize,
    /// A few of those: the word, the cell, the dictionary's form and the
    /// answer.
    pub examples: Vec<String>,
}

/// Ask the runtime for every form of the dictionary's words (`lexemes`, the
/// main dictionary's, at most `JUDGED` of them), typed three ways, and
/// count what it gets wrong: the check that a stage judged on one path
/// holds on the others. `parts`: the principal parts' cells.
pub fn judge(grammar: &Grammar<'_, u16, u16, u8>, lexemes: &[Entry], parts: &[usize]) -> Judged {
    let o = &grammar.orthography;
    let mine: Vec<&Entry> = lexemes.iter().filter(|l| l.source == 0).collect();
    let step = mine.len().div_ceil(JUDGED).max(1);
    let sample: Vec<&Entry> = mine.into_iter().step_by(step).collect();
    let each = crate::par::map(&sample, |l| {
        let given: Vec<(usize, &str)> = parts
            .iter()
            .filter_map(|&c| Some((c, l.cells.get(c)?.first()?.as_str())))
            .collect();
        let full = flexion::Known {
            full: true,
            ..flexion::Known::default()
        };
        let with_parts = flexion::Known {
            forms: &given,
            full: true,
            ..flexion::Known::default()
        };
        let tables = [
            grammar.table(&l.lemma, &flexion::Known::default()),
            grammar.table(&l.full, &full),
            grammar.table(&l.full, &with_parts),
        ];
        let mut j = Judged {
            words: 1,
            ..Judged::default()
        };
        for (cell, forms) in l.cells.iter().enumerate() {
            let Some(want) = forms.first() else { continue };
            if crate::eval::typed_back(o, grammar.lemma_cell, cell, want, &l.lemma) {
                continue;
            }
            let right = |t: &Vec<Vec<flexion::Candidate<'_>>>| {
                t.get(cell)
                    .and_then(|c| c.first())
                    .is_some_and(|c| crate::eval::same_form(o, &c.form, want))
            };
            let [h, f, g] = &tables;
            j.forms += 1;
            j.headword += usize::from(!right(h));
            j.full += usize::from(!right(f));
            if !parts.contains(&cell) && !right(g) {
                j.given += 1;
                if right(f) {
                    j.broken += 1;
                    if j.examples.len() < 2 {
                        let got = g
                            .get(cell)
                            .and_then(|c| c.first())
                            .map_or("-", |c| c.form.as_str());
                        j.examples
                            .push(format!("{} cell {cell}: {want}, given parts {got}", l.full));
                    }
                }
            }
        }
        j
    });
    each.into_iter().fold(Judged::default(), |mut a, j| {
        a.words += j.words;
        a.forms += j.forms;
        a.headword += j.headword;
        a.full += j.full;
        a.given += j.given;
        a.broken += j.broken;
        if a.examples.len() < 12 {
            a.examples.extend(j.examples);
        }
        a
    })
}

/// Whether [`misbuilt`]'s tables of `l` (the word `w`) may look up one of
/// `keys`: each word they look up (the word, its head, the head's, a
/// prefixed word's rest, another spelling) ends the word's key, unless
/// typed with other letters, written in parts, or its marks restored (an
/// alternate is read again, recased, under a key of its own).
fn looks_up(
    grammar: &Grammar<'_, u16, u16, u8>,
    l: &Entry,
    w: &Word,
    keys: &crate::HashSet<String>,
) -> bool {
    let o = &grammar.orthography;
    let plain = o.write(&w.key, None, flexion::Casing::Lower);
    grammar.marks.is_some()
        || [l.full.as_str(), plain.as_str()]
            .iter()
            .any(|typed| typed.contains(['-', ' ']) || o.key(&o.read(typed).letters) != w.key)
        || keys.contains(&w.key)
        || (w.key.char_indices()).any(|(i, _)| w.key.get(i..).is_some_and(|k| keys.contains(k)))
}

/// [`irregular`], each form with whether the grammar's letters are wrong
/// (not only its stress). A stress homograph typed plain (`замок`) may be
/// either word: its letters are judged, not its stress.
fn misbuilt(
    grammar: &Grammar<'_, u16, u16, u8>,
    lexemes: &[Entry],
    words: &[Word],
    only: impl Fn(&Word) -> bool,
    stated: &str,
) -> Vec<(String, usize, String, bool)> {
    let orthography = &grammar.orthography;
    let homograph = |key: &str| {
        grammar.accent.as_ref().is_some_and(|a| {
            let mut listed = a.class.listed(key);
            listed.next().is_some_and(|c| listed.any(|d| d != c))
        })
    };
    let wrong = |l: &Entry, w: &Word| {
        let (cells, wants): (Vec<_>, Vec<_>) = l
            .cells
            .iter()
            .enumerate()
            .filter_map(|(c, forms)| Some((c, forms.first()?)))
            .unzip();
        if cells.is_empty() {
            return Vec::new();
        }
        let either = homograph(&w.key);
        let unstated = crate::eval::TableLength::of(
            orthography,
            stated,
            l.cells.iter().flatten().map(String::as_str),
        );
        let plain = orthography.write(&w.key, None, flexion::Casing::Lower);
        let full = grammar.table_cells_top1(
            &l.full,
            &cells,
            &flexion::Known {
                full: true,
                ..flexion::Known::default()
            },
        );
        // Known.full only gates mark restoration, including in subqueries.
        let mut plain_predictions = (l.full != plain || grammar.marks.is_some()).then(|| {
            grammar
                .table_cells_top1(&plain, &cells, &flexion::Known::default())
                .into_iter()
        });
        let mut out = Vec::new();
        for ((cell, want), full) in cells.into_iter().zip(wants).zip(full) {
            let read = orthography.read(want);
            let judge = |got: Option<&Written>, plain: bool| {
                let Some(got) = got else { return (false, true) };
                let same_letters = got.letters == read.letters;
                let right = (either && plain && same_letters)
                    || (got.stress == read.stress
                        && (same_letters || unstated.compatible(&read.letters, &got.letters)));
                (right, !same_letters)
            };
            let top = |form: Option<String>| form.map(|f| orthography.read(&f));
            let got = top(full);
            let (right_full, letters_full) = judge(got.as_ref(), false);
            let (right_plain, letters_plain) = match &mut plain_predictions {
                Some(predictions) => judge(predictions.next().and_then(top).as_ref(), true),
                None => judge(got.as_ref(), true),
            };
            let letters = letters_full || letters_plain;
            if !(right_full && right_plain) {
                let form = orthography.write(&read.letters, read.stress, flexion::Casing::Lower);
                out.push((w.key.clone(), cell, form, letters));
            }
        }
        out
    };
    let mine: Vec<(&Entry, &Word)> = lexemes.iter().zip(words).filter(|e| only(e.1)).collect();
    let mut out: Vec<(String, usize, String, bool)> = crate::par::map(&mine, |&(l, w)| wrong(l, w))
        .into_iter()
        .flatten()
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(key: &str, forms: &[&str]) -> Word {
        Word {
            key: key.to_string(),
            letters: key.to_string(),
            stress: None,
            senses: 1,
            dictionaries: 1,
            vulgar: false,
            entry: true,
            inherent: Vec::new(),
            cells: forms
                .iter()
                .map(|f| {
                    vec![Written {
                        letters: (*f).to_string(),
                        stress: None,
                        casing: flexion::Casing::Lower,
                    }]
                })
                .collect(),
        }
    }

    #[test]
    fn an_auxiliary_that_spells_the_word_s_start_is_no_separated_prefix() {
        // German `ausräuchern`, `räuchre aus`: the prefix after the rest,
        // the rest without it. Latin `summoveō`, `summōtus sum`: the
        // auxiliary only spells the word's start, which the participle
        // still has.
        let rests = ["räuchern", "machen", "laufen", "gehen", "sehen", "fallen"];
        let german: Vec<Word> = rests
            .iter()
            .flat_map(|r| {
                let stem = r.trim_end_matches("en").trim_end_matches('n');
                [
                    word(
                        &format!("aus{r}"),
                        &[&format!("aus{r}"), &format!("{stem}e aus")],
                    ),
                    word(r, &[r, &format!("{stem}e")]),
                ]
            })
            .collect();
        let plain = Orthography {
            case: Some(&[]),
            vowels: "aeiouäöü",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &[],
            prosody: None,
            initial: "",
        };
        assert!(prefixes(&plain, &german).unwrap().0.is_some());
        let latin: Vec<Word> = ["moveo", "muto", "murmuro", "mitto", "mergo", "mano"]
            .iter()
            .map(|r| {
                word(
                    &format!("sum{r}"),
                    &[&format!("sum{r}"), &format!("sum{r}tus sum")],
                )
            })
            .collect();
        assert!(prefixes(&plain, &latin).unwrap().0.is_none());
    }

    #[test]
    fn a_prefix_with_more_words_than_a_grammar_counts_is_an_error() {
        let most = u32::MAX as usize;
        let counts = prefix_counts("aus", [3, 0, most - 3]).unwrap();
        assert_eq!(
            (counts.separable(), counts.inseparable(), counts.words()),
            (3, 0, u32::MAX)
        );
        for n in [
            [0, 0, most + 1],
            [3, 0, most - 2],
            [most + 1, 0, 0],
            [usize::MAX, 1, 0],
        ] {
            let error = prefix_counts("aus", n).unwrap_err();
            assert!(error.starts_with("prefix aus:"), "{n:?}: {error}");
        }
    }

    #[test]
    fn two_separations_count_a_particle_only_beside_one_separated_more() {
        // `um` is separated by two words and kept by none, but no particle
        // is separated by three; the augment `um` shows (`umakaufte`) is
        // no evidence of separation.
        let mut words = vec![
            word("umdrehen", &["umdrehen", "drehte um"]),
            word("umfallen", &["umfallen", "fiel um"]),
            word("kaufen", &["kaufen", "ekaufte"]),
            word("umkaufen", &["umkaufen", "umakaufte"]),
            word("legen", &["legen", "elegte"]),
            word("umlegen", &["umlegen", "umblegte"]),
            word("sagen", &["sagen", "esagte"]),
            word("umsagen", &["umsagen", "umcsagte"]),
        ];
        let plain = Orthography {
            case: Some(&[]),
            vowels: "aeiouäöü",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &[],
            prosody: None,
            initial: "",
        };
        assert!(prefixes(&plain, &words).unwrap().0.is_none());
        // Beside `ab`, which three words separate, `um` counts; `weg`, which
        // one word separates, stays part of the word.
        words.extend([
            word("abholen", &["abholen", "holte ab"]),
            word("abmachen", &["abmachen", "machte ab"]),
            word("abzeigen", &["abzeigen", "zeigte ab"]),
            word("weglaufen", &["weglaufen", "lief weg"]),
        ]);
        let counted = prefixes(&plain, &words).unwrap().0.map(|p| {
            let p = p.prefixes.iter().map(|p| p.letters.to_string());
            p.collect::<Vec<_>>()
        });
        assert_eq!(counted, Some(vec!["ab".to_string(), "um".to_string()]));
    }

    #[test]
    fn temporal_augment_prefixes_learn_prevocalic_elided_preverbs() {
        // An orthography with word-initial-only breathings (like Ancient Greek).
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αεηιουωἀἐἠἰὀὐὠἁἑἡἱὁὑὡᾐᾠῃῳ",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &[
                ('ἀ', 'α'),
                ('ἐ', 'ε'),
                ('ἠ', 'η'),
                ('ἰ', 'ι'),
                ('ὀ', 'ο'),
                ('ὐ', 'υ'),
                ('ὠ', 'ω'),
                ('ᾐ', 'η'),
                ('ᾠ', 'ω'),
            ],
            prosody: None,
            initial: "\u{313}\u{314}",
        };
        let mk = |lemma: &str, forms: &[&str]| Word {
            key: greek.key(lemma),
            ..word(lemma, forms)
        };
        // Syllabic augment on consonant stems proves the POS has an augment
        // system; temporal augment (monophthong and diphthong) then unlocks
        // elided prevocalic `απ-` and marks it `before_vowel`.
        let words = vec![
            mk("λυω", &["λυω", "ἐλυον", "λελυμενος ἦν"]),
            mk("ἀπολυω", &["ἀπολυω", "ἀπελυον", "ἀπολελυμενος ἦν"]),
            mk("πεμπω", &["πεμπω", "ἐπεμπον", "πεπεμμενος ἦν"]),
            mk("ἀποπεμπω", &["ἀποπεμπω", "ἀπεπεμπον", "ἀποπεπεμμενος ἦν"]),
            mk("γραφω", &["γραφω", "ἐγραφον", "γεγραμμενος ἦν"]),
            mk("ἀπογραφω", &["ἀπογραφω", "ἀπεγραφον", "ἀπογεγραμμενος ἦν"]),
            mk("ἀγω", &["ἀγω", "ἠγον", "ἠγμενος ἦν"]),
            mk("ἀπαγω", &["ἀπαγω", "ἀπηγον", "ἀπηγμενος ἦν"]),
            mk("ὀλλυω", &["ὀλλυω", "ὠλλυον", "ὠλλυμενος ἦν"]),
            mk("ἀπολλυω", &["ἀπολλυω", "ἀπωλλυον", "ἀπωλλυμενος ἦν"]),
            mk("αἰρω", &["αἰρω", "ᾐρον", "ᾐρμενος ἦν"]),
            mk("ἀπαιρω", &["ἀπαιρω", "ἀπῃρον", "ἀπῃρμενος ἦν"]),
            mk("ἐχω", &["ἐχω", "ἠχον", "ἠγμενος ἦν"]),
            mk("ἀπεχω", &["ἀπεχω", "ἀπηχον", "ἀπηγμενος ἦν"]),
            // A 3-word prefix with no longer sibling (`συν`) must NOT be marked
            // `before_vowel` just because its 3 training bases start with vowels.
            mk("συναγω", &["συναγω", "συνηγον", "συνηγμενος ἦν"]),
            mk("συναιρω", &["συναιρω", "συνῃρον", "συνῃρμενος ἦν"]),
            mk("συνεχω", &["συνεχω", "συνηχον", "συνηγμενος ἦν"]),
            mk("ἀπλοω", &["ἀπλοω", "ἠπλοον", "ἠπλωμενος ἦν"]),
        ];
        let (learned, bases) = prefixes(&greek, &words).expect("prefixes");
        let learned = learned.expect("learned prefixes");
        let apo = learned
            .prefixes
            .iter()
            .find(|p| p.letters == "απο")
            .expect("full prefix απο");
        assert!(!apo.counts.is_before_vowel());
        let ap = learned
            .prefixes
            .iter()
            .find(|p| p.letters == "απ")
            .expect("elided prevocalic prefix απ");
        assert!(ap.counts.is_before_vowel());
        let syn = learned
            .prefixes
            .iter()
            .find(|p| p.letters == "συν")
            .expect("prefix συν");
        assert!(!syn.counts.is_before_vowel());
        // `απολυω` keeps `απο` (len 3) while `απολλυω` takes `απ` (len 2)
        // instead of being shadowed and marked `Neither` under `απο`.
        let base_of = |k: &str| {
            bases
                .iter()
                .find(|(w, _)| w == k)
                .map(|(_, b)| b.key.as_str())
        };
        assert_eq!(base_of("απολυω"), Some("λυω"));
        assert_eq!(base_of("απολλυω"), Some("ολλυω"));
        assert!(
            !learned
                .listed
                .iter()
                .any(|(w, s)| w == "απολλυω" && *s == flexion::Separation::Neither),
            "απολλυω must not be listed as Neither: {:?}",
            learned.listed
        );
        let word_keys: crate::HashSet<&str> = words.iter().map(|w| w.key.as_str()).collect();
        let (len_lyo, _, insep_lyo) = learned
            .split_for(&greek, "απολυω", |r| word_keys.contains(r))
            .expect("απολυω split");
        assert_eq!(len_lyo, 3);
        assert!(insep_lyo > 0.0);
        let (len_ollyo, _, insep_ollyo) = learned
            .split_for(&greek, "απολλυω", |r| word_keys.contains(r))
            .expect("απολλυω split");
        assert_eq!(len_ollyo, 2);
        assert!(insep_ollyo > 0.0);
        assert!(learned.split_in(&greek, "απαγω").is_some());
        // Consonant-initial `απλοω` must not be split by vowel-only `απ`.
        assert!(learned.split_in(&greek, "απλοω").is_none());

        // `diphthong_mut` is strictly necessary when only 2 monophthong words
        // plus 1 diphthong-contracting word (`αἰρω → ᾐρον`) reach MIN_WORDS.
        let diphthong_needed = vec![
            mk("λυω", &["λυω", "ἐλυον"]),
            mk("ἀπολυω", &["ἀπολυω", "ἀπελυον"]),
            mk("πεμπω", &["πεμπω", "ἐπεμπον"]),
            mk("ἀποπεμπω", &["ἀποπεμπω", "ἀπεπεμπον"]),
            mk("γραφω", &["γραφω", "ἐγραφον"]),
            mk("ἀπογραφω", &["ἀπογραφω", "ἀπεγραφον"]),
            mk("ἀγω", &["ἀγω", "ἠγον"]),
            mk("ἀπαγω", &["ἀπαγω", "ἀπηγον"]),
            mk("ἐχω", &["ἐχω", "ἠχον"]),
            mk("ἀπεχω", &["ἀπεχω", "ἀπηχον"]),
            mk("αἰρω", &["αἰρω", "ᾐρον"]),
            mk("ἀπαιρω", &["ἀπαιρω", "ἀπῃρον"]),
        ];
        let learned_diph = prefixes(&greek, &diphthong_needed)
            .expect("prefixes")
            .0
            .expect("learned prefixes");
        assert!(
            learned_diph
                .prefixes
                .iter()
                .any(|p| p.letters == "απ" && p.counts.is_before_vowel()),
            "diphthong temporal augment must supply the 3rd word for απ"
        );

        // Without syllabic augment in the POS, initial-vowel mutation (such as
        // noun umlaut `Apfel → Äpfel`) must not invent prefixes.
        let german = Orthography {
            case: Some(&[]),
            vowels: "aeiouäöü",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &[],
            prosody: None,
            initial: "",
        };
        let umlaut = vec![
            word("apfel", &["apfel", "äpfel"]),
            word("holzapfel", &["holzapfel", "holzäpfel"]),
            word("ofen", &["ofen", "öfen"]),
            word("holzofen", &["holzofen", "holzöfen"]),
            word("axt", &["axt", "äxte"]),
            word("holzaxt", &["holzaxt", "holzäxte"]),
        ];
        assert!(prefixes(&german, &umlaut).unwrap().0.is_none());
    }

    #[test]
    fn prefixes_two_pass_assimilated_prevocalic_and_stacked_peeling() {
        let mut folded = vec![
            ('ἀ', 'α'),
            ('ἁ', 'α'),
            ('ἐ', 'ε'),
            ('ἑ', 'ε'),
            ('ἠ', 'η'),
            ('ἡ', 'η'),
            ('ἰ', 'ι'),
            ('ἱ', 'ι'),
            ('ὀ', 'ο'),
            ('ὁ', 'ο'),
            ('ὐ', 'υ'),
            ('ὑ', 'υ'),
            ('ὠ', 'ω'),
            ('ὡ', 'ω'),
            ('ᾰ', 'α'),
            ('ᾱ', 'α'),
            ('ῐ', 'ι'),
            ('ῑ', 'ι'),
            ('ῠ', 'υ'),
            ('ῡ', 'υ'),
        ];
        folded.sort_by_key(|e| e.0);
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αεηιουωἀἁἐἑἠἡἰἱὀὁὐὑὠὡᾰᾱῐῑῠῡ",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &folded,
            prosody: None,
            initial: "\u{313}\u{314}",
        };
        let mk = |lemma: &str, forms: &[&str]| Word {
            key: greek.key(lemma),
            ..word(lemma, forms)
        };
        let words = vec![
            // Core `κατα`, `ανα`, `συν`, `αντι` proven by >= 3 consonant stems.
            mk("λυω", &["λυω", "λυεις", "λυει", "λυομεν", "ἐλυον"]),
            mk("λεγω", &["λεγω", "λεγεις", "λεγει", "λεγομεν", "ἐλεγον"]),
            mk(
                "γραφω",
                &["γραφω", "γραφεις", "γραφει", "γραφομεν", "ἐγραφον"],
            ),
            mk(
                "πεμπω",
                &["πεμπω", "πεμπεις", "πεμπει", "πεμπομεν", "ἐπεμπον"],
            ),
            // Breve/bare mismatch (`κᾰτᾰ` lemma vs `κατε` form) must still peel via `κατα`.
            mk(
                "κᾰτᾰλυω",
                &["κᾰτᾰλυω", "κᾰτᾰλυεις", "κᾰτᾰλυει", "κᾰτᾰλυομεν", "κατελυον"],
            ),
            mk(
                "κᾰτᾰλεγω",
                &[
                    "κᾰτᾰλεγω",
                    "κᾰτᾰλεγεις",
                    "κᾰτᾰλεγει",
                    "κᾰτᾰλεγομεν",
                    "κατελεγον",
                ],
            ),
            mk(
                "κᾰτᾰγραφω",
                &[
                    "κᾰτᾰγραφω",
                    "κᾰτᾰγραφεις",
                    "κᾰτᾰγραφει",
                    "κᾰτᾰγραφομεν",
                    "κατεγραφον",
                ],
            ),
            mk(
                "ἀνᾰλυω",
                &["ἀνᾰλυω", "ἀνᾰλυεις", "ἀνᾰλυει", "ἀνᾰλυομεν", "ἀνελυον"],
            ),
            mk(
                "ἀνᾰλεγω",
                &["ἀνᾰλεγω", "ἀνᾰλεγεις", "ἀνᾰλεγει", "ἀνᾰλεγομεν", "ἀνελεγον"],
            ),
            mk(
                "ἀνᾰγραφω",
                &[
                    "ἀνᾰγραφω",
                    "ἀνᾰγραφεις",
                    "ἀνᾰγραφει",
                    "ἀνᾰγραφομεν",
                    "ἀνεγραφον",
                ],
            ),
            mk(
                "σῠνλυω",
                &["σῠνλυω", "σῠνλυεις", "σῠνλυει", "σῠνλυομεν", "σῠνελυον"],
            ),
            mk(
                "σῠνλεγω",
                &[
                    "σῠνλεγω",
                    "σῠνλεγεις",
                    "σῠνλεγει",
                    "σῠνλεγομεν",
                    "σῠνελεγον",
                ],
            ),
            mk(
                "σῠνγραφω",
                &[
                    "σῠνγραφω",
                    "σῠνγραφεις",
                    "σῠνγραφει",
                    "σῠνγραφομεν",
                    "σῠνεγραφον",
                ],
            ),
            mk(
                "ἀντῐλυω",
                &["ἀντῐλυω", "ἀντῐλυεις", "ἀντῐλυει", "ἀντῐλυομεν", "ἀντελυον"],
            ),
            mk(
                "ἀντῐλεγω",
                &[
                    "ἀντῐλεγω",
                    "ἀντῐλεγεις",
                    "ἀντῐλεγει",
                    "ἀντῐλεγομεν",
                    "ἀντελεγον",
                ],
            ),
            mk(
                "ἀντῐγραφω",
                &[
                    "ἀντῐγραφω",
                    "ἀντῐγραφεις",
                    "ἀντῐγραφει",
                    "ἀντῐγραφομεν",
                    "ἀντεγραφον",
                ],
            ),
            // Assimilated consonant-drop `συ` restoring `σῠνε` before `ζ`/`στ`.
            mk(
                "σῠζητεω",
                &["σῠζητεω", "σῠζητεις", "σῠζητει", "σῠζητουμεν", "σῠνεζητουν"],
            ),
            mk(
                "σῠστρεφω",
                &[
                    "σῠστρεφω",
                    "σῠστρεφεις",
                    "σῠστρεφει",
                    "σῠστρεφομεν",
                    "σῠνεστρεφον",
                ],
            ),
            // 80% unaugmented + external augment `ἐσυλων` must NOT be classified Inseparable for `συ`.
            mk("συλαω", &["συλαω", "συλας", "συλα", "συλαμεν", "ἐσυλων"]),
            // Elided prevocalic sibling `αντ` of `αντι` + stacked double compound `αντ+ανα+λυω`.
            mk("ἀγω", &["ἀγω", "ἀγεις", "ἀγει", "ἀγομεν", "ἠγον"]),
            mk(
                "ἀντᾰγω",
                &["ἀντᾰγω", "ἀντᾰγεις", "ἀντᾰγει", "ἀντᾰγομεν", "ἀντηγον"],
            ),
            mk(
                "ἀντᾰνᾰλυω",
                &[
                    "ἀντᾰνᾰλυω",
                    "ἀντᾰνᾰλυεις",
                    "ἀντᾰνᾰλυει",
                    "ἀντᾰνᾰλυομεν",
                    "ἀντᾰνελυον",
                ],
            ),
            // Unseen-base internal augment `υπερ` (3 words with `ὑπερε-`, 1 known base `λυω`).
            mk(
                "ὑπερλυω",
                &[
                    "ὑπερλυω",
                    "ὑπερλυεις",
                    "ὑπερλυει",
                    "ὑπερλυομεν",
                    "ὑπερελυον",
                ],
            ),
            mk(
                "ὑπερπηδαω",
                &[
                    "ὑπερπηδαω",
                    "ὑπερπηδας",
                    "ὑπερπηδα",
                    "ὑπερπηδαμεν",
                    "ὑπερεπηδων",
                ],
            ),
            mk(
                "ὑπερνικαω",
                &[
                    "ὑπερνικαω",
                    "ὑπερνικας",
                    "ὑπερνικα",
                    "ὑπερνικαμεν",
                    "ὑπερενικων",
                ],
            ),
        ];
        let (learned, bases) = prefixes(&greek, &words).expect("prefixes");
        let learned = learned.expect("learned prefixes");
        let has = |p: &str| learned.prefixes.iter().any(|x| x.letters == p);
        assert!(has("κατα") && has("ανα") && has("συν") && has("αντι"));
        assert!(has("συ"), "assimilated consonant-drop `συ` must be learned");
        assert!(
            learned
                .junctions
                .iter()
                .any(|(k, h, j)| k == "συ" && h == "ἐ" && j == "σῠνε"),
            "assimilated `συ` must inherit `(συ, ἐ) -> σῠνε`: {:?}",
            learned.junctions
        );
        assert!(
            learned
                .prefixes
                .iter()
                .any(|x| x.letters == "αντ" && x.counts.is_before_vowel()),
            "elided sibling `αντ` must be learned as before_vowel"
        );
        assert!(has("υπερ"), "internal-augment `υπερ` must be learned");
        // External-augment `συλαω` must NOT be peeled.
        assert!(
            !bases.iter().any(|(k, _)| k == "συλαω"),
            "external-augment `συλαω` must stay unpeeled"
        );
        // Stacked double compound `ἀντᾰνᾰλυω` must peel recursively down to `λυω`.
        let stacked_base = bases
            .iter()
            .find(|(k, _)| k == "ανταναλυω")
            .expect("stacked compound must be peeled");
        assert_eq!(stacked_base.1.key, "λυω");

        // Learner-to-runtime parity: `Prefixes::split_with_junction` + `join_in`
        // must match the learner's splits and reproduce every augmented form.
        let known_keys: crate::HashSet<&str> = words.iter().map(|w| w.key.as_str()).collect();
        let is_known = |r: &str| known_keys.contains(r);
        // 1. Assimilated consonant-drop `σῠζητεω` -> `συ` (len 2) + `σῠνεζητουν`.
        let (len, sep, insep, jkey) = learned
            .split_with_junction(&greek, "συζητεω", is_known)
            .expect("runtime split for συζητεω");
        assert_eq!((len, sep, jkey), (2, 0.0, None));
        assert!(insep > 0.0);
        assert_eq!(
            learned.join_in(&greek, "συ", "σῠ", "ἐζητουν").0,
            "σῠνεζητουν"
        );
        // 2. Elided prevocalic `ἀντᾰγω` -> `αντ` (len 3) + `ἀντηγον` (after `initial_only` strips interior breathing).
        let (len, sep, insep, jkey) = learned
            .split_with_junction(&greek, "ανταγω", is_known)
            .expect("runtime split for ανταγω");
        assert_eq!((len, sep, jkey), (3, 0.0, None));
        assert!(insep > 0.0);
        assert_eq!(
            greek.initial_only(&learned.join_in(&greek, "αντ", "ἀντ", "ἠγον").0),
            "ἀντηγον"
        );
        // 3. Stacked `ἀντᾰνᾰλυω` -> outer `αντ` (len 3), inner `ανα` (len 3) -> `ἀντᾰνελυον`.
        let (outer_len, _, outer_insep, _) = learned
            .split_with_junction(&greek, "ανταναλυω", is_known)
            .expect("runtime outer split for ανταναλυω");
        assert_eq!(outer_len, 3);
        assert!(outer_insep > 0.0);
        let (inner_len, _, inner_insep, _) = learned
            .split_with_junction(&greek, "αναλυω", is_known)
            .expect("runtime inner split for αναλυω");
        assert_eq!(inner_len, 3);
        assert!(inner_insep > 0.0);
        let inner_aug = learned.join_in(&greek, "ανα", "ᾰνᾰ", "ἐλυον").0;
        assert_eq!(inner_aug, "ᾰνελυον");
        assert_eq!(
            learned.join_in(&greek, "αντ", "ἀντ", &inner_aug).0,
            "ἀντᾰνελυον"
        );
        // 4. Internal-augment `ὑπερλυω` -> `υπερ` (len 4) + `ὑπερελυον`.
        let (len, _, insep, _) = learned
            .split_with_junction(&greek, "υπερλυω", is_known)
            .expect("runtime split for υπερλυω");
        assert_eq!(len, 4);
        assert!(insep > 0.0);
        assert_eq!(
            learned.join_in(&greek, "υπερ", "ὑπερ", "ἐλυον").0,
            "ὑπερελυον"
        );
        // 5. External-augment exception `συλαω` -> zero weight (listed as Neither).
        if let Some((_, sep, insep, _)) = learned.split_with_junction(&greek, "συλαω", is_known)
        {
            assert_eq!((sep, insep), (0.0, 0.0));
        }
    }

    #[test]
    fn prefixes_syllabic_only_aug_head_and_no_double_vote_assimilation() {
        let mut folded = vec![
            ('ἀ', 'α'),
            ('ἁ', 'α'),
            ('ἐ', 'ε'),
            ('ἑ', 'ε'),
            ('ἠ', 'η'),
            ('ἡ', 'η'),
            ('ἰ', 'ι'),
            ('ἱ', 'ι'),
            ('ὀ', 'ο'),
            ('ὁ', 'ο'),
            ('ὐ', 'υ'),
            ('ὑ', 'υ'),
            ('ὠ', 'ω'),
            ('ὡ', 'ω'),
            ('ᾰ', 'α'),
            ('ᾱ', 'α'),
            ('ῐ', 'ι'),
            ('ῑ', 'ι'),
            ('ῠ', 'υ'),
            ('ῡ', 'υ'),
        ];
        folded.sort_by_key(|e| e.0);
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αεηιουωἀἁἐἑἠἡἰἱὀὁὐὑὠὡᾰᾱῐῑῠῡ",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &folded,
            prosody: None,
            initial: "\u{313}\u{314}",
        };
        let mk = |lemma: &str, forms: &[&str]| Word {
            key: greek.key(lemma),
            ..word(lemma, forms)
        };

        // Part 1: Temporal `ἠ` appears in MORE Pass-1 junctions (`απο`, `κατα`, `παρα`)
        // than syllabic `ἐ` (only `κατα`), yet `aug_head` must still elect syllabic `ἐ`
        // and learn `υπερ` with internal augment `ὑπερε-`.
        let temporal_heavy = vec![
            mk("λυω", &["λυω", "λυεις", "λυει", "λυομεν", "ἐλυον"]),
            mk("λεγω", &["λεγω", "λεγεις", "λεγει", "λεγομεν", "ἐλεγον"]),
            mk(
                "γραφω",
                &["γραφω", "γραφεις", "γραφει", "γραφομεν", "ἐγραφον"],
            ),
            mk("ἀγω", &["ἀγω", "ἀγεις", "ἀγει", "ἀγομεν", "ἠγον"]),
            mk("ἐχω", &["ἐχω", "ἐχεις", "ἐχει", "ἐχομεν", "ἠχον"]),
            mk("ἀρχω", &["ἀρχω", "ἀρχεις", "ἀρχει", "ἀρχομεν", "ἠρχον"]),
            // 1 syllabic prefix (`κατα` -> `(κατα, ἐ) -> κᾰτε`)
            mk(
                "κᾰτᾰλυω",
                &["κᾰτᾰλυω", "κᾰτᾰλυεις", "κᾰτᾰλυει", "κᾰτᾰλυομεν", "κατελυον"],
            ),
            mk(
                "κᾰτᾰλεγω",
                &[
                    "κᾰτᾰλεγω",
                    "κᾰτᾰλεγεις",
                    "κᾰτᾰλεγει",
                    "κᾰτᾰλεγομεν",
                    "κατελεγον",
                ],
            ),
            mk(
                "κᾰτᾰγραφω",
                &[
                    "κᾰτᾰγραφω",
                    "κᾰτᾰγραφεις",
                    "κᾰτᾰγραφει",
                    "κᾰτᾰγραφομεν",
                    "κατεγραφον",
                ],
            ),
            // 3 prefixes producing temporal `ἠ` junctions (`απο`, `κατα`, `παρα`)
            mk(
                "ἀπαγω",
                &["ἀπαγω", "ἀπαγεις", "ἀπαγει", "ἀπαγομεν", "ἀπηγον"],
            ),
            mk(
                "ἀπεχω",
                &["ἀπεχω", "ἀπεχεις", "ἀπεχει", "ἀπεχομεν", "ἀπηχον"],
            ),
            mk(
                "ἀπαρχω",
                &["ἀπαρχω", "ἀπαρχεις", "ἀπαρχει", "ἀπαρχομεν", "ἀπηρχον"],
            ),
            mk(
                "κᾰτᾰγω",
                &["κᾰτᾰγω", "κᾰτᾰγεις", "κᾰτᾰγει", "κᾰτᾰγομεν", "κατηγον"],
            ),
            mk(
                "κᾰτεχω",
                &["κᾰτεχω", "κᾰτεχεις", "κᾰτεχει", "κᾰτεχομεν", "κατηχον"],
            ),
            mk(
                "κᾰτᾰρχω",
                &["κᾰτᾰρχω", "κᾰτᾰρχεις", "κᾰτᾰρχει", "κᾰτᾰρχομεν", "κατηρχον"],
            ),
            mk(
                "πᾰρᾰγω",
                &["πᾰρᾰγω", "πᾰρᾰγεις", "πᾰρᾰγει", "πᾰρᾰγομεν", "παρηγον"],
            ),
            mk(
                "πᾰρεχω",
                &["πᾰρεχω", "πᾰρεχεις", "πᾰρεχει", "πᾰρεχομεν", "παρηχον"],
            ),
            mk(
                "πᾰρᾰρχω",
                &["πᾰρᾰρχω", "πᾰρᾰρχεις", "πᾰρᾰρχει", "πᾰρᾰρχομεν", "παρηρχον"],
            ),
            // `υπερ` with internal syllabic augment `ὑπερε-` (3 words, 1 known base `λυω`)
            mk(
                "ὑπερλυω",
                &[
                    "ὑπερλυω",
                    "ὑπερλυεις",
                    "ὑπερλυει",
                    "ὑπερλυομεν",
                    "ὑπερελυον",
                ],
            ),
            mk(
                "ὑπερπηδαω",
                &[
                    "ὑπερπηδαω",
                    "ὑπερπηδας",
                    "ὑπερπηδα",
                    "ὑπερπηδαμεν",
                    "ὑπερεπηδων",
                ],
            ),
            mk(
                "ὑπερνικαω",
                &[
                    "ὑπερνικαω",
                    "ὑπερνικας",
                    "ὑπερνικα",
                    "ὑπερνικαμεν",
                    "ὑπερενικων",
                ],
            ),
        ];
        let learned_temp = prefixes(&greek, &temporal_heavy)
            .expect("prefixes")
            .0
            .expect("learned prefixes");
        assert!(
            learned_temp.prefixes.iter().any(|p| p.letters == "υπερ"),
            "syllabic `ἐ` must beat temporal `ἠ` so `υπερ` is learned: {:?}",
            learned_temp.prefixes
        );
        assert!(
            learned_temp
                .junctions
                .iter()
                .any(|(k, h, j)| k == "υπερ" && h == "ἐ" && j == "ὑπερε"),
            "expected `(υπερ, ἐ) -> ὑπερε` junction: {:?}",
            learned_temp.junctions
        );

        // Part 2: Two consonant-final parents (`συν` AND `συμ`) both supply
        // `(ἐ, σῠνε)`. A SINGLE consonant-drop word (`σῠζητεω`) must vote ONCE,
        // NOT twice, so `συ` must NOT pass `tot >= 2` alone.
        let mut two_parents = vec![
            mk("λυω", &["λυω", "λυεις", "λυει", "λυομεν", "ἐλυον"]),
            mk("λεγω", &["λεγω", "λεγεις", "λεγει", "λεγομεν", "ἐλεγον"]),
            mk(
                "γραφω",
                &["γραφω", "γραφεις", "γραφει", "γραφομεν", "ἐγραφον"],
            ),
            mk(
                "βαλλω",
                &["βαλλω", "βαλλεις", "βαλλει", "βαλλομεν", "ἐβαλλον"],
            ),
            mk(
                "πιπτω",
                &["πιπτω", "πιπτεις", "πιπτει", "πιπτομεν", "ἐπιπτον"],
            ),
            mk("πλεω", &["πλεω", "πλεις", "πλει", "πλεομεν", "ἐπλεον"]),
            mk(
                "σῠνλυω",
                &["σῠνλυω", "σῠνλυεις", "σῠνλυει", "σῠνλυομεν", "σῠνελυον"],
            ),
            mk(
                "σῠνλεγω",
                &[
                    "σῠνλεγω",
                    "σῠνλεγεις",
                    "σῠνλεγει",
                    "σῠνλεγομεν",
                    "σῠνελεγον",
                ],
            ),
            mk(
                "σῠνγραφω",
                &[
                    "σῠνγραφω",
                    "σῠνγραφεις",
                    "σῠνγραφει",
                    "σῠνγραφομεν",
                    "σῠνεγραφον",
                ],
            ),
            mk(
                "σῠμβαλλω",
                &[
                    "σῠμβαλλω",
                    "σῠμβαλλεις",
                    "σῠμβαλλει",
                    "σῠμβαλλομεν",
                    "σῠνεβαλλον",
                ],
            ),
            mk(
                "σῠμπιπτω",
                &[
                    "σῠμπιπτω",
                    "σῠμπιπτεις",
                    "σῠμπιπτει",
                    "σῠμπιπτομεν",
                    "σῠνεπιπτον",
                ],
            ),
            mk(
                "σῠμπλεω",
                &["σῠμπλεω", "σῠμπλεις", "σῠμπλει", "σῠμπλεομεν", "σῠνεπλεον"],
            ),
            // Only ONE consonant-drop word (base `ζητεω` is NOT in dictionary).
            mk(
                "σῠζητεω",
                &["σῠζητεω", "σῠζητεις", "σῠζητει", "σῠζητουμεν", "σῠνεζητουν"],
            ),
        ];
        let learned_one = prefixes(&greek, &two_parents)
            .expect("prefixes")
            .0
            .expect("learned prefixes");
        assert!(
            !learned_one.prefixes.iter().any(|p| p.letters == "συ"),
            "single word matching both `συν` and `συμ` must NOT double-vote `συ`: {:?}",
            learned_one.prefixes
        );
        // Adding a SECOND distinct word lets `συ` legitimately reach `tot == 2`.
        two_parents.push(mk(
            "σῠστρεφω",
            &[
                "σῠστρεφω",
                "σῠστρεφεις",
                "σῠστρεφει",
                "σῠστρεφομεν",
                "σῠνεστρεφον",
            ],
        ));
        let learned_two = prefixes(&greek, &two_parents)
            .expect("prefixes")
            .0
            .expect("learned prefixes");
        assert!(
            learned_two.prefixes.iter().any(|p| p.letters == "συ"),
            "two distinct words must learn consonant-drop `συ`: {:?}",
            learned_two.prefixes
        );
    }

    #[test]
    fn a_word_in_parts_whose_rest_stays_inflects_its_first() {
        // Finnish `pyytää anteeksi`: every form keeps `anteeksi`, after a
        // phrase (`en pyydä anteeksi`) or before a participle (`anteeksi
        // pyytävä`). Russian `диван-кровать`: both parts change. Finnish
        // `keski-ikäistyä`: the last part only, in a phrase too.
        let first = word(
            "pyytää anteeksi",
            &[
                "pyytää anteeksi",
                "pyydän anteeksi",
                "en pyydä anteeksi",
                "anteeksi pyytävä",
            ],
        );
        let each = word("диван-кровать", &["диван-кровать", "дивана-кровати"]);
        let last = word(
            "keski-ikäistyä",
            &[
                "keski-ikäistyä",
                "keski-ikäistyn",
                "en ole keski-ikäistynyt",
            ],
        );
        assert_eq!(
            [&first, &each, &last].map(|w| compound(w).map(|c| c.1)),
            [
                Some(Compound::First),
                Some(Compound::Each),
                Some(Compound::Last)
            ]
        );
    }

    #[test]
    fn words_inflect_their_last_part_where_compounds_do() {
        // Finnish compounds of `meri` and `talo`: inflected as those.
        let fronts = [
            "aava", "itä", "jää", "kuoli", "länsi", "pohjois", "sisä", "suur",
        ];
        let fronts = fronts
            .iter()
            .chain(&["väli", "ranta", "ulko", "koti", "kesä"]);
        let mut words = vec![
            word("meri", &["meri", "meren", "merta"]),
            word("talo", &["talo", "talon", "taloa"]),
        ];
        for front in fronts {
            words.push(word(
                &format!("{front}meri"),
                &[
                    &format!("{front}meri"),
                    &format!("{front}meren"),
                    &format!("{front}merta"),
                ],
            ));
            words.push(word(
                &format!("{front}talo"),
                &[
                    &format!("{front}talo"),
                    &format!("{front}talon"),
                    &format!("{front}taloa"),
                ],
            ));
        }
        // Among them, two words that only happen to end in `kala`: it is
        // no head.
        words.push(word("kala", &["kala", "kalan", "kalaa"]));
        for key in ["pohjoiskala", "sisäkala"] {
            words.push(word(key, &[key, &format!("{key}in"), &format!("{key}ta")]));
        }
        let found = heads(
            &words,
            3,
            &|_| true,
            &|_| true,
            &|_| false,
            &last_members(&words, 3, &|_| false),
            &|_| true,
        );
        assert_eq!(
            (found.least, found.not.to_vec()),
            (Some(1), vec![Cow::from("kala")])
        );
        // Words that only happen to end in another: no last part.
        let mut words: Vec<Word> = vec![word("meri", &["meri", "meren", "merta"])];
        for front in [
            "aava", "itä", "jää", "kuoli", "länsi", "pohjois", "sisä", "suur",
        ] {
            for (i, ending) in ["i", "eni", "tti"].iter().enumerate() {
                let key = format!("{front}{i}meri");
                words.push(word(
                    &key,
                    &[&key, &format!("{key}{ending}"), &format!("{key}a")],
                ));
            }
        }
        assert!(
            heads(
                &words,
                3,
                &|_| true,
                &|_| true,
                &|_| false,
                &last_members(&words, 3, &|_| false),
                &|_| true,
            )
            .is_empty()
        );
        // Among them, a word whose own compounds inflect as it (Italian
        // `fare`): it alone is a head.
        words.push(word("fare", &["fare", "faccio", "fatto"]));
        for front in ["dis", "sopra", "contra"] {
            let forms = ["fare", "faccio", "fatto"].map(|f| format!("{front}{f}"));
            words.push(word(&forms[0], &forms.each_ref().map(String::as_str)));
        }
        let found = heads(
            &words,
            3,
            &|_| true,
            &|_| true,
            &|_| false,
            &last_members(&words, 3, &|_| false),
            &|_| true,
        );
        assert_eq!(
            (found.least, found.words.to_vec()),
            (None, vec![Cow::from("fare")])
        );
    }

    #[test]
    fn a_last_member_its_compounds_bear_out_is_a_head_where_the_rules_miss_them() {
        // Finnish `arvomerkintä`, `laatumerkintä`, `lokimerkintä` have
        // `merkintä`'s forms behind their first member: it is their last
        // member, and a head, not listed, where the
        // rules would build a new one wrong as a word of its own.
        // Superlatives only happen to end in `isin`: theirs aren't its
        // forms.
        let merkinta = ["merkintä", "merkinnät", "merkintää"];
        let mut words = vec![word("merkintä", &merkinta)];
        for front in ["arvo", "laatu", "loki"] {
            let forms = merkinta.map(|f| format!("{front}{f}"));
            words.push(word(&forms[0], &forms.each_ref().map(String::as_str)));
        }
        words.push(word("isin", &["isin", "isit", "isiä"]));
        for front in ["puna", "kuulu", "kaune"] {
            let forms = ["in", "immat", "inta"].map(|f| format!("{front}is{f}"));
            words.push(word(&forms[0], &forms.each_ref().map(String::as_str)));
        }
        let members = last_members(&words, 3, &|_| false);
        let of: Vec<(&str, &str, usize)> = (members.of.iter())
            .map(|(w, (head, front))| (*w, *head, *front))
            .collect();
        assert_eq!(
            of,
            [
                ("arvomerkintä", "merkintä", 4),
                ("laatumerkintä", "merkintä", 5),
                ("lokimerkintä", "merkintä", 4)
            ]
        );
        assert_eq!(members.fronts, ["arvo", "laatu", "loki"]);
        // The rules build the compounds wrong; reading them through their
        // last member builds them right.
        let wrong = |w: &str| w != "merkintä" && w.ends_with("merkintä");
        let named = |missed: &str, irregular: &dyn Fn(&str) -> bool| {
            let missed = |head: &str| head == missed;
            let found = heads(
                &words,
                3,
                irregular,
                &|_| false,
                &|_| false,
                &members,
                &missed,
            );
            found.words.to_vec()
        };
        assert_eq!(named("merkintä", &wrong), [Cow::from("merkintä")]);
        assert!(named("isin", &wrong).is_empty());
        // Where the rules build its words right already, a last member is
        // no head: it would only fix nothing (English `-se`, `japane+se`).
        assert!(named("merkintä", &|_| false).is_empty());
    }

    #[test]
    fn a_paradigm_that_is_another_with_an_ending_added_says_so() {
        // Russian reflexives: the plain verb's every pattern with `~я`
        // after it, `~ь` after a vowel (the stem's last piece their `с`).
        let paradigm = |name: &str, lemma: &str, cells: &[&str]| Paradigm {
            name: Cow::Owned(name.to_string()),
            words: 10,
            lemma: Cow::Owned(lemma.to_string()),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Owned(cells.iter().map(|c| format!("{c}\t")).collect()),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        let mut family = vec![
            paradigm("играть", "~ть", &["~ть", "~ю", "~ешь", "~л", "~ла"]),
            paradigm(
                "набираться",
                "~ть~я",
                &["~ть~я", "~ю~ь", "~ешь~я", "~л~я", "~ла~ь"],
            ),
        ];
        let before: Vec<Option<String>> = (0..5)
            .map(|c| family[1].pattern(&family, c).map(Cow::into_owned))
            .collect();
        layers(&mut family, flexion::Space::default());
        let reflexive = &family[1];
        assert_eq!(reflexive.parent, Some(0));
        assert_eq!(
            reflexive.affix.as_ref().map(|a| (
                a.pattern.as_ref(),
                a.other.as_ref(),
                a.letters.as_ref()
            )),
            Some(("~я", "~ь", "аю"))
        );
        assert!(
            reflexive.table.split('\t').all(str::is_empty),
            "{}",
            reflexive.table
        );
        let after: Vec<Option<String>> = (0..5)
            .map(|c| reflexive.pattern(&family, c).map(Cow::into_owned))
            .collect();
        assert_eq!(after, before);
    }

    #[test]
    fn a_cell_one_other_cell_gives_whatever_the_feature_needs_none() {
        // Italian: the polite imperative (`parli`) is the subjunctive's
        // third person for every verb; for verbs with `avere` the first
        // person is the same too (`parli`), for reflexives with `essere`
        // not (`mi lavi`, `si lavi`). The auxiliary decides nothing.
        let mut words = Vec::new();
        for i in 0..60 {
            let stem = format!("parl{i}");
            let mut w = word(
                &stem,
                &[
                    &format!("{stem}i"),
                    &format!("{stem}i"),
                    &format!("{stem}i"),
                ],
            );
            w.inherent = vec![0];
            words.push(w);
            let mut w = word(
                &format!("lav{i}"),
                &[
                    &format!("mi lav{i}"),
                    &format!("si lav{i}"),
                    &format!("si lav{i}"),
                ],
            );
            w.inherent = vec![1];
            words.push(w);
        }
        let shape = Shape {
            parts: Vec::new(),
            cells: 3,
            lemma_cell: None,
            capitalized: false,
            inherent: vec![2],
            coordinates: vec![Vec::new(); 3],
            max_words: None,
            names: vec![String::new(); 3],
            marks: None,
            part: "verb".to_string(),
            stated_length: "",
            closed: false,
            relatives: Vec::new(),
        };
        assert!(referrals(&words, &shape).is_none());
    }

    #[test]
    fn a_word_its_rules_build_alike_is_not_listed() {
        // Two paradigms that build `kot` alike in every cell; `kot` listed
        // with the second, the rules giving the first: it was listed for
        // nothing. `noga` is listed for its other form, `lis` for a second
        // form of its plural.
        let paradigm = |name: &str, cells: &[&str]| Paradigm {
            name: Cow::Owned(name.to_string()),
            words: 10,
            lemma: Cow::Borrowed("~"),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Owned(cells.iter().map(|c| format!("{c}\t")).collect()),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        let orthography = Orthography {
            case: Some(&[]),
            vowels: "aeiou",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &[],
            prosody: None,
            initial: "",
        };
        let anchored = |w: &str| Cow::Owned(format!("{}{w}", flexion::WORD_END));
        let mut grammar = Grammar {
            orthography,
            cells: 2,
            lemma_cell: Some(0),
            capitalized: false,
            paradigms: Cow::Owned(vec![
                paradigm("one", &["~", "~y"]),
                paradigm("two", &["~", "~y"]),
                paradigm("three", &["~", "~e"]),
                paradigm("four", &["~", "~y|~i"]),
            ]),
            paradigm: flexion::Choice {
                side: flexion::Side::End,
                rules: Cow::Owned(vec![flexion::Rule {
                    ending: Cow::Borrowed(""),
                    counts: Cow::Owned(vec![(0, 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Owned(vec![
                    (anchored("kot"), 1),
                    (anchored("lis"), 3),
                    (anchored("lup"), 1),
                    (anchored("lup"), 2),
                    (anchored("noga"), 2),
                ]),
                cues: Cow::Borrowed(&[]),
            },
            relations: Cow::Borrowed(&[]),
            feature: None,
            compound: None,
            kept: Cow::Borrowed(&[]),
            prefixes: None,
            heads: flexion::Heads::default(),
            accent: None,
            laws: None,
            spellings: Cow::Borrowed(&[]),
            marks: None,
            slots: Cow::Borrowed(&[]),
            tables: Cow::Borrowed(&[]),
            irregular: flexion::Irregular::default(),
            smoothing: 1.0,
            sharpness: flexion::Sharpness::ONE,
            trust: flexion::Trust::FULL,
        };
        let words = [
            word("kot", &["kot", "koty"]),
            word("lis", &["lis", "lisy"]),
            word("lup", &["lup", "lupy"]),
            word("noga", &["noga", "nogae"]),
        ];
        untie(&mut grammar, &words);
        assert_eq!(
            grammar.paradigm.exceptions.to_vec(),
            vec![
                (anchored("lis"), 3),
                (anchored("lup"), 1),
                (anchored("lup"), 2),
                (anchored("noga"), 2),
            ]
        );
    }

    fn fit_brute(
        o: &Orthography<'_>,
        paradigms: &[Paradigm<'_>],
        laws: Option<&sound_law::Program<'_>>,
        word: &Word,
        evidence: &Evidence,
    ) -> Option<u16> {
        let forms = crate::laws::Word {
            letters: &word.letters,
            forms: (0..word.cells.len()).map(|c| first_form(word, c)).collect(),
        };
        let count = |par| builds(o, paradigms, laws, par, &forms);
        let (hits, std::cmp::Reverse(id)) = paradigms
            .iter()
            .enumerate()
            .map(|(id, par)| (count(par), std::cmp::Reverse(id)))
            .max()?;
        let id = u16::try_from(id).ok().filter(|_| hits != 0)?;
        let has = forms.forms.iter().flatten().count();
        Some(evidence.vote(word, id, |p| {
            paradigms
                .get(usize::from(p))
                .is_some_and(|par| count(par) == has)
        }))
    }

    fn fit_paradigm(
        lemma: &'static str,
        table: &'static str,
        parent: Option<u16>,
    ) -> Paradigm<'static> {
        Paradigm {
            name: Cow::Borrowed(lemma),
            words: 3,
            lemma: Cow::Borrowed(lemma),
            parent,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed(table),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        }
    }

    #[test]
    fn prepared_fit_matches_brute_force() {
        let o = Orthography {
            folded: &[('ā', 'a')],
            ..noun_orthography()
        };
        let paradigms = [
            fit_paradigm("~aˇ", "wrong\tx\t=", None),
            fit_paradigm("pre~aˇ", "pre~ā\t\t=\t|~", Some(0)),
            fit_paradigm("pre~a", "pre~ā\tx\todd", None),
            fit_paradigm("%e~i", "%e~i\t~is", None),
            fit_paradigm("~o~u", "~o~u\t~~s", None),
            fit_paradigm("~", "~\t~z", None),
            fit_paradigm("literal", "only\tliteral", None),
            fit_paradigm("~", "~\t~z|~other", None),
            fit_paradigm("~%", "~", None),
        ];
        let mut inherited = word("prexā", &["prexā", "x", "odd", ""]);
        inherited.key = "not-the-letters".into();
        let mut secondary = word("only", &["wrong"]);
        secondary.cells[0].extend(word("only", &["only"]).cells.remove(0));
        let mut partial = word("dog", &["dog", "dogs", "odd"]);
        partial.cells[1].extend(word("dog", &["dogz"]).cells.remove(0));
        let words = [
            inherited,
            word("leluki", &["leluki", "lukis"]),
            word("kozu", &["kozu", "kzs"]),
            word("dog", &["dog", "dogz"]),
            word("literal", &["only", "literal"]),
            word("cat", &["impossible"]),
            word("cat", &[]),
            secondary,
            word("dog", &["odd", "dogs"]),
            partial,
            word("dogd", &["dog"]),
            word("dog", &["odd", "dogother"]),
        ];
        let evidence = Evidence::new(&[], &[]);
        const RULES: sound_law::RuleSet<'static> = sound_law::sound_laws! {
            classes {}
            rules { voice: "z" => "s" / "+" _ ""; }
        };
        let program = RULES.compile().unwrap();
        for laws in [None, Some(&program)] {
            let actual = fit(&o, &paradigms, laws, &words, &evidence);
            let expected: Vec<_> = words
                .iter()
                .map(|w| fit_brute(&o, &paradigms, laws, w, &evidence))
                .collect();
            assert_eq!(actual, expected);
            assert_eq!(
                actual[..8],
                [
                    Some(1),
                    Some(3),
                    Some(4),
                    Some(5),
                    Some(6),
                    None,
                    None,
                    None
                ]
            );
            assert_eq!(actual[8], laws.map(|_| 5));
            assert_eq!(actual[9], Some(5));
            assert_eq!(actual[10..], [Some(8), None]);
        }
    }

    #[test]
    fn fit_does_not_fall_back_when_the_winning_id_overflows() {
        let mut paradigms = vec![fit_paradigm("~x", "~x\t~s", None); usize::from(u16::MAX) + 1];
        paradigms[0] = fit_paradigm("~a", "~a\twrong", None);
        paradigms.push(fit_paradigm("~a", "~a\t~s", None));
        let words = [word("ba", &["ba", "bs"])];
        let evidence = Evidence::new(&[], &[]);
        let o = noun_orthography();
        assert_eq!(fit_brute(&o, &paradigms, None, &words[0], &evidence), None);
        assert_eq!(fit(&o, &paradigms, None, &words, &evidence), [None]);
    }

    #[test]
    fn a_word_without_some_cells_votes_for_the_paradigm_its_likes_have_them_in() {
        // German `Monotheismus` has no plural in the dictionary: both
        // paradigms build its singular, but the words in `-mus` that have a
        // plural are `Kapitalismus`'s (`Kapitalismen`), not `Minderung`'s.
        // A word no word ends like (`Zebra`) stays where it is.
        let paradigms = [
            fit_paradigm("~", "~\t~en", None),
            fit_paradigm("~us", "~us\t~en", None),
        ];
        let orthography = noun_orthography();
        let singular = |key: &str| {
            let mut w = word(key, &[key]);
            w.cells.push(Vec::new());
            w
        };
        let words = [
            word("minderung", &["minderung", "minderungen"]),
            word("wohnung", &["wohnung", "wohnungen"]),
            word("kapitalismus", &["kapitalismus", "kapitalismen"]),
            word("rassismus", &["rassismus", "rassismen"]),
            singular("monotheismus"),
            singular("zebra"),
        ];
        let evidence = Evidence::new(&words, &[0, 0, 1, 1, 0, 0]);
        let asked = [singular("monotheismus"), singular("zebra")];
        let checked = asked
            .iter()
            .map(|w| fit_brute(&orthography, &paradigms, None, w, &evidence))
            .collect::<Vec<_>>();
        assert_eq!(
            fit(&orthography, &paradigms, None, &asked, &evidence),
            checked
        );
        assert_eq!(checked, [Some(1), Some(0)]);

        // The votes still favor paradigm 1, but it no longer builds the singular.
        let mut paradigms = paradigms;
        paradigms[1].table = Cow::Borrowed("wrong\t~en");
        assert_eq!(
            fit(&orthography, &paradigms, None, &asked[..1], &evidence),
            [Some(0)]
        );
    }

    fn noun_orthography() -> Orthography<'static> {
        Orthography {
            case: Some(&[]),
            vowels: "аеиоуыэюяё",
            stress_marks: "\u{301}",
            stressed: &[],
            implicit: "ё",
            dropped: "\u{300}",
            mark_monosyllables: false,
            folded: &[('ё', 'е')],
            prosody: None,
            initial: "",
        }
    }

    fn noun_shape(max_words: Option<usize>) -> Shape {
        Shape {
            parts: Vec::new(),
            cells: 4,
            lemma_cell: Some(0),
            capitalized: false,
            inherent: Vec::new(),
            coordinates: vec![Vec::new(); 4],
            max_words,
            names: vec![String::new(); 4],
            marks: None,
            part: "noun".to_string(),
            stated_length: "",
            closed: false,
            relatives: Vec::new(),
        }
    }

    /// Russian nouns written with stress (`'` after a vowel): nominative
    /// and genitive singular, nominative and instrumental plural, each
    /// noun's forms separated by spaces, and the grammar learned of them.
    fn nouns(words: &[String]) -> (Grammar<'static, u16, u16, u8>, Vec<Entry>) {
        let o = noun_orthography();
        let lexemes: Vec<Entry> = (words.iter().enumerate())
            .map(|(order, w)| {
                let cells: Vec<Vec<String>> = w.split(' ').map(|f| vec![stressed(f)]).collect();
                let full = cells[0][0].clone();
                let key = o.key(&o.read(&full).letters);
                Entry {
                    lemma: key.clone(),
                    full,
                    key,
                    cells,
                    order,
                    ..Entry::default()
                }
            })
            .collect();
        let g = learn(o, &noun_shape(None), &lexemes, Settings::default())
            .unwrap()
            .grammar;
        (g, lexemes)
    }

    fn stressed(form: &str) -> String {
        form.replace('\'', "\u{301}")
    }

    /// The forms `typed` gives in `cell`, those of `want` among them.
    fn gives(g: &Grammar<'_, u16, u16, u8>, typed: &str, cell: usize, want: &str) -> Vec<f32> {
        let candidates = g.candidates(&stressed(typed), cell, &flexion::Known::default());
        let same = |c: &&flexion::Candidate| {
            crate::eval::same_form(&g.orthography, &c.form, &stressed(want))
        };
        candidates
            .iter()
            .filter(same)
            .map(|c| c.probability)
            .collect()
    }

    /// The dictionary's every form, the likeliest typed in full, and none
    /// of `keys` listed for its paradigm.
    fn regular_but_for_stress(g: &Grammar<'_, u16, u16, u8>, lexemes: &[Entry], keys: &[&str]) {
        for l in lexemes {
            for (cell, forms) in l.cells.iter().enumerate() {
                let got = g.best(&l.full, cell, &flexion::Known::default());
                assert!(
                    crate::eval::same_form(&g.orthography, &got, &forms[0]),
                    "{got}"
                );
            }
        }
        let listed = |k: &str| g.paradigm.exceptions.iter().any(|(w, _)| w.ends_with(k));
        assert!(
            keys.iter().all(|k| !listed(k)),
            "{:?}",
            g.paradigm.exceptions
        );
    }

    const CONSONANTS: [&str; 8] = ["б", "в", "г", "д", "з", "л", "м", "н"];

    /// Nouns stressed on the stem's first vowel throughout (`ба́рот`).
    fn regulars() -> Vec<String> {
        let regular = |c| format!("{c}а'рот {c}а'рота {c}а'роты {c}а'ротами");
        CONSONANTS.iter().map(regular).collect()
    }

    #[test]
    fn settle_keeps_charging_a_conflicting_homograph_each_round() {
        let (mut g, mut lexemes) = nouns(&regulars());
        let mut first = lexemes.pop().unwrap();
        first.cells = vec![vec![], vec!["х".into()]];
        let mut second = first.clone();
        second.cells[1] = vec!["щ".into()];
        let key = first.key.clone();
        let words = [word(&key, &[]), word(&key, &[])];
        let mut rows = Vec::new();
        assert!(!settle(
            &mut g,
            &mut rows,
            &[],
            &[first, second],
            &words,
            &[key.clone()].into_iter().collect(),
            "",
        ));
        // Both fail the first round. Only the lexically later one still
        // fails once the canonical entry is listed.
        let mut expected = vec![(key.clone(), 1, "х".into())];
        expected.extend(std::iter::repeat_n((key.clone(), 1, "щ".into()), ROUNDS));
        assert_eq!(rows, expected);
        assert_eq!(g.irregular.len(), 1);
        assert_eq!(g.best(&key, 1, &flexion::Known::default()), "х");
    }

    #[test]
    fn misbuilt_keeps_mark_restoration_and_secondary_length_evidence() {
        let (mut g, mut lexemes) = nouns(&regulars());
        g.orthography = Orthography {
            vowels: "ao",
            folded: &[('ā', 'a'), ('ă', 'a')],
            ..Orthography::default()
        };
        g.accent = None;
        g.laws = None;
        g.heads = flexion::Heads::default();
        g.irregular = flexion::Irregular::default();
        g.paradigms.to_mut().truncate(1);
        let p = &mut g.paradigms.to_mut()[0];
        p.lemma = "~".into();
        p.table = "~\t~s".into();
        let mut l = lexemes.pop().unwrap();
        l.full = "bar".into();
        l.cells = vec![vec![], vec!["bars".into()]];
        let words = [word("bar", &[])];
        let check = |g: &Grammar<'_, u16, u16, u8>, l: &Entry, stated| {
            misbuilt(g, std::slice::from_ref(l), &words, |_| true, stated)
        };
        assert!(check(&g, &l, "").is_empty());
        g.marks = Some(flexion::Marks {
            rules: flexion::Choice {
                side: flexion::Side::Start,
                rules: Cow::Owned(vec![flexion::Rule {
                    ending: "|a".into(),
                    counts: Cow::Owned(vec![('ā', 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[]),
        });
        assert_eq!(check(&g, &l, ""), [("bar".into(), 1, "bars".into(), true)]);
        let length = "\u{304}\u{306}";
        assert!(check(&g, &l, length).is_empty());
        l.cells[1].push("bărs".into());
        assert_eq!(
            check(&g, &l, length),
            [("bar".into(), 1, "bars".into(), true)]
        );
    }

    #[test]
    fn a_word_that_looks_up_no_newly_listed_one_is_built_as_before() {
        let (mut g, mut lexemes) = nouns(&regulars());
        g.orthography = Orthography {
            vowels: "ao",
            ..Orthography::default()
        };
        g.accent = None;
        g.laws = None;
        g.irregular = flexion::Irregular::default();
        g.heads = flexion::Heads {
            least: Some(3),
            ..flexion::Heads::default()
        };
        g.paradigms.to_mut().truncate(1);
        let p = &mut g.paradigms.to_mut()[0];
        (p.lemma, p.table) = ("~".into(), "~\t~s".into());
        let z = flexion::Paradigm {
            table: "~\t~z".into(),
            ..p.clone()
        };
        g.paradigms.to_mut().push(z);
        g.paradigm.exceptions = Cow::Borrowed(&[]);
        let counts = Cow::Owned(vec![(0, 1)]);
        let rule = flexion::Rule {
            ending: "".into(),
            counts,
            regular: true,
        };
        g.paradigm.rules = Cow::Owned(vec![rule]);
        let template = lexemes.pop().unwrap();
        let keys = ["bar", "hotbar", "cat", "bart"];
        let ls: Vec<Entry> = (keys.iter())
            .map(|&k| Entry {
                lemma: k.into(),
                full: k.into(),
                key: k.into(),
                cells: vec![vec![], vec![format!("{k}s")]],
                ..template.clone()
            })
            .collect();
        let ws: Vec<Word> = keys.iter().map(|k| word(k, &[])).collect();
        let before = misbuilt(&g, &ls, &ws, |_| true, "");
        assert!(before.is_empty());
        // `bar` listed in the other paradigm: `hotbar`, headed by it, too.
        g.paradigm.exceptions = Cow::Owned(vec![("#bar".into(), 1)]);
        let after = misbuilt(&g, &ls, &ws, |_| true, "");
        let listed = ["bar".to_string()].into_iter().collect();
        for (l, w) in ls.iter().zip(&ws) {
            let changed = after.iter().any(|r| r.0 == w.key);
            assert_eq!(changed, ["bar", "hotbar"].contains(&w.key.as_str()));
            assert_eq!(looks_up(&g, l, w, &listed), changed, "{}", w.key);
        }
        // A word of no letters looks itself up.
        let empty = Entry {
            lemma: String::new(),
            full: String::new(),
            key: String::new(),
            ..ls[0].clone()
        };
        let none: crate::HashSet<String> = [String::new()].into_iter().collect();
        assert!(looks_up(&g, &empty, &word("", &[]), &none));
        assert!(!looks_up(&g, &empty, &word("", &[]), &listed));
        // Where marks are restored, an alternate is read under a key of its
        // own: every word may look up anything.
        g.marks = Some(flexion::Marks {
            rules: flexion::Choice {
                side: flexion::Side::End,
                rules: Cow::Borrowed(&[]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[]),
        });
        assert!(looks_up(&g, &ls[2], &ws[2], &listed));
    }

    #[test]
    fn top1_agrees_with_learned_stressed_tables() {
        let mut words = regulars();
        let after = |c: &&str| format!("{c}иро'т {c}ирота' {c}ироты' {c}ирота'ми");
        words.extend(CONSONANTS.iter().take(3).map(after));
        words.extend(
            [
                "о'рган органа' органы' органа'ми",
                "орга'н орга'на орга'ны орга'нами",
                "бваро'т бваро'та бваро'ты бваро'тами",
            ]
            .map(String::from),
        );
        let (g, lexemes) = nouns(&words);
        let cells: [&[usize]; 4] = [&[1], &[1, 2, 3], &[0, 1, 2, 3], &[3, 0, 3]];
        for l in &lexemes {
            for typed in [l.full.as_str(), l.key.as_str()] {
                for (cells, full) in cells.iter().flat_map(|c| [(c, false), (c, true)]) {
                    let known = flexion::Known {
                        full,
                        ..flexion::Known::default()
                    };
                    let want: Vec<Option<String>> = (g.table_cells(typed, cells, &known))
                        .into_iter()
                        .map(|l| l.into_iter().next().map(|c| c.form))
                        .collect();
                    assert_eq!(g.table_cells_top1(typed, cells, &known), want, "{typed}");
                }
            }
        }
    }

    #[test]
    fn ending_stressed_lemma_retracts_stem_vowel() {
        // `окно́`, `о́кна`: the lemma's accent is on its ending, the
        // plural's on the stem's first vowel, not where the lemma has it.
        let words: Vec<String> = (CONSONANTS.iter())
            .flat_map(|c| {
                let regular = format!("{c}а'рто {c}а'рта {c}а'рта {c}а'ртами");
                [regular, format!("{c}олко' {c}олка' {c}о'лка {c}о'лками")]
            })
            .collect();
        let (g, lexemes) = nouns(&words);
        regular_but_for_stress(&g, &lexemes, &[]);
        let Some(a) = &g.accent else {
            panic!("no accent")
        };
        // The plural's vowel is the second from the lemma's end.
        assert!(a.classes.iter().any(|c| {
            let place = |cell| a.place(c.pattern, cell);
            place(0) == Some(Place::Ending) && place(2) == Some(Place::Stem) && c.vowel == Some(1)
        }));
        // Words accented on the ending in every cell (zero stem-stressed votes,
        // like Greek oxytone `-ός`) fall back to the lemma's accent position
        // rather than dropping `vowel` to `None`.
        let oxytone: Vec<String> = CONSONANTS
            .iter()
            .map(|c| format!("{c}олко' {c}олка' {c}олка' {c}олка'ми"))
            .collect();
        let (go, lex_o) = nouns(&oxytone);
        regular_but_for_stress(&go, &lex_o, &[]);
        let Some(ao) = &go.accent else {
            panic!("no accent")
        };
        assert!(ao.classes.iter().any(|c| c.vowel == Some(0)));
    }

    #[test]
    fn stress_only_errors_never_enter_paradigm_exceptions() {
        // `бваро́т` stressed on another stem vowel; `дваро́т`, `дварота́` on
        // the ending after its lemma, as too few words are to make a
        // pattern of: their letters are the paradigm's, only their stress
        // their own.
        let mut words = regulars();
        words.push("бваро'т бваро'та бваро'ты бваро'тами".into());
        words.push("дваро'т дварота' двароты' дварота'ми".into());
        let (g, lexemes) = nouns(&words);
        regular_but_for_stress(&g, &lexemes, &["бварот", "дварот"]);
        let Some(a) = &g.accent else {
            panic!("no accent")
        };
        assert!(a.class.listed("бварот").next().is_some());
    }

    #[test]
    fn stress_homographs_disambiguate_when_marked() {
        // `ка́тар` stressed on its stem throughout, `ката́р`, `катара́` on the
        // ending after its lemma; `о́рган`, `органа́` and `орга́н`, `орга́на`
        // on different stem vowels.
        let mut words = regulars();
        let after = |c: &&str| format!("{c}иро'т {c}ирота' {c}ироты' {c}ирота'ми");
        words.extend(CONSONANTS.iter().take(4).map(after));
        words.extend(
            [
                "ка'тар ка'тара ка'тары ка'тарами",
                "о'рган органа' органы' органа'ми",
                "ката'р катара' катары' катара'ми",
                "орга'н орга'на орга'ны орга'нами",
            ]
            .map(String::from),
        );
        let (g, lexemes) = nouns(&words);
        let marked = [
            ("ка'тар", "ка'тара"),
            ("ката'р", "катара'"),
            ("о'рган", "органа'"),
            ("орга'н", "орга'на"),
        ];
        for (typed, want) in marked {
            let p = gives(&g, typed, 1, want);
            assert!(p.iter().any(|&p| p > 0.999), "{typed}");
        }
        for (typed, [x, y]) in [
            ("катар", ["ка'тара", "катара'"]),
            ("орган", ["органа'", "орга'на"]),
        ] {
            let (x, y) = (gives(&g, typed, 1, x), gives(&g, typed, 1, y));
            let total: f32 = x.iter().chain(&y).sum();
            assert!(
                (total - 1.0).abs() < 1e-4 && !x.is_empty() && !y.is_empty(),
                "{typed}"
            );
        }
        // Each homograph, marked, gives its own forms; neither is listed.
        regular_but_for_stress(&g, &lexemes, &["катар", "орган"]);

        // Sharing the plain prediction must not share the stress judgment.
        let key = "орган";
        let chosen = g.best(key, 1, &flexion::Known::default());
        let mut l = lexemes
            .iter()
            .find(|l| l.key == key && l.cells[1][0] != chosen)
            .unwrap()
            .clone();
        assert_eq!(g.accent.as_ref().unwrap().class.listed(key).count(), 2);
        l.cells = vec![vec![], l.cells[1].clone()];
        let w = word(key, &[]);
        assert!(misbuilt(&g, &[l.clone()], std::slice::from_ref(&w), |_| true, "").is_empty());
        l.full = key.into();
        let want = l.cells[1][0].clone();
        assert_eq!(
            misbuilt(&g, &[l], &[w], |_| true, ""),
            [(key.into(), 1, want, false)]
        );

        // Vowel-ending `Place::Stem` vs `Place::Ending` homographs (`ви́на`/`вина́`).
        let mut a_words: Vec<String> = CONSONANTS
            .iter()
            .flat_map(|c| {
                [
                    format!("{c}ора' {c}оры' {c}о'ры {c}о'рами"),
                    format!("{c}а'ла {c}а'лы {c}а'лы {c}а'лами"),
                ]
            })
            .collect();
        a_words
            .extend(["ви'на ви'ны ви'ны ви'нами", "вина' вины' ви'ны ви'нами"].map(String::from));
        let (ga, lex_a) = nouns(&a_words);
        assert!(gives(&ga, "ви'на", 1, "ви'ны").iter().any(|&p| p > 0.999));
        assert!(gives(&ga, "вина'", 1, "вины'").iter().any(|&p| p > 0.999));
        let (x, y) = (
            gives(&ga, "вина", 1, "ви'ны"),
            gives(&ga, "вина", 1, "вины'"),
        );
        let total: f32 = x.iter().chain(&y).sum();
        assert!((total - 1.0).abs() < 1e-4 && !x.is_empty() && !y.is_empty());
        regular_but_for_stress(&ga, &lex_a, &["вина"]);
    }

    #[test]
    fn homograph_sampling_and_multi_source_stay_clean() {
        let mut raw = regulars();
        let after = |c: &&str| format!("{c}иро'т {c}ирота' {c}ироты' {c}ирота'ми");
        raw.extend(CONSONANTS.iter().take(4).map(after));
        raw.extend([
            "о'рган органа' органы' органа'ми".into(),
            "орга'н орга'на орга'ны орга'нами".into(),
        ]);
        let orthography = noun_orthography();
        let make = |order: usize, line: &str, source: u8, senses: u16| {
            let forms: Vec<String> = line.split_whitespace().map(stressed).collect();
            let key = orthography.key(&orthography.read(&forms[0]).letters);
            Entry {
                lemma: key.clone(),
                full: forms[0].clone(),
                key,
                cells: forms.into_iter().map(|f| vec![f]).collect(),
                weight: senses,
                order,
                source,
                ..Entry::default()
            }
        };
        // Case 1: max_words excludes primary `о'рган` (low senses); secondary
        // must NOT enter accent() as an orphan.
        let mut lexemes: Vec<Entry> = raw
            .iter()
            .enumerate()
            .map(|(i, l)| make(i, l, 0, if l.starts_with("о'") { 1 } else { 10 }))
            .collect();
        let g = learn(
            orthography,
            &noun_shape(Some(CONSONANTS.len() + 4)),
            &lexemes,
            Settings::default(),
        )
        .unwrap()
        .grammar;
        if let Some(a) = &g.accent {
            assert!(a.class.listed("орган").next().is_none());
        }
        // Case 2: source 0 has primary `о'рган`, source 1 has `[орга'н, о'рган]`
        // (reversed order); `орга'н` is learned once and `о'рган` is not duplicated.
        lexemes.pop();
        lexemes.push(make(0, "орга'н орга'на орга'ны орга'нами", 1, 5));
        lexemes.push(make(1, "о'рган органа' органы' органа'ми", 1, 5));
        let g = learn(
            orthography,
            &noun_shape(None),
            &lexemes,
            Settings::default(),
        )
        .unwrap()
        .grammar;
        let a = g.accent.as_ref().expect("accent");
        let classes: Vec<u16> = a.class.listed("орган").collect();
        assert_eq!(classes.len(), 2, "{classes:?}");
        assert!(gives(&g, "о'рган", 1, "органа'").iter().any(|&p| p > 0.999));
        assert!(gives(&g, "орга'н", 1, "орга'на").iter().any(|&p| p > 0.999));
    }

    #[test]
    fn partial_tables_merge_when_compatible_and_stay_apart_on_contradiction() {
        use flexion::Form;
        let mk = |k: &str, fs: &[&str]| {
            let mut w = word(k, fs);
            w.cells
                .iter_mut()
                .for_each(|c| c.retain(|f| !f.letters.is_empty()));
            w
        };
        let full = |p: &Paradigm<'_>| (0..4).all(|c| matches!(p.own(c), Some(Form::Pattern(_))));
        // Complementary halves of each class merge; contradicting classes stay apart.
        let words = [
            mk("kota", &["kota", "kotab", "kotac", ""]),
            mk("rana", &["rana", "", "ranac", "ranad"]),
            mk("mila", &["mila", "milab", "milax", ""]),
            mk("pina", &["pina", "", "pinax", "pinad"]),
        ];
        let an: Vec<Analyzed> = words.iter().map(analyze).collect();
        let (ps, asgn) = paradigms(&words, &an, &noun_shape(None));
        assert_eq!(ps.len(), 2);
        assert!(asgn[0] == asgn[1] && asgn[2] == asgn[3] && asgn[0] != asgn[2]);
        assert!(ps.iter().all(full));
        // Direct merge_partial probes on rebuildable signatures of lemma `~a`; checks cluster id per row.
        let check = |name: &str, spec: &str, want: &str| {
            let (mut ws, mut an, mut sigs, mut own, mut starts) =
                (vec![], vec![], vec![], vec![], vec![]);
            for (s, part) in spec.split(';').enumerate() {
                let (n, row) = part.split_once(':').unwrap();
                let pats: Vec<&str> = row.split_whitespace().collect();
                let cells: Vec<Option<String>> =
                    pats.iter().map(|&p| (p != "_").then(|| p.into())).collect();
                let sig: Vec<_> = pats
                    .iter()
                    .map(|&p| (p != "_").then(|| usual(p).into()))
                    .collect();
                sigs.push(("~a".into(), sig));
                starts.push(ws.len());
                for k in 0..n.parse::<usize>().unwrap() {
                    let st = format!("w{s}x{k}");
                    let mut w = word(&format!("{st}a"), &[]);
                    let f = |v| Written {
                        letters: pattern::fill(v, &[&st]),
                        stress: None,
                        casing: flexion::Casing::Lower,
                    };
                    w.cells = pats
                        .iter()
                        .map(|&p| match p {
                            "_" | DERIVED => vec![],
                            _ => p.split('|').map(f).collect(),
                        })
                        .collect();
                    ws.push(w);
                    an.push(Analyzed {
                        lemma: "~a".into(),
                        cells: cells.clone(),
                        stems: vec![st],
                    });
                    own.push(s);
                }
            }
            let n = sigs[0].1.len();
            let mut sh = noun_shape(None);
            (sh.cells, sh.coordinates, sh.names) = (n, vec![vec![]; n], vec![String::new(); n]);
            merge_partial(&ws, &an, &sh, &mut sigs, &mut own);
            let got: String = starts
                .iter()
                .map(|&i| char::from(b'0' + own[i] as u8))
                .collect();
            assert_eq!(got, want, "{name}");
            assert_eq!(
                sigs.len(),
                starts.iter().map(|&i| own[i]).max().unwrap() + 1
            );
        };
        // Majority imports (> 1/2) merge without evidence; minority/tied (<= 1/2) count all real
        // shared cells: missing a merge (left to completion) is preferred to a wrong merge.
        for case in [
            "contradiction   / 01    / 1:~a ~o ~i ~e _;1:~a ~o ~z _ ~u",
            "lemma-only      / 01    / 1:~a ~ab _ _;1:~a _ _ ~ad",
            "derived-only    / 01    / 1:~a ~ab = _;1:~a ~ab _ ~ad",
            "small-1v1       / 0123  / 1:~a ~o ~i _;1:~a ~o _ ~u;1:~a ~o ~e _;1:~a ~o _ ~a",
            "small-2v1       / 001   / 2:~a ~o ~i _;2:~a ~o _ ~u;1:~a ~o ~e ~a",
            "correlated      / 012   / 3:~a ~o ~e ~i _;4:~a ~o ~e _ ~u;3:~a ~x ~y ~z ~w",
            "sol-majority    / 001   / 2:~a ~o ~i _;2:~a ~o _ ~u;1:~a ~x ~e ~a",
            "opus-stray      / 0012  / 2:~a ~o ~i _;2:~a ~o _ ~u;1:~a ~o ~e ~a;1:~a ~q _ _",
            "astra-majority  / 001   / 2:~a ~s ~x _;2:~a ~s _ ~y;1:~a ~t ~z ~w",
            "grok-majority   / 0012  / 3:~a ~s ~t ~p _;3:~a ~s ~t _ ~q;1:~a ~s ~t ~P ~Q;1:~a ~S ~T ~p ~q",
            "astra-mixed-pop / 0012  / 1:~a ~s ~t ~x _;1:~a ~s ~t _ ~y;3:~a ~v ~u ~z _;10:~a _ ~t _ ~w",
            "joint-half      / 0012  / 1:~a ~o ~e ~i _;1:~a ~o ~e _ ~u;1:~a ~x ~e ~z ~w;1:~a ~o ~y ~z ~w",
            "grok-joint      / 00123 / 5:~a ~s ~t ~x _;5:~a ~s ~t _ ~y;6:~a ~s ~T ~z ~w;6:~a ~S ~t ~z ~w;2:~a ~S ~T ~z ~w",
            "grok-unanimous  / 0123  / 1:~a ~s ~t ~x _;1:~a ~s ~t _ ~y;5:~a ~s ~t ~z ~w;10:~a _ ~u ~p ~q",
            "astra-unanimous / 012   / 1:~a ~s ~t ~x _;1:~a ~s ~t _ ~y;3:~a ~v _ ~z ~w",
            "obs-zero        / 00112 / 1:~a ~s _ ~x _;1:~a _ ~t ~x _;1:~a ~s _ _ ~y;1:~a _ ~t _ ~y;3:~a _ _ ~z ~w",
            "variant         / 01    / 1:~a ~ab ~ac|~az _;1:~a _ ~ac ~ad",
        ] {
            let mut it = case.split('/').map(str::trim);
            let (name, want, spec) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap());
            check(name, spec, want);
        }
    }

    #[test]
    fn rejected_phrase_frame_stays_attested_for_paradigms() {
        let o = Orthography {
            vowels: "aeıioöuü",
            ..Default::default()
        };
        let rows = [
            ("almak", Some("alacak mı")),
            ("gelmek", Some("gelecek mi")),
            ("bilmek", None),
            ("vermek", None),
        ];
        let lexemes: Vec<_> = rows
            .into_iter()
            .enumerate()
            .map(|(order, (l, f))| Entry {
                lemma: l.into(),
                full: l.into(),
                key: l.into(),
                cells: vec![vec![l.into()], f.into_iter().map(Into::into).collect()],
                order,
                ..Entry::default()
            })
            .collect();
        let mut sh = noun_shape(None);
        (sh.cells, sh.coordinates, sh.names) =
            (2, vec![vec![0], vec![1]], vec!["c0".into(), "c1".into()]);
        let got = learn(o, &sh, &lexemes, Settings::default()).unwrap();
        assert!(got.seen.iter().any(|s| s[1]), "seen={:?}", got.seen);
        assert!(got.grammar.paradigms.iter().any(|p| p.own(1).is_some()));
        assert_eq!(got.grammar.total_cells(), 2);
    }

    #[test]
    fn compound_choice_keeps_space_and_hyphen_joiners_separate() {
        let s = Settings::default().smoothing;
        // Imbalanced: 5 space-joined `Each` and 0 hyphenated -> hyphenated
        // words must get 100% `Last` and zero `Each` probability.
        let skewed: Vec<(String, Compound)> = ["se ", "me ", "te ", "nous ", "vous "]
            .into_iter()
            .map(|k| (k.to_string(), Compound::Each))
            .collect();
        let choice = learn_compounds(&skewed, Settings::default()).expect("compound choice");
        let hy = choice.read("entre-", s, |_| true);
        assert_eq!(hy.len(), 1);
        assert_eq!(hy[0].value, Compound::Last);
        assert!((hy[0].probability - 1.0).abs() < 1e-6);
        assert_eq!(choice.read("se ", s, |_| true)[0].value, Compound::Each);

        // Mixed imbalanced + exception invariance: every training word reads
        // back to its own label.
        let mixed = vec![
            ("se ".to_string(), Compound::Each),
            ("le ".to_string(), Compound::Each),
            ("a-".to_string(), Compound::Last),
            ("b-".to_string(), Compound::Last),
            ("c-".to_string(), Compound::Each),
        ];
        let choice = learn_compounds(&mixed, Settings::default()).expect("mixed choice");
        for (k, want) in &mixed {
            assert_eq!(choice.read(k, s, |_| true)[0].value, *want, "key={k:?}");
        }
        assert_eq!(choice.read("entre-", s, |_| true)[0].value, Compound::Last);

        // When every compound is `Last`, no compound choice is emitted.
        assert!(
            learn_compounds(
                &[("sous-".to_string(), Compound::Last)],
                Settings::default()
            )
            .is_none()
        );
    }

    #[test]
    fn adjacent_reduplication_learns_copy_and_copy_laws_without_mixing_gaps() {
        // Devanagari-style adjacent reduplication (`%~`, e.g. `प~`, `त~`) plus
        // palatalized copy (`क → च`, learned as `Change::Copy`).
        let o = Orthography {
            vowels: "a",
            ..Default::default()
        };
        let rows = [
            ("पत्", "पपत", "पपतु"),
            ("पद्", "पपद", "पपदु"),
            ("तर्", "ततर", "ततरु"),
            ("तप्", "ततप", "ततपु"),
            ("दम्", "ददम", "ददमु"),
            ("नम्", "ननम", "ननमु"),
            ("मन्", "ममन", "ममनु"),
            ("लभ्", "ललभ", "ललभु"),
            ("कण्", "चकण", "चकणु"),
            ("कम्", "चकम", "चकमु"),
            ("कर्", "चकर", "चकरु"),
            ("कल्", "चकल", "चकलु"),
            ("कष्", "चकष", "चकषु"),
            ("कद्", "चकद", "चकदु"),
            ("कत्", "चकत", "चकतु"),
            ("कन्", "चकन", "चकनु"),
        ];
        let lexemes: Vec<_> = rows
            .into_iter()
            .enumerate()
            .map(|(order, (l, f1, f2))| Entry {
                lemma: l.into(),
                full: l.into(),
                key: l.into(),
                cells: vec![vec![l.into()], vec![f1.into()], vec![f2.into()]],
                order,
                ..Entry::default()
            })
            .collect();
        let mut sh = noun_shape(None);
        (sh.cells, sh.coordinates, sh.names) = (
            3,
            vec![vec![0], vec![1], vec![2]],
            vec!["c0".into(), "c1".into(), "c2".into()],
        );
        let got = learn(o, &sh, &lexemes, Settings::default()).unwrap();
        let known = flexion::Known {
            forms: &[],
            inherent: &[],
            full: true,
        };
        // Unseen stem with plain initial consonant copies itself (`व → वव`).
        let v_tbl = got.grammar.table("वद्", &known);
        assert_eq!(v_tbl[1][0].form, "ववद");
        assert_eq!(v_tbl[2][0].form, "ववदु");
        // Unseen stem starting with `क` applies the learned `Change::Copy` (`क → च`).
        let k_tbl = got.grammar.table("कप्", &known);
        assert_eq!(k_tbl[1][0].form, "चकप");
        assert_eq!(k_tbl[2][0].form, "चकपु");

        // Non-mixing across gaps: 2 distinct letters with `between = None` and
        // 2 distinct letters with `between = Some('e')` must NOT combine to >= 3.
        let mut mixed = vec![
            Analyzed {
                lemma: "~".into(),
                stems: vec!["pa".into()],
                cells: vec![Some("p~".into())],
            },
            Analyzed {
                lemma: "~".into(),
                stems: vec!["ta".into()],
                cells: vec![Some("t~".into())],
            },
            Analyzed {
                lemma: "~".into(),
                stems: vec!["ka".into()],
                cells: vec![Some("ke~".into())],
            },
            Analyzed {
                lemma: "~".into(),
                stems: vec!["ma".into()],
                cells: vec![Some("me~".into())],
            },
        ];
        reduplicate(&mut mixed, 1);
        assert!(
            mixed
                .iter()
                .all(|a| !a.cells[0].as_deref().unwrap_or("").contains(pattern::COPY)),
            "mixed gaps should not trigger reduplication"
        );

        // At most one `COPY` mark is emitted per stem piece even when both gaps
        // are active on the same cell and a pattern repeats the stem's initial.
        let mut both_gaps = vec![
            Analyzed {
                lemma: "~".into(),
                stems: vec!["aa".into()],
                cells: vec![Some("aa~".into())],
            },
            Analyzed {
                lemma: "~".into(),
                stems: vec!["ba".into()],
                cells: vec![Some("ba~".into())],
            },
            Analyzed {
                lemma: "~".into(),
                stems: vec!["ca".into()],
                cells: vec![Some("ca~".into())],
            },
            Analyzed {
                lemma: "~".into(),
                stems: vec!["da".into()],
                cells: vec![Some("d~".into())],
            },
            Analyzed {
                lemma: "~".into(),
                stems: vec!["fa".into()],
                cells: vec![Some("f~".into())],
            },
        ];
        reduplicate(&mut both_gaps, 1);
        let aa_pat = both_gaps[0].cells[0].as_deref().unwrap_or("");
        assert_eq!(
            aa_pat.chars().filter(|&c| c == pattern::COPY).count(),
            1,
            "expected at most one COPY mark per stem piece, got {aa_pat:?}"
        );

        // Intervening vowel in gapped reduplication (`रु~`, `चि~`) must NOT be
        // miscounted as a mapped adjacent copy (`र%~` / `च%~`) when the same
        // cell has adjacent reduplication (`प~`, `त~`, `द~`, `न~`, `म~`).
        let mut mixed_u: Vec<Analyzed> = ["पत", "तर", "दम", "नम", "मन"]
            .into_iter()
            .map(|st| {
                let first = st.chars().next().unwrap();
                Analyzed {
                    lemma: "~".into(),
                    stems: vec![st.into()],
                    cells: vec![Some(format!("{first}~"))],
                }
            })
            .chain(
                ["रोध", "रोह", "रोद", "रोप", "रोम", "रोल"]
                    .into_iter()
                    .map(|st| Analyzed {
                        lemma: "~".into(),
                        stems: vec![st.into()],
                        cells: vec![Some("रु~".into())],
                    }),
            )
            .collect();
        reduplicate(&mut mixed_u, 1);
        for a in &mixed_u[5..] {
            assert_eq!(a.cells[0].as_deref(), Some("रु~"));
        }

        // Doubled forms (`p~ p~` and mapped `च~ च~` with a single stem piece)
        // cycle `stems`, treat whitespace as a word boundary, and rewrite BOTH
        // `~` occurrences to `%~ %~`.
        let mut doubled: Vec<Analyzed> = ["pa", "ta", "ka", "ma", "na"]
            .into_iter()
            .enumerate()
            .map(|(i, st)| {
                let first = st.chars().next().unwrap();
                let pat = if i == 0 {
                    format!("{first}~ {first}~")
                } else {
                    format!("{first}~")
                };
                Analyzed {
                    lemma: "~".into(),
                    stems: vec![st.into()],
                    cells: vec![Some(pat)],
                }
            })
            .chain(
                ["कण", "कम", "कर", "कल", "कष"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, st)| Analyzed {
                        lemma: "~".into(),
                        stems: vec![st.into()],
                        cells: vec![Some(if i == 0 {
                            "च~ च~".into()
                        } else {
                            "च~".into()
                        })],
                    }),
            )
            .collect();
        reduplicate(&mut doubled, 1);
        assert_eq!(doubled[0].cells[0].as_deref(), Some("%~ %~"));
        assert_eq!(doubled[5].cells[0].as_deref(), Some("%~ %~"));

        // A single multi-piece word cannot satisfy `Copying::usual`'s distinct-
        // word threshold (`MIN_WORDS`) to unlock mapped copies.
        let mut single_word = vec![Analyzed {
            lemma: "~~~~~".into(),
            stems: vec![
                "pa".into(),
                "ta".into(),
                "ka".into(),
                "ma".into(),
                "na".into(),
            ],
            cells: vec![Some("p~t~k~m~n~".into())],
        }];
        for s in ["qa", "qe", "qi", "qo", "qu", "qy"] {
            single_word.push(Analyzed {
                lemma: "~".into(),
                stems: vec![s.into()],
                cells: vec![Some("z~".into())],
            });
        }
        reduplicate(&mut single_word, 1);
        for a in &single_word[1..] {
            assert_eq!(a.cells[0].as_deref(), Some("z~"));
        }
    }

    #[test]
    fn post_laws_partial_merge_unifies_harmonized_complementary_paradigms() {
        // Two partial paradigms that initially contradict on cell 1 (`~ban` vs
        // `~ben`, blocking pre-laws `merge_partial`) become compatible after
        // vowel harmony rewrites both to `~bAn`, and merge into one full
        // paradigm combining complementary cells 2 and 3.
        let o = Orthography {
            vowels: "aeouäö",
            ..Default::default()
        };
        let mut sh = noun_shape(None);
        (sh.cells, sh.coordinates, sh.names) = (
            4,
            vec![vec![0], vec![1], vec![2], vec![3]],
            vec!["c0".into(), "c1".into(), "c2".into(), "c3".into()],
        );
        let par = |name: &'static str, table: &'static str| Paradigm {
            name: Cow::Borrowed(name),
            words: 0,
            lemma: Cow::Borrowed("~"),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed(table),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        // Post-harmony paradigms: both share `~bAn` in cell 1, while `p0` has
        // cell 2 (`~tOl`) and `p1` has cell 3 (`~nAk`).
        let pars = vec![
            par("p0", "~\t~bAn\t~tOl\t=\t"),
            par("p1", "~\t~bAn\t=\t~nAk\t"),
        ];
        // Words whose observed cells match their paradigm (represented directly
        // as post-harmony strings with `program = None`).
        let words = vec![
            crate::laws::Word {
                letters: "hal",
                forms: vec![Some("hal"), Some("halbAn"), Some("haltOl"), None],
            },
            crate::laws::Word {
                letters: "kel",
                forms: vec![Some("kel"), Some("kelbAn"), None, Some("kelnAk")],
            },
        ];
        let empty_analyses = |n: usize, cells: usize| -> Vec<Analyzed> {
            (0..n)
                .map(|_| Analyzed {
                    lemma: "~".into(),
                    stems: Vec::new(),
                    cells: vec![None; cells],
                })
                .collect()
        };
        let (merged, assign) = merge_partial_paradigms(
            &o,
            &words,
            &empty_analyses(2, 4),
            &sh,
            None,
            pars.clone(),
            vec![0, 1],
        );
        assert_eq!(merged.len(), 1);
        assert_eq!(assign, vec![0, 0]);
        assert_eq!(merged[0].table.split('\t').nth(1), Some("~bAn"));
        assert_eq!(merged[0].table.split('\t').nth(2), Some("~tOl"));
        assert_eq!(merged[0].table.split('\t').nth(3), Some("~nAk"));

        // If a member word has an attested form in the missing cell that
        // conflicts with the other paradigm's pattern, the merge is rejected.
        let conflict_words = vec![
            crate::laws::Word {
                letters: "hal",
                forms: vec![Some("hal"), Some("halbAn"), Some("haltOl"), Some("halDIFF")],
            },
            crate::laws::Word {
                letters: "kel",
                forms: vec![Some("kel"), Some("kelbAn"), None, Some("kelnAk")],
            },
        ];
        let (kept, keep_assign) = merge_partial_paradigms(
            &o,
            &conflict_words,
            &empty_analyses(2, 4),
            &sh,
            None,
            pars.clone(),
            vec![0, 1],
        );
        assert_eq!(kept.len(), 2);
        assert_eq!(keep_assign, vec![0, 1]);

        // An attested referral-derived cell (`analyses[w].cells[3] == Some("=")`)
        // must NOT be overwritten by another paradigm's explicit pattern even
        // though `law_words` masks referral cells to `None`.
        let mut ref_analyses = empty_analyses(2, 4);
        ref_analyses[0].cells[3] = Some(DERIVED.into());
        let (ref_kept, ref_assign) =
            merge_partial_paradigms(&o, &words, &ref_analyses, &sh, None, pars, vec![0, 1]);
        assert_eq!(ref_kept.len(), 2);
        assert_eq!(ref_assign, vec![0, 1]);

        // Convergent independent merges (`p0+p1` and `p2+p3` each reaching
        // full tables with identical `(lemma, table)`) must deduplicate into
        // one surviving paradigm. Every pair shares exactly 3 non-lemma cells;
        // `p0+p1` has weight 4 (pops first, hits full=6), making edges touching
        // `p0`/`p1` stale, then `p2+p3` pops next and hits the identical full=6.
        let mut sh6 = noun_shape(None);
        (sh6.cells, sh6.coordinates, sh6.names) = (
            6,
            (0..6).map(|i| vec![i]).collect(),
            (0..6).map(|i| format!("c{i}")).collect(),
        );
        let conv_pars = vec![
            par("p0", "~\t~a\t~b\t~c\t~d\t=\t"),
            par("p1", "~\t~a\t~b\t~c\t=\t~e\t"),
            par("p2", "~\t~a\t~b\t=\t~d\t~e\t"),
            par("p3", "~\t~a\t=\t~c\t~d\t~e\t"),
        ];
        let conv_words = vec![
            crate::laws::Word {
                letters: "hal",
                forms: vec![
                    Some("hal"),
                    Some("hala"),
                    Some("halb"),
                    Some("halc"),
                    Some("hald"),
                    None,
                ],
            },
            crate::laws::Word {
                letters: "bal",
                forms: vec![
                    Some("bal"),
                    Some("bala"),
                    Some("balb"),
                    Some("balc"),
                    Some("bald"),
                    None,
                ],
            },
            crate::laws::Word {
                letters: "kel",
                forms: vec![
                    Some("kel"),
                    Some("kela"),
                    Some("kelb"),
                    Some("kelc"),
                    None,
                    Some("kele"),
                ],
            },
            crate::laws::Word {
                letters: "tel",
                forms: vec![
                    Some("tel"),
                    Some("tela"),
                    Some("telb"),
                    Some("telc"),
                    None,
                    Some("tele"),
                ],
            },
            crate::laws::Word {
                letters: "mol",
                forms: vec![
                    Some("mol"),
                    Some("mola"),
                    Some("molb"),
                    None,
                    Some("mold"),
                    Some("mole"),
                ],
            },
            crate::laws::Word {
                letters: "nol",
                forms: vec![
                    Some("nol"),
                    Some("nola"),
                    None,
                    Some("nolc"),
                    Some("nold"),
                    Some("nole"),
                ],
            },
        ];
        let (conv_merged, conv_assign) = merge_partial_paradigms(
            &o,
            &conv_words,
            &empty_analyses(6, 6),
            &sh6,
            None,
            conv_pars,
            vec![0, 0, 1, 1, 2, 3],
        );
        assert_eq!(conv_merged.len(), 1);
        assert_eq!(conv_assign, vec![0, 0, 0, 0, 0, 0]);
        assert_eq!(conv_merged[0].table.split('\t').nth(1), Some("~a"));
        assert_eq!(conv_merged[0].table.split('\t').nth(2), Some("~b"));
        assert_eq!(conv_merged[0].table.split('\t').nth(3), Some("~c"));
        assert_eq!(conv_merged[0].table.split('\t').nth(4), Some("~d"));
        assert_eq!(conv_merged[0].table.split('\t').nth(5), Some("~e"));
    }
}
