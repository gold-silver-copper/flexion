//! Layer 5 contextual morphological tagger and lemmatizer built over Layer 2
//! ([`Analyze`]): each word's part of speech and features start at its
//! likeliest tag and are rewritten by readable rules learned from the
//! treebank ([`crate::rules`]); lemmas come from the treebank's lexicon,
//! Layer 2, or suffix edits. No weights, no neural black boxes.

use crate::Analyze;
use crate::analysis::{Analysis, Index};
use crate::choice::Status;
use crate::orthography::Recension;
use crate::rules::{self, Compiled, ENDS, Sig, Symbols, TagRule, UNSEEN, Words};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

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
        self.grammar.analyze(&self.index, surface, limit).readings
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

/// One observed training token for [`ContextualTagger::train`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainToken<'a> {
    pub form: &'a str,
    /// `None` when the treebank leaves the lemma unspecified (`_`).
    pub lemma: Option<&'a str>,
    pub upos: Upos,
    pub feats: &'a [(String, String)],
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

/// A tag: a part of speech and its features, as a treebank writes them.
type Tag = (Upos, Feats);

/// No tag (a word with no candidates: the tagger learned none).
const NO_TAG: u32 = u32::MAX;
/// Longest suffix (in characters) tags and lemma edits are counted by.
const MAX_SUFFIX: usize = 5;
/// How many of a suffix's commonest tags an unseen word may take.
const SUFFIX_TAGS: usize = 20;
/// A suffix's tags are trusted from this many words on.
const SUFFIX_MIN: u32 = 3;

/// Word-level statistics learned from UD training sentences for one lowercased
/// surface form.
#[derive(Debug, Clone, Default)]
struct LexWord {
    tags: BTreeMap<u32, u32>,
    lemmas: BTreeMap<Upos, BTreeMap<String, u32>>,
}

/// Deterministic, glass-box Layer 5 tagger and lemmatizer trained from UD
/// sentences. Each word starts at its likeliest tag: the treebank's
/// commonest for a word it has seen; else, of its ending's commonest tags
/// and Layer 2's readings of it, the commonest one a sure reading (a listed
/// form or a dictionary lemma) fits. Then the learned [`TagRule`]s run in
/// order ([`ContextualTagger::rules`]; see [`crate::rules`]).
#[derive(Debug, Clone)]
pub struct ContextualTagger {
    tags: Vec<Tag>,
    tag_ids: BTreeMap<Tag, u32>,
    sigs: Vec<Sig>,
    symbols: Symbols,
    lexicon: BTreeMap<String, LexWord>,
    suffix_tags: BTreeMap<(Shape, String), BTreeMap<u32, u32>>,
    shape_tags: BTreeMap<Shape, BTreeMap<u32, u32>>,
    suffix_edit: BTreeMap<(Upos, String), BTreeMap<(usize, String), u32>>,
    /// Observed `(Key, Val)` pairs per `Upos` in the UD training treebank, used
    /// to project Layer 2 features onto the target treebank's annotation schema.
    pos_valid_feats: BTreeMap<Upos, BTreeSet<(String, String)>>,
    rules: Vec<TagRule>,
    compiled: Vec<Compiled>,
}

