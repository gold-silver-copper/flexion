//! Private terminal inspection and an allowlisted, aggregate-only export.
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::{self, BufRead};

fn rows(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn num(v: &Value) -> String {
    if v.is_number() {
        v.to_string()
    } else {
        "—".into()
    }
}

// JSON quoting alone does not escape Unicode bidi controls or C1 escapes.
fn terminal(s: &str) -> String {
    s.chars().fold(String::new(), |mut out, c| {
        if c.is_control() || matches!(c, '\u{061c}' | '\u{200e}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
        out
    })
}

fn at<'a>(value: &'a Value, path: &str) -> &'a Value {
    value.pointer(path).unwrap_or(&Value::Null)
}

fn entries(root: &Value) -> &[Value] {
    rows(at(root, "/detail/entries"))
}

const CAUSES: &[&str] = &[
    "correct",
    "spelling",
    "segmentation",
    "class_eligibility",
    "class_selection",
    "missing_construction",
    "direct_override",
    "parent_propagation",
    "stem_binding",
    "ending_block",
    "transformation",
    "sound_law",
    "accent",
    "pruning",
    "ranking",
    "ambiguity",
    "interaction",
    "overlapping",
    "unresolved",
];

fn known<'a>(value: &Value, names: &'a [&str]) -> Option<&'a str> {
    names
        .iter()
        .copied()
        .find(|&name| value.as_str() == Some(name))
}

fn mode_name(value: &Value) -> Option<&'static str> {
    known(
        value,
        &[
            "headword", "full", "features", "citation", "given1", "given2", "given3",
        ],
    )
}

fn effect(v: &Value) -> String {
    format!(
        "{} fixes, {} breaks, net {}; absent→first {}, first→absent {}",
        num(&v["fixes"]),
        num(&v["breaks"]),
        num(&v["net"]),
        num(&v["absent_to_first"]),
        num(&v["first_to_absent"])
    )
}

fn paired(out: &mut String, label: &str, row: &Value) {
    if row.is_object() {
        let ci = &row["family_bootstrap_95"];
        let _ = writeln!(
            out,
            "- {label}: {}; {} matched targets / {} entries / {} families; family bootstrap 95% interval (first-rate difference) [{}, {}].",
            effect(row),
            num(&row["matched_targets"]),
            num(&row["matched_entries"]),
            num(&row["matched_families"]),
            num(&ci[0]),
            num(&ci[1])
        );
    }
}

