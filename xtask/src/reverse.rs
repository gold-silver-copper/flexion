//! `cargo xtask reverse <language> --pos <part> [--fold 2] [--n 100]`: how
//! well a grammar learned from a tenth's training words alone reads real
//! dictionary forms back to their word and cell ([`flexion::Grammar::analyze`]),
//! on the forms of words it learned from (`listed`) and of held-out
//! families (`unseen`) apart. It prints counts and rates, never a form.
//! `docs/reverse.md` defines every number.

use flexion_train::corpus::Corpus;
use flexion_train::extract::Lexeme;
use flexion_train::spec::Language;
use flexion_train::{choose, eval, script};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::Hasher;
use std::time::Instant;

/// The result limits asked besides every reading (`usize::MAX`).
const LIMITS: [usize; 3] = [1, 3, 10];
/// The places counted: first, among the first three, anywhere.
const PLACES: [usize; 3] = [1, 3, usize::MAX];
/// How many times the index is built, for its median time.
const BUILDS: usize = 3;

/// A reading as it is scored: its lemma's key and its cells.
type Reading = (String, Vec<u16>);
/// A surface's acceptable `(lemma key, cell)` pairs.
type Pairs = BTreeSet<(String, u16)>;
/// Per exact written surface, its acceptable pairs.
type Gold<'a> = BTreeMap<&'a str, Pairs>;

/// One distinct written surface and the `(entry, lemma key, cell)` examples
/// whose first form it is.
struct Surface<'a> {
    text: &'a str,
    owners: Vec<(usize, String, u16)>,
}

/// One set's counts (see `docs/reverse.md`).
#[derive(Debug, Default)]
struct Tally {
    surfaces: usize,
    ambiguous: usize,
    homographs: usize,
    syncretic: usize,
    none: usize,
    /// Readings returned with no limit, summed.
    readings: usize,
    /// Surfaces with an acceptable reading at each of [`PLACES`].
    joint: [usize; 3],
    /// The same of the lemma alone, among distinct lemmas.
    lemma: [usize; 3],
    /// Per [`LIMITS`]: surfaces with an acceptable reading returned, with an
    /// acceptable lemma returned, and the readings returned.
    limits: [(usize, usize, usize); 3],
    entries: usize,
    examples: usize,
    /// Mean over entries of the share of its examples whose own lemma and
    /// cell (its own lemma) the first reading gives.
    entry_joint: f64,
    entry_lemma: f64,
    /// Surfaces answered differently the second time.
    cache_mismatches: usize,
    cold: Vec<f64>,
    repeat: Vec<f64>,
}

fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn percent(n: usize, of: usize) -> f64 {
    100.0 * real(n) / real(of.max(1))
}

/// `l`'s cells with their forms.
fn cells(l: &Lexeme) -> impl Iterator<Item = (u16, &Vec<String>)> {
    (l.cells.iter().enumerate()).filter_map(|(c, forms)| Some((u16::try_from(c).ok()?, forms)))
}

/// Every form `words` attest (not only the first) is acceptable for its
/// word's key and cell.
fn add_gold<'a>(gold: &mut Gold<'a>, words: &[&'a Lexeme], key: &impl Fn(&str) -> String) {
    for &l in words {
        let k = key(&l.key);
        for (c, forms) in cells(l) {
            for f in forms {
                gold.entry(f.as_str()).or_default().insert((k.clone(), c));
            }
        }
    }
}

/// The distinct first forms of `words`, the `n` of least hash (a mixed
/// order, the same each run, whatever order the words come in), and how
/// many there were.
fn sample<'a>(
    words: &[&'a Lexeme],
    n: usize,
    key: &impl Fn(&str) -> String,
) -> (Vec<Surface<'a>>, usize) {
    let mut by: BTreeMap<&'a str, Vec<(usize, String, u16)>> = BTreeMap::new();
    for (e, &l) in words.iter().enumerate() {
        let k = key(&l.key);
        for (c, forms) in cells(l) {
            if let Some(f) = forms.first().filter(|f| !f.is_empty()) {
                by.entry(f.as_str()).or_default().push((e, k.clone(), c));
            }
        }
    }
    let total = by.len();
    let mut all: Vec<Surface<'a>> = (by.into_iter())
        .map(|(text, owners)| Surface { text, owners })
        .collect();
    all.sort_by_cached_key(|s| {
        let mut h = flexion_train::Fnv::default();
        h.write(b"reverse\x1f");
        h.write(s.text.as_bytes());
        (h.finish(), s.text)
    });
    all.truncate(n);
    (all, total)
}

