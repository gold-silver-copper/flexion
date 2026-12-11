//! How a letter typed without its mark is written (vowel length): the
//! language's marks rules, learned from its lemmas, and its roots, learned
//! from every form of its words (see [`flexion::Marks`]). Learned once for
//! a language, from every part of speech's words: a root's length shown in
//! one part of speech's word (`iūdicō`) tells it in another's (`iūdex`).

use crate::choose::Settings;
use crate::{HashMap, HashSet};
use flexion::{Orthography, Root};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

/// A word as the roots read it: every spelling its forms write.
#[derive(Debug, Clone)]
pub struct Voter<'p> {
    /// The word whose vote it casts, numbered: its own, or that of the word
    /// a form-of page is a form of (Latin `abditus` votes with `abdō`), so
    /// that each word votes once.
    pub owner: usize,
    /// Its part of speech.
    pub part: &'p str,
    /// Its lemma's key and spelling.
    pub key: String,
    pub lemma: String,
    /// Every spelling of its forms, once each.
    pub spellings: Vec<String>,
}

/// A language's marks model, and how its roots did per part of speech on
/// half the words, learned from the other half (see `check`).
#[derive(Debug, Clone)]
pub struct LanguageMarks {
    pub marks: flexion::Marks<'static>,
    /// Per part of speech and kind of root, the lemmas the roots of that
    /// kind spelled right where the rules alone didn't, and those they
    /// spelled wrong where the rules alone didn't.
    pub checked: Vec<(String, Root, u32, u32)>,
}

impl LanguageMarks {
    /// The parts of speech a kind of root misleads, spelling a lemma wrong
    /// for every two it spells right, or more: they take none of that
    /// kind.
    pub fn rootless(&self) -> impl Iterator<Item = (&str, Root)> {
        (self.checked.iter())
            .filter(|(_, _, fixed, broken)| *broken > 0 && *fixed <= 2 * broken)
            .map(|(part, kind, _, _)| (part.as_str(), *kind))
    }

    /// The marks part of speech `part` reads.
    pub fn of(&self, part: &str) -> flexion::Marks<'static> {
        let kept = |kind: Root, roots: &flexion::Roots<'static>| {
            if self.rootless().any(|r| r == (part, kind)) {
                Cow::Borrowed(&[][..])
            } else {
                roots.clone()
            }
        };
        let prefixed = kept(Root::Prefixed, &self.marks.prefixed);
        let prefixes = if prefixed.is_empty() {
            Cow::Borrowed(&[][..])
        } else {
            self.marks.prefixes.clone()
        };
        flexion::Marks {
            rules: self.marks.rules.clone(),
            roots: kept(Root::Start, &self.marks.roots),
            prefixed,
            short: kept(Root::Short, &self.marks.short),
            inner: kept(Root::Inner, &self.marks.inner),
            prefixes,
        }
    }
}

/// The marks model of `words` (key, lemma letters, part of speech) and
/// `voters`: the rules from every letter of the lemmas that a mark could
/// stand on, by the letters around it; the roots from every spelling of the
/// voters. `None` where no lemma writes a mark.
pub fn learn(
    orthography: &Orthography<'_>,
    words: &[(&str, &str, &str)],
    voters: &[Voter<'_>],
    settings: Settings,
) -> Option<LanguageMarks> {
    let (rules, marked) = rules(orthography, words, settings);
    if !marked {
        return None;
    }
    let voter_refs: Vec<&Voter<'_>> = voters.iter().collect();
    let prefixes = mine_prefixes(orthography, &voter_refs);
    let Listed([roots, prefixed, short, inner]) = roots_with_prefixes(
        orthography,
        voters.iter(),
        &rules,
        &prefixes,
        settings.smoothing,
    );
    let prefixes = if prefixed.is_empty() {
        Cow::Borrowed(&[][..])
    } else {
        Cow::Owned(prefixes)
    };
    Some(LanguageMarks {
        marks: flexion::Marks {
            rules,
            roots: Cow::Owned(roots),
            prefixed: Cow::Owned(prefixed),
            short: Cow::Owned(short),
            inner: Cow::Owned(inner),
            prefixes,
        },
        checked: check(orthography, words, voters, settings),
    })
}

/// A letter of a word a mark could stand on.
struct Letter<'w> {
    /// Its word's letters, the word's ends written, and where it is in
    /// them.
    word: &'w [char],
    at: usize,
    /// How the word writes it.
    written: char,
    /// The ways the rules kept so far write it, each with how likely.
    told: Vec<(char, f64)>,
    /// Too few words share the letters after it for a rule reading more of
    /// them.
    alone: bool,
}

/// The marks rules of `words` (see [`flexion::Marks`]), and whether any
/// word writes a mark. Every context of a letter a mark could stand on is a
/// rule to keep or not, from the contexts that read least (see
/// [`flexion::Marks::shapes`]). One that `settings.min_gain` letters or
/// more have is kept if it pays for itself (minimum description length):
/// telling each of its letters by its own counts (without that letter, so a
/// rule keeps only what it says of letters it hasn't seen), leaning on what
/// the rules kept before it tell of that letter, saves more bits than the
/// rule costs. A rule is so judged on the very letters it would tell,
/// against what tells each of them now, whichever rules those are: a
/// context that reads more than another is no better for it. A word with
/// [`flexion::MARK_AT`] among its letters teaches nothing: its contexts
/// would be written as others reading other letters are.
fn rules(
    orthography: &Orthography<'_>,
    words: &[(&str, &str, &str)],
    settings: Settings,
) -> (flexion::Choice<'static, char>, bool) {
    let markable = |c: char| orthography.folded.iter().any(|e| e.1 == c);
    let words: Vec<&(&str, &str, &str)> = (words.iter())
        .filter(|w| !w.0.contains(flexion::MARK_AT))
        .collect();
    let ended: Vec<Vec<char>> = (words.iter())
        .map(|w| {
            std::iter::once(flexion::WORD_END)
                .chain(w.0.chars())
                .chain([flexion::WORD_END])
                .collect()
        })
        .collect();
    let mut letters: Vec<Letter<'_>> = Vec::new();
    let mut marked = false;
    for (&&(key, spelled, _), word) in words.iter().zip(&ended) {
        for (i, (k, written)) in key.chars().zip(spelled.chars()).enumerate() {
            if markable(k) {
                marked |= written != k;
                letters.push(Letter {
                    word,
                    at: i + 1,
                    written,
                    told: Vec::new(),
                    alone: false,
                });
            }
        }
    }
    let of = |dist: &[(char, f64)], l: char| dist.iter().find(|e| e.0 == l).map_or(0.0, |e| e.1);
    let mut rules: Vec<flexion::Rule<'static, char>> = Vec::new();
    for shape in flexion::Marks::shapes() {
        // The letters each context of this shape has.
        let mut sharing: HashMap<String, Vec<usize>> = HashMap::default();
        for (n, l) in letters.iter().enumerate().filter(|(_, l)| !l.alone) {
            if let Some(context) = flexion::Marks::context(l.word, l.at, shape) {
                sharing.entry(context).or_default().push(n);
            }
        }
        for (context, having) in sharing {
            let mut counts: BTreeMap<char, u32> = BTreeMap::new();
            for l in having.iter().filter_map(|&n| letters.get(n)) {
                *counts.entry(l.written).or_default() += 1;
            }
            let mut counts: Vec<(char, u32)> = counts.into_iter().collect();
            counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            // The letter alone, however written: the broadest rule, always
            // kept.
            if shape != (0, 0) {
                if having.len() < settings.min_gain as usize {
                    // Nor has any context holding this one more letters.
                    if shape.1 == 0 {
                        for &n in &having {
                            if let Some(l) = letters.get_mut(n) {
                                l.alone = true;
                            }
                        }
                    }
                    continue;
                }
                let saved: f64 = (having.iter().filter_map(|&n| letters.get(n)))
                    .map(|l| {
                        let without: Vec<(char, u32)> = (counts.iter())
                            .map(|&(m, n)| (m, n.saturating_sub(u32::from(m == l.written))))
                            .collect();
                        let now = flexion::blend(&without, &l.told, settings.smoothing);
                        let (now, was) = (of(&now, l.written), of(&l.told, l.written));
                        if now > 0.0 && was > 0.0 {
                            (now / was).log2()
                        } else {
                            0.0
                        }
                    })
                    .sum();
                // The letters it reads: its own and those around it.
                #[allow(clippy::cast_precision_loss)]
                let cost =
                    settings.rule_bits + settings.letter_bits * (shape.0 + shape.1 + 1) as f64;
                if saved < cost {
                    continue;
                }
            }
            for &n in &having {
                if let Some(l) = letters.get_mut(n) {
                    l.told = flexion::blend(&counts, &l.told, settings.smoothing);
                }
            }
            rules.push(flexion::Rule {
                ending: Cow::Owned(context),
                counts: Cow::Owned(counts),
                regular: false,
            });
        }
    }
    rules.sort_by(|a, b| a.ending.cmp(&b.ending));
    let rules = flexion::Choice {
        side: flexion::Side::Start,
        rules: Cow::Owned(rules),
        exceptions: Cow::Owned(Vec::new()),
        cues: Cow::Borrowed(&[]),
    };
    (rules, marked)
}

