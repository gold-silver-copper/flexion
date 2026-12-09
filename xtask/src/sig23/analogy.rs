//! Residual edge analogy: generalizes sub-regular inflectional classes that
//! the induced grammar's generalizing rules misbuild (e.g. small classes pruned
//! into `irregular` or per-word exception tables on sparse datasets).
//!
//! On training rows, the grammar is evaluated with its per-word memorization
//! tables cleared (`irregular`, `paradigm.exceptions`, relation/feature/compound/
//! accent `exceptions`, `prefixes.listed`, and `spellings`) so training lemmas
//! are judged by rules rather than lexical lookups; candidate rules are then
//! validated out-of-sample against the fold-fitted incumbent (plain flat,
//! head-extended, or densified, conditioned on the earlier stage's CV-selected
//! policy/imputer). For each cell
//! and oriented edge slice `s` (suffix, or prefix via char reversal as in
//! [`super::edges`]), every training row matching `s` in that cell is evaluated
//! for correctness and edit agreement (order-independently), while support
//! counts distinct canonical lexeme keys (`lemma_key`); if every matching row
//! (a) fails under the rule-only grammar and (b) shares one unanimous [`Edit`]
//! anchored by at least one untouched character inside `s` (`pref_del == 0 &&
//! suf_del < s.chars().count()`), and at least `min_support` distinct lexemes
//! match `s`, the edit is recorded and applied in forward Unicode order at the
//! longest matching slice. Strictly gated per part by 5-fold
//! orthography-key-disjoint `.trn` CV with zero fold regressions, at least
//! 0.5 percentage points and 3 rows pooled gain, and at least 2 winning lexemes
//! with 2:1 lexeme precision (`winning_lemmas >= 2 * losing_lemmas`).
use super::{
    Bundle, FoldFlatCache, Learned, Row, densify, edges::Edge, heads, learn_flat, nfc,
    predict_flat_rows, right, script,
};
use flexion_learn::factor::Edit;
use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

type Grammar<'a> = flexion::Grammar<'a, u16, u16, u8>;

const MAX_LEN: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Policy {
    edge: Edge,
    min_len: usize,
    min_support: usize,
}

fn policies() -> Vec<Policy> {
    let mut out = Vec::with_capacity(14);
    for edge in [Edge::Suffix, Edge::Prefix] {
        for min_len in 2..=5 {
            out.push(Policy {
                edge,
                min_len,
                min_support: 1,
            });
        }
        for min_len in 2..=4 {
            out.push(Policy {
                edge,
                min_len,
                min_support: 2,
            });
        }
    }
    out
}

/// Canonical lexeme lookup key matching `flexion-learn` (`orth.key(&orth.read(lemma).letters)`),
/// invariant to vowel inventory so fold partitioning stays identical across folds.
fn lemma_key(orth: flexion::Orthography<'_>, lemma: &str) -> String {
    orth.key(&orth.read(lemma).letters)
}

fn fold_of(orth: flexion::Orthography<'_>, lemma: &str, div: u64) -> u64 {
    (flexion_learn::eval::hash(&lemma_key(orth, lemma)) / div) % 5
}

/// Apply an oriented [`Edit`] (requiring `pref_del == 0`) directly in forward
/// Unicode order and NFC-normalize once on the forward result, avoiding
/// combining-mark misattachment that occurs if NFC runs on a reversed string.
fn apply_forward(edge: Edge, edit: &Edit, lemma: &str) -> Option<String> {
    if edit.pref_del != 0 {
        return None;
    }
    let chars: Vec<char> = lemma.chars().collect();
    let keep = chars.len().checked_sub(edit.suf_del)?;
    let raw = match edge {
        Edge::Suffix => {
            let mid: String = chars.iter().take(keep).collect();
            format!("{}{}{}", edit.pref_add, mid, edit.suf_add)
        }
        Edge::Prefix => {
            let mid: String = chars.iter().skip(edit.suf_del).collect();
            let pref: String = edit.suf_add.chars().rev().collect();
            let suf: String = edit.pref_add.chars().rev().collect();
            format!("{pref}{mid}{suf}")
        }
    };
    Some(nfc(&raw))
}

/// Clone `grammar` with its per-word lexical exception tables cleared,
/// exposing what its generalizing rules predict without per-lemma lookup.
fn generalizing<'s>(g: &Grammar<'s>) -> Grammar<'s> {
    let mut bare = g.clone();
    bare.irregular = flexion::Irregular::default();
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
    if let Some(prefixes) = &mut bare.prefixes {
        prefixes.listed = Cow::Borrowed(&[]);
    }
    bare.spellings = Cow::Borrowed(&[]);
    bare
}

fn bare_predictions(
    grammar: &Grammar<'_>,
    cells: &BTreeMap<String, usize>,
    rows: &[&Row],
) -> Vec<Option<String>> {
    predict_flat_rows(&generalizing(grammar), cells, rows)
}

fn edge_slices(s: &str, min_len: usize) -> impl Iterator<Item = &str> {
    let starts: Vec<usize> = s.char_indices().map(|(i, _)| i).collect();
    let n = starts.len();
    let max_k = MAX_LEN.min(n);
    (min_len..=max_k)
        .rev()
        .filter_map(move |k| s.get(*n.checked_sub(k).and_then(|i| starts.get(i))?..))
}

