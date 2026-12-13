//! Bounded, family-excluded predictability screen; not a Flexion predictor.

use flexion_train::extract::Lexeme;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const CELL_LIMIT: usize = 8;
const PRIOR: f64 = 4.0;
type Class = usize;
type Roster<'a> = [(&'a Lexeme, u64)];

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Edit<'a> {
    from_right: bool,
    offset: usize,
    remove: &'a str,
    insert: &'a str,
}

impl<'a> Edit<'a> {
    fn between(base: &'a str, form: &'a str) -> Option<Self> {
        let prefix = common(base.chars(), form.chars());
        let (_, base_end) = base.split_at_checked(prefix)?;
        let (_, form_end) = form.split_at_checked(prefix)?;
        let tail = common(base_end.chars().rev(), form_end.chars().rev());
        Some(Self {
            from_right: tail < prefix,
            offset: tail.min(prefix),
            remove: base_end.get(..base_end.len() - tail)?,
            insert: form_end.get(..form_end.len() - tail)?,
        })
    }

    fn apply(self, base: &str) -> Option<String> {
        let start = if self.from_right {
            base.len().checked_sub(self.offset + self.remove.len())?
        } else {
            self.offset
        };
        let (before, rest) = base.split_at_checked(start)?;
        let after = rest.strip_prefix(self.remove)?;
        Some([before, self.insert, after].concat())
    }
}

fn common(a: impl Iterator<Item = char>, b: impl Iterator<Item = char>) -> usize {
    a.zip(b)
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum()
}

fn forms(word: &Lexeme, cell: usize) -> &[String] {
    word.cells.get(cell).map_or(&[], Vec::as_slice)
}

#[derive(Default)]
struct Cell<'a> {
    index: usize,
    seen: usize,
    ids: BTreeMap<Edit<'a>, Class>,
    edits: Vec<Edit<'a>>,
}

impl<'a> Cell<'a> {
    fn encode(&self, word: &Lexeme, form: &str) -> Class {
        // Zero pools all non-recurring edits, but cannot generate a surface.
        Edit::between(&word.lemma, form)
            .and_then(|edit| self.ids.get(&edit).copied())
            .unwrap_or(0)
    }

    fn fit(index: usize, seen: usize, train: &Roster<'a>) -> Self {
        let mut examples = BTreeMap::new();
        for (word, family) in train {
            if let Some(edit) = forms(word, index)
                .first()
                .and_then(|form| Edit::between(&word.lemma, form))
            {
                let first: &mut (u64, bool) = examples.entry(edit).or_insert((*family, false));
                first.1 |= first.0 != *family;
            }
        }
        let edits: Vec<_> = examples
            .into_iter()
            .filter_map(|(edit, (_, repeats))| repeats.then_some(edit))
            .collect();
        let ids = edits.iter().copied().zip(1..).collect();
        Cell {
            index,
            seen,
            ids,
            edits,
        }
    }
}

struct Row<'a> {
    word: &'a Lexeme,
    family: u64,
    classes: Vec<Option<Class>>,
}

fn encode<'a>(cells: &[Cell<'_>], rows: &Roster<'a>) -> Vec<Row<'a>> {
    rows.iter()
        .map(|&(word, family)| Row {
            word,
            family,
            classes: cells
                .iter()
                .map(|cell| {
                    forms(word, cell.index)
                        .first()
                        .map(|s| cell.encode(word, s))
                })
                .collect(),
        })
        .collect()
}

#[derive(Default)]
struct Counts {
    n: usize,
    classes: BTreeMap<Class, usize>,
    ranked: Vec<Class>,
}

impl Counts {
    fn add(&mut self, class: Class) {
        self.n += 1;
        *self.classes.entry(class).or_default() += 1;
    }

    fn rank(&mut self) {
        let mut ranks: Vec<_> = self
            .classes
            .iter()
            .filter_map(|(&class, &n)| (class != 0).then_some((std::cmp::Reverse(n), class)))
            .collect();
        ranks.sort_unstable();
        self.ranked = ranks.into_iter().map(|(_, class)| class).collect();
    }