/// Deliberately do not serialize any free-text value, private summary, rule
/// label, record, keyed map or per-entry statistic into a shareable report.
pub(super) fn markdown(root: &Value) -> String {
    let mut out = String::from("# Flexion research summary\n\n");
    let s = &root["summary"];
    let d = &root["detail"];
    let language = match text(&s["language"]) {
        name @ ("demo"
        | "invented"
        | "ancient-greek"
        | "bulgarian"
        | "czech"
        | "english"
        | "finnish"
        | "french"
        | "german"
        | "italian"
        | "latin"
        | "old-church-slavonic"
        | "polish"
        | "russian"
        | "sanskrit"
        | "spanish"
        | "turkish"
        | "ukrainian") => name,
        _ => "unspecified language",
    };
    let pos = match text(&s["pos"]) {
        name @ ("noun" | "verb" | "adjective" | "adverb" | "pronoun" | "participle" | "numeral"
        | "proper_noun" | "determiner" | "postposition") => name,
        _ => "unspecified part of speech",
    };
    let _ = writeln!(
        out,
        "{language} / {pos}. Screened families: {}; entries: {}.\n",
        num(&s["test_families"]),
        num(&s["test_entries"])
    );
    out.push_str("## Learning curve and input controls\n\n| Fit % | Input | Teaching families | Targets | First | Top 3 | Any rank | Gaps | Paired fixes | Paired breaks |\n|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    let mut curve_rows = 0;
    for fit in rows(&s["curve"]) {
        for mode in rows(&fit["modes"]) {
            let Some(name) = mode_name(&mode["mode"]) else {
                continue;
            };
            let e = &mode["eligible"];
            let p = at(mode, "/control/paired");
            let _ = writeln!(
                out,
                "| {} | {name} | {} | {} | {} | {} | {} | {} | {} | {} |",
                num(&fit["percent"]),
                num(&fit["teaching_families"]),
                num(&e["targets"]),
                num(&e["first"]),
                num(&e["top3"]),
                num(&e["any_rank"]),
                num(&e["no_answer"]),
                num(&p["fixes"]),
                num(&p["breaks"])
            );
            curve_rows += 1;
        }
    }
    if curve_rows == 0 {
        out.push_str("\nNo learning-curve measurements recorded.\n");
    }
    for fit in rows(&s["curve"]) {
        if fit["unavailable"].is_string() {
            let _ = writeln!(out, "\nFit {}% unavailable.", num(&fit["percent"]));
        }
        for mode in rows(&fit["modes"]) {
            let Some(name) = mode_name(&mode["mode"]) else {
                continue;
            };
            let label = format!("{}% {name}", num(&fit["percent"]));
            let control = mode_name(at(mode, "/control/baseline")).unwrap_or("control");
            paired(
                &mut out,
                &format!("{label} vs {control}"),
                at(mode, "/control/paired"),
            );
            paired(
                &mut out,
                &format!("{label} → full fit (same mode)"),
                &mode["to_full_fit"],
            );
            let sat = &mode["small_fit_absent_to_first"];
            if sat.is_object() {
                let _ = writeln!(
                    out,
                    "- {label} input-control saturation: {} small-fit absent→first; larger baseline first/lower/absent: {}/{}/{}; still newly first in larger candidate: {}.",
                    num(&sat["total"]),
                    num(&sat["larger_baseline_first"]),
                    num(&sat["larger_baseline_lower"]),
                    num(&sat["larger_baseline_absent"]),
                    num(&sat["still_new_first_in_larger_candidate"])
                );
            }
        }
        if fit["percent"] != 100 {
            stage_summary(&mut out, &fit["ablation"]);
        }
    }
    out.push_str("\n## Bounded capture\n\n");
    let _ = writeln!(
        out,
        "Scored entry rows recorded: {}; {} have retained trace nodes. Row counts below cover the recorded roster, not unscored entries or unretained trace events.\n",
        entries(root).len(),
        entries(root)
            .iter()
            .filter(|e| !rows(at(e, "/trace/nodes")).is_empty())
            .count()
    );
    let mut causes = BTreeMap::new();
    let (mut targets, mut replays, mut fixes, mut breaks) = (0, 0, 0u64, 0u64);
    for entry in entries(root) {
        for cell in rows(&entry["cells"]) {
            targets += 1;
            if cell["rank"].as_u64() == Some(0) {
                continue;
            }
            *causes
                .entry(
                    known(&cell["cause"], CAUSES)
                        .filter(|&c| c != "correct")
                        .unwrap_or("unrecognized or missing cause"),
                )
                .or_insert(0) += 1;
        }
        for replay in rows(&entry["replays"]) {
            if rows(&replay["actions"]).is_empty() || replay["usable"] != true {
                continue;
            }
            replays += 1;
            fixes = fixes.saturating_add(replay["fixes"].as_u64().unwrap_or(0));
            breaks = breaks.saturating_add(replay["breaks"].as_u64().unwrap_or(0));
        }
    }
    let _ = writeln!(
        out,
        "Retained targets: {targets}. Usable non-incumbent replay rows: {replays}; {fixes} fixes and {breaks} breaks across rows (overlap; not a gain estimate).\n"
    );
    for (name, count) in causes {
        let _ = writeln!(out, "- {name}: {count}");
    }
    replay_summary(&mut out, &d["totals"]);
    out.push_str("\n## Controlled learning-stage refit\n\n");
    if at(s, "/stage/status") == "complete" {
        stage_summary(&mut out, &s["stage"]);
    } else {
        out.push_str("No controlled full-fit refit recorded.\n");
    }
    let g = &d["genealogy"];
    let _ = writeln!(
        out,
        "\n## Baseline learning evidence\n\nFits completed: {}; omitted genealogy records: {}.\n",
        num(&g["fits_finished"]),
        num(&g["omitted"])
    );
    for stage in [
        "segmentation",
        "phrase",
        "initial_classes",
        "laws",
        "rehome",
        "reassignment",
        "relations",
        "slots",
        "delegation",
        "exceptions",
        "compression",
        "final",
    ] {
        let counts = g["by_stage"].get(stage).unwrap_or(&Value::Null);
        if counts.is_object() {
            let _ = writeln!(
                out,
                "- {stage}: {} records, {} omitted",
                num(&counts["recorded"]),
                num(&counts["omitted"])
            );
        }
    }
    if let Some(fit) = rows(&s["curve"])
        .iter()
        .find(|f| f["percent"].as_u64() == Some(100))
    {
        let stats = &fit["stats"];
        let _ = writeln!(
            out,
            "\nFull-fit inventory: {} paradigms, {} listed stems, {} irregular forms (counts, not compressed size).",
            num(&stats["paradigms"]),
            num(&stats["listed_stems"]),
            num(&stats["irregular_forms"])
        );
        if let Some(mode) = rows(&fit["modes"]).iter().find(|m| m["mode"] == "headword") {
            let bins = rows(at(mode, "/eligible/calibration_bins"));
            if !bins.is_empty() {
                out.push_str("\nHeadword calibration by probability decile (targets / first correct / sum of probabilities):\n\n");
                for (i, b) in bins.iter().take(10).enumerate() {
                    let _ = writeln!(
                        out,
                        "- {i}: {} / {} / {}",
                        num(&b[0]),
                        num(&b[1]),
                        num(&b[2])
                    );
                }
            }
        }
    }
    productivity_summary(&mut out, &d["productivity"]);
    out.push('\n');
    out.push_str("## Directional predictability\n\n| Source cell(s) | Target | Excluded-family complete | Exact | Gain (bits, held out) |\n|---|---:|---:|---:|---:|\n");
    for row in rows(at(d, "/entropy/directions")) {
        let source = rows(&row["source"])
            .iter()
            .map(num)
            .collect::<Vec<_>>()
            .join(" + ");
        let m = &row["metrics"];
        let _ = writeln!(
            out,
            "| {source} | {} | {} | {} | {} |",
            num(&row["target"]),
            num(&m["test_complete"]),
            num(&m["test_exact"]),
            num(at(m, "/test_information_gain_bits/mean"))
        );
    }
    if rows(at(d, "/entropy/directions")).is_empty() {
        out.push_str("\nNo directional estimates recorded.\n");
    }
    recommendations(&mut out, &d["recommendations"]);
    out
}

fn stage_summary(out: &mut String, stage: &Value) {
    if stage["status"] != "complete" {
        return;
    }
    let _ = writeln!(
        out,
        "\n{}% teaching fit: delegations blocked by research arm: {}. This is a refit, not a frozen-grammar edit.",
        num(&stage["teaching_percent"]),
        num(&stage["substitutions_prevented"])
    );
    for row in rows(&stage["modes"]) {
        if let Some(mode) = mode_name(&row["mode"]) {
            paired(out, mode, &row["paired"]);
            let gains = &row["small_fit_first_gains"];
            if gains.is_object() {
                let _ = writeln!(
                    out,
                    "- {mode}: {} smaller-fit fixes, {} absorbed by the larger baseline, {} still newly first.",
                    num(&gains["total"]),
                    num(&gains["larger_baseline_first"]),
                    num(&gains["still_new_first_in_larger_candidate"])
                );
            }
        }
    }
    let c = &stage["compression"];
    let _ = writeln!(
        out,
        "\nGenerated part source bytes (not compiled size): baseline {}, ablation {}, difference {}.",
        num(&c["baseline_bytes"]),
        num(&c["ablation_bytes"]),
        num(&c["ablation_minus_baseline_bytes"])
    );
}

fn replay_summary(out: &mut String, totals: &Value) {
    out.push_str("\n## Replay accounting\n\n");
    if !totals.is_object() {
        out.push_str("No aggregate replay accounting recorded.\n");
        return;
    }
    let _ = writeln!(
        out,
        "Scored targets: {}. First / lower / absent with answers / gap: {} / {} / {} / {}.",
        num(&totals["cells"]),
        num(at(totals, "/states/first")),
        num(at(totals, "/states/lower")),
        num(at(totals, "/states/absent")),
        num(at(totals, "/states/gap"))
    );
    for (key, label) in [
        (
            "per_cell_hindsight",
            "Per-cell hindsight (may choose conflicting edits)",
        ),
        (
            "coherent_per_typed_word_hindsight",
            "Coherent per-typed-word hindsight (one action set or abstain)",
        ),
        (
            "observable_on_excluded_families",
            "Observable headword-only policy on excluded families",
        ),
        (
            "overconfidence_control",
            "Negative control: trust increased mass after removing competitors",
        ),
    ] {
        if totals[key].is_object() {
            let _ = writeln!(out, "- {label}: {}.", effect(&totals[key]));
        }
    }
    let search = &totals["searched"];
    let _ = writeln!(
        out,
        "\nBounded search: {} runs including identity, {} usable ({} equivalent), {} pairs, {} pair-only firsts; {} suggestion events, {} analysis nodes and {} nonidentity traces omitted. Oracles excluded; not a global ceiling.",
        num(&search["runs_including_identity"]),
        num(&search["usable"]),
        num(&search["equivalent_usable_runs"]),
        num(&search["pair_runs"]),
        num(&search["first_only_with_pair_cells"]),
        num(&search["runtime_omitted_suggestion_events"]),
        num(&search["analysis_nodes_dropped"]),
        num(&search["nonidentity_traces_omitted"])
    );
    for (key, label) in [
        ("exclusive_causes", "Exclusive diagnoses"),
        (
            "nonexclusive_action_involvement",
            "Nonexclusive action involvement (overlaps)",
        ),
    ] {
        if totals[key].is_object() {
            let _ = writeln!(
                out,
                "\n{label} (cells / entries / families / observed entry-parent pairs):"
            );
            for name in CAUSES {
                let c = totals
                    .get(key)
                    .and_then(|v| v.get(name))
                    .unwrap_or(&Value::Null);
                if c.is_object() {
                    let _ = writeln!(
                        out,
                        "- {name}: {} / {} / {} / {}",
                        num(&c["cells"]),
                        num(&c["entries"]),
                        num(&c["families"]),
                        num(&c["observed_entry_parent_pairs"])
                    );
                }
            }
        }
    }
}

fn productivity_summary(out: &mut String, report: &Value) {
    out.push_str("\n## Construction productivity\n\n");
    if !report.is_object() {
        out.push_str("No productivity audit recorded.\n");
        return;
    }
    let _ = writeln!(
        out,
        "{} constructions reported, {} omitted by the rule budget. Applicability means a sampled attested cell with a uniquely attributable first candidate, not every opportunity. Family and possible-relative counts are not proof of historical independence.\n",
        rows(&report["rules"]).len(),
        num(&report["omitted_rules"])
    );
    for cohort in ["teaching", "excluded"] {
        let c = &report[cohort];
        let _ = writeln!(
            out,
            "- {cohort}: {} / {} sampled words; {} uniquely joined / {} eligible cells ({} cells omitted); {} unresolved, {} listed firsts, {} gaps; {} dropped trace nodes.",
            num(&c["sampled_words"]),
            num(&c["roster_words"]),
            num(&c["joined"]),
            num(&c["eligible_cells_in_sample"]),
            num(&c["omitted_cells"]),
            num(&c["unresolved"]),
            num(&c["listed_first"]),
            num(&c["gaps"]),
            num(&c["dropped_trace_nodes"])
        );
    }
    // Sum rule-use counts only: the same word can occur under multiple rules.
    let rules = rows(&report["rules"]);
    if !rules.is_empty() {
        for cohort in ["teaching", "excluded"] {
            let sum = |key: &str| {
                rules
                    .iter()
                    .try_fold(0u64, |n, r| {
                        n.checked_add(r.get("counts")?.get(cohort)?.get(key)?.as_u64()?)
                    })
                    .map_or("—".into(), |n| n.to_string())
            };
            let _ = writeln!(
                out,
                "- {cohort} uses of reported rules: {} supported / {} applicable, {} contradicted, {} compound, {} with plausible relatives (not distinct words).",
                sum("supported"),
                sum("applicable"),
                sum("contradicted"),
                sum("compounds_applicable"),
                sum("with_plausible_relatives")
            );
        }
    }
}

fn recommendations(out: &mut String, report: &Value) {
    out.push_str("\n## Next experiment\n\n");
    let mut found = false;
    for row in rows(report) {
        let Some(kind) = known(&row["intervene_on"], CAUSES) else {
            continue;
        };
        if !row["best_single_per_entry_hindsight"].is_object() {
            continue;
        }
        found = true;
        let _ = writeln!(
            out,
            "- {kind}: {}; {} usable single trials; priority ({}, {}, {}, {}, {}) = screen families with a fix, hindsight net, supporting families with a complete analysis trace, negative worst breaks, negative trials.",
            effect(&row["best_single_per_entry_hindsight"]),
            num(&row["usable_single_trials"]),
            num(at(row, "/priority/0")),
            num(at(row, "/priority/1")),
            num(at(row, "/priority/2")),
            num(at(row, "/priority/3")),
            num(at(row, "/priority/4"))
        );
    }
    if found {
        out.push_str("\nThese are bounded, gold-selected opportunities with abstention, not estimated policy gains. Trial counts measure search effort, not deployment cost. A caller may lack the signal to choose the edit. Falsifier: freeze a headword-only trigger on separate teaching data, then reject it if a fixed full-paradigm test on new excluded families has a family-resampled net interval that does not clear zero or gains concentrate in one family.\n");
    } else {
        out.push_str("Insufficient recorded opportunity evidence to rank experiments.\n");
    }
}

fn entry_map(root: &Value) -> Result<BTreeMap<u64, &Value>, String> {
    let mut map = BTreeMap::new();
    for entry in entries(root) {
        let id = entry["id"].as_u64().ok_or("missing entry ID")?;
        if map.insert(id, entry).is_some() {
            return Err("duplicate entry ID".into());
        }
    }
    Ok(map)
}

fn cell_map(entry: &Value) -> Result<BTreeMap<u64, &Value>, String> {
    let cells = entry["cells"].as_array().ok_or("missing cell roster")?;
    let mut map = BTreeMap::new();
    for cell in cells {
        let id = cell["cell"].as_u64().ok_or("missing cell ID")?;
        if !cell["gold"].is_array() || !cell.get("rank").is_some_and(|r| r.is_null() || r.is_u64())
        {
            return Err("missing gold or invalid rank".into());
        }
        if map.insert(id, cell).is_some() {
            return Err("duplicate cell ID".into());
        }
    }
    Ok(map)
}

fn query(trace: &Value) -> Option<&Value> {
    rows(&trace["nodes"]).iter().find(|n| n["kind"] == "query")
}

fn evidence(trace: &Value) -> Option<[&Value; 5]> {
    let q = query(trace)?;
    Some([
        q.get("lemma")?,
        q.get("cells")?,
        q.get("full")?,
        q.get("clues")?,
        q.get("inherent")?,
    ])
}

struct Captured<'a> {
    // Outer target is inherited through a followed parent build. None is shared.
    events: Vec<(Option<u64>, &'a Value)>,
    complete: bool,
    schema: Option<u64>,
    nodes: BTreeMap<u64, &'a Value>,
    children: BTreeMap<u64, Vec<&'a Value>>,
}

impl<'a> Captured<'a> {
    fn new(trace: &'a Value) -> Self {
        let mut events = Vec::new();
        let mut scopes = BTreeMap::new();
        let mut nodes = BTreeMap::new();
        let mut children: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut valid = true;
        let top = query(trace).and_then(|n| n["id"].as_u64());
        // A second query may be a projection retry. Do not claim a complete
        // ordered inventory from the first query if its scope was superseded.
        let mut queries = 0;
        for node in rows(&trace["nodes"]) {
            let Some(id) = node["id"].as_u64() else {
                valid = false;
                continue;
            };
            let kind = text(&node["kind"]);
            if kind == "query" {
                queries += 1;
            }
            let parent = node["parent"]
                .as_u64()
                .and_then(|p| scopes.get(&p))
                .copied();
            if node["parent"].is_u64() && parent.is_none() {
                valid = false;
            }
            nodes.insert(id, node);
            let (active, outer) = if kind == "query" {
                (Some(id) == top, None)
            } else {
                parent.unwrap_or((false, None))
            };
            let outer = outer.or_else(|| {
                matches!(
                    kind,
                    "build" | "ranked" | "gap" | "surface" | "reuse" | "cycle"
                )
                .then(|| node["cell"].as_u64())
                .flatten()
            });
            if scopes.insert(id, (active, outer)).is_some() {
                valid = false;
            }
            if active && kind != "query" {
                events.push((outer, node));
                if let Some(parent) = node["parent"].as_u64() {
                    children.entry(parent).or_default().push(node);
                }
            }
        }
        Self {
            events,
            complete: valid && queries == 1 && trace["dropped"].as_u64() == Some(0),
            schema: trace["schema"].as_u64(),
            nodes,
            children,
        }
    }

    fn cell(&self, cell: u64) -> impl Iterator<Item = &Value> {
        self.events.iter().filter_map(move |&(target, node)| {
            (target.is_none() || target == Some(cell)).then_some(node)
        })
    }

    fn inventory(&self, cell: u64) -> Option<Vec<&Value>> {
        if !self.complete {
            return None;
        }
        let mut out = Vec::new();
        let mut gap = false;
        for (_, n) in &self.events {
            if n["cell"].as_u64() != Some(cell) {
                continue;
            }
            match text(&n["kind"]) {
                "gap" => {
                    if gap || !out.is_empty() {
                        return None;
                    }
                    gap = true;
                }
                "ranked" => {
                    if gap
                        || n["rank"].as_u64() != Some(out.len() as u64)
                        || !at(n, "/candidate/form").is_string()
                    {
                        return None;
                    }
                    out.push(&n["candidate"]);
                }
                _ => {}
            }
        }
        (gap || !out.is_empty()).then_some(out)
    }
}

fn scope_step(n: &Value) -> Value {
    serde_json::json!([n["kind"], n.get("cell"), n.get("from")])
}

impl Captured<'_> {
    // Inline memoized Build shorthand at the *use*, not at the original build
    // site. The logical scope path must be identical to a cold evaluation.
    fn decisions(&self, cell: u64) -> Option<Vec<Value>> {
        const EXPANDED_LIMIT: usize = 16_384;
        const DEPTH_LIMIT: usize = 128;
        if !self.complete {
            return None;
        }
        let mut out = Vec::new();
        let mut budget = EXPANDED_LIMIT;
        for n in self.cell(cell) {
            let mut path = Vec::new();
            let mut parent = n["parent"].as_u64();
            while let Some(p) = parent.and_then(|id| self.nodes.get(&id)) {
                if p["kind"] == "query" {
                    break;
                }
                if path.len() >= DEPTH_LIMIT {
                    return None;
                }
                path.push(scope_step(p));
                parent = p["parent"].as_u64();
            }
            path.reverse();
            // Only expand children of referenced builds. Ordinary child nodes
            // are already supplied by cell() in capture order.
            let mut stack = vec![(n, path, false)];
            while let Some((mut n, mut path, mut expand)) = stack.pop() {
                budget = budget.checked_sub(1)?;
                if path.len() > DEPTH_LIMIT {
                    return None;
                }
                if n["kind"] == "reuse" {
                    let target = n["target"].as_u64()?;
                    if target >= n["id"].as_u64()? {
                        return None;
                    }
                    let build = *self.nodes.get(&target)?;
                    if build["kind"] != "build" || build["cell"] != n["cell"] {
                        return None;
                    }
                    n = build;
                    expand = true;
                }
                if expand && let Some(children) = self.children.get(&n["id"].as_u64()?) {
                    if stack.len() + children.len() > budget {
                        return None;
                    }
                    let mut child_path = path.clone();
                    child_path.push(scope_step(n));
                    stack.extend(
                        children
                            .iter()
                            .rev()
                            .map(|&c| (c, child_path.clone(), true)),
                    );
                }
                if matches!(text(&n["kind"]), "ranked" | "gap") {
                    continue;
                }
                let mut object = n.as_object()?.clone();
                for key in ["id", "parent", "class", "change"] {
                    object.remove(key);
                }
                if n["kind"] == "reading" {
                    object.remove("name");
                }
                if !path.is_empty() {
                    path.reverse();
                    object.insert("scope_path".into(), Value::Array(path));
                }
                out.push(Value::Object(object));
            }
        }
        Some(out)
    }
}