#[derive(Default)]
enum EditState {
    #[default]
    Empty,
    One(Edit),
    Conflict,
}

impl EditState {
    fn record(&mut self, edit: &Edit) {
        match self {
            Self::Empty => *self = Self::One(edit.clone()),
            Self::One(cur) if cur == edit => {}
            Self::One(_) | Self::Conflict => *self = Self::Conflict,
        }
    }
}

#[derive(Default)]
struct SliceStats {
    /// Interned canonical lexeme IDs supporting this `(cell, slice)`.
    lemmas: BTreeSet<u32>,
    /// True if any matching training row was already built right by the bare grammar.
    any_right: bool,
    /// Unanimity tracker across all matching training rows.
    edit: EditState,
}

/// Precomputed per-orientation training statistics across all slice lengths
/// `2..=MAX_LEN`. Every training row contributes to `any_right` and `edit`
/// (order-independently), while `lemmas` counts distinct canonical lexeme keys
/// so duplicate rows or orthographic spelling variants never inflate `min_support`.
struct EdgeStats {
    edge: Edge,
    /// Per canonical cell -> oriented slice -> aggregated lexeme/edit stats.
    cells: BTreeMap<String, BTreeMap<String, SliceStats>>,
}

impl EdgeStats {
    fn build(
        orth: flexion::Orthography<'_>,
        edge: Edge,
        rows: &[&Row],
        preds: &[Option<String>],
    ) -> Self {
        let mut lexeme_ids: BTreeMap<String, u32> = BTreeMap::new();
        let mut cells: BTreeMap<String, BTreeMap<String, SliceStats>> = BTreeMap::new();
        for (r, pred) in rows.iter().zip(preds) {
            let key = lemma_key(orth, &r.lemma);
            let next_id = u32::try_from(lexeme_ids.len()).unwrap_or(u32::MAX);
            let lexeme_id = *lexeme_ids.entry(key).or_insert(next_id);
            let is_right = right(pred.as_deref(), &r.form);
            let lemma = edge.orient(&r.lemma);
            let form = edge.orient(&r.form);
            let edit = Edit::extract(&lemma, &form);
            let by_slice = cells.entry(r.bundle.canonical.clone()).or_default();
            for slice in edge_slices(&lemma, 2) {
                let entry = by_slice.entry(slice.to_string()).or_default();
                entry.lemmas.insert(lexeme_id);
                entry.any_right |= is_right;
                entry.edit.record(&edit);
            }
        }
        Self { edge, cells }
    }

    fn extract(&self, policy: Policy) -> ResidualAnalogy {
        debug_assert_eq!(self.edge, policy.edge);
        let mut cells: BTreeMap<String, BTreeMap<String, Edit>> = BTreeMap::new();
        for (cell, by_slice) in &self.cells {
            let mut rules = BTreeMap::new();
            for (slice, stats) in by_slice {
                let slice_len = slice.chars().count();
                if slice_len < policy.min_len
                    || stats.lemmas.len() < policy.min_support
                    || stats.any_right
                {
                    continue;
                }
                let EditState::One(edit) = &stats.edit else {
                    continue;
                };
                // Anchor invariant: at least one untouched character inside
                // `slice` must survive the edit (`suf_del < slice_len`),
                // preventing bare inflectional endings from overriding unrelated stems.
                if edit.pref_del == 0 && edit.suf_del < slice_len {
                    rules.insert(slice.clone(), edit.clone());
                }
            }
            if !rules.is_empty() {
                cells.insert(cell.clone(), rules);
            }
        }
        ResidualAnalogy {
            edge: policy.edge,
            min_len: policy.min_len,
            cells,
        }
    }
}

#[derive(Clone)]
pub(super) struct ResidualAnalogy {
    edge: Edge,
    min_len: usize,
    /// Per canonical cell: oriented edge slice -> unanimous anchored residual edit.
    cells: BTreeMap<String, BTreeMap<String, Edit>>,
}

impl ResidualAnalogy {
    pub(super) fn predict(&self, bundle: &Bundle, lemma: &str) -> Option<String> {
        let rules = self.cells.get(&bundle.canonical)?;
        let oriented = self.edge.orient(lemma);
        for slice in edge_slices(&oriented, self.min_len) {
            if let Some(edit) = rules.get(slice) {
                return apply_forward(self.edge, edit, lemma).filter(|s| !s.is_empty());
            }
        }
        None
    }

    pub(super) fn summary(&self) -> String {
        format!(
            "{:?}(len>={},cells={})",
            self.edge,
            self.min_len,
            self.cells.len()
        )
    }
}

#[derive(Default, Debug)]
struct Evidence {
    /// Per fold: `(base_right, after_right, held_rows)`.
    folds: Vec<(usize, usize, usize)>,
    winning_lemmas: usize,
    losing_lemmas: usize,
}

impl Evidence {
    fn gain(&self) -> i64 {
        self.folds
            .iter()
            .map(|&(b, a, _)| {
                i64::try_from(a)
                    .unwrap_or(i64::MAX)
                    .saturating_sub(i64::try_from(b).unwrap_or(i64::MAX))
            })
            .fold(0i64, i64::saturating_add)
    }

