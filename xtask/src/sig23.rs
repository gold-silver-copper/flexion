//! `cargo xtask sig23 <code>`: SIGMORPHON 2023 Part 1, learned from the
//! task's training file alone and scored as the official metric does: exact
//! match after NFC over every row, no answer counted wrong.
//!
//! The predictors read only `(lemma, bundle)` of each scored row; the gold
//! forms are kept apart and joined by row once every answer is made. Two
//! systems on the same data: suffix rules (ours), the 2017 affix rules per
//! cell learned on the strings as written (never reversed, as the task's own
//! baseline does for prefixing languages) and silent on an unseen bundle, so
//! weaker than that baseline and not to be quoted as it; B, the flexion
//! learner on the training rows grouped into partial tables, plus an
//! optional holdout-gated compositional realizer (`flexion_learn::factor`)
//! that can also answer unseen combinations of seen feature values. With
//! `--wiktionary`, a third: W, the language's Wiktionary grammar (see
//! [`wiktionary`]); with `--combine` too, a fourth: C, B or W per bundle (see
//! [`combine`]).

mod analogy;
mod carrier;
mod codec;
mod combine;
mod densify;
mod edges;
mod heads;
mod manifest;
#[cfg(feature = "research")]
pub(crate) mod study;
mod transducer;
mod wiktionary;

use flexion_learn::{Entry, choose, learn, script};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Instant;
use unicode_normalization::UnicodeNormalization;

pub(crate) use manifest::all;
#[cfg(feature = "research")]
pub(crate) use study::pilot_predict;

/// The first columns of a `--out` file, which the manifest reads.
const ANSWER_COLUMNS: &str = "row\tbundle\tgold\tsuffix rules (ours)\tB";

/// The configured language whose spelling a task code's is.
fn config(code: &str) -> Option<&'static str> {
    Some(match code {
        "deu" => "german",
        "eng" => "english",
        "fin" => "finnish",
        "fra" => "french",
        "grc" => "ancient-greek",
        "ita" => "italian",
        "rus" => "russian",
        "san" => "sanskrit",
        "spa" => "spanish",
        "tur" => "turkish",
        _ => return None,
    })
}

fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// One feature of a bundle: its value and, nested, its arguments
/// (`PSS(2,SG)`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Node {
    head: String,
    args: Vec<Node>,
}

/// Why a bundle can't be read.
#[derive(Debug, PartialEq)]
enum Malformed {
    Unbalanced,
    EmptyFeature,
    /// A feature with whitespace inside (`SG PL`).
    Space,
    /// Its top level names no part of speech, or two.
    Part,
}

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Malformed::Unbalanced => "unbalanced parentheses",
            Malformed::EmptyFeature => "an empty feature",
            Malformed::Space => "a feature with whitespace",
            Malformed::Part => "not one part of speech",
        })
    }
}

/// `s` split at `;` and `,` outside parentheses (both separate features
/// alike, at every level), rejecting pathological nesting depth.
fn split_top(s: &str) -> Result<Vec<&str>, Malformed> {
    const MAX_DEPTH: usize = 32;
    let (mut out, mut depth, mut start) = (Vec::new(), 0usize, 0usize);
    for (i, c) in s.char_indices() {
        match c {
            '(' => {
                depth += 1;
                if depth > MAX_DEPTH {
                    return Err(Malformed::Unbalanced);
                }
            }
            ')' => depth = depth.checked_sub(1).ok_or(Malformed::Unbalanced)?,
            ';' | ',' if depth == 0 => {
                out.extend(s.get(start..i));
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(Malformed::Unbalanced);
    }
    out.extend(s.get(start..));
    Ok(out)
}

/// A level's features, canonical: sorted, each once.
fn parse_level(s: &str) -> Result<Vec<Node>, Malformed> {
    let mut nodes = split_top(s)?
        .into_iter()
        .map(parse_node)
        .collect::<Result<Vec<_>, _>>()?;
    nodes.sort();
    nodes.dedup();
    Ok(nodes)
}

fn parse_node(s: &str) -> Result<Node, Malformed> {
    let s = s.trim();
    let (head, args) = match s.split_once('(') {
        None => (s, Vec::new()),
        Some((head, rest)) => {
            let inner = rest.strip_suffix(')').ok_or(Malformed::Unbalanced)?;
            (head.trim(), parse_level(inner)?)
        }
    };
    if head.is_empty() {
        return Err(Malformed::EmptyFeature);
    }
    if head.contains(char::is_whitespace) {
        return Err(Malformed::Space);
    }
    Ok(Node {
        head: head.to_string(),
        args,
    })
}

fn render(nodes: &[Node]) -> String {
    let one = |n: &Node| {
        if n.args.is_empty() {
            n.head.clone()
        } else {
            format!("{}({})", n.head, render(&n.args))
        }
    };
    nodes.iter().map(one).collect::<Vec<_>>().join(";")
}

/// A bundle read: the part of speech it is learned with (`V` for `V.PTCP`
/// too), its canonical tree and that tree written out.
#[derive(Debug, Clone, PartialEq)]
struct Bundle {
    part: String,
    tree: Vec<Node>,
    canonical: String,
}

fn bundle(s: &str) -> Result<Bundle, Malformed> {
    let tree = parse_level(s)?;
    let mut parts: BTreeSet<&str> = (tree.iter())
        .filter(|n| n.args.is_empty() && PARTS.contains(&n.head.as_str()))
        .map(|n| n.head.split_once('.').map_or(n.head.as_str(), |(p, _)| p))
        .collect();
    let (1, Some(part)) = (parts.len(), parts.pop_first()) else {
        return Err(Malformed::Part);
    };
    let part = part.to_string();
    Ok(Bundle {
        part,
        canonical: render(&tree),
        tree,
    })
}

/// The parts of speech a bundle may name (the verb's dotted subtypes learned
/// as `V`).
const PARTS: [&str; 7] = ["N", "V", "ADJ", "V.PTCP", "V.CVB", "V.MSDR", "ADV"];

/// The UniMorph dimension a value belongs to (Sylak-Glassman 2016); a value
/// not listed is a dimension of its own.
fn dimension(value: &str) -> &str {
    match value {
        v if PARTS.contains(&v) => "Part",
        "0" | "1" | "2" | "3" | "4" | "5" => "Person",
        "SG" | "PL" | "DU" => "Number",
        "MASC" | "FEM" | "NEUT" => "Gender",
        "ANIM" | "INAN" => "Animacy",
        "NOM" | "ACC" | "GEN" | "DAT" | "VOC" | "INS" | "ABL" | "LOC" | "ESS" | "PRT"
        | "IN+ESS" | "IN+ALL" | "IN+ABL" | "AT+ESS" | "AT+ABL" | "AT+ALL" | "TRANS" | "PRIV"
        | "COM" | "BEN" | "ERG" | "ABS" => "Case",
        "PST" | "PRS" | "FUT" => "Tense",
        "IND" | "SBJV" | "IMP" | "COND" | "POT" | "OPT" | "NEC" | "DESID" | "INJ" => "Mood",
        "IPFV" | "PFV" | "PROG" | "PRF" | "HAB" | "PRSP" | "PERF" => "Aspect",
        "ACT" | "PASS" | "MID" | "ACT+PASS" | "CAUS" => "Voice",
        "POS" | "NEG" => "Polarity",
        "FORM" | "INFM" | "FRML" => "Politeness",
        "PSS" => "Possession",
        _ => value,
    }
}

/// Each feature of a tree as `(dimension key, value)`: the key is the
/// dimensions of the features above it, then its own (`/Case/Possession/
/// Person`), numbered where a level has two of one dimension, so a cell
/// differs from its neighbour on one coordinate.
fn features(tree: &[Node]) -> Vec<(String, String)> {
    fn walk(nodes: &[Node], path: &str, out: &mut Vec<(String, String)>) {
        for n in nodes {
            let base = format!("{path}/{}", dimension(&n.head));
            let (mut key, mut k) = (base.clone(), 2);
            while out.iter().any(|(d, _)| *d == key) {
                key = format!("{base}#{k}");
                k += 1;
            }
            out.push((key.clone(), n.head.clone()));
            walk(&n.args, &key, out);
        }
    }
    let mut out = Vec::new();
    walk(tree, "", &mut out);
    out
}

/// A row of a task file: lemma, bundle read, bundle as written, form.
#[cfg_attr(feature = "research", derive(Clone))]
struct Row {
    lemma: String,
    bundle: Bundle,
    raw: String,
    form: String,
    /// True iff `form` could not be encoded losslessly under an active abugida
    /// codec (always `false` under `Codec::Identity` and raw surface rows).
    /// Attestation stays in `fit` so CV and final refit share identical lemma
    /// inventories, while form learners skip it and `row_right` counts a miss.
    unencodable: bool,
}

/// The longest lemma or form a task file may have, in characters: the
/// task's training and development files have none over 50, and the
/// alignment of a row grows with the square of its length.
const LONGEST: usize = 256;

type Input = (String, Bundle, String);

fn read_queries(path: &Path) -> Result<Vec<Input>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            let at = format!("{}:{}", path.display(), i + 1);
            let (lemma, raw) = line
                .split_once('\t')
                .filter(|(_, b)| !b.contains('\t'))
                .ok_or_else(|| format!("{at}: expected two columns: lemma and bundle"))?;
            if lemma.is_empty() || lemma.chars().count() > LONGEST {
                return Err(format!(
                    "{at}: expected a lemma of 1..={LONGEST} characters"
                ));
            }
            let raw = nfc(raw);
            let cell = bundle(&raw).map_err(|e| format!("{at}: bundle {raw}: {e}"))?;
            Ok((nfc(lemma), cell, raw))
        })
        .collect()
}

/// The rows of a task file: three columns, a lemma and a form neither empty
/// nor over [`LONGEST`] characters; anything else is an error naming its
/// line.
fn read_rows(path: &Path) -> Result<Vec<Row>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let at = |i: usize| format!("{}:{}", path.display(), i + 1);
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            let [lemma, raw, form] = line
                .split('\t')
                .collect::<Vec<_>>()
                .try_into()
                .map_err(|_| format!("{}: not three columns", at(i)))?;
            if lemma.is_empty() || form.is_empty() {
                return Err(format!("{}: empty lemma or form", at(i)));
            }
            if [lemma, form].iter().any(|w| w.chars().count() > LONGEST) {
                return Err(format!(
                    "{}: a lemma or form over {LONGEST} characters",
                    at(i)
                ));
            }
            let raw = nfc(raw);
            Ok(Row {
                lemma: nfc(lemma),
                bundle: bundle(&raw).map_err(|e| format!("{}: bundle {raw}: {e}", at(i)))?,
                raw,
                form: nfc(form),
                unencodable: false,
            })
        })
        .collect()
}

/// How many answers are right: equal to their row's gold after NFC. Every
/// gold row counts; a row without an answer is wrong.
#[derive(Debug, PartialEq)]
struct Tally {
    right: usize,
    rows: usize,
}

impl Tally {
    fn of(answers: &[Option<String>], golds: &[String]) -> Tally {
        let right = (answers.iter().zip(golds))
            .filter(|(a, g)| right(a.as_deref(), g))
            .count();
        Tally {
            right,
            rows: golds.len(),
        }
    }

    fn percent(&self) -> f64 {
        100.0 * self.right as f64 / self.rows.max(1) as f64
    }
}

/// A file's identity, the same through any symbolic or hard link.
#[cfg(unix)]
fn identity(path: &Path) -> Result<(u64, u64), String> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((m.dev(), m.ino()))
}

/// A file's identity elsewhere: its canonical path, which misses hard links.
#[cfg(not(unix))]
fn identity(path: &Path) -> Result<PathBuf, String> {
    std::fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn right(answer: Option<&str>, gold: &str) -> bool {
    answer.is_some_and(|a| nfc(a) == nfc(gold))
}

fn row_right(answer: Option<&str>, row: &Row) -> bool {
    !row.unencodable && right(answer, &row.form)
}

/// A compositional stem-context `flexion::Grammar` paired with agreement endings.
#[derive(Clone)]
struct StemGrammar<'s> {
    cells: BTreeMap<String, usize>,
    grammar: flexion::Grammar<'s, u16, u16, u8>,
    laws_count: usize,
    endings: flexion_learn::factor::EndingTable,
}

impl<'s> StemGrammar<'s> {
    fn from_decomposition(
        orthography: flexion::Orthography<'s>,
        part: &str,
        decomp: flexion_learn::factor::StemDecomposition,
        raw_cell_count: usize,
    ) -> Result<Option<Self>, String> {
        let mut stem_rows = Vec::with_capacity(decomp.stem_rows.len());
        let mut ctx_to_canon: BTreeMap<String, String> = BTreeMap::new();
        for (lemma, ctx, stem) in decomp.stem_rows {
            let Ok(b) = bundle(&ctx) else {
                continue;
            };
            ctx_to_canon
                .entry(ctx.clone())
                .or_insert_with(|| b.canonical.clone());
            stem_rows.push(Row {
                lemma,
                raw: ctx,
                bundle: b,
                form: stem,
                unencodable: false,
            });
        }
        // Only engage when stem contexts genuinely compress the single-word
        // paradigm (at least 2x fewer distinct canonical cells).
        let distinct_canon = ctx_to_canon.values().collect::<BTreeSet<_>>().len();
        if stem_rows.len() < 100
            || distinct_canon < 2
            || distinct_canon.saturating_mul(2) > raw_cell_count
        {
            return Ok(None);
        }
        let refs: Vec<&Row> = stem_rows.iter().collect();
        let flat = learn_flat(orthography, part, &refs)?;
        let cells: BTreeMap<String, usize> = ctx_to_canon
            .into_iter()
            .filter_map(|(ctx, canon)| Some((ctx, *flat.cells.get(&canon)?)))
            .collect();
        Ok(Some(StemGrammar {
            cells,
            grammar: flat.grammar,
            laws_count: flat.laws.len(),
            endings: decomp.endings,
        }))
    }

    fn summary(&self) -> String {
        format!(
            "StemGrammar(dim={}, stem_ctxs={}, paradigms={}, laws={}, end_tables={})",
            self.endings.end_dim(),
            self.cells.len(),
            self.grammar.paradigms.len(),
            self.laws_count,
            self.endings.end_tables_len(),
        )
    }
}

enum FactoredRealizer<'s> {
    Direct(flexion_learn::factor::Factored),
    StemGrammar(Box<StemGrammar<'s>>),
}

impl<'s> FactoredRealizer<'s> {
    fn summary(&self) -> String {
        match self {
            FactoredRealizer::Direct(f) => f.summary(),
            FactoredRealizer::StemGrammar(sg) => sg.summary(),
        }
    }
}

/// A flat per-cell `flexion::Grammar` with its canonical-bundle cell index and
/// learned sound laws.
#[derive(Clone)]
struct FlatModel<'s> {
    cells: BTreeMap<String, usize>,
    grammar: flexion::Grammar<'s, u16, u16, u8>,
    laws: Vec<flexion_learn::laws::Law>,
}

