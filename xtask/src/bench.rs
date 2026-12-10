//! `cargo xtask bench <language> [--pos <part>] [--dump <file>]`: how long one
//! call takes (one cell's candidates, release build), on words the grammar
//! was learned from and on held-out words apart, per part of speech. With
//! `--dump`, every candidate (form, probability bits, status) is written, so
//! that a change meant only to be faster can be checked to answer the same.

use flexion_train::corpus::Corpus;
use flexion_train::spec::Language;
use flexion_train::{choose, eval, script};
use std::fmt::Write as _;
use std::time::Instant;

/// Words timed per group, cells per word, and rounds.
const WORDS: usize = 30;
const CELLS: usize = 40;
const ROUNDS: usize = 5;

pub fn run(
    lang: &Language,
    corpus: &Corpus,
    pos: Option<&str>,
    dump: Option<&str>,
) -> Result<(), String> {
    let script = script::Script::new(&lang.spelling);
    let settings = choose::Settings::default();
    let views = corpus.split(eval::TEST)?;
    let trained = views.all().only(|l| corpus.tenth(l) != eval::TEST);
    let marks = flexion_train::marks(lang, &script.orthography(), &trained, settings)?;
    let mut out = String::new();
    for (i, part) in lang.parts.iter().enumerate() {
        if pos.is_some_and(|p| p != part.name) {
            continue;
        }
        let learned = flexion_train::learn_part(
            lang,
            part,
            &trained,
            script.orthography(),
            marks.as_ref(),
            settings,
        )?;
        let g = &learned.grammar;
        let group = |held: bool| -> Vec<&str> {
            (corpus.shown(i, &views))
                .filter(|l| (l.tenth == eval::TEST) == held && l.main)
                .take(WORDS)
                .map(|l| l.lemma)
                .collect()
        };
        let cells: Vec<usize> = (0..g.cells.min(CELLS)).collect();
        let known = flexion::Known::default();
        let mut line = format!("{} {}:", lang.name, part.name);
        for (name, words) in [("attested", group(false)), ("held out", group(true))] {
            let t = Instant::now();
            let mut calls = 0u32;
            for _ in 0..ROUNDS {
                for w in &words {
                    for &c in &cells {
                        std::hint::black_box(g.candidates(w, c, &known));
                        calls += 1;
                    }
                }
            }
            let micros = t.elapsed().as_secs_f64() * 1e6 / f64::from(calls.max(1));
            let _ = write!(line, " {name} {micros:.1} µs");
            if dump.is_some() {
                for w in &words {
                    for &c in &cells {
                        for cand in g.candidates(w, c, &known) {
                            let _ = writeln!(
                                out,
                                "{} {w} {c} {} {:08x} {}",
                                part.name,
                                cand.form,
                                cand.probability.to_bits(),
                                cand.status
                            );
                        }
                    }
                }
            }
        }
        // A whole table, as `try` and a caller wanting every form ask.
        let words = group(true);
        let t = Instant::now();
        for _ in 0..ROUNDS {
            for w in &words {
                std::hint::black_box(g.table(w, &known));
            }
        }
        let rounds = u32::try_from(ROUNDS * words.len().max(1)).unwrap_or(u32::MAX);
        let micros = t.elapsed().as_secs_f64() * 1e6 / f64::from(rounds);
        let _ = write!(
            line,
            "; a whole table ({} cells), held out, {micros:.0} µs",
            g.cells
        );
        if dump.is_some() {
            for w in &words {
                for (c, list) in g.table(w, &known).iter().enumerate() {
                    for cand in list {
                        let _ = writeln!(
                            out,
                            "{} {w} table {c} {} {:08x} {}",
                            part.name,
                            cand.form,
                            cand.probability.to_bits(),
                            cand.status
                        );
                    }
                }
            }
        }
        println!("{line} per call");
    }
    if let Some(path) = dump {
        std::fs::write(path, out).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(())
}
