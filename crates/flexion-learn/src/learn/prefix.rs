//! Infer prefix behavior and recover the unprefixed training words.
use super::{MIN_WORDS, Word, first_form};
use crate::HashMap;
use flexion::Orthography;
use std::{borrow::Cow, collections::BTreeMap};

/// The shortest and longest prefix, in letters.
const PREFIX_LETTERS: std::ops::RangeInclusive<usize> = 2..=12;

/// What [`prefixes`] learns.
type Prefixed<'a> = (Option<flexion::Prefixes<'a>>, Vec<(String, Word)>);

/// Prefixes words inflect behind, and the words made of one with their
/// bases: `(word's key, base)`. Only where words separate prefixes, or
/// keep them in front otherwise than written before the rest's forms (the
/// augment after a Greek preverb); elsewhere a prefix kept in front is no
/// more than the start of a word.
///
/// A word separates a prefix when a form of it puts the prefix after the
/// rest, as a word of its own, the rest without it (`räuchre aus`; not
/// Latin `sitītus sit`, `sitiō`'s perfect subjunctive, whose auxiliary
/// only spells the word's start). It keeps one in front when
/// every form begins with it and the rest is a word whose forms, with what
/// the cell's inseparable prefixes take off (the participle's `ge`), are the
/// rest of its forms (`verhindern`, `hindern`); the cells' drops are learned
/// from such pairs. A word's base has its forms without the prefix (and with
/// what was taken off put back). Counts a prefix can't hold (see
/// [`prefix_counts`]) are an error.
pub(super) fn prefixes<'a>(
    orthography: &Orthography<'_>,
    words: &[Word],
) -> Result<Prefixed<'a>, String> {
    use flexion::Separation;
    use unicode_normalization::UnicodeNormalization;
    // Strip word-initial-only marks only from the leading word so later words
    // in a multi-word form (`ἠγμενος ἦν`) keep their legal initial marks.
    let strip_initial = |s: &str| -> String {
        if orthography.initial.is_empty() {
            return s.to_string();
        }
        let end = s
            .find(|c: char| {
                !c.is_alphabetic() && !unicode_normalization::char::is_combining_mark(c)
            })
            .unwrap_or(s.len());
        let (lead, rest) = s.split_at(end);
        lead.nfd()
            .filter(|m| !orthography.initial.contains(*m))
            .nfc()
            .chain(rest.chars())
            .collect()
    };
    let cells = words.first().map_or(0, |w| w.cells.len());
    let form = first_form;
    let by_key: HashMap<&str, &Word> = words.iter().map(|w| (w.key.as_str(), w)).collect();
    // Separable: a form with the prefix after the rest.
    let mut separable: HashMap<&str, &str> = HashMap::default();
    for w in words {
        let prefix = w.cells.iter().filter_map(|fs| fs.first()).find_map(|f| {
            let (head, tail) = f.letters.rsplit_once(' ')?;
            (!tail.is_empty()
                && w.letters.starts_with(tail)
                && w.letters.len() > tail.len()
                && !head.starts_with(tail))
            .then_some(tail)
        });
        if let Some(p) = prefix {
            separable.insert(w.key.as_str(), p);
        }
    }
    let unseparated = || {
        words
            .iter()
            .filter(|w| !separable.contains_key(w.key.as_str()))
    };
    let strip_folded = |s: &str, target: &str| -> Option<usize> {
        let mut si = s.char_indices();
        let mut ti = target.chars();
        loop {
            match ti.next() {
                None => return Some(si.next().map_or(s.len(), |(i, _)| i)),
                Some(tc) => {
                    let (_, sc) = si.next()?;
                    if orthography.fold(sc) != orthography.fold(tc) {
                        return None;
                    }
                }
            }
        }
    };
    // Words made of a prefix and a word of the dictionary.
    let mut pairs: Vec<(&Word, &str, &str, &Word)> = Vec::new();
    for w in unseparated() {
        for (p, pk, rest) in PREFIX_LETTERS.filter_map(|n| split(w, n)) {
            if let Some(&base) = by_key.get(rest) {
                pairs.push((w, p, pk, base));
            }
        }
    }
    // What an inseparable prefix takes off each cell (the participle's
    // `ge`).
    let mut drops: Vec<BTreeMap<String, u32>> = vec![BTreeMap::new(); cells];
    for (w, p, _, base) in &pairs {
        for (c, votes) in drops.iter_mut().enumerate() {
            let (Some(mine), Some(theirs)) = (form(w, c), form(base, c)) else {
                continue;
            };
            if let Some(dropped) = mine
                .strip_prefix(p)
                .and_then(|tail| theirs.strip_suffix(tail))
            {
                *votes.entry(dropped.to_string()).or_default() += 1;
            }
        }
    }
    let drops: Vec<String> = drops
        .iter()
        .map(|v| v.iter().max_by_key(|e| *e.1).map(|e| e.0.clone()))
        .map(Option::unwrap_or_default)
        .collect();
    let drop = |c: usize| drops.get(c).map_or("", String::as_str);

    // Pair-based discovery of augmenting prefixes, junctions, and proven
    // counts against a lookup map of known bases `known`. Pass 1 uses the
    // dictionary's own lemmas; when syllabic augment is present, Pass 2
    // re-runs against dictionary lemmas plus peeled sibling bases so rare
    // preverbs (`υπερ`, `αφ`, `εφ`, `καθ`, `αντ`, `εγ`, `συλ`, `συσ`) can
    // match sibling stems and restore known prefix junctions.
    struct Discovered<'a> {
        has_syllabic: bool,
        augmenting: std::collections::BTreeSet<String>,
        assim_counted: std::collections::BTreeSet<String>,
        junctions: Vec<(Cow<'a, str>, Cow<'a, str>, Cow<'a, str>)>,
        counted: std::collections::BTreeSet<String>,
        before_vowel: std::collections::BTreeSet<String>,
    }
    let mut separated: BTreeMap<String, usize> = BTreeMap::new();
    for &p in separable.values() {
        *separated.entry(p.to_string()).or_default() += 1;
    }
    let separates = separated.values().any(|&n| n >= MIN_WORDS as usize);

    let word_keeps = |w: &Word,
                      p: &str,
                      pk: &str,
                      rest: &str,
                      known: &HashMap<String, Word>,
                      joining: &flexion::Prefixes<'_>,
                      is_aug: bool,
                      check_assim_consonant: bool|
     -> bool {
        let base = known.get(rest).filter(|b| b.key != w.key);
        let mine: Vec<(usize, &str)> = (0..cells).filter_map(|c| Some((c, form(w, c)?))).collect();
        let rest_first = rest.chars().next();
        let p_first = p.chars().next().map(|c| orthography.fold(c));
        let mut ext_aug_contradicts = 0usize;
        let mut non_p_unjoined = 0usize;
        let kept = mine.iter().filter(|&&(c, mine)| {
            let starts_like_p = mine.chars().next().map(|ch| orthography.fold(ch)) == p_first;
            let Some(unjoined) = joining.unjoin_in(orthography, pk, p, mine).and_then(|r| {
                (drop(c).is_empty() || !r.starts_with(drop(c))).then(|| format!("{}{r}", drop(c)))
            }) else {
                if !starts_like_p {
                    ext_aug_contradicts += 1;
                }
                return false;
            };
            if !starts_like_p {
                non_p_unjoined += 1;
            }
            if check_assim_consonant
                && let Some(rc) = rest_first
                && !orthography.is_vowel(rc)
                && let Some(u0) = unjoined.chars().next()
                && orthography.is_vowel(u0)
                && joining
                    .junctions
                    .iter()
                    .any(|(jpk, jh, _)| jpk.as_ref() == pk && jh.starts_with(u0))
                && unjoined
                    .chars()
                    .nth(1)
                    .is_some_and(|u1| orthography.fold(u1) != rc)
            {
                return false;
            }
            base.and_then(|b| form(b, c)).is_none_or(|theirs| {
                let t = theirs.strip_prefix(drop(c)).unwrap_or(theirs);
                let built = orthography.initial_only(&joining.join(pk, p, t).0);
                orthography.key(&built) == orthography.key(mine)
                    || orthography.key(theirs) == orthography.key(&unjoined)
            })
        });
        let (kept, seen) = (kept.count(), mine.len());
        if ext_aug_contradicts > 0 && non_p_unjoined == 0 && base.is_none() {
            return false;
        }
        seen > 0
            && if is_aug {
                5 * kept >= 4 * seen
            } else {
                kept == seen
            }
    };

    let discover = |known: &HashMap<String, Word>,
                    extra_counted: &std::collections::BTreeSet<String>,
                    extra_junctions: &[(Cow<'a, str>, Cow<'a, str>, Cow<'a, str>)],
                    allow_allomorphs: bool|
     -> Discovered<'a> {
        type MetEntry<'b> = (
            crate::HashSet<&'b str>,
            BTreeMap<&'b str, crate::HashSet<&'b str>>,
        );
        let mut met: BTreeMap<(String, char), BTreeMap<String, MetEntry<'_>>> = BTreeMap::new();
        let mut syllabic_aug: BTreeMap<String, crate::HashSet<String>> = BTreeMap::new();
        let mut syllabic_heads: BTreeMap<char, crate::HashSet<String>> = BTreeMap::new();
        let mut temporal_aug: BTreeMap<String, crate::HashSet<String>> = BTreeMap::new();
        for w in unseparated() {
            for (p, pk, rest) in PREFIX_LETTERS.filter_map(|n| split(w, n)) {
                let Some(base) = known.get(rest) else {
                    continue;
                };
                if base.key == w.key {
                    continue;
                }
                for c in 0..cells {
                    let (Some(mine), Some(theirs)) = (form(w, c), form(base, c)) else {
                        continue;
                    };
                    let theirs = theirs.strip_prefix(drop(c)).unwrap_or(theirs);
                    let Some(head) = theirs.chars().next() else {
                        continue;
                    };
                    let tail = theirs.get(head.len_utf8()..).unwrap_or("");
                    let tail_inner = strip_initial(tail);
                    let Some(joined) = mine.strip_suffix(tail_inner.as_str()) else {
                        continue;
                    };
                    let mut base_chars = base.letters.chars();
                    let first_ch = base_chars.next();
                    let second_ch = base_chars.next();
                    let third_ch = base_chars.next();
                    let first = first_ch.map(|ch| strip_initial(&ch.to_string()));
                    let second = second_ch.map(|ch| strip_initial(&ch.to_string()));
                    let third = third_ch.map(|ch| strip_initial(&ch.to_string()));
                    let plain_head = strip_initial(&head.to_string());
                    let tail_first = tail_inner.chars().next().map(|ch| ch.to_string());
                    let diphthong_mut = first_ch.is_some_and(|c| orthography.is_vowel(c))
                        && second_ch.is_some_and(|c| orthography.is_vowel(c))
                        && orthography.is_vowel(head)
                        && third.is_some()
                        && tail_first == third
                        && tail_inner.chars().count() >= 2;
                    let syllabic =
                        first.as_deref() != Some(plain_head.as_str()) && tail_first == first;
                    let temporal = first.as_deref() != Some(plain_head.as_str())
                        && ((second.is_some()
                            && tail_first == second
                            && tail_inner.chars().count() >= 2)
                            || diphthong_mut);
                    if joined
                        .chars()
                        .next()
                        .zip(p.chars().next())
                        .is_some_and(|(a, b)| orthography.fold(a) == orthography.fold(b))
                    {
                        if syllabic {
                            syllabic_aug
                                .entry(pk.to_string())
                                .or_default()
                                .insert(w.key.clone());
                            if orthography.is_vowel(head) {
                                syllabic_heads
                                    .entry(head)
                                    .or_default()
                                    .insert(w.key.clone());
                            }
                        } else if temporal {
                            temporal_aug
                                .entry(pk.to_string())
                                .or_default()
                                .insert(w.key.clone());
                        }
                    }
                    let plain_join = if syllabic {
                        format!("{p}{head}")
                    } else {
                        orthography.initial_only(&format!("{p}{head}"))
                    };
                    if joined != plain_join {
                        let by = met.entry((pk.to_string(), head)).or_default();
                        let entry = by.entry(orthography.key(joined)).or_default();
                        entry.0.insert(&w.key);
                        entry.1.entry(joined).or_default().insert(&w.key);
                    }
                }
            }
        }
        let has_syllabic = syllabic_aug.values().any(|w| w.len() >= MIN_WORDS as usize);
        let mut augmented = syllabic_aug;
        if has_syllabic {
            for (pk, ws) in temporal_aug {
                augmented.entry(pk).or_default().extend(ws);
            }
        }
        // Pass 2: discover assimilated consonant-final allomorphs of already-
        // proven augmenting prefixes (`συν + ἐ → σῠνε` restored by `συσ`,
        // `συλ`, `συρ`, `συ`; `ξυν → ξυσ`; `εν → εγ`, `ελ`) directly from
        // training words whose augmented forms restore the known junction
        // before the same consonant-initial stem.
        let mut assim_junctions: BTreeMap<(String, String), String> = BTreeMap::new();
        let mut assim_counted: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        if allow_allomorphs && has_syllabic {
            // Collect Pass-1 syllabic-augment junctions `(parent_pk, head, joined)`
            // whose `parent_pk` ends in a consonant (so consonant assimilation
            // or drop applies).
            let parent_juncs: Vec<(&str, &str, &str)> = extra_junctions
                .iter()
                .filter_map(|(pk, head, joined)| {
                    let last = pk.chars().last()?;
                    let h = head.chars().next()?;
                    (!orthography.is_vowel(last) && orthography.is_vowel(h)).then_some((
                        pk.as_ref(),
                        head.as_ref(),
                        joined.as_ref(),
                    ))
                })
                .collect();
            // Per `(pk, head, joined)`: `(distinct_words, distinct_known_base_words)`.
            type VoteSets<'b> = (
                std::collections::BTreeSet<&'b str>,
                std::collections::BTreeSet<&'b str>,
            );
            let mut votes: BTreeMap<(String, String, String), VoteSets<'_>> = BTreeMap::new();
            for w in unseparated() {
                // Skip words already covered by a known Pass-1 prefix with a
                // consonant-initial rest.
                let mine: Vec<&str> = (0..cells).filter_map(|c| form(w, c)).collect();
                if mine.is_empty() {
                    continue;
                }
                for &(parent_pk, head, joined) in &parent_juncs {
                    let parent_chars: Vec<char> = parent_pk.chars().collect();
                    let plen = parent_chars.len();
                    if plen < 2 {
                        continue;
                    }
                    // Candidate lengths: substitution (`plen`) sharing first
                    // `plen - 1` chars, or final-consonant drop (`plen - 1 >= 2`).
                    let mut try_lens = vec![plen];
                    if plen >= 3 {
                        try_lens.push(plen - 1);
                    }
                    for n in try_lens {
                        let Some((p, pk, rest_key)) = split(w, n) else {
                            continue;
                        };
                        if pk == parent_pk || extra_counted.contains(pk) {
                            continue;
                        }
                        let pk_chars: Vec<char> = pk.chars().collect();
                        let shared = pk_chars
                            .iter()
                            .zip(&parent_chars)
                            .take_while(|(a, b)| a == b)
                            .count();
                        if n == plen && shared + 1 != plen {
                            continue;
                        }
                        if n + 1 == plen && shared != n {
                            continue;
                        }
                        let Some(c_init) = rest_key.chars().next() else {
                            continue;
                        };
                        if orthography.is_vowel(c_init) {
                            continue;
                        }
                        // Check internal-augment restoration: at least one form
                        // starts with folded `joined` followed by the same
                        // initial consonant `c_init`, and >= 80% of forms start
                        // with folded `p` or folded `joined`.
                        let mut restored = false;
                        let mut covered = 0usize;
                        for &f in &mine {
                            if let Some(at) = strip_folded(f, joined)
                                && let Some(tail) = f.get(at..)
                                && tail
                                    .chars()
                                    .next()
                                    .is_some_and(|c| orthography.fold(c) == c_init)
                            {
                                restored = true;
                                covered += 1;
                            } else if strip_folded(f, p).is_some() {
                                covered += 1;
                            }
                        }
                        if restored && 5 * covered >= 4 * mine.len() {
                            let entry = votes
                                .entry((pk.to_string(), head.to_string(), joined.to_string()))
                                .or_default();
                            entry.0.insert(w.key.as_str());
                            if known.contains_key(rest_key) {
                                entry.1.insert(w.key.as_str());
                            }
                            augmented
                                .entry(pk.to_string())
                                .or_default()
                                .insert(w.key.clone());
                        }
                    }
                }
            }
            // Group winning `(head, joined)` per assimilated `pk`.
            let mut best_by_pk: BTreeMap<(String, String), (String, usize, usize)> =
                BTreeMap::new();
            for ((pk, head, joined), (tot_ws, kb_ws)) in votes {
                let (tot, kb) = (tot_ws.len(), kb_ws.len());
                let keep = if extra_junctions.iter().any(|(ppk, _, j)| {
                    j.as_ref() == joined && pk.chars().count() == ppk.chars().count()
                }) {
                    // Substitution (`συσ`, `ξυσ`, `συλ`, `εγ`, `ελ`): accept
                    // with >= 2 restoring words or >= 1 with a known sibling base.
                    tot >= 2 || kb >= 1
                } else {
                    // Consonant-drop (`συ`, `ξυ`): require >= 2 restoring words.
                    tot >= 2
                };
                if keep {
                    let key = (pk, head);
                    let replace = best_by_pk
                        .get(&key)
                        .is_none_or(|(_, bt, bkb)| (tot, kb) > (*bt, *bkb));
                    if replace {
                        best_by_pk.insert(key, (joined, tot, kb));
                    }
                }
            }
            for ((pk, head), (joined, _, _)) in best_by_pk {
                assim_counted.insert(pk.clone());
                assim_junctions.insert((pk, head), joined);
            }
        }
        // Pass 2: also detect unseen-base internal syllabic augment for
        // prefixes (e.g. `υπερ` before consonant stems) using the POS's
        // dominant syllabic augment vowel inferred strictly from syllabic pairs.
        let mut unseen_aug_counted: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        if allow_allomorphs
            && has_syllabic
            && let Some((&aug_head, _)) = syllabic_heads
                .iter()
                .max_by_key(|&(&c, ws)| (ws.len(), std::cmp::Reverse(c)))
        {
            let aug_plain = orthography.fold(aug_head);
            // Per candidate `pk` (len 3..=6, not already counted):
            // `(restoring_words, known_base_words)`.
            let mut internal: BTreeMap<String, (usize, usize)> = BTreeMap::new();
            for w in unseparated() {
                let mine: Vec<&str> = (0..cells).filter_map(|c| form(w, c)).collect();
                if mine.is_empty() {
                    continue;
                }
                for n in 3..=6usize {
                    let Some((p, pk, rest_key)) = split(w, n) else {
                        break;
                    };
                    if extra_counted.contains(pk) || assim_counted.contains(pk) {
                        continue;
                    }
                    let Some(c_init) = rest_key.chars().next() else {
                        continue;
                    };
                    if orthography.is_vowel(c_init) {
                        continue;
                    }
                    // Check internal augment `p + aug_plain + c_init...`
                    let mut has_int_aug = false;
                    let mut covered = 0usize;
                    for &f in &mine {
                        if let Some(at) = strip_folded(f, p)
                            && let Some(tail) = f.get(at..)
                        {
                            covered += 1;
                            let mut tc = tail.chars();
                            if tc.next().is_some_and(|c| orthography.fold(c) == aug_plain)
                                && tc.next().is_some_and(|c| orthography.fold(c) == c_init)
                            {
                                has_int_aug = true;
                            }
                        }
                    }
                    if has_int_aug && 5 * covered >= 4 * mine.len() {
                        let e = internal.entry(pk.to_string()).or_default();
                        e.0 += 1;
                        if known.contains_key(rest_key) {
                            e.1 += 1;
                        }
                        augmented
                            .entry(pk.to_string())
                            .or_default()
                            .insert(w.key.clone());
                    }
                }
            }
            for (pk, (tot, kb)) in internal {
                if tot >= MIN_WORDS as usize && kb >= 1 {
                    unseen_aug_counted.insert(pk.clone());
                    // Ensure the breathing-restoring junction exists.
                    if !assim_junctions.contains_key(&(pk.clone(), aug_head.to_string())) {
                        // Prefer the most common surface prefix spelling from words starting with `pk`.
                        let mut surf: BTreeMap<String, usize> = BTreeMap::new();
                        let n = pk.chars().count();
                        for w in unseparated() {
                            if w.key.starts_with(pk.as_str()) {
                                let ps: String = w.letters.chars().take(n).collect();
                                *surf.entry(ps).or_default() += 1;
                            }
                        }
                        if let Some((best_p, _)) = surf
                            .into_iter()
                            .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
                        {
                            assim_junctions
                                .insert((pk, aug_head.to_string()), format!("{best_p}{aug_plain}"));
                        }
                    }
                }
            }
        }
        let augmenting = |pk: &str| {
            augmented
                .get(pk)
                .is_some_and(|w| w.len() >= MIN_WORDS as usize)
                || assim_counted.contains(pk)
                || unseen_aug_counted.contains(pk)
        };
        let mut junc_map: BTreeMap<(String, String), String> = BTreeMap::new();
        for (pk, head, joined) in extra_junctions {
            junc_map.insert((pk.to_string(), head.to_string()), joined.to_string());
        }
        for ((pk, head), joined) in met {
            if !augmenting(&pk) {
                continue;
            }
            let Some((_, (by, surfaces))) = joined.into_iter().max_by_key(|(_, (by, _))| by.len())
            else {
                continue;
            };
            if by.len() < MIN_WORDS as usize {
                continue;
            }
            let Some((surface, _)) = surfaces
                .into_iter()
                .max_by(|a, b| a.1.len().cmp(&b.1.len()).then_with(|| b.0.cmp(a.0)))
            else {
                continue;
            };
            junc_map.insert((pk, head.to_string()), surface.to_string());
        }
        for ((pk, head), joined) in assim_junctions {
            junc_map.entry((pk, head)).or_insert(joined);
        }
        let junctions: Vec<(Cow<'a, str>, Cow<'a, str>, Cow<'a, str>)> = junc_map
            .into_iter()
            .map(|((pk, head), joined)| (Cow::Owned(pk), Cow::Owned(head), Cow::Owned(joined)))
            .collect();
        let joining = flexion::Prefixes {
            prefixes: Cow::Borrowed(&[]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&junctions),
        };
        let keeps = |w: &Word, p: &str, pk: &str, rest: &str| {
            word_keeps(
                w,
                p,
                pk,
                rest,
                known,
                &joining,
                augmenting(pk),
                assim_counted.contains(pk),
            )
        };
        let mut proven: BTreeMap<String, usize> = BTreeMap::new();
        let mut proven_vowel: BTreeMap<String, usize> = BTreeMap::new();
        for w in unseparated() {
            let first = PREFIX_LETTERS
                .map_while(|n| split(w, n))
                .find(|&(p, pk, rest)| {
                    known.get(rest).is_some_and(|b| b.key != w.key) && keeps(w, p, pk, rest)
                });
            if let Some((_, pk, rest)) = first {
                *proven.entry(pk.to_string()).or_default() += 1;
                if rest.chars().next().is_some_and(|c| orthography.is_vowel(c)) {
                    *proven_vowel.entry(pk.to_string()).or_default() += 1;
                }
            }
        }
        let bare = |p: &str| separated.get(p).is_some_and(|&n| n >= 2) && !proven.contains_key(p);
        let mut counted: std::collections::BTreeSet<String> = separated
            .iter()
            .chain(&proven)
            .filter(|&(p, &n)| {
                (n >= MIN_WORDS as usize && (separates || augmenting(p))) || (separates && bare(p))
            })
            .map(|(p, _)| p.clone())
            .collect();
        counted.extend(extra_counted.iter().cloned());
        counted.extend(assim_counted.iter().cloned());
        counted.extend(unseen_aug_counted.iter().cloned());
        // Pass 2: prevocalic elided/aspirated allomorphs of vowel-final core
        // prefixes (`αντι → αντ`, `μετα → μετ`, `αμφι → αμφ`, `απο → απ → αφ`,
        // `υπο → υπ → υφ`, etc.) supported by at least one proven augmenting
        // pair whose bases all start with a vowel. Consonant mutation requires
        // both the stem's final char and `pk`'s final char to be consonants so
        // vowel diphthongs (`ευ`) are never mistaken for elided preverbs.
        let mut forced_before_vowel: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        if allow_allomorphs && has_syllabic {
            let vowel_final_stems: Vec<Vec<char>> = extra_counted
                .iter()
                .filter_map(|p| {
                    let mut chars: Vec<char> = p.chars().collect();
                    let last = chars.pop()?;
                    (chars.len() >= 2 && orthography.is_vowel(last)).then_some(chars)
                })
                .collect();
            for (pk, &n) in &proven {
                if counted.contains(pk)
                    || n == 0
                    || proven_vowel.get(pk) != Some(&n)
                    || augmented.get(pk).is_none_or(|ws| ws.is_empty())
                {
                    continue;
                }
                let pk_chars: Vec<char> = pk.chars().collect();
                let Some(&pk_last) = pk_chars.last() else {
                    continue;
                };
                let matches_parent = vowel_final_stems.iter().any(|stem| {
                    if stem.len() != pk_chars.len() {
                        return false;
                    }
                    if *stem == pk_chars {
                        return true;
                    }
                    let Some(&stem_last) = stem.last() else {
                        return false;
                    };
                    !orthography.is_vowel(stem_last)
                        && !orthography.is_vowel(pk_last)
                        && pk_chars
                            .iter()
                            .zip(stem)
                            .take(stem.len().saturating_sub(1))
                            .all(|(a, b)| a == b)
                });
                if matches_parent {
                    counted.insert(pk.clone());
                    forced_before_vowel.insert(pk.clone());
                }
            }
        }
        let before_vowel: std::collections::BTreeSet<String> = counted
            .iter()
            .filter(|pk| {
                forced_before_vowel.contains(pk.as_str())
                    || (has_syllabic
                        && !separated.contains_key(pk.as_str())
                        && proven.get(pk.as_str()).is_some_and(|&n| {
                            n > 0
                                && proven_vowel.get(pk.as_str()) == Some(&n)
                                && (n >= 5
                                    || counted.iter().any(|other| {
                                        other.len() > pk.len() && other.starts_with(pk.as_str())
                                    }))
                        }))
            })
            .cloned()
            .collect();
        let mut augmenting_set: std::collections::BTreeSet<String> = augmented
            .iter()
            .filter(|(_, ws)| ws.len() >= MIN_WORDS as usize)
            .map(|(pk, _)| pk.clone())
            .collect();
        augmenting_set.extend(assim_counted.iter().cloned());
        augmenting_set.extend(unseen_aug_counted.iter().cloned());
        augmenting_set.extend(forced_before_vowel.iter().cloned());
        Discovered {
            has_syllabic,
            augmenting: augmenting_set,
            assim_counted,
            junctions,
            counted,
            before_vowel,
        }
    };

    // Pass 1: discover core prefixes from direct dictionary pairs.
    let dict_known: HashMap<String, Word> =
        words.iter().map(|w| (w.key.clone(), w.clone())).collect();
    let empty_set = std::collections::BTreeSet::new();
    let pass1 = discover(&dict_known, &empty_set, &[], false);
    if pass1.counted.is_empty() {
        return Ok((None, Vec::new()));
    }

    // Helper to pick the best prefix for a word given a discovered set, and
    // peel it once into a base Word.
    let peel_once = |w: &Word,
                     disc: &Discovered<'a>,
                     known: &HashMap<String, Word>,
                     allow_separable: bool|
     -> Option<(String, usize, String, String, Separation, Option<Word>)> {
        let joining = flexion::Prefixes {
            prefixes: Cow::Borrowed(&[]),
            listed: Cow::Borrowed(&[]),
            placement: Cow::Borrowed(&[]),
            drops: Cow::Borrowed(&[]),
            junctions: Cow::Borrowed(&disc.junctions),
        };
        let unjoin = |pk: &str, p: &str, c: usize, mine: &str| -> Option<String> {
            let rest = joining.unjoin_in(orthography, pk, p, mine)?;
            (drop(c).is_empty() || !rest.starts_with(drop(c))).then(|| format!("{}{rest}", drop(c)))
        };
        let is_bv = |pk: &str| disc.before_vowel.contains(pk);
        let is_aug = |pk: &str| disc.augmenting.contains(pk);
        let keeps = |p: &str, pk: &str, rest: &str| {
            word_keeps(
                w,
                p,
                pk,
                rest,
                known,
                &joining,
                is_aug(pk),
                disc.assim_counted.contains(pk),
            )
        };
        let best = disc
            .counted
            .iter()
            .filter_map(|pk| {
                let pk = pk.as_str();
                let rest_key = w.key.strip_prefix(pk)?;
                if rest_key.chars().count() < 3
                    || (is_bv(pk)
                        && !rest_key
                            .chars()
                            .next()
                            .is_some_and(|c| orthography.is_vowel(c)))
                {
                    return None;
                }
                // Do not let a shorter sibling prefix (`κατ`, `απ`, `συ`, `ξυ`)
                // steal a word that begins with a longer non-prevocalic prefix
                // followed by a consonant (`κατα+λεγω`, `συγ+γραφω`, `συν+τιθημι`)
                // unless its rest is itself a known base.
                if disc.has_syllabic
                    && !known.contains_key(rest_key)
                    && disc.counted.iter().any(|other| {
                        other.len() > pk.len()
                            && other.starts_with(pk)
                            && !is_bv(other)
                            && w.key.strip_prefix(other.as_str()).is_some_and(|r| {
                                r.chars().count() >= 3
                                    && !r.chars().next().is_some_and(|c| orthography.is_vowel(c))
                            })
                    })
                {
                    return None;
                }
                let hiatus = !is_bv(pk)
                    && rest_key
                        .chars()
                        .next()
                        .is_some_and(|c| orthography.is_vowel(c))
                    && disc.counted.iter().any(|shorter| {
                        is_bv(shorter)
                            && shorter.len() < pk.len()
                            && pk.starts_with(shorter.as_str())
                    });
                let n = pk.chars().count();
                let prefix: String = w.letters.chars().take(n).collect();
                let separation =
                    if allow_separable && separable.get(w.key.as_str()) == Some(&prefix.as_str()) {
                        Separation::Separable
                    } else if keeps(&prefix, pk, rest_key) {
                        Separation::Inseparable
                    } else {
                        Separation::Neither
                    };
                let rest_known = known.contains_key(rest_key)
                    || (disc.has_syllabic
                        && !is_bv(pk)
                        && disc.counted.iter().any(|p2| {
                            !is_bv(p2)
                                && rest_key.strip_prefix(p2.as_str()).is_some_and(|r2| {
                                    r2.chars().count() >= 3 && known.contains_key(r2)
                                })
                        }));
                let rank: u8 = match separation {
                    Separation::Separable => 3,
                    Separation::Inseparable if rest_known => 2,
                    Separation::Inseparable => 1,
                    Separation::Neither => 0,
                };
                Some((
                    rank,
                    !hiatus,
                    pk.len(),
                    pk.to_string(),
                    n,
                    prefix,
                    rest_key.to_string(),
                    separation,
                ))
            })
            .max_by_key(|e| (e.0, e.1, e.2))?;
        let (_, _, _, pk, n, prefix, rest_key, separation) = best;
        if separation == Separation::Neither {
            return Some((pk, n, prefix, rest_key, separation, None));
        }
        let mut base = w.clone();
        base.letters = w.letters.chars().skip(n).collect();
        base.key = rest_key.clone();
        base.stress = None;
        base.entry = false;
        for (c, forms) in base.cells.iter_mut().enumerate() {
            let rests: Option<Vec<String>> = forms
                .iter()
                .map(|f| match separation {
                    Separation::Separable => f
                        .letters
                        .strip_suffix(prefix.as_str())
                        .and_then(|s| s.strip_suffix(' '))
                        .or_else(|| f.letters.strip_prefix(prefix.as_str()))
                        .map(str::to_string),
                    _ => unjoin(&pk, &prefix, c, &f.letters),
                })
                .collect();
            match rests {
                Some(rests) => {
                    for (f, rest) in forms.iter_mut().zip(rests) {
                        (f.letters, f.stress) = (rest, None);
                    }
                }
                None => forms.clear(),
            }
        }
        Some((pk, n, prefix, rest_key, separation, Some(base)))
    };

    // Pass 2 (only in POS with syllabic augment): peel Pass-1 compounds
    // recursively to build an extended base pool (including sibling stems and
    // intermediate stacked bases), then discover rare/assimilated/prevocalic
    // preverbs against the extended pool.
    let pass1_counted = pass1.counted.clone();
    let (mut disc, extended_known) = if pass1.has_syllabic {
        let mut ext = dict_known.clone();
        let merge_base = |ext: &mut HashMap<String, Word>, b: &Word| match ext.get_mut(&b.key) {
            Some(known) => {
                for (mine, theirs) in known.cells.iter_mut().zip(&b.cells) {
                    if mine.is_empty() && !theirs.is_empty() {
                        *mine = theirs.clone();
                    }
                }
            }
            None => {
                ext.insert(b.key.clone(), b.clone());
            }
        };
        for w in words {
            if let Some((_, _, _, _, Separation::Inseparable, Some(mut base))) =
                peel_once(w, &pass1, &dict_known, true)
            {
                merge_base(&mut ext, &base);
                for _ in 0..2 {
                    let Some((_, _, _, _, Separation::Inseparable, Some(next))) =
                        peel_once(&base, &pass1, &dict_known, false)
                    else {
                        break;
                    };
                    merge_base(&mut ext, &next);
                    base = next;
                }
            }
        }
        let pass2 = discover(&ext, &pass1.counted, &pass1.junctions, true);
        (pass2, ext)
    } else {
        (pass1, dict_known)
    };

    // Prune Pass-2-only prefixes whose direct inseparable count doesn't beat
    // `Neither` (e.g. `ξυρ 0/1`, `συρ 1/3`), then do the final peel cleanly.
    if disc.has_syllabic {
        let mut p2_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for w in words {
            if let Some((pk, _, _, _, sep, _)) = peel_once(w, &disc, &extended_known, true) {
                let e = p2_counts.entry(pk).or_default();
                match sep {
                    Separation::Inseparable => e.0 += 1,
                    Separation::Neither => e.1 += 1,
                    Separation::Separable => {}
                }
            }
        }
        let drop_p2: std::collections::BTreeSet<String> = disc
            .counted
            .iter()
            .filter(|pk| {
                !pass1_counted.contains(*pk)
                    && p2_counts
                        .get(*pk)
                        .is_none_or(|&(insep, neith)| insep == 0 || insep < neith)
            })
            .cloned()
            .collect();
        if !drop_p2.is_empty() {
            disc.counted.retain(|pk| !drop_p2.contains(pk));
            disc.before_vowel.retain(|pk| !drop_p2.contains(pk));
            disc.augmenting.retain(|pk| !drop_p2.contains(pk));
            disc.assim_counted.retain(|pk| !drop_p2.contains(pk));
            disc.junctions
                .retain(|(pk, _, _)| !drop_p2.contains(pk.as_ref()));
        }
    }

    // Final peeling: record each word's direct prefix separation for counts
    // and exception listing, and recursively peel stacked inseparable prefixes
    // (up to depth 3) so stacked compounds contribute their true simplex base.
    let mut bases: Vec<(String, Word)> = Vec::new();
    let mut what: Vec<(String, &str, Separation)> = Vec::new();
    for w in words {
        let Some((pk, _, _, _, separation, base)) = peel_once(w, &disc, &extended_known, true)
        else {
            continue;
        };
        what.push((pk, &w.key, separation));
        let Some(mut base) = base else {
            continue;
        };
        if separation == Separation::Inseparable && disc.has_syllabic {
            for _ in 0..2 {
                let Some((_, _, _, _, Separation::Inseparable, Some(next))) =
                    peel_once(&base, &disc, &extended_known, false)
                else {
                    break;
                };
                base = next;
            }
        }
        bases.push((w.key.clone(), base));
    }
    // Where a separable prefix goes, cell by cell.
    let placement = (0..cells)
        .map(|c| {
            let (mut before, mut after) = (0usize, 0usize);
            for w in words {
                let (Some(p), Some(f)) = (separable.get(w.key.as_str()), form(w, c)) else {
                    continue;
                };
                if f.ends_with(&format!(" {p}")) {
                    after += 1;
                } else if f.starts_with(p) {
                    before += 1;
                }
            }
            if after > before {
                flexion::Placement::After
            } else {
                flexion::Placement::Before
            }
        })
        .collect();
    // Each prefix's counts; words that go against most are listed.
    const KINDS: [Separation; 3] = [
        Separation::Separable,
        Separation::Inseparable,
        Separation::Neither,
    ];
    let mut prefixes: Vec<flexion::Prefix<'a>> = Vec::new();
    let mut listed: Vec<(Cow<'a, str>, Separation)> = Vec::new();
    for p in &disc.counted {
        let mine = what.iter().filter(|e| e.0 == *p);
        // In `usize`, in one pass: no more than there are words.
        let (mut separable, mut inseparable, mut neither) = (0usize, 0usize, 0usize);
        for e in mine.clone() {
            *match e.2 {
                Separation::Separable => &mut separable,
                Separation::Inseparable => &mut inseparable,
                Separation::Neither => &mut neither,
            } += 1;
        }
        let n = [separable, inseparable, neither];
        let most = KINDS.into_iter().zip(n).max_by_key(|e| e.1);
        let most = most.map_or(Separation::Neither, |e| e.0);
        listed.extend(
            mine.filter(|e| e.2 != most)
                .map(|e| (Cow::Owned(e.1.to_string()), e.2)),
        );
        let mut counts = prefix_counts(p, n)?;
        if disc.before_vowel.contains(p) {
            counts = counts.before_vowel();
        }
        prefixes.push(flexion::Prefix {
            letters: Cow::Owned(p.clone()),
            counts,
        });
    }
    listed.sort();
    let prefixes = flexion::Prefixes {
        prefixes: Cow::Owned(prefixes),
        listed: Cow::Owned(listed),
        placement: Cow::Owned(placement),
        drops: Cow::Owned(drops.into_iter().map(Cow::Owned).collect()),
        junctions: Cow::Owned(disc.junctions),
    };
    Ok((Some(prefixes), bases))
}