    fn count(&self, class: Class) -> f64 {
        self.classes.get(&class).copied().unwrap_or(0) as f64
    }

    fn entropy(&self) -> f64 {
        self.classes
            .values()
            .map(|&n| {
                let p = n as f64 / self.n as f64;
                -p * p.log2()
            })
            .sum()
    }
}

type Context = (Class, Class);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Sources(usize, Option<usize>);

impl Sources {
    fn context(self, row: &[Option<Class>]) -> Option<Context> {
        let first = row.get(self.0).copied().flatten()?;
        Some((
            first,
            match self.1 {
                Some(second) => row.get(second).copied().flatten()?,
                None => 0,
            },
        ))
    }

    fn indexes(self, cells: &[Cell<'_>]) -> Vec<usize> {
        [Some(self.0), self.1]
            .into_iter()
            .flatten()
            .filter_map(|i| cells.get(i).map(|c| c.index))
            .collect()
    }
}

#[derive(Default)]
struct Model {
    marginal: Counts,
    conditional: BTreeMap<Context, Counts>,
    first: BTreeMap<Class, Counts>,
    second: BTreeMap<Class, Counts>,
    gain: [BTreeMap<Class, f64>; 2],
    weighted_entropy: f64,
    families: usize,
}

impl Model {
    fn fit(train: &[Row<'_>], target: usize, source: Sources) -> Self {
        let mut m = Self::default();
        let mut families = BTreeSet::new();
        for row in train {
            if let Some((class, ctx)) = observed(row, target, source) {
                families.insert(row.family);
                m.marginal.add(class);
                m.conditional.entry(ctx).or_default().add(class);
                if source.1.is_some() {
                    m.first.entry(ctx.0).or_default().add(class);
                    m.second.entry(ctx.1).or_default().add(class);
                }
            }
        }
        m.families = families.len();
        m.marginal.rank();
        m.weighted_entropy = weighted_entropy(m.conditional.values());
        let mut first = BTreeMap::new();
        let mut second = BTreeMap::new();
        if source.1.is_some() {
            for (&(a, b), counts) in &m.conditional {
                let weighted = counts.n as f64 * counts.entropy();
                *first.entry(a).or_default() += weighted;
                *second.entry(b).or_default() += weighted;
            }
        }
        let gains = |groups: &BTreeMap<_, Counts>, weights: &BTreeMap<_, f64>| {
            groups
                .iter()
                .filter_map(|(&k, c)| Some((k, discounted_gain(c, *weights.get(&k)?))))
                .collect()
        };
        m.gain = [gains(&m.first, &first), gains(&m.second, &second)];
        m
    }

    fn ask_score(&self, known: Option<(bool, Class)>) -> Option<f64> {
        if self.families < 2 {
            return None;
        }
        let score = match known {
            Some((second, class)) => *self.gain.get(usize::from(second))?.get(&class)?,
            None => discounted_gain(&self.marginal, self.weighted_entropy),
        };
        (score > 1e-12).then_some(score)
    }

    fn loss(&self, target: &Cell<'_>, gold: Class, counts: Option<&Counts>) -> f64 {
        let prior = (self.marginal.count(gold) + 1.0)
            / (self.marginal.n as f64 + target.edits.len() as f64 + 1.0);
        let probability = counts.map_or(prior, |c| {
            (c.count(gold) + PRIOR * prior) / (c.n as f64 + PRIOR)
        });
        -probability.log2()
    }

    fn context(&self, ctx: Option<Context>) -> Option<&Counts> {
        self.conditional.get(&ctx?)
    }
}

fn weighted_entropy<'a>(groups: impl Iterator<Item = &'a Counts>) -> f64 {
    groups.map(|c| c.n as f64 * c.entropy()).sum()
}

fn discounted_gain(c: &Counts, weighted: f64) -> f64 {
    (c.n as f64 * c.entropy() - weighted) / (c.n as f64 + PRIOR)
}

fn observed(row: &Row<'_>, target: usize, source: Sources) -> Option<(Class, Context)> {
    Some((
        row.classes.get(target).copied().flatten()?,
        source.context(&row.classes)?,
    ))
}

fn predict(
    target: &Cell<'_>,
    lemma: &str,
    marginal: &Counts,
    conditional: Option<&Counts>,
) -> Option<String> {
    let score = |class| {
        conditional.map_or(0.0, |c| c.count(class))
            + PRIOR * marginal.count(class) / (marginal.n as f64 + target.edits.len() as f64 + 1.0)
    };
    let apply = |class: Class| target.edits.get(class.checked_sub(1)?)?.apply(lemma);
    // Only locally seen classes can outrank the best applicable prior class.
    let prior = marginal
        .ranked
        .iter()
        .find_map(|&class| apply(class).map(|s| (class, s)));
    let mut best = prior.map(|(class, s)| (score(class), class, s));
    for &class in conditional.into_iter().flat_map(|c| c.classes.keys()) {
        let s = score(class);
        if best
            .as_ref()
            .is_none_or(|&(b, k, _)| s > b || (s == b && class < k))
            && let Some(surface) = apply(class)
        {
            best = Some((s, class, surface));
        }
    }
    best.map(|(_, _, surface)| surface)
}

fn correct(
    target: &Cell<'_>,
    word: &Lexeme,
    marginal: &Counts,
    conditional: Option<&Counts>,
) -> bool {
    predict(target, &word.lemma, marginal, conditional)
        .is_some_and(|prediction| forms(word, target.index).contains(&prediction))
}

/// Mean and cluster-robust interval for a paired, entry-weighted effect.
#[derive(Default)]
struct Effect(BTreeMap<u64, (usize, f64)>);

impl Effect {
    fn add(&mut self, family: u64, value: f64) {
        let (n, sum) = self.0.entry(family).or_default();
        *n += 1;
        *sum += value;
    }

