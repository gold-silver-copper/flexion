//! `cargo xtask sig23 all`: every task language scored, each in a process of
//! its own, and `manifest.tsv` saying what the scores came from: the commit
//! this binary was built from, whether its tree had changes, the hash of each
//! training and scored file, and per language its rows and how many each
//! system (suffix rules, ours, and B) got right, with their total. B is scored twice where the language
//! has a spelling configuration: with it, and without (`--generic`, as every
//! other language is).
//!
//! Left out on purpose:
//! - The commit is the checkout's, not one bound into the build: `cargo xtask`
//!   rebuilds from the checkout, and running a binary kept across a checkout
//!   switch is not a supported way to run it.
//! - Inputs replaced while a run is in flight are not guarded against: the
//!   data files are not changed under a run.
//! - The configuration fingerprint covers only `.rs` files under
//!   `flexion-configs/src`: there are no other files there.

use super::{ANSWER_COLUMNS, right};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

/// The 27 languages of SIGMORPHON 2023 Part 1.
pub(super) const CODES: [&str; 27] = [
    "afb",
    "amh",
    "arz",
    "bel",
    "dan",
    "deu",
    "eng",
    "fin",
    "fra",
    "grc",
    "heb",
    "heb_unvoc",
    "hun",
    "hye",
    "ita",
    "jap",
    "kat",
    "klr",
    "mkd",
    "nav",
    "rus",
    "san",
    "sme",
    "spa",
    "sqi",
    "swa",
    "tur",
];

/// One language's line of the manifest.
#[derive(Debug, Clone, PartialEq)]
struct Line {
    code: String,
    /// The training and scored files' `git hash-object`.
    trn: String,
    dev: String,
    rows: usize,
    a: usize,
    b: usize,
    /// B without the language's configuration (`b` where it has none).
    generic: usize,
}

/// `git -C dir <args>`'s output.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {} in {}: {}",
            args.join(" "),
            dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("git {}: {e}", args.join(" ")))
}

/// The commit `dir` is at and whether its tree has changes, untracked files
/// included; a tree with changes is refused unless `dirty` allows it.
fn commit(dir: &Path, dirty: bool) -> Result<(String, bool), String> {
    let sha = git(dir, &["rev-parse", "HEAD"])?.trim().to_string();
    let changed = !git(dir, &["status", "--porcelain", "--untracked-files=all"])?
        .trim()
        .is_empty();
    if changed && !dirty {
        return Err(format!(
            "{} has uncommitted changes: commit them, or pass --dirty (the manifest says so)",
            dir.display()
        ));
    }
    Ok((sha, changed))
}

/// How many rows a `sig23 --out` file has, and how many of them our suffix
/// rules and B got right (an empty answer is none). A header without their
/// columns, in their place, is refused.
fn tally(tsv: &str) -> Result<(usize, usize, usize), String> {
    let mut lines = tsv.lines();
    if !lines
        .next()
        .is_some_and(|h| h.split('\t').take(5).eq(ANSWER_COLUMNS.split('\t')))
    {
        return Err(format!(
            "not a sig23 --out file: its header is not {ANSWER_COLUMNS:?}"
        ));
    }
    fn answer(s: &str) -> Option<&str> {
        (!s.is_empty()).then_some(s)
    }
    let (mut rows, mut a, mut b) = (0, 0, 0);
    for line in lines {
        let cols: Vec<&str> = line.split('\t').collect();
        let (Some(gold), Some(ans_a), Some(ans_b)) = (cols.get(2), cols.get(3), cols.get(4)) else {
            return Err(format!("row {rows}: fewer than five columns"));
        };
        rows += 1;
        a += usize::from(right(answer(ans_a), gold));
        b += usize::from(right(answer(ans_b), gold));
    }
    Ok((rows, a, b))
}

/// The manifest: the commit and whether its tree had changes, then a line
/// per language and their total.
fn render(sha: &str, changed: bool, lines: &[Line]) -> String {
    let mut out = format!(
        "commit\t{sha}\ndirty\t{}\ncode\ttrn (git hash-object)\tdev (git hash-object)\trows\tsuffix rules (ours)\tB\tB generic\n",
        if changed { "yes" } else { "no" }
    );
    let (mut rows, mut a, mut b, mut generic) = (0, 0, 0, 0);
    for l in lines {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            l.code, l.trn, l.dev, l.rows, l.a, l.b, l.generic
        ));
        rows += l.rows;
        a += l.a;
        b += l.b;
        generic += l.generic;
    }
    out.push_str(&format!("total\t\t\t{rows}\t{a}\t{b}\t{generic}\n"));
    out
}

/// The arguments of the child that scores `code` into `tsv`, without its
/// configuration when `generic`.
fn child_args(code: &str, generic: bool, tsv: &Path) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> =
        vec!["sig23".into(), code.into(), "--out".into(), tsv.into()];
    args.extend(generic.then(|| "--generic".into()));
    args
}

