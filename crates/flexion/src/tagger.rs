//! Layer 5 contextual morphological disambiguator and lemmatizer built over
//! Layer 2 ([`Analyze`]): fuses a second-order Viterbi sequence tagger,
//! preposition case-government and neighbor-agreement potentials with
//! forward-verified [`Analyze`] readings to disambiguate POS, syncretic cells,
//! and out-of-vocabulary lemmas without neural black boxes.

use crate::Analyze;
use crate::analysis::{Analysis, Index};
use crate::choice::Status;
use crate::orthography::Recension;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::sync::Mutex;

/// Universal Dependencies v2 part-of-speech tag (17 closed UPOS tags).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Upos {
    Adj = 0,
    Adp = 1,
    Adv = 2,
    Aux = 3,
    Cconj = 4,
    Det = 5,
    Intj = 6,
    Noun = 7,
    Num = 8,
    Part = 9,
    Pron = 10,
    Propn = 11,
    Punct = 12,
    Sconj = 13,
    Sym = 14,
    Verb = 15,
    X = 16,
}

impl Upos {
    /// Number of standard UD part-of-speech tags.
    pub const COUNT: usize = 17;

    /// All 17 standard UD part-of-speech tags in index order.
    pub const ALL: [Upos; Self::COUNT] = [
        Upos::Adj,
        Upos::Adp,
        Upos::Adv,
        Upos::Aux,
        Upos::Cconj,
        Upos::Det,
        Upos::Intj,
        Upos::Noun,
        Upos::Num,
        Upos::Part,
        Upos::Pron,
        Upos::Propn,
        Upos::Punct,
        Upos::Sconj,
        Upos::Sym,
        Upos::Verb,
        Upos::X,
    ];

    /// Dense index in `0..Upos::COUNT`.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Recover a [`Upos`] from its dense index.
    pub fn from_index(index: usize) -> Option<Upos> {
        Self::ALL.get(index).copied()
    }

    /// Canonical UD string form (`"NOUN"`, `"VERB"`, ...).
    pub const fn as_str(self) -> &'static str {
        match self {
            Upos::Adj => "ADJ",
            Upos::Adp => "ADP",
            Upos::Adv => "ADV",
            Upos::Aux => "AUX",
            Upos::Cconj => "CCONJ",
            Upos::Det => "DET",
            Upos::Intj => "INTJ",
            Upos::Noun => "NOUN",
            Upos::Num => "NUM",
            Upos::Part => "PART",
            Upos::Pron => "PRON",
            Upos::Propn => "PROPN",
            Upos::Punct => "PUNCT",
            Upos::Sconj => "SCONJ",
            Upos::Sym => "SYM",
            Upos::Verb => "VERB",
            Upos::X => "X",
        }
    }

    /// Parse a canonical UD UPOS string.
    pub fn parse(s: &str) -> Option<Upos> {
        match s {
            "ADJ" => Some(Upos::Adj),
            "ADP" => Some(Upos::Adp),
            "ADV" => Some(Upos::Adv),
            "AUX" => Some(Upos::Aux),
            "CCONJ" => Some(Upos::Cconj),
            "DET" => Some(Upos::Det),
            "INTJ" => Some(Upos::Intj),
            "NOUN" => Some(Upos::Noun),
            "NUM" => Some(Upos::Num),
            "PART" => Some(Upos::Part),
            "PRON" => Some(Upos::Pron),
            "PROPN" => Some(Upos::Propn),
            "PUNCT" => Some(Upos::Punct),
            "SCONJ" => Some(Upos::Sconj),
            "SYM" => Some(Upos::Sym),
            "VERB" => Some(Upos::Verb),
            "X" => Some(Upos::X),
            _ => None,
        }
    }

    /// Whether this UPOS is an inflecting open content class (`NOUN`, `PROPN`, `ADJ`, `VERB`).
    pub const fn is_open_inflecting(self) -> bool {
        matches!(self, Upos::Noun | Upos::Propn | Upos::Adj | Upos::Verb)
    }
}

impl fmt::Display for Upos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Sorted UD morphological feature pairs `(Key, Value)` (e.g. `("Case", "Nom")`).
pub type Feats = Vec<(String, String)>;

/// Parse a CoNLL-U `FEATS` column (`Case=Nom|Number=Sing` or `_`) into sorted pairs.
pub fn parse_feats(raw: &str) -> Feats {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "_" {
        return Vec::new();
    }
    let mut out: Feats = trimmed
        .split('|')
        .filter_map(|item| {
            let (k, v) = item.split_once('=')?;
            let (k, v) = (k.trim(), v.trim());
            (!k.is_empty() && !v.is_empty()).then(|| (k.to_string(), v.to_string()))
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Format sorted feature pairs into canonical CoNLL-U `FEATS` notation (`_` when empty).
pub fn format_feats(feats: &[(String, String)]) -> String {
    if feats.is_empty() {
        return "_".to_string();
    }
    let mut out = String::new();
    for (i, (k, v)) in feats.iter().enumerate() {
        if i > 0 {
            out.push('|');
        }
        out.push_str(k);
        out.push('=');
        out.push_str(v);
    }
    out
}

/// Look up a single UD feature value by key (`"Case"`, `"Number"`, ...).
pub fn feat_value<'a>(feats: &'a [(String, String)], key: &str) -> Option<&'a str> {
    feats
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

/// How the tagger resolved a token's lemma and features.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagSource {
    /// Surface form observed in the UD training lexicon for this POS.
    Lexicon,
    /// Verified by a `flexion` Layer 2 morphological analyzer.
    Flexion {
        paradigm: String,
        status: Status,
        cell: Option<u16>,
    },
    /// Orthographic / suffix backoff rule.
    Suffix,
}

/// One candidate morphological reading (from Layer 2 or the lexicon).
#[derive(Debug, Clone, PartialEq)]
pub struct MorphReading {
    pub lemma: String,
    pub upos: Upos,
    pub feats: Feats,
    pub paradigm: Option<String>,
    pub status: Option<Status>,
    pub cell: Option<u16>,
    pub probability: f32,
}

/// One contextually disambiguated token.
#[derive(Debug, Clone, PartialEq)]
pub struct TaggedToken {
    pub surface: String,
    pub upos: Upos,
    pub lemma: String,
    pub feats: Feats,
    pub confidence: f32,
    pub source: TagSource,
    /// Every Layer 2 `(lemma, cell)` reading considered for this token, best
    /// first (empty when no analyzer read it).
    pub alternatives: Vec<MorphReading>,
}

/// Maximum cached surface keys held by one [`PosAnalyzer`].
const ANALYZE_CACHE_LIMIT: usize = 4096;

/// Cached `(surface -> [(limit, readings)])` map for [`PosAnalyzer`].
type AnalyzeCache<'g> = HashMap<String, Vec<(usize, Vec<Analysis<'g>>)>>;

/// One part-of-speech Layer 2 morphological analyzer paired with its prebuilt
/// [`Index`] and per-cell UD feature labels.
pub struct PosAnalyzer<'g> {
    pub upos: Upos,
    pub grammar: &'g (dyn Analyze + 'g),
    pub index: Index<'g>,
    pub cell_feats: Vec<Feats>,
    /// Optional dictionary lemma inventory (lowercased) for this POS, allowing
    /// Layer 5 to distinguish attested regular lexemes from speculative OOV
    /// stem hypotheses.
    pub known_lemmas: BTreeSet<String>,
    /// How a corpus spells lemmas, by their key (see [`Analyze::key`]): its
    /// commonest spelling of the key, and every spelling it has. A reading's
    /// lemma is written so (`ἀγγέλλω` for the grammar's `ἀγγελλω`) unless the
    /// corpus spells it as the grammar does; the tagger then scores and
    /// writes the corpus's spelling, as its lexicon and suffix edits do.
    pub spellings: BTreeMap<String, (String, BTreeSet<String>)>,
    /// A corpus's lemma convention where it is not the dictionary's: endings
    /// it drops from the dictionary's lemmas (longest first; UD Turkish writes
    /// a verb's stem, `tıka` for the dictionary's `tıkamak`). Applied to a
    /// lemma whose key the corpus does not spell.
    pub edits: Vec<String>,
    /// Bounded cache of pure `grammar.analyze(&self.index, surface, limit)`
    /// readings, keyed by exact `(surface, limit)`.
    cache: Mutex<AnalyzeCache<'g>>,
}