    fn report(&self) -> Value {
        let (n, sum) = self
            .0
            .values()
            .fold((0, 0.0), |(n, sum), &(a, b)| (n + a, sum + b));
        let families = self.0.len();
        let mean = ratio(sum, n);
        let interval = mean.filter(|_| families >= 5).map(|mean| {
            let residual: f64 = self
                .0
                .values()
                .map(|&(n, sum)| (sum - n as f64 * mean).powi(2))
                .sum();
            let half =
                1.96 * (residual * families as f64 / (families - 1) as f64).sqrt() / n as f64;
            [mean - half, mean + half]
        });
        json!({"n": n, "families": families, "mean": mean, "cluster_95_approx": interval})
    }
}

fn ratio(sum: f64, n: usize) -> Option<f64> {
    (n > 0).then(|| sum / n as f64)
}

#[derive(Default)]
struct Paired {
    fixes: usize,
    breaks: usize,
    effect: Effect,
}

impl Paired {
    fn add(&mut self, family: u64, before: bool, after: bool) {
        self.fixes += usize::from(!before && after);
        self.breaks += usize::from(before && !after);
        self.effect
            .add(family, f64::from(after) - f64::from(before));
    }

    fn report(&self) -> Value {
        json!({"fixes": self.fixes, "breaks": self.breaks, "effect": self.effect.report()})
    }
}

/// Rotate equal-size complete-case family blocks in family-id order. Never
/// donate a context within the same family or separate jointly supplied clues.
fn donors(rows: &[Row<'_>], target: usize, source: Sources) -> BTreeMap<usize, Context> {
    let mut families: BTreeMap<u64, Vec<_>> = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        if let Some((_, context)) = observed(row, target, source) {
            families.entry(row.family).or_default().push((i, context));
        }
    }
    let mut sizes: BTreeMap<usize, Vec<_>> = BTreeMap::new();
    for (family, block) in families {
        sizes.entry(block.len()).or_default().push((family, block));
    }
    let mut out = BTreeMap::new();
    for blocks in sizes.values().filter(|blocks| blocks.len() > 1) {
        let mut blocks: Vec<_> = blocks.iter().collect();
        blocks.sort_by_key(|(family, _)| mix(*family));
        for ((_, receivers), (_, senders)) in blocks.iter().zip(blocks.iter().cycle().skip(1)) {
            out.extend(
                receivers
                    .iter()
                    .zip(senders)
                    .map(|(&(i, _), &(_, context))| (i, context)),
            );
        }
    }
    out
}

fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

fn test_cell_has_variants(row: &Row<'_>, cells: &[Cell<'_>], i: usize) -> bool {
    cells
        .get(i)
        .is_some_and(|c| forms(row.word, c.index).len() > 1)
}