/// Minimum prefix length (in chars) for data-driven prefix mining.
const MIN_PREFIX_LEN: usize = 2;
/// Maximum prefix length (in chars) for data-driven prefix mining.
const MAX_PREFIX_LEN: usize = 6;
/// Minimum `(p + rest, rest)` training pairs in a part of speech to keep a prefix.
const MIN_PREFIX_PAIRS: u32 = 10;
/// Minimum productivity ratio (`pairs / words_starting_with_p >= 1 / 10 = 10%`)
/// in a part of speech: filters out high-frequency non-prefix clusters (`cl-`, `tr-`).
const MIN_PREFIX_RATE_DEN: u32 = 10;
/// Minimum stem-spelling agreement ratio (`17 / 20 = 85%`) for a mined prefix.
const MIN_PREFIX_AGREE_NUM: u32 = 17;
const MIN_PREFIX_AGREE_DEN: u32 = 20;

/// Discover length-preserving inseparable prefixes purely from `voters`:
/// prefixes of length `2..=6` chars where in some part of speech at least 10
/// `(p + rest, rest)` training pairs (`rest` >= [`flexion::MIN_PREFIXED_STEM`]
/// chars) exist, representing at least 10% of words starting with `p` in that
/// part of speech, and agreeing on stated markable stem vowels at `>= 85%`.
/// Returns prefixes sorted longest-first (ties lexicographically).
pub fn mine_prefixes(
    orthography: &Orthography<'_>,
    voters: &[&Voter<'_>],
) -> Vec<Cow<'static, str>> {
    let markable = |c: char| orthography.folded.iter().any(|e| e.1 == c);
    // Map unique `(part, key)` -> `Some(lemma)`, or `None` when homographs in
    // the same part of speech disagree on spelling.
    let mut by_part_key: BTreeMap<(&str, &str), Option<&str>> = BTreeMap::new();
    for v in voters {
        if v.key.contains(char::is_whitespace)
            || v.lemma.contains(char::is_whitespace)
            || v.key.chars().count() != v.lemma.chars().count()
        {
            continue;
        }
        by_part_key
            .entry((v.part, v.key.as_str()))
            .and_modify(|cur| {
                if *cur != Some(v.lemma.as_str()) {
                    *cur = None;
                }
            })
            .or_insert(Some(v.lemma.as_str()));
    }
    // Per `(part, prefix)`: `(starts, pairs, agree)`.
    let mut stats: BTreeMap<(&str, &str), (u32, u32, u32)> = BTreeMap::new();
    for (&(part, key), &lemma) in &by_part_key {
        let Some(lemma) = lemma else { continue };
        let k_idx: Vec<(usize, char)> = key.char_indices().collect();
        let n = k_idx.len();
        if n < MIN_PREFIX_LEN + flexion::MIN_PREFIXED_STEM {
            continue;
        }
        let l_chars: Vec<char> = lemma.chars().collect();
        for plen in MIN_PREFIX_LEN..=MAX_PREFIX_LEN {
            if n < plen + flexion::MIN_PREFIXED_STEM {
                break;
            }
            let Some(&(split_byte, _)) = k_idx.get(plen) else {
                break;
            };
            let (p, rest) = key.split_at(split_byte);
            let entry = stats.entry((part, p)).or_default();
            entry.0 += 1;
            let Some(Some(base_lemma)) = by_part_key.get(&(part, rest)).copied() else {
                continue;
            };
            let base_chars: Vec<char> = base_lemma.chars().collect();
            if base_chars.len() != n - plen {
                continue;
            }
            let mut compared = 0u32;
            let mut all_match = true;
            // Skip `j == 0`: `Root::Prefixed::span` never queries a stem's
            // first letter (`i >= 1`), and prefix-stem junctions alter index 0.
            for j in 1..base_chars.len() {
                let Some(&(_, k)) = k_idx.get(plen + j) else {
                    continue;
                };
                if !markable(k) {
                    continue;
                }
                let (Some(&wl), Some(&bl)) = (l_chars.get(plen + j), base_chars.get(j)) else {
                    continue;
                };
                let unstated = flexion::Marks::unstated(orthography, k);
                if (wl == k && unstated) || (bl == k && unstated) {
                    continue;
                }
                compared += 1;
                if wl != bl {
                    all_match = false;
                    break;
                }
            }
            if compared > 0 {
                entry.1 += 1;
                entry.2 += u32::from(all_match);
            }
        }
    }
    let kept: BTreeSet<&str> = stats
        .into_iter()
        .filter(|&(_, (starts, pairs, agree))| {
            pairs >= MIN_PREFIX_PAIRS
                && pairs.saturating_mul(MIN_PREFIX_RATE_DEN) >= starts
                && agree.saturating_mul(MIN_PREFIX_AGREE_DEN)
                    >= pairs.saturating_mul(MIN_PREFIX_AGREE_NUM)
        })
        .map(|((_, p), _)| p)
        .collect();
    let mut prefixes: Vec<Cow<'static, str>> = kept
        .into_iter()
        .map(|p| Cow::Owned(p.to_string()))
        .collect();
    prefixes.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    prefixes
}

/// Strip the longest matching prefix from `prefixes` off `letters` (whose
/// folded key is `key`), returning `(prefix_chars, rest_letters)` when `rest`
/// has at least [`flexion::MIN_PREFIXED_STEM`] characters.
fn strip_longest_prefix<'s>(
    key: &str,
    letters: &'s str,
    prefixes: &[Cow<'_, str>],
) -> Option<(usize, &'s str)> {
    if prefixes.is_empty()
        || letters.contains(char::is_whitespace)
        || key.contains(char::is_whitespace)
    {
        return None;
    }
    let key_chars = key.chars().count();
    if key_chars != letters.chars().count() {
        return None;
    }
    for p in prefixes {
        if key.strip_prefix(p.as_ref()).is_some() {
            let p_chars = p.chars().count();
            if key_chars.saturating_sub(p_chars) < flexion::MIN_PREFIXED_STEM {
                continue;
            }
            let split_byte = letters.char_indices().nth(p_chars).map(|(b, _)| b)?;
            return Some((p_chars, letters.get(split_byte..)?));
        }
    }
    None
}

/// The fewest words that write a root's letter for a root of `kind` to be
/// listed, and the share of those words that must write it one way: the
/// fewer letters a root holds, or the less it says where in the word they
/// are, the more it takes.
fn bar(kind: Root) -> (u32, f64) {
    match kind {
        Root::Start | Root::Prefixed => (2, 0.9),
        Root::Short => (3, 0.9),
        Root::Inner => (3, 1.0),
    }
}

/// The fewest headwords beginning with a root that tell it where the words
/// write its letter both ways (see [`roots`]).
const ROOT_LEMMAS: u32 = 2;

