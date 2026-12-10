//! System W for `cargo xtask sig23 <code> --wiktionary`: Wiktionary-trained
//! grammars without scored lemmas, with UniMorph bundles mapped by voting.

use super::{Query, Row, nfc};
use flexion::Orthography;
use flexion_train::corpus::Corpus;
use flexion_train::eval::TEST;
use flexion_train::extract::{Lexeme, PosData};
use flexion_train::spec::{Language, PartOfSpeech};
use flexion_train::{choose, marks::LanguageMarks, script};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

type Mapped<'l, 'a> = (&'a str, &'l PartOfSpeech, BTreeMap<String, Choice>);
/// Per row, `None` where its bundle is unmapped, else W's answer; and the data.
pub(super) type Answers = (Vec<Option<Option<String>>>, Vec<PosData>);
type Prepared<'l, 'a> = (Vec<PosData>, Vec<Mapped<'l, 'a>>, Option<LanguageMarks>);

pub(super) fn key_of(o: &Orthography<'_>, w: &str) -> String {
    let low = o.folds_case().then(|| o.lowercase_str(w));
    o.key(&o.read(&o.initial_only(low.as_deref().unwrap_or(w))).letters)
}

/// A bundle's chosen cell: most matching rows, then NFC-exact, then cell index.
#[derive(Debug, PartialEq)]
struct Choice {
    cell: usize,
    votes: usize,
    runner: Option<usize>,
    /// Votes on rows distinguishing `cell` and `runner`.
    apart: (usize, usize),
}

impl Choice {
    /// Fewer than 3 distinguishing rows, or winner has fewer than 2x runner-up.
    fn narrow(&self) -> bool {
        self.runner.is_some()
            && (self.apart.0 + self.apart.1 < 3 || self.apart.0 < 2 * self.apart.1)
    }
}

fn pick(rs: &[BTreeMap<usize, bool>]) -> Option<Choice> {
    let mut cnt: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for (&c, &ex) in rs.iter().flatten() {
        let n = cnt.entry(c).or_default();
        *n = (n.0 + 1, n.1 + usize::from(ex));
    }
    let mut r: Vec<_> = cnt.into_iter().collect();
    r.sort_by_key(|&(c, (v, e))| (Reverse(v), Reverse(e), c));
    let &(cell, (votes, _)) = r.first()?;
    let runner = r.get(1).map(|&(c, _)| c);
    let only = |a, b| {
        rs.iter()
            .filter(|m| m.contains_key(&a) && !m.contains_key(&b))
            .count()
    };
    let apart = runner.map_or((0, 0), |u| (only(cell, u), only(u, cell)));
    Some(Choice {
        cell,
        votes,
        runner,
        apart,
    })
}

/// Vote `bundle -> Choice` from `.trn` `(lemma, bundle, form)` rows over
/// retained `lexemes`.
fn choose_cells<'a>(
    o: &Orthography<'_>,
    rows: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
    lexemes: &[Lexeme],
) -> BTreeMap<String, Choice> {
    let mut by_key: BTreeMap<&str, Vec<&Lexeme>> = BTreeMap::new();
    for l in lexemes {
        by_key.entry(l.key.as_str()).or_default().push(l);
    }
    let mut voted: BTreeMap<&str, Vec<BTreeMap<usize, bool>>> = BTreeMap::new();
    for (lemma, bundle, form) in rows {
        let lk = key_of(o, lemma);
        if let Some(ms) = by_key.get(lk.as_str()) {
            let (ef, fk, mut hit) = (nfc(form), key_of(o, form), BTreeMap::new());
            for (c, fs) in ms.iter().flat_map(|l| l.cells.iter().enumerate()) {
                let ex = fs.iter().any(|f| nfc(f) == ef);
                if ex || fs.iter().any(|f| key_of(o, f) == fk) {
                    *hit.entry(c).or_insert(false) |= ex;
                }
            }
            if !hit.is_empty() {
                voted.entry(bundle).or_default().push(hit);
            }
        }
    }
    voted
        .into_iter()
        .filter_map(|(b, r)| Some((b.into(), pick(&r)?)))
        .collect()
}

