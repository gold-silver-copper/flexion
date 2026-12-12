//! The paired comparison of two saved `try` runs (`compare`): bundles of
//! every scored form (see [`flexion_train::bundle`]).

use flexion_train::bundle::{Context, Inputs, Line, Scope};
use flexion_train::eval::Outcome;
use flexion_train::extract::Of;
use flexion_train::measure::{self, Paired};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// What a saved run's file is named after its language, in a sweep.
pub const RUN: &str = "jsonl.gz";

/// A scored word: its group (what its entry is and whether it is a training
/// word's root, as `own/new`, or how it was asked), and per cell its
/// outcome and the cell's name.
#[derive(Default)]
struct Scored {
    group: String,
    family: String,
    cells: BTreeMap<usize, (Outcome, String, Option<String>)>,
}

/// A cell both runs scored: its outcome in the first and in the second, and
/// whether it is one of those `--apart` names.
type Both = (Outcome, Outcome, bool);

/// `(pos, mode)` → word → its scored cells.
type Run = BTreeMap<(String, String), BTreeMap<String, Scored>>;

/// `(pos, file)` → bytes of a run's generated files.
type Bytes = BTreeMap<(String, String), usize>;

#[derive(PartialEq)]
struct PartContract {
    context: Context,
    policy: String,
    inputs: Inputs,
    cells: Vec<String>,
    citation: Vec<usize>,
    rosters: BTreeMap<bool, Vec<flexion_train::bundle::Entry>>,
}

#[derive(Default, PartialEq)]
struct Contract {
    language: String,
    parts: BTreeMap<(String, u64), PartContract>,
}

#[derive(Default)]
struct Saved {
    run: Run,
    bytes: Bytes,
    contract: Contract,
    policies: BTreeSet<Option<String>>,
}

fn read(path: &Path, strict: bool) -> Result<Saved, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut saved = Saved::default();
    let contract = &mut saved.contract;
    let mut open = false;
    let mut header = None;
    let mut current = None;
    let mut pending = false;
    let (mut part, mut cells) = (String::new(), Vec::new());
    let (mut held, mut own) = (Vec::new(), Vec::new());
    for line in flexion_train::bundle::lines(file) {
        match line.map_err(|e| format!("{}: {e}", path.display()))? {
            Line::Run {
                language,
                settings,
                given_policy,
                context,
            } => {
                if !contract.language.is_empty() && language != contract.language {
                    return Err("multiple languages in one bundle".into());
                }
                contract.language = language;
                saved.policies.insert(given_policy.clone());
                if strict {
                    let mut ctx = context.ok_or("missing run context; regenerate this bundle")?;
                    let policy = given_policy.ok_or("missing Given policy")?;
                    if open
                        || pending
                        || ctx.fold > 9
                        || contract.language.is_empty()
                        || policy.is_empty()
                        || settings.is_empty()
                    {
                        return Err("invalid run header".into());
                    }
                    eprintln!(
                        "{}: fold {} trainer {:016x}, {settings}",
                        path.display(),
                        ctx.fold,
                        ctx.revision
                    );
                    // Compare different trainers on the same realized inputs.
                    ctx.revision = 0;
                    header = Some((ctx, policy));
                    pending = true;
                }
            }
            Line::Part {
                name,
                cells: c,
                citation,
                inputs,
            } => {
                if strict {
                    let (context, policy) = header.clone().ok_or("missing run header")?;
                    if open || name.is_empty() {
                        return Err("unnamed or unfinished part".into());
                    }
                    current = Some(PartContract {
                        context,
                        policy,
                        cells: c.clone(),
                        citation,
                        inputs: inputs.ok_or("missing learner inputs")?,
                        rosters: BTreeMap::new(),
                    });
                    pending = false;
                }
                open = true;
                held.clear();
                own.clear();
                (part, cells) = (name, c);
            }
            Line::Entries {
                own: is_own,
                entries,
            } => {
                if strict {
                    let part_info = current.as_mut().ok_or("roster outside part")?;
                    let mut ids = BTreeSet::new();
                    for e in &entries {
                        if !ids.insert(&e.id) || e.identity.is_none() {
                            return Err(format!("{part}: duplicate or missing entry identity"));
                        }
                    }
                    if part_info.rosters.insert(is_own, entries.clone()).is_some() {
                        return Err(format!("{part}: repeated roster"));
                    }
                }
                if is_own {
                    own = entries;
                } else {
                    held = entries;
                }
            }
            Line::Bytes(files) => {
                saved
                    .bytes
                    .extend(files.into_iter().map(|(f, n)| ((part.clone(), f), n)));
            }
            Line::Form {
                scope,
                outcome: o,
                gold,
                ..
            } => {
                let entry = (if scope.own() { &own } else { &held })
                    .get(o.word)
                    .ok_or_else(|| format!("{part}: word {} outside roster", o.word))?;
                if strict {
                    if !open || gold.is_none() {
                        return Err(format!("{part}: form outside part or missing gold"));
                    }
                    if let Scope::Given(k) = scope {
                        let selected = entry
                            .identity
                            .as_ref()
                            .and_then(|id| id.given.get(..k))
                            .ok_or("missing supplied cells")?;
                        if selected.contains(&o.cell) {
                            return Err("scored a supplied cell".into());
                        }
                    }
                }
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
                let scored = (saved
                    .run
                    .entry((part.clone(), format!("{scope:?}")))
                    .or_default())
                .entry(match &current {
                    Some(info) => format!("{}:{}", info.context.fold, entry.id),
                    None => entry.id.clone(),
                })
                .or_default();
                scored.group = group;
                if scored.cells.is_empty() {
                    scored.family = entry
                        .identity
                        .as_ref()
                        .map_or_else(|| entry.id.clone(), |id| id.family.clone());
                }
                let name = cells.get(o.cell).cloned().ok_or("cell outside schema")?;
                if scored.cells.insert(o.cell, (o, name, gold)).is_some() {
                    return Err(format!("{part} {scope:?}: duplicate entry/cell"));
                }
            }
            Line::Floor(_) => {}
            Line::Facts(_) => {
                if strict {
                    let info = current.take().ok_or("facts outside part")?;
                    if !info.rosters.contains_key(&false)
                        || contract
                            .parts
                            .insert((part.clone(), info.context.fold), info)
                            .is_some()
                    {
                        return Err(format!(
                            "{part}: missing held roster or duplicate part in fold"
                        ));
                    }
                }
                open = false;
            }
        }
    }
    if saved.run.is_empty() || (strict && (open || pending)) {
        return Err(format!("{}: empty or unfinished run", path.display()));
    }
    Ok(saved)
}

