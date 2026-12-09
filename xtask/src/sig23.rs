//! `cargo xtask sig23 <code>`: SIGMORPHON 2023 Part 1, learned from the
//! task's training file alone and scored as the official metric does: exact
//! match after NFC over every row, no answer counted wrong.
//!
//! The predictors read only `(lemma, bundle)` of each scored row; the gold
//! forms are kept apart and joined by row once every answer is made. Two
//! systems on the same data: A, the 2017 affix baseline per cell; B, the
//! flexion learner on the training rows grouped into partial tables, plus an
//! optional holdout-gated compositional realizer (`flexion_learn::factor`)
//! that can also answer unseen combinations of seen feature values. With
//! `--wiktionary`, a third: W, the language's Wiktionary grammar (see
//! [`wiktionary`]); with `--combine` too, a fourth: C, B or W per bundle (see
//! [`combine`]).

mod analogy;
mod combine;
mod densify;
mod edges;
mod heads;
mod wiktionary;

use flexion_learn::{Entry, choose, learn, script};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Instant;
use unicode_normalization::UnicodeNormalization;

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
/// alike, at every level).
fn split_top(s: &str) -> Result<Vec<&str>, Malformed> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0usize, 0usize);
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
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
#[derive(Debug, PartialEq)]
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
struct Row {
    lemma: String,
    bundle: Bundle,
    raw: String,
    form: String,
}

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
            let raw = nfc(raw);
            Ok(Row {
                lemma: nfc(lemma),
                bundle: bundle(&raw).map_err(|e| format!("{}: bundle {raw}: {e}", at(i)))?,
                raw,
                form: nfc(form),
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

/// A compositional stem-context `flexion::Grammar` paired with agreement endings.
#[derive(Clone)]
struct StemGrammar<'s> {
    cells: BTreeMap<String, usize>,
    grammar: flexion::Grammar<'s, u16, u16, u8>,
    laws_count: usize,
    endings: flexion_learn::factor::EndingTable,
}

impl<'s> StemGrammar<'s> {
    fn learn(
        orthography: flexion::Orthography<'s>,
        part: &str,
        samples: &[flexion_learn::factor::Sample<'_>],
        raw_cell_count: usize,
    ) -> Result<Option<Self>, String> {
        let Some(decomp) = flexion_learn::factor::decompose_stems(samples) else {
            return Ok(None);
        };
        Self::from_decomposition(orthography, part, decomp, raw_cell_count)
    }

    fn from_decomposition(
        orthography: flexion::Orthography<'s>,
        part: &str,
        decomp: flexion_learn::factor::StemDecomposition,
        raw_cell_count: usize,
    ) -> Result<Option<Self>, String> {
        if decomp.stem_rows.len() < 100 {
            return Ok(None);
        }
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
        let (canon_cells, out) = learn_flat(orthography, part, &refs, false)?;
        let cells: BTreeMap<String, usize> = ctx_to_canon
            .into_iter()
            .filter_map(|(ctx, canon)| Some((ctx, *canon_cells.get(&canon)?)))
            .collect();
        Ok(Some(StemGrammar {
            cells,
            grammar: out.grammar,
            laws_count: out.laws.len(),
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

/// System B for one part of speech: its cells by canonical tree, its
/// grammar, and an optional compositional feature-factored realizer selected
/// on a `.trn` lemma-disjoint holdout.
struct Learned<'s> {
    cells: BTreeMap<String, usize>,
    grammar: flexion::Grammar<'s, u16, u16, u8>,
    laws: Vec<flexion_learn::laws::Law>,
    factored: Option<FactoredRealizer<'s>>,
    factored_primary: bool,
    factored_gate: Option<String>,
    edges: Option<edges::CellRules>,
    analogy: Option<analogy::ResidualAnalogy>,
    flat_is_fit: bool,
}

fn bundle_atoms(bundle: &Bundle) -> Vec<String> {
    split_top(&bundle.canonical)
        .unwrap_or_default()
        .into_iter()
        .map(str::to_string)
        .collect()
}

/// `cargo xtask sig23 <code>`: train on `train` (default
/// `~/.cache/flexion/sigmorphon2023/<code>.trn`), score on `dev` (default
/// `<code>.dev` there), the rows' answers written to `out` if given. With
/// `wiktionary`, also score system W from the Wiktionary cache, and with
/// `combine` system C. With `diagnose`, print grammar anatomy and a class vs
/// build error census for System B.
#[allow(clippy::too_many_arguments)]
pub fn run(
    code: &str,
    train: Option<PathBuf>,
    dev: Option<PathBuf>,
    out: Option<PathBuf>,
    wiktionary: bool,
    combine: bool,
    diagnose: bool,
) -> Result<(), String> {
    if combine && !wiktionary {
        return Err("--combine needs --wiktionary".into());
    }
    let started = Instant::now();
    let (name, lang) = match config(code) {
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
    let dev = dev.unwrap_or_else(|| data.join(format!("{code}.dev")));
    // Training on the scored file, or writing over an input, is refused.
    let (ti, di) = (identity(&train)?, identity(&dev)?);
    if ti == di {
        return Err(format!(
            "--train {} and --dev {} are one file",
            train.display(),
            dev.display()
        ));
    }
    if let Some(out) = &out
        && (out.try_exists()).map_err(|e| format!("{}: {e}", out.display()))?
    {
        let mut protected = vec![ti, di];
        if let Some(lang) = wiki_lang {
            for p in [super::cache(lang), super::editors_file(lang)] {
                if (p.try_exists()).map_err(|e| format!("{}: {e}", p.display()))? {
                    protected.push(identity(&p)?);
                }
            }
        }
        if protected.contains(&identity(out)?) {
            return Err(format!("--out {} is an input", out.display()));
        }
    }
    let train = read_rows(&train)?;
    // The predictors' input and the scorer's gold, apart.
    let (inputs, golds): (Vec<(String, Bundle, String)>, Vec<String>) = read_rows(&dev)?
        .into_iter()
        .map(|r| ((r.lemma, r.bundle, r.raw), r.form))
        .unzip();

    // The language's spelling, without case folding: the task scores case
    // exactly, and capitals are letters. Unconfigured languages infer their
    // vowel inventory unsupervised from `.trn` lemmas (Sukhotin's algorithm).
    let mut spelling = lang
        .as_ref()
        .map(|l| l.spelling.clone())
        .unwrap_or_default();
    spelling.case = None;
    let inferred = if spelling.vowels.is_empty() {
        script::infer_vowels(train.iter().map(|r| r.lemma.as_str()), false)
    } else {
        String::new()
    };
    let script = script::Script::with_inferred_vowels(&spelling, &inferred);
    let orthography = script.orthography();

    let train_refs: Vec<&Row> = train.iter().collect();
    let baselines = edges::CellRules::learn(edges::Edge::Suffix, &train_refs);
    println!("== {code} ({name}): {} training rows", train.len());
    // System B: a grammar per part of speech.
    let infer_spelling = spelling.vowels.is_empty().then_some(&spelling);
    let learned = learn_all(orthography, infer_spelling, &train_refs)?;

    // The answers, from (lemma, bundle) alone.
    let a: Vec<_> = (inputs.iter())
        .map(|(lemma, bundle, _)| baselines.predict(bundle, lemma))
        .collect();
    let queries: Vec<Query> = (inputs.iter()).map(|(l, b, r)| (&**l, b, &**r)).collect();
    let b = answer_b(&learned, &queries);

    // The score, the gold joined by row.
    let (ta, tb) = (Tally::of(&a, &golds), Tally::of(&b, &golds));
    let seen = a.iter().filter(|a| a.is_some()).count();
    let silent = b.iter().filter(|b| b.is_none()).count();
    println!(
        "  rows {} | A {} ({:.1}%) | B {} ({:.1}%) | seen {seen} unseen {} | B no answer {silent}",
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
        diagnose_b(orthography, &learned, &queries, &golds);
    }
    let w_mapped = wiki_lang
        .map(|lang| {
            let scored = queries.iter().map(|q| q.0);
            wiktionary::run(lang, super::load(lang)?, &train_refs, &queries, scored)
        })
        .transpose()?;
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
    let c = (w_mapped.filter(|_| combine))
        .zip(wiki_lang)
        .map(|((w, data), lang)| combine::run(lang, orthography, data, &train, &queries, &b, &w))
        .transpose()?;
    if let Some(c) = &c {
        let tc = Tally::of(c, &golds);
        println!("  C {} ({:.1}%)", tc.right, tc.percent());
        report("C", c);
    }
    if let Some(out) = out {
        // Row is zero-based.
        let named = [("W", &w), ("C", &c)];
        let extra: String = (named.iter().filter(|(_, x)| x.is_some()))
            .map(|(n, _)| format!("\t{n}"))
            .collect();
        let mut tsv = format!("row\tbundle\tgold\tA\tB{extra}\n");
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

/// System B: learn one grammar per part of speech, then run 5-fold
/// lemma-disjoint `.trn` cross-validation to promote cross-POS copy-harmony
/// seeding (when multiple parts are present), post-concatenation /
/// harmony-aware `StemGrammar` refinements and [`densify`]ing flat grammars.
fn learn_all<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer_spelling: Option<&script::Spelling>,
    rows: &[&'r Row],
) -> Result<BTreeMap<&'r str, Learned<'s>>, String> {
    learn_all_with(orthography, infer_spelling, rows, 1)
}

/// Nested entry point used by `--combine`. `combine::split` holds out lemmas
/// whose normalized W key satisfies `hash(key) % 5 == 0`, which leaves inner
/// fold 0 empty for lemmas equal to their W key; dividing the inner lemma hash
/// by 5 shifts inner CV to a separate quotient digit.
fn learn_all_nested<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer_spelling: Option<&script::Spelling>,
    rows: &[&'r Row],
) -> Result<BTreeMap<&'r str, Learned<'s>>, String> {
    learn_all_with(orthography, infer_spelling, rows, 5)
}

/// Precomputed leak-free fold orthographies for 5-fold lemma-disjoint CV.
/// Held separately from [`FoldFlatCache`] so cached grammars can borrow
/// `Orthography<'c>` cleanly for the full duration of `learn_all_with`.
struct FoldOrthographies<'s> {
    base: flexion::Orthography<'s>,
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
                infer_spelling.map(|spelling| {
                    let lemmas = rows
                        .iter()
                        .filter(|r| (flexion_learn::eval::hash(&r.lemma) / div) % 5 != fold)
                        .map(|r| r.lemma.as_str());
                    let inf = script::infer_vowels(lemmas, false);
                    script::Script::with_inferred_vowels(spelling, &inf)
                })
            })
            .collect();
        Self { base, scripts }
    }

    fn of(&self, fold: u64) -> flexion::Orthography<'_> {
        usize::try_from(fold)
            .ok()
            .and_then(|i| self.scripts.get(i))
            .and_then(Option::as_ref)
            .map_or(self.base, script::Script::orthography)
    }
}

/// Lazily populated 5-fold lemma-disjoint flat-grammar cache shared across
/// copy-harmony CV, stem CV, compound-head CV, self-densification CV, and
/// residual-analogy CV (whenever `orth.key` preserves every lemma verbatim).
struct FoldFlatCache<'c, 's, 'r> {
    orths: &'c FoldOrthographies<'s>,
    parts: &'c BTreeMap<&'r str, Vec<&'r Row>>,
    div: u64,
    models: BTreeMap<(u64, &'r str), Option<FlatLearn<'c>>>,
    #[cfg(test)]
    misses: usize,
}

impl<'c, 's, 'r> FoldFlatCache<'c, 's, 'r> {
    fn new(
        orths: &'c FoldOrthographies<'s>,
        parts: &'c BTreeMap<&'r str, Vec<&'r Row>>,
        div: u64,
    ) -> Self {
        Self {
            orths,
            parts,
            div: div.max(1),
            models: BTreeMap::new(),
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
        let fit: Vec<&Row> = self
            .parts
            .get(part)
            .into_iter()
            .flatten()
            .copied()
            .filter(|r| (flexion_learn::eval::hash(&r.lemma) / self.div) % 5 != fold)
            .collect();
        let model = if fit.is_empty() {
            None
        } else {
            #[cfg(test)]
            {
                self.misses += 1;
            }
            let (cells, out) = learn_flat(self.orths.of(fold), part, &fit, false)?;
            Some((cells, out.grammar, out.laws))
        };
        self.models.insert((fold, part), model);
        Ok(())
    }

    fn get(&mut self, fold: u64, part: &'r str) -> Result<Option<&FlatLearn<'c>>, String> {
        self.ensure(fold, part)?;
        Ok(self.models.get(&(fold, part)).and_then(Option::as_ref))
    }

    fn get_mut(&mut self, fold: u64, part: &'r str) -> Result<Option<&mut FlatLearn<'c>>, String> {
        self.ensure(fold, part)?;
        Ok(self.models.get_mut(&(fold, part)).and_then(Option::as_mut))
    }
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

fn learn_all_with<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer_spelling: Option<&script::Spelling>,
    rows: &[&'r Row],
    fold_div: u64,
) -> Result<BTreeMap<&'r str, Learned<'s>>, String> {
    let div = fold_div.max(1);
    let mut parts: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    for r in rows {
        parts.entry(&r.bundle.part).or_default().push(r);
    }
    let mut learned: BTreeMap<&str, Learned<'s>> = parts
        .iter()
        .map(|(&part, rows)| Ok((part, learn_part_with(orthography, part, rows, div)?)))
        .collect::<Result<_, String>>()?;
    let harmony_by_part: BTreeMap<&str, Vec<flexion_learn::laws::Law>> = learned
        .iter()
        .map(|(&p, l)| {
            (
                p,
                l.laws
                    .iter()
                    .filter(|law| is_copy_harmony(law))
                    .cloned()
                    .collect(),
            )
        })
        .collect();
    // Fold-local orthographies and lazily cached flat grammars, partitioned
    // strictly by lemma across ALL parts of speech so no held-out lemma leaks
    // through a homographic sibling part or Sukhotin inference.
    let fold_orths = FoldOrthographies::new(orthography, infer_spelling, rows, div);
    let mut flat_cache = FoldFlatCache::new(&fold_orths, &parts, div);
    let shared = |law: &flexion_learn::laws::Law| {
        law.breaks == 0
            && law.words >= 5
            && matches!(law.change, flexion_learn::laws::Change::Tier { .. })
    };
    let donors: BTreeMap<_, Vec<_>> = learned
        .iter()
        .map(|(&part, l)| {
            (
                part,
                l.laws
                    .iter()
                    .filter(|l| shared(l))
                    .map(|l| l.change.clone())
                    .collect(),
            )
        })
        .collect();
    let mut edge_trials = edges::Trials::default();
    let mut copy_promoted = BTreeSet::new();
    if learned.len() >= 2 {
        for (&part, part_rows) in &parts {
            let Some(cur) = learned.get(part) else {
                continue;
            };
            if cur.factored_primary || part_rows.len() < 200 {
                continue;
            }
            let sibling_harmony: Vec<flexion_learn::laws::Law> = harmony_by_part
                .iter()
                .filter(|&(&other, _)| other != part)
                .flat_map(|(_, ls)| ls.iter().cloned())
                .collect();
            if sibling_harmony.is_empty() {
                continue;
            }
            let (cells_seeded, out_seeded) =
                learn_flat_with_harmony(orthography, part, part_rows, false, &sibling_harmony)?;
            if out_seeded.laws == cur.laws {
                continue;
            }
            // Gate cross-POS copy-harmony seeding strictly on 5-fold lemma-disjoint
            // `.trn` cross-validation across all parts (never touches `.dev`/`.tst`).
            let mut fold_scores: Vec<(usize, usize)> = Vec::with_capacity(5);
            for fold in 0..5u64 {
                let in_fold = |r: &Row| (flexion_learn::eval::hash(&r.lemma) / div) % 5 == fold;
                let (held, fit): (Vec<&Row>, Vec<&Row>) =
                    part_rows.iter().copied().partition(|r| in_fold(r));
                if held.len() < 20 || fit.len() < 100 {
                    break;
                }
                let fold_orth = flat_cache.orth(fold);
                let mut fold_seeds: Vec<flexion_learn::laws::Law> = Vec::new();
                for &other in parts.keys() {
                    if other == part {
                        continue;
                    }
                    if let Some((_, _, donor_laws)) = flat_cache.get(fold, other)? {
                        fold_seeds
                            .extend(donor_laws.iter().filter(|l| is_copy_harmony(l)).cloned());
                    }
                }
                let b_ans = match flat_cache.get(fold, part)? {
                    Some((base_cells, base_grammar, _)) => {
                        predict_flat_rows(base_grammar, base_cells, &held)
                    }
                    None => vec![None; held.len()],
                };
                let b_ok = b_ans
                    .iter()
                    .zip(&held)
                    .filter(|(a, r)| right(a.as_deref(), &r.form))
                    .count();
                let (s_ans, s_ok) = if fold_seeds.is_empty() {
                    (b_ans, b_ok)
                } else {
                    let (seed_cells, seed_fit) =
                        learn_flat_with_harmony(fold_orth, part, &fit, false, &fold_seeds)?;
                    let ans = predict_flat_rows(&seed_fit.grammar, &seed_cells, &held);
                    let ok = ans
                        .iter()
                        .zip(&held)
                        .filter(|(a, r)| right(a.as_deref(), &r.form))
                        .count();
                    (ans, ok)
                };
                edge_trials.score(part, &s_ans, &s_ans, &fit, &held);
                fold_scores.push((b_ok, s_ok));
            }
            if promote_seeded_cv(&fold_scores, 5)
                && let Some(slot) = learned.get_mut(part)
            {
                slot.cells = cells_seeded;
                slot.grammar = out_seeded.grammar;
                slot.laws = out_seeded.laws;
                copy_promoted.insert(part);
            } else {
                edge_trials.exclude(part);
            }
        }
    }
    for (&part, part_rows) in &parts {
        // Retain the existing copy-harmony policy on parts where it won.
        if copy_promoted.contains(part) || part_rows.len() < 200 {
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
            let in_fold = |r: &Row| (flexion_learn::eval::hash(&r.lemma) / div) % 5 == fold;
            let (held, fit): (Vec<_>, Vec<_>) = part_rows.iter().copied().partition(|r| in_fold(r));
            if held.len() < 20 || fit.len() < 100 {
                break;
            }
            let orth = flat_cache.orth(fold);
            let fold_base =
                learn_fold_part(&mut flat_cache, fold, part, &fit, div.saturating_mul(5))?;
            let mut fold_seeds = BTreeSet::new();
            if active_modes.contains(&StemMode::Shared)
                && matches!(fold_base.factored, Some(FactoredRealizer::StemGrammar(_)))
            {
                for &other in parts.keys() {
                    if other == part {
                        continue;
                    }
                    if let Some((_, _, donor_laws)) = flat_cache.get(fold, other)? {
                        fold_seeds.extend(
                            donor_laws
                                .iter()
                                .filter(|l| shared(l))
                                .map(|l| l.change.clone()),
                        );
                    }
                }
            }
            let fold_candidates =
                stem_candidates(orth, part, &fit, &fold_base, &fold_seeds, &active_modes)?;
            let queries = queries_of(&held);
            let mut scoring = BTreeMap::new();
            scoring.insert(part, fold_base);
            let ok = |m: &BTreeMap<&str, Learned<'_>>| {
                answer_b(m, &queries)
                    .iter()
                    .zip(&held)
                    .filter(|(a, r)| right(a.as_deref(), &r.form))
                    .count()
            };
            let base_answers = answer_b(&scoring, &queries);
            let before = base_answers
                .iter()
                .zip(&held)
                .filter(|(a, r)| right(a.as_deref(), &r.form))
                .count();
            let full_is_flat = !learned.get(part).is_some_and(|m| m.factored_primary);
            let flat_only = if full_is_flat {
                fold_flat_answers(&mut flat_cache, fold, part, &held, &queries, &mut scoring)?
            } else {
                None
            };
            let flat_answers = flat_only.as_deref().unwrap_or(&base_answers);
            edge_trials.score(part, &base_answers, flat_answers, &fit, &held);
            let mut dropped = Vec::new();
            for mode in &active_modes {
                let count = if let Some(grammar) = fold_candidates.get(mode) {
                    let Some(target) = scoring.get_mut(part) else {
                        break;
                    };
                    let original = target
                        .factored
                        .replace(FactoredRealizer::StemGrammar(Box::new(grammar.clone())));
                    let primary = target.factored_primary;
                    target.factored_primary |= *mode != StemMode::Shared;
                    let count = ok(&scoring);
                    let Some(target) = scoring.get_mut(part) else {
                        break;
                    };
                    target.factored = original;
                    target.factored_primary = primary;
                    count
                } else if *mode == StemMode::Shared {
                    // The transfer policy is the identity when training this
                    // fold finds no qualifying donor or target StemGrammar.
                    before
                } else {
                    // Promotion requires all 5 folds; a missing fold disqualifies
                    // this mode immediately without waiting for remaining folds.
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
            let pairs = folds.iter().map(|&(b, c, _)| (b, c)).collect::<Vec<_>>();
            let gain: i64 = pairs.iter().map(|&(b, c)| c as i64 - b as i64).sum();
            println!("  {part}: stem CV {mode:?} {folds:?} (base, candidate, rows)");
            if promote_seeded_cv(&pairs, 5) && best.is_none_or(|(n, _)| gain > n) {
                best = Some((gain, *mode));
            }
        }
        if let Some((gain, mode)) = best
            && let Some(base) = learned.get_mut(part)
        {
            let seeds = if mode == StemMode::Shared {
                donors
                    .iter()
                    .filter(|&(&p, _)| p != part)
                    .flat_map(|(_, changes)| changes.iter().cloned())
                    .collect::<BTreeSet<_>>()
            } else {
                BTreeSet::new()
            };
            let only = BTreeSet::from([mode]);
            if let Some(candidate) =
                stem_candidates(orthography, part, part_rows, base, &seeds, &only)?.remove(&mode)
            {
                println!("  {part}: stem CV accepted {mode:?} (+{gain} rows)");
                base.factored = Some(FactoredRealizer::StemGrammar(Box::new(candidate)));
                base.factored_primary |= mode != StemMode::Shared;
                edge_trials.exclude(part);
            }
        }
    }
    let head_selected = heads::select(
        orthography,
        rows,
        &copy_promoted,
        &mut flat_cache,
        &mut learned,
    )?;
    if let Some(edge) = edge_trials.winner() {
        for (&part, model) in &mut learned {
            let head_gain = head_selected.get(part).map(|&(gain, _)| gain);
            if edge_trials.beats_head(edge, part, head_gain)
                && let Some(rs) = parts.get(part)
            {
                println!("  {part}: aligned {edge:?}");
                model.edges = Some(edges::CellRules::learn(edge, rs));
            }
        }
    }
    let densify_skip: BTreeSet<&str> = copy_promoted
        .iter()
        .chain(head_selected.keys())
        .copied()
        .collect();
    let densified = densify::select(
        orthography,
        infer_spelling,
        &parts,
        &densify_skip,
        &mut flat_cache,
        &mut learned,
    )?;
    let mut incumbents: BTreeMap<&str, analogy::Incumbent> = head_selected
        .into_iter()
        .map(|(part, (_, policy))| (part, analogy::Incumbent::Heads(policy)))
        .collect();
    for (part, imputer) in densified {
        incumbents.insert(part, analogy::Incumbent::Densified(imputer));
    }
    analogy::select(
        orthography,
        infer_spelling,
        rows,
        &parts,
        &copy_promoted,
        &incumbents,
        &mut flat_cache,
        &mut learned,
    )?;
    Ok(learned)
}

/// Pure flat-grammar answers on `held` from `flat_cache` for `(fold, part)`,
/// matching the baseline scored by `heads::select`. Returns `None` when
/// `scoring[part]` already evaluated that exact full-fold flat grammar.
fn fold_flat_answers<'c, 's, 'r>(
    flat_cache: &mut FoldFlatCache<'c, 's, 'r>,
    fold: u64,
    part: &'r str,
    held: &[&Row],
    queries: &[Query<'_>],
    scoring: &mut BTreeMap<&'r str, Learned<'_>>,
) -> Result<Option<Vec<Option<String>>>, String> {
    let Some(target) = scoring.get_mut(part) else {
        return Ok(None);
    };
    if target.flat_is_fit {
        let ans = match flat_cache.get(fold, part)? {
            Some((cells, grammar, _)) => predict_flat_rows(grammar, cells, held),
            None => vec![None; held.len()],
        };
        return Ok(Some(ans));
    }
    if target.factored.is_none() {
        return Ok(None);
    }
    let orig_factored = target.factored.take();
    let orig_primary = target.factored_primary;
    target.factored_primary = false;
    let answers = answer_b(scoring, queries);
    if let Some(target) = scoring.get_mut(part) {
        target.factored = orig_factored;
        target.factored_primary = orig_primary;
    }
    Ok(Some(answers))
}

/// How many of `held` a flat grammar alone answers right.
fn flat_right(
    cells: &BTreeMap<String, usize>,
    grammar: &flexion::Grammar<'_, u16, u16, u8>,
    held: &[&Row],
) -> usize {
    predict_flat_rows(grammar, cells, held)
        .iter()
        .zip(held)
        .filter(|(a, r)| right(a.as_deref(), &r.form))
        .count()
}

fn queries_of<'r>(rows: &[&'r Row]) -> Vec<Query<'r>> {
    rows.iter()
        .map(|r| (r.lemma.as_str(), &r.bundle, r.raw.as_str()))
        .collect()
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
    base: &Learned<'s>,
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
        && let Some(FactoredRealizer::StemGrammar(sg)) = &base.factored
    {
        let mut sg = (**sg).clone();
        let changes: Vec<_> = seeds.iter().cloned().collect();
        if sg.endings.set_laws(&changes) {
            result.insert(StemMode::Shared, sg);
        }
    }
    Ok(result)
}

/// Predict from a [`FactoredRealizer`] using a per-(part, lemma) stem cache.
fn predict_factored<'a>(
    part: &'a str,
    lemma: &'a str,
    bundle: &Bundle,
    f: &FactoredRealizer<'_>,
    known: &flexion::Known<'_>,
    stem_tables: &mut BTreeMap<(&'a str, &'a str), Vec<Option<String>>>,
) -> Option<String> {
    let atoms = bundle_atoms(bundle);
    match f {
        FactoredRealizer::Direct(d) => d.predict(lemma, &atoms),
        FactoredRealizer::StemGrammar(sg) => {
            let (ctx, ev) = sg.endings.split(&atoms)?;
            let &at = sg.cells.get(&ctx)?;
            let table = stem_tables.entry((part, lemma)).or_insert_with(|| {
                (sg.grammar.table(lemma, known).into_iter())
                    .map(|c| c.first().map(|c| c.form.clone()))
                    .collect()
            });
            let stem = table.get(at)?.as_deref()?;
            sg.endings.combine(&ctx, &ev, stem)
        }
    }
}

/// System B's answers, from (lemma, bundle) alone.
fn answer_b(learned: &BTreeMap<&str, Learned<'_>>, inputs: &[Query<'_>]) -> Vec<Option<String>> {
    let known = flexion::Known {
        forms: &[],
        inherent: &[],
        full: true,
    };
    let mut tables: BTreeMap<(&str, &str), Vec<Option<String>>> = BTreeMap::new();
    let mut stem_tables: BTreeMap<(&str, &str), Vec<Option<String>>> = BTreeMap::new();
    (inputs.iter())
        .map(|&(lemma, bundle, _)| {
            let part = bundle.part.as_str();
            let l = learned.get(part)?;
            if let Some(form) = l.edges.as_ref().and_then(|e| e.predict(bundle, lemma)) {
                return Some(form);
            }
            if let Some(form) = l.analogy.as_ref().and_then(|a| a.predict(bundle, lemma)) {
                return Some(form);
            }
            if l.factored_primary
                && let Some(f) = &l.factored
                && let Some(ans) =
                    predict_factored(part, lemma, bundle, f, &known, &mut stem_tables)
            {
                return Some(ans);
            }
            if let Some(&at) = l.cells.get(&bundle.canonical) {
                let table = tables.entry((part, lemma)).or_insert_with(|| {
                    (l.grammar.table(lemma, &known).into_iter())
                        .map(|c| c.first().map(|c| c.form.clone()))
                        .collect()
                });
                return table.get(at).cloned().flatten();
            }
            // Zero-shot fallback on unseen feature bundles (skip duplicate call if primary already tried).
            if !l.factored_primary
                && let Some(f) = &l.factored
            {
                return predict_factored(part, lemma, bundle, f, &known, &mut stem_tables);
            }
            None
        })
        .collect()
}

/// Print the same per-part lexeme/cell summary that `learn_flat(..., true)`
/// emits, so cached fold fits preserve identical stdout diagnostics.
fn print_flat_summary(
    part: &str,
    rows: &[&Row],
    cells: &BTreeMap<String, usize>,
    grammar: &flexion::Grammar<'_, u16, u16, u8>,
) {
    let lexemes = rows
        .iter()
        .map(|r| r.lemma.as_str())
        .collect::<BTreeSet<_>>()
        .len();
    if let Some((name, _)) = grammar
        .lemma_cell
        .and_then(|lc| cells.iter().find(|(_, i)| **i == lc))
    {
        println!(
            "  {part}: {lexemes} lexemes, {} cells, lemma cell {name}",
            cells.len()
        );
    } else {
        println!(
            "  {part}: {lexemes} lexemes, {} cells, lemma cell LEMMA (synthetic)",
            cells.len().saturating_add(1)
        );
    }
}

/// Fold-local equivalent of [`learn_part_with`]: expects `rows` to be the
/// exact fit partition of `(fold, part)` in `flat_cache` and reuses the cached
/// full-fold flat grammar whenever the factored-primary 80%-fit shortcut does
/// not trigger.
fn learn_fold_part<'c, 's, 'r>(
    flat_cache: &mut FoldFlatCache<'c, 's, 'r>,
    fold: u64,
    part: &'r str,
    rows: &[&Row],
    holdout_div: u64,
) -> Result<Learned<'c>, String> {
    let orth = flat_cache.orth(fold);
    let (factored, factored_primary, factored_gate, fit_flat) =
        select_factored(orth, part, rows, holdout_div)?;
    let (cells, grammar, laws, flat_is_fit) = if factored_primary
        && factored.is_some()
        && let Some((cells_fit, grammar_fit, laws_fit)) = fit_flat
        && cells_fit.len() > 1000
    {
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
        println!(
            "  {part}: {lexemes} lexemes, {all_cells} cells (factored primary; flat fallback 80%-fit {} cells)",
            cells_fit.len()
        );
        (cells_fit, grammar_fit, laws_fit, true)
    } else if let Some((cells, grammar, laws)) = flat_cache.get(fold, part)? {
        print_flat_summary(part, rows, cells, grammar);
        (cells.clone(), grammar.clone(), laws.clone(), false)
    } else {
        let (cells, out) = learn_flat(orth, part, rows, true)?;
        (cells, out.grammar, out.laws, false)
    };
    Ok(Learned {
        cells,
        grammar,
        laws,
        factored,
        factored_primary,
        factored_gate,
        edges: None,
        analogy: None,
        flat_is_fit,
    })
}

fn learn_part_with<'s>(
    orthography: flexion::Orthography<'s>,
    part: &str,
    rows: &[&Row],
    holdout_div: u64,
) -> Result<Learned<'s>, String> {
    let (factored, factored_primary, factored_gate, fit_flat) =
        select_factored(orthography, part, rows, holdout_div)?;
    // When a refitted compositional realizer won primary on a very large
    // combinatorial cell table (> 1,000 cells), reuse the 80%-split flat
    // grammar as fallback instead of refitting a massive flat relation graph
    // twice.
    let (cells, grammar, laws, flat_is_fit) = if factored_primary
        && factored.is_some()
        && let Some((cells_fit, grammar_fit, laws_fit)) = fit_flat
        && cells_fit.len() > 1000
    {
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
        println!(
            "  {part}: {lexemes} lexemes, {all_cells} cells (factored primary; flat fallback 80%-fit {} cells)",
            cells_fit.len()
        );
        (cells_fit, grammar_fit, laws_fit, true)
    } else {
        let (cells, out) = learn_flat(orthography, part, rows, true)?;
        (cells, out.grammar, out.laws, false)
    };
    Ok(Learned {
        cells,
        grammar,
        laws,
        factored,
        factored_primary,
        factored_gate,
        edges: None,
        analogy: None,
        flat_is_fit,
    })
}