fn divergence(a: &[Value], b: &[Value]) -> Option<(Value, Value)> {
    (0..a.len().max(b.len())).find_map(|i| {
        let x = a.get(i);
        let y = b.get(i);
        (x != y).then(|| {
            (
                x.cloned().unwrap_or(Value::Null),
                y.cloned().unwrap_or(Value::Null),
            )
        })
    })
}

fn output_change(a: Option<Vec<&Value>>, b: Option<Vec<&Value>>) -> &'static str {
    let (Some(a), Some(b)) = (a, b) else {
        return "inventory unavailable";
    };
    let key = |v: &&Value| text(&v["form"]).to_owned();
    let ax: Vec<_> = a.iter().map(key).collect();
    let bx: Vec<_> = b.iter().map(key).collect();
    if ax != bx {
        return if ax.iter().collect::<BTreeSet<_>>() == bx.iter().collect::<BTreeSet<_>>() {
            "ranking"
        } else {
            "candidate inventory"
        };
    }
    if a == b {
        return "no recorded output change";
    }
    for (field, label) in [
        ("variants", "variants"),
        ("status", "listing/status"),
        ("listed_stem", "listing/status"),
        ("probability", "calibration/score"),
    ] {
        if a.iter().zip(&b).any(|(x, y)| x[field] != y[field]) {
            return label;
        }
    }
    "candidate metadata"
}

