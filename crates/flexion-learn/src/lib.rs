//! Dataset-neutral learner and evaluator for [`flexion::Grammar`]: learns
//! paradigms, sound laws, inter-cell relations, stem slots, stress, marks,
//! prefixes, compounds, and exceptions from plain inflection tables ([`Entry`]).

use std::cell::Cell;
use std::hash::BuildHasher;

/// Hash maps and sets with a fixed hasher of this crate's own ([`Fnv`]): no
/// toolchain changes it, and nothing the learner writes may depend on the
/// order it fills them in (a test runs under another seed via [`with_seed`]
/// and produces the same grammar).
pub type HashMap<K, V> = std::collections::HashMap<K, V, Fixed>;
pub type HashSet<K> = std::collections::HashSet<K, Fixed>;

/// FNV-1a's 64-bit offset basis.
const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

thread_local! {
    /// Where new [`Fixed`] hashers on this thread start: [`OFFSET`], unless
    /// [`with_seed`] overrides it for the duration of a call.
    static SEED: Cell<u64> = const { Cell::new(OFFSET) };
}

/// See [`HashMap`]: snapshots this thread's seed when constructed via
/// [`Default`] so an existing map's hashes never shift if [`with_seed`] runs
/// later or on another thread. [`Fixed::new`] always starts at FNV-1a's
/// offset basis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fixed(u64);

impl Fixed {
    /// A builder starting from FNV-1a's offset basis, regardless of any
    /// active [`with_seed`] scope.
    pub const fn new() -> Fixed {
        Fixed(OFFSET)
    }
}

impl Default for Fixed {
    fn default() -> Fixed {
        Fixed(current_seed())
    }
}

impl BuildHasher for Fixed {
    type Hasher = Fnv;

    fn build_hasher(&self) -> Fnv {
        Fnv(self.0)
    }
}

/// FNV-1a over the bytes hashed, its result mixed (Murmur3's finalizer) so
/// that every bit of it counts.
#[derive(Debug, Clone, Copy)]
pub struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Fnv {
        Fnv(OFFSET)
    }
}

impl std::hash::Hasher for Fnv {
    fn finish(&self) -> u64 {
        let mut h = self.0;
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^ (h >> 33)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

pub(crate) fn current_seed() -> u64 {
    SEED.with(Cell::get)
}

/// Run `f` with every [`HashMap`] and [`HashSet`] made on this thread (and on
/// [`crate::par::map`] worker threads it spawns) starting from `seed`: for the
/// test that the learner's output doesn't depend on the order its hash maps
/// are filled in. Restores the previous seed on return or unwind.
#[doc(hidden)]
pub fn with_seed<R>(seed: u64, f: impl FnOnce() -> R) -> R {
    struct Restore(u64);
    impl Drop for Restore {
        fn drop(&mut self) {
            SEED.with(|s| s.set(self.0));
        }
    }
    let previous = SEED.with(|s| s.replace(seed));
    let _guard = Restore(previous);
    f()
}

/// The hash a cache is kept under, written to as text or bytes: [`Fnv`] from
/// FNV's own offset basis, whatever a test seeded.
pub struct Hashing(Fnv);

impl Hashing {
    pub fn new() -> Hashing {
        Hashing(Fnv(OFFSET))
    }

    pub fn finish(&self) -> u64 {
        std::hash::Hasher::finish(&self.0)
    }
}

impl Default for Hashing {
    fn default() -> Hashing {
        Hashing::new()
    }
}

impl std::fmt::Write for Hashing {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        std::hash::Hasher::write(&mut self.0, s.as_bytes());
        Ok(())
    }
}

impl std::io::Write for Hashing {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        std::hash::Hasher::write(&mut self.0, bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn default_true() -> bool {
    true
}

/// One word's inflection table: dataset-neutral input to the learner and
/// evaluator.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    /// The headword, case-folded when the language folds case.
    pub lemma: String,
    /// The headword written in full (with stress, length, or diacritics).
    pub full: String,
    /// The lookup key: `full`'s letters, without stress marks.
    pub key: String,
    /// Attested forms per cell, as written, in preference order.
    pub cells: Vec<Vec<String>>,
    /// One value index per inherent feature (`u8::MAX` if unknown).
    pub inherent: Vec<u8>,
    /// Stable input ordering for deterministic homograph tie-breaking.
    pub order: usize,
    /// Commonness or priority weight (higher preferred when sampling or naming
    /// paradigms; e.g., sense count in a dictionary).
    #[serde(default)]
    pub weight: u16,
    /// Source corpus index: `0` for the primary corpus, `1+` for supplementary
    /// sources.
    #[serde(default)]
    pub source: u8,
    /// Whether this word may be picked to name a learned paradigm (`false` for
    /// vulgar or otherwise unsuitable headwords).
    #[serde(default = "default_true")]
    pub nameable: bool,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            lemma: String::new(),
            full: String::new(),
            key: String::new(),
            cells: Vec::new(),
            inherent: Vec::new(),
            order: 0,
            weight: 1,
            source: 0,
            nameable: true,
        }
    }
}

pub mod baseline;
pub mod bits;
pub mod ceiling;
pub mod choose;
pub mod eval;
pub mod laws;
pub mod learn;
pub mod length;
pub mod marks;
pub mod measure;
pub mod par;
pub(crate) mod phrase;
pub mod relations;
pub mod script;
pub mod skeleton;
pub mod stage;
pub mod stems;
pub mod trace;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_seed_is_scoped_and_never_corrupts_live_maps() {
        let mut outer: HashMap<&str, u32> = HashMap::default();
        for (i, k) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
            outer.insert(k, i as u32);
        }
        let alt = 0x9e37_79b9_7f4a_7c15;
        let inner_seed = alt ^ 0xff;
        let inner = with_seed(alt, || {
            // Existing map keeps its original seed.
            for (i, k) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
                assert_eq!(outer.get(k), Some(&(i as u32)));
            }
            // A fresh default map inside `with_seed` captures `alt` and hashes from it.
            let mut m: HashMap<&str, u32> = HashMap::default();
            assert_eq!(m.hasher(), &Fixed(alt));
            assert_eq!(m.hasher().build_hasher().0, alt);
            assert_ne!(m.hasher(), &Fixed::new());
            m.insert("k", 7);
            // A plain thread spawned while `with_seed` is active keeps `OFFSET`.
            let plain = std::thread::spawn(|| *HashMap::<&str, u32>::default().hasher())
                .join()
                .expect("plain thread");
            assert_eq!(plain, Fixed::new());
            // Worker threads spawned by `par::map` inherit `alt`.
            let workers =
                crate::par::map(&[0, 1, 2, 3], |_| *HashMap::<u8, u8>::default().hasher());
            assert_eq!(workers, vec![Fixed(alt); 4]);
            // Nested `with_seed` restores the outer seed on both return and unwind.
            with_seed(inner_seed, || {
                assert_eq!(HashMap::<u8, u8>::default().hasher(), &Fixed(inner_seed));
            });
            assert_eq!(current_seed(), alt);
            assert!(
                std::panic::catch_unwind(|| {
                    with_seed(inner_seed, || panic!("unwind"));
                })
                .is_err()
            );
            assert_eq!(current_seed(), alt);
            m
        });
        assert_eq!(current_seed(), OFFSET);
        // The map built under `alt` still resolves its keys after return.
        assert_eq!(inner.hasher(), &Fixed(alt));
        assert_eq!(inner.get("k"), Some(&7));
    }
}