impl<'g> PosAnalyzer<'g> {
    /// Build an analyzer for `upos`, computing the grammar's reverse index once.
    pub fn new(upos: Upos, grammar: &'g (dyn Analyze + 'g), cell_feats: Vec<Feats>) -> Self {
        let index = grammar.index();
        Self {
            upos,
            grammar,
            index,
            cell_feats,
            known_lemmas: BTreeSet::new(),
            spellings: BTreeMap::new(),
            edits: Vec::new(),
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// Spell lemmas as `lemmas` (a corpus's, one per token: how often counts)
    /// do: for each key, the commonest spelling, ties to the smallest. With a
    /// dictionary attached ([`PosAnalyzer::with_lemmas`] first), also learn
    /// the corpus's lemma convention (see [`PosAnalyzer::edits`] and
    /// [`learn_edits`]).
    pub fn with_spellings<I, S>(mut self, lemmas: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut counts: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        for l in lemmas {
            let l = l.as_ref();
            let key = self.grammar.key(l);
            // A lemma with no letters the orthography keeps says nothing.
            if key.is_empty() {
                continue;
            }
            *counts
                .entry(key)
                .or_default()
                .entry(l.to_string())
                .or_default() += 1;
        }
        let corpus: BTreeSet<String> = (counts.values())
            .flat_map(|s| s.keys().map(|l| l.to_lowercase()))
            .collect();
        self.spellings = counts
            .into_iter()
            .filter_map(|(k, spellings)| {
                let best = (spellings.iter())
                    .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
                    .map(|b| b.0.clone())?;
                Some((k, (best, spellings.into_keys().collect())))
            })
            .collect();
        self.edits = learn_edits(&corpus, &self.known_lemmas);
        self
    }

    /// `lemma` as the corpus of [`PosAnalyzer::with_spellings`] spells it: as
    /// it is if the corpus spells it so; else the key's commonest spelling
    /// (ties to the smallest); if the corpus lacks its key, with the first of
    /// its [`PosAnalyzer::edits`] it ends in dropped, or else as it is.
    pub fn spell(&self, lemma: String) -> String {
        if self.spellings.is_empty() {
            return lemma;
        }
        match self.spellings.get(&self.grammar.key(&lemma)) {
            Some((best, all)) if !all.contains(&lemma) => best.clone(),
            Some(_) => lemma,
            None => dropped(&lemma, &self.edits).unwrap_or(lemma),
        }
    }

    /// Attach a dictionary lemma inventory (lowercased) for this POS.
    pub fn with_lemmas<I, S>(mut self, lemmas: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.known_lemmas = lemmas
            .into_iter()
            .map(|s| s.as_ref().to_lowercase())
            .collect();
        self
    }

    /// Whether `lemma` is attested in this analyzer's optional lexicon.
    pub fn has_lemma(&self, lemma: &str) -> bool {
        !self.known_lemmas.is_empty() && self.known_lemmas.contains(&lemma.to_lowercase())
    }

    /// Analyze a normalized surface form with this POS grammar.
    pub fn analyze(&self, surface: &str, limit: usize) -> Vec<Analysis<'_>> {
        // Poisoned mutex falls through to uncached analysis rather than panicking.
        if let Ok(cache) = self.cache.lock()
            && let Some(entries) = cache.get(surface)
            && let Some((_, hit)) = entries.iter().find(|(l, _)| *l == limit)
        {
            return hit.clone();
        }
        let readings = self.grammar.analyze(&self.index, surface, limit).readings;
        if let Ok(mut cache) = self.cache.lock() {
            if let Some(entries) = cache.get_mut(surface) {
                if !entries.iter().any(|(l, _)| *l == limit) {
                    entries.push((limit, readings.clone()));
                }
            } else if cache.len() < ANALYZE_CACHE_LIMIT {
                cache.insert(surface.to_string(), vec![(limit, readings.clone())]);
            }
        }
        readings
    }

    /// UD features mapped to `cell`, or empty if unmapped.
    pub fn feats_of(&self, cell: u16) -> &[(String, String)] {
        self.cell_feats
            .get(usize::from(cell))
            .map_or(&[], Vec::as_slice)
    }
}

/// How much of the corpus's lemmas the dictionary lacks an ending must
/// explain to be its convention (percent), and how many at least.
pub const EDIT_SHARE: usize = 20;
/// See [`EDIT_SHARE`]. A convention runs through a vocabulary (UD Turkish
/// drops `-mak` from hundreds of verbs); a handful of pairs (`Jack`/`Jackson`,
/// `custom`/`customs`) is coincidence.
pub const EDIT_MIN: usize = 25;
/// How many times the corpus lemmas an ending explains must outnumber the
/// corpus lemmas that keep it (end in it themselves).
pub const EDIT_ODDS: usize = 4;
/// The longest ending an edit drops, in characters.
const EDIT_LEN: usize = 4;

/// The endings a corpus drops from dictionary lemmas, longest first. Of the
/// corpus lemmas (`corpus`, lowercased) the dictionary (`known`, lowercased)
/// lacks, those of two characters or more vote for each ending (one to
/// [`EDIT_LEN`] characters) by which a dictionary lemma extends them (`tıka`
/// for `tıkamak`: `mak`). An ending is kept when its votes are at least
/// [`EDIT_SHARE`]% of those lemmas and [`EDIT_MIN`], and [`EDIT_ODDS`] times
/// the corpus lemmas that end in it themselves: a corpus that writes `lens`,
/// `bus` or `Wilson` keeps `-s` and `-son`, so `customs`/`custom` teach
/// nothing.
fn learn_edits(corpus: &BTreeSet<String>, known: &BTreeSet<String>) -> Vec<String> {
    let unknown: Vec<&String> = corpus.iter().filter(|c| !known.contains(*c)).collect();
    let mut votes: BTreeMap<String, usize> = BTreeMap::new();
    for c in unknown.iter().filter(|c| c.chars().count() >= 2) {
        let mut here: BTreeSet<&str> = BTreeSet::new();
        for w in known
            .range((*c).clone()..)
            .take_while(|w| w.starts_with(c.as_str()))
        {
            let rest = w.get(c.len()..).unwrap_or_default();
            if (1..=EDIT_LEN).contains(&rest.chars().count()) {
                here.insert(rest);
            }
        }
        for ending in here {
            *votes.entry(ending.to_string()).or_default() += 1;
        }
    }
    let floor = (unknown.len() * EDIT_SHARE).div_ceil(100).max(EDIT_MIN);
    let mut edits: Vec<String> = (votes.into_iter())
        .filter(|(ending, n)| {
            *n >= floor && {
                let kept = corpus
                    .iter()
                    .filter(|c| c.ends_with(ending.as_str()))
                    .count();
                *n >= kept * EDIT_ODDS
            }
        })
        .map(|(ending, _)| ending)
        .collect();
    edits.sort_by(|a, b| {
        b.chars()
            .count()
            .cmp(&a.chars().count())
            .then_with(|| a.cmp(b))
    });
    edits
}

/// `lemma` with the first of `endings` it ends in (case aside) dropped, if
/// that leaves at least one character; its own letters before the ending
/// kept as they are. The ending's last characters are lowercased alone
/// (`İnmek`: `İ` lowercases to two characters, not in the ending) or, where
/// case depends on context, with the whole lemma (`ΝΙΚΟΣ`: `Σ` is `ς` only
/// at a word's end).
fn dropped(lemma: &str, endings: &[String]) -> Option<String> {
    endings.iter().find_map(|ending| {
        let n = ending.chars().count();
        let at = lemma.char_indices().rev().nth(n.checked_sub(1)?)?.0;
        let (stem, tail) = lemma.split_at_checked(at)?;
        let tail = tail.to_lowercase();
        let ends = tail == *ending
            || (tail.chars().count() == n && lemma.to_lowercase().ends_with(ending.as_str()));
        (!stem.is_empty() && ends).then(|| stem.to_string())
    })
}

/// Collection of Layer 2 [`PosAnalyzer`]s for one language, optionally paired
/// with a [`Recension`] that normalizes historical or orthographic input
/// before analysis (for example, OCS PROIEL `ꙇ -> и` or Synodal titla).
pub struct Morphology<'g, 'r> {
    pub analyzers: Vec<PosAnalyzer<'g>>,
    pub recension: Option<Recension<'r>>,
    pub limit: usize,
}

impl<'g> Morphology<'g, 'static> {
    /// Create a morphology bundle with default analysis limit (`16`).
    pub fn new(analyzers: Vec<PosAnalyzer<'g>>) -> Self {
        Self {
            analyzers,
            recension: None,
            limit: 16,
        }
    }
}

