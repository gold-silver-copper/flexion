//! `cargo xtask ud-forms <lang> <file.conllu>... [--out <file.tsv>]`: check
//! `<lang>`'s grammars, learned from every Wiktionary word, against the forms
//! of UD treebanks, which are text Wiktionary did not write. For each token
//! with a lemma and a part of speech the language has a grammar for, the cells
//! whose UD features all hold of it are built for its lemma, and the form is
//! compared with the token's (by key: case and marks aside). Lemmas the
//! dictionary lists show where its tables and the text disagree; others show
//! how the grammar guesses. Disagreements are for reading, not for fixing
//! automatically: the two sources also differ in conventions.

use flexion::{Feats, Inflect, Known, Upos, feat_value, format_feats};
use flexion_train::conllu;
use flexion_train::extract::PosData;
use flexion_train::spec::Language;
use flexion_train::ud;
use flexion_train::{choose, learn, script};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The share (percent) of lemmas seen at least twice that must each keep one
/// state of a feature for it to be lexical: 90, since homographs (`Венера`
/// the planet and the goddess) give some lemmas two.
const LEXICAL: usize = 90;

/// The share (percent) of those lemmas the second commonest kept state must
/// have: a feature nearly every lemma keeps in one default state (`Degree`
/// at `Pos`, `Abbr` not written) is not lexical but a usual state.
const MINOR: usize = 5;

const USAGE: &str = "usage: cargo xtask ud-forms <lang> <file.conllu>... [--out <file.tsv>]";

/// The arguments of `ud-forms` after `<lang>`.
#[derive(Debug, PartialEq, Eq)]
pub struct Args<'a> {
    pub files: Vec<&'a str>,
    pub out: Option<&'a str>,
}

/// Read `<file.conllu>...` and `--out <file.tsv>`; anything starting with
/// `-` is a flag, and a flag's value never starts with `-`.
pub fn parse_args(args: &[String]) -> Result<Args<'_>, String> {
    let (mut files, mut out) = (Vec::new(), None);
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        if !a.starts_with('-') {
            files.push(a.as_str());
            continue;
        }
        if a != "--out" {
            return Err(format!("unknown flag {a}; {USAGE}"));
        }
        let value = rest
            .next()
            .filter(|v| !v.starts_with('-'))
            .ok_or_else(|| format!("{a} needs a value; {USAGE}"))?;
        out = Some(value.as_str());
    }
    if files.is_empty() {
        return Err(USAGE.into());
    }
    Ok(Args { files, out })
}

/// The cells a token with `feats` is in: those none of whose features
/// conflict with the token's (a feature the token does not write fits any
/// value), the ones sharing the most features with it; when none shares one,
/// the only cell that does not conflict, if there is one.
pub fn matching_cells(cells: &[Feats], feats: &[(String, String)]) -> Vec<usize> {
    let shared = |c: &Feats| -> Option<usize> {
        let mut n = 0;
        for (k, v) in c {
            match feat_value(feats, k) {
                Some(x) if x == v => n += 1,
                Some(_) => return None,
                None => {}
            }
        }
        Some(n)
    };
    let fits: Vec<(usize, usize)> = (cells.iter().enumerate())
        .filter_map(|(i, c)| Some((i, shared(c)?)))
        .collect();
    let Some(most) = fits.iter().map(|f| f.1).max() else {
        return Vec::new();
    };
    if most == 0 && fits.len() != 1 {
        return Vec::new();
    }
    fits.iter().filter(|f| f.1 == most).map(|f| f.0).collect()
}

/// How a POS's tokens use a UD feature its cells never name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loose {
    /// One value per lemma (a noun's `Gender`, a verb's `Aspect`): the
    /// lemma's, not the cell's, so ignored.
    Lexical,
    /// Otherwise its commonest state (a value, or not written): only tokens
    /// in it are compared with the cells.
    Usual(Option<String>),
}