/// Prefix `p`'s counts from how many of its words separate it, keep it and
/// do neither, as a grammar keeps them (`u32`s): more words than that is an
/// error naming the prefix, as are counts [`flexion::PrefixCounts::new`]
/// refuses.
pub(super) fn prefix_counts(
    p: &str,
    [separable, inseparable, neither]: [usize; 3],
) -> Result<flexion::PrefixCounts, String> {
    let too_many = || format!("prefix {p}: more words than a grammar counts");
    let words = (separable.checked_add(inseparable)).and_then(|n| n.checked_add(neither));
    let count = |n: usize| u32::try_from(n).map_err(|_| too_many());
    let words = count(words.ok_or_else(too_many)?)?;
    flexion::PrefixCounts::new(count(separable)?, count(inseparable)?, words)
        .map_err(|e| format!("prefix {p}: {e}"))
}

/// Word `w` split after its first `n` letters: the prefix's letters and
/// key, and the rest's key. `None` unless three letters or more are left,
/// and its key has as many letters as it.
fn split(w: &Word, n: usize) -> Option<(&str, &str, &str)> {
    let at = w.letters.char_indices().nth(n)?.0;
    let key_at = w.key.char_indices().nth(n)?.0;
    let (p, rest) = w.letters.split_at(at);
    let (pk, rest_key) = w.key.split_at(key_at);
    (rest.chars().count() >= 3 && w.key.chars().count() == w.letters.chars().count())
        .then_some((p, pk, rest_key))
}
