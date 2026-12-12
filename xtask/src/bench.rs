//! `cargo xtask bench <language> [--pos <part>] [--dump <file>]`: how long one
//! call takes (first answer, candidates, or table, release build), on words
//! the grammar learned from and on development words apart. With
//! `--dump`, every candidate (form, probability bits, status) is written, so
//! that a change meant only to be faster can be checked to answer the same.

use flexion_train::corpus::Corpus;
use flexion_train::spec::Language;
use flexion_train::{choose, eval, script};
use std::fmt::Write as _;
use std::time::Instant;

/// Words timed per group and cells per word.
const WORDS: usize = 30;
const CELLS: usize = 40;

/// Median of five round means, with their range, in microseconds per call.
fn timing(calls: usize, mut round: impl FnMut()) -> String {
    if calls == 0 {
        return "not measured".into();
    }
    let mut times: [f64; 5] = std::array::from_fn(|_| {
        let start = Instant::now();
        round();
        start.elapsed().as_secs_f64() * 1e6 / calls as f64
    });
    times.sort_by(f64::total_cmp);
    let [min, _, median, _, max] = times;
    format!("{median:.2} µs [{min:.2}–{max:.2}]")
}

pub fn run(
    lang: &Language,
    corpus: &Corpus,
    pos: Option<&str>,
    dump: Option<&str>,
) -> Result<(), String> {
    if let Some(p) = pos
        && !lang.parts.iter().any(|part| part.name == p)
    {
        return Err(format!("{} has no part of speech {p}", lang.name));
    }
    let script = script::Script::new(&lang.spelling);
    let settings = choose::Settings::default();
    // Same partition as `try --quick`: neither the final nor calibration
    // families teach marks, contribute stems, or enter a timing sample.
    let views = corpus.split(eval::DEVELOP)?;
    let trained = views.train();
    let marks = flexion_train::marks(lang, &script.orthography(), trained, settings)?;
    let mut out = String::new();
    for (i, part) in lang.parts.iter().enumerate() {
        if pos.is_some_and(|p| p != part.name) {
            continue;
        }
        let learned = flexion_train::learn_part(
            lang,
            part,
            trained,
            script.orthography(),
            marks.as_ref(),
            settings,
        )?;
        let g = &learned.grammar;
        let group = |held: bool| -> Vec<&str> {
            let members = if held {
                views.test().own(i)
            } else {
                trained.own(i)
            };
            members
                .iter()
                .filter(|l| l.source == 0)
                .take(WORDS)
                .map(|l| l.lemma.as_str())
                .collect()
        };
        let cells: Vec<usize> = (0..g.cells.min(CELLS)).collect();
        let known = flexion::Known::default();
        let mut line = format!("{} {} (fold {}):", lang.name, part.name, eval::DEVELOP);
        for (name, words) in [("attested", group(false)), ("held out", group(true))] {
            let calls = words.len() * cells.len();
            let best = timing(calls, || {
                for w in &words {
                    for &c in &cells {
                        std::hint::black_box(g.best(w, c, &known));
                    }
                }
            });
            let candidates = timing(calls, || {
                for w in &words {
                    for &c in &cells {
                        std::hint::black_box(g.candidates(w, c, &known));
                    }
                }
            });
            let _ = write!(
                line,
                " {name} ({calls} calls/round) best {best}, candidates {candidates};"
            );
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
        let table = timing(words.len(), || {
            for w in &words {
                std::hint::black_box(g.table(w, &known));
            }
        });
        let _ = write!(
            line,
            " a whole table ({} cells), held out, {table}",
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
