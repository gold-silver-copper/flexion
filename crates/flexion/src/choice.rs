//! Choices: what a word's ending says about it (which paradigm it follows,
//! where it is stressed, its gender), learned from the dictionary as an
//! ordered list of rules, with the words no rule gets right listed.

use crate::Label;
use std::borrow::Cow;

/// How an auxiliary cue projects a word before matching its rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CueKind {
    /// Word's beginning (prefixes, [`Side::Start`]).
    Start,
    /// Consonant/vowel skeleton read from the end (`'V'` for vowels, `'C'`
    /// for consonants, keeping [`crate::WORD_END`]).
    Cv,
    /// Vowel tier read from the end (only vowels and [`crate::WORD_END`]).
    Vowels,
    /// Lemma's written stress tag (see [`crate::stress_tag`]), read from the
    /// end (`"0"` ultima, `"2"` antepenult; `"a0"`/`"b0"` with accent kind).
    Stress,
    /// Whether the lemma is a single word (`'s'`) or a multi-word phrase
    /// (`'m'`), paired with its final consonant/vowel class (`'C'`/`'V'`) when
    /// vowels are known (`"sV"`, `"mV"`, `"sC"`, `"mC"`), read from the end.
    Phrase,
    /// Cross-POS derivational relatives: probe rules `"{dropped}+{suffix}"`
    /// match a word whose stem (after stripping `dropped`) plus `suffix`
    /// hashes into [`Cue::hashes`].
    Relatives,
    /// Same-POS prefix-stripped base/sibling stem consensus: strips a mined
    /// prefix from [`BaseTable::prefixes`] and looks up the remaining stem
    /// hash in [`BaseTable::stems`] (preferring prefixed sibling consensus
    /// over simplex fallback).
    Base,
}

/// Separator between a dropped lemma ending and an appended relative suffix
/// in [`CueKind::Relatives`] probe rules (`"{dropped}+{suffix}"`).
pub const RELATIVE_SEP: char = '+';

/// Minimum stem length (in Unicode scalar values) required for a
/// [`CueKind::Relatives`] probe with `dropped` ending: 3 characters for
/// 0–1 stripped characters, 4 characters for 2+ stripped characters.
pub fn min_relative_stem(dropped: &str) -> usize {
    if dropped.chars().count() <= 1 { 3 } else { 4 }
}

/// Deterministic 32-bit hash (XOR-folded 64-bit FNV-1a) of a key for
/// [`CueKind::Relatives`].
pub fn relative_hash(word: &str) -> u32 {
    relative_hash_pair(word, "")
}

/// Deterministic 32-bit hash (XOR-folded 64-bit FNV-1a) of `stem` concatenated
/// with `suffix` without allocating.
fn relative_hash_pair(stem: &str, suffix: &str) -> u32 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in stem.as_bytes().iter().chain(suffix.as_bytes()) {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    #[allow(clippy::cast_possible_truncation)]
    {
        (h ^ (h >> 32)) as u32
    }
}

impl CueKind {
    /// Which end of the projected string this cue's rules read.
    pub const fn side(self) -> Side {
        match self {
            CueKind::Start => Side::Start,
            CueKind::Cv
            | CueKind::Vowels
            | CueKind::Stress
            | CueKind::Phrase
            | CueKind::Relatives
            | CueKind::Base => Side::End,
        }
    }
}

fn phrase_tag(word: &str, vowels: &str) -> &'static str {
    // Only whitespace (not hyphens) separates multi-word phrases; `has_phrase`
    // in `flexion-learn` and the subsumption check in `Cue::log_ratios` mirror
    // this definition.
    let plain = word.strip_prefix(crate::WORD_END).unwrap_or(word).trim();
    let Some(last) = plain.chars().next_back() else {
        return "";
    };
    let multi = plain.chars().any(char::is_whitespace);
    if vowels.is_empty() {
        if multi { "m" } else { "s" }
    } else {
        match (multi, vowels.contains(last)) {
            (true, true) => "mV",
            (true, false) => "mC",
            (false, true) => "sV",
            (false, false) => "sC",
        }
    }
}

/// Project `word` into the string an auxiliary cue of `kind` reads. For
/// [`CueKind::Stress`], the caller supplies the tag from [`crate::stress_tag`]
/// directly and this returns an empty string.
pub fn project_cue(kind: CueKind, word: &str, vowels: &str) -> String {
    match kind {
        CueKind::Start => word
            .strip_prefix(crate::WORD_END)
            .unwrap_or(word)
            .to_string(),
        CueKind::Cv => word
            .chars()
            .map(|c| {
                if c == crate::WORD_END {
                    c
                } else if vowels.contains(c) {
                    'V'
                } else {
                    'C'
                }
            })
            .collect(),
        CueKind::Vowels => word
            .chars()
            .filter(|&c| c == crate::WORD_END || vowels.contains(c))
            .collect(),
        CueKind::Stress | CueKind::Relatives | CueKind::Base => String::new(),
        CueKind::Phrase => phrase_tag(word, vowels).to_string(),
    }
}

/// Compact lookup table for [`CueKind::Base`]: data-driven inseparable
/// prefixes, sorted unique packed `(stem_hash, label_index, is_sibling)`
/// entries, and leave-one-out `(hits, misses)` counts for sibling and simplex
/// matches.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct BaseTable<'a> {
    /// Mined prefixes, sorted longest-first (ties lexicographically).
    pub prefixes: Cow<'a, [Cow<'a, str>]>,
    /// Sorted unique packed entries:
    /// `(u64::from(relative_hash(stem)) << 32) | ((label_index as u64) << 1) | u64::from(is_sibling)`.
    pub stems: Cow<'a, [u64]>,
    /// Leave-one-out `(hits, misses)` for prefixed sibling stem matches.
    pub sibling: (u32, u32),
    /// Leave-one-out `(hits, misses)` for simplex-only stem matches.
    pub simplex: (u32, u32),
}

impl BaseTable<'_> {
    /// Maximum label index that fits in a packed [`BaseTable::stems`] entry.
    pub const MAX_LABEL_INDEX: usize = 0x7fff_ffff;

    /// Pack `(hash, label_index, is_sibling)` into one sorted-table entry, or
    /// `None` if `label_index` exceeds [`BaseTable::MAX_LABEL_INDEX`].
    pub fn pack(hash: u32, label_index: usize, is_sibling: bool) -> Option<u64> {
        let idx = u32::try_from(label_index).ok()?;
        if idx > 0x7fff_ffff {
            return None;
        }
        Some((u64::from(hash) << 32) | (u64::from(idx) << 1) | u64::from(is_sibling))
    }

    /// Unpack a [`BaseTable::stems`] entry into `(hash, label_index, is_sibling)`.
    pub const fn unpack(entry: u64) -> (u32, usize, bool) {
        #[allow(clippy::cast_possible_truncation)]
        let hash = (entry >> 32) as u32;
        #[allow(clippy::cast_possible_truncation)]
        let idx = ((entry >> 1) & 0x7fff_ffff) as usize;
        let is_sibling = (entry & 1) != 0;
        (hash, idx, is_sibling)
    }

    /// Look up `stem` by its 32-bit [`relative_hash`], returning
    /// `(label_index, is_sibling)` if present.
    pub fn lookup(&self, stem: &str) -> Option<(usize, bool)> {
        let h = relative_hash(stem);
        let pos = self.stems.partition_point(|&e| (e >> 32) < u64::from(h));
        let &entry = self.stems.get(pos)?;
        let (eh, idx, is_sibling) = Self::unpack(entry);
        (eh == h).then_some((idx, is_sibling))
    }

    /// Whether `prefixes` is non-empty, contains no empty strings, and is
    /// strictly sorted longest-first (ties lexicographically), and `stems` has
    /// strictly increasing 32-bit hashes.
    pub fn is_valid(&self) -> bool {
        let prefixes_ok = !self.prefixes.is_empty()
            && self.prefixes.iter().all(|p| !p.is_empty())
            && self.prefixes.is_sorted_by(|a, b| {
                b.len()
                    .cmp(&a.len())
                    .then_with(|| a.as_ref().cmp(b.as_ref()))
                    .is_lt()
            });
        let stems_ok = self.stems.is_sorted_by(|a, b| (a >> 32) < (b >> 32));
        prefixes_ok && stems_ok
    }
}

