//! Cross-fitted selection with independent symbolic proposals. Only the five
//! teaching folds supply supervised lists. At prediction time the selector
//! receives spellings, requests and model outputs, never reference forms.
use super::{Data, FOLDS, Row as TaskRow, lemma_key, nfc, read_queries, screen, script, write_new};
use select::{Beam, List, Support};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs::File, io::Write, path::Path};

mod analogy;
mod bridge;
mod cascade;
mod class;
mod constituent;
mod mosaic;
mod paradigm;
mod pilot;
mod program;
mod select;
mod span;
mod stability;
mod template;

pub(crate) use pilot::pilot_predict;

type Word = Vec<char>;
struct Row {
    x: Word,
    b: String,
    y: Word,
}

type Generator = fn(&[&Row], &[Row]) -> Vec<Word>;
const GENERATORS: &[Generator; 7] = &[
    template::fit,
    span::fit,
    class::fit,
    analogy::fit,
    program::fit,
    paradigm::fit,
    bridge::fit,
];

// These sources may corroborate repaired answers but never supply new
// candidates or emissions to the mosaic beam.
const WITNESSES: &[Generator; 2] = &[cascade::fit, constituent::fit];

fn proposals(fit: &[&TaskRow], held: &[&TaskRow]) -> Result<Vec<Vec<String>>, String> {
    let training: Vec<_> = fit
        .iter()
        .map(|r| Row {
            x: r.lemma.chars().collect(),
            b: r.bundle.canonical.clone(),
            y: r.form.chars().collect(),
        })
        .collect();
    let refs: Vec<_> = training.iter().collect();
    let questions: Vec<_> = held
        .iter()
        .map(|r| Row {
            x: r.lemma.chars().collect(),
            b: r.bundle.canonical.clone(),
            y: vec![],
        })
        .collect();
    let mut results = vec![Vec::with_capacity(GENERATORS.len() + WITNESSES.len()); questions.len()];
    for generate in GENERATORS.iter().chain(WITNESSES) {
        let forms = generate(&refs, &questions);
        if forms.len() != questions.len() {
            return Err("incomplete generator output".into());
        }
        for (out, form) in results.iter_mut().zip(forms) {
            out.push(nfc(&form.into_iter().collect::<String>()));
        }
    }
    Ok(results)
}

fn read(dir: &Path, code: &str, phase: &str) -> Result<Value, String> {
    let path = dir.join(format!("{code}.{phase}.json"));
    let file = File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut root: Value =
        serde_json::from_reader(std::io::BufReader::new(file)).map_err(|e| e.to_string())?;
    if root.get("code").and_then(Value::as_str) != Some(code)
        || root.get("phase").and_then(Value::as_str) != Some(phase)
    {
        return Err(format!("wrong report: {}", path.display()));
    }
    root.get_mut("report")
        .map(Value::take)
        .ok_or_else(|| format!("missing report: {}", path.display()))
}

fn lists(
    data: &Data,
    fit: &[&TaskRow],
    held: &[&TaskRow],
    report: &Value,
) -> Result<Vec<Option<List>>, String> {
    candidate_lists(&data.spelling, fit, held, report)
}

fn candidate_lists(
    spelling: &script::Spelling,
    fit: &[&TaskRow],
    held: &[&TaskRow],
    report: &Value,
) -> Result<Vec<Option<List>>, String> {
    let base = script::Script::new(spelling);
    let rows = report["rows"].as_array().ok_or("missing report rows")?;
    if report["fit_rows"] != fit.len() || rows.len() != held.len() {
        return Err("wrong fit or prediction roster size".into());
    }
    let support = Support::fit(
        fit.iter()
            .map(|r| (r.lemma.as_str(), &r.bundle, r.form.as_str())),
    );
    let extra = proposals(fit, held)?;
    rows.iter()
        .zip(held)
        .zip(extra)
        .enumerate()
        .map(|(i, ((r, q), forms))| {
            let key = lemma_key(base.orthography(), &q.lemma);
            if r["key"] != key || r["lemma"] != q.lemma || r["bundle"] != q.bundle.canonical {
                return Err(format!("question mismatch at row {i}"));
            }
            let beams: [Beam; 2] =
                serde_json::from_value(r["beams"].clone()).map_err(|e| e.to_string())?;
            let Some(answer) = r.get("answer").ok_or("missing answer")?.as_str() else {
                return Ok(None);
            };
            let vote = r["pre_repair"].as_str().unwrap_or(answer);
            let candidates = r["candidates"].as_object().ok_or("missing candidates")?;
            let repair = |y: &str| {
                candidates
                    .get(y)
                    .and_then(|c| c["repaired"].as_str())
                    .or_else(|| (y == vote).then_some(answer))
                    .map(str::to_owned)
            };
            if repair(vote).as_deref() != Some(answer) {
                return Err(format!("repair mismatch at row {i}"));
            }
            Ok(Some(List::new(
                &key,
                &q.lemma,
                &q.bundle,
                r["incumbent"].as_str(),
                vote,
                &beams,
                &forms,
                &support,
                repair,
            )))
        })
        .collect()
}