/// How a flat primary grammar was produced or refined during CV selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FlatOrigin {
    Plain,
    CopySeeded,
    Heads(heads::Policy, i64),
    Densified(densify::Imputer),
}

/// Optional cell-level override layered ahead of a flat primary grammar.
enum Overlay {
    Aligned(edges::CellRules),
    Analogy(analogy::ResidualAnalogy),
}

/// Provenance of a [`Mode::Factored`] primary realizer, used by
/// [`transducer::select`] to reconstruct the exact deployed incumbent on each CV fold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FactoredOrigin {
    Selected,
    Stem(StemMode),
}

/// Mutually exclusive prediction mode paired with a part's flat grammar.
/// Illegal combinations (primary factored with no realizer, 80%-fit flat
/// without factored primary, or simultaneous aligned-edge and analogy
/// overlays) are unrepresentable.
enum Mode<'s> {
    Flat {
        origin: FlatOrigin,
        fallback: Option<FactoredRealizer<'s>>,
        overlay: Option<Overlay>,
    },
    Factored {
        primary: FactoredRealizer<'s>,
        origin: FactoredOrigin,
        /// True when `PartModel::flat` is an 80%-split model reused on >1,000-cell tables.
        fit80: bool,
        aligned: Option<edges::CellRules>,
    },
}

/// System B for one part of speech: its flat grammar, mutually exclusive
/// prediction [`Mode`], optional CV-gated symbolic transducer, and optional
/// holdout diagnostic summary.
struct PartModel<'s> {
    flat: FlatModel<'s>,
    mode: Mode<'s>,
    transducer: Option<Box<transducer::Transducer>>,
    factored_gate: Option<String>,
}

impl<'s> PartModel<'s> {
    fn from_flat(flat: FlatModel<'s>, origin: FlatOrigin) -> Self {
        Self {
            flat,
            mode: Mode::Flat {
                origin,
                fallback: None,
                overlay: None,
            },
            transducer: None,
            factored_gate: None,
        }
    }

    fn factored(&self) -> Option<&FactoredRealizer<'s>> {
        match &self.mode {
            Mode::Flat { fallback, .. } => fallback.as_ref(),
            Mode::Factored { primary, .. } => Some(primary),
        }
    }

    fn is_plain_flat(&self) -> bool {
        matches!(
            self.mode,
            Mode::Flat {
                origin: FlatOrigin::Plain,
                overlay: None,
                ..
            }
        )
    }

    fn aligned_edge(&self) -> Option<edges::Edge> {
        match &self.mode {
            Mode::Flat {
                overlay: Some(Overlay::Aligned(e)),
                ..
            }
            | Mode::Factored {
                aligned: Some(e), ..
            } => Some(e.edge),
            _ => None,
        }
    }
}

/// 5-fold cross-validation evidence shared by residual-analogy and transducer
/// promotion gates: per-fold `(base_right, after_right, held_rows)` paired
/// with lexeme-level win/loss counts grouped by orthography lookup key.
#[derive(Default)]
struct CvEvidence {
    folds: Vec<(usize, usize, usize)>,
    winning_lemmas: usize,
    losing_lemmas: usize,
}

impl CvEvidence {
    fn sum_gain(folds: &[(usize, usize, usize)]) -> i64 {
        folds
            .iter()
            .map(|&(b, a, _)| {
                i64::try_from(a)
                    .unwrap_or(i64::MAX)
                    .saturating_sub(i64::try_from(b).unwrap_or(i64::MAX))
            })
            .fold(0i64, i64::saturating_add)
    }

    fn folds_pass(folds: &[(usize, usize, usize)], expected: usize) -> bool {
        let gain = Self::sum_gain(folds);
        let rows: i64 = folds
            .iter()
            .map(|&(_, _, n)| i64::try_from(n).unwrap_or(i64::MAX))
            .fold(0i64, i64::saturating_add);
        folds.len() == expected
            && folds.iter().all(|&(b, a, _)| a >= b)
            && gain >= 3
            && gain.saturating_mul(200) >= rows
    }

    fn gain(&self) -> i64 {
        Self::sum_gain(&self.folds)
    }

    /// Record one fold's predictions against `base_ok`, returning whether the
    /// fold did not regress (`after_count >= base_count`).
    fn record_fold<'r>(
        &mut self,
        orth: flexion::Orthography<'_>,
        base_ok: &[bool],
        base_count: usize,
        held: &[&'r Row],
        mut predict: impl FnMut(usize, &'r Row) -> Option<String>,
    ) -> bool {
        let mut by_lem: BTreeMap<String, i64> = BTreeMap::new();
        let mut after_count = 0usize;
        for (i, (&b_ok, &r)) in base_ok.iter().zip(held).enumerate() {
            let pred = predict(i, r);
            let a_ok = row_right(pred.as_deref(), r);
            after_count += usize::from(a_ok);
            let d = i64::from(a_ok) - i64::from(b_ok);
            if d != 0 {
                *by_lem.entry(lemma_key(orth, &r.lemma)).or_default() += d;
            }
        }
        self.folds.push((base_count, after_count, held.len()));
        self.winning_lemmas += by_lem.values().filter(|&&d| d > 0).count();
        self.losing_lemmas += by_lem.values().filter(|&&d| d < 0).count();
        after_count >= base_count
    }

    /// Passes iff all 5 folds pass [`Self::folds_pass`], >= 2 lexemes improve,
    /// and `winning * win_mul >= losing * loss_mul`.
    fn passes(&self, win_mul: usize, loss_mul: usize) -> bool {
        Self::folds_pass(&self.folds, 5)
            && self.winning_lemmas >= 2
            && self.winning_lemmas.saturating_mul(win_mul)
                >= self.losing_lemmas.saturating_mul(loss_mul)
    }
}

/// Canonical lexeme lookup key (`orth.key(&orth.read(lemma).letters)`).
/// Every outer CV stage partitions with the same base `orthography` so fold
/// membership is identical across `FoldOrthographies`, `FoldFlatCache`,
/// copy-harmony, stem CV, heads, densify, and analogy.
fn lemma_key(orth: flexion::Orthography<'_>, lemma: &str) -> String {
    orth.key(&orth.read(lemma).letters)
}

fn fold_of(orth: flexion::Orthography<'_>, lemma: &str, div: u64) -> u64 {
    (flexion_learn::eval::hash(&lemma_key(orth, lemma)) / div.max(1)) % 5
}

fn partition_fold<'r>(
    orth: flexion::Orthography<'_>,
    rows: &[&'r Row],
    fold: u64,
    div: u64,
) -> (Vec<&'r Row>, Vec<&'r Row>) {
    rows.iter()
        .copied()
        .partition(|r| fold_of(orth, &r.lemma, div) == fold)
}

fn count_right(answers: &[Option<String>], rows: &[&Row]) -> usize {
    answers
        .iter()
        .zip(rows)
        .filter(|(a, r)| row_right(a.as_deref(), r))
        .count()
}

fn infer_script(spelling: &script::Spelling, rows: &[&Row]) -> script::Script {
    let inf = script::infer_vowels(rows.iter().map(|r| r.lemma.as_str()), false);
    script::Script::with_inferred_vowels(spelling, &inf)
}

/// Build the [`script::Script`] and optional fold-local vowel-inference
/// [`script::Spelling`] for System B under `codec`.
///
/// For `Codec::Identity`, configured vowels are kept as-is and empty vowels
/// trigger per-fold Sukhotin inference. For abugida codecs (`Codec::Ethiopic`,
/// `Codec::Devanagari`), the codec's vowel/matra tokens are explicitly declared
/// as vowels (merged with any configured `spelling.vowels`), and fold-local
/// inference is disabled so base consonants are never misclassified as vowels
/// on small folds.
fn codec_script<'a>(
    spelling: &'a script::Spelling,
    codec: codec::Codec,
    rows: &[&Row],
) -> (script::Script, Option<&'a script::Spelling>) {
    match codec {
        codec::Codec::Identity => {
            let infer = spelling.vowels.is_empty().then_some(spelling);
            let sc = infer.map_or_else(|| script::Script::new(spelling), |s| infer_script(s, rows));
            (sc, infer)
        }
        codec::Codec::Ethiopic | codec::Codec::Devanagari => {
            let mut merged = spelling.clone();
            merged.vowels = "";
            let vowels = format!("{}{}", spelling.vowels, codec.vowels());
            (script::Script::with_inferred_vowels(&merged, &vowels), None)
        }
    }
}

