//! Private, opt-in System B experiments. Only pinned training and development
//! files are addressable by the benchmark command. The separate dictionary
//! pilot accepts in-memory paradigms only. Neither scores the transfer block.
use super::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::io::Write;
use transducer::probe;

mod ensemble;
pub(crate) use ensemble::pilot_predict;

const PINS: &str = include_str!("../../../rewrite/baseline-sig23-inputs.sha256");
const FOLDS: usize = 5;
const USAGE: &str = "cargo research sig23 freeze DIR | sig23 (dev|full|paths|fold0..fold4|pairIJ|ensemble|ensemble-reduced|stability|stability-reduced) CODE DIR | sig23 (predict|predict-stability) CODE DIR QUESTIONS OUT";

fn excluded(phase: &str) -> Result<Vec<usize>, String> {
    if matches!(phase, "dev" | "paths") {
        return Ok(Vec::new());
    }
    let digits = match phase.as_bytes() {
        [b'f', b'o', b'l', b'd', i] => vec![*i],
        [b'p', b'a', b'i', b'r', i, j] if i < j => vec![*i, *j],
        _ => return Err(USAGE.into()),
    };
    digits
        .into_iter()
        .map(|b| {
            b.checked_sub(b'0')
                .map(usize::from)
                .filter(|&v| v < FOLDS)
                .ok_or_else(|| USAGE.into())
        })
        .collect()
}

fn write_new(path: &Path, data: &Value) -> Result<(), String> {
    let mut file =
        std::fs::File::create_new(path).map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(data.to_string().as_bytes())
        .map_err(|e| e.to_string())
}

fn pinned(code: &str, ext: &str) -> Result<Vec<Row>, String> {
    let name = format!("{code}.{ext}");
    let expected = PINS
        .lines()
        .find_map(|line| {
            let (digest, file) = line.split_once("  ")?;
            (file == name).then_some(digest)
        })
        .ok_or("unrecognized benchmark input")?;
    let path = crate::home()
        .join(".cache/flexion/sigmorphon2023")
        .join(&name);
    let output = std::process::Command::new("sha256sum")
        .arg(&path)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success()
        || String::from_utf8_lossy(&output.stdout)
            .split_whitespace()
            .next()
            != Some(expected)
    {
        return Err(format!("input mismatch: {name}"));
    }
    read_rows(&path)
}

fn partition(keys: &[String], dev: &[String]) -> Result<Vec<Option<usize>>, String> {
    let mut ordered: Vec<_> = keys.iter().collect::<BTreeSet<_>>().into_iter().collect();
    ordered.sort_unstable_by_key(|k| {
        (
            flexion_learn::eval::hash(&format!("sig23-transfer-e71\x1f{k}")),
            *k,
        )
    });
    let reserve = ordered.len().div_ceil(10);
    if ordered.len() < reserve + FOLDS {
        return Err("too few distinct training keys".into());
    }
    let map: BTreeMap<_, _> = ordered
        .into_iter()
        .enumerate()
        .map(|(i, k)| (k, i.checked_sub(reserve).map(|j| j % FOLDS)))
        .collect();
    if dev.iter().any(|k| map.contains_key(k)) {
        return Err("development overlaps training".into());
    }
    keys.iter()
        .map(|k| map.get(k).copied().ok_or_else(|| "missing key".into()))
        .collect()
}

struct Data {
    spelling: script::Spelling,
    train: Vec<Row>,
    dev: Vec<Row>,
    folds: Vec<Option<usize>>,
    manifest: Value,
}

impl Data {
    fn new(code: &str) -> Result<Self, String> {
        Self::load(code, true)
    }

    fn load(code: &str, with_dev: bool) -> Result<Self, String> {
        if !manifest::CODES.contains(&code) {
            return Err(USAGE.into());
        }
        let mut spelling = match config(code) {
            Some(name) => {
                flexion_configs::by_name(name)
                    .ok_or("unknown spelling")?
                    .spelling
            }
            None => script::Spelling::default(),
        };
        spelling.case = None;
        let base = script::Script::new(&spelling);
        let train = pinned(code, "trn")?;
        let dev = if with_dev {
            pinned(code, "dev")?
        } else {
            Vec::new()
        };
        let keys = |rows: &[Row]| {
            rows.iter()
                .map(|r| lemma_key(base.orthography(), &r.lemma))
                .collect::<Vec<_>>()
        };
        let teaching = keys(&train);
        let testing = keys(&dev);
        let folds = partition(&teaching, &testing)?;
        let manifest =
            json!({"schema":1,"code":code,"pins":PINS,"train":teaching,"dev":testing,"fold":folds});
        Ok(Self {
            spelling,
            train,
            dev,
            folds,
            manifest,
        })
    }

