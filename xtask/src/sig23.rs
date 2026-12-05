//! `cargo xtask sig23 <code>`: SIGMORPHON 2023 Part 1, learned from the
//! task's training file alone and scored as the official metric does: exact
//! match after NFC over every row, no answer counted wrong.
//!
//! The predictors read only `(lemma, bundle)` of each scored row; the gold
//! forms are kept apart and joined by row once every answer is made. Two
//! systems on the same data: A, the 2017 affix baseline per cell; B, the
//! flexion learner on the training rows grouped into partial tables. A cell
//! is a distinct canonical feature tree within a part of speech; a bundle no
//! training row has is unseen, and neither system answers it.

use flexion_train::baseline::Baseline;
use flexion_train::extract::{Editors, Lexeme, Of};
use flexion_train::{choose, learn, script};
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
    /// Its top level names no part of speech, or two.
    Part,
}

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Malformed::Unbalanced => "unbalanced parentheses",
            Malformed::EmptyFeature => "an empty feature",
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
            (head, parse_level(inner)?)
        }
    };
    if head.is_empty() {
        return Err(Malformed::EmptyFeature);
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
    let parts: BTreeSet<&str> = (tree.iter())
        .filter(|n| n.args.is_empty() && dimension(&n.head) == "Part")
        .map(|n| n.head.split_once('.').map_or(n.head.as_str(), |(p, _)| p))
        .collect();
    let [part] = parts.into_iter().collect::<Vec<_>>()[..] else {
        return Err(Malformed::Part);
    };
    let part = part.to_string();
    Ok(Bundle {
        part,
        canonical: render(&tree),
        tree,
    })
}

