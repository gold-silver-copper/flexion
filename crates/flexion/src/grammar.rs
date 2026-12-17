//! A part of speech's grammar, and how it answers: which paradigm a word
//! follows, how it is stressed, and what its forms are, with candidates
//! that say how sure they are and why.

use crate::choice::{Choice, Reading, Status};
#[cfg(feature = "research")]
use crate::derivation::{self as research, Event, Oracle};
use crate::orthography::{Casing, Orthography, Written};
use crate::paradigm::{Paradigm, Relation};
use crate::pattern;
use crate::stems::{EndingTable, Slot};
use crate::stress::{self, Accent, Place};
use crate::{Candidate, Label};
use std::borrow::Cow;

mod build;
use build::{Built, Supplied};

const PROJECTION_BUILD_DEPTH: usize = 256;

/// How [`Grammar::marks`] writes a word's ends.
pub const WORD_END: char = '#';

/// How much likelier a word's paradigm is to share its inherent feature
/// values than not: a paradigm states a value nineteen in twenty of its
/// words have.
const OTHER_VALUES: f32 = 0.05;

/// Readings of each kind kept when combining them into candidates.
const KEEP: usize = 4;

/// The paradigm readings a word's table is built from, the likeliest.
pub const READINGS: usize = 4;

/// How much more than all else a form must outweigh, for rounding: a sum's
/// is a few parts in ten million a term, along a chain of relations more.
const DOMINANCE_MARGIN: f32 = 1e-3;

/// The least a form's probability may be to outweigh by
/// [`DOMINANCE_MARGIN`]: far above where `f32` loses precision.
const DOMINANCE_FLOOR: f32 = 1e-6;

/// What joins the parts of a word written in parts: a hyphen, or a space.
const JOINERS: [char; 2] = ['-', ' '];

/// The fewest letters before a compound's last part (see [`Grammar::head`]).
pub const FRONT_LETTERS: usize = 3;

/// How a word written in parts (`диван-кровать`) inflects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Compound {
    /// Only its last part, like a word of its own: `интернет-магазин`,
    /// `интернет-магазина`.
    Last,
    /// Each part, as the word it is: `диван-кровать`, `дивана-кровати`.
    Each,
    /// Only its first part, the rest kept, a word apart: `pyytää anteeksi`,
    /// `en pyydä anteeksi`.
    First,
}

impl Label for Compound {
    fn index(self) -> usize {
        self as usize
    }
    fn from_index(index: usize) -> Option<Self> {
        [Compound::Last, Compound::Each, Compound::First]
            .get(index)
            .copied()
    }
}

/// Prefixes a word inflects behind (German `aus-`, `ver-`): a word that
/// begins with one may inflect as the rest of it does. A separable prefix
/// goes where the cell puts it (`räuchre aus`, `ausgeräuchert`); an
/// inseparable one stays in front, and takes off the rest's form what the
/// cell says (`verhindert`, not `vergehindert`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Prefixes<'a> {
    /// Sorted by their letters.
    pub prefixes: Cow<'a, [Prefix<'a>]>,
    /// Words that do with their prefix what few words with it do, sorted.
    pub listed: Cow<'a, [(Cow<'a, str>, Separation)]>,
    /// Per cell, where a separable prefix goes.
    pub placement: Cow<'a, [Placement]>,
    /// Per cell, what an inseparable prefix takes off the front of the rest's
    /// form (the participle's `ge`).
    pub drops: Cow<'a, [Cow<'a, str>]>,
    /// How a prefix kept in front meets the rest's form: `(prefix, head,
    /// joined)`, the prefix (as it is looked up) and the form's first letter
    /// becoming `joined` (Greek `ἀπο` and the augment's `ἐ`: `ἀπε`,
    /// `ἀπέλυον`), sorted. Where none is listed, the prefix is written before
    /// the form.
    pub junctions: Cow<'a, [Junction<'a>]>,
}

/// How a prefix meets a form: `(prefix, head, joined)`.
type Junction<'a> = (Cow<'a, str>, Cow<'a, str>, Cow<'a, str>);

/// A prefix, and of the dictionary's words that begin with it, how many
/// separate it, how many keep it in front, of how many.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Prefix<'a> {
    pub letters: Cow<'a, str>,
    pub counts: PrefixCounts,
}

/// Of the dictionary's words that begin with a prefix, how many separate
/// it, how many keep it in front, of how many: the two together never more
/// than the words (see [`PrefixCounts::new`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PrefixCounts {
    separable: u32,
    inseparable: u32,
    words: u32,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "std::ops::Not::not")
    )]
    before_vowel: bool,
}

impl PrefixCounts {
    /// `separable` of `words` words separating the prefix and `inseparable`
    /// keeping it in front; [`Invalid::Prefix`] where the two add up to more
    /// than `words`.
    ///
    /// ```
    /// const AUS: flexion::PrefixCounts = flexion::valid!(flexion::PrefixCounts::new(5, 5, 10));
    /// assert_eq!(AUS.words(), 10);
    /// assert!(flexion::PrefixCounts::new(9, 9, 10).is_err());
    /// ```
    pub const fn new(separable: u32, inseparable: u32, words: u32) -> Result<Self, Invalid> {
        if separable as u64 + inseparable as u64 <= words as u64 {
            Ok(PrefixCounts {
                separable,
                inseparable,
                words,
                before_vowel: false,
            })
        } else {
            Err(Invalid::Prefix)
        }
    }

    /// Mark this prefix as applying only before a vowel-initial stem (e.g.
    /// elided preverbs like Greek `ἀπ-`, `ἐπ-`, `ἀν-` whose training bases
    /// all begin with a vowel).
    pub const fn before_vowel(mut self) -> Self {
        self.before_vowel = true;
        self
    }

    /// Whether this prefix applies only before a vowel-initial stem.
    pub const fn is_before_vowel(self) -> bool {
        self.before_vowel
    }

    /// How many of its words separate it.
    pub const fn separable(self) -> u32 {
        self.separable
    }

    /// How many of its words keep it in front.
    pub const fn inseparable(self) -> u32 {
        self.inseparable
    }

    /// How many of the dictionary's words begin with it.
    pub const fn words(self) -> u32 {
        self.words
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for PrefixCounts {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Fields {
            separable: u32,
            inseparable: u32,
            words: u32,
            #[serde(default)]
            before_vowel: bool,
        }
        let f = Fields::deserialize(d)?;
        let counts = PrefixCounts::new(f.separable, f.inseparable, f.words)
            .map_err(serde::de::Error::custom)?;
        Ok(if f.before_vowel {
            counts.before_vowel()
        } else {
            counts
        })
    }
}

/// What a word does with the prefix it begins with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Separation {
    /// Separates it (`räuchre aus`).
    Separable,
    /// Keeps it in front (`verhindert`).
    Inseparable,
    /// Isn't made of it (`rauschen`, not `raus-chen`).
    Neither,
}

/// Where a separable prefix goes in a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Placement {
    /// Before the rest, written together: `ausgeräuchert`.
    Before,
    /// After it, as a word of its own: `räuchre aus`.
    After,
}

impl Prefixes<'_> {
    /// The rest of `form` (letters) kept behind `prefix` (looked up as `key`),
    /// as it is before they meet (see [`Prefixes::join`]); `None` where it
    /// isn't.
    pub fn unjoin(&self, key: &str, prefix: &str, form: &str) -> Option<String> {
        self.junctions
            .iter()
            .filter(|(k, _, joined)| k == key && form.starts_with(joined.as_ref()))
            .max_by_key(|(_, _, joined)| joined.len())
            .and_then(|(_, head, joined)| Some(format!("{head}{}", form.get(joined.len()..)?)))
            .or_else(|| form.strip_prefix(prefix).map(str::to_string))
    }

    /// Like [`Prefixes::unjoin`], matching `joined` and `prefix` against `form`
    /// modulo [`Orthography::folded`] marks so length-mark differences between
    /// lemma and inflected forms (e.g. `κᾰτᾰ` vs `κατα`, `κᾰτε` vs `κατε`) do
    /// not block prefix stripping.
    pub fn unjoin_in(
        &self,
        orthography: &Orthography<'_>,
        key: &str,
        prefix: &str,
        form: &str,
    ) -> Option<String> {
        if orthography.folded.is_empty() {
            return self.unjoin(key, prefix, form);
        }
        fn strip_folded<'s>(
            orthography: &Orthography<'_>,
            s: &'s str,
            target: &str,
        ) -> Option<&'s str> {
            let mut si = s.char_indices();
            let mut ti = target.chars();
            loop {
                match ti.next() {
                    None => {
                        let at = si.next().map_or(s.len(), |(i, _)| i);
                        return s.get(at..);
                    }
                    Some(tc) => {
                        let (_, sc) = si.next()?;
                        if orthography.fold(sc) != orthography.fold(tc) {
                            return None;
                        }
                    }
                }
            }
        }
        self.junctions
            .iter()
            .filter(|(k, _, _)| k == key)
            .filter_map(|(_, head, joined)| {
                let (exact, tail) = match form.strip_prefix(joined.as_ref()) {
                    Some(tail) => (true, tail),
                    None => (false, strip_folded(orthography, form, joined.as_ref())?),
                };
                Some((joined.chars().count(), exact, head, tail))
            })
            .max_by_key(|&(len, exact, _, _)| (len, exact))
            .map(|(_, _, head, tail)| format!("{head}{tail}"))
            .or_else(|| strip_folded(orthography, form, prefix).map(str::to_string))
    }

    /// The letters of `prefix` (looked up as `key`) kept in front of `rest`
    /// (letters), as they meet (see [`Prefixes::junctions`]), and where
    /// `rest`'s letters after its first start in them.
    pub fn join(&self, key: &str, prefix: &str, rest: &str) -> (String, usize) {
        let head_len = rest.chars().next().map_or(0, char::len_utf8);
        let (head, tail) = rest.split_at(head_len);
        let at = self
            .junctions
            .binary_search_by(|(p, h, _)| (p.as_ref(), h.as_ref()).cmp(&(key, head)))
            .ok()
            .and_then(|i| self.junctions.get(i));
        match at {
            Some((_, _, joined)) => (format!("{joined}{tail}"), joined.len()),
            None => (format!("{prefix}{rest}"), prefix.len() + head_len),
        }
    }

    /// Like [`Prefixes::join`], preserving `prefix`'s own spelling on any
    /// leading characters of a matched junction that fold identically under
    /// `orthography` (so a bare-spelled prefix `κατα` with junction `κᾰτε`
    /// joins as `κατε`, while `κᾰτᾰ` joins as `κᾰτε`).
    pub fn join_in(
        &self,
        orthography: &Orthography<'_>,
        key: &str,
        prefix: &str,
        rest: &str,
    ) -> (String, usize) {
        if orthography.folded.is_empty() {
            return self.join(key, prefix, rest);
        }
        let head_len = rest.chars().next().map_or(0, char::len_utf8);
        let (head, tail) = rest.split_at(head_len);
        let at = self
            .junctions
            .binary_search_by(|(p, h, _)| (p.as_ref(), h.as_ref()).cmp(&(key, head)))
            .ok()
            .and_then(|i| self.junctions.get(i));
        match at {
            Some((_, _, joined)) => {
                let mut front = String::with_capacity(joined.len());
                let mut pi = prefix.chars();
                for jc in joined.chars() {
                    if let Some(pc) = pi.next()
                        && orthography.fold(jc) == orthography.fold(pc)
                    {
                        front.push(pc);
                    } else {
                        front.push(jc);
                    }
                }
                let at = front.len();
                front.push_str(tail);
                (front, at)
            }
            None => (format!("{prefix}{rest}"), prefix.len() + head_len),
        }
    }

    /// The prefix the word looked up as `key` begins with (the longest, with
    /// at least three letters after it, honoring vowel-only prefixes against
    /// `orthography`), its length in letters, and how likely the word is to
    /// separate it and to keep it in front.
    pub fn split_in(&self, orthography: &Orthography<'_>, key: &str) -> Option<(usize, f32, f32)> {
        self.split_for(orthography, key, |_| false)
    }

    /// Like [`Prefixes::split_in`], preferring a prefix whose rest is a known
    /// base according to `known_base` (so an elided prevocalic prefix like
    /// `απ + ολλυω` is not shadowed by a longer `απο + λλυω`), and checking
    /// geminate consonant assimilation when `known_base` holds. See
    /// [`Prefixes::split_with_junction`] to also receive the junction-lookup
    /// key when it differs from the surface prefix key.
    pub fn split_for(
        &self,
        orthography: &Orthography<'_>,
        key: &str,
        known_base: impl Fn(&str) -> bool,
    ) -> Option<(usize, f32, f32)> {
        self.split_with_junction(orthography, key, known_base)
            .map(|(n, sep, insep, _)| (n, sep, insep))
    }

    /// Like [`Prefixes::split_for`], also returning an optional junction-lookup
    /// key when the split comes from productive geminate consonant assimilation
    /// (`parent_stem + c + (c + tail)`, e.g. `συσ + σωζω` joining via `συν`).
    pub fn split_with_junction<'s>(
        &'s self,
        orthography: &Orthography<'_>,
        key: &str,
        known_base: impl Fn(&str) -> bool,
    ) -> Option<(usize, f32, f32, Option<&'s str>)> {
        let matches: Vec<(&Prefix<'_>, &str)> = self
            .prefixes
            .iter()
            .filter_map(|p| {
                let rest = key.strip_prefix(p.letters.as_ref())?;
                if rest.chars().count() < 3 {
                    return None;
                }
                if p.counts.is_before_vowel()
                    && !rest.chars().next().is_some_and(|c| orthography.is_vowel(c))
                {
                    return None;
                }
                Some((p, rest))
            })
            .collect();
        let has_separable = self.prefixes.iter().any(|p| p.counts.separable() > 0);
        // Check geminate consonant assimilation (`parent_stem + c` before
        // `c + tail`) only when no ordinary prefix already matches a known
        // base, the grammar exhibits productive consonant assimilation
        // (>= 2 same-length non-prevocalic prefixes sharing `parent_stem` and
        // a junction), and `c + tail` is a known base. Pick the parent
        // deterministically by highest inseparable count, then lexicographically.
        let geminate: Option<(usize, &Prefix<'_>)> = if !has_separable
            && !matches.iter().any(|&(_, r)| known_base(r))
        {
            self.prefixes
                .iter()
                .filter_map(|p| {
                    if p.counts.is_before_vowel() {
                        return None;
                    }
                    let p_chars: Vec<char> = p.letters.chars().collect();
                    let plen = p_chars.len();
                    if plen < 2 || p_chars.last().is_none_or(|&c| orthography.is_vowel(c)) {
                        return None;
                    }
                    let stem_bytes: usize =
                        p_chars.iter().take(plen - 1).map(|c| c.len_utf8()).sum();
                    let stem = p.letters.get(..stem_bytes)?;
                    let after_stem = key.strip_prefix(stem)?;
                    let mut ac = after_stem.chars();
                    let (c1, c2) = (ac.next()?, ac.next()?);
                    if c1 != c2 || orthography.is_vowel(c1) {
                        return None;
                    }
                    let rest = after_stem.get(c1.len_utf8()..)?;
                    if rest.chars().count() < 3 || !known_base(rest) {
                        return None;
                    }
                    let p_juncs: Vec<&str> = self
                        .junctions
                        .iter()
                        .filter(|(k, _, _)| k.as_ref() == p.letters.as_ref())
                        .map(|(_, _, j)| j.as_ref())
                        .collect();
                    if p_juncs.is_empty() {
                        return None;
                    }
                    let productive = self.prefixes.iter().any(|sib| {
                        !sib.counts.is_before_vowel()
                            && sib.letters.as_ref() != p.letters.as_ref()
                            && sib.letters.chars().count() == plen
                            && sib.letters.starts_with(stem)
                            && self.junctions.iter().any(|(k, _, j)| {
                                k.as_ref() == sib.letters.as_ref() && p_juncs.contains(&j.as_ref())
                            })
                    });
                    productive.then_some((plen, p))
                })
                .max_by_key(|&(plen, p)| {
                    (
                        plen,
                        p.counts.inseparable,
                        std::cmp::Reverse(p.letters.as_ref()),
                    )
                })
        } else {
            None
        };
        let (plen, prefix, junc_key) = if let Some((plen, parent)) = geminate {
            (plen, parent, Some(parent.letters.as_ref()))
        } else {
            // Prefer a split whose rest is a known base; among ties, defer a
            // longer non-prevocalic prefix followed by a vowel when a shorter
            // `before_vowel` sibling matches (`απ + οικεω`, not `απο + ικεω`),
            // then take the longest prefix.
            let &(prefix, _) = matches.iter().max_by_key(|&&(p, rest)| {
                let base = known_base(rest);
                let hiatus = !p.counts.is_before_vowel()
                    && rest.chars().next().is_some_and(|c| orthography.is_vowel(c))
                    && matches.iter().any(|&(shorter, _)| {
                        shorter.counts.is_before_vowel()
                            && shorter.letters.len() < p.letters.len()
                            && p.letters.starts_with(shorter.letters.as_ref())
                    });
                (base, !hiatus, p.letters.len())
            })?;
            (prefix.letters.chars().count(), prefix, None)
        };
        let listed = self
            .listed
            .binary_search_by(|(w, _)| w.as_ref().cmp(key))
            .ok()
            .and_then(|i| self.listed.get(i))
            .map(|e| e.1);
        #[allow(clippy::cast_precision_loss)]
        let (separable, inseparable) = match listed {
            Some(Separation::Separable) => (1.0, 0.0),
            Some(Separation::Inseparable) => (0.0, 1.0),
            Some(Separation::Neither) => (0.0, 0.0),
            None if has_separable => {
                let counts = prefix.counts;
                let words = counts.words as f32 + 3.0;
                (
                    (counts.separable as f32 + 1.0) / words,
                    (counts.inseparable as f32 + 1.0) / words,
                )
            }
            None => {
                let counts = prefix.counts;
                let words = counts.words as f32 + 2.0;
                (0.0, (counts.inseparable as f32 + 1.0) / words)
            }
        };
        Some((plen, separable, inseparable, junc_key))
    }
}

/// The forms no rule gives, as a table: a line per word, sorted, its key
/// (see [`Orthography::key`]), then each listed stem's slot and the stem
/// with its ending table (`aorist`, `ἀγγειλ- like λυω`: see
/// [`crate::LIKE`]), then each listed cell's number and form, all
/// tab-separated, slots and cells in order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Irregular<'a> {
    pub table: Cow<'a, str>,
}

/// A listed stem: `(word, slot, stem, table)`.
pub type ListedStem = (String, String, String, String);

impl Irregular<'_> {
    /// The table of `forms`, `(word, cell, form)`, and `stems`.
    pub fn new(forms: &[(String, usize, String)], stems: &[ListedStem]) -> Irregular<'static> {
        let mut rows: Vec<(&str, usize, &str)> = forms
            .iter()
            .map(|(w, c, f)| (w.as_str(), *c, f.as_str()))
            .collect();
        rows.sort_unstable();
        rows.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
        let mut stems: Vec<&ListedStem> = stems.iter().collect();
        stems.sort();
        stems.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
        let mut words: Vec<&str> = rows
            .iter()
            .map(|r| r.0)
            .chain(stems.iter().map(|s| s.0.as_str()))
            .collect();
        words.sort_unstable();
        words.dedup();
        let mut table = String::new();
        let (mut r, mut s) = (0, 0);
        for w in words {
            table.push_str(w);
            while let Some((_, slot, stem, like)) = stems.get(s).filter(|e| e.0 == w) {
                table.push_str(&format!("\t{slot}\t{stem}{}{like}", crate::LIKE));
                s += 1;
            }
            while let Some((_, c, f)) = rows.get(r).filter(|e| e.0 == w) {
                table.push_str(&format!("\t{c}\t{f}"));
                r += 1;
            }
            table.push('\n');
        }
        Irregular {
            table: Cow::Owned(table),
        }
    }

    /// How many forms the table lists.
    pub fn len(&self) -> usize {
        self.entries()
            .filter(|(c, _)| c.parse::<u16>().is_ok())
            .count()
    }

    /// How many stems the table lists.
    pub fn stems(&self) -> usize {
        self.entries()
            .filter(|(c, _)| c.parse::<u16>().is_err())
            .count()
    }

    /// Every line's entries: `(cell, form)` and `(slot, stem with table)`.
    fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.table.lines().flat_map(pairs)
    }

    pub fn is_empty(&self) -> bool {
        self.table.is_empty()
    }

    /// Whether the word looked up as `word` has listed forms.
    pub fn has(&self, word: &str) -> bool {
        self.line(word).is_some()
    }

    /// The word's line (a search through the whole table: a caller asking
    /// for several cells looks it up once).
    pub(crate) fn line(&self, word: &str) -> Option<&str> {
        let table = self.table.as_ref();
        let (mut low, mut high) = (0, table.len());
        while low < high {
            let middle = (low + (high - low) / 2..=high)
                .find(|&i| table.is_char_boundary(i))
                .unwrap_or(high);
            let start = table
                .get(..middle)?
                .rfind('\n')
                .map_or(0, |i| i + 1)
                .max(low);
            let end = table
                .get(start..)?
                .find('\n')
                .map_or(table.len(), |i| start + i);
            let line = table.get(start..end)?;
            match line.split('\t').next()?.cmp(word) {
                std::cmp::Ordering::Less => low = end + 1,
                std::cmp::Ordering::Greater => high = start,
                std::cmp::Ordering::Equal => return Some(line),
            }
        }
        None
    }
}

/// The stem a word's line of the irregular table lists for the slot named
/// `slot`, and its ending table's name.
/// A line of the irregular table's `(cell or slot, entry)` pairs, after its
/// word.
fn pairs(line: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut parts = line.split('\t').skip(1);
    std::iter::from_fn(move || Some((parts.next()?, parts.next()?)))
}

fn stem_in<'l>(line: &'l str, slot: &str) -> Option<(&'l str, &'l str)> {
    let (_, entry) = pairs(line).find(|&(s, _)| s == slot)?;
    crate::stems::listed_stem(entry)
}

/// The form of `cell` in a word's line of the irregular table, if listed.
fn listed_in(line: &str, cell: u16) -> Option<&str> {
    spellings_in(line, cell).and_then(|f| pattern::variants(f).next())
}

/// The forms `line` lists of `cell`, as the dictionary spells them: the
/// usual one first, others after `|` (Italian `i|gli`).
fn spellings_in(line: &str, cell: u16) -> Option<&str> {
    pairs(line).find_map(|(c, f)| (c.parse::<u16>().ok() == Some(cell)).then_some(f))
}

/// What the caller knows about a word besides its lemma: forms of it, such
/// as principal parts, as `(cell, form)`; the values of its inherent
/// features (its gender, its animacy); and whether the lemma is spelled in
/// full. Candidate generation first tries readings that agree with the
/// supplied forms. If none fit, it retries selection without the forms;
/// a supplied principal part can still correct a derived cell below.
#[derive(Debug, Clone, Copy, Default)]
pub struct Known<'q> {
    /// A cell can be derived from another cell. A single unambiguous form
    /// can correct a predicted source when the relation would not use that
    /// spelling. A copy keeps matching variants; a change normally uses only
    /// the first variant. This does not fill a gap in the source cell.
    /// This substitution is for the whole word, not a compound component.
    /// It accepts Unicode alphabetic characters and combining marks, with at
    /// least one non-mark alphabetic character. It does not validate spelling.
    pub forms: &'q [(usize, &'q str)],
    /// Values of its inherent features, as `(feature, value)` by their
    /// places: the paradigms of other values are dropped, and a relation
    /// that depends on one takes the cell this value says.
    pub inherent: &'q [(u8, u8)],
    /// The lemma is spelled with every mark the dictionary writes (`fōx`,
    /// `δῶρον`, not `fox`, `δωρον`): none is hidden.
    pub full: bool,
}

impl Known<'_> {
    /// Whether no caller evidence was supplied (bare headword regime).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.forms.is_empty() && self.inherent.is_empty() && !self.full
    }

    /// The [`crate::ScoreKind`] of candidates produced under this `Known`:
    /// [`crate::ScoreKind::Calibrated`] only when empty, else
    /// [`crate::ScoreKind::Ordinal`].
    #[must_use]
    pub const fn score_kind(&self) -> crate::ScoreKind {
        if self.is_empty() {
            crate::ScoreKind::Calibrated
        } else {
            crate::ScoreKind::Ordinal
        }
    }
}

/// Which words a word ending in one inflects as (compounds, Finnish
/// `aavameri` as `meri`): every listed one of at least `least` letters,
/// where the language's compounds do, but those `not`, whose own words
/// don't (Latin `capitālis`, `digitālis` don't inflect as `Ītalis`); and
/// those `words`, whose own compounds do, listed or not (one not listed
/// inflects as a word of its own: Finnish `arvomerkintä` as `merkintä`,
/// `arvomerkinnät`, its last member deciding its harmony).
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Heads<'a> {
    pub least: Option<u8>,
    /// Sorted.
    pub not: Cow<'a, [Cow<'a, str>]>,
    /// Sorted.
    pub words: Cow<'a, [Cow<'a, str>]>,
}

impl Heads<'_> {
    /// No word inflects as a word it ends in.
    pub fn is_empty(&self) -> bool {
        self.least.is_none() && self.words.is_empty()
    }

    /// Whether a word ending in `head` (a listed word) inflects as it.
    pub fn inflects(&self, head: &str) -> bool {
        self.least.is_some_and(|least| {
            head.chars().count() >= usize::from(least) && !has(&self.not, head)
        }) || self.names(head)
    }

    /// Whether `head` is one of `words`: a word ending in it inflects as
    /// it, listed or not.
    pub fn names(&self, head: &str) -> bool {
        has(&self.words, head)
    }
}

/// Whether the sorted `words` have `word`.
fn has(words: &[Cow<'_, str>], word: &str) -> bool {
    words.binary_search_by(|w| w.as_ref().cmp(word)).is_ok()
}

#[cfg(feature = "serde")]
fn is_empty_roots(roots: &[(Cow<'_, str>, char)]) -> bool {
    roots.is_empty()
}

#[cfg(feature = "serde")]
fn is_empty_prefixes(prefixes: &[Cow<'_, str>]) -> bool {
    prefixes.is_empty()
}

/// Minimum length (in Unicode scalar values) of the stem remaining after
/// stripping a prefix for [`Root::Prefixed`] lookup.
pub const MIN_PREFIXED_STEM: usize = 4;

/// How a letter typed without its mark is written: rules on the letter, up
/// to [`MARK_BEFORE`] letters before it and up to [`MARK_AFTER`] after it,
/// the letter set off by [`MARK_AT`] and the word's ends written
/// [`WORD_END`] (Latin `|atio` → `ā`, as in `-ātiō`, whatever comes before;
/// `#d|e` → `ē`, as in `dē-`; `a|e` → `e`, a diphthong). Every rule that
/// matches a letter tells of it, from the one that reads least (see
/// [`Marks::shapes`]), each leaning on those before it (see
/// [`blend`](crate::blend)). The rules are sorted by what they read, each
/// once (whatever their [`Choice::side`]), and found whole, not read as a
/// [`Choice`] reads its own; the roots of each kind likewise. One not so
/// sorted isn't found: [`Marks::check`] tells, and marks read from a file
/// are refused. One language's rules serve every part of speech. A root the
/// rules don't tell comes first (see [`Root`]).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Marks<'a> {
    pub rules: Choice<'a, char>,
    /// Word beginnings whose letter third from their end the dictionary's
    /// words with a form beginning so write one way the rules don't
    /// ([`Root::Start`]): `("iudi", 'ū')`, a word typed `iudicium` writes
    /// `ū`, as `iūdicō` and `iūdicātiō` do. Sorted. A part of speech they
    /// would mislead reads none.
    pub roots: Roots<'a>,
    /// Prefix-stripped stem beginnings whose letter third from their end is
    /// written one way the rules don't ([`Root::Prefixed`]): with `prefixes`
    /// containing `"ex"` and `"re"`, `("cuso", 'ū')` tells `recūsō` from
    /// `excūsō`. Sorted. A part of speech they would mislead reads none.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_empty_roots"))]
    pub prefixed: Roots<'a>,
    /// Word beginnings whose letter second from their end is so written
    /// ([`Root::Short`]): `("spin", 'ī')`, a word typed `spinosus` writes
    /// `ī`, as `spīna` and `spīnifer` do. Sorted.
    pub short: Roots<'a>,
    /// Five letters anywhere in a word whose middle one is so written
    /// ([`Root::Inner`]): `("ducti", 'u')`, `conductiō` as `inductiō`.
    /// Sorted.
    pub inner: Roots<'a>,
    /// Data-driven prefixes stripped when querying [`Marks::prefixed`],
    /// sorted longest-first (ties lexicographically). Empty when no prefixes
    /// were mined or when [`Root::Prefixed`] is disabled for this part of
    /// speech.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_empty_prefixes"))]
    pub prefixes: Cow<'a, [Cow<'a, str>]>,
}

#[cfg(feature = "serde")]
impl<'de, 'a> serde::Deserialize<'de> for Marks<'a> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Fields<'a> {
            rules: Choice<'a, char>,
            roots: Roots<'a>,
            #[serde(default)]
            prefixed: Roots<'a>,
            #[serde(default)]
            short: Roots<'a>,
            #[serde(default)]
            inner: Roots<'a>,
            #[serde(default)]
            prefixes: Cow<'a, [Cow<'a, str>]>,
        }
        let f = Fields::deserialize(d)?;
        let marks = Marks {
            rules: f.rules,
            roots: f.roots,
            prefixed: f.prefixed,
            short: f.short,
            inner: f.inner,
            prefixes: f.prefixes,
        };
        marks.check().map_err(serde::de::Error::custom)?;
        Ok(marks)
    }
}

