//! Guarded research fits. Only family tenths 1/6/7 teach; 4 is the outer
//! screen. No automatic calibration, pooling, small-part or shipped refit.

use flexion_learn::eval::{self, Input, Outcome, Score};
use flexion_learn::genealogy::{self, Report};
use flexion_learn::learn::{Learned, Shape};
use flexion_learn::{Entry, choose, measure, script::Script};
use flexion_train::bundle::{self, Line, Scope};
use flexion_train::corpus::{Corpus, Teach};
use flexion_train::extract::{Lexeme, PosData, to_entries};
use flexion_train::spec::{Language, PartOfSpeech};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::Hasher;
use std::path::Path;

type Rows<'a> = [(&'a Lexeme, u64)];
type Question = (usize, usize); // entry ordinal, cell; private and local to this run
const TEACH: [u64; 3] = [1, 6, 7];
const TEST: u64 = 4;
const SIZES: [usize; 5] = [10, 25, 50, 75, 100];
const GENEALOGY_LIMIT: usize = 4096;
const MAX_TEST_ENTRIES: usize = 128;
const MAX_TEST_CELLS: usize = 32_000;
const ABLATION_REPORT: &str = "ablation.json";
const ABLATION: &str = "keep_direct_instead_of_cost_based_delegation";

/// `n` caps scored families (not entries), keeping all their main-edition
/// entries of `pos`. Quick runs only the 100% fit; deep runs five nested
/// family sizes with an ablation at each available size. Inspect borrows the
/// largest fit and its actual input rows (including POS hosts, excluding
/// marks-only rows), plus the fixed test rows. On export it runs first on the
/// largest ablation, then on the baseline. Family IDs are dense ordinals local
/// to the eligible pool, not content hashes.
/// With `deep`, optionally write private `baseline.gz`, `ablation.gz`, and
/// `ablation.json` into `bundle_dir`, refusing to replace existing files.
pub(super) fn run(
    lang: &Language,
    pos: &str,
    n: usize,
    deep: bool,
    bundle_dir: Option<&Path>,
    inspect: impl FnMut(&Learned<'_>, &Rows<'_>, &Rows<'_>) -> Result<Value, String>,
) -> Result<Value, String> {
    let (i, part) = lang
        .parts
        .iter()
        .enumerate()
        .find(|(_, part)| part.name == pos)
        .ok_or_else(|| format!("{}: no part {pos}", lang.name))?;
    if n == 0 {
        return Err("screen requires at least one test family".into());
    }
    if bundle_dir.is_some() && !deep {
        return Err("paired bundle export requires --deep".into());
    }
    // The ordinary extract loader validates the cache and pinned exclusions.
    let data = crate::load(lang)?;
    screen(lang, (i, part), &data, n, deep, bundle_dir, inspect)
}

fn ordered_families<'a>(rows: impl IntoIterator<Item = &'a str>, domain: &[u8]) -> Vec<&'a str> {
    let mut keys: Vec<_> = rows
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    keys.sort_unstable_by_key(|key| {
        let mut h = flexion_learn::Fnv::default();
        h.write(domain);
        h.write(key.as_bytes());
        (h.finish(), *key)
    });
    keys
}

