//! Bounded audit of constructions used by strict headword winners, not a refit.

use flexion::derivation::{self, Event, Trace};
use flexion::{Candidate, Grammar, Known, Status};
use flexion_learn::eval::{same_form, typed_back};
use flexion_learn::genealogy::{Cohort, EvidenceRow, productivity};
use flexion_learn::learn::Learned;
use flexion_train::extract::Lexeme;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

type Model<'a> = Grammar<'a, u16, u16, u8>;
type Row<'a> = (&'a Lexeme, u64);
const TEACH_LIMIT: usize = 192;
const TEST_LIMIT: usize = 96;
const CELL_LIMIT: usize = 32;
const TRACE_LIMIT: usize = 8192;
const RULE_LIMIT: usize = 32;

/// This is construction identity within a language/POS/cell schema, not
/// identity of the full classifier or of a learner proposal. Local class IDs
/// are reported separately. No class/table name or table offset is in the key.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Rule<'a> {
    cell: usize,
    lemma_pattern: &'a str,
    inherent: &'a [(u8, u8)],
    build: Construction<'a>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Construction<'a> {
    Direct(String),
    Relation {
        from: usize,
        sources: &'a [u16],
        changes: &'a [(std::borrow::Cow<'a, str>, std::borrow::Cow<'a, str>)],
    },
}

impl Rule<'_> {
    fn identity(&self) -> Value {
        let build = match &self.build {
            Construction::Direct(recipe) => json!({"kind": "direct", "recipe": recipe}),
            Construction::Relation {
                from,
                sources,
                changes,
            } => json!({
                "kind": "relation", "from": from, "sources": sources, "changes": changes,
            }),
        };
        json!({"cell": self.cell, "lemma_pattern": self.lemma_pattern,
            "inherent": self.inherent, "build": build})
    }
}

struct Hit {
    rule: usize,
    class: usize,
    strict: bool,
    stems: Vec<String>,
    context: &'static str,
    phonology: &'static str,
}

struct Word {
    id: String,
    input_index: usize,
    family: String,
    cohort: Cohort,
    compound: bool,
    relative: Option<String>,
    hits: Vec<Hit>,
}

#[derive(Default)]
struct Coverage {
    words: usize,
    eligible: usize,
    omitted: usize,
    truncated_words: usize,
    dropped_nodes: usize,
    gaps: usize,
    listed: usize,
    unresolved: usize,
    joined: usize,
    strict: usize,
}

impl Coverage {
    fn value(&self, roster: usize) -> Value {
        json!({"roster_words": roster, "sampled_words": self.words,
            "omitted_words": roster - self.words, "eligible_cells_in_sample": self.eligible,
            "omitted_cells": self.omitted, "truncated_words": self.truncated_words,
            "dropped_trace_nodes": self.dropped_nodes, "gaps": self.gaps,
            "listed_first": self.listed, "unresolved": self.unresolved,
            "joined": self.joined, "strict_first_all_queried": self.strict})
    }
}

/// Family-first deterministic sample: take one row per family before taking
/// seconds, etc. Within families preserve input order. Never consult labels.
fn sample<'a>(rows: &[Row<'a>], cap: usize) -> Vec<(usize, Row<'a>)> {
    let mut seen = BTreeMap::<_, usize>::new();
    let mut ordered: Vec<_> = rows
        .iter()
        .copied()
        .enumerate()
        .map(|(i, row)| {
            let count = seen.entry(row.1).or_default();
            let round = *count;
            *count += 1;
            (
                (
                    round,
                    row.1.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(29),
                    i,
                ),
                row,
            )
        })
        .collect();
    ordered.sort_unstable_by_key(|&(key, _)| key);
    ordered
        .into_iter()
        .take(cap)
        .map(|((_, _, index), row)| (index, row))
        .collect()
}

/// Use only the final top-level query (projection may retry); evidence probes
/// are not part of the returned inventory. Store ancestry once per trace.
struct Query<'t> {
    trace: &'t Trace,
    reading: Vec<Option<usize>>,
    builds: BTreeMap<(usize, usize), usize>,
    children: Vec<Vec<usize>>,
    surfaces: BTreeMap<usize, Vec<(usize, &'t derivation::Scored)>>,
    merged: BTreeSet<&'t str>,
}

