//! Learning a [`Choice`]: ordered ending rules and the words they get wrong.
//!
//! Endings are considered from short to long. An ending becomes a rule when
//! it pays for itself (minimum description length): telling the values of
//! the words with that ending by the rule's own counts, rather than by the
//! broader rule that decides them now, saves more bits than writing the rule
//! down costs. The words the finished rules still get wrong, judged exactly
//! as the runtime reads them, are listed.

use crate::HashMap;
use flexion::{
    BaseTable, Choice, Cue, CueKind, Label, MIN_PREFIXED_STEM, RELATIVE_SEP, Rule,
    min_relative_stem, project_cue, relative_hash,
};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

/// The longest ending a rule looks at, in letters.
pub const MAX_ENDING: usize = 8;

/// Longest lemma ending stripped when probing cross-POS relatives, in letters.
const MAX_REL_STRIP: usize = 2;

/// Longest appended relative suffix considered, in letters.
const MAX_REL_SUFFIX: usize = 8;

/// Minimum training support for a cross-POS relative probe.
const MIN_REL_SUPPORT: u32 = 5;

/// Maximum kept cross-POS relative probes per choice.
const MAX_REL_PROBES: usize = 48;

/// How a choice is learned.
#[derive(Debug, Clone, Copy)]
pub struct Settings {
    /// Bits a rule costs: what it must save to be kept.
    pub rule_bits: f64,
    /// Bits a rule costs for each letter of its ending, on top.
    pub letter_bits: f64,
    /// Words a rule must cover.
    pub min_gain: u32,
    /// See [`flexion::Choice::read`].
    pub smoothing: f32,
}

impl Settings {
    /// For a choice of detail (how an ending changes, where an accent
    /// goes), whose rules pay a bit for each letter they read when this
    /// doesn't say otherwise.
    #[must_use]
    pub fn detail(self) -> Settings {
        let letter_bits = if self.letter_bits > 0.0 {
            self.letter_bits
        } else {
            1.0
        };
        Settings {
            letter_bits,
            ..self
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            rule_bits: 1.0,
            letter_bits: 0.0,
            min_gain: 2,
            smoothing: 2.0,
        }
    }
}

/// Select the kept ending rules from `examples`, in selection order.
fn learn_rules<'a, L: Label + Hash + Ord>(
    examples: &[(String, L)],
    settings: Settings,
) -> Vec<Rule<'a, L>> {
    // Every ending's counts.
    let mut counts: HashMap<String, BTreeMap<L, u32>> = HashMap::default();
    for (word, value) in examples {
        for ending in endings(word) {
            *counts
                .entry(ending.to_string())
                .or_default()
                .entry(*value)
                .or_default() += 1;
        }
    }
    let mut by_length: Vec<(&String, &BTreeMap<L, u32>)> = counts.iter().collect();
    by_length.sort_by_key(|&(e, _)| (e.chars().count(), e));
    // Kept rules, by ending, with what the runtime makes of each (see
    // [`flexion::blend`]).
    let mut kept: HashMap<&str, Vec<(L, f64)>> = HashMap::default();
    let mut rules: Vec<Rule<'a, L>> = Vec::new();
    for (ending, c) in &by_length {
        let mut list: Vec<(L, u32)> = c.iter().map(|(&l, &n)| (l, n)).collect();
        // A rule costs its bits, and more for each letter it reads.
        #[allow(clippy::cast_precision_loss)]
        let cost = settings.rule_bits + settings.letter_bits * ending.chars().count() as f64;
        // The rule deciding these words now: the longest kept ending (the
        // empty one is always kept).
        let current = match endings(ending).skip(1).find_map(|e| kept.get(e)) {
            _ if ending.is_empty() => &[][..],
            Some(current)
                if c.values().sum::<u32>() >= settings.min_gain
                    && saved_bits(&list, current, settings.smoothing) >= cost =>
            {
                current
            }
            _ => continue,
        };
        let dist = flexion::blend(&list, current, settings.smoothing);
        kept.insert(ending.as_str(), dist);
        list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        rules.push(Rule {
            ending: Cow::Owned((*ending).clone()),
            counts: Cow::Owned(list),
            regular: false,
        });
    }
    rules
}

/// Learn which value a word takes from `examples` (`(word, value)`; a word
/// may have several, homographs). `fits` says whether a word can take a
/// value at all (the runtime asks the same).
pub fn learn<'a, L: Label + Hash + Ord>(
    examples: &[(String, L)],
    settings: Settings,
    fits: impl Fn(&str, L) -> bool,
) -> Choice<'a, L> {
    let mut choice = ruled(examples, settings);
    collect_exceptions(&mut choice, examples, "", &[], settings.smoothing, &fits);
    choice
}

/// The rules `examples` teach, by ending, with no exceptions or cues yet.
fn ruled<'a, L: Label + Hash + Ord>(examples: &[(String, L)], settings: Settings) -> Choice<'a, L> {
    let mut rules = learn_rules(examples, settings);
    rules.sort_by(|a, b| flexion::by_ending(&a.ending, &b.ending));
    Choice {
        side: flexion::Side::End,
        rules: Cow::Owned(rules),
        exceptions: Cow::Owned(Vec::new()),
        cues: Cow::Borrowed(&[]),
    }
}

/// Candidate backoff smoothing weights considered by [`select_smoothing`].
const SMOOTHING_GRID: [f32; 5] = [0.5, 1.0, 2.0, 4.0, 8.0];

/// Select a backoff `smoothing` weight via 5-fold word-disjoint cross-validation
/// on `examples`, falling back to `settings.smoothing` unless a candidate beats it
/// on held-out NLL in at least 4 of 5 folds, strictly reduces total NLL, and
/// passes the one-sided paired McNemar test (`p <= 0.05`) on deduplicated words.
pub fn select_smoothing<L: Label + Hash + Ord>(
    examples: &[(String, L)],
    settings: Settings,
    fits: &impl Fn(&str, L) -> bool,
) -> f32 {
    const FOLDS: usize = 5;
    const MIN_EXAMPLES: usize = 40;

    if examples.len() < MIN_EXAMPLES {
        return settings.smoothing;
    }
    let folds: Vec<usize> = examples.iter().map(|(w, _)| fold_of(w)).collect();
    let mut fold_train: [Vec<(String, L)>; FOLDS] = Default::default();
    for (ex, &f) in examples.iter().zip(&folds) {
        for (k, bucket) in fold_train.iter_mut().enumerate() {
            if k != f {
                bucket.push(ex.clone());
            }
        }
    }
    if fold_train.iter().any(|t| t.len() < 4) {
        return settings.smoothing;
    }
    let base_choices: Vec<Choice<'static, L>> = fold_train
        .iter()
        .map(|train| {
            let mut r = learn_rules(train, settings);
            r.sort_by(|a, b| flexion::by_ending(&a.ending, &b.ending));
            Choice {
                side: flexion::Side::End,
                rules: Cow::Owned(r),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            }
        })
        .collect();
    let n_classes = base_choices
        .first()
        .and_then(|c| c.rules.iter().find(|r| r.ending.is_empty()))
        .map_or(0, |r| r.counts.len());
    if n_classes < 2 {
        return settings.smoothing;
    }
    let mut seen_words: crate::HashSet<&str> = crate::HashSet::default();
    let unique_word: Vec<bool> = examples
        .iter()
        .map(|(w, _)| seen_words.insert(w.as_str()))
        .collect();

    let eval = |smoothing: f32| -> ([f64; FOLDS], f64, Vec<bool>) {
        let mut fold_bits = [0.0_f64; FOLDS];
        let mut right = Vec::with_capacity(examples.len());
        for ((w, gold), &f) in examples.iter().zip(&folds) {
            let readings = base_choices
                .get(f)
                .map(|c| c.read(w, smoothing, |l| fits(w, l)))
                .unwrap_or_default();
            let scores: Vec<(L, f64)> = readings
                .into_iter()
                .map(|r| (r.value, f64::from(r.probability).max(1e-12).ln()))
                .collect();
            if let Some(slot) = fold_bits.get_mut(f) {
                *slot += nll_bits(&scores, *gold);
            }
            let top1 = scores
                .iter()
                .max_by(|a, b| {
                    a.1.total_cmp(&b.1)
                        .then_with(|| b.0.index().cmp(&a.0.index()))
                })
                .is_some_and(|&(l, _)| l == *gold);
            right.push(top1);
        }
        let total: f64 = fold_bits.iter().sum();
        (fold_bits, total, right)
    };

    let (base_folds, base_total, base_right) = eval(settings.smoothing);
    let mut best: Option<(f32, [f64; FOLDS], f64, Vec<bool>)> = None;
    for s in SMOOTHING_GRID {
        if (s - settings.smoothing).abs() < f32::EPSILON {
            continue;
        }
        let (f_bits, tot, right) = eval(s);
        if best.as_ref().is_none_or(|b| tot < b.2) {
            best = Some((s, f_bits, tot, right));
        }
    }
    let Some((cand, cand_folds, cand_total, cand_right)) = best else {
        return settings.smoothing;
    };
    let fold_wins = cand_folds
        .iter()
        .zip(&base_folds)
        .filter(|&(c, b)| *c < *b - 1e-9)
        .count();
    if fold_wins < 4 || cand_total >= base_total - 1e-6 {
        return settings.smoothing;
    }
    let (mut gained, mut lost) = (0usize, 0usize);
    for ((&b_ok, &c_ok), &uniq) in base_right.iter().zip(&cand_right).zip(&unique_word) {
        if !uniq {
            continue;
        }
        if c_ok && !b_ok {
            gained += 1;
        } else if b_ok && !c_ok {
            lost += 1;
        }
    }
    if mcnemar_one_sided_p05(gained, lost) {
        cand
    } else {
        settings.smoothing
    }
}

/// Like [`learn`], additionally selecting auxiliary cues ([`CueKind::Start`],
/// [`CueKind::Cv`], [`CueKind::Vowels`], [`CueKind::Phrase`], and
/// [`CueKind::Stress`] when `stresses` are supplied) via greedy 5-fold
/// cross-validated MDL bit savings over `fits`-filtered predictions.
pub fn learn_cued<'a, L: Label + Hash + Ord>(
    examples: &[(String, L)],
    vowels: &str,
    stresses: &[String],
    settings: Settings,
    fits: impl Fn(&str, L) -> bool,
) -> Choice<'a, L> {
    learn_cued_with_relatives(examples, vowels, stresses, &[], settings, fits)
}

