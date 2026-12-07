//! Optional stage cache hook for [`crate::learn`]: keeps the pure learner
//! free of filesystem and compression dependencies while letting CLI runners
//! cache the sound-law stage across experiments.

use crate::laws::Law;
use flexion::Paradigm;
use std::fmt::Debug;
use std::sync::OnceLock;

/// What the sound-law stage produces: its laws, the program they compile to,
/// the paradigms, and the words' assignment after it.
pub type Results = (
    Vec<Law>,
    Option<sound_law::Program<'static>>,
    Vec<Paradigm<'static>>,
    Vec<u16>,
);

/// Persistence backend for the sound-law stage.
pub trait Cache: Send + Sync {
    fn key(&self, inputs: &[&dyn Debug]) -> u64;
    fn load(&self, key: u64) -> Option<Results>;
    fn save(
        &self,
        key: u64,
        laws: &[Law],
        program: Option<&sound_law::Program<'static>>,
        paradigms: &[Paradigm<'_>],
        assignment: &[u16],
    );
}

static CACHE: OnceLock<Box<dyn Cache>> = OnceLock::new();

/// Install a stage cache backend for this process (first call wins; subsequent
/// calls are ignored).
pub fn set(cache: Box<dyn Cache>) {
    let _ = CACHE.set(cache);
}

pub(crate) fn key(inputs: &[&dyn Debug]) -> Option<u64> {
    Some(CACHE.get()?.key(inputs))
}

pub(crate) fn load(key: u64) -> Option<Results> {
    CACHE.get()?.load(key)
}

pub(crate) fn save(
    key: u64,
    laws: &[Law],
    program: Option<&sound_law::Program<'static>>,
    paradigms: &[Paradigm<'_>],
    assignment: &[u16],
) {
    if let Some(cache) = CACHE.get() {
        cache.save(key, laws, program, paradigms, assignment);
    }
}