fn screen(
    lang: &Language,
    (i, part): (usize, &PartOfSpeech),
    data: &[PosData],
    n: usize,
    deep: bool,
    bundle_dir: Option<&Path>,
    mut inspect: impl FnMut(&Learned<'_>, &Rows<'_>, &Rows<'_>) -> Result<Value, String>,
) -> Result<Value, String> {
    let corpus = Corpus::new(lang, data)?;
    // Views::train is broader than our guard. Narrow the typed teaching view
    // *before* constructing anything learned, including other POS inputs.
    let views = corpus.split(TEST)?;
    let pool = views.train().only(|l| TEACH.contains(&corpus.tenth(l)));
    let teaching = ordered_families(
        (0..lang.parts.len()).flat_map(|p| pool.own(p).iter().map(|l| corpus.family(l))),
        b"screen-teach-v1\x1f",
    );
    let asked = views.test().own(i);
    let mut testing = ordered_families(
        asked.iter().map(|l| corpus.family(l)),
        b"screen-test-v1\x1f",
    );
    let eligible_test_families = testing.len();
    testing.truncate(n);
    let test_keys: BTreeSet<_> = testing.into_iter().collect();
    let ids: BTreeMap<_, _> = teaching
        .iter()
        .copied()
        .chain(test_keys.iter().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .zip(0u64..)
        .collect();
    let tagged = |l: &Lexeme| {
        ids.get(corpus.family(l))
            .copied()
            .ok_or_else(|| "missing screen family ID".to_string())
    };
    let test: Vec<_> = asked
        .iter()
        .copied()
        .filter(|l| test_keys.contains(corpus.family(l)))
        .map(|l| Ok((l, tagged(l)?)))
        .collect::<Result<_, String>>()?;
    if test.is_empty() || teaching.is_empty() || pool.part(lang, part).is_empty() {
        return Err(format!(
            "{} {}: insufficient families for guarded screen",
            lang.name, part.name
        ));
    }
    let shape = flexion_train::shape(lang, part)?;
    guard_roster(test.len(), shape.cells)?;
    let test_ids: Vec<_> = test.iter().map(|&(_, id)| id).collect();
    let entries = to_entries(test.iter().map(|&(l, _)| l));
    let refs: Vec<_> = entries.iter().collect();
    let script = Script::new(&lang.spelling);
    let orth = script.orthography();
    let settings = choose::Settings::default();
    let mut modes = vec![("headword", Input::Headword), ("full", Input::Full)];
    if !part.inherent.is_empty() {
        modes.push(("features", Input::Features));
    }
    if !shape.parts.is_empty() {
        modes.push(("citation", Input::Citation(&shape.parts)));
    }
    modes.extend([
        ("given1", Input::Given(1)),
        ("given2", Input::Given(2)),
        ("given3", Input::Given(3)),
    ]);
    let plans: Vec<_> = modes
        .iter()
        .map(|&(name, mode)| {
            let baseline = match mode {
                Input::Headword => None,
                Input::Full | Input::Features => Some(0),
                Input::Given(_) | Input::Citation(_) => Some(1),
            };
            Plan::new(name, mode, baseline, &refs, &orth, shape.lemma_cell)
        })
        .collect();
    let Some(head) = plans.first() else {
        return Err("screen missing headword plan".into());
    };
    if head.roster.is_empty() {
        return Err("screen has no scored headword targets".into());
    }

    let input = fingerprint(
        (&corpus, &pool, &teaching),
        (lang, part, &shape, settings, n, deep),
        (&test, &plans),
    )?;
    let evaluation = Evaluation {
        refs: &refs,
        plans: &plans,
        shape: &shape,
        families: &test_ids,
    };
    // Fit the max first so every small fit can be paired directly against
    // it without retaining all grammars or all small-fit outcomes.
    let mut full: Vec<Vec<Outcome>> = Vec::new();
    let mut full_ablation = Vec::new();
    let mut largest = None;
    let mut sidecar = None;
    let mut curve = Vec::new();
    let mut stage = json!({"status": "not_run", "reason": "requires --deep"});
    for percent in SIZES.into_iter().rev().filter(|&p| deep || p == 100) {
        let count = teaching.len().saturating_mul(percent).div_ceil(100);
        let selected: BTreeSet<_> = teaching.iter().take(count).copied().collect();
        let teach = pool.only(|l| selected.contains(corpus.family(l)));
        let teachers = teach.part(lang, part);
        let teaching_entries: usize = (0..lang.parts.len()).map(|p| teach.own(p).len()).sum();
        if teachers.is_empty() {
            curve.push(json!({"percent": percent, "teaching_families": count,
                "teaching_entries": teaching_entries, "part_entries": 0,
                "unavailable": "sample contains no part or host teaching entries"}));
            continue;
        }
        let marks = flexion_train::marks(lang, &orth, &teach, settings)?;
        let fit = || flexion_train::learn_part(lang, part, &teach, orth, marks.as_ref(), settings);
        let (fitted, report) = if percent == 100 {
            let (fitted, report) = genealogy::capture(false, GENEALOGY_LIMIT, fit);
            (fitted?, Some(report))
        } else {
            (fit()?, None)
        };
        let results = evaluation.outcomes(&fitted)?;
        let mut evaluations = Vec::new();
        for (j, (plan, result)) in plans.iter().zip(&results).enumerate() {
            let mut control = Value::Null;
            let mut saturation = Value::Null;
            if let Some(b) = plan.baseline {
                let base = results.get(b).ok_or("missing screen control")?;
                let baseline = plans.get(b).ok_or("missing screen control plan")?.name;
                control = json!({"baseline": baseline, "paired": paired(base, result, &test_ids)});
                if percent < 100 {
                    let big_base = full.get(b).ok_or("missing largest-fit control")?;
                    let big = full.get(j).ok_or("missing largest-fit mode")?;
                    saturation = recoveries(base, result, big_base, big, false)?;
                }
            }
            let growth = if percent == 100 {
                None
            } else {
                let large = full.get(j).ok_or("missing largest-fit mode")?;
                same_roster(result, large)?;
                Some(paired(result, large, &test_ids))
            };
            evaluations.push(json!({"mode": plan.name, "availability": plan.availability,
                "eligible": metrics(result, &test_ids), "control": control,
                "to_full_fit": growth, "small_fit_absent_to_first": saturation}));
        }
        let mut point = json!({"percent": percent, "teaching_families": count,
            "teaching_entries": teaching_entries, "part_entries": teachers.len(),
            "part_families": teachers.iter().map(|l| corpus.family(l)).collect::<BTreeSet<_>>().len(),
            "stats": fitted.stats, "modes": evaluations});
        if deep {
            // Identical guarded rows and marks. Change one learning decision;
            // all dependent stages run normally with the new direct cells.
            let export = percent == 100 && bundle_dir.is_some();
            let limit = if export { GENEALOGY_LIMIT } else { 0 };
            let (ablation, capture) = genealogy::capture(true, limit, fit);
            let ablation = ablation?;
            validate_capture(&capture)?;
            let changed = evaluation.outcomes(&ablation)?;
            let arms = [
                (&fitted, results.as_slice()),
                (&ablation, changed.as_slice()),
            ];
            let larger = (percent < 100).then_some((full.as_slice(), full_ablation.as_slice()));
            let modes = evaluation.compare(&results, &changed, larger)?;
            let bytes = [
                flexion_train::print::part_bytes(lang, part, &fitted)?,
                flexion_train::print::part_bytes(lang, part, &ablation)?,
            ];
            let experiment = json!({
                "status": "complete", "experiment": ABLATION, "kind": "refit",
                "teaching_percent": percent, "arm_order": ["baseline", "ablation"],
                "substitutions_prevented": capture.substitutions_prevented,
                "modes": modes,
                "compression": compression(&arms, &bytes),
            });
            if percent == 100 {
                stage = experiment.clone();
                let fields = stage.as_object_mut().ok_or("missing stage fields")?;
                fields.insert(
                    "bundles".into(),
                    json!(bundle_dir.map(|_| ["baseline.gz", "ablation.gz"])),
                );
                fields.insert(
                    "ablation_report".into(),
                    json!(bundle_dir.map(|_| ABLATION_REPORT)),
                );
                full_ablation = changed;
                if export {
                    sidecar = Some((ablation, capture, bytes));
                }
            }
            point
                .as_object_mut()
                .ok_or("missing curve point fields")?
                .insert("ablation".into(), experiment);
        }
        curve.push(point);
        if let Some(report) = report {
            validate_capture(&report)?;
            largest = Some((fitted, report, teachers));
            full = results;
        }
    }
    curve.reverse();
    let input_fingerprint = format!("screen-v1:{:016x}", input.data);
    let summary = json!({
        "schema": 1, "language": lang.name, "pos": part.name,
        "teaching_tenths": TEACH, "test_tenth": TEST, "calibration": "none",
        "sampling": "mixed-fnv domain-ordered whole families v1", "given_policy": eval::GIVEN_POLICY,
        "test_family_cap": n, "eligible_test_families": eligible_test_families,
        "test_families": test_keys.len(), "test_entries": test.len(), "curve": curve, "stage": stage,
        "settings": {"rule_bits": settings.rule_bits, "letter_bits": settings.letter_bits,
            "min_gain": settings.min_gain, "smoothing": settings.smoothing, "max_words": shape.max_words},
        "evidence": {"full": "dictionary fully marked spelling control", "features": "dictionary inherent features",
            "citation": "all configured principal parts present", "given": "nested dictionary forms; availability- and key-based diagnostic, not a learned asking policy"}
    });
    let (fitted, report, teachers) = largest.ok_or("missing largest screen fit")?;
    let train = teachers
        .iter()
        .map(|&l| Ok((l, tagged(l)?)))
        .collect::<Result<Vec<_>, String>>()?;
    let detail = if let (Some(dir), Some((ablation, capture, bytes))) = (bundle_dir, sidecar) {
        let contract = BundleContract::new(
            (lang, part, settings),
            input,
            &corpus,
            &teachers,
            &test,
            &entries,
            &fitted,
        )?;
        let arms = [
            (&fitted, full.as_slice()),
            (&ablation, full_ablation.as_slice()),
        ];
        contract.export(dir, &evaluation, &arms, &bytes, || {
            let path = dir.join(ABLATION_REPORT);
            let path = path.to_str().ok_or("ablation report path must be UTF-8")?;
            {
                let grammar = serde_json::to_vec(&ablation.grammar).map_err(|e| e.to_string())?;
                let detail = with_genealogy(inspect(&ablation, &train, &test)?, capture)?;
                let root = json!({
                    "schema": 1, "build": super::build()?, "grammar": super::digest(&grammar),
                    "bundle_checksum":super::bundle_digest(&dir.join("ablation.gz"))?,
                    "input_fingerprint": input_fingerprint, "summary": summary, "detail": detail,
                });
                super::save(path, &root).map_err(|e| format!("{path}: {e}"))?;
            }
            // Inspect the baseline last so the caller can retain its grammar
            // fingerprint, without holding both detailed reports in memory.
            let detail = inspect(&fitted, &train, &test).and_then(|d| with_genealogy(d, report));
            if detail.is_err() {
                let _ = std::fs::remove_file(path);
            }
            detail
        })?
    } else {
        with_genealogy(inspect(&fitted, &train, &test)?, report)?
    };
    Ok(json!({"input_fingerprint": input_fingerprint, "summary": summary, "detail": detail}))
}

fn with_genealogy(mut detail: Value, report: Report) -> Result<Value, String> {
    detail
        .as_object_mut()
        .ok_or("screen inspect callback must return a JSON object")?
        .insert(
            "genealogy".into(),
            serde_json::to_value(report).map_err(|e| e.to_string())?,
        );
    Ok(detail)
}

fn guard_roster(entries: usize, cells_per_entry: usize) -> Result<(), String> {
    let cells = entries.saturating_mul(cells_per_entry);
    if entries > MAX_TEST_ENTRIES || cells > MAX_TEST_CELLS {
        return Err(format!(
            "screen roster has {entries} entries and {cells} full table cells (limits: {MAX_TEST_ENTRIES} entries, {MAX_TEST_CELLS} cells); use a smaller --n"
        ));
    }
    Ok(())
}

#[derive(Default)]
struct Digest(flexion_learn::Fnv);

impl std::io::Write for Digest {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.write(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Fingerprint {
    data: u64,
    training: u64,
}

/// Private identity, not a checksum for integrity or an anonymization mechanism.
fn fingerprint(
    (corpus, pool, teaching): (&Corpus<'_>, &Teach<'_>, &[&str]),
    (lang, part, shape, settings, n, deep): (
        &Language,
        &PartOfSpeech,
        &Shape,
        choose::Settings,
        usize,
        bool,
    ),
    (test, plans): (&Rows<'_>, &[Plan<'_>]),
) -> Result<Fingerprint, String> {
    let err = |e: serde_json::Error| e.to_string();
    let mut hash = Digest::default();
    hash.0.write(b"screen-training-v1\x1f");
    serde_json::to_writer(&mut hash, teaching).map_err(err)?;
    for (i, part) in lang.parts.iter().enumerate() {
        // Marks and relatives read across parts, even when there is no host POS.
        let rows: Vec<_> = pool.own(i).iter().map(|&l| (corpus.family(l), l)).collect();
        serde_json::to_writer(&mut hash, &(part.name, rows)).map_err(err)?;
    }
    let training = hash.0.finish();
    hash.0.write(b"\x1fscreen-input-v1\x1f");
    serde_json::to_writer(
        &mut hash,
        &(
            lang.name,
            part.name,
            TEACH,
            TEST,
            SIZES,
            n,
            deep,
            eval::GIVEN_POLICY,
            format!(
                "{settings:?}{shape:?}{:?}{:?}{:?}",
                lang.spelling, lang.features, lang.parts
            ),
        ),
    )
    .map_err(err)?;
    let asked: Vec<_> = test
        .iter()
        .map(|&(l, id)| (corpus.family(l), id, l))
        .collect();
    serde_json::to_writer(&mut hash, &asked).map_err(err)?;
    for plan in plans {
        serde_json::to_writer(&mut hash, &(plan.name, &plan.roster, &plan.eligible))
            .map_err(err)?;
    }
    Ok(Fingerprint {
        data: hash.0.finish(),
        training,
    })
}

fn validate_capture(report: &Report) -> Result<(), String> {
    let recorded = report.by_stage.values().map(|v| v.recorded).sum::<usize>();
    let omitted = report.by_stage.values().map(|v| v.omitted).sum::<usize>();
    if (report.fits_started, report.fits_finished) != (1, 1)
        || recorded != report.records.len()
        || recorded > report.limit
        || omitted != report.omitted
    {
        return Err("incomplete or inconsistent screen genealogy capture".into());
    }
    Ok(())
}

type Outcomes = [Vec<Outcome>];

struct Evaluation<'a> {
    refs: &'a [&'a Entry],
    plans: &'a [Plan<'a>],
    shape: &'a Shape,
    families: &'a [u64],
}

