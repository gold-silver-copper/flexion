//! System W for `cargo xtask sig23 <code> --wiktionary`: Wiktionary-trained
//! grammars without scored lemmas, with UniMorph bundles mapped by voting.

use crate::sig23::{Bundle, Row};
use flexion::Orthography;
use flexion_train::extract::Lexeme;
use flexion_train::spec::Language;
use flexion_train::{choose, script};
use std::collections::{BTreeMap, BTreeSet};

type Vote = (usize, usize);
/// `(cell, best (key, exact), runner-up)` for a mapped UniMorph bundle.
pub(crate) type Mapped = (usize, Vote, Option<(usize, Vote)>);

fn fold(o: &Orthography<'_>, w: &str) -> String {
    let low = o.lowercase.then(|| w.to_lowercase());
    o.initial_only(low.as_deref().unwrap_or(w))
}

fn key_of(o: &Orthography<'_>, w: &str) -> String {
    o.key(&o.read(&fold(o, w)).letters)
}

fn score((k, e): Vote) -> usize {
    k + e
}

pub(crate) fn scored_keys<'a>(
    o: &Orthography<'_>,
    ls: impl IntoIterator<Item = &'a str>,
) -> BTreeSet<String> {
    ls.into_iter().map(|l| key_of(o, l)).collect()
}

pub(crate) fn keep(scored: &BTreeSet<String>, l: &Lexeme) -> bool {
    !scored.contains(&l.key)
}

/// Vote `bundle -> cell` over `.trn` `(lemma, bundle, form)` triples against
/// Wiktionary `lexemes`. Each matching row casts <= 1 key and <= 1 exact vote
/// per cell; score = `key + exact` (exact breaks mark-folded ties while key
/// handles unmarked `.trn` forms); ties break by `(exact, key)` then cell.
pub(crate) fn map_part<'a>(
    o: &Orthography<'_>,
    rows: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
    lexemes: &[Lexeme],
) -> BTreeMap<String, Mapped> {
    let mut by_key: BTreeMap<&str, Vec<&Lexeme>> = BTreeMap::new();
    for l in lexemes {
        by_key.entry(l.key.as_str()).or_default().push(l);
    }
    let mut votes: BTreeMap<&str, BTreeMap<usize, Vote>> = BTreeMap::new();
    for (lemma, bundle, form) in rows {
        let Some(matches) = by_key.get(key_of(o, lemma).as_str()) else {
            continue;
        };
        let (ff, fk) = (fold(o, form), key_of(o, form));
        let mut hit: BTreeMap<usize, bool> = BTreeMap::new();
        for lex in matches {
            for (c, forms) in lex.cells.iter().enumerate() {
                let exact = forms.iter().any(|f| fold(o, f) == ff);
                if exact || forms.iter().any(|f| key_of(o, f) == fk) {
                    *hit.entry(c).or_insert(false) |= exact;
                }
            }
        }
        for (c, exact) in hit {
            let v = votes.entry(bundle).or_default().entry(c).or_default();
            (v.0, v.1) = (v.0 + 1, v.1 + usize::from(exact));
        }
    }
    votes
        .into_iter()
        .filter_map(|(bundle, cells)| {
            let mut r: Vec<_> = cells.into_iter().collect();
            r.sort_by_key(|&(c, v)| (std::cmp::Reverse((score(v), v.1, v.0)), c));
            let &(cell, best) = r.first()?;
            Some((bundle.into(), (cell, best, r.get(1).copied())))
        })
        .collect()
}