impl<'t> Query<'t> {
    fn new(trace: &'t Trace) -> Option<Self> {
        if trace.dropped != 0 {
            return None;
        }
        let root = trace
            .nodes
            .iter()
            .rfind(|n| {
                matches!(n.event, Event::Query { .. })
                    && n.parent
                        .and_then(|p| trace.nodes.get(p))
                        .is_some_and(|p| matches!(p.event, Event::Projection { .. }))
            })?
            .id;
        let mut live = vec![false; trace.nodes.len()];
        let mut query = Self {
            trace,
            reading: vec![None; live.len()],
            builds: BTreeMap::new(),
            children: vec![Vec::new(); live.len()],
            surfaces: BTreeMap::new(),
            merged: BTreeSet::new(),
        };
        for node in trace.nodes.iter().skip(root + 1) {
            let Some(parent) = node
                .parent
                .filter(|&p| p == root || live.get(p) == Some(&true))
            else {
                continue;
            };
            if matches!(node.event, Event::EvidenceProbe) {
                continue;
            }
            // Retried subpaths and rejoined segments have no explicit mapping
            // from their surfaces to the final candidate. Fail closed rather
            // than assigning a coincidentally identical surface to a class.
            if matches!(node.event, Event::ProjectionRetry | Event::Segment { .. }) {
                return None;
            }
            *live.get_mut(node.id)? = true;
            query.children.get_mut(parent)?.push(node.id);
            let reading = match node.event {
                Event::Reading { retained: true, .. } => Some(node.id),
                _ => *query.reading.get(parent)?,
            };
            *query.reading.get_mut(node.id)? = reading;
            match &node.event {
                Event::Build { cell } => {
                    if let Some(read) = reading {
                        query.builds.insert((read, *cell), node.id);
                    }
                }
                Event::Surface {
                    cell, candidate, ..
                } if candidate.probability > 0.0 => {
                    query
                        .surfaces
                        .entry(*cell)
                        .or_default()
                        .push((node.id, candidate));
                }
                Event::Merge { form, .. } => {
                    query.merged.insert(form);
                }
                _ => {}
            }
        }
        Some(query)
    }

    fn join<'g, 'a: 'g>(
        &self,
        grammar: &'g Model<'a>,
        cell: usize,
        first: &Candidate<'_>,
    ) -> Option<(Rule<'g>, usize, &[String])> {
        if self.merged.contains(first.form.as_str()) {
            return None;
        }
        let mut surfaces = self
            .surfaces
            .get(&cell)?
            .iter()
            .filter(|(_, c)| c.form == first.form);
        let (surface, scored) = surfaces.next()?;
        if surfaces.next().is_some()
            || scored.variants != first.also
            || scored.status != first.status
            || scored.paradigm != first.paradigm
            || scored.listed_stem.as_deref() != first.stem
            || scored
                .evidence
                .as_ref()
                .map(|(k, n, d)| (k.as_str(), *n, *d))
                != first.evidence.map(|e| (e.ending, e.count, e.total))
        {
            return None;
        }
        let reading = self.reading.get(*surface).copied().flatten()?;
        let Event::Reading { class, stems, .. } = &self.trace.nodes.get(reading)?.event else {
            return None;
        };
        let p = grammar.paradigms.get(*class)?;
        let build_id = *self.builds.get(&(reading, cell))?;
        let mut decisions = self.children.get(build_id)?.iter().filter_map(|&id| {
            match &self.trace.nodes.get(id)?.event {
                Event::Direct { cell: built, .. } if *built == cell => Some(Construction::Direct(
                    p.pattern_in(&grammar.paradigms, grammar.space(), cell)?
                        .into_owned(),
                )),
                Event::Dependency {
                    cell: built,
                    from,
                    followed: true,
                    weight,
                    ..
                } if *built == cell && *weight > 0.0 => {
                    let edge = grammar.relation(cell)?;
                    Some(Construction::Relation {
                        from: *from,
                        sources: &edge.from,
                        changes: &grammar.changing(edge).changes,
                    })
                }
                _ => None,
            }
        });
        let build = decisions.next()?;
        if decisions.next().is_some() {
            return None;
        }
        Some((
            Rule {
                cell,
                lemma_pattern: &p.lemma,
                inherent: &p.inherent,
                build,
            },
            *class,
            stems,
        ))
    }
}