/// Roots of one kind, sorted, each with how it writes its letter.
pub type Roots<'a> = Cow<'a, [(Cow<'a, str>, char)]>;

/// A kind of root: the letters around a letter that decide how it is
/// written, where the dictionary's words that have them agree. Listed from
/// the kind read first: the more of the word a root holds, the surer it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Root {
    /// The word's beginning through the letter and two letters past it.
    Start,
    /// After stripping a mined prefix (leaving at least [`MIN_PREFIXED_STEM`]
    /// letters), the stem's beginning through the letter and two letters past it.
    Prefixed,
    /// The word's beginning through the letter and one letter past it.
    Short,
    /// Two letters before the letter through two past it, anywhere in the
    /// word: the root of a word with something before it (`conductiō`).
    Inner,
}

impl Root {
    /// Every kind, the one read first first.
    pub const ALL: [Root; 4] = [Root::Start, Root::Prefixed, Root::Short, Root::Inner];

    /// The letters of a word of `len` letters this kind of root reads for
    /// the letter at `i`, from one through before another: none for a
    /// word's first letter, nor where the word hasn't the letters.
    pub fn span(self, i: usize, len: usize) -> Option<(usize, usize)> {
        let (from, to) = match self {
            Root::Start | Root::Prefixed => (0, i.checked_add(3)?),
            Root::Short => (0, i.checked_add(2)?),
            Root::Inner => (i.checked_sub(2)?, i.checked_add(3)?),
        };
        (i >= 1 && to <= len).then_some((from, to))
    }
}

/// The most letters a marks rule reads before its letter.
pub const MARK_BEFORE: usize = 4;

/// The most letters a marks rule reads after its letter.
pub const MARK_AFTER: usize = 6;

/// What a marks rule writes before its letter. Kept for that: a word with
/// it among its letters teaches the rules nothing (two rules reading
/// different letters of it would be written alike).
pub const MARK_AT: char = '|';

/// How much a letter written bare counts against one written with a mark,
/// where a bare one leaves its length unstated (see [`Marks::unstated`]):
/// the dictionary's words that leave a length off often only didn't say, so
/// the rules write a letter bare where most words like it are bare, not
/// where as many are (of Ancient Greek lemmas typed with every mark but
/// length, a quarter of the training words told by the rules of the rest:
/// 77.4% spelled right at 0.35, 77.2% at 0.5, 76.4% at 1).
const UNSTATED: f64 = 0.35;

/// How likely a letter is as its root writes it: the share of the letters
/// roots decide on held-out Latin and Greek lemmas that they get right
/// (1266 of 1485, on tenth 2: each kind of root between 83% and 87%).
const ROOT_TRUST: f32 = 0.85;

impl Marks<'_> {
    /// Whether its rules, roots of each kind, and prefixes are sorted, each
    /// once, as they are looked up, and non-empty `prefixed` has non-empty
    /// `prefixes`: [`Invalid::Marks`] where they aren't.
    pub fn check(&self) -> Result<(), Invalid> {
        let rules = (self.rules.rules).is_sorted_by(|a, b| a.ending < b.ending);
        let roots = |kind| self.table(kind).is_sorted_by(|a, b| a.0 < b.0);
        let prefixes = self.prefixes.iter().all(|p| !p.is_empty())
            && self.prefixes.is_sorted_by(|a, b| {
                b.len()
                    .cmp(&a.len())
                    .then_with(|| a.as_ref().cmp(b.as_ref()))
                    .is_lt()
            });
        let prefixed_match = self.prefixed.is_empty() || !self.prefixes.is_empty();
        if rules && prefixes && prefixed_match && Root::ALL.into_iter().all(roots) {
            Ok(())
        } else {
            Err(Invalid::Marks)
        }
    }

    /// What a rule may read: how many letters after its letter and how
    /// many before it. From the one that reads least: the fewest letters
    /// after, of those the fewest before.
    pub fn shapes() -> impl Iterator<Item = (usize, usize)> {
        (0..=MARK_AFTER).flat_map(|after| (0..=MARK_BEFORE).map(move |before| (after, before)))
    }

    /// What a rule of `shape` (see [`Marks::shapes`]) reads of the letter at
    /// `i` of a word's letters `ended` (the word's ends written, see
    /// [`WORD_END`]): none where the word hasn't the letters.
    pub fn context(ended: &[char], i: usize, (after, before): (usize, usize)) -> Option<String> {
        let before = ended.get(i.checked_sub(before)?..i)?;
        let after = ended.get(i..=i.checked_add(after)?)?;
        Some(
            (before.iter().copied())
                .chain(std::iter::once(MARK_AT))
                .chain(after.iter().copied())
                .collect(),
        )
    }

    /// Whether `c` written bare leaves its length unstated: the
    /// orthography's prosody counts it long written with a mark (Greek `ᾱ`)
    /// but not bare (`α`), so where the dictionary tells its length it marks
    /// the short one too (`ᾰ`), and a bare one tells nothing.
    pub fn unstated(orthography: &Orthography<'_>, c: char) -> bool {
        orthography.prosody.as_ref().is_some_and(|p| {
            !p.long.contains(c) && p.long.chars().any(|l| l != c && orthography.fold(l) == c)
        })
    }

    /// Which of `letters` are a diphthong's, by their place among them:
    /// those [`Prosody::syllables`](crate::Prosody::syllables) reads two to
    /// a syllable, so not a letter that breaks one (`ϊ` of `καϊ`), nor the
    /// third of three (`ι` of `αυι`).
    fn paired(orthography: &Orthography<'_>, letters: &str) -> Vec<bool> {
        let mut paired = vec![false; letters.chars().count()];
        let Some(prosody) = &orthography.prosody else {
            return paired;
        };
        // Where each vowel is among the letters.
        let vowels: Vec<usize> = (letters.chars().enumerate())
            .filter(|&(_, c)| orthography.is_vowel(c))
            .map(|(n, _)| n)
            .collect();
        // A syllable's vowels follow the one before's: two where its last
        // isn't its first.
        let mut first = 0;
        for syllable in prosody.syllables(orthography, letters, false) {
            if syllable.vowel > first {
                for at in [first, syllable.vowel] {
                    if let Some(p) = vowels.get(at).and_then(|&n| paired.get_mut(n)) {
                        *p = true;
                    }
                }
            }
            first = syllable.vowel + 1;
        }
        paired
    }

    /// The ways the rules write the letter at `i` of a word's letters
    /// `ended` (see [`Marks::context`]), each with how likely it is.
    fn told(&self, ended: &[char], i: usize, smoothing: f32) -> Vec<(char, f64)> {
        let rules = &self.rules.rules;
        Marks::shapes()
            .filter_map(|shape| Marks::context(ended, i, shape))
            .filter_map(|c| {
                let found = rules.binary_search_by(|r| r.ending.as_ref().cmp(c.as_str()));
                rules.get(found.ok()?)
            })
            .fold(Vec::new(), |told, r| {
                crate::blend(&r.counts, &told, smoothing)
            })
    }

    /// The roots of `kind`.
    pub fn table(&self, kind: Root) -> &[(Cow<'_, str>, char)] {
        match kind {
            Root::Start => &self.roots,
            Root::Prefixed => &self.prefixed,
            Root::Short => &self.short,
            Root::Inner => &self.inner,
        }
    }

    /// How a root of `key` writes the letter at char `i`, if one is
    /// listed: the first kind's that is (see [`Root::ALL`]), with its kind.
    pub fn root(&self, key: &str, i: usize) -> Option<(Root, char)> {
        if self.roots.is_empty()
            && self.prefixed.is_empty()
            && self.short.is_empty()
            && self.inner.is_empty()
        {
            return None;
        }
        // Where each letter begins, and the word's end.
        let at: Vec<usize> = (key.char_indices().map(|c| c.0))
            .chain(std::iter::once(key.len()))
            .collect();
        let len = at.len().checked_sub(1)?;
        Root::ALL.into_iter().find_map(|kind| {
            if kind == Root::Prefixed {
                if self.prefixed.is_empty()
                    || self.prefixes.is_empty()
                    || key.contains(char::is_whitespace)
                {
                    return None;
                }
                // Commit to the single longest matching prefix leaving at least
                // `MIN_PREFIXED_STEM` chars, matching training (`strip_longest_prefix`).
                let p_chars = self.prefixes.iter().find_map(|p| {
                    key.strip_prefix(p.as_ref())?;
                    let p_chars = p.chars().count();
                    (len.checked_sub(p_chars)? >= MIN_PREFIXED_STEM).then_some(p_chars)
                })?;
                let rel_i = i.checked_sub(p_chars)?;
                let rest_len = len.checked_sub(p_chars)?;
                let (from, to) = Root::Prefixed.span(rel_i, rest_len)?;
                let root = key.get(*at.get(p_chars + from)?..*at.get(p_chars + to)?)?;
                let found = self
                    .prefixed
                    .binary_search_by(|(r, _)| r.as_ref().cmp(root));
                return Some((
                    Root::Prefixed,
                    found.ok().and_then(|n| self.prefixed.get(n))?.1,
                ));
            }
            let (from, to) = kind.span(i, len)?;
            let root = key.get(*at.get(from)?..*at.get(to)?)?;
            let roots = self.table(kind);
            let found = roots.binary_search_by(|(r, _)| r.as_ref().cmp(root));
            Some((kind, found.ok().and_then(|n| roots.get(n))?.1))
        })
    }
}

/// The inflection of one part of speech, as learned from the dictionary.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Grammar<'a, P: Label, A: Label = u8, F: Label = u8> {
    /// Not serialized: it borrows the language's script, so whoever loads a
    /// grammar sets it again (it loads as [`Orthography::default`]).
    #[cfg_attr(feature = "serde", serde(skip))]
    pub orthography: Orthography<'a>,
    /// How many cells a word has.
    pub cells: usize,
    /// The cell the lemma itself fills, if any.
    pub lemma_cell: Option<usize>,
    /// Every word is written with a capital letter (German nouns).
    pub capitalized: bool,
    /// Indexed by `P`.
    pub paradigms: Cow<'a, [Paradigm<'a>]>,
    /// Which paradigm a word follows, by the word written after
    /// [`WORD_END`] (`#lux`: the whole word `lux`, not `pollux`).
    pub paradigm: Choice<'a, P>,
    /// Per cell (at most one each, by cell), where its form comes from when
    /// a paradigm derives it, or the word's form of the cell it comes from
    /// is listed.
    pub relations: Cow<'a, [Relation<'a>]>,
    /// The inherent feature relations depend on (its place), and which
    /// value of it a word has.
    pub feature: Option<(u8, Choice<'a, F>)>,
    /// Prefixes words inflect behind, where the part of speech has them.
    pub prefixes: Option<Prefixes<'a>>,
    /// Where words inflect their last part (compounds; see
    /// [`Grammar::head`]).
    pub heads: Heads<'a>,
    /// Which words written in parts inflect each part or only the first,
    /// read off the first part (`диван` of `диван-кровать`).
    pub compound: Option<Choice<'a, Compound>>,
    /// Where a word that inflects its first part keeps the rest, per cell:
    /// after it (Finnish `otan kiinni`) or before it (`kiinni ottava`).
    /// Empty: after it in every cell.
    pub kept: Cow<'a, [Placement]>,
    /// Mobile stress, where the language writes it.
    pub accent: Option<Accent<'a, A>>,
    /// Sound laws and spelling rules every built form goes through.
    pub laws: Option<sound_law::Program<'static>>,
    /// Words whose spelling their key doesn't show, as the dictionary writes
    /// them: `(key, letters)`, sorted. A caller who types `fox` means `fōx`;
    /// marks a paradigm writes (the `ō` of `ratiō`) aren't listed.
    pub spellings: Cow<'a, [(Cow<'a, str>, Cow<'a, str>)]>,
    /// How a letter typed without its mark is written (see [`Marks`]): the
    /// spelling of a word that isn't listed.
    pub marks: Option<Marks<'a>>,
    /// The stem slots: the cells words build on one stem each.
    pub slots: Cow<'a, [Slot<'a>]>,
    /// The ending tables slots' cells are built with, on a listed stem.
    pub tables: Cow<'a, [EndingTable<'a>]>,
    /// Forms no rule gives, as the dictionary writes them, and stems words
    /// list (see [`Irregular`]). They are the answer for that word.
    pub irregular: Irregular<'a>,
    /// How many words' worth a broader rule's counts add to a specific
    /// rule's (see [`Choice::read`]).
    pub smoothing: f32,
    /// The power candidates' probabilities are raised to (then made to sum
    /// to one again), fitted on held-out words so that what is said to be
    /// 80% likely is right about 80% of the time.
    pub sharpness: Sharpness,
    /// How much of its probability an answer keeps, by its status (see
    /// [`Trust`]).
    pub trust: Trust,
}

/// A cell's forms, the usual first, each with where its ending starts.
type Forms = Vec<(String, usize)>;
type StressReading = (Option<crate::Stress>, f32);
const UNSTRESSED: &[StressReading] = &[(None, 1.0)];
/// An accent class a word may be of: how likely, its accent's place in
/// each cell, and the position (see [`stress::position`]) its stem accents.
pub(crate) struct AccentReading {
    probability: f32,
    places: Vec<Option<Place>>,
    stem_position: usize,
}

struct ReadingBuild<'g, 'a, 'w, P: Label> {
    inf: Inflection<'g, 'a, 'w, P>,
    classes: Vec<AccentReading>,
    // The memo borrows query evidence, never the returned candidates.
    built: Built<'w, 'a>,
}

/// What a word's irregular line gives a cell: listed spellings as written,
/// or forms built on a listed stem or told from another listed cell.
pub(crate) enum LineCell<'l> {
    Spellings(&'l str),
    Built {
        first: (String, usize),
        also: Forms,
        stem: Option<(&'l str, &'l str)>,
    },
}

/// `known`, its word spelled as written: no marks restored.
fn as_written(known: Known<'_>) -> Known<'_> {
    Known {
        full: true,
        ..known
    }
}

/// A caller's principal part belongs to the whole word, not to a component
/// being considered during a recursive analysis.
#[derive(Clone, Copy, Default)]
struct Subject<'q> {
    capitalize: bool,
    sources: &'q [Supplied],
}

fn with_forms<R>(
    known: &Known<'_>,
    map: impl Fn(&str) -> Option<String>,
    f: impl FnOnce(&Known<'_>) -> R,
) -> R {
    let owned: Vec<(usize, String)> = known
        .forms
        .iter()
        .filter_map(|&(c, form)| Some((c, map(form)?)))
        .collect();
    let borrowed: Vec<(usize, &str)> = owned.iter().map(|(c, form)| (*c, form.as_str())).collect();
    f(&Known {
        forms: &borrowed,
        ..*known
    })
}

fn scaled<'g>(
    c: &Candidate<'g>,
    form: String,
    also: Vec<String>,
    probability: f32,
) -> Candidate<'g> {
    Candidate {
        form,
        also,
        probability,
        score_kind: c.score_kind,
        status: c.status,
        paradigm: c.paradigm,
        evidence: c.evidence,
        stem: c.stem,
    }
}

/// One way of reading the word: a paradigm with the word's stems.
pub(crate) struct Inflection<'g, 'a, 'w, P: Label> {
    pub(crate) reading: Reading<'g, 'a, P>,
    pub(crate) paradigm: &'g Paradigm<'a>,
    pub(crate) stems: pattern::Stems<'w>,
}

impl<'a, P: Label, A: Label, F: Label> Grammar<'a, P, A, F> {
    /// Total cells stored in paradigms and relations (public + internal heads).
    pub fn total_cells(&self) -> usize {
        let rel = self
            .relations
            .iter()
            .flat_map(|r| r.from.iter().chain(Some(&r.cell)));
        let slot = self.slots.iter().flat_map(|s| s.cells.iter());
        let end = |&c: &u16| usize::from(c) + 1;
        rel.chain(slot).map(end).max().unwrap_or(0).max(self.cells)
    }

    /// A clone of this grammar with every per-word lexical exception table
    /// cleared (`irregular`, `paradigm.exceptions`, relation/feature/compound/
    /// accent `exceptions`, `marks.rules.exceptions`, `prefixes.listed`, and
    /// `spellings`), exposing what its generalizing rules predict without
    /// per-lemma lookup. Generalized tables (`heads.not`, `marks.roots`,
    /// `marks.prefixed`, `marks.prefixes`, `marks.short`, `marks.inner`, and
    /// auxiliary cues including [`Cue::base`](crate::Cue::base) and
    /// [`Cue::hashes`](crate::Cue::hashes)) are preserved.
    pub fn without_exceptions(&self) -> Self {
        let mut bare = self.clone();
        bare.irregular = Irregular::default();
        bare.paradigm.exceptions = Cow::Borrowed(&[]);
        for rel in bare.relations.to_mut() {
            if let Some(change) = &mut rel.change {
                change.exceptions = Cow::Borrowed(&[]);
            }
        }
        if let Some((_, feat)) = &mut bare.feature {
            feat.exceptions = Cow::Borrowed(&[]);
        }
        if let Some(comp) = &mut bare.compound {
            comp.exceptions = Cow::Borrowed(&[]);
        }
        if let Some(accent) = &mut bare.accent {
            accent.class.exceptions = Cow::Borrowed(&[]);
        }
        if let Some(marks) = &mut bare.marks {
            marks.rules.exceptions = Cow::Borrowed(&[]);
        }
        if let Some(prefixes) = &mut bare.prefixes {
            prefixes.listed = Cow::Borrowed(&[]);
        }
        bare.spellings = Cow::Borrowed(&[]);
        bare
    }

    /// The forms of `cell` for `lemma`, likeliest first, given what the
    /// caller knows (readings that disagree with it are dropped, unless all
    /// do).
    pub fn candidates(&self, lemma: &str, cell: usize, known: &Known<'_>) -> Vec<Candidate<'_>> {
        if cell >= self.cells {
            return Vec::new();
        }
        self.table_ordered(lemma, &[cell], known, None, false)
            .pop()
            .unwrap_or_default()
    }

    /// The first of [`Grammar::candidates`], including its evidence. Returns
    /// `None` for a gap or an out-of-range cell. Unlike [`Grammar::best`],
    /// this distinguishes a missing prediction from a form equal to `lemma`.
    pub fn best_candidate(
        &self,
        lemma: &str,
        cell: usize,
        known: &Known<'_>,
    ) -> Option<Candidate<'_>> {
        self.candidates(lemma, cell, known).into_iter().next()
    }

    /// The forms of every cell for `lemma`, read once in table order.
    /// With cyclic dependencies a cell can have a gap here even when
    /// [`Grammar::candidates`] finds a form starting at that cell. Use
    /// [`Grammar::table_cells`] for a subset with the same traversal as here.
    pub fn table(&self, lemma: &str, known: &Known<'_>) -> Vec<Vec<Candidate<'_>>> {
        let cells: Vec<usize> = (0..self.cells).collect();
        self.table_ordered(lemma, &cells, known, None, false)
    }

    /// A projection of [`Grammar::table`], in the requested order. Repeated
    /// cells repeat their answers; indices outside the public table give gaps.
    pub fn table_cells(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Vec<Vec<Candidate<'_>>> {
        self.projected(lemma, cells, known, false)
    }

    /// The first form of each list [`Grammar::table_cells`] gives, built
    /// faster: where the likeliest reading's form outweighs all the other
    /// readings could give together, they are not built.
    pub fn table_cells_top1(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Vec<Option<String>> {
        let lists = self.projected(lemma, cells, known, true);
        let first = |list: Vec<Candidate<'_>>| list.into_iter().next().map(|c| c.form);
        lists.into_iter().map(first).collect()
    }

    /// Checked [`Grammar::candidates`]: returns `Err(OutOfRange)` when
    /// `cell >= self.cells` (public cell count), distinguishing an invalid
    /// index from a linguistic gap (`Ok(vec![])`).
    pub fn try_candidates(
        &self,
        lemma: &str,
        cell: usize,
        known: &Known<'_>,
    ) -> Result<Vec<Candidate<'_>>, crate::OutOfRange> {
        crate::check_cells(&[cell], self.cells)?;
        Ok(self.candidates(lemma, cell, known))
    }

    /// Checked [`Grammar::best_candidate`]: returns `Err(OutOfRange)` when
    /// `cell >= self.cells`, distinguishing an invalid index from a linguistic
    /// gap (`Ok(None)`).
    pub fn try_best_candidate(
        &self,
        lemma: &str,
        cell: usize,
        known: &Known<'_>,
    ) -> Result<Option<Candidate<'_>>, crate::OutOfRange> {
        crate::check_cells(&[cell], self.cells)?;
        Ok(self.best_candidate(lemma, cell, known))
    }

    /// Checked [`Grammar::table_cells`]: validates every requested index in
    /// order against `self.cells` before computing.
    pub fn try_table_cells(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Result<Vec<Vec<Candidate<'_>>>, crate::OutOfRange> {
        crate::check_cells(cells, self.cells)?;
        Ok(self.table_cells(lemma, cells, known))
    }

    /// Checked [`Grammar::table_cells_top1`]: validates every requested index
    /// in order against `self.cells` before computing, preserving table order
    /// and fast-path top-1 evaluation.
    pub fn try_table_cells_top1(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Result<Vec<Option<String>>, crate::OutOfRange> {
        crate::check_cells(cells, self.cells)?;
        Ok(self.table_cells_top1(lemma, cells, known))
    }

    /// [`Grammar::table_cells`]; with `top1`, only each list's first form is
    /// as there (see [`Grammar::unsharpened`]).
    fn projected(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
        top1: bool,
    ) -> Vec<Vec<Candidate<'_>>> {
        #[cfg(feature = "research")]
        let _projection = research::scope(|| Event::Projection {
            cells: cells.into(),
            top1,
        });
        // A reading left unbuilt leaves its tables' slot lookups unwarmed,
        // and malformed slots answer otherwise cold than warm.
        if cells.iter().copied().eq(0..self.cells) {
            let top1 = top1 && self.indexed_slots();
            return self.table_ordered(lemma, cells, known, None, top1);
        }
        let mut query: Vec<usize> = cells.iter().copied().filter(|&c| c < self.cells).collect();
        if query.is_empty() {
            return vec![Vec::new(); cells.len()];
        }
        let indexed_slots = self.indexed_slots();
        let top1 = top1 && indexed_slots;
        // A stressed word may test a listed head's first unsharpened lemma
        // candidate. Keep that cell in the same query as in the full table.
        if !self.heads.is_empty()
            && let Some(c) = self.lemma_cell.filter(|&c| c < self.cells)
        {
            query.push(c);
        }
        query.sort_unstable();
        query.dedup();
        let needs_full_table = std::cell::Cell::new(false);
        if indexed_slots {
            let mut lists = self.table_ordered(lemma, &query, known, Some(&needs_full_table), top1);
            if !needs_full_table.get() {
                if query == cells {
                    return lists;
                }
                let pick: fn(&mut Vec<_>) -> Vec<_> =
                    if cells.windows(2).all(|p| matches!(p, [a, b] if a < b)) {
                        std::mem::take
                    } else {
                        |list| list.clone()
                    };
                return cells
                    .iter()
                    .map(|c| {
                        let list = query.binary_search(c).ok().and_then(|at| lists.get_mut(at));
                        list.map_or_else(Vec::new, pick)
                    })
                    .collect();
            }
        }
        observe!("retry in full-table order");
        trace!(Event::ProjectionRetry);
        // A cycle can leave an order-dependent gap. A long chain can also
        // recurse much deeper without the cells full-table order warms first.
        let all: Vec<usize> = (0..self.cells).collect();
        let table = self.table_ordered(lemma, &all, known, None, top1);
        cells
            .iter()
            .map(|&c| table.get(c).cloned().unwrap_or_default())
            .collect()
    }

    /// Whether every slot's cells are sorted and unique. Tables switches
    /// from binary search to a slot index after a few calls; these agree
    /// for such slots, but not necessarily for hand-written tables with
    /// malformed ones.
    fn indexed_slots(&self) -> bool {
        self.slots
            .iter()
            .all(|s| s.cells.windows(2).all(|p| matches!(p, [a, b] if a < b)))
    }