    fn verified(code: &str, dir: &Path, with_dev: bool) -> Result<Self, String> {
        let data = Self::load(code, with_dev)?;
        let mut roster: Value = serde_json::from_reader(
            std::fs::File::open(dir.join("roster.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        if !with_dev {
            // Unlabeled prediction needs the training split, not the development roster.
            let keys = roster
                .get_mut(code)
                .and_then(|r| r.get_mut("dev"))
                .and_then(Value::as_array_mut)
                .ok_or("missing development key list")?;
            keys.clear();
        }
        if roster.get(code) != Some(&data.manifest)
            || roster.as_object().map(|m| m.len()) != Some(manifest::CODES.len())
        {
            return Err("roster drift".into());
        }
        Ok(data)
    }

    fn split(self, folds: &[usize]) -> Result<(Vec<Row>, Vec<Row>), String> {
        let mut fit = Vec::new();
        let mut held = if folds.is_empty() {
            self.dev
        } else {
            Vec::new()
        };
        for (r, assigned) in self.train.into_iter().zip(self.folds) {
            let Some(fold) = assigned else { continue };
            if folds.contains(&fold) {
                held.push(r);
            } else {
                fit.push(r);
            }
        }
        if fit.is_empty() || held.is_empty() {
            return Err("empty split".into());
        }
        Ok((fit, held))
    }
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    match args {
        [phase, dir] if phase == "freeze" => {
            let mut manifests = BTreeMap::new();
            for code in manifest::CODES {
                let data = Data::new(code)?;
                println!(
                    "{code}: {} training, {} reserved, {} development",
                    data.train.len(),
                    data.folds.iter().filter(|f| f.is_none()).count(),
                    data.dev.len()
                );
                manifests.insert(code, data.manifest);
            }
            write_new(&Path::new(dir).join("roster.json"), &json!(manifests))
        }
        [phase, code, dir, questions, out]
            if matches!(phase.as_str(), "predict" | "predict-stability") =>
        {
            let data = Data::verified(code, Path::new(dir), false)?;
            ensemble::predict(
                &data,
                code,
                Path::new(dir),
                Path::new(questions),
                Path::new(out),
                phase == "predict-stability",
            )
        }
        [phase, code, dir] => {
            let dir = Path::new(dir);
            let selection = matches!(
                phase.as_str(),
                "ensemble" | "ensemble-reduced" | "stability" | "stability-reduced"
            );
            if phase != "full" && !selection {
                excluded(phase)?;
            }
            let data = Data::verified(code, dir, true)?;
            let path = dir.join(format!("{code}.{phase}.json"));
            if path.exists() {
                return Err("report already exists".into());
            }
            if selection {
                return ensemble::evaluate(&data, code, dir, phase, &path);
            }
            let spelling = data.spelling.clone();
            let (fit, held) = if phase == "full" {
                (data.train, data.dev)
            } else {
                data.split(&excluded(phase)?)?
            };
            let report = screen(&spelling, &fit, &held, phase == "paths")?;
            let rows = report
                .get("rows")
                .and_then(Value::as_array)
                .ok_or("missing outcomes")?;
            let correct = rows
                .iter()
                .filter(|r| r.get("loss").and_then(Value::as_str) == Some("correct"))
                .count();
            write_new(&path, &json!({"code":code,"phase":phase,"report":report}))?;
            println!("{code} {phase}: {correct}/{} first", held.len());
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

#[derive(Default)]
struct Trace {
    mode: String,
    fallback: bool,
    stem: bool,
    flat: Vec<String>,
    incumbent: Option<String>,
    beams: [Vec<(String, i64)>; 2],
    vote: Option<String>,
}
thread_local! {static TRACE:RefCell<Option<Trace>>=const {RefCell::new(None)};}
fn observe(f: impl FnOnce(&mut Trace)) {
    TRACE.with_borrow_mut(|t| {
        if let Some(t) = t {
            f(t);
        }
    });
}
pub(super) fn route(mode: &Mode<'_>) {
    observe(|t| {
        t.mode = match mode {
            Mode::Flat { origin, .. } => format!("flat:{origin:?}"),
            Mode::Factored { origin, .. } => format!("factored:{origin:?}"),
        }
    });
}
pub(super) fn stem() {
    observe(|t| t.stem = true);
}
pub(super) fn fallback() {
    observe(|t| t.fallback = true);
}
pub(super) fn table(cell: Option<&Vec<flexion::Candidate<'_>>>) {
    observe(|t| {
        if !t.stem {
            t.flat = cell.into_iter().flatten().map(|x| x.form.clone()).collect();
        }
        t.stem = false;
    });
}
pub(super) fn incumbent(s: Option<&str>) {
    observe(|t| t.incumbent = s.map(str::to_owned));
}
pub(super) fn beams(a: &[(String, i64)], b: &[(String, i64)]) {
    observe(|t| t.beams = [a.to_vec(), b.to_vec()]);
}
pub(super) fn vote(s: &str) {
    observe(|t| t.vote = Some(s.to_owned()));
}

fn capture<T>(query: impl FnOnce() -> T) -> Result<(T, Trace), String> {
    struct Guard(Option<Trace>);
    impl Drop for Guard {
        fn drop(&mut self) {
            TRACE.set(self.0.take());
        }
    }
    let _guard = Guard(TRACE.replace(Some(Trace::default())));
    let result = query();
    Ok((result, TRACE.take().ok_or("missing capture")?))
}

fn screen(
    spelling: &script::Spelling,
    fit: &[Row],
    held: &[Row],
    paths: bool,
) -> Result<Value, String> {
    let start = Instant::now();
    let codec = codec::Codec::detect(fit);
    let encoded = codec.encode_rows(fit)?;
    let train: Vec<_> = encoded.iter().collect();
    let (script, infer) = codec_script(spelling, codec, &train);
    let mut log = Vec::new();
    let (models, updates) = probe::count_updates(|| {
        learn_all(
            script.orthography(),
            infer,
            codec,
            &train,
            1,
            false,
            &mut log,
        )
    });
    let models = models?;
    let fit_ms = start.elapsed().as_millis();
    let queries: Vec<Query<'_>> = held
        .iter()
        .map(|r| (r.lemma.as_str(), &r.bundle, r.raw.as_str()))
        .collect();
    let start = Instant::now();
    let plain = encode_and_answer_b(codec, &models, &queries);
    let predict_us = start.elapsed().as_micros();
    if plain.len() != queries.len() {
        return Err("incomplete prediction roster".into());
    }
    let mut captures = Vec::new();
    for (q, answer) in queries.iter().zip(&plain) {
        let (single, trace) =
            capture(|| encode_and_answer_b(codec, &models, std::slice::from_ref(q)))?;
        if single.as_slice() != std::slice::from_ref(answer) {
            return Err("capture changed prediction".into());
        }
        captures.push(trace);
    }
    let base = script::Script::new(spelling);
    let key = |r: &Row| lemma_key(base.orthography(), &r.lemma);
    let chars: BTreeSet<_> = fit.iter().flat_map(|r| r.lemma.chars()).collect();
    let mut counts = BTreeMap::new();
    let mut keys = BTreeSet::new();
    for r in fit {
        let k = key(r);
        keys.insert(k.clone());
        counts
            .entry(&r.bundle.canonical)
            .or_insert_with(BTreeSet::new)
            .insert(k);
    }
    let mut rows = Vec::new();
    for ((r, trace), answer) in held.iter().zip(captures).zip(plain) {
        let model = models.get(r.bundle.part.as_str());
        let encoded = codec.encode(&r.lemma);
        let surface = |s: &str| codec.decode(&nfc(s));
        let mut forms = BTreeMap::new();
        let before = if model.is_some_and(|m| m.transducer.is_some()) {
            trace.vote.as_deref()
        } else {
            trace.incumbent.as_deref()
        };
        let mut alternatives = BTreeSet::new();
        if let (Some(m), Some(l)) = (model, encoded.as_deref()) {
            let universe: BTreeSet<_> = trace
                .incumbent
                .iter()
                .chain(trace.beams.iter().flatten().map(|(f, _)| f))
                .chain(&trace.flat)
                .map(|s| nfc(s))
                .collect();
            for form in universe {
                let Some(decoded) = surface(&form) else {
                    continue;
                };
                let scores = probe::scores(m, &r.bundle, l, &form, None)?;
                let post = surface(&probe::repaired(m, &r.bundle, l, &form));
                alternatives.insert(decoded.clone());
                forms.insert(decoded, json!({"forced":scores,"repaired":post}));
            }
        }
        let pre = before.and_then(surface);
        let mut maximum = Value::Null;
        let mut pruning = [Value::Null, Value::Null];
        let loss = if right(answer.as_deref(), &r.form) {
            "correct"
        } else if right(pre.as_deref(), &r.form) {
            "repair"
        } else if alternatives.contains(&r.form) {
            "alternative"
        } else if let (Some(m), Some(l), Some(g)) =
            (model, encoded.as_deref(), codec.encode(&r.form))
        {
            if paths {
                maximum = probe::scores(m, &r.bundle, l, &g, Some(&mut pruning))?;
            }
            let score = probe::scores(m, &r.bundle, l, &g, None)?;
            match score.as_array() {
                Some(v) if v.iter().any(Value::is_number) => "reachable",
                Some(v) if v.iter().all(|x| x == "impossible") => "impossible",
                _ => "unknown",
            }
        } else {
            "unknown"
        };
        let beams = trace.beams.map(|v| {
            v.into_iter()
                .map(|(f, s)| (surface(&f), s))
                .collect::<Vec<_>>()
        });
        let mut row = json!({"key":key(r),"part":r.bundle.part,"bundle":r.bundle.canonical,"lemma":r.lemma,"gold":r.form,"answer":answer,"loss":loss,
            "pre_repair":pre,"incumbent":trace.incumbent.as_deref().and_then(surface),"beams":beams,"flat":trace.flat.iter().map(|s|surface(s)).collect::<Vec<_>>(),"candidates":forms,
            "eligible":model.is_some_and(probe::eligible),"mode":trace.mode,"fallback":trace.fallback,"transducer":model.and_then(|m|m.transducer.as_ref()).map(|t|t.summary()),
            "novel":r.lemma.chars().any(|c|!chars.contains(&c)),"support":counts.get(&r.bundle.canonical).map_or(0,BTreeSet::len),"copy_spans":probe::shape(&r.lemma,&r.form)});
        if paths {
            let fields = row.as_object_mut().ok_or("invalid study row")?;
            fields.insert("maximum".into(), maximum);
            fields.insert("pruning".into(), json!(pruning));
        }
        rows.push(row);
    }
    Ok(
        json!({"rows":rows,"fit_rows":fit.len(),"fit_keys":keys.len(),"updates":updates,"log":log,"codec":format!("{codec:?}"),"fit_ms":fit_ms,"predict_us":predict_us}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_partition_is_order_independent_and_disjoint() -> Result<(), String> {
        let keys: Vec<_> = (0..41).map(|i| format!("w{i}")).collect();
        let assigned = partition(&keys, &[])?;
        assert_eq!(assigned.iter().filter(|k| k.is_none()).count(), 5);
        let reversed: Vec<_> = keys.iter().rev().cloned().collect();
        assert!(partition(&reversed, &[])?.iter().rev().eq(&assigned));
        let duplicate = [keys.clone(), keys.clone()].concat();
        assert_eq!(
            partition(&duplicate, &[])?,
            [assigned.clone(), assigned].concat()
        );
        assert!(partition(&keys, &keys).is_err());
        Ok(())
    }

    #[test]
    fn pair_splits_omit_both_folds_and_always_exclude_the_reserve() -> Result<(), String> {
        let folds = excluded("pair03")?;
        for invalid in ["pair00", "pair30", "pair05", "fold5", "transfer"] {
            assert!(excluded(invalid).is_err());
        }
        let train = (0..6)
            .map(|i| {
                Ok(Row {
                    lemma: i.to_string(),
                    form: "f".into(),
                    raw: "N;SG".into(),
                    bundle: bundle("N;SG").map_err(|e| e.to_string())?,
                    unencodable: false,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let data = Data {
            train,
            dev: vec![],
            folds: vec![Some(0), Some(1), Some(2), Some(3), Some(4), None],
            manifest: Value::Null,
            spelling: script::Spelling::default(),
        };
        let (fit, held) = data.split(&folds)?;
        assert!(fit.iter().map(|r| r.lemma.as_str()).eq(["1", "2", "4"]));
        assert!(held.iter().map(|r| r.lemma.as_str()).eq(["0", "3"]));
        Ok(())
    }

    #[test]
    fn held_labels_cannot_affect_the_fitted_pipeline() -> Result<(), String> {
        let row = |i: usize| -> Result<Row, String> {
            let lemma = format!("word{i}a");
            Ok(Row {
                form: format!("{lemma}s"),
                lemma,
                raw: "N;PL".into(),
                bundle: bundle("N;PL").map_err(|e| e.to_string())?,
                unencodable: false,
            })
        };
        let fit = (0..32).map(row).collect::<Result<Vec<_>, _>>()?;
        let mut held = (32..35).map(row).collect::<Result<Vec<_>, _>>()?;
        let run = |held: &[Row]| -> Result<Vec<Value>, String> {
            let result = screen(&script::Spelling::default(), &fit, held, true)?;
            let mut rows = result["rows"].as_array().unwrap().clone();
            assert_eq!(rows.len(), held.len());
            for row in &mut rows {
                for diagnostic in ["gold", "loss", "copy_spans", "maximum", "pruning"] {
                    row.as_object_mut().unwrap().remove(diagnostic);
                }
            }
            Ok(rows)
        };
        let before = run(&held)?;
        for r in &mut held {
            r.form = "OTHER".into();
        }
        assert_eq!(before, run(&held)?);
        Ok(())
    }
}
