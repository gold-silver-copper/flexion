//! The paired comparison of two saved `try` runs (`compare`): bundles of
//! every scored form (see [`flexion_train::bundle`]).

use flexion_train::bundle::Line;
use flexion_train::eval::Outcome;
use flexion_train::extract::Of;
use flexion_train::measure::{self, Paired};
use std::collections::BTreeMap;
use std::path::Path;

/// What a saved run's file is named after its language, in a sweep.
pub const RUN: &str = "jsonl.gz";

/// A scored word: its group (what its entry is and whether it is a training
/// word's root, as `own/new`, or how it was asked), and per cell its
/// outcome and the cell's name.
#[derive(Default)]
struct Scored {
    group: String,
    cells: BTreeMap<usize, (Outcome, String)>,
}

/// A cell both runs scored: its outcome in the first and in the second, and
/// whether it is one of those `--apart` names.
type Both = (Outcome, Outcome, bool);

/// `(pos, mode)` → word → its scored cells.
type Run = BTreeMap<(String, String), BTreeMap<String, Scored>>;

/// `(pos, file)` → bytes of a run's generated files.
type Bytes = BTreeMap<(String, String), usize>;

fn read(path: &Path) -> Result<(Run, Bytes), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (mut run, mut bytes) = (Run::new(), Bytes::new());
    let (mut part, mut cells) = (String::new(), Vec::new());
    let (mut held, mut own) = (Vec::new(), Vec::new());
    for line in flexion_train::bundle::lines(file) {
        match line.map_err(|e| format!("{}: {e}", path.display()))? {
            Line::Part { name, cells: c } => (part, cells) = (name, c),
            Line::Entries { own: true, entries } => own = entries,
            Line::Entries {
                own: false,
                entries,
            } => held = entries,
            Line::Bytes(files) => {
                bytes.extend(files.into_iter().map(|(f, n)| ((part.clone(), f), n)));
            }
            Line::Form {
                scope, outcome: o, ..
            } => {
                let Some(entry) = (if scope.own() { &own } else { &held }).get(o.word) else {
                    continue;
                };
                let of = match entry.of {
                    Of::Own => "own",
                    Of::Form => "form-of",
                    Of::Spelling => "alt-of",
                };
                let group = if scope.own() {
                    format!("{scope:?}")
                } else {
                    format!("{of}/{}", if entry.on { "on" } else { "new" })
                };
                let scored = (run.entry((part.clone(), format!("{scope:?}"))).or_default())
                    .entry(entry.id.clone())
                    .or_default();
                scored.group = group;
                let name = cells.get(o.cell).cloned().unwrap_or_default();
                scored.cells.insert(o.cell, (o, name));
            }
            Line::Run { .. } | Line::Floor(_) | Line::Facts(_) => {}
        }
    }
    Ok((run, bytes))
}

/// `cargo xtask compare <a> <b>`: per part of speech and mode, top-1 of
/// each run on the forms both scored, the paired bootstrap 95% interval of
/// b − a (resampling words), and the sign test over words.
pub fn compare(a: &Path, b: &Path, apart: Option<&str>) -> Result<(), String> {
    if a.is_dir() && b.is_dir() {
        return sweeps(a, b, apart);
    }
    let ((ra, ba), (rb, bb)) = (read(a)?, read(b)?);
    compare_bytes(&ba, &bb);
    println!(
        "{:<10} {:<16} {:<14} {:>6} {:>7} {:>8} {:>8} {:>8} {:>18} {:>11} {:>9}",
        "pos",
        "mode",
        "group",
        "words",
        "forms",
        "a",
        "b",
        "b − a",
        "95% interval",
        "better/worse",
        "sign p"
    );
    for (key, wa) in &ra {
        let Some(wb) = rb.get(key) else {
            continue;
        };
        let words = both(wa, wb, apart);
        let row = |label: &str, keep: &dyn Fn(&str, bool) -> bool, pick: &Pick| {
            let paired = paired(&words, keep, pick);
            if paired.is_empty() {
                return;
            }
            let c = measure::compare(&paired);
            println!(
                "{:<10} {:<16} {:<14} {:>6} {:>7} {:>7.2}% {:>7.2}% {:>+7.2} {:>+8.2} … {:>+6.2} {:>6}/{:<5} {:>9.2e}",
                key.0,
                key.1,
                label,
                c.words,
                c.forms,
                100.0 * c.a,
                100.0 * c.b,
                100.0 * (c.b - c.a),
                100.0 * c.low,
                100.0 * c.high,
                c.better,
                c.worse,
                c.p
            );
        };
        let all = |_: &str, _: bool| true;
        let right: &Pick = &|m| Some(m.right());
        row("all", &all, right);
        let marks = || {
            words
                .iter()
                .flat_map(|(_, cells)| cells)
                .flat_map(|c| [&c.0, &c.1])
        };
        // Second scores where both runs record them: compatible with stated
        // length; the letters, and `accent|letters` (paired strictly over
        // cells spelled right in both runs).
        if marks().any(|m| m.right() != m.compatible) {
            row("compatible", &all, &|m| Some(m.compatible));
        }
        if marks().any(|m| m.letters != m.right()) {
            row("letters", &all, &|m| Some(m.letters));
            row("accent|letters", &all, &|m| m.letters.then_some(m.right()));
        }
        if let Some(p) = apart {
            row(&format!("cells {p}"), &|_, a| a, right);
            row("other cells", &|_, a| !a, right);
        }
        let groups: std::collections::BTreeSet<&str> =
            words.iter().map(|(g, _)| g.as_str()).collect();
        if groups.len() > 1 {
            for group in groups {
                row(group, &|g, _| g == group, right);
            }
        }
    }
    Ok(())
}