#[cfg(feature = "serde")]
impl<'de, 'a> serde::Deserialize<'de> for BaseTable<'a> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Fields<'a> {
            prefixes: Cow<'a, [Cow<'a, str>]>,
            stems: Cow<'a, [u64]>,
            sibling: (u32, u32),
            simplex: (u32, u32),
        }
        let f = Fields::deserialize(d)?;
        let table = BaseTable {
            prefixes: f.prefixes,
            stems: f.stems,
            sibling: f.sibling,
            simplex: f.simplex,
        };
        if !table.is_valid() {
            return Err(serde::de::Error::custom(
                "invalid BaseTable: prefixes must be non-empty and sorted, and stems strictly increasing",
            ));
        }
        Ok(table)
    }
}

/// One auxiliary cue combined with a [`Choice`]'s main ending rules via
/// weighted Bayes factors.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Cue<'a, L: Label> {
    /// How words are projected before matching [`Cue::rules`].
    pub kind: CueKind,
    /// Exponent applied to this cue's Bayes factors (must be finite and `> 0`
    /// to take effect).
    pub weight: f32,
    /// Rules over projected strings: sorted lexicographically for
    /// [`CueKind::Start`], by [`by_ending`] for [`CueKind::Cv`],
    /// [`CueKind::Vowels`], [`CueKind::Stress`], and [`CueKind::Phrase`], and
    /// base ending rules followed by priority-ordered `"{dropped}+{suffix}"`
    /// probes for [`CueKind::Relatives`].
    pub rules: Cow<'a, [Rule<'a, L>]>,
    /// For [`CueKind::Relatives`]: sorted 32-bit hashes of the relevant
    /// training keys from other parts of speech; empty for other cue kinds.
    /// A prefilter that trades exactness for size: two keys may share a hash
    /// (FNV-1a folded to 32 bits), so a probe can match a relative that isn't there.
    #[cfg_attr(
        feature = "serde",
        serde(default = "empty_hashes", skip_serializing_if = "is_empty_hashes")
    )]
    pub hashes: Cow<'a, [u32]>,
    /// For [`CueKind::Base`]: mined prefixes and compact stem-to-label lookup
    /// table; `None` for other cue kinds.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub base: Option<BaseTable<'a>>,
}

#[cfg(feature = "serde")]
fn empty_cues<'a, L: Label>() -> Cow<'a, [Cue<'a, L>]> {
    Cow::Borrowed(&[])
}

#[cfg(feature = "serde")]
fn empty_hashes<'a>() -> Cow<'a, [u32]> {
    Cow::Borrowed(&[])
}

#[cfg(feature = "serde")]
fn is_empty_hashes(hashes: &[u32]) -> bool {
    hashes.is_empty()
}

#[cfg(feature = "serde")]
impl<'de, 'a, L: Label + serde::Deserialize<'de>> serde::Deserialize<'de> for Cue<'a, L> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(bound(deserialize = "L: serde::Deserialize<'de>"))]
        struct Fields<'a, L: Label> {
            kind: CueKind,
            weight: f32,
            rules: Cow<'a, [Rule<'a, L>]>,
            #[serde(default = "empty_hashes")]
            hashes: Cow<'a, [u32]>,
            #[serde(default)]
            base: Option<BaseTable<'a>>,
        }
        let f = Fields::deserialize(d)?;
        let cue = Cue {
            kind: f.kind,
            weight: f.weight,
            rules: f.rules,
            hashes: f.hashes,
            base: f.base,
        };
        if !cue.is_valid() {
            return Err(serde::de::Error::custom(
                "invalid Cue: Base cues require a valid base table and empty hashes; non-Base cues must have no base table",
            ));
        }
        Ok(cue)
    }
}

impl<'a, L: Label> Cue<'a, L> {
    /// Whether this cue's auxiliary fields match its [`Cue::kind`]:
    /// [`CueKind::Base`] requires a valid [`BaseTable`] and empty `hashes`;
    /// other cue kinds must have `base: None`.
    pub fn is_valid(&self) -> bool {
        if self.kind == CueKind::Base {
            self.base.as_ref().is_some_and(BaseTable::is_valid) && self.hashes.is_empty()
        } else {
            self.base.is_none()
        }
    }

    /// Log Bayes factors (`ln P_cue(l | proj(word)) - ln P_cue(l | proj(decisive))`)
    /// for each label in `labels`, or `None` when this cue adds no non-subsumed
    /// information beyond the matched literal `decisive_ending`.
    pub fn log_ratios(
        &self,
        word: &str,
        vowels: &str,
        stress: &str,
        decisive_ending: &str,
        smoothing: f32,
        labels: &[L],
    ) -> Option<Vec<f64>> {
        if self.kind == CueKind::Base {
            let base = self.base.as_ref()?;
            if base.prefixes.is_empty()
                || base.stems.is_empty()
                || labels.len() < 2
                || decisive_ending.starts_with(crate::WORD_END)
            {
                return None;
            }
            let plain = word.strip_prefix(crate::WORD_END).unwrap_or(word);
            if plain.is_empty() || plain.contains(char::is_whitespace) {
                return None;
            }
            // Try every matching prefix (longest-first); prefer sibling
            // consensus over simplex fallback, and longer prefix within a tier.
            let mut best: Option<(bool, usize, L)> = None;
            for p in base.prefixes.iter() {
                let Some(rest) = plain.strip_prefix(p.as_ref()) else {
                    continue;
                };
                if rest.chars().count() < crate::MIN_PREFIXED_STEM {
                    continue;
                }
                let Some((idx, is_sibling)) = base.lookup(rest) else {
                    continue;
                };
                let Some(pred) = L::from_index(idx) else {
                    continue;
                };
                if !labels.contains(&pred) {
                    continue;
                }
                let key = (is_sibling, p.len());
                if best.is_none_or(|(b_sib, b_len, _)| key > (b_sib, b_len)) {
                    best = Some((is_sibling, p.len(), pred));
                }
            }
            let (is_sibling, _, pred) = best?;
            let (hits, misses) = if is_sibling {
                base.sibling
            } else {
                base.simplex
            };
            let s = f64::from(smoothing).max(0.5);
            let total = f64::from(hits) + f64::from(misses);
            let p_hit = (f64::from(hits) + s) / (total + 2.0 * s);
            if p_hit <= 0.5 {
                return None;
            }
            #[allow(clippy::cast_precision_loss)]
            let k_minus_1 = (labels.len() - 1) as f64;
            let boost = (p_hit / (1.0 - p_hit)).ln() + k_minus_1.ln();
            return Some(
                labels
                    .iter()
                    .map(|&l| if l == pred { boost } else { 0.0 })
                    .collect(),
            );
        }
        if self.rules.is_empty() {
            return None;
        }
        if matches!(self.kind, CueKind::Cv | CueKind::Vowels) && vowels.is_empty() {
            return None;
        }
        if self.kind == CueKind::Stress && stress.is_empty() {
            return None;
        }
        let (chain, denom_chain): (Vec<&Rule<'a, L>>, Vec<&Rule<'a, L>>) =
            if self.kind == CueKind::Relatives {
                if self.hashes.is_empty() || decisive_ending.starts_with(crate::WORD_END) {
                    return None;
                }
                let plain = word.strip_prefix(crate::WORD_END).unwrap_or(word);
                if plain.is_empty() || plain.contains(RELATIVE_SEP) {
                    return None;
                }
                let matched = self.rules.iter().find_map(|r| {
                    let (dropped, suffix) = r.ending.split_once(RELATIVE_SEP)?;
                    let stem = plain.strip_suffix(dropped)?;
                    if stem.chars().count() < min_relative_stem(dropped) {
                        return None;
                    }
                    let h = relative_hash_pair(stem, suffix);
                    self.hashes.binary_search(&h).ok().map(|_| (r, dropped))
                });
                let (probe_rule, dropped) = matched?;
                let root = self.rules.iter().find(|r| r.ending.is_empty())?;
                let denom = if dropped.is_empty() {
                    vec![root]
                } else {
                    let base = self.rules.iter().find(|r| r.ending.as_ref() == dropped)?;
                    vec![root, base]
                };
                let mut num = denom.clone();
                num.push(probe_rule);
                (num, denom)
            } else {
                let projected: Cow<'_, str> = match self.kind {
                    CueKind::Stress => Cow::Borrowed(stress),
                    CueKind::Phrase => Cow::Borrowed(phrase_tag(word, vowels)),
                    _ => Cow::Owned(project_cue(self.kind, word, vowels)),
                };
                let chain = Choice::chain_in(self.kind.side(), &self.rules, &projected);
                let &cue_decisive = chain.last()?;
                if cue_decisive.ending.is_empty() {
                    return None;
                }
                // Conditional denominator: what `decisive_ending` (or the final C/V
                // class for vowel-conditioned `Phrase`) already implies in this cue
                // (empty root `""` for prefixes, stress, and vowel-free `Phrase`; `"V"`
                // or `"C"` for vowel-conditioned `Phrase`; the projected suffix chain
                // for `Cv`/`Vowels`, preventing full/partial double-counting).
                let denom_chain: Vec<&Rule<'a, L>> = match self.kind {
                    CueKind::Start => {
                        let dec_chars = decisive_ending
                            .strip_prefix(crate::WORD_END)
                            .unwrap_or(decisive_ending)
                            .chars()
                            .count();
                        if dec_chars >= projected.chars().count() {
                            return None;
                        }
                        let root = self.rules.iter().find(|r| r.ending.is_empty())?;
                        vec![root]
                    }
                    CueKind::Stress => {
                        if decisive_ending.starts_with(crate::WORD_END) {
                            return None;
                        }
                        let root = self.rules.iter().find(|r| r.ending.is_empty())?;
                        vec![root]
                    }
                    CueKind::Phrase => {
                        if decisive_ending.starts_with(crate::WORD_END)
                            || decisive_ending.chars().any(char::is_whitespace)
                        {
                            return None;
                        }
                        // Vowel-conditioned `Phrase` always conditions on the word's
                        // final C/V class (`P(l | m/s, V/C) / P(l | V/C)`), so bare
                        // `"V"`/`"C"` never fires as a phrase cue or double-counts with
                        // `CueKind::Cv`, and a missing `"V"`/`"C"` denominator abstains.
                        let base_proj = match projected.as_ref() {
                            "mV" | "sV" => "V",
                            "mC" | "sC" => "C",
                            _ => "",
                        };
                        if cue_decisive.ending.len() <= base_proj.len() {
                            return None;
                        }
                        if base_proj.is_empty() {
                            let root = self.rules.iter().find(|r| r.ending.is_empty())?;
                            vec![root]
                        } else {
                            let bc = Choice::chain_in(self.kind.side(), &self.rules, base_proj);
                            if bc.last().map(|r| r.ending.as_ref()) != Some(base_proj) {
                                return None;
                            }
                            bc
                        }
                    }
                    CueKind::Cv | CueKind::Vowels => {
                        let base_proj = project_cue(self.kind, decisive_ending, vowels);
                        if cue_decisive.ending.chars().count() <= base_proj.chars().count() {
                            return None;
                        }
                        let bc = Choice::chain_in(self.kind.side(), &self.rules, &base_proj);
                        if bc.is_empty() {
                            let root = self.rules.iter().find(|r| r.ending.is_empty())?;
                            vec![root]
                        } else {
                            bc
                        }
                    }
                    CueKind::Relatives | CueKind::Base => return None,
                };
                (chain, denom_chain)
            };
        let denom = denom_chain
            .iter()
            .fold(Vec::new(), |acc, r| blend(&r.counts, &acc, smoothing));
        if denom.is_empty() {
            return None;
        }
        let cue_dist = chain
            .iter()
            .fold(Vec::new(), |acc, r| blend(&r.counts, &acc, smoothing));
        if cue_dist.is_empty() {
            return None;
        }
        // O(L) dense lookup by label index when labels fit in a small table.
        let max_idx = labels
            .iter()
            .map(|l| l.index())
            .chain(cue_dist.iter().map(|(l, _)| l.index()))
            .chain(denom.iter().map(|(l, _)| l.index()))
            .max()
            .unwrap_or(0);
        if max_idx < 4096 {
            let mut num_tab = vec![1e-12_f64; max_idx + 1];
            for &(l, p) in &cue_dist {
                if let Some(slot) = num_tab.get_mut(l.index()) {
                    *slot = p.max(1e-12);
                }
            }
            let mut den_tab = vec![1e-12_f64; max_idx + 1];
            for &(l, p) in &denom {
                if let Some(slot) = den_tab.get_mut(l.index()) {
                    *slot = p.max(1e-12);
                }
            }
            Some(
                labels
                    .iter()
                    .map(|l| {
                        let i = l.index();
                        let num = num_tab.get(i).copied().unwrap_or(1e-12);
                        let den = den_tab.get(i).copied().unwrap_or(1e-12);
                        num.ln() - den.ln()
                    })
                    .collect(),
            )
        } else {
            let prob = |d: &[(L, f64)], l: L| {
                d.iter()
                    .find(|e| e.0 == l)
                    .map_or(1e-12, |e| e.1.max(1e-12))
            };
            Some(
                labels
                    .iter()
                    .map(|&l| prob(&cue_dist, l).ln() - prob(&denom, l).ln())
                    .collect(),
            )
        }
    }
}