impl Evaluation<'_> {
    fn outcomes(&self, fit: &Learned<'_>) -> Result<Vec<Vec<Outcome>>, String> {
        let g = &fit.grammar;
        if g.lemma_cell != self.shape.lemma_cell || g.cells != self.shape.cells {
            return Err("learned shape changes the screen question contract".into());
        }
        self.plans
            .iter()
            .map(|plan| {
                plan.validate(eval::outcomes(
                    g,
                    &g.orthography,
                    self.shape.stated_length,
                    self.refs,
                    plan.mode,
                    &fit.seen,
                    |_| true,
                ))
            })
            .collect()
    }

    fn compare(
        &self,
        baseline: &Outcomes,
        ablation: &Outcomes,
        larger: Option<(&Outcomes, &Outcomes)>,
    ) -> Result<Vec<Value>, String> {
        if baseline.len() != self.plans.len() || ablation.len() != self.plans.len() {
            return Err("ablation modes differ from screen plan".into());
        }
        self.plans
            .iter()
            .zip(baseline.iter().zip(ablation))
            .enumerate()
            .map(|(j, (plan, (a, b)))| {
                same_roster(a, b)?;
                let saturation = larger
                    .map(|(large_a, large_b)| {
                        recoveries(
                            a,
                            b,
                            large_a.get(j).ok_or("missing largest baseline mode")?,
                            large_b.get(j).ok_or("missing largest ablation mode")?,
                            true,
                        )
                    })
                    .transpose()?;
                Ok(
                    json!({"mode": plan.name, "paired": paired(a, b, self.families),
                    "baseline": metrics(a, self.families), "ablation": metrics(b, self.families),
                    "small_fit_first_gains": saturation}),
                )
            })
            .collect()
    }
}