impl<'g, 'r> Morphology<'g, 'r> {
    /// Attach a [`Recension`] applied to surface forms before Layer 2 analysis.
    pub fn with_recension<'r2>(self, recension: Recension<'r2>) -> Morphology<'g, 'r2> {
        Morphology {
            analyzers: self.analyzers,
            recension: Some(recension),
            limit: self.limit,
        }
    }

    /// Set the maximum productive readings requested per POS analyzer.
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit.max(1);
        self
    }

    /// Whether this bundle has at least one analyzer for `upos`.
    pub fn covers(&self, upos: Upos) -> bool {
        self.analyzers.iter().any(|a| a.upos == upos)
    }

    /// Normalize a surface token through the optional [`Recension`], yielding
    /// all expanded surface variants to pass to Layer 2 analysis.
    pub fn normalize(&self, surface: &str) -> Vec<String> {
        match &self.recension {
            Some(rec) => {
                let forms = rec.normalize(surface);
                if forms.is_empty() {
                    vec![surface.to_string()]
                } else {
                    forms
                }
            }
            None => vec![surface.to_string()],
        }
    }

    /// Collect all Layer 2 readings across all analyzers for `surface`.
    pub fn analyze_all(&self, surface: &str) -> Vec<RawReading> {
        self.analyze_some(surface, |_| true)
    }

    /// Collect the Layer 2 readings of `surface` from the analyzers whose
    /// POS `keep` accepts.
    pub fn analyze_some(&self, surface: &str, keep: impl Fn(Upos) -> bool) -> Vec<RawReading> {
        let forms = self.normalize(surface);
        let mut out = Vec::new();
        for norm in &forms {
            for a in self.analyzers.iter().filter(|a| keep(a.upos)) {
                for r in a.analyze(norm, self.limit) {
                    let cells_feats: Vec<(u16, Feats)> = r
                        .cells
                        .iter()
                        .map(|&c| (c, a.feats_of(c).to_vec()))
                        .collect();
                    let attested = r.status == Status::Listed || a.has_lemma(&r.lemma);
                    out.push(RawReading {
                        upos: a.upos,
                        lemma: a.spell(r.lemma),
                        paradigm: (!r.name.is_empty()).then(|| r.name.to_string()),
                        status: r.status,
                        attested,
                        probability: r.probability,
                        cells: cells_feats,
                    });
                }
            }
        }
        out
    }
}

/// One Layer 2 reading from [`Morphology::analyze_all`], keeping all
/// syncretic cells intact for contextual disambiguation.
#[derive(Debug, Clone)]
pub struct RawReading {
    pub upos: Upos,
    pub lemma: String,
    pub paradigm: Option<String>,
    pub status: Status,
    /// True when the form/word is listed in the grammar (`Status::Listed`) or
    /// its lemma is attested in the analyzer's dictionary inventory.
    pub attested: bool,
    pub probability: f32,
    pub cells: Vec<(u16, Feats)>,
}

/// How likely (by suffix and shape alone) a POS must be for an OOV token
/// before its Layer 2 analyzer reads the token ahead of decoding.
const ASK: f64 = 0.01;

/// One observed training token for [`ContextualTagger::train`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainToken<'a> {
    pub form: &'a str,
    /// `None` when the treebank leaves the lemma unspecified (`_`).
    pub lemma: Option<&'a str>,
    pub upos: Upos,
    pub feats: &'a [(String, String)],
}

/// Word-level statistics learned from UD training sentences for one lowercased
/// surface form.
#[derive(Debug, Clone, Default)]
struct LexWord {
    total: u32,
    pos_counts: BTreeMap<Upos, u32>,
    cased_pos: BTreeMap<String, BTreeMap<Upos, u32>>,
    lemmas: BTreeMap<Upos, BTreeMap<String, u32>>,
    feats: BTreeMap<Upos, BTreeMap<Feats, u32>>,
}

/// Orthographic shape bucket for OOV suffix backoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
enum Shape {
    Lower = 0,
    InitCap = 1,
    AllCaps = 2,
    Digit = 3,
    Punct = 4,
    Other = 5,
}

fn word_shape(s: &str) -> Shape {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return Shape::Other;
    };
    if s.chars().all(|c| !c.is_alphanumeric()) {
        return Shape::Punct;
    }
    if s.chars().any(|c| c.is_numeric()) {
        return Shape::Digit;
    }
    let has_alpha = s.chars().any(char::is_alphabetic);
    if !has_alpha {
        return Shape::Other;
    }
    if s.chars()
        .filter(|c| c.is_alphabetic())
        .all(char::is_uppercase)
        && s.chars().filter(|c| c.is_alphabetic()).count() > 1
    {
        return Shape::AllCaps;
    }
    if first.is_uppercase() {
        return Shape::InitCap;
    }
    Shape::Lower
}

/// The last `len` characters of `lower`, or `None` when it is shorter.
fn suffix_chars(lower: &str, len: usize) -> Option<String> {
    let count = lower.chars().count();
    if count < len {
        return None;
    }
    Some(lower.chars().skip(count - len).collect())
}

/// Minimal suffix edit `(strip_chars, add_suffix)` turning `form_lower` into `lemma_lower`.
fn suffix_edit(form_lower: &str, lemma_lower: &str) -> Option<(usize, String)> {
    let f: Vec<char> = form_lower.chars().collect();
    let l: Vec<char> = lemma_lower.chars().collect();
    let common = f.iter().zip(&l).take_while(|(a, b)| a == b).count();
    if common == 0 && f.len() > 2 {
        return None;
    }
    let strip = f.len().saturating_sub(common);
    let add: String = l.get(common..).unwrap_or_default().iter().collect();
    Some((strip, add))
}

fn apply_suffix_edit(form_lower: &str, strip: usize, add: &str) -> Option<String> {
    let chars: Vec<char> = form_lower.chars().collect();
    if strip > chars.len() {
        return None;
    }
    let keep = chars.len() - strip;
    let mut out: String = chars.get(..keep).unwrap_or_default().iter().collect();
    out.push_str(add);
    (!out.is_empty()).then_some(out)
}

/// Grammatical features tracked for contextual agreement and government.
const CONTEXT_KEYS: &[&str] = &["Case", "Number", "Gender", "Person", "Tense", "VerbForm"];

const BOS: usize = Upos::COUNT;
const MAX_SUFFIX: usize = 6;

type FeatPairCounts = BTreeMap<(String, String), u32>;

/// Deterministic, glass-box Layer 5 contextual morphological tagger and
/// lemmatizer trained from UD sentences.
#[derive(Debug, Clone)]
pub struct ContextualTagger {
    total_tokens: u64,
    unigram: [u64; Upos::COUNT],
    bigram: [[u64; Upos::COUNT]; Upos::COUNT + 1],
    bigram_totals: [u64; Upos::COUNT + 1],
    trigram: BTreeMap<(u8, u8), [u64; Upos::COUNT]>,
    trigram_totals: BTreeMap<(u8, u8), u64>,
    eos: [u64; Upos::COUNT],
    lexicon: BTreeMap<String, LexWord>,
    shape_pos: BTreeMap<Shape, BTreeMap<Upos, u32>>,
    suffix_pos: BTreeMap<(Shape, String), BTreeMap<Upos, u32>>,
    suffix_feats: BTreeMap<(Upos, String), BTreeMap<Feats, u32>>,
    suffix_edit: BTreeMap<(Upos, String), BTreeMap<(usize, String), u32>>,
    pos_feats: BTreeMap<Upos, BTreeMap<Feats, u32>>,
    /// Empirical `P(Case | ADP_lower)` learned over nominal/adjectival tokens
    /// within 1..=3 positions after an adposition.
    adp_case: BTreeMap<String, BTreeMap<String, u32>>,
    /// Empirical `P(Val | Upos, Key)` for contextual feature disambiguation.
    pos_feat_val: BTreeMap<(Upos, String), BTreeMap<String, u32>>,
    /// Adjacent agreement & transition counts `((prev_upos, cur_upos, key), (prev_val, cur_val))`.
    adj_feat: BTreeMap<(Upos, Upos, String), FeatPairCounts>,
    /// Empirical `P(cur_val | prev_upos, cur_upos, key)` (e.g. `NUM -> NOUN` case, `AUX -> VERB` VerbForm).
    prev_pos_feat: BTreeMap<(Upos, Upos, String), BTreeMap<String, u32>>,
    /// Observed `(Key, Val)` pairs per `Upos` in the UD training treebank, used
    /// to project Layer 2 features onto the target treebank's annotation schema.
    pos_valid_feats: BTreeMap<Upos, BTreeSet<(String, String)>>,
    /// `log_trans` for every `(prev2, prev1, cur)`, filled once after training.
    trans: Vec<f64>,
}

