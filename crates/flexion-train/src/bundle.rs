//! A run's bundle: every form it scored, the entries they are of and the
//! facts no form holds, one gzipped JSON line each (`build` keeps one beside
//! its grammars, see [`crate::saved`]; `try --save` writes one); and the
//! queries over it for every number of the report (see [`crate::report`]).

use crate::eval::{self, FloorOutcome, Input, Outcome, Score};
use crate::extract::{Lexeme, Of};
use crate::learn::Stats;
use crate::measure::{self, Comparison};
use flate2::{Compression, read::MultiGzDecoder, write::GzEncoder};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};

/// Where a crate keeps its report's facts, beside its README.
pub const FACTS: &str = "measured.json";

/// How a scored form was asked: a held-out word as each [`Input`], or its
/// held cells; the shipped grammar on its own words; each left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Scope {
    Headword,
    Full,
    Citation,
    Features,
    Given(usize),
    HeldCells,
    Reproduced,
    LeftOut,
}

impl Scope {
    pub fn of(input: Input<'_>) -> Scope {
        match input {
            Input::Headword => Scope::Headword,
            Input::Full => Scope::Full,
            Input::Citation(_) => Scope::Citation,
            Input::Features => Scope::Features,
            Input::Given(k) => Scope::Given(k),
        }
    }

    /// Whether its forms are of the dictionary's own words, not held out.
    pub fn own(self) -> bool {
        matches!(self, Scope::Reproduced | Scope::LeftOut)
    }
}

/// An entry asked, scored forms or not: `id`, its key and `#` its place
/// among the homographs asked; `typed`, its lemma as written (see
/// [`eval::ceiling_of`]); `on`, a training word's root (see
/// [`crate::pipeline::on_training`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub typed: String,
    pub of: Of,
    pub on: bool,
    #[serde(default)]
    pub identity: Option<Identity>,
}

/// Stable across scoring implementations. A homograph's ordinal alone is not an identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    pub family: String,
    pub entry: u64,
    /// `Given(k)` supplies the first k of these cells with the fully spelled lemma.
    pub given: Vec<usize>,
}

fn fingerprint(value: &impl Serialize) -> Result<u64, String> {
    let mut h = crate::Hashing::new();
    serde_json::to_writer(&mut h, value).map_err(|e| e.to_string())?;
    Ok(h.finish())
}

/// The entries of `words`, `entries` as learned, `on` as given.
pub fn roster(
    corpus: &crate::corpus::Corpus<'_>,
    words: &[&Lexeme],
    entries: &[crate::Entry],
    on: &[bool],
    given: bool,
    lemma: Option<usize>,
) -> Result<Vec<Entry>, String> {
    if words.len() != entries.len() {
        return Err("roster and entry counts differ".into());
    }
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let ids = words.iter().map(|l| {
        let n = seen.entry(l.key.as_str()).or_default();
        *n += 1;
        format!("{}#{n}", l.key)
    });
    (ids.zip(words).zip(entries).enumerate())
        .map(|(i, ((id, l), e))| {
            let given = if given {
                (1..=3)
                    .rev()
                    .find_map(|k| eval::given_cells(e, k, lemma))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            Ok(Entry {
                id,
                typed: e.lemma.clone(),
                of: l.of,
                on: on.get(i).copied().unwrap_or(false),
                identity: Some(Identity {
                    family: corpus.family(l).to_owned(),
                    entry: fingerprint(e)?,
                    given,
                }),
            })
        })
        .collect()
}

/// What a build knows of a part of speech that no form holds: the shipped
/// grammar's statistics, sound laws, rules and listed words, the scored
/// one's (on eight tenths), the reproduced words' `(cells, with a form)`
/// (see [`eval::completion`]), what applies to it (a closed class, principal
/// parts, inherent features, stated length), whether its words were left
/// out a tenth at a time (see [`crate::pipeline::left_out`]) and its blocks
/// of cells.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartFacts {
    pub sharpness: flexion::Sharpness,
    pub trust: flexion::Trust,
    pub stats: Stats,
    pub laws: Vec<String>,
    pub rules: usize,
    pub exceptions: usize,
    pub scored_stats: Stats,
    pub scored_laws: Vec<String>,
    pub complete: (usize, usize),
    pub closed: bool,
    pub citation: bool,
    pub features: bool,
    pub stated: bool,
    pub by_tenth: bool,
    pub blocks: Vec<(String, std::ops::Range<usize>)>,
}

/// A run's visible data and fit. Never hash a hidden tenth into a development run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
    pub fold: u64,
    pub revision: u64,
    pub data: u64,
    pub training: u64,
    pub options: String,
}

impl Context {
    pub fn new(
        fold: u64,
        views: &crate::corpus::Views<'_>,
        options: String,
    ) -> Result<Self, String> {
        Ok(Self {
            fold,
            revision: crate::saved::revision()?,
            data: fingerprint(&views.all().parts())?,
            training: fingerprint(&views.train().parts())?,
            options,
        })
    }
}

