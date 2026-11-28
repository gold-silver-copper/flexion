//! `cargo xtask gate`: the checks CI runs, locally. `[-p <pkg>]`: format,
//! clippy and the tests (of that package); `--cost <all|a,b>
//! [--max-rss-mb N]`: a clean debug build of each language crate (requires
//! GNU `/usr/bin/time`), its time, peak memory and .rlib size, failing if
//! one peaks at `N` MB (1536) or more.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// The peak memory a language crate's build may reach, in MB (CI's bar).
const MAX_RSS_MB: u64 = 1536;

const GATE_USAGE: &str =
    "usage: cargo xtask gate [-p <pkg>] | cargo xtask gate --cost <all|a,b> [--max-rss-mb N]";

#[derive(Debug, PartialEq, Eq)]
enum Mode {
    Check { package: Option<String> },
    Cost { crates: String, max_rss_mb: u64 },
}

pub fn run(args: &[String]) -> Result<(), String> {
    match parse_args(args)? {
        Mode::Cost { crates, max_rss_mb } => cost(&crates, max_rss_mb),
        Mode::Check { package } => {
            let scope: Vec<&str> = match &package {
                Some(p) => vec!["-p", p],
                None => vec!["--workspace"],
            };
            cargo(&["fmt", "--all", "--check"])?;
            let clippy = [
                &["clippy"][..],
                &scope,
                &["--all-targets", "--", "-D", "warnings"],
            ];
            cargo(&clippy.concat())?;
            cargo(&[&["test"][..], &scope].concat())
        }
    }
}

fn parse_args(args: &[String]) -> Result<Mode, String> {
    let mut package: Option<String> = None;
    let mut crates: Option<String> = None;
    let mut max_rss_mb: Option<u64> = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-p" => {
                if package.is_some() {
                    return Err(format!("duplicate -p\n{GATE_USAGE}"));
                }
                let val = it
                    .next()
                    .filter(|v| !v.is_empty() && !v.starts_with('-'))
                    .ok_or_else(|| format!("missing value for -p\n{GATE_USAGE}"))?;
                package = Some(val.clone());
            }
            "--cost" => {
                if crates.is_some() {
                    return Err(format!("duplicate --cost\n{GATE_USAGE}"));
                }
                let val = it
                    .next()
                    .filter(|v| !v.is_empty() && !v.starts_with('-'))
                    .ok_or_else(|| format!("missing value for --cost\n{GATE_USAGE}"))?;
                crates = Some(val.clone());
            }
            "--max-rss-mb" => {
                if max_rss_mb.is_some() {
                    return Err(format!("duplicate --max-rss-mb\n{GATE_USAGE}"));
                }
                let val = it
                    .next()
                    .ok_or_else(|| format!("missing value for --max-rss-mb\n{GATE_USAGE}"))?;
                let n = val
                    .parse::<u64>()
                    .ok()
                    .filter(|&n| n > 0)
                    .ok_or("bad --max-rss-mb")?;
                max_rss_mb = Some(n);
            }
            other => return Err(format!("unknown flag {other:?}\n{GATE_USAGE}")),
        }
    }
    match (crates, package, max_rss_mb) {
        (Some(_), Some(_), _) => Err(format!("-p cannot be combined with --cost\n{GATE_USAGE}")),
        (None, _, Some(_)) => Err(format!("--max-rss-mb requires --cost\n{GATE_USAGE}")),
        (Some(crates), None, max) => Ok(Mode::Cost {
            crates,
            max_rss_mb: max.unwrap_or(MAX_RSS_MB),
        }),
        (None, package, None) => Ok(Mode::Check { package }),
    }
}

/// Run `cargo <args>` in the workspace, failing if it fails.
fn cargo(args: &[&str]) -> Result<(), String> {
    eprintln!("gate: cargo {}", args.join(" "));
    let status = Command::new("cargo")
        .args(args)
        .current_dir(crate::workspace())
        .status()
        .map_err(|e| format!("cargo {}: {e}", args.join(" ")))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {} failed", args.join(" ")))
    }
}