fn phonology(grammar: &Model<'_>, stem: &str) -> &'static str {
    match stem.chars().next_back() {
        Some(c) if grammar.orthography.is_vowel(c) => "vowel_edge",
        Some(c) if c.is_alphabetic() => "other_letter_edge",
        Some(_) => "nonletter_edge",
        None => "empty",
    }
}

fn longest<'a>(stems: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    stems.max_by_key(|s| (s.chars().count(), std::cmp::Reverse(*s)))
}

fn observe<'g>(
    grammar: &'g Model<'_>,
    picked: Vec<(usize, Row<'_>)>,
    cohort: Cohort,
    rules: &mut BTreeMap<Rule<'g>, usize>,
    coverage: &mut Coverage,
) -> Vec<Word> {
    coverage.words = picked.len();
    picked
        .into_iter()
        .map(|(input_index, (lexeme, family))| {
            let mut word = Word {
                id: format!("{cohort:?}:{input_index}"),
                input_index,
                family: family.to_string(),
                cohort,
                compound: lexeme.lemma.contains([' ', '-']),
                relative: None,
                hits: Vec::new(),
            };
            let targets = lexeme.cells.iter().enumerate().filter_map(|(cell, gold)| {
                let gold = gold.first()?;
                (!typed_back(
                    &grammar.orthography,
                    grammar.lemma_cell,
                    cell,
                    gold,
                    &lexeme.lemma,
                ))
                .then_some((cell, gold))
            });
            let eligible = targets.clone().count();
            let picked: Vec<_> = targets.take(CELL_LIMIT).collect();
            coverage.eligible += eligible;
            coverage.omitted += eligible - picked.len();
            if picked.is_empty() {
                return word;
            }
            let cells: Vec<_> = picked.iter().map(|&(cell, _)| cell).collect();
            let (table, trace) = derivation::capture(TRACE_LIMIT, &[], || {
                grammar.table_cells(&lexeme.lemma, &cells, &Known::default())
            });
            coverage.truncated_words += usize::from(trace.dropped != 0);
            coverage.dropped_nodes += trace.dropped;
            let query = Query::new(&trace);
            for ((cell, gold), candidates) in picked.into_iter().zip(table) {
                let Some(first) = candidates.first() else {
                    coverage.gaps += 1;
                    continue;
                };
                let strict = same_form(&grammar.orthography, &first.form, gold);
                coverage.strict += usize::from(strict);
                if first.status == Status::Listed {
                    coverage.listed += 1;
                    continue;
                }
                let Some((rule, class, stems)) =
                    query.as_ref().and_then(|q| q.join(grammar, cell, first))
                else {
                    coverage.unresolved += 1;
                    continue;
                };
                coverage.joined += 1;
                let context = match rule.build {
                    Construction::Direct(_) => "direct",
                    Construction::Relation { .. } => "delegated",
                };
                let next = rules.len();
                word.hits.push(Hit {
                    rule: *rules.entry(rule).or_insert(next),
                    class,
                    strict,
                    stems: stems.to_vec(),
                    context: if stems.len() > 1 {
                        "multiple_captures"
                    } else {
                        context
                    },
                    phonology: phonology(
                        grammar,
                        longest(stems.iter().map(String::as_str)).unwrap_or_default(),
                    ),
                });
            }
            word.relative = longest(word.hits.iter().flat_map(|h| &h.stems).map(String::as_str))
                .map(|s| grammar.orthography.key(s))
                .filter(|s| s.chars().count() >= 4);
            word
        })
        .collect()
}

