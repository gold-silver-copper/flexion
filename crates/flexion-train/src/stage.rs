//! The sound-law stage's results kept on disk for experiments (`xtask try`
//! and `sweep`), by a hash of all it reads and of its own source: a rerun
//! that changes only later stages skips it. Off unless [`keep_in`] turned
//! it on, so never for a build.

use crate::Hashing;
use crate::laws::Law;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use flexion::Paradigm;
use std::fmt::{Debug, Write as _};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

static DIR: OnceLock<PathBuf> = OnceLock::new();

/// Keep the stage's results in `dir` from now on.
pub fn keep_in(dir: PathBuf) {
    let _ = DIR.set(dir);
}

/// The source of the stage and of all it calls: a change to any of it is a
/// new key.
const SOURCE: &[&str] = &[
    include_str!("laws.rs"),
    include_str!("laws/harmony.rs"),
    include_str!("learn.rs"),
    include_str!("bits.rs"),
    include_str!("eval.rs"),
    include_str!("par.rs"),
    include_str!("phrase.rs"),
    include_str!("stage.rs"),
    include_str!("../../flexion/src/orthography.rs"),
    include_str!("../../flexion/src/paradigm.rs"),
    include_str!("../../flexion/src/pattern.rs"),
    include_str!("../../flexion/src/stems.rs"),
    include_str!("../../sound-law/src/lib.rs"),
    include_str!("../../sound-law/src/compile.rs"),
    include_str!("../../sound-law/src/engine.rs"),
];

/// The key of the stage's results for `inputs` (their `Debug` text), if
/// the stage is kept at all.
pub(crate) fn key(inputs: &[&dyn Debug]) -> Option<u64> {
    DIR.get()?;
    let mut hash = Hashing::new();
    for source in SOURCE {
        hash.write_str(source).ok()?;
    }
    for input in inputs {
        write!(hash, "{input:?}\u{1f}").ok()?;
    }
    Some(hash.finish())
}

fn path(key: u64) -> Option<PathBuf> {
    Some(DIR.get()?.join(format!("laws-{key:016x}.json.gz")))
}

/// What the stage gave: its laws, the program they compile to, the
/// paradigms and the words' assignment after it.
pub(crate) type Results = (
    Vec<Law>,
    Option<sound_law::Program<'static>>,
    Vec<Paradigm<'static>>,
    Vec<u16>,
);

/// The results kept under `key`, if there are.
pub(crate) fn load(key: u64) -> Option<Results> {
    let file = std::fs::File::open(path(key)?).ok()?;
    serde_json::from_reader(GzDecoder::new(file)).ok()
}

/// Numbers each save of this process, so that no two writers share a file.
static WRITER: AtomicU64 = AtomicU64::new(0);

/// Keep the results under `key`: written to a file of this save's own, then
/// renamed into place, so that a reader never sees one half written.
pub(crate) fn save(
    key: u64,
    laws: &[Law],
    program: Option<&sound_law::Program<'static>>,
    paradigms: &[Paradigm<'_>],
    assignment: &[u16],
) {
    let Some(path) = path(key) else {
        return;
    };
    let writer = WRITER.fetch_add(1, Ordering::Relaxed);
    let partial = path.with_extension(format!("partial-{}-{writer}", std::process::id()));
    // Not this writer's file to clean up if it couldn't make it (another
    // process's, of the same id in another PID namespace).
    let Ok(file) = std::fs::create_dir_all(path.parent().unwrap_or(&path))
        .and_then(|()| std::fs::File::create_new(&partial))
    else {
        return;
    };
    let mut gz = GzEncoder::new(file, Compression::fast());
    let written = serde_json::to_writer(&mut gz, &(laws, program, paradigms, assignment))
        .map_err(|e| e.to_string())
        .and_then(|()| gz.finish().map_err(|e| e.to_string()));
    if written.is_err() || std::fs::rename(&partial, &path).is_err() {
        let _ = std::fs::remove_file(&partial);
    }
}
