//! A build's learning kept on disk, in one file: per part of speech, the
//! shipped grammar ([`Learned`], all of it but its timings), and the run's
//! bundle (see [`crate::bundle`]), everything the printer and the report read. Kept
//! under a key that hashes:
//!
//! - the data the build learns from, the extract (see
//!   [`crate::extract::load`]), which must be fresh: made by this code from
//!   this config, hooks included (see [`crate::extract::made_by`]);
//! - the language's config, what learning reads of it: all but the crate's
//!   own text (its display name, version, description, `extra.rs`, README
//!   intro), the nonce words and the hooks (they run when the dumps are
//!   extracted, so what they do is in the data);
//! - the settings;
//! - the pin of the sealed list it learns without, if any: the list's hash
//!   and what made the extract it was made from;
//! - the source of everything that computes what is kept: the trainer,
//!   `flexion-learn`, the runtime, `sound-law` and the lock file, but not the
//!   printer ([`crate::print`]) or the report ([`crate::report`]), which only
//!   format it.
//!
//! So a change to the printer or the report alone finds the build kept and
//! reprints it, and any other change learns afresh.
//!
//! The printer computes one thing learning reads: each cell's name
//! ([`crate::print::cell_names`], through [`crate::shape`]). Rather than the
//! printer's source, the key hashes what it gives, every part's
//! [`crate::learn::Shape`]: a printer change that renames cells learns
//! afresh, any other reprints.

use crate::Hashing;
use crate::choose::Settings;
use crate::learn::Learned;
use crate::script::Script;
use crate::spec::Language;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use std::fmt::Write as _;
use std::io::BufReader;
use std::path::{Path, PathBuf};

/// Each file's path from here, with its text.
macro_rules! sources {
    ($($path:literal),* $(,)?) => {
        &[$(($path, include_str!($path))),*]
    };
}

/// The source of everything that computes what a build keeps: a change to
/// any of it is a new key. Every source file of the trainer, `flexion-learn`,
/// the runtime and `sound-law` is here but the printer's (see the test below).
const SOURCE: &[(&str, &str)] = sources![
    "bundle.rs",
    "cells.rs",
    "corpus.rs",
    "extract.rs",
    "families.rs",
    "kaikki.rs",
    "lib.rs",
    "pipeline.rs",
    "saved.rs",
    "spec.rs",
    "../../flexion-learn/src/baseline.rs",
    "../../flexion-learn/src/bits.rs",
    "../../flexion-learn/src/ceiling.rs",
    "../../flexion-learn/src/choose.rs",
    "../../flexion-learn/src/eval.rs",
    "../../flexion-learn/src/factor.rs",
    "../../flexion-learn/src/flat.rs",
    "../../flexion-learn/src/flat/questions.rs",
    "../../flexion-learn/src/genealogy.rs",
    "../../flexion-learn/src/genealogy/productivity.rs",
    "../../flexion-learn/src/laws.rs",
    "../../flexion-learn/src/laws/harmony.rs",
    "../../flexion-learn/src/learn.rs",
    "../../flexion-learn/src/learn/classify.rs",
    "../../flexion-learn/src/learn/derive.rs",
    "../../flexion-learn/src/learn/merge.rs",
    "../../flexion-learn/src/learn/prefix.rs",
    "../../flexion-learn/src/length.rs",
    "../../flexion-learn/src/lib.rs",
    "../../flexion-learn/src/marks.rs",
    "../../flexion-learn/src/measure.rs",
    "../../flexion-learn/src/par.rs",
    "../../flexion-learn/src/phrase.rs",
    "../../flexion-learn/src/relations.rs",
    "../../flexion-learn/src/script.rs",
    "../../flexion-learn/src/skeleton.rs",
    "../../flexion-learn/src/stems.rs",
    "../../flexion-learn/src/trace.rs",
    "../../flexion/src/analysis.rs",
    "../../flexion/src/choice.rs",
    "../../flexion/src/derivation.rs",
    "../../flexion/src/grammar.rs",
    "../../flexion/src/grammar/build.rs",
    "../../flexion/src/lib.rs",
    "../../flexion/src/orthography.rs",
    "../../flexion/src/paradigm.rs",
    "../../flexion/src/pattern.rs",
    "../../flexion/src/stems.rs",
    "../../flexion/src/stress.rs",
    "../../sound-law/src/compile.rs",
    "../../sound-law/src/engine.rs",
    "../../sound-law/src/lib.rs",
    "../../sound-law/src/rust.rs",
    "../../../Cargo.lock",
];

/// Identify the code compiled into the trainer, even outside a Git checkout.
pub fn revision() -> Result<u64, String> {
    Ok(source_hash()?.finish())
}

fn source_hash() -> Result<Hashing, String> {
    let mut hash = Hashing::new();
    for (path, text) in SOURCE {
        write!(hash, "{path}\u{1f}{text}\u{1f}").map_err(|e| e.to_string())?;
    }
    Ok(hash)
}