/// The words both runs scored, each with its group and the cells both
/// scored (the cells named `apart` marked).
fn both(
    wa: &BTreeMap<String, Scored>,
    wb: &BTreeMap<String, Scored>,
    apart: Option<&str>,
) -> Vec<(String, Vec<Both>)> {
    let mut words: Vec<(String, Vec<Both>)> = Vec::new();
    for (word, ca) in wa {
        let Some(cb) = wb.get(word) else {
            continue;
        };
        let cells: Vec<Both> = (ca.cells.iter())
            .filter_map(|(cell, (x, name))| {
                let (y, _) = cb.cells.get(cell)?;
                Some((
                    x.clone(),
                    y.clone(),
                    apart.is_some_and(|p| name.contains(p)),
                ))
            })
            .collect();
        words.push((cb.group.clone(), cells));
    }
    words
}

/// What a row scores of a cell's outcome, if anything (`accent|letters`:
/// only the forms spelled right).
type Pick = dyn Fn(&Outcome) -> Option<bool>;

/// Per word (of `words`, with its group and cells), the cells `keep` keeps
/// (by group and whether `--apart` names it) that `pick` scores in both
/// runs, paired; words with none left out.
fn paired(
    words: &[(String, Vec<Both>)],
    keep: &dyn Fn(&str, bool) -> bool,
    pick: &Pick,
) -> Vec<Paired> {
    (words.iter())
        .map(|(g, cells)| {
            let mine = cells.iter().filter(|c| keep(g, c.2));
            let both = mine.filter_map(|(x, y, _)| Some((pick(x)?, pick(y)?)));
            both.fold(Paired::default(), |p, (x, y)| Paired {
                forms: p.forms + 1,
                a: p.a + usize::from(x),
                b: p.b + usize::from(y),
            })
        })
        .filter(|p| p.forms > 0)
        .collect()
}

/// Two sweeps (`cargo xtask sweep`): every language both have, compared as
/// two runs are, then each language's time and peak memory in b against a.
fn sweeps(a: &Path, b: &Path, apart: Option<&str>) -> Result<(), String> {
    let summary = |dir: &Path| -> BTreeMap<String, (f64, f64)> {
        std::fs::read_to_string(dir.join("summary.tsv"))
            .unwrap_or_default()
            .lines()
            .skip(1)
            .filter_map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                Some((
                    (*f.first()?).to_string(),
                    (f.get(1)?.parse().ok()?, f.get(2)?.parse().ok()?),
                ))
            })
            .collect()
    };
    let (sa, sb) = (summary(a), summary(b));
    for (lang, &(secs_a, peak_a)) in &sa {
        let file = format!("{lang}.{RUN}");
        let (fa, fb) = (a.join(&file), b.join(&file));
        let Some(&(secs_b, peak_b)) = sb.get(lang) else {
            continue;
        };
        println!(
            "\n{lang}: time {secs_a:.0}s → {secs_b:.0}s (×{:.2}), peak {peak_a:.0} → {peak_b:.0} MB (×{:.2})",
            secs_b / secs_a.max(1.0),
            peak_b / peak_a.max(1.0)
        );
        if fa.exists() && fb.exists() {
            compare(&fa, &fb, apart)?;
        }
    }
    Ok(())
}

/// Each part of speech's generated bytes in run a and run b, by file, where
/// they differ, and in all.
fn compare_bytes(ba: &Bytes, bb: &Bytes) {
    if ba.is_empty() || bb.is_empty() {
        return;
    }
    let keys: std::collections::BTreeSet<&(String, String)> = ba.keys().chain(bb.keys()).collect();
    let mut totals: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    println!(
        "{:<10} {:<16} {:>10} {:>10} {:>9}",
        "pos", "file", "a bytes", "b bytes", "b − a"
    );
    for key in keys {
        let (x, y) = (
            ba.get(key).copied().unwrap_or(0),
            bb.get(key).copied().unwrap_or(0),
        );
        let t = totals.entry(key.0.as_str()).or_default();
        *t = (t.0 + x, t.1 + y);
        if x != y {
            #[allow(clippy::cast_possible_wrap)]
            let d = y as i64 - x as i64;
            println!("{:<10} {:<16} {x:>10} {y:>10} {d:>+9}", key.0, key.1);
        }
    }
    for (pos, (x, y)) in totals {
        #[allow(clippy::cast_possible_wrap)]
        let d = y as i64 - x as i64;
        println!("{pos:<10} {:<16} {x:>10} {y:>10} {d:>+9}", "(all)");
    }
}