/// [`Loose`] for each feature in `tokens` (`(lemma, feats)` of one POS) that
/// no cell in `cells` names. A feature's state on a token is its value or
/// its absence. It is lexical when at least [`LEXICAL`]% of the lemmas seen
/// at least twice keep one state, and the second commonest kept state is
/// kept by at least [`MINOR`]% of the lemmas that keep one (different
/// lemmas keep different states: a
/// noun's `Gender`); otherwise its usual state is the commonest on tokens.
pub fn loose_features<'t>(
    cells: &[Feats],
    tokens: impl Iterator<Item = (&'t str, &'t Feats)> + Clone,
) -> BTreeMap<String, Loose> {
    let named: BTreeSet<&str> = cells.iter().flatten().map(|(k, _)| k.as_str()).collect();
    let keys: BTreeSet<&str> = (tokens.clone())
        .flat_map(|(_, f)| f.iter().map(|(k, _)| k.as_str()))
        .filter(|k| !named.contains(k))
        .collect();
    let mut out = BTreeMap::new();
    for k in keys {
        let mut by_lemma: BTreeMap<&str, (usize, BTreeSet<Option<&str>>)> = BTreeMap::new();
        let mut states: BTreeMap<Option<&str>, usize> = BTreeMap::new();
        for (lemma, feats) in tokens.clone() {
            let v = feat_value(feats, k);
            let e = by_lemma.entry(lemma).or_default();
            e.0 += 1;
            e.1.insert(v);
            *states.entry(v).or_default() += 1;
        }
        let seen = by_lemma.values().filter(|(n, _)| *n >= 2).count();
        let mut kept: BTreeMap<Option<&str>, usize> = BTreeMap::new();
        for (_, vs) in by_lemma.values().filter(|(n, vs)| *n >= 2 && vs.len() == 1) {
            if let Some(&v) = vs.first() {
                *kept.entry(v).or_default() += 1;
            }
        }
        let fixed: usize = kept.values().sum();
        let mut sizes: Vec<usize> = kept.values().copied().collect();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        let second = sizes.get(1).copied().unwrap_or(0);
        if seen > 0 && fixed * 100 >= seen * LEXICAL && second * 100 >= fixed * MINOR {
            out.insert(k.to_string(), Loose::Lexical);
            continue;
        }
        let usual = (states.into_iter())
            .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
            .and_then(|s| s.0.map(str::to_string));
        out.insert(k.to_string(), Loose::Usual(usual));
    }
    out
}

/// Why a token with `form` and `feats` is set aside rather than compared: a
/// form with no letters, an abbreviation (more than one character, ending in
/// `.`), or the features in `loose` it writes otherwise than usual.
pub fn set_aside(
    form: &str,
    loose: &BTreeMap<String, Loose>,
    feats: &[(String, String)],
) -> Option<String> {
    if !form.chars().any(char::is_alphabetic) {
        return Some("no letters".to_string());
    }
    if form.chars().count() > 1 && form.ends_with('.') {
        return Some("abbreviation".to_string());
    }
    unusual(loose, feats)
}

/// Why a token is not compared: every feature in `loose` it writes
/// otherwise than usual (`Animacy=Inan|Variant=Short`), none if none.
fn unusual(loose: &BTreeMap<String, Loose>, feats: &[(String, String)]) -> Option<String> {
    let off: Vec<String> = (loose.iter())
        .filter_map(|(k, l)| match l {
            Loose::Lexical => None,
            Loose::Usual(usual) => {
                let v = feat_value(feats, k);
                (v != usual.as_deref()).then(|| format!("{k}={}", v.unwrap_or("(none)")))
            }
        })
        .collect();
    (!off.is_empty()).then(|| off.join("|"))
}