type Arm<'a, 's> = (&'a Learned<'s>, &'a Outcomes);
type PartBytes = Vec<(String, usize)>;

fn compression(arms: &[Arm<'_, '_>; 2], bytes: &[PartBytes; 2]) -> Value {
    let [a, b] = bytes
        .each_ref()
        .map(|files| files.iter().map(|(_, n)| n).sum::<usize>());
    json!({"metric": "generated part source bytes (not bundle, compiled size, or model codelength)",
        "baseline_bytes": a, "ablation_bytes": b, "ablation_minus_baseline_bytes": signed(a, b),
        "by_file": bytes, "stats": arms.each_ref().map(|(fit, _)| &fit.stats)})
}

struct BundleContract<'a> {
    lang: &'a Language,
    part: &'a PartOfSpeech,
    settings: choose::Settings,
    context: bundle::Context,
    inputs: bundle::Inputs,
    roster: Vec<bundle::Entry>,
}

impl<'a> BundleContract<'a> {
    fn new(
        (lang, part, settings): (&'a Language, &'a PartOfSpeech, choose::Settings),
        input: Fingerprint,
        corpus: &Corpus<'_>,
        teachers: &[&Lexeme],
        test: &Rows<'_>,
        entries: &[Entry],
        baseline: &Learned<'_>,
    ) -> Result<Self, String> {
        let words: Vec<_> = test.iter().map(|&(l, _)| l).collect();
        // Root membership is a baseline grouping, frozen for strict comparison.
        let on = flexion_train::pipeline::on_training(teachers, &baseline.grammar, &words);
        let roster = bundle::roster(
            corpus,
            &words,
            entries,
            &on,
            true,
            baseline.grammar.lemma_cell,
        )?;
        Ok(Self {
            lang,
            part,
            settings,
            roster,
            context: bundle::Context {
                fold: TEST,
                revision: flexion_train::saved::revision()?,
                data: input.data,
                training: input.training,
                options: format!(
                    "guarded screen-v1: {TEACH:?} teach, {TEST} scored; no calibration; baseline root groups"
                ),
            },
            inputs: bundle::Inputs::new(&to_entries(teachers.iter().copied()), None, &[])?,
        })
    }

    fn export<T>(
        &self,
        dir: &Path,
        eval: &Evaluation<'_>,
        arms: &[Arm<'_, '_>; 2],
        bytes: &[PartBytes; 2],
        finish: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        use std::fs::{self, OpenOptions};
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let cells = flexion_train::cells::Cells::new(self.lang, self.part)?;
        let mut created = Vec::new();
        let result = (|| {
            for ((name, &arm), sizes) in ["baseline.gz", "ablation.gz"]
                .into_iter()
                .zip(arms)
                .zip(bytes)
            {
                let path = dir.join(name);
                let mut options = OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let file = options
                    .open(&path)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                created.push(path);
                self.write_bundle(bundle::Writer::new(file), &cells, eval, arm, sizes)?;
            }
            finish()
        })();
        if result.is_err() {
            for path in created {
                let _ = fs::remove_file(path);
            }
        }
        result
    }

    fn write_bundle<W: std::io::Write>(
        &self,
        mut writer: bundle::Writer<W>,
        cells: &flexion_train::cells::Cells<'_>,
        eval: &Evaluation<'_>,
        (fit, out): Arm<'_, '_>,
        sizes: &PartBytes,
    ) -> Result<(), String> {
        writer.run(self.lang.name, self.settings, &self.context)?;
        writer.line(&Line::Part {
            name: self.part.name.into(),
            cells: flexion_train::print::cell_names(cells)?,
            citation: eval.shape.parts.clone(),
            inputs: Some(self.inputs.clone()),
        })?;
        writer.line(&Line::Entries {
            own: false,
            entries: self.roster.clone(),
        })?;
        let g = &fit.grammar;
        for (plan, outcome) in eval.plans.iter().zip(out) {
            writer.forms(Scope::of(plan.mode), &g.orthography, eval.refs, outcome)?;
        }
        writer.line(&Line::Bytes(sizes.clone()))?;
        let laws: Vec<_> = fit.laws.iter().map(ToString::to_string).collect();
        writer.line(&Line::Facts(bundle::PartFacts {
            sharpness: g.sharpness,
            trust: g.trust,
            stats: fit.stats.clone(),
            laws: laws.clone(),
            rules: g.paradigm.rules.len(),
            exceptions: g.paradigm.exceptions.len(),
            scored_stats: fit.stats.clone(),
            scored_laws: laws,
            complete: (0, 0),
            closed: self.part.closed(),
            citation: !eval.shape.parts.is_empty(),
            features: !self.part.inherent.is_empty(),
            stated: !eval.shape.stated_length.is_empty(),
            by_tenth: false,
            blocks: bundle::blocks(cells),
        }))?;
        writer.finish()?;
        Ok(())
    }
}

struct Plan<'a> {
    name: &'static str,
    mode: Input<'a>,
    baseline: Option<usize>,
    roster: Vec<Question>,
    eligible: Vec<bool>,
    availability: Value,
}

impl<'a> Plan<'a> {
    fn new(
        name: &'static str,
        mode: Input<'a>,
        baseline: Option<usize>,
        entries: &[&Entry],
        orth: &flexion::Orthography<'_>,
        lemma: Option<usize>,
    ) -> Self {
        let mut roster = Vec::new();
        let mut eligible = Vec::new();
        for (word, l) in entries.iter().enumerate() {
            let (typed, clues, available) = match mode {
                Input::Headword => (&l.lemma, vec![], true),
                Input::Full => (&l.full, vec![], true),
                Input::Features => (
                    &l.lemma,
                    vec![],
                    l.inherent
                        .iter()
                        .enumerate()
                        .any(|(i, &v)| v != u8::MAX && u8::try_from(i).is_ok()),
                ),
                Input::Citation(parts) => (
                    &l.full,
                    parts.to_vec(),
                    parts
                        .iter()
                        .all(|&c| l.cells.get(c).is_some_and(|f| !f.is_empty())),
                ),
                Input::Given(k) => match eval::given_cells(l, k, lemma) {
                    Some(parts) => (&l.full, parts, true),
                    None => {
                        eligible.push(false);
                        continue;
                    }
                },
            };
            eligible.push(available);
            roster.extend(l.cells.iter().enumerate().filter_map(|(cell, forms)| {
                let want = forms.first()?;
                (!clues.contains(&cell) && !eval::typed_back(orth, lemma, cell, want, typed))
                    .then_some((word, cell))
            }));
        }
        let available = eligible.iter().filter(|&&e| e).count();
        Self {
            name,
            mode,
            baseline,
            roster,
            eligible,
            availability: json!({
                "roster_entries": entries.len(), "clue_eligible_entries": available,
                "unavailable_entries": entries.len() - available,
            }),
        }
    }

    fn validate(&self, mut actual: Vec<Outcome>) -> Result<Vec<Outcome>, String> {
        if actual.iter().map(question).ne(self.roster.iter().copied()) {
            return Err(format!(
                "{} screen outcome roster mismatch (expected {} targets, got {})",
                self.name,
                self.roster.len(),
                actual.len()
            ));
        }
        actual.retain(|o| self.eligible.get(o.word) == Some(&true));
        Ok(actual)
    }
}