    fn table_ordered(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
        projection: Option<&std::cell::Cell<bool>>,
        top1: bool,
    ) -> Vec<Vec<Candidate<'_>>> {
        #[cfg(feature = "research")]
        let oracle_known = research::oracle(|o| match o {
            Oracle::FullyMarked { lemma: marked } if marked == lemma => Some(Known {
                full: true,
                ..*known
            }),
            _ => None,
        });
        #[cfg(feature = "research")]
        let known = oracle_known.as_ref().unwrap_or(known);
        #[cfg(feature = "research")]
        let _query = research::scope(|| Event::Query {
            lemma: lemma.into(),
            cells: cells.into(),
            full: known.full,
            clues: known.forms.iter().map(|&(c, f)| (c, f.into())).collect(),
            inherent: known.inherent.into(),
        });
        observe!("query {lemma:?} cells={cells:?} known={known:?}");
        let score_kind = known.score_kind();
        let forms = self.informative(lemma, known);
        let sources = Supplied::unambiguous(&self.orthography, known.forms, &forms);
        let known = Known {
            forms: &forms,
            ..*known
        };
        observe!("eligible sources={sources:?}");
        let lists = self.sharpened(
            self.unsharpened(lemma, cells, &known, projection, top1, &sources),
            score_kind,
        );
        #[cfg(feature = "research")]
        if research::active() {
            for (&cell, list) in cells.iter().zip(&lists) {
                if list.is_empty() {
                    trace!(Event::Gap { cell });
                }
                for (rank, candidate) in list.iter().enumerate() {
                    trace!(Event::Ranked {
                        cell,
                        rank,
                        candidate: candidate.into()
                    });
                }
            }
        }
        lists
    }

    /// The forms `known` gives that tell the grammar something. Of a word the
    /// grammar lists, the dictionary's own, a form it already gives first
    /// tells nothing, and changes nothing (Sanskrit `खादति` given its perfect
    /// `चखाद`, which its line lists, keeps its augment: `अखादम्`). Of
    /// another word, every given form tells which readings it can have.
    fn informative<'k>(&self, lemma: &str, known: &Known<'k>) -> Cow<'k, [(usize, &'k str)]> {
        let o = &self.orthography;
        if known.forms.is_empty() || !self.lists(&o.key(&o.read(lemma).letters)) {
            return Cow::Borrowed(known.forms);
        }
        let cells: Vec<usize> = known.forms.iter().map(|&(c, _)| c).collect();
        let bare = Known {
            forms: &[],
            ..*known
        };
        let predict = || {
            self.sharpened(
                self.unsharpened(lemma, &cells, &bare, None, false, &[]),
                bare.score_kind(),
            )
        };
        #[cfg(feature = "research")]
        let firsts = research::probe(predict);
        #[cfg(not(feature = "research"))]
        let firsts = predict();
        let same = |a: &str, b: &str| {
            let (a, b) = (o.read(a), o.read(b));
            a.letters == b.letters && a.stress == b.stress
        };
        known
            .forms
            .iter()
            .zip(&firsts)
            .filter(|((_, form), built)| !built.first().is_some_and(|c| same(&c.form, form)))
            .map(|(&given, _)| given)
            .collect::<Vec<_>>()
            .into()
    }

    /// Each list of candidates sharpened and sorted, likeliest first.
    fn sharpened<'g>(
        &self,
        mut lists: Vec<Vec<Candidate<'g>>>,
        score_kind: crate::ScoreKind,
    ) -> Vec<Vec<Candidate<'g>>> {
        for out in &mut lists {
            sharpen(out.iter_mut().map(|c| &mut c.probability), self.sharpness);
            for c in out.iter_mut() {
                c.probability *= self.trust.of(c.status);
                c.score_kind = score_kind;
            }
            out.sort_by(|a, b| b.probability.total_cmp(&a.probability));
            observe!("ranked {out:?}");
        }
        lists
    }

    /// [`Grammar::candidates`] of each of `cells`, before sharpening, in no
    /// order. With `top1`, a list's likeliest form once sharpened (and its
    /// first, unsorted) is as without, but not its others: where sharpening
    /// and trust keep every probability as it is, the word is spelled one
    /// way and the cell has nothing but the readings' forms, a cell whose
    /// first reading gives a form (not too unlikely to round safely) more
    /// likely than the first reading's others and every other reading's
    /// most (its probability times its accent classes', at least one) could
    /// add to any other form, is built of the first reading alone.
    fn unsharpened(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
        projection: Option<&std::cell::Cell<bool>>,
        top1: bool,
        sources: &[Supplied],
    ) -> Vec<Vec<Candidate<'_>>> {
        let mut lists = self.unsharpened_cased(
            lemma,
            cells,
            known,
            projection,
            top1,
            Subject {
                capitalize: self.capitalized,
                sources,
            },
        );
        // A word typed with capitals inside it keeps them (`iPhones`); one
        // typed all in capitals (`HUND`) is cased as the grammar cases it.
        if self.orthography.folds_case()
            && lemma.chars().skip(1).any(char::is_uppercase)
            && lemma.chars().any(char::is_lowercase)
        {
            let o = &self.orthography;
            for c in lists.iter_mut().flatten() {
                c.form = o.capitals_of(lemma, &c.form);
                for a in &mut c.also {
                    *a = o.capitals_of(lemma, a);
                }
            }
        }
        lists
    }

    fn unsharpened_cased(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
        projection: Option<&std::cell::Cell<bool>>,
        top1: bool,
        subject: Subject<'_>,
    ) -> Vec<Vec<Candidate<'_>>> {
        let capitalize = subject.capitalize;
        let mut word = self.orthography.read(lemma);
        let key = self.orthography.key(&word.letters);
        // A word typed without some of its marks: as listed (even typed in
        // full: the dictionary's headword may leave off marks its forms
        // have), or as its letters say.
        #[cfg(feature = "research")]
        let _spelling = research::scope(|| Event::SpellingAttempt {
            lemma: lemma.into(),
        });
        let spellings = self.resolve_spelling(&word.letters, &key, known.full);
        #[cfg(feature = "research")]
        let spellings = research::spellings(lemma, spellings);
        let (letters, spelled, otherwise) = spellings;
        observe!("spelling {lemma:?} -> {letters:?} mass={spelled} alternatives={otherwise:?}");
        let respelled = letters != word.letters;
        word.letters = letters;
        let casing = if capitalize {
            Casing::Title
        } else if !self.orthography.folds_case() {
            // Case was not folded on input, so letters already carry their
            // original casing and suffixes must not be forced uppercase
            // (e.g. `RV` + `ed` -> `RVed`, not `RVED`).
            Casing::Lower
        } else {
            word.casing
        };
        // A word ending in a listed one (its head, `meri` of Finnish
        // `aavameri`): the head's forms, behind the letters before it. Not
        // where the word is typed with an accent its head's lemma doesn't
        // have there (`κατάβασις`, `βάσις`; `συναγωγή`, `γῆ`): its own
        // reading.
        let headed = self.head(&key, &word.letters).and_then(|(front, head)| {
            let Some(stress) = word.stress else {
                return Some((front, head.to_string(), None));
            };
            let before = u8::try_from(self.orthography.vowel_count(front)).ok()?;
            let vowel = stress.vowel.checked_sub(before)?;
            let stress = crate::Stress { vowel, ..stress };
            let typed = self.orthography.write(head, Some(stress), Casing::Lower);
            Some((front, typed, Some(stress)))
        });
        if let Some((front, head, typed)) = headed {
            #[cfg(feature = "research")]
            let _head = research::scope(|| Event::Segment {
                method: "head",
                first: front.into(),
                rest: head.clone(),
                weights: Vec::new(),
            });
            let lists = with_forms(
                known,
                |f| {
                    Some(
                        self.orthography
                            .read(f)
                            .letters
                            .strip_prefix(front)?
                            .to_string(),
                    )
                },
                |base| {
                    let lists = self.unsharpened_cased(
                        &head,
                        cells,
                        base,
                        projection,
                        top1,
                        Subject::default(),
                    );
                    let head_read = |lists: &[Vec<Candidate<'_>>], at: usize| {
                        let first = lists.get(at)?.first()?;
                        Some(self.orthography.read(&first.form))
                    };
                    let keeps = match (typed, self.lemma_cell) {
                        (Some(typed), Some(lemma)) => {
                            let first = match cells.iter().position(|&c| c == lemma) {
                                Some(at) => head_read(&lists, at),
                                None => head_read(
                                    &self.unsharpened_cased(
                                        &head,
                                        &[lemma],
                                        base,
                                        None,
                                        top1,
                                        Subject::default(),
                                    ),
                                    0,
                                ),
                            };
                            let o = &self.orthography;
                            let head_letters = o.read(&head).letters;
                            let want_pos = stress::position(o, &head_letters, typed);
                            first.and_then(|w| {
                                let got = w.stress?;
                                Some(
                                    got.kind == typed.kind
                                        && stress::position(o, &w.letters, got) == want_pos,
                                )
                            }) == Some(true)
                        }
                        _ => true,
                    };
                    keeps.then_some(lists)
                },
            );
            if lists.is_none() {
                trace!(Event::Rejected {
                    reason: "head_evidence"
                });
            }
            if let Some(lists) = lists {
                let preserve_case = !self.orthography.folds_case() && !capitalize;
                let joined = |form: &str| {
                    if preserve_case {
                        format!("{front}{form}")
                    } else {
                        self.orthography.recase(&format!("{front}{form}"), casing)
                    }
                };
                // Two of the head's forms may recase alike (`straße`,
                // `strasse`: `HAUPTSTRASSE`): one candidate.
                return lists
                    .into_iter()
                    .map(|list| {
                        let mut out = Vec::with_capacity(list.len());
                        for c in list {
                            let also = c.also.iter().map(|a| joined(a)).collect();
                            let form = joined(&c.form);
                            add(&mut out, Candidate { form, also, ..c });
                        }
                        out
                    })
                    .collect();
            }
        }
        // Paradigm agreement and stem correction use the same letters. A
        // component may have different clues, so share only within this pass.
        let given = self.given_letters(known);
        let stress_tag = crate::stress::tag(&self.orthography, &word.letters, word.stress);
        let choose = |forms: &[(usize, String)]| {
            self.inflections(&word.letters, &key, &stress_tag, known.inherent, forms)
        };
        let mut inflections = choose(&given);
        if inflections.is_empty() && !given.is_empty() {
            inflections = choose(&[]);
        }
        // Track whether any paradigm matched the lemma's exact letters: when
        // not, the lemma cell always preserves the word as typed.
        let exact_fit = !inflections.is_empty();
        // If no paradigm fit the word's exact letters (e.g. a Spanish `-ír`
        // verb when training only saw `-ir`), try matching paradigm lemmas
        // ignoring non-spacing combining marks (while keeping orthography
        // folding) before falling back to fitless.
        if !exact_fit {
            let same_base = |a: char, b: char| {
                let (fa, fb) = (self.orthography.fold(a), self.orthography.fold(b));
                fa == fb || {
                    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
                    fa.nfd()
                        .filter(|&c| !is_combining_mark(c))
                        .eq(fb.nfd().filter(|&c| !is_combining_mark(c)))
                }
            };
            let cached: Vec<Option<Vec<&str>>> = self
                .paradigms
                .iter()
                .map(|par| pattern::bind_by(par.lemma.as_ref(), &word.letters, same_base))
                .collect();
            inflections = self.select_inflections_with(
                (&key, &stress_tag),
                None,
                known.inherent,
                None,
                |idx, _| cached.get(idx).is_some_and(Option::is_some),
                |idx, _| cached.get(idx)?.clone(),
            );
            for inf in &mut inflections {
                inf.reading.status = Status::Unsettled;
            }
        }
        // A word no paradigm's lemma fits (Greek `ἵ`, one letter; Russian
        // `так` among adverbs in `-о`): the commonest 1-stem paradigm's forms,
        // the word its one stem, unsure. Every word has every form; its lemma's
        // own is the word.
        let fitless = inflections.is_empty();
        if fitless
            && let Some((value, paradigm)) = self
                .paradigms
                .iter()
                .enumerate()
                .max_by_key(|(i, p)| {
                    (
                        pattern::pieces(p.lemma.as_ref()) == 1,
                        p.words,
                        std::cmp::Reverse(*i),
                    )
                })
                .and_then(|(i, p)| Some((P::from_index(i)?, p)))
        {
            inflections.push(Inflection {
                reading: Reading {
                    value,
                    probability: 1.0,
                    status: Status::Unsettled,
                    rule: None,
                },
                paradigm,
                stems: vec![word.letters.as_str()],
            });
        }
        // The likeliest few readings, each with its accent classes and its
        // forms, cell by cell, built once.
        observe!("readings {} limit={READINGS}", inflections.len());
        #[cfg(feature = "research")]
        let inflections = research::choose_class(&word.letters, inflections, READINGS, |inf| {
            inf.reading.value.index()
        });
        #[cfg(feature = "research")]
        if research::active() {
            for inf in inflections.iter().skip(READINGS) {
                trace!(Event::Reading {
                    class: inf.reading.value.index(),
                    name: inf.paradigm.name.to_string(),
                    stems: inf.stems.iter().map(|s| (*s).into()).collect(),
                    weight: inf.reading.probability,
                    evidence: inf
                        .reading
                        .evidence()
                        .map(|e| (e.ending.into(), e.count, e.total)),
                    retained: false
                });
            }
        }
        let mut readings: Vec<_> = inflections
            .into_iter()
            .take(READINGS)
            .map(|inf| {
                observe!(
                    "reading {:?} stems={:?} weight={}",
                    inf.paradigm.name,
                    inf.stems,
                    inf.reading.probability
                );
                #[cfg(feature = "research")]
                let reading = research::scope(|| Event::Reading {
                    class: inf.reading.value.index(),
                    name: inf.paradigm.name.to_string(),
                    stems: inf.stems.iter().map(|s| (*s).into()).collect(),
                    weight: inf.reading.probability,
                    evidence: inf
                        .reading
                        .evidence()
                        .map(|e| (e.ending.into(), e.count, e.total)),
                    retained: true,
                });
                let classes = self.classes_for(
                    &word,
                    &inf,
                    cells,
                    projection.is_some() || cells.len() > self.cells / 4,
                );
                let mut built = self.built(inf.paradigm);
                built.cold_budget = projection.map(|_| PROJECTION_BUILD_DEPTH);
                built.fixed = self.fixed(inf.paradigm, &inf.stems, &given, &word.letters);
                built.given = subject.sources;
                #[cfg(feature = "research")]
                if research::active() {
                    built.trace_reading =
                        Some((word.letters.as_str(), inf.reading.value.index(), reading.id));
                }
                ReadingBuild {
                    inf,
                    classes,
                    built,
                }
            })
            .collect();
        // A word written in parts: as one word, part by part, or its first
        // part with the rest kept. Its parts are those of the spelling read
        // (its weight once, over every reading: the next spellings are read
        // below), each read as written.
        let spelled_lemma = if respelled {
            Cow::Owned(self.orthography.write(&word.letters, word.stress, casing))
        } else {
            Cow::Borrowed(lemma)
        };
        let parted = JOINERS
            .iter()
            .filter_map(|&j| Some((spelled_lemma.find(j)?, j)))
            .min()
            .and_then(|(_, j)| Some((spelled_lemma.split_once(j)?, j)));
        let (whole, parts) = match (&self.compound, parted) {
            (Some(compound), Some(((first, rest), joiner))) => {
                let first_key = self.orthography.key(&self.orthography.read(first).letters);
                let key = format!("{first_key}{joiner}");
                let readings = compound.read(&key, self.smoothing, |_| true);
                let p = |c: Compound| {
                    readings
                        .iter()
                        .find(|r| r.value == c)
                        .map_or(0.0, |r| r.probability)
                };
                let (mut last, mut each, mut kept) =
                    (p(Compound::Last), p(Compound::Each), p(Compound::First));
                // A first part no listing or rule with evidence reads as a
                // word of this part of speech (German `ab` of `ab-lachen`, as
                // a verb) is kept as written: the word read as one.
                if each + kept > 0.0 && !self.readable(first) {
                    (last, each, kept) = (last + each + kept, 0.0, 0.0);
                }
                #[cfg(feature = "research")]
                let _segment = research::scope(|| Event::Segment {
                    method: "compound",
                    first: first.into(),
                    rest: rest.into(),
                    weights: vec![last, each, kept],
                });
                let (each, kept) = (spelled * each, spelled * kept);
                // The forms given, of the first part: without the rest.
                let (tail, head) = (format!("{joiner}{rest}"), format!("{rest}{joiner}"));
                let given: Vec<(usize, &str)> = known
                    .forms
                    .iter()
                    .filter_map(|&(c, f)| {
                        Some((c, f.strip_suffix(&tail).or_else(|| f.strip_prefix(&head))?))
                    })
                    .collect();
                let base = Known {
                    forms: &given,
                    ..*known
                };
                let firsts = (each + kept > 0.0).then(|| {
                    let known = as_written(if kept > 0.0 { base } else { Known::default() });
                    top(self.unsharpened_cased(
                        first,
                        cells,
                        &known,
                        projection,
                        false,
                        Subject {
                            capitalize,
                            ..Subject::default()
                        },
                    ))
                });
                let rests = (each > 0.0).then(|| {
                    let known = as_written(*known);
                    top(self.unsharpened_cased(
                        rest,
                        cells,
                        &known,
                        projection,
                        false,
                        Subject {
                            capitalize,
                            ..Subject::default()
                        },
                    ))
                });
                (
                    last,
                    firsts.map(|firsts| (firsts, rests, joiner, rest, each, kept)),
                )
            }
            _ => (1.0, None),
        };
        // A word that begins with a prefix: the rest of it, the prefix where
        // the cell puts it; or a word of its own.
        let behind = self.prefixes.as_ref().and_then(|prefixes| {
            let (letters, separable, inseparable, junc_key) =
                prefixes.split_with_junction(&self.orthography, &key, |rest| self.lists(rest))?;
            if separable + inseparable <= 0.0 {
                return None;
            }
            let at = word
                .letters
                .char_indices()
                .nth(letters)
                .map_or(word.letters.len(), |(i, _)| i);
            let (prefix, rest) = word.letters.split_at(at);
            // A prefix written apart (`ab-lachen`) is a part: see above.
            if rest.starts_with(JOINERS) {
                return None;
            }
            #[cfg(feature = "research")]
            let _segment = research::scope(|| Event::Segment {
                method: "prefix",
                first: prefix.into(),
                rest: rest.into(),
                weights: vec![separable, inseparable],
            });
            // The forms given, kept behind the prefix: the rest's, as the
            // word is spelled.
            let key_of = junc_key.map_or_else(|| self.orthography.key(prefix), str::to_string);
            let rests = with_forms(
                &as_written(*known),
                |f| {
                    prefixes.unjoin_in(
                        &self.orthography,
                        &key_of,
                        prefix,
                        &self.orthography.read(f).letters,
                    )
                },
                |base| {
                    top(self.unsharpened_cased(
                        rest,
                        cells,
                        base,
                        projection,
                        false,
                        Subject::default(),
                    ))
                },
            );
            Some((
                prefixes,
                prefix,
                key_of,
                rest,
                separable,
                inseparable,
                rests,
            ))
        });
        // The prefix readings are readings of the word as one word: they share
        // its weight with the word unsplit, beside a compound's parts.
        let unsplit = whole;
        let whole = unsplit * behind.as_ref().map_or(1.0, |b| 1.0 - b.4 - b.5);
        // A word spelled some ways, each weighed below one, is left exact:
        // its probabilities may fall so near zero that rounding outgrows the
        // margin.
        let dominant = top1
            && parts.is_none()
            && behind.is_none()
            && otherwise.is_empty()
            && spelled == 1.0
            && exact_fit
            && self.sharpness == Sharpness::ONE
            && self.trust == Trust::FULL;
        // What every reading but the first could add to a form at most: a
        // build's forms are at most as likely as it, an accent class's
        // stresses as the classes, or one.
        let others: f32 = if dominant {
            (readings.iter().skip(1))
                .map(|ReadingBuild { inf, classes, .. }| {
                    let stressed: f32 = classes.iter().map(|c| c.probability).sum();
                    inf.reading.probability * stressed.max(1.0)
                })
                .sum::<f32>()
                * whole
        } else {
            0.0
        };
        // A reading left unbuilt in a cell may leave a later cell a chain to
        // build cold, deeper than full-table order would: bounded, as in a
        // projection, and on running out recomputed in full.
        if dominant {
            for reading in &mut readings {
                reading.built.cold_budget = Some(PROJECTION_BUILD_DEPTH);
            }
        }
        let line = self.irregular.line(&key);
        let mut lists = Vec::with_capacity(cells.len());
        // The stress of a listed word's letters `letters` of `cell` (its
        // ending starting at `ending`), by its likeliest reading.
        let stressed = |readings: &[ReadingBuild<'_, 'a, '_, P>], cell, letters: &str, ending| {
            readings.first().map_or(
                Cow::Borrowed(UNSTRESSED),
                |ReadingBuild { inf, classes, .. }| {
                    self.stresses(inf.reading.value, classes, cell, letters, ending)
                },
            )
        };
        for (i, &cell) in cells.iter().enumerate() {
            if let Some(found) = line.and_then(|l| self.line_cell(l, cell)) {
                observe!("listed cell {cell}");
                trace!(Event::Listed { cell });
                lists.push(match found {
                    LineCell::Spellings(forms) => {
                        let mut spellings =
                            pattern::variants(forms).map(|f| self.orthography.recase(f, casing));
                        let form = spellings.next().unwrap_or_default();
                        vec![Candidate {
                            also: spellings.collect(),
                            ..listed(form, 1.0)
                        }]
                    }
                    LineCell::Built {
                        first: (first, ending),
                        also,
                        stem,
                    } => stressed(&readings, cell, &first, ending)
                        .iter()
                        .copied()
                        .map(|(stress, p)| {
                            let write = |f: &str| self.orthography.write(f, stress, casing);
                            let mut c = Candidate {
                                form: write(&first),
                                also: also.iter().map(|(f, _)| write(f)).collect(),
                                ..listed(String::new(), p)
                            };
                            if let Some((table, stem)) = stem {
                                c.paradigm = table;
                                c.stem = Some(stem);
                            }
                            c
                        })
                        .collect(),
                });
                continue;
            }
            let mut out: Vec<Candidate<'_>> = Vec::new();
            if let Some((prefixes, prefix, key_of, rest, separable, inseparable, rests)) = &behind {
                let placement = prefixes
                    .placement
                    .get(cell)
                    .copied()
                    .unwrap_or(Placement::Before);
                let drop = prefixes.drops.get(cell).map_or("", |d| d.as_ref());
                for c in rests.get(i).into_iter().flatten() {
                    let separated = match placement {
                        Placement::Before => {
                            let joined = format!("{prefix}{}", c.form);
                            if capitalize {
                                self.orthography.recase(&joined, Casing::Title)
                            } else {
                                joined
                            }
                        }
                        Placement::After => {
                            let front = if capitalize {
                                self.orthography.recase(&c.form, Casing::Title)
                            } else {
                                c.form.clone()
                            };
                            format!("{front} {prefix}")
                        }
                    };
                    let kept = self.kept(
                        prefixes,
                        key_of,
                        prefix,
                        rest,
                        c.form.strip_prefix(drop).unwrap_or(&c.form),
                        cell,
                        capitalize,
                    );
                    for (form, p) in [(separated, *separable), (kept, *inseparable)] {
                        let p = spelled * unsplit * p;
                        if p > 0.0 {
                            add(&mut out, scaled(c, form, Vec::new(), p * c.probability));
                        }
                    }
                }
            }
            if let Some((firsts, rests, joiner, rest, each, kept)) = &parts {
                for a in firsts.get(i).into_iter().flatten() {
                    if *kept > 0.0 {
                        let with = |f: &str| match self.kept.get(cell) {
                            Some(Placement::Before) => format!("{rest}{joiner}{f}"),
                            _ => format!("{f}{joiner}{rest}"),
                        };
                        add(
                            &mut out,
                            scaled(
                                a,
                                with(&a.form),
                                a.also.iter().map(|f| with(f)).collect(),
                                kept * a.probability,
                            ),
                        );
                    }
                    let rests = rests.as_ref().and_then(|r| r.get(i)).into_iter().flatten();
                    for b in rests {
                        add(
                            &mut out,
                            scaled(
                                b,
                                format!("{}{joiner}{}", a.form, b.form),
                                Vec::new(),
                                each * a.probability * b.probability,
                            ),
                        );
                    }
                }
            }
            // A cell few or no words of the dictionary have is told by analogy.
            let unattested = self.relation(cell).is_some_and(|r| r.analogy.is_some());
            for (
                n,
                ReadingBuild {
                    inf,
                    classes,
                    built,
                },
            ) in readings.iter_mut().enumerate()
            {
                if n == 1 && dominant && dominates(&out, others) {
                    observe!("dominated cell {cell}");
                    trace!(Event::Rejected {
                        reason: "dominated_top1"
                    });
                    break;
                }
                let evidence = inf.reading.evidence();
                // The lemma cell of a word no paradigm fits exactly is the word
                // itself, spelled and cased as this grammar writes words.
                if !exact_fit && Some(cell) == self.lemma_cell {
                    add(
                        &mut out,
                        Candidate {
                            form: self.orthography.write(&word.letters, word.stress, casing),
                            also: Vec::new(),
                            probability: spelled * whole * inf.reading.probability,
                            score_kind: crate::ScoreKind::Ordinal,
                            status: inf.reading.status,
                            paradigm: inf.paradigm.name.as_ref(),
                            evidence,
                            stem: None,
                        },
                    );
                    continue;
                }
                #[cfg(feature = "research")]
                let _reading = research::under(built.trace_reading.and_then(|(_, _, id)| id));
                #[cfg(feature = "research")]
                let unaccent = built.trace_reading.is_some()
                    && self.accent.is_some()
                    && research::without_accent(&word.letters, inf.reading.value.index(), cell);
                let forms = self.build_ref(&inf.stems, &key, known.inherent, cell, built);
                for (forms, p_cell) in forms {
                    let Some(((first, ending), also)) = forms.split_first() else {
                        continue;
                    };
                    let p = spelled * whole * p_cell * inf.reading.probability;
                    for (stress, p_stress) in self
                        .stresses(inf.reading.value, classes, cell, first, *ending)
                        .iter()
                        .copied()
                    {
                        #[cfg(feature = "research")]
                        let stress = if unaccent { None } else { stress };
                        let write = |f: &str| self.orthography.write(f, stress, casing);
                        let candidate = Candidate {
                            form: write(first),
                            also: also.iter().map(|(f, _)| write(f)).collect(),
                            probability: p * p_stress,
                            score_kind: crate::ScoreKind::Ordinal,
                            status: if unattested {
                                Status::Unattested
                            } else {
                                inf.reading.status
                            },
                            paradigm: inf.paradigm.name.as_ref(),
                            evidence,
                            stem: None,
                        };
                        observe!("surface cell={cell} stress={stress:?} {candidate:?}");
                        trace!(Event::Surface {
                            cell,
                            candidate: (&candidate).into(),
                            stress: stress.map(|s| (s.vowel, s.kind))
                        });
                        add(&mut out, candidate);
                    }
                }
            }
            out.retain(|c| c.probability > 0.0);
            lists.push(out);
        }
        let gaps = readings
            .iter()
            .any(|reading| reading.built.needs_full_table);
        if let Some(needs_full_table) = projection
            && gaps
        {
            needs_full_table.set(true);
        }
        // A reading left unbuilt in a cell may build the cells of a cycle in
        // another order than the whole table does, or run out of depth.
        if dominant && gaps && projection.is_none() {
            trace!(Event::ProjectionRetry);
            return self.unsharpened_cased(lemma, cells, known, None, false, subject);
        }
        // The word spelled the next likeliest ways, as likely as each is.
        for (letters, p) in otherwise {
            let typed = self.orthography.write(&letters, word.stress, casing);
            let full = Known {
                full: true,
                ..*known
            };
            for (out, more) in lists
                .iter_mut()
                .zip(self.unsharpened_cased(&typed, cells, &full, projection, false, subject))
            {
                // A listed form, or one built on a stem the word lists, is the
                // answer however the word is spelled.
                if out.iter().any(|c| {
                    c.status == Status::Listed && (c.paradigm.is_empty() || c.stem.is_some())
                }) {
                    continue;
                }
                for mut c in more {
                    c.probability *= p;
                    add(out, c);
                }
            }
        }
        lists
    }

    /// The form `form` (written) of `cell` of the word `rest` with `prefix`
    /// kept in front, as they meet. Its accent stays on the syllable it is
    /// on, counted from the end; in a cell whose accent recedes, one as far
    /// back as the law allows on the rest goes as far back as it allows on
    /// the whole word, but not before the prefix's last syllable, nor before
    /// an augment (`ἀπόλυε`, `ἀπῆλθον`; Smyth §§ 426, 450). How long the
    /// last syllable counts is the cell's (the optative's `-οι` is long,
    /// Smyth §169: `προφέροι`); a cell whose accent doesn't recede keeps it
    /// where it is (the infinitives and participles, Smyth §425:
    /// `προλῦσαι`).
    #[allow(clippy::too_many_arguments)]
    fn kept(
        &self,
        prefixes: &Prefixes<'_>,
        key_of: &str,
        prefix: &str,
        rest: &str,
        form: &str,
        cell: usize,
        capitalize: bool,
    ) -> String {
        let o = &self.orthography;
        let written = o.read(form);
        // If `rest`'s first letter carries a length mark (e.g. `ᾰ`, `ῑ`) that
        // was dropped from the simplex base's form because a word-initial mark
        // (`ἀ`, `ἱ`) occupied that vowel and will now be stripped inside the
        // compound, restore `rest`'s marked letter before joining whenever the
        // form's initial vowel is unaugmented (`fold` matches).
        let base_letters: Cow<'_, str> = if !o.initial.is_empty()
            && !o.folded.is_empty()
            && let (Some(rc), Some(fc)) = (rest.chars().next(), written.letters.chars().next())
            && rc != fc
            && o.fold(rc) == o.fold(fc)
            && rc != o.fold(rc)
            && {
                use unicode_normalization::UnicodeNormalization;
                fc.nfd().any(|m| o.initial.contains(m))
                    && fc
                        .nfd()
                        .filter(|m| !o.initial.contains(*m))
                        .nfc()
                        .eq(std::iter::once(o.fold(fc)))
            } {
            let mut s = String::with_capacity(written.letters.len() + 2);
            s.push(rc);
            if let Some(tail) = written.letters.get(fc.len_utf8()..) {
                s.push_str(tail);
            }
            Cow::Owned(s)
        } else {
            Cow::Borrowed(written.letters.as_str())
        };
        let (letters, rest_at) = prefixes.join_in(o, key_of, prefix, &base_letters);
        let from_end = written.stress.map(|s| {
            o.vowel_count(&written.letters)
                .saturating_sub(usize::from(s.vowel))
        });
        let mut stress = from_end.and_then(|n| {
            let vowel = o.vowel_count(&letters).checked_sub(n)?;
            Some(crate::Stress {
                vowel: u8::try_from(vowel).ok()?,
                ..written.stress?
            })
        });
        // The cell's accent: whether it recedes (as the commonest pattern
        // places it), and whether its final `-αι`, `-οι` counts as long.
        let accent = self.accent.as_ref();
        let recedes = accent
            .and_then(|a| a.usual(cell))
            .is_none_or(|place| place == crate::Place::Recessive);
        let long = accent.is_some_and(|a| {
            a.long_finals
                .binary_search(&u16::try_from(cell).unwrap_or(u16::MAX))
                .is_ok()
        });
        if let (Some(p), Some(s), true) = (&o.prosody, written.stress, recedes) {
            let recessive = |letters: &str, long: bool, wall: usize| {
                let syllables = p.syllables(o, letters, long);
                p.accent(&syllables, wall, p.acute)
            };
            if recessive(&written.letters, long, 0) == Some(s) {
                // The augment: the form begins otherwise than the word
                // (ignoring word-initial-only marks like Greek breathings,
                // which `rest` lacks inside a compound).
                let same_start = match (base_letters.chars().next(), rest.chars().next()) {
                    (None, None) => true,
                    (Some(a), Some(b)) if a == b => true,
                    (Some(a), Some(b)) if !o.initial.is_empty() => {
                        use unicode_normalization::UnicodeNormalization;
                        a.nfd()
                            .filter(|m| !o.initial.contains(*m))
                            .eq(b.nfd().filter(|m| !o.initial.contains(*m)))
                    }
                    _ => false,
                };
                let augmented = !same_start;
                let syllables = p.syllables(o, &letters, long);
                let boundary = if augmented {
                    rest_at
                } else {
                    prefix.len().min(rest_at)
                };
                let wall = syllables
                    .iter()
                    .rposition(|syl| syl.at < boundary)
                    .unwrap_or(0);
                stress = p.accent(&syllables, wall, p.acute);
            }
        }
        let casing = if capitalize {
            Casing::Title
        } else if !self.orthography.folds_case() {
            Casing::Lower
        } else {
            written.casing
        };
        o.write(&letters, stress, casing)
    }

    /// The letters of `cell` for a word whose listed forms (or forms built on
    /// its listed stems) `listed` gives by cell, as letters, told from that
    /// of the cell it comes from (or one told so in turn, at most `steps`
    /// away), and where the change starts.
    fn told_from_listed(
        &self,
        listed: &impl Fn(usize) -> Option<String>,
        cell: usize,
        steps: usize,
    ) -> Option<(String, usize)> {
        let (relation, source) = self.listed_source(listed, cell, steps)?;
        relation.told(&source, self.smoothing, self.laws.as_ref())
    }

    /// The relation (its changes' owner: see [`Grammar::changing`]) that
    /// tells `cell` of a word whose forms are listed (`listed`), and the
    /// letters it reads: the listed form of the cell it comes from, or that
    /// cell's told in turn.
    fn listed_source(
        &self,
        listed: &impl Fn(usize) -> Option<String>,
        cell: usize,
        steps: usize,
    ) -> Option<(&Relation<'a>, String)> {
        let relation = self.relation(cell).filter(|r| r.listed)?;
        let from = relation.source()?;
        let source = match listed(from) {
            Some(letters) => letters,
            None => {
                self.told_from_listed(listed, from, steps.checked_sub(1)?)?
                    .0
            }
        };
        Some((self.changing(relation), source))
    }

    /// Of a word the grammar lists (looked up as `key`), for each cell no
    /// form or stem of its line gives: the cell whose relation's changes
    /// tell it, and the letters that relation reads. What a listed word can
    /// ask of the relations.
    pub fn listed_sources(&self, key: &str) -> Vec<(usize, String)> {
        let Some(line) = self.irregular.line(key) else {
            return Vec::new();
        };
        let have = |c: usize| self.have(line, c);
        (0..self.cells)
            .filter(|&c| have(c).is_none())
            .filter_map(|c| {
                let (relation, source) = self.listed_source(&have, c, self.relations.len())?;
                Some((usize::from(relation.cell), source))
            })
            .collect()
    }

    /// The letters a word's irregular `line` gives `cell` itself: its listed
    /// form, else the usual one built on a stem it lists.
    fn have(&self, line: &str, cell: usize) -> Option<String> {
        let built = || Some(self.stem_built(line, cell)?.0.into_iter().next()?.0);
        let listed = listed_in(line, u16::try_from(cell).ok()?);
        listed.map_or_else(built, |f| Some(self.orthography.read(f).letters))
    }

    /// What a word's irregular `line` gives `cell`: its listed spellings, else
    /// the forms built on a listed stem or told from another listed cell.
    pub(crate) fn line_cell<'l>(&'l self, line: &'l str, cell: usize) -> Option<LineCell<'l>> {
        if let Some(forms) = u16::try_from(cell).ok().and_then(|c| spellings_in(line, c)) {
            return Some(LineCell::Spellings(forms));
        }
        if let Some((forms, table, stem)) = self.stem_built(line, cell) {
            let mut forms = forms.into_iter();
            let first = forms.next()?;
            return Some(LineCell::Built {
                first,
                also: forms.collect(),
                stem: Some((table, stem)),
            });
        }
        let have = |c: usize| self.have(line, c);
        let first = self.told_from_listed(&have, cell, self.relations.len())?;
        Some(LineCell::Built {
            first,
            also: Vec::new(),
            stem: None,
        })
    }

    /// The forms (letters, each with where its ending starts) of `cell` for
    /// a word whose irregular `line` lists the stem of the cell's slot,
    /// built with the stem's ending table; the table's name, and the stem.
    fn stem_built<'l>(&'l self, line: &'l str, cell: usize) -> Option<(Forms, &'l str, &'l str)> {
        let space = self.space();
        let (s, slot, position) = space.slot_of(cell)?;
        let (stem, name) = stem_in(line, &slot.name)?;
        let table = space.table(s, name)?;
        let forms = table.build(position, stem, self.laws.as_ref());
        (!forms.is_empty()).then_some((forms, table.name.as_ref(), stem))
    }

    /// Its stem slots and ending tables, as paradigms state slots with.
    pub fn space(&self) -> crate::Space<'_, 'a> {
        crate::Space {
            slots: &self.slots,
            tables: &self.tables,
        }
    }

    /// The letters of `cell` the word looked up as `key` builds on the stem
    /// it lists for the cell's slot, if it lists one (the usual form).
    pub fn stem_form(&self, key: &str, cell: usize) -> Option<String> {
        let line = self.irregular.line(key)?;
        let (forms, _, _) = self.stem_built(line, cell)?;
        forms.into_iter().next().map(|f| f.0)
    }

    /// The relation whose changes `relation` makes: its own, or, for one by
    /// analogy with no changes of its own, those of the relation it is by
    /// analogy with.
    pub fn changing<'r>(&'r self, relation: &'r Relation<'a>) -> &'r Relation<'a> {
        match relation.analogy {
            Some((a, b)) if a != b && relation.change.is_none() => self
                .relation(usize::from(b))
                .filter(|r| r.from.as_ref() == [a])
                .unwrap_or(relation),
            _ => relation,
        }
    }

    /// The relation that gives `cell`.
    pub fn relation(&self, cell: usize) -> Option<&Relation<'a>> {
        let at = self
            .relations
            .binary_search_by_key(&cell, |r| usize::from(r.cell))
            .ok()?;
        self.relations.get(at)
    }

    /// The letters of each cell's forms (the usual first) `lemma` (typed in
    /// full) would have if it took paradigm `paradigm`, accent aside; none
    /// where the paradigm doesn't fit it. For measuring how well paradigms
    /// build words apart from how well the grammar chooses one.
    pub fn built_as(&self, lemma: &str, paradigm: usize) -> Vec<Vec<String>> {
        let letters = self.orthography.read(lemma).letters;
        let key = self.orthography.key(&letters);
        let Some((p, stems)) = self
            .paradigms
            .get(paradigm)
            .and_then(|p| Some((p, p.stems(&self.orthography, &letters)?)))
        else {
            return vec![Vec::new(); self.cells];
        };
        let mut built = self.built(p);
        (0..self.cells)
            .map(|cell| {
                self.build_ref(&stems, &key, &[], cell, &mut built)
                    .first()
                    .map(|(forms, _)| forms.iter().map(|(f, _)| f.clone()).collect())
                    .unwrap_or_default()
            })
            .collect()
    }

    /// Resolve primary spelling (listed spelling or predicted mark restoration
    /// when `!full`), its probability, and alternative restorations.
    fn resolve_spelling(
        &self,
        letters: &str,
        key: &str,
        full: bool,
    ) -> (String, f32, Vec<(String, f32)>) {
        match (self.spelling(letters, key), &self.marks) {
            (Some(listed), _) => (listed.to_string(), 1.0, Vec::new()),
            (None, Some(marks)) if !full => {
                let ((primary, p), others) =
                    restorations(&self.orthography, marks, self.smoothing, letters, key);
                (primary, p, others)
            }
            (None, _) => (letters.to_string(), 1.0, Vec::new()),
        }
    }

    /// Whether `part` (a compound's first part, as written) reads as a word
    /// of this part of speech: listed, or a rule with evidence gives it a
    /// paradigm it fits.
    fn readable(&self, part: &str) -> bool {
        let word = self.orthography.read(part);
        let key = self.orthography.key(&word.letters);
        if self.lists(&key) {
            return true;
        }
        let (letters, _, _) = self.resolve_spelling(&word.letters, &key, true);
        let tag = crate::stress::tag(&self.orthography, &letters, word.stress);
        let readings = self.inflections(&letters, &key, &tag, &[], &[]);
        readings.iter().any(|i| i.reading.rule.is_some())
    }

    /// The paradigms `lemma` can follow, likeliest first, each with how
    /// sure and why, given what the caller knows.
    pub fn readings(&self, lemma: &str, known: &Known<'_>) -> Vec<Reading<'_, 'a, P>> {
        let word = self.orthography.read(lemma);
        let key = self.orthography.key(&word.letters);
        let (letters, _, _) = self.resolve_spelling(&word.letters, &key, known.full);
        let stress_tag = crate::stress::tag(&self.orthography, &letters, word.stress);
        let given = self.given_letters(known);
        let mut readings: Vec<Reading<'_, 'a, P>> = self
            .inflections(&letters, &key, &stress_tag, known.inherent, &given)
            .into_iter()
            .map(|i| i.reading)
            .collect();
        sharpen(
            readings.iter_mut().map(|r| &mut r.probability),
            self.sharpness,
        );
        readings
    }

    /// The dictionary's spelling of a word typed as `letters` without some
    /// of the marks it has (`fox` for `fōx`), if it lists one that agrees
    /// with the marks typed.
    pub fn spelling(&self, letters: &str, key: &str) -> Option<&str> {
        let at = self
            .spellings
            .binary_search_by(|(k, _)| k.as_ref().cmp(key))
            .ok()?;
        let listed = self.spellings.get(at).map(|(_, s)| s.as_ref())?;
        let agrees = listed.chars().count() == letters.chars().count()
            && letters
                .chars()
                .zip(listed.chars())
                .all(|(t, l)| t == l || self.orthography.fold(t) == t);
        agrees.then_some(listed)
    }

    /// Whether the grammar lists the word looked up as `key`: its forms, or
    /// its paradigm.
    pub fn lists(&self, key: &str) -> bool {
        self.irregular.has(key)
            || self
                .paradigm
                .listed(&format!("{WORD_END}{key}"))
                .next()
                .is_some()
    }

    /// The word a word the grammar doesn't list ends in (its head: a listed
    /// one whose compounds inflect as it, or one named, see [`Heads`]), the
    /// longest,
    /// behind at least [`FRONT_LETTERS`] letters: the letters before it and
    /// its letters (`letters` the word's, `key` how it is looked up). None
    /// for a word a prefix splits (see [`Prefixes`]): the prefix decides
    /// where its letters go.
    pub fn head<'w>(&self, key: &str, letters: &'w str) -> Option<(&'w str, &'w str)> {
        if self.lists(key) {
            return None;
        }
        self.head_unlisted(key, letters)
    }

    /// The head [`Grammar::head`] gives the word `key` once the grammar
    /// doesn't list it (the trainer asks before it stops listing a word).
    pub fn head_unlisted<'w>(&self, key: &str, letters: &'w str) -> Option<(&'w str, &'w str)> {
        if self.heads.is_empty()
            || self
                .prefixes
                .as_ref()
                .and_then(|p| p.split_for(&self.orthography, key, |rest| self.lists(rest)))
                .is_some_and(|(_, separable, inseparable)| separable + inseparable > 0.0)
        {
            return None;
        }
        let (at, _) =
            (key.char_indices().enumerate().skip(FRONT_LETTERS)).find(|(_, (b, _))| {
                key.get(*b..).is_some_and(|head| {
                    self.heads.names(head) || (self.heads.inflects(head) && self.lists(head))
                })
            })?;
        let (b, _) = letters.char_indices().nth(at)?;
        Some(letters.split_at(b))
    }

    /// The likeliest form of `cell` for `lemma`, or the lemma itself when
    /// [`Grammar::best_candidate`] returns `None`.
    pub fn best(&self, lemma: &str, cell: usize, known: &Known<'_>) -> String {
        self.best_candidate(lemma, cell, known)
            .map_or_else(|| lemma.to_string(), |c| c.form)
    }

    /// Fast path of [`Grammar::inflections`] for [`Grammar::analyze`]:
    /// empty `Known`, precomputed paradigm blends, deduplicated lemma-pattern
    /// fit checks, and stems materialized only for the top `limit` readings
    /// after sorting.
    pub(crate) fn inflections_for_analyze<'g, 'w>(
        &'g self,
        letters: &'w str,
        key: &str,
        blends: &[Vec<(usize, f64)>],
        lemma_group: &[usize],
        lemma_groups: usize,
        limit: usize,
    ) -> Vec<Inflection<'g, 'a, 'w, P>> {
        let group_ok: Vec<std::cell::Cell<Option<bool>>> = (0..lemma_groups)
            .map(|_| std::cell::Cell::new(None))
            .collect();
        // Reverse analysis starts from a surface form without a known lemma
        // stress, so `CueKind::Stress` abstains (`""`).
        self.select_inflections(
            letters,
            (key, ""),
            Some(blends),
            &[],
            Some(limit),
            |idx, p| {
                if let Some(slot) = lemma_group.get(idx).and_then(|&g| group_ok.get(g)) {
                    return slot.get().unwrap_or_else(|| {
                        let ok = if p.lemma.as_ref() == "~" {
                            !letters.is_empty()
                        } else {
                            p.stems(&self.orthography, letters).is_some()
                        };
                        slot.set(Some(ok));
                        ok
                    });
                }
                p.stems(&self.orthography, letters).is_some()
            },
        )
    }

    fn given_letters(&self, known: &Known<'_>) -> Vec<(usize, String)> {
        known
            .forms
            .iter()
            .map(|&(c, f)| (c, self.orthography.read(f).letters))
            .collect()
    }

    /// The paradigms the word `letters` (looked up as `key`) can follow,
    /// likeliest first, agreeing with the given forms. Other inherent
    /// feature values make a paradigm less likely (by [`OTHER_VALUES`]).
    fn inflections<'g, 'w>(
        &'g self,
        letters: &'w str,
        key: &str,
        stress: &str,
        inherent: &[(u8, u8)],
        given: &[(usize, String)],
    ) -> Vec<Inflection<'g, 'a, 'w, P>> {
        // A form the word's own line gives (listed, or built on a stem it
        // lists) agrees with any paradigm: German `geschehen` lists
        // `geschieh-`, which its paradigm alone doesn't build.
        let line = self.irregular.line(key);
        let lines = |cell: usize, form: &str| {
            line.is_some_and(|l| {
                let listed = u16::try_from(cell).ok().and_then(|c| listed_in(l, c));
                listed.is_some_and(|f| self.orthography.read(f).letters == form)
                    || self
                        .stem_built(l, cell)
                        .is_some_and(|(forms, ..)| forms.iter().any(|(f, _)| f == form))
            })
        };
        self.select_inflections(letters, (key, stress), None, inherent, None, |_, p| {
            let Some(stems) = p.stems(&self.orthography, letters) else {
                return false;
            };
            // One memo for the paradigm, every given form built through it.
            let mut built = self.built(p);
            given.iter().all(|(cell, form)| {
                lines(*cell, form)
                    || self
                        .build_ref(&stems, key, inherent, *cell, &mut built)
                        .iter()
                        .any(|(forms, _)| forms.iter().any(|(built, _)| built == form))
            })
        })
    }

    fn select_inflections<'g, 'w>(
        &'g self,
        letters: &'w str,
        key_stress: (&str, &str),
        blends: Option<&[Vec<(usize, f64)>]>,
        inherent: &[(u8, u8)],
        limit: Option<usize>,
        agrees: impl Fn(usize, &Paradigm<'a>) -> bool,
    ) -> Vec<Inflection<'g, 'a, 'w, P>> {
        self.select_inflections_with(key_stress, blends, inherent, limit, agrees, |_, p| {
            p.stems(&self.orthography, letters)
        })
    }

    fn select_inflections_with<'g, 'w>(
        &'g self,
        (key, stress): (&str, &str),
        blends: Option<&[Vec<(usize, f64)>]>,
        inherent: &[(u8, u8)],
        limit: Option<usize>,
        agrees: impl Fn(usize, &Paradigm<'a>) -> bool,
        stems_of: impl Fn(usize, &Paradigm<'a>) -> Option<Vec<&'w str>>,
    ) -> Vec<Inflection<'g, 'a, 'w, P>> {
        // Rules read the word from its end to its start (`#`).
        let mut end_key = String::with_capacity(1 + key.len());
        end_key.push(WORD_END);
        end_key.push_str(key);
        let listed: std::cell::OnceCell<Vec<P>> = std::cell::OnceCell::new();
        let min_spans: std::cell::RefCell<std::collections::BTreeMap<(&str, &str), Option<usize>>> =
            std::cell::RefCell::new(std::collections::BTreeMap::new());
        let fits = |p: P| {
            let idx = p.index();
            let Some(par) = self.paradigms.get(idx) else {
                return false;
            };
            if !agrees(idx, par) {
                return false;
            }
            let Some(group) = par.two_piece_tail_group() else {
                return true;
            };
            if listed
                .get_or_init(|| self.paradigm.listed(&end_key).collect())
                .contains(&p)
            {
                return true;
            }
            let Some(stems) = stems_of(idx, par) else {
                return false;
            };
            let Some(span) = par.two_piece_tail_span(&stems) else {
                return true;
            };
            if span == 0 {
                return true;
            }
            // The shortest of the group's, this paradigm's among them.
            let min = *min_spans.borrow_mut().entry(group).or_insert_with(|| {
                (self.paradigms.iter().enumerate())
                    .filter(|&(i, other)| {
                        other.two_piece_tail_group() == Some(group)
                            && P::from_index(i).is_some()
                            && agrees(i, other)
                    })
                    .filter_map(|(i, other)| other.two_piece_tail_span(&stems_of(i, other)?))
                    .min()
            });
            min == Some(span)
        };
        #[cfg(feature = "research")]
        let fits = |p: P| {
            let eligible = fits(p);
            trace!(Event::Eligibility {
                class: p.index(),
                eligible
            });
            eligible
        };
        let mut readings = self.paradigm.read_with_cues(
            &end_key,
            self.orthography.vowels,
            stress,
            self.smoothing,
            blends,
            fits,
        );
        if readings.is_empty() {
            // No rule knows a paradigm the word fits: every paradigm it does,
            // by how many words follow it.
            let fitting: Vec<(P, u32)> = self
                .paradigms
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let label = P::from_index(i)?;
                    fits(label).then_some((label, p.words.max(1)))
                })
                .collect();
            let total: f64 = fitting.iter().map(|&(_, n)| f64::from(n)).sum();
            readings = fitting
                .into_iter()
                .map(|(value, n)| Reading {
                    value,
                    #[allow(clippy::cast_possible_truncation)]
                    probability: (f64::from(n) / total) as f32,
                    status: Status::Unsettled,
                    rule: None,
                })
                .collect();
            readings.sort_by(|a, b| b.probability.total_cmp(&a.probability));
        }
        if !inherent.is_empty() {
            for r in &mut readings {
                if self
                    .paradigms
                    .get(r.value.index())
                    .is_some_and(|p| !p.has(inherent))
                {
                    r.probability *= OTHER_VALUES;
                }
            }
            readings.sort_by(|a, b| b.probability.total_cmp(&a.probability));
        }
        let out = readings.into_iter().filter_map(|reading| {
            let idx = reading.value.index();
            let paradigm = self.paradigms.get(idx)?;
            let stems = stems_of(idx, paradigm)?;
            Some(Inflection {
                reading,
                paradigm,
                stems,
            })
        });
        match limit {
            Some(n) => out.take(n).collect(),
            None => out.collect(),
        }
    }

    /// The accent classes of the word `word` read as `inf`, by how likely:
    /// those whose pattern puts the lemma's accent where the caller wrote it.
    pub(crate) fn accent_classes(
        &self,
        word: &Written,
        inf: &Inflection<'_, 'a, '_, P>,
        cells: &[usize],
    ) -> Vec<AccentReading> {
        self.classes_for(word, inf, cells, cells.len() > self.cells / 4)
    }

    fn classes_for(
        &self,
        word: &Written,
        inf: &Inflection<'_, 'a, '_, P>,
        cells: &[usize],
        full: bool,
    ) -> Vec<AccentReading> {
        let Some(accent) = &self.accent else {
            return Vec::new();
        };
        let letters = word.letters.as_str();
        let o = &self.orthography;
        // Where the lemma's own ending starts: an accent the caller wrote
        // says which patterns the word can follow.
        let lemma_ending = pattern::ending_start(&inf.paradigm.lemma, &inf.stems);
        let lemma_finals = self
            .lemma_cell
            .map(|c| accent.finals(inf.reading.value.index(), c))
            .unwrap_or_default();
        let given = word.stress;
        let given_at = given.map(|g| stress::position(o, letters, g));
        let same_stress = |placed: Option<crate::Stress>, g: crate::Stress| {
            placed.is_some_and(|p| {
                p.kind == g.kind && stress::position(o, letters, p) == given_at.unwrap_or(0)
            })
        };
        let fits = |a: A| {
            accent.class_of(a).is_some_and(|class| {
                let place = self.lemma_cell.and_then(|c| accent.place(class.pattern, c));
                let (Some(g), Some(place)) = (given, place) else {
                    return true;
                };
                let at = given_at.unwrap_or(0);
                same_stress(
                    stress::place(o, letters, lemma_ending, lemma_finals, place, at),
                    g,
                )
            })
        };
        let mut classes = accent.class.read(&o.key(letters), self.smoothing, fits);
        let positions = stress::positions(o, letters);
        let stored_of = |class: &crate::stress::StressClass<'_>| {
            class
                .vowel
                .and_then(|v| positions.checked_sub(1)?.checked_sub(usize::from(v)))
        };
        let stem_matches = |class: &crate::stress::StressClass<'_>, g: crate::Stress| {
            stored_of(class).is_some_and(|s| {
                same_stress(
                    stress::place(o, letters, lemma_ending, lemma_finals, Place::Stem, s),
                    g,
                )
            })
        };
        // A stress homograph's listed classes (`о́рган`, `орга́н`): those whose
        // stored stem vowel projects to the accent written, if some do.
        if let Some(g) = given
            && classes.len() > 1
            && classes.iter().all(|r| r.status == Status::Listed)
        {
            let written = |r: &Reading<'_, '_, A>| {
                accent.class_of(r.value).is_some_and(|class| {
                    let place = self.lemma_cell.and_then(|c| accent.place(class.pattern, c));
                    place != Some(Place::Stem) || class.vowel.is_none() || stem_matches(class, g)
                })
            };
            let n = classes.iter().filter(|r| written(r)).count();
            if n > 0 && n < classes.len() {
                classes.retain(|r| written(r));
                let total: f32 = classes.iter().map(|r| r.probability).sum();
                if total > 0.0 {
                    for r in &mut classes {
                        r.probability /= total;
                    }
                }
            }
        }
        classes.truncate(KEEP * KEEP);
        classes
            .into_iter()
            .filter_map(|r| {
                let class = accent.class_of(r.value)?;
                // Each cell's place: all at once for a table, else the
                // cells asked for and the lemma's.
                let places = if full {
                    accent.places(class.pattern)
                } else {
                    let mut places = vec![None; self.cells];
                    for &c in cells.iter().chain(&self.lemma_cell) {
                        if let Some(slot) = places.get_mut(c) {
                            *slot = accent.place(class.pattern, c);
                        }
                    }
                    places
                };
                let on_stem = self
                    .lemma_cell
                    .and_then(|c| places.get(c).copied().flatten())
                    == Some(Place::Stem);
                // The stem's accented syllable: the class's stored one when a
                // listed class projects to the written accent (preserving
                // antepenult stress pulled rightward by a long final), else
                // the one written when the lemma's accent is on its stem.
                let stored = stored_of(class);
                let stem = match (given, given_at) {
                    (Some(g), Some(at)) if on_stem => {
                        if r.status == Status::Listed && stem_matches(class, g) {
                            stored
                        } else {
                            Some(at)
                        }
                    }
                    _ => stored,
                };
                Some(AccentReading {
                    probability: r.probability,
                    places,
                    stem_position: stem.unwrap_or(0),
                })
            })
            .collect()
    }

    /// Where the form `form` of `cell` (its ending starting at byte
    /// `ending`) is stressed in a paradigm's accent `classes`, with
    /// probabilities. One unstressed reading when the language writes no
    /// stress.
    pub(crate) fn stresses(
        &self,
        paradigm: P,
        classes: &[AccentReading],
        cell: usize,
        form: &str,
        ending: usize,
    ) -> Cow<'static, [StressReading]> {
        let Some(accent) = &self.accent else {
            return Cow::Borrowed(UNSTRESSED);
        };
        let finals = accent.finals(paradigm.index(), cell);
        let mut out: Vec<(Option<crate::Stress>, f32)> = Vec::new();
        for AccentReading {
            probability: p,
            places,
            stem_position: stem,
        } in classes
        {
            let Some(place) = places.get(cell).copied().flatten() else {
                continue;
            };
            let s = stress::place(&self.orthography, form, ending, finals, place, *stem);
            match out.iter_mut().find(|e| e.0 == s) {
                Some(e) => e.1 += p,
                None => out.push((s, *p)),
            }
        }
        // A cell none of the word's classes places: where most words have
        // it, else as far back as the law allows. A form that needs an accent
        // never goes without one (Greek `ὀστοῦν`, not `ὀστουν`).
        if out.is_empty() {
            let place = accent.usual(cell).unwrap_or(crate::Place::Recessive);
            let stem = classes.first().map_or(0, |c| c.stem_position);
            let s = stress::place(&self.orthography, form, ending, finals, place, stem);
            out.push((s, 1.0));
        }
        Cow::Owned(out)
    }
}