/// One learned choice: rules on the word's ending (the longest ending the
/// word has decides; the rule with the empty ending covers every word), and
/// the words the rules get wrong. A choice can read beginnings instead (see
/// [`Side`]), and may carry auxiliary cues (see [`Cue`]).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Choice<'a, L: Label> {
    /// Which end of a word its rules read.
    pub side: Side,
    /// Sorted by their endings read backwards (see [`by_ending`]), so rules
    /// on related endings stand together: `а`, `ка`, `ска`, `ца`.
    pub rules: Cow<'a, [Rule<'a, L>]>,
    /// Words the rules don't decide right, with what they are, sorted by word.
    pub exceptions: Cow<'a, [(Cow<'a, str>, L)]>,
    /// Optional auxiliary cues (prefixes, CV skeleton, vowel tier, lexical
    /// stress, phrase structure, derivational relatives, prefix-stripped base/
    /// sibling consensus) combined with the main ending rules via weighted
    /// Bayes factors.
    #[cfg_attr(feature = "serde", serde(default = "empty_cues"))]
    pub cues: Cow<'a, [Cue<'a, L>]>,
}

/// Which end of a word a choice's rules read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Side {
    /// Its ending (the paradigm of `книга` is told by `-а`).
    #[default]
    End,
    /// Its beginning (a cue on how a word begins: `ge-`).
    Start,
}

/// One rule: the words with this ending (or beginning), and how they split.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Rule<'a, L: Label> {
    pub ending: Cow<'a, str>,
    /// How many of the dictionary's words with this ending take each value,
    /// commonest first.
    pub counts: Cow<'a, [(L, u32)]>,
    /// Productive (Yang's Tolerance Principle, judged by the trainer on the
    /// commonest words with this ending): its readings are `regular`, else
    /// `unsettled`.
    pub regular: bool,
}

/// How sure a choice is about a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "research", derive(serde::Serialize))]
pub enum Status {
    /// The dictionary says so: the word is listed.
    Listed,
    /// A productive rule: few enough exceptions that speakers extend it to
    /// new words (Yang's Tolerance Principle).
    Regular,
    /// No rule here is productive: the words with this ending split too
    /// evenly, and speakers vary.
    Unsettled,
    /// Few or no words of the dictionary have the cell: the form is made by
    /// analogy with cells words do have.
    Unattested,
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Status::Listed => "listed",
            Status::Regular => "regular",
            Status::Unsettled => "unsettled",
            Status::Unattested => "unattested",
        })
    }
}

/// One value a choice gives a word, with its probability and why.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading<'g, 'a, L: Label> {
    pub value: L,
    pub probability: f32,
    pub status: Status,
    /// The rule that decided, or `None` for a listed word.
    pub rule: Option<&'g Rule<'a, L>>,
}

impl<L: Label> std::fmt::Display for Reading<'_, '_, L> {
    /// `Книга (97%, regular): 1203 of 1210 words in -га`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?} ({:.0}%, {})",
            self.value,
            self.probability * 100.0,
            self.status
        )?;
        if let Some(evidence) = self.evidence() {
            write!(f, ": {evidence}")?;
        }
        Ok(())
    }
}

impl<'g, L: Label> Reading<'g, '_, L> {
    /// What the rule that decided saw (none for a listed word).
    pub fn evidence(&self) -> Option<crate::Evidence<'g>> {
        self.rule.map(|r| crate::Evidence {
            ending: r.ending.as_ref(),
            count: r.count(self.value),
            total: r.total(),
        })
    }
}

impl<'a, L: Label> Rule<'a, L> {
    /// How many words the rule covers.
    pub fn total(&self) -> u32 {
        (self.counts.iter()).fold(0, |total, &(_, n)| total.saturating_add(n))
    }

    /// How many of them take `value`.
    pub fn count(&self, value: L) -> u32 {
        self.counts
            .iter()
            .find(|&&(l, _)| l == value)
            .map_or(0, |&(_, n)| n)
    }
}