#[derive(Default)]
struct Changes {
    targets: usize,
    fixes: usize,
    breaks: usize,
    absent_first: usize,
    first_absent: usize,
    family: BTreeMap<u64, (usize, usize)>,
    replay_matches: usize,
    output: BTreeMap<&'static str, usize>,
}

impl Changes {
    fn add(&mut self, family: u64, a: &Value, b: &Value) {
        let a = a.as_u64();
        let b = b.as_u64();
        let fix = usize::from(a != Some(0) && b == Some(0));
        let loss = usize::from(a == Some(0) && b != Some(0));
        self.targets += 1;
        self.fixes += fix;
        self.breaks += loss;
        self.absent_first += usize::from(a.is_none() && b == Some(0));
        self.first_absent += usize::from(a == Some(0) && b.is_none());
        let counts = self.family.entry(family).or_default();
        counts.0 += fix;
        counts.1 += loss;
    }

    fn describe(&self) -> String {
        let mut gains: Vec<_> = self
            .family
            .values()
            .map(|&(f, b)| f.saturating_sub(b))
            .collect();
        gains.sort_unstable_by(|a, b| b.cmp(a));
        format!(
            "{} targets, {} families; fixes {}, breaks {}, net {:+}; absent→first {}, first→absent {}; largest/top-five family net gains {}/{}",
            self.targets,
            self.family.len(),
            self.fixes,
            self.breaks,
            self.fixes as i128 - self.breaks as i128,
            self.absent_first,
            self.first_absent,
            gains.first().copied().unwrap_or(0),
            gains.iter().take(5).sum::<usize>()
        )
    }
}

/// Productivity's test_row is the position in the producer's test roster;
/// replay's entry.id is that same ordinal. Only join uses after why has
/// checked the two entry and cell rosters, including labels and scope.
type RuleUses<'a> = BTreeMap<(u64, u64), (u64, &'a Value)>;

fn rule_uses(root: &Value) -> Option<RuleUses<'_>> {
    let report = at(root, "/detail/productivity");
    let mut uses = BTreeMap::new();
    let entries = entry_map(root).ok()?;
    for rule in report["rules"].as_array()? {
        let identity = &rule["identity"];
        let cell = identity["cell"].as_u64()?;
        identity["lemma_pattern"].as_str()?;
        identity["inherent"].as_array()?;
        match text(at(identity, "/build/kind")) {
            "direct" => {
                at(identity, "/build/recipe").as_str()?;
            }
            "relation" => {
                at(identity, "/build/from").as_u64()?;
                at(identity, "/build/sources").as_array()?;
                at(identity, "/build/changes").as_array()?;
            }
            _ => return None,
        }
        let classes = rule["fit_local_classes"].as_array()?;
        for hit in rule["excluded_uses"].as_array()? {
            let row = hit["test_row"].as_u64()?;
            let class = hit["class"].as_u64()?;
            let entry = entries.get(&row)?;
            if scope(entry) != "headword" || !classes.iter().any(|v| v.as_u64() == Some(class)) {
                return None;
            }
            let scored = rows(&entry["cells"])
                .iter()
                .find(|c| c["cell"].as_u64() == Some(cell))?;
            if hit["strict_first"].as_bool()? != (scored["rank"].as_u64() == Some(0))
                || uses.insert((row, cell), (class, identity)).is_some()
            {
                return None;
            }
        }
    }
    Some(uses)
}

fn alignment(out: &mut String, a: &Value, b: &Value) {
    out.push_str(
        "\nRule genealogy alignment (sampled first-candidate uses, not fit-wide ancestry):\n",
    );
    let Some((a, b)) = rule_uses(a).zip(rule_uses(b)) else {
        out.push_str("  unknown: compatible productivity evidence unavailable.\n");
        return;
    };
    let mut edges = BTreeMap::<(u64, u64), (usize, usize)>::new();
    let (mut left, mut right) = (
        BTreeMap::<_, BTreeSet<_>>::new(),
        BTreeMap::<_, BTreeSet<_>>::new(),
    );
    for (question, &(x, old)) in &a {
        let Some(&(y, new)) = b.get(question) else {
            continue;
        };
        let counts = edges.entry((x, y)).or_default();
        counts.0 += 1;
        counts.1 += usize::from(old == new);
        left.entry(x).or_default().insert(y);
        right.entry(y).or_default().insert(x);
    }
    let matched = edges.values().map(|n| n.0).sum::<usize>();
    let _ = writeln!(
        out,
        "  {matched} matched uses ({} exact construction identities); unknown/unmatched uses: {} before, {} after. Missing joins are not evidence of deletion or novelty.",
        edges.values().map(|n| n.1).sum::<usize>(),
        a.len() - matched,
        b.len() - matched
    );
    if matched == 0 {
        out.push_str("  unknown: no jointly attributable uses.\n");
        return;
    }
    let mut seen = BTreeSet::new();
    let mut groups = Vec::new();
    for &x in left.keys() {
        if seen.contains(&x) {
            continue;
        }
        let mut before = BTreeSet::new();
        let mut after = BTreeSet::new();
        let mut pending = vec![x];
        while let Some(x) = pending.pop() {
            if !before.insert(x) {
                continue;
            }
            seen.insert(x);
            for &y in left.get(&x).into_iter().flatten() {
                if after.insert(y) {
                    pending.extend(right.get(&y).into_iter().flatten().copied());
                }
            }
        }
        let (uses, exact) = before
            .iter()
            .flat_map(|x| {
                left.get(x)
                    .into_iter()
                    .flatten()
                    .filter_map(|y| edges.get(&(*x, *y)))
            })
            .fold((0, 0), |(n, m), &(u, e)| (n + u, m + e));
        let label = match (before.len(), after.len()) {
            (1, 1) if uses != exact => "changed construction",
            (1, 1) if before != after => "reordered/renumbered",
            (1, 1) => "same observed construction",
            (1, _) => "split",
            (_, 1) => "merged",
            _ => "mixed split/merge",
        };
        groups.push((before, after, uses, exact, label));
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.2));
    let _ = writeln!(
        out,
        "  Showing {} of {} sampled class groups (local IDs; split/merge describes observed use redistribution).",
        groups.len().min(20),
        groups.len()
    );
    for (left, right, uses, exact, label) in groups.into_iter().take(20) {
        let _ = writeln!(
            out,
            "  {label}: {left:?} → {right:?}; {exact}/{uses} exact construction matches."
        );
    }
}