/// Run System B through `codec`: encode each query lemma, predict in encoded
/// space, and decode each valid answer back to NFC surface text. Colliding
/// inputs or undecodable predictions return `None`.
fn encode_and_answer_b(
    codec: codec::Codec,
    learned: &BTreeMap<&str, PartModel<'_>>,
    queries: &[Query<'_>],
) -> Vec<Option<String>> {
    if codec == codec::Codec::Identity {
        return answer_b(learned, queries);
    }
    let enc_lemmas: Vec<Option<String>> =
        queries.iter().map(|&(l, _, _)| codec.encode(l)).collect();
    let mut valid_idx = Vec::with_capacity(queries.len());
    let mut valid_queries: Vec<Query> = Vec::with_capacity(queries.len());
    for (idx, (el, &(_, b, r))) in enc_lemmas.iter().zip(queries).enumerate() {
        if let Some(el) = el.as_deref() {
            valid_idx.push(idx);
            valid_queries.push((el, b, r));
        }
    }
    let mut decoded = vec![None; queries.len()];
    for (idx, ans) in valid_idx.into_iter().zip(answer_b(learned, &valid_queries)) {
        if let Some(slot) = decoded.get_mut(idx) {
            *slot = ans.and_then(|s| codec.decode(&nfc(&s)));
        }
    }
    decoded
}

/// The bundle's top-level features, each written as in its canonical string.
fn bundle_atoms(bundle: &Bundle) -> Vec<String> {
    (bundle.tree.iter())
        .map(|n| render(std::slice::from_ref(n)))
        .collect()
}

#[derive(Default)]
pub(super) struct Options {
    pub wiktionary: bool,
    pub combine: bool,
    pub diagnose: bool,
    pub generic: bool,
    pub ranked: bool,
    pub queries: Option<PathBuf>,
}

/// `cargo xtask sig23 <code>`: train on `train` (default
/// `~/.cache/flexion/sigmorphon2023/<code>.trn`), score on `dev` (default
/// `<code>.dev` there), the rows' answers written to `out` if given. With
/// `wiktionary`, also score system W from the Wiktionary cache, and with
/// `combine` system C. With `diagnose`, print grammar anatomy and a class vs
/// build error census for System B. With `generic`, the language's spelling
/// configuration is not read, as for a code that has none. `ranked` adds a
/// separate R column using a selector fitted on out-of-fold B proposals.
pub(super) fn run(
    code: &str,
    train: Option<PathBuf>,
    dev: Option<PathBuf>,
    out: Option<PathBuf>,
    options: Options,
) -> Result<(), String> {
    let Options {
        wiktionary,
        combine,
        diagnose,
        generic,
        ranked,
        queries,
    } = options;
    let predict_only = queries.is_some();
    if predict_only && (dev.is_some() || wiktionary || combine || diagnose || out.is_none()) {
        return Err("--queries requires --out and cannot be used with --dev, --wiktionary, --combine or --diagnose".into());
    }
    if combine && !wiktionary {
        return Err("--combine needs --wiktionary".into());
    }
    if generic && wiktionary {
        return Err(
            "--wiktionary reads the language's configuration, which --generic leaves out".into(),
        );
    }
    let started = Instant::now();
    let (name, lang) = match config(code).filter(|_| !generic) {
        Some(name) => (
            name,
            Some(flexion_configs::by_name(name).ok_or(format!("no language {name}"))?),
        ),
        None => ("generic", None),
    };
    let wiki_lang = wiktionary
        .then(|| {
            lang.as_ref()
                .ok_or_else(|| format!("--wiktionary requires a configured language ({code})"))
        })
        .transpose()?;
    let data = super::home().join(".cache/flexion/sigmorphon2023");
    let train = train.unwrap_or_else(|| data.join(format!("{code}.trn")));
    let dev = queries
        .or(dev)
        .unwrap_or_else(|| data.join(format!("{code}.dev")));
    // Training on the scored file, or writing over an input, is refused.
    let (ti, di) = (identity(&train)?, identity(&dev)?);
    if ti == di {
        return Err(format!(
            "--train {} and {} {} are one file",
            train.display(),
            if predict_only { "--queries" } else { "--dev" },
            dev.display()
        ));
    }
    if let Some(out) = &out
        && (out.try_exists()).map_err(|e| format!("{}: {e}", out.display()))?
    {
        let mut protected = vec![ti, di];
        if let Some(lang) = wiki_lang {
            let p = super::cache(lang);
            if (p.try_exists()).map_err(|e| format!("{}: {e}", p.display()))? {
                protected.push(identity(&p)?);
            }
        }
        if protected.contains(&identity(out)?) {
            return Err(format!("--out {} is an input", out.display()));
        }
    }
    let train = read_rows(&train)?;
    let (inputs, golds): (Vec<Input>, Option<Vec<String>>) = if predict_only {
        (read_queries(&dev)?, None)
    } else {
        let (inputs, golds) = read_rows(&dev)?
            .into_iter()
            .map(|r| ((r.lemma, r.bundle, r.raw), r.form))
            .unzip();
        (inputs, Some(golds))
    };

    // The language's spelling, without case folding: the task scores case
    // exactly, and capitals are letters. Unconfigured languages infer their
    // vowel inventory unsupervised from `.trn` lemmas (Sukhotin's algorithm).
    let mut spelling = lang
        .as_ref()
        .map(|l| l.spelling.clone())
        .unwrap_or_default();
    spelling.case = None;
    // A scored lemma is never a training lemma, as the learner tells lemmas
    // apart (its folds' key), whatever the files are called.
    let base = script::Script::new(&spelling);
    let key = |lemma: &str| lemma_key(base.orthography(), lemma);
    let taught: BTreeSet<_> = train.iter().map(|r| key(&r.lemma)).collect();
    if let Some((lemma, _, _)) = inputs.iter().find(|(l, _, _)| taught.contains(&key(l))) {
        return Err(format!("scored lemma {lemma} is a training lemma"));
    }
    let train_refs: Vec<&Row> = train.iter().collect();

    println!("== {code} ({name}): {} training rows", train.len());

    // Optional lossless script-evidence codec for System B (and B' inside C).
    let codec = codec::Codec::detect(&train);
    let encoded_train = if codec == codec::Codec::Identity {
        Vec::new()
    } else {
        codec.encode_rows(&train)?
    };
    let b_train_refs: Vec<&Row> = if codec == codec::Codec::Identity {
        train_refs.clone()
    } else {
        encoded_train.iter().collect()
    };
    let (b_script, b_infer_spelling) = codec_script(&spelling, codec, &b_train_refs);
    let b_orthography = b_script.orthography();

    // System B: a grammar per part of speech.
    let flush = |log: &mut Vec<String>| log.drain(..).for_each(|line| println!("{line}"));
    let mut log = Vec::new();
    if codec != codec::Codec::Identity {
        log.push(format!("  codec: {codec:?}"));
    }
    let learned_res = learn_all(
        b_orthography,
        b_infer_spelling,
        codec,
        &b_train_refs,
        1,
        ranked,
        &mut log,
    );
    flush(&mut log);
    let mut learned = learned_res?;

    // The answers, from (lemma, bundle) alone.
    let queries: Vec<Query> = (inputs.iter()).map(|(l, b, r)| (&**l, b, &**r)).collect();
    let Some(golds) = golds else {
        let out = out.ok_or("--queries requires --out")?;
        let answers = encode_and_answer_b(codec, &learned, &queries);
        let mut tsv = String::new();
        for ((lemma, _, raw), answer) in queries.iter().zip(answers) {
            tsv.push_str(&format!(
                "{lemma}\t{raw}\t{}\n",
                answer.as_deref().unwrap_or_default()
            ));
        }
        return std::fs::write(&out, tsv).map_err(|e| format!("{}: {e}", out.display()));
    };
    let suffix_rules = edges::CellRules::learn(edges::Edge::Suffix, &train_refs);
    let a: Vec<_> = (inputs.iter())
        .map(|(lemma, bundle, _)| suffix_rules.predict(bundle, lemma))
        .collect();
    let ranked_answers = ranked.then(|| {
        let start = Instant::now();
        let answers = encode_and_answer_b(codec, &learned, &queries);
        let elapsed = start.elapsed();
        for model in learned.values_mut() {
            if let Some(td) = &mut model.transducer {
                td.remove_ranker();
            }
        }
        (answers, elapsed)
    });
    let start = Instant::now();
    let b = encode_and_answer_b(codec, &learned, &queries);
    let b_time = start.elapsed();
    let ranked_answers = ranked_answers.map(|(answers, elapsed)| {
        let score = Tally::of(&answers, &golds);
        println!(
            "  R {} ({:.2}%) | prediction R {elapsed:?}, B {b_time:?}",
            score.right,
            score.percent()
        );
        answers
    });

    // The score, the gold joined by row.
    let (ta, tb) = (Tally::of(&a, &golds), Tally::of(&b, &golds));
    let seen = a.iter().filter(|a| a.is_some()).count();
    let silent = b.iter().filter(|b| b.is_none()).count();
    println!(
        "  rows {} | suffix rules (ours) {} ({:.1}%) | B {} ({:.1}%) | seen {seen} unseen {} | B no answer {silent}",
        tb.rows,
        ta.right,
        ta.percent(),
        tb.right,
        tb.percent(),
        tb.rows - seen,
    );
    // An empty column is no answer.
    fn column(x: &Option<String>) -> &str {
        x.as_deref().unwrap_or("")
    }
    let report = |label: &str, ans: &[Option<String>]| {
        let mut errors: BTreeMap<&str, (usize, &str, &str)> = BTreeMap::new();
        for (((_, _, raw), gold), a) in inputs.iter().zip(&golds).zip(ans) {
            if !right(a.as_deref(), gold) {
                errors.entry(raw).or_insert((0, gold, column(a))).0 += 1;
            }
        }
        let mut top: Vec<_> = errors.into_iter().collect();
        top.sort_by(|x, y| y.1.0.cmp(&x.1.0).then(x.0.cmp(y.0)));
        for (raw, (n, gold, ours)) in top.iter().take(5) {
            println!("  {label} wrong x{n}: {raw}, e.g. gold {gold}, ours \"{ours}\"");
        }
    };
    report("B", &b);
    if diagnose {
        let mut by_part: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for (((_, bundle, _), gold), b) in inputs.iter().zip(&golds).zip(&b) {
            let e = by_part.entry(&bundle.part).or_default();
            e.0 += usize::from(right(b.as_deref(), gold));
            e.1 += 1;
        }
        println!("  B by part (right, rows): {by_part:?}");
        diagnose_b(b_orthography, codec, &learned, &queries, &golds);
    }
    let w_res = wiki_lang
        .map(|lang| {
            let scored = queries.iter().map(|q| q.0);
            wiktionary::run(
                lang,
                super::load(lang)?,
                &train_refs,
                &queries,
                scored,
                &mut log,
            )
        })
        .transpose();
    flush(&mut log);
    let w_mapped = w_res?;
    let w: Option<Vec<Option<String>>> =
        (w_mapped.as_ref()).map(|(w, _)| w.iter().map(|a| a.clone().flatten()).collect());
    if let Some(w_ans) = &w {
        let (tw, low) = (Tally::of(w_ans, &golds), |s: &str| nfc(s).to_lowercase());
        let ws = w_ans.iter().filter(|a| a.is_none()).count();
        let miss = |a: Option<&str>, g: &str| !right(a, g) && a.is_some_and(|s| low(s) == low(g));
        let cm = (w_ans.iter().zip(&golds))
            .filter(|(a, g)| miss(a.as_deref(), g))
            .count();
        let (r, p) = (tw.right, tw.percent());
        println!("  W {r} ({p:.1}%) | W no answer {ws} | case misses {cm}");
        report("W", w_ans);
    }
    let c_res = (w_mapped.filter(|_| combine))
        .zip(wiki_lang)
        .map(|((w, data), lang)| combine::run(lang, data, &train, &queries, &b, &w, &mut log))
        .transpose();
    flush(&mut log);
    let c = c_res?;
    if let Some(c) = &c {
        let tc = Tally::of(c, &golds);
        println!("  C {} ({:.1}%)", tc.right, tc.percent());
        report("C", c);
    }
    if let Some(out) = out {
        // Row is zero-based.
        let named = [("W", &w), ("C", &c), ("R", &ranked_answers)];
        let extra: String = (named.iter().filter(|(_, x)| x.is_some()))
            .map(|(n, _)| format!("\t{n}"))
            .collect();
        let mut tsv = format!("{ANSWER_COLUMNS}{extra}\n");
        let rows = inputs.iter().zip(&golds).zip(&a).zip(&b);
        for (i, ((((_, _, raw), gold), a), b)) in rows.enumerate() {
            let (a, b) = (column(a), column(b));
            let more: String = (named.iter().filter_map(|(_, x)| x.as_ref()))
                .map(|x| format!("\t{}", x.get(i).map_or("", column)))
                .collect();
            tsv.push_str(&format!("{i}\t{raw}\t{gold}\t{a}\t{b}{more}\n"));
        }
        std::fs::write(&out, tsv).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    println!("  in {:.1}s", started.elapsed().as_secs_f64());
    Ok(())
}

/// A row without its form: lemma, bundle and the bundle as written.
type Query<'a> = (&'a str, &'a Bundle, &'a str);

/// Whether a learned sound law is a parameter-free copy harmony law (`x → x`
/// for every tier trigger, with a default after none).
fn is_copy_harmony(l: &flexion_learn::laws::Law) -> bool {
    match &l.change {
        flexion_learn::laws::Change::Harmony { map, .. } => {
            map.iter().any(|&(_, t, _)| t.is_some())
                && map.iter().all(|&(_, t, v)| t.is_none_or(|t| t == v))
        }
        _ => false,
    }
}

/// Promote a cross-POS seeded grammar only when every CV fold qualified and
/// seeded predictions beat the unseeded baseline by at least 3 exact rows.
fn promote_seeded_cv(fold_scores: &[(usize, usize)], expected_folds: usize) -> bool {
    if fold_scores.len() != expected_folds {
        return false;
    }
    let base_ok: usize = fold_scores.iter().map(|(b, _)| *b).sum();
    let seed_ok: usize = fold_scores.iter().map(|(_, s)| *s).sum();
    seed_ok > base_ok.saturating_add(2)
}

/// Precomputed leak-free fold orthographies for 5-fold canonical-key-disjoint CV.
/// Held separately from [`FoldFlatCache`] so cached grammars can borrow
/// `Orthography<'c>` cleanly for the full duration of [`learn_all`].
struct FoldOrthographies<'s> {
    base: flexion::Orthography<'s>,
    /// The spelling each fold's script is inferred with, if any.
    infer: Option<script::Spelling>,
    scripts: Vec<Option<script::Script>>,
}

impl<'s> FoldOrthographies<'s> {
    fn new(
        base: flexion::Orthography<'s>,
        infer_spelling: Option<&script::Spelling>,
        rows: &[&Row],
        div: u64,
    ) -> Self {
        let div = div.max(1);
        let scripts = (0..5u64)
            .map(|fold| {
                infer_spelling.map(|s| infer_script(s, &partition_fold(base, rows, fold, div).1))
            })
            .collect();
        Self {
            base,
            infer: infer_spelling.cloned(),
            scripts,
        }
    }

    fn of(&self, fold: u64) -> flexion::Orthography<'_> {
        usize::try_from(fold)
            .ok()
            .and_then(|i| self.scripts.get(i))
            .and_then(Option::as_ref)
            .map_or(self.base, script::Script::orthography)
    }
}

/// Lazily populated 5-fold canonical-key-disjoint flat-grammar cache shared
/// across copy-harmony CV, stem CV, compound-head CV, self-densification CV,
/// and residual-analogy CV.
struct FoldFlatCache<'c, 's, 'r> {
    orths: &'c FoldOrthographies<'s>,
    /// The corpus, and the same rows by part.
    rows: &'c [&'r Row],
    parts: &'c BTreeMap<&'r str, Vec<&'r Row>>,
    div: u64,
    models: BTreeMap<(u64, &'r str), Option<FlatModel<'c>>>,
    /// Each part's densify CV ([`densify::select`]) under a codec: a function
    /// of the part and the codec, as the CV reads the corpus, orthography and
    /// inferred spelling from the cache itself.
    densified: BTreeMap<&'r str, (codec::Codec, densify::Folds)>,
    #[cfg(test)]
    misses: usize,
}

impl<'c, 's, 'r> FoldFlatCache<'c, 's, 'r> {
    fn new(
        orths: &'c FoldOrthographies<'s>,
        rows: &'c [&'r Row],
        parts: &'c BTreeMap<&'r str, Vec<&'r Row>>,
        div: u64,
    ) -> Self {
        Self {
            orths,
            rows,
            parts,
            div: div.max(1),
            models: BTreeMap::new(),
            densified: BTreeMap::new(),
            #[cfg(test)]
            misses: 0,
        }
    }

    fn orth(&self, fold: u64) -> flexion::Orthography<'c> {
        self.orths.of(fold)
    }

    fn div(&self) -> u64 {
        self.div
    }

    fn ensure(&mut self, fold: u64, part: &'r str) -> Result<(), String> {
        if self.models.contains_key(&(fold, part)) {
            return Ok(());
        }
        let base = self.orths.base;
        let fit: Vec<&Row> = self
            .parts
            .get(part)
            .into_iter()
            .flatten()
            .copied()
            .filter(|r| fold_of(base, &r.lemma, self.div) != fold)
            .collect();
        let model = if fit.is_empty() {
            None
        } else {
            #[cfg(test)]
            {
                self.misses += 1;
            }
            Some(learn_flat(self.orths.of(fold), part, &fit)?)
        };
        self.models.insert((fold, part), model);
        Ok(())
    }

    fn get(&mut self, fold: u64, part: &'r str) -> Result<Option<&FlatModel<'c>>, String> {
        self.ensure(fold, part)?;
        Ok(self.models.get(&(fold, part)).and_then(Option::as_ref))
    }

    fn get_mut(&mut self, fold: u64, part: &'r str) -> Result<Option<&mut FlatModel<'c>>, String> {
        self.ensure(fold, part)?;
        Ok(self.models.get_mut(&(fold, part)).and_then(Option::as_mut))
    }
}

/// The rows of each part of speech.
fn by_part<'r>(rows: &[&'r Row]) -> BTreeMap<&'r str, Vec<&'r Row>> {
    let mut parts: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    for &r in rows {
        parts.entry(r.bundle.part.as_str()).or_default().push(r);
    }
    parts
}

/// The CV inside each fold of a [`FoldFlatCache`]: the fold's fit rows, with
/// fold-local orthographies, split again at five times its divisor. A fold's
/// analogy incumbent and the transducer gate's pipeline for that fold learn
/// on these same rows, so they share one cache per fold ([`Self::caches`]).
struct FoldFits<'r, 'o> {
    rows: Vec<Vec<&'r Row>>,
    parts: Vec<BTreeMap<&'r str, Vec<&'r Row>>>,
    orths: Vec<FoldOrthographies<'o>>,
    div: u64,
}

impl<'r, 'o> FoldFits<'r, 'o> {
    fn of(cache: &FoldFlatCache<'o, '_, 'r>, infer: Option<&script::Spelling>) -> Self {
        let outer = cache.orths;
        let div = cache.div.saturating_mul(5);
        let rows: Vec<Vec<&'r Row>> = (0..5)
            .map(|fold| partition_fold(outer.base, cache.rows, fold, cache.div).1)
            .collect();
        let orths = (0..5)
            .zip(&rows)
            .map(|(fold, fit)| FoldOrthographies::new(outer.of(fold), infer, fit, div))
            .collect();
        Self {
            parts: rows.iter().map(|fit| by_part(fit)).collect(),
            rows,
            orths,
            div,
        }
    }

    fn caches(&self) -> Vec<FoldFlatCache<'_, 'o, 'r>> {
        (self.orths.iter().zip(&self.rows).zip(&self.parts))
            .map(|((orths, rows), parts)| FoldFlatCache::new(orths, rows, parts, self.div))
            .collect()
    }
}

/// Run `f` on a fresh cache of `rows` at `div` and the caches inside its folds.
fn with_caches<'r, 's, T>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    rows: &[&'r Row],
    div: u64,
    f: impl for<'outer> FnOnce(
        &mut FoldFlatCache<'outer, 's, 'r>,
        &mut [FoldFlatCache<'_, 'outer, 'r>],
    ) -> T,
) -> T {
    let parts = by_part(rows);
    let orths = FoldOrthographies::new(orthography, infer, rows, div);
    let mut cache = FoldFlatCache::new(&orths, rows, &parts, div);
    let fits = FoldFits::of(&cache, infer);
    f(&mut cache, &mut fits.caches())
}

/// Predict top-1 forms for `rows` from a flat grammar, querying only each
/// lemma's observed cell indices via `Grammar::table_cells_top1`.
fn predict_flat_rows(
    grammar: &flexion::Grammar<'_, u16, u16, u8>,
    cells: &BTreeMap<String, usize>,
    rows: &[&Row],
) -> Vec<Option<String>> {
    let known = flexion::Known {
        forms: &[],
        inherent: &[],
        full: true,
    };
    let mut by_lemma: BTreeMap<&str, Vec<(usize, usize)>> = BTreeMap::new();
    for (idx, r) in rows.iter().enumerate() {
        if let Some(&at) = cells.get(&r.bundle.canonical) {
            by_lemma
                .entry(r.lemma.as_str())
                .or_default()
                .push((idx, at));
        }
    }
    let mut out = vec![None; rows.len()];
    for (lemma, items) in by_lemma {
        let mut req: Vec<usize> = items.iter().map(|&(_, at)| at).collect();
        req.sort_unstable();
        req.dedup();
        let forms = grammar.table_cells_top1(lemma, &req, &known);
        for (idx, at) in items {
            if let Ok(pos) = req.binary_search(&at)
                && let Some(slot) = out.get_mut(idx)
            {
                *slot = forms.get(pos).cloned().flatten();
            }
        }
    }
    out
}