/// The spelling of a word typed as `letters` (looked up as `key`) whose
/// unmarked letters `marks` marks as it says (see [`Grammar::marks`]), and how
/// likely it is.
pub fn restore(
    orthography: &Orthography<'_>,
    marks: &Marks<'_>,
    smoothing: f32,
    letters: &str,
    key: &str,
) -> (String, f32) {
    restorations(orthography, marks, smoothing, letters, key).0
}

/// Like [`restore`], using only `marks.rules` without anchoring the word's
/// beginning with [`WORD_END`]: contexts reaching before the start of `key`
/// are skipped, as when `key` appears behind a prefix.
pub fn restore_without_start(
    orthography: &Orthography<'_>,
    marks: &Marks<'_>,
    smoothing: f32,
    letters: &str,
    key: &str,
) -> (String, f32) {
    restorations_inner(orthography, marks, smoothing, letters, key, false).0
}

/// How likely another spelling must be, against the likeliest, to be read
/// too (lower than a tenth: Latin top-3 +1 to +1.2 points).
const SECOND_SPELLING: f32 = 0.03;

/// Spellings kept while reading a word's letters, and read at most (the
/// likeliest and two more).
const SPELLINGS: usize = 3;

/// The likeliest spelling (see [`restore`]), and the next likeliest ones,
/// each at least [`SECOND_SPELLING`] as likely: the [`SPELLINGS`] likeliest
/// over every letter's marks at once (a beam), so that a word unsure of two
/// letters is read with either written otherwise.
fn restorations(
    o: &Orthography<'_>,
    marks: &Marks<'_>,
    smoothing: f32,
    letters: &str,
    key: &str,
) -> ((String, f32), Vec<(String, f32)>) {
    restorations_inner(o, marks, smoothing, letters, key, true)
}

fn restorations_inner(
    o: &Orthography<'_>,
    marks: &Marks<'_>,
    smoothing: f32,
    letters: &str,
    key: &str,
    word_start: bool,
) -> ((String, f32), Vec<(String, f32)>) {
    let mut beam: Vec<(String, f32)> = vec![(String::with_capacity(letters.len()), 1.0)];
    let offset = usize::from(word_start);
    let ended: Vec<char> = word_start
        .then_some(WORD_END)
        .into_iter()
        .chain(key.chars())
        .chain([WORD_END])
        .collect();
    let paired = Marks::paired(o, letters);
    for (n, (k, c)) in key.chars().zip(letters.chars()).enumerate() {
        let mut readings: Vec<(char, f32)> = if c == k && o.folded.iter().any(|e| e.1 == c) {
            // The ways of writing this letter, the likeliest first.
            let mut told = marks.told(&ended, n + offset, smoothing);
            told.retain(|&(m, p)| p > 0.0 && o.fold(m) == c);
            // A bare letter whose length that leaves unstated counts for
            // less; not a diphthong's, which has no length of its own.
            if Marks::unstated(o, c) && paired.get(n) != Some(&true) {
                for t in told.iter_mut().filter(|t| t.0 == c) {
                    t.1 *= UNSTATED;
                }
            }
            told.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            let mass: f64 = told.iter().map(|t| t.1).sum();
            if mass > 0.0 {
                #[allow(clippy::cast_possible_truncation)]
                told.into_iter()
                    .map(|(m, p)| (m, (p / mass) as f32))
                    .collect()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };
        // Its root's letter first, the rules' others after.
        if word_start && let Some((_, v)) = marks.root(key, n).filter(|_| !readings.is_empty()) {
            let others: f32 = readings.iter().filter(|r| r.0 != v).map(|r| r.1).sum();
            readings.retain(|r| r.0 != v);
            for r in &mut readings {
                r.1 = if others > 0.0 {
                    r.1 * (1.0 - ROOT_TRUST) / others
                } else {
                    0.0
                };
            }
            let trust = if readings.is_empty() { 1.0 } else { ROOT_TRUST };
            readings.insert(0, (v, trust));
        }
        if readings.is_empty() {
            for (s, _) in &mut beam {
                s.push(c);
            }
            continue;
        }
        let mut next: Vec<(String, f32)> = beam
            .iter()
            .flat_map(|(s, p)| {
                readings.iter().map(move |r| {
                    let mut s = s.clone();
                    s.push(r.0);
                    (s, p * r.1)
                })
            })
            .collect();
        next.sort_by(|a, b| b.1.total_cmp(&a.1));
        next.truncate(SPELLINGS);
        beam = next;
    }
    let mut beam = beam.into_iter();
    let first = beam.next().unwrap_or_default();
    let others = beam
        .filter(|(_, p)| first.1 > 0.0 && p / first.1 >= SECOND_SPELLING)
        .collect();
    (first, others)
}

/// A form the dictionary lists.
fn listed(form: String, probability: f32) -> Candidate<'static> {
    Candidate {
        form,
        also: Vec::new(),
        probability,
        score_kind: crate::ScoreKind::Ordinal,
        status: Status::Listed,
        paradigm: "",
        evidence: None,
        stem: None,
    }
}

/// Whether the first reading's forms `out` leave its first form as it is
/// and a form more likely than the rest of `out` and `others` (the most
/// the other readings could add) together could make any other form.
fn dominates(out: &[Candidate<'_>], others: f32) -> bool {
    let (sum, best) = (out.iter()).fold((0.0_f32, 0.0_f32), |(s, b), c| {
        (s + c.probability, b.max(c.probability))
    });
    // A first form of none would be dropped, unless another reading adds to it.
    out.first().is_some_and(|c| c.probability > 0.0)
        && best >= DOMINANCE_FLOOR
        && 2.0 * best > (sum + others) * (1.0 + DOMINANCE_MARGIN)
}

/// `candidate` added to `out`: to the one of the same form, if any.
fn add<'g>(out: &mut Vec<Candidate<'g>>, candidate: Candidate<'g>) {
    match out.iter_mut().find(|c| c.form == candidate.form) {
        Some(c) => {
            trace!(Event::Merge {
                form: c.form.clone(),
                incumbent: c.probability,
                added: candidate.probability
            });
            c.probability += candidate.probability;
        }
        None => out.push(candidate),
    }
}

/// The likeliest few candidates of each list.
fn top(mut lists: Vec<Vec<Candidate<'_>>>) -> Vec<Vec<Candidate<'_>>> {
    for list in &mut lists {
        list.sort_by(|a, b| b.probability.total_cmp(&a.probability));
        observe!("prune competing readings {} -> {}", list.len(), KEEP - 1);
        #[cfg(feature = "research")]
        if research::active() {
            for candidate in list.iter().skip(KEEP - 1) {
                trace!(Event::Pruned {
                    candidate: candidate.into()
                });
            }
        }
        list.truncate(KEEP - 1);
    }
    lists
}

/// How much of its probability an answer of each status keeps, fitted on
/// held-out words: the rest is "none of these" (a cell's answers may sum to
/// less than one, where answers of that kind are often wrong). A listed form
/// keeps all of it. Each share is from 0 to 1 (see [`Trust::new`]).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Trust {
    regular: f32,
    unsettled: f32,
    unattested: f32,
}

impl Trust {
    /// Every answer keeps all its probability.
    pub const FULL: Trust = Trust {
        regular: 1.0,
        unsettled: 1.0,
        unattested: 1.0,
    };

    /// The shares answers of each status keep; [`Invalid::Trust`] where one
    /// isn't from 0 to 1.
    ///
    /// ```
    /// const TRUST: flexion::Trust = flexion::valid!(flexion::Trust::new(0.9, 0.5, 1.0));
    /// assert_eq!(TRUST.of(flexion::Status::Regular), 0.9);
    /// assert!(flexion::Trust::new(1.5, 1.0, 1.0).is_err());
    /// ```
    pub const fn new(regular: f32, unsettled: f32, unattested: f32) -> Result<Self, Invalid> {
        const fn share(x: f32) -> bool {
            x >= 0.0 && x <= 1.0
        }
        if share(regular) && share(unsettled) && share(unattested) {
            Ok(Trust {
                regular,
                unsettled,
                unattested,
            })
        } else {
            Err(Invalid::Trust)
        }
    }