type FlatLearn<'s> = (
    BTreeMap<String, usize>,
    flexion::Grammar<'s, u16, u16, u8>,
    Vec<flexion_learn::laws::Law>,
);
type FactoredPick<'s> = (
    Option<FactoredRealizer<'s>>,
    bool,
    Option<String>,
    Option<FlatLearn<'s>>,
);

/// Finalize the holdout gate decision after refitting on all rows: primary
/// status and `fit_flat` reuse require the refitted model to exist.
fn finalize_factored_pick<M, F>(
    full: Option<M>,
    primary: bool,
    gate_note: Option<String>,
    fit_flat: Option<F>,
) -> (Option<M>, bool, Option<String>, Option<F>) {
    let primary = primary && full.is_some();
    let fit_flat = if primary { fit_flat } else { None };
    (full, primary, gate_note, fit_flat)
}

#[derive(Clone, Copy)]
enum FactoredKind {
    PrefixSlots,
    StemEnding,
    StemGrammar,
}

fn to_samples<'a>(rs: &[&'a Row]) -> Vec<flexion_learn::factor::Sample<'a>> {
    rs.iter()
        .map(|r| flexion_learn::factor::Sample {
            lemma: &r.lemma,
            atoms: bundle_atoms(&r.bundle),
            form: &r.form,
        })
        .collect()
}
fn single_word_cell_count(rs: &[&Row]) -> usize {
    rs.iter()
        .filter(|r| !r.form.contains(' '))
        .map(|r| r.bundle.canonical.as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

/// Select a compositional feature-factored realizer strictly on a 20%
/// lemma-disjoint `.trn` holdout (never reads `.dev` or `.tst`). Each
/// candidate is scored standalone (conservatively, without flat fallback)
/// against `B'` on the exact same held-out rows.
fn select_factored<'s>(
    orthography: flexion::Orthography<'s>,
    part: &str,
    rows: &[&Row],
    holdout_div: u64,
) -> Result<FactoredPick<'s>, String> {
    use flexion_learn::factor::{Factored, PrefixSlots, StemEnding};
    if rows.len() < 200 {
        return Ok((None, false, None, None));
    }
    let (held, fit): (Vec<&Row>, Vec<&Row>) = rows
        .iter()
        .copied()
        .partition(|r| (flexion_learn::eval::hash(&r.lemma) / holdout_div).is_multiple_of(5));
    if held.len() < 30 || fit.len() < 100 {
        return Ok((None, false, None, None));
    }
    let fit_samples = to_samples(&fit);
    let mut cands: Vec<(FactoredKind, FactoredRealizer<'s>)> = Factored::candidates(&fit_samples)
        .into_iter()
        .map(|f| {
            let k = match &f {
                Factored::PrefixSlots(_) => FactoredKind::PrefixSlots,
                Factored::StemEnding(_) => FactoredKind::StemEnding,
            };
            (k, FactoredRealizer::Direct(f))
        })
        .collect();
    let fit_cell_count = single_word_cell_count(&fit);
    if let Some(sg) = StemGrammar::learn(orthography, part, &fit_samples, fit_cell_count)? {
        cands.push((
            FactoredKind::StemGrammar,
            FactoredRealizer::StemGrammar(Box::new(sg)),
        ));
    }
    if cands.is_empty() {
        return Ok((None, false, None, None));
    }

    // Score flat grammar `B'` on the exact same 20% `.trn` holdout.
    let (cells_fit, out_fit) = learn_flat(orthography, part, &fit, false)?;
    let mut b_fit_map = BTreeMap::new();
    b_fit_map.insert(
        part,
        Learned {
            cells: cells_fit,
            grammar: out_fit.grammar,
            laws: out_fit.laws,
            factored: None,
            factored_primary: false,
            factored_gate: None,
            edges: None,
            analogy: None,
            flat_is_fit: true,
        },
    );
    let held_queries: Vec<Query<'_>> = held
        .iter()
        .map(|r| (r.lemma.as_str(), &r.bundle, r.raw.as_str()))
        .collect();
    let b_ans = answer_b(&b_fit_map, &held_queries);
    let b_ok = b_ans
        .iter()
        .zip(&held)
        .filter(|(a, r)| right(a.as_deref(), &r.form))
        .count();
    let fit_flat = b_fit_map.remove(part).map(|l| (l.cells, l.grammar, l.laws));

    let known = flexion::Known {
        forms: &[],
        inherent: &[],
        full: true,
    };
    let mut gate_parts = vec![format!("B'={b_ok}/{}", held.len())];
    let mut best: Option<(FactoredKind, usize)> = None;
    for (kind, cand) in &cands {
        let mut stem_tables = BTreeMap::new();
        let ok = held
            .iter()
            .filter(|r| {
                let pred =
                    predict_factored(part, &r.lemma, &r.bundle, cand, &known, &mut stem_tables);
                right(pred.as_deref(), &r.form)
            })
            .count();
        gate_parts.push(format!("{}={ok}/{}", cand.summary(), held.len()));
        if best.is_none_or(|(_, bok)| ok > bok) {
            best = Some((*kind, ok));
        }
    }
    let gate_note = Some(gate_parts.join(" | "));
    let Some((winner, best_ok)) = best else {
        return Ok((None, false, gate_note, None));
    };
    // Require >= +0.5 pp and at least +3 exact held-out rows to promote to primary.
    let primary = best_ok > b_ok.saturating_add(2)
        && (best_ok as u64).saturating_mul(200)
            >= (b_ok as u64)
                .saturating_mul(200)
                .saturating_add(held.len() as u64);
    let fallback_ok = (best_ok as u64).saturating_mul(2) >= held.len() as u64;
    if !primary && !fallback_ok {
        return Ok((None, false, gate_note, None));
    }
    let all_samples = to_samples(rows);
    let all_cell_count = single_word_cell_count(rows);
    let full = match winner {
        FactoredKind::PrefixSlots => PrefixSlots::learn(&all_samples)
            .map(|p| FactoredRealizer::Direct(Factored::PrefixSlots(Box::new(p)))),
        FactoredKind::StemEnding => StemEnding::learn(&all_samples)
            .map(|s| FactoredRealizer::Direct(Factored::StemEnding(s))),
        FactoredKind::StemGrammar => {
            StemGrammar::learn(orthography, part, &all_samples, all_cell_count)?
                .map(|sg| FactoredRealizer::StemGrammar(Box::new(sg)))
        }
    };
    Ok(finalize_factored_pick(full, primary, gate_note, fit_flat))
}

fn learn_flat<'s>(
    orthography: flexion::Orthography<'s>,
    part: &str,
    rows: &[&Row],
    verbose: bool,
) -> Result<(BTreeMap<String, usize>, learn::Learned<'s>), String> {
    learn_flat_with_harmony(orthography, part, rows, verbose, &[])
}