fn direction(
    model: &Model,
    cells: &[Cell<'_>],
    slot: usize,
    source: Sources,
    test: &[Row<'_>],
    generated: &[Vec<Option<Class>>],
) -> Value {
    let Some(target) = cells.get(slot) else {
        return Value::Null;
    };
    let mut eligible = 0;
    let mut complete = 0;
    let mut ambiguous = 0;
    let mut other = 0;
    let mut exact = 0;
    let mut generated_complete = 0;
    let mut generated_exact = 0;
    let mut baseline = 0;
    let mut unseen_context = 0;
    let mut loss = 0.0;
    let mut base_loss = 0.0;
    let mut gain = Effect::default();
    let mut true_vs_base = Paired::default();
    let mut true_vs_generated = Paired::default();
    let mut true_vs_shuffled = Paired::default();
    let mut shuffled_loss = Effect::default();
    let mut generated_loss = Effect::default();
    let mut added_source_loss: [Effect; 2] = Default::default();
    let mut variant_source = 0;
    let shuffle = donors(test, slot, source);
    for (i, (row, generated)) in test.iter().zip(generated).enumerate() {
        let Some(gold) = row.classes.get(slot).copied().flatten() else {
            continue;
        };
        eligible += 1;
        if let Some(ctx) = source.context(generated) {
            generated_complete += 1;
            generated_exact += usize::from(correct(
                target,
                row.word,
                &model.marginal,
                model.context(Some(ctx)),
            ));
        }
        let Some(ctx) = source.context(&row.classes) else {
            continue;
        };
        complete += 1;
        other += usize::from(gold == 0);
        ambiguous += usize::from(forms(row.word, target.index).len() > 1);
        variant_source += usize::from([Some(source.0), source.1].into_iter().flatten().any(|i| {
            // Source slots are translated by the caller in the same order.
            test_cell_has_variants(row, cells, i)
        }));
        let counts = model.context(Some(ctx));
        unseen_context += usize::from(counts.is_none());
        let right = correct(target, row.word, &model.marginal, counts);
        let base = correct(target, row.word, &model.marginal, None);
        exact += usize::from(right);
        baseline += usize::from(base);
        true_vs_base.add(row.family, base, right);
        let conditional = model.loss(target, gold, counts);
        if source.1.is_some() {
            for (effect, only) in added_source_loss
                .iter_mut()
                .zip([model.first.get(&ctx.0), model.second.get(&ctx.1)])
            {
                effect.add(row.family, model.loss(target, gold, only) - conditional);
            }
        }
        let marginal = model.loss(target, gold, None);
        loss += conditional;
        base_loss += marginal;
        gain.add(row.family, marginal - conditional);
        if let Some(ctx) = source.context(generated) {
            let generated_counts = model.context(Some(ctx));
            true_vs_generated.add(
                row.family,
                correct(target, row.word, &model.marginal, generated_counts),
                right,
            );
            generated_loss.add(
                row.family,
                model.loss(target, gold, generated_counts) - conditional,
            );
        }
        if let Some(&ctx) = shuffle.get(&i) {
            true_vs_shuffled.add(
                row.family,
                correct(target, row.word, &model.marginal, model.context(Some(ctx))),
                right,
            );
            shuffled_loss.add(
                row.family,
                model.loss(target, gold, model.context(Some(ctx))) - conditional,
            );
        }
    }
    let n = model.marginal.n;
    let entropy = ratio(model.weighted_entropy, n);
    let added_train = source.1.zip(entropy).map(|(_, h)| {
        [
            weighted_entropy(model.first.values()) / n as f64 - h,
            weighted_entropy(model.second.values()) / n as f64 - h,
        ]
    });
    json!({
        "train_complete": n, "train_families": model.families, "train_contexts": model.conditional.len(),
        "train_other_targets": model.marginal.classes.get(&0).copied().unwrap_or(0),
        "train_marginal_bits": (n > 0).then(|| model.marginal.entropy()), "train_conditional_bits": entropy,
        "train_information_gain_bits": entropy.map(|h| model.marginal.entropy() - h),
        "test_targets": eligible, "test_complete": complete, "test_missing_source": eligible - complete,
        "test_other_targets_complete": other, "test_variant_targets_complete": ambiguous, "test_variant_sources_complete": variant_source, "test_unseen_context": unseen_context,
        "train_added_source_gain_over_first_then_second_bits": added_train,
        "test_added_source_gain_over_first_then_second_bits": source.1.map(|_| added_source_loss.iter().map(Effect::report).collect::<Vec<_>>()),
        "test_marginal_log_loss_bits": ratio(base_loss, complete), "test_conditional_log_loss_bits": ratio(loss, complete),
        "test_information_gain_bits": gain.report(),
        "test_exact": exact, "test_baseline_exact_complete": baseline, "true_vs_baseline": true_vs_base.report(),
        "generated_complete": generated_complete, "generated_exact": generated_exact, "true_vs_generated_matched": true_vs_generated.report(),
        "true_vs_generated_log_loss_gain_bits": generated_loss.report(),
        "true_vs_shuffled_matched": true_vs_shuffled.report(), "true_vs_shuffled_log_loss_gain_bits": shuffled_loss.report(),
    })
}

fn pair(a: usize, b: usize) -> Sources {
    Sources(a.min(b), Some(a.max(b)))
}

fn policy(
    cells: &[Cell<'_>],
    models: &BTreeMap<Sources, Model>,
    baseline: &Counts,
    test: &[Row<'_>],
    slot: usize,
    known: Option<usize>,
) -> Value {
    let candidates: Vec<_> = cells
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != slot && Some(i) != known)
        .collect();
    let fixed = candidates.first().map(|&(i, _)| i);
    let frequent = candidates
        .iter()
        .max_by_key(|&&(i, c)| (c.seen, std::cmp::Reverse(i)))
        .map(|&(i, _)| i);
    let Some(target) = cells.get(slot) else {
        return Value::Null;
    };
    let lookup = |i| known.map_or(Sources(i, None), |k| pair(k, i));
    let mut picks = BTreeMap::new();
    let mut targets = 0;
    let mut known_missing = 0;
    let mut matched = 0;
    let mut exact = [0; 4];
    let mut available = [0; 3];
    let mut effects: [Paired; 3] = Default::default();
    let mut matched_effects: [Paired; 3] = Default::default();
    for row in test {
        if row.classes.get(slot).copied().flatten().is_none() {
            continue;
        }
        targets += 1;
        let known_class = known.and_then(|k| row.classes.get(k).copied().flatten());
        if known.is_some() && known_class.is_none() {
            known_missing += 1;
            continue;
        }
        // Selection sees the known context only. An unrequested or missing
        // candidate cannot influence the choice, even via its availability.
        let next = candidates
            .iter()
            .filter_map(|&(i, _)| {
                let model = models.get(&lookup(i))?;
                Some((
                    i,
                    model.ask_score(known.zip(known_class).map(|(k, c)| (k > i, c)))?,
                ))
            })
            .max_by(|(a, x), (b, y)| x.total_cmp(y).then_with(|| b.cmp(a)))
            .map(|(i, _)| i);
        if let Some(cell) = next.and_then(|i| cells.get(i)) {
            *picks.entry(cell.index).or_insert(0) += 1;
        }
        let unary = known.and_then(|k| models.get(&Sources(k, None)));
        let (prior, context) = unary.map_or((baseline, None), |m| {
            (&m.marginal, m.context(known_class.map(|c| (c, 0))))
        });
        let base = correct(target, row.word, prior, context);
        if let Some(n) = exact.first_mut() {
            *n += usize::from(base);
        }
        let arms = [next, frequent, fixed].map(|ask| {
            let Some(source) = ask.map(lookup) else {
                return (false, base);
            };
            let Some(context) = source.context(&row.classes) else {
                return (false, base);
            };
            let Some(model) = models.get(&source) else {
                return (false, base);
            };
            // An unseen joint context conveys no supported information.
            // Do not replace the caller's existing prediction by a different marginal.
            let Some(counts) = model.context(Some(context)) else {
                return (true, base);
            };
            (
                true,
                correct(target, row.word, &model.marginal, Some(counts)),
            )
        });
        for ((count, n), &(has, right)) in exact.iter_mut().skip(1).zip(&mut available).zip(&arms) {
            *count += usize::from(right);
            *n += usize::from(has);
        }
        let [(learned_has, learned), (freq_has, freq), (fixed_has, fixed)] = arms;
        let before = [base, freq, fixed];
        for (effect, before) in effects.iter_mut().zip(before) {
            effect.add(row.family, before, learned);
        }
        if learned_has && freq_has && fixed_has {
            matched += 1;
            for (effect, before) in matched_effects.iter_mut().zip(before) {
                effect.add(row.family, before, learned);
            }
        }
    }
    json!({
        "target": target.index, "known": known.and_then(|i| cells.get(i)).map(|c| c.index),
        "eligible_targets": targets, "missing_known": known_missing, "scored": targets - known_missing,
        "recommended_cell_counts": picks, "frequency_cell": frequent.and_then(|i| cells.get(i)).map(|c| c.index),
        "fixed_order_cell": fixed.and_then(|i| cells.get(i)).map(|c| c.index),
        "exact_counts_order": ["no_ask", "information_gain", "frequency", "fixed_order"], "exact_counts": exact,
        "ask_available_counts": available, "all_asks_available": matched,
        "learned_vs_no_ask": effects.first().map(Paired::report), "learned_vs_frequency": effects.get(1).map(Paired::report),
        "learned_vs_fixed": effects.get(2).map(Paired::report), "matched_effects_same_order": matched_effects.iter().map(Paired::report).collect::<Vec<_>>(),
    })
}

pub(super) fn analyze(
    train: &Roster<'_>,
    test: &Roster<'_>,
    generated: &[Vec<Option<String>>],
) -> Value {
    let mut support = BTreeMap::<usize, usize>::new();
    let width = train
        .first()
        .or_else(|| test.first())
        .map_or(0, |(word, _)| word.cells.len());
    let status = |message: &str| json!({"schema": 1, "status": message, "summary": format!("Predictability: {message}")});
    if train
        .iter()
        .chain(test)
        .any(|(word, _)| word.cells.len() != width)
        || generated.len() != test.len()
        || generated.iter().any(|row| row.len() != width)
    {
        return status("incompatible cell or generated roster");
    }
    let families: BTreeSet<_> = train.iter().map(|(_, family)| *family).collect();
    if test.iter().any(|(_, family)| families.contains(family)) {
        return status("overlapping train/test families");
    }
    for (word, _) in train {
        for (i, _) in word
            .cells
            .iter()
            .enumerate()
            .filter(|(_, variants)| !variants.is_empty())
        {
            *support.entry(i).or_default() += 1;
        }
    }
    let mut supported: Vec<_> = support.into_iter().collect();
    supported.sort_by_key(|&(cell, n)| (std::cmp::Reverse(n), cell));
    supported.truncate(CELL_LIMIT);
    supported.sort_unstable();
    let cells: Vec<_> = supported
        .into_iter()
        .map(|(i, n)| Cell::fit(i, n, train))
        .collect();
    if cells.len() < 2 || families.len() < 2 || test.is_empty() {
        return status("insufficient evidence");
    }
    let train = encode(&cells, train);
    let test = encode(&cells, test);
    let generated: Vec<Vec<_>> = test
        .iter()
        .zip(generated)
        .map(|(row, g)| {
            cells
                .iter()
                .map(|c| {
                    g.get(c.index)
                        .and_then(Option::as_deref)
                        .map(|form| c.encode(row.word, form))
                })
                .collect()
        })
        .collect();
    let mut directions = Vec::new();
    let mut recommendations = Vec::new();
    for (i, target) in cells.iter().enumerate() {
        let mut baseline = Counts::default();
        for row in &train {
            if let Some(c) = row.classes.get(i).copied().flatten() {
                baseline.add(c);
            }
        }
        baseline.rank();
        let others: Vec<_> = (0..cells.len()).filter(|&j| i != j).collect();
        let mut models = BTreeMap::new();
        for (a, &j) in others.iter().enumerate() {
            for source in std::iter::once(Sources(j, None))
                .chain(others.iter().skip(a + 1).map(|&k| pair(j, k)))
            {
                let model = Model::fit(&train, i, source);
                directions.push(
                    json!({"source": source.indexes(&cells), "target": target.index,
                    "metrics": direction(&model, &cells, i, source, &test, &generated)}),
                );
                models.insert(source, model);
            }
        }
        for known in std::iter::once(None).chain(others.iter().copied().map(Some)) {
            recommendations.push(policy(&cells, &models, &baseline, &test, i, known));
        }
    }
    json!({"schema": 1, "status": "ok", "summary": format!("Predictability: {} directional estimates and {} ask-policy strata over {}/{} cells ({} excluded-family entries)", directions.len(), recommendations.len(), cells.len(), width, test.len()),
        "cell_limit": CELL_LIMIT, "total_cells": width, "omitted_cells": width - cells.len(), "train_entries": train.len(), "test_entries": test.len(),
        "cells": cells.iter().map(|c| json!({"index": c.index, "train_attested": c.seen, "recurring_edits": c.edits.len()})).collect::<Vec<_>>(),
        "directions": directions, "recommendations": recommendations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(lemma: &str, suffixes: &[&str]) -> Lexeme {
        Lexeme {
            lemma: lemma.into(),
            full: lemma.into(),
            key: lemma.into(),
            cells: suffixes
                .iter()
                .map(|s| vec![format!("{lemma}{s}")])
                .collect(),
            inherent: vec![],
            order: 0,
            senses: 0,
            source: 0,
            vulgar: false,
            of: Default::default(),
            editors: Default::default(),
            links: vec![],
        }
    }

    #[test]
    fn unicode_edit_roundtrips_and_transfers() {
        for a in ["", "β", "λόγος", "a\u{0301}", "καλός"] {
            for b in ["", "β", "λόγοι", "á", "καλή"] {
                assert_eq!(
                    Edit::between(a, b).and_then(|e| e.apply(a)).as_deref(),
                    Some(b)
                );
            }
        }
        assert_eq!(
            Edit::between("λόγος", "λόγοι")
                .and_then(|e| e.apply("νόμος"))
                .as_deref(),
            Some("νόμοι")
        );
        assert_eq!(
            Edit::between("λόγος", "λόγοι").and_then(|e| e.apply("νόμον")),
            None
        );
    }

    #[test]
    fn joint_conditioning_and_no_information_control() {
        let dummy = word("root", &[]);
        // XOR: neither source alone explains Y, but together they do.
        let rows: Vec<_> = (0..8)
            .map(|i| {
                let a = (i >> 1) & 1;
                let b = i & 1;
                Row {
                    word: &dummy,
                    family: i as u64,
                    classes: vec![Some(a ^ b), Some(a), Some(b)],
                }
            })
            .collect();
        for i in [1, 2] {
            let model = Model::fit(&rows, 0, Sources(i, None));
            assert_eq!(model.marginal.entropy(), 1.0);
            assert_eq!(model.weighted_entropy / 8.0, 1.0);
            assert_eq!(model.ask_score(None), None);
        }
        let joint = Model::fit(&rows, 0, pair(1, 2));
        assert_eq!(joint.marginal.entropy(), 1.0);
        assert_eq!(joint.weighted_entropy, 0.0);
        assert!(joint.ask_score(Some((true, 0))).is_some_and(|x| x > 0.0));
        let shuffled = donors(&rows, 0, pair(1, 2));
        assert_eq!(shuffled.len(), rows.len());
        let mut shuffled_counts = BTreeMap::new();
        for c in shuffled.into_values() {
            *shuffled_counts.entry(c).or_insert(0) += 1;
        }
        assert_eq!(
            shuffled_counts.into_values().collect::<Vec<_>>(),
            vec![2, 2, 2, 2]
        );
        // Distinct one-row families with unique contexts cannot donate to self.
        let unique: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| Row {
                word: row.word,
                family: row.family,
                classes: vec![Some(0), Some(i)],
            })
            .collect();
        assert!(
            donors(&unique, 0, Sources(1, None))
                .into_iter()
                .all(|(i, (j, _))| i != j)
        );
    }

    #[test]
    fn aligned_generated_sources_agree_but_hidden_values_cannot_select() {
        let make = |start, n| {
            (start..start + n)
                .map(|i| {
                    let clue = if i % 2 == 0 { "a" } else { "b" };
                    word(&format!("root{i}z"), &[clue, clue, "c"])
                })
                .collect::<Vec<_>>()
        };
        let teaching = make(0, 12);
        let mut held_out = make(20, 8);
        fn roster(words: &[Lexeme], start: u64) -> Vec<(&Lexeme, u64)> {
            words.iter().zip(start..).collect()
        }
        let train: Vec<_> = teaching.iter().zip(0..).collect();
        let generated: Vec<Vec<_>> = held_out
            .iter()
            .map(|w| w.cells.iter().map(|v| v.first().cloned()).collect())
            .collect();
        let result = analyze(
            &train,
            &held_out.iter().zip(20..).collect::<Vec<_>>(),
            &generated,
        );
        assert_eq!(result["status"], "ok");
        for d in result["directions"].as_array().into_iter().flatten() {
            let m = &d["metrics"];
            assert_eq!(m["test_exact"], m["generated_exact"]);
            assert_eq!(m["true_vs_generated_matched"]["effect"]["mean"], 0.0);
        }
        assert!(
            result["directions"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|d| d["target"] == 0
                    && d["source"] == json!([1])
                    && d["metrics"]["test_exact"] == 8)
        );
        for w in &mut held_out {
            if let Some(target) = w.cells.first_mut() {
                *target = vec!["unseen".into()];
            }
            if let Some(clue) = w.cells.get_mut(1) {
                clue.clear();
            }
        }
        let changed = analyze(
            &train,
            &held_out.iter().zip(20..).collect::<Vec<_>>(),
            &generated,
        );
        let recommendations = |r: &Value| {
            r["recommendations"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|p| p["target"] == 0 && p["known"].is_null())
                .map(|p| p["recommended_cell_counts"].clone())
        };
        assert_eq!(recommendations(&result), Some(json!({"1": 8})));
        assert_eq!(recommendations(&result), recommendations(&changed));
        assert_eq!(
            analyze(&train, &roster(&held_out, 0), &generated)["status"],
            "overlapping train/test families"
        );
        assert_eq!(
            analyze(&train, &roster(&held_out, 20), &[])["status"],
            "incompatible cell or generated roster"
        );
    }
}