// Discovery generated teaching proposals in fold order, retaining input
// order within each fold. Online updates make that ordering significant.
fn discovery(data: &Data) -> impl Iterator<Item = (usize, &TaskRow)> {
    (0..FOLDS).flat_map(move |fold| {
        data.train
            .iter()
            .zip(&data.folds)
            .filter_map(move |(row, k)| (*k == Some(fold)).then_some((fold, row)))
    })
}

fn training(data: &Data, code: &str, dir: &Path) -> Result<Vec<(List, String)>, String> {
    let mut train = vec![];
    for fold in 0..FOLDS {
        let report = read(dir, code, &format!("fold{fold}"))?;
        let (mut fit, mut held) = (vec![], vec![]);
        for (assigned, row) in discovery(data) {
            if assigned == fold {
                held.push(row);
            } else {
                fit.push(row);
            }
        }
        for (list, q) in lists(data, &fit, &held, &report)?.into_iter().zip(held) {
            if let Some(list) = list {
                train.push((list, q.form.clone()));
            }
        }
    }
    Ok(train)
}

fn answers(
    train: &[(List, String)],
    lists: &[Option<List>],
) -> Result<Vec<Option<String>>, String> {
    let questions: Vec<_> = lists.iter().flatten().collect();
    let mut predictions = select::predict(train, &questions).into_iter();
    lists
        .iter()
        .map(|list| {
            if list.is_some() {
                predictions
                    .next()
                    .map(Some)
                    .ok_or_else(|| "missing decision".into())
            } else {
                Ok(None)
            }
        })
        .collect()
}

pub(super) fn evaluate(
    data: &Data,
    code: &str,
    dir: &Path,
    phase: &str,
    path: &Path,
) -> Result<(), String> {
    let full = !phase.ends_with("-reduced");
    let report = read(dir, code, if full { "full" } else { "dev" })?;
    let fit: Vec<_> = if full {
        data.train.iter().collect()
    } else {
        discovery(data).map(|(_, row)| row).collect()
    };
    let held: Vec<_> = data.dev.iter().collect();
    let train = training(data, code, dir)?;
    let options = lists(data, &fit, &held, &report)?;
    let (out, available) = if phase.starts_with("stability") {
        let decisions = stability::stable(data, &train, &options, &data.dev, full)?;
        let count = decisions
            .iter()
            .zip(&options)
            .zip(&held)
            .filter(|((d, list), r)| {
                list.as_ref().is_some_and(|l| l.contains(&r.form))
                    || d.omissions.iter().flatten().any(|y| y == &r.form)
            })
            .count();
        let out = decisions.into_iter().map(|d| d.answer).collect();
        (out, Some(count))
    } else {
        (answers(&train, &options)?, None)
    };
    let covered = options
        .iter()
        .zip(&held)
        .filter(|(list, r)| list.as_ref().is_some_and(|l| l.contains(&r.form)))
        .count();
    let correct = out
        .iter()
        .zip(&held)
        .filter(|(a, r)| a.as_ref() == Some(&r.form))
        .count();
    let mut result = json!({
        "code": code, "phase": phase, "fit_rows": fit.len(),
        "answers": out, "correct": correct, "covered": covered,
    });
    if let Some(count) = available {
        let fields = result.as_object_mut().ok_or("invalid ensemble report")?;
        fields.insert("available".into(), json!(count));
    }
    write_new(path, &result)?;
    println!("{code} {phase}: {correct}/{}", held.len());
    Ok(())
}

pub(super) fn predict(
    data: &Data,
    code: &str,
    dir: &Path,
    questions: &Path,
    out: &Path,
    use_stability: bool,
) -> Result<(), String> {
    let base = script::Script::new(&data.spelling);
    let taught: BTreeSet<_> = data
        .train
        .iter()
        .map(|r| lemma_key(base.orthography(), &r.lemma))
        .collect();
    let mut rows = vec![];
    for (lemma, bundle, raw) in read_queries(questions)? {
        if taught.contains(&lemma_key(base.orthography(), &lemma)) {
            return Err("query overlaps training".into());
        }
        rows.push(TaskRow {
            lemma,
            bundle,
            raw,
            form: String::new(),
            unencodable: false,
        });
    }
    if out.exists() {
        return Err("output already exists".into());
    }
    let train = training(data, code, dir)?;
    let report = screen(&data.spelling, &data.train, &rows, false)?;
    let fit: Vec<_> = data.train.iter().collect();
    let held: Vec<_> = rows.iter().collect();
    let options = lists(data, &fit, &held, &report)?;
    let predictions = if use_stability {
        stability::stable(data, &train, &options, &rows, true)?
            .into_iter()
            .map(|d| d.answer)
            .collect()
    } else {
        answers(&train, &options)?
    };
    let mut file = File::create_new(out).map_err(|e| e.to_string())?;
    for (row, prediction) in rows.iter().zip(predictions) {
        writeln!(
            file,
            "{}\t{}\t{}",
            row.lemma,
            row.raw,
            prediction.as_deref().unwrap_or_default()
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}
