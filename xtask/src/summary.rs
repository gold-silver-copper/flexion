//! The root README's tables of measurements: every crate README's own
//! tables, joined, so that a number is written once (by `build`) and copied
//! by code. A test holds the root README to them.

use std::path::Path;

/// Where the joined tables go in the root README.
const START: &str =
    "<!-- measured: `cargo xtask build` and `readme` write this from languages/*/README.md -->";
const END: &str = "<!-- /measured -->";

/// The headings a crate README's report begins at and ends before.
const FIRST: &str = "## How well it does";
const LAST: &str = "## Data and license";

/// The report of `language`'s crate README: from its measurements to its
/// data notice.
fn report<'r>(
    language: &str,
    readme: &'r str,
) -> Result<impl Iterator<Item = &'r str> + use<'r>, String> {
    let mut lines = readme.lines();
    let begins = lines.any(|l| l == FIRST);
    (begins && lines.clone().any(|l| l == LAST))
        .then(|| lines.take_while(|l| *l != LAST))
        .ok_or(format!("languages/{language}/README.md: no report"))
}

/// The tables of `readmes` (language, crate README) with the same heading
/// and columns as one table each, a language's rows under its name, in the
/// order they are first met.
pub fn tables(readmes: &[(&str, String)]) -> Result<String, String> {
    let mut joined: Vec<((&str, &str), Vec<String>)> = Vec::new();
    for (language, readme) in readmes {
        let mut heading = FIRST.trim_start_matches("## ");
        let mut lines = report(language, readme)?.peekable();
        while let Some(line) = lines.next() {
            if let Some(h) = line.strip_prefix("## ") {
                heading = h;
            }
            if !(line.starts_with("| |") && lines.peek().is_some_and(|l| l.starts_with("|---"))) {
                continue;
            }
            let key = (heading, line);
            let at = joined
                .iter()
                .position(|(k, _)| *k == key)
                .unwrap_or_else(|| {
                    joined.push((key, Vec::new()));
                    joined.len() - 1
                });
            lines.next();
            while let Some(row) = lines.next_if(|l| l.starts_with('|')) {
                if let Some((_, table)) = joined.get_mut(at) {
                    table.push(format!("| {language} {row}"));
                }
            }
        }
    }
    let mut out = String::new();
    for ((heading, header), rows) in joined {
        let columns = header.matches('|').count().saturating_sub(2);
        out.push_str(&format!(
            "\n**{heading}**\n\n| language | part of speech |{}\n|---|---{}|\n{}\n",
            header.strip_prefix("| |").unwrap_or(header).trim_end(),
            "|---:".repeat(columns),
            rows.join("\n")
        ));
    }
    Ok(out)
}

/// The crate READMEs of `workspace`, in the languages' order.
fn readmes(workspace: &Path) -> Result<Vec<(&'static str, String)>, String> {
    flexion_configs::all()
        .iter()
        .map(|lang| {
            let path = workspace
                .join("languages")
                .join(lang.name)
                .join("README.md");
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok((lang.name, text))
        })
        .collect()
}

/// The root README's text with its tables as the crate READMEs have them now.
fn rewritten(workspace: &Path) -> Result<(std::path::PathBuf, String, String), String> {
    let path = workspace.join("README.md");
    let old = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (before, rest) = old
        .split_once(START)
        .ok_or("README.md: no measured tables")?;
    let (_, after) = rest
        .split_once(END)
        .ok_or("README.md: measured tables don't end")?;
    let new = format!(
        "{before}{START}\n{}\n{END}{after}",
        tables(&readmes(workspace)?)?
    );
    Ok((path, old, new))
}

/// Write the root README's tables from the crate READMEs: by one process,
/// when no build is writing a crate (`readme`, and `build` once its crates
/// are written; a worker it started never does).
pub fn write(workspace: &Path) -> Result<(), String> {
    let (path, old, new) = rewritten(workspace)?;
    if old == new {
        return Ok(());
    }
    // Whole or not at all: a write cut short would lose the markers.
    let whole = path.with_extension(format!("md.{}", std::process::id()));
    std::fs::write(&whole, new)
        .and_then(|()| std::fs::rename(&whole, &path))
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn tables_join_by_heading_and_columns_under_each_language() {
        // A heading right after a table, and the same columns under another heading.
        let latin = "x\n| | skipped |\n|---|---:|\n| x | 0 |\n## How well it does\n| | top-1 |\n|---|---:|\n| noun | 1% |\n## Where the errors are\n| | top-1 |\n|---|---:|\n| noun | 9 |\n\n## Data and license\n| | no |\n|---|---|\n| a | b |\n";
        // The same heading over other columns.
        let greek = "x\n## How well it does\n\ntext\n\n| | top-1 |\n|---|---:|\n| noun | 2% |\n| verb | 2% |\n\n| | floor |\n|---|---:|\n| noun | 3% |\n\n## Data and license\n";
        let readmes = [("latin", latin.to_string()), ("greek", greek.to_string())];
        assert_eq!(
            super::tables(&readmes).as_deref(),
            Ok(
                "\n**How well it does**\n\n| language | part of speech | top-1 |\n|---|---|---:|\n| latin | noun | 1% |\n| greek | noun | 2% |\n| greek | verb | 2% |\n\n**Where the errors are**\n\n| language | part of speech | top-1 |\n|---|---|---:|\n| latin | noun | 9 |\n\n**How well it does**\n\n| language | part of speech | floor |\n|---|---|---:|\n| greek | noun | 3% |\n"
            )
        );
        // A README without its report is an error naming it, not a language left out.
        // Line ends as Windows checks them out are the same report.
        assert_eq!(
            super::tables(&[("latin", latin.replace('\n', "\r\n"))]),
            super::tables(&[("latin", latin.to_string())])
        );
        for cut in ["## How well it does", "## Data and license"] {
            let damaged = [("latin", latin.replace(cut, "## Other"))];
            assert_eq!(
                super::tables(&damaged),
                Err("languages/latin/README.md: no report".into())
            );
        }
    }

    #[test]
    fn the_root_readme_has_the_crate_readmes_numbers() {
        let (_, old, new) =
            super::rewritten(&crate::workspace().expect("workspace")).expect("root README");
        assert!(
            old == new,
            "README.md is stale: run `cargo xtask readme <a language built>`"
        );
    }
}