/// The roots of each kind (as [`Root::ALL`] has them), each sorted.
#[derive(Debug, Default, PartialEq)]
pub struct Listed(pub [Vec<(Cow<'static, str>, char)>; 4]);

impl Listed {
    /// The roots of each kind, as a marks model borrows them: all of them,
    /// or those of `only` one kind.
    fn tables(&self, only: Option<Root>) -> [&[(Cow<'static, str>, char)]; 4] {
        Root::ALL.map(|kind| {
            if only.is_none_or(|k| k == kind) {
                self.of(kind)
            } else {
                &[]
            }
        })
    }

    /// The roots of `kind`.
    pub fn of(&self, kind: Root) -> &[(Cow<'static, str>, char)] {
        let [start, prefixed, short, inner] = &self.0;
        match kind {
            Root::Start => start,
            Root::Prefixed => prefixed,
            Root::Short => short,
            Root::Inner => inner,
        }
    }
}

/// Each place a spelling may hold a root's letter: where, the letters
/// through it, its root of each kind (if the spelling has the letters to
/// hold it), and how the spelling writes the letter (`None`: its length
/// unstated). A phrase's words are other spellings' (`amātus sum`).
fn places(orthography: &Orthography<'_>, letters: &str) -> (String, Vec<Place>) {
    let key = orthography.key(letters);
    if letters.contains(char::is_whitespace) {
        return (key, Vec::new());
    }
    let markable = |c: char| orthography.folded.iter().any(|e| e.1 == c);
    let k: Vec<char> = key.chars().collect();
    let root = |kind: Root, n: usize| -> Option<String> {
        let (from, to) = kind.span(n, k.len())?;
        Some(k.get(from..to)?.iter().collect())
    };
    let places = (k.iter().zip(letters.chars()).enumerate())
        .filter(|&(n, (&c, _))| n >= 1 && markable(c))
        .filter_map(|(n, (&c, l))| {
            Some(Place {
                at: n,
                through: k.get(..=n)?.iter().collect(),
                roots: [
                    root(Root::Start, n),
                    root(Root::Short, n),
                    root(Root::Inner, n),
                ],
                letter: (l != c || !flexion::Marks::unstated(orthography, c)).then_some(l),
            })
        })
        .collect();
    (key, places)
}

/// The roots the marks `rules` don't tell (see [`flexion::Root`]): the
/// letters of the voters' spellings around a letter that may take a mark,
/// as each kind of root reads them, whose words (each once, as many as the
/// kind's `bar` asks; a bare letter whose length is unstated none, nor a
/// word whose forms write the letter both ways) write that letter one way,
/// the share of them the bar asks. Where they don't decide a word's
/// beginning through two letters past the letter, the voters' lemmas
/// beginning so do, each spelling once, all one way: one lemma tells the
/// root of the words made from it (`fallāx`, `fallācia`), unless the words
/// write the letter both ways, where it takes `ROOT_LEMMAS` (a verb's
/// participles the dictionary lists as headwords of their own tell its
/// root, `perstīllō`, `perstīllāns`).
/// Listed where the rules write the letter otherwise in one of those
/// spellings. Passes no mined prefixes, leaving [`Root::Prefixed`] empty (see
/// [`roots_with_prefixes`]).
pub fn roots<'v, 'p: 'v>(
    orthography: &Orthography<'_>,
    voters: impl Iterator<Item = &'v Voter<'p>>,
    rules: &flexion::Choice<'_, char>,
    smoothing: f32,
) -> Listed {
    roots_with_prefixes(orthography, voters, rules, &[], smoothing)
}

/// Like [`roots`], additionally voting on prefix-stripped stems
/// ([`Root::Prefixed`]) using mined `prefixes`.
pub fn roots_with_prefixes<'v, 'p: 'v>(
    orthography: &Orthography<'_>,
    voters: impl Iterator<Item = &'v Voter<'p>>,
    rules: &flexion::Choice<'_, char>,
    prefixes: &[Cow<'_, str>],
    smoothing: f32,
) -> Listed {
    let mut voters: Vec<&Voter<'_>> = voters.collect();
    voters.sort_by_key(|v| v.owner);
    let has_prefixes = !prefixes.is_empty();
    let base_kinds = [Root::Start, Root::Short, Root::Inner];
    // How many words write each root's letter each way. A word whose forms
    // beginning with the same letters write the letter both ways casts no
    // vote on it: its length goes with the ending, not the root (`saliō`,
    // `salīmus`; `stat`, `stātō`).
    let mut votes: HashMap<(Root, String), BTreeMap<char, u32>> = HashMap::default();
    // The roots whose letter the words write both ways.
    let mut split: HashSet<(Root, String)> = HashSet::default();
    for word in voters.chunk_by(|a, b| a.owner == b.owner) {
        let mut ways: HashMap<(bool, String), BTreeSet<char>> = HashMap::default();
        let mut mine: BTreeSet<(Root, String, bool, String, char)> = BTreeSet::new();
        for s in word.iter().flat_map(|v| &v.spellings) {
            let (key, ps) = places(orthography, s);
            let stripped = strip_longest_prefix(&key, s, prefixes);
            // Already-prefixed words cast their stripped-stem vote below;
            // skip their unstripped simplex vote so `PREFIXED_ROOTS` does not
            // duplicate `ROOTS` with prefixed beginnings.
            let simplex_ok = has_prefixes
                && stripped.is_none()
                && key.chars().count() >= flexion::MIN_PREFIXED_STEM
                && !key.contains(char::is_whitespace);
            for place in ps {
                let Some(letter) = place.letter else { continue };
                ways.entry((false, place.through.clone()))
                    .or_default()
                    .insert(letter);
                if simplex_ok && let Some(ref start_root) = place.roots[0] {
                    mine.insert((
                        Root::Prefixed,
                        start_root.clone(),
                        false,
                        place.through.clone(),
                        letter,
                    ));
                }
                for (kind, root) in base_kinds.into_iter().zip(place.roots) {
                    if let Some(root) = root {
                        mine.insert((kind, root, false, place.through.clone(), letter));
                    }
                }
            }
            if let Some((_, rest)) = stripped {
                for place in places(orthography, rest).1 {
                    let Some(letter) = place.letter else { continue };
                    ways.entry((true, place.through.clone()))
                        .or_default()
                        .insert(letter);
                    if let Some(start_root) = place.roots[0].as_ref() {
                        mine.insert((
                            Root::Prefixed,
                            start_root.clone(),
                            true,
                            place.through.clone(),
                            letter,
                        ));
                    }
                }
            }
        }
        let mut by_root: HashMap<(Root, String), (BTreeSet<char>, bool)> = HashMap::default();
        for (kind, root, stripped, through, l) in mine {
            let (ls, conflict) = by_root.entry((kind, root)).or_default();
            if ways.get(&(stripped, through)).is_some_and(|w| w.len() == 1) {
                ls.insert(l);
            } else {
                *conflict = true;
            }
        }
        for ((kind, root), (ls, conflict)) in by_root {
            if !conflict
                && ls.len() == 1
                && let Some(&l) = ls.first()
            {
                *votes.entry((kind, root)).or_default().entry(l).or_default() += 1;
            } else {
                split.insert((kind, root));
            }
        }
    }
    let mut decided: HashMap<(Root, String), char> = HashMap::default();
    for (root, ways) in votes {
        let (words, share) = bar(root.0);
        let total: u32 = ways.values().sum();
        let Some((&l, &n)) = ways.iter().max_by_key(|w| *w.1) else {
            continue;
        };
        if total >= words && f64::from(n) >= share * f64::from(total) {
            decided.insert(root, l);
        } else if ways.len() > 1 {
            split.insert(root);
        }
    }
    let spelled: BTreeSet<&str> = voters.iter().map(|v| v.lemma.as_str()).collect();
    let mut seen: HashMap<(Root, String), BTreeMap<char, u32>> = HashMap::default();
    for s in spelled {
        let (key, ps) = places(orthography, s);
        let stripped = strip_longest_prefix(&key, s, prefixes);
        let simplex_ok = has_prefixes
            && stripped.is_none()
            && key.chars().count() >= flexion::MIN_PREFIXED_STEM
            && !key.contains(char::is_whitespace);
        for place in ps {
            let [start, ..] = place.roots;
            if let (Some(root), Some(l)) = (start, place.letter) {
                if simplex_ok {
                    let pre = (Root::Prefixed, root.clone());
                    if !decided.contains_key(&pre) {
                        *seen.entry(pre).or_default().entry(l).or_default() += 1;
                    }
                }
                let root = (Root::Start, root);
                if !decided.contains_key(&root) {
                    *seen.entry(root).or_default().entry(l).or_default() += 1;
                }
            }
        }
        if let Some((_, rest)) = stripped {
            for place in places(orthography, rest).1 {
                let [start, ..] = place.roots;
                if let (Some(root), Some(l)) = (start, place.letter) {
                    let root = (Root::Prefixed, root);
                    if !decided.contains_key(&root) {
                        *seen.entry(root).or_default().entry(l).or_default() += 1;
                    }
                }
            }
        }
    }
    decided.extend(seen.into_iter().filter_map(|(root, ways)| {
        match ways.len() {
            1 => ways
                .into_iter()
                .find(|w| w.1 >= ROOT_LEMMAS || !split.contains(&root))
                .map(|w| (root, w.0)),
            _ => None,
        }
    }));
    // The spellings a decided root reads (and where), as the rules alone
    // write them; simplex `Root::Prefixed` stems are tested with
    // `word_start = false` (skipping `#`-anchored rules) to match lookup
    // behind a prefix.
    let mut read: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for v in &voters {
        for s in v.spellings.iter().chain(std::iter::once(&v.lemma)) {
            let (key, ps) = places(orthography, s);
            let stripped = strip_longest_prefix(&key, s, prefixes);
            let simplex_ok = has_prefixes
                && stripped.is_none()
                && key.chars().count() >= flexion::MIN_PREFIXED_STEM
                && !key.contains(char::is_whitespace);
            let mut mine: Vec<_> = Vec::new();
            let mut simplex_prefixed: Vec<_> = Vec::new();
            for p in ps {
                if simplex_ok
                    && let Some(ref start_root) = p.roots[0]
                    && let Some((root, &letter)) =
                        decided.get_key_value(&(Root::Prefixed, start_root.clone()))
                {
                    simplex_prefixed.push((p.at, root, letter));
                }
                for (kind, root) in base_kinds.into_iter().zip(p.roots) {
                    if let Some(root) = root
                        && let Some((root, &letter)) = decided.get_key_value(&(kind, root))
                    {
                        mine.push((p.at, root, letter));
                    }
                }
            }
            if let Some((p_chars, rest)) = stripped {
                for p in places(orthography, rest).1 {
                    let [start, ..] = p.roots;
                    if let Some(start_root) = start
                        && let Some((root, &letter)) =
                            decided.get_key_value(&(Root::Prefixed, start_root))
                    {
                        mine.push((p_chars + p.at, root, letter));
                    }
                }
            }
            if !simplex_prefixed.is_empty() {
                read.entry((key.clone(), false))
                    .or_default()
                    .extend(simplex_prefixed);
            }
            if !mine.is_empty() {
                read.entry((key, true)).or_default().extend(mine);
            }
        }
    }
    let read: Vec<Read<'_>> = read.into_iter().collect();
    let ruled = |((key, word_start), _): &Read<'_>| {
        let rules = marks(rules, [&[], &[], &[], &[]], &[]);
        if *word_start {
            flexion::restore(orthography, &rules, smoothing, key, key).0
        } else {
            flexion::restore_without_start(orthography, &rules, smoothing, key, key).0
        }
    };
    let told: Vec<String> = crate::par::map(&read, ruled);
    let mut out: BTreeSet<(Root, &str, char)> = BTreeSet::new();
    for ((_, places), told) in read.iter().zip(&told) {
        let told: Vec<char> = told.chars().collect();
        for &(n, (kind, root), v) in places {
            if told.get(n) != Some(&v) {
                out.insert((*kind, root.as_str(), v));
            }
        }
    }
    Listed(Root::ALL.map(|kind| {
        (out.iter().filter(|r| r.0 == kind))
            .map(|&(_, r, v)| (Cow::Owned(r.to_string()), v))
            .collect()
    }))
}

/// A place in a spelling that may hold a root's letter (see [`places`]).
struct Place {
    at: usize,
    through: String,
    roots: [Option<String>; 3],
    letter: Option<char>,
}

/// A spelling's `(key, word_start)`, and where it holds a decided root's letter.
type Read<'r> = ((String, bool), Vec<(usize, &'r (Root, String), char)>);

/// The marks of `rules` and the `roots` of each kind.
fn marks<'m>(
    rules: &'m flexion::Choice<'_, char>,
    roots: [&'m [(Cow<'_, str>, char)]; 4],
    prefixes: &'m [Cow<'_, str>],
) -> flexion::Marks<'m> {
    let [start, prefixed, short, inner] = roots;
    flexion::Marks {
        rules: flexion::Choice {
            side: rules.side,
            rules: Cow::Borrowed(rules.rules.as_ref()),
            exceptions: Cow::Borrowed(rules.exceptions.as_ref()),
            cues: Cow::Borrowed(&[]),
        },
        roots: Cow::Borrowed(start),
        prefixed: Cow::Borrowed(prefixed),
        short: Cow::Borrowed(short),
        inner: Cow::Borrowed(inner),
        prefixes: Cow::Borrowed(prefixes),
    }
}