fn is_shared_law(law: &flexion_learn::laws::Law) -> bool {
    law.breaks == 0
        && law.words >= 5
        && matches!(law.change, flexion_learn::laws::Change::Tier { .. })
}

/// Pre-transducer stages of System B: learn one grammar per part of speech and
/// run copy-harmony, stem CV, compound-head CV, aligned-edge trials (including
/// `beats_head`), self-densification, and residual analogy via strict 5-fold
/// canonical-key-disjoint `.trn` cross-validation over `flat_cache`'s corpus.
/// Its divisor is 1 at top level and 5 inside `--combine` or outer transducer
/// CV folds, where reusing 1 would leave inner fold 0 empty. `inner` holds the
/// caches inside its folds ([`FoldFits`]); `analogy_parts` limits the analogy
/// gate, the last stage, to the parts whose models will be read.
fn learn_pre_transducer<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer_spelling: Option<&script::Spelling>,
    codec: codec::Codec,
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
    inner: &mut [FoldFlatCache<'_, '_, 'r>],
    analogy_parts: Option<&[&str]>,
    log: &mut Vec<String>,
) -> Result<BTreeMap<&'r str, PartModel<'s>>, String> {
    let div = flat_cache.div();
    let (rows, parts) = (flat_cache.rows, flat_cache.parts);
    let mut learned: BTreeMap<&str, PartModel<'s>> = parts
        .iter()
        .map(|(&part, part_rows)| {
            let model = learn_part(
                orthography,
                infer_spelling,
                part,
                part_rows,
                div,
                || learn_flat(orthography, part, part_rows),
                log,
            )?;
            Ok((part, model))
        })
        .collect::<Result<_, String>>()?;
    let collect_laws = |pred: fn(&flexion_learn::laws::Law) -> bool| -> BTreeMap<&str, Vec<_>> {
        learned
            .iter()
            .map(|(&p, l)| {
                (
                    p,
                    l.flat
                        .laws
                        .iter()
                        .filter(|law| pred(law))
                        .cloned()
                        .collect(),
                )
            })
            .collect()
    };
    let harmony_by_part = collect_laws(is_copy_harmony);
    let donors = collect_laws(is_shared_law);
    let mut edge_trials = edges::Trials::default();
    if learned.len() >= 2 {
        for (&part, part_rows) in parts {
            let Some(cur) = learned.get(part) else {
                continue;
            };
            if matches!(cur.mode, Mode::Factored { .. }) || part_rows.len() < 200 {
                continue;
            }
            let sibling_harmony: Vec<_> = harmony_by_part
                .iter()
                .filter(|&(&other, _)| other != part)
                .flat_map(|(_, ls)| ls.iter().cloned())
                .collect();
            if sibling_harmony.is_empty() {
                continue;
            }
            let seeded = learn_flat_with_harmony(orthography, part, part_rows, &sibling_harmony)?;
            if seeded.laws == cur.flat.laws {
                continue;
            }
            let mut fold_scores = Vec::with_capacity(5);
            for fold in 0..5u64 {
                let (held, fit) = partition_fold(orthography, part_rows, fold, div);
                if held.len() < 20 || fit.len() < 100 {
                    break;
                }
                let fold_orth = flat_cache.orth(fold);
                let fold_seeds = fold_donor_laws(flat_cache, fold, part, parts, is_copy_harmony)?;
                let b_ans = match flat_cache.get(fold, part)? {
                    Some(base) => predict_flat_rows(&base.grammar, &base.cells, &held),
                    None => vec![None; held.len()],
                };
                let b_ok = count_right(&b_ans, &held);
                let (s_ans, s_ok) = if fold_seeds.is_empty() {
                    (b_ans, b_ok)
                } else {
                    let seed_fit = learn_flat_with_harmony(fold_orth, part, &fit, &fold_seeds)?;
                    let ans = predict_flat_rows(&seed_fit.grammar, &seed_fit.cells, &held);
                    let ok = count_right(&ans, &held);
                    (ans, ok)
                };
                edge_trials.score(part, &s_ans, &s_ans, &fit, &held);
                fold_scores.push((b_ok, s_ok));
            }
            if promote_seeded_cv(&fold_scores, 5)
                && let Some(slot) = learned.get_mut(part)
                && let Mode::Flat { origin, .. } = &mut slot.mode
            {
                slot.flat = seeded;
                *origin = FlatOrigin::CopySeeded;
            } else {
                edge_trials.exclude(part);
            }
        }
    }
    for (&part, part_rows) in parts {
        // Retain the existing copy-harmony policy on parts where it won.
        let copy_seeded = matches!(
            learned.get(part).map(|m| &m.mode),
            Some(Mode::Flat {
                origin: FlatOrigin::CopySeeded,
                ..
            })
        );
        if copy_seeded || part_rows.len() < 200 {
            continue;
        }
        let mut active_modes = BTreeSet::from([StemMode::Harmony, StemMode::Local]);
        if parts.len() >= 2 {
            active_modes.insert(StemMode::Shared);
        }
        let evaluated_modes = active_modes.clone();
        let mut scores = BTreeMap::<_, Vec<_>>::new();
        for fold in 0..5u64 {
            if active_modes.is_empty() && parts.len() == 1 && !edge_trials.any_positive_on(part) {
                break;
            }
            let (held, fit) = partition_fold(orthography, part_rows, fold, div);
            if held.len() < 20 || fit.len() < 100 {
                break;
            }
            let orth = flat_cache.orth(fold);
            let fold_base = learn_part(
                orth,
                infer_spelling,
                part,
                &fit,
                div.saturating_mul(5),
                || match flat_cache.get(fold, part)? {
                    Some(m) => Ok(m.clone()),
                    None => learn_flat(orth, part, &fit),
                },
                log,
            )?;
            let fold_seeds: BTreeSet<_> = if active_modes.contains(&StemMode::Shared)
                && matches!(fold_base.factored(), Some(FactoredRealizer::StemGrammar(_)))
            {
                fold_donor_laws(flat_cache, fold, part, parts, is_shared_law)?
                    .into_iter()
                    .map(|l| l.change)
                    .collect()
            } else {
                BTreeSet::new()
            };
            let fold_candidates =
                stem_candidates(orth, part, &fit, &fold_base, &fold_seeds, &active_modes)?;
            let base_answers = answer_iter(
                held.iter()
                    .map(|r| (part, Some(&fold_base), r.lemma.as_str(), &r.bundle)),
            );
            let before = count_right(&base_answers, &held);
            let base_flat_answers = (!matches!(
                fold_base.mode,
                Mode::Flat {
                    fallback: None,
                    overlay: None,
                    ..
                }
            ))
            .then(|| predict_flat_rows(&fold_base.flat.grammar, &fold_base.flat.cells, &held));
            // The fold's own flat grammar, as `heads::select` scores against.
            let fold_flat_only = fold_flat_answers(flat_cache, fold, part, &held, &fold_base)?;
            let edge_flat_answers = fold_flat_only
                .as_deref()
                .or(base_flat_answers.as_deref())
                .unwrap_or(&base_answers);
            edge_trials.score(part, &base_answers, edge_flat_answers, &fit, &held);
            let base_flat_slice = base_flat_answers.as_deref().unwrap_or(&base_answers);
            let mut dropped = Vec::new();
            for mode in &active_modes {
                let count = if let Some(grammar) = fold_candidates.get(mode) {
                    let primary = *mode != StemMode::Shared
                        || matches!(fold_base.mode, Mode::Factored { .. });
                    score_stem_candidate(
                        part,
                        grammar,
                        primary,
                        &fold_base.flat,
                        base_flat_slice,
                        &held,
                    )
                } else if *mode == StemMode::Shared {
                    before
                } else {
                    dropped.push(*mode);
                    continue;
                };
                scores
                    .entry(*mode)
                    .or_default()
                    .push((before, count, held.len()));
            }
            for mode in dropped {
                active_modes.remove(&mode);
            }
        }
        let mut best: Option<(i64, StemMode)> = None;
        for mode in &evaluated_modes {
            let folds = scores.remove(mode).unwrap_or_default();
            if folds.is_empty() {
                continue;
            }
            let pairs: Vec<_> = folds.iter().map(|&(b, c, _)| (b, c)).collect();
            let gain: i64 = pairs.iter().map(|&(b, c)| c as i64 - b as i64).sum();
            log.push(format!(
                "  {part}: stem CV {mode:?} {folds:?} (base, candidate, rows)"
            ));
            if promote_seeded_cv(&pairs, 5) && best.is_none_or(|(n, _)| gain > n) {
                best = Some((gain, *mode));
            }
        }
        if let Some((gain, mode)) = best
            && let Some(base) = learned.get_mut(part)
        {
            let seeds: BTreeSet<_> = if mode == StemMode::Shared {
                donors
                    .iter()
                    .filter(|&(&p, _)| p != part)
                    .flat_map(|(_, ls)| ls.iter().map(|l| l.change.clone()))
                    .collect()
            } else {
                BTreeSet::new()
            };
            let only = BTreeSet::from([mode]);
            if let Some(candidate) =
                stem_candidates(orthography, part, part_rows, base, &seeds, &only)?.remove(&mode)
            {
                log.push(format!(
                    "  {part}: stem CV accepted {mode:?} (+{gain} rows)"
                ));
                let realizer = FactoredRealizer::StemGrammar(Box::new(candidate));
                match &mut base.mode {
                    Mode::Flat { .. } if mode != StemMode::Shared => {
                        base.mode = Mode::Factored {
                            primary: realizer,
                            origin: FactoredOrigin::Stem(mode),
                            fit80: false,
                            aligned: None,
                        };
                    }
                    Mode::Flat { fallback, .. } => {
                        *fallback = Some(realizer);
                    }
                    Mode::Factored {
                        primary, origin, ..
                    } => {
                        *primary = realizer;
                        *origin = FactoredOrigin::Stem(mode);
                    }
                }
                edge_trials.exclude(part);
            }
        }
    }
    heads::select(orthography, rows, flat_cache, &mut learned, log)?;
    if let Some(edge) = edge_trials.winner() {
        for (&part, model) in &mut learned {
            let head_gain = match model.mode {
                Mode::Flat {
                    origin: FlatOrigin::Heads(_, gain),
                    ..
                } => Some(gain),
                _ => None,
            };
            if edge_trials.beats_head(edge, part, head_gain)
                && let Some(rs) = parts.get(part)
            {
                log.push(format!("  {part}: aligned {edge:?}"));
                let rules = edges::CellRules::learn(edge, rs);
                match &mut model.mode {
                    Mode::Flat { overlay, .. } => *overlay = Some(Overlay::Aligned(rules)),
                    Mode::Factored { aligned, .. } => *aligned = Some(rules),
                }
            }
        }
    }
    densify::select(
        orthography,
        infer_spelling,
        codec,
        flat_cache,
        &mut learned,
        log,
    )?;
    analogy::select(
        orthography,
        infer_spelling,
        codec,
        flat_cache,
        inner,
        &mut learned,
        analogy_parts,
        log,
    )?;
    Ok(learned)
}

/// [`learn_pre_transducer`] on fresh caches of `rows` at `div`.
#[cfg(test)]
fn learn_pre_transducer_on<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    codec: codec::Codec,
    rows: &[&'r Row],
    div: u64,
    log: &mut Vec<String>,
) -> Result<BTreeMap<&'r str, PartModel<'s>>, String> {
    with_caches(orthography, infer, rows, div, |cache, inner| {
        learn_pre_transducer(orthography, infer, codec, cache, inner, None, log)
    })
}

/// System B: run [`learn_pre_transducer`] followed by outer-CV-gated
/// bidirectional character-action transducer selection.
fn learn_all<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer_spelling: Option<&script::Spelling>,
    codec: codec::Codec,
    rows: &[&'r Row],
    fold_div: u64,
    ranked: bool,
    log: &mut Vec<String>,
) -> Result<BTreeMap<&'r str, PartModel<'s>>, String> {
    with_caches(
        orthography,
        infer_spelling,
        rows,
        fold_div,
        |cache, inner| {
            let mut learned =
                learn_pre_transducer(orthography, infer_spelling, codec, cache, inner, None, log)?;
            transducer::select(
                orthography,
                infer_spelling,
                codec,
                cache,
                inner,
                &mut learned,
                ranked,
                log,
            )?;
            Ok(learned)
        },
    )
}

fn fold_donor_laws<'r>(
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
    fold: u64,
    recipient: &str,
    parts: &BTreeMap<&'r str, Vec<&'r Row>>,
    pred: impl Fn(&flexion_learn::laws::Law) -> bool,
) -> Result<Vec<flexion_learn::laws::Law>, String> {
    let mut out = Vec::new();
    for &other in parts.keys().filter(|&&p| p != recipient) {
        if let Some(donor) = flat_cache.get(fold, other)? {
            out.extend(donor.laws.iter().filter(|l| pred(l)).cloned());
        }
    }
    Ok(out)
}

/// Pure flat-grammar answers on `held` from `flat_cache` for `(fold, part)`
/// when `fold_base` carries an 80%-fit flat fallback (matching the full-fold
/// baseline scored by `heads::select`). Returns `None` when the fold model
/// already carries the full-fold flat grammar.
fn fold_flat_answers<'c, 's, 'r>(
    flat_cache: &mut FoldFlatCache<'c, 's, 'r>,
    fold: u64,
    part: &'r str,
    held: &[&Row],
    fold_base: &PartModel<'_>,
) -> Result<Option<Vec<Option<String>>>, String> {
    if !matches!(fold_base.mode, Mode::Factored { fit80: true, .. }) {
        return Ok(None);
    }
    Ok(Some(match flat_cache.get(fold, part)? {
        Some(flat) => predict_flat_rows(&flat.grammar, &flat.cells, held),
        None => vec![None; held.len()],
    }))
}

/// Score a counterfactual [`StemGrammar`] replacement purely against `held`
/// without mutating or cloning the base model.
fn score_stem_candidate(
    part: &str,
    sg: &StemGrammar<'_>,
    primary: bool,
    flat: &FlatModel<'_>,
    flat_answers: &[Option<String>],
    held: &[&Row],
) -> usize {
    let known = flexion::Known {
        full: true,
        ..Default::default()
    };
    let mut cache = TableCache::new();
    held.iter()
        .zip(flat_answers)
        .filter(|(r, fa)| {
            let ans = if !primary && flat.cells.contains_key(&r.bundle.canonical) {
                (*fa).clone()
            } else {
                predict_stem(part, &r.lemma, &r.bundle, sg, &known, &mut cache)
                    .or_else(|| primary.then(|| (*fa).clone()).flatten())
            };
            row_right(ans.as_deref(), r)
        })
        .count()
}