/// The place of the first reading with an acceptable lemma and cell, and of
/// the first acceptable lemma among the distinct lemmas read.
fn ranks(readings: &[Reading], gold: &Pairs) -> (Option<usize>, Option<usize>) {
    let joint = (readings.iter())
        .position(|(l, cells)| gold.iter().any(|(g, c)| g == l && cells.contains(c)));
    let mut lemmas: Vec<&str> = Vec::new();
    for (l, _) in readings {
        if !lemmas.contains(&l.as_str()) {
            lemmas.push(l);
        }
    }
    let lemma = (lemmas.iter()).position(|&l| gold.iter().any(|(g, _)| g.as_str() == l));
    (joint, lemma)
}

fn place(counts: &mut [usize; 3], rank: Option<usize>) {
    for (count, within) in counts.iter_mut().zip(PLACES) {
        *count += usize::from(rank.is_some_and(|r| r < within));
    }
}

/// `set` scored: `analyze` gives a surface's readings under a limit, and
/// how many microseconds the call took. Each surface is asked twice with no
/// limit (cold, then repeat), then once per [`LIMITS`].
fn measure<A: PartialEq>(
    set: &[Surface<'_>],
    gold: &Gold<'_>,
    mut analyze: impl FnMut(&str, usize) -> (A, f64),
    score: impl Fn(&A) -> Vec<Reading>,
) -> Tally {
    let none = Pairs::new();
    let mut t = Tally {
        surfaces: set.len(),
        ..Tally::default()
    };
    // Per entry: its examples, and those right jointly and by lemma.
    let mut entries: BTreeMap<usize, (usize, usize, usize)> = BTreeMap::new();
    for s in set {
        let pairs = gold.get(s.text).unwrap_or(&none);
        let lemmas: BTreeSet<&str> = pairs.iter().map(|p| p.0.as_str()).collect();
        t.ambiguous += usize::from(pairs.len() > 1);
        t.homographs += usize::from(lemmas.len() > 1);
        t.syncretic += usize::from(pairs.len() > lemmas.len());
        let (cold, micros) = analyze(s.text, usize::MAX);
        t.cold.push(micros);
        let (repeat, micros) = analyze(s.text, usize::MAX);
        t.repeat.push(micros);
        // Compare the entire public result, including evidence and rest, before
        // reducing it to the normalized keys and cell numbers used for scoring.
        t.cache_mismatches += usize::from(cold != repeat);
        let cold = score(&cold);
        t.none += usize::from(cold.is_empty());
        t.readings += cold.len();
        let (joint, lemma) = ranks(&cold, pairs);
        place(&mut t.joint, joint);
        place(&mut t.lemma, lemma);
        for (at, limit) in t.limits.iter_mut().zip(LIMITS) {
            let (readings, _) = analyze(s.text, limit);
            let readings = score(&readings);
            let (joint, lemma) = ranks(&readings, pairs);
            at.0 += usize::from(joint.is_some());
            at.1 += usize::from(lemma.is_some());
            at.2 += readings.len();
        }
        let first = cold.first();
        for (e, k, c) in &s.owners {
            let lemma = first.is_some_and(|r| &r.0 == k);
            let entry = entries.entry(*e).or_default();
            entry.0 += 1;
            entry.1 += usize::from(lemma && first.is_some_and(|r| r.1.contains(c)));
            entry.2 += usize::from(lemma);
        }
    }
    t.entries = entries.len();
    let of = real(t.entries.max(1));
    for (n, joint, lemma) in entries.into_values() {
        t.examples += n;
        t.entry_joint += real(joint) / real(n.max(1)) / of;
        t.entry_lemma += real(lemma) / real(n.max(1)) / of;
    }
    t
}

/// The value `hundredths` of the way through `values`, sorted.
fn quantile(values: &mut [f64], hundredths: usize) -> f64 {
    values.sort_by(f64::total_cmp);
    let at = values.len().saturating_sub(1) * hundredths / 100;
    values.get(at).copied().unwrap_or(0.0)
}

/// The process's resident memory in KiB, where the system tells it.
fn rss_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    (status.lines()).find_map(|l| {
        l.strip_prefix("VmRSS:")?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    })
}

