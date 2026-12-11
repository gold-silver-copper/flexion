//! Residual edge analogy: generalizes sub-regular inflectional classes that
//! the induced grammar's generalizing rules misbuild (e.g. small classes pruned
//! into `irregular` or per-word exception tables on sparse datasets).
//!
//! On training rows, the grammar is evaluated with its per-word memorization
//! tables cleared (`irregular`, `paradigm.exceptions`, relation/feature/compound/
//! accent `exceptions`, `prefixes.listed`, and `spellings`) so training lemmas
//! are judged by rules rather than lexical lookups; candidate rules are then
//! validated out-of-sample against the fold-fitted incumbent (plain flat,
//! head-extended, or densified, by the head policy and imputer the earlier
//! stages pick inside the fold's fit rows: see [`fold_incumbent`]). For each cell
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
    Bundle, CvEvidence, FlatModel, FlatOrigin, FoldFlatCache, Mode, Overlay, PartModel, Row,
    codec::Codec, densify, edges::Edge, heads, lemma_key, nfc, partition_fold, predict_flat_rows,
    right, script,
};
use flexion_learn::factor::Edit;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

const MAX_LEN: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Policy {
    edge: Edge,
    min_len: usize,
    min_support: usize,
}

fn policies() -> Vec<Policy> {
    [Edge::Suffix, Edge::Prefix]
        .into_iter()
        .flat_map(|edge| {
            (2..=5)
                .map(move |min_len| Policy {
                    edge,
                    min_len,
                    min_support: 1,
                })
                .chain((2..=4).map(move |min_len| Policy {
                    edge,
                    min_len,
                    min_support: 2,
                }))
        })
        .collect()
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

fn bare_predictions(flat: &FlatModel<'_>, rows: &[&Row]) -> Vec<Option<String>> {
    predict_flat_rows(&flat.grammar.without_exceptions(), &flat.cells, rows)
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
            if r.unencodable {
                continue;
            }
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
        ResidualAnalogy { policy, cells }
    }
}

#[derive(Clone)]
pub(super) struct ResidualAnalogy {
    policy: Policy,
    /// Per canonical cell: oriented edge slice -> unanimous anchored residual edit.
    cells: BTreeMap<String, BTreeMap<String, Edit>>,
}

impl ResidualAnalogy {
    pub(super) fn predict(&self, bundle: &Bundle, lemma: &str) -> Option<String> {
        let rules = self.cells.get(&bundle.canonical)?;
        let oriented = self.policy.edge.orient(lemma);
        for slice in edge_slices(&oriented, self.policy.min_len) {
            if let Some(edit) = rules.get(slice) {
                return apply_forward(self.policy.edge, edit, lemma).filter(|s| !s.is_empty());
            }
        }
        None
    }

    pub(super) fn summary(&self) -> String {
        format!(
            "{:?}(len>={},cells={})",
            self.policy.edge,
            self.policy.min_len,
            self.cells.len()
        )
    }
}

fn score_fold(
    orth: flexion::Orthography<'_>,
    flat: &FlatModel<'_>,
    fit: &[&Row],
    held: &[&Row],
    active: &mut BTreeSet<Policy>,
    ev: &mut BTreeMap<Policy, CvEvidence>,
) {
    let base_ans = predict_flat_rows(&flat.grammar, &flat.cells, held);
    let base_ok: Vec<bool> = base_ans
        .iter()
        .zip(held)
        .map(|(a, r)| super::row_right(a.as_deref(), r))
        .collect();
    let base_count = base_ok.iter().filter(|&&x| x).count();
    let fit_preds = bare_predictions(flat, fit);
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
        let kept =
            ev.entry(policy)
                .or_default()
                .record_fold(orth, &base_ok, base_count, held, |i, r| {
                    analogy
                        .predict(&r.bundle, &r.lemma)
                        .or_else(|| base_ans.get(i).and_then(Option::clone))
                });
        if !kept {
            active.remove(&policy);
        }
    }
}