fn learn_flat_with_harmony<'s>(
    orthography: flexion::Orthography<'s>,
    part: &str,
    rows: &[&Row],
    verbose: bool,
    seed_harmony: &[flexion_learn::laws::Law],
) -> Result<(BTreeMap<String, usize>, learn::Learned<'s>), String> {
    // The cells: the distinct trees, sorted.
    let mut trees: BTreeMap<&str, &[Node]> = BTreeMap::new();
    for r in rows {
        trees.entry(&r.bundle.canonical).or_insert(&r.bundle.tree);
    }
    let cells: BTreeMap<String, usize> = (trees.keys().enumerate())
        .map(|(i, k)| ((*k).to_string(), i))
        .collect();
    // The partial tables by lemma, lemmas in order of first appearance.
    let mut order: Vec<&str> = Vec::new();
    let mut tables: BTreeMap<&str, Vec<Vec<String>>> = BTreeMap::new();
    for r in rows {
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
    if verbose {
        println!(
            "  {part}: {} lexemes, {} cells, lemma cell {}{}",
            entries.len(),
            names.len(),
            names.get(lemma_cell).map_or("", String::as_str),
            if best.is_none() { " (synthetic)" } else { "" }
        );
    }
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
    };
    let out = learn::learn_with_harmony(
        orthography,
        &shape,
        &entries,
        choose::Settings::default(),
        seed_harmony,
    );
    Ok((cells, out))
}