fn print(name: &str, total: usize, t: &mut Tally) {
    let n = t.surfaces;
    let share = |k: usize| percent(k, n);
    println!("{name}: {n} surfaces scored of {total} distinct");
    println!(
        "  gold: ambiguous {} ({:.1}%), homographs {}, syncretic {}",
        t.ambiguous,
        share(t.ambiguous),
        t.homographs,
        t.syncretic
    );
    for (what, [first, three, any]) in [("lemma+cell", t.joint), ("lemma", t.lemma)] {
        println!(
            "  {what}: top-1 {first} ({:.1}%), top-3 {three} ({:.1}%), any rank {any} ({:.1}%)",
            share(first),
            share(three),
            share(any)
        );
    }
    println!(
        "  no response {} ({:.1}%); {:.2} readings a surface with no limit",
        t.none,
        share(t.none),
        real(t.readings) / real(n.max(1))
    );
    for (limit, (joint, lemma, readings)) in LIMITS.into_iter().zip(t.limits) {
        println!(
            "  limit {limit}: lemma+cell returned {joint} ({:.1}%), lemma returned {lemma} ({:.1}%), {:.2} readings a surface",
            share(joint),
            share(lemma),
            real(readings) / real(n.max(1))
        );
    }
    println!(
        "  entry's own reading first, mean over sampled owners ({} entries, {} examples): lemma+cell {:.1}%, lemma {:.1}%",
        t.entries,
        t.examples,
        100.0 * t.entry_joint,
        100.0 * t.entry_lemma
    );
    println!(
        "  latency per call, median (p95): cold {:.1} ({:.1}) µs, repeat {:.1} ({:.1}) µs; cache mismatches {}",
        quantile(&mut t.cold, 50),
        quantile(&mut t.cold, 95),
        quantile(&mut t.repeat, 50),
        quantile(&mut t.repeat, 95),
        t.cache_mismatches
    );
}