/// The UniMorph dimension a value belongs to (Sylak-Glassman 2016); a value
/// not listed is a dimension of its own.
fn dimension(value: &str) -> &str {
    match value {
        "N" | "V" | "ADJ" | "V.PTCP" | "V.CVB" | "V.MSDR" | "ADV" => "Part",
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
        .filter(|(_, l)| !l.is_empty())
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

fn right(answer: Option<&str>, gold: &str) -> bool {
    answer.is_some_and(|a| nfc(a) == nfc(gold))
}

/// System B for one part of speech: its cells by canonical tree, and its
/// grammar.
struct Learned<'s> {
    cells: BTreeMap<String, usize>,
    grammar: flexion::Grammar<'s, u16, u16, u8>,
}

/// `cargo xtask sig23 <code>`: train on `train` (default
/// `~/.cache/flexion/sigmorphon2023/<code>.trn`), score on `dev` (default
/// `<code>.dev` there), the rows' answers written to `out` if given.
pub fn run(
    code: &str,
    train: Option<PathBuf>,
    dev: Option<PathBuf>,
    out: Option<PathBuf>,
) -> Result<(), String> {
    let started = Instant::now();
    let name = config(code).ok_or(format!("no SIGMORPHON 2023 language {code}"))?;
    let lang = flexion_configs::by_name(name).ok_or(format!("no language {name}"))?;
    let data = super::home().join(".cache/flexion/sigmorphon2023");
    let train = read_rows(&train.unwrap_or_else(|| data.join(format!("{code}.trn"))))?;
    // The predictors' input and the scorer's gold, apart.
    let (inputs, golds): (Vec<(String, Bundle, String)>, Vec<String>) =
        read_rows(&dev.unwrap_or_else(|| data.join(format!("{code}.dev"))))?
            .into_iter()
            .map(|r| ((r.lemma, r.bundle, r.raw), r.form))
            .unzip();

    // The language's spelling, without case folding: the task scores case
    // exactly, and capitals are letters.
    let mut spelling = lang.spelling.clone();
    spelling.fold_case = false;
    let script = script::Script::new(&spelling);
    let orthography = script.orthography();

    let mut parts: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    let mut pairs: BTreeMap<(&str, &str), Vec<(&str, &str)>> = BTreeMap::new();
    for r in &train {
        parts.entry(&r.bundle.part).or_default().push(r);
        pairs
            .entry((&r.bundle.part, &r.bundle.canonical))
            .or_default()
            .push((&r.lemma, &r.form));
    }
    // System A: a baseline per cell.
    let baselines: BTreeMap<(&str, &str), Baseline> = pairs
        .into_iter()
        .map(|(cell, pairs)| (cell, Baseline::learn(pairs)))
        .collect();
    println!("== {code} ({name}): {} training rows", train.len());
    // System B: a grammar per part of speech.
    let mut learned = BTreeMap::new();
    for (part, rows) in &parts {
        learned.insert(*part, learn_part(orthography, part, rows)?);
    }

    // The answers, from (lemma, bundle) alone.
    let known = flexion::Known {
        forms: &[],
        inherent: &[],
        full: true,
    };
    let mut tables: BTreeMap<(&str, &str), Vec<Option<String>>> = BTreeMap::new();
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for (lemma, bundle, _) in &inputs {
        let cell = (bundle.part.as_str(), bundle.canonical.as_str());
        a.push(baselines.get(&cell).map(|base| base.inflect(lemma)));
        b.push(learned.get(cell.0).and_then(|l| {
            let at = *l.cells.get(cell.1)?;
            let table = tables.entry((cell.0, lemma.as_str())).or_insert_with(|| {
                (l.grammar.table(lemma, &known).into_iter())
                    .map(|c| c.first().map(|c| c.form.clone()))
                    .collect()
            });
            table.get(at).cloned().flatten()
        }));
    }

    // The score, the gold joined by row.
    let (ta, tb) = (Tally::of(&a, &golds), Tally::of(&b, &golds));
    let seen = (inputs.iter())
        .filter(|(_, bundle, _)| baselines.contains_key(&(&bundle.part, &bundle.canonical)))
        .count();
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
    let column = |x: &Option<String>| x.clone().unwrap_or_default();
    let mut errors: BTreeMap<&str, (usize, &str, String)> = BTreeMap::new();
    let mut tsv = String::from("row\tbundle\tgold\tA\tB\n");
    for (i, ((((_, _, raw), gold), a), b)) in inputs.iter().zip(&golds).zip(&a).zip(&b).enumerate()
    {
        if !right(b.as_deref(), gold) {
            errors.entry(raw).or_insert((0, gold, column(b))).0 += 1;
        }
        tsv.push_str(&format!(
            "{i}\t{raw}\t{gold}\t{}\t{}\n",
            column(a),
            column(b)
        ));
    }
    let mut commonest: Vec<_> = errors.into_iter().collect();
    commonest.sort_by(|x, y| y.1.0.cmp(&x.1.0).then(x.0.cmp(y.0)));
    for (raw, (n, gold, ours)) in commonest.iter().take(5) {
        println!("  B wrong x{n}: {raw}, e.g. gold {gold}, ours \"{ours}\"");
    }
    if let Some(out) = out {
        std::fs::write(&out, tsv).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    println!("  in {:.1}s", started.elapsed().as_secs_f64());
    Ok(())
}

/// System B for one part of speech: its cells, partial tables and grammar.
fn learn_part<'s>(
    orthography: flexion::Orthography<'s>,
    part: &str,
    rows: &[&Row],
) -> Result<Learned<'s>, String> {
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
        let firsts = tables
            .iter()
            .filter_map(|(l, t)| Some((l, t.get(c)?.first()?)));
        let (has, equal) = firsts.fold((0, 0), |(has, equal), (l, f)| {
            (has + 1, equal + usize::from(key(f) == key(l)))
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
    let lexemes: Vec<Lexeme> = (order.iter().enumerate())
        .filter_map(|(i, &lemma)| {
            Some(Lexeme {
                lemma: lemma.to_string(),
                full: lemma.to_string(),
                key: key(lemma),
                cells: tables.get(lemma)?.clone(),
                inherent: Vec::new(),
                order: i,
                senses: 1,
                source: 0,
                vulgar: false,
                of: Of::Own,
                editors: Editors::default(),
            })
        })
        .collect();
    println!(
        "  {part}: {} lexemes, {} cells, lemma cell {}{}",
        lexemes.len(),
        names.len(),
        names.get(lemma_cell).map_or("", String::as_str),
        if best.is_none() { " (synthetic)" } else { "" }
    );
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
    let grammar = learn::learn(orthography, &shape, &lexemes, choose::Settings::default()).grammar;
    Ok(Learned { cells, grammar })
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
        let (_, written) = canonical("N;ABL(SG;PSS(3,PL))").unwrap();
        assert_eq!(canonical(&written).map(|c| c.1), Ok(written));
        assert_eq!(bundle("N;ACC(PL"), Err(Malformed::Unbalanced));
        assert_eq!(bundle("N;;PL"), Err(Malformed::EmptyFeature));
        assert_eq!(bundle("N;V;PL"), Err(Malformed::Part));
    }

    #[test]
    fn every_row_counts_and_no_answer_is_wrong() {
        let golds = ["é", "b", "c"].map(String::from);
        // A decomposed `é` is right after NFC; a missing answer is wrong.
        let answers = [Some("e\u{301}".to_string()), None, Some("x".to_string())];
        let tally = Tally::of(&answers, &golds);
        assert_eq!(tally, Tally { right: 1, rows: 3 });
        // Fewer answers than rows: the rows without one are wrong.
        assert_eq!(Tally::of(&answers[..1], &golds).rows, 3);
    }
}