/// `part`'s incumbent on outer fold `fold` of `flat_cache`, its recipe chosen
/// from the fold's fit rows alone, as the transducer gate learns its
/// incumbents: the fold's flat grammar, then the head policy and the densify
/// imputer that [`heads::select`] and [`densify::select`] pick by their own CV
/// inside those rows (the fold's cache in `inner`, from [`super::FoldFits`]).
/// The recipe chosen on the full data, whose evidence includes this fold's
/// held rows, is never replayed here. `None` where the fold has no flat
/// grammar or no cache.
fn fold_incumbent<'c, 'r>(
    infer: Option<&script::Spelling>,
    codec: Codec,
    part: &'r str,
    flat_cache: &mut FoldFlatCache<'c, '_, 'r>,
    inner: &mut [FoldFlatCache<'_, '_, 'r>],
    fold: u64,
) -> Result<Option<FlatModel<'c>>, String> {
    let Some(inner) = usize::try_from(fold).ok().and_then(|i| inner.get_mut(i)) else {
        return Ok(None);
    };
    let orth = flat_cache.orth(fold);
    let Some(flat) = flat_cache.get(fold, part)? else {
        return Ok(None);
    };
    let mut learned =
        BTreeMap::from([(part, PartModel::from_flat(flat.clone(), FlatOrigin::Plain))]);
    let mut log = Vec::new();
    heads::select(orth, inner.rows, inner, &mut learned, &mut log)?;
    densify::select(orth, infer, codec, inner, &mut learned, &mut log)?;
    Ok(learned.remove(part).map(|m| m.flat))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn select<'r, 's>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    codec: Codec,
    flat_cache: &mut FoldFlatCache<'_, '_, 'r>,
    inner: &mut [FoldFlatCache<'_, '_, 'r>],
    learned: &mut BTreeMap<&'r str, PartModel<'s>>,
    only: Option<&[&str]>,
    log: &mut Vec<String>,
) -> Result<(), String> {
    let div = flat_cache.div();
    let all_policies = policies();
    let parts = flat_cache.parts;
    for (&part, part_rows) in parts {
        if only.is_some_and(|o| !o.contains(&part)) {
            continue;
        }
        let Some(PartModel {
            mode:
                Mode::Flat {
                    origin,
                    overlay: None,
                    ..
                },
            ..
        }) = learned.get(part)
        else {
            continue;
        };
        let origin = *origin;
        if matches!(origin, FlatOrigin::CopySeeded) || part_rows.len() < 200 {
            continue;
        }
        let mut ev: BTreeMap<Policy, CvEvidence> = BTreeMap::new();
        let mut active: BTreeSet<Policy> = all_policies.iter().copied().collect();
        for fold in 0..5u64 {
            if active.is_empty() {
                break;
            }
            let (held, fit) = partition_fold(orthography, part_rows, fold, div);
            if held.len() < 20 || fit.len() < 100 {
                break;
            }
            let Some(incumbent) = fold_incumbent(infer, codec, part, flat_cache, inner, fold)?
            else {
                break;
            };
            // `fit` contains strictly observed rows (never imputed rows), so
            // `EdgeStats` only collects edits and support from attested lemmas.
            score_fold(
                flat_cache.orth(fold),
                &incumbent,
                &fit,
                &held,
                &mut active,
                &mut ev,
            );
        }
        for (policy, e) in &ev {
            if e.folds.len() == 5 {
                log.push(format!(
                    "  {part}: analogy CV ({:?} len>={}, sup>={}) gain={:+} winL={} loseL={} {:?}",
                    policy.edge,
                    policy.min_len,
                    policy.min_support,
                    e.gain(),
                    e.winning_lemmas,
                    e.losing_lemmas,
                    e.folds
                ));
            }
        }
        // Rank passing policies by (gain, min_len, min_support, -losing_lemmas,
        // suffix-preferred) so ties always favor the more conservative policy.
        let best = ev
            .iter()
            .filter(|(_, e)| e.passes(1, 2))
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
            && let Mode::Flat { overlay, .. } = &mut model.mode
        {
            let full_preds = bare_predictions(&model.flat, part_rows);
            let fitted =
                EdgeStats::build(orthography, policy.edge, part_rows, &full_preds).extract(policy);
            if !fitted.cells.is_empty() {
                log.push(format!(
                    "  {part}: analogy CV accepted ({:?} len>={}, sup>={}, +{gain} rows, {} cells)",
                    policy.edge,
                    policy.min_len,
                    policy.min_support,
                    fitted.cells.len()
                ));
                *overlay = Some(Overlay::Analogy(fitted));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{FoldOrthographies, fold_of, learn_flat, with_caches};
    use super::*;
    use crate::sig23::bundle;

    fn mk_row(lemma: &str, cell: &str, form: &str) -> Row {
        Row {
            lemma: lemma.into(),
            bundle: bundle(cell).expect("valid bundle"),
            raw: cell.into(),
            form: form.into(),
            unencodable: false,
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
        let mut ev = CvEvidence::default();
        assert!(ev.record_fold(orth, &base_ok, 0, &held_refs, |i, r| {
            analogy
                .predict(&r.bundle, &r.lemma)
                .or_else(|| base_ans.get(i).and_then(Option::clone))
        }));
        assert_eq!(ev.folds, vec![(0, 2, 2)]);
        assert_eq!(ev.winning_lemmas, 1);
        assert_eq!(ev.losing_lemmas, 0);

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
        let clean = CvEvidence {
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
        assert!(clean.passes(1, 2));

        // Single winning lemma must not pass even with >=3 rows and >=0.5 pp.
        let single_lemma = CvEvidence {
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
        assert!(!single_lemma.passes(1, 2));

        // Below 0.5 pp relative floor (+5 over 2000 rows = 0.25 pp) must not pass.
        let tiny_relative = CvEvidence {
            folds: vec![(350, 351, 400); 5],
            winning_lemmas: 5,
            losing_lemmas: 0,
        };
        assert!(!tiny_relative.passes(1, 2));

        // 1.5x lemma precision (68 vs 45) must be rejected.
        let noisy = CvEvidence {
            folds: vec![(100, 105, 200); 5],
            winning_lemmas: 68,
            losing_lemmas: 45,
        };
        assert!(!noisy.passes(1, 2));

        // Any losing fold vetoes promotion.
        let losing_fold = CvEvidence {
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
        assert!(!losing_fold.passes(1, 2));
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
        let flat = learn_flat(orth, "N", &refs).expect("learn flat");
        // Without clearing memorization, `gast` is reproduced verbatim.
        let full_pl = flat
            .grammar
            .table(
                "gast",
                &flexion::Known {
                    full: true,
                    ..Default::default()
                },
            )
            .get(*flat.cells.get("N;NOM(PL)").expect("cell"))
            .and_then(|c| c.first())
            .map(|c| c.form.clone());
        assert_eq!(full_pl.as_deref(), Some("gäste"));
        // With `without_exceptions`, the bare grammar no longer reproduces the memorized irregular form.
        let preds = bare_predictions(&flat, &refs);
        let pl_idx = refs
            .iter()
            .position(|r| r.lemma == "gast" && r.raw == "N;NOM(PL)")
            .expect("gast pl");
        assert_ne!(preds[pl_idx].as_deref(), Some("gäste"));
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
        let flat = learn_flat(orth, "N", &fit).expect("learn flat");
        let before_heads = flat.grammar.heads.clone();

        let policy = Policy {
            edge: Edge::Suffix,
            min_len: 3,
            min_support: 1,
        };
        // Plain flat baseline misses `vinterland` (0/1), whereas the head-extended
        // incumbent (`Policy::Listed`) already builds `vinterlond` (1/1) without
        // mutating `flat.grammar.heads`.
        let mut active_f = BTreeSet::from([policy]);
        let mut ev_f = BTreeMap::new();
        score_fold(orth, &flat, &fit, &held, &mut active_f, &mut ev_f);
        assert_eq!(ev_f.get(&policy).expect("ev_f").folds[0].0, 0);

        let mut active_h = BTreeSet::from([policy]);
        let mut ev_h = BTreeMap::new();
        let mut eff_h = flat.clone();
        heads::apply_for_rows(orth, &fit, heads::Policy::Listed, &mut eff_h.grammar);
        score_fold(orth, &eff_h, &fit, &held, &mut active_h, &mut ev_h);
        assert_eq!(flat.grammar.heads, before_heads);
        assert_eq!(ev_h.get(&policy).expect("ev_h").folds, vec![(1, 1, 1)]);

        // Discriminating densify fixture for both `InSample` and `CrossFit`:
        // `d_fit` has 14 complete `+en/+es` nouns plus 2 partial nouns missing
        // `NOM(PL)`, while `stale_flat` shares `NOM(SG)`/`GEN(SG)=+es` but
        // predicts `+ar` for `NOM(PL)`. Under `FlatOrigin::Plain`, `stale_flat`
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
        let f_flat = learn_flat(orth, "N", &stale_fit).expect("stale flat");
        let flat_base = predict_flat_rows(&f_flat.grammar, &f_flat.cells, &d_held)
            .iter()
            .zip(&d_held)
            .filter(|(a, r)| super::super::row_right(a.as_deref(), r))
            .count();
        assert_eq!(flat_base, 0);
        for imp in [densify::Imputer::InSample, densify::Imputer::CrossFit] {
            let d_flat =
                densify::relearn(orth, None, Codec::Identity, "N", &d_fit, &f_flat, imp, 1)
                    .expect("direct relearn")
                    .expect("the partial nouns are filled");
            let dense_base = predict_flat_rows(&d_flat.grammar, &d_flat.cells, &d_held)
                .iter()
                .zip(&d_held)
                .filter(|(a, r)| super::super::row_right(a.as_deref(), r))
                .count();
            assert_ne!(
                flat_base, dense_base,
                "fixture must discriminate flat ({flat_base}) from {imp:?} densified ({dense_base})"
            );
            let mut active_d = BTreeSet::from([policy]);
            let mut ev_d = BTreeMap::new();
            score_fold(orth, &d_flat, &d_fit, &d_held, &mut active_d, &mut ev_d);
            let recorded = &ev_d.get(&policy).expect("ev_d").folds;
            assert_eq!(recorded.len(), 1);
            assert_eq!(recorded[0].0, dense_base);
        }
    }

    #[test]
    fn a_folds_incumbent_is_chosen_from_its_fit_rows_alone() -> Result<(), String> {
        let orth = flexion::Orthography::default();
        let fold = |w: &str| fold_of(orth, w, 1);
        // Regular `-en` plurals, the irregular `land -> lond`, and compounds
        // of it, which only the head policy builds.
        let mut x = Vec::new();
        for c in "bdfgkmnprstvz".chars() {
            for v in "aeiou".chars() {
                let stem = format!("{c}{v}nd");
                x.push(mk_row(&stem, "N;NOM(SG)", &stem));
                x.push(mk_row(&stem, "N;NOM(PL)", &format!("{stem}en")));
            }
        }
        // Short `-land` words are regular, so no suffix rule builds `-lond`.
        for c in "bdfghkmpstvz".chars() {
            let stem = format!("{c}land");
            x.push(mk_row(&stem, "N;NOM(SG)", &stem));
            x.push(mk_row(&stem, "N;NOM(PL)", &format!("{stem}en")));
        }
        x.push(mk_row("land", "N;NOM(SG)", "land"));
        x.push(mk_row("land", "N;NOM(PL)", "lond"));
        let firsts = [
            "sommer", "herbst", "morgen", "abend", "heimat", "mittel", "neben", "insel",
        ];
        let compounds: Vec<String> = firsts.iter().map(|f| format!("{f}land")).collect();
        for c in &compounds {
            x.push(mk_row(c, "N;NOM(SG)", c));
            x.push(mk_row(c, "N;NOM(PL)", &c.replace("land", "lond")));
        }
        // A compound held apart from `land` at this divisor and the next.
        let apart = |w: &&String| {
            [1, 5]
                .iter()
                .all(|&d| fold_of(orth, w, d) != fold_of(orth, "land", d))
        };
        let c3 = compounds
            .iter()
            .find(apart)
            .ok_or("no compound apart from land")?;
        // The same rows but for one held row of `c3`'s fold, which now loses
        // with the head policy.
        let k = fold(c3);
        let mut changed = x
            .iter()
            .map(|r| mk_row(&r.lemma, &r.raw, &r.form))
            .collect::<Vec<_>>();
        for r in changed
            .iter_mut()
            .filter(|r| r.lemma == *c3 && r.raw == "N;NOM(PL)")
        {
            r.form = format!("{c3}en");
        }
        let full_origin = |rows: &[Row]| -> Result<FlatOrigin, String> {
            let refs: Vec<&Row> = rows.iter().collect();
            let parts = BTreeMap::from([("N", refs.clone())]);
            let orths = FoldOrthographies::new(orth, None, &refs, 1);
            let mut cache = FoldFlatCache::new(&orths, &refs, &parts, 1);
            let flat = learn_flat(orth, "N", &refs)?;
            let mut learned =
                BTreeMap::from([("N", PartModel::from_flat(flat, FlatOrigin::Plain))]);
            heads::select(orth, &refs, &mut cache, &mut learned, &mut Vec::new())?;
            match learned.get("N").map(|m| &m.mode) {
                Some(Mode::Flat { origin, .. }) => Ok(*origin),
                _ => Err("no flat N".into()),
            }
        };
        // On the full data, the changed held row flips the head policy.
        assert!(matches!(full_origin(&x)?, FlatOrigin::Heads(..)));
        assert_eq!(full_origin(&changed)?, FlatOrigin::Plain);
        let probes: Vec<&Row> = x.iter().filter(|r| fold(&r.lemma) == k).collect();
        assert_fold_local(&x, &changed, k, &probes)
    }

    #[test]
    fn a_folds_densify_choice_is_made_from_its_fit_rows_alone() -> Result<(), String> {
        let orth = flexion::Orthography::default();
        // `-er` nouns of two classes the lemma does not tell apart: 30 with
        // `-es` and `-en`, 5 with `-s` and a bare plural, and 100 with `-s`
        // and no plural, the gaps densify fills.
        let mut stems = Vec::new();
        for c1 in "bdfgklmnprstvwz".chars() {
            for v in "aeiou".chars() {
                for c2 in "lmnrst".chars() {
                    stems.push(format!("{c1}{v}{c2}ter"));
                }
            }
        }
        let mut x = Vec::new();
        for i in 0..135 {
            let l = stems.get(i * 13 % stems.len()).ok_or("no stem")?;
            let (genitive, plural) = match i {
                0..30 => (format!("{l}es"), Some(format!("{l}en"))),
                30..35 => (format!("{l}s"), Some(l.clone())),
                _ => (format!("{l}s"), None),
            };
            x.push(mk_row(l, "N;NOM(SG)", l));
            x.push(mk_row(l, "N;GEN(SG)", &genitive));
            if let Some(p) = plural {
                x.push(mk_row(l, "N;NOM(PL)", &p));
            }
        }
        // The same rows but for one held plural of `wunter`'s fold.
        let k = fold_of(orth, "wunter", 1);
        let mut changed = x
            .iter()
            .map(|r| mk_row(&r.lemma, &r.raw, &r.form))
            .collect::<Vec<_>>();
        let row = changed
            .iter_mut()
            .find(|r| r.lemma == "wunter" && r.raw == "N;NOM(PL)")
            .ok_or("no plural of wunter")?;
        row.form = "wunteren".into();
        let full_origin = |rows: &[Row]| -> Result<FlatOrigin, String> {
            let refs: Vec<&Row> = rows.iter().collect();
            let parts = BTreeMap::from([("N", refs.clone())]);
            let orths = FoldOrthographies::new(orth, None, &refs, 1);
            let mut cache = FoldFlatCache::new(&orths, &refs, &parts, 1);
            let flat = learn_flat(orth, "N", &refs)?;
            let mut learned =
                BTreeMap::from([("N", PartModel::from_flat(flat, FlatOrigin::Plain))]);
            let log = &mut Vec::new();
            densify::select(orth, None, Codec::Identity, &mut cache, &mut learned, log)?;
            match learned.get("N").map(|m| &m.mode) {
                Some(Mode::Flat { origin, .. }) => Ok(*origin),
                _ => Err("no flat N".into()),
            }
        };
        // On the full data, the changed held row flips the densify choice.
        assert_eq!(full_origin(&x)?, FlatOrigin::Plain);
        assert_eq!(
            full_origin(&changed)?,
            FlatOrigin::Densified(densify::Imputer::CrossFit)
        );
        let probes: Vec<&Row> = x
            .iter()
            .filter(|r| fold_of(orth, &r.lemma, 1) == k)
            .collect();
        assert_fold_local(&x, &changed, k, &probes)
    }

    type Answers = Vec<Option<String>>;

    /// Fold `k`'s plain flat grammar's and its incumbent's answers to `probes`
    /// when trained on `rows`, through the lookup of fold `k`'s cache that
    /// [`select`] uses.
    fn fold_answers(rows: &[Row], k: u64, probes: &[&Row]) -> Result<(Answers, Answers), String> {
        let orth = flexion::Orthography::default();
        let refs: Vec<&Row> = rows.iter().collect();
        with_caches(orth, None, &refs, 1, |cache, inner| {
            let plain = cache.get(k, "N")?.ok_or("no fold flat")?;
            let plain = predict_flat_rows(&plain.grammar, &plain.cells, probes);
            let incumbent = fold_incumbent(None, Codec::Identity, "N", cache, inner, k)?
                .ok_or("no fold flat")?;
            let chosen = predict_flat_rows(&incumbent.grammar, &incumbent.cells, probes);
            Ok((plain, chosen))
        })
    }

    /// Fold `k`'s incumbent answers `probes` unlike the plain fold grammar (its
    /// recipe was chosen), and alike on `x` and `changed`, which differ only in
    /// held rows of fold `k` (it was chosen from the fold's fit rows alone).
    fn assert_fold_local(
        x: &[Row],
        changed: &[Row],
        k: u64,
        probes: &[&Row],
    ) -> Result<(), String> {
        let (plain, chosen) = fold_answers(x, k, probes)?;
        assert_eq!(chosen, fold_answers(changed, k, probes)?.1);
        assert_ne!(plain, chosen, "fold {k}'s recipe changes no probe");
        Ok(())
    }
}