/// Like [`learn_cued`], also supplying training keys from other parts of speech
/// (`relatives`) for [`CueKind::Relatives`].
pub fn learn_cued_with_relatives<'a, L: Label + Hash + Ord>(
    examples: &[(String, L)],
    vowels: &str,
    stresses: &[String],
    relatives: &[String],
    settings: Settings,
    fits: impl Fn(&str, L) -> bool,
) -> Choice<'a, L> {
    let mut choice = ruled(examples, settings);
    let n_classes = choice
        .rules
        .iter()
        .find(|r| r.ending.is_empty())
        .map_or(0, |r| r.counts.len());
    if examples.len() >= 12 && n_classes >= 2 {
        let cues = select_cues(examples, vowels, stresses, relatives, settings, &fits);
        choice.cues = Cow::Owned(cues);
    }
    collect_exceptions(
        &mut choice,
        examples,
        vowels,
        stresses,
        settings.smoothing,
        &fits,
    );
    choice
}

fn collect_exceptions<'a, L: Label + Ord>(
    choice: &mut Choice<'a, L>,
    examples: &[(String, L)],
    vowels: &str,
    stresses: &[String],
    smoothing: f32,
    fits: &impl Fn(&str, L) -> bool,
) {
    let mut by_word: BTreeMap<&str, (Vec<L>, Vec<&str>)> = BTreeMap::new();
    for (i, (word, value)) in examples.iter().enumerate() {
        let stress = stresses.get(i).map_or("", String::as_str);
        let (values, word_stresses) = by_word.entry(word.as_str()).or_default();
        if !values.contains(value) {
            values.push(*value);
        }
        if !word_stresses.contains(&stress) {
            word_stresses.push(stress);
        }
    }
    let mut exceptions: Vec<(Cow<'a, str>, L)> = Vec::new();
    for (word, (values, word_stresses)) in by_word {
        // Require the rules to predict `word` right under every observed stress
        // tag AND without stress (`""`), so unaccented callers on known words
        // do not regress when `CueKind::Stress` is active.
        let plain_ok = word_stresses.contains(&"")
            || choice
                .read_cued_stressed(word, vowels, "", smoothing, |l| fits(word, l))
                .first()
                .map(|r| r.value)
                == values.first().copied();
        let right = values.len() == 1
            && plain_ok
            && word_stresses.iter().all(|&s| {
                choice
                    .read_cued_stressed(word, vowels, s, smoothing, |l| fits(word, l))
                    .first()
                    .map(|r| r.value)
                    == values.first().copied()
            });
        if !right {
            exceptions.extend(
                values
                    .into_iter()
                    .map(|v| (Cow::Owned(word.to_string()), v)),
            );
        }
    }
    exceptions.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    choice.exceptions = Cow::Owned(exceptions);
}

fn fold_of(word: &str) -> usize {
    let mut h = crate::Fnv::default();
    h.write(word.as_bytes());
    (h.finish() % 5) as usize
}

fn cue_settings_for(kind: CueKind, settings: Settings) -> Settings {
    match kind {
        CueKind::Start | CueKind::Stress | CueKind::Phrase | CueKind::Relatives | CueKind::Base => {
            settings.detail()
        }
        CueKind::Cv | CueKind::Vowels => Settings {
            letter_bits: settings.letter_bits.max(0.5),
            ..settings
        },
    }
}

/// Minimum prefix length (in chars) for [`CueKind::Base`] prefix mining.
const BASE_MIN_PREFIX_LEN: usize = 2;
/// Maximum prefix length (in chars) for [`CueKind::Base`] prefix mining.
const BASE_MAX_PREFIX_LEN: usize = 6;
/// Minimum `(p + rest, rest)` training pairs to keep a prefix for [`CueKind::Base`].
const BASE_MIN_PREFIX_PAIRS: u32 = 8;
/// Minimum productivity ratio (`pairs / words_starting_with_p >= 1 / 10 = 10%`).
const BASE_MIN_PREFIX_RATE_DEN: u32 = 10;
/// Minimum exact-label agreement (`17 / 20 = 85%`) on `(p + rest, rest)` pairs.
const BASE_MIN_PREFIX_AGREE_NUM: u32 = 17;
const BASE_MIN_PREFIX_AGREE_DEN: u32 = 20;

/// Discover paradigm-preserving inseparable prefixes purely from `examples`,
/// returning them sorted longest-first (ties lexicographically).
pub fn mine_choice_prefixes<'a, L: Label + Ord>(examples: &[(String, L)]) -> Vec<Cow<'a, str>> {
    let mut by_key: BTreeMap<&str, Option<L>> = BTreeMap::new();
    for (w, l) in examples {
        let plain = w.strip_prefix(flexion::WORD_END).unwrap_or(w);
        if plain.is_empty() || plain.contains(char::is_whitespace) {
            continue;
        }
        by_key
            .entry(plain)
            .and_modify(|cur| {
                if *cur != Some(*l) {
                    *cur = None;
                }
            })
            .or_insert(Some(*l));
    }
    // Per prefix: `(starts, pairs, agree)`.
    let mut stats: BTreeMap<&str, (u32, u32, u32)> = BTreeMap::new();
    for (&key, &label) in &by_key {
        let Some(label) = label else { continue };
        let k_idx: Vec<(usize, char)> = key.char_indices().collect();
        let n = k_idx.len();
        if n < BASE_MIN_PREFIX_LEN + MIN_PREFIXED_STEM {
            continue;
        }
        for plen in BASE_MIN_PREFIX_LEN..=BASE_MAX_PREFIX_LEN {
            if n < plen + MIN_PREFIXED_STEM {
                break;
            }
            let Some(&(split_byte, _)) = k_idx.get(plen) else {
                break;
            };
            let (p, rest) = key.split_at(split_byte);
            let entry = stats.entry(p).or_default();
            entry.0 += 1;
            if let Some(Some(base_label)) = by_key.get(rest).copied() {
                entry.1 += 1;
                entry.2 += u32::from(label == base_label);
            }
        }
    }
    let mut prefixes: Vec<Cow<'a, str>> = stats
        .into_iter()
        .filter(|&(_, (starts, pairs, agree))| {
            pairs >= BASE_MIN_PREFIX_PAIRS
                && pairs.saturating_mul(BASE_MIN_PREFIX_RATE_DEN) >= starts
                && agree.saturating_mul(BASE_MIN_PREFIX_AGREE_DEN)
                    >= pairs.saturating_mul(BASE_MIN_PREFIX_AGREE_NUM)
        })
        .map(|(p, _)| Cow::Owned(p.to_string()))
        .collect();
    prefixes.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    prefixes
}

/// Consensus label of `counts`: requires a strict unique winner holding at
/// least 80% of votes (`best * 5 >= total * 4`).
fn stem_consensus<L: Label + Ord>(counts: &BTreeMap<L, u32>) -> Option<L> {
    let total: u32 = counts.values().sum();
    if total == 0 {
        return None;
    }
    let mut best: Option<(L, u32)> = None;
    let mut tied = false;
    for (&l, &n) in counts {
        if n == 0 {
            continue;
        }
        match best {
            None => best = Some((l, n)),
            Some((_, bn)) if n > bn => {
                best = Some((l, n));
                tied = false;
            }
            Some((_, bn)) if n == bn => tied = true,
            _ => {}
        }
    }
    let (winner, count) = best?;
    (!tied && count.saturating_mul(5) >= total.saturating_mul(4)).then_some(winner)
}

fn longest_base_rest<'s>(key: &'s str, prefixes: &[Cow<'_, str>]) -> Option<&'s str> {
    for p in prefixes {
        if let Some(rest) = key.strip_prefix(p.as_ref())
            && rest.chars().count() >= MIN_PREFIXED_STEM
        {
            return Some(rest);
        }
    }
    None
}

/// Learn a fold-disjoint [`BaseTable`] for [`CueKind::Base`] strictly from
/// `examples`: mines prefixes, aggregates sibling vs simplex stem consensus
/// (conflicting siblings abstain rather than falling back to simplex), and
/// measures leave-one-out `(hits, misses)` per tier.
fn learn_base_cue<'a, L: Label + Ord>(examples: &[(String, L)]) -> Option<BaseTable<'a>> {
    let prefixes = mine_choice_prefixes(examples);
    if prefixes.is_empty() {
        return None;
    }
    let mut by_key: BTreeMap<&str, Option<L>> = BTreeMap::new();
    for (w, l) in examples {
        let plain = w.strip_prefix(flexion::WORD_END).unwrap_or(w);
        if plain.is_empty() || plain.contains(char::is_whitespace) {
            continue;
        }
        by_key
            .entry(plain)
            .and_modify(|cur| {
                if *cur != Some(*l) {
                    *cur = None;
                }
            })
            .or_insert(Some(*l));
    }
    let mut sib_votes: BTreeMap<&str, BTreeMap<L, u32>> = BTreeMap::new();
    let mut sim_votes: BTreeMap<&str, L> = BTreeMap::new();
    for (&key, &label) in &by_key {
        let Some(label) = label else { continue };
        if let Some(rest) = longest_base_rest(key, &prefixes) {
            *sib_votes.entry(rest).or_default().entry(label).or_default() += 1;
        } else if key.chars().count() >= MIN_PREFIXED_STEM {
            sim_votes.insert(key, label);
        }
    }
    // Leave-one-out hit/miss counts for sibling vs simplex tiers.
    let (mut sib_hits, mut sib_misses) = (0u32, 0u32);
    let (mut sim_hits, mut sim_misses) = (0u32, 0u32);
    for (&key, &gold) in &by_key {
        let Some(gold) = gold else { continue };
        let own_rest = longest_base_rest(key, &prefixes);
        // Mirror runtime lookup: try all matching prefixes, preferring
        // sibling consensus over simplex fallback and longer prefix within tier.
        let mut best: Option<(bool, usize, L)> = None;
        for p in &prefixes {
            let Some(rest) = key.strip_prefix(p.as_ref()) else {
                continue;
            };
            if rest.chars().count() < MIN_PREFIXED_STEM {
                continue;
            }
            let found: Option<(L, bool)> = if let Some(cnts) = sib_votes.get(rest) {
                let mut total: u32 = cnts.values().sum();
                let subtract = own_rest == Some(rest);
                if subtract {
                    total = total.saturating_sub(1);
                }
                if total > 0 {
                    let mut adj = cnts.clone();
                    if subtract && let Some(c) = adj.get_mut(&gold) {
                        *c = c.saturating_sub(1);
                    }
                    stem_consensus(&adj).map(|l| (l, true))
                } else {
                    sim_votes.get(rest).copied().map(|l| (l, false))
                }
            } else {
                sim_votes.get(rest).copied().map(|l| (l, false))
            };
            if let Some((pred, is_sibling)) = found {
                let rank = (is_sibling, p.len());
                if best.is_none_or(|(b_sib, b_len, _)| rank > (b_sib, b_len)) {
                    best = Some((is_sibling, p.len(), pred));
                }
            }
        }
        if let Some((is_sibling, _, pred)) = best {
            if is_sibling {
                if pred == gold {
                    sib_hits += 1;
                } else {
                    sib_misses += 1;
                }
            } else if pred == gold {
                sim_hits += 1;
            } else {
                sim_misses += 1;
            }
        }
    }
    let use_sib = sib_hits > sib_misses;
    let use_sim = sim_hits > sim_misses;
    if !use_sib && !use_sim {
        return None;
    }
    // Collect unique hash -> `(label_index, is_sibling)`; drop any hash where
    // two distinct stems collide with conflicting predictions.
    let mut by_hash: BTreeMap<u32, Option<(usize, bool)>> = BTreeMap::new();
    let mut insert_stem = |rest: &str, pred: L, is_sibling: bool| {
        let idx = pred.index();
        if idx > BaseTable::MAX_LABEL_INDEX {
            return;
        }
        let h = relative_hash(rest);
        by_hash
            .entry(h)
            .and_modify(|cur| {
                if *cur != Some((idx, is_sibling)) {
                    *cur = None;
                }
            })
            .or_insert(Some((idx, is_sibling)));
    };
    let all_stems: BTreeSet<&str> = sib_votes
        .keys()
        .copied()
        .chain(sim_votes.keys().copied())
        .collect();
    for rest in all_stems {
        if use_sib
            && let Some(cnts) = sib_votes.get(rest)
            && !cnts.is_empty()
        {
            // Conflicting siblings abstain rather than falling back to simplex.
            if let Some(pred) = stem_consensus(cnts) {
                insert_stem(rest, pred, true);
            }
        } else if use_sim && let Some(&pred) = sim_votes.get(rest) {
            insert_stem(rest, pred, false);
        }
    }
    let stems: Vec<u64> = by_hash
        .into_iter()
        .filter_map(|(h, v)| {
            let (idx, is_sibling) = v?;
            BaseTable::pack(h, idx, is_sibling)
        })
        .collect();
    if stems.is_empty() {
        return None;
    }
    let table = BaseTable {
        prefixes: Cow::Owned(prefixes),
        stems: Cow::Owned(stems),
        sibling: (sib_hits, sib_misses),
        simplex: (sim_hits, sim_misses),
    };
    table.is_valid().then_some(table)
}

/// Extract canonical `(dropped_ending, relative_suffix)` probes matching `word`
/// against sorted cross-POS training keys `rel_sorted`.
fn relative_hits_for(word: &str, rel_sorted: &[&str]) -> Vec<(String, String)> {
    let plain = word.strip_prefix(flexion::WORD_END).unwrap_or(word);
    if plain.is_empty() || plain.contains(RELATIVE_SEP) {
        return Vec::new();
    }
    let chars: Vec<(usize, char)> = plain.char_indices().collect();
    let n = chars.len();
    let mut hits: Vec<(String, String)> = Vec::new();
    let mut seen: crate::HashSet<(String, String)> = crate::HashSet::default();
    for strip in 0..=MAX_REL_STRIP {
        if n < strip {
            continue;
        }
        let stem_chars = n - strip;
        let split_byte = if stem_chars == n {
            plain.len()
        } else {
            chars.get(stem_chars).map_or(plain.len(), |&(b, _)| b)
        };
        let (stem, dropped) = plain.split_at(split_byte);
        if stem_chars < min_relative_stem(dropped) {
            continue;
        }
        let start = rel_sorted.partition_point(|&k| k < stem);
        for &cand in rel_sorted.get(start..).unwrap_or(&[]) {
            let Some(suffix) = cand.strip_prefix(stem) else {
                break;
            };
            if suffix.chars().count() > MAX_REL_SUFFIX || suffix.contains(RELATIVE_SEP) {
                continue;
            }
            // Exclude exact same-key matches (same Wiktionary family).
            if dropped == suffix {
                continue;
            }
            // Canonicalize: if `dropped` and `suffix` share a leading letter,
            // a shorter strip covers the exact same relative with a longer stem.
            if !dropped.is_empty()
                && !suffix.is_empty()
                && dropped.chars().next() == suffix.chars().next()
            {
                continue;
            }
            let pair = (dropped.to_string(), suffix.to_string());
            if seen.insert(pair.clone()) {
                hits.push(pair);
            }
        }
    }
    hits
}

/// Learn base ending rules, greedy non-redundant `"{dropped}+{suffix}"` probes
/// judged by leave-one-out bit savings over `base_scores`, and the compact
/// sorted 32-bit hash set for [`CueKind::Relatives`].
fn learn_relatives_cue<'a, L: Label + Hash + Ord>(
    examples: &[(String, L)],
    hits: &[Vec<(String, String)>],
    base_scores: &[Vec<(L, f64)>],
    rel_sorted: &[&str],
    settings: Settings,
) -> (Vec<Rule<'a, L>>, Vec<u32>) {
    let cue_s = cue_settings_for(CueKind::Relatives, settings);
    let min_support = settings.min_gain.max(MIN_REL_SUPPORT) as usize;
    let mut root_counts: BTreeMap<L, u32> = BTreeMap::new();
    let mut dropped_counts: HashMap<String, BTreeMap<L, u32>> = HashMap::default();
    let mut probe_examples: HashMap<(String, String), Vec<usize>> = HashMap::default();

    for (idx, ((w, value), word_hits)) in examples.iter().zip(hits).enumerate() {
        let plain = w.strip_prefix(flexion::WORD_END).unwrap_or(w);
        if plain.is_empty() || plain.contains(RELATIVE_SEP) {
            continue;
        }
        *root_counts.entry(*value).or_default() += 1;
        let chars: Vec<(usize, char)> = plain.char_indices().collect();
        let n = chars.len();
        for strip in 1..=MAX_REL_STRIP {
            if n < strip {
                continue;
            }
            let stem_chars = n - strip;
            let split_byte = chars.get(stem_chars).map_or(plain.len(), |&(b, _)| b);
            let dropped = plain.get(split_byte..).unwrap_or("");
            if stem_chars >= min_relative_stem(dropped) {
                *dropped_counts
                    .entry(dropped.to_string())
                    .or_default()
                    .entry(*value)
                    .or_default() += 1;
            }
        }
        for (dropped, suffix) in word_hits {
            probe_examples
                .entry((dropped.clone(), suffix.clone()))
                .or_default()
                .push(idx);
        }
    }

    if root_counts.len() < 2 {
        return (Vec::new(), Vec::new());
    }
    let to_sorted = |m: &BTreeMap<L, u32>| -> Vec<(L, u32)> {
        let mut list: Vec<(L, u32)> = m.iter().map(|(&l, &n)| (l, n)).collect();
        list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        list
    };
    let root_list = to_sorted(&root_counts);
    let root_dist = flexion::blend(&root_list, &[], settings.smoothing);
    let mut dropped_dists: HashMap<&str, Vec<(L, f64)>> = HashMap::default();
    for (dropped, cnts) in &dropped_counts {
        let list = to_sorted(cnts);
        let dist = flexion::blend(&list, &root_dist, settings.smoothing);
        dropped_dists.insert(dropped.as_str(), dist);
    }

    let mut candidates: Vec<((String, String), Vec<usize>)> = probe_examples
        .into_iter()
        .filter(|(_, idxs)| idxs.len() >= min_support)
        .collect();
    if candidates.is_empty() {
        return (Vec::new(), Vec::new());
    }
    candidates.sort_by(|a, b| a.0.cmp(&b.0));

    // The labels present, sorted by index: a label's place among them is its
    // slot in the dense log-ratio vectors, whatever its `Label::index` (which
    // may be sparse).
    let mut label_slots: Vec<usize> = root_counts
        .keys()
        .map(|l| l.index())
        .chain(
            base_scores
                .iter()
                .flat_map(|sc| sc.iter().map(|(l, _)| l.index())),
        )
        .collect();
    label_slots.sort_unstable();
    label_slots.dedup();
    let slot_of = |l: L| label_slots.binary_search(&l.index()).ok();
    let dense_len = label_slots.len();
    const LOG_FLOOR: f64 = -27.631_021_115_928_547; // (1e-12_f64).ln()
    let build_log_vec = |dist: &[(L, f64)]| -> Vec<f64> {
        let mut v = vec![LOG_FLOOR; dense_len];
        for &(l, p) in dist {
            if let Some(slot) = slot_of(l).and_then(|li| v.get_mut(li)) {
                *slot = p.max(1e-12).ln();
            }
        }
        v
    };
    let root_log = build_log_vec(&root_dist);
    let dropped_logs: HashMap<&str, Vec<f64>> = dropped_dists
        .iter()
        .map(|(&d, dist)| (d, build_log_vec(dist)))
        .collect();

    let base_nlls: Vec<f64> = base_scores
        .iter()
        .zip(examples)
        .map(|(sc, &(_, gold))| nll_bits(sc, gold))
        .collect();
    // Reverse map from example index -> candidate indices for CELF lazy invalidation.
    let mut example_to_cands: Vec<Vec<usize>> = vec![Vec::new(); examples.len()];
    for (ci, (_, idxs)) in candidates.iter().enumerate() {
        for &i in idxs {
            if let Some(slot) = example_to_cands.get_mut(i) {
                slot.push(ci);
            }
        }
    }
    type Counts<T> = Vec<(T, u32)>;
    let mut covered = vec![false; examples.len()];
    let mut kept_probes: Vec<(String, String, Counts<L>)> = Vec::new();
    let mut used_candidates = vec![false; candidates.len()];
    let mut dirty = vec![true; candidates.len()];
    // Cached `(net_gain, rule_cost, list)` per candidate; `None` if pruned/below support.
    let mut cache: Vec<Option<(f64, f64, Counts<L>)>> = vec![None; candidates.len()];
    let mut scratch: Vec<(L, f64)> = Vec::new();
    let mut loo_ratios_buf: Vec<f64> = vec![0.0; dense_len];
    let mut loo_by_gold: Vec<(L, Vec<f64>)> = Vec::new();

    for _ in 0..MAX_REL_PROBES {
        let mut best: Option<(usize, f64, f64)> = None;
        for (ci, ((dropped, suffix), idxs)) in candidates.iter().enumerate() {
            if used_candidates.get(ci).copied().unwrap_or(true) {
                continue;
            }
            if dirty.get(ci).copied().unwrap_or(true) {
                if let Some(d) = dirty.get_mut(ci) {
                    *d = false;
                }
                let (base_dist, denom_log) = if dropped.is_empty() {
                    (&root_dist, &root_log)
                } else if let (Some(d), Some(dl)) = (
                    dropped_dists.get(dropped.as_str()),
                    dropped_logs.get(dropped.as_str()),
                ) {
                    (d, dl)
                } else {
                    if let Some(slot) = cache.get_mut(ci) {
                        *slot = None;
                    }
                    continue;
                };
                let mut cnts: BTreeMap<L, u32> = BTreeMap::new();
                let mut n_uncov = 0usize;
                for &i in idxs {
                    if !covered.get(i).copied().unwrap_or(true)
                        && let Some((_, gold)) = examples.get(i)
                    {
                        *cnts.entry(*gold).or_default() += 1;
                        n_uncov += 1;
                    }
                }
                if n_uncov < min_support {
                    if let Some(slot) = cache.get_mut(ci) {
                        *slot = None;
                    }
                    continue;
                }
                let list = to_sorted(&cnts);
                #[allow(clippy::cast_precision_loss)]
                let len_chars = (dropped.chars().count() + 1 + suffix.chars().count()) as f64;
                let rule_cost = cue_s.rule_bits + cue_s.letter_bits * len_chars;
                if saved_bits(&list, base_dist, settings.smoothing) < rule_cost {
                    if let Some(slot) = cache.get_mut(ci) {
                        *slot = None;
                    }
                    continue;
                }
                loo_by_gold.clear();
                for &(g, n_g) in &list {
                    if n_g == 0 {
                        continue;
                    }
                    let without: Vec<(L, u32)> = list
                        .iter()
                        .map(|&(l, c)| (l, if l == g { c - 1 } else { c }))
                        .collect();
                    let dist = flexion::blend(&without, base_dist, settings.smoothing);
                    loo_ratios_buf.fill(0.0);
                    for (l, p) in dist {
                        let Some(li) = slot_of(l) else {
                            continue;
                        };
                        if let (Some(slot), Some(&den)) =
                            (loo_ratios_buf.get_mut(li), denom_log.get(li))
                        {
                            *slot = p.max(1e-12).ln() - den;
                        }
                    }
                    loo_by_gold.push((g, loo_ratios_buf.clone()));
                }
                let mut net_gain = 0.0;
                for &i in idxs {
                    if covered.get(i).copied().unwrap_or(true) {
                        continue;
                    }
                    let (Some((_, gold)), Some(sc), Some(&b_nll)) =
                        (examples.get(i), base_scores.get(i), base_nlls.get(i))
                    else {
                        continue;
                    };
                    if sc.is_empty() {
                        continue;
                    }
                    let Some((_, rvec)) = loo_by_gold.iter().find(|&&(g, _)| g == *gold) else {
                        continue;
                    };
                    scratch.clear();
                    scratch.extend(sc.iter().map(|&(l, s)| {
                        let bf = slot_of(l)
                            .and_then(|li| rvec.get(li))
                            .copied()
                            .unwrap_or(0.0);
                        (l, s + bf)
                    }));
                    net_gain += b_nll - nll_bits(&scratch, *gold);
                }
                if let Some(slot) = cache.get_mut(ci) {
                    *slot = (net_gain >= rule_cost).then_some((net_gain, rule_cost, list));
                }
            }
            let Some((net_gain, rule_cost, _)) = cache.get(ci).and_then(Option::as_ref) else {
                continue;
            };
            let margin = *net_gain - *rule_cost;
            if margin >= 0.0
                && best.as_ref().is_none_or(|&(_, bm, bg)| {
                    margin > bm || ((margin - bm).abs() < 1e-12 && *net_gain > bg)
                })
            {
                best = Some((ci, margin, *net_gain));
            }
        }
        let Some((win_ci, _, _)) = best else {
            break;
        };
        if let Some(flag) = used_candidates.get_mut(win_ci) {
            *flag = true;
        }
        let list = cache
            .get_mut(win_ci)
            .and_then(Option::take)
            .map(|(_, _, l)| l)
            .unwrap_or_default();
        if let Some(((dropped, suffix), idxs)) = candidates.get(win_ci) {
            for &i in idxs {
                if !covered.get(i).copied().unwrap_or(true) {
                    if let Some(c) = covered.get_mut(i) {
                        *c = true;
                    }
                    for &other_ci in example_to_cands.get(i).map_or(&[][..], Vec::as_slice) {
                        if let Some(d) = dirty.get_mut(other_ci) {
                            *d = true;
                        }
                    }
                }
            }
            kept_probes.push((dropped.clone(), suffix.clone(), list));
        }
    }
    if kept_probes.is_empty() {
        return (Vec::new(), Vec::new());
    }

    // Emit root `""`, then every non-empty `dropped` denominator referenced by
    // a kept probe, then the kept probes in greedy priority order.
    let used_dropped: BTreeSet<&str> = kept_probes
        .iter()
        .filter(|(d, _, _)| !d.is_empty())
        .map(|(d, _, _)| d.as_str())
        .collect();
    let mut rules: Vec<Rule<'a, L>> =
        Vec::with_capacity(1 + used_dropped.len() + kept_probes.len());
    rules.push(Rule {
        ending: Cow::Borrowed(""),
        counts: Cow::Owned(root_list),
        regular: false,
    });
    for dropped in used_dropped {
        if let Some(cnts) = dropped_counts.get(dropped) {
            rules.push(Rule {
                ending: Cow::Owned(dropped.to_string()),
                counts: Cow::Owned(to_sorted(cnts)),
                regular: false,
            });
        }
    }
    let mut suffix_min_stem: HashMap<&str, usize> = HashMap::default();
    for (dropped, suffix, list) in &kept_probes {
        let min_stem = min_relative_stem(dropped);
        suffix_min_stem
            .entry(suffix.as_str())
            .and_modify(|m| *m = (*m).min(min_stem))
            .or_insert(min_stem);
        rules.push(Rule {
            ending: Cow::Owned(format!("{dropped}{RELATIVE_SEP}{suffix}")),
            counts: Cow::Owned(list.clone()),
            regular: false,
        });
    }

    // Compact hash table: only keys in `rel_sorted` that end with a kept
    // probe's suffix and leave at least `min_stem` characters.
    let needed_suffixes: Vec<(&str, usize)> = suffix_min_stem.into_iter().collect();
    let mut hashes: Vec<u32> = Vec::new();
    for &key in rel_sorted {
        if needed_suffixes.iter().any(|&(suf, min_stem)| {
            key.strip_suffix(suf)
                .is_some_and(|stem| stem.chars().count() >= min_stem)
        }) {
            hashes.push(relative_hash(key));
        }
    }
    hashes.sort_unstable();
    hashes.dedup();
    (rules, hashes)
}

fn learn_cue_rules<'a, L: Label + Hash + Ord>(
    kind: CueKind,
    examples: &[(String, L)],
    vowels: &str,
    stresses: &[String],
    settings: Settings,
) -> Vec<Rule<'a, L>> {
    let cue_settings = cue_settings_for(kind, settings);
    match kind {
        CueKind::Start => {
            let back = |s: &str| -> String { s.chars().rev().collect() };
            let reversed: Vec<(String, L)> = examples
                .iter()
                .map(|(w, l)| (back(&project_cue(kind, w, vowels)), *l))
                .collect();
            let mut rules = learn_rules(&reversed, cue_settings);
            for r in &mut rules {
                r.ending = Cow::Owned(back(&r.ending));
            }
            rules.sort_by(|a, b| a.ending.cmp(&b.ending));
            rules
        }
        CueKind::Cv | CueKind::Vowels => {
            let projected: Vec<(String, L)> = examples
                .iter()
                .map(|(w, l)| (project_cue(kind, w, vowels), *l))
                .collect();
            let mut rules = learn_rules(&projected, cue_settings);
            rules.sort_by(|a, b| flexion::by_ending(&a.ending, &b.ending));
            rules
        }
        CueKind::Phrase => {
            let projected: Vec<(String, L)> = examples
                .iter()
                .filter_map(|(w, l)| {
                    let p = project_cue(kind, w, vowels);
                    (!p.is_empty()).then_some((p, *l))
                })
                .collect();
            if projected.is_empty() {
                return Vec::new();
            }
            let mut rules = learn_rules(&projected, cue_settings);
            // Retain the parent `"V"`/`"C"` denominator whenever a joint
            // `"mV"`/`"sV"`/`"mC"`/`"sC"` rule survives pruning, so `log_ratios`
            // always computes the exact conditional factor `P(l|m/s,V/C)/P(l|V/C)`.
            for suffix in ["V", "C"] {
                let has_child = rules
                    .iter()
                    .any(|r| r.ending.len() == 2 && r.ending.ends_with(suffix));
                let has_parent = rules.iter().any(|r| r.ending.as_ref() == suffix);
                if has_child && !has_parent {
                    let mut by_label: HashMap<L, u32> = HashMap::default();
                    for (p, l) in &projected {
                        if p.ends_with(suffix) {
                            *by_label.entry(*l).or_default() += 1;
                        }
                    }
                    let mut counts: Vec<(L, u32)> = by_label.into_iter().collect();
                    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                    if !counts.is_empty() {
                        rules.push(Rule {
                            ending: Cow::Borrowed(suffix),
                            counts: Cow::Owned(counts),
                            regular: false,
                        });
                    }
                }
            }
            rules.sort_by(|a, b| flexion::by_ending(&a.ending, &b.ending));
            rules
        }
        CueKind::Stress => {
            let projected: Vec<(String, L)> = examples
                .iter()
                .zip(stresses)
                .filter(|(_, s)| !s.is_empty())
                .map(|((_, l), s)| (s.clone(), *l))
                .collect();
            if projected.is_empty() {
                return Vec::new();
            }
            let mut rules = learn_rules(&projected, cue_settings);
            rules.sort_by(|a, b| flexion::by_ending(&a.ending, &b.ending));
            rules
        }
        CueKind::Relatives | CueKind::Base => Vec::new(),
    }
}