/// Private scratch directory removed on drop (never opens preexisting files/FIFOs).
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn create() -> Result<Self, String> {
        let base = std::env::temp_dir();
        let pid = std::process::id();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        for attempt in 0u32..64 {
            let dir = base.join(format!("flexion-gate-{pid}-{nanos}-{attempt}"));
            match std::fs::create_dir(&dir) {
                Ok(()) => return Ok(Self(dir)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("create scratch dir {}: {e}", dir.display())),
            }
        }
        Err("could not create unique scratch directory".into())
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Extract the `.rlib` path reported by `cargo build --message-format=json-render-diagnostics`
/// for package `crate_name`.
fn rlib_from_cargo_json(stdout: &str, crate_name: &str) -> Result<PathBuf, String> {
    let target_name = crate_name.replace('-', "_");
    let mut found: Option<PathBuf> = None;
    for line in stdout.lines() {
        let Ok(val) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if val.get("reason").and_then(serde_json::Value::as_str) != Some("compiler-artifact") {
            continue;
        }
        if val
            .get("target")
            .and_then(|t| t.get("name"))
            .and_then(serde_json::Value::as_str)
            != Some(target_name.as_str())
        {
            continue;
        }
        if let Some(files) = val.get("filenames").and_then(serde_json::Value::as_array) {
            for f in files.iter().filter_map(serde_json::Value::as_str) {
                if f.ends_with(".rlib") {
                    found = Some(PathBuf::from(f));
                }
            }
        }
    }
    found.ok_or_else(|| format!("cargo did not report a .rlib artifact for {crate_name}"))
}

/// Build each crate of `crates` (`all`: every language's) clean, one at a
/// time, and print a table of what each cost.
fn cost(crates: &str, max_rss_mb: u64) -> Result<(), String> {
    let root = crate::workspace();
    let names: Vec<String> = if crates == "all" {
        let dir = root.join("languages");
        let mut names = std::fs::read_dir(&dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .filter_map(Result::ok)
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect::<Vec<_>>();
        names.sort();
        names
    } else {
        crates
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    };
    if names.is_empty() {
        return Err("no crates specified for --cost".into());
    }
    cargo(&["build", "-q", "-p", "flexion"])?;
    let scratch = ScratchDir::create()?;
    let mut table = String::from("| crate | seconds | peak MB | rlib MB |\n|---|---:|---:|---:|\n");
    let mut over = Vec::new();
    for (i, name) in names.iter().enumerate() {
        cargo(&["clean", "-q", "-p", name])?;
        let out = scratch.path().join(format!("{i}.time"));
        let output = Command::new("/usr/bin/time")
            .args(["-f", "%e %M", "-o"])
            .arg(&out)
            .args([
                "cargo",
                "build",
                "-q",
                "--message-format=json-render-diagnostics",
                "-p",
                name,
            ])
            .current_dir(&root)
            .output()
            .map_err(|e| format!("/usr/bin/time: {e}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("cargo build -p {name} failed\n{stderr}"));
        }
        let text = std::fs::read_to_string(&out).map_err(|e| format!("{}: {e}", out.display()))?;
        let (seconds, kb) = parse_time_output(&text)?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let rlib_path = rlib_from_cargo_json(&stdout, name)?;
        let rlib_bytes = std::fs::metadata(&rlib_path)
            .map_err(|e| format!("missing rlib {}: {e}", rlib_path.display()))?
            .len();
        table.push_str(&format!(
            "| {name} | {seconds:.2} | {} | {} |\n",
            kb / 1024,
            rlib_bytes / 1_048_576
        ));
        if let Err(e) = check_rss_limit(name, kb, max_rss_mb) {
            over.push(e);
        }
    }
    print!("{table}");
    if over.is_empty() {
        Ok(())
    } else {
        Err(over.join("; "))
    }
}

/// `(seconds, peak KB)` from what `/usr/bin/time -f "%e %M"` wrote: its last
/// line (a line before it says the command failed).
pub fn parse_time_output(text: &str) -> Result<(f64, u64), String> {
    let bad = || format!("bad /usr/bin/time output {text:?}");
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .ok_or_else(bad)?;
    let mut parts = line.split_whitespace();
    let (Some(s), Some(kb), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(bad());
    };
    let seconds = s
        .parse::<f64>()
        .ok()
        .filter(|s| s.is_finite() && *s >= 0.0)
        .ok_or_else(bad)?;
    let kb = kb.parse::<u64>().ok().filter(|&k| k > 0).ok_or_else(bad)?;
    Ok((seconds, kb))
}

/// Whether a build of `name` that peaked at `peak_kb` stays under
/// `max_rss_mb`.
pub fn check_rss_limit(name: &str, peak_kb: u64, max_rss_mb: u64) -> Result<(), String> {
    let mb = peak_kb / 1024;
    if mb >= max_rss_mb {
        Err(format!(
            "{name} peaked at {mb} MB, the limit is under {max_rss_mb} MB"
        ))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn parse_args_rejects_malformed_and_mixed_flags() {
        assert_eq!(parse_args(&s(&[])), Ok(Mode::Check { package: None }));
        assert_eq!(
            parse_args(&s(&["-p", "flexion"])),
            Ok(Mode::Check {
                package: Some("flexion".into())
            })
        );
        assert_eq!(
            parse_args(&s(&["--cost", "english"])),
            Ok(Mode::Cost {
                crates: "english".into(),
                max_rss_mb: MAX_RSS_MB
            })
        );
        assert_eq!(
            parse_args(&s(&["--cost", "all", "--max-rss-mb", "1536"])),
            Ok(Mode::Cost {
                crates: "all".into(),
                max_rss_mb: 1536
            })
        );
        for bad in [
            &["--cost"][..],
            &["--cost=english"][..],
            &["--cost", "english", "--max-rss-mb"][..],
            &["--cost", "english", "--max-rss-mb", "0"][..],
            &[
                "--cost",
                "english",
                "--max-rss-mb",
                "1",
                "--max-rss-mb",
                "2",
            ][..],
            &["--max-rss-mb", "1"][..],
            &["-p", "flexion", "--cost", "english"][..],
            &["--bogus"][..],
        ] {
            assert!(parse_args(&s(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn time_output_parses_and_rss_limit_is_exclusive() {
        assert_eq!(parse_time_output("12.34 567890\n"), Ok((12.34, 567890)));
        assert_eq!(
            parse_time_output("Command exited with non-zero status 1\n0.50 2048\n"),
            Ok((0.5, 2048))
        );
        for bad in [
            "", "\n", "12.34", "12.34 x", "12.34 0", "x 100", "1 2 3", "-1.0 100", "1.0 -100",
            "inf 1",
        ] {
            assert!(parse_time_output(bad).is_err(), "{bad:?}");
        }
        assert!(check_rss_limit("a", 1535 * 1024 + 1023, 1536).is_ok());
        assert!(check_rss_limit("a", 1536 * 1024, 1536).is_err());
        assert!(check_rss_limit("a", 4096 * 1024, 1536).is_err());
    }
}