/// How many of `held` a flat grammar alone answers right.
fn flat_right(flat: &FlatModel<'_>, held: &[&Row]) -> usize {
    count_right(&predict_flat_rows(&flat.grammar, &flat.cells, held), held)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum StemMode {
    Harmony,
    Local,
    Shared,
}

fn stem_candidates<'s>(
    orthography: flexion::Orthography<'s>,
    part: &str,
    rows: &[&Row],
    base: &PartModel<'s>,
    seeds: &BTreeSet<flexion_learn::laws::Change>,
    modes: &BTreeSet<StemMode>,
) -> Result<BTreeMap<StemMode, StemGrammar<'s>>, String> {
    use flexion_learn::{factor, laws::Change};
    if rows.len() < 200 {
        return Ok(BTreeMap::new());
    }
    let samples = to_samples(rows);
    let cells = single_word_cell_count(rows);
    let mut result = BTreeMap::new();
    let harmony: Vec<_> = base
        .flat
        .laws
        .iter()
        .filter(|l| matches!(l.change, Change::Harmony { .. }))
        .map(|l| l.change.clone())
        .collect();
    if modes.contains(&StemMode::Harmony)
        && !harmony.is_empty()
        && let Some(decomp) = factor::decompose_stems_with_harmony(&samples, &harmony)
        && let Some(sg) = StemGrammar::from_decomposition(orthography, part, decomp, cells)?
    {
        result.insert(StemMode::Harmony, sg);
    }
    if modes.contains(&StemMode::Local)
        && let Some(decomp) = factor::decompose_stems(&samples)
    {
        let changes = decomp.post_laws(&samples);
        if !changes.is_empty()
            && let Some(mut sg) = StemGrammar::from_decomposition(orthography, part, decomp, cells)?
            && sg.endings.set_laws(&changes)
        {
            result.insert(StemMode::Local, sg);
        }
    }
    if modes.contains(&StemMode::Shared)
        && !seeds.is_empty()
        && let Some(FactoredRealizer::StemGrammar(sg)) = base.factored()
    {
        let mut sg = (**sg).clone();
        let changes: Vec<_> = seeds.iter().cloned().collect();
        if sg.endings.set_laws(&changes) {
            result.insert(StemMode::Shared, sg);
        }
    }
    Ok(result)
}

type TableCache<'a> = BTreeMap<(&'a str, &'a str), Vec<Option<String>>>;

fn table_cell<'a>(
    grammar: &flexion::Grammar<'_, u16, u16, u8>,
    part: &'a str,
    lemma: &'a str,
    at: usize,
    known: &flexion::Known<'_>,
    cache: &mut TableCache<'a>,
) -> Option<String> {
    let table = cache.entry((part, lemma)).or_insert_with(|| {
        let cells = grammar.table(lemma, known);
        #[cfg(feature = "research")]
        study::table(cells.get(at));
        cells
            .into_iter()
            .map(|c| c.first().map(|c| c.form.clone()))
            .collect()
    });
    table.get(at).cloned().flatten()
}

fn predict_stem<'a>(
    part: &'a str,
    lemma: &'a str,
    bundle: &Bundle,
    sg: &StemGrammar<'_>,
    known: &flexion::Known<'_>,
    stem_tables: &mut TableCache<'a>,
) -> Option<String> {
    let (ctx, ev) = sg.endings.split(&bundle_atoms(bundle))?;
    let &at = sg.cells.get(&ctx)?;
    #[cfg(feature = "research")]
    study::stem();
    let stem = table_cell(&sg.grammar, part, lemma, at, known, stem_tables)?;
    sg.endings.combine(&ctx, &ev, &stem)
}

fn predict_factored<'a>(
    part: &'a str,
    lemma: &'a str,
    bundle: &Bundle,
    f: &FactoredRealizer<'_>,
    known: &flexion::Known<'_>,
    stem_tables: &mut TableCache<'a>,
) -> Option<String> {
    match f {
        FactoredRealizer::Direct(d) => d.predict(lemma, &bundle_atoms(bundle)),
        FactoredRealizer::StemGrammar(sg) => {
            predict_stem(part, lemma, bundle, sg, known, stem_tables)
        }
    }
}

fn answer_iter<'a, 's: 'a>(
    items: impl IntoIterator<Item = (&'a str, Option<&'a PartModel<'s>>, &'a str, &'a Bundle)>,
) -> Vec<Option<String>> {
    let known = flexion::Known {
        full: true,
        ..Default::default()
    };
    let (mut tables, mut stem_tables) = (TableCache::new(), TableCache::new());
    items
        .into_iter()
        .map(|(part, model, lemma, bundle)| {
            let model = model?;
            #[cfg(feature = "research")]
            study::route(&model.mode);
            let incumbent = match &model.mode {
                Mode::Flat {
                    fallback, overlay, ..
                } => {
                    if let Some(form) = overlay.as_ref().and_then(|o| match o {
                        Overlay::Aligned(e) => e.predict(bundle, lemma),
                        Overlay::Analogy(a) => a.predict(bundle, lemma),
                    }) {
                        Some(form)
                    } else if let Some(&at) = model.flat.cells.get(&bundle.canonical) {
                        table_cell(&model.flat.grammar, part, lemma, at, &known, &mut tables)
                    } else {
                        #[cfg(feature = "research")]
                        study::fallback();
                        fallback.as_ref().and_then(|f| {
                            predict_factored(part, lemma, bundle, f, &known, &mut stem_tables)
                        })
                    }
                }
                Mode::Factored {
                    primary, aligned, ..
                } => {
                    if let Some(form) = aligned.as_ref().and_then(|e| e.predict(bundle, lemma)) {
                        Some(form)
                    } else if let Some(ans) =
                        predict_factored(part, lemma, bundle, primary, &known, &mut stem_tables)
                    {
                        Some(ans)
                    } else {
                        #[cfg(feature = "research")]
                        study::fallback();
                        model.flat.cells.get(&bundle.canonical).and_then(|&at| {
                            table_cell(&model.flat.grammar, part, lemma, at, &known, &mut tables)
                        })
                    }
                }
            };
            #[cfg(feature = "research")]
            study::incumbent(incumbent.as_deref());
            match &model.transducer {
                Some(td) => td.predict(bundle, lemma, incumbent.as_deref()),
                None => incumbent,
            }
        })
        .collect()
}

/// System B's answers, from (lemma, bundle) alone.
fn answer_b(learned: &BTreeMap<&str, PartModel<'_>>, inputs: &[Query<'_>]) -> Vec<Option<String>> {
    answer_iter(
        inputs
            .iter()
            .map(|&(l, b, _)| (b.part.as_str(), learned.get(b.part.as_str()), l, b)),
    )
}

fn flat_summary(part: &str, rows: &[&Row], flat: &FlatModel<'_>) -> String {
    let lexemes = rows
        .iter()
        .map(|r| r.lemma.as_str())
        .collect::<BTreeSet<_>>()
        .len();
    match flat
        .grammar
        .lemma_cell
        .and_then(|lc| flat.cells.iter().find(|(_, i)| **i == lc))
    {
        Some((name, _)) => format!(
            "  {part}: {lexemes} lexemes, {} cells, lemma cell {name}",
            flat.cells.len()
        ),
        None => format!(
            "  {part}: {lexemes} lexemes, {} cells, lemma cell LEMMA (synthetic)",
            flat.cells.len().saturating_add(1)
        ),
    }
}

enum FactoredChoice<'s> {
    Flat(Option<FactoredRealizer<'s>>),
    Primary(FactoredRealizer<'s>, Option<Box<FlatModel<'s>>>),
}

fn learn_part<'s>(
    orthography: flexion::Orthography<'s>,
    infer_spelling: Option<&script::Spelling>,
    part: &str,
    rows: &[&Row],
    holdout_div: u64,
    full_flat: impl FnOnce() -> Result<FlatModel<'s>, String>,
    log: &mut Vec<String>,
) -> Result<PartModel<'s>, String> {
    let (choice, factored_gate) =
        select_factored(orthography, infer_spelling, part, rows, holdout_div)?;
    let (flat, mode) = match choice {
        FactoredChoice::Primary(primary, Some(flat)) if flat.cells.len() > 1000 => {
            let lexemes = rows
                .iter()
                .map(|r| r.lemma.as_str())
                .collect::<BTreeSet<_>>()
                .len();
            let all_cells = rows
                .iter()
                .map(|r| r.bundle.canonical.as_str())
                .collect::<BTreeSet<_>>()
                .len();
            log.push(format!(
                "  {part}: {lexemes} lexemes, {all_cells} cells (factored primary; flat fallback 80%-fit {} cells)",
                flat.cells.len()
            ));
            (
                *flat,
                Mode::Factored {
                    primary,
                    origin: FactoredOrigin::Selected,
                    fit80: true,
                    aligned: None,
                },
            )
        }
        other => {
            let flat = full_flat()?;
            log.push(flat_summary(part, rows, &flat));
            let mode = match other {
                FactoredChoice::Primary(primary, _) => Mode::Factored {
                    primary,
                    origin: FactoredOrigin::Selected,
                    fit80: false,
                    aligned: None,
                },
                FactoredChoice::Flat(fallback) => Mode::Flat {
                    origin: FlatOrigin::Plain,
                    fallback,
                    overlay: None,
                },
            };
            (flat, mode)
        }
    };
    Ok(PartModel {
        flat,
        mode,
        transducer: None,
        factored_gate,
    })
}

fn to_samples<'a>(rs: &[&'a Row]) -> Vec<flexion_learn::factor::Sample<'a>> {
    rs.iter()
        .filter(|r| !r.unencodable)
        .map(|r| flexion_learn::factor::Sample {
            lemma: &r.lemma,
            atoms: bundle_atoms(&r.bundle),
            form: &r.form,
        })
        .collect()
}
fn single_word_cell_count(rs: &[&Row]) -> usize {
    rs.iter()
        .filter(|r| !r.unencodable && !r.form.contains(' '))
        .map(|r| r.bundle.canonical.as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

fn fit_factored_kind<'s>(
    orthography: flexion::Orthography<'s>,
    part: &str,
    template: &FactoredRealizer<'_>,
    rows: &[&Row],
) -> Result<Option<FactoredRealizer<'s>>, String> {
    use flexion_learn::factor::{Factored, PrefixSlots, StemEnding};
    let samples = to_samples(rows);
    let cell_count = single_word_cell_count(rows);
    Ok(match template {
        FactoredRealizer::Direct(Factored::PrefixSlots(_)) => PrefixSlots::learn(&samples)
            .map(|p| FactoredRealizer::Direct(Factored::PrefixSlots(Box::new(p)))),
        FactoredRealizer::Direct(Factored::StemEnding(_)) => {
            StemEnding::learn(&samples).map(|s| FactoredRealizer::Direct(Factored::StemEnding(s)))
        }
        FactoredRealizer::StemGrammar(_) => flexion_learn::factor::decompose_stems(&samples)
            .and_then(|d| {
                StemGrammar::from_decomposition(orthography, part, d, cell_count).transpose()
            })
            .transpose()?
            .map(|sg| FactoredRealizer::StemGrammar(Box::new(sg))),
    })
}

/// Select a compositional feature-factored realizer strictly on a 20%
/// canonical-key-disjoint `.trn` holdout (never reads `.dev` or `.tst`),
/// deriving fold-local vowels from `fit` alone when vowels are inferred. Each
/// candidate is scored standalone (conservatively, without flat fallback)
/// against `B'` on the exact same held-out rows.
fn select_factored<'s>(
    orthography: flexion::Orthography<'s>,
    infer_spelling: Option<&script::Spelling>,
    part: &str,
    rows: &[&Row],
    holdout_div: u64,
) -> Result<(FactoredChoice<'s>, Option<String>), String> {
    use flexion_learn::factor::Factored;
    if rows.len() < 200 {
        return Ok((FactoredChoice::Flat(None), None));
    }
    let (held, fit) = partition_fold(orthography, rows, 0, holdout_div);
    if held.len() < 30 || fit.len() < 100 {
        return Ok((FactoredChoice::Flat(None), None));
    }
    let fit_script = infer_spelling.map(|s| infer_script(s, &fit));
    let same_orth = fit_script
        .as_ref()
        .is_none_or(|s| s.orthography() == orthography);
    let fit_orth = fit_script
        .as_ref()
        .map_or(orthography, script::Script::orthography);
    let fit_samples = to_samples(&fit);
    let mut cands: Vec<FactoredRealizer<'_>> = Factored::candidates(&fit_samples)
        .into_iter()
        .map(FactoredRealizer::Direct)
        .collect();
    let fit_cell_count = single_word_cell_count(&fit);
    if let Some(decomp) = flexion_learn::factor::decompose_stems(&fit_samples)
        && let Some(sg) = StemGrammar::from_decomposition(fit_orth, part, decomp, fit_cell_count)?
    {
        cands.push(FactoredRealizer::StemGrammar(Box::new(sg)));
    }
    if cands.is_empty() {
        return Ok((FactoredChoice::Flat(None), None));
    }

    // Score flat grammar `B'` on the exact same 20% `.trn` holdout. When the
    // fold-local orthography equals `orthography`, fit with `'s` so the
    // 80%-fit model can be reused on >1,000-cell tables without refitting.
    let (b_ok, fit_flat) = if same_orth {
        let model = learn_flat(orthography, part, &fit)?;
        (flat_right(&model, &held), Some(Box::new(model)))
    } else {
        let model = learn_flat(fit_orth, part, &fit)?;
        (flat_right(&model, &held), None)
    };

    let known = flexion::Known {
        full: true,
        ..Default::default()
    };
    let mut gate_parts = vec![format!("B'={b_ok}/{}", held.len())];
    let mut best: Option<(usize, usize)> = None;
    for (idx, cand) in cands.iter().enumerate() {
        let mut stem_tables = TableCache::new();
        let ok = held
            .iter()
            .filter(|r| {
                let pred =
                    predict_factored(part, &r.lemma, &r.bundle, cand, &known, &mut stem_tables);
                row_right(pred.as_deref(), r)
            })
            .count();
        gate_parts.push(format!("{}={ok}/{}", cand.summary(), held.len()));
        if best.is_none_or(|(_, bok)| ok > bok) {
            best = Some((idx, ok));
        }
    }
    let gate_note = Some(gate_parts.join(" | "));
    let Some((winner_idx, best_ok)) = best else {
        return Ok((FactoredChoice::Flat(None), gate_note));
    };
    // Require >= +0.5 pp and at least +3 exact held-out rows to promote to primary.
    let primary = best_ok > b_ok.saturating_add(2)
        && (best_ok as u64).saturating_mul(200)
            >= (b_ok as u64)
                .saturating_mul(200)
                .saturating_add(held.len() as u64);
    let fallback_ok = (best_ok as u64).saturating_mul(2) >= held.len() as u64;
    if !primary && !fallback_ok {
        return Ok((FactoredChoice::Flat(None), gate_note));
    }
    let full = match cands.get(winner_idx) {
        Some(template) => fit_factored_kind(orthography, part, template, rows)?,
        None => None,
    };
    let choice = match (full, primary) {
        (Some(realizer), true) => FactoredChoice::Primary(realizer, fit_flat),
        (other, _) => FactoredChoice::Flat(other),
    };
    Ok((choice, gate_note))
}

