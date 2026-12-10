//! The root README's tables of measurements: every crate README's own
//! tables, rendered from the facts each crate keeps (see
//! `flexion_train::bundle::FACTS`) and joined, so that a number is written
//! once (by `build`) and copied by code. A test holds the root README to
//! them.

use flexion_train::report::Table;
use std::path::Path;

/// Where the joined tables go in the root README.
const START: &str =
    "<!-- measured: `cargo xtask build` and `readme` write this from languages/*/README.md -->";
const END: &str = "<!-- /measured -->";

/// The tables of each language's report from its measurements on (the
/// grammar's table aside) with the same heading and columns as one table
/// each, a language's rows under its name, in the order they are first met.
pub fn tables(reports: Vec<(&str, Vec<Table>)>) -> String {
    let mut joined: Vec<(Table, Vec<String>)> = Vec::new();
    for (language, tables) in reports {
        for table in tables.into_iter().filter(|t| t.heading != "The grammar") {
            let rows = table.rows.iter().map(|row| format!("| {language} {row}"));
            match joined
                .iter_mut()
                .find(|(t, _)| (t.heading, t.header) == (table.heading, table.header))
            {
                Some((_, all)) => all.extend(rows),
                None => {
                    let rows = rows.collect();
                    joined.push((table, rows));
                }
            }
        }
    }
    let mut out = String::new();
    for (table, rows) in joined {
        out.push_str(&format!(
            "\n**{}**\n\n| language | part of speech |{}\n|---|---{}|\n{}\n",
            table.heading,
            table.header.strip_prefix("| |").unwrap_or(table.header),
            "|---:".repeat(table.columns()),
            rows.join("\n")
        ));
    }
    out
}

/// Each language's report tables, from the facts its crate keeps, in the
/// languages' order.
fn reports(workspace: &Path) -> Result<Vec<(&'static str, Vec<Table>)>, String> {
    flexion_configs::all()
        .iter()
        .map(|lang| {
            let path =
                (workspace.join("languages").join(lang.name)).join(flexion_train::bundle::FACTS);
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let facts = flexion_train::bundle::read_facts(&text)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            Ok((lang.name, flexion_train::report::report(&facts).1))
        })
        .collect()
}

/// The root README's text with its tables as the crates' facts give them now.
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
        tables(reports(workspace)?)
    );
    Ok((path, old, new))
}

/// Write the root README's tables from the crates' facts: by one process,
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
        use flexion_train::report::Table;
        let table = |heading, header, rows: &[&str]| Table {
            heading,
            header,
            rows: rows.iter().map(ToString::to_string).collect(),
        };
        let latin = vec![
            table("The grammar", "| | skipped |", &["| x | 0 |"]),
            table("How well it does", "| | top-1 |", &["| noun | 1% |"]),
            table("Where the errors are", "| | top-1 |", &["| noun | 9 |"]),
        ];
        // The same heading over other columns, first met after the rest.
        let greek = vec![
            table(
                "How well it does",
                "| | top-1 |",
                &["| noun | 2% |", "| verb | 2% |"],
            ),
            table("How well it does", "| | floor |", &["| noun | 3% |"]),
        ];
        assert_eq!(
            super::tables(vec![("latin", latin), ("greek", greek)]),
            "\n**How well it does**\n\n| language | part of speech | top-1 |\n|---|---|---:|\n| latin | noun | 1% |\n| greek | noun | 2% |\n| greek | verb | 2% |\n\n**Where the errors are**\n\n| language | part of speech | top-1 |\n|---|---|---:|\n| latin | noun | 9 |\n\n**How well it does**\n\n| language | part of speech | floor |\n|---|---|---:|\n| greek | noun | 3% |\n"
        );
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
