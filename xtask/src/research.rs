//! Private, bounded research reports; no changes to ordinary try bundles.
mod entropy;
mod evidence;
pub(crate) mod pilot;
mod replay;
mod screen;
mod view;

use flexion::derivation::{self, Event};
use flexion_learn::Fnv;
use serde_json::{Value, json};
use std::hash::Hasher;
use std::io::{Read, Write};
use std::path::Path;

const USAGE: &str = "research demo|LANG --pos POS [--n FAMILIES] [--cell INDEX] [--deep] [--bundles DIR] [--out PRIVATE.json] | open FILE | why BEFORE AFTER";
const LIMIT: u64 = 256 * 1024 * 1024;

struct Bounded<'a>(&'a mut Vec<u8>);
impl Write for Bounded<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.0.len().saturating_add(bytes.len()) as u64 >= LIMIT {
            return Err(std::io::Error::other(
                "private report exceeds 256 MiB; reduce --n",
            ));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn bundle_digest(path: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hash = Fnv::default();
    let mut buf = [0; 8192];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.write(buf.get(..n).ok_or("invalid read")?);
    }
    Ok(format!("{:016x}", hash.finish()))
}

// Release unused sections of the first report before reading the second.
fn comparison_report(path: &str, bundle: Option<&Path>) -> Result<Value, String> {
    let mut root = load(path)?;
    if let Some(file) = bundle
        && root.get("bundle_checksum").and_then(Value::as_str) != Some(&bundle_digest(file)?)
    {
        return Err("stale or missing research sidecar; rerun with --deep --bundles".into());
    }
    if let Some(d) = root.get_mut("detail").and_then(Value::as_object_mut) {
        d.retain(|key, _| matches!(key.as_str(), "entries" | "productivity"));
    }
    Ok(root)
}

pub(super) fn explain(a: &Path, b: &Path, apart: Option<&str>) -> Result<(), String> {
    let sidecar = |p: &Path| {
        comparison_report(
            p.with_extension("json")
                .to_str()
                .ok_or("non-UTF8 report path")?,
            Some(p),
        )
    };
    let left = sidecar(a)?;
    let right = sidecar(b)?;
    let explanation = view::why(&left, &right)?;
    crate::outcomes::compare(a, b, apart, true)?;
    println!("{explanation}");
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    let mut hash = Fnv::default();
    hash.write(bytes);
    format!("{:016x}", hash.finish())
}

fn build() -> Result<String, String> {
    let research = concat!(
        include_str!("research.rs"),
        include_str!("research/screen.rs"),
        include_str!("research/replay.rs"),
        include_str!("research/entropy.rs"),
        include_str!("research/evidence.rs")
    );
    Ok(format!(
        "{:016x}:{}",
        flexion_train::saved::revision()?,
        digest(research.as_bytes())
    ))
}

// Check exact bytes before parsing: float reserialization may not be byte stable.
fn encode(root: &Value) -> Result<Vec<u8>, String> {
    let prefix = b"{\"checksum\":\"";
    let mut out = prefix.to_vec();
    out.extend_from_slice(b"0000000000000000\",\"report\":");
    let start = out.len();
    serde_json::to_writer(Bounded(&mut out), root).map_err(|e| e.to_string())?;
    let checksum = digest(out.get(start..).ok_or("missing report body")?);
    out.get_mut(prefix.len()..prefix.len() + checksum.len())
        .ok_or("bad checksum placeholder")?
        .copy_from_slice(checksum.as_bytes());
    out.push(b'}');

    Ok(out)
}