/// Whether a rule over `n` words with `exceptions` of them going against it
/// is productive: at most `n / ln n` exceptions (Yang 2016).
pub fn tolerates(n: f64, exceptions: f64) -> bool {
    exceptions <= if n < 2.0 { 0.0 } else { n / n.ln() }
}

/// The order of rules: by ending, read from its last letter back.
pub fn by_ending(a: &str, b: &str) -> std::cmp::Ordering {
    a.chars().rev().cmp(b.chars().rev())
}

impl<'a, L: Label> Choice<'a, L> {
    /// The values the dictionary lists for `word` (several for homographs).
    pub fn listed<'s>(&'s self, word: &'s str) -> impl Iterator<Item = L> + 's {
        let start = self.exceptions.partition_point(|(w, _)| w.as_ref() < word);
        self.exceptions
            .get(start..)
            .unwrap_or_default()
            .iter()
            .take_while(move |(w, _)| w.as_ref() == word)
            .map(|&(_, l)| l)
    }

    fn find_rule_in(side: Side, rules: &[Rule<'a, L>], affix: &str) -> Option<usize> {
        match side {
            Side::End => rules.binary_search_by(|r| by_ending(&r.ending, affix)).ok(),
            Side::Start => rules
                .binary_search_by(|r| r.ending.as_ref().cmp(affix))
                .ok(),
        }
    }

    fn find_rule(&self, affix: &str) -> Option<usize> {
        Self::find_rule_in(self.side, &self.rules, affix)
    }

    fn affix_for(side: Side, word: &str, cut: usize) -> Option<&str> {
        match side {
            Side::End => word.get(cut..),
            Side::Start => word.get(..cut),
        }
    }

    fn affix<'w>(&self, word: &'w str, cut: usize) -> Option<&'w str> {
        Self::affix_for(self.side, word, cut)
    }

    /// The rules in `rules` matching `word`, least specific first.
    fn chain_in<'r>(side: Side, rules: &'r [Rule<'a, L>], word: &str) -> Vec<&'r Rule<'a, L>> {
        let cuts = word.char_indices().map(|(i, _)| i).chain([word.len()]);
        let mut chain: Vec<&Rule<'a, L>> = cuts
            .filter_map(|i| {
                rules.get(Self::find_rule_in(
                    side,
                    rules,
                    Self::affix_for(side, word, i)?,
                )?)
            })
            .collect();
        if side == Side::End {
            chain.reverse();
        }
        chain
    }

    /// The rules matching `word`, least specific first.
    fn chain(&self, word: &str) -> Vec<&Rule<'a, L>> {
        Self::chain_in(self.side, &self.rules, word)
    }

    /// Normalize a blended distribution for `decisive` after `fits`, sorted
    /// likeliest first (ties by label index).
    fn finish<'c>(
        decisive: &'c Rule<'a, L>,
        mut dist: Vec<(L, f64)>,
        fits: impl Fn(L) -> bool,
    ) -> Vec<Reading<'c, 'a, L>> {
        dist.retain(|&(l, p)| p > 0.0 && fits(l));
        let mass: f64 = dist.iter().map(|&(_, p)| p).sum();
        if mass <= 0.0 {
            return Vec::new();
        }
        let status = if decisive.regular {
            Status::Regular
        } else {
            Status::Unsettled
        };
        let mut out: Vec<Reading<'c, 'a, L>> = dist
            .into_iter()
            .map(|(value, p)| Reading {
                value,
                #[allow(clippy::cast_possible_truncation)]
                probability: (p / mass) as f32,
                status,
                rule: Some(decisive),
            })
            .collect();
        out.sort_by(|a, b| {
            b.probability
                .total_cmp(&a.probability)
                .then_with(|| a.value.index().cmp(&b.value.index()))
        });
        out
    }

    /// Look up a rule's stored ending slice by text (for reconstructing
    /// [`crate::Evidence`] from a cached analysis reading).
    pub(crate) fn rule_ending(&self, ending: &str) -> Option<&str> {
        self.find_rule(ending)
            .and_then(|i| self.rules.get(i))
            .or_else(|| self.rules.iter().find(|r| r.ending.as_ref() == ending))
            .map(|r| r.ending.as_ref())
    }

    /// Precompute the unfiltered blended distribution for each rule in
    /// `self.rules`, in the exact order [`Choice::read`] produces them.
    pub(crate) fn precompute_blends(&self, smoothing: f32) -> Vec<Vec<(usize, f64)>> {
        self.rules
            .iter()
            .map(|rule| {
                let dist = self
                    .chain(rule.ending.as_ref())
                    .into_iter()
                    .fold(Vec::new(), |dist, r| blend(&r.counts, &dist, smoothing));
                dist.into_iter().map(|(l, p)| (l.index(), p)).collect()
            })
            .collect()
    }

    /// As [`Choice::read`], using precomputed base distributions when `blends`
    /// is given and combining any auxiliary [`Choice::cues`] (using `vowels`
    /// for phonological cues and `stress` for [`CueKind::Stress`]).
    pub(crate) fn read_with_cues(
        &self,
        word: &str,
        vowels: &str,
        stress: &str,
        smoothing: f32,
        blends: Option<&[Vec<(usize, f64)>]>,
        fits: impl Fn(L) -> bool,
    ) -> Vec<Reading<'_, 'a, L>> {
        let listed: Vec<L> = self.listed(word).filter(|&l| fits(l)).collect();
        if !listed.is_empty() {
            #[allow(clippy::cast_precision_loss)]
            let p = 1.0 / listed.len() as f32;
            return listed
                .into_iter()
                .map(|value| Reading {
                    value,
                    probability: p,
                    status: Status::Listed,
                    rule: None,
                })
                .collect();
        }
        let (decisive, mut dist) = match blends {
            Some(blends) => {
                // Longest matching affix is the decisive rule; its precomputed
                // blend already folds every shorter matching rule in its chain.
                let mut cuts = word.char_indices().map(|(i, _)| i).chain([word.len()]);
                let mut find = |i| self.find_rule(self.affix(word, i)?);
                let idx = match self.side {
                    Side::End => cuts.find_map(&mut find),
                    Side::Start => cuts.rev().find_map(&mut find),
                };
                let Some((decisive, pre)) =
                    idx.and_then(|i| Some((self.rules.get(i)?, blends.get(i)?)))
                else {
                    return Vec::new();
                };
                let dist = pre
                    .iter()
                    .filter_map(|&(i, p)| L::from_index(i).filter(|_| p > 0.0).map(|l| (l, p)))
                    .collect();
                (decisive, dist)
            }
            None => {
                let chain = self.chain(word);
                let Some(&decisive) = chain.last() else {
                    return Vec::new();
                };
                // Smooth down the chain, broadest rule first.
                let dist = chain
                    .iter()
                    .fold(Vec::new(), |dist, r| blend(&r.counts, &dist, smoothing));
                (decisive, dist)
            }
        };
        // Filter zero-probability and non-fitting labels before applying cues
        // so `0 * BF` stays `0`, blended and unblended paths match identically,
        // and non-fitting labels cannot dominate `max_log` and underflow
        // eligible ones.
        dist.retain(|&(l, p)| p > 0.0 && fits(l));
        if !self.cues.is_empty() && !dist.is_empty() {
            let labels: Vec<L> = dist.iter().map(|&(l, _)| l).collect();
            let mut logs: Vec<f64> = dist.iter().map(|&(_, p)| p.max(1e-12).ln()).collect();
            let mut any_cue = false;
            for cue in self.cues.iter() {
                if !cue.weight.is_finite() || cue.weight <= 0.0 {
                    continue;
                }
                let Some(ratios) =
                    cue.log_ratios(word, vowels, stress, &decisive.ending, smoothing, &labels)
                else {
                    continue;
                };
                let w = f64::from(cue.weight);
                for (log_p, r) in logs.iter_mut().zip(ratios) {
                    *log_p += w * r;
                }
                any_cue = true;
            }
            if any_cue {
                let max_log = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                dist = labels
                    .into_iter()
                    .zip(logs)
                    .map(|(l, x)| (l, (x - max_log).exp()))
                    .collect();
            }
        }
        Self::finish(decisive, dist, |_| true)
    }

    /// As [`Choice::read`], using precomputed distributions when `blends` is
    /// given.
    #[cfg(test)]
    pub(crate) fn read_with(
        &self,
        word: &str,
        smoothing: f32,
        blends: Option<&[Vec<(usize, f64)>]>,
        fits: impl Fn(L) -> bool,
    ) -> Vec<Reading<'_, 'a, L>> {
        self.read_with_cues(word, "", "", smoothing, blends, fits)
    }

    /// What `word` is, most likely first, combining auxiliary [`Choice::cues`]
    /// using `vowels` for phonological cues.
    pub fn read_cued(
        &self,
        word: &str,
        vowels: &str,
        smoothing: f32,
        fits: impl Fn(L) -> bool,
    ) -> Vec<Reading<'_, 'a, L>> {
        self.read_with_cues(word, vowels, "", smoothing, None, fits)
    }

    /// Like [`Choice::read_cued`], also supplying `stress` (see
    /// [`crate::stress_tag`]) for [`CueKind::Stress`].
    pub fn read_cued_stressed(
        &self,
        word: &str,
        vowels: &str,
        stress: &str,
        smoothing: f32,
        fits: impl Fn(L) -> bool,
    ) -> Vec<Reading<'_, 'a, L>> {
        self.read_with_cues(word, vowels, stress, smoothing, None, fits)
    }

    /// What `word` is, most likely first: the listed values if the
    /// dictionary has the word, else the rules' counts. A specific rule's
    /// counts lean on the broader rules' by `smoothing` words' worth (a
    /// rule seen with few words says less). Only values `fits` accepts are
    /// given. Phonological cues (`Cv`, `Vowels`, and vowel-conditioned
    /// `Phrase`) require [`Choice::read_cued`] with the language's vowel
    /// inventory, and [`CueKind::Stress`] requires
    /// [`Choice::read_cued_stressed`]; `Start` and vowel-free `Phrase` cues
    /// apply here too.
    pub fn read(
        &self,
        word: &str,
        smoothing: f32,
        fits: impl Fn(L) -> bool,
    ) -> Vec<Reading<'_, 'a, L>> {
        self.read_with_cues(word, "", "", smoothing, None, fits)
    }
}