/// What a build keeps: per part of speech, its shipped grammar; and its
/// bundle, gzipped.
pub type Kept<'s> = (Vec<Learned<'s>>, Vec<u8>);

/// The key of `lang`'s build with `settings`, from the `extract` it learns
/// from, which `config` (the configs' source) must have made: a missing,
/// headless or stale extract is refused (see [`crate::extract::check`]), kept
/// build or not. `sealed` is the pin's line of the sealed list the build
/// learns without, where the language has one (see
/// [`crate::families::Sealed::pin`]).
pub fn key(
    lang: &Language,
    config: &str,
    settings: Settings,
    extract: &Path,
    sealed: Option<&str>,
) -> Result<u64, String> {
    crate::extract::check(lang, config, extract)?;
    let mut hash = source_hash()?;
    let file = std::fs::File::open(extract).map_err(|e| format!("{}: {e}", extract.display()))?;
    let bytes = std::io::copy(&mut BufReader::new(file), &mut hash)
        .map_err(|e| format!("{}: {e}", extract.display()))?;
    write!(hash, "\u{1f}{bytes}\u{1f}{sealed:?}\u{1f}").map_err(|e| e.to_string())?;
    // Named one by one, so that a new field is placed in the key or out of it.
    let Language {
        name,
        display: _,
        wiktionary,
        version: _,
        description: _,
        features,
        parts,
        spelling,
        tags,
        hooks: _,
        extra: _,
        readme_intro: _,
        nonce: _,
        editions,
    } = lang;
    write!(
        hash,
        "{name:?}{wiktionary:?}{features:?}{parts:?}{spelling:?}{tags:?}{editions:?}{settings:?}"
    )
    .map_err(|e| e.to_string())?;
    for part in parts {
        let shape = crate::shape(lang, part)?;
        write!(hash, "{shape:?}").map_err(|e| e.to_string())?;
    }
    Ok(hash.finish())
}

/// Where `lang`'s build is kept under `key` in `dir`: the grammars' gzipped
/// length (8 bytes, little-endian), the grammars, the bundle.
fn path(dir: &Path, lang: &str, key: u64) -> PathBuf {
    dir.join(format!("{lang}-{key:016x}.gz"))
}

/// `lang`'s build kept in `dir` under `key`, its grammars written in
/// `script` (see [`flexion::Grammar::orthography`]); `None` if none is kept.
pub fn load<'s>(
    dir: &Path,
    lang: &str,
    key: u64,
    script: &'s Script,
) -> Result<Option<Kept<'s>>, String> {
    let path = path(dir, lang, key);
    let Ok(file) = std::fs::read(&path) else {
        return Ok(None);
    };
    let broken = |e: String| format!("{}: {e}", path.display());
    let (len, rest) = (file.split_first_chunk::<8>()).ok_or_else(|| broken("cut short".into()))?;
    let at = usize::try_from(u64::from_le_bytes(*len)).map_err(|e| broken(e.to_string()))?;
    let (grammars, bundle) = rest
        .split_at_checked(at)
        .ok_or_else(|| broken("cut short".into()))?;
    let mut learned: Vec<Learned<'s>> =
        serde_json::from_reader(GzDecoder::new(grammars)).map_err(|e| broken(e.to_string()))?;
    for l in &mut learned {
        l.grammar.orthography = script.orthography();
    }
    Ok(Some((learned, bundle.to_vec())))
}