/// What reached this part's learner, after sampling, host words and masking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inputs {
    pub taught: u64,
    pub calibrated: Option<u64>,
    pub masked: Vec<usize>,
}

impl Inputs {
    pub fn new(
        train: &[crate::Entry],
        calibration: Option<&[crate::Entry]>,
        masked: &[usize],
    ) -> Result<Self, String> {
        Ok(Self {
            taught: fingerprint(&train)?,
            calibrated: calibration.map(|c| fingerprint(&c)).transpose()?,
            masked: masked.to_vec(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Line {
    Run {
        language: String,
        settings: String,
        /// Absent in bundles made before the supplied-cell order was mixed.
        #[serde(default)]
        given_policy: Option<String>,
        #[serde(default)]
        context: Option<Context>,
    },
    /// A part of speech begins: its name and its cells'.
    Part {
        name: String,
        cells: Vec<String>,
        #[serde(default)]
        citation: Vec<usize>,
        #[serde(default)]
        inputs: Option<Inputs>,
    },
    /// The entries the forms after it are of (see [`Scope::own`]).
    Entries { own: bool, entries: Vec<Entry> },
    /// A scored form, its right answer as
    /// read (see [`eval::as_read`]) and whether it is a phrase.
    Form {
        scope: Scope,
        outcome: Outcome,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gold: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        phrase: bool,
    },
    /// The floor (see [`eval::floor`]) on a held-out form.
    Floor(FloorOutcome),
    /// A part of speech's generated files' bytes.
    Bytes(Vec<(String, usize)>),
    /// A build's part of speech ends.
    Facts(PartFacts),
}

pub struct Writer<W: Write>(GzEncoder<W>);

impl<W: Write> Writer<W> {
    pub fn new(out: W) -> Self {
        Writer(GzEncoder::new(out, Compression::default()))
    }

    pub fn run(
        &mut self,
        language: &str,
        settings: crate::choose::Settings,
        context: &Context,
    ) -> Result<(), String> {
        self.line(&Line::Run {
            language: language.to_string(),
            settings: format!("{settings:?}"),
            given_policy: Some(eval::GIVEN_POLICY.to_string()),
            context: Some(context.clone()),
        })
    }

    pub fn line(&mut self, line: &Line) -> Result<(), String> {
        let mut text = serde_json::to_vec(line).map_err(|e| e.to_string())?;
        text.push(b'\n');
        self.0.write_all(&text).map_err(|e| e.to_string())
    }

    /// `outcomes` of `words`, with their right answers in every scope.
    pub fn forms(
        &mut self,
        scope: Scope,
        orthography: &flexion::Orthography<'_>,
        words: &[&crate::Entry],
        outcomes: &[Outcome],
    ) -> Result<(), String> {
        outcomes.iter().try_for_each(|o| {
            let want = words
                .get(o.word)
                .and_then(|l| l.cells.get(o.cell)?.first())
                .ok_or_else(|| format!("no gold for {scope:?} word {} cell {}", o.word, o.cell))?;
            self.line(&Line::Form {
                scope,
                outcome: o.clone(),
                gold: Some(eval::as_read(orthography, want)),
                phrase: want.contains(' '),
            })
        })
    }

    pub fn finish(self) -> Result<W, String> {
        self.0.finish().map_err(|e| e.to_string())
    }
}

/// The blocks of `cells`, as [`PartFacts`] keeps them.
pub fn blocks(cells: &crate::cells::Cells) -> Vec<(String, std::ops::Range<usize>)> {
    (cells.groups.iter())
        .map(|b| (b.name.to_string(), b.offset..b.offset + b.len()))
        .collect()
}

/// The lines of the bundle `gz` (gzip members one after the other: `try`
/// writes one per part of speech).
pub fn lines(gz: impl Read) -> impl Iterator<Item = Result<Line, String>> {
    BufReader::new(MultiGzDecoder::new(gz)).lines().map(|l| {
        let l = l.map_err(|e| e.to_string())?;
        serde_json::from_str(&l).map_err(|e| format!("{e}: {l}"))
    })
}

/// A part of speech's numbers in the report, by query over a build's bundle
/// (see [`query`]); `sizes`, its code's lines and bytes, are its printer's.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Facts {
    pub name: String,
    pub held_out: usize,
    pub headword: Score,
    pub full: Score,
    pub citation: Option<Score>,
    pub features: Option<Score>,
    pub given: Vec<Score>,
    pub interval: (f64, f64),
    pub floor: (f64, f64),
    pub against_floor: Comparison,
    pub compatible: Option<(f64, Comparison)>,
    pub ceiling: f64,
    pub on_training: Score,
    pub new_root: Score,
    pub by_entry: [Score; 3],
    pub phrases: Score,
    pub by_block: Option<f64>,
    pub blocks: Vec<(String, Score)>,
    pub reproduced: Score,
    pub left_out: Option<(Score, bool)>,
    pub grammar: PartFacts,
    pub sizes: (usize, usize),
}

/// One part of speech as read: the headword's forms whole (with their right
/// answers as read and phrase marks), the rest a scope at a time.
#[derive(Default)]
struct Part {
    name: String,
    held: Vec<Entry>,
    headword: Vec<Outcome>,
    gold: Vec<(Option<String>, bool)>,
    floor: Vec<FloorOutcome>,
    scope: Option<Scope>,
    rows: Vec<Outcome>,
    scores: BTreeMap<Scope, Score>,
}

impl Part {
    fn scored(&mut self) {
        if let Some(scope) = self.scope.take() {
            self.scores
                .insert(scope, Score::of(&std::mem::take(&mut self.rows)));
        }
    }
}

/// Every part of speech's facts, by query over a build's bundle `gz`, a
/// part held at a time.
pub fn facts(gz: impl Read) -> Result<Vec<Facts>, String> {
    let mut out = Vec::new();
    let mut part = Part::default();
    for line in lines(gz) {
        match line? {
            Line::Run { .. } | Line::Bytes(_) => {}
            Line::Part { name, .. } => {
                part = Part {
                    name,
                    ..Part::default()
                }
            }
            Line::Entries { own, entries } => {
                if !own {
                    part.held = entries;
                }
            }
            Line::Form {
                scope: Scope::Headword,
                outcome,
                gold,
                phrase,
            } => {
                part.headword.push(outcome);
                part.gold.push((gold, phrase));
            }
            Line::Form { scope, outcome, .. } => {
                if part.scope != Some(scope) {
                    part.scored();
                    part.scope = Some(scope);
                }
                part.rows.push(outcome);
            }
            Line::Floor(f) => part.floor.push(f),
            Line::Facts(f) => {
                part.scored();
                out.push(query(std::mem::take(&mut part), f));
            }
        }
    }
    Ok(out)
}

/// A part's facts from its lines and what no form holds: each as
/// [`crate::eval`] scores it (see the README's legend).
fn query(mut p: Part, grammar: PartFacts) -> Facts {
    let mut score = |s| p.scores.remove(&s).unwrap_or_default();
    let (held, headword, gold, floor) = (&p.held, &p.headword, &p.gold, &p.floor);
    let word = |o: &Outcome| held.get(o.word);
    let on = |o: &Outcome| word(o).is_some_and(|w| w.on);
    let against = |c| measure::compare(&eval::against_floor(headword, floor, |_| true, c));
    let answers = headword
        .iter()
        .zip(gold)
        .filter_map(|(o, (g, _))| Some((word(o)?.typed.as_str(), o.cell, g.clone()?)));
    let phrases: Vec<Outcome> = (headword.iter().zip(gold))
        .filter(|(_, (_, phrase))| *phrase)
        .map(|(o, _)| o.clone())
        .collect();
    let ranges: Vec<_> = grammar.blocks.iter().map(|(_, r)| r.clone()).collect();
    let (by_block, blocks) = eval::by_block(headword, &ranges);
    Facts {
        name: p.name,
        held_out: held.len(),
        headword: Score::of(headword),
        full: score(Scope::Full),
        citation: grammar.citation.then(|| score(Scope::Citation)),
        features: grammar.features.then(|| score(Scope::Features)),
        given: (1..=3).map(|k| score(Scope::Given(k))).collect(),
        interval: measure::interval(&eval::by_word(headword)),
        floor: eval::floor_shares(headword, floor),
        against_floor: against(false),
        compatible: (grammar.stated).then(|| (eval::floor_compatible(floor), against(true))),
        ceiling: eval::ceiling_of(answers, headword.len()),
        on_training: Score::of_filtered(headword, on),
        new_root: Score::of_filtered(headword, |o| !on(o)),
        by_entry: [Of::Own, Of::Form, Of::Spelling]
            .map(|of| Score::of_filtered(headword, |o| word(o).is_some_and(|w| w.of == of))),
        phrases: Score::of(&phrases),
        by_block,
        blocks: (grammar.blocks.iter().map(|(n, _)| n.clone()))
            .zip(blocks)
            .collect(),
        reproduced: score(Scope::Reproduced),
        left_out: (grammar.closed || held.len() < crate::pipeline::SMALL)
            .then(|| (score(Scope::LeftOut), grammar.by_tenth)),
        grammar,
        sizes: (0, 0),
    }
}

/// `facts` as a crate keeps them ([`FACTS`]): a line per part of speech.
pub fn facts_text(facts: &[Facts]) -> Result<String, String> {
    let line = |f| serde_json::to_string(f).map(|l| l + "\n");
    facts
        .iter()
        .map(line)
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())
}

pub fn read_facts(text: &str) -> Result<Vec<Facts>, String> {
    let line = |l| serde_json::from_str(l).map_err(|e| e.to_string());
    text.lines().map(line).collect()
}