/// `train` is the selected part/host teaching roster; screen must independently
/// exclude test families from all auxiliary fits, including cross-POS marks.
pub(super) fn analyze(
    fit: &Learned<'_>,
    train: &[Row<'_>],
    test: &[Row<'_>],
) -> Result<Value, String> {
    analyze_model(&fit.grammar, train, test)
}

fn analyze_model(
    grammar: &Model<'_>,
    train: &[Row<'_>],
    test: &[Row<'_>],
) -> Result<Value, String> {
    let fitted: BTreeSet<_> = train.iter().map(|&(_, id)| id).collect();
    if test.iter().any(|&(_, id)| fitted.contains(&id)) {
        return Err("productivity: excluded family in part teaching roster".into());
    }
    let fitted: Vec<_> = fitted.into_iter().map(|id| id.to_string()).collect();
    let (mut teach, mut excluded, mut rules) =
        (Coverage::default(), Coverage::default(), BTreeMap::new());
    let mut words = observe(
        grammar,
        sample(train, TEACH_LIMIT),
        Cohort::Teaching,
        &mut rules,
        &mut teach,
    );
    words.extend(observe(
        grammar,
        sample(test, TEST_LIMIT),
        Cohort::Excluded,
        &mut rules,
        &mut excluded,
    ));
    let mut clusters = BTreeMap::<_, BTreeSet<_>>::new();
    let mut teaching_clusters = BTreeSet::new();
    let mut frequency = vec![0usize; rules.len()];
    for word in &words {
        if let Some(cluster) = &word.relative {
            clusters
                .entry(cluster.as_str())
                .or_default()
                .insert(word.family.as_str());
            if word.cohort == Cohort::Teaching {
                teaching_clusters.insert(cluster.as_str());
            }
        }
        if word.cohort == Cohort::Excluded {
            for hit in &word.hits {
                if let Some(count) = frequency.get_mut(hit.rule) {
                    *count += 1;
                }
            }
        }
    }
    let mut rules: Vec<_> = rules
        .into_iter()
        .map(|(rule, id)| (frequency.get(id).copied().unwrap_or(0), rule, id))
        .filter(|(n, _, _)| *n > 0)
        .collect();
    rules.sort_unstable_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut reports = Vec::new();
    for (_, rule, id) in rules.iter().take(RULE_LIMIT) {
        let mut classes = BTreeSet::new();
        let rows: Vec<_> = words
            .iter()
            .map(|word| {
                let hit = word.hits.iter().find(|hit| hit.rule == *id);
                if let Some(h) = hit {
                    classes.insert(h.class);
                }
                let stems: Vec<_> = hit
                    .into_iter()
                    .flat_map(|h| &h.stems)
                    .map(String::as_str)
                    .collect();
                (word, hit, stems)
            })
            .collect();
        let counts = productivity(
            rows.iter().map(|(word, hit, stems)| EvidenceRow {
                word: &word.id,
                family: Some(&word.family),
                cohort: word.cohort,
                strict_first: hit.map(|h| h.strict),
                stems,
                structural_context: hit.map(|h| h.context),
                phonological_context: hit.map(|h| h.phonology),
                compound: word.compound,
                relative_cluster: word
                    .relative
                    .as_deref()
                    .filter(|key| clusters.get(key).is_some_and(|families| families.len() > 1)),
            }),
            fitted.iter().map(String::as_str),
        )
        .map_err(|e| format!("productivity evidence: {e:?}"))?;
        let mut excluded_uses: Vec<_> = rows
            .iter()
            .filter_map(|(word, hit, _)| {
                let hit = hit.filter(|_| word.cohort == Cohort::Excluded)?;
                Some((
                    word.input_index,
                    hit.class,
                    hit.strict,
                    word.relative
                        .as_deref()
                        .is_some_and(|key| teaching_clusters.contains(key)),
                ))
            })
            .collect();
        excluded_uses.sort_unstable();
        let sibling_support = excluded_uses
            .iter()
            .filter(|&&(_, _, right, relative)| relative && right)
            .count();
        let uses: Vec<_> = excluded_uses.into_iter().map(|(row, class, strict, relative)|
            json!({"test_row": row, "class": class, "strict_first": strict, "teaching_relative": relative})).collect();
        reports.push(
            json!({"identity": rule.identity(), "fit_local_classes": classes, "counts": counts,
            "excluded_uses": uses, "excluded_supported_with_teaching_relative": sibling_support}),
        );
    }
    Ok(json!({
        "summary": format!("Productivity: {} teaching and {} excluded winner-cells linked; {} of {} excluded constructions shown.",
            teach.joined, excluded.joined, reports.len(), rules.len()),
        "scope": "bare headword; evaluator-strict first dictionary form; sampled attested cells",
        "applicability": "attested cell with a unique attributable first candidate using this construction; not every eligible class / no-answer opportunity",
        "sampling": "round-robin by official family, stable mixed family ID order; first 32 scored cells per word; top rules by excluded use, not correctness",
        "bounds": {"teaching_words": TEACH_LIMIT, "excluded_words": TEST_LIMIT, "cells_per_word": CELL_LIMIT,
            "trace_nodes_per_word": TRACE_LIMIT, "rules": RULE_LIMIT},
        "join": "final projection only; listed firsts, segmented/retried subpaths, surface merges, truncated traces and ambiguous source paths are not attributed",
        "identity_scope": "resolved construction in same language, part and cell schema; not classifier, weights, accent or sound-law identity",
        "compound_proxy": "space or hyphen in typed lemma; not a linguistic compound classification",
        "test_row": "zero-based position in the supplied test roster, not a stable entry ID",
        "contexts": "direct/delegated or multiple captures; longest capture ends in a vowel, other letter, nonletter, or is empty",
        "siblings": "cross-family shared normalized longest retained capture of at least four characters among joined sampled words, including other rules; heuristic, not historical kinship or complete leakage audit",
        "exclusion": "checked against entire supplied part/host roster; caller must guard auxiliary fits",
        "teaching": teach.value(train.len()), "excluded": excluded.value(test.len()),
        "teaching_only_rules": frequency.iter().filter(|&&n| n == 0).count(),
        "omitted_rules": rules.len() - reports.len(), "rules": reports,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion::{
        Choice, Heads, Irregular, Orthography, Paradigm, Rule as ChoiceRule, Sharpness, Side, Trust,
    };
    use flexion_learn::eval::{Input, outcomes};

    fn grammar(reordered: bool) -> Model<'static> {
        let class = |i, lemma: &'static str| Paradigm {
            name: if reordered {
                format!("renamed-{i}")
            } else {
                format!("class-{i}")
            }
            .into(),
            words: 7,
            lemma: lemma.into(),
            parent: None,
            inherent: (&[][..]).into(),
            table: "~a\t~e\t=\t=".into(),
            stems: "".into(),
            reads: None,
            affix: None,
        };
        let mut classes = vec![class(0, "~a"), class(1, "~o")];
        if reordered {
            classes.reverse();
        }
        const RESULT: u16 = 2;
        const SOURCE: u16 = 1;
        let a = u16::from(reordered);
        let choose = |ending: &'static str, class| ChoiceRule {
            ending: ending.into(),
            counts: vec![(class, 7)].into(),
            regular: true,
        };
        Grammar {
            orthography: Orthography::default(),
            cells: 4,
            lemma_cell: Some(0),
            capitalized: false,
            paradigms: classes.into(),
            paradigm: Choice { side: Side::End, rules: vec![choose("a", a), choose("o", 1-a)].into(), exceptions: (&[][..]).into(), cues: (&[][..]).into() },
            relations: vec![flexion::relation!(RESULT, [SOURCE], [("~e", "~es")], rules { "" => [0 7], } listed {}, false, None)].into(),
            feature: None,
            prefixes: None,
            heads: Heads::default(),
            compound: None,
            kept: (&[][..]).into(),
            accent: None,
            laws: None,
            spellings: (&[][..]).into(),
            marks: None,
            slots: (&[][..]).into(),
            tables: (&[][..]).into(),
            irregular: Irregular::default(),
            smoothing: 1.0,
            sharpness: Sharpness::ONE,
            trust: Trust::FULL,
        }
    }

    fn word(lemma: &str, direct: &str, via: &str) -> Lexeme {
        Lexeme {
            lemma: lemma.into(),
            full: lemma.into(),
            key: lemma.into(),
            cells: vec![
                vec![lemma.into()],
                vec![direct.into()],
                vec![via.into()],
                vec!["unbuilt".into()],
            ],
            inherent: Vec::new(),
            order: 0,
            senses: 1,
            source: 0,
            vulgar: false,
            of: Default::default(),
            editors: Default::default(),
            links: Vec::new(),
        }
    }

    #[test]
    fn evidence_agrees_with_strict_evaluator_and_survives_class_renumbering() -> Result<(), String>
    {
        let model = grammar(false);
        let cant = word("canta", "cante", "cantes");
        let sibling = word("lumino", "lumine", "lumines");
        let lum = word("lumina", "wrong", "lumines");
        let form = word("forma", "forme", "formes");
        let train = [(&cant, 1), (&sibling, 2)];
        let test = [(&lum, 3), (&form, 4)];
        let report = analyze_model(&model, &train, &test)?;
        assert_eq!(report, analyze_model(&model, &train, &test)?);
        assert!(analyze_model(&model, &train, &[(&form, 1)]).is_err());
        let entries = [lum.to_entry(), form.to_entry()];
        let refs: Vec<_> = entries.iter().collect();
        let strict = outcomes(
            &model,
            &model.orthography,
            "",
            &refs,
            Input::Headword,
            &[],
            |_| true,
        );
        let n = |k: &str| report["excluded"][k].as_u64().unwrap_or_default();
        assert_eq!(n("eligible_cells_in_sample"), strict.len() as u64);
        assert_eq!(
            n("strict_first_all_queried"),
            strict.iter().filter(|x| x.rank == Some(0)).count() as u64
        );
        assert_eq!(
            n("joined") + n("unresolved") + n("gaps") + n("listed_first") + n("omitted_cells"),
            n("eligible_cells_in_sample")
        );
        assert_eq!(n("joined"), 4);
        assert_eq!(n("gaps"), 2);
        let rules = report["rules"].as_array().ok_or("missing rules")?;
        assert_eq!(rules.len(), 2);
        let direct = rules
            .iter()
            .find(|r| r["identity"]["build"]["kind"] == "direct")
            .ok_or("missing direct rule")?;
        let relation = rules
            .iter()
            .find(|r| r["identity"]["build"]["kind"] == "relation")
            .ok_or("missing relation")?;
        assert_eq!(direct["counts"]["teaching"]["supported"], 1);
        assert_eq!(direct["counts"]["excluded"]["applicable"], 2);
        assert_eq!(direct["counts"]["excluded"]["contradicted"], 1);
        assert_eq!(direct["counts"]["excluded_with_teaching_relative"], 1);
        assert_eq!(direct["excluded_supported_with_teaching_relative"], 0);
        assert_eq!(relation["identity"]["build"]["from"], 1);
        assert_eq!(relation["counts"]["excluded"]["supported"], 2);
        assert_eq!(relation["excluded_supported_with_teaching_relative"], 1);
        for r in rules {
            let cell = r["identity"]["cell"].as_u64().ok_or("missing cell")? as usize;
            for u in r["excluded_uses"].as_array().ok_or("missing uses")? {
                let word = u["test_row"].as_u64().ok_or("missing row")? as usize;
                let result = strict
                    .iter()
                    .find(|o| o.word == word && o.cell == cell)
                    .ok_or("not evaluated")?;
                assert_eq!(u["strict_first"], result.rank == Some(0));
            }
        }
        let renamed = analyze_model(&grammar(true), &train, &test)?;
        let other_rules = renamed["rules"]
            .as_array()
            .ok_or("missing reordered rules")?;
        assert_eq!(rules.len(), other_rules.len());
        for (left, right) in rules.iter().zip(other_rules) {
            assert_eq!(left["identity"], right["identity"]);
            assert_eq!(left["counts"], right["counts"]);
            assert_ne!(left["fit_local_classes"], right["fit_local_classes"]);
        }
        Ok(())
    }

    #[test]
    fn incomplete_and_merged_paths_are_not_attributed() -> Result<(), String> {
        let model = grammar(false);
        let predict = || model.table_cells("canta", &[1], &Known::default());
        let (answer, truncated) = derivation::capture(1, &[], predict);
        let (complete_answer, mut trace) = derivation::capture(TRACE_LIMIT, &[], predict);
        assert_eq!(answer, complete_answer);
        assert_eq!(answer, predict());
        assert!(truncated.dropped > 0);
        assert!(Query::new(&truncated).is_none());
        let first = answer
            .first()
            .and_then(|cell| cell.first())
            .ok_or("missing winner")?;
        assert!(
            Query::new(&trace)
                .and_then(|q| q.join(&model, 1, first).map(|_| ()))
                .is_some()
        );
        let parent = trace
            .nodes
            .iter()
            .rfind(|n| matches!(n.event, Event::Query { .. }))
            .map(|n| n.id);
        trace.nodes.push(derivation::Node {
            id: trace.nodes.len(),
            parent,
            event: Event::Merge {
                form: first.form.clone(),
                incumbent: 0.4,
                added: 0.6,
            },
        });
        assert!(Query::new(&trace).is_some_and(|q| q.join(&model, 1, first).is_none()));
        Ok(())
    }
}