/// Learn Wiktionary grammars without scored lemmas; return `(answers, mapped)`.
pub(crate) fn run(
    lang: &Language,
    parts: &BTreeMap<&str, Vec<&Row>>,
    inputs: &[(String, Bundle, String)],
) -> Result<(Vec<Option<String>>, Vec<bool>), String> {
    let data = super::load(lang)?;
    let script = script::Script::new(&lang.spelling);
    let o = script.orthography();
    let scored = scored_keys(&o, inputs.iter().map(|(l, _, _)| l.as_str()));
    let keep_fn = |l: &Lexeme| keep(&scored, l);
    let all = || data.iter().flat_map(|d| &d.lexemes);
    let total = all().count();
    let dropped = all().filter(|l| !keep_fn(l)).count();
    if all().any(|l| keep_fn(l) && scored.contains(&l.key)) {
        return Err("W keep filter retained a scored lemma".into());
    }
    let nk = scored.len();
    println!("  W filter: {nk} scored keys, dropped {dropped}/{total} Wiktionary lexemes");

    let cfg = [
        ("N", "noun"),
        ("V", "verb"),
        ("ADJ", "adjective"),
        ("ADV", "adverb"),
    ];
    let mut mapped_parts = Vec::new();
    for (&up, rows) in parts {
        let name = cfg.iter().find(|x| x.0 == up).map_or("", |x| x.1);
        let Some((part, pos)) = lang.parts.iter().zip(&data).find(|(p, _)| p.name == name) else {
            println!("  W {up}: not in config (unmapped)");
            continue;
        };
        let it = rows
            .iter()
            .map(|r| (&*r.lemma, &*r.bundle.canonical, &*r.form));
        let mapping = map_part(&o, it, &pos.lexemes);
        let distinct: BTreeSet<_> = rows.iter().map(|r| &r.bundle.canonical).collect();
        let p_drop = pos.lexemes.iter().filter(|l| !keep_fn(l)).count();
        let tied = |m: &Mapped| m.2.is_some_and(|(_, s)| score(s) == score(m.1));
        // Tied or runner-up > 90% of winner (margin < 10%).
        let narrow = |m: &Mapped| m.2.is_some_and(|(_, s)| score(s) * 10 > score(m.1) * 9);
        let nt = mapping.values().filter(|m| tied(m)).count();
        let nn = mapping.values().filter(|m| narrow(m) && !tied(m)).count();
        let (kept, nm, pn) = (pos.lexemes.len() - p_drop, mapping.len(), part.name);
        let na = distinct.len();
        println!("  W {up} -> {pn}: {kept} ({p_drop} drop), {nm}/{na} map ({nt} tie, {nn} <10%)");
        let names = flexion_train::shape(lang, part)?.names;
        let gap = |m: &Mapped| score(m.1).saturating_sub(m.2.map_or(0, |x| score(x.1)));
        let mut close: Vec<_> = mapping.iter().filter(|(_, m)| narrow(m)).collect();
        close.sort_by_key(|&(b, m)| (gap(m), score(m.1), b));
        let cn = |c: usize| names.get(c).map_or("?", String::as_str);
        for (b, m) in close.into_iter().take(5) {
            if let Some((sc, (sk, se))) = m.2 {
                let (k, (bk, be)) = (if tied(m) { "tie" } else { "narrow" }, m.1);
                let (c1, c2) = (cn(m.0), cn(sc));
                println!("    W {k}: {b} -> {c1} ({bk}/{be}) vs {c2} ({sk}/{se})");
            }
        }
        if !mapping.is_empty() {
            mapped_parts.push((up, part, mapping));
        }
    }

    let settings = choose::Settings::default();
    let marks = (!mapped_parts.is_empty())
        .then(|| flexion_train::marks(lang, &o, &data, keep_fn, settings))
        .transpose()?
        .flatten();
    let mut grammars = BTreeMap::new();
    for (up, part, mapping) in mapped_parts {
        let g = flexion_train::learn_part(lang, part, &data, o, marks.as_ref(), keep_fn, settings)?
            .grammar;
        grammars.insert(up, (mapping, g));
    }

    let known = flexion::Known::default();
    let mut tables: BTreeMap<(&str, &str), Vec<Option<String>>> = BTreeMap::new();
    let (mut answers, mut mapped) = (Vec::new(), Vec::new());
    for (lemma, bundle, _) in inputs {
        let p = bundle.part.as_str();
        let cell = grammars.get(p).and_then(|(m, _)| m.get(&bundle.canonical));
        mapped.push(cell.is_some());
        answers.push(cell.and_then(|&(at, _, _)| {
            let g = &grammars.get(p)?.1;
            let row = |c: Vec<flexion::Candidate<'_>>| c.into_iter().next().map(|x| x.form);
            let t = tables
                .entry((p, lemma))
                .or_insert_with(|| g.table(lemma, &known).into_iter().map(row).collect());
            t.get(at).cloned().flatten()
        }));
    }
    Ok((answers, mapped))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion_train::extract::{Editors, Of};
    use flexion_train::spec::Spelling;

    fn lex(key: &str, cells: &[&[&str]]) -> Lexeme {
        let c = cells.iter().map(|c| c.iter().map(|&s| s.into()).collect());
        Lexeme {
            lemma: key.into(),
            full: key.into(),
            key: key.into(),
            cells: c.collect(),
            inherent: vec![],
            order: 0,
            senses: 1,
            source: 0,
            vulgar: false,
            of: Of::Own,
            editors: Editors::default(),
        }
    }

    #[test]
    fn mapping_learns_by_majority_breaks_syncretism_and_leaves_unseen_unmapped() {
        let s = script::Script::new(&Spelling {
            fold_case: true,
            vowels: "aeiou",
            ..Spelling::default()
        });
        let ls = [
            lex("walk", &[&["walk"], &["walked"], &["walked"]]),
            lex("talk", &[&["talk"], &["talked"], &["talked"]]),
            lex("go", &[&["go"], &["went"], &["gone"]]),
        ];
        let rows = [
            ("walk", "V;PST", "walked"),
            ("talk", "V;PST", "talked"),
            ("go", "V;PST", "went"),
            ("walk", "V;V.PTCP;PST", "walked"),
            ("go", "V;V.PTCP;PST", "gone"),
            ("walk", "V;SYNC", "walked"),
            ("walk", "V;FUT", "will walk"),
        ];
        let map = map_part(&s.orthography(), rows, &ls);
        assert_eq!(map.get("V;PST").map(|m| (m.0, m.1)), Some((1, (3, 3))));
        assert_eq!(map.get("V;V.PTCP;PST").map(|m| m.0), Some(2));
        let tie = map
            .get("V;SYNC")
            .and_then(|m| Some(score(m.1) == score(m.2?.1)));
        assert_eq!(tie, Some(true));
        assert!(!map.contains_key("V;FUT"));
    }

    #[test]
    fn keep_filter_drops_scored_lemmas_by_key() {
        let s = script::Script::new(&Spelling {
            fold_case: true,
            vowels: "aeiou",
            stress_marks: "\u{301}",
            ..Spelling::default()
        });
        let scored = scored_keys(&s.orthography(), ["Walk", "ca\u{301}nt"]);
        let ls = [lex("walk", &[]), lex("cant", &[]), lex("talk", &[])];
        let kept: Vec<_> = ls
            .iter()
            .filter(|l| keep(&scored, l))
            .map(|l| &*l.key)
            .collect();
        assert_eq!(kept, vec!["talk"]);
    }
}