impl ContextualTagger {
    /// Train a contextual tagger in a single deterministic pass over UD
    /// training sentences.
    pub fn train(sentences: &[Vec<TrainToken<'_>>]) -> Self {
        let mut t = Self {
            total_tokens: 0,
            unigram: [0; Upos::COUNT],
            bigram: [[0; Upos::COUNT]; Upos::COUNT + 1],
            bigram_totals: [0; Upos::COUNT + 1],
            trigram: BTreeMap::new(),
            trigram_totals: BTreeMap::new(),
            eos: [0; Upos::COUNT],
            lexicon: BTreeMap::new(),
            shape_pos: BTreeMap::new(),
            suffix_pos: BTreeMap::new(),
            suffix_feats: BTreeMap::new(),
            suffix_edit: BTreeMap::new(),
            pos_feats: BTreeMap::new(),
            adp_case: BTreeMap::new(),
            pos_feat_val: BTreeMap::new(),
            adj_feat: BTreeMap::new(),
            prev_pos_feat: BTreeMap::new(),
            pos_valid_feats: BTreeMap::new(),
            trans: Vec::new(),
        };

        for sent in sentences {
            if sent.is_empty() {
                continue;
            }
            let mut prev2: u8 = u8::try_from(BOS).unwrap_or(17);
            let mut prev1: u8 = u8::try_from(BOS).unwrap_or(17);

            for (idx, tok) in sent.iter().enumerate() {
                let u = tok.upos;
                let ui = u.index();
                t.total_tokens = t.total_tokens.saturating_add(1);
                if let Some(c) = t.unigram.get_mut(ui) {
                    *c = c.saturating_add(1);
                }
                if let Some(row) = t.bigram.get_mut(usize::from(prev1))
                    && let Some(c) = row.get_mut(ui)
                {
                    *c = c.saturating_add(1);
                }
                if let Some(tot) = t.bigram_totals.get_mut(usize::from(prev1)) {
                    *tot = tot.saturating_add(1);
                }
                let tri = t.trigram.entry((prev2, prev1)).or_insert([0; Upos::COUNT]);
                if let Some(c) = tri.get_mut(ui) {
                    *c = c.saturating_add(1);
                }
                *t.trigram_totals.entry((prev2, prev1)).or_insert(0) += 1;

                let lower = tok.form.to_lowercase();
                let shape = word_shape(tok.form);
                let feats_vec: Feats = tok.feats.to_vec();

                // Lexicon counts
                let lex = t.lexicon.entry(lower.clone()).or_default();
                lex.total = lex.total.saturating_add(1);
                *lex.pos_counts.entry(u).or_insert(0) += 1;
                *lex.cased_pos
                    .entry(tok.form.to_string())
                    .or_default()
                    .entry(u)
                    .or_insert(0) += 1;
                if let Some(lemma) = tok.lemma {
                    *lex.lemmas
                        .entry(u)
                        .or_default()
                        .entry(lemma.to_string())
                        .or_insert(0) += 1;
                }
                *lex.feats
                    .entry(u)
                    .or_default()
                    .entry(feats_vec.clone())
                    .or_insert(0) += 1;

                // Shape & suffix backoff models
                *t.shape_pos.entry(shape).or_default().entry(u).or_insert(0) += 1;
                *t.pos_feats
                    .entry(u)
                    .or_default()
                    .entry(feats_vec.clone())
                    .or_insert(0) += 1;
                // Seen with `FEATS = _` only is `Some(empty)`, unlike an unseen POS.
                let valid = t.pos_valid_feats.entry(u).or_default();
                valid.extend(tok.feats.iter().cloned());

                let edit = tok
                    .lemma
                    .and_then(|l| suffix_edit(&lower, &l.to_lowercase()));
                for len in 1..=MAX_SUFFIX {
                    if let Some(sfx) = suffix_chars(&lower, len) {
                        *t.suffix_pos
                            .entry((shape, sfx.clone()))
                            .or_default()
                            .entry(u)
                            .or_insert(0) += 1;
                        if len <= 5 {
                            *t.suffix_feats
                                .entry((u, sfx.clone()))
                                .or_default()
                                .entry(feats_vec.clone())
                                .or_insert(0) += 1;
                            if let Some(ref e) = edit {
                                *t.suffix_edit
                                    .entry((u, sfx))
                                    .or_default()
                                    .entry(e.clone())
                                    .or_insert(0) += 1;
                            }
                        }
                    }
                }

                // Per-POS feature value priors
                for &key in CONTEXT_KEYS {
                    if let Some(val) = feat_value(tok.feats, key) {
                        *t.pos_feat_val
                            .entry((u, key.to_string()))
                            .or_default()
                            .entry(val.to_string())
                            .or_insert(0) += 1;
                    }
                }

                // Preposition case government: look back 1..=3 tokens for an ADP
                if matches!(
                    u,
                    Upos::Noun | Upos::Propn | Upos::Adj | Upos::Det | Upos::Pron
                ) && let Some(case) = feat_value(tok.feats, "Case")
                {
                    for back in 1..=3 {
                        let Some(prev_idx) = idx.checked_sub(back) else {
                            break;
                        };
                        let Some(prev_tok) = sent.get(prev_idx) else {
                            break;
                        };
                        if prev_tok.upos == Upos::Adp {
                            *t.adp_case
                                .entry(prev_tok.form.to_lowercase())
                                .or_default()
                                .entry(case.to_string())
                                .or_insert(0) += 1;
                            break;
                        }
                        // Stop looking across clause/verb/punct boundaries.
                        if matches!(
                            prev_tok.upos,
                            Upos::Verb | Upos::Punct | Upos::Cconj | Upos::Sconj
                        ) {
                            break;
                        }
                    }
                }

                // Adjacent feature agreement & previous-POS feature transitions
                if let Some(prev_idx) = idx.checked_sub(1)
                    && let Some(prev_tok) = sent.get(prev_idx)
                {
                    for &key in CONTEXT_KEYS {
                        if let Some(cur_val) = feat_value(tok.feats, key) {
                            *t.prev_pos_feat
                                .entry((prev_tok.upos, u, key.to_string()))
                                .or_default()
                                .entry(cur_val.to_string())
                                .or_insert(0) += 1;
                            if let Some(prev_val) = feat_value(prev_tok.feats, key) {
                                *t.adj_feat
                                    .entry((prev_tok.upos, u, key.to_string()))
                                    .or_default()
                                    .entry((prev_val.to_string(), cur_val.to_string()))
                                    .or_insert(0) += 1;
                            }
                        }
                    }
                }

                prev2 = prev1;
                prev1 = u8::try_from(ui).unwrap_or(16);
            }

            if let Some(c) = t.eos.get_mut(usize::from(prev1)) {
                *c = c.saturating_add(1);
            }
        }

        t.trans = (0..=Upos::COUNT)
            .flat_map(|p2| (0..=Upos::COUNT).map(move |p1| (p2, p1)))
            .flat_map(|(p2, p1)| (0..Upos::COUNT).map(move |c| (p2, p1, c)))
            .map(|(p2, p1, c)| t.log_trans(p2, p1, c))
            .collect();
        t
    }

    /// Cached `log P(cur | prev2, prev1)`.
    fn trans(&self, prev2: usize, prev1: usize, cur: usize) -> f64 {
        self.trans
            .get((prev2 * (Upos::COUNT + 1) + prev1) * Upos::COUNT + cur)
            .copied()
            .unwrap_or(-20.0)
    }

    /// Number of unique lowercased forms in the training lexicon.
    pub fn lexicon_size(&self) -> usize {
        self.lexicon.len()
    }

    /// Whether a surface form (lowercased) was seen in the training lexicon.
    pub fn in_lexicon(&self, surface: &str) -> bool {
        self.lexicon.contains_key(&surface.to_lowercase())
    }

    /// Interpolated log transition probability `log P(cur | prev2, prev1)`.
    fn log_trans(&self, prev2: usize, prev1: usize, cur: usize) -> f64 {
        let n = (self.total_tokens as f64).max(1.0);
        let p1 = (self.unigram.get(cur).copied().unwrap_or(0) as f64 + 0.5)
            / (n + 0.5 * Upos::COUNT as f64);

        let b_tot = self.bigram_totals.get(prev1).copied().unwrap_or(0) as f64;
        let p2 = if b_tot > 0.0 {
            let b_cnt = self
                .bigram
                .get(prev1)
                .and_then(|r| r.get(cur))
                .copied()
                .unwrap_or(0) as f64;
            (b_cnt + 0.1 * p1) / (b_tot + 0.1)
        } else {
            p1
        };

        let key = (
            u8::try_from(prev2).unwrap_or(17),
            u8::try_from(prev1).unwrap_or(17),
        );
        let t_tot = self.trigram_totals.get(&key).copied().unwrap_or(0) as f64;
        let p3 = if t_tot > 0.0 {
            let t_cnt = self
                .trigram
                .get(&key)
                .and_then(|r| r.get(cur))
                .copied()
                .unwrap_or(0) as f64;
            (t_cnt + 0.25 * p2) / (t_tot + 0.25)
        } else {
            p2
        };

        let prob = (0.65 * p3 + 0.28 * p2 + 0.07 * p1).max(1e-12);
        prob.ln()
    }

    /// Log end-of-sentence transition `log P(EOS | last)`.
    fn log_eos(&self, last: usize) -> f64 {
        let tot = self.unigram.get(last).copied().unwrap_or(0) as f64;
        let cnt = self.eos.get(last).copied().unwrap_or(0) as f64;
        ((cnt + 0.5) / (tot + 1.0)).max(1e-9).ln()
    }

    /// Posterior-like UPOS emission scores for one surface token, fused with
    /// optional Layer 2 `readings` from the analyzers of the POS `asked` marks.
    fn emit_scores(
        &self,
        surface: &str,
        readings: &[RawReading],
        morph: Option<&Morphology<'_, '_>>,
        asked: &[bool; Upos::COUNT],
    ) -> [f64; Upos::COUNT] {
        let lower = surface.to_lowercase();
        let shape = word_shape(surface);
        let mut probs = [0.0f64; Upos::COUNT];

        if let Some(lex) = self.lexicon.get(&lower) {
            // Seen word: blend exact cased counts (when available) with lowercased counts.
            let cased = lex.cased_pos.get(surface);
            let cased_tot: u32 = cased.map_or(0, |m| m.values().copied().sum());
            let low_tot = lex.total.max(1) as f64;
            for u in Upos::ALL {
                let ui = u.index();
                let low_c = lex.pos_counts.get(&u).copied().unwrap_or(0) as f64;
                let low_p = (low_c + 1e-4) / (low_tot + 1e-4 * Upos::COUNT as f64);
                let p = if cased_tot >= 2 {
                    let c_cnt = cased.and_then(|m| m.get(&u)).copied().unwrap_or(0) as f64;
                    let c_p = (c_cnt + 1e-4) / (cased_tot as f64 + 1e-4 * Upos::COUNT as f64);
                    0.75 * c_p + 0.25 * low_p
                } else {
                    low_p
                };
                if let Some(slot) = probs.get_mut(ui) {
                    *slot = p;
                }
            }
        } else {
            // OOV word: smoothed suffix + shape backoff.
            let shape_map = self.shape_pos.get(&shape);
            let shape_tot: f64 =
                shape_map.map_or(0u32, |m| m.values().copied().sum()).max(1) as f64;

            // Back off from longest matching suffix down to shape prior.
            let mut base = [0.0f64; Upos::COUNT];
            for u in Upos::ALL {
                let ui = u.index();
                let s_cnt = shape_map.and_then(|m| m.get(&u)).copied().unwrap_or(0) as f64;
                if let Some(slot) = base.get_mut(ui) {
                    *slot = (s_cnt + 0.5) / (shape_tot + 0.5 * Upos::COUNT as f64);
                }
            }

            let mut cur = base;
            for len in 1..=MAX_SUFFIX {
                if let Some(sfx) = suffix_chars(&lower, len)
                    && let Some(map) = self.suffix_pos.get(&(shape, sfx))
                {
                    let tot: f64 = map.values().copied().sum::<u32>() as f64;
                    if tot >= 2.0 {
                        let weight = tot / (tot + 3.0);
                        for u in Upos::ALL {
                            let ui = u.index();
                            let cnt = map.get(&u).copied().unwrap_or(0) as f64;
                            let prev = cur.get(ui).copied().unwrap_or(1e-6);
                            let next = weight * (cnt / tot) + (1.0 - weight) * prev;
                            if let Some(slot) = cur.get_mut(ui) {
                                *slot = next;
                            }
                        }
                    }
                }
            }
            probs = cur;

            // Fuse Layer 2 flexion analyses on OOV tokens: only attested
            // (Listed or known-lexicon) hits move the POS distribution;
            // speculative readings are left to lemma resolution.
            if let Some(m) = morph
                && !readings.is_empty()
                && !matches!(shape, Shape::Punct | Shape::Digit)
            {
                let mut best_attested: [Option<(Status, f32)>; Upos::COUNT] = [None; Upos::COUNT];
                let mut any_attested = false;
                for r in readings {
                    if !r.attested {
                        continue;
                    }
                    any_attested = true;
                    let ui = r.upos.index();
                    if let Some(slot) = best_attested.get_mut(ui) {
                        let better = match *slot {
                            None => true,
                            Some((Status::Listed, p)) => {
                                r.status == Status::Listed && r.probability > p
                            }
                            Some((_, p)) => r.status == Status::Listed || r.probability > p,
                        };
                        if better {
                            *slot = Some((r.status, r.probability));
                        }
                    }
                }

                if any_attested {
                    for u in Upos::ALL {
                        let ui = u.index();
                        if !m.covers(u) {
                            if !matches!(u, Upos::Propn | Upos::Punct | Upos::Num | Upos::Sym)
                                && let Some(slot) = probs.get_mut(ui)
                            {
                                *slot *= 0.55;
                            }
                            continue;
                        }
                        // An analyzer that was not asked says nothing.
                        if !asked.get(ui).copied().unwrap_or(false) {
                            continue;
                        }
                        if let Some(slot) = probs.get_mut(ui) {
                            match best_attested.get(ui).copied().flatten() {
                                Some((Status::Listed, _)) => *slot = (*slot + 0.04) * 3.8,
                                Some((_, p)) => {
                                    *slot = (*slot + 0.03) * (2.2 + 1.2 * f64::from(p));
                                }
                                None => {
                                    *slot *= 0.25;
                                }
                            }
                        }
                    }
                }
            }
        }

        // Convert to log scores after normalizing to a valid distribution.
        let sum: f64 = probs.iter().sum::<f64>().max(1e-12);
        let mut logs = [f64::NEG_INFINITY; Upos::COUNT];
        for (i, p) in probs.iter().enumerate() {
            if let Some(slot) = logs.get_mut(i) {
                *slot = (p / sum).max(1e-12).ln();
            }
        }
        logs
    }

    /// Contextually tag and lemmatize a sequence of surface tokens.
    /// When `morph` is `Some`, Layer 2 [`Analyze`] guides OOV POS disambiguation,
    /// performs forward-verified OOV lemmatization, and resolves syncretic cells
    /// using preposition government and adjacent feature agreement.
    pub fn tag(&self, surfaces: &[&str], morph: Option<&Morphology<'_, '_>>) -> Vec<TaggedToken> {
        let n = surfaces.len();
        if n == 0 {
            return Vec::new();
        }

        // Step 1: Layer 2 readings of OOV tokens (they shape the emissions)
        // and per-token UPOS emissions. An OOV token is read only by the
        // analyzers of the POS its suffix and shape make at least `ASK`
        // likely; Step 3 reads it with its decoded POS's analyzer if that one
        // was not asked, and reads seen tokens only when their decoded POS
        // needs it.
        let analyzable = |surf: &str| !matches!(word_shape(surf), Shape::Punct | Shape::Digit);
        let mut all_readings: Vec<Vec<RawReading>> = Vec::with_capacity(n);
        let mut asked: Vec<[bool; Upos::COUNT]> = Vec::with_capacity(n);
        let mut emissions: Vec<[f64; Upos::COUNT]> = Vec::with_capacity(n);

        let ask_log = ASK.ln();
        for &surf in surfaces {
            let mut ask = [false; Upos::COUNT];
            let readings = match morph {
                Some(m) if analyzable(surf) && !self.in_lexicon(surf) => {
                    let prior = self.emit_scores(surf, &[], None, &ask);
                    for (slot, &p) in ask.iter_mut().zip(&prior) {
                        *slot = p >= ask_log;
                    }
                    m.analyze_some(surf, |u| ask.get(u.index()).copied().unwrap_or(false))
                }
                _ => Vec::new(),
            };
            emissions.push(self.emit_scores(surf, &readings, morph, &ask));
            all_readings.push(readings);
            asked.push(ask);
        }

        // Step 2: Second-order Viterbi decoding over `(prev_upos, cur_upos)`
        // across all tags (no beam, so a transition-favoured tag is never
        // pruned on emission alone). `dp[prev][cur]` is the best score of a
        // path ending `prev, cur` (`prev == BOS` at the first token), and
        // `back[i][prev][cur]` the tag before `prev` on that path.
        type Lattice<T> = [[T; Upos::COUNT]; Upos::COUNT + 1];
        let unreached: Lattice<f64> = [[f64::NEG_INFINITY; Upos::COUNT]; Upos::COUNT + 1];
        let mut dp = unreached;
        let mut back: Vec<Lattice<usize>> = Vec::with_capacity(n);

        if let (Some(first_emit), Some(row)) = (emissions.first(), dp.get_mut(BOS)) {
            for (cur, slot) in row.iter_mut().enumerate() {
                *slot = self.trans(BOS, BOS, cur) + first_emit.get(cur).copied().unwrap_or(-20.0);
            }
            back.push([[BOS; Upos::COUNT]; Upos::COUNT + 1]);
        }

        for emit in emissions.iter().skip(1) {
            let mut next = unreached;
            let mut bp = [[BOS; Upos::COUNT]; Upos::COUNT + 1];
            for (prev2, row) in dp.iter().enumerate() {
                for (prev1, &prev_score) in row.iter().enumerate() {
                    if !prev_score.is_finite() {
                        continue;
                    }
                    let (Some(next_row), Some(bp_row)) = (next.get_mut(prev1), bp.get_mut(prev1))
                    else {
                        continue;
                    };
                    for (cur, (slot, from)) in
                        next_row.iter_mut().zip(bp_row.iter_mut()).enumerate()
                    {
                        let em = emit.get(cur).copied().unwrap_or(-20.0);
                        let cand = prev_score + self.trans(prev2, prev1, cur) + em;
                        if cand > *slot {
                            *slot = cand;
                            *from = prev2;
                        }
                    }
                }
            }
            dp = next;
            back.push(bp);
        }

        // Backtrack the best UPOS path (ties go to the smallest `(prev, cur)`).
        let mut chosen_idx = vec![Upos::X.index(); n];
        let mut best_end: Option<((usize, usize), f64)> = None;
        for (p1, row) in dp.iter().enumerate() {
            for (cur, &sc) in row.iter().enumerate() {
                let total = sc + self.log_eos(cur);
                if sc.is_finite() && best_end.is_none_or(|(_, b)| total > b) {
                    best_end = Some(((p1, cur), total));
                }
            }
        }

        if let Some(((mut prev1, mut cur), _)) = best_end {
            for i in (0..n).rev() {
                if let Some(slot) = chosen_idx.get_mut(i) {
                    *slot = cur;
                }
                if i > 0 {
                    let prev2 = back
                        .get(i)
                        .and_then(|m| m.get(prev1))
                        .and_then(|r| r.get(cur))
                        .copied()
                        .unwrap_or(BOS);
                    cur = prev1;
                    prev1 = prev2;
                }
            }
        }

        let upos_seq: Vec<Upos> = chosen_idx
            .iter()
            .map(|&i| Upos::from_index(i).unwrap_or(Upos::X))
            .collect();

        // Step 3: Contextual lemma + feature + syncretism disambiguation.
        // We resolve left-to-right so each token's chosen features inform the
        // next token's agreement potential (e.g. `ADP -> ADJ -> NOUN`).
        let mut out: Vec<TaggedToken> = Vec::with_capacity(n);

        for i in 0..n {
            let surface = surfaces.get(i).copied().unwrap_or("");
            let upos = upos_seq.get(i).copied().unwrap_or(Upos::X);
            let emit = emissions.get(i);
            let conf = emit.map_or(0.5, |e| {
                let chosen = e.get(upos.index()).copied().unwrap_or(-20.0);
                let max_v = e.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let denom: f64 = e.iter().map(|&v| (v - max_v).exp()).sum();
                ((chosen - max_v).exp() / denom.max(1e-12)).clamp(0.0, 1.0) as f32
            });

            let prev_tok = i.checked_sub(1).and_then(|p| out.get(p));
            let active_adp = self.nearest_adp(i, surfaces, &upos_seq);
            // A seen form whose decoded POS has no single training lemma
            // (unseen for that POS, or lexically ambiguous) is analyzed now.
            let lazy: Vec<RawReading>;
            let readings = match (morph, self.lexicon.get(&surface.to_lowercase())) {
                (Some(m), Some(lex))
                    if analyzable(surface) && lex.lemmas.get(&upos).is_none_or(|l| l.len() > 1) =>
                {
                    lazy = m.analyze_all(surface);
                    lazy.as_slice()
                }
                (Some(m), None) if analyzable(surface) => {
                    let ask = asked.get(i).copied().unwrap_or([true; Upos::COUNT]);
                    let unasked = |u: Upos| !ask.get(u.index()).copied().unwrap_or(true);
                    // PROPN falls back to NOUN readings in `resolve_token`.
                    let wanted = |u: Upos| u == upos || (upos == Upos::Propn && u == Upos::Noun);
                    let read = |u: Upos| wanted(u) && unasked(u) && m.covers(u);
                    let asked_now = all_readings.get(i).map_or(&[][..], Vec::as_slice);
                    let extra = if read(upos) || read(Upos::Noun) {
                        m.analyze_some(surface, read)
                    } else {
                        Vec::new()
                    };
                    if extra.is_empty() {
                        asked_now
                    } else {
                        lazy = asked_now.iter().cloned().chain(extra).collect();
                        lazy.as_slice()
                    }
                }
                _ => all_readings.get(i).map_or(&[][..], Vec::as_slice),
            };

            let (lemma, feats, source, alternatives) =
                self.resolve_token(surface, upos, prev_tok, active_adp, readings);

            out.push(TaggedToken {
                surface: surface.to_string(),
                upos,
                lemma,
                feats,
                confidence: conf,
                source,
                alternatives,
            });
        }

        out
    }

    /// Find the nearest governing preposition (`ADP`) within 1..=3 tokens left
    /// of `idx`, stopping at verb/clause/punctuation boundaries.
    fn nearest_adp<'a>(
        &self,
        idx: usize,
        surfaces: &[&'a str],
        upos_seq: &[Upos],
    ) -> Option<&'a str> {
        let cur = upos_seq.get(idx).copied()?;
        if !matches!(
            cur,
            Upos::Noun | Upos::Propn | Upos::Adj | Upos::Det | Upos::Pron
        ) {
            return None;
        }
        for back in 1..=3 {
            let prev = idx.checked_sub(back)?;
            let u = upos_seq.get(prev).copied()?;
            if u == Upos::Adp {
                return surfaces.get(prev).copied();
            }
            if matches!(u, Upos::Verb | Upos::Punct | Upos::Cconj | Upos::Sconj) {
                break;
            }
        }
        None
    }