fn question(o: &Outcome) -> Question {
    (o.word, o.cell)
}

fn metrics(out: &[Outcome], ids: &[u64]) -> Value {
    let score = Score::of(out);
    let families = out
        .iter()
        .filter_map(|o| ids.get(o.word))
        .collect::<BTreeSet<_>>()
        .len();
    let gaps = out
        .iter()
        .filter(|o| o.error == Some(measure::Kind::Gap))
        .count();
    json!({"entries": score.words, "families": families, "targets": score.forms,
        "first": score.right, "top3": score.top3, "any_rank": score.among,
        "no_answer": gaps, "calibration_bins": score.bins})
}

/// Inputs already passed their own exact-roster checks. Intersect *only*
/// here, for intentionally different input modes, never to hide lost rows.
fn matched<'a>(
    a: &'a [Outcome],
    b: &'a [Outcome],
) -> impl Iterator<Item = (&'a Outcome, &'a Outcome)> {
    let mut right = b.iter().peekable();
    a.iter().filter_map(move |left| {
        while right.peek().is_some_and(|r| question(r) < question(left)) {
            right.next();
        }
        if right.peek().is_some_and(|r| question(r) == question(left)) {
            right.next().map(|r| (left, r))
        } else {
            None
        }
    })
}

fn state(o: &Outcome) -> usize {
    match o.rank {
        Some(0) => 0,
        Some(_) => 1,
        None => 2,
    }
}

fn signed(a: usize, b: usize) -> i128 {
    b as i128 - a as i128
}

#[allow(clippy::cast_precision_loss)]
fn paired(a: &[Outcome], b: &[Outcome], ids: &[u64]) -> Value {
    let mut transition = [[0usize; 3]; 3];
    let mut top3 = [0usize; 2];
    let mut no_answer = [0usize; 2];
    let mut families = BTreeMap::<_, measure::Paired>::new();
    let mut entries = BTreeMap::<_, measure::Paired>::new();
    let mut affected = BTreeSet::new();
    for (x, y) in matched(a, b) {
        for ((top3, gaps), answer) in top3.iter_mut().zip(&mut no_answer).zip([x, y]) {
            *top3 += usize::from(answer.rank.is_some_and(|r| r < 3));
            *gaps += usize::from(answer.error == Some(measure::Kind::Gap));
        }
        if let Some(slot) = transition
            .get_mut(state(x))
            .and_then(|row| row.get_mut(state(y)))
        {
            *slot += 1;
        }
        if let Some(id) = ids.get(x.word) {
            if x.right() != y.right() {
                affected.insert(id);
            }
            for row in [
                families.entry(id).or_default(),
                entries.entry(x.word).or_default(),
            ] {
                row.forms += 1;
                row.a += usize::from(x.right());
                row.b += usize::from(y.right());
            }
        }
    }
    let [
        [both_first, first_lower, first_absent],
        [lower_first, both_lower, lower_absent],
        [absent_first, absent_lower, _],
    ] = transition;
    let common: usize = transition.iter().flatten().sum();
    let fixes = lower_first + absent_first;
    let breaks = first_lower + first_absent;
    let blocks: Vec<_> = families.into_values().collect();
    let mut winners: Vec<_> = blocks
        .iter()
        .map(|c| (signed(c.a, c.b), c.forms))
        .filter(|&(net, _)| net > 0)
        .collect();
    // Ties prefer the winner with more targets; IDs never leave the screen.
    winners.sort_unstable_by(|a, b| b.cmp(a));
    let ci = (!blocks.is_empty()).then(|| {
        let c = measure::compare(&blocks);
        [c.low, c.high]
    });
    let entry_delta = (!entries.is_empty()).then(|| {
        entries
            .values()
            .map(|c| signed(c.a, c.b) as f64 / c.forms as f64)
            .sum::<f64>()
            / entries.len() as f64
    });
    let form_delta = (common != 0).then(|| signed(breaks, fixes) as f64 / common as f64);
    let (biggest, biggest_targets) = winners.first().copied().unwrap_or_default();
    let net_without = signed(breaks, fixes) - biggest;
    let targets_without = common - biggest_targets;
    json!({"matched_targets": common, "matched_entries": entries.len(), "matched_families": blocks.len(),
        "baseline_only_targets": a.len() - common, "candidate_only_targets": b.len() - common,
        "first": [both_first + breaks, both_first + fixes], "top3": top3,
        "any_rank": [both_first + breaks + lower_first + both_lower + lower_absent,
            both_first + fixes + first_lower + both_lower + absent_lower],
        "no_answer": no_answer, "arm_order": ["baseline", "candidate"],
        "fixes": fixes, "breaks": breaks, "net": signed(breaks, fixes), "families_with_fix_or_break": affected.len(),
        "absent_to_first": absent_first, "first_to_absent": first_absent,
        "states": ["first", "lower", "absent"], "transitions": transition,
        "form_delta": form_delta, "entry_delta": entry_delta, "family_bootstrap_95": ci,
        "largest_family_net_gain": biggest, "top5_family_net_gain": winners.iter().take(5).map(|&(net, _)| net).sum::<i128>(),
        "net_without_largest_winner": net_without, "targets_without_largest_winner": targets_without,
        "form_delta_without_largest_winner": (targets_without > 0).then(|| net_without as f64 / targets_without as f64)})
}

fn same_roster(a: &[Outcome], b: &[Outcome]) -> Result<(), String> {
    if a.iter().map(question).eq(b.iter().map(question)) {
        Ok(())
    } else {
        Err("same-mode targets differ across screen fits".into())
    }
}