fn decode(bytes: &str) -> Result<Value, String> {
    let (checksum, body) = bytes
        .strip_prefix("{\"checksum\":\"")
        .and_then(|s| s.strip_suffix('}'))
        .and_then(|s| s.split_once("\",\"report\":"))
        .ok_or("not a research report; old outcome bundles require compatible replay")?;
    if digest(body.as_bytes()) != checksum {
        return Err("corrupt research report".into());
    }
    let root: Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    if root.get("schema").and_then(Value::as_u64) != Some(1)
        || !root.get("build").is_some_and(Value::is_string)
        || !root.get("input_fingerprint").is_some_and(Value::is_string)
        || !root.get("grammar").is_some_and(Value::is_string)
        || root
            .pointer("/detail/entries")
            .and_then(Value::as_array)
            .map(Vec::len)
            .is_none_or(|n| {
                Some(n as u64)
                    != root
                        .pointer("/summary/test_entries")
                        .and_then(Value::as_u64)
            })
    {
        return Err("unsupported or incomplete research report".into());
    }
    Ok(root)
}

fn load(path: &str) -> Result<Value, String> {
    let mut bytes = String::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(LIMIT + 1).read_to_string(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > LIMIT {
        return Err("oversize research report".into());
    }
    decode(&bytes)
}

fn save(path: &str, root: &Value) -> Result<(), String> {
    let bytes = encode(root)?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(path)
        .and_then(|mut f| f.write_all(&bytes))
        .map_err(|e| e.to_string())
}

fn demo() -> Result<Value, String> {
    let cases = derivation::demo();
    let mut replays = Vec::new();
    let mut rank = None;
    for case in &cases {
        let position = case.trace.nodes.iter().find_map(|node| match &node.event {
            Event::Ranked {
                cell: 2,
                rank,
                candidate,
            } if candidate.form == "tulistī" => Some(*rank),
            _ => None,
        });
        if case.name == "masked" {
            rank = position;
        }
        let actions: Vec<_> = case.trace.attempts.iter().map(|a| &a.action).collect();
        replays.push(
            json!({"name":case.name,"trace":case.trace,"actions":actions,"usable":case.trace.attempts.iter().all(|a|a.applied==1 && a.incompatible.is_none()),"attempts":case.trace.attempts,"ranks":[position],
            "fixes":usize::from(rank!=Some(0) && position==Some(0)),"breaks":usize::from(rank==Some(0) && position!=Some(0))}),
        );
    }
    let baseline = cases.first().ok_or("empty demonstration")?;
    Ok(
        json!({"input_fingerprint":"invented-fero-v1", "grammar":"invented-v1",
        "summary":{"language":"demo","pos":"verb","test_entries":1,"test_families":1},
        "detail":{"summary":"Invented ferō, supplied tulī. Target cell 2: tulistī. Replays 0 masked, 1 delegate, 2 class, 3 pair. Separate controls 4 bare, 5 reverse verification, 6 unmasked grammar.",
        "entries":[{"id":0,"family":0,"lemma":"ferō","trace":baseline.trace,"replays":replays,
        "cells":[{"cell":2,"block":0,"gold":["tulistī"],"rank":rank,"cause":"interaction","evidence":{"basis":"masked direct pattern plus ranking; test replays 1, 2, 3"}}]}]}}),
    )
}

pub(super) fn run(args: &[String]) -> Result<(), String> {
    match args {
        [cmd] if cmd == "pilot" => return pilot::run(),
        [cmd, rest @ ..] if cmd == "sig23" => return crate::sig23::study::run(rest),
        [cmd, path] if cmd == "open" => return view::open(&load(path)?),
        [cmd, a, b, why] if cmd == "compare" && why == "--why" => {
            return explain(Path::new(a), Path::new(b), None);
        }
        [cmd, a, b] if cmd == "why" => {
            println!(
                "{}",
                view::why(&comparison_report(a, None)?, &comparison_report(b, None)?)?
            );
            return Ok(());
        }
        _ => {}
    }
    let (name, flags) = args.split_first().ok_or(USAGE)?;
    let mut flags = flags.iter();
    let (mut out, mut pos, mut bundles) = (None, None, None);
    let mut deep = false;
    let mut n = 8;
    let mut focus = None;
    while let Some(flag) = flags.next() {
        match flag.as_str() {
            "--deep" => deep = true,
            "--cell" => {
                focus = Some(
                    flags
                        .next()
                        .ok_or(USAGE)?
                        .parse::<usize>()
                        .map_err(|_| "invalid cell index")?,
                )
            }
            "--pos" => pos = Some(flags.next().ok_or(USAGE)?.as_str()),
            "--out" => out = Some(flags.next().ok_or(USAGE)?.as_str()),
            "--bundles" => bundles = Some(Path::new(flags.next().ok_or(USAGE)?)),
            "--n" => {
                n = flags
                    .next()
                    .ok_or(USAGE)?
                    .parse::<usize>()
                    .ok()
                    .filter(|i| (1..=128).contains(i))
                    .ok_or("--n requires 1..128 families")?
            }
            _ => return Err(USAGE.into()),
        }
    }
    let baseline = bundles.map(|dir| dir.join("baseline.json"));
    if let Some(path) = &baseline {
        if out.is_some() {
            return Err("--bundles includes baseline.json; omit --out".into());
        }
        out = Some(path.to_str().ok_or("report path must be UTF-8")?);
    }
    if out.is_some_and(|p| Path::new(p).exists()) {
        return Err("report already exists".into());
    }
    let mut root = if name == "demo" {
        if deep || focus.is_some() || pos.is_some() || bundles.is_some() {
            return Err(USAGE.into());
        }
        demo()?
    } else {
        let lang = flexion_configs::by_name(name).ok_or(USAGE)?;
        let pos = pos.ok_or(USAGE)?;
        let part = lang.parts.iter().find(|p| p.name == pos).ok_or(USAGE)?;
        let shape = flexion_train::shape(&lang, part)?;
        let mut grammar = String::new();
        let mut root = screen::run(&lang, pos, n, deep, bundles, |fit, train, test| {
            grammar = digest(&serde_json::to_vec(&fit.grammar).map_err(|e| e.to_string())?);
            let (mut detail, generated) = replay::inspect(fit, test, deep, focus)?;
            let fields = detail.as_object_mut().ok_or("missing detail")?;
            for entry in fields
                .get_mut("entries")
                .and_then(Value::as_array_mut)
                .ok_or("missing entries")?
            {
                entry["scope"] = json!("headword");
                for cell in entry["cells"].as_array_mut().ok_or("missing cells")? {
                    if let Some(c) = cell["cell"].as_u64().and_then(|c| usize::try_from(c).ok()) {
                        cell["block"] =
                            json!(shape.coordinates.get(c).and_then(|coords| coords.first()));
                        cell["name"] = json!(shape.names.get(c));
                    }
                }
            }
            fields.insert("entropy".into(), entropy::analyze(train, test, &generated));
            fields.insert("productivity".into(), evidence::analyze(fit, train, test)?);
            Ok(detail)
        })?;
        root.as_object_mut()
            .ok_or("missing report")?
            .insert("grammar".into(), json!(grammar));
        root
    };
    let fields = root.as_object_mut().ok_or("missing report")?;
    fields.insert("schema".into(), json!(1));
    fields.insert("build".into(), json!(build()?));
    if let Some(dir) = bundles {
        fields.insert(
            "bundle_checksum".into(),
            json!(bundle_digest(&dir.join("baseline.gz"))?),
        );
    }
    if let Some(path) = out {
        save(path, &root)?;
    }
    print!("{}", view::markdown(&root));
    if name == "demo" && out.is_none() {
        return view::open(&root);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_incomplete_and_stale_reports() -> Result<(), String> {
        let mut root = demo()?;
        root["build"] = json!(build()?);
        root["schema"] = json!(1);
        let text = String::from_utf8(encode(&root)?).map_err(|e| e.to_string())?;
        let report = decode(&text)?;
        view::why(&report, &report)?;
        assert!(decode(text.trim_end_matches('}')).is_err());
        assert!(decode(&text.replace("ferō", "wrong")).is_err());
        root["input_fingerprint"] = json!("different");
        assert!(view::why(&report, &root).is_err());
        root["schema"] = json!(2);
        assert!(decode(&String::from_utf8(encode(&root)?).map_err(|e| e.to_string())?).is_err());
        Ok(())
    }
}