    /// Contextual log-score of a candidate feature bundle `feats` for `upos`
    /// given the previous tagged token and any governing adposition.
    fn context_feat_score(
        &self,
        upos: Upos,
        feats: &[(String, String)],
        prev: Option<&TaggedToken>,
        adp: Option<&str>,
    ) -> f64 {
        let mut score = 0.0;

        // 1. Preposition case government (`ADP -> Case`).
        if let (Some(adp_form), Some(case)) = (adp, feat_value(feats, "Case"))
            && let Some(dist) = self.adp_case.get(&adp_form.to_lowercase())
        {
            let tot: f64 = dist.values().copied().sum::<u32>() as f64;
            let cnt = dist.get(case).copied().unwrap_or(0) as f64;
            if tot > 0.0 {
                score += 1.6 * ((cnt + 0.5) / (tot + 3.0)).ln();
            }
        }

        // 2. Adjacent feature agreement & previous-POS feature transitions.
        if let Some(p) = prev {
            for &key in CONTEXT_KEYS {
                let Some(cur_val) = feat_value(feats, key) else {
                    continue;
                };
                if let Some(dist) = self.prev_pos_feat.get(&(p.upos, upos, key.to_string())) {
                    let tot: f64 = dist.values().copied().sum::<u32>() as f64;
                    let cnt = dist.get(cur_val).copied().unwrap_or(0) as f64;
                    if tot >= 3.0 {
                        score += 0.5 * ((cnt + 0.5) / (tot + 2.0)).ln();
                    }
                }
                if let Some(prev_val) = feat_value(&p.feats, key)
                    && let Some(dist) = self.adj_feat.get(&(p.upos, upos, key.to_string()))
                {
                    let pair_tot: f64 = dist
                        .iter()
                        .filter(|((pv, _), _)| pv == prev_val)
                        .map(|(_, &c)| c)
                        .sum::<u32>() as f64;
                    if pair_tot >= 2.0 {
                        let cnt = dist
                            .get(&(prev_val.to_string(), cur_val.to_string()))
                            .copied()
                            .unwrap_or(0) as f64;
                        score += 1.1 * ((cnt + 0.25) / (pair_tot + 1.5)).ln();
                    }
                }
            }
        }

        // 3. Per-POS unigram feature priors.
        for &key in CONTEXT_KEYS {
            if let Some(val) = feat_value(feats, key)
                && let Some(dist) = self.pos_feat_val.get(&(upos, key.to_string()))
            {
                let tot: f64 = dist.values().copied().sum::<u32>() as f64;
                let cnt = dist.get(val).copied().unwrap_or(0) as f64;
                if tot > 0.0 {
                    score += 0.35 * ((cnt + 0.5) / (tot + 2.0)).ln();
                }
            }
        }

        score
    }

