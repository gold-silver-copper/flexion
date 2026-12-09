//! The root README's tables of measurements: every crate README's own
//! tables, joined, so that a number is written once (by `build`) and copied
//! by code. A test holds the root README to them.

use std::path::Path;

/// Where the joined tables go in the root README.
const START: &str =
    "<!-- measured: `cargo xtask build` and `readme` write this from languages/*/README.md -->";
const END: &str = "<!-- /measured -->";

/// The report of a crate README: from its measurements to its data notice.
fn report(readme: &str) -> &str {
    let from = readme.find("## How well it does").unwrap_or(readme.len());
    let rest = readme.get(from..).unwrap_or_default();
    rest.find("## Data and license")
        .and_then(|to| rest.get(..to))
        .unwrap_or(rest)
}

/// The tables of `readmes` (language, crate README) with the same heading
/// and columns as one table each, a language's rows under its name, in the
/// order they are first met.
pub fn tables(readmes: &[(&str, String)]) -> String {
    let mut joined: Vec<((&str, &str), Vec<String>)> = Vec::new();
    for (language, readme) in readmes {
        let mut heading = "";
        let mut lines = report(readme).lines().peekable();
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
            let rows = lines.by_ref().skip(1).take_while(|l| l.starts_with('|'));
            if let Some((_, table)) = joined.get_mut(at) {
                table.extend(rows.map(|row| format!("| {language} {row}")));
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
    out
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
        tables(&readmes(workspace)?)
    );
    Ok((path, old, new))
}

/// Write the root README's tables from the crate READMEs.
pub fn write(workspace: &Path) -> Result<(), String> {
    let (path, old, new) = rewritten(workspace)?;
    if old == new {
        return Ok(());
    }
    std::fs::write(&path, new).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn tables_join_by_heading_and_columns_under_each_language() {
        let crate_readme = |n: u8| {
            format!(
                "intro\n| | skipped |\n|---|---:|\n| x | 0 |\n## How well it does\n\ntext\n\n| | top-1 |\n|---|---:|\n| noun | {n}% |\n| verb | {n}% |\n\n## Data and license\n| | no |\n|---|---|\n| a | b |\n"
            )
        };
        let joined = super::tables(&[("latin", crate_readme(1)), ("greek", crate_readme(2))]);
        assert_eq!(
            joined,
            "\n**How well it does**\n\n| language | part of speech | top-1 |\n|---|---|---:|\n| latin | noun | 1% |\n| latin | verb | 1% |\n| greek | noun | 2% |\n| greek | verb | 2% |\n"
        );
    }

    #[test]
    fn the_root_readme_has_the_crate_readmes_numbers() {
        let (_, old, new) = super::rewritten(&crate::workspace()).expect("root README");
        assert!(
            old == new,
            "README.md is stale: run `cargo xtask readme english`"
        );
    }
}