/// Compare only the captured roster. Build/grammar may differ intentionally;
/// stale checksums and full-roster fingerprint validation belong to the caller.
pub(super) fn why(a: &Value, b: &Value) -> Result<String, String> {
    let sa = &a["summary"];
    let sb = &b["summary"];
    for field in [
        "language",
        "pos",
        "scope",
        "question_fingerprint",
        "input_fingerprint",
        "test_tenth",
        "test_entries",
        "test_families",
    ] {
        if sa.get(field) != sb.get(field) {
            return Err(format!("incompatible {field}"));
        }
    }
    if a["schema"] != b["schema"] {
        return Err("incompatible schemas".into());
    }
    for field in [
        "question_fingerprint",
        "input_fingerprint",
        "roster_fingerprint",
    ] {
        if a.get(field) != b.get(field) {
            return Err(format!("incompatible {field}"));
        }
    }
    let left = entry_map(a)?;
    let right = entry_map(b)?;
    if left.keys().ne(right.keys()) {
        return Err("incompatible captured entry rosters".into());
    }
    let mut total = Changes::default();
    let mut groups = BTreeMap::<String, Changes>::new();
    let mut unavailable = 0;
    let mut unchanged = 0;
    let mut examples = Vec::new();
    for (id, x) in left {
        let y = right.get(&id).ok_or("missing matched entry")?;
        let family = x["family"].as_u64().ok_or("missing family ID")?;
        let (tx, ty) = (&x["trace"], &y["trace"]);
        if x["family"] != y["family"]
            || !x["lemma"].is_string()
            || x["lemma"] != y["lemma"]
            || x.get("scope") != y.get("scope")
            || x.get("focus") != y.get("focus")
            || evidence(tx).zip(evidence(ty)).is_some_and(|(x, y)| x != y)
        {
            return Err(format!(
                "incompatible entry {id} identity or query evidence"
            ));
        }
        let (cx, cy) = (Captured::new(tx), Captured::new(ty));
        if cx.schema.zip(cy.schema).is_some_and(|(x, y)| x != y) {
            return Err(format!("incompatible entry {id} trace schema"));
        }
        let (cells, other) = (cell_map(x)?, cell_map(y)?);
        if cells.keys().ne(other.keys()) {
            return Err(format!("incompatible cell rosters at entry {id}"));
        }
        let replays: Vec<_> = rows(&x["replays"])
            .iter()
            .filter_map(|r| {
                let t = &r["trace"];
                let c = Captured::new(t);
                (c.complete
                    && c.schema == cy.schema
                    && evidence(t).is_some()
                    && evidence(t) == evidence(ty)
                    && t["oracle"].is_null()
                    && t["rejected_inventory"] == false
                    && !rows(&r["actions"]).is_empty()
                    && rows(&t["attempts"]).len() == rows(&r["actions"]).len()
                    && rows(&t["attempts"])
                        .iter()
                        .all(|a| a["applied"].as_u64() == Some(1) && a["incompatible"].is_null()))
                .then_some(c)
            })
            .collect();
        for (cell, ac) in cells {
            let bc = other.get(&cell).ok_or("missing matched cell")?;
            if ac["gold"] != bc["gold"] {
                return Err(format!("incompatible labels at entry {id}, cell {cell}"));
            }
            total.add(family, &ac["rank"], &bc["rank"]);
            let out = if let (Some(a), Some(b)) = (
                ac.get("inventory").and_then(Value::as_array),
                bc.get("inventory").and_then(Value::as_array),
            ) {
                output_change(Some(a.iter().collect()), Some(b.iter().collect()))
            } else {
                output_change(cx.inventory(cell), cy.inventory(cell))
            };
            let decisions = evidence(tx)
                .filter(|_| x["focus"].as_u64().is_none_or(|f| f == cell))
                .zip(evidence(ty))
                .and_then(|_| cx.decisions(cell).zip(cy.decisions(cell)));
            let comparable = decisions.is_some();
            let diff = decisions.as_ref().and_then(|(a, b)| divergence(a, b));
            if !comparable || out == "inventory unavailable" {
                unavailable += 1;
            }
            if comparable
                && diff.is_none()
                && out == "no recorded output change"
                && ac["rank"] == bc["rank"]
                && ac["cause"] == bc["cause"]
            {
                unchanged += 1;
                continue;
            }
            let key = diff.as_ref().map_or_else(
                || {
                    if comparable {
                        "no recorded upstream divergence".into()
                    } else {
                        "upstream evidence unavailable".into()
                    }
                },
                |(x, y)| {
                    // Group equal upstream observations across downstream cells.
                    format!("{x} → {y}")
                },
            );
            let group = groups.entry(key).or_default();
            group.add(family, &ac["rank"], &bc["rank"]);
            *group.output.entry(out).or_default() += 1;
            if diff.is_some()
                && cy.inventory(cell).is_some()
                && replays.iter().any(|r| {
                    r.inventory(cell) == cy.inventory(cell)
                        && r.decisions(cell)
                            .zip(decisions.as_ref().map(|(_, b)| b))
                            .is_some_and(|(a, b)| &a == b)
                })
            {
                group.replay_matches += 1;
            }
            if examples.len() < 8 && (ac["rank"] != bc["rank"] || out != "inventory unavailable") {
                examples.push(format!(
                    "  entry {id} cell {cell}: rank {} → {}; {out}",
                    num(&ac["rank"]),
                    num(&bc["rank"])
                ));
            }
        }
    }
    let mut out = format!(
        "PRIVATE — captured roster only (zero-based gold rank; — means absent).\n{}\n{} unchanged in recorded evidence; {} with incomplete evidence or unavailable ordered output.\nLocal rule offsets ignored; groups are observed event differences, not stable rule identities or proof of causation.\n",
        total.describe(),
        unchanged,
        unavailable
    );
    alignment(&mut out, a, b);
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by_key(|(_, g)| std::cmp::Reverse((g.fixes + g.breaks, g.targets)));
    let _ = writeln!(
        out,
        "Showing {} of {} divergence groups.",
        groups.len().min(20),
        groups.len()
    );
    for (key, g) in groups.into_iter().take(20) {
        let _ = writeln!(
            out,
            "\n{}\n  {}\n  output: {:?}; matched by a recorded replay: {} (0 is not evidence against untested actions)",
            terminal(&key),
            g.describe(),
            g.output,
            g.replay_matches
        );
    }
    for example in examples {
        let _ = writeln!(out, "{example}");
    }
    Ok(out)
}

const HELP: &str = "Commands: summary | curve | entropy [target] | productivity | list [cause=… cell=N block=N scope=… language=… pos=…] | entry ID | cell N [REPLAY] | replay N | node N [REPLAY] | rules CLASS CELL | j/k (next/previous page) | q";
const PAGE: usize = 18;

fn dump(v: &Value) -> String {
    if v.is_null() {
        "Not recorded.".into()
    } else {
        serde_json::to_string_pretty(v).unwrap_or_default()
    }
}

fn scope(entry: &Value) -> &str {
    if let Some(s) = entry["scope"].as_str() {
        return s;
    }
    let Some(q) = query(&entry["trace"]) else {
        return "unknown";
    };
    if !rows(&q["clues"]).is_empty() {
        "given"
    } else if q["full"] == true {
        "full"
    } else if !rows(&q["inherent"]).is_empty() {
        "features"
    } else {
        "headword"
    }
}

fn list(root: &Value, filters: &[&str]) -> String {
    let mut rules = Vec::new();
    for f in filters {
        let Some((key, value)) = f.split_once('=') else {
            return "Use key=value filters.".into();
        };
        if !matches!(
            key,
            "cause" | "cell" | "block" | "scope" | "language" | "pos"
        ) {
            return "Unknown filter.".into();
        }
        rules.push((key, value));
    }
    let mut out = String::new();
    let (mut total, mut shown_entries, mut shown_cells) = (0, 0, 0);
    for entry in entries(root) {
        let detail = rows(&entry["cells"]);
        let mut matches = 0;
        for cell in detail {
            if rules.iter().all(|&(k, wanted)| match k {
                "language" | "pos" => {
                    root["summary"]
                        .get(k)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        == wanted
                }
                "scope" => scope(entry) == wanted,
                "cause" => text(&cell["cause"]) == wanted,
                "cell" => wanted.parse().ok() == cell["cell"].as_u64() && cell["cell"].is_u64(),
                "block" => (cell.get("block").or_else(|| entry.get("block"))).is_some_and(|b| {
                    b.as_str() == Some(wanted) || b.is_number() && num(b) == wanted
                }),
                _ => false,
            }) {
                matches += 1;
            }
        }
        total += detail.len();
        if matches != 0 || detail.is_empty() && rules.is_empty() {
            shown_entries += 1;
            shown_cells += matches;
            let _ = writeln!(
                out,
                "entry {} family {} {} [{}]: {matches}/{} captured cells match",
                num(&entry["id"]),
                num(&entry["family"]),
                terminal(text(&entry["lemma"])),
                terminal(scope(entry)),
                detail.len()
            );
        }
    }
    if out.is_empty() {
        out.push_str("No retained matches. Block filters require captured block metadata; use cell=N for the cell index.");
    }
    format!(
        "Matched {shown_cells}/{total} scored cells in {shown_entries}/{} recorded entry rows.\n{out}",
        entries(root).len()
    )
}