    /// What an answer of `status` keeps.
    pub fn of(&self, status: Status) -> f32 {
        match status {
            Status::Listed => 1.0,
            Status::Regular => self.regular,
            Status::Unsettled => self.unsettled,
            Status::Unattested => self.unattested,
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Trust {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Fields {
            regular: f32,
            unsettled: f32,
            unattested: f32,
        }
        let f = Fields::deserialize(d)?;
        Trust::new(f.regular, f.unsettled, f.unattested).map_err(serde::de::Error::custom)
    }
}

/// The power candidates' probabilities are raised to (see
/// [`Grammar::sharpness`]): finite and above zero (see [`Sharpness::new`]).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
pub struct Sharpness(f32);

impl Sharpness {
    /// Probabilities kept as they are.
    pub const ONE: Sharpness = Sharpness(1.0);

    /// The power `power`; [`Invalid::Sharpness`] where it isn't finite and
    /// above zero.
    ///
    /// ```
    /// const SHARP: flexion::Sharpness = flexion::valid!(flexion::Sharpness::new(0.75));
    /// assert_eq!(SHARP.get(), 0.75);
    /// assert!(flexion::Sharpness::new(f32::NAN).is_err());
    /// ```
    pub const fn new(power: f32) -> Result<Self, Invalid> {
        if power.is_finite() && power > 0.0 {
            Ok(Sharpness(power))
        } else {
            Err(Invalid::Sharpness)
        }
    }

    /// The power.
    pub const fn get(self) -> f32 {
        self.0
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Sharpness {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Sharpness::new(f32::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// A value a grammar can't hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    /// A [`Trust`] share outside 0 to 1.
    Trust,
    /// A [`Sharpness`] that isn't finite and above zero.
    Sharpness,
    /// [`PrefixCounts`] more of whose words separate the prefix or keep it
    /// in front than there are.
    Prefix,
    /// [`Marks`] whose rules or roots aren't sorted, each once.
    Marks,
}

impl Invalid {
    /// What is wrong, in words.
    pub const fn message(self) -> &'static str {
        match self {
            Invalid::Trust => "a trust share outside 0 to 1",
            Invalid::Sharpness => "a sharpness that isn't finite and above zero",
            Invalid::Prefix => "a prefix's separable and inseparable words outnumber its words",
            Invalid::Marks => "marks rules or roots that aren't sorted, each once",
        }
    }
}

impl std::fmt::Display for Invalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for Invalid {}

/// Raise probabilities to `power` and make them sum to what they summed to
/// before. The probabilities are `f32`s, so by rounding a list may sum to
/// more than one, at most 4 `f32` ulps, and so may one of them.
pub fn sharpen<'p>(probabilities: impl Iterator<Item = &'p mut f32>, power: Sharpness) {
    let power = power.get();
    if (power - 1.0).abs() < f32::EPSILON {
        return;
    }
    let mut all: Vec<&mut f32> = probabilities.collect();
    let before: f32 = all.iter().map(|p| **p).sum();
    for p in &mut all {
        **p = p.powf(power);
    }
    let after: f32 = all.iter().map(|p| **p).sum();
    if after > 0.0 {
        for p in &mut all {
            **p *= before / after;
        }
    }
}

/// A grammar of `cells` cells with nothing in it, for tests to fill in.
#[cfg(any(test, feature = "research"))]
impl<P: Label, A: Label, F: Label> Grammar<'_, P, A, F> {
    pub(crate) fn bare(cells: usize) -> Self {
        Grammar {
            orthography: Orthography::default(),
            cells,
            lemma_cell: Some(0),
            capitalized: false,
            paradigms: Cow::Borrowed(&[]),
            paradigm: Choice {
                side: crate::choice::Side::End,
                rules: Cow::Borrowed(&[]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            relations: Cow::Borrowed(&[]),
            feature: None,
            prefixes: None,
            heads: Heads::default(),
            compound: None,
            kept: Cow::Borrowed(&[]),
            accent: None,
            laws: None,
            spellings: Cow::Borrowed(&[]),
            marks: None,
            slots: Cow::Borrowed(&[]),
            tables: Cow::Borrowed(&[]),
            irregular: Irregular::default(),
            smoothing: 1.0,
            sharpness: Sharpness::ONE,
            trust: Trust::FULL,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::Side;
    use crate::stress::{AccentPattern, Prosody, StressClass};

    #[test]
    fn listed_stem_homographs_project_through_prosody() {
        // Greek Law of Limitation: a long final `ω` pulls antepenult stem
        // stress (`vowel: 2`) onto the penult, matching a penult class
        // (`vowel: 1`) on the lemma `αβάβω`, while a short-final cell
        // (`-ος`) keeps the two distinct (`άβαβος` vs `αβάβος`).
        let o = Orthography {
            case: Some(&[]),
            vowels: "αεηιουω",
            stress_marks: "\u{301}",
            stressed: &[('ά', 'α', 0)],
            implicit: "",
            dropped: "",
            mark_monosyllables: true,
            folded: &[],
            prosody: Some(Prosody {
                diphthongs: &[],
                hiatus: "",
                long: "ηω",
                short_finals: &[],
                short_endings: &[],
                acute: 0,
                circumflex: 0,
            }),
            initial: "",
        };
        let p = Paradigm {
            name: Cow::Borrowed("p"),
            words: 10,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~ω"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~ω\t~ος\t"),
            inherent: Cow::Borrowed(&[]),
        };
        let accent = Accent {
            patterns: Cow::Borrowed(&[AccentPattern {
                name: Cow::Borrowed("stem"),
                words: 10,
                parent: None,
                places: Cow::Borrowed("Stem\tStem\t"),
            }]),
            classes: Cow::Borrowed(&[
                StressClass {
                    name: Cow::Borrowed("ante"),
                    pattern: 0,
                    vowel: Some(2),
                    words: 5,
                },
                StressClass {
                    name: Cow::Borrowed("pen"),
                    pattern: 0,
                    vowel: Some(1),
                    words: 5,
                },
            ]),
            class: Choice {
                side: Side::End,
                rules: Cow::Borrowed(&[]),
                exceptions: Cow::Borrowed(&[
                    (Cow::Borrowed("αβαβω"), 0u8),
                    (Cow::Borrowed("αβαβω"), 1u8),
                ]),
                cues: Cow::Borrowed(&[]),
            },
            circumflex: Cow::Borrowed(&[]),
            long_finals: Cow::Borrowed(&[]),
        };
        let mut g: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: o,
            paradigms: Cow::Owned(vec![p]),
            paradigm: Choice {
                side: Side::End,
                rules: Cow::Borrowed(&[]),
                exceptions: Cow::Borrowed(&[(Cow::Borrowed("#αβαβω"), 0u8)]),
                cues: Cow::Borrowed(&[]),
            },
            accent: Some(accent),
            ..Grammar::bare(2)
        };
        let forms: Vec<(String, f32)> = g
            .candidates("αβα\u{301}βω", 1, &Known::default())
            .into_iter()
            .map(|c| (c.form, c.probability))
            .collect();
        let has = |w: &str| {
            forms
                .iter()
                .any(|(f, p)| o.read(f) == o.read(w) && (*p - 0.5).abs() < 1e-4)
        };
        assert!(has("α\u{301}βαβος") && has("αβα\u{301}βος"), "{forms:?}");

        g.cells = 12; // A single cell is below the full accent threshold.
        g.heads.least = Some(4);
        g.irregular = Irregular::new(&[("αβαβω".into(), 5, "αβαβο|αβαβω".into())], &[]);
        g.prefixes = Some(Prefixes {
            prefixes: Cow::Owned(vec![Prefix {
                letters: Cow::Borrowed("προ"),
                counts: PrefixCounts::new(1, 1, 3).unwrap(),
            }]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[Placement::Before, Placement::After]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&[]),
        });
        g.compound = Some(Choice {
            side: Side::Start,
            rules: Cow::Borrowed(&[crate::choice::Rule {
                ending: Cow::Borrowed(""),
                counts: Cow::Borrowed(&[(Compound::Each, 1), (Compound::First, 1)]),
                regular: true,
            }]),
            exceptions: Cow::Borrowed(&[]),
            cues: Cow::Borrowed(&[]),
        });
        for (typed, given, joiner) in [
            ("αβάβω", "αβαβο", None),
            ("κατααβάβω", "κατααβαβο", None),
            ("προαβαβω", "προαβαβο", None),
            ("αβαβω αβαβω", "αβαβο αβαβω", Some(' ')),
            ("αβαβω-αβαβω", "αβαβο-αβαβω", Some('-')),
        ] {
            if joiner.is_some() {
                // A listed right-hand head would bypass compound generation.
                g.heads = Heads::default();
            }
            for full in [true, false] {
                let known = Known {
                    forms: &[(5, given)],
                    full,
                    ..Known::default()
                };
                let table = g.table(typed, &known);
                assert!(!table[1].is_empty(), "{typed}");
                if let Some(joiner) = joiner {
                    let inflected = |part: &str| o.read(part).letters == "αβαβος";
                    assert!(
                        table[1].iter().any(|c| c
                            .form
                            .split_once(joiner)
                            .is_some_and(|(a, b)| inflected(a) && inflected(b))),
                        "{typed}: {:?}",
                        table[1]
                    );
                }
                let cells: &[usize] = if full { &[1] } else { &[5, 1, 1, usize::MAX] };
                let want: Vec<_> = cells
                    .iter()
                    .map(|&c| table.get(c).cloned().unwrap_or_default())
                    .collect();
                assert_eq!(g.table_cells(typed, cells, &known), want);
            }
        }
    }

    #[test]
    fn a_derived_cell_reads_the_supplied_principal_part() {
        // The regular perfect of a verb in -ō ends in -āvī; ferō instead
        // has tulī. The second person's change is the same in both cases.
        const PERFECT: u16 = 1;
        const SECOND: u16 = 2;
        let mut g: Grammar<'_, u8, u8, u8> = Grammar::bare(3);
        g.paradigms = Cow::Owned(vec![Paradigm {
            name: "regular".into(),
            words: 1,
            lemma: "~ō".into(),
            parent: None,
            reads: None,
            affix: None,
            stems: "".into(),
            inherent: Cow::Borrowed(&[]),
            table: "~ō\t~āvī\t=".into(),
        }]);
        g.relations = Cow::Borrowed(&[
            crate::relation!(SECOND, [PERFECT], [("~ī", "~istī")], rules {
            "" => [0 10],
        } listed {}, true, None),
        ]);
        let known = Known {
            forms: &[(usize::from(PERFECT), "tulī")],
            ..Known::default()
        };
        assert_eq!(g.best("ferō", usize::from(SECOND), &known), "tulistī");
        let query = || g.table_cells("ferō", &[2, 1, 2], &known);
        let ordinary = query();
        let (traced, path) = crate::test_observation::capture(query);
        assert_eq!(traced, ordinary);
        assert!(path.contains("edge 2 <- 1"));
        assert!(path.contains("supplied change"));
        // With a direct pattern the very same edge must not be followed.
        g.paradigms.to_mut()[0].table = "~ō\t~āvī\t~x".into();
        let (_, direct) = crate::test_observation::capture(|| g.table("ferō", &known));
        assert!(direct.contains("direct cell 2"));
        assert!(!direct.contains("edge 2 <- 1"));
        g.paradigms.to_mut()[0].table = "~ō\t~āvī\t=".into();
        g.orthography.case = Some(&[]);
        let equivalent = Known {
            forms: &[(1, "tulī"), (1, "tuli\u{304}"), (1, "TULĪ")],
            ..known
        };
        assert_eq!(g.best("ferō", usize::from(SECOND), &equivalent), "tulistī");
        // An unlisted word needs no filtered copy of the caller's evidence.
        let clues = g.informative("ferō", &equivalent);
        assert!(matches!(clues, Cow::Borrowed(_)));
        assert_eq!(clues.as_ref(), equivalent.forms);
        // All three clues exclude the regular paradigm. The fallback must
        // still use the caller's normalized source for the derived cell.
        assert_eq!(g.table("ferō", &equivalent), g.table("ferō", &known));
        // A change normally sees only the first spelling. Merely listing
        // the supplied form as an alternate must not hide it from the rule.
        g.paradigms.to_mut()[0].table = "~ō\t~āvī|~uī\t=".into();
        let alternate = Known {
            forms: &[(1, "feruī")],
            ..known
        };
        assert_eq!(g.best("ferō", usize::from(SECOND), &alternate), "feruistī");
        g.paradigms.to_mut()[0].table = "~ō\t~āvī\t=".into();
        // If no change applies, the unchanged source is not a prediction
        // of the target. Keep the ordinary derivation instead.
        let incompatible = Known {
            forms: &[(usize::from(PERFECT), "tulum")],
            ..known
        };
        assert_eq!(
            g.best("ferō", usize::from(SECOND), &incompatible),
            "ferāvistī"
        );

        // A phrase passed down to a component is not that component’s
        // principal part. Do not attach the other words to its derived cell.
        let phrase = Known {
            forms: &[(usize::from(PERFECT), "portāvī\u{a0}tulī")],
            ..known
        };
        assert_eq!(g.best("ferō", usize::from(SECOND), &phrase), "ferāvistī");
        g.paradigm.exceptions = Cow::Borrowed(&[(Cow::Borrowed("#ferō"), 0)]);
        // Same listed grammar throughout. The regular observation is
        // redundant for selection but cannot be forgotten on later appends.
        let empty = Known::default();
        let redundant = Known {
            forms: &[(1, "ferāvī")],
            ..empty
        };
        let target = |k: &Known<'_>| g.table_cells("ferō", &[2], k);
        assert!(g.informative("ferō", &redundant).is_empty());
        let bare_list = target(&empty);
        let mut red_list = target(&redundant);
        assert!(
            bare_list
                .iter()
                .flatten()
                .all(|c| c.score_kind == crate::ScoreKind::Calibrated)
        );
        assert!(
            red_list
                .iter()
                .flatten()
                .all(|c| c.score_kind == crate::ScoreKind::Ordinal)
        );
        for c in red_list.iter_mut().flatten() {
            c.score_kind = crate::ScoreKind::Calibrated;
        }
        assert_eq!(bare_list, red_list);
        let conflicting = Known {
            forms: &[(1, "ferāvī"), (1, "tulī")],
            ..known
        };
        assert_eq!(
            g.informative("ferō", &known),
            g.informative("ferō", &conflicting)
        );
        assert_eq!(target(&known)[0][0].form, "tulistī");
        assert_eq!(target(&conflicting)[0][0].form, "ferāvistī");
        assert_eq!(target(&equivalent), target(&known));
        assert_eq!(
            g.best("ferō", usize::from(SECOND), &conflicting),
            "ferāvistī"
        );
        g.paradigms.to_mut()[0].table = "~ō\t~āvī\t~x".into();
        assert_eq!(
            g.table_cells("ferō", &[2], &known),
            g.table_cells("ferō", &[2], &conflicting)
        );
    }

    #[test]
    fn projection_preserves_a_cycle_gap_and_internal_sources() {
        let mut g: Grammar<'_, u8, u8, u8> = Grammar::bare(3);
        let relation = |cell, from| Relation {
            cell,
            from: Cow::Borrowed(from),
            changes: Cow::Borrowed(&[]),
            change: None,
            listed: false,
            analogy: None,
        };
        g.paradigms = Cow::Owned(vec![Paradigm {
            name: "p".into(),
            words: 1,
            lemma: "~".into(),
            parent: None,
            reads: None,
            affix: None,
            stems: "".into(),
            inherent: Cow::Borrowed(&[]),
            table: "=\t=\t=\t~s|~es".into(),
        }]);
        g.relations = Cow::Owned(vec![
            relation(0, &[1, 3]),
            relation(1, &[0]),
            relation(2, &[3]),
        ]);
        g.feature = Some((0, g.paradigm.clone()));
        let known = Known::default();
        let full = g.table("cat", &known);
        assert_eq!(full[0][0].form, "cats");
        assert!(full[1].is_empty());
        // Starting at 1 instead of 0 would find the form via 0 -> 3.
        assert_eq!(g.candidates("cat", 1, &known)[0].form, "cats");
        assert_eq!(g.best_candidate("cat", 1, &known).unwrap().form, "cats");
        assert_eq!(g.table_cells("cat", &[1], &known), [vec![]]);
        let erased: &dyn crate::Inflect = &g;
        assert_eq!(erased.table_cells("cat", &[1], &known), [vec![]]);
        assert_eq!(erased.table_cells_top1("cat", &[1], &known), [None]);
        assert_eq!(full[2][0].also, ["cates"]);
        assert_eq!(g.table_cells("cat", &[2], &known), [full[2].clone()]);
        // Checked methods validate against public `cells` (3), rejecting internal cell 3.
        assert_eq!(g.total_cells(), 4);
        assert_eq!(
            g.try_candidates("cat", 3, &known),
            Err(crate::OutOfRange { cell: 3, cells: 3 })
        );
        assert_eq!(
            g.try_table_cells_top1("cat", &[1, 3], &known),
            Err(crate::OutOfRange { cell: 3, cells: 3 })
        );
        assert_eq!(g.try_table_cells_top1("cat", &[1], &known), Ok(vec![None]));

        // A clue does not make a cycle productive in only one traversal.
        g.relations = Cow::Owned(vec![
            relation(0, &[1]),
            relation(1, &[2]),
            relation(2, &[0]),
        ]);
        let clue = Known {
            forms: &[(1, "dog")],
            ..known
        };
        assert!(g.table("cat", &clue)[2].is_empty());
        assert!(g.candidates("cat", 2, &clue).is_empty());
        assert!(g.best_candidate("cat", 2, &clue).is_none());
        assert_eq!(g.best("cat", 2, &clue), "cat");
        assert_eq!(g.try_candidates("cat", 2, &clue), Ok(vec![]));
        assert_eq!(g.try_best_candidate("cat", 2, &clue), Ok(None));
        assert_eq!(g.try_table_cells("cat", &[2], &clue), Ok(vec![vec![]]));
        assert_eq!(g.try_table_cells_top1("cat", &[2], &clue), Ok(vec![None]));
    }

    #[test]
    fn score_kind_and_display_suppress_percentages_under_non_empty_known() {
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            paradigms: Cow::Owned(vec![
                Paradigm {
                    name: "cat".into(),
                    words: 90,
                    lemma: "~".into(),
                    parent: None,
                    reads: None,
                    affix: None,
                    stems: "".into(),
                    inherent: Cow::Borrowed(&[(0, 0)]),
                    table: "~\t~a".into(),
                },
                Paradigm {
                    name: "hat".into(),
                    words: 10,
                    lemma: "~".into(),
                    parent: None,
                    reads: None,
                    affix: None,
                    stems: "".into(),
                    inherent: Cow::Borrowed(&[(0, 1)]),
                    table: "~\t~o".into(),
                },
            ]),
            paradigm: Choice {
                side: Side::End,
                rules: Cow::Owned(vec![crate::Rule {
                    ending: "".into(),
                    counts: Cow::Borrowed(&[(0u8, 90), (1u8, 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            slots: Cow::Owned(vec![Slot {
                name: "pl".into(),
                cells: Cow::Borrowed(&[1]),
            }]),
            tables: Cow::Owned(vec![EndingTable {
                name: "oxen".into(),
                words: 1,
                slot: 0,
                table: "~en\t".into(),
            }]),
            irregular: Irregular::new(
                &[("dog".into(), 1, "dogz".into())],
                &[("ox".into(), "pl".into(), "ox".into(), "oxen".into())],
            ),
            ..Grammar::bare(2)
        };
        let bare = Known::default();
        assert!(bare.is_empty());
        assert_eq!(bare.score_kind(), crate::ScoreKind::Calibrated);
        let bare_cat = g.best_candidate("cat", 1, &bare);
        assert!(bare_cat.as_ref().is_some_and(|c| {
            c.score_kind == crate::ScoreKind::Calibrated
                && c.calibrated_probability().is_some()
                && c.to_string().contains('%')
        }));

        let by_form = Known {
            forms: &[(1, "cata")],
            ..bare
        };
        let by_conflict = Known {
            forms: &[(1, "impossible")],
            ..bare
        };
        let by_inherent = Known {
            inherent: &[(0, 1)],
            ..bare
        };
        let by_full = Known { full: true, ..bare };

        for known in [&by_form, &by_conflict, &by_inherent, &by_full] {
            assert!(!known.is_empty());
            assert_eq!(known.score_kind(), crate::ScoreKind::Ordinal);
            for lemma in ["cat", "dog", "ox"] {
                let cands = g.candidates(lemma, 1, known);
                assert!(!cands.is_empty());
                for c in &cands {
                    assert_eq!(c.score_kind, crate::ScoreKind::Ordinal);
                    assert_eq!(c.calibrated_probability(), None);
                    let rendered = c.to_string();
                    assert!(!rendered.contains('%'), "unexpected % in {rendered}");
                    assert!(
                        rendered.contains("(ordinal, "),
                        "missing ordinal tag in {rendered}"
                    );
                }
                assert_eq!(g.best_candidate(lemma, 1, known), cands.first().cloned());
                assert_eq!(g.table(lemma, known).get(1), Some(&cands));
                assert_eq!(g.table_cells(lemma, &[1], known).first(), Some(&cands));
            }
        }
    }

    #[test]
    fn top1_gives_each_cell_s_first_form() {
        let paradigm = |table: &'static str| Paradigm {
            name: table.into(),
            words: 1,
            lemma: "~".into(),
            parent: None,
            reads: None,
            affix: None,
            stems: "".into(),
            inherent: Cow::Borrowed(&[]),
            table: table.into(),
        };
        let mut g: Grammar<'_, u8, u8, u8> = Grammar::bare(3);
        g.paradigms = Cow::Owned(vec![
            paradigm("~\t~a\t~b"),
            paradigm("~\t~a\t~c"),
            paradigm("~\t~d\t~c"),
        ]);
        // `dog` is listed two ways, `fox` one: heads of `hotdog`, `redfox`.
        g.paradigm.exceptions = Cow::Owned(vec![
            ("#dog".into(), 0),
            ("#dog".into(), 2),
            ("#fox".into(), 1),
        ]);
        g.heads.least = Some(3);
        g.prefixes = Some(Prefixes {
            prefixes: Cow::Owned(vec![Prefix {
                letters: Cow::Borrowed("pro"),
                counts: PrefixCounts::new(1, 1, 3).unwrap(),
            }]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[Placement::Before, Placement::After]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&[]),
        });
        g.compound = Some(Choice {
            side: Side::Start,
            rules: Cow::Owned(vec![crate::choice::Rule {
                ending: "".into(),
                counts: Cow::Owned(vec![(Compound::Each, 1), (Compound::First, 1)]),
                regular: true,
            }]),
            exceptions: Cow::Borrowed(&[]),
            cues: Cow::Borrowed(&[]),
        });
        let cells: [&[usize]; 5] = [&[1], &[2], &[1, 2], &[0, 1, 2], &[2, 1, 1, 7]];
        let full = Known {
            full: true,
            ..Known::default()
        };
        // Every weighing of the three readings, ties and near ties among them.
        for counts in (0..64_u32).map(|n| [n % 4, n / 4 % 4, n / 16]) {
            let counts = (0..3).zip(counts).collect();
            g.paradigm.rules = Cow::Owned(vec![crate::choice::Rule {
                ending: "".into(),
                counts: Cow::Owned(counts),
                regular: true,
            }]);
            for word in ["cat", "procat", "cat cat", "hotdog", "redfox"] {
                for (cells, known) in cells
                    .iter()
                    .flat_map(|c| [(c, Known::default()), (c, full)])
                {
                    let first = |l: Vec<Candidate<'_>>| l.into_iter().next().map(|c| c.form);
                    let want: Vec<_> = (g.table_cells(word, cells, &known).into_iter())
                        .map(first)
                        .collect();
                    let got = g.table_cells_top1(word, cells, &known);
                    assert_eq!(got, want, "{word} {cells:?} {:?}", g.paradigm.rules);
                }
            }
        }
        // A first reading of 4 in 5: its `catb` outweighs the rest's `catc`,
        // which is not built.
        let counts = Cow::Owned(vec![(0, 4), (1, 1)]);
        g.paradigm.rules.to_mut()[0].counts = counts;
        let known = Known::default();
        assert_eq!(g.table_cells("cat", &[2], &known)[0].len(), 2);
        assert_eq!(g.projected("cat", &[2], &known, true)[0].len(), 1);
        g.trust = Trust::new(0.5, 1.0, 1.0).unwrap();
        assert_eq!(g.projected("cat", &[2], &known, true)[0].len(), 2);
        // Nor where the word is spelled one way weighed below one.
        g.trust = Trust::FULL;
        g.orthography.folded = &[('ā', 'a')];
        g.marks = Some(Marks {
            rules: Choice {
                side: Side::Start,
                rules: Cow::Owned(vec![crate::choice::Rule {
                    ending: "|a".into(),
                    counts: Cow::Owned(vec![('a', 999), ('ā', 1)]),
                    regular: true,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[]),
        });
        assert_eq!(g.projected("cat", &[2], &known, true)[0].len(), 2);
        assert_eq!(
            g.table_cells_top1("cat", &[2], &known),
            [Some("catb".into())]
        );
    }

    /// Two paradigms `~` weighed 4 to 1, of these tables (and stems).
    fn four_to_one(
        cells: usize,
        tables: [(String, &'static str); 2],
    ) -> Grammar<'static, u8, u8, u8> {
        let mut g = Grammar::bare(cells);
        g.paradigms = Cow::Owned(
            tables
                .into_iter()
                .map(|(table, stems)| Paradigm {
                    name: table.clone().into(),
                    words: 1,
                    lemma: "~".into(),
                    parent: None,
                    reads: None,
                    affix: None,
                    stems: stems.into(),
                    inherent: Cow::Borrowed(&[]),
                    table: table.into(),
                })
                .collect(),
        );
        g.paradigm.rules = Cow::Owned(vec![crate::choice::Rule {
            ending: "".into(),
            counts: Cow::Owned(vec![(0, 4), (1, 1)]),
            regular: true,
        }]);
        g
    }

    #[test]
    fn top1_builds_every_reading_where_slots_are_unsorted() {
        // The second reading states cell 4 through a slot written `[4, 3]`,
        // which a cold lookup misses and a warm one finds.
        let mut g = four_to_one(
            5,
            [
                ("~\t~a\t~b\t~c\t=".into(), ""),
                ("~\t~a\t~b\t~d\t".into(), "~- like t"),
            ],
        );
        g.slots = Cow::Owned(vec![crate::Slot {
            name: "s".into(),
            cells: Cow::Owned(vec![4, 3]),
        }]);
        g.tables = Cow::Owned(vec![crate::EndingTable {
            name: "t".into(),
            words: 1,
            slot: 0,
            table: "~e\t".into(),
        }]);
        let known = Known::default();
        assert_eq!(g.table("cat", &known)[4][0].form, "cate");
        for cells in [&[4][..], &[0, 1, 2, 3, 4]] {
            let want: Vec<_> = (g.table_cells("cat", cells, &known).into_iter())
                .map(|l| l.into_iter().next().map(|c| c.form))
                .collect();
            assert_eq!(g.table_cells_top1("cat", cells, &known), want);
        }
    }

    #[test]
    fn top1_retries_in_full_a_long_chain_a_skipped_reading_builds_cold() {
        // The first reading builds every cell but the last itself, and the
        // last two ways alike: there the second reading, each cell from the
        // one before, is built from its start.
        let chain = |last: u16| {
            let ones = vec!["~a"; usize::from(last)].join("\t");
            let derived = vec!["="; usize::from(last)].join("\t");
            let mut g = four_to_one(
                usize::from(last) + 1,
                [(format!("{ones}\t="), ""), (format!("~\t{derived}"), "")],
            );
            let changes = || Cow::Owned(vec![("~".into(), "~x".into()), ("~".into(), "~y".into())]);
            g.relations = Cow::Owned(
                (1..=last)
                    .map(|cell| Relation {
                        cell,
                        from: Cow::Owned(vec![cell - 1]),
                        changes: if cell == last {
                            changes()
                        } else {
                            Cow::Borrowed(&[])
                        },
                        change: (cell == last).then(|| Choice {
                            side: Side::End,
                            rules: Cow::Owned(vec![crate::choice::Rule {
                                ending: "".into(),
                                counts: Cow::Owned(vec![(0, 1), (1, 1)]),
                                regular: true,
                            }]),
                            exceptions: Cow::Borrowed(&[]),
                            cues: Cow::Borrowed(&[]),
                        }),
                        listed: false,
                        analogy: None,
                    })
                    .collect(),
            );
            g
        };
        let known = Known::default();
        for (last, retried) in [
            (8, false),
            (u16::try_from(PROJECTION_BUILD_DEPTH + 10).unwrap(), true),
        ] {
            let g = chain(last);
            let all: Vec<usize> = (0..g.cells).collect();
            let lists = g.projected("cat", &all, &known, true);
            // Retried in full, the first cell has both readings' forms.
            assert_eq!(lists[0].len(), if retried { 2 } else { 1 }, "{last}");
            assert_eq!(lists[usize::from(last)].len(), 4, "{last}");
            let want: Vec<_> = (g.table("cat", &known).into_iter())
                .map(|l| l.into_iter().next().map(|c| c.form))
                .collect();
            assert_eq!(g.table_cells_top1("cat", &all, &known), want);
            assert_eq!(
                g.table_cells_top1("cat", &all[all.len() - 1..], &known),
                want[all.len() - 1..]
            );
        }
    }

    #[test]
    fn top1_builds_every_reading_of_a_form_too_unlikely_to_round_safely() {
        // Each cell `~x` from the one before at 9 in 10: the last cell's
        // likeliest form, below the floor, outweighs all else.
        let last: u16 = 140;
        let derived = vec!["="; usize::from(last)].join("\t");
        let mut g = four_to_one(
            usize::from(last) + 1,
            [
                (format!("~\t{derived}"), ""),
                (format!("~o\t{derived}"), ""),
            ],
        );
        g.paradigm.rules.to_mut()[0].counts = Cow::Owned(vec![(0, 1_000_000_000), (1, 1)]);
        let change = Choice {
            side: Side::End,
            rules: Cow::Owned(vec![crate::choice::Rule {
                ending: "".into(),
                counts: Cow::Owned(vec![(0, 9), (1, 1)]),
                regular: true,
            }]),
            exceptions: Cow::Borrowed(&[]),
            cues: Cow::Borrowed(&[]),
        };
        g.relations = Cow::Owned(
            (1..=last)
                .map(|cell| Relation {
                    cell,
                    from: Cow::Owned(vec![cell - 1]),
                    changes: Cow::Owned(vec![("~".into(), "~x".into()), ("~".into(), "~y".into())]),
                    change: Some(change.clone()),
                    listed: false,
                    analogy: None,
                })
                .collect(),
        );
        let known = Known::default();
        let last = [usize::from(last)];
        let best = g.table_cells("cat", &last, &known)[0][0].probability;
        assert!(best < DOMINANCE_FLOOR, "{best}");
        assert_eq!(g.projected("cat", &last, &known, true)[0].len(), 2 * KEEP);
    }

    #[test]
    fn a_first_form_of_none_is_not_dominated() {
        // The first reading gives `a` none and `b` most; the second could give
        // `a` some, which would keep it first unsorted. Without the first
        // form's check, `b` would dominate both times.
        let mut out = vec![listed("a".into(), 0.0), listed("b".into(), 0.9)];
        assert!(!dominates(&out, 0.1));
        out[0].probability = 0.01;
        assert!(dominates(&out, 0.1));
    }

    #[test]
    fn an_empty_projection_of_a_huge_table_is_empty() {
        let g: Grammar<'_, u8, u8, u8> = Grammar::bare(usize::MAX);
        let known = Known::default();
        assert!(g.table_cells("cat", &[], &known).is_empty());
        assert!(g.table_cells_top1("cat", &[], &known).is_empty());
    }

    #[test]
    fn projection_falls_back_for_a_long_cold_chain() {
        let last = u16::try_from(PROJECTION_BUILD_DEPTH + 10).unwrap();
        let mut g: Grammar<'_, u8, u8, u8> = Grammar::bare(usize::from(last) + 1);
        g.paradigms = Cow::Owned(vec![Paradigm {
            name: "p".into(),
            words: 1,
            lemma: "~".into(),
            parent: None,
            reads: None,
            affix: None,
            stems: "".into(),
            inherent: Cow::Borrowed(&[]),
            table: "~".into(),
        }]);
        g.relations = Cow::Owned(
            (1..=last)
                .map(|cell| Relation {
                    cell,
                    from: Cow::Owned(vec![cell - 1]),
                    changes: Cow::Borrowed(&[]),
                    change: None,
                    listed: false,
                    analogy: None,
                })
                .collect(),
        );
        let last = usize::from(last);
        let known = Known::default();
        let needs_full_table = std::cell::Cell::new(false);
        g.table_ordered("cat", &[last], &known, Some(&needs_full_table), false);
        assert!(needs_full_table.get());
        let full = g.table("cat", &known);
        assert_eq!(full[last][0].form, "cat");
        assert_eq!(g.table_cells("cat", &[last], &known), [full[last].clone()]);
    }

    #[test]
    fn a_word_no_paradigm_fits_is_guessed_but_its_lemma_cell_is_the_word() {
        // Adverbs in `-о` only (`ясно`, `яснее`): `так` fits no paradigm.
        let p = Paradigm {
            name: Cow::Borrowed("ясно"),
            words: 10,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~о"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~о\t~ее\t"),
            inherent: Cow::Borrowed(&[]),
        };
        let mut g: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography {
                case: Some(&[]),
                vowels: "аеиоуыя",
                ..Orthography::default()
            },
            paradigms: Cow::Borrowed(std::slice::from_ref(&p)),
            paradigm: Choice {
                side: Side::End,
                rules: Cow::Owned(vec![crate::choice::Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            ..Grammar::bare(2)
        };
        let first = |w: &str, cell: usize| {
            g.candidates(w, cell, &Known::default())
                .into_iter()
                .next()
                .map(|c| (c.form, c.status))
        };
        // The word no paradigm fits: its lemma cell gives it back, unsure;
        // its other cells are still guessed.
        assert_eq!(
            first("так", 0),
            Some(("так".to_string(), Status::Unsettled))
        );
        assert_eq!(first("так", 1).map(|c| c.0), Some("такее".to_string()));
        // A word that fits is as before.
        assert_eq!(first("ясно", 0).map(|c| c.0), Some("ясно".to_string()));
        assert_eq!(first("ясно", 1).map(|c| c.0), Some("яснее".to_string()));
        // Each part of a word written in parts likewise: `так так`, not
        // `так тако`.
        assert_eq!(
            first("так так", 0).map(|c| c.0),
            Some("так так".to_string())
        );
        // Cased as the grammar writes its words, like its other cells.
        g.capitalized = true;
        let first = |w: &str, cell: usize| {
            g.candidates(w, cell, &Known::default())
                .into_iter()
                .next()
                .map(|c| c.form)
        };
        assert_eq!(first("так", 0), Some("Так".to_string()));
        assert_eq!(first("так", 1), Some("Такее".to_string()));
    }

    #[test]
    fn fitless_matches_base_marks_and_prefers_single_stem_paradigm() {
        // Commonest paradigm has 2 stem pieces (`~a~ar`); a 1-piece `-ir`
        // paradigm is rarer.
        let p_two = Paradigm {
            name: Cow::Borrowed("hablar"),
            words: 100,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~a~ar"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~a~ar\t~a~arían\t"),
            inherent: Cow::Borrowed(&[]),
        };
        let p_one = Paradigm {
            name: Cow::Borrowed("vivir"),
            words: 10,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~ir"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~ir\t~irían\t"),
            inherent: Cow::Borrowed(&[]),
        };
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography {
                case: Some(&[]),
                vowels: "aeiouáéíóú",
                ..Orthography::default()
            },
            paradigms: Cow::Owned(vec![p_two, p_one]),
            paradigm: Choice {
                side: Side::End,
                rules: Cow::Owned(vec![crate::choice::Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 100), (1, 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            ..Grammar::bare(2)
        };
        let first = |w: &str, cell: usize| {
            g.candidates(w, cell, &Known::default())
                .into_iter()
                .next()
                .map(|c| c.form)
        };
        // `sonreír` preserves its exact lemma in cell 0 and matches `~ir` in
        // cell 1 when combining marks are ignored.
        assert_eq!(first("sonreír", 0), Some("sonreír".to_string()));
        assert_eq!(first("sonreír", 1), Some("sonreirían".to_string()));
        // A word matching no paradigm at all prefers the 1-piece paradigm over
        // the more common 2-piece paradigm (never duplicating the stem).
        assert_eq!(first("zzz", 0), Some("zzz".to_string()));
        assert_eq!(first("zzz", 1), Some("zzzirían".to_string()));
        // Distinct Hangul syllables sharing an initial jamo (`가` vs `고`) must
        // not match as combining-mark variants.
        let p_hangul = Paradigm {
            name: Cow::Borrowed("p"),
            words: 10,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~가"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~가\t~다\t"),
            inherent: Cow::Borrowed(&[]),
        };
        let gh: Grammar<'_, u8, u8, u8> = Grammar {
            paradigms: Cow::Owned(vec![p_hangul]),
            paradigm: Choice {
                side: Side::End,
                rules: Cow::Owned(vec![crate::choice::Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            ..Grammar::bare(2)
        };
        // `하고` ends in `고`, not `가`: falls back to fitless (`하고다`), not
        // stripping `고` as if it were `가` (`하다`).
        assert_eq!(
            gh.candidates("하고", 1, &Known::default())[0].form,
            "하고다"
        );
        // Empty rule read + two relaxed fits + known inherent feature favoring
        // the rarer paradigm: both survive and rank identically to
        // `select_inflections`.
        let p_common = Paradigm {
            name: Cow::Borrowed("common"),
            words: 100,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~ir"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~ir\t~ir_a\t"),
            inherent: Cow::Borrowed(&[(0, 0)]),
        };
        let p_rare = Paradigm {
            name: Cow::Borrowed("rare"),
            words: 10,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~ir"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~ir\t~ir_b\t"),
            inherent: Cow::Borrowed(&[(0, 1)]),
        };
        let gi: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography {
                case: Some(&[]),
                vowels: "aeiouáéíóú",
                ..Orthography::default()
            },
            paradigms: Cow::Owned(vec![p_common, p_rare]),
            paradigm: Choice {
                side: Side::End,
                rules: Cow::Borrowed(&[]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            ..Grammar::bare(2)
        };
        let known_rare = Known {
            inherent: &[(0, 1)],
            ..Known::default()
        };
        let cands = gi.candidates("sonreír", 1, &known_rare);
        assert_eq!(cands.len(), 2);
        assert_eq!(cands[0].form, "sonreir_b");
    }

    #[test]
    fn unfolded_uppercase_lemma_keeps_lowercase_suffix() {
        let p = Paradigm {
            name: Cow::Borrowed("reg"),
            words: 100,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~\t~ed\t"),
            inherent: Cow::Borrowed(&[]),
        };
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography {
                case: None,
                vowels: "aeiouAEIOU",
                ..Orthography::default()
            },
            capitalized: false,
            paradigms: Cow::Owned(vec![p]),
            paradigm: Choice {
                side: Side::End,
                rules: Cow::Borrowed(&[]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            ..Grammar::bare(2)
        };
        assert_eq!(g.candidates("RV", 1, &Known::default())[0].form, "RVed");
        // Compound head joining also preserves the head's uppercase letters
        // when `case: None, capitalized: false`.
        let g_head: Grammar<'_, u8, u8, u8> = Grammar {
            heads: crate::Heads {
                words: Cow::Borrowed(&[Cow::Borrowed("RV")]),
                least: Some(1),
                not: Cow::Borrowed(&[]),
            },
            ..g
        };
        assert_eq!(
            g_head.candidates("ABCRV", 1, &Known::default())[0].form,
            "ABCRVed"
        );
    }

    #[test]
    fn stress_cue_guides_readings_and_candidates_and_aligns_with_mark_restoration() {
        let prosody = crate::Prosody {
            diphthongs: &["αι", "ει", "οι", "υι", "αυ", "ευ", "ου", "ηυ"],
            hiatus: "ϊϋ",
            long: "ηω",
            short_finals: &["αι", "οι"],
            short_endings: &[],
            acute: 0,
            circumflex: 1,
        };
        let orthography = Orthography {
            case: Some(&[]),
            vowels: "αεηιουωϊϋ",
            stress_marks: "\u{301}\u{342}",
            stressed: &[('ά', 'α', 0), ('ό', 'ο', 0)],
            folded: &[('ϊ', 'ι'), ('ϋ', 'υ')],
            prosody: Some(prosody),
            ..Orthography::default()
        };
        // Two paradigms sharing `~ος`: p0 (ultima-stressed, fem `-η`) and
        // p1 (antepenult-stressed, fem `-ος`).
        let p0 = Paradigm {
            name: Cow::Borrowed("p0"),
            words: 50,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~ος"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~ος\t~η\t"),
            inherent: Cow::Borrowed(&[]),
        };
        let p1 = Paradigm {
            name: Cow::Borrowed("p1"),
            words: 30,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed("~ος"),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed("~ος\t~ος\t"),
            inherent: Cow::Borrowed(&[]),
        };
        let paradigm: Choice<'static, u8> = crate::choice! {
            rules {
                "" => [0 50, 1 30] regular,
                "ος" => [0 50, 1 30] regular,
            }
            listed {}
            cues {
                Stress 1.0 {
                    "" => [0 50, 1 30],
                    "0" => [0 48, 1 2],
                    "2" => [0 2, 1 48],
                },
            }
        };
        // Mark restoration predicts diaeresis `ϊ` on `ι` in `αϊ` (splitting a
        // diphthong after the stressed vowel, shifting `a1` -> `a2`).
        let marks = crate::Marks {
            rules: Choice {
                side: Side::Start,
                rules: Cow::Owned(vec![
                    crate::choice::Rule {
                        ending: "|ι".into(),
                        counts: Cow::Owned(vec![('ι', 10)]),
                        regular: true,
                    },
                    crate::choice::Rule {
                        ending: "α|ι".into(),
                        counts: Cow::Owned(vec![('ϊ', 20)]),
                        regular: true,
                    },
                ]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[]),
        };
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            orthography,
            paradigms: Cow::Owned(vec![p0, p1]),
            paradigm,
            marks: Some(marks),
            ..Grammar::bare(2)
        };
        let full = Known {
            full: true,
            ..Known::default()
        };
        // Accented antepenult picks p1 (`~ος`), oxytone picks p0 (`~η`),
        // unaccented falls back to the base prior p0 (`~η`).
        assert_eq!(g.readings("καλος", &full)[0].value, 0);
        assert_eq!(g.readings("καλός", &full)[0].value, 0);
        assert_eq!(g.readings("άκαλος", &full)[0].value, 1);
        assert_eq!(g.candidates("άκαλος", 1, &full)[0].form, "ακαλος");
        assert_eq!(g.candidates("καλός", 1, &full)[0].form, "καλη");
        // With predicted hiatus restoration (`full: false`), `βάιος` -> `βάϊος`
        // splits the diphthong `αι`, shifting stress from `a1` to `a2`;
        // `readings` and `candidates` agree on p0 under `full: true` and on p1
        // under `full: false`.
        let restored = Known::default();
        assert_eq!(g.readings("βάιος", &full)[0].value, 0);
        assert_eq!(g.candidates("βάιος", 1, &full)[0].form, "βαιη");
        assert_eq!(g.readings("βάιος", &restored)[0].value, 1);
        assert_eq!(g.candidates("βάιος", 1, &restored)[0].form, "βαϊος");
    }

    #[test]
    fn rightmost_two_piece_paradigm_wins_unless_listed_or_excluded_by_known_form() {
        let p_a = Paradigm {
            name: Cow::Borrowed("hablar"),
            words: 50,
            lemma: Cow::Borrowed("~a~ar"),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed("~a~ar\t~á~ame\t"),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        let p_e = Paradigm {
            name: Cow::Borrowed("besar"),
            words: 10,
            lemma: Cow::Borrowed("~e~ar"),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed("~e~ar\t~é~ame\t"),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        let paradigm = crate::choice! {
            rules {
                "ar" => [0 50, 1 10] regular,
            }
            listed {
                0 => ["#bamensar"],
            }
        };
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography::default(),
            paradigms: Cow::Owned(vec![p_a.clone(), p_e.clone()]),
            paradigm,
            ..Grammar::bare(2)
        };
        let k = Known::default();
        // Unseen `afrancesar`: `~e~ar` has closer stem vowel than `~a~ar` despite
        // lower prior count (10 vs 50), so `~e~ar` wins.
        assert_eq!(g.readings("afrancesar", &k)[0].value, 1);
        assert_eq!(g.candidates("afrancesar", 1, &k)[0].form, "afrancésame");
        // Unseen `repasar`: `~a~ar` has closer stem vowel than `~e~ar`, so `~a~ar` wins.
        assert_eq!(g.readings("repasar", &k)[0].value, 0);
        assert_eq!(g.candidates("repasar", 1, &k)[0].form, "repásame");
        // Explicitly listed exception (`bamensar`: `e` is closer than `a`, yet
        // listed under `~a~ar`) can still choose a leftward 2-piece paradigm.
        assert_eq!(g.readings("bamensar", &k)[0].value, 0);
        assert_eq!(g.candidates("bamensar", 1, &k)[0].form, "bámensame");
        // When a known form rules out `~e~ar`, `~a~ar` becomes eligible again.
        let with_form = Known {
            forms: &[(1, "afráncesame")],
            ..Known::default()
        };
        assert_eq!(g.readings("afrancesar", &with_form)[0].value, 0);
        let decomposed = Known {
            forms: &[(1, "afra\u{301}ncesame")],
            ..with_form
        };
        assert_eq!(g.readings("afrancesar", &decomposed)[0].value, 0);
        assert_eq!(
            g.candidates("afrancesar", 1, &decomposed),
            g.candidates("afrancesar", 1, &with_form)
        );

        // When rules do not match the word (empty-readings fallback), rightmost
        // span still selects `~e~ar` over higher-count `~a~ar`.
        let empty_rules: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography::default(),
            paradigms: Cow::Owned(vec![p_a.clone(), p_e.clone()]),
            paradigm: crate::choice! { rules {} listed {} },
            ..Grammar::bare(2)
        };
        assert_eq!(empty_rules.readings("afrancesar", &k)[0].value, 1);

        // An unrepresentable paradigm index (`u8` cannot represent 256) must
        // not suppress a representable paradigm at index 0.
        let mut filler = vec![p_a];
        for _ in 1..256 {
            filler.push(Paradigm {
                name: Cow::Borrowed("x"),
                words: 1,
                lemma: Cow::Borrowed("~zzz"),
                parent: None,
                inherent: Cow::Borrowed(&[]),
                table: Cow::Borrowed("~zzz\t~zzz\t"),
                stems: Cow::Borrowed(""),
                reads: None,
                affix: None,
            });
        }
        filler.push(p_e);
        let overflow: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography::default(),
            paradigms: Cow::Owned(filler),
            paradigm: crate::choice! { rules { "ar" => [0 50] regular, } listed {} },
            ..Grammar::bare(2)
        };
        assert_eq!(overflow.readings("afrancesar", &k)[0].value, 0);
    }

    #[test]
    fn compound_head_joining_strips_recursive_capital_and_honors_case_pairs() {
        // Default rule produces `~z`; listed heads follow `p_head` (`~s`),
        // so tests cannot pass unless head selection actually fires.
        let p_default = Paradigm {
            name: Cow::Borrowed("def"),
            words: 10,
            lemma: Cow::Borrowed("~"),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed("~\t~z\t"),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        let p_head = Paradigm {
            name: Cow::Borrowed("head"),
            words: 10,
            lemma: Cow::Borrowed("~"),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed("~\t~s\t"),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        // `case: None, capitalized: true`: forced capitalization applies once after
        // joining — including through inseparable prefixes (`sunreflower` -> `Sunreflowers`,
        // not `SunReFlowers`) and alternate spellings (`otherwise`), while preserving
        // ligatures (`Sunﬂowers`) and internal capitals (`SuniPhones`).
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography {
                case: None,
                vowels: "aeiouō",
                folded: &[('ō', 'o')],
                ..Orthography::default()
            },
            capitalized: true,
            paradigms: Cow::Owned(vec![p_default.clone(), p_head.clone()]),
            paradigm: crate::choice! {
                rules { "" => [0 10] regular, }
                listed { 1 => ["#flower", "#iPhone", "#reflower", "#ﬂower"] }
            },
            heads: Heads {
                words: Cow::Borrowed(&[
                    Cow::Borrowed("flower"),
                    Cow::Borrowed("iPhone"),
                    Cow::Borrowed("reflower"),
                    Cow::Borrowed("ﬂower"),
                ]),
                ..Heads::default()
            },
            prefixes: Some(Prefixes {
                prefixes: Cow::Owned(vec![Prefix {
                    letters: Cow::Borrowed("re"),
                    counts: PrefixCounts::new(0, 10, 10).unwrap(),
                }]),
                listed: Cow::Borrowed(&[]),
                placement: Cow::Borrowed(&[Placement::Before, Placement::Before]),
                drops: Cow::Borrowed(&[Cow::Borrowed(""), Cow::Borrowed("f")]),
                junctions: Cow::Borrowed(&[]),
            }),
            marks: Some(Marks {
                rules: crate::choice! {
                    starts { "l|o" => ['o' 20, 'ō' 10] }
                    listed {}
                },
                roots: Cow::Borrowed(&[]),
                prefixed: Cow::Borrowed(&[]),
                short: Cow::Borrowed(&[]),
                inner: Cow::Borrowed(&[]),
                prefixes: Cow::Borrowed(&[]),
            }),
            ..Grammar::bare(2)
        };
        assert_eq!(g.best("sunflower", 1, &Known::default()), "Sunflowers");
        assert_eq!(g.best("sunﬂower", 1, &Known::default()), "Sunﬂowers");
        assert_eq!(g.best("suniPhone", 1, &Known::default()), "SuniPhones");
        // Prefix `re` drops `f` on cell 1 (`Relowers` at top level, `Sunrelowers`
        // as a compound head), discriminating the kept-prefix path from direct `#reflower`.
        assert_eq!(g.best("reflower", 1, &Known::default()), "Relowers");
        assert_eq!(g.best("sunreflower", 1, &Known::default()), "Sunrelowers");
        let forms: Vec<String> = g
            .candidates("sunflower", 1, &Known::default())
            .into_iter()
            .map(|c| c.form)
            .collect();
        assert!(
            forms.iter().any(|f| f == "Sunflōwers") && forms.iter().all(|f| !f.contains("Fl")),
            "expected lowercase `flōwers` on otherwise path without internal capital: {forms:?}"
        );

        // A word read both behind a prefix and as a compound's parts shares one
        // probability between the readings, and a form two readings write is
        // one candidate.
        use crate::Compound::{Each, Last};
        let split: Grammar<'_, u8, u8, u8> = Grammar {
            capitalized: false,
            heads: Heads::default(),
            compound: Some(crate::choice! {
                rules { "-" => [Each 1, Last 1], }
                listed {}
            }),
            prefixes: Some(Prefixes {
                prefixes: Cow::Owned(vec![Prefix {
                    letters: Cow::Borrowed("re"),
                    counts: PrefixCounts::new(5, 5, 10).unwrap(),
                }]),
                listed: Cow::Borrowed(&[]),
                placement: Cow::Borrowed(&[Placement::Before, Placement::Before]),
                drops: Cow::Borrowed(&[]),
                junctions: Cow::Borrowed(&[]),
            }),
            ..g.clone()
        };
        let both = split.candidates("regoes-goes", 1, &Known::default());
        let total: f32 = both.iter().map(|c| c.probability).sum();
        assert!(
            (total - 1.0).abs() < 1e-4 && both.len() > 1,
            "one word, one probability: {both:?}"
        );
        let mut forms: Vec<&str> = both.iter().map(|c| c.form.as_str()).collect();
        forms.sort_unstable();
        forms.dedup();
        assert_eq!(forms.len(), both.len(), "a form is one candidate: {both:?}");
        // A word spelled two ways (`log`, `lōg`) and read behind a prefix or
        // in parts: each spelling's weight once, over all its readings.
        for word in ["relog", "log-goes", "relog-goes", "goes-log"] {
            let got = split.candidates(word, 1, &Known::default());
            let total: f32 = got.iter().map(|c| c.probability).sum();
            assert!((total - 1.0).abs() < 1e-5, "{word}: {total} {got:?}");
        }

        // Turkish `case: Some(&[('İ', 'i'), ('I', 'ı')])`: head joining
        // preserves `I`/`ı` and `İ`/`i` on both Title and Upper recasing.
        let tr: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography {
                case: Some(&[('İ', 'i'), ('I', 'ı')]),
                vowels: "aeıioöuü",
                ..Orthography::default()
            },
            paradigms: Cow::Owned(vec![p_default, p_head]),
            paradigm: crate::choice! {
                rules { "" => [0 10] regular, }
                listed { 1 => ["#ışık"] }
            },
            heads: Heads {
                words: Cow::Borrowed(&[Cow::Borrowed("ışık")]),
                ..Heads::default()
            },
            ..Grammar::bare(2)
        };
        assert_eq!(tr.best("Iğdırışık", 1, &Known::default()), "Iğdırışıks");
        assert_eq!(tr.best("İzmirışık", 1, &Known::default()), "İzmirışıks");
        assert_eq!(tr.best("IĞDIRIŞIK", 1, &Known::default()), "IĞDIRIŞIKS");
        assert_eq!(tr.best("İZMİRIŞIK", 1, &Known::default()), "İZMİRIŞIKS");
    }

    #[test]
    fn a_compound_s_first_part_no_rule_reads_is_kept_as_written() {
        use crate::Compound::Each;
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            paradigms: Cow::Owned(vec![Paradigm {
                name: Cow::Borrowed("lachen"),
                words: 10,
                lemma: Cow::Borrowed("~en"),
                parent: None,
                inherent: Cow::Borrowed(&[]),
                table: Cow::Borrowed("~en\t~e\t"),
                stems: Cow::Borrowed(""),
                reads: None,
                affix: None,
            }]),
            paradigm: crate::choice! {
                rules { "" => [0 10] regular, }
                listed {}
            },
            compound: Some(crate::choice! {
                rules { "-" => [Each 1], }
                listed {}
            }),
            prefixes: Some(Prefixes {
                prefixes: Cow::Owned(vec![Prefix {
                    letters: Cow::Borrowed("ab"),
                    counts: PrefixCounts::new(10, 0, 10).unwrap(),
                }]),
                listed: Cow::Borrowed(&[]),
                placement: Cow::Borrowed(&[Placement::Before, Placement::After]),
                drops: Cow::Borrowed(&[]),
                junctions: Cow::Borrowed(&[]),
            }),
            ..Grammar::bare(2)
        };
        let forms = |word| -> Vec<(String, f32)> {
            let got = g.candidates(word, 1, &Known::default());
            got.into_iter().map(|c| (c.form, c.probability)).collect()
        };
        // `ab` fits no paradigm: not `abe-lache`; nor, written apart, is it
        // a prefix (`-lache ab`).
        assert_eq!(forms("ab-lachen"), [("ab-lache".to_string(), 1.0)]);
        assert_eq!(g.best("ablachen", 1, &Known::default()), "lache ab");
        // `sehen` does: part by part.
        assert_eq!(forms("sehen-lachen"), [("sehe-lache".to_string(), 1.0)]);
    }

    #[test]
    fn a_word_s_capitals_are_copied_letter_by_letter() {
        let paradigm = |lemma, table| Paradigm {
            name: Cow::Borrowed("reg"),
            words: 10,
            lemma: Cow::Borrowed(lemma),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed(table),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        let grammar = |p, capitalized| -> Grammar<'_, u8, u8, u8> {
            Grammar {
                orthography: Orthography {
                    case: Some(&[]),
                    ..Orthography::default()
                },
                capitalized,
                paradigms: Cow::Owned(vec![p]),
                paradigm: crate::choice! {
                    rules { "" => [0 10] regular, }
                    listed {}
                },
                ..Grammar::bare(2)
            }
        };
        let english = grammar(paradigm("~", "~\t~s\t"), false);
        let plural = |w| english.best(w, 1, &Known::default());
        assert_eq!(plural("iPhone"), "iPhones");
        assert_eq!(plural("McDonald"), "McDonalds");
        assert_eq!(plural("NASA"), "NASAS");
        assert_eq!(plural("dog"), "dogs");
        // German nouns, capitalized by the grammar: as before.
        let german = grammar(paradigm("~a~", "~a~\t~ä~er\t"), true);
        let plural = |w| german.best(w, 1, &Known::default());
        assert_eq!(plural("Haus"), "Häuser");
        assert_eq!(plural("haus"), "Häuser");
        assert_eq!(plural("FreiHaus"), "FreiHäuser");
        // Typed all in capitals: the grammar's casing, not `HUNDe`.
        let german = grammar(paradigm("~", "~\t~e\t"), true);
        let plural = |w| german.best(w, 1, &Known::default());
        assert_eq!(plural("HUND"), "Hunde");
        assert_eq!(plural("Hund"), "Hunde");
    }

    #[test]
    fn a_head_s_forms_that_recase_alike_are_one_candidate() {
        // The head `straße` writes cell 1 `straße` or `strasse`, half each;
        // both are `STRASSE` in capitals.
        let paradigm = |name, lemma, table| Paradigm {
            name: Cow::Borrowed(name),
            words: 10,
            lemma: Cow::Borrowed(lemma),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed(table),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography {
                case: Some(&[]),
                ..Orthography::default()
            },
            paradigms: Cow::Owned(vec![
                paradigm("same", "~", "~\t~\t"),
                paradigm("ss", "~ße", "~ße\t~sse\t"),
            ]),
            paradigm: crate::choice! {
                rules { "" => [0 10, 1 10] regular, }
                listed {}
            },
            heads: Heads {
                words: Cow::Borrowed(&[Cow::Borrowed("straße")]),
                ..Heads::default()
            },
            ..Grammar::bare(2)
        };
        let got = g.candidates("HAUPTSTRAẞE", 1, &Known::default());
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got.iter()
                .all(|c| c.form == "HAUPTSTRASSE" && (c.probability - 1.0).abs() < 1e-5),
            "{got:?}"
        );
    }

    #[test]
    fn without_exceptions_clears_every_lexical_table_and_preserves_rules() {
        use crate::paradigm::Relation;
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            paradigm: crate::choice! {
                rules { "" => [0 10] regular, }
                listed { 1 => ["#gast"] }
            },
            relations: Cow::Owned(vec![Relation {
                cell: 1,
                from: Cow::Borrowed(&[0]),
                changes: Cow::Borrowed(&[]),
                change: Some(crate::choice! {
                    rules { "" => [0 5] regular, }
                    listed { 1 => ["#gast"] }
                }),
                listed: false,
                analogy: None,
            }]),
            feature: Some((
                0,
                crate::choice! {
                    rules { "" => [0 5] regular, }
                    listed { 1 => ["#gast"] }
                },
            )),
            compound: Some(Choice {
                side: Side::End,
                rules: Cow::Borrowed(&[]),
                exceptions: Cow::Borrowed(&[(Cow::Borrowed("#gast"), Compound::First)]),
                cues: Cow::Borrowed(&[]),
            }),
            accent: Some(Accent {
                patterns: Cow::Borrowed(&[]),
                classes: Cow::Borrowed(&[]),
                class: crate::choice! {
                    rules { "" => [0 5] regular, }
                    listed { 1 => ["#gast"] }
                },
                circumflex: Cow::Borrowed(&[]),
                long_finals: Cow::Borrowed(&[]),
            }),
            marks: Some(Marks {
                rules: crate::choice! {
                    starts { "|a" => ['ā' 10] regular, }
                    listed { 'a' => ["a#n"] }
                },
                roots: Cow::Borrowed(&[(Cow::Borrowed("iudi"), 'ū')]),
                prefixed: Cow::Borrowed(&[]),
                short: Cow::Borrowed(&[(Cow::Borrowed("spi"), 'ī')]),
                inner: Cow::Borrowed(&[(Cow::Borrowed("cript"), 'ī')]),
                prefixes: Cow::Borrowed(&[]),
            }),
            prefixes: Some(Prefixes {
                prefixes: Cow::Borrowed(&[]),
                listed: Cow::Borrowed(&[(Cow::Borrowed("aus"), Separation::Separable)]),
                placement: Cow::Borrowed(&[]),
                drops: Cow::Borrowed(&[]),
                junctions: Cow::Borrowed(&[]),
            }),
            spellings: Cow::Borrowed(&[(Cow::Borrowed("fox"), Cow::Borrowed("fōx"))]),
            irregular: Irregular::new(&[("gast".into(), 1, "gäste".into())], &[]),
            ..Grammar::bare(2)
        };
        let bare = g.without_exceptions();
        assert!(bare.irregular.is_empty());
        assert!(bare.paradigm.exceptions.is_empty());
        assert_eq!(bare.paradigm.rules.len(), 1);
        assert_eq!(bare.relations.len(), 1);
        assert!(
            bare.relations[0]
                .change
                .as_ref()
                .expect("relation change")
                .exceptions
                .is_empty()
        );
        assert!(
            bare.feature
                .as_ref()
                .expect("feature")
                .1
                .exceptions
                .is_empty()
        );
        assert!(
            bare.compound
                .as_ref()
                .expect("compound")
                .exceptions
                .is_empty()
        );
        assert!(
            bare.accent
                .as_ref()
                .expect("accent")
                .class
                .exceptions
                .is_empty()
        );
        let bare_marks = bare.marks.as_ref().expect("marks");
        assert!(bare_marks.rules.exceptions.is_empty());
        assert_eq!(bare_marks.roots.len(), 1);
        assert_eq!(bare_marks.short.len(), 1);
        assert_eq!(bare_marks.inner.len(), 1);
        // The marks rules are kept, and tell a letter as before: they are
        // found whole, and no listed word is read for them.
        let o = Orthography {
            case: Some(&[]),
            vowels: "aā",
            folded: &[('ā', 'a')],
            ..Orthography::default()
        };
        assert_eq!(
            bare_marks.rules.rules,
            g.marks.as_ref().expect("marks").rules.rules
        );
        for marks in [g.marks.as_ref().expect("marks"), bare_marks] {
            assert_eq!(restore(&o, marks, 1.0, "an", "an"), ("ān".to_string(), 1.0));
        }
        assert!(bare.prefixes.as_ref().expect("prefixes").listed.is_empty());
        assert!(bare.spellings.is_empty());
    }

    #[test]
    fn accent_class_selection_matches_first_vowel_stress_on_diphthong() {
        let greek = Orthography {
            vowels: "αεηιουω",
            stress_marks: "\u{301}\u{342}",
            stressed: &[('έ', 'ε', 0), ('ύ', 'υ', 0), ('ώ', 'ω', 0)],
            prosody: Some(crate::Prosody {
                diphthongs: &["αι", "ευ"],
                hiatus: "",
                long: "ηω",
                short_finals: &[],
                short_endings: &[],
                acute: 0,
                circumflex: 1,
            }),
            ..Orthography::default()
        };
        let g: Grammar<'static, u8> = Grammar {
            orthography: greek,
            lemma_cell: Some(0),
            paradigms: Cow::Owned(vec![Paradigm {
                name: Cow::Borrowed("v"),
                words: 1,
                lemma: Cow::Borrowed("~ω"),
                parent: None,
                inherent: Cow::Borrowed(&[]),
                table: Cow::Borrowed("~ω\t~εις"),
                stems: Cow::Borrowed(""),
                reads: None,
                affix: None,
            }]),
            paradigm: crate::choice! { rules { "" => [0 10] } listed {} },
            accent: Some(Accent {
                patterns: Cow::Borrowed(&[
                    AccentPattern {
                        name: Cow::Borrowed("stem"),
                        words: 10,
                        parent: None,
                        places: Cow::Borrowed("Stem\tStem\t"),
                    },
                    AccentPattern {
                        name: Cow::Borrowed("end"),
                        words: 100,
                        parent: None,
                        places: Cow::Borrowed("Ending\tEnding\t"),
                    },
                ]),
                classes: Cow::Borrowed(&[
                    StressClass {
                        name: Cow::Borrowed("stem"),
                        pattern: 0,
                        vowel: Some(1),
                        words: 10,
                    },
                    StressClass {
                        name: Cow::Borrowed("end"),
                        pattern: 1,
                        vowel: None,
                        words: 100,
                    },
                ]),
                class: crate::choice! { rules { "" => [0 10, 1 100] } listed {} },
                circumflex: Cow::Borrowed(&[]),
                long_finals: Cow::Borrowed(&[]),
            }),
            ..Grammar::bare(2)
        };
        // `Ending` has higher frequency (100 vs 10) and is the fallback if
        // `fits` rejects both classes. Supplying acute on `ε` (first vowel of
        // `ευ` in `παιδευω`) must match the Stem class (`παιδεύω`) rather than
        // falling back to Ending (`παιδευώ`).
        let table = g.table("παιδέυω", &Known::default());
        assert_eq!(table[0].first().map(|c| c.form.as_str()), Some("παιδεύω"));
        // Listed homograph classes exercise `stem_matches`: on a short-final
        // lemma `~ον` (`παιδευον`, 3 syllables `παι`/`δευ`/`ον`), class 0
        // (`vowel: Some(2)`, antepenult `αι`, weight 10, pattern `Stem\tEnding`)
        // produces `παίδευον` / `παιδευός`, while class 1 (`vowel: Some(1)`,
        // long penult `ευ` before short ultima, weight 5, pattern `Stem\tStem`)
        // produces circumflex `παιδεῦον` / `παιδεῦος`. Supplying circumflex on
        // `ε` (`παιδε\u{342}υον`, first vowel of `ευ`) must filter down to ONLY
        // class 1 (`παιδεῦος`) over higher-weight class 0, while acute on `ι`
        // (`παίδευον`) filters down to ONLY class 0 (`παιδευός`).
        let homograph_orth = Orthography {
            stressed: &[
                ('ά', 'α', 0),
                ('έ', 'ε', 0),
                ('ί', 'ι', 0),
                ('ύ', 'υ', 0),
                ('ῦ', 'υ', 1),
                ('ώ', 'ω', 0),
            ],
            ..greek
        };
        let homograph: Grammar<'static, u8> = Grammar {
            orthography: homograph_orth,
            lemma_cell: Some(0),
            paradigms: Cow::Owned(vec![Paradigm {
                name: Cow::Borrowed("v"),
                words: 1,
                lemma: Cow::Borrowed("~ον"),
                parent: None,
                inherent: Cow::Borrowed(&[]),
                table: Cow::Borrowed("~ον\t~ος"),
                stems: Cow::Borrowed(""),
                reads: None,
                affix: None,
            }]),
            paradigm: g.paradigm.clone(),
            accent: Some(Accent {
                patterns: Cow::Borrowed(&[
                    AccentPattern {
                        name: Cow::Borrowed("stem-end"),
                        words: 10,
                        parent: None,
                        places: Cow::Borrowed("Stem\tEnding\t"),
                    },
                    AccentPattern {
                        name: Cow::Borrowed("stem-stem"),
                        words: 5,
                        parent: None,
                        places: Cow::Borrowed("Stem\tStem\t"),
                    },
                ]),
                classes: Cow::Borrowed(&[
                    StressClass {
                        name: Cow::Borrowed("early"),
                        pattern: 0,
                        vowel: Some(2),
                        words: 10,
                    },
                    StressClass {
                        name: Cow::Borrowed("diphthong"),
                        pattern: 1,
                        vowel: Some(1),
                        words: 5,
                    },
                ]),
                class: crate::choice! {
                    rules { "" => [0 10, 1 5] }
                    listed { 0 => ["παιδευον"], 1 => ["παιδευον"] }
                },
                circumflex: Cow::Borrowed(&[]),
                long_finals: Cow::Borrowed(&[]),
            }),
            ..Grammar::bare(2)
        };
        let check_single_class =
            |probe: &str, want_place1: crate::stress::Place, want_pos: usize| {
                let w = homograph.orthography.read(probe);
                let key = homograph.orthography.key(&w.letters);
                let inf = homograph.inflections(&w.letters, &key, "", &[], &[]);
                let classes = homograph.classes_for(&w, &inf[0], &[0, 1], false);
                assert_eq!(classes.len(), 1, "{probe} should narrow to one class");
                assert_eq!(
                    classes[0].places,
                    vec![Some(crate::stress::Place::Stem), Some(want_place1)],
                    "{probe} selected wrong accent pattern"
                );
                assert_eq!(
                    classes[0].stem_position, want_pos,
                    "{probe} selected wrong stem position"
                );
            };
        check_single_class("παιδε\u{342}υον", crate::stress::Place::Stem, 1);
        check_single_class("παίδευον", crate::stress::Place::Ending, 0);
        let htable = homograph.table("παιδε\u{342}υον", &Known::default());
        assert_eq!(htable[0].first().map(|c| c.form.as_str()), Some("παιδεῦον"));
        assert_eq!(htable[1].first().map(|c| c.form.as_str()), Some("παιδεῦος"));
        let early_table = homograph.table("παίδευον", &Known::default());
        assert_eq!(
            early_table[1].first().map(|c| c.form.as_str()),
            Some("παιδευός")
        );
        // Compound-head recognition accepts equivalent first-vowel diphthong
        // stress (`προσπαιδέυω` -> head `παιδεύω`, preserving head's irregular
        // cell 1), while rejecting both a genuinely different syllable
        // (`προσπαίδευω`) and a same-syllable wrong accent kind (`προσπαιδεῦω`).
        // The head carries an explicit irregular cell 0 (`παιδεύω`, syllable 1,
        // acute) so `προσπαιδεῦω` matches on syllable position and is rejected
        // SOLELY by `got.kind == typed.kind`, while `προσπαίδευω` matches on
        // kind and is rejected SOLELY by `stress::position`.
        let compound_g: Grammar<'static, u8> = Grammar {
            orthography: homograph_orth,
            heads: Heads {
                words: Cow::Borrowed(&[Cow::Borrowed("παιδευω")]),
                ..Heads::default()
            },
            irregular: Irregular::new(
                &[
                    ("παιδευω".into(), 0, "παιδεύω".into()),
                    ("παιδευω".into(), 1, "παιδεύομαι".into()),
                ],
                &[],
            ),
            ..g
        };
        for probe in ["προσπαιδέυω", "προσπαίδευω", "προσπαιδεῦω"]
        {
            let w = compound_g.orthography.read(probe);
            let key = compound_g.orthography.key(&w.letters);
            assert_eq!(
                compound_g.head(&key, &w.letters),
                Some(("προσ", "παιδευω")),
                "{probe} must reach the head-stress check"
            );
        }
        let ctable = compound_g.table("προσπαιδέυω", &Known::default());
        assert_eq!(
            ctable[1].first().map(|c| c.form.as_str()),
            Some("προσπαιδεύομαι")
        );
        let mismatch = compound_g.table("προσπαίδευω", &Known::default());
        assert_ne!(
            mismatch[1].first().map(|c| c.form.as_str()),
            Some("προσπαιδεύομαι")
        );
        let wrong_kind = compound_g.table("προσπαιδεῦω", &Known::default());
        assert_ne!(
            wrong_kind[1].first().map(|c| c.form.as_str()),
            Some("προσπαιδεύομαι")
        );
    }

    /// A paradigm `name` of `words` words: its lemma's pattern, its table,
    /// the inherent feature values its words have.
    fn plain(
        name: &'static str,
        words: u32,
        lemma: &'static str,
        table: &'static str,
        inherent: &'static [(u8, u8)],
    ) -> Paradigm<'static> {
        Paradigm {
            name: Cow::Borrowed(name),
            words,
            stems: Cow::Borrowed(""),
            lemma: Cow::Borrowed(lemma),
            parent: None,
            reads: None,
            affix: None,
            table: Cow::Borrowed(table),
            inherent: Cow::Borrowed(inherent),
        }
    }

    /// The forms `g` gives `word` in `cell`, likeliest first.
    fn forms_of(
        g: &Grammar<'_, u8, u8, u8>,
        word: &str,
        cell: usize,
        known: &Known<'_>,
    ) -> Vec<String> {
        let candidates = g.candidates(word, cell, known);
        candidates.into_iter().map(|c| c.form).collect()
    }

    #[test]
    fn what_the_caller_knows_weighs_readings_and_picks_a_derived_cell_s_source() {
        // Nine in ten words like `cat` take `~a` and are of gender 0, the rest
        // `~b` and of gender 1. Told gender 1, the `~a` reading keeps a
        // twentieth of its weight: second, not gone.
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            paradigms: Cow::Owned(vec![
                plain("cat", 90, "~", "~\t~a\t", &[(0, 0)]),
                plain("bat", 10, "~", "~\t~b\t", &[(0, 1)]),
            ]),
            paradigm: crate::choice! { rules { "" => [0 90, 1 10] regular, } listed {} },
            ..Grammar::bare(2)
        };
        assert_eq!(forms_of(&g, "cat", 1, &Known::default()), ["cata", "catb"]);
        let gender = [(0, 1)];
        let told = Known {
            inherent: &gender,
            ..Known::default()
        };
        let got = g.candidates("cat", 1, &told);
        let forms: Vec<&str> = got.iter().map(|c| c.form.as_str()).collect();
        assert_eq!(forms, ["catb", "cata"]);
        let ratio = got[1].probability / got[0].probability;
        assert!((ratio - 0.9 / 20.0 / 0.1).abs() < 1e-4, "{got:?}");
        assert_eq!(g.readings("cat", &told)[0].value, 1);

        // A cell the paradigm derives from the first cell or the third, by
        // the word's feature 0: the one the caller names, else both, as the
        // feature's rules weigh them.
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            paradigms: Cow::Owned(vec![plain("cat", 10, "~", "~\t=\t~a\t", &[])]),
            paradigm: crate::choice! { rules { "" => [0 10] regular, } listed {} },
            relations: Cow::Owned(vec![Relation {
                cell: 1,
                from: Cow::Borrowed(&[0, 2]),
                changes: Cow::Borrowed(&[]),
                change: None,
                listed: false,
                analogy: None,
            }]),
            feature: Some((
                0,
                crate::choice! { rules { "" => [0 7, 1 3] regular, } listed {} },
            )),
            ..Grammar::bare(3)
        };
        let unknown = g.candidates("cat", 1, &Known::default());
        let weighed: Vec<(&str, f32)> = unknown
            .iter()
            .map(|c| (c.form.as_str(), c.probability))
            .collect();
        assert!(
            matches!(weighed[..], [("cat", a), ("cata", b)] if (a - 0.7).abs() < 1e-5 && (b - 0.3).abs() < 1e-5),
            "{weighed:?}"
        );
        for (value, form) in [(0, "cat"), (1, "cata")] {
            let feature = [(0, value)];
            let known = Known {
                inherent: &feature,
                ..Known::default()
            };
            assert_eq!(forms_of(&g, "cat", 1, &known), [form]);
        }
    }

    #[test]
    fn a_candidate_says_how_likely_it_is_and_why() {
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            paradigms: Cow::Owned(vec![
                plain("cat", 90, "~", "~\t~a\t=\t", &[]),
                plain("bat", 10, "~", "~\t~b\t=\t", &[]),
            ]),
            paradigm: crate::choice! { rules { "" => [0 90, 1 10] regular, } listed {} },
            // The third cell, which few words have, told from the second by
            // analogy.
            relations: Cow::Owned(vec![Relation {
                cell: 2,
                from: Cow::Borrowed(&[1]),
                changes: Cow::Borrowed(&[]),
                change: None,
                listed: false,
                analogy: Some((1, 1)),
            }]),
            slots: Cow::Owned(vec![Slot {
                name: "pl".into(),
                cells: Cow::Borrowed(&[1, 2]),
            }]),
            tables: Cow::Owned(vec![EndingTable {
                name: "oxen".into(),
                words: 1,
                slot: 0,
                table: "~en\t~ens\t".into(),
            }]),
            irregular: Irregular::new(
                &[("dog".into(), 1, "dogz|dogs".into())],
                &[("ox".into(), "pl".into(), "ox".into(), "oxen".into())],
            ),
            ..Grammar::bare(3)
        };
        let first = |word: &str, cell| {
            let mut got = g.candidates(word, cell, &Known::default()).into_iter();
            got.next().expect("a form")
        };
        // Chosen by a rule: its paradigm, and how many of the words the rule
        // read follow it.
        let cat = first("cat", 1);
        assert_eq!(
            (cat.form.as_str(), cat.status, cat.paradigm, cat.stem),
            ("cata", Status::Regular, "cat", None)
        );
        let evidence = crate::Evidence {
            ending: "",
            count: 90,
            total: 100,
        };
        assert_eq!(cat.evidence, Some(evidence));
        assert!((cat.probability - 0.9).abs() < 1e-6, "{cat}");
        assert_eq!(
            cat.to_string(),
            "cata (90%, regular): like cat; 90 of 100 words"
        );
        // Listed: the dictionary's spellings, the usual first, and no rule.
        let dog = first("dog", 1);
        assert_eq!(
            (dog.form.as_str(), &dog.also[..], dog.status, dog.paradigm),
            ("dogz", &["dogs".to_string()][..], Status::Listed, "")
        );
        assert_eq!((dog.evidence, dog.probability), (None, 1.0));
        assert_eq!(dog.to_string(), "dogz (100%, listed)");
        // Built on a stem the word lists: the ending table's name, the stem.
        let ox = first("ox", 1);
        assert_eq!(
            (ox.form.as_str(), ox.status, ox.paradigm, ox.stem),
            ("oxen", Status::Listed, "oxen", Some("ox"))
        );
        assert!(ox.to_string().ends_with("; stem ox-"), "{ox}");
        // Told by analogy: unattested.
        assert_eq!(first("cat", 2).status, Status::Unattested);
        // A grammar with no reading of the word: no candidate, and the lemma
        // as its likeliest form.
        let empty: Grammar<'_, u8, u8, u8> = Grammar::bare(2);
        assert!(empty.candidates("cat", 1, &Known::default()).is_empty());
        assert_eq!(empty.best("cat", 1, &Known::default()), "cat");
        let evidence = crate::Evidence {
            ending: "га",
            count: 1203,
            total: 1210,
        };
        assert_eq!(evidence.to_string(), "1203 of 1210 words in -га");
    }

