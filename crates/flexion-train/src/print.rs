//! Writing a language's grammar as a Rust crate: its `Cargo.toml`, README and
//! data license, `src/lib.rs` (the feature enums and a typed function per
//! group of cells), `src/orthography.rs`, and a module per part of speech
//! with its paradigms, the rules choosing them, and its irregular forms.

use crate::cells::{Cells, GroupCells, combinations};
use crate::learn::Learned;
use crate::script::Script;
use crate::spec::{Feature, Language, PartOfSpeech, Value};
use std::fmt::Write as _;
use std::path::Path;

/// One part of speech to print.
pub struct Part<'a, 's> {
    pub spec: &'a PartOfSpeech,
    pub learned: &'a Learned<'s>,
}

const LICENSE_MIT: &str = include_str!("../../../LICENSE-MIT");
const LICENSE_APACHE: &str = include_str!("../../../LICENSE-APACHE");

/// The files of the crate, `(path under the crate, text)`.
pub fn files(
    lang: &Language,
    script: &Script,
    parts: &[Part<'_, '_>],
    report: &str,
) -> Result<Vec<(String, String)>, String> {
    let marks = marks_of(parts)?;
    let mut out = vec![
        ("Cargo.toml".to_string(), manifest(lang)),
        ("DATA-LICENSE.md".to_string(), data_license(lang)),
        ("LICENSE-MIT".to_string(), LICENSE_MIT.to_string()),
        ("LICENSE-APACHE".to_string(), LICENSE_APACHE.to_string()),
        ("src/orthography.rs".to_string(), orthography(script)),
        (
            "src/lib.rs".to_string(),
            library(lang, parts, marks.is_some())?,
        ),
    ];
    if let Some(extra) = lang.extra {
        out.push(("src/extra.rs".to_string(), extra.to_string()));
    }
    if let Some(marks) = &marks {
        out.push(("src/marks.rs".to_string(), marks_file(marks)));
    }
    for part in parts {
        let cells = Cells::new(lang, part.spec)?;
        out.extend(grammar_files(lang, part.spec, part.learned, &cells)?);
    }
    out.push((
        "README.md".to_string(),
        readme(lang, report, &grammar_names(&out)),
    ));
    Ok(out)
}

/// The names of the grammar files among a crate's `files` (see [`files`]),
/// as [`readme`] lays them out.
pub fn grammar_names(files: &[(String, String)]) -> Vec<String> {
    let mut grammar: Vec<String> = files
        .iter()
        .filter_map(|(path, _)| Some(path.strip_prefix("src/")?.split_once('/')?.1.to_string()))
        .collect();
    if files.iter().any(|(path, _)| path == "src/marks.rs") {
        grammar.push("marks.rs".to_string());
    }
    grammar.sort();
    grammar.dedup();
    grammar
}

/// The language's marks model: one for every part of speech (see
/// [`crate::marks`]), or none. A part of speech a kind of root misleads
/// reads none of that kind.
fn marks_of<'s>(parts: &[Part<'_, 's>]) -> Result<Option<flexion::Marks<'s>>, String> {
    let all = parts
        .iter()
        .filter_map(|p| p.learned.grammar.marks.as_ref());
    let Some(first) = all.clone().next() else {
        return Ok(None);
    };
    // Each kind's roots: those of a part of speech that reads them.
    let roots = |kind: flexion::Root| {
        let most = all.clone().max_by_key(|m| m.table(kind).len());
        most.map_or(&[][..], |m| m.table(kind))
    };
    let prefixes = all
        .clone()
        .max_by_key(|m| m.prefixes.len())
        .map_or(&[][..], |m| m.prefixes.as_ref());
    let same = |m: &flexion::Marks<'s>| {
        m.rules == first.rules
            && (m.prefixes.as_ref() == prefixes || m.prefixes.is_empty())
            && flexion::Root::ALL
                .into_iter()
                .all(|kind| m.table(kind) == roots(kind) || m.table(kind).is_empty())
    };
    if !all.clone().all(same) || parts.iter().any(|p| p.learned.grammar.marks.is_none()) {
        return Err("the parts of speech have different marks: learn them once for the language (`flexion_train::marks`)".into());
    }
    let owned = |kind| -> flexion::Roots<'s> {
        (roots(kind).iter())
            .map(|(r, v)| (std::borrow::Cow::Owned(r.to_string()), *v))
            .collect()
    };
    let owned_prefixes: std::borrow::Cow<'s, [std::borrow::Cow<'s, str>]> = prefixes
        .iter()
        .map(|p| std::borrow::Cow::Owned(p.to_string()))
        .collect();
    let marks = flexion::Marks {
        rules: first.rules.clone(),
        roots: owned(flexion::Root::Start),
        prefixed: owned(flexion::Root::Prefixed),
        short: owned(flexion::Root::Short),
        inner: owned(flexion::Root::Inner),
        prefixes: owned_prefixes,
    };
    marks.check().map_err(|e| e.to_string())?;
    Ok(Some(marks))
}

/// `src/marks.rs`: how a letter typed without its mark is written, with
/// examples of its own rules.
fn marks_file(marks: &flexion::Marks<'_>) -> String {
    let (tables, marks) = (marks, &marks.rules);
    // Its three best-supported rules that decide alone.
    let mut decisive: Vec<&flexion::Rule<'_, char>> = marks
        .rules
        .iter()
        .filter(|r| r.ending.chars().count() >= 3 && r.counts.len() == 1)
        .collect();
    decisive.sort_by_key(|r| std::cmp::Reverse(r.counts.first().map_or(0, |c| c.1)));
    let examples: Vec<String> = decisive
        .iter()
        .take(3)
        .filter_map(|r| Some(format!("`{}` → `{}`", r.ending, r.counts.first()?.0)))
        .collect();
    let examples = if examples.is_empty() {
        String::new()
    } else {
        format!(" ({})", examples.join("; "))
    };
    // Each kind of root: its table's name, what it reads, and where in it
    // its letter is, from its end.
    let kinds = [
        (
            flexion::Root::Start,
            "ROOTS",
            "the beginning of a word through a letter and two\n/// past it",
            2,
        ),
        (
            flexion::Root::Prefixed,
            "PREFIXED_ROOTS",
            "the beginning of a prefix-stripped stem through a letter and two\n/// past it",
            2,
        ),
        (
            flexion::Root::Short,
            "SHORT_ROOTS",
            "the beginning of a word through a letter and one\n/// past it, where no longer root is listed",
            1,
        ),
        (
            flexion::Root::Inner,
            "INNER_ROOTS",
            "two letters before a letter through two past it,\n/// anywhere in a word, where no root from its beginning is listed",
            2,
        ),
    ];
    let mut roots = String::new();
    for (kind, name, reads, back) in kinds {
        let table = tables.table(kind);
        // A root whose letter is marked, else the first.
        let Some((r, v)) = (table.iter())
            .find(|(r, v)| !r.contains(*v))
            .or(table.first())
        else {
            continue;
        };
        let letter = r.chars().rev().nth(back).unwrap_or(*v);
        let lines: String = (table.iter())
            .map(|(r, v)| format!("    {} => {v:?},\n", Lit(r)))
            .collect();
        roots.push_str(&format!(
            "\n/// {} roots: {reads} (`{r}` → `{v}`: its `{letter}` is written `{v}`).\npub(crate) static {name}: &[(Cow<'static, str>, char)] = flexion::roots! {{\n{lines}}};\n",
            thousands(table.len())
        ));
    }
    if !tables.prefixes.is_empty() {
        let items: String = tables
            .prefixes
            .iter()
            .map(|p| format!("    Cow::Borrowed({}),\n", Lit(p)))
            .collect();
        roots.push_str(&format!(
            "\n/// {} mined prefixes stripped when querying `PREFIXED_ROOTS`.\npub(crate) static PREFIXES: &[Cow<'static, str>] = &[\n{items}];\n",
            thousands(tables.prefixes.len())
        ));
    }
    // No roots, where no part of speech reads them.
    let (roots_doc, cow) = if roots.is_empty() {
        ("", "")
    } else {
        (
            " A root comes first: letters around a letter that the dictionary's words\n//! having them write one way the rules don't.",
            "\nuse std::borrow::Cow;",
        )
    };
    format!(
        "//! How a letter typed without its mark is written, for every part of speech.\n//! Each rule reads letters before the letter, the letter (after `|`) and\n//! letters after it (`#` is the word's start or end){}, giving each way of\n//! writing the letter with how many of the dictionary's letters in that place\n//! are written so. Every rule that matches tells, from the one reading the\n//! fewest letters after the letter (of those, the fewest before it), each\n//! leaning on those before it.{roots_doc}\n\nuse flexion::Choice;{cow}\n\n/// {}.\npub(crate) const MARKS: Choice<'static, char> = {}}};\n{roots}",
        examples,
        count(marks.rules.len(), "rule", "rules"),
        choice_macro(
            &format!("starts [char; {}]", marks.rules.len()),
            marks,
            |c| format!("{c:?}")
        ),
    )
}

/// Write the crate into `dir`: each file whose bytes differ from what is
/// there (the rest are left as they are, their times too), and nothing else
/// in its `src/`. Gives how many files it wrote. A link anywhere on the way
/// to a file (`src/`, a part's directory, the file) is an error, looked for
/// before anything is written and again before each file (not proof against
/// a link made between that look and the write).
pub fn write(dir: &Path, files: &[(String, String)]) -> Result<usize, String> {
    let unlinked = |path: &str| -> Result<(), String> {
        let mut at = dir.to_path_buf();
        for part in Path::new(path).components() {
            at.push(part);
            if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(format!(
                    "{}: a link; nothing is written through one",
                    at.display()
                ));
            }
        }
        Ok(())
    };
    unlinked("src")?;
    for (path, _) in files {
        unlinked(path)?;
    }
    let src = dir.join("src");
    let mut written = 0;
    for (rel, text) in files {
        unlinked(rel)?;
        let path = dir.join(rel);
        if std::fs::read(&path).is_ok_and(|old| old == text.as_bytes()) {
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        written += 1;
    }
    let keep: std::collections::HashSet<std::path::PathBuf> =
        files.iter().map(|(path, _)| dir.join(path)).collect();
    prune(&src, &keep)?;
    Ok(written)
}