fn trace_limits(t: &Value) -> String {
    if !t["nodes"].is_array() {
        return "Trace not retained.".into();
    }
    format!(
        "{} retained nodes; {} nodes dropped; {} action suggestions omitted. Missing nodes are not proof an event did not occur.",
        rows(&t["nodes"]).len(),
        num(&t["dropped"]),
        num(&t["omitted_suggestions"])
    )
}

fn trace_for(entry: &Value, replay: Option<usize>) -> &Value {
    replay.map_or(&entry["trace"], |i| {
        rows(&entry["replays"])
            .get(i)
            .map_or(&Value::Null, |r| &r["trace"])
    })
}

fn replay_label(r: &Value) -> String {
    if r.get("usable") == Some(&Value::Bool(false)) {
        return format!(
            "Unusable replay, excluded from attribution: {}",
            r["attempts"]
        );
    }
    format!(
        "{} fixes, {} breaks; actions {}",
        num(&r["fixes"]),
        num(&r["breaks"]),
        r["actions"]
    )
}

fn cell_view(entry: &Value, cell: u64, replay: Option<usize>) -> String {
    let Some(labels) = rows(&entry["cells"])
        .iter()
        .find(|c| c["cell"].as_u64() == Some(cell))
    else {
        return "No scored row retained for that cell. Use node N to follow an unscored parent."
            .into();
    };
    let t = &entry["trace"];
    let original = Captured::new(t);
    let mut out = format!(
        "Observed dictionary labels: {}; gold rank (zero-based): {}; diagnosis: {} ({})\nScope: {}; recorded caller evidence: {}\nIncumbent: {}\nRecorded diagnosis links: {}\nUse node ID [replay index] for parent and genealogy links.\n",
        labels["gold"],
        num(&labels["rank"]),
        terminal(text(&labels["cause"])),
        terminal(text(at(labels, "/evidence/basis"))),
        terminal(scope(entry)),
        query(t).map_or_else(|| "not recorded".into(), Value::to_string),
        trace_limits(t),
        labels["evidence"]
    );
    if let Some(inventory) = labels.get("inventory") {
        let _ = writeln!(out, "Ordered incumbent candidates: {inventory}");
    }
    if let Some(focus) = entry["focus"].as_u64()
        && focus != cell
    {
        let _ = writeln!(
            out,
            "Decision capture focused on cell {focus}; rerun with --cell {cell} for this decision."
        );
        return out;
    }
    if let Some(r) = replay {
        let rival = trace_for(entry, Some(r));
        let capture = Captured::new(rival);
        let _ = writeln!(
            out,
            "Hindsight replay {r}: {}",
            rows(&entry["replays"])
                .get(r)
                .map_or_else(|| "not retained".into(), replay_label)
        );
        let _ = writeln!(out, "Replay: {}", trace_limits(rival));
        let label = |x: Option<&Value>| x.map_or_else(|| "—".into(), Value::to_string);
        let mut a = original.cell(cell);
        let mut b = capture.cell(cell);
        let _ = writeln!(
            out,
            "INCUMBENT | HINDSIGHT (capture order, not rule alignment)"
        );
        loop {
            let (x, y) = (a.next(), b.next());
            if x.is_none() && y.is_none() {
                break;
            }
            let _ = writeln!(out, "{} | {}", label(x), label(y));
        }
    } else {
        for node in original.cell(cell) {
            let _ = writeln!(out, "{node}");
        }
    }
    out
}

fn node_view(trace: &Value, id: u64) -> String {
    let nodes = rows(&trace["nodes"]);
    let Some(n) = nodes.iter().find(|n| n["id"].as_u64() == Some(id)) else {
        return "Node not retained.".into();
    };
    let mut out = format!(
        "{n}\nScope parent: {}; memoized parent target: {}. Follow with node ID (same replay, if selected).\n",
        num(&n["parent"]),
        num(&n["target"])
    );
    let cap = Captured::new(trace);
    let (mut current, mut class, mut cell) = (Some(n), None, None);
    for _ in 0..nodes.len() {
        let Some(node) = current else {
            break;
        };
        cell = cell.or_else(|| node["cell"].as_u64());
        if node["kind"] == "reading" {
            class = node["class"].as_u64();
            break;
        }
        current = node["parent"]
            .as_u64()
            .and_then(|p| cap.nodes.get(&p).copied());
    }
    if let (Some(class), Some(cell)) = (class, cell) {
        let _ = writeln!(
            out,
            "Local class/cell genealogy: rules {class} {cell} (incumbent fit only)."
        );
    }
    for follower in nodes.iter().filter(|n| n["parent"].as_u64() == Some(id)) {
        let _ = writeln!(out, "  {follower}");
    }
    out
}

fn rules(root: &Value, class: u64, cell: u64) -> String {
    let mut out = String::from(
        "Possible local bindings only; verify fit and stage before assigning a record to a rule.\n",
    );
    let report = at(root, "/detail/genealogy");
    let _ = writeln!(out, "Omitted genealogy rows: {}", num(&report["omitted"]));
    for record in rows(&report["records"]) {
        let d = &record["decision"];
        let same_cell = d["cell"].as_u64() == Some(cell);
        let exact = d["paradigm"].as_u64() == Some(class) && (same_cell || d["kind"] == "paradigm");
        let context = same_cell
            && matches!(
                text(&d["kind"]),
                "relation" | "relation_change" | "slot" | "relation_pruned"
            );
        if exact || context {
            let label = if exact {
                "local-index candidate (check stage)"
            } else {
                "cell context only"
            };
            let _ = writeln!(out, "{label}: {record}");
        }
    }
    let mut linked = 0;
    for rule in rows(at(root, "/detail/productivity/rules")) {
        if at(rule, "/identity/cell").as_u64() != Some(cell)
            || !rows(&rule["fit_local_classes"])
                .iter()
                .any(|c| c.as_u64() == Some(class))
        {
            continue;
        }
        linked += 1;
        let _ = writeln!(
            out,
            "Resolved construction: {}; aggregate counts cover all listed local classes: {}",
            rule["identity"], rule["counts"]
        );
        for hit in rows(&rule["excluded_uses"])
            .iter()
            .filter(|h| h["class"].as_u64() == Some(class))
        {
            let _ = writeln!(
                out,
                "  entry {} cell {cell}: uniquely attributed first candidate; strict first: {}",
                num(&hit["test_row"]),
                hit["strict_first"]
                    .as_bool()
                    .map_or("unknown", |b| if b { "yes" } else { "no" })
            );
        }
    }
    if linked == 0 {
        out.push_str("No productivity join recorded for this binding.\n");
    }
    out.push_str("Captured incumbent readings for this local class and scored cell:\n");
    for e in entries(root) {
        if rows(&e["cells"])
            .iter()
            .any(|c| c["cell"].as_u64() == Some(cell))
            && rows(at(e, "/trace/nodes")).iter().any(|n| {
                n["kind"] == "reading"
                    && n["class"].as_u64() == Some(class)
                    && n["retained"] == true
            })
        {
            let _ = writeln!(
                out,
                "  entry {} cell {cell} (retained reading, not proof of dependency)",
                num(&e["id"])
            );
        }
    }
    out
}