impl ContextualTagger {
    /// Train on UD sentences: count the treebank's words, endings and tags,
    /// then learn the rules that turn each word's starting tag into the
    /// treebank's. Each word's candidates are found as if the treebank had
    /// not seen it there (its own tag counted once less), so a word seen
    /// once stands for an unseen one; with `morph`, Layer 2 reads such words,
    /// and [`ContextualTagger::tag`] should be given the same `morph`.
    pub fn train(sentences: &[Vec<TrainToken<'_>>], morph: Option<&Morphology<'_, '_>>) -> Self {
        let mut t = Self {
            tags: Vec::new(),
            tag_ids: BTreeMap::new(),
            sigs: Vec::new(),
            symbols: Symbols::new(),
            lexicon: BTreeMap::new(),
            suffix_tags: BTreeMap::new(),
            shape_tags: BTreeMap::new(),
            suffix_edit: BTreeMap::new(),
            pos_valid_feats: BTreeMap::new(),
            rules: Vec::new(),
            compiled: Vec::new(),
        };
        let mut gold: Vec<Vec<u32>> = Vec::with_capacity(sentences.len());
        for sent in sentences {
            let mut row = Vec::with_capacity(sent.len());
            for tok in sent {
                let mut feats = tok.feats.to_vec();
                feats.sort();
                feats.dedup();
                let tag: Tag = (tok.upos, feats);
                let id = match t.tag_ids.get(&tag) {
                    Some(&id) => id,
                    None => {
                        let id = u32::try_from(t.tags.len()).unwrap_or(NO_TAG - 1);
                        let mut by_key: Vec<(u32, u32)> = (tag.1.iter())
                            .map(|(k, v)| (t.symbols.intern(k), t.symbols.intern(v)))
                            .collect();
                        by_key.sort_unstable();
                        by_key.dedup_by_key(|p| p.0);
                        t.sigs.push(Sig {
                            upos: tag.0,
                            feats: by_key,
                        });
                        t.tag_ids.insert(tag.clone(), id);
                        t.tags.push(tag);
                        id
                    }
                };
                row.push(id);
                let lower = tok.form.to_lowercase();
                let shape = word_shape(tok.form);
                t.symbols.intern(&lower);
                let lex = t.lexicon.entry(lower.clone()).or_default();
                *lex.tags.entry(id).or_default() += 1;
                if let Some(lemma) = tok.lemma {
                    *lex.lemmas
                        .entry(tok.upos)
                        .or_default()
                        .entry(lemma.to_string())
                        .or_default() += 1;
                }
                *t.shape_tags
                    .entry(shape)
                    .or_default()
                    .entry(id)
                    .or_default() += 1;
                t.pos_valid_feats
                    .entry(tok.upos)
                    .or_default()
                    .extend(tok.feats.iter().cloned());
                let edit = tok
                    .lemma
                    .and_then(|l| suffix_edit(&lower, &l.to_lowercase()));
                for len in 1..=MAX_SUFFIX {
                    let Some(sfx) = suffix_chars(&lower, len) else {
                        break;
                    };
                    if len <= ENDS {
                        t.symbols.intern(&sfx);
                    }
                    *t.suffix_tags
                        .entry((shape, sfx.clone()))
                        .or_default()
                        .entry(id)
                        .or_default() += 1;
                    if let Some(e) = &edit {
                        *t.suffix_edit
                            .entry((tok.upos, sfx))
                            .or_default()
                            .entry(e.clone())
                            .or_default() += 1;
                    }
                }
            }
            gold.push(row);
        }
        for r in t.pos_valid_feats.values().flatten() {
            t.symbols.intern(&r.0);
            t.symbols.intern(&r.1);
        }

        let mut words = Vec::with_capacity(sentences.len());
        let mut start = Vec::with_capacity(sentences.len());
        for (sent, ids) in sentences.iter().zip(&gold) {
            let surfaces: Vec<&str> = sent.iter().map(|t| t.form).collect();
            let (w, _) = t.words(&surfaces, Some(ids), morph);
            start.push(first_tags(&w));
            words.push(w);
        }
        let case = t.symbols.get("Case");
        let learned = rules::learn(&words, &gold, &mut start, &t.sigs, case);
        t.rules = learned.iter().map(|l| l.readable(&t.symbols)).collect();
        t.compiled = learned.into_iter().map(|l| l.rule).collect();
        t
    }

    /// The rules the tagger runs, in order.
    pub fn rules(&self) -> &[TagRule] {
        &self.rules
    }

    /// The tagger with `rules` (edited, or read from a printed program) run
    /// in place of the learned ones. Text in a rule that the training
    /// treebank never had (a word, an ending, a value) never matches.
    pub fn with_rules(mut self, rules: Vec<TagRule>) -> Self {
        self.compiled = rules
            .iter()
            .map(|r| rules::compile(r, &self.symbols))
            .collect();
        self.rules = rules;
        self
    }

    /// Number of unique lowercased forms in the training lexicon.
    pub fn lexicon_size(&self) -> usize {
        self.lexicon.len()
    }

    /// Whether a surface form (lowercased) was seen in the training lexicon.
    pub fn in_lexicon(&self, surface: &str) -> bool {
        self.lexicon.contains_key(&surface.to_lowercase())
    }

    /// The rules' view of a sentence, and each word's candidates' counts
    /// (in the lexicon or its ending's tags). `gold` (in training): each
    /// word's own tag, counted once less.
    fn words(
        &self,
        surfaces: &[&str],
        gold: Option<&[u32]>,
        morph: Option<&Morphology<'_, '_>>,
    ) -> (Words, Vec<Vec<u32>>) {
        let mut w = Words::default();
        let mut counts = Vec::with_capacity(surfaces.len());
        for (i, &surface) in surfaces.iter().enumerate() {
            let own = gold.and_then(|g| g.get(i)).copied();
            let lower = surface.to_lowercase();
            w.words.push(self.symbols.get(&lower));
            let mut ends = [UNSEEN; ENDS];
            for (len, e) in (1..=ENDS).zip(ends.iter_mut()) {
                if let Some(s) = suffix_chars(&lower, len) {
                    *e = self.symbols.get(&s);
                }
            }
            w.ends.push(ends);
            let (cands, readings) = self.candidates(surface, own, morph);
            let mut reads = Vec::new();
            for r in &readings {
                reads.push((rules::UPOS, r.upos.index() as u32));
                for (k, v) in r.cells.iter().flat_map(|(_, cell)| cell) {
                    reads.push((self.symbols.get(k), self.symbols.get(v)));
                }
            }
            reads.sort_unstable();
            reads.dedup();
            w.reads.push(reads);
            let (ids, n): (Vec<u32>, Vec<u32>) = cands.into_iter().unzip();
            w.cands.push(ids);
            counts.push(n);
        }
        (w, counts)
    }

    /// `surface`'s candidate tags with their counts, the likeliest first, and
    /// what Layer 2 reads it as. A word the treebank has seen twice or more
    /// takes its tags there; a rarer one also its ending's and Layer 2's,
    /// its own tag (if seen once) first. `own`: a tag counted once less.
    fn candidates(
        &self,
        surface: &str,
        own: Option<u32>,
        morph: Option<&Morphology<'_, '_>>,
    ) -> (Vec<(u32, u32)>, Vec<RawReading>) {
        let lower = surface.to_lowercase();
        let shape = word_shape(surface);
        let seen = (self.lexicon.get(&lower)).map_or_else(BTreeMap::new, |l| less(&l.tags, own));
        let first = top_counts(&seen, usize::MAX);
        if seen.values().sum::<u32>() >= 2 {
            return (first, Vec::new());
        }
        // Rare: its ending's and shape's commonest tags, and those with
        // Layer 2's values where the treebank uses them.
        let mut counts: BTreeMap<u32, u32> = seen.clone();
        if let Some(m) = self.suffix_of(&lower, shape, own) {
            counts.extend(top_counts(&m, SUFFIX_TAGS));
        }
        let by_shape = (self.shape_tags.get(&shape))
            .or_else(|| self.shape_tags.get(&Shape::Lower))
            .or_else(|| self.shape_tags.values().next());
        for (c, _) in by_shape.map(|m| top_counts(m, 3)).unwrap_or_default() {
            counts.entry(c).or_insert(0);
        }
        let readings = match morph {
            Some(m) if !matches!(shape, Shape::Punct | Shape::Digit) => {
                let pos: BTreeSet<Upos> = counts
                    .keys()
                    .filter_map(|&c| self.tags.get(c as usize).map(|t| t.0))
                    .collect();
                m.analyze_some(surface, |u| pos.contains(&u))
            }
            _ => Vec::new(),
        };
        let mut projected = Vec::new();
        for r in &readings {
            for &c in counts.keys() {
                let Some((u, feats)) = self.tags.get(c as usize) else {
                    continue;
                };
                if *u != r.upos {
                    continue;
                }
                let valid = self.pos_valid_feats.get(u);
                for (_, cell) in &r.cells {
                    let mut f: Feats = feats
                        .iter()
                        .map(|(k, v)| {
                            let l2 = feat_value(cell, k).filter(|x| {
                                valid.is_some_and(|ok| ok.contains(&(k.clone(), (*x).to_string())))
                            });
                            (k.clone(), l2.map_or_else(|| v.clone(), str::to_string))
                        })
                        .collect();
                    f.sort();
                    f.dedup();
                    if let Some(&id) = self.tag_ids.get(&(*u, f)) {
                        projected.push(id);
                    }
                }
            }
        }
        for id in projected {
            counts.entry(id).or_insert(0);
        }
        // A sure reading (a listed form, a dictionary lemma) that fits a
        // tag puts it first; guesses are for the rules to weigh.
        let sure_fit = |c: u32| {
            self.tags.get(c as usize).is_some_and(|(u, feats)| {
                readings.iter().any(|r| {
                    r.upos == *u
                        && (r.status == Status::Listed || r.attested)
                        && r.cells.iter().any(|(_, cell)| {
                            feats
                                .iter()
                                .all(|(k, v)| feat_value(cell, k).is_none_or(|x| x == v))
                        })
                })
            })
        };
        let mut ranked: Vec<(bool, u32, u32)> = counts
            .into_iter()
            .filter(|(c, _)| !seen.contains_key(c))
            .map(|(c, n)| (sure_fit(c), n, c))
            .collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
        let rest = ranked.into_iter().map(|(_, n, c)| (c, n));
        (first.into_iter().chain(rest).collect(), readings)
    }

    /// The tags of the longest suffix of `lower` seen on at least
    /// [`SUFFIX_MIN`] words of `shape` (`own` counted once less), else of
    /// lowercase words (a word in capitals ends as one in lowercase does).
    fn suffix_of(&self, lower: &str, shape: Shape, own: Option<u32>) -> Option<BTreeMap<u32, u32>> {
        let of = |shape: Shape, own: Option<u32>| {
            (1..=MAX_SUFFIX).rev().find_map(|len| {
                let m = less(
                    self.suffix_tags.get(&(shape, suffix_chars(lower, len)?))?,
                    own,
                );
                (m.values().sum::<u32>() >= SUFFIX_MIN).then_some(m)
            })
        };
        of(shape, own).or_else(|| {
            matches!(shape, Shape::InitCap | Shape::AllCaps)
                .then(|| of(Shape::Lower, None))
                .flatten()
        })
    }

    /// Contextually tag and lemmatize a sequence of surface tokens.
    /// When `morph` is `Some` (the one the tagger was trained with), Layer 2
    /// reads each word the treebank has not seen, and lemmatizes words the
    /// lexicon has no single lemma for. A token's confidence is its tag's
    /// share of the counts its candidates came from.
    pub fn tag(&self, surfaces: &[&str], morph: Option<&Morphology<'_, '_>>) -> Vec<TaggedToken> {
        let analyzable = |surf: &str| !matches!(word_shape(surf), Shape::Punct | Shape::Digit);
        let (w, counts) = self.words(surfaces, None, morph);
        let mut tags = first_tags(&w);
        rules::run(&self.compiled, &w, &mut tags, &self.sigs);
        let mut out: Vec<TaggedToken> = Vec::with_capacity(surfaces.len());
        for (i, &surface) in surfaces.iter().enumerate() {
            let id = tags.get(i).copied().unwrap_or(NO_TAG);
            let (upos, feats) = self
                .tags
                .get(id as usize)
                .cloned()
                .unwrap_or((Upos::X, Vec::new()));
            let confidence = match (w.cands.get(i), counts.get(i)) {
                (Some(c), Some(n)) => {
                    let total: u32 = n.iter().sum();
                    let mine = c.iter().zip(n).find(|p| *p.0 == id).map_or(0, |p| *p.1);
                    if total == 0 {
                        0.0
                    } else {
                        mine as f32 / total as f32
                    }
                }
                _ => 0.0,
            };

            // Readings for the lemma: an unseen word's, or a seen word's whose
            // lexicon has no single lemma for its part of speech.
            let lower = surface.to_lowercase();
            let wanted = |u: Upos| u == upos || (upos == Upos::Propn && u == Upos::Noun);
            let readings = match (morph, self.lexicon.get(&lower)) {
                (Some(m), lex)
                    if analyzable(surface)
                        && lex.is_none_or(|l| l.lemmas.get(&upos).is_none_or(|x| x.len() > 1)) =>
                {
                    m.analyze_some(surface, wanted)
                }
                _ => Vec::new(),
            };
            let (lemma, source, alternatives) = self.lemma(surface, upos, &feats, &readings);
            out.push(TaggedToken {
                surface: surface.to_string(),
                upos,
                lemma,
                feats,
                confidence,
                source,
                alternatives,
            });
        }
        out
    }

    /// The lemma `(lemma, source, alternatives)` of a word tagged `upos`
    /// with `feats`: the lexicon's for a seen word and part of speech, else
    /// Layer 2's best reading whose cells fit `feats`, else the suffix edit.
    fn lemma(
        &self,
        surface: &str,
        upos: Upos,
        feats: &[(String, String)],
        readings: &[RawReading],
    ) -> (String, TagSource, Vec<MorphReading>) {
        let lower = surface.to_lowercase();
        let matching: Vec<&RawReading> = {
            let exact: Vec<&RawReading> = readings.iter().filter(|r| r.upos == upos).collect();
            if !exact.is_empty() || upos != Upos::Propn {
                exact
            } else {
                readings.iter().filter(|r| r.upos == Upos::Noun).collect()
            }
        };
        let fits = |cell: &Feats| {
            feats
                .iter()
                .all(|(k, v)| feat_value(cell, k).is_none_or(|x| x == v))
        };
        let mut candidates: Vec<(f64, bool, MorphReading)> = Vec::new();
        for r in &matching {
            let attested_bonus = match r.status {
                Status::Listed => 4.2,
                _ if r.attested => 3.4,
                Status::Regular => 0.25,
                Status::Unsettled => -0.6,
                Status::Unattested => -1.2,
            };
            let edit_weight = if r.attested { 0.45 } else { 1.0 };
            let base = 0.65 * f64::from(r.probability.max(1e-6)).ln()
                + attested_bonus
                + edit_weight * self.log_edit_prob(&lower, &r.lemma, upos);
            let reading = |cell: Option<u16>, feats: Feats| MorphReading {
                lemma: r.lemma.clone(),
                upos,
                feats,
                paradigm: r.paradigm.clone(),
                status: Some(r.status),
                cell,
                probability: r.probability,
            };
            if r.cells.is_empty() {
                candidates.push((base, r.attested, reading(None, Vec::new())));
            }
            for (cell, cell_feats) in &r.cells {
                let fit = if fits(cell_feats) { 1.0 } else { -1.0 };
                candidates.push((
                    base + fit,
                    r.attested,
                    reading(Some(*cell), cell_feats.clone()),
                ));
            }
        }
        candidates.sort_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then_with(|| a.2.lemma.cmp(&b.2.lemma))
                .then_with(|| a.2.cell.cmp(&b.2.cell))
        });
        let alternatives: Vec<MorphReading> =
            candidates.iter().map(|(_, _, m)| m.clone()).collect();