    fn rows(&self) -> i64 {
        self.folds
            .iter()
            .map(|&(_, _, n)| i64::try_from(n).unwrap_or(i64::MAX))
            .fold(0i64, i64::saturating_add)
    }

    fn passes(&self) -> bool {
        let gain = self.gain();
        self.folds.len() == 5
            && self.folds.iter().all(|&(b, a, _)| a >= b)
            && gain >= 3
            && gain.saturating_mul(200) >= self.rows()
            && self.winning_lemmas >= 2
            && self.winning_lemmas >= self.losing_lemmas.saturating_mul(2)
    }
}

/// Tally per-lexeme exact-match deltas on `held`, grouping rows by
/// orthography lookup key so spelling variants of one lexeme count once.
fn tally_fold(
    orth: flexion::Orthography<'_>,
    analogy: &ResidualAnalogy,
    base_ans: &[Option<String>],
    base_ok: &[bool],
    held: &[&Row],
) -> (usize, usize, usize) {
    let mut by_lem: BTreeMap<String, i64> = BTreeMap::new();
    let mut after_count = 0usize;
    for ((b_ans, &b_ok), r) in base_ans.iter().zip(base_ok).zip(held) {
        let pred = analogy.predict(&r.bundle, &r.lemma);
        let final_ans = pred.as_deref().or(b_ans.as_deref());
        let a_ok = right(final_ans, &r.form);
        after_count += usize::from(a_ok);
        let d = i64::from(a_ok) - i64::from(b_ok);
        if d != 0 {
            *by_lem.entry(lemma_key(orth, &r.lemma)).or_default() += d;
        }
    }
    let wins = by_lem.values().filter(|&&d| d > 0).count();
    let losses = by_lem.values().filter(|&&d| d < 0).count();
    (after_count, wins, losses)
}

/// Whether every row's canonical orthography key equals its raw lemma, making
/// `fold_of(orthography, lemma, div)` identical to `FoldFlatCache`'s partition
/// (including corpus-wide Sukhotin inference).
fn cache_partition_matches(orthography: flexion::Orthography<'_>, rows: &[&Row]) -> bool {
    rows.iter()
        .all(|r| lemma_key(orthography, &r.lemma) == r.lemma)
}

fn score_fold(
    orth: flexion::Orthography<'_>,
    cells: &BTreeMap<String, usize>,
    grammar: &Grammar<'_>,
    fit: &[&Row],
    held: &[&Row],
    active: &mut BTreeSet<Policy>,
    ev: &mut BTreeMap<Policy, Evidence>,
) {
    let base_ans = predict_flat_rows(grammar, cells, held);
    let base_ok: Vec<bool> = base_ans
        .iter()
        .zip(held)
        .map(|(a, r)| right(a.as_deref(), &r.form))
        .collect();
    let base_count = base_ok.iter().filter(|&&x| x).count();
    let fit_preds = bare_predictions(grammar, cells, fit);
    let stats_by_edge: BTreeMap<Edge, EdgeStats> = [Edge::Suffix, Edge::Prefix]
        .into_iter()
        .filter(|&edge| active.iter().any(|p| p.edge == edge))
        .map(|edge| (edge, EdgeStats::build(orth, edge, fit, &fit_preds)))
        .collect();
    for policy in active.iter().copied().collect::<Vec<_>>() {
        let Some(stats) = stats_by_edge.get(&policy.edge) else {
            continue;
        };
        let analogy = stats.extract(policy);
        let (after_count, wins, losses) = tally_fold(orth, &analogy, &base_ans, &base_ok, held);
        let e = ev.entry(policy).or_default();
        e.folds.push((base_count, after_count, held.len()));
        e.winning_lemmas += wins;
        e.losing_lemmas += losses;
        if after_count < base_count {
            active.remove(&policy);
        }
    }
}

/// Incumbent grammar transformation active for one part during analogy CV.
/// Heads and densify are mutually exclusive (`densify_skip` includes head parts),
/// so callers pass a single `Incumbent` per part.
#[derive(Clone, Copy)]
pub(super) enum Incumbent {
    Flat,
    Heads(heads::Policy),
    Densified(densify::Imputer),
}