/// Negative log-likelihood (in bits) of `gold` under unnormalized log-scores
/// `scores`, clamped at 16 bits.
fn nll_bits<L: Label>(scores: &[(L, f64)], gold: L) -> f64 {
    if scores.is_empty() {
        return 16.0;
    }
    let max_s = scores
        .iter()
        .map(|&(_, s)| s)
        .fold(f64::NEG_INFINITY, f64::max);
    let denom: f64 = scores.iter().map(|&(_, s)| (s - max_s).exp()).sum();
    if denom <= 0.0 {
        return 16.0;
    }
    let Some(&(_, g)) = scores.iter().find(|&&(l, _)| l == gold) else {
        return 16.0;
    };
    let p = ((g - max_s).exp() / denom).max(1e-5);
    (-p.log2()).min(16.0)
}

/// Exact one-sided paired sign / McNemar test (`p <= 0.05`) that `gained`
/// strictly exceeds `lost` among `n = gained + lost` discordant unique words.
/// Computes the exact binomial tail `P(Bin(n, 0.5) <= lost)` in log-space for
/// all `n`, rejecting small-sample noise such as 4–0 (`p = 0.0625`) and
/// borderline larger counts such as 39–25 (`p = 0.0517`).
fn mcnemar_one_sided_p05(gained: usize, lost: usize) -> bool {
    if gained <= lost {
        return false;
    }
    let n = gained + lost;
    // Compute ln P(Bin(n, 0.5) = lost) = ln C(n, lost) - n * ln(2), then sum
    // monotonically decreasing terms k = lost, lost - 1, ..., 0.
    #[allow(clippy::cast_precision_loss)]
    let log_comb: f64 = (1..=lost)
        .map(|i| ((gained + i) as f64).ln() - (i as f64).ln())
        .sum();
    #[allow(clippy::cast_precision_loss)]
    let log_p_lost = log_comb - (n as f64) * std::f64::consts::LN_2;
    let log_alpha = 0.05_f64.ln();
    // Factor out `P(lost)` so the relative sum stays in `[1, lost + 1]` and
    // never underflows or overflows even for very large `n`:
    // `ln(tail) = log_p_lost + ln(sum_{k=0..=lost} P(k) / P(lost))`.
    let mut ratio = 1.0_f64;
    let mut ratio_sum = 1.0_f64;
    if log_p_lost > log_alpha {
        return false;
    }
    for k in (1..=lost).rev() {
        #[allow(clippy::cast_precision_loss)]
        {
            ratio *= (k as f64) / ((n - k + 1) as f64);
        }
        ratio_sum += ratio;
        if log_p_lost + ratio_sum.ln() > log_alpha {
            return false;
        }
        // The `k - 1` remaining terms are strictly smaller than `ratio`, so
        // `ratio_sum + (k - 1) * ratio` rigorously upper-bounds the full sum.
        #[allow(clippy::cast_precision_loss)]
        if log_p_lost + (ratio_sum + ((k - 1) as f64) * ratio).ln() <= log_alpha {
            return true;
        }
    }
    log_p_lost + ratio_sum.ln() <= log_alpha
}