    #[test]
    fn a_word_typed_without_its_marks_takes_its_listed_spelling_or_its_root_s() {
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            orthography: Orthography {
                case: Some(&[]),
                vowels: "aeiouāō",
                folded: &[('ā', 'a'), ('ō', 'o')],
                ..Orthography::default()
            },
            paradigms: Cow::Owned(vec![plain("rēx", 10, "~", "~\t~is\t", &[])]),
            paradigm: crate::choice! { rules { "" => [0 10] regular, } listed {} },
            spellings: Cow::Borrowed(&[(Cow::Borrowed("fox"), Cow::Borrowed("fōx"))]),
            // The rules write `a` short; the root `cana` long.
            marks: Some(Marks {
                rules: crate::choice! { starts { "|a" => ['a' 10] regular, } listed {} },
                roots: Cow::Borrowed(&[(Cow::Borrowed("cana"), 'ā')]),
                prefixed: Cow::Borrowed(&[]),
                short: Cow::Borrowed(&[]),
                inner: Cow::Borrowed(&[]),
                prefixes: Cow::Borrowed(&[]),
            }),
            ..Grammar::bare(2)
        };
        let best = |g: &Grammar<'_, u8, u8, u8>, word: &str, full: bool| {
            let known = Known {
                full,
                ..Known::default()
            };
            g.best(word, 1, &known)
        };
        // A listed spelling, typed bare, in full or with its mark.
        assert_eq!(best(&g, "fox", false), "fōxis");
        assert_eq!(best(&g, "fox", true), "fōxis");
        assert_eq!(best(&g, "fōx", false), "fōxis");
        // A listed root's letter first, the rules' spelling after it; typed
        // in full, as typed.
        assert_eq!(
            forms_of(&g, "canat", 1, &Known::default()),
            ["cānatis", "canatis"]
        );
        assert_eq!(best(&g, "canat", true), "canatis");
        let rootless = Grammar {
            marks: g.marks.clone().map(|m| Marks {
                roots: Cow::Borrowed(&[]),
                prefixed: Cow::Borrowed(&[]),
                short: Cow::Borrowed(&[]),
                inner: Cow::Borrowed(&[]),
                prefixes: Cow::Borrowed(&[]),
                ..m
            }),
            ..g.clone()
        };
        assert_eq!(best(&rootless, "canat", false), "canatis");
    }

    #[test]
    fn every_marks_rule_that_matches_tells_from_the_one_that_reads_least() {
        let o = Orthography {
            case: Some(&[]),
            vowels: "aeiouā",
            folded: &[('ā', 'a')],
            ..Orthography::default()
        };
        // What a rule reads: letters before its letter, the letter and
        // letters after it, the word's ends too; none past them.
        let ended: Vec<char> = "#cab#".chars().collect();
        let context = |shape| Marks::context(&ended, 2, shape);
        assert_eq!(context((0, 0)).as_deref(), Some("|a"));
        assert_eq!(context((1, 2)).as_deref(), Some("#c|ab"));
        assert_eq!(context((2, 0)).as_deref(), Some("|ab#"));
        assert_eq!((context((3, 0)), context((0, 3))), (None, None));
        // From the fewest letters after the letter, of those the fewest
        // before it.
        let shapes: Vec<(usize, usize)> = Marks::shapes().collect();
        assert_eq!(shapes.len(), (MARK_AFTER + 1) * (MARK_BEFORE + 1));
        assert_eq!(shapes.get(..3), Some(&[(0, 0), (0, 1), (0, 2)][..]));
        assert!(shapes.is_sorted());
        // `a` is short, long before `b`, short after `c` whatever follows
        // (the more words say so the surer): the rule reading more after
        // the letter tells last, leaning on the others.
        let marks = Marks {
            rules: crate::choice! {
                starts { "c|a" => ['a' 40], "|a" => ['a' 30, 'ā' 10], "|ab" => ['ā' 10] }
                listed {}
            },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[]),
        };
        let spell = |word: &str| restorations(&o, &marks, 2.0, word, word);
        assert_eq!(spell("tat").0.0, "tat");
        assert_eq!(spell("tab").0.0, "tāb");
        let ((first, sure), others) = spell("cab");
        assert_eq!(first, "cāb");
        // Less sure than after `t`, where no rule says otherwise.
        assert!(sure < spell("tab").0.1 && others.iter().any(|s| s.0 == "cab"));
        // A letter no rule has is left as typed, as is one typed with its
        // mark.
        assert_eq!(spell("tob").0, ("tob".to_string(), 1.0));
        assert_eq!(restorations(&o, &marks, 2.0, "tāt", "tat").0.0, "tāt");
    }

    #[test]
    fn a_bare_letter_of_unstated_length_counts_for_less_outside_a_diphthong() {
        // Greek writes a short `α` `ᾰ` where it tells its length: most
        // words leave it bare, but they only don't say, so it is written
        // short. A diphthong's `α` has no length to state: bare.
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αιᾰᾱ",
            folded: &[('ᾰ', 'α'), ('ᾱ', 'α')],
            prosody: Some(crate::Prosody {
                diphthongs: &["αι"],
                hiatus: "",
                long: "ᾱ",
                short_finals: &[],
                short_endings: &[],
                acute: 0,
                circumflex: 1,
            }),
            ..Orthography::default()
        };
        let marks = Marks {
            rules: crate::choice! { starts { "|α" => ['α' 12, 'ᾰ' 8] } listed {} },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[]),
        };
        assert!(Marks::unstated(&greek, 'α') && !Marks::unstated(&greek, 'ᾱ'));
        assert_eq!(restore(&greek, &marks, 2.0, "κακ", "κακ").0, "κᾰκ");
        assert_eq!(restore(&greek, &marks, 2.0, "και", "και").0, "και");
        // Where every word like it is bare, so is it.
        let bare = Marks {
            rules: crate::choice! { starts { "|α" => ['α' 19, 'ᾰ' 1] } listed {} },
            ..marks.clone()
        };
        assert_eq!(restore(&greek, &bare, 2.0, "κακ", "κακ").0, "κακ");
        // Without a prosody a bare letter states its length: the likeliest.
        let latin = Orthography {
            prosody: None,
            ..greek
        };
        assert!(!Marks::unstated(&latin, 'α'));
        assert_eq!(restore(&latin, &marks, 2.0, "κακ", "κακ").0, "κακ");
    }

    #[test]
    fn a_diphthong_s_letters_are_those_its_syllables_read_two_to_one() {
        // Three vowels that may each be written short (`ᾰ`, `ῐ`, `ῠ`), each
        // bare in 12 words of 20: bare where it states no length, 0.6;
        // short where it leaves one unstated, 0.4 against 0.35 of 0.6.
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αιυϊϋᾰᾱῐῑῠῡ",
            folded: &[
                ('ϊ', 'ι'),
                ('ϋ', 'υ'),
                ('ᾰ', 'α'),
                ('ᾱ', 'α'),
                ('ῐ', 'ι'),
                ('ῑ', 'ι'),
                ('ῠ', 'υ'),
                ('ῡ', 'υ'),
            ],
            prosody: Some(crate::Prosody {
                diphthongs: &["αι", "αυ", "υι"],
                hiatus: "ϊϋ",
                long: "ᾱῑῡ",
                short_finals: &[],
                short_endings: &[],
                acute: 0,
                circumflex: 1,
            }),
            ..Orthography::default()
        };
        assert!(greek.folded.is_sorted());
        let marks = Marks {
            rules: crate::choice! {
                starts {
                    "|α" => ['α' 12, 'ᾰ' 8],
                    "|ι" => ['ι' 12, 'ῐ' 8],
                    "|υ" => ['υ' 12, 'ῠ' 8],
                }
                listed {}
            },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[]),
        };
        assert_eq!(marks.check(), Ok(()));
        let (bare, short) = (0.6_f32, 0.4 / (0.4 + 0.35 * 0.6));
        let spelled = |letters: &str, spelling: &str, sure: f32| {
            let (got, p) = restore(&greek, &marks, 2.0, letters, &greek.key(letters));
            assert_eq!(got, spelling, "{letters}");
            assert!((p - sure).abs() < 1e-4, "{letters}: {p}, not {sure}");
        };
        // A letter alone leaves its length unstated, exactly so much.
        spelled("κακ", "κᾰκ", short);
        spelled("κικ", "κῐκ", short);
        // A diphthong's letters state none, the first and the second.
        spelled("και", "και", bare * bare);
        // A letter typed with the mark that breaks the diphthong leaves the
        // one before it alone.
        spelled("καϊ", "κᾰϊ", short);
        spelled("πραϋς", "πρᾰϋς", short);
        // Of three vowels the first two are the diphthong (`αυ`), though
        // the last two could be one (`υι`): the third is alone.
        spelled("καυι", "καυῐ", bare * bare * short);
        // Vowels apart are each alone.
        spelled("κατι", "κᾰτῐ", short * short);
        assert_eq!(Marks::paired(&greek, "καυι"), [false, true, true, false]);
        assert_eq!(Marks::paired(&greek, "καϊ"), [false; 3]);
        assert_eq!(Marks::paired(&Orthography::default(), "και"), [false; 3]);
    }

    #[test]
    fn a_letter_is_written_as_the_first_kind_of_root_listed_for_it() {
        let o = Orthography {
            case: Some(&[]),
            vowels: "aeiouāō",
            folded: &[('ā', 'a'), ('ō', 'o')],
            ..Orthography::default()
        };
        // The rules write `a` and `o` short.
        let marks = Marks {
            rules: crate::choice! { starts { "|a" => ['a' 10], "|o" => ['o' 10] } listed {} },
            roots: Cow::Borrowed(&[(Cow::Borrowed("cana"), 'ā')]),
            prefixed: Cow::Borrowed(&[]),
            short: Cow::Borrowed(&[
                (Cow::Borrowed("can"), 'a'),
                (Cow::Borrowed("fal"), 'ā'),
                (Cow::Borrowed("scan"), 'ā'),
            ]),
            inner: Cow::Borrowed(&[(Cow::Borrowed("ctori"), 'ō'), (Cow::Borrowed("scana"), 'a')]),
            prefixes: Cow::Borrowed(&[]),
        };
        let spell = |word: &str| restore(&o, &marks, 1.0, word, word).0;
        // A word's beginning through two letters past the letter comes
        // before its beginning through one past it, which comes before an
        // inner root.
        assert_eq!(marks.root("canat", 1), Some((Root::Start, 'ā')));
        assert_eq!(marks.root("canit", 1), Some((Root::Short, 'a')));
        assert_eq!(marks.root("scanat", 2), Some((Root::Short, 'ā')));
        assert_eq!(spell("canat"), "cānat");
        assert_eq!(spell("falco"), "fālco");
        assert_eq!(spell("scanat"), "scānat");
        // Five letters anywhere in the word, where it has no root from its
        // beginning: `conductōris` as other words' `ctōri`.
        assert_eq!(marks.root("conductoris", 7), Some((Root::Inner, 'ō')));
        assert_eq!(spell("conductoris"), "conductōris");
        assert_eq!(spell("pastoris"), "pastoris");
        // Neither a word's first letter nor one the word hasn't the
        // letters after has a root.
        assert_eq!(marks.root("anat", 0), None);
        assert_eq!(marks.root("ca", 1), None);
        assert_eq!(marks.root("conductor", 7), None);
        assert_eq!(Root::Start.span(1, 4), Some((0, 4)));
        assert_eq!(Root::Start.span(1, 3), None);
        assert_eq!(Root::Short.span(1, 3), Some((0, 3)));
        assert_eq!(Root::Inner.span(1, 9), None);
        assert_eq!(Root::Inner.span(2, 5), Some((0, 5)));
        // Without the two new kinds, the rules write those letters.
        let rooted = Marks {
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            ..marks.clone()
        };
        let spell = |word: &str| restore(&o, &rooted, 1.0, word, word).0;
        assert_eq!(spell("falco"), "falco");
        assert_eq!(spell("conductoris"), "conductoris");
    }

    #[test]
    fn a_kept_rest_goes_where_the_cell_puts_it_and_an_excluded_head_is_none() {
        use crate::Compound::First;
        // Finnish `ottaa kiinni`: the first part inflects, the rest after it,
        // or before it where the cell says (`kiinni ottava`).
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            paradigms: Cow::Owned(vec![plain("ottaa", 10, "~a", "~a\t~va\t", &[])]),
            paradigm: crate::choice! { rules { "" => [0 10] regular, } listed {} },
            compound: Some(crate::choice! { rules { " " => [First 1], } listed {} }),
            kept: Cow::Borrowed(&[Placement::After, Placement::Before]),
            ..Grammar::bare(2)
        };
        let known = Known::default();
        assert_eq!(forms_of(&g, "ottaa kiinni", 0, &known), ["ottaa kiinni"]);
        assert_eq!(forms_of(&g, "ottaa kiinni", 1, &known), ["kiinni ottava"]);
        // A word ending in a listed word inflects as it, behind its front;
        // not where the heads exclude that word (Latin `capitālis` isn't
        // inflected as `Ītalis`).
        let g: Grammar<'_, u8, u8, u8> = Grammar {
            paradigms: Cow::Owned(vec![
                plain("cat", 10, "~", "~\t~s\t", &[]),
                plain("ox", 2, "~", "~\t~en\t", &[]),
            ]),
            paradigm: crate::choice! {
                rules { "" => [0 10] regular, }
                listed { 1 => ["#dog", "#fox"] }
            },
            heads: Heads {
                least: Some(3),
                not: Cow::Borrowed(&[Cow::Borrowed("fox")]),
                words: Cow::Borrowed(&[]),
            },
            ..Grammar::bare(2)
        };
        assert_eq!(g.best("fox", 1, &known), "foxen");
        assert_eq!(g.best("reddog", 1, &known), "reddogen");
        assert_eq!(g.best("redfox", 1, &known), "redfoxs");
    }

    #[test]
    fn no_candidate_is_above_one_but_by_rounding() {
        // Shapes whose lists sum above one by `f32` rounding: readings
        // that agree on a form, their shares added (the lemma cell; the
        // probe's Russian adjectives), and a word a prefix splits, its
        // shares beside the whole word's (German `regulieren`); under each
        // power the sharpness is fitted from.
        let mut g: Grammar<'_, u8, u8, u8> = Grammar {
            paradigms: Cow::Owned(vec![
                plain("cat", 10, "~", "~\t~s\t", &[]),
                plain("ox", 10, "~", "~\t~en\t", &[]),
                plain("bus", 10, "~", "~\t~s\t", &[]),
            ]),
            paradigm: crate::choice! {
                rules { "" => [0 10] regular, }
                listed {}
            },
            ..Grammar::bare(2)
        };
        // One ulp of one is `f32::EPSILON`; a list's sum bounds each of
        // its probabilities too.
        let most = 1.0 + 4.0 * f64::from(f32::EPSILON);
        let known = Known::default();
        for (a, b, c) in
            (1..12).flat_map(|a| (1..12).flat_map(move |b| (1..12).map(move |c| (a, b, c))))
        {
            let mut counts = vec![(0, a), (1, b), (2, c)];
            counts.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
            g.paradigm.rules.to_mut()[0].counts = Cow::Owned(counts);
            for split in [false, true] {
                g.prefixes = split.then(|| Prefixes {
                    prefixes: Cow::Owned(vec![Prefix {
                        letters: Cow::Borrowed("re"),
                        counts: PrefixCounts::new(a % 4, b % 4, a % 4 + b % 4 + c).unwrap(),
                    }]),
                    listed: Cow::Borrowed(&[]),
                    placement: Cow::Borrowed(&[Placement::Before, Placement::After]),
                    drops: Cow::Borrowed(&[]),
                    junctions: Cow::Borrowed(&[]),
                });
                for power in [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0] {
                    g.sharpness = Sharpness::new(power).unwrap();
                    for list in g.table_cells("recat", &[0, 1], &known) {
                        let sum: f64 = list.iter().map(|c| f64::from(c.probability)).sum();
                        let at = format!("{a} {b} {c}, split {split}, power {power}: {list:?}");
                        assert!(sum <= most, "{at}");
                    }
                }
            }
        }
    }

    #[test]
    fn checked_constructors_refuse_what_a_grammar_cannot_hold() {
        // The probe's fixtures: a trust of 1.5, a NaN sharpness, 9 + 9 of
        // 10 prefix words; and the other ways out of range.
        for (r, u, a) in [(1.5, 1.0, 1.0), (1.0, -0.5, 1.0), (1.0, 1.0, f32::NAN)] {
            assert_eq!(Trust::new(r, u, a), Err(Invalid::Trust));
        }
        assert_eq!(
            Trust::new(0.0, 0.3, 1.0).map(|t| t.of(Status::Unsettled)),
            Ok(0.3)
        );
        for power in [f32::NAN, f32::INFINITY, 0.0, -1.0] {
            assert_eq!(Sharpness::new(power), Err(Invalid::Sharpness));
        }
        assert_eq!(Sharpness::new(0.75).map(Sharpness::get), Ok(0.75));
        assert_eq!(PrefixCounts::new(9, 9, 10), Err(Invalid::Prefix));
        assert_eq!(
            PrefixCounts::new(u32::MAX, u32::MAX, u32::MAX),
            Err(Invalid::Prefix)
        );
        let p = PrefixCounts::new(2, 3, 7).unwrap();
        assert_eq!((p.separable(), p.inseparable(), p.words()), (2, 3, 7));
        // Marks whose rules or roots a lookup wouldn't find: out of order,
        // or one twice.
        let marks = |rules: &[&'static str], roots: &[&'static str]| {
            let rule = |ending: &&'static str| crate::choice::Rule {
                ending: Cow::Borrowed(*ending),
                counts: Cow::Borrowed(&[('a', 1)][..]),
                regular: false,
            };
            let roots: Roots<'static> = roots.iter().map(|r| (Cow::Borrowed(*r), 'ā')).collect();
            Marks {
                rules: Choice {
                    side: Side::Start,
                    rules: rules.iter().map(rule).collect(),
                    exceptions: Cow::Borrowed(&[]),
                    cues: Cow::Borrowed(&[]),
                },
                roots: Cow::Borrowed(&[]),
                prefixed: Cow::Borrowed(&[]),
                short: roots,
                inner: Cow::Borrowed(&[]),
                prefixes: Cow::Borrowed(&[]),
            }
        };
        assert_eq!(marks(&[], &[]).check(), Ok(()));
        assert_eq!(marks(&["c|a", "|a", "|ab"], &["ca", "cab"]).check(), Ok(()));
        assert_eq!(marks(&["|ab", "|a"], &[]).check(), Err(Invalid::Marks));
        assert_eq!(marks(&["|a", "|a"], &[]).check(), Err(Invalid::Marks));
        assert_eq!(marks(&["|a"], &["cab", "ca"]).check(), Err(Invalid::Marks));
        assert_eq!(marks(&["|a"], &["ca", "ca"]).check(), Err(Invalid::Marks));
    }

    #[test]
    fn before_vowel_prefix_skips_consonant_stems() {
        let o = Orthography {
            case: Some(&[]),
            vowels: "aeiou",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &[],
            prosody: None,
            initial: "",
        };
        let prefixes = Prefixes {
            prefixes: Cow::Owned(vec![Prefix {
                letters: Cow::Borrowed("an"),
                counts: PrefixCounts::new(0, 8, 10).unwrap().before_vowel(),
            }]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&[]),
        };
        assert!(prefixes.split_in(&o, "anago").is_some());
        assert!(prefixes.split_in(&o, "anthizo").is_none());
    }

    #[test]
    fn split_for_prefers_known_base_and_avoids_elided_hiatus() {
        let greek = Orthography {
            vowels: "αεηιουω",
            ..Orthography::default()
        };
        let prefixes = Prefixes {
            prefixes: Cow::Owned(vec![
                Prefix {
                    letters: Cow::Borrowed("απ"),
                    counts: PrefixCounts::new(0, 8, 10).unwrap().before_vowel(),
                },
                Prefix {
                    letters: Cow::Borrowed("απο"),
                    counts: PrefixCounts::new(0, 8, 10).unwrap(),
                },
            ]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&[]),
        };
        let known = |rest: &str| matches!(rest, "λυω" | "ολλυω");
        let (len_lyo, _, insep_lyo) = prefixes
            .split_for(&greek, "απολυω", known)
            .expect("απολυω split");
        assert_eq!(len_lyo, 3);
        assert!(insep_lyo > 0.0);
        let (len_ollyo, _, insep_ollyo) = prefixes
            .split_for(&greek, "απολλυω", known)
            .expect("απολλυω split");
        assert_eq!(len_ollyo, 2);
        assert!(insep_ollyo > 0.0);
        // Even without a listed base, `απο + ικεω` defers to elided `απ + οικεω`.
        let (len_oikeo, _, insep_oikeo) =
            prefixes.split_in(&greek, "αποικεω").expect("αποικεω split");
        assert_eq!(len_oikeo, 2);
        assert!(insep_oikeo > 0.0);
        assert_eq!(prefixes.split_in(&greek, "απολυω").map(|s| s.0), Some(3));
        assert!(prefixes.split_in(&greek, "απλοω").is_none());
    }

    #[test]
    fn kept_ignores_initial_only_breathing_when_checking_augment() {
        let greek = Orthography {
            vowels: "αεηιουωἀἐἠἰὀὐὠ",
            stress_marks: "\u{301}\u{342}",
            stressed: &[
                ('ά', 'α', 0),
                ('ἄ', 'ἀ', 0),
                ('ή', 'η', 0),
                ('ῆ', 'η', 1),
                ('ἦ', 'ἠ', 1),
            ],
            prosody: Some(crate::Prosody {
                diphthongs: &[],
                hiatus: "",
                long: "ηω",
                short_finals: &[],
                short_endings: &[],
                acute: 0,
                circumflex: 1,
            }),
            initial: "\u{313}\u{314}",
            ..Orthography::default()
        };
        let g: Grammar<'static, u8> = Grammar {
            orthography: greek,
            ..Grammar::bare(1)
        };
        let prefixes = Prefixes {
            prefixes: Cow::Borrowed(&[]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&[]),
        };
        // Unaugmented `ἀπ + ἄγε` drops the stem's initial breathing inside the
        // compound (`rest` starts with `α`, `form` starts with `ἀ`): NOT
        // augmented, so recessive accent recedes onto the prefix (`ἄπαγε`).
        assert_eq!(
            g.kept(&prefixes, "απ", "ἀπ", "αγω", "ἄγε", 0, false),
            "ἄπαγε"
        );
        // Truly augmented `ἀπ + ἦγε` (`η != α`) blocks recession onto the prefix.
        assert_eq!(
            g.kept(&prefixes, "απ", "ἀπ", "αγω", "ἦγε", 0, false),
            "ἀπῆγε"
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn prefix_counts_before_vowel_serde_round_trip() {
        let plain = PrefixCounts::new(1, 4, 10).unwrap();
        let plain_json = serde_json::to_string(&plain).unwrap();
        assert!(
            !plain_json.contains("before_vowel"),
            "false before_vowel must be omitted: {plain_json}"
        );
        let decoded_plain: PrefixCounts = serde_json::from_str(&plain_json).unwrap();
        assert_eq!(decoded_plain, plain);
        assert!(!decoded_plain.is_before_vowel());
        // Legacy JSON without the `before_vowel` field defaults to `false`.
        let legacy: PrefixCounts =
            serde_json::from_str(r#"{"separable":0,"inseparable":5,"words":7}"#).unwrap();
        assert!(!legacy.is_before_vowel());

        let prevoc = plain.before_vowel();
        let prevoc_json = serde_json::to_string(&prevoc).unwrap();
        assert!(
            prevoc_json.contains(r#""before_vowel":true"#),
            "true before_vowel must serialize: {prevoc_json}"
        );
        let decoded_prevoc: PrefixCounts = serde_json::from_str(&prevoc_json).unwrap();
        assert_eq!(decoded_prevoc, prevoc);
        assert!(decoded_prevoc.is_before_vowel());
    }

    #[test]
    fn prefixed_root_strips_longest_prefix_and_respects_order_and_min_stem() {
        let marks = Marks {
            rules: crate::choice! { starts { "|u" => ['u' 10] } listed {} },
            roots: Cow::Borrowed(&[(Cow::Borrowed("excuso"), 'u')]),
            prefixed: Cow::Borrowed(&[(Cow::Borrowed("cuso"), 'ū'), (Cow::Borrowed("duro"), 'ū')]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[
                Cow::Borrowed("sub"),
                Cow::Borrowed("ex"),
                Cow::Borrowed("re"),
                Cow::Borrowed("su"),
            ]),
        };
        assert_eq!(marks.check(), Ok(()));
        // `Root::Start` takes precedence over `Root::Prefixed` when both match.
        assert_eq!(marks.root("excuso", 3), Some((Root::Start, 'u')));
        // `recuso` has no `Start` match, so `Root::Prefixed` strips `"re"` -> `"cuso"`.
        assert_eq!(marks.root("recuso", 3), Some((Root::Prefixed, 'ū')));
        // `subduro` strips `"sub"` (leaving `"duro"`, len 4 >= MIN_PREFIXED_STEM).
        assert_eq!(marks.root("subduro", 4), Some((Root::Prefixed, 'ū')));
        // Too-short remaining stem (`"re" + "duo"` has len 3 < 4) does not fire.
        assert_eq!(marks.root("reduo", 3), None);
        // Validation rejects unsorted, duplicate, or empty `prefixes`, and unsorted `prefixed`.
        let mut bad = marks.clone();
        bad.prefixes = Cow::Borrowed(&[Cow::Borrowed("ex"), Cow::Borrowed("sub")]);
        assert_eq!(bad.check(), Err(Invalid::Marks));
        bad.prefixes = Cow::Borrowed(&[Cow::Borrowed("re"), Cow::Borrowed("re")]);
        assert_eq!(bad.check(), Err(Invalid::Marks));
        bad.prefixes = Cow::Borrowed(&[Cow::Borrowed("")]);
        assert_eq!(bad.check(), Err(Invalid::Marks));
        bad.prefixes = marks.prefixes.clone();
        bad.prefixed = Cow::Borrowed(&[(Cow::Borrowed("duro"), 'ū'), (Cow::Borrowed("cuso"), 'ū')]);
        assert_eq!(bad.check(), Err(Invalid::Marks));
        // Non-empty `prefixed` with empty `prefixes` is rejected.
        let mut mismatched = marks.clone();
        mismatched.prefixes = Cow::Borrowed(&[]);
        assert_eq!(mismatched.check(), Err(Invalid::Marks));
    }

    #[test]
    fn prefixed_root_commits_to_longest_prefix_without_falling_through() {
        // Nested prefixes `["con", "co"]`: `"conligo"` commits to `"con"` -> `"ligo"`.
        // Even though `"nligo"` is in `prefixed`, it must NOT fall through to `"co"`.
        let marks = Marks {
            rules: crate::choice! { starts { "|i" => ['i' 10] } listed {} },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[(Cow::Borrowed("duro"), 'ū'), (Cow::Borrowed("nligo"), 'ī')]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[Cow::Borrowed("con"), Cow::Borrowed("co")]),
        };
        assert_eq!(marks.check(), Ok(()));
        // `"conligo"` (`'i'` at index 4) misses `"ligo"` and does NOT fall through to `"co"`.
        assert_eq!(marks.root("conligo", 4), None);
        // `"conduro"` commits to `"con"` -> `"duro"` and hits.
        assert_eq!(marks.root("conduro", 4), Some((Root::Prefixed, 'ū')));
        // `"conligo"` when querying inside the longer prefix (`i = 2`) also returns `None`.
        assert_eq!(marks.root("conligo", 2), None);
    }

    #[test]
    fn prefixed_root_uses_char_counts_for_multibyte_utf8_prefixes() {
        // `"пере"` is 4 chars / 8 bytes; `"ἀπο"` is 3 chars / 7 bytes.
        // Byte lengths exceed char counts and exceed `MIN_PREFIXED_STEM`.
        let marks = Marks {
            rules: crate::choice! { starts { "|α" => ['α' 10] } listed {} },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[(Cow::Borrowed("βαλλ"), 'ᾱ'), (Cow::Borrowed("несу"), 'ё')]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[Cow::Borrowed("пере"), Cow::Borrowed("ἀπο")]),
        };
        assert_eq!(marks.check(), Ok(()));
        // `"ἀποβαλλ"` = 3-char prefix `"ἀπο"` + 4-char stem `"βαλλ"`, `'α'` at char index 4.
        assert_eq!(marks.root("ἀποβαλλ", 4), Some((Root::Prefixed, 'ᾱ')));
        // `"перенесу"` = 4-char prefix `"пере"` + 4-char stem `"несу"`, `'е'` at char index 5.
        assert_eq!(marks.root("перенесу", 5), Some((Root::Prefixed, 'ё')));
        // 3-char stem `"нес"` (6 bytes >= 4 bytes, but 3 chars < `MIN_PREFIXED_STEM`) must not fire.
        assert_eq!(marks.root("перенес", 5), None);
    }

    #[test]
    fn restore_without_start_skips_word_initial_anchor_rules() {
        let latin = Orthography {
            vowels: "aeiouēī",
            folded: &[('ē', 'e'), ('ī', 'i')],
            ..Orthography::default()
        };
        // `#h|ilo` -> long `ī`, while medial `|ilo` -> short `i`.
        let marks = Marks {
            rules: crate::choice! {
                starts {
                    "#h|ilo" => ['ī' 20],
                    "|i" => ['i' 20],
                }
                listed {}
            },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[]),
        };
        assert_eq!(marks.check(), Ok(()));
        assert_eq!(restore(&latin, &marks, 1.0, "hilo", "hilo").0, "hīlo");
        assert_eq!(
            restore_without_start(&latin, &marks, 1.0, "hilo", "hilo").0,
            "hilo"
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn marks_prefixed_and_prefixes_serde_round_trip() {
        let marks = Marks {
            rules: crate::choice! { starts { "|u" => ['u' 10] } listed {} },
            roots: Cow::Borrowed(&[]),
            prefixed: Cow::Borrowed(&[(Cow::Borrowed("cuso"), 'ū')]),
            short: Cow::Borrowed(&[]),
            inner: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[Cow::Borrowed("sub"), Cow::Borrowed("re")]),
        };
        let json = serde_json::to_string(&marks).unwrap();
        let back: Marks<'static> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, marks);
        // Non-empty `prefixed` without `prefixes` is rejected on deserialization.
        let missing_prefixes = json.replace(r#","prefixes":["sub","re"]"#, "");
        assert!(serde_json::from_str::<Marks<'static>>(&missing_prefixes).is_err());
        // Legacy JSON lacking `prefixed`/`prefixes` deserializes cleanly.
        let bare = Marks {
            prefixed: Cow::Borrowed(&[]),
            prefixes: Cow::Borrowed(&[]),
            ..marks
        };
        let bare_json = serde_json::to_string(&bare).unwrap();
        assert!(!bare_json.contains("prefixed") && !bare_json.contains("prefixes"));
        let decoded: Marks<'static> = serde_json::from_str(&bare_json).unwrap();
        assert_eq!(decoded, bare);
    }

    #[test]
    fn unjoin_in_and_join_in_handle_folded_marks_and_prefix_spelling() {
        let mut folded = vec![
            ('ἀ', 'α'),
            ('ἐ', 'ε'),
            ('ῐ', 'ι'),
            ('ῑ', 'ι'),
            ('ᾰ', 'α'),
            ('ᾱ', 'α'),
            ('ῠ', 'υ'),
            ('ῡ', 'υ'),
        ];
        folded.sort_by_key(|e| e.0);
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αεηιουωἀἐᾰᾱῐῑῠῡ",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &folded,
            prosody: None,
            initial: "\u{313}\u{314}",
        };
        let prefixes = Prefixes {
            prefixes: Cow::Borrowed(&[]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&[
                (
                    Cow::Borrowed("επ"),
                    Cow::Borrowed("ἀ"),
                    Cow::Borrowed("ἐπᾰ"),
                ),
                (
                    Cow::Borrowed("κατα"),
                    Cow::Borrowed("ἐ"),
                    Cow::Borrowed("κᾰτε"),
                ),
                (
                    Cow::Borrowed("συν"),
                    Cow::Borrowed("ἐ"),
                    Cow::Borrowed("σῠνε"),
                ),
            ]),
        };
        // `unjoin_in` matches bare `κατε` against breve junction `κᾰτε` and bare `κατα` against `κᾰτᾰ`.
        assert_eq!(
            prefixes.unjoin_in(&greek, "κατα", "κᾰτᾰ", "κατελεγον"),
            Some("ἐλεγον".to_string())
        );
        assert_eq!(
            prefixes.unjoin_in(&greek, "κατα", "κᾰτᾰ", "καταλεγω"),
            Some("λεγω".to_string())
        );
        assert_eq!(
            prefixes.unjoin_in(&greek, "κατα", "κᾰτᾰ", "ἐκαθαριζον"),
            None
        );

        // `join_in` preserves bare vs breve prefix letters while taking altered junction letters,
        // and returns the exact byte offset of `tail` (`front.len()`) even when UTF-8 lengths differ.
        let (joined, rest_at) = prefixes.join_in(&greek, "κατα", "κατα", "ἐλεγον");
        assert_eq!(joined, "κατελεγον");
        assert_eq!(rest_at, "κατε".len());
        assert_eq!(&joined[rest_at..], "λεγον");
        let (joined, rest_at) = prefixes.join_in(&greek, "κατα", "κᾰτᾰ", "ἐλεγον");
        assert_eq!(joined, "κᾰτελεγον");
        assert_eq!(rest_at, "κᾰτε".len());
        assert_eq!(&joined[rest_at..], "λεγον");
        // Assimilated prefix `σῠσ`/`συσ` using `συν`'s junction preserves `ῠ`/`υ` and restores `ν`.
        let (joined, rest_at) = prefixes.join_in(&greek, "συν", "σῠσ", "ἐσῳζον");
        assert_eq!(joined, "σῠνεσῳζον");
        assert_eq!(rest_at, "σῠνε".len());
        assert_eq!(&joined[rest_at..], "σῳζον");
        let (joined, rest_at) = prefixes.join_in(&greek, "συν", "συσ", "ἐσῳζον");
        assert_eq!(joined, "συνεσῳζον");
        assert_eq!(rest_at, "συνε".len());
        assert_eq!(&joined[rest_at..], "σῳζον");
        // Junction longer than `prefix` (`ἐπ` + `ἀ` -> `ἐπᾰ`) keeps the junction's added breve.
        let (joined, rest_at) = prefixes.join_in(&greek, "επ", "ἐπ", "ἀνελυον");
        assert_eq!(joined, "ἐπᾰνελυον");
        assert_eq!(rest_at, "ἐπᾰ".len());
        assert_eq!(&joined[rest_at..], "νελυον");

        // `unjoin_in` prefers an exact junction match over a same-length folded match.
        let tie_prefixes = Prefixes {
            prefixes: Cow::Borrowed(&[]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&[
                (Cow::Borrowed("π"), Cow::Borrowed("ᾰ"), Cow::Borrowed("πᾰ")),
                (Cow::Borrowed("π"), Cow::Borrowed("ᾱ"), Cow::Borrowed("πᾱ")),
            ]),
        };
        assert_eq!(
            tie_prefixes.unjoin_in(&greek, "π", "π", "πᾰγω"),
            Some("ᾰγω".to_string())
        );
        assert_eq!(
            tie_prefixes.unjoin_in(&greek, "π", "π", "πᾱγω"),
            Some("ᾱγω".to_string())
        );
    }

    #[test]
    fn split_with_junction_handles_geminate_assimilation_and_zero_separable() {
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αεηιουω",
            stress_marks: "",
            stressed: &[],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &[],
            prosody: None,
            initial: "\u{313}\u{314}",
        };
        let junctions = &[
            (
                Cow::Borrowed("συμ"),
                Cow::Borrowed("ἐ"),
                Cow::Borrowed("σῠνε"),
            ),
            (
                Cow::Borrowed("συν"),
                Cow::Borrowed("ἐ"),
                Cow::Borrowed("σῠνε"),
            ),
        ];
        let prefixes = Prefixes {
            prefixes: Cow::Owned(vec![
                Prefix {
                    letters: Cow::Borrowed("συμ"),
                    counts: PrefixCounts::new(0, 14, 14).unwrap(),
                },
                Prefix {
                    letters: Cow::Borrowed("συν"),
                    counts: PrefixCounts::new(0, 23, 27).unwrap(),
                },
            ]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(junctions),
        };
        // Geminate `συσ+σωζω` matches productive `συ-` family when `σωζω` is a known base,
        // picking the parent with highest inseparable count (`συν` over `συμ`) deterministically.
        let split = prefixes
            .split_with_junction(&greek, "συσσωζω", |r| r == "σωζω")
            .expect("geminate assimilation must split συσ+σωζω");
        assert_eq!(split.0, 3);
        assert_eq!(split.1, 0.0);
        assert!(split.2 > 0.8);
        assert_eq!(split.3, Some("συν"));
        // Ties in inseparable count break lexicographically regardless of slice order.
        let tied = Prefixes {
            prefixes: Cow::Owned(vec![
                Prefix {
                    letters: Cow::Borrowed("συν"),
                    counts: PrefixCounts::new(0, 14, 14).unwrap(),
                },
                Prefix {
                    letters: Cow::Borrowed("συμ"),
                    counts: PrefixCounts::new(0, 14, 14).unwrap(),
                },
            ]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(junctions),
        };
        let tied_split = tied
            .split_with_junction(&greek, "συσσωζω", |r| r == "σωζω")
            .expect("tied geminate split");
        assert_eq!(tied_split.3, Some("συμ"));
        // Explicit `Separation::Neither` in `listed` ALWAYS overrides geminate splitting.
        let excepted = Prefixes {
            listed: Cow::Borrowed(&[(Cow::Borrowed("συσσωζω"), Separation::Neither)]),
            ..prefixes.clone()
        };
        let exc_split = excepted
            .split_with_junction(&greek, "συσσωζω", |r| r == "σωζω")
            .expect("listed exception still returns split tuple");
        assert_eq!(exc_split.1, 0.0);
        assert_eq!(exc_split.2, 0.0);
        // `before_vowel` parents must NEVER license consonant-initial geminate splitting.
        let bv_parents = Prefixes {
            prefixes: Cow::Owned(vec![
                Prefix {
                    letters: Cow::Borrowed("συμ"),
                    counts: PrefixCounts::new(0, 14, 14).unwrap().before_vowel(),
                },
                Prefix {
                    letters: Cow::Borrowed("συν"),
                    counts: PrefixCounts::new(0, 23, 27).unwrap().before_vowel(),
                },
            ]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(junctions),
        };
        assert!(
            bv_parents
                .split_with_junction(&greek, "συσσωζω", |r| r == "σωζω")
                .is_none()
        );
        // Without a known base, geminate assimilation does not fire.
        assert!(
            prefixes
                .split_with_junction(&greek, "συσσωζω", |_| false)
                .is_none()
        );
        // Direct match in an inseparable-only system assigns zero separable weight.
        let direct = prefixes
            .split_with_junction(&greek, "συνλεγω", |_| false)
            .expect("direct συν split");
        assert_eq!(direct.1, 0.0);
        assert_eq!(direct.3, None);
    }

    #[test]
    fn kept_restores_stem_initial_length_mark_stripped_by_breathing() {
        let mut folded = vec![
            ('ἀ', 'α'),
            ('ἐ', 'ε'),
            ('ἠ', 'η'),
            ('ἱ', 'ι'),
            ('ᾰ', 'α'),
            ('ᾱ', 'α'),
            ('ῐ', 'ι'),
            ('ῑ', 'ι'),
        ];
        folded.sort_by_key(|e| e.0);
        let greek = Orthography {
            case: Some(&[]),
            vowels: "αεηιουωἀἐἠἱᾰᾱῐῑ",
            stress_marks: "\u{301}\u{342}",
            stressed: &[
                ('ά', 'α', 0),
                ('ἄ', 'ἀ', 0),
                ('ή', 'η', 0),
                ('ῆ', 'η', 1),
                ('ἦ', 'ἠ', 1),
            ],
            implicit: "",
            dropped: "",
            mark_monosyllables: false,
            folded: &folded,
            prosody: Some(crate::Prosody {
                diphthongs: &[],
                hiatus: "",
                long: "ηωᾱῑ",
                short_finals: &[],
                short_endings: &[],
                acute: 0,
                circumflex: 1,
            }),
            initial: "\u{313}\u{314}",
        };
        let prefixes = Prefixes {
            prefixes: Cow::Borrowed(&[]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&[]),
        };
        let g: Grammar<'_, u8> = Grammar {
            orthography: greek,
            ..Grammar::bare(1)
        };
        // Unaugmented base form `ἀνελυον` behind `ἀντ` + `ᾰναλυω`: restores `ᾰ` -> `ἀντᾰνελυον`.
        assert_eq!(
            g.kept(&prefixes, "αντ", "ἀντ", "ᾰναλυω", "ἀνελυον", 0, false),
            "ἀντᾰνελυον"
        );
        // Unaugmented base form `ἱεμεν` behind `ἀφ` + `ῑημι`: restores `ῑ` -> `ἀφῑεμεν`.
        assert_eq!(
            g.kept(&prefixes, "αφ", "ἀφ", "ῑημι", "ἱεμεν", 0, false),
            "ἀφῑεμεν"
        );
        // Accented `ᾰ̓́γε` behind `ἀπ` + `ᾰγω`: restores `ᾰ` AND allows recessive
        // accent onto the prefix (`ἄπᾰγε`, NOT blocked as augmented).
        assert_eq!(
            g.kept(&prefixes, "απ", "ἀπ", "ᾰγω", "ᾰ̓́γε", 0, false),
            "ἄπᾰγε"
        );
        // Truly augmented `ἦγε` behind `ἀπ` + `ᾰγω`: leaves `η` untouched and blocks recession.
        assert_eq!(
            g.kept(&prefixes, "απ", "ἀπ", "ᾰγω", "ἦγε", 0, false),
            "ἀπῆγε"
        );
        // Bare vowel (no breathing mark) must NOT be overwritten by `rest`'s length mark.
        assert_eq!(
            g.kept(&prefixes, "απ", "ἀπ", "ᾰγω", "αγε", 0, false),
            "ἀπαγε"
        );
        assert!(
            !g.kept(&prefixes, "απ", "ἀπ", "ᾰγω", "άγε", 0, false)
                .contains('ᾰ')
        );
    }
}