fn recoveries(
    small_base: &[Outcome],
    small: &[Outcome],
    big_base: &[Outcome],
    big: &[Outcome],
    include_lower: bool,
) -> Result<Value, String> {
    // Verify the two matches contain the same targets before zipping.
    same_roster(small_base, big_base)?;
    same_roster(small, big)?;
    let mut by_larger_baseline = [0usize; 3];
    let mut still_new_first = 0;
    for ((a, b), (c, d)) in matched(small_base, small).zip(matched(big_base, big)) {
        if b.right() && (a.rank.is_none() || (include_lower && !a.right())) {
            if let Some(n) = by_larger_baseline.get_mut(state(c)) {
                *n += 1;
            }
            still_new_first += usize::from(!c.right() && d.right());
        }
    }
    let [absorbed, lower, absent] = by_larger_baseline;
    Ok(
        json!({"total": absorbed + lower + absent, "larger_baseline_first": absorbed,
        "larger_baseline_lower": lower, "larger_baseline_absent": absent,
        "still_new_first_in_larger_candidate": still_new_first}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion_train::spec::{Group, Hooks, Spelling, TagPolicy};

    fn fixture() -> (Language, Vec<PosData>) {
        struct Plain;
        impl Hooks for Plain {}
        let groups = ["citation", "oblique", "plural", "collective", "partitive"];
        let lang = Language {
            name: "invented",
            display: "Invented",
            wiktionary: "invented",
            version: "0.0.0",
            description: "",
            features: vec![],
            parts: vec![PartOfSpeech {
                name: "noun",
                wiktionary: vec!["noun"],
                groups: groups
                    .into_iter()
                    .map(|name| Group {
                        name,
                        ..Group::default()
                    })
                    .collect(),
                lemma: Some(("citation", vec![])),
                citation: vec![("oblique", vec![])],
                ..PartOfSpeech::default()
            }],
            spelling: Spelling {
                vowels: "aiuā",
                fold: vec![('ā', 'a')],
                ..Spelling::default()
            },
            tags: TagPolicy::default(),
            hooks: Box::new(Plain),
            extra: None,
            readme_intro: "",
            nonce: vec![],
            editions: vec![],
        };
        let lexemes = ('b'..='z')
            .flat_map(|a| ('b'..='g').map(move |b| (a, b)))
            .enumerate()
            .flat_map(|(i, (a, b))| {
                let key = format!("k{a}a{b}u");
                let forms = |stem: &str| {
                    ["u", "am", "as", "an", "at"]
                        .into_iter()
                        .enumerate()
                        .map(|(j, ending)| {
                            if i % 7 == 0 && j == 1 {
                                vec![]
                            } else {
                                vec![format!("{stem}{ending}")]
                            }
                        })
                        .collect()
                };
                let stem = format!("k{a}ā{b}");
                let noun = Lexeme {
                    lemma: key.clone(),
                    full: format!("{stem}u"),
                    key: key.clone(),
                    cells: forms(&stem),
                    inherent: vec![],
                    order: i * 3,
                    senses: 1,
                    source: 0,
                    vulgar: false,
                    of: flexion_train::extract::Of::Own,
                    editors: Default::default(),
                    links: vec![],
                };
                let sibling = Lexeme {
                    key: format!("z{key}"),
                    lemma: format!("z{key}"),
                    full: format!("z{stem}u"),
                    cells: forms(&format!("z{stem}")),
                    order: i * 3 + 1,
                    links: vec![key],
                    ..noun.clone()
                };
                let edition = Lexeme {
                    source: 1,
                    order: i * 3 + 2,
                    ..noun.clone()
                };
                [noun, sibling, edition]
            })
            .collect();
        (
            lang,
            vec![PosData {
                lexemes,
                ..PosData::default()
            }],
        )
    }

    #[test]
    fn guarded_curve_keeps_the_same_roster_and_ignores_reserved_labels() -> Result<(), String> {
        let (lang, mut data) = fixture();
        let part = lang.parts.first().ok_or("missing fixture part")?;
        let corpus = Corpus::new(&lang, &data)?;
        let first = screen(
            &lang,
            (0, part),
            &data,
            3,
            true,
            None,
            |fit, train, test| {
                assert!(train.iter().all(|(l, _)| TEACH.contains(&corpus.tenth(l))));
                assert!(
                    test.iter()
                        .all(|(l, _)| l.source == 0 && corpus.tenth(l) == TEST)
                );
                let training: BTreeSet<_> = train.iter().map(|(_, id)| id).collect();
                let testing: BTreeSet<_> = test.iter().map(|(_, id)| id).collect();
                assert!(training.is_disjoint(&testing));
                assert_eq!(test.len(), 6); // three families, both main entries in each
                assert_eq!(testing.len(), 3);
                let entries = to_entries(test.iter().map(|&(l, _)| l));
                let refs: Vec<_> = entries.iter().collect();
                let out = eval::outcomes(
                    &fit.grammar,
                    &fit.grammar.orthography,
                    "",
                    &refs,
                    Input::Headword,
                    &fit.seen,
                    |_| true,
                );
                Ok(json!({"first": Score::of(&out).right}))
            },
        )?;
        let curve = first
            .pointer("/summary/curve")
            .and_then(Value::as_array)
            .ok_or("no curve")?;
        assert!(
            curve
                .iter()
                .map(|p| p.get("percent").and_then(Value::as_u64))
                .eq(SIZES.map(|p| Some(p as u64)))
        );
        let fits: Vec<_> = curve.iter().filter_map(|p| p.pointer("/modes/0")).collect();
        let largest = fits.last().ok_or("no largest fit")?;
        assert_eq!(
            largest.pointer("/eligible/first"),
            first.pointer("/detail/first")
        );
        assert_eq!(
            first.pointer("/detail/genealogy/ablate"),
            Some(&json!(false))
        );
        assert_eq!(
            first.pointer("/summary/stage/status"),
            Some(&json!("complete"))
        );
        assert_eq!(
            largest.get("eligible"),
            first.pointer("/summary/stage/modes/0/baseline")
        );
        assert!(
            fits.iter()
                .all(|m| m.pointer("/eligible/targets") == largest.pointer("/eligible/targets"))
        );
        assert!(fits.iter().rev().skip(1).all(|m| {
            m.pointer("/to_full_fit/baseline_only_targets") == Some(&json!(0))
                && m.pointer("/to_full_fit/candidate_only_targets") == Some(&json!(0))
        }));
        // Perturb only the labels in the reserved folds. Nonce labels aren't
        // page keys, so the official family graph stays fixed.
        let reserved: BTreeSet<_> = data
            .iter()
            .flat_map(|p| &p.lexemes)
            .filter(|l| !TEACH.contains(&corpus.tenth(l)) && corpus.tenth(l) != TEST)
            .map(|l| l.key.clone())
            .collect();
        for l in data
            .iter_mut()
            .flat_map(|p| &mut p.lexemes)
            .filter(|l| reserved.contains(&l.key))
        {
            for cell in l.cells.iter_mut().skip(1) {
                *cell = vec!["mutation".into()];
            }
        }
        let mut calls = 0;
        let second = screen(&lang, (0, part), &data, 3, true, None, |_, _, _| {
            calls += 1;
            Ok(json!({}))
        })?;
        assert_eq!(calls, 1);
        assert_eq!(
            first.get("input_fingerprint"),
            second.get("input_fingerprint")
        );
        assert_eq!(first.get("summary"), second.get("summary"));
        assert!(curve.iter().take(SIZES.len() - 1).any(|point| {
            point["ablation"]["substitutions_prevented"]
                .as_u64()
                .is_some_and(|n| n > 0)
        }));
        for point in curve {
            let modes = point["modes"].as_array().ok_or("missing curve modes")?;
            let ablations = point["ablation"]["modes"]
                .as_array()
                .ok_or("missing curve ablation modes")?;
            assert_eq!(modes.len(), ablations.len());
            for (mode, arm) in modes.iter().zip(ablations) {
                assert_eq!(arm["mode"], mode["mode"]);
                assert_eq!(arm["baseline"], mode["eligible"]);
                assert_eq!(
                    arm["paired"]["matched_targets"],
                    mode["eligible"]["targets"]
                );
                assert_eq!(arm["paired"]["baseline_only_targets"], 0);
                assert_eq!(arm["paired"]["candidate_only_targets"], 0);
                if point["percent"] != 100 {
                    assert_eq!(
                        arm["small_fit_first_gains"]["total"],
                        arm["paired"]["fixes"]
                    );
                }
            }
        }
        let quick = screen(&lang, (0, part), &data, 3, false, None, |_, _, _| {
            Ok(json!({}))
        })?;
        let mut deep_full = curve.last().ok_or("missing largest point")?.clone();
        deep_full
            .as_object_mut()
            .ok_or("expected point object")?
            .remove("ablation");
        assert_eq!(Some(&deep_full), quick.pointer("/summary/curve/0"));
        assert_eq!(
            quick.pointer("/summary/stage/status"),
            Some(&json!("not_run"))
        );
        assert_ne!(
            first.get("input_fingerprint"),
            quick.get("input_fingerprint")
        );
        Ok(())
    }

    #[test]
    fn fingerprint_tracks_teaching_from_other_parts() -> Result<(), String> {
        let (mut lang, mut data) = fixture();
        let mut marks_part = lang.parts.first().ok_or("missing fixture part")?.clone();
        marks_part.name = "other";
        lang.parts.push(marks_part);
        let other = data.first().ok_or("missing fixture data")?.lexemes.clone();
        data.push(PosData {
            lexemes: other,
            ..PosData::default()
        });
        let part = lang.parts.first().ok_or("missing primary part")?;
        let fingerprint = |data: &[PosData]| {
            screen(&lang, (0, part), data, 3, false, None, |_, _, _| {
                Ok(json!({}))
            })?
            .get("input_fingerprint")
            .cloned()
            .ok_or_else(|| "missing input fingerprint".to_string())
        };
        let first = fingerprint(&data)?;
        let corpus = Corpus::new(&lang, &data)?;
        let at = data
            .last()
            .and_then(|part| {
                part.lexemes
                    .iter()
                    .position(|l| TEACH.contains(&corpus.tenth(l)))
            })
            .ok_or("missing auxiliary teaching row")?;
        let row = data
            .last_mut()
            .and_then(|part| part.lexemes.get_mut(at))
            .ok_or("missing auxiliary teaching row")?;
        row.full.push('a');
        assert_ne!(first, fingerprint(&data)?);
        Ok(())
    }

    #[test]
    fn stage_export_is_strictly_paired_and_baseline_matches_uncaptured_fit() -> Result<(), String> {
        let (lang, data) = fixture();
        let part = lang.parts.first().ok_or("missing fixture part")?;
        let corpus = Corpus::new(&lang, &data)?;
        let views = corpus.split(TEST)?;
        let teach = views.train().only(|l| TEACH.contains(&corpus.tenth(l)));
        let settings = choose::Settings::default();
        let script = Script::new(&lang.spelling);
        let orth = script.orthography();
        let marks = flexion_train::marks(&lang, &orth, &teach, settings)?;
        let ordinary =
            flexion_train::learn_part(&lang, part, &teach, orth, marks.as_ref(), settings)?;
        let dir = std::env::temp_dir().join(format!("obs11947-stage-pair-{}", std::process::id()));
        std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
        struct Scratch(std::path::PathBuf);
        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let scratch = Scratch(dir);
        let mut headword = Vec::new();
        let mut callback_grammars = Vec::new();
        let mut callback_rosters = Vec::new();
        let report = screen(
            &lang,
            (0, part),
            &data,
            3,
            true,
            Some(&scratch.0),
            |fit, train, test| {
                let grammar = serde_json::to_vec(&fit.grammar).map_err(|e| e.to_string())?;
                callback_grammars.push(super::super::digest(&grammar));
                callback_rosters.push((
                    train
                        .iter()
                        .map(|(l, id)| (l.order, *id))
                        .collect::<Vec<_>>(),
                    test.iter()
                        .map(|(l, id)| (l.order, *id))
                        .collect::<Vec<_>>(),
                ));
                if callback_grammars.len() == 2 {
                    assert_eq!(
                        serde_json::to_value(fit).unwrap(),
                        serde_json::to_value(&ordinary).unwrap()
                    );
                    let entries = to_entries(test.iter().map(|&(l, _)| l));
                    let refs: Vec<_> = entries.iter().collect();
                    headword = eval::outcomes(
                        &ordinary.grammar,
                        &orth,
                        &script.stated_length,
                        &refs,
                        Input::Headword,
                        &ordinary.seen,
                        |_| true,
                    );
                }
                Ok(super::super::replay::inspect(fit, test, false, None)?.0)
            },
        )?;
        let sidecar = scratch.0.join(ABLATION_REPORT);
        let sidecar_path = sidecar.to_str().ok_or("non-UTF-8 fixture path")?;
        let candidate = super::super::load(sidecar_path)?;
        let [candidate_grammar, baseline_grammar] = callback_grammars.as_slice() else {
            return Err("expected exactly two inspection callbacks".into());
        };
        assert_ne!(candidate_grammar, baseline_grammar);
        assert_eq!(callback_rosters.first(), callback_rosters.last());
        assert_eq!(candidate["grammar"], json!(candidate_grammar));
        assert_eq!(candidate["build"], json!(super::super::build()?));
        assert_eq!(candidate["summary"], report["summary"]);
        assert_eq!(candidate["input_fingerprint"], report["input_fingerprint"]);
        assert_eq!(candidate["detail"]["genealogy"]["ablate"], true);
        assert_eq!(
            candidate["detail"]["genealogy"]["substitutions_prevented"],
            report["summary"]["stage"]["substitutions_prevented"]
        );
        assert!(
            candidate["detail"]["genealogy"]["records"]
                .as_array()
                .is_some_and(|rows| !rows.is_empty())
        );
        let mut baseline_report = report.clone();
        baseline_report["grammar"] = json!(baseline_grammar);
        baseline_report["build"] = candidate["build"].clone();
        baseline_report["schema"] = candidate["schema"].clone();
        super::super::view::why(&baseline_report, &candidate)?;
        let baseline = scratch.0.join("baseline.gz");
        let ablation = scratch.0.join("ablation.gz");
        assert!(super::super::comparison_report(sidecar_path, Some(&baseline)).is_err());
        baseline_report["bundle_checksum"] = json!(super::super::bundle_digest(&baseline)?);
        super::super::save(
            baseline.with_extension("json").to_str().unwrap(),
            &baseline_report,
        )?;
        super::super::explain(&baseline, &ablation, None)?;
        let read = |path: &Path| -> Result<Vec<Outcome>, String> {
            let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
            Ok(bundle::lines(file)
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .filter_map(|line| match line {
                    Line::Form {
                        scope: Scope::Headword,
                        outcome,
                        ..
                    } => Some(outcome),
                    _ => None,
                })
                .collect())
        };
        let exported = read(&baseline)?;
        let changed = read(&ablation)?;
        assert_eq!(headword, exported);
        same_roster(&exported, &changed)?;
        let fixes = exported
            .iter()
            .zip(&changed)
            .filter(|(a, b)| !a.right() && b.right())
            .count();
        let breaks = exported
            .iter()
            .zip(&changed)
            .filter(|(a, b)| a.right() && !b.right())
            .count();
        let stage = report.pointer("/summary/stage").ok_or("missing stage")?;
        assert_eq!(stage.pointer("/modes/0/paired/fixes"), Some(&json!(fixes)));
        assert_eq!(
            stage.pointer("/modes/0/paired/breaks"),
            Some(&json!(breaks))
        );
        assert!(
            stage
                .get("substitutions_prevented")
                .and_then(Value::as_u64)
                .is_some_and(|n| n > 0)
        );
        let sizes = stage.get("compression").ok_or("missing compression")?;
        let a = sizes
            .get("baseline_bytes")
            .and_then(Value::as_i64)
            .ok_or("missing baseline bytes")?;
        let b = sizes
            .get("ablation_bytes")
            .and_then(Value::as_i64)
            .ok_or("missing ablation bytes")?;
        assert_ne!(a, b);
        assert_eq!(
            sizes.get("ablation_minus_baseline_bytes"),
            Some(&json!(b - a))
        );
        assert!(
            screen(
                &lang,
                (0, part),
                &data,
                3,
                true,
                Some(&scratch.0),
                |_, _, _| Ok(json!({}))
            )
            .is_err()
        );
        assert_eq!(read(&baseline)?, exported);
        assert_eq!(read(&ablation)?, changed);
        for path in [&baseline, &ablation] {
            std::fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        assert!(
            screen(
                &lang,
                (0, part),
                &data,
                3,
                true,
                Some(&scratch.0),
                |_, _, _| Ok(json!({}))
            )
            .is_err()
        );
        assert!(!baseline.exists() && !ablation.exists());
        assert_eq!(super::super::load(sidecar_path)?, candidate);
        Ok(())
    }

    #[test]
    fn oversized_family_is_rejected_as_a_whole() -> Result<(), String> {
        let (lang, mut data) = fixture();
        let part = lang.parts.first().ok_or("missing fixture part")?;
        let corpus = Corpus::new(&lang, &data)?;
        let views = corpus.split(TEST)?;
        let word = views
            .test()
            .own(0)
            .first()
            .ok_or("missing fixture test row")?;
        let root = corpus.family(word).to_owned();
        let word = (*word).clone();
        let lexemes = &mut data.first_mut().ok_or("missing fixture data")?.lexemes;
        lexemes.extend((0..129).map(|i| Lexeme {
            key: format!("zzzz{i}"),
            order: 1000 + i,
            links: vec![root.clone()],
            ..word.clone()
        }));
        let err = screen(&lang, (0, part), &data, 128, true, None, |_, _, _| {
            Err("oversized screen reached inspect".into())
        })
        .unwrap_err();
        assert!(err.contains("smaller --n"), "{err}");
        Ok(())
    }

    #[test]
    fn roster_limit_counts_full_tables_not_scored_targets() {
        assert!(guard_roster(128, 250).is_ok());
        assert!(guard_roster(1, 32_000).is_ok());
        for (entries, cells) in [(129, 1), (128, 251), (1, 32_001), (2, usize::MAX)] {
            assert!(
                guard_roster(entries, cells)
                    .unwrap_err()
                    .contains("smaller --n")
            );
        }
    }

    fn outcome(cell: usize, rank: Option<usize>) -> Outcome {
        Outcome {
            word: 0,
            cell,
            rank,
            top: 1.0,
            probability: 0.0,
            letters: false,
            seen: false,
            lemma: false,
            any: rank == Some(0),
            bits: 0.0,
            error: None,
            accentless: false,
            compatible: false,
            compatible_letters: false,
        }
    }

    #[test]
    fn strict_rosters_and_saturation_resolve_all_transition_counts() -> Result<(), String> {
        let small = [
            outcome(1, None),
            outcome(2, None),
            outcome(3, Some(0)),
            outcome(4, Some(1)),
        ];
        let supplied = [outcome(1, Some(0)), outcome(2, Some(0)), outcome(3, None)];
        let large = [
            outcome(1, Some(0)),
            outcome(2, None),
            outcome(3, Some(0)),
            outcome(4, Some(0)),
        ];
        let plan = Plan {
            name: "given",
            mode: Input::Given(1),
            baseline: Some(1),
            roster: supplied.iter().map(question).collect(),
            eligible: vec![true],
            availability: Value::Null,
        };
        assert!(plan.validate(supplied.to_vec()).is_ok());
        assert!(
            plan.validate(supplied.iter().skip(1).cloned().collect())
                .is_err()
        );
        assert!(
            plan.validate(supplied.iter().rev().cloned().collect())
                .is_err()
        );
        let change = paired(&small, &supplied, &[0]);
        assert_eq!(change.get("matched_targets"), Some(&json!(3)));
        assert_eq!(change.get("baseline_only_targets"), Some(&json!(1)));
        assert_eq!(change.get("fixes"), Some(&json!(2)));
        assert_eq!(change.get("breaks"), Some(&json!(1)));
        assert_eq!(change.get("first_to_absent"), Some(&json!(1)));
        assert!(recoveries(&small, &supplied, &large, &[], false).is_err());
        let saturated = recoveries(&small, &supplied, &large, &supplied, false)?;
        assert_eq!(saturated.get("total"), change.get("absent_to_first"));
        assert_eq!(saturated.get("larger_baseline_first"), Some(&json!(1)));
        assert_eq!(saturated.get("larger_baseline_absent"), Some(&json!(1)));
        assert_eq!(
            saturated.get("still_new_first_in_larger_candidate"),
            Some(&json!(1))
        );
        let intervention = [
            outcome(1, Some(0)),
            outcome(2, Some(0)),
            outcome(3, None),
            outcome(4, Some(0)),
        ];
        let first_gains = recoveries(&small, &intervention, &large, &intervention, true)?;
        assert_eq!(first_gains["total"], 3);
        assert_eq!(first_gains["larger_baseline_first"], 2);
        assert_eq!(first_gains["still_new_first_in_larger_candidate"], 1);
        Ok(())
    }
}