fn learn_flat<'s>(
    orthography: flexion::Orthography<'s>,
    part: &str,
    rows: &[&Row],
) -> Result<FlatModel<'s>, String> {
    learn_flat_with_harmony(orthography, part, rows, &[])
}

fn learn_flat_with_harmony<'s>(
    orthography: flexion::Orthography<'s>,
    part: &str,
    rows: &[&Row],
    seed_harmony: &[flexion_learn::laws::Law],
) -> Result<FlatModel<'s>, String> {
    // The cells: the distinct trees, sorted.
    let mut trees: BTreeMap<&str, &[Node]> = BTreeMap::new();
    for r in rows.iter().filter(|r| !r.unencodable) {
        trees.entry(&r.bundle.canonical).or_insert(&r.bundle.tree);
    }
    let cells: BTreeMap<String, usize> = (trees.keys().enumerate())
        .map(|(i, k)| ((*k).to_string(), i))
        .collect();
    // The partial tables by lemma, lemmas in order of first appearance.
    let mut order: Vec<&str> = Vec::new();
    let mut tables: BTreeMap<&str, Vec<Vec<String>>> = BTreeMap::new();
    for r in rows.iter().filter(|r| !r.unencodable) {
        let table = tables.entry(&r.lemma).or_insert_with(|| {
            order.push(&r.lemma);
            vec![Vec::new(); trees.len()]
        });
        if let Some(slot) = cells
            .get(&r.bundle.canonical)
            .and_then(|&c| table.get_mut(c))
            && !slot.contains(&r.form)
        {
            slot.push(r.form.clone());
        }
    }
    // The lemma cell: the cell whose form is the lemma, compared by key (a
    // form may write marks its lemma leaves off: `γρῡ́ψ`, `γρύψ`), in the
    // most tables, if in more than half of those that have it; else a cell
    // of its own.
    let key = |w: &str| orthography.key(&orthography.read(w).letters);
    let mut best: Option<(usize, usize)> = None;
    for c in 0..trees.len() {
        let slots =
            (tables.iter()).filter_map(|(l, t)| Some((l, t.get(c).filter(|s| !s.is_empty())?)));
        let (has, equal) = slots.fold((0, 0), |(has, equal), (l, s)| {
            let any = s.iter().any(|f| key(f) == key(l));
            (has + 1, equal + usize::from(any))
        });
        if equal * 2 > has && best.is_none_or(|(_, n)| equal > n) {
            best = Some((c, equal));
        }
    }
    let mut names: Vec<String> = cells.keys().cloned().collect();
    let mut feats: Vec<Vec<(String, String)>> = trees.values().map(|t| features(t)).collect();
    let lemma_cell = match best {
        Some((c, _)) => c,
        None => {
            names.push("LEMMA".into());
            feats.push(vec![("/Part".into(), "LEMMA".into())]);
            trees.len()
        }
    };
    // Every table holds its lemma in the lemma cell, where it has no form
    // there.
    for (lemma, t) in &mut tables {
        t.resize(names.len(), Vec::new());
        if let Some(slot) = t.get_mut(lemma_cell)
            && slot.is_empty()
        {
            slot.push((*lemma).to_string());
        }
    }
    // The coordinates: per dimension key, a value's place; the part of
    // speech first.
    let mut dims: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (d, v) in feats.iter().flatten() {
        dims.entry(d).or_default().insert(v);
    }
    let mut keys: Vec<&str> = dims.keys().copied().collect();
    keys.sort_by_key(|k| (*k != "/Part", *k));
    let coordinates = (feats.iter())
        .map(|fs| {
            (keys.iter())
                .map(|k| {
                    // A cell without the dimension is at `u16::MAX`.
                    let Some((_, v)) = fs.iter().find(|(d, _)| d == k) else {
                        return Ok(u16::MAX);
                    };
                    let place = dims.get(k).and_then(|vs| vs.iter().position(|x| x == v));
                    place
                        .and_then(|p| u16::try_from(p).ok())
                        .ok_or(format!("{part}: no place for {k} {v}"))
                })
                .collect::<Result<Vec<u16>, String>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let entries: Vec<Entry> = (order.iter().enumerate())
        .map(|(i, &lemma)| {
            Ok(Entry {
                lemma: lemma.to_string(),
                full: lemma.to_string(),
                key: key(lemma),
                cells: (tables.remove(lemma)).ok_or(format!("{part}: no table for {lemma}"))?,
                order: i,
                ..Entry::default()
            })
        })
        .collect::<Result<_, String>>()?;
    let shape = learn::Shape {
        cells: names.len(),
        lemma_cell: Some(lemma_cell),
        capitalized: false,
        inherent: Vec::new(),
        coordinates,
        max_words: None,
        names,
        marks: None,
        part: part.to_string(),
        parts: Vec::new(),
        closed: false,
        stated_length: "",
        relatives: Vec::new(),
    };
    #[allow(clippy::disallowed_methods)] // SIGMORPHON's own train file, not Wiktionary
    let out = learn::learn_with_harmony(
        orthography,
        &shape,
        &entries,
        choose::Settings::default(),
        seed_harmony,
    )?;
    Ok(FlatModel {
        cells,
        grammar: out.grammar,
        laws: out.laws,
    })
}

fn diagnose_b(
    orthography: flexion::Orthography<'_>,
    codec: codec::Codec,
    learned: &BTreeMap<&str, PartModel<'_>>,
    inputs: &[Query<'_>],
    golds: &[String],
) {
    use flexion_learn::measure::unmarked;
    for (part, l) in learned {
        let g = &l.flat.grammar;
        let prefixes: Vec<&str> = g
            .prefixes
            .as_ref()
            .map(|p| p.prefixes.iter().map(|x| x.letters.as_ref()).collect())
            .unwrap_or_default();
        let cues: Vec<String> = g
            .paradigm
            .cues
            .iter()
            .map(|c| format!("{:?}({}@{})", c.kind, c.rules.len(), c.weight))
            .collect();
        let (flat_tag, factored_info, analogy_info) = match &l.mode {
            Mode::Flat {
                fallback, overlay, ..
            } => (
                "",
                fallback.as_ref().map_or_else(String::new, |f| {
                    format!(" factored=fallback({})", f.summary())
                }),
                match overlay {
                    Some(Overlay::Analogy(a)) => format!(" analogy={}", a.summary()),
                    _ => String::new(),
                },
            ),
            Mode::Factored { primary, fit80, .. } => (
                if *fit80 { " flat=80%-fit" } else { "" },
                format!(" factored=PRIMARY({})", primary.summary()),
                String::new(),
            ),
        };
        let td_info = l
            .transducer
            .as_ref()
            .map_or_else(String::new, |t| format!(" transducer={}", t.summary()));
        if let Some(edge) = l.aligned_edge() {
            println!("    primary: aligned {edge:?}");
        }
        println!(
            "  [diag {part}] paradigms={} rules={} cues={:?} laws={} relations={} compounds={} heads={} accent={} marks={} prefixes={:?}{flat_tag}{factored_info}{analogy_info}{td_info}",
            g.paradigms.len(),
            g.paradigm.rules.len(),
            cues,
            l.flat.laws.len(),
            g.relations.len(),
            g.compound.as_ref().map_or(0, |c| c.rules.len()),
            g.heads.words.len(),
            g.accent.is_some(),
            g.marks.is_some(),
            prefixes,
        );
        if let Some(gate) = &l.factored_gate {
            println!("    gate: {gate}");
        }
        for law in &l.flat.laws {
            println!(
                "    law: {law} ({} words, breaks {}: {})",
                law.words,
                law.breaks,
                law.examples.join(", ")
            );
        }
    }
    let known = flexion::Known {
        full: true,
        ..Default::default()
    };
    type LemmaRow<'a> = (usize, &'a str, String);
    let mut by_lemma: BTreeMap<(&str, String), Vec<LemmaRow<'_>>> = BTreeMap::new();
    let (mut top1, mut top3, mut among, mut any_p) = (0usize, 0usize, 0usize, 0usize);
    let (mut unseen, mut unencodable, mut in_top3, mut in_cand, mut in_other_p) =
        (0usize, 0usize, 0usize, 0usize, 0usize);
    let (mut marks_only, mut accent_only, mut build_gap) = (0usize, 0usize, 0usize);
    let mut gap_samples: Vec<(String, String, String, String)> = Vec::new();
    let mut class_samples: Vec<(String, String, String, String, usize)> = Vec::new();
    for (&(lemma, bundle, raw), gold) in inputs.iter().zip(golds) {
        let (Some(enc_lemma), Some(enc_gold)) = (codec.encode(lemma), codec.encode(gold)) else {
            unencodable += 1;
            continue;
        };
        let part = bundle.part.as_str();
        let Some(at) = learned
            .get(part)
            .and_then(|l| l.flat.cells.get(&bundle.canonical))
            .copied()
        else {
            unseen += 1;
            continue;
        };
        by_lemma
            .entry((part, enc_lemma))
            .or_default()
            .push((at, raw, enc_gold));
    }
    let cand_has = |c: &flexion::Candidate<'_>, want: &str| {
        nfc(&c.form) == want || c.also.iter().any(|a| nfc(a) == want)
    };
    let show = |s: &str| {
        codec
            .decode(&nfc(s))
            .unwrap_or_else(|| format!("<invalid:{}>", s.escape_unicode()))
    };
    for ((part, lemma), rows) in by_lemma {
        let Some(l) = learned.get(part) else {
            continue;
        };
        let table = l.flat.grammar.table(&lemma, &known);
        let mut misses: Vec<(usize, &str, String, &str)> = Vec::new();
        for (at, raw, gold_nfc) in rows {
            let cands = table.get(at).map_or(&[][..], Vec::as_slice);
            let first = cands.first().map_or("", |c| c.form.as_str());
            if cands.first().is_some_and(|c| nfc(&c.form) == gold_nfc) {
                top1 += 1;
                top3 += 1;
                among += 1;
                any_p += 1;
                continue;
            }
            if let Some(r) = cands.iter().position(|c| cand_has(c, &gold_nfc)) {
                if r < 3 {
                    top3 += 1;
                    in_top3 += 1;
                } else {
                    in_cand += 1;
                }
                among += 1;
                any_p += 1;
                if class_samples.len() < 3 {
                    class_samples.push((
                        show(&lemma),
                        raw.to_string(),
                        show(&gold_nfc),
                        show(first),
                        r,
                    ));
                }
            } else {
                misses.push((at, raw, gold_nfc, first));
            }
        }
        if misses.is_empty() {
            continue;
        }
        let mut matched = vec![false; misses.len()];
        for p in 0..l.flat.grammar.paradigms.len() {
            if matched.iter().all(|&m| m) {
                break;
            }
            let tbl = l.flat.grammar.built_as(&lemma, p);
            for (slot, (at, _, gold_nfc, _)) in matched.iter_mut().zip(&misses) {
                if *slot {
                    continue;
                }
                let want = orthography.read(gold_nfc).letters;
                if tbl
                    .get(*at)
                    .is_some_and(|fs| fs.iter().any(|f| nfc(f) == nfc(&want)))
                {
                    *slot = true;
                }
            }
        }
        for (found_p, (_, raw, gold_nfc, first)) in matched.into_iter().zip(misses) {
            if found_p {
                any_p += 1;
                in_other_p += 1;
            } else if codec.decode(&nfc(first)).is_some()
                && unmarked(&orthography, first) == unmarked(&orthography, &gold_nfc)
            {
                marks_only += 1;
            } else if codec.decode(&nfc(first)).is_some()
                && orthography.read(first).letters == orthography.read(&gold_nfc).letters
            {
                accent_only += 1;
            } else {
                build_gap += 1;
                if gap_samples.len() < 3 {
                    gap_samples.push((show(&lemma), raw.to_string(), show(&gold_nfc), show(first)));
                }
            }
        }
    }
    let rows = golds.len();
    let denom = rows.max(1) as f64;
    let errs = rows.saturating_sub(top1);
    let class_errs = in_top3 + in_cand + in_other_p;
    let parts_matching = |pred: fn(&PartModel<'_>) -> bool| -> Vec<&str> {
        learned
            .iter()
            .filter(|(_, l)| pred(l))
            .map(|(&p, _)| p)
            .collect()
    };
    let factored_parts = parts_matching(|l| l.factored().is_some());
    let fit_parts = parts_matching(|l| matches!(l.mode, Mode::Factored { fit80: true, .. }));
    let analogy_parts = parts_matching(|l| {
        matches!(
            l.mode,
            Mode::Flat {
                overlay: Some(Overlay::Analogy(_)),
                ..
            }
        )
    });
    let any_fit = !fit_parts.is_empty();
    let flat_notes: Vec<String> = [
        any_fit.then(|| format!("80%-fit={}", fit_parts.join(","))),
        (!factored_parts.is_empty()).then(|| format!("factored={}", factored_parts.join(","))),
        learned
            .values()
            .any(|l| l.aligned_edge().is_some())
            .then(|| "aligned primary".to_string()),
        (!analogy_parts.is_empty()).then(|| format!("analogy={}", analogy_parts.join(","))),
    ]
    .into_iter()
    .flatten()
    .collect();
    let oracle_tag = if flat_notes.is_empty() {
        "oracle".to_string()
    } else {
        format!("flat-oracle ({})", flat_notes.join("; "))
    };
    let errors_tag = if flat_notes.is_empty() {
        "errors"
    } else {
        "flat-errors"
    };
    let unseen_tag = if any_fit {
        "ABSENT_FROM_FLAT"
    } else {
        "UNSEEN"
    };
    println!(
        "  [{oracle_tag}] top1={top1} ({:.1}%) | top3={top3} ({:.1}%) | among={among} ({:.1}%) | any_paradigm={any_p} ({:.1}%)",
        100.0 * top1 as f64 / denom,
        100.0 * top3 as f64 / denom,
        100.0 * among as f64 / denom,
        100.0 * any_p as f64 / denom,
    );
    let unenc_note = if unencodable > 0 {
        format!(" | UNENCODABLE={unencodable}")
    } else {
        String::new()
    };
    println!(
        "  [{errors_tag}={errs}] CLASS={class_errs} (in_top3={in_top3}, in_cand={in_cand}, other_paradigm={in_other_p}) | MARKS={marks_only} | ACCENT={accent_only} | BUILD_GAP={build_gap} | {unseen_tag}={unseen}{unenc_note}"
    );
    for (lem, raw, g, ours, r) in &class_samples {
        println!("    class(rank {r}): {lem} [{raw}] want {g} got {ours}");
    }
    for (lem, raw, g, ours) in &gap_samples {
        println!("    build_gap:      {lem} [{raw}] want {g} got {ours}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bundle_is_a_tree_sorted_within_each_level() {
        let canonical = |s: &str| bundle(s).map(|b| (b.part, b.canonical));
        // Order within a level doesn't matter, at any depth; `V.PTCP` is a
        // verb's.
        let one = canonical("V;IMP;NOM(2,SG);ACC(1,PL)");
        assert_eq!(one, canonical("ACC(PL;1);V;NOM(SG,2);IMP"));
        assert_eq!(one, Ok(("V".into(), "ACC(1;PL);IMP;NOM(2;SG);V".into())));
        assert_eq!(canonical("V.PTCP;PST").map(|c| c.0), Ok("V".into()));
        // Arguments stay under their head.
        assert_ne!(
            canonical("V;NOM(1,SG);ACC(2,PL)"),
            canonical("V;NOM(2,PL);ACC(1,SG)")
        );
        // The canonical form reads back as itself.
        let written = "ABL(PSS(3;PL);SG);N";
        assert_eq!(
            canonical("N;ABL(SG;PSS(PL,3))"),
            Ok(("N".into(), written.into()))
        );
        assert_eq!(canonical(written).map(|c| c.1), Ok(written.into()));
        // Several heads of one part are that part; a head is trimmed.
        assert_eq!(canonical("V;V.PTCP;PRS").map(|c| c.0), Ok("V".into()));
        assert_eq!(canonical("N;ACC (SG)"), canonical("N;ACC(SG)"));
        assert_eq!(bundle("N;ACC(PL"), Err(Malformed::Unbalanced));
        assert_eq!(bundle("N;;PL"), Err(Malformed::EmptyFeature));
        assert_eq!(bundle("N;ACC()"), Err(Malformed::EmptyFeature));
        assert_eq!(bundle("N;ACC(SG PL)"), Err(Malformed::Space));
        assert_eq!(bundle("N;V;PL"), Err(Malformed::Part));
        assert_eq!(bundle("ACC(PL)"), Err(Malformed::Part));
        assert_eq!(bundle("Part;SG"), Err(Malformed::Part));
        let deep = format!("N;{}SG{}", "A(".repeat(40), ")".repeat(40));
        assert_eq!(bundle(&deep), Err(Malformed::Unbalanced));
    }

    #[test]
    fn every_row_counts_and_no_answer_is_wrong() {
        let golds = ["é", "", "c"].map(String::from);
        // A decomposed `é` is right after NFC; a missing answer is wrong,
        // even against an empty gold.
        let answers = [Some("e\u{301}".to_string()), None, Some("x".to_string())];
        let tally = Tally::of(&answers, &golds);
        assert_eq!(tally, Tally { right: 1, rows: 3 });
        // Fewer answers than rows: the rows without one are wrong.
        assert_eq!(
            Tally::of(&answers[..1], &golds),
            Tally { right: 1, rows: 3 }
        );
    }

    #[test]
    fn a_malformed_row_is_an_error_naming_its_line() {
        let path = std::env::temp_dir().join(format!("sig23-rows-{}", std::process::id()));
        let read = |text: &str| {
            let mut file = (std::fs::OpenOptions::new().write(true).create_new(true))
                .open(&path)
                .map_err(|e| e.to_string())?;
            let written = std::io::Write::write_all(&mut file, text.as_bytes());
            let rows = written
                .map_err(|e| e.to_string())
                .and_then(|()| read_rows(&path));
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
            rows.map(|rows| rows.len())
        };
        assert_eq!(read("go\tV;PST\twent\n"), Ok(1));
        let longest = "ä".repeat(LONGEST);
        assert_eq!(read(&format!("{longest}\tN;SG\t{longest}\n")), Ok(1));
        let at = format!("{}:2", path.display());
        for text in [
            "a\tN;SG\ta\n\nb\tN;SG\tb\n",
            "a\tN;SG\ta\nb\tN;ACC()\tb\n",
            "a\tN;SG\ta\nb\tN;SG\t\n",
            "a\tN;SG\ta\n\tN;SG\tb\n",
            format!("a\tN;SG\ta\nb\tN;SG\t{}\n", "b".repeat(LONGEST + 1)).as_str(),
            format!("a\tN;SG\ta\n{}\tN;SG\tb\n", "ä".repeat(LONGEST + 1)).as_str(),
        ] {
            assert!(read(text).is_err_and(|e| e.starts_with(&at)), "{text:?}");
        }
    }

    #[test]
    fn queries_need_no_labels_and_preserve_order_and_gaps() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("sig23-query-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let train = dir.join("train.tsv");
        let queries = dir.join("queries.tsv");
        let out = dir.join("predictions.tsv");
        std::fs::write(
            &train,
            "cat\tN;PL\tcats\nbat\tN;PL\tbats\nrat\tN;PL\trats\n",
        )
        .unwrap();
        let predict = |dest| {
            run(
                "xxx",
                Some(train.clone()),
                None,
                Some(dest),
                super::Options {
                    ranked: true,
                    queries: Some(queries.clone()),
                    ..Default::default()
                },
            )
        };
        std::fs::write(&queries, "hat\tN;PL\ttarget\n").unwrap();
        assert!(predict(out.clone()).unwrap_err().contains("two columns"));
        std::fs::write(&queries, "hat\tN;PL\ncafe\u{301}\tV;PST\nhat\tN;PL\n").unwrap();
        assert!(
            predict(queries.clone())
                .unwrap_err()
                .contains("is an input")
        );
        predict(out.clone())?;
        let written = std::fs::read_to_string(&out).unwrap();
        let lines: Vec<_> = written.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], lines[2]);
        assert!(lines[0].starts_with("hat\tN;PL\t"));
        assert_eq!(lines[1], "café\tV;PST\t");
        std::fs::remove_dir_all(&dir).unwrap();
        Ok(())
    }

    #[test]
    fn a_scored_lemma_that_is_a_training_lemma_is_refused() {
        let dir = std::env::temp_dir().join(format!("sig23-overlap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let (train, dev) = (dir.join("x.trn"), dir.join("x.dev"));
        std::fs::write(&train, "go\tV;PST\twent\nrun\tV;PST\tran\n").expect("train");
        std::fs::write(&dev, "see\tV;PST\tsaw\nrun\tV;NFIN\trun\n").expect("dev");
        let ran = run(
            "xxx",
            Some(train.clone()),
            Some(dev),
            None,
            Default::default(),
        );
        assert_eq!(ran, Err("scored lemma run is a training lemma".into()));
        // As the learner reads lemmas: Russian drops the stress mark.
        let dev = dir.join("rus.dev");
        std::fs::write(&train, "река́\tN;GEN(SG)\tреки́\n").expect("train");
        std::fs::write(&dev, "река\tN;GEN(SG)\tреки́\n").expect("dev");
        let ran = run(
            "rus",
            Some(train.clone()),
            Some(dev.clone()),
            None,
            Default::default(),
        );
        assert_eq!(ran, Err("scored lemma река is a training lemma".into()));
        // Without the configuration, the stress mark is a letter of its own.
        let out = dir.join("out.tsv");
        let generic = run(
            "rus",
            Some(train.clone()),
            Some(dev.clone()),
            Some(out.clone()),
            super::Options {
                generic: true,
                ranked: true,
                ..Default::default()
            },
        );
        assert_eq!(generic, Ok(()));
        // The answers written are headed as `sig23 all` reads them.
        let written = std::fs::read_to_string(&out).expect("answers");
        let header: Vec<&str> = written.lines().next().unwrap_or("").split('\t').collect();
        assert_eq!(
            header.get(3..),
            Some(&["suffix rules (ours)", "B", "R"][..])
        );
        let mut outputs = written.lines().nth(1).unwrap().split('\t').skip(4);
        assert_eq!(outputs.next(), outputs.next());
        let same = run(
            "rus",
            Some(train.clone()),
            Some(train),
            None,
            Default::default(),
        );
        std::fs::remove_dir_all(&dir).expect("clean up");
        assert!(same.is_err_and(|e| e.ends_with("are one file")));
    }

    #[test]
    fn fold_cache_groups_orthography_equivalent_spellings_in_one_fold() -> Result<(), String> {
        let rus = flexion_configs::by_name("russian").ok_or("no russian")?;
        let mut spelling = rus.spelling.clone();
        spelling.case = None;
        let sc = script::Script::new(&spelling);
        let orth = sc.orthography();
        // Raw FNV-1a folds of `река` (0) and `река́` (2) differ, so the old
        // raw-lemma partition failed to hold them out together.
        let plain = "река";
        let stressed = "река\u{0301}";
        assert_ne!(
            flexion_learn::eval::hash(plain) % 5,
            flexion_learn::eval::hash(stressed) % 5
        );
        let mk = |lemma: &str, raw: &str, form: &str| -> Result<Row, String> {
            Ok(Row {
                lemma: lemma.into(),
                raw: raw.into(),
                bundle: bundle(raw).map_err(|e| e.to_string())?,
                form: form.into(),
                unencodable: false,
            })
        };
        let f = fold_of(orth, plain, 1);
        assert_eq!(f, fold_of(orth, stressed, 1));
        let fit_lemma = ["книга", "вода", "рука", "нога", "гора"]
            .into_iter()
            .find(|l| fold_of(orth, l, 1) != f)
            .ok_or("no fit lemma in another fold")?;
        let rows_owned = [
            mk(plain, "N;NOM(SG)", plain)?,
            mk(stressed, "N;GEN(SG)", "реки\u{0301}")?,
            mk(fit_lemma, "N;DAT(SG)", fit_lemma)?,
        ];
        let rows: Vec<&Row> = rows_owned.iter().collect();
        let parts = BTreeMap::from([("N", rows.clone())]);
        let fold_orths = FoldOrthographies::new(orth, None, &rows, 1);
        let mut cache = FoldFlatCache::new(&fold_orths, &rows, &parts, 1);
        // Holding out fold `f` must exclude BOTH `plain` and `stressed` while
        // keeping `fit_lemma`'s cell (`DAT(SG);N`).
        let flat = cache.get(f, "N")?.ok_or("expected fold model")?;
        assert!(flat.cells.contains_key("DAT(SG);N"));
        assert!(!flat.cells.contains_key("GEN(SG);N"));
        Ok(())
    }

    fn fixture_stem_grammar<'s>(orth: flexion::Orthography<'s>) -> Result<StemGrammar<'s>, String> {
        let roots = [
            "bhar", "gam", "pat", "vad", "car", "nam", "pac", "yaj", "han", "man", "tan", "jan",
            "kram", "bhav", "nay", "jay", "srav", "drav", "smar", "tar", "har", "kar", "dar",
            "par", "sar", "var", "mar", "gar", "cal", "gal",
        ];
        let mut owned = Vec::new();
        for (tense, st_add) in [("PRS", "a"), ("FUT", "isy"), ("PST", "ev"), ("IMP", "ak")] {
            for (nom, end) in [
                ("NOM(1;SG)", "mi"),
                ("NOM(2;SG)", "si"),
                ("NOM(3;SG)", "ti"),
                ("NOM(3;PL)", "nti"),
            ] {
                if tense == "FUT" && nom == "NOM(3;PL)" {
                    continue;
                }
                for &r in &roots {
                    owned.push((
                        r,
                        vec!["V".to_string(), tense.to_string(), nom.to_string()],
                        format!("{r}{st_add}{end}"),
                    ));
                }
            }
        }
        let samples: Vec<_> = owned
            .iter()
            .map(|(l, a, f)| flexion_learn::factor::Sample {
                lemma: l,
                atoms: a.clone(),
                form: f.as_str(),
            })
            .collect();
        let decomp = flexion_learn::factor::decompose_stems(&samples).ok_or("decompose")?;
        StemGrammar::from_decomposition(orth, "V", decomp, 15)?.ok_or("stem grammar".into())
    }

    #[test]
    fn fallback_precedence_and_score_stem_candidate_match_answer_b() -> Result<(), String> {
        let sc = script::Script::with_inferred_vowels(&Default::default(), "aeiou");
        let orth = sc.orthography();
        let sg = fixture_stem_grammar(orth)?;
        let mk = |lemma: &str, raw: &str, form: &str| -> Result<Row, String> {
            Ok(Row {
                lemma: lemma.into(),
                raw: raw.into(),
                bundle: bundle(raw).map_err(|e| e.to_string())?,
                form: form.into(),
                unencodable: false,
            })
        };
        let b_present = bundle("V;FUT;NOM(2,SG)").map_err(|e| e.to_string())?;
        let b_absent = bundle("V;FUT;NOM(3,PL)").map_err(|e| e.to_string())?;
        let b_flat_only = bundle("V;INF").map_err(|e| e.to_string())?;

        // Flat model has `b_present` (pointing to an out-of-range cell index so
        // it builds `None`), `b_flat_only` (building `"khalr"`), and lacks `b_absent`.
        let flat_rows_owned = [
            mk("kata", "V;INF", "katar")?,
            mk("pata", "V;INF", "patar")?,
            mk("mata", "V;INF", "matar")?,
        ];
        let flat_rows: Vec<&Row> = flat_rows_owned.iter().collect();
        let mut flat = learn_flat(orth, "V", &flat_rows)?;
        let silent_cell = flat.grammar.cells.saturating_add(5);
        flat.cells.insert(b_present.canonical.clone(), silent_cell);

        // 1. Flat mode with non-primary factored fallback:
        //    - `b_present` is in `flat.cells` and builds `None` -> stays `None` (no fallthrough).
        //    - `b_absent` is absent from `flat.cells` -> uses factored fallback (`khalisynti`).
        //    - `b_flat_only` is in `flat.cells` -> uses flat (`khalr`).
        let flat_mode = PartModel {
            flat: flat.clone(),
            mode: Mode::Flat {
                origin: FlatOrigin::Plain,
                fallback: Some(FactoredRealizer::StemGrammar(Box::new(sg.clone()))),
                overlay: None,
            },
            transducer: None,
            factored_gate: None,
        };
        let queries = [
            ("khal", &b_present, "V;FUT;NOM(2,SG)"),
            ("khal", &b_absent, "V;FUT;NOM(3,PL)"),
            ("khal", &b_flat_only, "V;INF"),
        ];
        let ans_flat = answer_b(&BTreeMap::from([("V", flat_mode)]), &queries);
        assert_eq!(
            ans_flat[0], None,
            "present silent flat cell must not fall through"
        );
        assert_eq!(ans_flat[1].as_deref(), Some("khalisynti"));
        assert!(ans_flat[2].is_some());

        // 2. Factored primary mode:
        //    - `b_present` answered by primary (`khalisysi`).
        //    - `b_absent` answered by primary (`khalisynti`).
        //    - `b_flat_only` primary abstains -> falls back to flat (`ans_flat[2]`).
        let factored_mode = PartModel {
            flat: flat.clone(),
            mode: Mode::Factored {
                primary: FactoredRealizer::StemGrammar(Box::new(sg.clone())),
                origin: FactoredOrigin::Selected,
                fit80: false,
                aligned: None,
            },
            transducer: None,
            factored_gate: None,
        };
        let ans_fact = answer_b(&BTreeMap::from([("V", factored_mode)]), &queries);
        assert_eq!(ans_fact[0].as_deref(), Some("khalisysi"));
        assert_eq!(ans_fact[1].as_deref(), Some("khalisynti"));
        assert_eq!(ans_fact[2], ans_flat[2]);

        // 3. `score_stem_candidate` matches `answer_b` for both `primary = false` and `primary = true`.
        let held_owned = [
            mk("khal", "V;FUT;NOM(2,SG)", "khalisysi")?,
            mk("khal", "V;FUT;NOM(3,PL)", "khalisynti")?,
            mk("khal", "V;INF", ans_flat[2].as_deref().unwrap_or(""))?,
        ];
        let held: Vec<&Row> = held_owned.iter().collect();
        let flat_answers = predict_flat_rows(&flat.grammar, &flat.cells, &held);
        assert_eq!(
            score_stem_candidate("V", &sg, false, &flat, &flat_answers, &held),
            count_right(&ans_flat, &held)
        );
        assert_eq!(
            score_stem_candidate("V", &sg, true, &flat, &flat_answers, &held),
            count_right(&ans_fact, &held)
        );
        Ok(())
    }

    #[test]
    fn stem_grammar_learns_predicts_abstains_and_isolates_parts() {
        let script = script::Script::with_inferred_vowels(&Default::default(), "aeiou");
        let orth = script.orthography();
        let roots = [
            "bhar", "gam", "pat", "vad", "car", "nam", "pac", "yaj", "han", "man", "tan", "jan",
            "kram", "bhav", "nay", "jay", "srav", "drav", "smar", "tar", "har", "kar", "dar",
            "par", "sar", "var", "mar", "gar", "cal", "gal",
        ];
        let mut v_owned = Vec::new();
        let mut n_owned = Vec::new();
        for (tense, st_add) in [("PRS", "a"), ("FUT", "isy"), ("PST", "ev"), ("IMP", "ak")] {
            for (nom, end) in [
                ("NOM(1;SG)", "mi"),
                ("NOM(2;SG)", "si"),
                ("NOM(3;SG)", "ti"),
                ("NOM(3;PL)", "nti"),
            ] {
                if tense == "FUT" && nom == "NOM(3;PL)" {
                    continue; // withheld for zero-shot composition
                }
                for &r in &roots {
                    v_owned.push((
                        r,
                        vec!["V".to_string(), tense.to_string(), nom.to_string()],
                        format!("{r}{st_add}{end}"),
                    ));
                }
            }
        }
        for (stem_tag, st_add) in [("DEF", "en"), ("INDF", "or"), ("GEN", "al"), ("DAT", "um")] {
            for (agr, end) in [
                ("NOM(1;SG)", "u"),
                ("NOM(2;SG)", "o"),
                ("NOM(3;SG)", "e"),
                ("NOM(3;PL)", "i"),
            ] {
                for &r in &roots {
                    n_owned.push((
                        r,
                        vec!["N".to_string(), stem_tag.to_string(), agr.to_string()],
                        format!("{r}{st_add}{end}"),
                    ));
                }
            }
        }
        let v_samples: Vec<flexion_learn::factor::Sample<'_>> = v_owned
            .iter()
            .map(|(l, a, f)| flexion_learn::factor::Sample {
                lemma: l,
                atoms: a.clone(),
                form: f.as_str(),
            })
            .collect();
        let n_samples: Vec<flexion_learn::factor::Sample<'_>> = n_owned
            .iter()
            .map(|(l, a, f)| flexion_learn::factor::Sample {
                lemma: l,
                atoms: a.clone(),
                form: f.as_str(),
            })
            .collect();

        let learn_sg = |samples: &[flexion_learn::factor::Sample<'_>],
                        part: &str,
                        cells: usize|
         -> Result<Option<StemGrammar<'_>>, String> {
            let Some(decomp) = flexion_learn::factor::decompose_stems(samples) else {
                return Ok(None);
            };
            StemGrammar::from_decomposition(orth, part, decomp, cells)
        };
        // Compression guard rejects when raw_cell_count < 2 * stem_ctxs (here 2 * 4 = 8):
        assert!(learn_sg(&v_samples, "V", 7).expect("ok").is_none());

        let sg_v = FactoredRealizer::StemGrammar(Box::new(
            learn_sg(&v_samples, "V", 15)
                .expect("ok")
                .expect("learns V StemGrammar"),
        ));
        let sg_n = FactoredRealizer::StemGrammar(Box::new(
            learn_sg(&n_samples, "N", 16)
                .expect("ok")
                .expect("learns N StemGrammar"),
        ));
        let known = flexion::Known {
            forms: &[],
            inherent: &[],
            full: true,
        };
        let mut cache = BTreeMap::new();

        // Seen bundle and zero-shot unseen `(FUT, NOM(3;PL))` on unseen lemma:
        let b_seen = bundle("V;FUT;NOM(2,SG)").expect("bundle");
        let b_zero = bundle("V;FUT;NOM(3,PL)").expect("bundle");
        assert_eq!(
            predict_factored("V", "khal", &b_seen, &sg_v, &known, &mut cache).as_deref(),
            Some("khalisysi")
        );
        assert_eq!(
            predict_factored("V", "khal", &b_zero, &sg_v, &known, &mut cache).as_deref(),
            Some("khalisynti")
        );

        // Same lemma across a second part of speech must not collide in `stem_tables`:
        let b_n = bundle("N;DEF;NOM(3,SG)").expect("bundle");
        assert_eq!(
            predict_factored("N", "khal", &b_n, &sg_n, &known, &mut cache).as_deref(),
            Some("khalene")
        );

        // Unseen stem context, unseen agreement value, and repeated agreement heads abstain:
        let b_unseen_ctx = bundle("V;OPT;NOM(2,SG)").expect("bundle");
        let b_unseen_ev = bundle("V;FUT;NOM(1,DU)").expect("bundle");
        let b_dup_head = bundle("V;FUT;NOM(1,SG);NOM(2,SG)").expect("bundle");
        assert_eq!(
            predict_factored("V", "khal", &b_unseen_ctx, &sg_v, &known, &mut cache),
            None
        );
        assert_eq!(
            predict_factored("V", "khal", &b_unseen_ev, &sg_v, &known, &mut cache),
            None
        );
        assert_eq!(
            predict_factored("V", "khal", &b_dup_head, &sg_v, &known, &mut cache),
            None
        );
    }

    #[test]
    fn seeded_cv_gate_requires_all_folds_and_margin() {
        // Skewed/partial CV (only 2 qualifying folds out of 5) cannot promote
        // even with a large apparent win on those two folds.
        assert!(!promote_seeded_cv(&[(40, 55), (40, 55)], 5));
        // Small noise gains (+1 or +2 rows across 5 folds) do not promote.
        assert!(!promote_seeded_cv(
            &[(50, 51), (50, 50), (50, 50), (50, 50), (50, 50)],
            5
        ));
        assert!(!promote_seeded_cv(
            &[(50, 51), (50, 51), (50, 50), (50, 50), (50, 50)],
            5
        ));
        // Full 5-fold gain of at least +3 exact rows promotes.
        assert!(promote_seeded_cv(
            &[(50, 52), (50, 51), (50, 50), (50, 50), (50, 50)],
            5
        ));
    }

    #[test]
    fn fold_flat_answers_refits_full_fold_when_fit80() -> Result<(), String> {
        let latin = flexion_configs::by_name("latin").ok_or("no latin")?;
        let s = script::Script::new(&latin.spelling);
        let o = s.orthography();
        let mk = |lemma: &str, raw: &str, form: &str| -> Result<Row, String> {
            Ok(Row {
                lemma: lemma.into(),
                raw: raw.into(),
                bundle: bundle(raw).map_err(|e| e.to_string())?,
                form: form.into(),
                unencodable: false,
            })
        };
        // Partial (80%-like) subset only contains V;PRS, whereas the full fold
        // fit also contains V;FUT (`..a -> ..ar`).
        let partial_owned = [
            mk("kata", "V;PRS", "kata")?,
            mk("pata", "V;PRS", "pata")?,
            mk("mata", "V;PRS", "mata")?,
        ];
        let full_owned = [
            mk("kata", "V;PRS", "kata")?,
            mk("pata", "V;PRS", "pata")?,
            mk("mata", "V;PRS", "mata")?,
            mk("kata", "V;FUT", "katar")?,
            mk("pata", "V;FUT", "patar")?,
            mk("mata", "V;FUT", "matar")?,
        ];
        let partial: Vec<&Row> = partial_owned.iter().collect();
        let full: Vec<&Row> = full_owned.iter().collect();
        let partial_flat = learn_flat(o, "V", &partial)?;
        let sg = fixture_stem_grammar(o)?;
        let fit80_model = PartModel {
            flat: partial_flat.clone(),
            mode: Mode::Factored {
                primary: FactoredRealizer::StemGrammar(Box::new(sg)),
                origin: FactoredOrigin::Selected,
                fit80: true,
                aligned: None,
            },
            transducer: None,
            factored_gate: None,
        };
        let full_model = PartModel::from_flat(partial_flat, FlatOrigin::Plain);
        let q_row = mk("sata", "V;FUT", "satar")?;
        let held = [&q_row];
        // Pick a fold that excludes none of the three `full` training lemmas so
        // `FoldFlatCache` trains on all 6 rows of `full`.
        let fold = (0..5u64)
            .find(|&f| full.iter().all(|r| fold_of(o, &r.lemma, 1) != f))
            .ok_or("no empty fold for 3 lemmas")?;
        let parts = BTreeMap::from([("V", full.clone())]);
        let fold_orths = FoldOrthographies::new(o, None, &full, 1);
        let mut cache = FoldFlatCache::new(&fold_orths, &full, &parts, 1);
        // Partial flat grammar lacks V;FUT, so `answer_iter` abstains.
        assert_eq!(
            answer_iter(held.iter().map(|r| (
                "V",
                Some(&fit80_model),
                r.lemma.as_str(),
                &r.bundle
            ))),
            vec![None]
        );
        // When `fit80_model` holds `Mode::Factored { fit80: true, .. }`,
        // `fold_flat_answers` populates the fold cache on all rows of `full`
        // (matching `heads::select`) and predicts `"satar"`. A repeat lookup
        // hits the cache (`misses == 1`).
        let refit = fold_flat_answers(&mut cache, fold, "V", &held, &fit80_model)?;
        assert_eq!(refit, Some(vec![Some("satar".to_string())]));
        assert_eq!(cache.misses, 1);
        let again = fold_flat_answers(&mut cache, fold, "V", &held, &fit80_model)?;
        assert_eq!(again, refit);
        assert_eq!(cache.misses, 1);
        // When the model carries a full-fold flat grammar, reuse base answers.
        assert_eq!(
            fold_flat_answers(&mut cache, fold, "V", &held, &full_model)?,
            None
        );
        // Verify fold exclusion directly: a lemma with a unique cell assigned
        // to its own fold must be absent from that fold's cached flat model.
        let held_only = mk("zara", "V;PST", "zarad")?;
        let held_fold = fold_of(o, &held_only.lemma, 1);
        let mut with_held = full.clone();
        with_held.push(&held_only);
        let parts_held = BTreeMap::from([("V", with_held.clone())]);
        let fold_orths_held = FoldOrthographies::new(o, None, &with_held, 1);
        let mut cache_held = FoldFlatCache::new(&fold_orths_held, &with_held, &parts_held, 1);
        let cached = cache_held
            .get(held_fold, "V")?
            .ok_or("expected cached fold model")?;
        assert!(!cached.cells.contains_key("PST;V"));
        Ok(())
    }

    #[test]
    fn codec_script_declares_ethiopic_vowel_tokens_with_or_without_configured_vowels() {
        let generic = script::Spelling::default();
        let (sc_gen, infer_gen) = codec_script(&generic, codec::Codec::Ethiopic, &[]);
        assert!(infer_gen.is_none());
        let o_gen = sc_gen.orthography();
        for v in codec::Codec::Ethiopic.vowels().chars() {
            assert!(
                o_gen.is_vowel(v),
                "vowel token U+{:04X} must be a vowel",
                u32::from(v)
            );
        }
        assert!(!o_gen.is_vowel('\u{1200}'));
        // Configured spelling (e.g. English vowels) preserves configured vowels
        // AND adds the 8 Ethiopic vowel-order tokens.
        let mut eng = flexion_configs::by_name("english")
            .expect("english")
            .spelling
            .clone();
        eng.case = None;
        let (sc_cfg, infer_cfg) = codec_script(&eng, codec::Codec::Ethiopic, &[]);
        assert!(infer_cfg.is_none());
        let o_cfg = sc_cfg.orthography();
        assert!(o_cfg.is_vowel('a'));
        for v in codec::Codec::Ethiopic.vowels().chars() {
            assert!(o_cfg.is_vowel(v));
        }
        assert!(!o_cfg.is_vowel('\u{1200}'));
    }

    #[test]
    fn encode_and_answer_b_returns_none_on_sentinel_collision() -> Result<(), String> {
        let mut train = Vec::new();
        for base in ["ሀ", "ለ", "መ", "ረ", "ሰ", "ቀ", "በ", "ተ"] {
            let sg = format!("{base}ት");
            let pl = format!("{base}ቱ");
            train.push(Row {
                lemma: sg.clone(),
                bundle: bundle("N;SG").map_err(|e| e.to_string())?,
                raw: "N;SG".into(),
                form: sg,
                unencodable: false,
            });
            train.push(Row {
                lemma: format!("{base}ት"),
                bundle: bundle("N;PL").map_err(|e| e.to_string())?,
                raw: "N;PL".into(),
                form: pl,
                unencodable: false,
            });
        }
        let codec = codec::Codec::detect(&train);
        assert_eq!(codec, codec::Codec::Ethiopic);
        let enc = codec.encode_rows(&train)?;
        let refs: Vec<&Row> = enc.iter().collect();
        let spelling = script::Spelling::default();
        let (sc, _) = codec_script(&spelling, codec, &refs);
        let flat = learn_flat(sc.orthography(), "N", &refs)?;
        let learned = BTreeMap::from([("N", PartModel::from_flat(flat, FlatOrigin::Plain))]);
        let b_pl = bundle("N;PL").map_err(|e| e.to_string())?;
        let colliding = format!("ሀት{}", '\u{10600}');
        let queries: [Query; 2] = [("ነት", &b_pl, "N;PL"), (&colliding, &b_pl, "N;PL")];
        let ans = encode_and_answer_b(codec, &learned, &queries);
        assert_eq!(ans[0].as_deref(), Some("ነቱ"));
        assert_eq!(ans[1], None);
        Ok(())
    }
}