/// Drop scored lexemes across all parts, verify retained data and counts,
/// map each training part from retained lexemes, and learn marks on them.
fn prepare<'l, 'a>(
    lang: &'l Language,
    o: &Orthography<'_>,
    mut data: Vec<PosData>,
    train: impl IntoIterator<Item = (&'a str, &'a str, &'a str, &'a str)>,
    scored_lemmas: impl IntoIterator<Item = &'a str>,
    st: choose::Settings,
    log: &mut Vec<String>,
) -> Result<Prepared<'l, 'a>, String> {
    let scored: BTreeSet<String> = scored_lemmas.into_iter().map(|l| key_of(o, l)).collect();
    let (mut before, mut after, mut dropped, mut per) = (0, 0, 0, Vec::with_capacity(data.len()));
    for (i, pos) in data.iter_mut().enumerate() {
        let b = pos.lexemes.len();
        let d = pos
            .lexemes
            .iter()
            .filter(|l| scored.contains(&l.key))
            .count();
        pos.lexemes.retain(|l| !scored.contains(&l.key));
        let a = pos.lexemes.len();
        if b.checked_sub(a) != Some(d) || pos.lexemes.iter().any(|l| scored.contains(&l.key)) {
            return Err("W holdout: retained data check failed".into());
        }
        (before, after, dropped) = (before + b, after + a, dropped + d);
        let p = lang.parts.get(i).map_or("?", |p| p.name);
        per.push(format!("{p} {b}->{a} (-{d})"));
    }
    let (nk, pp) = (scored.len(), per.join(", "));
    log.push(format!(
        "  W holdout: {nk} scored keys, {before}->{after} lexemes (dropped {dropped}): {pp}"
    ));
    let mut by_part: BTreeMap<&str, Vec<(&str, &str, &str)>> = BTreeMap::new();
    for (up, l, b, f) in train {
        by_part.entry(up).or_default().push((l, b, f));
    }
    let mut mapped = Vec::new();
    for (up, rows) in by_part {
        let name = match up {
            "N" => "noun",
            "V" => "verb",
            "ADJ" => "adjective",
            "ADV" => "adverb",
            _ => "",
        };
        let Some((part, pos)) = lang.parts.iter().zip(&data).find(|(p, _)| p.name == name) else {
            log.push(format!("  W {up}: not in config (unmapped)"));
            continue;
        };
        let choices = choose_cells(o, rows.iter().copied(), &pos.lexemes);
        let na = rows.iter().map(|r| r.1).collect::<BTreeSet<_>>().len();
        let nw = choices.values().filter(|c| c.narrow()).count();
        let (nm, pn) = (choices.len(), part.name);
        log.push(format!("  W {up} -> {pn}: {nm}/{na} mapped ({nw} narrow)"));
        if nw > 0 {
            let names = flexion_train::shape(lang, part)?.names;
            let cn = |c: usize| names.get(c).map_or("?", String::as_str);
            for (b, c) in choices.iter().filter(|(_, c)| c.narrow()) {
                let (r, (w, l), v, w1) = (c.runner.map_or("", cn), c.apart, c.votes, cn(c.cell));
                log.push(format!(
                    "    narrow: {b} -> {w1} ({v} votes; vs {r} apart {w}:{l})"
                ));
            }
        }
        if !choices.is_empty() {
            mapped.push((up, part, choices));
        }
    }
    let marks = (!mapped.is_empty())
        .then(|| flexion_train::marks(lang, o, &Corpus::new(lang, &data)?.all(TEST), st))
        .transpose()?
        .flatten();
    Ok((data, mapped, marks))
}