    /// Resolve `(lemma, feats, source, alternatives)` for one token whose UPOS
    /// was already decoded by Viterbi.
    fn resolve_token(
        &self,
        surface: &str,
        upos: Upos,
        prev: Option<&TaggedToken>,
        adp: Option<&str>,
        readings: &[RawReading],
    ) -> (String, Feats, TagSource, Vec<MorphReading>) {
        let lower = surface.to_lowercase();

        // Filter Layer 2 readings matching `upos` (and allow NOUN readings as
        // fallback for PROPN when no PROPN reading exists).
        let matching: Vec<&RawReading> = {
            let exact: Vec<&RawReading> = readings.iter().filter(|r| r.upos == upos).collect();
            if !exact.is_empty() || upos != Upos::Propn {
                exact
            } else {
                readings.iter().filter(|r| r.upos == Upos::Noun).collect()
            }
        };

        // Build ranked Layer 2 alternatives across cells using Product-of-Experts
        // scoring: Layer 2 attestation & calibrated probability fused with UD
        // suffix-edit likelihood, suffix-feature match, and contextual agreement.
        let mut morph_candidates: Vec<(f64, bool, MorphReading)> = Vec::new();
        for r in &matching {
            let attested_bonus = match r.status {
                Status::Listed => 4.2,
                _ if r.attested => 3.4,
                Status::Regular => 0.25,
                Status::Unsettled => -0.6,
                Status::Unattested => -1.2,
            };
            let edit_ll = self.log_edit_prob(&lower, &r.lemma, upos);
            let edit_weight = if r.attested { 0.45 } else { 1.0 };
            let base_log = 0.65 * f64::from(r.probability.max(1e-6)).ln()
                + attested_bonus
                + edit_weight * edit_ll;

            if r.cells.is_empty() {
                morph_candidates.push((
                    base_log,
                    r.attested,
                    MorphReading {
                        lemma: r.lemma.clone(),
                        upos,
                        feats: Vec::new(),
                        paradigm: r.paradigm.clone(),
                        status: Some(r.status),
                        cell: None,
                        probability: r.probability,
                    },
                ));
            } else {
                for (cell, cell_feats) in &r.cells {
                    let ctx = self.context_feat_score(upos, cell_feats, prev, adp);
                    let feat_ll = self.log_feats_match(&lower, cell_feats, upos);
                    morph_candidates.push((
                        base_log + ctx + 0.5 * feat_ll,
                        r.attested,
                        MorphReading {
                            lemma: r.lemma.clone(),
                            upos,
                            feats: cell_feats.clone(),
                            paradigm: r.paradigm.clone(),
                            status: Some(r.status),
                            cell: Some(*cell),
                            probability: r.probability,
                        },
                    ));
                }
            }
        }
        morph_candidates.sort_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then_with(|| a.2.lemma.cmp(&b.2.lemma))
                .then_with(|| a.2.cell.cmp(&b.2.cell))
        });

        let alternatives: Vec<MorphReading> =
            morph_candidates.iter().map(|(_, _, m)| m.clone()).collect();

        // Case A: `(lower, upos)` was seen in UD training lexicon.
        if let Some(lex) = self.lexicon.get(&lower)
            && let Some(lemma_map) = lex.lemmas.get(&upos)
            && !lemma_map.is_empty()
        {
            let lemma_tot: f64 = lemma_map.values().copied().sum::<u32>().max(1) as f64;
            let attested: BTreeSet<String> = matching
                .iter()
                .filter(|r| r.attested)
                .map(|r| r.lemma.to_lowercase())
                .collect();
            let boost = |l: &str| {
                if attested.contains(&l.to_lowercase()) {
                    0.25
                } else {
                    0.0
                }
            };
            let best_lemma = lemma_map
                .iter()
                .max_by(|(la, ca), (lb, cb)| {
                    let sa = (**ca as f64 / lemma_tot).ln() + boost(la);
                    let sb = (**cb as f64 / lemma_tot).ln() + boost(lb);
                    sa.total_cmp(&sb).then_with(|| lb.cmp(la))
                })
                .map_or_else(|| lower.clone(), |(l, _)| l.clone());

            let best_feats = lex
                .feats
                .get(&upos)
                .and_then(|fmap| {
                    let tot: f64 = fmap.values().copied().sum::<u32>().max(1) as f64;
                    fmap.iter()
                        .max_by(|(fa, ca), (fb, cb)| {
                            let sa = (**ca as f64 / tot).ln()
                                + self.context_feat_score(upos, fa, prev, adp);
                            let sb = (**cb as f64 / tot).ln()
                                + self.context_feat_score(upos, fb, prev, adp);
                            sa.total_cmp(&sb).then_with(|| fb.cmp(fa))
                        })
                        .map(|(f, _)| f.clone())
                })
                .unwrap_or_default();

            return (best_lemma, best_feats, TagSource::Lexicon, alternatives);
        }

        // Case B: OOV for `(lower, upos)` — compare top Layer 2 reading against
        // the UD suffix backoff candidate on the same Product-of-Experts scale.
        let ud_lemma = self.backoff_lemma(surface, &lower, upos);
        let ud_feats = self.backoff_feats(&lower, upos, prev, adp);
        let ud_score = self.log_edit_prob(&lower, &ud_lemma, upos)
            + self.context_feat_score(upos, &ud_feats, prev, adp)
            + 0.5 * self.log_feats_match(&lower, &ud_feats, upos);

        if let Some((morph_score, attested, best)) = morph_candidates.first()
            && (*attested || *morph_score >= ud_score)
        {
            // The suffix guess decides which features the token has; Layer 2
            // only supplies their values, and only values the treebank uses
            // for this POS. So Layer 2 never adds a key the guess lacks (such
            // as `Animacy` on most Russian adjectives), and a POS the treebank
            // never tags gets no features.
            let valid = self.pos_valid_feats.get(&upos);
            let mut feats: Feats = ud_feats
                .into_iter()
                .map(|(k, v)| {
                    let layer2 = feat_value(&best.feats, &k).filter(|x| {
                        valid.is_none_or(|ok| ok.contains(&(k.clone(), (*x).to_string())))
                    });
                    let v = layer2.map_or(v, str::to_string);
                    (k, v)
                })
                .collect();
            feats.sort();
            feats.dedup();
            let lemma = if upos == Upos::Propn && matches!(word_shape(surface), Shape::InitCap) {
                capitalize_first(&best.lemma)
            } else {
                best.lemma.clone()
            };
            return (
                lemma,
                feats,
                TagSource::Flexion {
                    paradigm: best.paradigm.clone().unwrap_or_default(),
                    status: best.status.unwrap_or(Status::Regular),
                    cell: best.cell,
                },
                alternatives,
            );
        }

        // Case C: UD suffix backoff won (or no Layer 2 reading available).
        (ud_lemma, ud_feats, TagSource::Suffix, alternatives)
    }

    /// Smoothed log-likelihood of the suffix edit transforming `lower` into
    /// `cand_lemma` under UD training statistics for `upos`.
    fn log_edit_prob(&self, lower: &str, cand_lemma: &str, upos: Upos) -> f64 {
        let Some(edit) = suffix_edit(lower, &cand_lemma.to_lowercase()) else {
            return -6.5;
        };
        for len in (1..=5).rev() {
            if let Some(sfx) = suffix_chars(lower, len)
                && let Some(map) = self.suffix_edit.get(&(upos, sfx))
            {
                let tot: f64 = map.values().copied().sum::<u32>() as f64;
                if tot >= 2.0 {
                    let cnt = map.get(&edit).copied().unwrap_or(0) as f64;
                    return ((cnt + 0.05) / (tot + 1.0)).ln();
                }
            }
        }
        -2.5
    }

    /// Smoothed log-agreement between `cand_feats` and the UD suffix feature
    /// distribution for `lower` under `upos`.
    fn log_feats_match(&self, lower: &str, cand_feats: &[(String, String)], upos: Upos) -> f64 {
        for len in (1..=5).rev() {
            if let Some(sfx) = suffix_chars(lower, len)
                && let Some(map) = self.suffix_feats.get(&(upos, sfx))
            {
                let tot: f64 = map.values().copied().sum::<u32>() as f64;
                if tot >= 2.0 {
                    // Compare shared keys between `cand_feats` and suffix-observed bundles.
                    let mut compat = 0.0f64;
                    for (bundle, &cnt) in map {
                        let ok = cand_feats
                            .iter()
                            .all(|(k, v)| feat_value(bundle, k).is_none_or(|bv| bv == v.as_str()));
                        if ok {
                            compat += cnt as f64;
                        }
                    }
                    return ((compat + 0.25) / (tot + 1.0)).ln();
                }
            }
        }
        0.0
    }

    fn backoff_lemma(&self, surface: &str, lower: &str, upos: Upos) -> String {
        if matches!(upos, Upos::Punct | Upos::Num | Upos::Sym | Upos::X) {
            return surface.to_string();
        }
        for len in (1..=5).rev() {
            if let Some(sfx) = suffix_chars(lower, len)
                && let Some(map) = self.suffix_edit.get(&(upos, sfx))
                && let Some(((strip, add), _)) = map
                    .iter()
                    .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
                && let Some(cand) = apply_suffix_edit(lower, *strip, add)
            {
                return if upos == Upos::Propn && matches!(word_shape(surface), Shape::InitCap) {
                    capitalize_first(&cand)
                } else {
                    cand
                };
            }
        }
        if upos == Upos::Propn {
            surface.to_string()
        } else {
            lower.to_string()
        }
    }

    fn backoff_feats(
        &self,
        lower: &str,
        upos: Upos,
        prev: Option<&TaggedToken>,
        adp: Option<&str>,
    ) -> Feats {
        for len in (1..=5).rev() {
            if let Some(sfx) = suffix_chars(lower, len)
                && let Some(map) = self.suffix_feats.get(&(upos, sfx))
            {
                let tot: f64 = map.values().copied().sum::<u32>() as f64;
                if tot >= 2.0
                    && let Some((f, _)) = map.iter().max_by(|(fa, ca), (fb, cb)| {
                        let sa =
                            (**ca as f64 / tot).ln() + self.context_feat_score(upos, fa, prev, adp);
                        let sb =
                            (**cb as f64 / tot).ln() + self.context_feat_score(upos, fb, prev, adp);
                        sa.total_cmp(&sb).then_with(|| fb.cmp(fa))
                    })
                {
                    return f.clone();
                }
            }
        }
        self.pos_feats
            .get(&upos)
            .and_then(|map| {
                map.iter()
                    .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
                    .map(|(f, _)| f.clone())
            })
            .unwrap_or_default()
    }
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out: String = first.to_uppercase().collect();
    out.push_str(chars.as_str());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upos_round_trips_all_seventeen_tags() {
        for (i, &u) in Upos::ALL.iter().enumerate() {
            assert_eq!(u.index(), i);
            assert_eq!(Upos::from_index(i), Some(u));
            assert_eq!(Upos::parse(u.as_str()), Some(u));
        }
        assert_eq!(Upos::from_index(Upos::COUNT), None);
        assert_eq!(Upos::parse("UNKNOWN"), None);
    }

    #[test]
    fn feats_parse_and_format_canonical() {
        assert!(parse_feats("_").is_empty());
        assert_eq!(format_feats(&[]), "_");
        let f = parse_feats("Number=Sing|Case=Gen|Number=Sing");
        assert_eq!(
            f,
            vec![
                ("Case".into(), "Gen".into()),
                ("Number".into(), "Sing".into())
            ]
        );
        assert_eq!(format_feats(&f), "Case=Gen|Number=Sing");
        assert_eq!(feat_value(&f, "Case"), Some("Gen"));
        assert_eq!(feat_value(&f, "Gender"), None);
    }

    #[test]
    fn tagger_handles_empty_sentence_and_determinism() {
        let f_nom = parse_feats("Case=Nom|Number=Sing");
        let f_loc = parse_feats("Case=Loc|Number=Sing");
        let sent = vec![
            TrainToken {
                form: "в",
                lemma: Some("в"),
                upos: Upos::Adp,
                feats: &[],
            },
            TrainToken {
                form: "доме",
                lemma: Some("дом"),
                upos: Upos::Noun,
                feats: &f_loc,
            },
            TrainToken {
                form: "стол",
                lemma: Some("стол"),
                upos: Upos::Noun,
                feats: &f_nom,
            },
        ];
        let tagger = ContextualTagger::train(&[sent]);
        assert!(tagger.tag(&[], None).is_empty());
        let a = tagger.tag(&["в", "доме"], None);
        let b = tagger.tag(&["в", "доме"], None);
        assert_eq!(a, b);
        assert_eq!(a[0].upos, Upos::Adp);
        assert_eq!(a[1].upos, Upos::Noun);
        assert_eq!(a[1].lemma, "дом");
        assert!(a.iter().all(|t| (0.0..=1.0).contains(&t.confidence)));
    }

    fn set(ws: &[&str]) -> BTreeSet<String> {
        ws.iter().map(|w| w.to_string()).collect()
    }

    /// `n` distinct two-letter stems (`ba`, `be`, ...).
    fn stems(n: usize) -> Vec<String> {
        let syllables = "bcdfghjklmnprstvyz"
            .chars()
            .flat_map(|c| "aeiou".chars().map(move |v| format!("{c}{v}")));
        syllables.take(n).collect()
    }

    #[test]
    fn a_corpus_lemma_convention_is_learned_from_how_dictionary_lemmas_extend_its_own() {
        // The corpus writes verb stems; the dictionary infinitives in -mak or
        // -mek, each across 30 verbs. `ev` both have; `ka` meets `kale`
        // once: noise.
        let back = stems(30).into_iter().map(|s| format!("{s}ka"));
        let front = stems(30).into_iter().map(|s| format!("{s}gel"));
        let (mut corpus, mut known) = (set(&["ev", "ka"]), set(&["ev", "kale"]));
        for (s, end) in back.map(|s| (s, "mak")).chain(front.map(|s| (s, "mek"))) {
            known.insert(format!("{s}{end}"));
            corpus.insert(s);
        }
        let edits = learn_edits(&corpus, &known);
        assert_eq!(edits, vec!["mak".to_string(), "mek".to_string()]);
        assert_eq!(dropped("tıkamak", &edits).as_deref(), Some("tıka"));
        assert_eq!(dropped("Gelmek", &edits).as_deref(), Some("Gel"));
        // An ending matched letter by letter: `İ` lowercases to two chars.
        assert_eq!(dropped("İnmek", &edits).as_deref(), Some("İn"));
        // Case by context: a capital final sigma is the ending `ς`.
        let sigma = vec!["ς".to_string()];
        assert_eq!(dropped("ΝΙΚΟΣ", &sigma).as_deref(), Some("ΝΙΚΟ"));
        assert_eq!(dropped("νικος", &sigma).as_deref(), Some("νικο"));
        // No ending of theirs, or nothing left: unchanged.
        assert_eq!(dropped("ev", &edits), None);
        assert_eq!(dropped("mak", &edits), None);
        // No dictionary: nothing learned.
        assert!(learn_edits(&corpus, &BTreeSet::new()).is_empty());
        // Too few verbs to be a convention.
        let corpus: BTreeSet<String> = stems(24).into_iter().collect();
        let known: BTreeSet<String> = stems(24).into_iter().map(|s| s + "mak").collect();
        assert!(learn_edits(&corpus, &known).is_empty());
    }

    #[test]
    fn an_ending_the_corpus_also_keeps_or_too_little_shows_is_no_convention() {
        // 30 stems vote for `-s`, but the corpus writes 30 words in `-s`
        // itself (`lens`, `bus`, ...): it keeps `-s`.
        let mut corpus: BTreeSet<String> = stems(30).into_iter().collect();
        let mut known: BTreeSet<String> = stems(30).into_iter().map(|s| s + "s").collect();
        for s in stems(30) {
            corpus.insert(format!("{s}ns"));
            known.insert(format!("{s}ns"));
        }
        assert!(learn_edits(&corpus, &known).is_empty());
        // Coincidental pairs pass every ratio, but are too few: `Jackson`,
        // `Johnson`, `Dickson`, `Robertson` beside `Nelson` (unseen `Wilson`
        // must stay); `custom`, `manner`, `good`, `saving` beside `bus`.
        let corpus = set(&["jack", "john", "dick", "robert", "nelson"]);
        let known = set(&[
            "jackson",
            "johnson",
            "dickson",
            "robertson",
            "nelson",
            "wilson",
        ]);
        assert!(learn_edits(&corpus, &known).is_empty());
        let corpus = set(&["custom", "manner", "good", "saving", "bus"]);
        let known = set(&["customs", "manners", "goods", "savings", "bus", "lens"]);
        assert!(learn_edits(&corpus, &known).is_empty());
        // One-letter lemmas do not vote: 26 letters, each a dictionary
        // word with `-t`, no corpus word in `-t`.
        let corpus: BTreeSet<String> = ('a'..='z').map(String::from).collect();
        let known: BTreeSet<String> = ('a'..='z').map(|c| format!("{c}t")).collect();
        assert!(learn_edits(&corpus, &known).is_empty());
    }

    #[test]
    fn decoding_keeps_every_tag_and_survives_empty_training() {
        // An unseen shape ties every emission, so only transitions can pick
        // the one trained tag: no emission-only pruning may drop it.
        let foo = TrainToken {
            form: "foo",
            lemma: None,
            upos: Upos::X,
            feats: &[],
        };
        let tagger = ContextualTagger::train(&[vec![foo]]);
        assert_eq!(tagger.tag(&["BAR"], None)[0].upos, Upos::X);

        let empty = ContextualTagger::train(&[]);
        let got = empty.tag(&["a", "b"], None);
        assert_eq!(got.len(), 2);
        assert_eq!(got, empty.tag(&["a", "b"], None));
    }

    #[test]
    fn pos_analyzer_cache_respects_limit_and_matches_uncached() {
        use crate::grammar::Grammar;
        use crate::paradigm::Paradigm;
        use std::borrow::Cow::Borrowed;

        let paradigm = |name: &'static str, words: u32| Paradigm {
            name: Borrowed(name),
            words,
            lemma: Borrowed("~"),
            parent: None,
            inherent: Borrowed(&[]),
            table: Borrowed("~\t~s"),
            stems: Borrowed(""),
            reads: None,
            affix: None,
        };
        let g: Grammar<'static, u8> = Grammar {
            paradigms: std::borrow::Cow::Owned(vec![paradigm("p0", 10), paradigm("p1", 5)]),
            ..Grammar::bare(2)
        };
        let analyzer = PosAnalyzer::new(Upos::Noun, &g, vec![Vec::new(); 2]);
        for limit in [0, 1, 2, 1] {
            let want = g.analyze(&analyzer.index, "cats", limit).readings;
            let got = analyzer.analyze("cats", limit);
            assert_eq!(got, want, "limit={limit}");
        }
    }
}