/// `lemma` without the marks a treebank puts in it: a character that is not
/// alphanumeric (letters and numbers, `is_alphanumeric`), a combining mark, a
/// space, a hyphen or an apostrophe is dropped unless the token's own `form`
/// is written with it. UD Finnish marks a compound's parts with `#`
/// (`kävely#reitti`), which no form has; `Mr.`, `3,000` and Catalan
/// `col·legi` keep theirs.
pub fn lemma_letters(lemma: &str, form: &str) -> String {
    lemma
        .chars()
        .filter(|&c| {
            c.is_alphanumeric()
                || unicode_normalization::char::is_combining_mark(c)
                || matches!(c, ' ' | '-' | '\'' | '’')
                || form.contains(c)
        })
        .collect()
}

/// One part of speech's grammar, its cells' UD features, and the words the
/// dictionary lists (by key, with the lemma as the dictionary writes it).
struct Part<'g> {
    grammar: &'g dyn Inflect,
    cells: Vec<Feats>,
    listed: BTreeMap<String, String>,
    loose: BTreeMap<String, Loose>,
}

/// What the grammar builds for a lemma in some cells: the keys of each cell's
/// first reading's forms, and of every candidate's.
#[derive(Clone, Default)]
struct Built {
    first: Vec<String>,
    any: Vec<String>,
    shown: String,
}

#[derive(Default)]
struct Tally {
    tokens: usize,
    first: usize,
    any: usize,
}

impl Tally {
    /// Count a token whose text form is `form` against what was `built`:
    /// a hit when its first reading gives the form (or any candidate does,
    /// for `any`); building nothing is a miss. Whether it was a hit.
    fn add(&mut self, built: &Built, form: &str) -> bool {
        let first = built.first.iter().any(|f| f == form);
        self.tokens += 1;
        self.first += usize::from(first);
        self.any += usize::from(built.any.iter().any(|f| f == form));
        first
    }
}

