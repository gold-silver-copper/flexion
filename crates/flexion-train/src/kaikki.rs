//! The Kaikki (wiktextract) JSONL schema, as far as the trainer reads it, and
//! a streaming reader that never loads a dump into memory.

use serde::Deserialize;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct Entry {
    pub word: String,
    #[serde(default)]
    pub pos: String,
    #[serde(default)]
    pub lang_code: String,
    #[serde(default)]
    pub forms: Vec<Form>,
    #[serde(default)]
    pub senses: Vec<Sense>,
    #[serde(default)]
    pub head_templates: Vec<HeadTemplate>,
    /// The templates that write the entry's inflection tables, with their
    /// arguments: the editors' own analysis (see
    /// [`crate::extract::Editors`]).
    #[serde(default)]
    pub inflection_templates: Vec<Template>,
    /// Tags of the word itself (other editions put gender and aspect here).
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub categories: Vec<Category>,
    /// Syllable breaks of the headword (`пры́`, `гать`), which some editions
    /// write with stress.
    #[serde(default)]
    pub hyphenations: Vec<Hyphenation>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Hyphenation {
    #[serde(default)]
    pub parts: Vec<String>,
}

/// A category the entry is in: a plain name, or an object with one.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Category {
    Name(String),
    Named { name: String },
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Form {
    pub form: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub source: Option<String>,
    /// Labels other editions leave untranslated (`Nominativ`).
    #[serde(default)]
    pub raw_tags: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Sense {
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HeadTemplate {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub expansion: String,
    /// Its arguments, as the editors wrote them (any JSON, so that an odd
    /// one never makes the entry unreadable).
    #[serde(default)]
    pub args: std::collections::BTreeMap<String, serde_json::Value>,
}

/// An inflection template and its arguments.
#[derive(Debug, Clone, Deserialize)]
pub struct Template {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub args: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Stream every entry of a dump (`.jsonl` or `.jsonl.gz`). Lines that fail
/// to parse are counted; more than 0.1% of them is an error, since it means
/// the schema changed and words would silently vanish.
pub fn for_each_entry(path: &Path, mut f: impl FnMut(Entry)) -> Result<Stats, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let reader: Box<dyn Read> = if path.extension().is_some_and(|e| e == "gz") {
        Box::new(flate2::read::GzDecoder::new(file))
    } else {
        Box::new(file)
    };
    let mut stats = Stats::default();
    for line in BufReader::with_capacity(1 << 20, reader).lines() {
        let line = line.map_err(|e| format!("{}: {e}", path.display()))?;
        stats.lines += 1;
        match serde_json::from_str::<Entry>(&line) {
            Ok(e) => f(e),
            Err(_) => stats.failures += 1,
        }
    }
    if stats.failures * 1000 > stats.lines {
        return Err(format!(
            "{}: {} of {} lines failed to parse; the Kaikki schema probably changed",
            path.display(),
            stats.failures,
            stats.lines
        ));
    }
    Ok(stats)
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Stats {
    pub lines: usize,
    pub failures: usize,
}

/// A file's size in bytes and SHA-256 (in hex), as an extract records the
/// dumps it read (see [`crate::extract::Header`]).
pub fn digest(path: &Path) -> Result<(u64, String), String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut sha = Sha256::default();
    std::io::copy(&mut BufReader::with_capacity(1 << 20, file), &mut sha)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((sha.length, sha.finish()))
}

/// SHA-256 (FIPS 180-4), written out: the workspace has no hashing crate.
struct Sha256 {
    state: [u32; 8],
    /// Bytes read since the last whole block.
    pending: Vec<u8>,
    length: u64,
}

impl Default for Sha256 {
    fn default() -> Sha256 {
        Sha256 {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            pending: Vec::with_capacity(128),
            length: 0,
        }
    }
}

const ROUNDS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

impl Sha256 {
    fn update(&mut self, bytes: &[u8]) {
        self.length = self.length.wrapping_add(bytes.len() as u64);
        self.pending.extend_from_slice(bytes);
        let (blocks, _) = self.pending.as_chunks::<64>();
        for block in blocks {
            compress(&mut self.state, block);
        }
        let whole = blocks.len() * 64;
        self.pending.drain(..whole);
    }

    fn finish(mut self) -> String {
        let bits = self.length.wrapping_mul(8);
        let mut tail = vec![0x80];
        tail.resize((119 - self.pending.len()) % 64 + 1, 0);
        tail.extend_from_slice(&bits.to_be_bytes());
        self.update(&tail);
        self.state.iter().map(|w| format!("{w:08x}")).collect()
    }
}

impl std::io::Write for Sha256 {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// One 64-byte block into the state.
fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    // The message schedule's last sixteen words, oldest first.
    let mut w = [0u32; 16];
    for (word, bytes) in w.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for k in ROUNDS {
        let [w0, w1, _, _, _, _, _, _, _, w9, _, _, _, _, w14, _] = w;
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let choice = (e & f) ^ (!e & g);
        let t1 = h
            .wrapping_add(s1)
            .wrapping_add(choice)
            .wrapping_add(k)
            .wrapping_add(w0);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let majority = (a & b) ^ (a & c) ^ (b & c);
        let t2 = s0.wrapping_add(majority);
        (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        let sigma0 = w1.rotate_right(7) ^ w1.rotate_right(18) ^ (w1 >> 3);
        let sigma1 = w14.rotate_right(17) ^ w14.rotate_right(19) ^ (w14 >> 10);
        w.rotate_left(1);
        if let Some(last) = w.last_mut() {
            *last = sigma1
                .wrapping_add(w9)
                .wrapping_add(sigma0)
                .wrapping_add(w0);
        }
    }
    for (s, v) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *s = s.wrapping_add(v);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sha256_gives_the_standards_digests() {
        let digest = |bytes: &[u8], pieces: usize| {
            let mut sha = super::Sha256::default();
            for piece in bytes.chunks(pieces.max(1)) {
                sha.update(piece);
            }
            sha.finish()
        };
        let two_blocks = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        for pieces in [1, 7, 64, 1000] {
            assert_eq!(
                digest(b"", pieces),
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
            );
            assert_eq!(
                digest(b"abc", pieces),
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
            );
            assert_eq!(
                digest(two_blocks, pieces),
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
            );
        }
        // A million `a`s: many blocks, and a length past one byte's bits.
        assert_eq!(
            digest(&vec![b'a'; 1_000_000], 4096),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }
}