        // A word and part of speech the treebank has seen: its commonest
        // lemma, Layer 2's attested ones a little ahead.
        if let Some(lemma_map) = self
            .lexicon
            .get(&lower)
            .and_then(|l| l.lemmas.get(&upos))
            .filter(|m| !m.is_empty())
        {
            let total = f64::from(lemma_map.values().sum::<u32>().max(1));
            let attested: BTreeSet<String> = matching
                .iter()
                .filter(|r| r.attested)
                .map(|r| r.lemma.to_lowercase())
                .collect();
            let score = |l: &str, n: u32| {
                (f64::from(n) / total).ln()
                    + if attested.contains(&l.to_lowercase()) {
                        0.25
                    } else {
                        0.0
                    }
            };
            let best = lemma_map
                .iter()
                .max_by(|(la, ca), (lb, cb)| {
                    score(la, **ca)
                        .total_cmp(&score(lb, **cb))
                        .then_with(|| lb.cmp(la))
                })
                .map_or_else(|| lower.clone(), |(l, _)| l.clone());
            return (best, TagSource::Lexicon, alternatives);
        }

        let ud_lemma = self.backoff_lemma(surface, &lower, upos);
        let ud_score = self.log_edit_prob(&lower, &ud_lemma, upos);
        if let Some((score, attested, best)) = candidates.first()
            && (*attested || *score >= ud_score)
        {
            let lemma = if upos == Upos::Propn && matches!(word_shape(surface), Shape::InitCap) {
                capitalize_first(&best.lemma)
            } else {
                best.lemma.clone()
            };
            let source = TagSource::Flexion {
                paradigm: best.paradigm.clone().unwrap_or_default(),
                status: best.status.unwrap_or(Status::Regular),
                cell: best.cell,
            };
            return (lemma, source, alternatives);
        }
        (ud_lemma, TagSource::Suffix, alternatives)
    }

    /// Smoothed log-likelihood of the suffix edit transforming `lower` into
    /// `cand_lemma` under UD training statistics for `upos`.
    fn log_edit_prob(&self, lower: &str, cand_lemma: &str, upos: Upos) -> f64 {
        let Some(edit) = suffix_edit(lower, &cand_lemma.to_lowercase()) else {
            return -6.5;
        };
        for len in (1..=MAX_SUFFIX).rev() {
            if let Some(sfx) = suffix_chars(lower, len)
                && let Some(map) = self.suffix_edit.get(&(upos, sfx))
            {
                let tot = f64::from(map.values().sum::<u32>());
                if tot >= 2.0 {
                    let cnt = f64::from(map.get(&edit).copied().unwrap_or(0));
                    return ((cnt + 0.05) / (tot + 1.0)).ln();
                }
            }
        }
        -2.5
    }

    fn backoff_lemma(&self, surface: &str, lower: &str, upos: Upos) -> String {
        if matches!(upos, Upos::Punct | Upos::Num | Upos::Sym | Upos::X) {
            return surface.to_string();
        }
        for len in (1..=MAX_SUFFIX).rev() {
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
}

/// `counts` with `own` counted once less (and no zero counts).
fn less(counts: &BTreeMap<u32, u32>, own: Option<u32>) -> BTreeMap<u32, u32> {
    counts
        .iter()
        .map(|(&c, &n)| {
            (
                c,
                if Some(c) == own {
                    n.saturating_sub(1)
                } else {
                    n
                },
            )
        })
        .filter(|p| p.1 > 0)
        .collect()
}

/// The `n` commonest of `counts` (ties to the smaller id).
fn top_counts(counts: &BTreeMap<u32, u32>, n: usize) -> Vec<(u32, u32)> {
    let mut v: Vec<(u32, u32)> = counts.iter().map(|(&c, &k)| (c, k)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

/// Each word's likeliest candidate, where the rules start.
fn first_tags(w: &Words) -> Vec<u32> {
    w.cands
        .iter()
        .map(|c| c.first().copied().unwrap_or(NO_TAG))
        .collect()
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
        let tagger = ContextualTagger::train(&[sent], None);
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
        let tagger = ContextualTagger::train(&[vec![foo]], None);
        assert_eq!(tagger.tag(&["BAR"], None)[0].upos, Upos::X);

        let empty = ContextualTagger::train(&[], None);
        let got = empty.tag(&["a", "b"], None);
        assert_eq!(got.len(), 2);
        assert_eq!(got, empty.tag(&["a", "b"], None));
    }
}