/// How the roots of each kind do per part of speech, on lemmas they weren't
/// learned from: the words split in two halves by key, each half's lemmas
/// spelled by the marks learned from the other half's words, with the roots
/// of that kind and without. Per part of speech and kind, the lemmas the
/// roots spell right where the rules alone don't, and those they spell
/// wrong where the rules alone don't.
fn check(
    orthography: &Orthography<'_>,
    words: &[(&str, &str, &str)],
    voters: &[Voter<'_>],
    settings: Settings,
) -> Vec<(String, Root, u32, u32)> {
    // Halves apart from the tenths a word is held out by (`hash % 10`),
    // keeping every owner (a word and its form-of pages) in one half.
    let half = |key: &str| crate::eval::hash(key) / 10 % 2;
    let mut owner_key: HashMap<usize, &str> = HashMap::default();
    for v in voters {
        owner_key
            .entry(v.owner)
            .and_modify(|k| {
                if v.key.as_str() < *k {
                    *k = v.key.as_str();
                }
            })
            .or_insert(v.key.as_str());
    }
    let owner_half =
        |owner: usize, fallback: &str| half(owner_key.get(&owner).copied().unwrap_or(fallback));
    let mut word_half: HashMap<(&str, &str), u64> = HashMap::default();
    for v in voters {
        let h = owner_half(v.owner, &v.key);
        word_half
            .entry((v.key.as_str(), v.part))
            .and_modify(|cur| *cur = (*cur).min(h))
            .or_insert(h);
    }
    let of_word = |w: &(&str, &str, &str)| {
        word_half
            .get(&(w.0, w.2))
            .copied()
            .unwrap_or_else(|| half(w.0))
    };
    let mut counts: BTreeMap<(&str, Root), (u32, u32)> = BTreeMap::new();
    // Incremental `Root::Prefixed` on top of `Root::Start`, used for parts of
    // speech where `Root::Start` itself passes the 2:1 bar.
    let mut over_start: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for h in 0..2 {
        let taught: Vec<(&str, &str, &str)> =
            words.iter().filter(|w| of_word(w) != h).copied().collect();
        let (rules, _) = rules(orthography, &taught, settings);
        let teachers: Vec<&Voter<'_>> = voters
            .iter()
            .filter(|v| owner_half(v.owner, &v.key) != h)
            .collect();
        let half_prefixes = mine_prefixes(orthography, &teachers);
        let roots = roots_with_prefixes(
            orthography,
            teachers.into_iter(),
            &rules,
            &half_prefixes,
            settings.smoothing,
        );
        let tested: Vec<&(&str, &str, &str)> = words.iter().filter(|w| of_word(w) == h).collect();
        let spelled = crate::par::map(&tested, |&&(key, letters, _)| {
            let right = |roots: [&[(Cow<'_, str>, char)]; 4], pre: &[Cow<'_, str>]| {
                let marks = marks(&rules, roots, pre);
                flexion::restore(orthography, &marks, settings.smoothing, key, key).0 == letters
            };
            let rooted = Root::ALL.map(|kind| {
                let pre: &[Cow<'_, str>] = if kind == Root::Prefixed {
                    &half_prefixes
                } else {
                    &[]
                };
                right(roots.tables(Some(kind)), pre)
            });
            let start_plus_prefixed = right(
                [roots.of(Root::Start), roots.of(Root::Prefixed), &[], &[]],
                &half_prefixes,
            );
            (
                rooted,
                right([&[], &[], &[], &[]], &[]),
                start_plus_prefixed,
            )
        });
        for (w, (rooted, bare, start_plus_prefixed)) in tested.iter().zip(spelled) {
            let start_ok = rooted[0];
            let (inc_fixed, inc_broken) = over_start.entry(w.2).or_default();
            *inc_fixed += u32::from(start_plus_prefixed && !start_ok);
            *inc_broken += u32::from(start_ok && !start_plus_prefixed);
            for (kind, rooted) in Root::ALL.into_iter().zip(rooted) {
                let (fixed, broken) = counts.entry((w.2, kind)).or_default();
                *fixed += u32::from(rooted && !bare);
                *broken += u32::from(bare && !rooted);
            }
        }
    }
    // Where `Root::Start` is kept for a part of speech, judge `Root::Prefixed`
    // by its incremental effect on top of `Root::Start` so it cannot ride on
    // lemmas `Root::Start` already spells right.
    let start_kept: HashSet<&str> = counts
        .iter()
        .filter(|&(&(_, kind), &(fixed, broken))| {
            kind == Root::Start && !(broken > 0 && fixed <= 2 * broken)
        })
        .map(|(&(part, _), _)| part)
        .collect();
    for (&(part, kind), entry) in &mut counts {
        if kind == Root::Prefixed
            && start_kept.contains(part)
            && let Some(&inc) = over_start.get(part)
        {
            *entry = inc;
        }
    }
    counts
        .into_iter()
        .map(|((part, kind), (fixed, broken))| (part.to_string(), kind, fixed, broken))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LATIN: Orthography<'static> = Orthography {
        case: Some(&[]),
        vowels: "aeiouēī",
        stress_marks: "",
        stressed: &[],
        implicit: "",
        dropped: "",
        mark_monosyllables: false,
        folded: &[('ē', 'e'), ('ī', 'i')],
        prosody: None,
        initial: "",
    };

    fn voter(owner: usize, part: &'static str, spellings: &[&str]) -> Voter<'static> {
        Voter {
            owner,
            part,
            key: LATIN.key(spellings.first().copied().unwrap_or_default()),
            lemma: spellings.first().copied().unwrap_or_default().to_string(),
            spellings: spellings.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    /// The words spelled so, as the rules are taught them.
    fn taught<'w>(
        spelled: &[&'w str],
        keys: &'w [String],
    ) -> Vec<(&'w str, &'w str, &'static str)> {
        (keys.iter().zip(spelled))
            .map(|(k, s)| (k.as_str(), *s, "noun"))
            .collect()
    }

    /// The keys of the words spelled so.
    fn keys(spelled: &[&str]) -> Vec<String> {
        spelled.iter().map(|s| LATIN.key(s)).collect()
    }

    #[test]
    fn a_rule_reads_the_letters_after_a_letter_whatever_comes_before_it() {
        // `-īnus` after eight different letters, each once, among words
        // that write `i` short: one rule, which a word with yet another
        // letter before it reads (`equīnus`).
        let spelled = [
            "marīnus", "latīnus", "canīnus", "rosīnus", "salīnus", "bovīnus", "fagīnus", "lupīnus",
            "video", "ligo", "dico", "mitto", "bibo", "fides", "piger", "nitor", "cibus", "hilum",
            "rima", "gilvus",
        ];
        let keys = keys(&spelled);
        let (rules, marked) = rules(&LATIN, &taught(&spelled, &keys), Settings::default());
        assert!(marked);
        assert_eq!(spell(&rules, &Listed::default(), "equinus"), "equīnus");
        assert_eq!(spell(&rules, &Listed::default(), "equitat"), "equitat");
        // No rule reads a letter before its own: none would say more than
        // the rule without it.
        let kept: Vec<&str> = rules.rules.iter().map(|r| r.ending.as_ref()).collect();
        assert!(kept.contains(&"|in"), "{kept:?}");
        assert!(
            kept.iter().all(|r| r.starts_with(flexion::MARK_AT)),
            "{kept:?}"
        );
        // A rule reading more letters after it is judged against what
        // tells its letters now, not against the letter alone: `|inu` makes
        // the eight surer than `|in` left them by 1.4 bits, more than a
        // rule costs; after it `|inus` and `|inus#` would by 0.3 bits and
        // less (by 8 bits and more, each judged against `|i`).
        assert_eq!(kept, ["|e", "|i", "|in", "|inu"]);
    }

    #[test]
    fn a_rule_is_judged_on_each_letter_by_the_others_it_has() {
        // `i` is long in 8 words of 20, two of them before `l` (`pīla`,
        // `fīlum`) and no short one. Counting both, `|il` would save 1.29
        // bits, more than a rule costs; telling each by the other alone, as
        // it would a letter it hasn't seen, 0.64 bits: not kept.
        let mut spelled = vec![
            "pīla", "fīlum", "vīta", "rīpa", "dīco", "mīrus", "nīdus", "sīgnum", "bibo", "cibus",
            "ginna", "hinc", "lis", "tiso", "xixa", "zixo", "qimo", "kimu", "jivo", "wiva",
        ];
        let kept = |spelled: &[&str]| -> Vec<String> {
            let keys = keys(spelled);
            let (rules, _) = rules(&LATIN, &taught(spelled, &keys), Settings::default());
            (rules.rules.iter().map(|r| r.ending.to_string())).collect()
        };
        assert_eq!(kept(&spelled), ["|i"]);
        // A third word tells each of the three by two others: 1.75 bits.
        spelled.push("yīlo");
        assert_eq!(kept(&spelled), ["|i", "|il"]);
    }

    #[test]
    fn a_word_with_the_mark_s_place_among_its_letters_teaches_no_rule() {
        // `|e|i` is what a rule reading two letters after the `e` of
        // `|ē|ī` is written, and one reading two letters before its `i`:
        // both would be kept (the `e` is short in `|e|a`, the `i` in
        // `|a|i`), one rule twice.
        let mut words = vec![("video", "video", "noun"), ("deleo", "dēleo", "noun")];
        let rules_of = |words: &[(&str, &str, &str)]| rules(&LATIN, words, Settings::default());
        let plain = rules_of(&words);
        for _ in 0..8 {
            words.extend([
                ("|e|i", "|ē|ī", "noun"),
                ("|e|a", "|e|a", "noun"),
                ("|a|i", "|a|i", "noun"),
            ]);
        }
        let (rules, marked) = rules_of(&words);
        assert_eq!((&rules, marked), (&plain.0, plain.1));
        let kept: Vec<&str> = rules.rules.iter().map(|r| r.ending.as_ref()).collect();
        assert_eq!(kept, ["|e", "|i"]);
        assert_eq!(marks(&rules, [&[], &[], &[], &[]], &[]).check(), Ok(()));
        // Nor do such words alone: no word writes a mark.
        let (rules, marked) = rules_of(&[("|e|i", "|ē|ī", "noun")]);
        assert!(rules.rules.is_empty() && !marked);
    }

    #[test]
    fn a_language_s_marks_are_its_rules_its_roots_and_how_the_roots_did() {
        // The lemmas teach the rules (`i` is short: three long of seven,
        // no two alike enough for a rule), every form the roots: `vīvo`,
        // `vīvis` and `vīvī` begin as their headwords or as two words do.
        let spelled = ["video", "vinco", "dico", "libet", "vīvo", "vīvus", "stīlla"];
        let keys = keys(&spelled);
        let words: Vec<(&str, &str, &str)> = (keys.iter().zip(spelled))
            .map(|(k, s)| (k.as_str(), s, "verb"))
            .collect();
        let voters = [
            voter(0, "verb", &["vīvo", "vīvis", "vīvit"]),
            voter(1, "verb", &["vīvus", "vīvī"]),
            voter(2, "verb", &["video", "vides"]),
        ];
        let learned = learn(&LATIN, &words, &voters, Settings::default()).expect("marks");
        assert_eq!(learned.marks.check(), Ok(()));
        let kept: Vec<&str> = (learned.marks.rules.rules.iter())
            .map(|r| r.ending.as_ref())
            .collect();
        assert_eq!(kept, ["|e", "|i"]);
        assert_eq!(
            learned.marks.rules,
            rules(&LATIN, &words, Settings::default()).0
        );
        let start: Vec<&str> = learned.marks.roots.iter().map(|r| r.0.as_ref()).collect();
        assert_eq!(start, ["vivi", "vivo", "vivu"]);
        assert!(learned.marks.roots.iter().all(|r| r.1 == 'ī'));
        assert!(learned.marks.short.is_empty() && learned.marks.inner.is_empty());
        // The roots, checked on each half of the words from the other's:
        // once for the part of speech and each kind. No root begins a word
        // the rules spell right, so none spells one wrong, whichever half
        // a word is in.
        let checked: Vec<(&str, Root)> = (learned.checked.iter())
            .map(|c| (c.0.as_str(), c.1))
            .collect();
        assert_eq!(checked, Root::ALL.map(|kind| ("verb", kind)));
        assert!(learned.checked.iter().all(|c| c.3 == 0), "{learned:?}");
        assert_eq!(
            learned.checked,
            check(&LATIN, &words, &voters, Settings::default())
        );
        assert_eq!(learned.rootless().count(), 0);
        // So a verb reads them all: the roots first, the rules after.
        let verb = learned.of("verb");
        assert_eq!(verb, learned.marks);
        let spell = |word: &str| flexion::restore(&LATIN, &verb, 2.0, word, word).0;
        assert_eq!(spell("vivit"), "vīvit");
        assert_eq!(spell("vides"), "vides");
        // Words that write no mark teach none.
        let bare: Vec<(&str, &str, &str)> = words.iter().map(|w| (w.0, w.0, w.2)).collect();
        assert!(learn(&LATIN, &bare, &voters, Settings::default()).is_none());
    }

    #[test]
    fn a_rule_reads_the_letters_before_a_letter_back_to_the_word_s_start() {
        // `dē-` at a word's start is long, `-de-` inside a word short: the
        // letters after the `e` don't tell them apart, the word's start
        // two letters before it does.
        let spelled = [
            "dēduco", "dēfero", "dēmitto", "dēpono", "dēsero", "dēleo", "ardeo", "audeo", "rideo",
            "mordeo", "pendeo", "prandeo",
        ];
        let keys = keys(&spelled);
        let (rules, _) = rules(&LATIN, &taught(&spelled, &keys), Settings::default());
        let kept: Vec<&str> = rules.rules.iter().map(|r| r.ending.as_ref()).collect();
        assert!(kept.contains(&"#d|e") && !kept.contains(&"d|e"), "{kept:?}");
        assert_eq!(spell(&rules, &Listed::default(), "decurro"), "dēcurro");
        assert_eq!(spell(&rules, &Listed::default(), "splendeo"), "splendeo");
    }

    #[test]
    fn a_rule_is_kept_only_where_it_tells_its_letters_better_than_those_before_it() {
        // Words that write every letter bare teach one rule a letter, the
        // letter alone: a longer context says nothing more, however many
        // words share it. Nor does a context one word alone has
        // (`stīlla`).
        let mut spelled = vec!["video", "vigeo", "libet", "dico", "vinco", "vincit"];
        let bare = keys(&spelled);
        let (rules, marked) = super::rules(&LATIN, &taught(&spelled, &bare), Settings::default());
        assert!(!marked);
        let kept: Vec<&str> = rules.rules.iter().map(|r| r.ending.as_ref()).collect();
        assert_eq!(kept, ["|e", "|i"]);
        spelled.push("stīlla");
        let keys = keys(&spelled);
        let words = taught(&spelled, &keys);
        let (rules, marked) = super::rules(&LATIN, &words, Settings::default());
        assert!(marked);
        assert_eq!(rules.rules.len(), 2, "{rules:?}");
        // Learned again, the rules are the same, in the same order.
        assert_eq!(rules, super::rules(&LATIN, &words, Settings::default()).0);
    }

    #[test]
    fn a_root_is_told_by_every_form_of_its_words_once_each() {
        // The rules write a short `i` after `v` (`video`, `vinco`); `vīvō`'s
        // and `vīvus`'s forms write `vīv-` long. The root `vivi` (of the
        // forms `vīvis`, `vīvit`, `vīvī`) is listed, though no lemma begins
        // so; `fīgō`'s many forms are one word's, which alone decides
        // nothing; words whose forms write `sali-` both ways tell nothing of
        // `salīmu-`; where the words don't decide, the headwords do.
        let words: Vec<(&str, &str, &str)> = ["video", "vinco", "vigeo", "libet", "dico"]
            .into_iter()
            .map(|w| (w, w, "verb"))
            .collect();
        let rules = rules(&LATIN, &words, Settings::default()).0;
        let voters = [
            voter(0, "verb", &["vīvo", "vīvis", "vīvit"]),
            voter(1, "adjective", &["vīvus", "vīvī"]),
            voter(2, "verb", &["fīgo", "fīgis", "fīgit", "fīgimus"]),
            voter(3, "verb", &["salio", "salīmus"]),
            voter(4, "verb", &["salit", "salīmur"]),
            // `perstīllō` and its participle, listed as a headword of its
            // own: one word's vote, but two headwords.
            voter(5, "verb", &["perstīllo", "perstīllat"]),
            voter(5, "adjective", &["perstīllans", "perstīllantis"]),
        ];
        let roots = roots(&LATIN, voters.iter(), &rules, 1.0);
        let has = |r: &str| (roots.of(Root::Start).iter()).any(|(root, v)| root == r && *v == 'ī');
        assert!(has("vivi"), "{roots:?}");
        assert!(!has("figi"), "{roots:?}");
        assert!(!has("salimu"), "{roots:?}");
        assert!(has("perstill"), "{roots:?}");
    }

    /// The rules of words that write `i` short, wherever it stands.
    fn short_i() -> flexion::Choice<'static, char> {
        let words: Vec<(&str, &str, &str)> = [
            "video", "vinco", "vigeo", "libet", "dico", "spiro", "scribo",
        ]
        .into_iter()
        .map(|w| (w, w, "verb"))
        .collect();
        rules(&LATIN, &words, Settings::default()).0
    }

    /// `word` as marks of `rules` and `roots` spell it.
    fn spell(rules: &flexion::Choice<'_, char>, roots: &Listed, word: &str) -> String {
        let marks = marks(rules, roots.tables(None), &[]);
        flexion::restore(&LATIN, &marks, 1.0, word, word).0
    }

    #[test]
    fn one_headword_tells_its_root_unless_its_word_writes_it_both_ways() {
        // `vīcus` alone tells the root `vicu` its headword begins with (a
        // word made from it, `vīculus`, is written so), not `vici`, which
        // only its forms begin with; `vīnum`, whose word also writes
        // `vinum`, tells nothing.
        let rules = short_i();
        let voters = [
            voter(0, "noun", &["vīcus", "vīcī", "vīcīs"]),
            voter(1, "noun", &["vīnum", "vinum"]),
        ];
        let roots = roots(&LATIN, voters.iter(), &rules, 1.0);
        assert_eq!(roots.of(Root::Start), [(Cow::Borrowed("vicu"), 'ī')]);
        assert_eq!(spell(&rules, &roots, "viculus"), "vīculus");
        assert_eq!(spell(&rules, &roots, "vicinus"), "vicinus");
    }

    #[test]
    fn three_words_tell_a_beginning_through_one_letter_past_the_letter() {
        // `spīna`, `spīnosus` and `spīnifer` begin with no four letters
        // alike, but all with `spīn`: a word typed `spinula` writes it so.
        // Two words tell no such root.
        let rules = short_i();
        let voters = [
            voter(0, "noun", &["spīna"]),
            voter(1, "adjective", &["spīnosus"]),
            voter(2, "adjective", &["spīnifer"]),
            voter(3, "noun", &["scrība"]),
            voter(4, "noun", &["scrīnium"]),
        ];
        let roots = roots(&LATIN, voters.iter(), &rules, 1.0);
        assert_eq!(roots.of(Root::Short), [(Cow::Borrowed("spin"), 'ī')]);
        assert_eq!(spell(&rules, &roots, "spinula"), "spīnula");
        assert_eq!(spell(&rules, &roots, "scriptor"), "scriptor");
    }

    #[test]
    fn three_words_all_one_way_tell_a_root_inside_a_word() {
        // `īnscrīptio`, `cōnscrīptio` and `dēscrīptio` begin differently,
        // but all write `crīpt`: a word typed `proscriptio` writes it so.
        // `dictus` beside three words in `-dīct-` leaves `edict` untold.
        let rules = short_i();
        let voters = [
            voter(0, "noun", &["inscrīptio"]),
            voter(1, "noun", &["conscrīptio"]),
            voter(2, "noun", &["descrīptio"]),
            voter(3, "noun", &["predīctio"]),
            voter(4, "noun", &["benedīctio"]),
            voter(5, "noun", &["maledīctio"]),
            voter(6, "noun", &["invedictus"]),
        ];
        let roots = roots(&LATIN, voters.iter(), &rules, 1.0);
        assert_eq!(roots.of(Root::Inner), [(Cow::Borrowed("cript"), 'ī')]);
        assert_eq!(spell(&rules, &roots, "proscriptio"), "proscrīptio");
        assert_eq!(spell(&rules, &roots, "redictio"), "redictio");
        assert_eq!(spell(&rules, &roots, "interdictio"), "interdictio");
    }

    #[test]
    fn one_word_casts_at_most_one_vote_for_an_inner_root_and_abstains_on_conflict() {
        let rules = short_i();
        // One word with three prefixes around `crīpt` casts one vote, not three.
        let one_owner = [voter(0, "verb", &["crīptum", "scrīptum", "ascrīptum"])];
        assert!(
            roots(&LATIN, one_owner.iter(), &rules, 1.0)
                .of(Root::Inner)
                .is_empty()
        );

        // Two words with three total hits (one repeated inside the same spelling)
        // cast only two votes, still below the bar of three.
        let two_owners = [
            voter(0, "noun", &["crīxycrīxy"]),
            voter(1, "noun", &["abcrīxy"]),
        ];
        assert!(
            roots(&LATIN, two_owners.iter(), &rules, 1.0)
                .of(Root::Inner)
                .is_empty()
        );

        // A third owner whose forms disagree across prefixes abstains rather than
        // casting a vote.
        let self_conflict = [
            voter(0, "noun", &["crīxycrīxy"]),
            voter(1, "noun", &["abcrīxy"]),
            voter(2, "verb", &["crīxy", "decrixy"]),
        ];
        assert!(
            roots(&LATIN, self_conflict.iter(), &rules, 1.0)
                .of(Root::Inner)
                .is_empty()
        );

        // Three distinct agreeing owners do reach the bar and learn the inner root.
        let three_owners = [
            voter(0, "noun", &["crīxycrīxy"]),
            voter(1, "noun", &["abcrīxy"]),
            voter(2, "noun", &["decrīxy"]),
        ];
        assert_eq!(
            roots(&LATIN, three_owners.iter(), &rules, 1.0).of(Root::Inner),
            [(Cow::Borrowed("crixy"), 'ī')]
        );
    }

    #[test]
    fn a_part_of_speech_takes_no_roots_of_a_kind_that_misleads_it() {
        let root = |r: &'static str| -> flexion::Roots<'static> {
            Cow::Owned(vec![(Cow::Borrowed(r), 'ī')])
        };
        let marks = LanguageMarks {
            marks: flexion::Marks {
                rules: short_i(),
                roots: root("vicu"),
                prefixed: Cow::Borrowed(&[]),
                short: root("spin"),
                inner: root("cript"),
                prefixes: Cow::Borrowed(&[]),
            },
            checked: vec![
                ("noun".to_string(), Root::Start, 0, 0),
                ("noun".to_string(), Root::Short, 5, 2),
                ("noun".to_string(), Root::Inner, 4, 2),
                ("verb".to_string(), Root::Start, 1, 2),
            ],
        };
        // A kind that spells a lemma wrong for every two it spells right
        // is left out, for that part of speech alone.
        let rootless: Vec<(&str, Root)> = marks.rootless().collect();
        assert_eq!(rootless, [("noun", Root::Inner), ("verb", Root::Start)]);
        let noun = marks.of("noun");
        assert_eq!(
            (noun.roots.len(), noun.short.len(), noun.inner.len()),
            (1, 1, 0)
        );
        let verb = marks.of("verb");
        assert_eq!(
            (verb.roots.len(), verb.short.len(), verb.inner.len()),
            (0, 1, 1)
        );
    }

    #[test]
    fn a_bare_letter_whose_length_is_unstated_casts_no_vote() {
        // Greek writes a short `α` `ᾰ` where it tells its length: the two
        // words writing `κᾰλο-` decide the root, `καλου` leaving it bare
        // says nothing against them.
        let greek = Orthography {
            vowels: "αᾰᾱ",
            folded: &[('ᾰ', 'α'), ('ᾱ', 'α')],
            prosody: Some(flexion::Prosody {
                diphthongs: &[],
                hiatus: "",
                long: "ᾱ",
                short_finals: &[],
                short_endings: &[],
                acute: 0,
                circumflex: 1,
            }),
            ..LATIN
        };
        let rules = rules(&greek, &[("καλ", "καλ", "noun")], Settings::default()).0;
        let voters: Vec<Voter<'_>> = ["κᾰλος", "κᾰλον", "καλη", "καλα", "καλου"]
            .into_iter()
            .enumerate()
            .map(|(owner, s)| Voter {
                owner,
                part: "noun",
                key: greek.key(s),
                lemma: s.to_string(),
                spellings: vec![s.to_string()],
            })
            .collect();
        let roots = roots(&greek, voters.iter(), &rules, 1.0);
        assert_eq!(roots.of(Root::Start), [(Cow::Borrowed("καλο"), 'ᾰ')]);
    }

    #[test]
    fn mine_prefixes_requires_support_rate_and_agreement_deterministically() {
        let stems = [
            "vīvo", "vīco", "vīno", "vīso", "vīto", "vīdo", "fīgo", "fīdo", "fīno", "fīlo",
        ];
        let mut voters: Vec<Voter<'static>> = Vec::new();
        let mut id = 0usize;
        for &s in &stems {
            voters.push(voter(id, "verb", &[s]));
            id += 1;
            // Clean prefix `"con"`: 10/10 agreeing pairs, 100% rate.
            let con = format!("con{s}");
            voters.push(voter(id, "verb", &[&con]));
            id += 1;
            // Low-agreement prefix `"dis"`: 10 pairs, only 2/10 agree (flips `ī` -> `i`).
            let dis = if id.is_multiple_of(5) {
                format!("dis{s}")
            } else {
                format!("dis{}", s.replace('ī', "i"))
            };
            voters.push(voter(id, "verb", &[&dis]));
            id += 1;
        }
        // Low-support prefix `"sub"`: only 6 agreeing pairs (< 10).
        for &s in stems.iter().take(6) {
            let sub = format!("sub{s}");
            voters.push(voter(id, "verb", &[&sub]));
            id += 1;
        }
        // Low-rate prefix `"tr"`: 10 agreeing pairs, but 100 unrelated `tr...` words (< 10% rate).
        for &s in &stems {
            let tr = format!("tr{s}");
            voters.push(voter(id, "verb", &[&tr]));
            id += 1;
        }
        for i in 0..100 {
            let noise = format!("trxyz{:03}", i);
            voters.push(voter(id, "verb", &[&noise]));
            id += 1;
        }
        let refs: Vec<&Voter<'_>> = voters.iter().collect();
        let first = mine_prefixes(&LATIN, &refs);
        let second = mine_prefixes(&LATIN, &refs);
        assert_eq!(first, second);
        assert_eq!(first, vec![Cow::Borrowed("con")]);
    }

    #[test]
    fn prefixed_roots_vote_siblings_and_simplex_respect_owner_cap_and_gate_per_pos() {
        // Rules spell `#h|ilo` long via word-start `#`, but medial `h|ilo` short.
        let spelled = [
            "hīlo", "hīlo2", "hīlo3", "hīlo4", "hīlo5", "hīlo6", "video", "vinco", "vigeo",
            "libet", "dico", "spiro", "scribo", "adhilo", "conhilo", "dehilo", "inhilo", "obhilo",
            "rehilo",
        ];
        let ks = keys(&spelled);
        let (rules, _) = super::rules(&LATIN, &taught(&spelled, &ks), Settings::default());
        let prefixes = [
            Cow::Borrowed("con"),
            Cow::Borrowed("ad"),
            Cow::Borrowed("re"),
        ];
        let voters = [
            // Sibling pair on `cīso` (two distinct owners -> decided!).
            voter(0, "verb", &["concīso", "concīsat"]),
            voter(1, "verb", &["adcīso", "adcīsat"]),
            // Single owner with 3 prefixed forms on `mīno` casts only 1 vote (< 2),
            // and its non-lemma form `mīnis` does NOT enter `seen`.
            voter(2, "verb", &["conmīno", "admīnis", "remīnis"]),
            // Self-conflicting owner on `pīlo` abstains.
            voter(3, "verb", &["conpīlo", "adpilo"]),
            // Simplex lemma `hīlo` (must survive pruning even though `#h|ilo` is long!).
            voter(4, "verb", &["hīlo"]),
        ];
        let listed = roots_with_prefixes(&LATIN, voters.iter(), &rules, &prefixes, 1.0);
        // Already-prefixed `concīso` votes on stripped `"ciso"` only, not on
        // unstripped `"conciso"` (avoiding duplicating `Root::Start`).
        assert!(
            !listed
                .of(Root::Prefixed)
                .iter()
                .any(|(r, _)| r.starts_with("con")),
            "prefixed={:?}",
            listed.of(Root::Prefixed)
        );
        let pre_marks = marks(&rules, listed.tables(Some(Root::Prefixed)), &prefixes);
        let spell_pre = |w: &str| flexion::restore(&LATIN, &pre_marks, 1.0, w, w).0;
        // Held-out sibling `reciso` gets `ī` from `concīso` + `adcīso`.
        assert_eq!(spell_pre("reciso"), "recīso");
        // Held-out compound `adhilo` gets `ī` from simplex `hīlo` despite `#h|ilo` rule.
        assert_eq!(spell_pre("adhilo"), "adhīlo");
        // Owner-capped non-lemma `mīnis` was not decided by 1 owner.
        assert_eq!(spell_pre("reminis"), "reminis");
        // Conflicting owner `pīlo`/`pilo` was not decided.
        assert_eq!(spell_pre("repilo"), "repilo");

        // `LanguageMarks::of` drops BOTH `prefixed` and `prefixes` for a POS
        // where `Root::Prefixed` fails 2:1, while keeping them for a passing POS.
        let lm = LanguageMarks {
            marks: flexion::Marks {
                rules: short_i(),
                roots: Cow::Borrowed(&[]),
                prefixed: Cow::Owned(vec![(Cow::Borrowed("ciso"), 'ī')]),
                short: Cow::Borrowed(&[]),
                inner: Cow::Borrowed(&[]),
                prefixes: Cow::Owned(prefixes.to_vec()),
            },
            checked: vec![
                ("verb".to_string(), Root::Prefixed, 20, 4),
                ("proper_noun".to_string(), Root::Prefixed, 2, 2),
            ],
        };
        let verb = lm.of("verb");
        assert_eq!(verb.prefixed.len(), 1);
        assert_eq!(verb.prefixes.len(), 3);
        let pn = lm.of("proper_noun");
        assert!(pn.prefixed.is_empty());
        assert!(pn.prefixes.is_empty());
    }

    #[test]
    fn mine_and_strip_prefixes_use_char_counts_for_multibyte_utf8() {
        // Greek `"ἀπο"` is 3 chars / 7 bytes (> MAX_PREFIX_LEN = 6 bytes!) and
        // Cyrillic `"пере"` is 4 chars / 8 bytes (> MAX_PREFIX_LEN = 6 bytes!).
        let greek = Orthography {
            vowels: "αεηιουωᾱἀ",
            folded: &[('ᾱ', 'α')],
            ..LATIN
        };
        let stems = [
            "βᾱλω",
            "γᾱλω",
            "δᾱλω",
            "ζᾱλω",
            "θᾱλω",
            "κᾱλω",
            "λᾱλω",
            "μᾱλω",
            "νᾱλω",
            "πᾱλω",
        ];
        let mut voters: Vec<Voter<'static>> = Vec::new();
        let mut id = 0usize;
        for &s in &stems {
            voters.push(Voter {
                owner: id,
                part: "verb",
                key: greek.key(s),
                lemma: s.to_string(),
                spellings: vec![s.to_string()],
            });
            id += 1;
            let comp = format!("ἀπο{s}");
            voters.push(Voter {
                owner: id,
                part: "verb",
                key: greek.key(&comp),
                lemma: comp.clone(),
                spellings: vec![comp],
            });
            id += 1;
        }
        let refs: Vec<&Voter<'_>> = voters.iter().collect();
        let mined = mine_prefixes(&greek, &refs);
        assert_eq!(mined, vec![Cow::Borrowed("ἀπο")]);
        assert_eq!(
            strip_longest_prefix("ἀποβαλω", "ἀποβᾱλω", &mined),
            Some((3, "βᾱλω"))
        );
        // 3-char stem `"βαλ"` (6 bytes) is shorter than `MIN_PREFIXED_STEM = 4` chars.
        assert_eq!(strip_longest_prefix("ἀποβαλ", "ἀποβᾱλ", &mined), None);

        let cyrillic = Orthography {
            vowels: "аеёиоуыэюя",
            folded: &[('ё', 'е')],
            ..LATIN
        };
        let cyr_stems = [
            "бёру", "вёру", "гёру", "дёру", "жёру", "зёру", "кёру", "лёру", "мёру", "нёру",
        ];
        let mut cyr_voters: Vec<Voter<'static>> = Vec::new();
        for (i, &s) in cyr_stems.iter().enumerate() {
            cyr_voters.push(Voter {
                owner: 2 * i,
                part: "verb",
                key: cyrillic.key(s),
                lemma: s.to_string(),
                spellings: vec![s.to_string()],
            });
            let comp = format!("пере{s}");
            cyr_voters.push(Voter {
                owner: 2 * i + 1,
                part: "verb",
                key: cyrillic.key(&comp),
                lemma: comp.clone(),
                spellings: vec![comp],
            });
        }
        let cyr_refs: Vec<&Voter<'_>> = cyr_voters.iter().collect();
        let cyr_mined = mine_prefixes(&cyrillic, &cyr_refs);
        assert_eq!(cyr_mined, vec![Cow::Borrowed("пере")]);
        assert_eq!(
            strip_longest_prefix("переберу", "перебёру", &cyr_mined),
            Some((4, "бёру"))
        );
    }
}
