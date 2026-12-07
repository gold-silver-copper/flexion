//! Learning a [`Choice`]: ordered ending rules and the words they get wrong.
//!
//! Endings are considered from short to long. An ending becomes a rule when
//! it pays for itself (minimum description length): telling the values of
//! the words with that ending by the rule's own counts, rather than by the
//! broader rule that decides them now, saves more bits than writing the rule
//! down costs. The words the finished rules still get wrong, judged exactly
//! as the runtime reads them, are listed.

use crate::HashMap;
use flexion::{Choice, Cue, CueKind, Label, Rule, project_cue};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

/// The longest ending a rule looks at, in letters.
pub const MAX_ENDING: usize = 8;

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
    let mut rules = learn_rules(examples, settings);
    rules.sort_by(|a, b| flexion::by_ending(&a.ending, &b.ending));
    let mut choice = Choice {
        side: flexion::Side::End,
        rules: Cow::Owned(rules),
        exceptions: Cow::Owned(Vec::new()),
        cues: Cow::Borrowed(&[]),
    };
    collect_exceptions(&mut choice, examples, "", &[], settings.smoothing, &fits);
    choice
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
    let mut rules = learn_rules(examples, settings);
    rules.sort_by(|a, b| flexion::by_ending(&a.ending, &b.ending));
    let mut choice = Choice {
        side: flexion::Side::End,
        rules: Cow::Owned(rules),
        exceptions: Cow::Owned(Vec::new()),
        cues: Cow::Owned(Vec::new()),
    };
    let n_classes = choice
        .rules
        .iter()
        .find(|r| r.ending.is_empty())
        .map_or(0, |r| r.counts.len());
    if examples.len() >= 12 && n_classes >= 2 {
        let cues = select_cues(examples, vowels, stresses, settings, &fits);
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
        CueKind::Start | CueKind::Stress | CueKind::Phrase => settings.detail(),
        CueKind::Cv | CueKind::Vowels => Settings {
            letter_bits: settings.letter_bits.max(0.5),
            ..settings
        },
    }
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
    let mut accepted: Vec<Cue<'a, L>> = Vec::new();
    let mut kinds: Vec<CueKind> = Vec::with_capacity(5);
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
    for kind in kinds {
        let full_rules = learn_cue_rules(kind, examples, vowels, stresses, settings);
        if full_rules.len() <= 1
            || (kind == CueKind::Phrase
                && !full_rules.iter().any(|r| r.ending.starts_with(['m', 's'])))
        {
            continue;
        }
        let fold_cues: Vec<Cue<'static, L>> = fold_train
            .iter()
            .zip(&fold_stresses)
            .map(|(train, f_stresses)| Cue {
                kind,
                weight: 1.0,
                rules: Cow::Owned(learn_cue_rules(kind, train, vowels, f_stresses, settings)),
            })
            .collect();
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
        #[allow(clippy::cast_precision_loss)]
        let cost: f64 = full_rules
            .iter()
            .filter(|r| !r.ending.is_empty())
            .map(|r| cue_s.rule_bits + cue_s.letter_bits * r.ending.chars().count() as f64)
            .sum::<f64>()
            + 2.0;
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
            });
        }
    }
    accepted
}

/// [`learn`]'s rules, for a choice that reads beginnings (see
/// [`flexion::Side`]): learned on the words read backwards. No words are
/// listed.
pub fn learn_starts<'a, L: Label + Hash + Ord>(
    examples: &[(String, L)],
    settings: Settings,
) -> Choice<'a, L> {
    let back = |s: &str| -> String { s.chars().rev().collect() };
    let reversed: Vec<(String, L)> = examples.iter().map(|(w, l)| (back(w), *l)).collect();
    let mut rules = learn_rules(&reversed, settings);
    for r in &mut rules {
        r.ending = Cow::Owned(back(&r.ending));
    }
    rules.sort_by(|a, b| a.ending.cmp(&b.ending));
    Choice {
        side: flexion::Side::Start,
        rules: Cow::Owned(rules),
        exceptions: Cow::Owned(Vec::new()),
        cues: Cow::Borrowed(&[]),
    }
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
    }
}