fn select_cues<'a, L: Label + Hash + Ord>(
    examples: &[(String, L)],
    vowels: &str,
    stresses: &[String],
    relatives: &[String],
    settings: Settings,
    fits: &impl Fn(&str, L) -> bool,
) -> Vec<Cue<'a, L>> {
    const FOLDS: usize = 5;
    const WEIGHTS: [f32; 4] = [0.25, 0.5, 0.75, 1.0];

    let has_stress = stresses.len() == examples.len() && {
        let mut distinct: crate::HashSet<&str> = crate::HashSet::default();
        for s in stresses {
            if !s.is_empty() {
                distinct.insert(s.as_str());
                if distinct.len() >= 2 {
                    break;
                }
            }
        }
        distinct.len() >= 2
    };
    let folds: Vec<usize> = examples.iter().map(|(w, _)| fold_of(w)).collect();
    // Base 5-fold CV suffix models and per-example filtered log-distributions.
    let mut fold_train: [Vec<(String, L)>; FOLDS] = Default::default();
    let mut fold_stresses: [Vec<String>; FOLDS] = Default::default();
    for (i, (ex, &f)) in examples.iter().zip(&folds).enumerate() {
        let s = stresses.get(i).map_or("", String::as_str);
        for (k, (bucket, s_bucket)) in fold_train.iter_mut().zip(&mut fold_stresses).enumerate() {
            if k != f {
                bucket.push(ex.clone());
                if has_stress {
                    s_bucket.push(s.to_string());
                }
            }
        }
    }
    if fold_train.iter().any(|t| t.len() < 4) {
        return Vec::new();
    }
    let base_choices: Vec<Choice<'static, L>> = fold_train
        .iter()
        .map(|train| {
            let mut r = learn_rules(train, settings);
            r.sort_by(|a, b| flexion::by_ending(&a.ending, &b.ending));
            Choice {
                side: flexion::Side::End,
                rules: Cow::Owned(r),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            }
        })
        .collect();
    let mut decisive_endings: Vec<String> = Vec::with_capacity(examples.len());
    let mut scores: Vec<Vec<(L, f64)>> = examples
        .iter()
        .zip(&folds)
        .map(|((w, _), &f)| {
            let readings = base_choices
                .get(f)
                .map(|c| c.read(w, settings.smoothing, |l| fits(w, l)))
                .unwrap_or_default();
            let ending = readings
                .first()
                .and_then(|r| r.rule)
                .map_or("", |r| r.ending.as_ref());
            decisive_endings.push(ending.to_string());
            readings
                .into_iter()
                .map(|r| (r.value, f64::from(r.probability).max(1e-12).ln()))
                .collect()
        })
        .collect();
    let top1_right = |sc: &[(L, f64)], gold: L| -> bool {
        sc.iter()
            .max_by(|a, b| {
                a.1.total_cmp(&b.1)
                    .then_with(|| b.0.index().cmp(&a.0.index()))
            })
            .is_some_and(|&(l, _)| l == gold)
    };
    // Deduplicate words for independent McNemar discordant counts (a word with
    // duplicate rows or homograph entries counts once, matching its first row).
    let mut seen_words: crate::HashSet<&str> = crate::HashSet::default();
    let unique_word: Vec<bool> = examples
        .iter()
        .map(|(w, _)| seen_words.insert(w.as_str()))
        .collect();
    let mut best_bits: f64 = scores
        .iter()
        .zip(examples)
        .map(|(s, (_, gold))| nll_bits(s, *gold))
        .sum();
    let mut base_ok: Vec<bool> = scores
        .iter()
        .zip(examples)
        .map(|(s, (_, gold))| top1_right(s, *gold))
        .collect();

    let has_phrase = {
        let mut single = false;
        let mut multi = false;
        for (w, _) in examples {
            let plain = w.strip_prefix(flexion::WORD_END).unwrap_or(w).trim();
            if plain.is_empty() {
                continue;
            }
            if plain.chars().any(char::is_whitespace) {
                multi = true;
            } else {
                single = true;
            }
            if single && multi {
                break;
            }
        }
        single && multi
    };
    let mut rel_sorted: Vec<&str> = relatives.iter().map(String::as_str).collect();
    rel_sorted.sort_unstable();
    rel_sorted.dedup();
    let example_rel_hits: Vec<Vec<(String, String)>> = if rel_sorted.is_empty() {
        Vec::new()
    } else {
        examples
            .iter()
            .map(|(w, _)| relative_hits_for(w, &rel_sorted))
            .collect()
    };
    let mut accepted: Vec<Cue<'a, L>> = Vec::new();
    let mut kinds: Vec<CueKind> = Vec::with_capacity(6);
    if has_stress {
        kinds.push(CueKind::Stress);
    }
    kinds.push(CueKind::Start);
    if !vowels.is_empty() {
        kinds.push(CueKind::Cv);
        kinds.push(CueKind::Vowels);
    }
    if has_phrase {
        kinds.push(CueKind::Phrase);
    }
    if !rel_sorted.is_empty() && example_rel_hits.iter().any(|h| !h.is_empty()) {
        kinds.push(CueKind::Relatives);
    }
    kinds.push(CueKind::Base);
    for kind in kinds {
        let (full_rules, full_hashes, full_base) = if kind == CueKind::Base {
            (Vec::new(), Vec::new(), learn_base_cue(examples))
        } else if kind == CueKind::Relatives {
            let (r, h) =
                learn_relatives_cue(examples, &example_rel_hits, &scores, &rel_sorted, settings);
            (r, h, None)
        } else {
            (
                learn_cue_rules(kind, examples, vowels, stresses, settings),
                Vec::new(),
                None,
            )
        };
        if kind == CueKind::Base {
            if full_base.is_none() {
                continue;
            }
        } else if full_rules.len() <= 1
            || (kind == CueKind::Phrase
                && !full_rules.iter().any(|r| r.ending.starts_with(['m', 's'])))
            || (kind == CueKind::Relatives && full_hashes.is_empty())
        {
            continue;
        }
        let fold_cues: Vec<Cue<'static, L>> = if kind == CueKind::Base {
            fold_train
                .iter()
                .map(|train| Cue {
                    kind,
                    weight: 1.0,
                    rules: Cow::Borrowed(&[]),
                    hashes: Cow::Borrowed(&[]),
                    base: learn_base_cue(train),
                })
                .collect()
        } else if kind == CueKind::Relatives {
            (0..FOLDS)
                .map(|k| {
                    let train: &[(String, L)] = fold_train.get(k).map_or(&[], Vec::as_slice);
                    let f_hits: Vec<Vec<(String, String)>> = example_rel_hits
                        .iter()
                        .zip(&folds)
                        .filter(|&(_, &f)| f != k)
                        .map(|(h, _)| h.clone())
                        .collect();
                    let f_base: Vec<Vec<(L, f64)>> = base_choices
                        .get(k)
                        .map(|ch| {
                            train
                                .iter()
                                .map(|(w, _)| {
                                    ch.read(w, settings.smoothing, |l| fits(w, l))
                                        .into_iter()
                                        .map(|r| {
                                            (r.value, f64::from(r.probability).max(1e-12).ln())
                                        })
                                        .collect()
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let (rules, hashes) =
                        learn_relatives_cue(train, &f_hits, &f_base, &rel_sorted, settings);
                    Cue {
                        kind,
                        weight: 1.0,
                        rules: Cow::Owned(rules),
                        hashes: Cow::Owned(hashes),
                        base: None,
                    }
                })
                .collect()
        } else {
            fold_train
                .iter()
                .zip(&fold_stresses)
                .map(|(train, f_stresses)| Cue {
                    kind,
                    weight: 1.0,
                    rules: Cow::Owned(learn_cue_rules(kind, train, vowels, f_stresses, settings)),
                    hashes: Cow::Borrowed(&[]),
                    base: None,
                })
                .collect()
        };
        let deltas: Vec<Option<Vec<f64>>> = examples
            .iter()
            .zip(&folds)
            .zip(&decisive_endings)
            .zip(&scores)
            .enumerate()
            .map(|(i, ((((w, _), &f), ending), sc))| {
                let cue = fold_cues.get(f)?;
                let stress = stresses.get(i).map_or("", String::as_str);
                let labels: Vec<L> = sc.iter().map(|&(l, _)| l).collect();
                cue.log_ratios(w, vowels, stress, ending, settings.smoothing, &labels)
            })
            .collect();
        let mut best_for_kind: Option<(f32, f64, Vec<bool>)> = None;
        for weight in WEIGHTS {
            let w64 = f64::from(weight);
            let mut total = 0.0;
            let (mut gained, mut lost) = (0usize, 0usize);
            let mut now_ok = Vec::with_capacity(examples.len());
            let mut scratch: Vec<(L, f64)> = Vec::new();
            for ((((sc, delta), (_, gold)), &was_ok), &is_unique) in scores
                .iter()
                .zip(&deltas)
                .zip(examples)
                .zip(&base_ok)
                .zip(&unique_word)
            {
                let is_ok = match delta {
                    None => {
                        total += nll_bits(sc, *gold);
                        was_ok
                    }
                    Some(d) => {
                        scratch.clear();
                        scratch.extend(sc.iter().zip(d).map(|(&(l, s), &dl)| (l, s + w64 * dl)));
                        total += nll_bits(&scratch, *gold);
                        top1_right(&scratch, *gold)
                    }
                };
                if is_unique {
                    if is_ok && !was_ok {
                        gained += 1;
                    } else if !is_ok && was_ok {
                        lost += 1;
                    }
                }
                now_ok.push(is_ok);
            }
            // Exact one-sided McNemar test over unique words (p <= 0.05):
            // rejects 4-0 noise (p = 0.0625) and duplicate-row inflation.
            let significant = mcnemar_one_sided_p05(gained, lost);
            if significant && best_for_kind.as_ref().is_none_or(|&(_, b, _)| total < b) {
                best_for_kind = Some((weight, total, now_ok));
            }
        }
        let cue_s = cue_settings_for(kind, settings);
        // Like `CueKind::Relatives` (whose hash table is not charged per entry),
        // `CueKind::Base` charges MDL cost for its mined prefixes plus the two
        // tier parameters; 5-fold CV and McNemar p <= 0.05 gate acceptance.
        #[allow(clippy::cast_precision_loss)]
        let cost: f64 = if let Some(base) = &full_base {
            base.prefixes
                .iter()
                .map(|p| cue_s.rule_bits + cue_s.letter_bits * p.chars().count() as f64)
                .sum::<f64>()
                + 4.0
        } else {
            full_rules
                .iter()
                .filter(|r| !r.ending.is_empty())
                .map(|r| cue_s.rule_bits + cue_s.letter_bits * r.ending.chars().count() as f64)
                .sum::<f64>()
                + 2.0
        };
        if let Some((weight, cand_bits, now_ok)) = best_for_kind
            && best_bits - cand_bits >= cost
        {
            let w64 = f64::from(weight);
            for (sc, delta) in scores.iter_mut().zip(&deltas) {
                if let Some(d) = delta {
                    for ((_, s), &dl) in sc.iter_mut().zip(d) {
                        *s += w64 * dl;
                    }
                }
            }
            best_bits = cand_bits;
            base_ok = now_ok;
            accepted.push(Cue {
                kind,
                weight,
                rules: Cow::Owned(full_rules),
                hashes: Cow::Owned(full_hashes),
                base: full_base,
            });
        }
    }
    accepted
}

/// The bits saved telling the values of the words counted `own` by a rule of
/// their own rather than by the broader rule's distribution `broader`, each
/// word told as the runtime would without it (leave one out), so a rule
/// keeps only what it says of words it hasn't seen.
fn saved_bits<L: Label>(own: &[(L, u32)], broader: &[(L, f64)], smoothing: f32) -> f64 {
    let p = |dist: &[(L, f64)], l: L| dist.iter().find(|e| e.0 == l).map_or(0.0, |e| e.1);
    own.iter()
        .filter(|&&(_, x)| x > 0)
        .map(|&(l, x)| {
            let without: Vec<(L, u32)> = own
                .iter()
                .map(|&(m, y)| (m, if m == l { y - 1 } else { y }))
                .collect();
            let told = p(&flexion::blend(&without, broader, smoothing), l);
            let before = p(broader, l);
            if told <= 0.0 || before <= 0.0 {
                return 0.0;
            }
            f64::from(x) * (told / before).log2()
        })
        .sum()
}

/// A word's endings, longest first, down to the empty one: at most
/// [`MAX_ENDING`] letters (the whole word if it is shorter).
pub fn endings(word: &str) -> impl Iterator<Item = &str> {
    let starts: Vec<usize> = word
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(word.len()))
        .collect();
    let first = starts.len().saturating_sub(MAX_ENDING.saturating_add(1));
    starts
        .into_iter()
        .skip(first)
        .filter_map(move |i| word.get(i..))
}

/// The vocabularies a rule is judged on: the commonest this many words.
const VOCABULARIES: [usize; 4] = [250, 500, 1000, 2000];

/// Judges each rule of `choice` by Yang's Tolerance Principle as a learner
/// meets it: on bounded vocabularies of the commonest words (Yang's Guide
/// p. 5; 2018 pp. 802–803), not the whole dictionary. `examples` are the
/// words the choice was learned from, `rank` their commonness (0 the
/// commonest). A rule is regular when it tolerates its exceptions in most
/// vocabularies that hold at least two of its words; one no vocabulary
/// judges takes its broader rule's verdict. Returns how often the verdicts
/// agree across vocabularies (stability, Guide p. 10).
pub fn judge<L: Label + Hash + Ord>(
    choice: &mut Choice<'_, L>,
    examples: &[(String, L)],
    rank: &[usize],
) -> f64 {
    let mut order: Vec<usize> = (0..examples.len()).collect();
    order.sort_by_key(|&i| (rank.get(i).copied().unwrap_or(usize::MAX), i));
    let Cow::Owned(rules) = &mut choice.rules else {
        return 1.0;
    };
    let mut verdicts: HashMap<String, bool> = HashMap::default();
    let mut by_length: Vec<usize> = (0..rules.len()).collect();
    by_length.sort_by_key(|&i| rules.get(i).map_or(0, |r| r.ending.chars().count()));
    let (mut agree, mut judged) = (0.0, 0.0);
    for i in by_length {
        let Some(rule) = rules.get_mut(i) else {
            continue;
        };
        let (mut yes, mut no) = (0u32, 0u32);
        for k in VOCABULARIES {
            let mut counts: BTreeMap<L, u32> = BTreeMap::new();
            for (word, value) in order.iter().take(k).filter_map(|&j| examples.get(j)) {
                if word.ends_with(rule.ending.as_ref()) {
                    *counts.entry(*value).or_default() += 1;
                }
            }
            let n: u32 = counts.values().sum();
            if n < 2 {
                continue;
            }
            let top = counts.values().copied().max().unwrap_or(0);
            if flexion::tolerates(f64::from(n), f64::from(n - top)) {
                yes += 1;
            } else {
                no += 1;
            }
        }
        let broader = endings(&rule.ending)
            .skip(1)
            .find_map(|e| verdicts.get(e).copied());
        rule.regular = match yes.cmp(&no) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => broader.unwrap_or(false),
        };
        if yes + no > 0 {
            agree += f64::from(yes.max(no)) / f64::from(yes + no);
            judged += 1.0;
        }
        verdicts.insert(rule.ending.to_string(), rule.regular);
    }
    if judged > 0.0 { agree / judged } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_rules_and_lists_the_rest() {
        let mut examples: Vec<(String, u16)> = Vec::new();
        for w in ["книга", "нога", "рука", "мука", "дорога"] {
            examples.push((w.to_string(), 1));
        }
        for w in ["стол", "дом", "кот", "нос", "сок", "рот"] {
            examples.push((w.to_string(), 0));
        }
        // A word in -а that isn't like книга.
        examples.push(("папа".to_string(), 2));
        let c = learn(&examples, Settings::default(), |_, _| true);
        let top = |w: &str| c.read(w, 2.0, |_| true).first().map(|r| r.value);
        assert_eq!(top("слуга"), Some(1));
        assert_eq!(top("мост"), Some(0));
        assert_eq!(top("папа"), Some(2));
        assert_eq!(c.listed("папа").collect::<Vec<_>>(), vec![2]);
        // Every example reads right.
        for (w, v) in &examples {
            assert_eq!(top(w), Some(*v), "{w}");
        }
        assert_eq!(
            endings("книга").collect::<Vec<_>>(),
            vec!["книга", "нига", "ига", "га", "а", ""]
        );
    }

    #[test]
    fn learn_cued_discovers_cv_and_prefix_cues() {
        let vowels = "aeiou";
        // Vowel-final words (diverse rare vowels) take class 1, consonant-final
        // words (diverse rare consonants) take class 0: literal suffixes lack
        // per-letter support, so `learn_cued` discovers `CueKind::Cv`.
        let mut cv_examples: Vec<(String, u16)> = Vec::new();
        for w in [
            "#bata", "#kelo", "#muri", "#pase", "#tolu", "#naba", "#dero", "#fiki", "#gome",
            "#havu", "#jipa", "#suto", "#vemi", "#wafe", "#zoku",
        ] {
            cv_examples.push((w.to_string(), 1));
        }
        for w in [
            "#batb", "#kelc", "#murd", "#pasf", "#tolg", "#nabh", "#derj", "#fikk", "#goml",
            "#havm", "#jipn", "#sutp", "#vemr", "#wafs", "#zokt",
        ] {
            cv_examples.push((w.to_string(), 0));
        }
        let c = learn_cued(&cv_examples, vowels, &[], Settings::default(), |_, _| true);
        assert!(
            c.cues.iter().any(|q| q.kind == CueKind::Cv),
            "cues={:?}",
            c.cues
        );
        // Unseen final vowel vs consonant generalizes via Cv cue.
        assert_eq!(c.read_cued("#xalo", vowels, 2.0, |_| true)[0].value, 1);
        assert_eq!(c.read_cued("#xalz", vowels, 2.0, |_| true)[0].value, 0);

        // Prefix-driven class: all words share `-ar` ending, `re-` takes 1,
        // `de-` takes 0 -> `learn_cued` discovers `CueKind::Start`.
        let mut pre_examples: Vec<(String, u16)> = Vec::new();
        for stem in [
            "bat", "kel", "mur", "pas", "tol", "nab", "der", "fik", "gom", "hav", "jip", "sut",
        ] {
            pre_examples.push((format!("#re{stem}ar"), 1));
            pre_examples.push((format!("#de{stem}ar"), 0));
        }
        let p = learn_cued(&pre_examples, vowels, &[], Settings::default(), |_, _| true);
        assert!(
            p.cues.iter().any(|q| q.kind == CueKind::Start),
            "cues={:?}",
            p.cues
        );
        assert_eq!(p.read_cued("#rexomar", vowels, 2.0, |_| true)[0].value, 1);
        assert_eq!(p.read_cued("#dexomar", vowels, 2.0, |_| true)[0].value, 0);

        // Stress-driven class: all words share `-os` ending, ultima stress
        // (`a0`) takes 0, antepenult (`a2`) takes 1 -> `learn_cued` discovers
        // `CueKind::Stress`.
        let mut st_examples: Vec<(String, u16)> = Vec::new();
        let mut st_tags: Vec<String> = Vec::new();
        for stem in [
            "bata", "kelo", "muri", "pase", "tolu", "naba", "dero", "fiki", "gome", "havu", "jipa",
            "suto",
        ] {
            st_examples.push((format!("#{stem}os"), 0));
            st_tags.push("a0".to_string());
            st_examples.push((format!("#a{stem}os"), 1));
            st_tags.push("a2".to_string());
        }
        let s = learn_cued(
            &st_examples,
            vowels,
            &st_tags,
            Settings::default(),
            |_, _| true,
        );
        assert!(
            s.cues.iter().any(|q| q.kind == CueKind::Stress),
            "cues={:?}",
            s.cues
        );
        assert_eq!(
            s.read_cued_stressed("#xamos", vowels, "a0", 2.0, |_| true)[0].value,
            0
        );
        assert_eq!(
            s.read_cued_stressed("#xamos", vowels, "a2", 2.0, |_| true)[0].value,
            1
        );
        // Known training word retains its class even when stress is omitted.
        assert_eq!(s.read_cued("#abataos", vowels, 2.0, |_| true)[0].value, 1);

        // Mismatched `stresses` length gracefully skips Stress cue without panicking.
        let short_tags = vec!["a0".to_string(), "a2".to_string()];
        let m = learn_cued(
            &st_examples,
            vowels,
            &short_tags,
            Settings::default(),
            |_, _| true,
        );
        assert!(!m.cues.iter().any(|q| q.kind == CueKind::Stress));

        // Sparse stress tags (some folds have zero stressed training rows) do
        // not panic.
        let mut sparse_tags = vec![String::new(); st_examples.len()];
        sparse_tags[0] = "a0".to_string();
        sparse_tags[1] = "a2".to_string();
        let _ = learn_cued(
            &st_examples,
            vowels,
            &sparse_tags,
            Settings::default(),
            |_, _| true,
        );

        // Single-word vowel-final words take 0, multi-word vowel-final phrases
        // (with varied first words and lengths so neither `Start` nor `Cv` can
        // separate them) take 1, and consonant-final words (single or
        // multi-word) take 2 -> `learn_cued` discovers `CueKind::Phrase`.
        let mut ph_examples: Vec<(String, u8)> = Vec::new();
        let mods = [
            "al", "kara", "yeni", "uzun", "sari", "mavi", "kizil", "beyaz", "demir", "altin",
            "gumus", "deniz", "orman", "gunes", "yildiz", "bulut",
        ];
        for (i, stem) in [
            "bata", "kelo", "muri", "pase", "tolu", "naba", "dero", "fiki", "gome", "havu", "jipa",
            "suto", "reka", "lomi", "vusa", "doni",
        ]
        .iter()
        .enumerate()
        {
            let m = mods[i];
            let long = format!("{m}{stem}");
            ph_examples.push((format!("#{long}i"), 0));
            ph_examples.push((format!("#{m} {stem}i"), 1));
            ph_examples.push((format!("#{long}z"), 2));
            ph_examples.push((format!("#{m} {stem}z"), 2));
        }
        let ph = learn_cued(&ph_examples, vowels, &[], Settings::default(), |_, _| true);
        assert!(
            ph.cues.iter().any(|q| q.kind == CueKind::Phrase),
            "cues={:?}",
            ph.cues
        );
        assert_eq!(ph.read_cued("#xami", vowels, 2.0, |_| true)[0].value, 0);
        assert_eq!(ph.read_cued("#bar xami", vowels, 2.0, |_| true)[0].value, 1);
        assert_eq!(ph.read_cued("#xamz", vowels, 2.0, |_| true)[0].value, 2);
        assert_eq!(ph.read_cued("#bar xamz", vowels, 2.0, |_| true)[0].value, 2);

        // Pure CV corpus with a lone multi-word entry must select `Cv`, not a
        // bare-V/C `Phrase` cue.
        let mut cv_with_one_phrase = cv_examples.clone();
        cv_with_one_phrase.push(("#foo bako".to_string(), 1));
        let cv_only = learn_cued(
            &cv_with_one_phrase,
            vowels,
            &[],
            Settings::default(),
            |_, _| true,
        );
        assert!(!cv_only.cues.iter().any(|q| q.kind == CueKind::Phrase));
        assert!(cv_only.cues.iter().any(|q| q.kind == CueKind::Cv));

        // Exact one-sided McNemar gate rejects 4-0 (p = 0.0625) and 39-25
        // (p = 0.0517), while accepting 5-0 (p = 0.03125) and 40-24 (p = 0.030).
        assert!(!mcnemar_one_sided_p05(4, 0));
        assert!(mcnemar_one_sided_p05(5, 0));
        assert!(!mcnemar_one_sided_p05(6, 1));
        assert!(mcnemar_one_sided_p05(7, 1));
        assert!(!mcnemar_one_sided_p05(39, 25));
        assert!(mcnemar_one_sided_p05(40, 24));
        assert!(mcnemar_one_sided_p05(5500, 4500));
        assert!(!mcnemar_one_sided_p05(5050, 4950));

        // Cross-POS relatives cue: two classes share `-o` with varied stems so
        // no phonological cue separates them, while class 0 has `+atio`
        // relatives and class 1 has `+tio` relatives in another POS ->
        // `learn_cued_with_relatives` discovers `CueKind::Relatives` and
        // classifies unseen words using their cross-POS relatives.
        let stems_0 = [
            "agit", "cant", "port", "mut", "rog", "voc", "don", "san", "cur", "not", "vit", "cel",
            "par", "lab", "dam", "mir",
        ];
        let stems_1 = [
            "duc", "dic", "fac", "leg", "reg", "teg", "pet", "met", "ver", "fer", "ger", "ser",
            "ter", "cap", "rap", "sap",
        ];
        let mut rel_examples: Vec<(String, u8)> = Vec::new();
        let mut rel_lexicon: Vec<String> = Vec::new();
        for s in stems_0 {
            rel_examples.push((format!("#{s}o"), 0));
            rel_lexicon.push(format!("{s}atio"));
        }
        for s in stems_1 {
            rel_examples.push((format!("#{s}o"), 1));
            rel_lexicon.push(format!("{s}tio"));
        }
        // Unseen test relatives also present in the other-POS lexicon.
        rel_lexicon.push("xamatio".to_string());
        rel_lexicon.push("xemtio".to_string());
        let rel = learn_cued_with_relatives(
            &rel_examples,
            vowels,
            &[],
            &rel_lexicon,
            Settings::default(),
            |_, _| true,
        );
        let rel_cue = rel
            .cues
            .iter()
            .find(|q| q.kind == CueKind::Relatives)
            .expect("expected Relatives cue");
        assert!(!rel_cue.hashes.is_empty());
        assert_eq!(rel.read("#xamo", 2.0, |_| true)[0].value, 0);
        assert_eq!(rel.read("#xemo", 2.0, |_| true)[0].value, 1);
        // Unrelated word without matching relative stays at 50/50.
        assert!((rel.read("#zubo", 2.0, |_| true)[0].probability - 0.5).abs() < 1e-6);

        // Uninformative relatives (both classes share `+atio`) must be rejected.
        let noise_lexicon: Vec<String> = stems_0
            .iter()
            .chain(&stems_1)
            .map(|s| format!("{s}atio"))
            .collect();
        let noisy = learn_cued_with_relatives(
            &rel_examples,
            vowels,
            &[],
            &noise_lexicon,
            Settings::default(),
            |_, _| true,
        );
        assert!(!noisy.cues.iter().any(|q| q.kind == CueKind::Relatives));
    }

    /// A label whose table places are far apart.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    struct Sparse(bool);

    impl Label for Sparse {
        fn index(self) -> usize {
            if self.0 { usize::MAX - 1 } else { 0 }
        }
        fn from_index(index: usize) -> Option<Self> {
            match index {
                0 => Some(Sparse(false)),
                i if i == usize::MAX - 1 => Some(Sparse(true)),
                _ => None,
            }
        }
    }

    #[test]
    fn relatives_cue_takes_sparse_label_indices() {
        let mut examples: Vec<(String, Sparse)> = Vec::new();
        let mut lexicon: Vec<String> = Vec::new();
        for s in [
            "agit", "cant", "port", "mut", "rog", "voc", "don", "san", "cur", "not", "vit", "cel",
            "par", "lab", "dam", "mir",
        ] {
            examples.push((format!("#{s}o"), Sparse(false)));
            lexicon.push(format!("{s}atio"));
        }
        for s in [
            "duc", "dic", "fac", "leg", "reg", "teg", "pet", "met", "ver", "fer", "ger", "ser",
            "ter", "cap", "rap", "sap",
        ] {
            examples.push((format!("#{s}o"), Sparse(true)));
            lexicon.push(format!("{s}tio"));
        }
        let mut rel_sorted: Vec<&str> = lexicon.iter().map(String::as_str).collect();
        rel_sorted.sort_unstable();
        let hits: Vec<Vec<(String, String)>> = examples
            .iter()
            .map(|(w, _)| relative_hits_for(w, &rel_sorted))
            .collect();
        let even = vec![(Sparse(false), 0.5_f64.ln()), (Sparse(true), 0.5_f64.ln())];
        let base = vec![even; examples.len()];
        // Sized by the largest index, the log-ratio vectors would overflow.
        let (rules, hashes) =
            learn_relatives_cue(&examples, &hits, &base, &rel_sorted, Settings::default());
        let endings: Vec<&str> = rules.iter().map(|r| r.ending.as_ref()).collect();
        assert!(endings.contains(&"o+atio"), "{endings:?}");
        assert!(endings.contains(&"o+tio"), "{endings:?}");
        assert_eq!(hashes.len(), lexicon.len());
    }

    #[test]
    fn relatives_cue_is_judged_on_words_its_fold_did_not_teach() {
        const HELD: usize = 0;
        let letters = [
            'b', 'd', 'f', 'g', 'k', 'l', 'm', 'n', 'p', 'r', 's', 't', 'v', 'z',
        ];
        let mut stems: Vec<String> = Vec::new();
        for a in letters {
            for v in ['a', 'e', 'i', 'u'] {
                for b in letters {
                    stems.push(format!("{a}{v}{b}"));
                }
            }
        }
        // Scattered, so a word's class says nothing of its letters.
        let scattered: Vec<&String> = (0..stems.len())
            .filter_map(|i| stems.get(i * 37 % stems.len()))
            .collect();
        let word = |s: &str| format!("#{s}o");
        let (held, taught): (Vec<&String>, Vec<&String>) = scattered
            .into_iter()
            .partition(|s| fold_of(&word(s)) == HELD);
        // Every word with a relative is in one inner fold: the first half's
        // relatives end in `-atio` (class 0), the second's in `-tio` (class 1).
        let mut examples: Vec<(String, u8)> = Vec::new();
        let mut lexicon: Vec<String> = Vec::new();
        for (i, s) in held.iter().take(32).enumerate() {
            let class = u8::from(i >= 16);
            examples.push((word(s), class));
            lexicon.push(format!("{s}{}", if class == 0 { "atio" } else { "tio" }));
        }
        assert_eq!(examples.len(), 32);
        // Filler words with no relative, in every fold. The other folds' come
        // in the related words' order of classes: were a fold's cue learned
        // with the hits of words it does not teach, they would take them.
        let fillers = (taught.iter().take(60).enumerate())
            .map(|(i, s)| (s, u8::from(if i < 32 { i >= 16 } else { i % 2 == 1 })))
            .chain(
                (held.iter().skip(32).take(8).enumerate()).map(|(i, s)| (s, u8::from(i % 2 == 1))),
            );
        for (s, class) in fillers {
            examples.push((word(s), class));
        }
        assert_eq!(examples.len(), 100);
        let mut rel_sorted: Vec<&str> = lexicon.iter().map(String::as_str).collect();
        rel_sorted.sort_unstable();
        let mut in_fold = [0usize; 5];
        for (i, (w, _)) in examples.iter().enumerate() {
            let related = !relative_hits_for(w, &rel_sorted).is_empty();
            assert_eq!(related, i < 32, "{w}");
            assert!(!related || fold_of(w) == HELD, "{w}");
            in_fold[fold_of(w)] += 1;
        }
        assert!(in_fold.iter().all(|&n| n > 0), "{in_fold:?}");
        // On every word the cue is worth learning: only its folds refuse it.
        let even = vec![(0u8, 0.5_f64.ln()), (1u8, 0.5_f64.ln())];
        let hits: Vec<Vec<(String, String)>> = examples
            .iter()
            .map(|(w, _)| relative_hits_for(w, &rel_sorted))
            .collect();
        let base = vec![even; examples.len()];
        let (rules, _) =
            learn_relatives_cue(&examples, &hits, &base, &rel_sorted, Settings::default());
        assert!(rules.iter().any(|r| r.ending == "o+atio"), "{rules:?}");
        // The fold that holds the related words out learns no probe, and the
        // others' probes meet no related word: nothing is gained.
        let c = learn_cued_with_relatives(
            &examples,
            "aeiou",
            &[],
            &lexicon,
            Settings::default(),
            |_, _| true,
        );
        assert!(
            !c.cues.iter().any(|q| q.kind == CueKind::Relatives),
            "cues={:?}",
            c.cues
        );
    }

    #[test]
    fn mine_choice_prefixes_rejects_low_support_rate_and_agreement() {
        let mut examples: Vec<(String, u8)> = Vec::new();
        let stems = [
            "bako", "dako", "fako", "gako", "hako", "kako", "lako", "mako", "nako", "pako",
        ];
        for (i, s) in stems.iter().enumerate() {
            let class = u8::from(i % 2 == 1);
            examples.push((format!("#{s}"), class));
            // Clean prefix `"con"`: 10/10 agreeing pairs, 100% rate.
            examples.push((format!("#con{s}"), class));
            // Low-agreement prefix `"dis"`: disagrees on every stem.
            examples.push((format!("#dis{s}"), 1 - class));
        }
        // Low-support prefix `"sub"`: only 5 pairs (< 8).
        for (i, s) in stems.iter().take(5).enumerate() {
            examples.push((format!("#sub{s}"), u8::from(i % 2 == 1)));
        }
        // Low-rate prefix `"tr"`: 10 agreeing pairs, plus 100 unrelated `tr...` words (< 10%).
        for (i, s) in stems.iter().enumerate() {
            examples.push((format!("#tr{s}"), u8::from(i % 2 == 1)));
        }
        for i in 0..100 {
            examples.push((format!("#trqrst{:03}o", i), u8::from(i % 2 == 1)));
        }
        let first = mine_choice_prefixes(&examples);
        let second = mine_choice_prefixes(&examples);
        assert_eq!(first, second);
        assert_eq!(first, vec![Cow::Borrowed("con")]);
    }

    #[test]
    fn base_cue_learns_sibling_over_simplex_abstains_on_conflict_and_rejects_noise() {
        // Every verb ends in `-o`; endings give 50/50 between classes 0 and 1.
        // Prefixes `con-`, `re-`, `de-`, `ad-` preserve class across 24 stems.
        let mut examples: Vec<(String, u8)> = Vec::new();
        let prefixes = ["con", "re", "de", "ad"];
        let stems: Vec<String> = (0..24)
            .map(|i| {
                let c1 = (b'b' + (i / 6) as u8) as char;
                let c2 = (b'g' + (i % 6) as u8) as char;
                format!("{c1}a{c2}ro")
            })
            .collect();
        for (i, stem) in stems.iter().enumerate() {
            // Class depends on stem-initial `c1` (invisible to short ending rules
            // on `-c2ro`, which split 50/50 across every `c2`).
            let class = u8::from((i / 6) % 2 == 1);
            examples.push((format!("#{stem}"), class));
            for p in &prefixes {
                examples.push((format!("#{p}{stem}"), class));
            }
        }
        // Vowel-weakened homograph trap: simplex `"icio"` is class 0, while
        // prefixed siblings `"conicio"`, `"deicio"`, `"adicio"` are class 1.
        examples.push(("#icio".to_string(), 0));
        examples.push(("#conicio".to_string(), 1));
        examples.push(("#deicio".to_string(), 1));
        examples.push(("#adicio".to_string(), 1));
        // Conflicting siblings: `"coligo"` (not mined) / `"conligo"` = 1 vs `"adligo"` = 0,
        // with simplex `"ligo"` = 0 -> MUST abstain rather than falling back to simplex!
        examples.push(("#ligo".to_string(), 0));
        examples.push(("#conligo".to_string(), 1));
        examples.push(("#adligo".to_string(), 0));
        // Simplex-only stem `"laboro"` = 1 (no prefixed forms in train), plus
        // two `(prefix+stem, stem)` pairs with no second sibling so leave-one-out
        // measures simplex accuracy too.
        examples.push(("#laboro".to_string(), 1));
        examples.push(("#turpo".to_string(), 0));
        examples.push(("#deturpo".to_string(), 0));
        examples.push(("#iurgo".to_string(), 1));
        examples.push(("#adiurgo".to_string(), 1));

        let table = learn_base_cue(&examples).expect("base table");
        assert!(table.is_valid());
        // Sibling consensus (1) beats homograph simplex (0) on `"icio"`.
        assert_eq!(table.lookup("icio"), Some((1, true)));
        // Conflicting siblings abstain on `"ligo"` instead of returning simplex 0.
        assert_eq!(table.lookup("ligo"), None);
        // Simplex-only stem `"laboro"` is recorded with `is_sibling = false`.
        assert_eq!(table.lookup("laboro"), Some((1, false)));

        // End-to-end 5-fold CV accepts `CueKind::Base` and predicts held-out
        // `"reicio"` -> 1 (sibling beats simplex) and `"relaboro"` -> 1 (simplex).
        let learned =
            learn_cued_with_relatives(&examples, "aeiou", &[], &[], Settings::default(), |_, _| {
                true
            });
        assert!(
            learned.cues.iter().any(|q| q.kind == CueKind::Base),
            "expected CueKind::Base in {:?}",
            learned.cues
        );
        assert_eq!(learned.read("#reicio", 2.0, |_| true)[0].value, 1);
        assert_eq!(learned.read("#relaboro", 2.0, |_| true)[0].value, 1);

        // Noisy pseudorandom labels behind the same words must NOT accept
        // `CueKind::Base` in 5-fold CV (verifies fold-disjointness and gating).
        let noisy: Vec<(String, u8)> = examples
            .iter()
            .map(|(w, _)| (w.clone(), u8::from(relative_hash(w).is_multiple_of(2))))
            .collect();
        let noisy_choice =
            learn_cued_with_relatives(&noisy, "aeiou", &[], &[], Settings::default(), |_, _| true);
        assert!(
            !noisy_choice.cues.iter().any(|q| q.kind == CueKind::Base),
            "noisy data must not accept CueKind::Base"
        );
    }

    #[test]
    fn base_cue_emits_simplex_stems_when_only_one_compound_per_stem_exists() {
        let stems = [
            "bako", "dako", "fako", "gako", "hako", "kako", "lako", "mako",
        ];
        let mut examples: Vec<(String, u8)> = Vec::new();
        for (i, stem) in stems.iter().enumerate() {
            let class = u8::from(i % 2 == 1);
            examples.push((format!("#{stem}"), class));
            examples.push((format!("#con{stem}"), class));
        }
        // Only one compound per stem: leave-one-out has zero sibling trials
        // (`use_sib == false`) and 8/8 simplex hits (`use_sim == true`).
        let table = learn_base_cue(&examples).expect("simplex-only base table");
        assert!(table.is_valid());
        assert_eq!(table.prefixes.as_ref(), &[Cow::Borrowed("con")]);
        assert_eq!(table.sibling, (0, 0));
        assert_eq!(table.simplex, (8, 0));
        assert_eq!(table.stems.len(), stems.len());
        for (i, stem) in stems.iter().enumerate() {
            assert_eq!(
                table.lookup(stem),
                Some((usize::from(i % 2 == 1), false)),
                "stem={stem}"
            );
        }
    }

    #[test]
    fn select_smoothing_keeps_default_on_small_or_uninformative_data() {
        let small: Vec<(String, u8)> = (0..20)
            .map(|i| (format!("#word{i}a"), u8::from(i % 2)))
            .collect();
        let def = Settings::default();
        assert_eq!(select_smoothing(&small, def, &|_, _| true), def.smoothing);

        let noisy: Vec<(String, u8)> = (0..120)
            .map(|i| {
                let w = format!("#w{i:03}ar");
                let cls = u8::from(relative_hash(&w).is_multiple_of(2));
                (w, cls)
            })
            .collect();
        assert_eq!(select_smoothing(&noisy, def, &|_, _| true), def.smoothing);
    }
}
