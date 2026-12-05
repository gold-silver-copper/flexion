//! System W for `cargo xtask sig23 <code> --wiktionary`: Wiktionary-trained
//! grammars without scored lemmas, with UniMorph bundles mapped by voting.

use super::{Bundle, Row, nfc};
use flexion::Orthography;
use flexion_train::extract::{Lexeme, PosData};
use flexion_train::spec::{Language, PartOfSpeech};
use flexion_train::{choose, marks::LanguageMarks, script};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

type Mapped<'l, 'a> = (&'a str, &'l PartOfSpeech, BTreeMap<String, Choice>);
type Prepared<'l, 'a> = (Vec<PosData>, Vec<Mapped<'l, 'a>>, Option<LanguageMarks>);

fn key_of(o: &Orthography<'_>, w: &str) -> String {
    let low = o.lowercase.then(|| w.to_lowercase());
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
/// retained `lexemes`, dropping any row whose lemma key is in `scored`.
fn choose_cells<'a>(
    o: &Orthography<'_>,
    scored: &BTreeSet<String>,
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
        if let Some(ms) = by_key.get(lk.as_str()).filter(|_| !scored.contains(&lk)) {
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
    scored: &BTreeSet<String>,
    st: choose::Settings,
) -> Result<Prepared<'l, 'a>, String> {
    let (mut before, mut after, mut dropped, mut per) = (0, 0, 0, Vec::with_capacity(data.len()));
    for (i, pos) in data.iter_mut().enumerate() {
        let b = pos.lexemes.len();
        pos.lexemes.retain(|l| !scored.contains(&l.key));
        let a = pos.lexemes.len();
        let d = b.checked_sub(a).ok_or("W holdout: count mismatch")?;
        if pos.lexemes.iter().any(|l| scored.contains(&l.key)) {
            return Err("W holdout: retained data contains a scored key".into());
        }
        (before, after, dropped) = (before + b, after + a, dropped + d);
        let p = lang.parts.get(i).map_or("?", |p| p.name);
        per.push(format!("{p} {b}->{a} (-{d})"));
    }
    if before.checked_sub(after) != Some(dropped) {
        return Err("W holdout: drop totals failed to reconcile".into());
    }
    let (nk, pp) = (scored.len(), per.join(", "));
    println!("  W holdout: {nk} scored keys, {before}->{after} lexemes (dropped {dropped}): {pp}");
    let mut by_part: BTreeMap<&str, Vec<(&str, &str, &str)>> = BTreeMap::new();
    for (up, l, b, f) in train {
        by_part.entry(up).or_default().push((l, b, f));
    }
    let mut mapped = Vec::new();
    for (up, rows) in by_part {
        let name = "N:noun V:verb ADJ:adjective ADV:adverb"
            .split(' ')
            .find_map(|p| p.strip_prefix(up)?.strip_prefix(':'))
            .unwrap_or("");
        let Some((part, pos)) = lang.parts.iter().zip(&data).find(|(p, _)| p.name == name) else {
            println!("  W {up}: not in config (unmapped)");
            continue;
        };
        let choices = choose_cells(o, scored, rows.iter().copied(), &pos.lexemes);
        let na = rows.iter().map(|r| r.1).collect::<BTreeSet<_>>().len();
        let nw = choices.values().filter(|c| c.narrow()).count();
        let (nm, pn) = (choices.len(), part.name);
        println!("  W {up} -> {pn}: {nm}/{na} mapped ({nw} narrow)");
        let names = flexion_train::shape(lang, part)?.names;
        let cn = |c: usize| names.get(c).map_or("?", String::as_str);
        for (b, c) in choices.iter().filter(|(_, c)| c.narrow()) {
            let (r, (w, l), v, w1) = (c.runner.map_or("", cn), c.apart, c.votes, cn(c.cell));
            println!("    narrow: {b} -> {w1} ({v} votes; vs {r} apart {w}:{l})");
        }
        if !choices.is_empty() {
            mapped.push((up, part, choices));
        }
    }
    let marks = (!mapped.is_empty())
        .then(|| flexion_train::marks(lang, o, &data, |_| true, st))
        .transpose()?
        .flatten();
    Ok((data, mapped, marks))
}

/// Learn Wiktionary grammars without scored lemmas; return answers per row.
pub(super) fn run(
    lang: &Language,
    train: &[Row],
    inputs: &[(String, Bundle, String)],
) -> Result<Vec<Option<String>>, String> {
    let data = super::super::load(lang)?;
    let script = script::Script::new(&lang.spelling);
    let (o, st) = (script.orthography(), choose::Settings::default());
    let scored: BTreeSet<_> = inputs.iter().map(|(l, _, _)| key_of(&o, l)).collect();
    let tr = train
        .iter()
        .map(|r| (&*r.bundle.part, &*r.lemma, &*r.bundle.canonical, &*r.form));
    let (data, mapped_parts, marks) = prepare(lang, &o, data, tr, &scored, st)?;
    let (known, mref) = (flexion::Known::default(), marks.as_ref());
    let (mut answers, mut mapped) = (vec![None; inputs.len()], vec![false; inputs.len()]);
    for (up, part, ch) in mapped_parts {
        let used = inputs
            .iter()
            .any(|x| x.1.part == up && ch.contains_key(&x.1.canonical));
        if used {
            let g = flexion_train::learn_part(lang, part, &data, o, mref, |_| true, st)?.grammar;
            let mut cache: BTreeMap<&str, Vec<Vec<flexion::Candidate<'_>>>> = BTreeMap::new();
            for (i, (lemma, b, _)) in inputs.iter().enumerate() {
                if let Some(c) = ch.get(&b.canonical).filter(|_| b.part == up) {
                    let t = cache.entry(lemma).or_insert_with(|| g.table(lemma, &known));
                    let f = t.get(c.cell).and_then(|v| v.first());
                    if let (Some(a), Some(m)) = (answers.get_mut(i), mapped.get_mut(i)) {
                        (*a, *m) = (f.map(|x| x.form.clone()), true);
                    }
                }
            }
        }
    }
    let mut un: BTreeMap<&str, usize> = BTreeMap::new();
    for ((_, _, raw), _) in inputs.iter().zip(&mapped).filter(|x| !*x.1) {
        *un.entry(raw).or_default() += 1;
    }
    let mut top: Vec<_> = un.into_iter().collect();
    top.sort_by_key(|&(b, n)| (Reverse(n), b));
    top.truncate(8);
    let u: Vec<_> = top.iter().map(|(b, n)| format!("{b} {n}")).collect();
    let (cov, u) = (mapped.iter().filter(|&&m| m).count(), u.join(", "));
    println!("  W coverage {cov}/{} rows; unmapped: {u}", inputs.len());
    Ok(answers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion_train::extract::{Editors, Of};
    use flexion_train::spec::Spelling;

    fn lex(key: &str, cells: &[&str], of: Of) -> Lexeme {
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
        }
    }

    #[test]
    fn choose_cells_ranks_by_rows_then_exact_then_cell_and_flags_narrow() {
        let mut sp = Spelling::default();
        (sp.fold_case, sp.vowels) = (true, "aeiou");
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
        let map = choose_cells(&s.orthography(), &BTreeSet::new(), rows, &ls);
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
        let scored: BTreeSet<_> = ["Walk", "ca\u{304}nt", "drop"]
            .map(|w| key_of(&o, w))
            .into();
        let mut data = vec![PosData::default(); latin.parts.len()];
        data[ni].lexemes = vec![
            lex("drop", &["drop", "xebditus"], Of::Own),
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
        let (data, mapped, marks) = prepare(&latin, &o, data, tr, &scored, st)?;
        let kept = data.iter().flat_map(|d| &d.lexemes);
        assert!(!kept.clone().any(|l| scored.contains(&l.key)));
        assert!(data[vi].lexemes.iter().any(|l| l.key == "talk"));
        assert!(!mapped.iter().any(|(up, _, _)| *up == "V"));
        let roots = marks.map(|m| m.marks.roots).unwrap_or_default();
        assert!(roots.iter().any(|(r, c)| r == "babd" && *c == 'ā'));
        Ok(())
    }
}