pub fn run(lang: &Language, corpus: &Corpus, pos: &str, fold: u64, n: usize) -> Result<(), String> {
    if n == 0 {
        return Err("reverse needs a positive surface count".into());
    }
    let views = corpus.split(fold)?;
    let (i, part) = (lang.parts.iter().enumerate())
        .find(|(_, p)| p.name == pos)
        .ok_or("no such part of speech")?;
    let taught = views.train().part(lang, part);
    let test = views.test().own(i);
    let held = |l: &&Lexeme| {
        [eval::TEST, fold, flexion_train::corpus::dev_of(fold)].contains(&corpus.tenth(l))
    };
    if taught.iter().any(held) || test.iter().any(|l| corpus.tenth(l) != fold) {
        return Err("reverse: the split leaks a held-out family".into());
    }
    let script = script::Script::new(&lang.spelling);
    let settings = choose::Settings::default();
    let marks = flexion_train::marks(lang, &script.orthography(), views.train(), settings)?;
    let learned = flexion_train::learn_part(
        lang,
        part,
        views.train(),
        script.orthography(),
        marks.as_ref(),
        settings,
    )?;
    let g = &learned.grammar;
    let key = |w: &str| g.orthography.key(&g.orthography.read(w).letters);
    let build = || {
        let t = Instant::now();
        let index = g.index();
        (index, t.elapsed().as_secs_f64() * 1e3)
    };
    let before = rss_kib();
    let (index, first) = build();
    let after = rss_kib();
    let mut millis = vec![first];
    millis.extend((1..BUILDS).map(|_| build().1));
    let listed: Vec<&Lexeme> = (views.train().own(i).iter().copied())
        .filter(|l| l.source == 0 && g.lists(&l.key))
        .collect();
    let mut gold = Gold::new();
    add_gold(&mut gold, &taught, &key);
    let (unseen, unseen_total) = sample(test, n, &key);
    if unseen.is_empty() {
        return Err("no scored surfaces in this partition".into());
    }
    let overlap = (unseen.iter())
        .filter(|s| gold.contains_key(s.text))
        .count();
    add_gold(&mut gold, test, &key);
    let (listed_set, listed_total) = sample(&listed, n, &key);
    println!(
        "reverse {} {pos}, tenth {fold}: grammar and index from {} training entries ({} main entries with a listed form or paradigm), {} held-out entries; no calibration",
        lang.name,
        taught.len(),
        listed.len(),
        test.len()
    );
    println!(
        "index: built {BUILDS} times, median {:.1} ms",
        quantile(&mut millis, 50)
    );
    match before.zip(after) {
        Some((b, a)) => println!(
            "memory: process RSS {} MiB before the first index, {} MiB after (the whole process, not the index's retained size)",
            b / 1024,
            a / 1024
        ),
        None => println!("memory: not measured (no resident-set size on this system)"),
    }
    println!("unseen surfaces a training entry also writes: {overlap}");
    let mut mismatches = 0;
    for (name, set, total) in [
        ("listed", &listed_set, listed_total),
        ("unseen", &unseen, unseen_total),
    ] {
        if set.is_empty() {
            println!("{name}: no eligible surfaces");
            continue;
        }
        // Its own index, so that its cache is empty: every first call cold.
        let index = index.clone();
        let mut tally = measure(
            set,
            &gold,
            |surface, limit| {
                let t = Instant::now();
                let read = std::hint::black_box(g.analyze(&index, surface, limit));
                let micros = t.elapsed().as_secs_f64() * 1e6;
                (read, micros)
            },
            |result| {
                result
                    .readings
                    .iter()
                    .map(|r| (key(&r.lemma), r.cells.clone()))
                    .collect()
            },
        );
        print(name, total, &mut tally);
        mismatches += tally.cache_mismatches;
    }
    if mismatches > 0 {
        return Err(format!(
            "reverse: {mismatches} repeated answers differ from the first"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(lemma: &str, cells: &[u16]) -> Reading {
        (lemma.to_string(), cells.to_vec())
    }

    fn pairs(of: &[(&str, u16)]) -> Pairs {
        of.iter().map(|&(l, c)| (l.to_string(), c)).collect()
    }

    fn surface<'a>(text: &'a str, owners: &[(usize, &str, u16)]) -> Surface<'a> {
        let owners = owners.iter().map(|&(e, k, c)| (e, k.to_string(), c));
        Surface {
            text,
            owners: owners.collect(),
        }
    }

    #[test]
    fn any_acceptable_reading_counts_and_lemmas_are_ranked_apart_from_readings() {
        let gold = pairs(&[("a", 1), ("a", 2), ("b", 1)]);
        // A syncretic reading is right by any of its cells; a homograph too.
        let read = [
            reading("c", &[1]),
            reading("a", &[2, 3]),
            reading("b", &[1]),
        ];
        assert_eq!(ranks(&read, &gold), (Some(1), Some(1)));
        // Two readings of one wrong lemma are one lemma; the right lemma's
        // wrong cell is no joint answer.
        let read = [
            reading("c", &[1]),
            reading("c", &[2]),
            reading("a", &[5]),
            reading("a", &[1]),
        ];
        assert_eq!(ranks(&read, &gold), (Some(3), Some(1)));
        assert_eq!(ranks(&[], &gold), (None, None));
    }

    #[test]
    fn a_set_is_counted_by_surface_and_by_entry_and_a_changed_second_answer_is_told() {
        let set = [
            surface("x", &[(0, "a", 1), (0, "a", 2), (1, "b", 1)]),
            surface("y", &[(0, "a", 3)]),
            surface("z", &[(2, "d", 0)]),
        ];
        let mut gold = Gold::new();
        gold.insert("x", pairs(&[("a", 1), ("a", 2), ("b", 1)]));
        gold.insert("y", pairs(&[("a", 3)]));
        gold.insert("z", pairs(&[("d", 0)]));
        let answers = |s: &str| match s {
            "x" => vec![reading("a", &[1, 2]), reading("b", &[1])],
            "y" => vec![reading("c", &[0]), reading("a", &[3])],
            _ => Vec::new(),
        };
        let t = measure(
            &set,
            &gold,
            |s, limit| (answers(s).into_iter().take(limit).collect::<Vec<_>>(), 0.0),
            Clone::clone,
        );
        assert_eq!((t.surfaces, t.none, t.readings), (3, 1, 4));
        assert_eq!((t.ambiguous, t.homographs, t.syncretic), (1, 1, 1));
        assert_eq!((t.joint, t.lemma), ([1, 2, 2], [1, 2, 2]));
        assert_eq!(t.limits, [(1, 1, 2), (2, 2, 4), (2, 2, 4)]);
        // Entry 0 has two of its three examples first; the others none.
        assert_eq!((t.entries, t.examples, t.cache_mismatches), (3, 5, 0));
        for mean in [t.entry_joint, t.entry_lemma] {
            assert!((mean - 2.0 / 9.0).abs() < 1e-9, "{mean}");
        }
        assert_eq!((t.cold.len(), t.repeat.len()), (3, 3));
        // A changed omitted mass must fail even when the readings match.
        let mut calls = 0.0;
        let t = measure(
            &set,
            &gold,
            |_, _| {
                calls += 0.01;
                (
                    flexion::Analyses {
                        readings: Vec::new(),
                        rest: calls,
                    },
                    0.0,
                )
            },
            |_| Vec::new(),
        );
        assert_eq!(t.cache_mismatches, 3);
    }

    #[test]
    fn the_sample_is_capped_grouped_by_exact_surface_and_the_same_in_any_order() {
        let word = |i: usize| -> Lexeme {
            let key = format!("w{i:02}");
            // Every word shares the form `same`; its own form is two cells'.
            serde_json::from_value(serde_json::json!({
                "lemma": key, "full": key, "key": key, "inherent": [], "order": i,
                "cells": [[format!("f{i:02}"), "other"], ["same"], [], [format!("f{i:02}")]],
            }))
            .unwrap()
        };
        let words: Vec<Lexeme> = (0..40).map(word).collect();
        let key = |w: &str| w.to_uppercase();
        let texts = |words: &[&Lexeme], n| -> (Vec<String>, usize) {
            let (set, total) = sample(words, n, &key);
            (set.iter().map(|s| s.text.to_string()).collect(), total)
        };
        let forward: Vec<&Lexeme> = words.iter().collect();
        let backward: Vec<&Lexeme> = words.iter().rev().collect();
        let (some, total) = texts(&forward, 10);
        assert_eq!((some.len(), total), (10, 41));
        assert_eq!(some, texts(&backward, 10).0);
        let (mut all, _) = texts(&forward, usize::MAX);
        assert_eq!(some, all[..10], "a larger sample begins with a smaller");
        all.sort();
        let mut sorted = some.clone();
        sorted.sort();
        assert_ne!(sorted, all[..10], "not the first in the alphabet");
        // One surface, every entry and cell writing it; only first forms.
        let (set, _) = sample(&forward, usize::MAX, &key);
        assert!(set.iter().all(|s| s.text != "other"));
        let same = set.iter().find(|s| s.text == "same").unwrap();
        assert_eq!(same.owners.len(), 40);
        let own = set.iter().find(|s| s.text == "f07").unwrap();
        assert_eq!(
            own.owners,
            [(7, "W07".to_string(), 0), (7, "W07".to_string(), 3)]
        );
        // Every attested form is acceptable, the alternates too.
        let mut gold = Gold::new();
        add_gold(&mut gold, &forward, &key);
        assert_eq!(gold.get("other").map(BTreeSet::len), Some(40));
        assert_eq!(gold.get("f07"), Some(&pairs(&[("W07", 0), ("W07", 3)])));
    }
}