/// Score one language in a process of its own, its output in
/// `<out>/<code>.log` and its answers in `<out>/<code>.tsv` (with `generic`,
/// `<code>.generic.*`); its rows and the right answers of our suffix rules
/// and of B.
fn score(
    exe: &Path,
    code: &str,
    generic: bool,
    Begun { out, .. }: &Begun,
) -> Result<(usize, usize, usize), String> {
    let stem = if generic {
        format!("{code}.generic")
    } else {
        code.to_string()
    };
    let (tsv, log) = (
        out.join(format!("{stem}.tsv")),
        out.join(format!("{stem}.log")),
    );
    let file = std::fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = file
        .try_clone()
        .map_err(|e| format!("{}: {e}", log.display()))?;
    let status = Command::new(exe)
        .args(child_args(code, generic, &tsv))
        .stdin(Stdio::null())
        .stdout(file)
        .stderr(err)
        .status()
        .map_err(|e| format!("{}: {e}", exe.display()))?;
    if !status.success() {
        return Err(format!("{stem}: {status}; see {}", log.display()));
    }
    let text = std::fs::read_to_string(&tsv).map_err(|e| format!("{}: {e}", tsv.display()))?;
    tally(&text).map_err(|e| format!("{}: {e}", tsv.display()))
}

/// A run's output directory with no manifest in it, and where its manifest
/// goes. Only [`begin`] makes one and only with one does [`score`] replace
/// answers, so no child runs before an earlier run's manifest is gone.
#[derive(Debug, PartialEq)]
struct Begun {
    out: PathBuf,
    manifest: PathBuf,
}

/// Make `out` and remove a manifest there from an earlier run, before any
/// child replaces that run's answers: a run that fails leaves no manifest
/// describing other answers.
fn begin(out: PathBuf) -> Result<Begun, String> {
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let manifest = out.join("manifest.tsv");
    match std::fs::remove_file(&manifest) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("{}: {e}", manifest.display()))
        }
        _ => Ok(Begun { out, manifest }),
    }
}

/// How many workers `lanes` asks for: at least one, and at most one per
/// language.
fn workers(lanes: usize) -> usize {
    lanes.clamp(1, CODES.len())
}