/// Remove what under `dir` isn't in `keep`, and the directories that leaves
/// empty. A link is removed, never followed.
fn prune(dir: &Path, keep: &std::collections::HashSet<std::path::PathBuf>) -> Result<(), String> {
    let at = |e: std::io::Error| format!("{}: {e}", dir.display());
    let entries = match std::fs::read_dir(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        entries => entries.map_err(at)?,
    };
    for entry in entries {
        let entry = entry.map_err(at)?;
        let path = entry.path();
        if entry.file_type().map_err(at)?.is_dir() {
            prune(&path, keep)?;
            if std::fs::read_dir(&path).is_ok_and(|mut d| d.next().is_none()) {
                std::fs::remove_dir(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            }
        } else if !keep.contains(&path) {
            std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// How a part of speech's cells are laid out in its paradigm tables: rows
/// (the last feature of a group runs across), each cell's constant name.
struct Layout {
    rows: Vec<Row>,
    /// Per cell (public, then any internal head cells), its constant (`GEN_PL`, `HEAD_0`).
    names: Vec<String>,
    /// Count of public cells exported in `pub mod cell`.
    public: usize,
}

struct Row {
    label: String,
    /// Human-readable row heading for comments (`gen`, `possessive_nom_pl`).
    heading: String,
    /// The column headings (the last feature's raw short values), empty for one cell.
    columns: Vec<String>,
    cells: Vec<usize>,
}

impl Layout {
    fn new(cells: &Cells<'_>, total: usize) -> Result<Layout, String> {
        let mut rows: Vec<Row> = Vec::new();
        let mut names = vec![String::new(); cells.total];
        let short = |v: &Value| v.short.replace(['.', '-', ' '], "_");
        for (gi, g) in cells.groups.iter().enumerate() {
            let Some((last, rest)) = g.features.split_last() else {
                let label = ident(g.name);
                if let Some(slot) = names.get_mut(g.offset) {
                    *slot = const_name(&label);
                }
                rows.push(Row {
                    label,
                    heading: g.name.to_string(),
                    columns: Vec::new(),
                    cells: vec![g.offset],
                });
                continue;
            };
            let columns: Vec<String> = last.values.iter().map(|v| v.short.to_string()).collect();
            // The rows: every combination of the other features' values. A
            // group of one feature is one row named after the group; the
            // first group's rows are named by their values alone.
            for combo in combinations(rest.iter().map(|f| (0..f.values.len()).collect())) {
                let values = rest
                    .iter()
                    .zip(&combo)
                    .filter_map(|(f, &v)| f.values.get(v));
                let (mut parts, mut consts): (Vec<String>, Vec<String>) =
                    values.map(|v| (short(v).to_lowercase(), short(v))).unzip();
                if rest.is_empty() || gi > 0 {
                    parts.insert(0, ident(g.name));
                    consts.insert(0, g.name.to_string());
                }
                let row_cells: Vec<usize> = (0..last.values.len())
                    .map(|v| g.index(&[combo.as_slice(), &[v]].concat()))
                    .collect();
                for (&cell, v) in row_cells.iter().zip(&last.values) {
                    if let Some(slot) = names.get_mut(cell) {
                        *slot = const_name(&format!("{}_{}", consts.join("_"), short(v)));
                    }
                }
                let heading = parts.join("_");
                rows.push(Row {
                    label: ident(&heading),
                    heading,
                    columns: columns.clone(),
                    cells: row_cells,
                });
            }
        }
        for (k, c) in (cells.total..total).enumerate() {
            names.push(format!("super::head::HEAD_{k}"));
            rows.push(Row {
                label: format!("_head_{k}"),
                heading: format!("head_{k}"),
                columns: Vec::new(),
                cells: vec![c],
            });
        }
        let mut seen = std::collections::HashSet::with_capacity(cells.total);
        for (i, name) in names.iter().take(cells.total).enumerate() {
            if name.is_empty() {
                return Err(format!("cell {i} has an empty constant name"));
            }
            if !seen.insert(name.as_str()) {
                return Err(format!("duplicate cell constant `{name}`"));
            }
        }
        Ok(Layout {
            rows,
            names,
            public: cells.total,
        })
    }

    /// A cell's constant.
    fn name(&self, cell: impl Into<usize>) -> &str {
        self.names.get(cell.into()).map_or("", String::as_str)
    }

    /// A table's rows, each cell written by `cell` (`_`: written elsewhere),
    /// and its closing. A row of `_` only isn't written.
    fn table(&self, cell: impl Fn(usize) -> String) -> String {
        let mut s = String::new();
        for row in &self.rows {
            let cells: Vec<String> = row.cells.iter().map(|&c| cell(c)).collect();
            if cells.iter().all(|c| c == "_") {
                continue;
            }
            let _ = writeln!(s, "    {}: {};", row.label, cells.join(", "));
        }
        s + "    ),\n"
    }

    /// A table macro's rows of arguments (`$c0:tt, $c1:tt`), a line each,
    /// each row optional; and its table: per cell, its argument (as
    /// `flexion::cell!` reads it), a tab after each, nothing for a row left
    /// out.
    fn macro_rows(&self) -> (String, String) {
        let mut rows = String::new();
        let mut by_cell = vec![0; self.names.len()];
        let mut k = 0;
        for row in &self.rows {
            let args: Vec<String> = row
                .cells
                .iter()
                .map(|&c| {
                    if let Some(slot) = by_cell.get_mut(c) {
                        *slot = k;
                    }
                    k += 1;
                    format!("$c{}:tt", k - 1)
                })
                .collect();
            let _ = writeln!(rows, "     $({}: {};)?", row.label, args.join(", "));
        }
        let table = by_cell
            .iter()
            .map(|arg| format!("                $(flexion::cell!($c{arg}),)? \"\\t\",\n"))
            .collect();
        (rows, table)
    }
}

/// Each cell's name: its constant in lowercase, after its group's name
/// (`present_ind_act_1_sg`, `noun_gen_pl`).
pub fn cell_names(cells: &Cells<'_>) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = Layout::new(cells, cells.total)?
        .names
        .into_iter()
        .map(|n| n.to_lowercase())
        .collect();
    // The first group's cells are named without it: named with it here.
    for g in &cells.groups {
        let group = underscored(g.name).to_lowercase();
        for name in names.iter_mut().skip(g.offset).take(g.len()) {
            if *name != group && !name.starts_with(&format!("{group}_")) {
                *name = format!("{group}_{name}");
            }
        }
    }
    Ok(names)
}

/// A cell's constant: `gen_pl` → `GEN_PL`, `non_past_1_sg` → `NON_PAST_1_SG`,
/// collapsing consecutive underscores (`pos_plain_aor___1sg` → `POS_PLAIN_AOR_1SG`).
fn const_name(s: &str) -> String {
    let mut out = underscored(s)
        .split('_')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("_")
        .to_uppercase();
    if out.chars().next().is_none_or(|c| c.is_ascii_digit()) {
        out.insert(0, 'C');
    }
    out
}

/// `pres.act` → `pres_act`; a leading digit or a keyword gets an underscore.
fn ident(s: &str) -> String {
    let mut out = underscored(s);
    if out.chars().next().is_none_or(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    if KEYWORDS.contains(&out.as_str()) {
        out.push('_');
    }
    out
}

/// `s` with every character but letters and digits an underscore.
fn underscored(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect()
}

const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
];

/// A paradigm's enum variant: its name with a capital (`книга` → `Книга`),
/// letters and digits only.
fn variant(name: &str) -> String {
    let cleaned: String = name.chars().filter(|c| c.is_alphanumeric()).collect();
    let mut chars = cleaned.chars();
    let mut out: String = match chars.next() {
        // A name must start with a letter, not a mark (`ेष`).
        Some(first)
            if first.is_alphabetic() && !unicode_normalization::char::is_combining_mark(first) =>
        {
            first.to_uppercase().chain(chars).collect()
        }
        Some(first) => format!("P{first}{}", chars.as_str()),
        None => "Paradigm".to_string(),
    };
    if KEYWORDS.contains(&out.as_str()) {
        out.push('_');
    }
    out
}

/// A part of speech's word type: its name in camel case (`proper_noun` →
/// `ProperNoun`).
fn word_type(part: &str) -> String {
    part.split('_').map(variant).collect()
}

/// What a part of speech's paradigms are called: conjugations for verbs,
/// declensions otherwise.
fn kind(part: &PartOfSpeech) -> (&'static str, &'static str, &'static str) {
    if part.name == "verb" {
        ("Conjugation", "conjugation", "conjugations")
    } else {
        ("Declension", "declension", "declensions")
    }
}

/// One part of speech's files under `src/<part>/`, and its typed API on
/// `cells`.
/// The bytes each of a part of speech's generated files takes, by file
/// (`rules.rs`, `relations.rs` …), as `build` would print them: what an
/// experiment's grammar costs in the crate.
pub fn part_bytes(
    lang: &Language,
    spec: &PartOfSpeech,
    learned: &Learned<'_>,
) -> Result<Vec<(String, usize)>, String> {
    let cells = Cells::new(lang, spec)?;
    let mut out: Vec<(String, usize)> = grammar_files(lang, spec, learned, &cells)?
        .into_iter()
        .map(|(path, text)| {
            let file = path.rsplit('/').next().unwrap_or(&path).to_string();
            (file, text.len())
        })
        .collect();
    out.sort();
    Ok(out)
}

fn grammar_files(
    lang: &Language,
    spec: &PartOfSpeech,
    learned: &Learned<'_>,
    cells: &Cells<'_>,
) -> Result<Vec<(String, String)>, String> {
    let g = &learned.grammar;
    let layout = &Layout::new(cells, g.total_cells())?;
    let dir = format!("src/{}", spec.name);
    let mut spec_doc = spec.doc.trim_end_matches('.').chars();
    let lower_first: String = spec_doc
        .next()
        .map_or_else(String::new, |c| c.to_lowercase().chain(spec_doc).collect());
    let doc = format!("{} {lower_first}", lang.display);
    let (ty, one, many) = kind(spec);
    let variants = unique(g.paradigms.iter().map(|p| variant(&p.name)));
    let name_of = |p: u16| variants.get(usize::from(p)).cloned().unwrap_or_default();
    // The feature relations depend on, as the crate's enum names it.
    let feature_name: Option<&str> = g
        .feature
        .as_ref()
        .and_then(|(f, _)| spec.inherent.get(usize::from(*f)).copied());
    // Its inherent features (gender), with their values.
    let inherent: Vec<&Feature> = spec
        .inherent
        .iter()
        .map(|n| {
            lang.feature(n)
                .ok_or_else(|| format!("unknown inherent feature `{n}` on `{}`", spec.name))
        })
        .collect::<Result<_, _>>()?;
    let mut sub: Vec<(String, String, bool)> = Vec::new();
    let mut module = |stem: String, source: String, public: bool| sub.push((stem, source, public));

    // paradigms.rs
    // The class letters a harmony law writes (`A` of `~lAr`).
    let classes: Vec<String> = learned
        .laws
        .iter()
        .filter_map(|l| match &l.change {
            crate::laws::Change::Harmony { map, .. } => Some(map),
            _ => None,
        })
        .flat_map(|map| {
            let mut letters: Vec<char> = map.iter().map(|e| e.0).collect();
            letters.dedup();
            letters
        })
        .map(|c| format!("`{c}`"))
        .collect();
    let harmony = match classes.as_slice() {
        [] => String::new(),
        _ => format!(
            " A capital ({})\n//! is a class letter: a harmony law in `laws.rs` writes it, by the\n//! letter before it.",
            classes.join(", ")
        ),
    };
    let alternating = g
        .paradigms
        .iter()
        .find(|p| p.lemma.ends_with(flexion::pattern::ALTERNATES))
        .map_or(String::new(), |p| {
            format!(
                " A `{}` ends\n//! the patterns of a {one} whose stems alternate: the laws in `laws.rs`\n//! for alternating stems change them (`{}`: `{}`).",
                flexion::pattern::ALTERNATES,
                p.lemma,
                p.name
            )
        });
    // The examples, this grammar's own: a one-piece pattern, a two-piece
    // one, a copied letter.
    let pieces = |p: &&flexion::Paradigm<'_>, n: usize| p.lemma.matches('~').count() == n;
    let one_piece = g
        .paradigms
        .iter()
        .find(|p| pieces(p, 1) && p.lemma.ends_with(|c: char| c.is_alphabetic()))
        .map_or(String::new(), |p| {
            let ending = p.lemma.rsplit('~').next().unwrap_or("");
            format!(" (`{}`, `{}`: the stem and `{ending}`)", p.lemma, p.name)
        });
    let two_pieces = g.paradigms.iter().find(|p| pieces(p, 2)).map_or(String::new(), |p| {
        format!(
            " A stem in two pieces (`{}`, `{}`) has\n//! letters between them that other forms may drop or change.",
            p.lemma, p.name
        )
    });
    let copies = g
        .paradigms
        .iter()
        .find_map(|p| p.table.split('\t').find(|c| c.contains('%')).map(|c| (c.to_string(), p.name.to_string())))
        .map_or(String::new(), |(c, name)| {
            format!(
                " A `%`\n//! is the first letter of the stem piece after it (reduplication: `{c}`, of\n//! `{name}`), as the copy laws in `laws.rs` change it."
            )
        });
    let mut p = format!(
        "//! The {many}, commonest first, each named after a word that follows it.\n//!\n//! A pattern is the form with `~` where the stem goes{one_piece}.{two_pieces}\n//! Alternatives are separated by `|`, the usual one first.{copies}{harmony}{alternating}\n\nuse flexion::Paradigm;\n\n"
    );
    // A slot a paradigm states, as this grammar's first one does.
    let stated = g
        .paradigms
        .iter()
        .find_map(|p| {
            g.slots
                .iter()
                .zip(p.stems.split('\t'))
                .find(|(_, e)| !e.is_empty())
                .map(|(slot, e)| (slot.name.to_string(), e.to_string()))
        })
        .map_or(String::new(), |(slot, entry)| {
            let (stem, table) = entry.split_once(flexion::LIKE).unwrap_or((&entry, ""));
            format!(
                "\n/// (`stem {slot}: \\\"{entry}\\\"`: the slot's cells are `{table}`'s table's patterns\n/// with `{stem}` for their `~`)"
            )
        });
    // The table macro (a table with no rows needs none).
    if !g.paradigms.is_empty() {
        let _ = writeln!(
            p,
            "/// Writes one {one}: the word it is named after, how many words follow it,\n/// the lemma's pattern, its words' inherent features (if they share them),\n/// the {one} it is like (if any), the stem slots it states with a stem and an\n/// ending table{stated} (see `stems.rs`), then a row of patterns per line\n/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,\n/// or a row left out: the form is its stem slot's, or the {one}'s it is\n/// like, or, in a {one} like no other, derived):"
        );
        for row in &layout.rows {
            let cols = if row.columns.is_empty() {
                String::new()
            } else {
                format!(" ({})", row.columns.join(", "))
            };
            let _ = writeln!(p, "/// `{}`{cols}", row.label);
        }
        let (features, values) = if inherent.is_empty() {
            ("", "")
        } else {
            (
                " $(, [$($f:ident: $v:ident),*])?",
                "$($(feature!($f: $v)),*)?",
            )
        };
        let (rows, table) = layout.macro_rows();
        // A row per stem slot, before the cells' rows.
        let stem_rows: String = g
            .slots
            .iter()
            .enumerate()
            .map(|(i, slot)| format!("     $(stem {}: $s{i}:tt;)?\n", slot.name))
            .collect();
        let stems: String = (0..g.slots.len())
            .map(|i| format!("                $(flexion::cell!($s{i}),)? \"\\t\",\n"))
            .collect();
        // What a {one} adds after the patterns of the one it is like.
        let affixed = g.paradigms.iter().any(|p| p.affix.is_some());
        let (with, affix) = if affixed {
            (
                " $(with $affix:literal $(, $other:literal after $letters:literal)?)?",
                "affix!($($($affix $(, $other, $letters)?)?)?)",
            )
        } else {
            ("", "None")
        };
        let _ = writeln!(
            p,
            "macro_rules! {one} {{\n    ($name:literal, $words:literal, $lemma:literal{features} $(, like $parent:ident $(as $view:ident)?{with})?;\n{stem_rows}{rows}    ) => {{\n        Paradigm {{\n            name: ::std::borrow::Cow::Borrowed($name),\n            words: $words,\n            lemma: ::std::borrow::Cow::Borrowed($lemma),\n            parent: like!($($parent)?),\n            reads: view!($($($view)?)?),\n            inherent: ::std::borrow::Cow::Borrowed(&[{values}]),\n            table: ::std::borrow::Cow::Borrowed(concat!(\n{table}            )),\n            stems: ::std::borrow::Cow::Borrowed(concat!(\n{stems}            )),\n            affix: {affix},\n        }}\n    }};\n}}\n\n/// The {one} a {one} is like, by its name.\nmacro_rules! like {{\n    () => {{\n        None\n    }};\n    ($parent:ident) => {{\n        Some({ty}::$parent as u16)\n    }};\n}}\n\n/// The cells a {one} reads in the one it is like, by the view's name (see\n/// the views below); none: the same cells.\nmacro_rules! view {{\n    () => {{\n        None\n    }};\n    ($view:ident) => {{\n        Some(::std::borrow::Cow::Borrowed(&$view))\n    }};\n}}\n"
        );
        if let Some(a) = g.paradigms.iter().find_map(|p| p.affix.as_ref()) {
            let example = if a.other == a.pattern {
                format!(
                    "`with \"{}\"`: `{}` after every pattern",
                    a.pattern, a.pattern
                )
            } else {
                let letters: Vec<String> = a.letters.chars().map(|c| format!("`{c}`")).collect();
                format!(
                    "`with \"{}\", \"{}\" after \"{}\"`: `{}`, or `{}`\n/// where that pattern ends in {}",
                    a.pattern,
                    a.other,
                    a.letters,
                    a.pattern,
                    a.other,
                    letters.join(", ")
                )
            };
            let _ = writeln!(
                p,
                "/// What a {one} adds after each pattern of the one it is like ({example}).\nmacro_rules! affix {{\n    () => {{\n        None\n    }};\n    ($affix:literal) => {{\n        affix!($affix, $affix, \"\")\n    }};\n    ($affix:literal, $other:literal, $letters:literal) => {{\n        Some(flexion::Affix {{\n            pattern: ::std::borrow::Cow::Borrowed($affix),\n            other: ::std::borrow::Cow::Borrowed($other),\n            letters: ::std::borrow::Cow::Borrowed($letters),\n        }})\n    }};\n}}\n"
            );
        }
        if g.paradigms.iter().any(|p| !p.inherent.is_empty()) {
            let _ = writeln!(
                p,
                "/// An inherent feature's value, as `(feature, value)` by their places.\nmacro_rules! feature {{"
            );
            for (i, f) in inherent.iter().enumerate() {
                let _ = writeln!(
                    p,
                    "    ({}: $v:ident) => {{\n        ({i}, crate::{}::$v as u8)\n    }};",
                    snake(f.name),
                    f.name
                );
            }
            p.push_str("}\n\n");
        }
    }
    let enumerated: String = variants
        .iter()
        .zip(g.paradigms.iter())
        .map(|(v, par)| {
            format!(
                "    /// Like `{}`: {}.\n    {v},\n",
                par.name,
                count(par.words, "word", "words")
            )
        })
        .collect();
    let all: String = variants
        .iter()
        .map(|v| format!("        {ty}::{v},\n"))
        .collect();
    // The views paradigms read their parents through, each once.
    let mut used: Vec<&crate::learn::View> = Vec::new();
    for par in g.paradigms.iter() {
        if let Some(v) = par
            .reads
            .as_ref()
            .and_then(|r| learned.views.iter().find(|v| v.1.as_slice() == r.as_ref()))
            && !used.iter().any(|u| u.0 == v.0)
        {
            used.push(v);
        }
    }
    for (name, map) in used {
        let cells: Vec<String> = map.iter().map(u16::to_string).collect();
        let _ = writeln!(
            p,
            "/// A view: per cell (in the cells' order), the cell of the {one} it is\n/// like that it reads (`{name}`: one value read as another).\nconst {}: [u16; {}] = [{}];\n",
            const_name(name),
            map.len(),
            cells.join(", ")
        );
    }
    let _ = write!(
        p,
        "/// Every {one} learned.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum {ty} {{\n{enumerated}}}\n\nimpl {ty} {{\n    /// Every {one}, in order.\n    pub const ALL: [{ty}; {n}] = [\n{all}    ];\n\n    /// Its table.\n    pub fn paradigm(self) -> Option<&'static Paradigm<'static>> {{\n        {many_}.get(self as usize)\n    }}\n}}\n\n{}pub(super) static {many_}: [Paradigm<'static>; {n}] = [\n",
        label_impl(ty),
        n = variants.len(),
        many_ = many.to_uppercase(),
    );
    for (i, par) in g.paradigms.iter().enumerate() {
        let examples: Vec<&str> = learned
            .members
            .get(i)
            .map(|m| m.iter().map(String::as_str).take(6).collect())
            .unwrap_or_default();
        let parent = par.parent.and_then(|q| variants.get(usize::from(q)));
        // A child: like its parent, except in the cells it writes otherwise
        // than it would take them (from its stem slots, else its parent).
        let family = g.paradigms.as_ref();
        let differs = |c: usize| {
            let mine = match par.own(c) {
                None => return false,
                Some(flexion::Form::Derived) => None,
                Some(flexion::Form::Pattern(p)) => Some(p.to_string()),
            };
            let up = par.parent.and_then(|q| family.get(usize::from(q)));
            let taken = par.stated(g.space(), c).or_else(|| {
                up.and_then(|u| u.pattern_in(family, g.space(), par.read(c)))
                    .map(|p| p.into_owned())
            });
            par.affix.is_some() || mine != taken
        };
        let like = parent.map_or(String::new(), |q| {
            let own: Vec<String> = (0..layout.names.len())
                .filter(|&c| differs(c))
                .map(|c| {
                    layout
                        .rows
                        .iter()
                        .find_map(|row| {
                            let at = row.cells.iter().position(|&x| x == c)?;
                            Some(match row.columns.get(at) {
                                Some(column) => format!("{} {column}", row.heading),
                                None => row.heading.clone(),
                            })
                        })
                        .unwrap_or_default()
                })
                .collect();
            let more = if own.len() > 6 { ", …" } else { "" };
            let named: Vec<&str> = own.iter().take(6).map(String::as_str).collect();
            let cells = if own.len() == 1 { "cell" } else { "cells" };
            let with = par.affix.as_ref().map_or(String::new(), |a| {
                if a.other == a.pattern {
                    format!(" with `{}` after each pattern", a.pattern)
                } else {
                    format!(
                        " with `{}` after each pattern (`{}` after {})",
                        a.pattern,
                        a.other,
                        a.letters
                            .chars()
                            .map(String::from)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                }
            });
            if own.is_empty() {
                return format!(" Like {q}{with}.");
            }
            format!(
                " Like {q}{with}, except in {} {cells}: {}{more}.",
                own.len(),
                named.join(", ")
            )
        });
        let _ = writeln!(
            p,
            "    // {}: {} ({}).{like}",
            variants.get(i).map_or("", String::as_str),
            count(par.words, "word", "words"),
            examples.join(", "),
        );
        let values: Vec<String> = par
            .inherent
            .iter()
            .filter_map(|&(f, v)| {
                let f = inherent.get(usize::from(f))?;
                Some(format!(
                    "{}: {}",
                    snake(f.name),
                    f.values.get(usize::from(v))?.name
                ))
            })
            .collect();
        let _ = writeln!(
            p,
            "    {one}!({}, {}, {}{}{};",
            Lit(&par.name),
            par.words,
            Lit(&par.lemma),
            if values.is_empty() {
                String::new()
            } else {
                format!(", [{}]", values.join(", "))
            },
            parent.map_or(String::new(), |q| {
                let view = par
                    .reads
                    .as_ref()
                    .and_then(|r| learned.views.iter().find(|v| v.1.as_slice() == r.as_ref()))
                    .map_or(String::new(), |v| format!(" as {}", const_name(&v.0)));
                let with = par.affix.as_ref().map_or(String::new(), |a| {
                    if a.other == a.pattern {
                        format!(" with {}", Lit(&a.pattern))
                    } else {
                        format!(
                            " with {}, {} after {}",
                            Lit(&a.pattern),
                            Lit(&a.other),
                            Lit(&a.letters)
                        )
                    }
                });
                format!(", like {q}{view}{with}")
            })
        );
        // The slots it states with a stem and an ending table.
        for (slot, entry) in g.slots.iter().zip(par.stems.split('\t')) {
            if !entry.is_empty() {
                let _ = writeln!(p, "    stem {}: {};", slot.name, Lit(entry));
            }
        }
        p.push_str(&layout.table(|c| match par.own(c) {
            Some(flexion::Form::Pattern(p)) => Lit(p).to_string(),
            Some(flexion::Form::Derived) => "derived".to_string(),
            None => "_".to_string(),
        }));
    }
    p.push_str("];\n");
    module("paradigms".into(), p, false);

    // rules.rs
    let uses = choice_glob(&g.paradigm);
    let start_example = g
        .paradigm
        .rules
        .iter()
        .map(|r| r.ending.as_ref())
        .chain(g.paradigm.exceptions.iter().map(|(w, _)| w.as_ref()))
        .find_map(|s| s.strip_prefix('#').filter(|w| !w.is_empty()))
        .map_or_else(
            || "`#` marks the word's start".to_string(),
            |w| format!("`#` is the word's start: `#{w}` is the word `{w}`"),
        );
    let r = format!(
        "//! Which {one} a word takes. The rule with the longest ending the word has\n//! decides ({start_example}), giving each\n//! {one} with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is\n//! kept only when it pays for itself: it must describe the words it covers\n//! in fewer bits than the broader rule does, by more than the rule costs.\n\nuse super::paradigms::{ty}{uses};\nuse flexion::Choice;\n\n{}",
        choice_const(
            &one.to_uppercase(),
            ty,
            "word",
            "words",
            &g.paradigm,
            name_of
        )
    );
    module("rules".into(), r, false);

    // The feature relations depend on.
    if let (Some(f), Some((_, choice))) = (feature_name, &g.feature) {
        let values = lang.feature(f).map_or(&[][..], |x| x.values.as_slice());
        let value = |v: u8| {
            values
                .get(usize::from(v))
                .map_or("", |x| x.name)
                .to_string()
        };
        let uses = choice_glob(choice);
        let r = format!(
            "//! A word's {lower}, which decides which cell some cells' forms come from\n//! (see `relations.rs`). The rule with the longest ending the word has\n//! decides; the words no rule gets right are listed.\n\nuse crate::{f}{uses};\nuse flexion::Choice;\n\n{}",
            choice_const(&f.to_uppercase(), f, "word", "words", choice, value),
            lower = words(f)
        );
        module(snake(f), r, false);
    }
    // relations.rs
    if !g.relations.is_empty() {
        module(
            "relations".into(),
            relations_file(&g.relations, layout, feature_name, one),
            false,
        );
    }

    if let Some(a) = &g.accent {
        module(
            "accent".into(),
            accent_file(a, layout, &variants, many),
            true,
        );
    }

    if let Some(p) = &g.prefixes {
        module("prefixes".into(), prefixes_file(p, layout), false);
    }

    // compounds.rs
    if let Some(c) = &g.compound {
        let mut r = format!(
            "//! How a word written in parts inflects: only its last part (`Last`), each\n//! part as the word it is (`Each`), or only its first, the rest kept\n//! (`First`). The first part decides, with what joins it (`-` or a\n//! space, last), by its ending (the longest rule it has), or as listed.\n\nuse flexion::Choice;\nuse flexion::Compound::{{self, *}};\n\n{}",
            choice_const(
                "COMPOUND",
                "Compound",
                "first part",
                "first parts",
                c,
                |l| format!("{l:?}")
            )
        );
        if !g.kept.is_empty() {
            let _ = writeln!(
                r,
                "\n/// Where a word that inflects its first part keeps the rest, per cell: after\n/// it, or before it.\npub(super) static KEPT: [flexion::Placement; {}] = [",
                g.kept.len()
            );
            for (c, place) in g.kept.iter().enumerate() {
                let _ = writeln!(
                    r,
                    "    flexion::Placement::{place:?}, // {}",
                    layout.name(c)
                );
            }
            r.push_str("];\n");
        }
        module("compounds".into(), r, false);
    }

    // heads.rs
    if !g.heads.words.is_empty() || !g.heads.not.is_empty() {
        let mut r = format!(
            "//! Words a word ending in one inflects as, its front kept (German `Fahrschein`\n//! as `Schein`): {}.\n\nuse std::borrow::Cow;\n",
            g.heads.least.map_or(
                "those whose own compounds in the dictionary do, listed or not (one not\n//! listed inflects as a word of its own, its last member deciding its harmony)".to_string(),
                |l| format!("every listed word of {l} letters or more, but those in `NOT`,\n//! whose own words in the dictionary don't; and those in `HEADS`, whose own\n//! compounds do, listed or not (one not listed inflects as a word of its own,\n//! its last member deciding its harmony)")
            ),
        );
        for (name, words) in [("NOT", &g.heads.not), ("HEADS", &g.heads.words)] {
            if words.is_empty() {
                continue;
            }
            let _ = write!(
                r,
                "\n/// {}.\npub(super) static {name}: &[Cow<'static, str>] = flexion::words![\n",
                count(words.len(), "word", "words")
            );
            for w in words.iter() {
                let _ = writeln!(r, "    {w:?},");
            }
            r.push_str("];\n");
        }
        module("heads".into(), r, false);
    }

    // spellings.rs (omitted when empty)
    if !g.spellings.is_empty() {
        let mut sp = format!(
            "//! Words whose spelling their key doesn't show, as the dictionary writes\n//! them: a caller who types a word without its marks means this. Marks a\n//! {one} writes itself aren't listed.\n\nuse std::borrow::Cow;\n\n/// {}.\npub(super) static SPELLINGS: &[(Cow<'static, str>, Cow<'static, str>)] = flexion::spellings! {{\n",
            count(g.spellings.len(), "word", "words")
        );
        for (k, w) in g.spellings.iter() {
            let _ = writeln!(sp, "    {} => {},", Lit(k), Lit(w));
        }
        sp.push_str("};\n");
        module("spellings".into(), sp, false);
    }

    // laws.rs
    if g.laws.is_some() {
        let changes: Vec<crate::laws::Change> =
            learned.laws.iter().map(|l| l.change.clone()).collect();
        let notation = crate::laws::notation(&changes);
        let mut l = format!(
            "//! Sound laws where a stem meets its ending (`+`), where a form's first\n//! literal meets the stem (`‹`), on a letter a `%` copies (`°`), on a class\n//! letter an ending writes (harmony, by the nearest letter of a tier before\n//! it as written), or inside a stem that alternates (`ˇ`, by what follows\n//! it): every form a {one} builds goes through them, in order, so one {one}\n//! serves words whose stems change its endings. Each with the words whose\n//! forms it gives, and how many of the dictionary's forms it gets wrong\n//! (those are listed in `irregular.rs`). Written in `sound-law`'s notation\n//! (`\"target\" => \"replacement\" / \"before\" _ \"after\"`; `{{x|law3}}`, a\n//! captured letter through that law's map) and compiled when this crate is\n//! built.\n\nuse flexion::sound_law::Program;\n\n/// The laws, in order.\npub(super) const LAWS: Program<'static> = flexion::laws! {{\n    classes {{}}\n"
        );
        for (section, lines) in [
            ("maps", &notation.maps),
            ("agreements", &notation.agreements),
        ] {
            if !lines.is_empty() {
                let _ = writeln!(l, "    {section} {{");
                for line in lines {
                    let _ = writeln!(l, "        {line}");
                }
                l.push_str("    }\n");
            }
        }
        l.push_str("    rules {\n");
        for (law, line) in learned.laws.iter().zip(&notation.rules) {
            let _ = writeln!(
                l,
                "        // {law}: {} ({}), {} wrong.\n        {line}",
                count(law.words, "word", "words"),
                law.examples.join(", "),
                count(law.breaks, "form", "forms"),
            );
        }
        l.push_str("    }\n};\n");
        module("laws".into(), l, false);
    }

    // irregular.rs
    let table = g.irregular.table.as_ref();
    let hashes = "#".repeat(
        (1..)
            .find(|&n| !table.contains(&format!("\"{}", "#".repeat(n))))
            .unwrap_or(1),
    );
    // This grammar's first listed stem, as the example.
    let listed = table
        .lines()
        .find_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let at = fields.iter().position(|f| f.contains(flexion::LIKE))?;
            Some(format!(
                " (`{}`, `{}`)",
                fields.get(at.checked_sub(1)?)?,
                fields.get(at)?
            ))
        })
        .unwrap_or_default();
    let ir = format!(
        "//! What no {one} gives a word, as the dictionary writes it: a line per word,\n//! sorted, the word, then each stem it lists, by its slot (see `stems.rs`):\n//! the slot's name and the stem with the ending table its slot's cells are\n//! built with{listed}, then each listed form, by its cell's number (see\n//! `super::cell`), all tab-separated. They are the answer for that word.\n\nuse flexion::Irregular;\nuse std::borrow::Cow;\n\n/// {}, {}.\npub(super) const IRREGULAR: Irregular<'static> = Irregular {{\n    table: Cow::Borrowed(\n        r{hashes}\"{table}\"{hashes},\n    ),\n}};\n",
        count(g.irregular.stems(), "stem", "stems"),
        count(g.irregular.len(), "form", "forms")
    );
    module("irregular".into(), ir, false);
    if !g.slots.is_empty() {
        module("stems".into(), stems_file(g, layout, one), false);
    }

    // mod.rs, declaring every emitted submodule.
    let words_n: u64 = g.paradigms.iter().map(|p| u64::from(p.words)).sum();
    let mut m = format!(
        "//! {doc}: {} learned from {} dictionary {}, the rules on a\n//! word's ending that choose one, and the forms no {one} gives.\n//!\n//! Generated by flexion-train from Wiktionary; don't edit by hand.\n\n",
        count(g.paradigms.len(), one, many),
        thousands(words_n),
        if words_n == 1 { "word" } else { "words" },
    );
    for (stem, _, public) in &sub {
        let vis = if *public { "pub " } else { "" };
        let _ = writeln!(m, "{vis}mod {stem};");
    }
    let _ = writeln!(m, "\npub use paradigms::{ty};\n");
    m.push_str("use flexion::{Candidate, Grammar, Known, Reading};\nuse std::borrow::Cow;\n\n");
    m.push_str("/// Each cell's place in a paradigm.\n#[allow(dead_code)]\npub mod cell {\n");
    for (i, name) in layout.names.iter().take(layout.public).enumerate() {
        let _ = writeln!(m, "    pub const {name}: u16 = {i};");
    }
    m.push_str("}\n\n");
    if layout.names.len() > layout.public {
        m.push_str("#[allow(dead_code)]\nmod head {\n");
        for (k, i) in (layout.public..layout.names.len()).enumerate() {
            let _ = writeln!(m, "    pub(super) const HEAD_{k}: u16 = {i};");
        }
        m.push_str("}\n\n");
    }
    let some = |on: bool, value: &str| {
        if on {
            format!("Some({value})")
        } else {
            "None".into()
        }
    };
    let cow_slice = |empty: bool, expr: &str| {
        if empty {
            "Cow::Borrowed(&[])".to_string()
        } else {
            format!("Cow::Borrowed({expr})")
        }
    };
    let heads = format!(
        "flexion::Heads {{ least: {:?}, not: {}, words: {} }}",
        g.heads.least,
        cow_slice(g.heads.not.is_empty(), "heads::NOT"),
        cow_slice(g.heads.words.is_empty(), "heads::HEADS"),
    );
    let _ = writeln!(
        m,
        "/// The grammar: paradigms, the rules choosing one, irregular forms.\npub static GRAMMAR: Grammar<'static, {ty}{generics}> = Grammar {{\n    orthography: crate::orthography::ORTHOGRAPHY,\n    cells: {},\n    lemma_cell: {:?},\n    capitalized: {},\n    paradigms: Cow::Borrowed(&paradigms::{}),\n    paradigm: rules::{},\n    relations: {relations},\n    feature: {feature},\n    compound: {compound},\n    kept: {kept},\n    prefixes: {prefixes},\n    heads: {heads},\n    accent: {accent},\n    laws: {laws},\n    spellings: {spellings},\n    marks: {marks},\n    slots: {slots},\n    tables: {tables},\n    irregular: irregular::IRREGULAR,\n    smoothing: {:?},\n    sharpness: flexion::valid!(flexion::Sharpness::new({:?})),\n    trust: flexion::valid!(flexion::Trust::new({:?}, {:?}, {:?})),\n}};\n",
        g.cells,
        g.lemma_cell,
        g.capitalized,
        many.to_uppercase(),
        one.to_uppercase(),
        g.smoothing,
        g.sharpness.get(),
        g.trust.of(flexion::Status::Regular),
        g.trust.of(flexion::Status::Unsettled),
        g.trust.of(flexion::Status::Unattested),
        slots = cow_slice(g.slots.is_empty(), "&stems::SLOTS"),
        tables = cow_slice(g.slots.is_empty(), "&stems::TABLES"),
        generics = match (g.accent.is_some(), feature_name) {
            (false, None) => String::new(),
            (true, None) => ", accent::AccentClass".to_string(),
            (false, Some(f)) => format!(", u8, crate::{f}"),
            (true, Some(f)) => format!(", accent::AccentClass, crate::{f}"),
        },
        relations = cow_slice(g.relations.is_empty(), "&relations::RELATIONS"),
        feature = feature_name
            .zip(learned.feature)
            .map_or("None".to_string(), |(f, i)| format!(
                "Some(({i}, {}::{}))",
                snake(f),
                f.to_uppercase()
            )),
        compound = some(g.compound.is_some(), "compounds::COMPOUND"),
        kept = cow_slice(g.kept.is_empty(), "&compounds::KEPT"),
        prefixes = some(g.prefixes.is_some(), "prefixes::PREFIXES"),
        heads = heads,
        accent = some(
            g.accent.is_some(),
            "flexion::Accent {\n        patterns: Cow::Borrowed(&accent::PATTERNS),\n        classes: Cow::Borrowed(&accent::CLASSES),\n        class: accent::CLASS,\n        circumflex: Cow::Borrowed(&accent::CIRCUMFLEX),\n        long_finals: Cow::Borrowed(&accent::LONG_FINALS),\n    }"
        ),
        laws = some(g.laws.is_some(), "laws::LAWS"),
        spellings = cow_slice(g.spellings.is_empty(), "spellings::SPELLINGS"),
        marks = g.marks.as_ref().map_or("None".to_string(), |m| format!(
            "Some(flexion::Marks {{ rules: crate::marks::MARKS, roots: {}, prefixed: {}, short: {}, inner: {}, prefixes: {} }})",
            cow_slice(m.roots.is_empty(), "crate::marks::ROOTS"),
            cow_slice(m.prefixed.is_empty(), "crate::marks::PREFIXED_ROOTS"),
            cow_slice(m.short.is_empty(), "crate::marks::SHORT_ROOTS"),
            cow_slice(m.inner.is_empty(), "crate::marks::INNER_ROOTS"),
            cow_slice(m.prefixes.is_empty(), "crate::marks::PREFIXES"),
        )),
    );
    m.push_str(&api_code(
        spec,
        learned,
        layout,
        cells,
        feature_name,
        &inherent,
    ));
    Ok(std::iter::once((format!("{dir}/mod.rs"), m))
        .chain(
            sub.into_iter()
                .map(|(stem, source, _)| (format!("{dir}/{stem}.rs"), source)),
        )
        .collect())
}

/// A part of speech's `relations.rs`.
fn relations_file(
    relations: &[flexion::Relation<'_>],
    layout: &Layout,
    feature_name: Option<&str>,
    one: &str,
) -> String {
    let mut r = format!(
        "//! Where a cell's form comes from: another cell's form of the word, changed.\n//! A {one} that writes `derived` in a cell takes the form this way, and so\n//! does a word whose form of the other cell is listed but not this one's.\n//! Each relation lists its changes, as patterns around the letters they keep\n//! (`(\"~ī\", \"~istī\")`, numbered in order; one writing `‹` meets the\n//! form's front through the sound laws, the augment's `(\"~ि\", \"अ‹~्\")`), and\n//! the rules on that form's ending choosing one.\n\nuse super::cell::*;\nuse flexion::{{Relation, relation}};\n\n// Each relation: its cell, the cells it comes from (by the word's feature,\n// in order, if several), its changes, then the rules choosing one and the\n// words they get wrong (`none`: the form itself), whether it tells listed\n// words' forms, and the pair of cells it is by analogy with.\npub(super) static RELATIONS: [Relation<'static>; {}] = [\n",
        relations.len()
    );
    for rel in relations {
        let from: Vec<&str> = rel.from.iter().map(|&c| layout.name(c)).collect();
        let feature = match (rel.from.len(), feature_name) {
            (n, Some(f)) if n > 1 => format!(" (by {}, in order)", f.to_lowercase()),
            _ => String::new(),
        };
        let changes: Vec<String> = rel
            .changes
            .iter()
            .map(|(old, new)| format!("({}, {})", Lit(old), Lit(new)))
            .collect();
        let change = rel.change.as_ref().map_or("none".to_string(), |choice| {
            let mut listed = listed(choice, |l| l.to_string());
            if !listed.is_empty() {
                listed = format!("\n{listed}    ");
            }
            format!(
                "rules {{\n{}    }} listed {{{listed}}}",
                rules(choice, |l| l.to_string())
            )
        });
        let (analogy, why) = rel
            .analogy
            .map_or(("None".into(), String::new()), |(a, b)| {
                let (a, b) = (layout.name(a), layout.name(b));
                let how = if a == b {
                    "as it is".to_string()
                } else {
                    format!("changed as {a} is into {b}")
                };
                (
                    format!("Some(({a}, {b}))"),
                    format!(" Few or no words have it: {how}."),
                )
            });
        let _ = writeln!(
            r,
            "    // {cell}, from {}{feature}.{why}\n    relation!({cell}, [{}], [{}], {change}, {}, {analogy}),",
            from.join(" or "),
            from.join(", "),
            changes.join(", "),
            rel.listed,
            cell = layout.name(rel.cell),
        );
    }
    r.push_str("];\n");
    r
}

/// A part of speech's `stems.rs`: its stem slots, each with its cells, and
/// the ending tables listed stems are built with, each a line per row of
/// cells.
fn stems_file<P: flexion::Label, A: flexion::Label, F: flexion::Label>(
    g: &flexion::Grammar<'_, P, A, F>,
    layout: &Layout,
    one: &str,
) -> String {
    let mut s = format!(
        "//! The stem slots: the cells a word builds on one stem, learned from the\n//! words that put different stems in different cells; and the ending tables a\n//! word that lists its stem for a slot (see `irregular.rs`) builds the slot's\n//! cells with: per cell of the slot, in the slot's order, a tab after each, a\n//! {one}'s pattern with the slot's stem as its one piece (`~`), the stem being\n//! what every cell's form keeps of the word and what all its endings begin\n//! with. Each table is named after the commonest word built with it.\n\nuse super::cell::*;\nuse flexion::{{EndingTable, Slot}};\nuse std::borrow::Cow;\n\n"
    );
    let _ = writeln!(
        s,
        "/// The slots, in the order of their first cells.\npub(super) static SLOTS: [Slot<'static>; {}] = [",
        g.slots.len()
    );
    for slot in g.slots.iter() {
        // A line per row of cells.
        let mut lines: Vec<String> = Vec::new();
        let mut row: Option<usize> = None;
        for &c in slot.cells.iter() {
            let here = layout
                .rows
                .iter()
                .position(|r| r.cells.contains(&usize::from(c)));
            let name = layout.name(c);
            match lines.last_mut() {
                Some(line) if here == row => line.push_str(&format!(" {name},")),
                _ => lines.push(format!("{name},")),
            }
            row = here;
        }
        let _ = writeln!(
            s,
            "    Slot {{\n        name: Cow::Borrowed({:?}),\n        cells: Cow::Borrowed(&[\n            {}\n        ]),\n    }},",
            slot.name,
            lines.join("\n            ")
        );
    }
    s.push_str("];\n\n");
    let _ = writeln!(
        s,
        "/// The ending tables, by slot, most words first.\npub(super) static TABLES: [EndingTable<'static>; {}] = [",
        g.tables.len()
    );
    for t in g.tables.iter() {
        let Some(slot) = g.slots.get(usize::from(t.slot)) else {
            continue;
        };
        let _ = writeln!(
            s,
            "    // {} like {}: {}.\n    EndingTable {{\n        name: Cow::Borrowed({:?}),\n        words: {},\n        slot: {},",
            slot.name,
            t.name,
            count(t.words, "word", "words"),
            t.name,
            t.words,
            t.slot
        );
        // A line per row of cells, in the slot's order.
        let patterns: Vec<&str> = t.table.split('\t').collect();
        let mut row: Option<usize> = None;
        let mut lines: Vec<String> = Vec::new();
        for (k, &c) in slot.cells.iter().enumerate() {
            let here = layout
                .rows
                .iter()
                .position(|r| r.cells.contains(&usize::from(c)));
            if here != row || lines.is_empty() {
                lines.push(String::new());
            }
            row = here;
            if let Some(line) = lines.last_mut() {
                line.push_str(patterns.get(k).copied().unwrap_or(""));
                line.push('\t');
            }
        }
        match lines.as_slice() {
            [line] => {
                let _ = writeln!(s, "        table: Cow::Borrowed({line:?}),");
            }
            _ => {
                s.push_str("        table: Cow::Borrowed(concat!(\n");
                for line in &lines {
                    let _ = writeln!(s, "            {line:?},");
                }
                s.push_str("        )),\n");
            }
        }
        s.push_str("    },\n");
    }
    s.push_str("];\n");
    s
}

fn thousands(n: impl std::fmt::Display) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn choice_glob<L: flexion::Label>(c: &flexion::Choice<'_, L>) -> &'static str {
    if c.rules.is_empty() && c.exceptions.is_empty() {
        ""
    } else {
        "::{self, *}"
    }
}

fn plural<'a>(n: usize, one: &'a str, many: &'a str) -> &'a str {
    if n == 1 { one } else { many }
}

fn count(n: impl TryInto<usize> + std::fmt::Display + Copy, one: &str, many: &str) -> String {
    let unit = plural(n.try_into().unwrap_or(0), one, many);
    format!("{} {unit}", thousands(n))
}

fn orthography(script: &Script) -> String {
    let join = |xs: Vec<String>| xs.join(", ");
    let stressed = join(
        script
            .stressed
            .iter()
            .map(|(c, p, k)| format!("({c:?}, {p:?}, {k})"))
            .collect(),
    );
    let folded = join(
        script
            .folded
            .iter()
            .map(|(a, b)| format!("({a:?}, {b:?})"))
            .collect(),
    );
    let case = script.case.as_ref().map_or_else(
        || "None".to_string(),
        |pairs| {
            format!(
                "Some(&[{}])",
                join(
                    pairs
                        .iter()
                        .map(|(u, l)| format!("({u:?}, {l:?})"))
                        .collect()
                )
            )
        },
    );
    format!(
        "//! How the language is written: its vowels, and the marks it reads and\n//! writes.\n\nuse flexion::Orthography;\n\npub(crate) const ORTHOGRAPHY: Orthography<'static> = Orthography {{\n    case: {case},\n    vowels: {:?},\n    stress_marks: {:?},\n    stressed: &[{stressed}],\n    implicit: {:?},\n    dropped: {:?},\n    mark_monosyllables: {},\n    folded: &[{folded}],\n    prosody: {},\n    initial: {:?},\n}};\n",
        script.vowels,
        script.stress_marks,
        script.implicit,
        script.dropped,
        script.mark_monosyllables,
        script.prosody.as_ref().map_or("None".to_string(), |p| format!(
            "Some(flexion::Prosody {{\n        diphthongs: &{:?},\n        hiatus: {:?},\n        long: {:?},\n        short_finals: &{:?},\n        short_endings: &{:?},\n        acute: {},\n        circumflex: {},\n    }})",
            p.diphthongs, p.hiatus, p.long, p.short_finals, p.short_endings, p.acute, p.circumflex
        )),
        script.initial,
    )
}

fn library(lang: &Language, parts: &[Part<'_, '_>], has_marks: bool) -> Result<String, String> {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "// Generated by flexion-train from the {} config; don't edit by hand.\n\n#![doc = include_str!(\"../README.md\")]\n#![forbid(unsafe_code)]\n",
        lang.display
    );
    s.push_str("pub use flexion::{Candidate, Reading, Status, UnknownValue};\n\n");
    if lang.extra.is_some() {
        s.push_str("mod extra;\npub use extra::*;\n");
    }
    s.push_str("mod orthography;\n");
    if has_marks {
        s.push_str("mod marks;\n");
    }
    for part in parts {
        let _ = writeln!(s, "pub mod {};", part.spec.name);
    }
    // Each part of speech's word type, unless a feature has its name
    // (French `Participle`).
    for part in parts {
        let word = word_type(part.spec.name);
        if !lang.features.iter().any(|f| f.name == word) {
            let _ = writeln!(s, "pub use {}::{word};", part.spec.name);
        }
    }
    s.push('\n');
    // The features the parts of speech use.
    let used = |f: &&Feature| {
        parts.iter().any(|p| {
            let mut groups = p.spec.groups.iter();
            p.spec.inherent.contains(&f.name) || groups.any(|g| g.features.contains(&f.name))
        })
    };
    for f in lang.features.iter().filter(used) {
        feature_enum(&mut s, f);
    }
    for part in parts {
        let cells = Cells::new(lang, part.spec)?;
        let name = part.spec.name;
        let word = word_type(name);
        for g in &cells.groups {
            let params: String = g
                .features
                .iter()
                .map(|f| format!(", {}: {}", snake(f.name), f.name))
                .collect();
            let values: Vec<String> = g.features.iter().map(|f| snake(f.name)).collect();
            let _ = writeln!(
                s,
                "/// {}\n#[must_use]\npub fn {}(lemma: &str{params}) -> String {{\n    {name}::{word}::new(lemma).form({name}::Cell::{})\n}}\n",
                g.group.doc,
                g.name,
                call(&cell_variant(name, g.name), &values),
                name = part.spec.name,
            );
        }
    }
    Ok(s)
}

/// A part of speech's accent, written out: its patterns as tables of places
/// (in the paradigms' rows), its classes, the rules choosing a class, and
/// what endings say about the last syllable.
fn accent_file(
    a: &flexion::Accent<'_, u16>,
    layout: &Layout,
    paradigms: &[String],
    many: &str,
) -> String {
    let mut s = String::from(
        "//! Accent. Each word has a class: an accent pattern, which says cell by cell\n\
         //! which rule places the accent, and the syllable its stem is accented on,\n\
         //! counted from the lemma's end. `Stem`: where the lemma has it (persistent);\n\
         //! `Ending`: on the ending's first syllable; `Recessive`: as far from the end\n\
         //! as the law of limitation allows; `Last`, `NextToLast`: on that syllable of\n\
         //! the word. The law then moves it where it must, and\n\
         //! chooses acute or circumflex by the syllables' length.\n\n\
         use flexion::{AccentPattern, Choice, StressClass};\n\
         use std::borrow::Cow;\n",
    );
    if a.circumflex.iter().any(|c| !c.is_empty()) || !a.long_finals.is_empty() {
        s.push_str("use super::cell::*;\n");
    }
    s.push('\n');
    // The pattern table macro (no patterns need none).
    if !a.patterns.is_empty() {
        let (rows, table) = layout.macro_rows();
        let _ = write!(
            s,
            "/// Writes one accent pattern: the word it is named after, how many words\n/// follow it, the pattern it is like (by its place, if any), then a row of\n/// places per line, as the paradigm tables are laid out (`_`, or a row left\n/// out: the place of the pattern it is like).\nmacro_rules! pattern {{\n    ($name:literal, $words:literal $(, like $parent:literal)?;\n{rows}    ) => {{\n        AccentPattern {{\n            name: Cow::Borrowed($name),\n            words: $words,\n            parent: like!($($parent)?),\n            places: Cow::Borrowed(concat!(\n{table}            )),\n        }}\n    }};\n}}\n\n/// The pattern an accent pattern is like, by its place.\nmacro_rules! like {{\n    () => {{\n        None\n    }};\n    ($parent:literal) => {{\n        Some($parent)\n    }};\n}}\n\n"
        );
    }
    let _ = writeln!(
        s,
        "/// The accent patterns, commonest first.\npub static PATTERNS: [AccentPattern<'static>; {}] = [",
        a.patterns.len()
    );
    for (i, p) in a.patterns.iter().enumerate() {
        let parent = p
            .parent
            .and_then(|q| a.patterns.get(usize::from(q)).map(|x| (q, x)));
        let like = parent.map_or(String::new(), |(q, x)| {
            let differ = (0..layout.names.len())
                .filter(|&c| p.own(c).is_some())
                .count();
            format!(
                " Like {q} (`{}`), except in {differ} {}.",
                x.name,
                if differ == 1 { "cell" } else { "cells" }
            )
        });
        let _ = writeln!(
            s,
            "    // {i}, `{}`: {}.{like}\n    pattern!({}, {}{};",
            p.name,
            count(p.words, "word", "words"),
            Lit(&p.name),
            p.words,
            parent.map_or(String::new(), |(q, _)| format!(", like {q}"))
        );
        s.push_str(&layout.table(|c| p.own(c).map_or("_".to_string(), |pl| format!("{pl:?}"))));
    }
    // Classes.
    let names = unique(a.classes.iter().map(|c| variant(&c.name)));
    let all: Vec<String> = names.iter().map(|v| format!("AccentClass::{v}")).collect();
    s.push_str(
        "];\n\n/// Every accent class: a pattern and the stem's accented syllable.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum AccentClass {\n",
    );
    let pattern = |c: &flexion::StressClass<'_>| {
        a.patterns
            .get(usize::from(c.pattern))
            .map_or("", |p| p.name.as_ref())
    };
    for (v, c) in names.iter().zip(a.classes.iter()) {
        let syllable = c
            .vowel
            .map_or("never on the stem".to_string(), |v| match v {
                0 => "the stem accented on the lemma's last syllable".to_string(),
                1 => "the stem accented on its next-to-last".to_string(),
                n => format!("the stem accented on its syllable {} from the end", n + 1),
            });
        let _ = writeln!(
            s,
            "    /// Pattern `{}`, {syllable}: {}.\n    {v},",
            pattern(c),
            count(c.words, "word", "words")
        );
    }
    let _ = writeln!(
        s,
        "}}\n\nimpl AccentClass {{\n    /// Every class, in order.\n    pub const ALL: [AccentClass; {}] = [{}];\n}}\n\n{}/// The classes' patterns and stem syllables.\npub static CLASSES: [StressClass<'static>; {}] = [",
        names.len(),
        all.join(", "),
        label_impl("AccentClass"),
        a.classes.len()
    );
    for c in a.classes.iter() {
        let _ = writeln!(
            s,
            "    StressClass {{\n        name: Cow::Borrowed({}),\n        pattern: {}, // {}\n        vowel: {:?},\n        words: {},\n    }},",
            Lit(&c.name),
            c.pattern,
            pattern(c),
            c.vowel,
            c.words
        );
    }
    let value = |l: u16| names.get(usize::from(l)).cloned().unwrap_or_default();
    let _ = writeln!(
        s,
        "];\n\n{}/// Which class a word is of: {} and {} listed {}.\npub const CLASS: Choice<'static, AccentClass> = {}}};\n\n/// Per {}, the cells whose ending takes the circumflex when accented on\n/// its last syllable (`θεοῦ`).\npub static CIRCUMFLEX: [Cow<'static, [u16]>; {}] = [",
        if choice_glob(&a.class).is_empty() {
            ""
        } else {
            "use AccentClass::*;\n\n"
        },
        count(a.class.rules.len(), "rule", "rules"),
        thousands(a.class.exceptions.len()),
        plural(a.class.exceptions.len(), "word", "words"),
        choice_macro("rules", &a.class, value),
        many.trim_end_matches('s'),
        a.circumflex.len()
    );
    for (cells, p) in a.circumflex.iter().zip(paradigms) {
        let names: Vec<&str> = cells.iter().map(|&c| layout.name(c)).collect();
        let _ = writeln!(s, "    Cow::Borrowed(&[{}]), // {p}", names.join(", "));
    }
    s.push_str("];\n\n");
    let finals: Vec<&str> = a.long_finals.iter().map(|&c| layout.name(c)).collect();
    let _ = writeln!(
        s,
        "/// The cells whose final `-αι`, `-οι` counts as long.\npub static LONG_FINALS: [u16; {}] = [{}];",
        finals.len(),
        finals.join(", ")
    );
    s
}

fn rule_counts<L: flexion::Label>(counts: &[(L, u32)], name: &impl Fn(L) -> String) -> String {
    counts
        .iter()
        .map(|&(l, n)| format!("{} {n}", name(l)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `choice` as `flexion::choice!` reads it, opening with `block` (`rules` or
/// `starts` with an optional backing array type): rules and listed words written by `name`,
/// and the macro left open for the caller to close.
fn choice_macro<L: flexion::Label>(
    block: &str,
    choice: &flexion::Choice<'_, L>,
    name: impl Fn(L) -> String,
) -> String {
    let mut s = format!(
        "flexion::choice! {{\n    {block} {{\n{}    }}\n    listed {{\n{}    }}\n",
        rules(choice, &name),
        listed(choice, &name)
    );
    if !choice.cues.is_empty() {
        s.push_str("    cues {\n");
        for cue in choice.cues.iter() {
            let _ = writeln!(s, "        {:?} {:?} {{", cue.kind, cue.weight);
            for r in cue.rules.iter() {
                let _ = writeln!(
                    s,
                    "            {} => [{}],",
                    Lit(&r.ending),
                    rule_counts(&r.counts, &name)
                );
            }
            s.push_str("        }");
            if let Some(base) = &cue.base {
                let prefixes: String = base
                    .prefixes
                    .iter()
                    .map(|p| format!("{}", Lit(p)))
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = writeln!(s, " base {{");
                let _ = writeln!(s, "            prefixes [{prefixes}],");
                let _ = writeln!(
                    s,
                    "            sibling ({}, {}),",
                    base.sibling.0, base.sibling.1
                );
                let _ = writeln!(
                    s,
                    "            simplex ({}, {}),",
                    base.simplex.0, base.simplex.1
                );
                s.push_str("            stems &[\n");
                for chunk in base.stems.chunks(8) {
                    s.push_str("                ");
                    for st in chunk {
                        let _ = write!(s, "{st:#x}, ");
                    }
                    s.push('\n');
                }
                s.push_str("            ],\n        }");
            }
            if !cue.hashes.is_empty() {
                s.push_str(" hashes &[\n");
                for chunk in cue.hashes.chunks(10) {
                    s.push_str("            ");
                    for h in chunk {
                        let _ = write!(s, "{h:#010x}, ");
                    }
                    s.push('\n');
                }
                s.push_str("        ]");
            }
            s.push_str(",\n");
        }
        s.push_str("    }\n");
    }
    s
}

/// A choice's rules as `flexion::choice!` reads them, a line each, each
/// value written by `name`.
fn rules<L: flexion::Label>(choice: &flexion::Choice<'_, L>, name: impl Fn(L) -> String) -> String {
    choice
        .rules
        .iter()
        .map(|r| {
            let regular = if r.regular { " regular" } else { "" };
            format!(
                "        {} => [{}]{regular},\n",
                Lit(&r.ending),
                rule_counts(&r.counts, &name)
            )
        })
        .collect()
}

/// A choice's listed words, grouped by what they are (each value once, its
/// words in order after it, as many to a line as fit).
fn listed<L: flexion::Label>(
    choice: &flexion::Choice<'_, L>,
    name: impl Fn(L) -> String,
) -> String {
    let mut by: std::collections::BTreeMap<usize, (L, Vec<&str>)> = Default::default();
    for (w, l) in choice.exceptions.iter() {
        by.entry(l.index()).or_insert((*l, Vec::new())).1.push(w);
    }
    let mut out = String::new();
    for (l, words) in by.values() {
        let _ = writeln!(out, "        {} => [", name(*l));
        let mut line = String::from("           ");
        for w in words {
            let word = format!(" {},", Lit(w));
            if line.chars().count() + word.chars().count() > 100 {
                let _ = writeln!(out, "{line}");
                line = String::from("           ");
            }
            line.push_str(&word);
        }
        let _ = writeln!(out, "{line}");
        out.push_str("        ],\n");
    }
    out
}

/// A choice as a constant `name` of `ty`s, saying how many rules and listed
/// items it has.
fn choice_const<L: flexion::Label>(
    name: &str,
    ty: &str,
    one: &str,
    many: &str,
    choice: &flexion::Choice<'_, L>,
    value: impl Fn(L) -> String,
) -> String {
    format!(
        "/// {} and {} listed {}.\npub(super) const {name}: Choice<'static, {ty}> = {}}};\n",
        count(choice.rules.len(), "rule", "rules"),
        thousands(choice.exceptions.len()),
        plural(choice.exceptions.len(), one, many),
        choice_macro("rules", choice, value)
    )
}

/// `impl flexion::Label` for the enum `ty`, by its places in `ALL`.
fn label_impl(ty: &str) -> String {
    format!(
        "impl flexion::Label for {ty} {{\n    fn index(self) -> usize {{\n        self as usize\n    }}\n    fn from_index(index: usize) -> Option<Self> {{\n        Self::ALL.get(index).copied()\n    }}\n}}\n\n"
    )
}

/// `names`, made unique by numbering the repeats (`Книга`, `Книга2`).
fn unique(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for base in names {
        let mut v = base.clone();
        let mut k = 2;
        while out.contains(&v) {
            v = format!("{base}{k}");
            k += 1;
        }
        out.push(v);
    }
    out
}

/// The prefixes words inflect behind, written out: each prefix with how many
/// words separate it or keep it, the words that go against most, and per
/// cell where a separable prefix goes and what an inseparable one takes off.
fn prefixes_file(p: &flexion::Prefixes<'_>, layout: &Layout) -> String {
    let mut s = String::from(
        "//! Prefixes words inflect behind. A word that begins with one inflects as the\n\
         //! rest of it does: a separable prefix goes where the cell puts it (`Before`\n\
         //! the rest, written together, or `After` it, as a word of its own); an\n\
         //! inseparable one stays in front, takes off the front of the rest's form\n\
         //! what the cell says, and meets it as `junctions` says. How likely a word is to do either is how many of the\n\
         //! dictionary's words with its prefix do.\n\n\
         use flexion::Placement::*;\n\
         use flexion::{Prefix, PrefixCounts, Prefixes, Separation};\n\
         use std::borrow::Cow;\n\n",
    );
    let _ = writeln!(
        s,
        "/// {} and {} that go against most with theirs.\npub(super) const PREFIXES: Prefixes<'static> = Prefixes {{\n    prefixes: Cow::Borrowed(&[",
        count(p.prefixes.len(), "prefix", "prefixes"),
        count(p.listed.len(), "word", "words"),
    );
    for x in p.prefixes.iter() {
        let suffix = if x.counts.is_before_vowel() {
            ".before_vowel()"
        } else {
            ""
        };
        let _ = writeln!(
            s,
            "        Prefix {{ letters: Cow::Borrowed({}), counts: flexion::valid!(PrefixCounts::new({}, {}, {})){suffix} }},",
            Lit(&x.letters),
            x.counts.separable(),
            x.counts.inseparable(),
            x.counts.words()
        );
    }
    s.push_str("    ]),\n    listed: Cow::Borrowed(&[\n");
    for (w, sep) in p.listed.iter() {
        let _ = writeln!(
            s,
            "        (Cow::Borrowed({}), Separation::{sep:?}),",
            Lit(w)
        );
    }
    s.push_str("    ]),\n    placement: Cow::Borrowed(&[\n");
    for (c, place) in p.placement.iter().enumerate() {
        let _ = writeln!(s, "        {place:?}, // {}", layout.name(c));
    }
    s.push_str("    ]),\n    drops: Cow::Borrowed(&[\n");
    for (c, d) in p.drops.iter().enumerate() {
        let name = layout.name(c);
        let _ = writeln!(s, "        Cow::Borrowed({}), // {name}", Lit(d));
    }
    s.push_str(
        "    ]),\n    // How an inseparable prefix meets the rest's form, by the form's first\n    // letter: what the two become.\n    junctions: Cow::Borrowed(&[\n",
    );
    for (prefix, head, joined) in p.junctions.iter() {
        let _ = writeln!(
            s,
            "        (Cow::Borrowed({}), Cow::Borrowed({}), Cow::Borrowed({})), // {prefix} + {head} → {joined}",
            Lit(prefix),
            Lit(head),
            Lit(joined)
        );
    }
    s.push_str("    ]),\n};\n");
    s
}

/// A Rust string literal of its text, written as it is: only `"`, `\` and
/// control characters are escaped (combining accents stay readable).
struct Lit<'a>(&'a str);

impl std::fmt::Display for Lit<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char('"')?;
        for c in self.0.chars() {
            match c {
                '"' | '\\' => write!(f, "\\{c}")?,
                c if c.is_control() => write!(f, "{}", c.escape_default())?,
                c => f.write_char(c)?,
            }
        }
        f.write_char('"')
    }
}

/// `name` applied to `args`, if it has any: `Case(case)`.
fn call(name: &str, args: &[String]) -> String {
    if args.is_empty() {
        name.to_string()
    } else {
        format!("{name}({})", args.join(", "))
    }
}

/// `items` as a tuple, or the one item.
fn tuple(items: &[String]) -> String {
    match items {
        [one] => one.clone(),
        _ => format!("({})", items.join(", ")),
    }
}

/// A cell group's variant of a part of speech's `Cell`: `noun_second_case`
/// → `SecondCase`; the part's own group is `Form`.
pub fn cell_variant(part: &str, group: &str) -> String {
    let name = group
        .strip_prefix(part)
        .map_or(group, |g| g.trim_start_matches('_'));
    if name.is_empty() {
        return "Form".to_string();
    }
    name.split('_').map(variant).collect()
}

/// A part of speech's typed API: its `Cell` (a typed combination of
/// feature values, one variant per group), and the word type that inflects.
/// The doc of a word's setter for an inherent feature (`label`, `gender`):
/// what telling it does to the readings of its paradigms (`one`, `many`:
/// `declension`, `declensions`). Where relations depend on the feature
/// (`derives`), it says which cell some derived forms come from; else a
/// paradigm whose words have another value keeps a twentieth of its weight
/// (`OTHER_VALUES` in `flexion`'s grammar).
fn setter_doc(label: &str, one: &str, many: &str, derives: bool) -> String {
    if derives {
        format!(
            "Its {label}, which says which cell some `derived` forms (see its\n    /// {many}) come from. Calling this again replaces the previous value."
        )
    } else {
        format!(
            "Its {label}: a {one} of words of another {label} keeps a twentieth of its\n    /// weight. Calling this again replaces the previous value."
        )
    }
}

/// A word's setter for each inherent feature, with its doc (see
/// [`setter_doc`]); `feature` is the one relations depend on, if any.
fn setters(inherent: &[&Feature], one: &str, many: &str, feature: Option<&str>) -> String {
    let mut s = String::new();
    for f in inherent {
        let field = snake(f.name);
        let label = words(f.name);
        let doc = setter_doc(&label, one, many, feature == Some(f.name));
        let _ = writeln!(
            s,
            "    /// {doc}\n    #[must_use]\n    pub fn {field}(mut self, {field}: crate::{}) -> Self {{\n        self.{field} = Some({field});\n        self\n    }}\n",
            f.name
        );
    }
    s
}

fn api_code(
    spec: &PartOfSpeech,
    learned: &Learned<'_>,
    layout: &Layout,
    cells: &Cells<'_>,
    feature: Option<&str>,
    inherent: &[&Feature],
) -> String {
    let (ty, one, many) = kind(spec);
    let name = spec.name;
    let word = word_type(name);
    // The cell type.
    let mut s = format!(
        "/// A {name} form: which cell of its {one}.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum Cell {{\n"
    );
    // A group's features, and their types.
    let fields = |g: &GroupCells<'_>| g.features.iter().map(|f| f.name).collect::<Vec<_>>();
    let paths = |g: &GroupCells<'_>| -> Vec<String> {
        fields(g).iter().map(|f| format!("crate::{f}")).collect()
    };
    for g in &cells.groups {
        let v = call(&cell_variant(name, g.name), &paths(g));
        let _ = writeln!(s, "    /// {}\n    {v},", g.group.doc);
    }
    // A cell's place: its group's first cell, then its values counted in
    // order, the last fastest (as `cell` numbers them).
    s.push_str(
        "}\n\nimpl Cell {\n    /// Its place in a paradigm: its group's first cell, then its values\n    /// counted in order, the last fastest.\n    pub const fn index(self) -> usize {\n        match self {\n",
    );
    for g in &cells.groups {
        let vars: Vec<String> = g.features.iter().map(|f| snake(f.name)).collect();
        let mut place = String::new();
        for (f, var) in g.features.iter().zip(&vars) {
            let value = format!("{var} as usize");
            place = match (place.is_empty(), f.values.len()) {
                (true, _) => value,
                (false, 1) => format!("{place} + {value}"),
                (false, n) if place.contains('+') => {
                    format!("({place}) * {n} + {value}")
                }
                (false, n) => format!("{place} * {n} + {value}"),
            };
        }
        let first = format!("cell::{} as usize", layout.name(g.offset));
        let index = if place.is_empty() {
            first
        } else {
            format!("{first} + {place}")
        };
        let _ = writeln!(
            s,
            "            Cell::{} => {index},",
            call(&cell_variant(name, g.name), &vars)
        );
    }
    s.push_str("        }\n    }\n}\n\n");
    // Conversions from a group's values, where no other group has the same
    // features.
    for g in &cells.groups {
        let shared = cells
            .groups
            .iter()
            .filter(|o| fields(o) == fields(g))
            .count();
        if g.features.is_empty() || shared > 1 {
            continue;
        }
        let vars: Vec<String> = g.features.iter().map(|f| snake(f.name)).collect();
        let _ = writeln!(
            s,
            "impl From<{ty_}> for Cell {{\n    fn from({}: {ty_}) -> Self {{\n        {}\n    }}\n}}\n",
            tuple(&vars),
            call(&format!("Cell::{}", cell_variant(name, g.name)), &vars),
            ty_ = tuple(&paths(g)),
        );
    }
    // The word: each inherent feature is a typed `Option<Feature>` so
    // contradictory duplicate hints are unrepresentable and setter order
    // does not affect equality.
    let inherent_fields: String = inherent
        .iter()
        .map(|f| format!("    {}: Option<crate::{}>,\n", snake(f.name), f.name))
        .collect();
    let inherent_new: String = inherent
        .iter()
        .map(|f| format!("            {}: None,\n", snake(f.name)))
        .collect();
    let folds = !learned.grammar.orthography.folded.is_empty();
    let (full_field, full_new, full, spelled_in_full) = if folds {
        (
            "    full: bool,\n",
            "            full: false,\n",
            "self.full",
            "    /// Its lemma is spelled with every mark the dictionary writes, so\n    /// none is hidden (without this, a lemma typed without marks may be\n    /// missing some, and its forms are less sure).\n    #[must_use]\n    pub fn spelled_in_full(mut self) -> Self {\n        self.full = true;\n        self\n    }\n\n",
        )
    } else {
        ("", "", "false", "")
    };
    let _ = writeln!(
        s,
        "/// A {name} to inflect: its lemma, and what you know of it. The more you\n/// tell, the surer its forms.\n#[derive(Debug, Clone, PartialEq, Eq)]\npub struct {word}<'w> {{\n    lemma: &'w str,\n    given: Vec<(usize, &'w str)>,\n{inherent_fields}{full_field}}}\n\nimpl<'w> {word}<'w> {{\n    /// The {name} `lemma`, as the dictionary writes it.\n    #[must_use]\n    pub fn new(lemma: &'w str) -> Self {{\n        {word} {{\n            lemma,\n            given: Vec::new(),\n{inherent_new}{full_new}        }}\n    }}\n\n    /// One of its forms you know (a principal part): readings that disagree\n    /// with it are dropped.\n    #[must_use]\n    pub fn given(mut self, cell: impl Into<Cell>, form: &'w str) -> Self {{\n        self.given.push((cell.into().index(), form));\n        self\n    }}\n"
    );
    s.push_str(&setters(inherent, one, many, feature));
    let known_helper = match inherent {
        [] => format!(
            "    fn known(&self) -> Known<'_> {{\n        Known {{ forms: &self.given, inherent: &[], full: {full} }}\n    }}"
        ),
        [only] => format!(
            "    fn with_known<R>(&self, f: impl FnOnce(&Known<'_>) -> R) -> R {{\n        let inherent = self.{}.map(|v| (0, v as u8));\n        f(&Known {{ forms: &self.given, inherent: inherent.as_slice(), full: {full} }})\n    }}",
            snake(only.name)
        ),
        many_f => {
            let items: Vec<String> = many_f
                .iter()
                .enumerate()
                .map(|(i, f)| format!("self.{}.map(|v| ({i}, v as u8))", snake(f.name)))
                .collect();
            format!(
                "    fn with_known<R>(&self, f: impl FnOnce(&Known<'_>) -> R) -> R {{\n        let inherent: Vec<_> = [{}].into_iter().flatten().collect();\n        f(&Known {{ forms: &self.given, inherent: &inherent, full: {full} }})\n    }}",
                items.join(", ")
            )
        }
    };
    let run = |expr: &str| {
        if inherent.is_empty() {
            format!("{expr}, &self.known())")
        } else {
            format!("self.with_known(|k| {expr}, k))")
        }
    };
    let _ = writeln!(
        s,
        "{spelled_in_full}{known_helper}\n\n    /// Its likeliest form in `cell`.\n    #[must_use]\n    pub fn form(&self, cell: impl Into<Cell>) -> String {{\n        {}\n    }}\n\n    /// Every form it may have in `cell`, likeliest first, each with its\n    /// probability and why.\n    #[must_use]\n    pub fn candidates(&self, cell: impl Into<Cell>) -> Vec<Candidate<'static>> {{\n        {}\n    }}\n\n    /// The {many} it may follow, likeliest first, each with its probability\n    /// and why.\n    #[must_use]\n    pub fn {one}(&self) -> Vec<Reading<'static, 'static, {ty}>> {{\n        {}\n    }}\n}}",
        run("GRAMMAR.best(self.lemma, cell.into().index()"),
        run("GRAMMAR.candidates(self.lemma, cell.into().index()"),
        run("GRAMMAR.readings(self.lemma"),
    );
    s
}

fn snake_raw(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn snake(name: &str) -> String {
    let mut out = snake_raw(name);
    if KEYWORDS.contains(&out.as_str()) {
        out.push('_');
    }
    out
}

fn words(name: &str) -> String {
    snake_raw(name).replace('_', " ")
}

fn feature_enum(s: &mut String, f: &Feature) {
    let n = f.name;
    let each = |line: &dyn Fn(&Value) -> String| f.values.iter().map(line).collect::<String>();
    let (sample_long, sample_short) = f.values.first().map_or(("value".to_string(), "val"), |v| {
        (snake_raw(v.name), v.short)
    });
    let _ = writeln!(
        s,
        "/// {}\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum {n} {{\n{}}}\n\nimpl {n} {{\n    /// Every value, in order.\n    pub const ALL: [{n}; {}] = [\n{}    ];\n\n    const fn labels(self) -> (&'static str, &'static str) {{\n        match self {{\n{}        }}\n    }}\n\n    /// Short name, as in cell names.\n    pub const fn short(self) -> &'static str {{\n        self.labels().1\n    }}\n}}\n\nimpl std::fmt::Display for {n} {{\n    /// Its name in lowercase: `{sample_long}`.\n    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{\n        f.write_str(self.labels().0)\n    }}\n}}\n\nimpl std::str::FromStr for {n} {{\n    type Err = flexion::UnknownValue;\n\n    /// By its name (`{sample_long}`) or its short name (`{sample_short}`).\n    fn from_str(name: &str) -> Result<Self, Self::Err> {{\n        Self::ALL\n            .into_iter()\n            .find(|v| matches!(v.labels(), (l, s) if s == name || l == name))\n            .ok_or_else(|| flexion::UnknownValue {{\n                feature: {n:?},\n                name: name.to_string(),\n            }})\n    }}\n}}\n",
        f.doc,
        each(&|v| format!("    {},\n", v.name)),
        f.values.len(),
        each(&|v| format!("        {n}::{},\n", v.name)),
        each(&|v| format!(
            "            {n}::{} => ({:?}, {:?}),\n",
            v.name,
            snake_raw(v.name),
            v.short
        )),
    );
    s.push_str(&label_impl(f.name));
}

fn manifest(lang: &Language) -> String {
    format!(
        r#"# Generated by flexion-train from the {display} config. Regenerate with
# `cargo xtask build {name}`; don't edit by hand.

[package]
name = "{name}"
version = "{version}"
description = "{description}"
readme = "README.md"
license = "(MIT OR Apache-2.0) AND CC-BY-SA-4.0"
keywords = ["{name}", "inflection", "morphology", "linguistics", "grammar"]
categories = ["text-processing"]
include = ["src/**", "README.md", "DATA-LICENSE.md", "LICENSE-MIT", "LICENSE-APACHE"]
authors.workspace = true
edition.workspace = true
repository.workspace = true
rust-version.workspace = true

# The crate's tests are its README's examples (doctests).
[lib]
test = false

[dependencies]
flexion = {{ workspace = true }}

[lints]
workspace = true
"#,
        name = lang.name,
        display = lang.display,
        version = lang.version,
        description = lang.description,
    )
}

/// The crate's README: the language's intro, how the grammar is laid out
/// (the files its parts of speech have, by name: `files`), and `report`
/// (what it is and how well it does).
pub fn readme(lang: &Language, report: &str, files: &[String]) -> String {
    let sources: String = lang
        .editions
        .iter()
        .map(|e| format!(" and {}'s", e.name))
        .collect();
    let has = |f: &str| files.iter().any(|g| g == f);
    let known = [
        (
            "paradigms.rs",
            "how words inflect, one table per paradigm, named after a word that\n  \
             follows it, with a pattern per form (`~`: the stem, then what follows it;\n  \
             `derived`: another cell's form, changed)",
        ),
        (
            "relations.rs",
            "which cell each cell's form is told from, and the rules on that\n  \
             form's ending that change it",
        ),
        (
            "laws.rs",
            "sound laws where a stem meets its ending or a literal before it (along a\n  \
             tier, on a copied letter, or on a class letter an ending writes: harmony), each\n  \
             with the words whose forms it gives and the forms it gets wrong",
        ),
        (
            "rules.rs",
            "which paradigm a word takes, as rules on its ending, each with how many\n  \
             of the dictionary's words with that ending follow each paradigm, and the words no\n  \
             rule gets right, listed",
        ),
        (
            "accent.rs",
            "per cell, which rule places the accent, and which words have which\n  \
             pattern",
        ),
        (
            "prefixes.rs",
            "prefixes a word inflects behind, separable or not",
        ),
        (
            "compounds.rs",
            "whether a word written in parts inflects each part",
        ),
        (
            "heads.rs",
            "the words a word ending in one inflects as, its front kept (compounds)",
        ),
        (
            "marks.rs",
            "how a letter typed without its mark (vowel length) is written",
        ),
        (
            "spellings.rs",
            "the words whose spelling their typed form doesn't show",
        ),
        (
            "stems.rs",
            "the stem slots (the cells a word builds on one stem, learned from the\n  \
             words that put different stems in different cells) and the ending tables paradigms\n  \
             share over a slot, each named after its commonest word",
        ),
        (
            "irregular.rs",
            "what no paradigm gives a word: the stem it lists for a slot, built\n  \
             with an ending table, and the forms no stem gives",
        ),
    ];
    let mut list: String = known
        .iter()
        .filter(|(f, _)| has(f))
        .map(|(f, what)| format!("- `{f}`: {what};\n"))
        .collect();
    // A file per inherent feature relations depend on (`gender.rs`).
    for f in files
        .iter()
        .filter(|f| f.as_str() != "mod.rs" && known.iter().all(|(k, _)| k != f))
    {
        let feature = f.trim_end_matches(".rs").replace('_', " ");
        let _ = writeln!(
            list,
            "- `{f}`: a word's {feature}, which decides which cell some cells' forms\n  come from;"
        );
    }
    let list = list.trim_end().trim_end_matches(';');
    format!(
        "# {name}\n\n{intro}\n## How it works\n\n\
         This crate is {display} inflection as a grammar, learned by\n\
         [flexion](https://github.com/gold-silver-copper/flexion) from the English Wiktionary's{sources}\n\
         {display} entries. Each part of speech is a module under `src/`, and has what its\n\
         grammar needs of:\n\n\
         {list}.\n\n\
         A word the dictionary lists gets its own forms. Any other word gets the paradigm its\n\
         ending suggests, with a probability that says how often such a guess is right, and the\n\
         reason (the rule and its counts).\n\n\
         {report}\n\
         ## Data and license\n\n\
         The code is MIT or Apache-2.0. The grammar under `src/` is derived from Wiktionary via\n\
         [Kaikki](https://kaikki.org/) and [wiktextract](https://github.com/tatuylonen/wiktextract),\n\
         and is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see\n\
         `DATA-LICENSE.md`.\n\n\
         ## Regenerating\n\n\
         ```sh\ncd flexion\ncargo xtask extract {name}\ncargo xtask build {name}\n```\n",
        name = lang.name,
        display = lang.display,
        intro = lang.readme_intro,
    )
}

fn data_license(lang: &Language) -> String {
    let editions: String = lang
        .editions
        .iter()
        .map(|e| format!(" and [{}](https://{}.wiktionary.org/)", e.name, e.code))
        .collect();
    let attribution: String = lang
        .editions
        .iter()
        .map(|e| format!(", <https://{}.wiktionary.org/>", e.code))
        .collect();
    format!(
        "# Data license

The grammar under `src/` is derived from [the English Wiktionary](https://en.wiktionary.org/){editions},
the free dictionary, by way of the [Kaikki](https://kaikki.org/) extraction made with
[wiktextract](https://github.com/tatuylonen/wiktextract). Wiktionary's text is available
under the [Creative Commons Attribution-ShareAlike 4.0 International
License](https://creativecommons.org/licenses/by-sa/4.0/) (CC BY-SA 4.0). The grammar is a
derivative work and is distributed under the same license.

Attribution: Wiktionary contributors, <https://en.wiktionary.org/>{attribution}.

The rest of this crate's source code is licensed under MIT OR Apache-2.0.
"
    )
}

#[cfg(test)]
#[test]
fn printer_helpers_preserve_names_labels_and_invariants() {
    use crate::spec::{Feature, Value};

    // Constant names collapse runs of underscores, trim outer ones, and prefix digits.
    assert_eq!(const_name("pos_plain_aor___1sg"), "POS_PLAIN_AOR_1SG");
    assert_eq!(const_name("___a__b___"), "A_B");
    assert_eq!(const_name("1sg"), "C1SG");

    // Singular/plural labels and human-readable feature words.
    assert_eq!(count(0, "rule", "rules"), "0 rules");
    assert_eq!(count(1, "rule", "rules"), "1 rule");
    assert_eq!(count(2, "rule", "rules"), "2 rules");
    assert_eq!(words("NounGender"), "noun gender");
    assert_eq!(words("PresentClass"), "present class");
    assert_eq!(snake_raw("Gen"), "gen");
    assert_eq!(snake("Gen"), "gen_");

    // A setter for a feature tells how much a paradigm of another value is
    // read: a twentieth of its weight, not none.
    let doc = setter_doc("gender", "declension", "declensions", false);
    assert!(doc.contains("a declension of words of another gender keeps a twentieth"));
    assert!(!doc.contains("only"));
    // As generated above `pub fn gender`: that wording where relations
    // don't depend on the gender, the relations' where they do.
    let gender = Feature {
        name: "Gender",
        doc: "Grammatical gender.",
        values: vec![],
        unspecified_means_all: false,
    };
    let doc_of_gender = |feature| {
        let code = setters(&[&gender], "declension", "declensions", feature);
        let at = code.find("pub fn gender(").unwrap_or(0);
        let doc: Vec<&str> = code[..at]
            .lines()
            .filter_map(|l| l.trim().strip_prefix("///"))
            .collect();
        doc.join(" ")
    };
    let plain = doc_of_gender(None);
    assert!(plain.contains("a declension of words of another gender keeps a twentieth"));
    assert!(!plain.contains("derived"));
    let derives = doc_of_gender(Some("Gender"));
    assert!(derives.contains("which says which cell some `derived` forms"));
    assert!(!derives.contains("twentieth"));

    // Feature enum: single `labels()` table, snake_case Display, zero-alloc FromStr,
    // and doc comments derived from the enum's own first variant (never hardcoded `genitive`).
    let feat = Feature {
        name: "VerbForm",
        doc: "Form of a verb.",
        values: vec![
            Value {
                name: "PresentParticiple",
                short: "pres_part",
                all: vec![],
                none: vec![],
            },
            Value {
                name: "Gen",
                short: "gen",
                all: vec![],
                none: vec![],
            },
        ],
        unspecified_means_all: false,
    };
    let mut rendered = String::new();
    feature_enum(&mut rendered, &feat);
    assert!(rendered.contains("const fn labels(self) -> (&'static str, &'static str)"));
    assert!(
        rendered.contains("VerbForm::PresentParticiple => (\"present_participle\", \"pres_part\")")
    );
    assert!(rendered.contains("VerbForm::Gen => (\"gen\", \"gen\")"));
    assert!(rendered.contains("/// Its name in lowercase: `present_participle`."));
    assert!(
        rendered
            .contains("/// By its name (`present_participle`) or its short name (`pres_part`).")
    );
    assert!(!rendered.contains("genitive"));
    assert!(!rendered.contains("v.to_string()"));

    // Duplicate public cell constant names after `_`-collapsing are rejected.
    let dup = ["x__y", "x_y_"].map(|name| crate::spec::Group {
        name,
        ..crate::spec::Group::default()
    });
    let dup_groups = [0, 1]
        .map(|i| GroupCells {
            name: dup[i].name,
            offset: i,
            features: vec![],
            group: &dup[i],
        })
        .into();
    let err = Layout::new(
        &Cells {
            groups: dup_groups,
            total: 2,
        },
        2,
    )
    .err()
    .unwrap_or_default();
    assert!(err.contains("duplicate cell constant `X_Y`"), "{err}");
}

#[cfg(test)]
#[test]
fn internal_head_uses_qualified_path_without_colliding_with_public_head_0() {
    use crate::spec::Group;
    let gs = ["lemma", "head_0"].map(|name| Group {
        name,
        ..Group::default()
    });
    let groups = [0, 1]
        .map(|i| GroupCells {
            name: gs[i].name,
            offset: i,
            features: vec![],
            group: &gs[i],
        })
        .into();
    let layout = Layout::new(&Cells { groups, total: 2 }, 3).unwrap_or_else(|e| panic!("{e}"));
    let (a, b) = (1, 2);
    let rels = relations_file(
        &[flexion::relation!(
            a,
            [b],
            [("~", "no ~")],
            none,
            false,
            None
        )],
        &layout,
        None,
        "conjugation",
    );
    assert!(!rels.contains("use super::head::*;"));
    assert!(rels.contains("relation!(HEAD_0, [super::head::HEAD_0],"));
}

#[cfg(all(test, unix))]
mod tests {
    use super::write;
    use std::os::unix::fs::symlink;
    use std::path::{Path, PathBuf};

    fn io<T>(r: std::io::Result<T>) -> Result<T, String> {
        r.map_err(|e| e.to_string())
    }

    /// A fresh directory of this test's own, with `crate/` and `notes/`
    /// (holding `keep.txt`) in it.
    fn scratch(name: &str) -> Result<PathBuf, String> {
        let dir = std::env::temp_dir().join(format!("flexion-print-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        io(std::fs::create_dir_all(dir.join("crate")))?;
        io(std::fs::create_dir_all(dir.join("notes")))?;
        io(std::fs::write(dir.join("notes/keep.txt"), "mine"))?;
        // Absolute, so that a link made to `notes` resolves wherever the
        // link is.
        io(dir.canonicalize())
    }

    fn lib() -> [(String, String); 1] {
        [("src/lib.rs".to_string(), "pub fn x() {}\n".to_string())]
    }

    fn kept(dir: &Path) -> bool {
        std::fs::read_to_string(dir.join("notes/keep.txt")).is_ok_and(|t| t == "mine")
    }

    #[test]
    fn pruning_removes_a_stale_link_but_not_what_it_points_to() -> Result<(), String> {
        let dir = scratch("prune")?;
        let src = dir.join("crate/src");
        io(std::fs::create_dir_all(&src))?;
        io(std::fs::write(src.join("old.rs"), "stale"))?;
        io(symlink(dir.join("notes"), src.join("obsolete")))?;

        assert_eq!(write(&dir.join("crate"), &lib()), Ok(1));
        assert!(kept(&dir));
        assert!(std::fs::symlink_metadata(src.join("obsolete")).is_err());
        assert!(!src.join("old.rs").exists());
        assert!(src.join("lib.rs").exists());
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn a_link_on_the_way_is_never_written_through() -> Result<(), String> {
        // `src/` a link, or a part's directory under a real `src/`.
        for (name, link, file) in [
            ("linked-src", "crate/src", "src/lib.rs"),
            ("linked-part", "crate/src/noun", "src/noun/lib.rs"),
        ] {
            let dir = scratch(name)?;
            if let Some(parent) = dir.join(link).parent() {
                io(std::fs::create_dir_all(parent))?;
            }
            io(symlink(dir.join("notes"), dir.join(link)))?;
            assert!(dir.join(link).join("keep.txt").exists(), "{name}");
            let files = [(file.to_string(), "pub fn x() {}\n".to_string())];

            assert!(write(&dir.join("crate"), &files).is_err(), "{name}");
            assert!(kept(&dir), "{name}");
            assert!(!dir.join("notes/lib.rs").exists(), "{name}");
            assert!(std::fs::symlink_metadata(dir.join(link)).is_ok(), "{name}");
            let _ = std::fs::remove_dir_all(&dir);
        }
        Ok(())
    }
}

#[cfg(test)]
mod prefix_tests {
    use std::borrow::Cow;

    #[test]
    fn prefixes_file_emits_before_vowel_only_when_set() {
        let prefixes = flexion::Prefixes {
            prefixes: Cow::Owned(vec![
                flexion::Prefix {
                    letters: Cow::Borrowed("απ"),
                    counts: flexion::PrefixCounts::new(0, 6, 6).unwrap().before_vowel(),
                },
                flexion::Prefix {
                    letters: Cow::Borrowed("απο"),
                    counts: flexion::PrefixCounts::new(0, 8, 8).unwrap(),
                },
            ]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&[]),
        };
        let layout = super::Layout {
            rows: Vec::new(),
            names: Vec::new(),
            public: 0,
        };
        let printed = super::prefixes_file(&prefixes, &layout);
        assert!(
            printed.contains(r#"Prefix { letters: Cow::Borrowed("απ"), counts: flexion::valid!(PrefixCounts::new(0, 6, 6)).before_vowel() }"#),
            "expected .before_vowel() for απ:\n{printed}"
        );
        assert!(
            printed.contains(r#"Prefix { letters: Cow::Borrowed("απο"), counts: flexion::valid!(PrefixCounts::new(0, 8, 8)) }"#),
            "expected no .before_vowel() for απο:\n{printed}"
        );
    }

    #[test]
    fn choice_macro_and_marks_file_print_base_cue_and_prefixed_roots() {
        let mut stems = vec![
            flexion::BaseTable::pack(flexion::relative_hash("icio"), 1, true).unwrap(),
            flexion::BaseTable::pack(flexion::relative_hash("laboro"), 0, false).unwrap(),
        ];
        stems.sort_unstable();
        let choice = flexion::Choice {
            side: flexion::Side::End,
            rules: Cow::Owned(vec![flexion::Rule {
                ending: "".into(),
                counts: Cow::Owned(vec![(0u8, 10), (1, 10)]),
                regular: true,
            }]),
            exceptions: Cow::Borrowed(&[]),
            cues: Cow::Owned(vec![
                flexion::Cue {
                    kind: flexion::CueKind::Relatives,
                    weight: 0.5,
                    rules: Cow::Owned(vec![flexion::Rule {
                        ending: "".into(),
                        counts: Cow::Owned(vec![(0u8, 10), (1, 10)]),
                        regular: false,
                    }]),
                    hashes: Cow::Owned(vec![0x1234_5678]),
                    base: None,
                },
                flexion::Cue {
                    kind: flexion::CueKind::Base,
                    weight: 0.75,
                    rules: Cow::Borrowed(&[]),
                    hashes: Cow::Borrowed(&[]),
                    base: Some(flexion::BaseTable {
                        prefixes: Cow::Borrowed(&[Cow::Borrowed("sub"), Cow::Borrowed("re")]),
                        stems: Cow::Owned(stems.clone()),
                        sibling: (25, 2),
                        simplex: (18, 4),
                    }),
                },
            ]),
        };
        let printed_choice = super::choice_macro("rules", &choice, |l| format!("P{l}"));
        assert!(
            printed_choice.contains("hashes &[\n            0x12345678, \n        ],"),
            "{printed_choice}"
        );
        assert!(
            printed_choice.contains(r#"prefixes ["sub", "re"],"#),
            "{printed_choice}"
        );
        assert!(
            printed_choice.contains("sibling (25, 2),"),
            "{printed_choice}"
        );
        assert!(
            printed_choice.contains("simplex (18, 4),"),
            "{printed_choice}"
        );
        assert!(printed_choice.contains("stems &["), "{printed_choice}");
        for st in &stems {
            assert!(
                printed_choice.contains(&format!("{st:#x},")),
                "missing stem {st:#x} in:\n{printed_choice}"
            );
        }
        // Verify the `choice!` macro accepts the exact cue syntax `choice_macro` emits
        // (matching `base` before `hashes` order).
        assert_eq!(
            choice,
            flexion::choice! {
                rules {
                    "" => [0 10, 1 10] regular,
                }
                listed {}
                cues {
                    Relatives 0.5 {
                        "" => [0 10, 1 10],
                    } hashes &[0x1234_5678],
                    Base 0.75 {} base {
                        prefixes ["sub", "re"],
                        sibling (25, 2),
                        simplex (18, 4),
                        stems &stems,
                    },
                }
            }
        );

        let marks = flexion::Marks {
            rules: flexion::Choice {
                side: flexion::Side::Start,
                rules: Cow::Owned(vec![flexion::Rule {
                    ending: "|u".into(),
                    counts: Cow::Owned(vec![('u', 10)]),
                    regular: false,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[(Cow::Borrowed("cuso"), 'ū')]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[Cow::Borrowed("sub"), Cow::Borrowed("re")]),
        };
        let printed_marks = super::marks_file(&marks);
        assert!(printed_marks.contains("starts [char; 1]"));
        assert!(
            printed_marks.contains("pub(crate) static PREFIXED_ROOTS:"),
            "{printed_marks}"
        );
        assert!(
            printed_marks.contains("pub(crate) static PREFIXES: &[Cow<'static, str>]"),
            "{printed_marks}"
        );
    }
}