fn workbench(root: &Value, mut input: impl BufRead, mut output: impl io::Write) -> io::Result<()> {
    let summary = || {
        format!(
            "PRIVATE workbench — {} / {}\n{}\n{}\n{}",
            terminal(text(at(root, "/summary/language"))),
            terminal(text(at(root, "/summary/pos"))),
            text(at(root, "/detail/summary")),
            HELP,
            markdown(root)
        )
    };
    let mut entry = None;
    let mut page = 0usize;
    let clean = |s: &str| s.split('\n').map(terminal).collect::<Vec<_>>().join("\n");
    let mut screen = clean(&summary());
    let mut command = String::new();
    loop {
        let lines: Vec<_> = screen.lines().collect();
        for line in lines.iter().skip(page.saturating_mul(PAGE)).take(PAGE) {
            writeln!(output, "{line}")?;
        }
        write!(
            output,
            "[{}/{}] research> ",
            page + 1,
            lines.len().div_ceil(PAGE).max(1)
        )?;
        output.flush()?;
        command.clear();
        if input.read_line(&mut command)? == 0 {
            return Ok(());
        }
        let words: Vec<_> = command.split_whitespace().collect();
        let next = match words.as_slice() {
            ["q" | "quit"] => return Ok(()),
            ["j"] => { if (page + 1).saturating_mul(PAGE) < lines.len() { page += 1; } continue; }
            ["k"] => { page = page.saturating_sub(1); continue; }
            [] => continue,
            ["help" | "?"] => HELP.into(),
            ["summary"] => summary(),
            ["curve"] => dump(at(root, "/summary/curve")),
            ["productivity"] => dump(at(root, "/detail/productivity")),
            ["entropy", args @ ..] => {
                let d = at(root, "/detail/entropy");
                match args {
                    [] => format!("{}\nUse entropy TARGET for directional estimates and ask comparisons.", text(&d["summary"])),
                    [i] if i.parse::<u64>().is_ok() => {
                        let target = i.parse::<u64>().ok();
                        let mut out = String::new();
                        for row in rows(&d["directions"]).iter().chain(rows(&d["recommendations"])).filter(|r| r["target"].as_u64() == target) { let _ = writeln!(out, "{row}"); }
                        if out.is_empty() { out.push_str("No estimates for target."); }
                        out
                    }
                    _ => "Use entropy TARGET.".into(),
                }
            }
            ["list", filters @ ..] => list(root, filters),
            ["entry", id] => {
                entry = id.parse::<u64>().ok().and_then(|id| entries(root).iter().find(|e| e["id"].as_u64() == Some(id)));
                entry.map_or_else(|| "No retained entry with that ID.".into(), |e| {
                    let mut out = format!("Entry {} {} (family {}, scope {}): {} scored cells; {} replay rows.\n{}\n", e["id"], e["lemma"], e["family"], scope(e), rows(&e["cells"]).len(), rows(&e["replays"]).len(), trace_limits(&e["trace"]));
                    for c in rows(&e["cells"]) { let _ = writeln!(out, "cell {} {} (block {}) rank {} cause {}", num(&c["cell"]), text(&c["name"]), c["block"], num(&c["rank"]), c["cause"]); }
                    for (i, r) in rows(&e["replays"]).iter().enumerate() { let _ = writeln!(out, "replay {i}: {}",replay_label(r)); }
                    out
                })
            }
            [mode @ ("cell" | "node"), id, rest @ ..] => match (entry, id.parse::<u64>(), rest) {
                (Some(e), Ok(id), []) => if *mode == "cell" { cell_view(e, id, None) } else { node_view(trace_for(e, None), id) },
                (Some(e), Ok(id), [r]) if r.parse::<usize>().is_ok() => {
                    let r = r.parse().ok();
                    if *mode == "cell" { cell_view(e, id, r) } else { node_view(trace_for(e, r), id) }
                }
                _ => "Select entry ID first; then use cell or node ID [replay index].".into(),
            },
            ["replay", i] => entry.and_then(|e| rows(&e["replays"]).get(i.parse::<usize>().ok()?)).map_or("No retained replay with that index.".into(), |r| {
                if r["usable"]==false {return replay_label(r);}
                let mut compact = r.clone();
                if let Some(o) = compact.as_object_mut() { o.remove("trace"); }
                format!("Retrospective replay (not a caller policy):\n{}\nTrace attempts: {}; use cell N {i} to compare.", dump(&compact), at(r, "/trace/attempts"))
            }),
            ["rules", c, i] => match (c.parse(), i.parse()) {
                (Ok(c), Ok(i)) => rules(root, c, i),
                _ => "Use rules CLASS CELL (local numeric indices).".into(),
            },
            _ => "Unknown command. Type help.".into(),
        };
        // Preserve our structural newlines but prevent every other control
        // from reaching the terminal, including invisible bidi overrides.
        screen = clean(&next);
        page = 0;
    }
}