pub fn run(lang: &Language, data: &[PosData], args: &Args<'_>) -> Result<(), String> {
    let mut sentences = Vec::new();
    for f in &args.files {
        sentences.extend(conllu::read_file(Path::new(f), None)?);
    }
    let script = script::Script::new(&lang.spelling);
    let o = script.orthography();
    let settings = choose::Settings::default();
    let marks = flexion_train::marks(lang, &o, data, |_| true, settings)?;

    let mut learned = Vec::new();
    for (part, d) in lang.parts.iter().zip(data) {
        let Some(upos) = ud::part_upos(part.name) else {
            continue;
        };
        if d.lexemes.is_empty() {
            continue;
        }
        let mut shape = flexion_train::shape(lang, part)?;
        if let Some(m) = &marks {
            shape.marks = Some(m.of(part.name));
        }
        let g = learn::learn(o, &shape, &d.lexemes, settings);
        let cells = ud::cell_ud_feats(lang, part)?;
        let mut listed = BTreeMap::new();
        for l in &d.lexemes {
            listed
                .entry(o.key(&o.read(&l.lemma).letters))
                .or_insert_with(|| l.full.clone());
        }
        learned.push((upos, g, cells, listed));
    }
    let all: Vec<&conllu::Token> = sentences.iter().flat_map(|s| &s.tokens).collect();
    let mut parts: BTreeMap<Upos, Part<'_>> = BTreeMap::new();
    for (upos, g, cells, listed) in &learned {
        if parts.contains_key(upos) {
            println!("(a second grammar for {} is not checked)", upos.as_str());
            continue;
        }
        let of_pos = (all.iter())
            .filter(|t| t.upos == *upos)
            .filter_map(|t| Some((t.lemma.as_deref()?, &t.feats)));
        parts.insert(
            *upos,
            Part {
                grammar: &g.grammar,
                cells: cells.clone(),
                listed: listed.clone(),
                loose: loose_features(cells, of_pos),
            },
        );
    }

    let key = |w: &str| o.key(&o.read(w).letters);
    let mut tally: BTreeMap<(Upos, bool), Tally> = BTreeMap::new();
    let mut unmapped: BTreeMap<(Upos, String), usize> = BTreeMap::new();
    let mut aside_by: BTreeMap<(Upos, String), usize> = BTreeMap::new();
    let mut wrong: BTreeMap<(Upos, bool, String, String, String, String), usize> = BTreeMap::new();
    let mut built: BTreeMap<(Upos, String, Vec<usize>), Built> = BTreeMap::new();
    let mut nothing: BTreeMap<(Upos, bool), usize> = BTreeMap::new();
    let (mut tokens, mut no_lemma, mut no_grammar) = (0usize, 0usize, 0usize);
    for t in &all {
        tokens += 1;
        let Some(part) = parts.get(&t.upos) else {
            no_grammar += 1;
            continue;
        };
        let Some(lemma) = &t.lemma else {
            no_lemma += 1;
            continue;
        };
        if let Some(why) = set_aside(&t.form, &part.loose, &t.feats) {
            *aside_by.entry((t.upos, why)).or_default() += 1;
            continue;
        }
        let cells = matching_cells(&part.cells, &t.feats);
        if cells.is_empty() {
            *unmapped
                .entry((t.upos, format_feats(&t.feats)))
                .or_default() += 1;
            continue;
        }
        // A treebank's marks inside a lemma (UD Finnish `kävely#reitti`, a
        // compound's parts) are not the word's letters.
        let lemma = &lemma_letters(lemma, &t.form);
        if lemma.is_empty() {
            no_lemma += 1;
            continue;
        }
        let lemma_key = key(lemma);
        let listed = part.listed.get(&lemma_key);
        // The word built: the dictionary's spelling of a listed lemma (every
        // mark written), else the treebank's.
        let (word, known) = match listed {
            Some(full) => (
                full.as_str(),
                Known {
                    full: true,
                    ..Known::default()
                },
            ),
            None => (lemma.as_str(), Known::default()),
        };
        let b = built
            .entry((t.upos, word.to_string(), cells.clone()))
            .or_insert_with(|| {
                let mut b = Built::default();
                let mut shown = Vec::new();
                for &c in &cells {
                    let cands = part.grammar.candidates(word, c, &known);
                    if let Some(first) = cands.first() {
                        b.first.extend(
                            std::iter::once(&first.form)
                                .chain(&first.also)
                                .map(|f| key(f)),
                        );
                        shown.push(first.form.clone());
                    }
                    b.any.extend(
                        (cands.iter())
                            .flat_map(|c| std::iter::once(&c.form).chain(&c.also))
                            .map(|f| key(f)),
                    );
                }
                b.shown = if shown.is_empty() {
                    "(nothing)".to_string()
                } else {
                    shown.join("/")
                };
                b
            })
            .clone();
        let form = key(&t.form);
        let e = tally.entry((t.upos, listed.is_some())).or_default();
        // Building nothing is a miss like building the wrong form; it is
        // also counted apart.
        if b.first.is_empty() {
            *nothing.entry((t.upos, listed.is_some())).or_default() += 1;
        }
        if !e.add(&b, &form) {
            *wrong
                .entry((
                    t.upos,
                    listed.is_some(),
                    lemma_key,
                    format_feats(&t.feats),
                    form,
                    b.shown,
                ))
                .or_default() += 1;
        }
    }

    let checked: usize = tally.values().map(|t| t.tokens).sum();
    let unmapped_n: usize = unmapped.values().sum();
    let aside_n: usize = aside_by.values().sum();
    let nothing_n: usize = nothing.values().sum();
    println!(
        "UD form audit — {} ({} sentences, {tokens} tokens; {checked} checked, {aside_n} set aside, {unmapped_n} in no cell, {nothing_n} of them the grammar built nothing for, {no_lemma} with no lemma, {no_grammar} of a POS with no grammar)",
        lang.display,
        sentences.len(),
    );
    println!();
    println!(
        "{:<8} {:<9} {:>8} {:>9} {:>9}",
        "POS", "lemma", "tokens", "top-1", "any cand"
    );
    for ((upos, listed), t) in &tally {
        let pct = |n: usize| 100.0 * n as f64 / t.tokens.max(1) as f64;
        println!(
            "{:<8} {:<9} {:>8} {:>8.2}% {:>8.2}%",
            upos.as_str(),
            if *listed { "listed" } else { "unlisted" },
            t.tokens,
            pct(t.first),
            pct(t.any)
        );
    }
    let mut aside: Vec<_> = aside_by.iter().collect();
    aside.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    println!(
        "\nSet aside (no letters, abbreviation, or a feature no cell names not in its usual state):"
    );
    for ((upos, why), n) in &aside {
        println!("  {n:>6}  {} {why}", upos.as_str());
    }
    for (upos, part) in &parts {
        let lexical: Vec<&str> = (part.loose.iter())
            .filter(|(_, l)| **l == Loose::Lexical)
            .map(|(k, _)| k.as_str())
            .collect();
        if !lexical.is_empty() {
            println!(
                "  ({} ignores lexical {})",
                upos.as_str(),
                lexical.join(", ")
            );
        }
    }
    let mut by_count: Vec<_> = unmapped.iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    println!("\nIn no cell:");
    for ((upos, feats), n) in &by_count {
        println!("  {n:>6}  {} {feats}", upos.as_str());
    }
    if !nothing.is_empty() {
        println!(
            "\nThe grammar built nothing (misses, included above; grammar_form `(nothing)` in the TSV):"
        );
        for ((upos, listed), n) in &nothing {
            let which = if *listed { "listed" } else { "unlisted" };
            println!("  {n:>6}  {} {which}", upos.as_str());
        }
    }
    let mut rows: Vec<_> = wrong.iter().collect();
    rows.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    println!("\nCommonest disagreements on listed lemmas (top 25):");
    for ((upos, _, lemma, feats, form, shown), n) in rows.iter().filter(|r| r.0.1).take(25) {
        println!(
            "  {n:>5}  {} {lemma} [{feats}]: text {form}, grammar {shown}",
            upos.as_str()
        );
    }
    if let Some(out) = args.out {
        let mut tsv = String::from(
            "kind\tupos\tlemma_listed\tlemma\tfeats\ttext_form\tgrammar_form\ttokens\n",
        );
        for ((upos, listed, lemma, feats, form, shown), n) in &rows {
            tsv.push_str(&format!(
                "wrong\t{}\t{listed}\t{lemma}\t{feats}\t{form}\t{shown}\t{n}\n",
                upos.as_str()
            ));
        }
        for ((upos, feats), n) in &by_count {
            tsv.push_str(&format!(
                "no-cell\t{}\t\t\t{feats}\t\t\t{n}\n",
                upos.as_str()
            ));
        }
        for ((upos, why), n) in &aside {
            tsv.push_str(&format!(
                "set-aside\t{}\t\t\t{why}\t\t\t{n}\n",
                upos.as_str()
            ));
        }
        std::fs::write(out, tsv).map_err(|e| format!("{out}: {e}"))?;
        eprintln!("wrote {out}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion::parse_feats;

    #[test]
    fn a_token_takes_the_non_conflicting_cells_that_share_the_most_features() {
        let cells: Vec<Feats> = [
            "Animacy=Anim|Case=Acc|Gender=Masc",
            "Animacy=Inan|Case=Acc|Gender=Masc",
            "Animacy=Anim|Case=Gen|Gender=Masc",
            "Animacy=Inan|Case=Gen|Gender=Masc",
            "Gender=Masc|Variant=Short",
        ]
        .iter()
        .map(|f| parse_feats(f))
        .collect();
        let at = |f: &str| matching_cells(&cells, &parse_feats(f));
        // A feature the token does not write (Animacy off the accusative)
        // fits either value; the short form shares less and loses.
        assert_eq!(at("Case=Gen|Gender=Masc|Number=Sing"), vec![2, 3]);
        assert_eq!(at("Animacy=Inan|Case=Acc|Gender=Masc"), vec![1]);
        // Every cell conflicts: no cell.
        assert_eq!(at("Case=Gen|Gender=Fem"), Vec::<usize>::new());
        // Sharing nothing, the only cell that does not conflict counts ...
        let adverb: Vec<Feats> = ["", "Degree=Cmp"].iter().map(|f| parse_feats(f)).collect();
        assert_eq!(matching_cells(&adverb, &parse_feats("Degree=Pos")), vec![0]);
        // ... but not one of several.
        let two: Vec<Feats> = ["Case=Nom", "Number=Plur"]
            .iter()
            .map(|f| parse_feats(f))
            .collect();
        assert_eq!(
            matching_cells(&two, &parse_feats("Degree=Pos")),
            Vec::<usize>::new()
        );
    }

    /// `n` lemmas `{stem}{i}`, each seen twice with `feats(i)` both times.
    fn kept(stem: &str, n: usize, feats: impl Fn(usize) -> &'static str) -> Vec<(String, Feats)> {
        (0..n)
            .flat_map(|i| std::iter::repeat_n((format!("{stem}{i}"), parse_feats(feats(i))), 2))
            .collect()
    }

    fn loose_of(toks: &[(String, Feats)]) -> BTreeMap<String, Loose> {
        let cells: Vec<Feats> = ["Case=Nom", "Case=Gen"]
            .iter()
            .map(|f| parse_feats(f))
            .collect();
        loose_features(&cells, toks.iter().map(|(l, f)| (l.as_str(), f)))
    }

    #[test]
    fn a_feature_is_lexical_when_lemmas_keep_different_states_of_it() {
        // Gender: each lemma keeps one, and lemmas keep different ones.
        let gender = kept("n", 20, |i| {
            if i < 12 {
                "Case=Nom|Gender=Masc"
            } else {
                "Case=Nom|Gender=Fem"
            }
        });
        assert_eq!(loose_of(&gender).get("Gender"), Some(&Loose::Lexical));
        assert_eq!(loose_of(&gender).get("Case"), None);

        // Degree: nearly every lemma keeps `Pos`, one also has `Cmp`. That is
        // a usual state, not a lexical feature, so comparatives are set aside.
        let mut degree = kept("a", 19, |_| "Case=Nom|Degree=Pos");
        degree.extend([
            ("b".to_string(), parse_feats("Case=Nom|Degree=Pos")),
            ("b".to_string(), parse_feats("Case=Gen|Degree=Cmp")),
        ]);
        let loose = loose_of(&degree);
        assert_eq!(loose.get("Degree"), Some(&Loose::Usual(Some("Pos".into()))));
        assert_eq!(
            unusual(&loose, &parse_feats("Case=Gen|Degree=Cmp")).as_deref(),
            Some("Degree=Cmp")
        );
        assert_eq!(unusual(&loose, &parse_feats("Case=Gen|Degree=Pos")), None);

        // Abbr: one lemma of thirty keeps `Yes`, the rest keep it unwritten.
        let abbr = kept("w", 30, |i| {
            if i == 0 {
                "Abbr=Yes|Case=Nom"
            } else {
                "Case=Nom"
            }
        });
        let loose = loose_of(&abbr);
        assert_eq!(loose.get("Abbr"), Some(&Loose::Usual(None)));
        assert_eq!(
            unusual(&loose, &parse_feats("Abbr=Yes|Case=Nom")).as_deref(),
            Some("Abbr=Yes")
        );
    }

    #[test]
    fn lexical_needs_ninety_percent_of_lemmas_to_keep_one_state() {
        // Ten lemmas seen twice: `k` of them mix `X=A` and `X=B`, the rest
        // keep `A` or `B`.
        let mixed = |k: usize| {
            let mut toks = kept("m", 10 - k, |i| {
                if i % 2 == 0 {
                    "Case=Nom|X=A"
                } else {
                    "Case=Nom|X=B"
                }
            });
            for i in 0..k {
                toks.push((format!("x{i}"), parse_feats("Case=Nom|X=A")));
                toks.push((format!("x{i}"), parse_feats("Case=Nom|X=B")));
            }
            loose_of(&toks).get("X").cloned()
        };
        assert_eq!(mixed(1), Some(Loose::Lexical));
        assert!(matches!(mixed(2), Some(Loose::Usual(_))));
    }

    #[test]
    fn letterless_forms_and_abbreviations_are_set_aside_first() {
        let loose = BTreeMap::from([("Degree".to_string(), Loose::Usual(Some("Pos".into())))]);
        let pos = parse_feats("Degree=Pos");
        assert_eq!(
            set_aside("2010", &loose, &pos).as_deref(),
            Some("no letters")
        );
        assert_eq!(
            set_aside("млн.", &loose, &parse_feats("Degree=Cmp")).as_deref(),
            Some("abbreviation")
        );
        assert_eq!(
            set_aside("лучше", &loose, &parse_feats("Degree=Cmp")).as_deref(),
            Some("Degree=Cmp")
        );
        assert_eq!(set_aside("я", &loose, &pos), None);
        assert_eq!(set_aside(".", &loose, &pos).as_deref(), Some("no letters"));
    }

    #[test]
    fn building_nothing_is_a_miss_in_the_denominator() {
        let mut t = Tally::default();
        let hit = Built {
            first: vec!["дома".into()],
            any: vec!["дома".into(), "домы".into()],
            shown: "дома".into(),
        };
        assert!(t.add(&hit, "дома"));
        assert!(!t.add(&Built::default(), "дома"));
        assert!(!t.add(&hit, "домы"));
        assert_eq!((t.tokens, t.first, t.any), (3, 1, 2));
    }

    #[test]
    fn a_lemma_drops_only_the_marks_its_form_is_not_written_with() {
        // UD Finnish compound marks: no form has them.
        assert_eq!(
            lemma_letters("kävely#reitti", "kävelyreitillä"),
            "kävelyreitti"
        );
        // What the form is written with stays, letter or not.
        assert_eq!(lemma_letters("Mr.", "Mr."), "Mr.");
        assert_eq!(lemma_letters("3,000", "3,000"), "3,000");
        assert_eq!(lemma_letters("col·legi", "col·legis"), "col·legi");
        // Letters, numbers, combining marks, spaces, hyphens, apostrophes stay.
        assert_eq!(lemma_letters("вода\u{301}", "воды"), "вода\u{301}");
        assert_eq!(lemma_letters("λο\u{301}γος", "λόγου"), "λο\u{301}γος");
        assert_eq!(lemma_letters("aujourd'hui", "aujourd'hui"), "aujourd'hui");
        assert_eq!(lemma_letters("jean-pierre", "jean-pierre"), "jean-pierre");
        assert_eq!(lemma_letters("2010", "2010"), "2010");
        // Nothing left: the caller counts it as no lemma.
        assert_eq!(lemma_letters("#", "x"), "");
    }

    #[test]
    fn ud_forms_args_need_a_file_and_take_only_out() {
        let parse = |line: &str| {
            let args: Vec<String> = line.split_whitespace().map(String::from).collect();
            parse_args(&args).map(|a| (a.files.len(), a.out.map(String::from)))
        };
        assert_eq!(parse("a b --out x.tsv"), Ok((2, Some("x.tsv".into()))));
        for bad in ["", "--out x", "a --out", "a --out -x", "a -x"] {
            assert!(parse(bad).is_err(), "{bad:?} accepted");
        }
    }
}