fn diagnose_b(
    orthography: flexion::Orthography<'_>,
    learned: &BTreeMap<&str, Learned<'_>>,
    inputs: &[Query<'_>],
    golds: &[String],
) {
    use flexion_learn::measure::unmarked;
    for (part, l) in learned {
        let g = &l.grammar;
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
        let factored_info = match (&l.factored, l.factored_primary) {
            (Some(f), true) => format!(" factored=PRIMARY({})", f.summary()),
            (Some(f), false) => format!(" factored=fallback({})", f.summary()),
            (None, _) => String::new(),
        };
        if let Some(rules) = &l.edges {
            println!("    primary: aligned {:?}", rules.edge);
        }
        let analogy_info = l
            .analogy
            .as_ref()
            .map_or(String::new(), |a| format!(" analogy={}", a.summary()));
        let flat_tag = if l.flat_is_fit { " flat=80%-fit" } else { "" };
        println!(
            "  [diag {part}] paradigms={} rules={} cues={:?} laws={} relations={} compounds={} heads={} accent={} marks={} prefixes={:?}{flat_tag}{factored_info}{analogy_info}",
            g.paradigms.len(),
            g.paradigm.rules.len(),
            cues,
            l.laws.len(),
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
        for law in &l.laws {
            println!(
                "    law: {law} ({} words, breaks {}: {})",
                law.words,
                law.breaks,
                law.examples.join(", ")
            );
        }
    }
    let known = flexion::Known {
        forms: &[],
        inherent: &[],
        full: true,
    };
    type LemmaRow<'a> = (usize, &'a str, String);
    let mut by_lemma: BTreeMap<(&str, &str), Vec<LemmaRow<'_>>> = BTreeMap::new();
    let (mut top1, mut top3, mut among, mut any_p) = (0usize, 0usize, 0usize, 0usize);
    let (mut unseen, mut in_top3, mut in_cand, mut in_other_p) = (0usize, 0usize, 0usize, 0usize);
    let (mut marks_only, mut accent_only, mut build_gap) = (0usize, 0usize, 0usize);
    let mut gap_samples: Vec<(String, String, String, String)> = Vec::new();
    let mut class_samples: Vec<(String, String, String, String, usize)> = Vec::new();
    for (&(lemma, bundle, raw), gold) in inputs.iter().zip(golds) {
        let part = bundle.part.as_str();
        let Some(at) = learned
            .get(part)
            .and_then(|l| l.cells.get(&bundle.canonical))
            .copied()
        else {
            unseen += 1;
            continue;
        };
        by_lemma
            .entry((part, lemma))
            .or_default()
            .push((at, raw, nfc(gold)));
    }
    let cand_has = |c: &flexion::Candidate<'_>, want: &str| {
        nfc(&c.form) == want || c.also.iter().any(|a| nfc(a) == want)
    };
    for ((part, lemma), rows) in by_lemma {
        let Some(l) = learned.get(part) else {
            continue;
        };
        let table = l.grammar.table(lemma, &known);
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
                        lemma.to_string(),
                        raw.to_string(),
                        gold_nfc,
                        first.to_string(),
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
        // Check each paradigm for this lemma without retaining tables across
        // lemmas; compare accentless letters to match `built_as`'s contract.
        let mut matched = vec![false; misses.len()];
        for p in 0..l.grammar.paradigms.len() {
            if matched.iter().all(|&m| m) {
                break;
            }
            let tbl = l.grammar.built_as(lemma, p);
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
            } else if unmarked(&orthography, first) == unmarked(&orthography, &gold_nfc) {
                marks_only += 1;
            } else if orthography.read(first).letters == orthography.read(&gold_nfc).letters {
                accent_only += 1;
            } else {
                build_gap += 1;
                if gap_samples.len() < 3 {
                    gap_samples.push((
                        lemma.to_string(),
                        raw.to_string(),
                        gold_nfc,
                        first.to_string(),
                    ));
                }
            }
        }
    }
    let rows = golds.len();
    let denom = rows.max(1) as f64;
    let errs = rows.saturating_sub(top1);
    let class_errs = in_top3 + in_cand + in_other_p;
    let factored_parts: Vec<&str> = learned
        .iter()
        .filter(|(_, l)| l.factored.is_some())
        .map(|(&p, _)| p)
        .collect();
    let fit_parts: Vec<&str> = learned
        .iter()
        .filter(|(_, l)| l.flat_is_fit)
        .map(|(&p, _)| p)
        .collect();
    let analogy_parts: Vec<&str> = learned
        .iter()
        .filter(|(_, l)| l.analogy.is_some())
        .map(|(&p, _)| p)
        .collect();
    let any_fit = !fit_parts.is_empty();
    let any_edges = learned.values().any(|l| l.edges.is_some());
    let mut flat_notes: Vec<String> = Vec::new();
    if any_fit {
        flat_notes.push(format!("80%-fit={}", fit_parts.join(",")));
    }
    if !factored_parts.is_empty() {
        flat_notes.push(format!("factored={}", factored_parts.join(",")));
    }
    if any_edges {
        flat_notes.push("aligned primary".to_string());
    }
    if !analogy_parts.is_empty() {
        flat_notes.push(format!("analogy={}", analogy_parts.join(",")));
    }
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
    println!(
        "  [{errors_tag}={errs}] CLASS={class_errs} (in_top3={in_top3}, in_cand={in_cand}, other_paradigm={in_other_p}) | MARKS={marks_only} | ACCENT={accent_only} | BUILD_GAP={build_gap} | {unseen_tag}={unseen}"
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
        let at = format!("{}:2", path.display());
        for text in ["a\tN;SG\ta\n\nb\tN;SG\tb\n", "a\tN;SG\ta\nb\tN;ACC()\tb\n"] {
            assert!(read(text).is_err_and(|e| e.starts_with(&at)), "{text:?}");
        }
    }

    #[test]
    fn failed_refit_never_marks_primary_or_reuses_fit_flat() {
        let (full, primary, gate, flat) =
            finalize_factored_pick::<(), usize>(None, true, Some("gate".into()), Some(123usize));
        assert!(full.is_none());
        assert!(!primary);
        assert_eq!(gate.as_deref(), Some("gate"));
        assert!(flat.is_none());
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

        // Compression guard rejects when raw_cell_count < 2 * stem_ctxs (here 2 * 4 = 8):
        assert!(
            StemGrammar::learn(orth, "V", &v_samples, 7)
                .expect("ok")
                .is_none()
        );

        let sg_v = FactoredRealizer::StemGrammar(Box::new(
            StemGrammar::learn(orth, "V", &v_samples, 15)
                .expect("ok")
                .expect("learns V StemGrammar"),
        ));
        let sg_n = FactoredRealizer::StemGrammar(Box::new(
            StemGrammar::learn(orth, "N", &n_samples, 16)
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
    fn fold_flat_answers_refits_full_fold_when_flat_is_fit() -> Result<(), String> {
        let latin = flexion_configs::by_name("latin").ok_or("no latin")?;
        let s = script::Script::new(&latin.spelling);
        let o = s.orthography();
        let mk = |lemma: &str, raw: &str, form: &str| -> Result<Row, String> {
            Ok(Row {
                lemma: lemma.into(),
                raw: raw.into(),
                bundle: bundle(raw).map_err(|e| e.to_string())?,
                form: form.into(),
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
        let (cells, out) = learn_flat(o, "V", &partial, false)?;
        let mut scoring = BTreeMap::new();
        scoring.insert(
            "V",
            Learned {
                cells,
                grammar: out.grammar,
                laws: out.laws,
                factored: None,
                factored_primary: false,
                factored_gate: None,
                edges: None,
                analogy: None,
                flat_is_fit: true,
            },
        );
        let q_row = mk("sata", "V;FUT", "satar")?;
        let held = [&q_row];
        let qs = queries_of(&held);
        // Pick a fold that excludes none of the three `full` training lemmas so
        // `FoldFlatCache` trains on all 6 rows of `full`.
        let fold = (0..5u64)
            .find(|&f| {
                full.iter()
                    .all(|r| flexion_learn::eval::hash(&r.lemma) % 5 != f)
            })
            .ok_or("no empty fold for 3 lemmas")?;
        let parts = BTreeMap::from([("V", full.clone())]);
        let fold_orths = FoldOrthographies::new(o, None, &full, 1);
        let mut cache = FoldFlatCache::new(&fold_orths, &parts, 1);
        // Partial flat grammar lacks V;FUT, so `answer_b` abstains.
        assert_eq!(answer_b(&scoring, &qs), vec![None]);
        // Because `flat_is_fit` is true, `fold_flat_answers` populates the
        // fold cache on all rows of `full` (matching `heads::select`) and
        // predicts `"satar"`. A repeat lookup hits the cache (`misses == 1`).
        let refit = fold_flat_answers(&mut cache, fold, "V", &held, &qs, &mut scoring)?;
        assert_eq!(refit, Some(vec![Some("satar".to_string())]));
        assert_eq!(cache.misses, 1);
        let again = fold_flat_answers(&mut cache, fold, "V", &held, &qs, &mut scoring)?;
        assert_eq!(again, refit);
        assert_eq!(cache.misses, 1);
        // When `flat_is_fit` is false and `factored` is None, reuse base answers.
        if let Some(m) = scoring.get_mut("V") {
            m.flat_is_fit = false;
        }
        assert_eq!(
            fold_flat_answers(&mut cache, fold, "V", &held, &qs, &mut scoring)?,
            None
        );
        // Verify fold exclusion directly: a lemma with a unique cell assigned
        // to its own fold must be absent from that fold's cached flat model.
        let held_only = mk("zara", "V;PST", "zarad")?;
        let held_fold = flexion_learn::eval::hash(&held_only.lemma) % 5;
        let mut with_held = full.clone();
        with_held.push(&held_only);
        let parts_held = BTreeMap::from([("V", with_held.clone())]);
        let fold_orths_held = FoldOrthographies::new(o, None, &with_held, 1);
        let mut cache_held = FoldFlatCache::new(&fold_orths_held, &parts_held, 1);
        let (cached_cells, _, _) = cache_held
            .get(held_fold, "V")?
            .ok_or("expected cached fold model")?;
        assert!(!cached_cells.contains_key("PST;V"));
        Ok(())
    }
}