/// How much of each of its counts a rule leaves to the broader rule
/// (absolute discounting): a rule of few words leans on the broader one
/// more than a rule of many.
pub const DISCOUNT: f64 = 0.5;

/// A rule's distribution: its `counts`, each less [`DISCOUNT`], and the
/// broader rule's distribution `parent` (none for the broadest) with the
/// weight that leaves, plus `smoothing` words' worth.
pub fn blend<L: Label>(counts: &[(L, u32)], parent: &[(L, f64)], smoothing: f32) -> Vec<(L, f64)> {
    let n: f64 = counts.iter().map(|&(_, c)| f64::from(c)).sum();
    if parent.is_empty() {
        return if n > 0.0 {
            counts.iter().map(|&(l, c)| (l, f64::from(c) / n)).collect()
        } else {
            Vec::new()
        };
    }
    let b = f64::from(smoothing);
    #[allow(clippy::cast_precision_loss)]
    let k = counts.iter().filter(|e| e.1 > 0).count() as f64;
    let denom = n + b;
    if denom <= 0.0 {
        return parent.to_vec();
    }
    let lean = (DISCOUNT * k + b) / denom;
    let mut out: Vec<(L, f64)> = parent.iter().map(|&(l, q)| (l, lean * q)).collect();
    for &(l, c) in counts {
        let own = (f64::from(c) - DISCOUNT).max(0.0) / denom;
        match out.iter_mut().find(|e| e.0 == l) {
            Some(e) => e.1 += own,
            None => out.push((l, own)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice() -> Choice<'static, u16> {
        Choice {
            side: Side::End,
            rules: Cow::Owned(vec![
                Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 100), (1, 40), (2, 50)]),
                    regular: false,
                },
                Rule {
                    ending: "а".into(),
                    counts: Cow::Owned(vec![(1, 30), (0, 2)]),
                    regular: true,
                },
                Rule {
                    ending: "ость".into(),
                    counts: Cow::Owned(vec![(2, 50), (0, 1)]),
                    regular: true,
                },
            ]),
            exceptions: Cow::Owned(vec![("путь".into(), 3)]),
            cues: Cow::Borrowed(&[]),
        }
    }

    #[test]
    fn the_most_specific_rule_decides() {
        let c = choice();
        let r = c.read("радость", 2.0, |_| true);
        assert_eq!(r.first().map(|x| x.value), Some(2));
        assert_eq!(r.first().map(|x| x.status), Some(Status::Regular));
        assert_eq!(
            c.read("книга", 2.0, |_| true).first().map(|x| x.value),
            Some(1)
        );
        // A value the word can't take is never given.
        assert_eq!(
            c.read("книга", 2.0, |l| l != 1).first().map(|x| x.value),
            Some(0)
        );
        let listed = c.read("путь", 2.0, |_| true);
        assert_eq!(
            listed.first().map(|x| (x.value, x.status)),
            Some((3, Status::Listed))
        );
    }

    #[test]
    fn tolerance_follows_yang() {
        // Of 1000 words, up to 1000 / ln 1000 = 144.8 exceptions.
        assert!(tolerates(1000.0, 144.0));
        assert!(!tolerates(1000.0, 146.0));
        // Polish masculine genitives in -a and -u: neither is productive.
        assert!(!tolerates(1353.0, 516.0));
    }

    #[test]
    fn read_blended_matches_read_exactly() {
        let end = choice();
        let start = Choice {
            side: Side::Start,
            rules: Cow::Owned(vec![
                Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 50), (1, 20)]),
                    regular: false,
                },
                Rule {
                    ending: "un".into(),
                    counts: Cow::Owned(vec![(1, 30), (2, 10)]),
                    regular: true,
                },
                Rule {
                    ending: "under".into(),
                    counts: Cow::Owned(vec![(2, 40)]),
                    regular: true,
                },
            ]),
            exceptions: Cow::Owned(vec![("undo".into(), 3)]),
            cues: Cow::Borrowed(&[]),
        };
        for (c, words) in [
            (&end, ["радость", "книга", "путь", "дом", ""]),
            (&start, ["understand", "unhappy", "undo", "box", ""]),
        ] {
            let blends = c.precompute_blends(2.0);
            for w in words {
                for drop in [None, Some(0u16), Some(1), Some(2), Some(3)] {
                    let fits = |l: u16| drop != Some(l);
                    let a = c.read(w, 2.0, fits);
                    let b = c.read_with(w, 2.0, Some(&blends), fits);
                    assert_eq!(a.len(), b.len(), "{w} drop={drop:?}");
                    for (x, y) in a.iter().zip(&b) {
                        assert_eq!(
                            (x.value, x.status, x.probability.to_bits()),
                            (y.value, y.status, y.probability.to_bits()),
                            "{w} drop={drop:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn cues_combine_without_double_counting_subsumed_rules() {
        let c: Choice<'static, u8> = crate::choice! {
            rules {
                "" => [0 50, 1 50],
                "a" => [0 40, 1 10],
            }
            listed {}
            cues {
                Start 1.0 {
                    "" => [0 50, 1 50],
                    "re" => [1 40, 0 2],
                },
                Cv 1.0 {
                    "" => [0 50, 1 50],
                    "C" => [1 45, 0 5],
                    "V" => [0 45, 1 5],
                },
            }
        };
        let vowels = "aeiou";
        // Unseen consonant-final word matches `""` (len 0) -> Cv `"C"` (len 1 > 0) fires.
        let r = c.read_cued("#cat", vowels, 2.0, |_| true);
        assert_eq!(r[0].value, 1);
        // Word ending in `"a"` matches literal `"a"` (len 1) -> Cv `"V"` (len 1 <= 1) is subsumed!
        let plain = Choice {
            cues: Cow::Borrowed(&[]),
            ..c.clone()
        };
        let with_cv = c.read_cued("#baba", vowels, 2.0, |_| true);
        let without_cv = plain.read_cued("#baba", vowels, 2.0, |_| true);
        assert_eq!(
            with_cv[0].probability.to_bits(),
            without_cv[0].probability.to_bits()
        );
        // Prefix `"re"` overrides `"a"` via Start cue, and blended cache agrees bit-for-bit.
        let blends = c.precompute_blends(2.0);
        let re = c.read_cued("#rebaba", vowels, 2.0, |_| true);
        let re_b = c.read_with_cues("#rebaba", vowels, "", 2.0, Some(&blends), |_| true);
        assert_eq!(re[0].value, 1);
        assert_eq!(re[0].probability.to_bits(), re_b[0].probability.to_bits());

        // Non-finite weights (`NaN`, `+inf`) are skipped cleanly without wiping out readings.
        let bad = Choice {
            cues: Cow::Owned(vec![
                Cue {
                    kind: CueKind::Start,
                    weight: f32::NAN,
                    rules: c.cues[0].rules.clone(),
                    hashes: Cow::Borrowed(&[]),
                    base: None,
                },
                Cue {
                    kind: CueKind::Start,
                    weight: f32::INFINITY,
                    rules: c.cues[0].rules.clone(),
                    hashes: Cow::Borrowed(&[]),
                    base: None,
                },
            ]),
            ..c.clone()
        };
        assert_eq!(
            bad.read_cued("#rebaba", vowels, 2.0, |_| true)[0]
                .probability
                .to_bits(),
            without_cv[0].probability.to_bits()
        );

        // Zero-probability base labels are never resurrected by cues, and a
        // huge weight on an ineligible label never underflows an eligible one.
        let zero_base = Choice {
            side: Side::End,
            rules: Cow::Owned(vec![Rule {
                ending: "".into(),
                counts: Cow::Owned(vec![(0u8, 10), (1u8, 0), (2u8, 10)]),
                regular: true,
            }]),
            exceptions: Cow::Borrowed(&[]),
            cues: Cow::Owned(vec![Cue {
                kind: CueKind::Start,
                weight: 100.0,
                rules: Cow::Owned(vec![
                    Rule {
                        ending: "".into(),
                        counts: Cow::Owned(vec![(0, 10), (1, 10), (2, 10)]),
                        regular: false,
                    },
                    Rule {
                        ending: "re".into(),
                        counts: Cow::Owned(vec![(1, 50), (0, 50)]),
                        regular: false,
                    },
                ]),
                hashes: Cow::Borrowed(&[]),
                base: None,
            }]),
        };
        let z_blends = zero_base.precompute_blends(2.0);
        let z_direct = zero_base.read_cued("#rebar", vowels, 2.0, |_| true);
        let z_blended =
            zero_base.read_with_cues("#rebar", vowels, "", 2.0, Some(&z_blends), |_| true);
        assert!(z_direct.iter().all(|r| r.value != 1));
        assert_eq!(z_direct.len(), z_blended.len());
        // Filtering out label 0 leaves label 2 with probability 1.0 (not underflowed).
        let only2 = zero_base.read_cued("#rebar", vowels, 2.0, |l| l == 2);
        assert_eq!(only2.len(), 1);
        assert_eq!(only2[0].value, 2);
        assert!((only2[0].probability - 1.0).abs() < 1e-6);

        // Full-word literal rule subsumes Start cue.
        let full_lit = Choice {
            rules: Cow::Owned(vec![
                Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 50), (1, 50)]),
                    regular: false,
                },
                Rule {
                    ending: "#re".into(),
                    counts: Cow::Owned(vec![(0, 40), (1, 10)]),
                    regular: true,
                },
            ]),
            ..c.clone()
        };
        assert_eq!(
            full_lit.cues[0].log_ratios("#re", vowels, "", "#re", 2.0, &[0, 1]),
            None
        );

        // Conditional denominator prevents partial double-counting: when `CV`
        // repeats `V`'s distribution verbatim on a word matching literal `"a"`,
        // log-ratios are ~0.
        let cond_cue = Cue {
            kind: CueKind::Cv,
            weight: 1.0,
            rules: Cow::Owned(vec![
                Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0u8, 50), (1u8, 50)]),
                    regular: false,
                },
                Rule {
                    ending: "V".into(),
                    counts: Cow::Owned(vec![(0, 90), (1, 10)]),
                    regular: false,
                },
                Rule {
                    ending: "CV".into(),
                    counts: Cow::Owned(vec![(0, 90), (1, 10)]),
                    regular: false,
                },
            ]),
            hashes: Cow::Borrowed(&[]),
            base: None,
        };
        let ratios = cond_cue
            .log_ratios("#ba", vowels, "", "a", 2.0, &[0, 1])
            .expect("CV longer than V");
        // Conditional on `V`, `CV` adds only tiny smoothing refinement (<< the
        // ~1.6 log-odds a root-only denominator would double-count).
        assert!(
            ratios[0].abs() < 0.05 && ratios[1].abs() < 0.15,
            "{ratios:?}"
        );

        // Stress cue biases predictions when stress is provided (including
        // 2-char accent-kind refinement `"a0"` vs `"b0"`), stays neutral via
        // `read`/`read_cued` or empty stress, and yields to full-word literals.
        let stress_choice: Choice<'static, u8> = crate::choice! {
            rules {
                "" => [0 50, 1 50] regular,
            }
            listed {}
            cues {
                Stress 1.0 {
                    "" => [0 50, 1 50],
                    "0" => [0 45, 1 5],
                    "b0" => [0 2, 1 48],
                    "2" => [0 5, 1 45],
                },
            }
        };
        assert_eq!(
            stress_choice.read_cued_stressed("#x", vowels, "a0", 2.0, |_| true)[0].value,
            0
        );
        assert_eq!(
            stress_choice.read_cued_stressed("#x", vowels, "b0", 2.0, |_| true)[0].value,
            1
        );
        assert_eq!(
            stress_choice.read_cued_stressed("#x", vowels, "a2", 2.0, |_| true)[0].value,
            1
        );
        // Without stress (`read` / `read_cued`), the Stress cue abstains (50/50).
        let unstressed = stress_choice.read_cued("#x", vowels, 2.0, |_| true);
        assert!((unstressed[0].probability - 0.5).abs() < 1e-6);
        assert_eq!(
            stress_choice.cues[0].log_ratios("#x", vowels, "", "", 2.0, &[0, 1]),
            None
        );
        assert_eq!(
            stress_choice.cues[0].log_ratios("#x", vowels, "a2", "#x", 2.0, &[0, 1]),
            None
        );

        // Phrase cue distinguishes single-word vs multi-word phrases conditioned
        // on final C/V class, without corrupting consonant-final phrases and
        // abstaining when the decisive literal already contains whitespace or `#`.
        let phrase_choice: Choice<'static, u8> = crate::choice! {
            rules {
                "" => [0 50, 1 50, 2 100] regular,
                "i" => [0 30, 1 30] regular,
            }
            listed {}
            cues {
                Phrase 1.0 {
                    "" => [0 50, 1 50, 2 100],
                    "C" => [2 100],
                    "mC" => [2 20],
                    "V" => [0 50, 1 50],
                    "mV" => [0 2, 1 48],
                    "sV" => [0 48, 1 2],
                },
            }
        };
        assert_eq!(
            phrase_choice.read_cued("#disleksi", vowels, 2.0, |_| true)[0].value,
            0
        );
        assert_eq!(
            phrase_choice.read_cued("#belirtme hali", vowels, 2.0, |_| true)[0].value,
            1
        );
        assert_eq!(
            phrase_choice.read_cued("#kara tuz", vowels, 2.0, |_| true)[0].value,
            2
        );
        // Subsumed when decisive ending is full-word (`#...`) or contains whitespace.
        assert_eq!(
            phrase_choice.cues[0].log_ratios(
                "#belirtme hali",
                vowels,
                "",
                " hali",
                2.0,
                &[0, 1, 2],
            ),
            None
        );
        assert_eq!(
            phrase_choice.cues[0].log_ratios("#disleksi", vowels, "", "#disleksi", 2.0, &[0, 1, 2]),
            None
        );
        // Empty word (`""`, `"#"`, `"# "`) and plain `Choice::read` (empty
        // `vowels`) abstain on a vowel-conditioned `Phrase` cue.
        assert_eq!(
            phrase_choice.cues[0].log_ratios("#", vowels, "", "", 2.0, &[0, 1, 2]),
            None
        );
        assert_eq!(
            phrase_choice.cues[0].log_ratios("# ", vowels, "", "", 2.0, &[0, 1, 2]),
            None
        );
        assert_eq!(
            phrase_choice.cues[0].log_ratios("#disleksi", "", "", "i", 2.0, &[0, 1, 2]),
            None
        );
        // Bare `"V"` rule without `"mV"`/`"sV"` abstains even when decisive_ending is `""`.
        let bare_v: Cue<'static, u8> = Cue {
            kind: CueKind::Phrase,
            weight: 1.0,
            rules: Cow::Owned(vec![
                Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 50), (1, 50), (2, 100)]),
                    regular: false,
                },
                Rule {
                    ending: "V".into(),
                    counts: Cow::Owned(vec![(0, 50), (1, 50)]),
                    regular: false,
                },
            ]),
            hashes: Cow::Borrowed(&[]),
            base: None,
        };
        assert_eq!(
            bare_v.log_ratios("#disleksi", vowels, "", "", 2.0, &[0, 1, 2]),
            None
        );
        // Missing `"V"` denominator rule abstains rather than falling back to
        // root and double-counting final `V`/`C`.
        let missing_v: Cue<'static, u8> = Cue {
            kind: CueKind::Phrase,
            weight: 1.0,
            rules: Cow::Owned(vec![
                Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 50), (1, 50), (2, 100)]),
                    regular: false,
                },
                Rule {
                    ending: "mV".into(),
                    counts: Cow::Owned(vec![(0, 2), (1, 48)]),
                    regular: false,
                },
            ]),
            hashes: Cow::Borrowed(&[]),
            base: None,
        };
        assert_eq!(
            missing_v.log_ratios("#belirtme hali", vowels, "", "i", 2.0, &[0, 1, 2]),
            None
        );
        // Vowel-free `Phrase` cue (`"m"`/`"s"`) applies even via plain `read`.
        let vowel_free: Choice<'static, u8> = crate::choice! {
            rules {
                "" => [0 50, 1 50] regular,
            }
            listed {}
            cues {
                Phrase 1.0 {
                    "" => [0 50, 1 50],
                    "m" => [0 2, 1 48],
                    "s" => [0 48, 1 2],
                },
            }
        };
        assert_eq!(vowel_free.read("#cat", 2.0, |_| true)[0].value, 0);
        assert_eq!(vowel_free.read("#big cat", 2.0, |_| true)[0].value, 1);

        // Relatives cue distinguishes words sharing `-o` via cross-POS
        // derivational relatives (`agitatio` -> 0, `ductio` -> 1) and abstains
        // when no relative matches, when stem is too short, or on full-word literals.
        let mut rel_hashes = vec![relative_hash("agitatio"), relative_hash("ductio")];
        rel_hashes.sort_unstable();
        let rel_choice: Choice<'static, u8> = Choice {
            side: Side::End,
            rules: Cow::Owned(vec![
                Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 50), (1, 50)]),
                    regular: true,
                },
                Rule {
                    ending: "o".into(),
                    counts: Cow::Owned(vec![(0, 50), (1, 50)]),
                    regular: false,
                },
            ]),
            exceptions: Cow::Borrowed(&[]),
            cues: Cow::Owned(vec![Cue {
                kind: CueKind::Relatives,
                weight: 1.0,
                rules: Cow::Owned(vec![
                    Rule {
                        ending: "".into(),
                        counts: Cow::Owned(vec![(0, 50), (1, 50)]),
                        regular: false,
                    },
                    Rule {
                        ending: "o".into(),
                        counts: Cow::Owned(vec![(0, 50), (1, 50)]),
                        regular: false,
                    },
                    Rule {
                        ending: "o+atio".into(),
                        counts: Cow::Owned(vec![(0, 48), (1, 2)]),
                        regular: false,
                    },
                    Rule {
                        ending: "o+tio".into(),
                        counts: Cow::Owned(vec![(1, 48), (0, 2)]),
                        regular: false,
                    },
                ]),
                hashes: Cow::Owned(rel_hashes),
                base: None,
            }]),
        };
        assert_eq!(rel_choice.read("#agito", 2.0, |_| true)[0].value, 0);
        assert_eq!(rel_choice.read("#duco", 2.0, |_| true)[0].value, 1);
        assert!((rel_choice.read("#othero", 2.0, |_| true)[0].probability - 0.5).abs() < 1e-6);
        assert_eq!(
            rel_choice.cues[0].log_ratios("#agito", "", "", "#agito", 2.0, &[0, 1]),
            None
        );

        // `choice!` macro accepts `hashes &[...]` for `Relatives` cues.
        let mut h_pair = [relative_hash("agitatio"), relative_hash("ductio")];
        h_pair.sort_unstable();
        // The macro borrows a temporary cue array when hashes are local.
        let check_relatives = |rel_macro: Choice<'_, u8>| {
            assert_eq!(rel_macro.read("#agito", 2.0, |_| true)[0].value, 0);
            assert_eq!(rel_macro.read("#duco", 2.0, |_| true)[0].value, 1);
        };
        check_relatives(crate::choice! {
            rules {
                "" => [0 50, 1 50] regular,
                "o" => [0 50, 1 50],
            }
            listed {}
            cues {
                Relatives 1.0 {
                    "" => [0 50, 1 50],
                    "o" => [0 50, 1 50],
                    "o+atio" => [0 48, 1 2],
                    "o+tio" => [1 48, 0 2],
                } hashes &h_pair,
            }
        });

        // And a literal array, as the printer writes them.
        let rel_literal: Choice<'static, u8> = crate::choice! {
            rules {
                "" => [0 50, 1 50] regular,
            }
            listed {}
            cues {
                Relatives 0.75 {
                    "" => [0 50, 1 50],
                    "o+atio" => [0 48, 1 2],
                } hashes &[
                    0x0000_0001, 0x0000_0002,
                ],
            }
        };
        assert_eq!(rel_literal.cues[0].kind, CueKind::Relatives);
        assert_eq!(rel_literal.cues[0].hashes.as_ref(), &[1, 2]);

        // A stem shorter than `min_relative_stem` matches no probe, though
        // its relative is there: `ag` + `atio` for `ago`, `agit` + `atio`
        // for `agito`.
        let mut short = rel_choice.cues[0].clone();
        short.hashes.to_mut().push(relative_hash("agatio"));
        short.hashes.to_mut().sort_unstable();
        assert_eq!(min_relative_stem("o"), 3);
        assert!(
            short
                .log_ratios("#agito", "", "", "o", 2.0, &[0, 1])
                .is_some()
        );
        assert_eq!(short.log_ratios("#ago", "", "", "o", 2.0, &[0, 1]), None);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_relatives_cue_s_hashes_survive_json_and_may_be_missing() {
        let rules = vec![
            Rule {
                ending: "".into(),
                counts: Cow::Owned(vec![(0u8, 50), (1, 50)]),
                regular: false,
            },
            Rule {
                ending: "o+atio".into(),
                counts: Cow::Owned(vec![(0, 48), (1, 2)]),
                regular: false,
            },
        ];
        let cue: Cue<'static, u8> = Cue {
            kind: CueKind::Relatives,
            weight: 0.75,
            rules: Cow::Owned(rules.clone()),
            hashes: Cow::Owned(vec![7, 0x8000_0001, u32::MAX]),
            base: None,
        };
        let json = serde_json::to_string(&cue).unwrap();
        let back: Cue<'static, u8> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, cue);
        // A cue with no hashes writes none, as cues were written before
        // there were any, and reads back with none.
        let legacy: Cue<'static, u8> = Cue {
            kind: CueKind::Cv,
            weight: 0.5,
            rules: Cow::Owned(rules),
            hashes: Cow::Borrowed(&[]),
            base: None,
        };
        let json = serde_json::to_string(&legacy).unwrap();
        assert!(!json.contains("hashes"), "{json}");
        let back: Cue<'static, u8> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, legacy);
        assert!(back.hashes.is_empty());
        assert!(back.base.is_none());
    }

    #[test]
    fn base_cue_table_lookup_validation_macro_and_bayes_factor() {
        let mut entries = vec![
            BaseTable::pack(relative_hash("icio"), 1, true).unwrap(),
            BaseTable::pack(relative_hash("laboro"), 0, false).unwrap(),
        ];
        entries.sort_unstable();
        let table = BaseTable {
            prefixes: Cow::Borrowed(&[Cow::Borrowed("col"), Cow::Borrowed("sub")]),
            stems: Cow::Owned(entries.clone()),
            sibling: (40, 2),
            simplex: (30, 6),
        };
        assert!(table.is_valid());
        assert_eq!(table.lookup("icio"), Some((1, true)));
        assert_eq!(table.lookup("laboro"), Some((0, false)));
        assert_eq!(table.lookup("missing"), None);

        // Validation rejects empty, unsorted, or duplicate prefixes, empty prefix
        // strings, and unsorted or duplicate-hash stem entries.
        let mut bad = table.clone();
        bad.prefixes = Cow::Borrowed(&[]);
        assert!(!bad.is_valid());
        bad.prefixes = Cow::Borrowed(&[Cow::Borrowed("sub"), Cow::Borrowed("col")]);
        assert!(!bad.is_valid());
        bad.prefixes = Cow::Borrowed(&[Cow::Borrowed("sub"), Cow::Borrowed("sub")]);
        assert!(!bad.is_valid());
        bad.prefixes = Cow::Borrowed(&[Cow::Borrowed("")]);
        assert!(!bad.is_valid());
        let mut dup_stems = BaseTable {
            prefixes: Cow::Borrowed(&[Cow::Borrowed("sub")]),
            stems: Cow::Owned(vec![
                BaseTable::pack(42, 0, false).unwrap(),
                BaseTable::pack(42, 1, true).unwrap(),
            ]),
            sibling: (10, 1),
            simplex: (10, 1),
        };
        assert!(!dup_stems.is_valid());
        dup_stems.stems = Cow::Owned(vec![
            BaseTable::pack(100, 0, false).unwrap(),
            BaseTable::pack(50, 1, true).unwrap(),
        ]);
        assert!(!dup_stems.is_valid());

        // `choice!` macro accepts `base { prefixes [...], sibling (...), simplex (...), stems &[...] }`.
        let check_base = |choice: Choice<'_, u8>| {
            assert_eq!(choice.read("#subicio", 2.0, |_| true)[0].value, 1);
            assert_eq!(choice.read("#collaboro", 2.0, |_| true)[0].value, 0);
            // Abstains on full-word literal, ineligible predicted label, short stem, or <= 50% tier.
            assert_eq!(
                choice.cues[0].log_ratios("#subicio", "", "", "#subicio", 2.0, &[0, 1]),
                None
            );
            assert_eq!(
                choice.cues[0].log_ratios("#subicio", "", "", "o", 2.0, &[0, 2]),
                None
            );
            assert_eq!(
                choice.cues[0].log_ratios("#subio", "", "", "o", 2.0, &[0, 1]),
                None
            );
        };
        check_base(crate::choice! {
            rules {
                "" => [0 50, 1 50] regular,
                "o" => [0 50, 1 50],
            }
            listed {}
            cues {
                Base 0.75 {} base {
                    prefixes ["col", "sub"],
                    sibling (40, 2),
                    simplex (30, 6),
                    stems &entries,
                },
            }
        });
        let weak = Cue::<u8> {
            kind: CueKind::Base,
            weight: 1.0,
            rules: Cow::Borrowed(&[]),
            hashes: Cow::Borrowed(&[]),
            base: Some(BaseTable {
                sibling: (2, 10),
                simplex: (2, 10),
                ..table.clone()
            }),
        };
        assert_eq!(weak.log_ratios("#subicio", "", "", "o", 2.0, &[0, 1]), None);
        // Large equal counts must not overflow `hits + misses` into `p_hit ≈ 1`.
        let tied_large = Cue::<u8> {
            kind: CueKind::Base,
            weight: 1.0,
            rules: Cow::Borrowed(&[]),
            hashes: Cow::Borrowed(&[]),
            base: Some(BaseTable {
                sibling: (u32::MAX, u32::MAX),
                simplex: (u32::MAX, u32::MAX),
                ..table.clone()
            }),
        };
        assert_eq!(
            tied_large.log_ratios("#subicio", "", "", "o", 2.0, &[0, 1]),
            None
        );

        // When two prefixes both match the same word, sibling consensus beats
        // simplex even when the simplex prefix (`"sub"`) is longer than the
        // sibling prefix (`"su"`).
        let mut tier_entries = vec![
            BaseTable::pack(relative_hash("spiro"), 0, false).unwrap(),
            BaseTable::pack(relative_hash("bspiro"), 1, true).unwrap(),
        ];
        tier_entries.sort_unstable();
        let tier_cue = Cue::<u8> {
            kind: CueKind::Base,
            weight: 1.0,
            rules: Cow::Borrowed(&[]),
            hashes: Cow::Borrowed(&[]),
            base: Some(BaseTable {
                prefixes: Cow::Borrowed(&[Cow::Borrowed("sub"), Cow::Borrowed("su")]),
                stems: Cow::Owned(tier_entries),
                sibling: (20, 1),
                simplex: (20, 1),
            }),
        };
        // `"subspiro"` matches `"sub"` -> `"spiro"` (simplex=0) AND `"su"` -> `"bspiro"` (sibling=1).
        let r = tier_cue
            .log_ratios("#subspiro", "", "", "o", 2.0, &[0, 1, 2])
            .expect("ratio");
        let p_hit: f64 = (20.0 + 2.0) / (21.0 + 4.0);
        let expected_boost = (p_hit / (1.0 - p_hit)).ln() + 2.0_f64.ln();
        assert_eq!(r[0], 0.0);
        assert!(
            (r[1] - expected_boost).abs() < 1e-12,
            "expected {expected_boost}, got r={r:?}"
        );
        assert_eq!(r[2], 0.0);

        // Within the same tier (both sibling), the longer prefix (`"sub"`) wins.
        let mut same_tier = vec![
            BaseTable::pack(relative_hash("spiro"), 0, true).unwrap(),
            BaseTable::pack(relative_hash("bspiro"), 1, true).unwrap(),
        ];
        same_tier.sort_unstable();
        let same_tier_cue = Cue::<u8> {
            kind: CueKind::Base,
            weight: 1.0,
            rules: Cow::Borrowed(&[]),
            hashes: Cow::Borrowed(&[]),
            base: Some(BaseTable {
                prefixes: Cow::Borrowed(&[Cow::Borrowed("sub"), Cow::Borrowed("su")]),
                stems: Cow::Owned(same_tier),
                sibling: (20, 1),
                simplex: (20, 1),
            }),
        };
        let r_same = same_tier_cue
            .log_ratios("#subspiro", "", "", "o", 2.0, &[0, 1, 2])
            .expect("same-tier ratio");
        assert!(r_same[0] > 0.0 && r_same[1] == 0.0 && r_same[2] == 0.0);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn base_cue_serde_round_trip_and_invalid_rejected() {
        let mut entries = vec![
            BaseTable::pack(relative_hash("icio"), 1, true).unwrap(),
            BaseTable::pack(relative_hash("laboro"), 0, false).unwrap(),
        ];
        entries.sort_unstable();
        let cue: Cue<'static, u8> = Cue {
            kind: CueKind::Base,
            weight: 0.5,
            rules: Cow::Borrowed(&[]),
            hashes: Cow::Borrowed(&[]),
            base: Some(BaseTable {
                prefixes: Cow::Borrowed(&[Cow::Borrowed("sub"), Cow::Borrowed("re")]),
                stems: Cow::Owned(entries.clone()),
                sibling: (15, 2),
                simplex: (12, 3),
            }),
        };
        assert!(cue.is_valid());
        let json = serde_json::to_string(&cue).unwrap();
        let back: Cue<'static, u8> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, cue);
        // Unsorted prefixes in JSON are rejected during deserialization.
        let bad_prefixes = json.replace(r#"["sub","re"]"#, r#"["re","sub"]"#);
        assert!(serde_json::from_str::<Cue<'static, u8>>(&bad_prefixes).is_err());
        // Empty prefixes in JSON are rejected during deserialization.
        let empty_prefixes = json.replace(r#"["sub","re"]"#, r#"[]"#);
        assert!(serde_json::from_str::<Cue<'static, u8>>(&empty_prefixes).is_err());
        // Unsorted stems in JSON are rejected during deserialization.
        let sorted_stems = format!("[{},{}]", entries[0], entries[1]);
        let reversed_stems = format!("[{},{}]", entries[1], entries[0]);
        assert!(json.contains(&sorted_stems), "{json}");
        let bad_stems = json.replace(&sorted_stems, &reversed_stems);
        assert!(serde_json::from_str::<Cue<'static, u8>>(&bad_stems).is_err());
        // Duplicate-hash stems in JSON are rejected during deserialization.
        let dup_a = BaseTable::pack(42, 0, false).unwrap();
        let dup_b = BaseTable::pack(42, 1, true).unwrap();
        let dup_stems = json.replace(&sorted_stems, &format!("[{dup_a},{dup_b}]"));
        assert!(serde_json::from_str::<Cue<'static, u8>>(&dup_stems).is_err());
        // `CueKind::Base` with missing `base` is rejected.
        let missing_base = r#"{"kind":"Base","weight":0.5,"rules":[]}"#;
        assert!(serde_json::from_str::<Cue<'static, u8>>(missing_base).is_err());
        // `CueKind::Base` with non-empty `hashes` is rejected.
        let base_with_hashes = json.replace(r#""rules":[]"#, r#""rules":[],"hashes":[123]"#);
        assert!(serde_json::from_str::<Cue<'static, u8>>(&base_with_hashes).is_err());
        // Non-Base cue with `base: Some(...)` is rejected.
        let non_base_with_table = json.replace(r#""kind":"Base""#, r#""kind":"Start""#);
        assert!(serde_json::from_str::<Cue<'static, u8>>(&non_base_with_table).is_err());
    }
}