pub(super) fn open(root: &Value) -> Result<(), String> {
    workbench(root, io::stdin().lock(), io::stdout().lock()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn trace(winner: &str, alternate: &str) -> Value {
        json!({"schema": 1, "dropped": 0, "rejected_inventory": false, "oracle": null, "attempts": [], "nodes": [
            {"kind":"projection", "id":0, "parent":null},
            {"kind":"query", "id":1,"parent":0, "lemma":"private-lemma", "cells":[7], "full":false,"clues":[],"inherent":[]},
            {"kind":"reading", "id":2,"parent":1, "class":8, "name":"private-rule", "retained":true},
            {"kind":"build", "id":3,"parent":2, "cell":7},
            {"kind":"dependency", "id":4,"parent":3, "cell":7,"from":2,"followed":true,"change":11},
            {"kind":"build", "id":5,"parent":4, "cell":2},
            {"kind":"ranked", "id":6,"parent":1, "cell":7,"rank":0,"candidate":{"form":winner}},
            {"kind":"ranked", "id":7,"parent":1, "cell":7,"rank":1,"candidate":{"form":alternate}}
        ]})
    }

    fn fixture(rank: u64, trace: Value) -> Value {
        json!({"schema":1,"summary":{"language":"demo","pos":"verb","curve":[]},"detail":{
            "summary":"private-summary", "entries":[{"id":0,"lemma":"private-lemma","family":0,"trace":trace,
                "cells":[{"cell":7,"block":3,"rank":rank,"gold":["private-gold"],"cause":"ranking"}],"replays":[]}],
            "genealogy":{"records":[{"stage":"delegation","decision":{"kind":"delegation","paradigm":8,"cell":7,"witnesses":["private-witness"]}}]},
            "entropy":{"directions":[{"source":[2],"target":7,"metrics":{"test_complete":10}}]}
        }})
    }

    fn replace(root: &mut Value, path: &str, value: Value) -> Result<(), String> {
        *root
            .pointer_mut(path)
            .ok_or_else(|| format!("missing fixture path {path}"))? = value;
        Ok(())
    }

    #[test]
    fn view_comparison_ignores_offsets_and_distinguishes_rank_and_inventory() -> Result<(), String>
    {
        let a = fixture(1, trace("private-bad", "private-gold"));
        let mut b = a.clone();
        replace(&mut b, "/detail/entries/0/trace/nodes/2/class", json!(88))?;
        replace(&mut b, "/detail/entries/0/trace/nodes/4/change", json!(12))?;
        let same = why(&a, &b)?;
        assert!(same.contains("1 unchanged"));
        let rank = fixture(0, trace("private-gold", "private-bad"));
        assert!(why(&a, &rank)?.contains("fixes 1, breaks 0, net +1"));
        assert!(why(&rank, &a)?.contains("fixes 0, breaks 1, net -1"));
        assert!(why(&a, &rank)?.contains("\"ranking\": 1"));
        let changed = fixture(1, trace("private-new", "private-gold"));
        assert!(why(&a, &changed)?.contains("candidate inventory"));
        replace(&mut b, "/detail/entries/0/trace/dropped", json!(1))?;
        assert!(why(&a, &b)?.contains("inventory unavailable"));
        replace(
            &mut b,
            "/detail/entries/0/trace/nodes/1/clues",
            json!([[2, "other"]]),
        )?;
        assert!(why(&a, &b).is_err());
        b = a.clone();
        replace(&mut b, "/detail/entries/0/cells/0/gold", json!(["other"]))?;
        assert!(why(&a, &b).is_err());
        Ok(())
    }

    #[test]
    fn view_replay_needs_an_applied_compatible_action_and_matching_output() -> Result<(), String> {
        let mut a = fixture(1, trace("private-bad", "private-gold"));
        let mut edited = trace("private-gold", "private-bad");
        replace(&mut edited, "/nodes/4/from", json!(4))?;
        let b = fixture(0, edited.clone());
        let action = json!({"kind":"parent", "site":{"spelling":"invented", "paradigm":8, "cell":7},"from":4});
        replace(
            &mut edited,
            "/attempts",
            json!([{"action":action,"applied":1,"incompatible":null}]),
        )?;
        replace(
            &mut a,
            "/detail/entries/0/replays",
            json!([{"actions":[action],"fixes":1,"breaks":0,"trace":edited}]),
        )?;
        assert!(why(&a, &b)?.contains("matched by a recorded replay: 1"));
        replace(
            &mut a,
            "/detail/entries/0/replays/0/trace/attempts/0/applied",
            json!(0),
        )?;
        assert!(why(&a, &b)?.contains("matched by a recorded replay: 0"));
        assert!(why(&a, &b)?.contains("fixes 1, breaks 0"));
        Ok(())
    }

    fn parent_trace(recipe: &str, warm: bool) -> Value {
        let mut t = trace("bad", "good");
        let mut tail = vec![];
        if warm {
            tail.extend([
                json!({"id":3,"parent":2,"kind":"build","cell":2}),
                json!({"id":4,"parent":3,"kind":"direct","cell":2,"masks_relation":false}),
                json!({"id":5,"parent":3,"kind":"pattern","recipe":recipe,"form":"parent"}),
            ]);
        }
        let i = 3 + tail.len();
        tail.extend([
            json!({"id":i,"parent":2,"kind":"build","cell":7}),
            json!({"id":i+1,"parent":i,"kind":"dependency","cell":7,"from":2,"followed":true,"change":0}),
        ]);
        if warm {
            tail.push(json!({"id":i+2,"parent":i+1,"kind":"reuse","cell":2,"target":3}));
        } else {
            tail.extend([
                json!({"id":i+2,"parent":i+1,"kind":"build","cell":2}),
                json!({"id":i+3,"parent":i+2,"kind":"direct","cell":2,"masks_relation":false}),
                json!({"id":i+4,"parent":i+2,"kind":"pattern","recipe":recipe,"form":"parent"}),
            ]);
        }
        let i = 3 + tail.len();
        tail.push(json!({"id":i,"parent":1,"kind":"ranked","cell":7,"rank":0,"candidate":{"form":recipe}}));
        let nodes = t["nodes"].as_array_mut().expect("fixture nodes");
        nodes.truncate(3);
        nodes.extend(tail);
        t
    }

    #[test]
    fn comparison_follows_memoized_parent_with_cold_attribution() -> Result<(), String> {
        for warm in [false, true] {
            for other_warm in [false, true] {
                let a = fixture(1, parent_trace("~a", warm));
                let b = fixture(1, parent_trace("~a", other_warm));
                assert!(why(&a, &b)?.contains("1 unchanged"));
                let b = fixture(1, parent_trace("~b", other_warm));
                let diff = why(&a, &b)?;
                assert!(diff.contains("\"recipe\":\"~a\""));
                assert!(diff.contains("\"recipe\":\"~b\""));
                assert!(diff.contains("candidate inventory"));
            }
        }
        let a = fixture(1, parent_trace("~a", true));
        let mut b = a.clone();
        replace(&mut b, "/detail/entries/0/trace/nodes/8/target", json!(900))?;
        let diff = why(&a, &b)?;
        assert!(diff.contains("1 with incomplete evidence"));
        assert!(!diff.contains("1 unchanged"));
        Ok(())
    }

    fn productive(classes: [u64; 2]) -> Value {
        let mut root = fixture(1, trace("bad", "good"));
        let mut e = root["detail"]["entries"][0].clone();
        e["id"] = json!(1);
        e["family"] = json!(1);
        root["detail"]["entries"]
            .as_array_mut()
            .expect("fixture entries")
            .push(e);
        root["detail"]["productivity"] = json!({"rules":[{
            "identity":{"cell":7,"lemma_pattern":"~","inherent":[],"build":{"kind":"direct","recipe":"~x"}},
            "fit_local_classes":classes,
            "excluded_uses":[{"test_row":0,"class":classes[0],"strict_first":false},{"test_row":1,"class":classes[1],"strict_first":false}]
        }]});
        root
    }

    #[test]
    fn alignment_labels_sampled_redistribution_and_missing_joins() -> Result<(), String> {
        let a = productive([8, 8]);
        let b = productive([11, 11]);
        assert!(why(&a, &b)?.contains("reordered/renumbered: {8} → {11}; 2/2"));
        let split = productive([11, 12]);
        assert!(why(&a, &split)?.contains("split: {8} → {11, 12}"));
        assert!(why(&split, &a)?.contains("merged: {11, 12} → {8}"));
        let mut b = split;
        replace(
            &mut b,
            "/detail/productivity/rules/0/excluded_uses/1/test_row",
            json!(0),
        )?;
        assert!(why(&a, &b)?.contains("unknown: compatible productivity evidence unavailable"));
        Ok(())
    }

    #[test]
    fn summary_uses_producer_sections_without_exporting_private_fields() {
        let invalid = replay_label(
            &json!({"usable":false,"fixes":3,"attempts":[{"incompatible":"ambiguous_site"}]}),
        );
        assert!(invalid.contains("ambiguous_site") && !invalid.contains("3 fixes"));
        let mut root = fixture(1, trace("bad", "good"));
        let detail = &mut root["detail"];
        detail["entries"][0]["cells"] = Value::Array(
            [
                "stem_binding",
                "ending_block",
                "interaction",
                "overlapping",
                "unresolved",
                "private-cause",
            ]
            .into_iter()
            .map(|cause| json!({"cause":cause,"rank":null,"gold":["private-answer"]}))
            .collect(),
        );
        detail["genealogy"]["substitutions_prevented"] = json!(0);
        detail["totals"] = json!({"per_cell_hindsight":{"fixes":3},"coherent_per_typed_word_hindsight":{"fixes":2},"observable_on_excluded_families":{"fixes":1}});
        detail["recommendations"] = json!([{"intervene_on":"stem_binding","usable_single_trials":13,"priority":[2,1,2,-4,-13],"risk":"private-risk","next_experiment":"private-plan","best_single_per_entry_hindsight":{"fixes":2,"breaks":1,"net":1}}]);
        detail["productivity"] = json!({"summary":"private-productivity","rules":[{"identity":"private-identity","excluded_uses":[{"example":"private-rule-example"}],"counts":{"excluded":{"supported":3,"applicable":4,"contradicted":1}}}]});
        root["summary"]["stage"] = json!({"status":"complete","experiment":"private-experiment","teaching_percent":100,"substitutions_prevented":17,"modes":[{"mode":"headword","paired":{"fixes":5,"breaks":2}}],"compression":{"baseline_bytes":1042,"ablation_bytes":1100,"by_file":[["private-file",42]]}});
        root["summary"]["curve"] = json!([{"percent":25,"modes":[{"mode":"given1","control":{"baseline":"headword","paired":{"family_bootstrap_95":[-0.1,0.2]}},"small_fit_absent_to_first":{"total":9,"larger_baseline_first":7,"larger_baseline_lower":1,"larger_baseline_absent":1}}]}]);
        let out = markdown(&root);
        assert!(!out.contains("private-"));
        for expected in [
            "stem_binding: 1",
            "ending_block: 1",
            "interaction: 1",
            "overlapping: 1",
            "unresolved: 1",
            "unrecognized or missing cause: 1",
            "blocked by research arm: 17",
            "5 fixes, 2 breaks",
            "baseline 1042, ablation 1100",
            "[-0.1, 0.2]",
            "9 small-fit absent→first",
            "7/1/1",
            "13 usable single trials",
            "Per-cell hindsight (may choose conflicting edits): 3 fixes",
            "Coherent per-typed-word hindsight (one action set or abstain): 2 fixes",
            "Observable headword-only policy on excluded families: 1 fixes",
            "3 supported / 4 applicable",
        ] {
            assert!(out.contains(expected), "missing {expected}");
        }
    }

    #[test]
    fn view_navigation_and_export_boundary() -> Result<(), String> {
        let mut a = fixture(1, trace("private-bad", "private-gold"));
        replace(
            &mut a,
            "/summary/language",
            json!("private-language\u{1b}[2J\u{202e}"),
        )?;
        let out = markdown(&a);
        assert!(!out.contains("private-"));
        assert!(out.contains("Retained targets: 1"));
        assert!(out.contains("| 2 | 7 | 10 |"));
        assert!(list(&a, &["block=4"]).contains("No retained matches"));
        a["detail"]["entries"][0]["scope"] = json!("citation");
        assert!(list(&a, &["scope=headword"]).contains("Matched 0/1"));
        assert!(list(&a, &["scope=citation"]).contains("Matched 1/1"));
        a["detail"]["entries"][0]["scope"] = json!("headword");
        let input = b"j\nk\nlist cause=ranking block=3 scope=headword\nentry 0\ncell 7\nnode 4\nnode 5\nrules 8 7\nentropy 7\nq\n";
        let mut screen = Vec::new();
        workbench(&a, input.as_slice(), &mut screen).map_err(|e| e.to_string())?;
        let screen = String::from_utf8(screen).map_err(|e| e.to_string())?;
        for witness in [
            "[2/",
            "captured cells match",
            "Observed dictionary labels",
            "Scope parent: 3",
            "Scope parent: 4",
            "rules 8 2 (incumbent fit only)",
            "private-witness",
            "test_complete",
        ] {
            assert!(screen.contains(witness), "missing {witness}");
        }
        assert!(!screen.contains(['\u{1b}', '\u{202e}']));
        Ok(())
    }
}