/// Keep `lang`'s build in `dir` under `key`, and drop the language's builds
/// kept under other keys.
pub fn save(
    dir: &Path,
    lang: &str,
    key: u64,
    script: &Script,
    learned: &[Learned<'_>],
    bundle: &[u8],
) -> Result<(), String> {
    // Loading sets the grammars' orthography from the script: only what
    // that gives back is kept.
    if learned
        .iter()
        .any(|l| l.grammar.orthography != script.orthography())
    {
        return Err("a grammar's orthography isn't its script's: not kept".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = path(dir, lang, key);
    let mut gz = GzEncoder::new(vec![0; 8], Compression::fast());
    serde_json::to_writer(&mut gz, learned).map_err(|e| e.to_string())?;
    let mut kept = gz.finish().map_err(|e| e.to_string())?;
    let len = (kept.len() as u64 - 8).to_le_bytes();
    kept.splice(..8, len);
    kept.extend_from_slice(bundle);
    // Written beside it and renamed, so that a build reads all of it or none.
    let partial = path.with_extension("partial");
    std::fs::write(&partial, kept).map_err(|e| format!("{}: {e}", partial.display()))?;
    std::fs::rename(&partial, &path).map_err(|e| format!("{}: {e}", path.display()))?;
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let other = name.to_str().and_then(|n| {
            let hex = n.strip_prefix(lang)?.strip_prefix('-')?;
            hex.strip_suffix(".gz")
        });
        if other.is_some_and(|h| h.len() == 16) && Some(name.as_os_str()) != path.file_name() {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::SOURCE;
    use std::path::Path;

    /// The trainer's files left out of the key: they only format.
    const PRINTER: &[&str] = &["print.rs", "report.rs"];

    /// The `.rs` files under `dir`, by their path from `prefix`.
    fn files(dir: &Path, prefix: &str, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("source dir").flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();
            if path.is_dir() {
                files(&path, &format!("{prefix}{name}/"), out);
            } else if name.ends_with(".rs") {
                out.push(format!("{prefix}{name}"));
            }
        }
    }

    #[test]
    fn every_source_file_is_in_the_key_or_only_formats() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut all = Vec::new();
        files(&here, "", &mut all);
        files(
            &here.join("../../flexion-learn/src"),
            "../../flexion-learn/src/",
            &mut all,
        );
        files(
            &here.join("../../flexion/src"),
            "../../flexion/src/",
            &mut all,
        );
        files(
            &here.join("../../sound-law/src"),
            "../../sound-law/src/",
            &mut all,
        );
        // `sound-law`'s command-line tool computes nothing a build keeps.
        all.retain(|f| {
            !f.starts_with("../../sound-law/src/bin/")
                && f != "../../flexion/src/test_observation.rs"
        });
        let missing: Vec<&String> = all
            .iter()
            .filter(|f| !SOURCE.iter().any(|(s, _)| s == f) && !PRINTER.contains(&f.as_str()))
            .collect();
        assert!(
            missing.is_empty(),
            "in no key and not the printer's: {missing:?}"
        );
    }

    #[test]
    fn a_kept_grammar_cannot_hold_what_the_runtime_refuses() {
        // The values `load` reads through the same derives: the probe's
        // fixtures are refused, and what is kept reads back as it was.
        let trust = |json: &str| serde_json::from_str::<flexion::Trust>(json);
        assert!(trust(r#"{"regular":1.5,"unsettled":1.0,"unattested":1.0}"#).is_err());
        assert!(trust(r#"{"regular":1.0,"unsettled":-0.5,"unattested":1.0}"#).is_err());
        let kept = flexion::Trust::new(0.9, 0.5, 1.0).unwrap();
        assert_eq!(trust(&serde_json::to_string(&kept).unwrap()).unwrap(), kept);
        let sharpness = |json: &str| serde_json::from_str::<flexion::Sharpness>(json);
        for bad in ["0.0", "-1.0", "null"] {
            assert!(sharpness(bad).is_err(), "{bad}");
        }
        assert_eq!(sharpness("0.75").unwrap().get(), 0.75);
        let prefix = |json: &str| serde_json::from_str::<flexion::Prefix<'_>>(json);
        let bad = r#"{"letters":"aus","counts":{"separable":9,"inseparable":9,"words":10}}"#;
        assert!(prefix(bad).is_err());
        let good = r#"{"letters":"aus","counts":{"separable":2,"inseparable":3,"words":7}}"#;
        let read = prefix(good).unwrap();
        let counts = read.counts;
        assert_eq!(
            (counts.separable(), counts.inseparable(), counts.words()),
            (2, 3, 7)
        );
        assert_eq!(serde_json::to_string(&read).unwrap(), good);
        // Marks whose rules or roots aren't sorted, each once, as they are
        // looked up.
        let marks = |rules: &[&'static str], roots: &[&'static str]| {
            let rule = |ending: &&'static str| flexion::Rule {
                ending: (*ending).into(),
                counts: vec![('ā', 3)].into(),
                regular: false,
            };
            let kept = serde_json::to_string(&flexion::Marks {
                rules: flexion::Choice {
                    side: flexion::Side::Start,
                    rules: rules.iter().map(rule).collect(),
                    exceptions: Vec::new().into(),
                    cues: Vec::new().into(),
                },
                roots: roots.iter().map(|r| ((*r).into(), 'ā')).collect(),
                prefixed: Vec::new().into(),
                short: Vec::new().into(),
                inner: Vec::new().into(),
                prefixes: Vec::new().into(),
            })
            .unwrap();
            serde_json::from_str::<flexion::Marks<'_>>(&kept).map(|read| {
                assert_eq!(serde_json::to_string(&read).unwrap(), kept);
                read.rules.rules.len()
            })
        };
        assert_eq!(marks(&["c|a", "|a", "|ab"], &["ca", "cab"]).unwrap(), 3);
        assert!(marks(&["|ab", "|a"], &[]).is_err());
        assert!(marks(&["|a", "|a"], &[]).is_err());
        assert!(marks(&["|a"], &["cab", "ca"]).is_err());
        assert!(marks(&["|a"], &["ca", "ca"]).is_err());
    }
}