/// `cargo xtask compare <a> <b>`: per part of speech and mode, top-1 of
/// each run on the forms both scored, the paired bootstrap 95% interval of
/// b − a (resampling words), and the sign test over words.
pub fn compare(a: &Path, b: &Path, apart: Option<&str>, strict: bool) -> Result<(), String> {
    if a.is_dir() && b.is_dir() {
        return sweeps(a, b, apart, strict);
    }
    compare_files(a, b, apart, strict, None)
}

fn compare_files(
    a: &Path,
    b: &Path,
    apart: Option<&str>,
    strict: bool,
    lang: Option<&str>,
) -> Result<(), String> {
    let (left, right) = (read(a, strict)?, read(b, strict)?);
    if strict
        && (left.contract != right.contract || lang.is_some_and(|l| l != left.contract.language))
    {
        return Err(
            "different language, run context, sampler, cell schema or entry identities".into(),
        );
    }
    let (mut ra, mut rb) = (left.run, right.run);
    if left.policies != right.policies || left.policies.len() > 1 {
        if strict {
            return Err("mixed or different sampling policies".into());
        }
        for run in [&mut ra, &mut rb] {
            run.retain(|(part, mode), words| {
                if mode.starts_with("Given(") {
                    eprintln!(
                        "skipping {part} {mode}: different sampling policies ({} entries)",
                        words.len()
                    );
                    false
                } else {
                    true
                }
            });
        }
    }
    let size = |run: &Run| {
        run.values()
            .flat_map(|ws| ws.values())
            .map(|w| w.cells.len())
            .sum::<usize>()
    };
    let mut common = 0;
    for (key, words) in &ra {
        for (id, word) in words {
            let Some(other) = rb.get(key).and_then(|ws| ws.get(id)) else {
                continue;
            };
            for (cell, (_, name, gold)) in &word.cells {
                if let Some((_, n, g)) = other.cells.get(cell) {
                    if name != n || (gold.is_some() && g.is_some() && gold != g) {
                        return Err(format!("{key:?}: changed name or gold at cell {cell}"));
                    }
                    common += 1;
                }
            }
        }
    }
    let (only_a, only_b) = (size(&ra) - common, size(&rb) - common);
    eprintln!("scored cells: {common} shared, {only_a} only in A, {only_b} only in B");
    if common == 0 || (strict && (only_a != 0 || only_b != 0)) {
        return Err("empty intersection or unequal strict scope".into());
    }
    compare_bytes(&left.bytes, &right.bytes);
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
        if strict {
            let mut families = BTreeMap::<&str, Paired>::new();
            let entries = paired(&words, &all, right);
            if entries.len() != wa.len() {
                return Err("lost entries during strict pairing".into());
            }
            let mut delta = 0.0;
            for (word, pair) in wa.values().zip(&entries) {
                let family = families.entry(&word.family).or_default();
                family.a += pair.a;
                family.b += pair.b;
                family.forms += pair.forms;
                delta += (pair.b as f64 - pair.a as f64) / pair.forms as f64;
            }
            let c = measure::compare(&families.into_values().collect::<Vec<_>>());
            println!(
                "  equal-entry change {:+.2} pp; form-weighted change {:+.2} pp (95% interval over {} families {:+.2} … {:+.2} pp)",
                100.0 * delta / entries.len() as f64,
                100.0 * (c.b - c.a),
                c.words,
                100.0 * c.low,
                100.0 * c.high
            );
        }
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
            .filter_map(|(cell, (x, name, _))| {
                let (y, _, _) = cb.cells.get(cell)?;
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

fn summary(dir: &Path, strict: bool) -> Result<BTreeMap<String, (f64, f64)>, String> {
    let read = |name: &str| {
        let path = dir.join(name);
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let text = read("summary.tsv")?;
    let mut lines = text.lines();
    if lines.next() != Some("language\tseconds\tpeak MB") {
        return Err("invalid sweep header".into());
    }
    let mut result = BTreeMap::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let &[lang, secs, peak] = fields.as_slice() else {
            return Err("invalid sweep row".into());
        };
        let parse = |s: &str| {
            s.parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && *x >= 0.0)
                .ok_or("invalid sweep timing or memory")
        };
        if lang.is_empty()
            || lang.contains('/')
            || result
                .insert(lang.to_string(), (parse(secs)?, parse(peak)?))
                .is_some()
        {
            return Err(format!("invalid or duplicate sweep language {lang}"));
        }
    }
    if result.is_empty() {
        return Err("empty sweep".into());
    }
    if strict {
        let expected = read("languages.txt")?;
        if result.len() != expected.lines().count()
            || expected.lines().collect::<BTreeSet<_>>()
                != result.keys().map(String::as_str).collect()
        {
            return Err(format!("{}: incomplete sweep", dir.display()));
        }
        for lang in result.keys() {
            if !dir.join(format!("{lang}.{RUN}")).is_file() {
                return Err(format!("missing {lang} results"));
            }
        }
    }
    Ok(result)
}

/// Two sweeps (`cargo xtask sweep`): every language both have, compared as
/// two runs are, then each language's time and peak memory in b against a.
fn sweeps(a: &Path, b: &Path, apart: Option<&str>, strict: bool) -> Result<(), String> {
    let (sa, sb) = (summary(a, strict)?, summary(b, strict)?);
    if strict && sa.keys().ne(sb.keys()) {
        return Err("different sweep languages".into());
    }
    let mut compared = 0;
    for lang in sb.keys().filter(|l| !sa.contains_key(*l)) {
        eprintln!("only in B: {lang}");
    }
    for (lang, &(secs_a, peak_a)) in &sa {
        let file = format!("{lang}.{RUN}");
        let (fa, fb) = (a.join(&file), b.join(&file));
        let Some(&(secs_b, peak_b)) = sb.get(lang) else {
            eprintln!("only in A: {lang}");
            continue;
        };
        println!(
            "\n{lang}: time {secs_a:.0}s → {secs_b:.0}s (×{:.2}), peak {peak_a:.0} → {peak_b:.0} MB (×{:.2})",
            secs_b / secs_a.max(1.0),
            peak_b / peak_a.max(1.0)
        );
        compare_files(&fa, &fb, apart, strict, Some(lang))?;
        compared += 1;
    }
    if compared == 0 {
        return Err("no common languages".into());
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