#[allow(clippy::too_many_arguments)]
fn score_incumbent_fold(
    orth: flexion::Orthography<'_>,
    infer: Option<&script::Spelling>,
    part: &str,
    cells: &BTreeMap<String, usize>,
    grammar: &Grammar<'_>,
    corpus_fit: &[&Row],
    fit: &[&Row],
    held: &[&Row],
    div: u64,
    incumbent: Incumbent,
    active: &mut BTreeSet<Policy>,
    ev: &mut BTreeMap<Policy, Evidence>,
) -> Result<(), String> {
    match incumbent {
        Incumbent::Flat => score_fold(orth, cells, grammar, fit, held, active, ev),
        Incumbent::Heads(policy) => {
            let mut with_heads = grammar.clone();
            heads::apply_for_rows(orth, corpus_fit, policy, &mut with_heads);
            score_fold(orth, cells, &with_heads, fit, held, active, ev);
        }
        Incumbent::Densified(imp) => {
            let (d_cells, d_grammar, _) =
                densify::relearn(orth, infer, part, fit, cells, grammar, imp, div)?;
            // `fit` contains strictly observed rows (never imputed rows), so
            // `EdgeStats` only collects edits and support from attested lemmas.
            score_fold(orth, &d_cells, &d_grammar, fit, held, active, ev);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn select<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    rows: &[&Row],
    parts: &BTreeMap<&'r str, Vec<&Row>>,
    skip: &BTreeSet<&str>,
    incumbents: &BTreeMap<&str, Incumbent>,
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
    learned: &mut BTreeMap<&'r str, Learned<'s>>,
) -> Result<(), String> {
    let div = flat_cache.div();
    let all_policies = policies();
    let reuse_cache = cache_partition_matches(orthography, rows);
    // Fold-local vowel cache used only when `orth.key` differs from raw lemma
    // on at least one row (so orthography-key partitioning differs from raw-lemma
    // partitioning in `FoldFlatCache`).
    let mut fold_inferred: BTreeMap<u64, String> = BTreeMap::new();
    for (&part, part_rows) in parts {
        let Some(cur) = learned.get(part) else {
            continue;
        };
        if skip.contains(part)
            || cur.edges.is_some()
            || cur.factored_primary
            || cur.flat_is_fit
            || part_rows.len() < 200
        {
            continue;
        }
        let incumbent = incumbents.get(part).copied().unwrap_or(Incumbent::Flat);
        let mut ev: BTreeMap<Policy, Evidence> = BTreeMap::new();
        let mut active: BTreeSet<Policy> = all_policies.iter().copied().collect();
        for fold in 0..5u64 {
            if active.is_empty() {
                break;
            }
            let in_fold = |r: &Row| fold_of(orthography, &r.lemma, div) == fold;
            let (held, fit): (Vec<_>, Vec<_>) = part_rows.iter().copied().partition(|r| in_fold(r));
            if held.len() < 20 || fit.len() < 100 {
                break;
            }
            let corpus_fit: Vec<&Row> = if matches!(incumbent, Incumbent::Heads(_)) {
                rows.iter().copied().filter(|r| !in_fold(r)).collect()
            } else {
                Vec::new()
            };
            if reuse_cache {
                let orth = flat_cache.orth(fold);
                let Some((cells, grammar, _)) = flat_cache.get(fold, part)? else {
                    break;
                };
                score_incumbent_fold(
                    orth,
                    infer,
                    part,
                    cells,
                    grammar,
                    &corpus_fit,
                    &fit,
                    &held,
                    div,
                    incumbent,
                    &mut active,
                    &mut ev,
                )?;
            } else {
                let script = infer.map(|spelling| {
                    let inf = fold_inferred.entry(fold).or_insert_with(|| {
                        let lemmas = rows.iter().filter(|r| !in_fold(r));
                        script::infer_vowels(lemmas.map(|r| r.lemma.as_str()), false)
                    });
                    script::Script::with_inferred_vowels(spelling, inf)
                });
                let orth = script
                    .as_ref()
                    .map_or(orthography, script::Script::orthography);
                let (cells, out) = learn_flat(orth, part, &fit, false)?;
                score_incumbent_fold(
                    orth,
                    infer,
                    part,
                    &cells,
                    &out.grammar,
                    &corpus_fit,
                    &fit,
                    &held,
                    div,
                    incumbent,
                    &mut active,
                    &mut ev,
                )?;
            }
        }
        for (policy, e) in &ev {
            if e.folds.len() == 5 {
                println!(
                    "  {part}: analogy CV ({:?} len>={}, sup>={}) gain={:+} winL={} loseL={} {:?}",
                    policy.edge,
                    policy.min_len,
                    policy.min_support,
                    e.gain(),
                    e.winning_lemmas,
                    e.losing_lemmas,
                    e.folds
                );
            }
        }
        // Rank passing policies by (gain, min_len, min_support, -losing_lemmas,
        // suffix-preferred) so ties always favor the more conservative policy.
        let best = ev
            .iter()
            .filter(|(_, e)| e.passes())
            .max_by_key(|(policy, e)| {
                (
                    e.gain(),
                    policy.min_len,
                    policy.min_support,
                    Reverse(e.losing_lemmas),
                    policy.edge,
                )
            })
            .map(|(&policy, e)| (e.gain(), policy));
        if let Some((gain, policy)) = best
            && let Some(model) = learned.get_mut(part)
        {
            let full_preds = bare_predictions(&model.grammar, &model.cells, part_rows);
            let fitted =
                EdgeStats::build(orthography, policy.edge, part_rows, &full_preds).extract(policy);
            if !fitted.cells.is_empty() {
                println!(
                    "  {part}: analogy CV accepted ({:?} len>={}, sup>={}, +{gain} rows, {} cells)",
                    policy.edge,
                    policy.min_len,
                    policy.min_support,
                    fitted.cells.len()
                );
                model.analogy = Some(fitted);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sig23::bundle;

    fn mk_row(lemma: &str, cell: &str, form: &str) -> Row {
        Row {
            lemma: lemma.into(),
            bundle: bundle(cell).expect("valid bundle"),
            raw: cell.into(),
            form: form.into(),
        }
    }

    #[test]
    fn anchored_residual_transfers_subregular_class_and_blocks_mixed_unanchored_and_duplicates() {
        let orth = flexion::Orthography::default();
        let b = bundle("V;PTCP").expect("bundle");
        let rows_owned = [
            // Sub-regular `-aitre` class misbuilt by the generalizing grammar.
            mk_row("paraitre", "V;PTCP", "en paraissant"),
            mk_row("repaitre", "V;PTCP", "en repaissant"),
            // Regular `-er` verbs already handled by the generalizing grammar.
            mk_row("parler", "V;PTCP", "en parlant"),
            mk_row("chanter", "V;PTCP", "en chantant"),
            // Mixed `-are` ending: one regular, one irregular -> must not override.
            mk_row("fotografare", "V;PTCP", "fotografando"),
            mk_row("prefare", "V;PTCP", "prefacendo"),
        ];
        let rows: Vec<&Row> = rows_owned.iter().collect();
        let preds = [
            Some("en paraitsant".into()),
            Some("en repaitsant".into()),
            Some("en parlant".into()),
            Some("en chantant".into()),
            Some("fotografando".into()),
            Some("prefando".into()),
        ];
        let stats = EdgeStats::build(orth, Edge::Suffix, &rows, &preds);
        let analogy = stats.extract(Policy {
            edge: Edge::Suffix,
            min_len: 3,
            min_support: 1,
        });
        // Unseen `-aitre` verb inherits the anchored residual edit.
        assert_eq!(
            analogy.predict(&b, "recomparaitre").as_deref(),
            Some("en recomparaissant")
        );
        // Regular `-er` and mixed `-fare` classes do not trigger.
        assert_eq!(analogy.predict(&b, "marcher"), None);
        assert_eq!(analogy.predict(&b, "perfare"), None);

        // Unanchored boundary: `kab -> kxy` has `pref_del = 0, suf_del = 2`
        // (equal to `"ab".len()`), so `"ab"` must not fire on `"zab"`.
        let unanchored_rows = [mk_row("kab", "V;PTCP", "kxy")];
        let unanchored_refs: Vec<&Row> = unanchored_rows.iter().collect();
        let unanchored =
            EdgeStats::build(orth, Edge::Suffix, &unanchored_refs, &[Some("kab".into())]).extract(
                Policy {
                    edge: Edge::Suffix,
                    min_len: 2,
                    min_support: 1,
                },
            );
        assert_eq!(unanchored.predict(&b, "zab"), None);

        // Duplicate identical rows must not inflate `min_support = 2`.
        let dup_rows = [
            mk_row("paraitre", "V;PTCP", "en paraissant"),
            mk_row("paraitre", "V;PTCP", "en paraissant"),
        ];
        let dup_refs: Vec<&Row> = dup_rows.iter().collect();
        let dup = EdgeStats::build(
            orth,
            Edge::Suffix,
            &dup_refs,
            &[Some("en paraitsant".into()), Some("en paraitsant".into())],
        )
        .extract(Policy {
            edge: Edge::Suffix,
            min_len: 3,
            min_support: 2,
        });
        assert_eq!(dup.predict(&b, "recomparaitre"), None);
    }

    #[test]
    fn prefix_orientation_preserves_combining_marks_in_forward_nfc_order() {
        let orth = flexion::Orthography::default();
        let b = bundle("V;PST").expect("bundle");
        // Prefix-local edit: `ka-` -> `ta-` (`a` anchored) and `k-` -> `t-` on
        // valid NFC stems with combining acute accents followed by composable vowels.
        let pref_rows = [
            mk_row("katalo", "V;PST", "tatalo"),
            mk_row("k\u{0105}\u{0301}i", "V;PST", "t\u{0105}\u{0301}i"),
        ];
        let pref_refs: Vec<&Row> = pref_rows.iter().collect();
        let analogy = EdgeStats::build(
            orth,
            Edge::Prefix,
            &pref_refs,
            &[Some("katalo".into()), Some("k\u{0105}\u{0301}i".into())],
        )
        .extract(Policy {
            edge: Edge::Prefix,
            min_len: 2,
            min_support: 1,
        });
        assert_eq!(analogy.predict(&b, "kapu").as_deref(), Some("tapu"));
        // Must NOT compose `\u{0301}` onto `e` (`taqé`) or `i` (`tąí`).
        assert_eq!(
            analogy.predict(&b, "kaq\u{0301}e").as_deref(),
            Some("taq\u{0301}e")
        );
        assert_eq!(
            analogy.predict(&b, "k\u{0105}\u{0301}i").as_deref(),
            Some("t\u{0105}\u{0301}i")
        );
    }

    #[test]
    fn orthography_equivalent_spellings_share_fold_and_count_as_one_lemma() {
        let mut spelling = flexion_configs::by_name("russian")
            .expect("russian config")
            .spelling
            .clone();
        spelling.case = None;
        let script = script::Script::with_inferred_vowels(&spelling, "");
        let orth = script.orthography();

        // Plain and stress-marked spellings map to the same canonical lookup key
        // and land in the same ordinary (`div = 1`) and nested (`div = 5`) CV folds.
        let plain = "работать";
        let stressed = "рабо\u{0301}тать";
        assert_eq!(lemma_key(orth, plain), lemma_key(orth, stressed));
        assert_eq!(fold_of(orth, plain, 1), fold_of(orth, stressed, 1));
        assert_eq!(fold_of(orth, plain, 5), fold_of(orth, stressed, 5));

        // Both spellings winning in a fold must count as a single winning lexeme.
        let b = bundle("V;PRS(1,SG)").expect("bundle");
        let train_rows = [mk_row("читать", "V;PRS(1,SG)", "читаю")];
        let train_refs: Vec<&Row> = train_rows.iter().collect();
        let analogy = EdgeStats::build(orth, Edge::Suffix, &train_refs, &[Some("читатить".into())])
            .extract(Policy {
                edge: Edge::Suffix,
                min_len: 3,
                min_support: 1,
            });
        assert_eq!(analogy.predict(&b, plain).as_deref(), Some("работаю"));
        assert_eq!(
            analogy.predict(&b, stressed).as_deref(),
            Some("рабо\u{0301}таю")
        );

        let held_owned = [
            mk_row(plain, "V;PRS(1,SG)", "работаю"),
            mk_row(stressed, "V;PRS(1,SG)", "рабо\u{0301}таю"),
        ];
        let held_refs: Vec<&Row> = held_owned.iter().collect();
        let base_ans = [Some("работить".into()), Some("рабо\u{0301}тить".into())];
        let base_ok = [false, false];
        let (after, wins, losses) = tally_fold(orth, &analogy, &base_ans, &base_ok, &held_refs);
        assert_eq!(after, 2);
        assert_eq!(wins, 1);
        assert_eq!(losses, 0);

        // Two spellings of one lexeme with matching surface edits (`работать -> работаю`
        // and `рабо́тать -> рабо́таю`) must count as 1 lexeme and NOT satisfy `min_support = 2`.
        let dup_preds = [Some("работить".into()), Some("рабо\u{0301}тить".into())];
        let dup_sup2 =
            EdgeStats::build(orth, Edge::Suffix, &held_refs, &dup_preds).extract(Policy {
                edge: Edge::Suffix,
                min_len: 3,
                min_support: 2,
            });
        assert_eq!(dup_sup2.predict(&b, "почитать"), None);
        assert_eq!(dup_sup2.predict(&b, "заработать"), None);

        // Conflicting edits across two spellings sharing one gold (`работать -> работаю`
        // vs `рабо́тать -> работаю`) must reject shared slice `"тать"` regardless of row
        // order, even at `min_support = 1` (and never mispredict `"рабо́тать"`).
        for pair in [
            [
                mk_row(plain, "V;PRS(1,SG)", "работаю"),
                mk_row(stressed, "V;PRS(1,SG)", "работаю"),
            ],
            [
                mk_row(stressed, "V;PRS(1,SG)", "работаю"),
                mk_row(plain, "V;PRS(1,SG)", "работаю"),
            ],
        ] {
            let refs: Vec<&Row> = pair.iter().collect();
            let conflict = EdgeStats::build(
                orth,
                Edge::Suffix,
                &refs,
                &[Some("работить".into()), Some("работить".into())],
            )
            .extract(Policy {
                edge: Edge::Suffix,
                min_len: 3,
                min_support: 1,
            });
            assert_eq!(conflict.predict(&b, "почитать"), None);
            // `stressed` reproduces its own recorded gold (never `рабо́таю`) in both orders.
            assert_eq!(conflict.predict(&b, stressed).as_deref(), Some("работаю"));
        }

        // Mixed bare-right / bare-wrong across two spellings must also reject shared
        // slice `"тать"` regardless of row order.
        for (pair, preds) in [
            (
                [
                    mk_row(plain, "V;PRS(1,SG)", "работаю"),
                    mk_row(stressed, "V;PRS(1,SG)", "рабо\u{0301}таю"),
                ],
                [Some("работить".into()), Some("рабо\u{0301}таю".into())],
            ),
            (
                [
                    mk_row(stressed, "V;PRS(1,SG)", "рабо\u{0301}таю"),
                    mk_row(plain, "V;PRS(1,SG)", "работаю"),
                ],
                [Some("рабо\u{0301}таю".into()), Some("работить".into())],
            ),
        ] {
            let refs: Vec<&Row> = pair.iter().collect();
            let mixed = EdgeStats::build(orth, Edge::Suffix, &refs, &preds).extract(Policy {
                edge: Edge::Suffix,
                min_len: 3,
                min_support: 1,
            });
            assert_eq!(mixed.predict(&b, "почитать"), None);
        }
    }

    #[test]
    fn evidence_gate_requires_five_folds_relative_margin_and_two_to_one_lemma_precision() {
        let clean = Evidence {
            folds: vec![
                (90, 92, 100),
                (90, 91, 100),
                (90, 90, 100),
                (90, 91, 100),
                (90, 90, 100),
            ],
            winning_lemmas: 4,
            losing_lemmas: 2,
        };
        assert!(clean.passes());

        // Single winning lemma must not pass even with >=3 rows and >=0.5 pp.
        let single_lemma = Evidence {
            folds: vec![
                (90, 93, 100),
                (90, 90, 100),
                (90, 90, 100),
                (90, 90, 100),
                (90, 90, 100),
            ],
            winning_lemmas: 1,
            losing_lemmas: 0,
        };
        assert!(!single_lemma.passes());

        // Below 0.5 pp relative floor (+5 over 2000 rows = 0.25 pp) must not pass.
        let tiny_relative = Evidence {
            folds: vec![(350, 351, 400); 5],
            winning_lemmas: 5,
            losing_lemmas: 0,
        };
        assert!(!tiny_relative.passes());

        // 1.5x lemma precision (68 vs 45) must be rejected.
        let noisy = Evidence {
            folds: vec![(100, 105, 200); 5],
            winning_lemmas: 68,
            losing_lemmas: 45,
        };
        assert!(!noisy.passes());

        // Any losing fold vetoes promotion.
        let losing_fold = Evidence {
            folds: vec![
                (100, 110, 200),
                (100, 110, 200),
                (100, 110, 200),
                (100, 110, 200),
                (100, 99, 200),
            ],
            winning_lemmas: 20,
            losing_lemmas: 1,
        };
        assert!(!losing_fold.passes());
    }

    #[test]
    fn generalizing_clears_memorization_so_irregular_exemplar_becomes_residual() {
        let orth = flexion::Orthography::default();
        let mut owned = Vec::new();
        for stem in [
            "mand", "sand", "tand", "vand", "band", "hand", "kand", "rand",
        ] {
            owned.push(mk_row(stem, "N;NOM(SG)", stem));
            owned.push(mk_row(stem, "N;NOM(PL)", &format!("{stem}en")));
        }
        // Single irregular exemplar pruned into `irregular`/`exceptions`.
        owned.push(mk_row("gast", "N;NOM(SG)", "gast"));
        owned.push(mk_row("gast", "N;NOM(PL)", "gäste"));
        let refs: Vec<&Row> = owned.iter().collect();
        let (cells, out) = learn_flat(orth, "N", &refs, false).expect("learn flat");
        let bare = generalizing(&out.grammar);
        assert!(bare.irregular.is_empty());
        assert!(bare.paradigm.exceptions.is_empty());
        assert!(bare.spellings.is_empty());
        assert!(
            bare.relations
                .iter()
                .all(|r| r.change.as_ref().is_none_or(|c| c.exceptions.is_empty()))
        );
        // Without clearing memorization, `gast` is reproduced verbatim.
        let full_pl = out
            .grammar
            .table(
                "gast",
                &flexion::Known {
                    full: true,
                    ..Default::default()
                },
            )
            .get(*cells.get("N;NOM(PL)").expect("cell"))
            .and_then(|c| c.first())
            .map(|c| c.form.clone());
        assert_eq!(full_pl.as_deref(), Some("gäste"));
        // With `generalizing`, the bare grammar no longer reproduces the memorized irregular form.
        let preds = bare_predictions(&out.grammar, &cells, &refs);
        let pl_idx = refs
            .iter()
            .position(|r| r.lemma == "gast" && r.raw == "N;NOM(PL)")
            .expect("gast pl");
        assert_ne!(preds[pl_idx].as_deref(), Some("gäste"));
    }

    #[test]
    fn cache_partition_matches_detects_orthography_key_divergence() {
        let rus = flexion_configs::by_name("russian").expect("russian");
        let mut spelling = rus.spelling.clone();
        spelling.case = None;
        let sc = script::Script::new(&spelling);
        let orth = sc.orthography();
        let plain = [mk_row("вода", "N;NOM(SG)", "вода")];
        let plain_refs: Vec<&Row> = plain.iter().collect();
        assert!(cache_partition_matches(orth, &plain_refs));
        let stressed = [mk_row("вода\u{0301}", "N;NOM(SG)", "вода\u{0301}")];
        let stressed_refs: Vec<&Row> = stressed.iter().collect();
        assert!(!cache_partition_matches(orth, &stressed_refs));
    }

    #[test]
    fn incumbent_fold_scores_against_heads_and_densified_grammars_without_mutating_cache() {
        let orth = flexion::Orthography::default();
        let mut owned = Vec::new();
        for stem in [
            "mand", "sand", "tand", "vand", "band", "hand", "kand", "rand",
        ] {
            owned.push(mk_row(stem, "N;NOM(SG)", stem));
            owned.push(mk_row(stem, "N;NOM(PL)", &format!("{stem}en")));
            owned.push(mk_row(stem, "N;GEN(SG)", &format!("{stem}es")));
        }
        owned.push(mk_row("land", "N;NOM(SG)", "land"));
        owned.push(mk_row("land", "N;NOM(PL)", "lond"));
        owned.push(mk_row("sommerland", "N;NOM(SG)", "sommerland"));
        owned.push(mk_row("sommerland", "N;NOM(PL)", "sommerlond"));
        let held_owned = [mk_row("vinterland", "N;NOM(PL)", "vinterlond")];
        let fit: Vec<&Row> = owned.iter().collect();
        let held: Vec<&Row> = held_owned.iter().collect();
        let (cells, out) = learn_flat(orth, "N", &fit, false).expect("learn flat");
        let before_heads = out.grammar.heads.clone();

        let policy = Policy {
            edge: Edge::Suffix,
            min_len: 3,
            min_support: 1,
        };
        // Plain flat baseline misses `vinterland` (0/1), whereas the head-extended
        // incumbent (`Policy::Listed`) already builds `vinterlond` (1/1) without
        // mutating `out.grammar.heads`.
        let mut active_f = BTreeSet::from([policy]);
        let mut ev_f = BTreeMap::new();
        score_incumbent_fold(
            orth,
            None,
            "N",
            &cells,
            &out.grammar,
            &[],
            &fit,
            &held,
            1,
            Incumbent::Flat,
            &mut active_f,
            &mut ev_f,
        )
        .expect("flat incumbent fold");
        assert_eq!(ev_f.get(&policy).expect("ev_f").folds[0].0, 0);

        let mut active_h = BTreeSet::from([policy]);
        let mut ev_h = BTreeMap::new();
        score_incumbent_fold(
            orth,
            None,
            "N",
            &cells,
            &out.grammar,
            &fit,
            &fit,
            &held,
            1,
            Incumbent::Heads(heads::Policy::Listed),
            &mut active_h,
            &mut ev_h,
        )
        .expect("heads incumbent fold");
        assert_eq!(out.grammar.heads, before_heads);
        assert_eq!(ev_h.get(&policy).expect("ev_h").folds, vec![(1, 1, 1)]);

        // Discriminating densify fixture for both `InSample` and `CrossFit`:
        // `d_fit` has 14 complete `+en/+es` nouns plus 2 partial nouns missing
        // `NOM(PL)`, while `stale_flat` shares `NOM(SG)`/`GEN(SG)=+es` but
        // predicts `+ar` for `NOM(PL)`. Under `Incumbent::Flat`, `stale_flat`
        // scores 0/1 on held `xand -> xanden`; under both `InSample` and
        // `CrossFit`, `score_incumbent_fold` runs `densify::relearn` (imputing
        // the partial nouns and refitting on `d_fit + extra`) and scores 1/1.
        let mut d_owned = Vec::new();
        let mut stale_owned = Vec::new();
        for (idx, stem) in [
            "band", "cand", "dand", "fand", "gand", "hand", "jand", "kand", "land", "mand", "nand",
            "pand", "rand", "sand", "tand", "vand",
        ]
        .into_iter()
        .enumerate()
        {
            d_owned.push(mk_row(stem, "N;NOM(SG)", stem));
            d_owned.push(mk_row(stem, "N;GEN(SG)", &format!("{stem}es")));
            if idx < 14 {
                d_owned.push(mk_row(stem, "N;NOM(PL)", &format!("{stem}en")));
            }
            stale_owned.push(mk_row(stem, "N;NOM(SG)", stem));
            stale_owned.push(mk_row(stem, "N;GEN(SG)", &format!("{stem}es")));
            stale_owned.push(mk_row(stem, "N;NOM(PL)", &format!("{stem}ar")));
        }
        let d_held_owned = [mk_row("xand", "N;NOM(PL)", "xanden")];
        let d_fit: Vec<&Row> = d_owned.iter().collect();
        let stale_fit: Vec<&Row> = stale_owned.iter().collect();
        let d_held: Vec<&Row> = d_held_owned.iter().collect();
        let (f_cells, f_out) = learn_flat(orth, "N", &stale_fit, false).expect("stale flat");
        let flat_base = predict_flat_rows(&f_out.grammar, &f_cells, &d_held)
            .iter()
            .zip(&d_held)
            .filter(|(a, r)| right(a.as_deref(), &r.form))
            .count();
        assert_eq!(flat_base, 0);
        for imp in [densify::Imputer::InSample, densify::Imputer::CrossFit] {
            let (d_cells, d_grammar, _) =
                densify::relearn(orth, None, "N", &d_fit, &f_cells, &f_out.grammar, imp, 1)
                    .expect("direct relearn");
            let dense_base = predict_flat_rows(&d_grammar, &d_cells, &d_held)
                .iter()
                .zip(&d_held)
                .filter(|(a, r)| right(a.as_deref(), &r.form))
                .count();
            assert_ne!(
                flat_base, dense_base,
                "fixture must discriminate flat ({flat_base}) from {imp:?} densified ({dense_base})"
            );
            let mut active_d = BTreeSet::from([policy]);
            let mut ev_d = BTreeMap::new();
            score_incumbent_fold(
                orth,
                None,
                "N",
                &f_cells,
                &f_out.grammar,
                &[],
                &d_fit,
                &d_held,
                1,
                Incumbent::Densified(imp),
                &mut active_d,
                &mut ev_d,
            )
            .expect("densify incumbent fold");
            let recorded = &ev_d.get(&policy).expect("ev_d").folds;
            assert_eq!(recorded.len(), 1);
            assert_eq!(recorded[0].0, dense_base);
        }
    }
}