/// `cargo xtask sig23 all`: score every language, `lanes` at once, into
/// `out_dir` (default `target/sig23` of the checkout this binary was built
/// from) and write `manifest.tsv` there. Refuses a checkout with changes
/// unless `dirty`, which the manifest records.
pub(crate) fn all(out_dir: Option<PathBuf>, dirty: bool, lanes: usize) -> Result<(), String> {
    let started = Instant::now();
    let checkout = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let (sha, changed) = commit(&checkout, dirty)?;
    let begun = begin(out_dir.unwrap_or_else(|| checkout.join("target/sig23")))?;
    let path = &begun.manifest;
    let exe = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let data = crate::home().join(".cache/flexion/sigmorphon2023");
    let hash = |file: String| {
        let path = data.join(file);
        let path = path
            .to_str()
            .ok_or(format!("{}: not UTF-8", path.display()))?;
        Ok::<_, String>(git(&checkout, &["hash-object", path])?.trim().to_string())
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    let lane = || {
        let mut done = Vec::new();
        while let Some(&code) = CODES.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let line = score(&exe, code, false, &begun).and_then(|(rows, a, b)| {
                let generic = match super::config(code) {
                    Some(_) => score(&exe, code, true, &begun)?.2,
                    None => b,
                };
                println!(
                    "  {code}: rows {rows} | suffix rules (ours) {a} | B {b} | B generic {generic}"
                );
                Ok(Line {
                    code: code.to_string(),
                    trn: hash(format!("{code}.trn"))?,
                    dev: hash(format!("{code}.dev"))?,
                    rows,
                    a,
                    b,
                    generic,
                })
            });
            done.push(line);
        }
        done
    };
    let mut lines = std::thread::scope(|s| {
        let handles = (0..workers(lanes))
            .map(|_| {
                (std::thread::Builder::new().spawn_scoped(s, lane))
                    .map_err(|e| format!("starting a lane: {e}"))
            })
            .collect::<Result<Vec<_>, String>>()?;
        handles
            .into_iter()
            .map(|h| h.join().map_err(|_| "a lane panicked".to_string()))
            .collect::<Result<Vec<_>, String>>()
    })?
    .into_iter()
    .flatten()
    .collect::<Result<Vec<Line>, String>>()?;
    lines.sort_by(|x, y| x.code.cmp(&y.code));
    let manifest = render(&sha, changed, &lines);
    std::fs::write(path, &manifest).map_err(|e| format!("{}: {e}", path.display()))?;
    print!("{manifest}");
    println!(
        "  {} in {:.1}s",
        path.display(),
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_total_is_the_sum_of_its_languages() {
        let line = |code: &str, rows, a, b, generic| Line {
            code: code.into(),
            trn: "t".into(),
            dev: "d".into(),
            rows,
            a,
            b,
            generic,
        };
        let text = render(
            "abc",
            true,
            &[
                line("deu", 1000, 774, 848, 840),
                line("swa", 1000, 644, 969, 969),
            ],
        );
        let table: Vec<Vec<&str>> = text
            .lines()
            .skip(3)
            .map(|l| l.split('\t').collect())
            .collect();
        let (body, total) = table.split_at(table.len() - 1);
        for col in 3..7 {
            let sum: usize = body.iter().map(|l| l[col].parse::<usize>().unwrap()).sum();
            assert_eq!(total[0][col].parse::<usize>().unwrap(), sum, "column {col}");
        }
        assert_eq!(total[0][0], "total");
        assert!(text.starts_with("commit\tabc\ndirty\tyes\n"));
    }

    #[test]
    fn only_the_generic_child_is_told_generic() {
        let flags = |generic| {
            let args = child_args("deu", generic, Path::new("d/deu.tsv"));
            let args: Vec<String> = args.iter().map(|a| a.to_string_lossy().into()).collect();
            assert_eq!(
                args.get(..2),
                Some(&["sig23".to_string(), "deu".into()][..])
            );
            let flags = crate::Flags::parse(args.get(2..).unwrap_or_default()).unwrap();
            assert!(flags.validate_for("sig23").is_ok());
            assert!(crate::sig23_flags("deu", &flags).is_ok());
            flags
        };
        assert!(flags(true).switches.contains("--generic"));
        assert!(!flags(false).switches.contains("--generic"));
        assert_eq!(
            flags(false).values.get("--out").map(String::as_str),
            Some("d/deu.tsv")
        );
    }

    #[test]
    fn an_earlier_manifest_is_gone_before_scoring() {
        let dir = std::env::temp_dir().join(format!("sig23-begin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let out = dir.join("out");
        let begun = Begun {
            out: out.clone(),
            manifest: out.join("manifest.tsv"),
        };
        assert_eq!(begin(out.clone()).as_ref(), Ok(&begun));
        std::fs::write(out.join("manifest.tsv"), "commit\told\n").unwrap();
        std::fs::write(out.join("deu.tsv"), "answers").unwrap();
        let begun = Begun {
            out: out.clone(),
            manifest: out.join("manifest.tsv"),
        };
        assert_eq!(begin(out.clone()).as_ref(), Ok(&begun));
        assert!(!out.join("manifest.tsv").exists());
        assert!(out.join("deu.tsv").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn there_is_a_worker_and_at_most_one_per_language() {
        assert_eq!(workers(0), 1);
        assert_eq!(workers(8), 8);
        assert_eq!(workers(usize::MAX), CODES.len());
    }

    #[test]
    fn tally_counts_right_answers_and_no_answer_as_wrong() {
        // B right on both rows, ours on one and silent on the other.
        let rows = "0\tN;PL\thunde\thunde\thunde\n1\tN;SG\thund\t\thund\n";
        let tsv = format!("{ANSWER_COLUMNS}\n{rows}");
        assert_eq!(tally(&tsv), Ok((2, 1, 2)));
        assert!(tally("lemma\tform\n").is_err());
        // The header `--out` writes names the systems the manifest counts.
        let names: Vec<&str> = ANSWER_COLUMNS.split('\t').collect();
        assert_eq!(names.get(3..), Some(&["suffix rules (ours)", "B"][..]));
        assert!(tally(&format!("{ANSWER_COLUMNS}\tW\n{rows}")).is_ok());
        for header in [
            "row\tbundle\tgold\tA\tB",
            "row\tbundle\tgold\tB\tsuffix rules (ours)",
        ] {
            assert!(tally(&format!("{header}\n{rows}")).is_err(), "{header}");
        }
    }

    #[test]
    fn a_tree_with_changes_is_refused_unless_dirty() {
        let dir = std::env::temp_dir().join(format!("sig23-manifest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let run = |args: &[&str]| assert!(git(&dir, args).is_ok(), "git {args:?}");
        run(&["init", "-q"]);
        run(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "t",
        ]);
        // A configuration hiding untracked files hides none from the check.
        run(&["config", "status.showUntrackedFiles", "no"]);
        let (sha, changed) = commit(&dir, false).unwrap();
        assert_eq!(sha.len(), 40);
        assert!(!changed);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/new.rs"), "x").unwrap();
        assert!(commit(&dir, false).unwrap_err().contains("--dirty"));
        assert_eq!(commit(&dir, true), Ok((sha, true)));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