/// Learn Wiktionary grammars from `data` without the `drop` lemmas, mapped
/// from `train`; per row, `None` where its bundle is unmapped, else the
/// answer; and `data` without them.
pub(super) fn run<'a>(
    lang: &Language,
    data: Vec<PosData>,
    train: &[&'a Row],
    inputs: &[Query<'_>],
    drop: impl IntoIterator<Item = &'a str>,
    log: &mut Vec<String>,
) -> Result<Answers, String> {
    let script = script::Script::new(&lang.spelling);
    let (o, st) = (script.orthography(), choose::Settings::default());
    let tr = train
        .iter()
        .map(|r| (&*r.bundle.part, &*r.lemma, &*r.bundle.canonical, &*r.form));
    let (data, mapped_parts, marks) = prepare(lang, &o, data, tr, drop, st, log)?;
    let all = Corpus::new(lang, &data)?.all(TEST);
    let (known, mref) = (flexion::Known::default(), marks.as_ref());
    let mut answers: Vec<Option<Option<String>>> = vec![None; inputs.len()];
    for (up, part, ch) in mapped_parts {
        let mut rows: Vec<_> = (inputs.iter().zip(&mut answers))
            .filter_map(|((l, b, _), s)| {
                (b.part == up)
                    .then(|| ch.get(&b.canonical))
                    .flatten()
                    .map(|c| (*l, c.cell, s))
            })
            .collect();
        if !rows.is_empty() {
            let g = flexion_train::learn_part(lang, part, &all, o, mref, st)?.grammar;
            let mut cache: BTreeMap<&str, Vec<Vec<flexion::Candidate<'_>>>> = BTreeMap::new();
            for (l, cell, slot) in &mut rows {
                let t = cache.entry(*l).or_insert_with(|| g.table(l, &known));
                **slot = Some(t.get(*cell).and_then(|v| v.first()).map(|x| x.form.clone()));
            }
        }
    }
    let mut un: BTreeMap<&str, usize> = BTreeMap::new();
    for ((_, _, raw), _) in inputs.iter().zip(&answers).filter(|(_, a)| a.is_none()) {
        *un.entry(*raw).or_default() += 1;
    }
    let mut top: Vec<_> = un.into_iter().collect();
    top.sort_by_key(|&(b, n)| (Reverse(n), b));
    top.truncate(8);
    let u: Vec<_> = top.iter().map(|(b, n)| format!("{b} {n}")).collect();
    let (cov, u) = (answers.iter().flatten().count(), u.join(", "));
    log.push(format!(
        "  W coverage {cov}/{} rows; unmapped: {u}",
        inputs.len()
    ));
    Ok((answers, data))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use flexion_train::extract::{Editors, Of};
    use flexion_train::spec::Spelling;

    pub(in crate::sig23) fn lex(key: &str, cells: &[&str], of: Of) -> Lexeme {
        Lexeme {
            lemma: key.into(),
            full: key.into(),
            key: key.into(),
            cells: cells.iter().map(|&f| vec![f.into()]).collect(),
            inherent: vec![],
            order: 0,
            senses: 1,
            source: 0,
            vulgar: false,
            of,
            editors: Editors::default(),
            links: Vec::new(),
        }
    }

    #[test]
    fn choose_cells_ranks_by_rows_then_exact_then_cell_and_flags_narrow() {
        let sp = Spelling {
            case: Some(&[]),
            vowels: "aeiou",
            ..Spelling::default()
        };
        let s = script::Script::new(&sp);
        let ls = [
            lex("walk", &["walk", "walked", "walked"], Of::Own),
            lex("sing", &["sing", "sang", "sung"], Of::Own),
            lex("ring", &["ring", "rang", "rung"], Of::Own),
            lex("drink", &["drink", "drank", "drunk"], Of::Own),
        ];
        // Majority over syncretism, cell tie, case-fold, 3 key-only > 2 exact, exact tie-break, abstention.
        let raw = "walk,PST,walked|sing,PST,sang|ring,PST,rang|drink,PST,drank|\
            sing,TIE,sang|ring,TIE,rung|sing,PRS,SING|\
            walk,MAJ,WALK|sing,MAJ,SING|ring,MAJ,RING|sing,MAJ,sang|ring,MAJ,rang|\
            sing,EX,SANG|ring,EX,rung|walk,NEG,don't walk|sing,NEG,";
        let rows = raw.split('|').filter_map(|r| {
            let mut p = r.split(',');
            Some((p.next()?, p.next()?, p.next()?))
        });
        let map = choose_cells(&s.orthography(), rows, &ls);
        let at = |b: &str| map.get(b).map(|c| (c.cell, c.narrow()));
        let pst = map.get("PST").map(|c| (c.votes, c.apart));
        assert_eq!((at("PST"), pst), (Some((1, false)), Some((4, (3, 0)))));
        assert_eq!((at("TIE"), at("PRS")), (Some((1, true)), Some((0, false))));
        assert_eq!((at("MAJ"), at("EX")), (Some((0, true)), Some((2, true))));
        assert_eq!(at("NEG"), None);
    }

    #[test]
    fn holdout_excludes_scored_keys_from_mapping_and_marks() -> Result<(), String> {
        let latin = flexion_configs::by_name("latin").ok_or("no latin")?;
        let s = script::Script::new(&latin.spelling);
        let o = s.orthography();
        let p = |n| latin.parts.iter().position(|p| p.name == n);
        let (ni, vi) = (p("noun").ok_or("n")?, p("verb").ok_or("v")?);
        let scored = ["Walk", "ca\u{304}nt", "drop"];
        let mut data = vec![PosData::default(); latin.parts.len()];
        data[ni].lexemes = vec![
            // `babditus` conflicts with `bābditus`, so pre-retain `drop` abstains on `babd`.
            lex("drop", &["drop", "xebditus", "babditus"], Of::Own),
            lex("keep", &["keep", "xebditus"], Of::Own),
            lex("xebditus", &["xebditus", "bābditus"], Of::Form),
            lex("other", &["other", "bābdita"], Of::Own),
            lex("musa", &["mūsa"], Of::Own),
            lex("baba", &["baba"], Of::Own),
        ];
        data[vi].lexemes = vec![
            lex("walk", &["walk", "walked", "walked"], Of::Own),
            lex("cant", &["cant", "canted"], Of::Own),
            lex("talk", &["talk", "talked"], Of::Own),
        ];
        let tr = [
            ("V", "walk", "V;PST", "walked"),
            ("N", "baba", "N;NOM;SG", "baba"),
        ];
        let st = choose::Settings::default();
        let (data, mapped, marks) = prepare(&latin, &o, data, tr, scored, st, &mut Vec::new())?;
        let keys =
            |i: usize| -> Vec<&str> { data[i].lexemes.iter().map(|l| l.key.as_str()).collect() };
        assert_eq!(keys(vi), ["talk"]);
        assert_eq!(keys(ni), ["keep", "xebditus", "other", "musa", "baba"]);
        assert!(!mapped.iter().any(|(up, _, _)| *up == "V"));
        let roots = marks.map(|m| m.marks.roots).unwrap_or_default();
        assert!(roots.iter().any(|(r, c)| r == "babd" && *c == 'ā'));
        Ok(())
    }
}
