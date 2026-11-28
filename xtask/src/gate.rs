//! `cargo xtask gate`: the checks CI runs, locally. `[-p <pkg>]`: format,
//! clippy and the tests (of that package); `--cost <all|a,b>
//! [--max-rss-mb N]`: a clean debug build of each language crate, its time,
//! peak memory and .rlib size, failing if one peaks at `N` MB (1024) or
//! more.

use std::path::PathBuf;
use std::process::Command;

/// The peak memory a language crate's build may reach, in MB (CI's bar).
const MAX_RSS_MB: u64 = 1024;

pub fn run(args: &[String]) -> Result<(), String> {
    let flag = |f: &str| {
        args.windows(2)
            .find(|w| w.first().is_some_and(|x| x == f))
            .and_then(|w| w.get(1))
            .cloned()
    };
    if let Some(crates) = flag("--cost") {
        let max = flag("--max-rss-mb").map_or(Ok(MAX_RSS_MB), |n| {
            n.parse::<u64>()
                .ok()
                .filter(|&n| n > 0)
                .ok_or("bad --max-rss-mb")
        })?;
        return cost(&crates, max);
    }
    let package = flag("-p");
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
        crates.split(',').map(str::to_string).collect()
    };
    cargo(&["build", "-q", "-p", "flexion"])?;
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or(root.join("target"), PathBuf::from);
    let mut table = String::from("| crate | seconds | peak MB | rlib MB |\n|---|---:|---:|---:|\n");
    let mut over = Vec::new();
    for name in &names {
        cargo(&["clean", "-q", "-p", name])?;
        let out = std::env::temp_dir().join(format!("gate-{}-{name}.time", std::process::id()));
        let status = Command::new("/usr/bin/time")
            .args(["-f", "%e %M", "-o"])
            .arg(&out)
            .args(["cargo", "build", "-q", "-p", name])
            .current_dir(&root)
            .status();
        let text = std::fs::read_to_string(&out);
        let _ = std::fs::remove_file(&out);
        let status = status.map_err(|e| format!("/usr/bin/time: {e}"))?;
        if !status.success() {
            return Err(format!("cargo build -p {name} failed"));
        }
        let (seconds, kb) =
            parse_time_output(&text.map_err(|e| format!("{}: {e}", out.display()))?)?;
        // Cargo copies the crate's .rlib up to the profile's directory.
        let rlib = target.join(format!("debug/lib{}.rlib", name.replace('-', "_")));
        let rlib = std::fs::metadata(rlib).map_or(0, |m| m.len()) / 1_048_576;
        table.push_str(&format!(
            "| {name} | {seconds:.2} | {} | {rlib} |\n",
            kb / 1024
        ));
        if let Err(e) = check_rss_limit(name, kb, max_rss_mb) {
            eprintln!("error: {e}");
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
    Ok((seconds, kb.parse::<u64>().map_err(|_| bad())?))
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

    #[test]
    fn time_output_parses_and_rss_limit_is_exclusive() {
        assert_eq!(parse_time_output("12.34 567890\n"), Ok((12.34, 567890)));
        assert_eq!(
            parse_time_output("Command exited with non-zero status 1\n0.50 2048\n"),
            Ok((0.5, 2048))
        );
        for bad in [
            "", "\n", "12.34", "12.34 x", "x 100", "1 2 3", "-1.0 100", "1.0 -100", "inf 1",
        ] {
            assert!(parse_time_output(bad).is_err(), "{bad:?}");
        }
        assert!(check_rss_limit("a", 1023 * 1024 + 1023, 1024).is_ok());
        assert!(check_rss_limit("a", 0, 1024).is_ok());
        assert!(check_rss_limit("a", 1024 * 1024, 1024).is_err());
        assert!(check_rss_limit("a", 4096 * 1024, 1024).is_err());
    }
}
