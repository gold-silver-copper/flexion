//! The sound-law stage's results kept on disk for experiments (`xtask try`
//! and `sweep`), by a hash of all it reads and of its own source: a rerun
//! that changes only later stages skips it. Off unless [`keep_in`] turned
//! it on, so never for a build.

use crate::Hashing;
use crate::laws::Law;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use flexion::Paradigm;
use flexion_learn::stage::{Cache, Results};
use std::fmt::{Debug, Write as _};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

/// Keep the stage's results in `dir` from now on.
pub fn keep_in(dir: PathBuf) {
    flexion_learn::stage::set(Box::new(DiskCache(dir)));
}

/// The source of the stage and of all it calls: a change to any of it is a
/// new key.
const SOURCE: &[&str] = &[
    include_str!("../../flexion-learn/src/lib.rs"),
    include_str!("../../flexion-learn/src/laws.rs"),
    include_str!("../../flexion-learn/src/laws/harmony.rs"),
    include_str!("../../flexion-learn/src/learn.rs"),
    include_str!("../../flexion-learn/src/bits.rs"),
    include_str!("../../flexion-learn/src/eval.rs"),
    include_str!("../../flexion-learn/src/par.rs"),
    include_str!("../../flexion-learn/src/phrase.rs"),
    include_str!("../../flexion-learn/src/stage.rs"),
    include_str!("stage.rs"),
    include_str!("../../flexion/src/orthography.rs"),
    include_str!("../../flexion/src/paradigm.rs"),
    include_str!("../../flexion/src/pattern.rs"),
    include_str!("../../flexion/src/stems.rs"),
    include_str!("../../sound-law/src/lib.rs"),
    include_str!("../../sound-law/src/compile.rs"),
    include_str!("../../sound-law/src/engine.rs"),
];

/// Numbers each save of this process, so that no two writers share a file.
static WRITER: AtomicU64 = AtomicU64::new(0);

struct DiskCache(PathBuf);

impl DiskCache {
    fn path(&self, key: u64) -> PathBuf {
        self.0.join(format!("laws-{key:016x}.json.gz"))
    }
}

impl Cache for DiskCache {
    fn key(&self, inputs: &[&dyn Debug]) -> u64 {
        let mut hash = Hashing::new();
        for source in SOURCE {
            let _ = hash.write_str(source);
        }
        for input in inputs {
            let _ = write!(hash, "{input:?}\u{1f}");
        }
        hash.finish()
    }

    fn load(&self, key: u64) -> Option<Results> {
        let file = std::fs::File::open(self.path(key)).ok()?;
        serde_json::from_reader(GzDecoder::new(file)).ok()
    }

    fn save(
        &self,
        key: u64,
        laws: &[Law],
        program: Option<&sound_law::Program<'static>>,
        paradigms: &[Paradigm<'_>],
        assignment: &[u16],
    ) {
        let path = self.path(key);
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
}
