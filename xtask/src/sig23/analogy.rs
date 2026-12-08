//! Residual edge analogy: generalizes sub-regular inflectional classes that
//! the induced grammar's generalizing rules misbuild (e.g. small classes pruned
//! into `irregular` or `paradigm.exceptions` on sparse datasets).
//!
//! On training rows, the grammar is evaluated with its per-word memorization
//! tables cleared so every training lemma is scored by the same generalizing
//! rules an unseen lemma meets. For each cell and edge slice `s` (suffix, or
//! prefix via char reversal as in [`super::edges`]), if every training exemplar
//! matching `s` in that cell (a) fails under the generalizing grammar and
//! (b) shares one unanimous [`Edit`] anchored by at least one untouched
//! character inside `s` (`pref_del == 0 && suf_del < s.chars().count()`), the
//! edit is recorded and applied at the longest matching slice. Strictly gated
//! per part by 5-fold lemma-disjoint `.trn` CV with zero fold regressions and
//! at least 2:1 lemma-level precision (`winning_lemmas >= 2 * losing_lemmas`).
use super::{Bundle, Learned, Row, edges::Edge, learn_flat, right, script};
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

const POLICIES: [Policy; 14] = [
    Policy {
        edge: Edge::Suffix,
        min_len: 2,
        min_support: 1,
    },
    Policy {
        edge: Edge::Suffix,
        min_len: 3,
        min_support: 1,
    },
    Policy {
        edge: Edge::Suffix,
        min_len: 4,
        min_support: 1,
    },
    Policy {
        edge: Edge::Suffix,
        min_len: 5,
        min_support: 1,
    },
    Policy {
        edge: Edge::Suffix,
        min_len: 2,
        min_support: 2,
    },
    Policy {
        edge: Edge::Suffix,
        min_len: 3,
        min_support: 2,
    },
    Policy {
        edge: Edge::Suffix,
        min_len: 4,
        min_support: 2,
    },
    Policy {
        edge: Edge::Prefix,
        min_len: 2,
        min_support: 1,
    },
    Policy {
        edge: Edge::Prefix,
        min_len: 3,
        min_support: 1,
    },
    Policy {
        edge: Edge::Prefix,
        min_len: 4,
        min_support: 1,
    },
    Policy {
        edge: Edge::Prefix,
        min_len: 5,
        min_support: 1,
    },
    Policy {
        edge: Edge::Prefix,
        min_len: 2,
        min_support: 2,
    },
    Policy {
        edge: Edge::Prefix,
        min_len: 3,
        min_support: 2,
    },
    Policy {
        edge: Edge::Prefix,
        min_len: 4,
        min_support: 2,
    },
];

fn orient(edge: Edge, s: &str) -> Cow<'_, str> {
    match edge {
        Edge::Suffix => Cow::Borrowed(s),
        Edge::Prefix => Cow::Owned(s.chars().rev().collect()),
    }
}

/// Clone `grammar` with its per-word paradigm/form memorization tables
/// (`irregular` and `paradigm.exceptions`) cleared, exposing what its
/// generalizing inflection rules alone predict for training lemmas.
fn generalizing<'s>(g: &Grammar<'s>) -> Grammar<'s> {
    let mut bare = g.clone();
    bare.irregular = flexion::Irregular::default();
    bare.paradigm.exceptions = Cow::Borrowed(&[]);
    bare
}

fn bare_predictions(
    grammar: &Grammar<'_>,
    cells: &BTreeMap<String, usize>,
    rows: &[&Row],
) -> Vec<Option<String>> {
    let bare = generalizing(grammar);
    let known = flexion::Known {
        forms: &[],
        inherent: &[],
        full: true,
    };
    let mut tables: BTreeMap<&str, Vec<Option<String>>> = BTreeMap::new();
    rows.iter()
        .map(|r| {
            let &at = cells.get(&r.bundle.canonical)?;
            let table = tables.entry(r.lemma.as_str()).or_insert_with(|| {
                bare.table(&r.lemma, &known)
                    .into_iter()
                    .map(|c| c.first().map(|c| c.form.clone()))
                    .collect()
            });
            table.get(at).cloned().flatten()
        })
        .collect()
}

fn edge_slices(s: &str, min_len: usize) -> impl Iterator<Item = (usize, &str)> {
    let starts: Vec<usize> = s.char_indices().map(|(i, _)| i).collect();
    let n = starts.len();
    let max_k = MAX_LEN.min(n);
    (min_len..=max_k).rev().filter_map(move |k| {
        let start = *n.checked_sub(k).and_then(|i| starts.get(i))?;
        Some((k, s.get(start..)?))
    })
}

#[derive(Clone)]
pub(super) struct ResidualAnalogy {
    edge: Edge,
    min_len: usize,
    /// Per canonical cell: oriented edge slice -> unanimous anchored residual edit.
    cells: BTreeMap<String, BTreeMap<String, Edit>>,
}

impl ResidualAnalogy {
    fn learn_from_preds(rows: &[&Row], preds: &[Option<String>], policy: Policy) -> Self {
        // Per (cell, slice): (total, bare_wrong, edits).
        type Stats = (usize, usize, BTreeMap<Edit, usize>);
        let mut stats: BTreeMap<&str, BTreeMap<String, Stats>> = BTreeMap::new();
        for (r, pred) in rows.iter().zip(preds) {
            let wrong = !right(pred.as_deref(), &r.form);
            let lemma = orient(policy.edge, &r.lemma);
            let form = orient(policy.edge, &r.form);
            let edit = Edit::extract(&lemma, &form);
            let by_slice = stats.entry(r.bundle.canonical.as_str()).or_default();
            for (_, slice) in edge_slices(&lemma, policy.min_len) {
                let entry = by_slice.entry(slice.to_string()).or_default();
                entry.0 += 1;
                entry.1 += usize::from(wrong);
                *entry.2.entry(edit.clone()).or_default() += 1;
            }
        }

        let mut cells: BTreeMap<String, BTreeMap<String, Edit>> = BTreeMap::new();
        for (cell, by_slice) in stats {
            let mut rules = BTreeMap::new();
            for (slice, (total, wrong, edits)) in by_slice {
                if total < policy.min_support || wrong != total || edits.len() != 1 {
                    continue;
                }
                let Some((edit, _)) = edits.into_iter().next() else {
                    continue;
                };
                // Anchor invariant: at least one untouched character inside
                // `slice` must survive the edit (`suf_del < slice.chars().count()`),
                // preventing bare inflectional endings from overriding unrelated stems.
                if edit.pref_del == 0 && edit.suf_del < slice.chars().count() {
                    rules.insert(slice, edit);
                }
            }
            if !rules.is_empty() {
                cells.insert(cell.to_string(), rules);
            }
        }
        Self {
            edge: policy.edge,
            min_len: policy.min_len,
            cells,
        }
    }

    pub(super) fn predict(&self, bundle: &Bundle, lemma: &str) -> Option<String> {
        let rules = self.cells.get(&bundle.canonical)?;
        let oriented = orient(self.edge, lemma);
        for (_, slice) in edge_slices(&oriented, self.min_len) {
            if let Some(edit) = rules.get(slice) {
                let built = edit.apply(&oriented)?;
                let form = match self.edge {
                    Edge::Suffix => built,
                    Edge::Prefix => built.chars().rev().collect(),
                };
                if !form.is_empty() {
                    return Some(form);
                }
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
    folds: Vec<(usize, usize)>,
    winning_lemmas: usize,
    losing_lemmas: usize,
}

impl Evidence {
    fn gain(&self) -> i64 {
        self.folds
            .iter()
            .map(|&(b, a)| {
                i64::try_from(a)
                    .unwrap_or(i64::MAX)
                    .saturating_sub(i64::try_from(b).unwrap_or(i64::MAX))
            })
            .fold(0i64, i64::saturating_add)
    }

    fn passes(&self, expected: usize) -> bool {
        self.folds.len() == expected
            && self.folds.iter().all(|&(b, a)| a >= b)
            && self.gain() >= 3
            && self.winning_lemmas > 0
            && self.winning_lemmas >= self.losing_lemmas.saturating_mul(2)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn select<'s>(
    orthography: flexion::Orthography<'s>,
    infer: Option<&script::Spelling>,
    rows: &[&Row],
    parts: &BTreeMap<&str, Vec<&Row>>,
    skip: &BTreeSet<&str>,
    fold_div: u64,
    inferred: &mut BTreeMap<u64, String>,
    learned: &mut BTreeMap<&str, Learned<'s>>,
) -> Result<(), String> {
    let div = fold_div.max(1);
    for (&part, part_rows) in parts {
        let Some(cur) = learned.get(part) else {
            continue;
        };
        if skip.contains(part)
            || cur.edges.is_some()
            || cur.factored_primary
            || part_rows.len() < 200
        {
            continue;
        }
        let mut ev: BTreeMap<Policy, Evidence> = BTreeMap::new();
        let mut active: BTreeSet<Policy> = POLICIES.into_iter().collect();
        for fold in 0..5u64 {
            if active.is_empty() {
                break;
            }
            let in_fold = |r: &Row| (flexion_learn::eval::hash(&r.lemma) / div) % 5 == fold;
            let (held, fit): (Vec<_>, Vec<_>) = part_rows.iter().copied().partition(|r| in_fold(r));
            if held.len() < 20 || fit.len() < 100 {
                break;
            }
            let script = infer.map(|spelling| {
                let inf = inferred.entry(fold).or_insert_with(|| {
                    let lemmas = rows.iter().filter(|r| !in_fold(r));
                    script::infer_vowels(lemmas.map(|r| r.lemma.as_str()), false)
                });
                script::Script::with_inferred_vowels(spelling, inf)
            });
            let orth = script
                .as_ref()
                .map_or(orthography, script::Script::orthography);
            let (cells, out) = learn_flat(orth, part, &fit, false)?;
            let known = flexion::Known {
                forms: &[],
                inherent: &[],
                full: true,
            };
            let mut held_tables: BTreeMap<&str, Vec<Option<String>>> = BTreeMap::new();
            let base_ans: Vec<Option<String>> = held
                .iter()
                .map(|r| {
                    let &at = cells.get(&r.bundle.canonical)?;
                    let table = held_tables.entry(r.lemma.as_str()).or_insert_with(|| {
                        out.grammar
                            .table(&r.lemma, &known)
                            .into_iter()
                            .map(|c| c.first().map(|c| c.form.clone()))
                            .collect()
                    });
                    table.get(at).cloned().flatten()
                })
                .collect();
            let base_ok: Vec<bool> = base_ans
                .iter()
                .zip(&held)
                .map(|(a, r)| right(a.as_deref(), &r.form))
                .collect();
            let base_count = base_ok.iter().filter(|&&x| x).count();
            let fit_preds = bare_predictions(&out.grammar, &cells, &fit);
            for policy in active.iter().copied().collect::<Vec<_>>() {
                let analogy = ResidualAnalogy::learn_from_preds(&fit, &fit_preds, policy);
                let mut by_lem: BTreeMap<&str, i64> = BTreeMap::new();
                let mut after_count = 0usize;
                for ((b_ans, &b_ok), r) in base_ans.iter().zip(&base_ok).zip(&held) {
                    let pred = analogy.predict(&r.bundle, &r.lemma);
                    let final_ans = pred.as_deref().or(b_ans.as_deref());
                    let a_ok = right(final_ans, &r.form);
                    after_count += usize::from(a_ok);
                    let d = i64::from(a_ok) - i64::from(b_ok);
                    if d != 0 {
                        *by_lem.entry(r.lemma.as_str()).or_default() += d;
                    }
                }
                let e = ev.entry(policy).or_default();
                e.folds.push((base_count, after_count));
                e.winning_lemmas += by_lem.values().filter(|&&d| d > 0).count();
                e.losing_lemmas += by_lem.values().filter(|&&d| d < 0).count();
                if after_count < base_count {
                    active.remove(&policy);
                }
            }
        }
        // Rank passing policies by (gain, min_len, min_support, -losing_lemmas,
        // suffix-preferred) so ties always favor the more conservative policy.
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
        let best = ev
            .iter()
            .filter(|(_, e)| e.passes(5))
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
            let fitted = ResidualAnalogy::learn_from_preds(part_rows, &full_preds, policy);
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
    fn anchored_residual_transfers_subregular_class_and_blocks_mixed_or_unanchored() {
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
        let preds = vec![
            Some("en paraitsant".into()),
            Some("en repaitsant".into()),
            Some("en parlant".into()),
            Some("en chantant".into()),
            Some("fotografando".into()),
            Some("prefando".into()),
        ];
        let analogy = ResidualAnalogy::learn_from_preds(
            &rows,
            &preds,
            Policy {
                edge: Edge::Suffix,
                min_len: 3,
                min_support: 1,
            },
        );
        // Unseen `-aitre` verb inherits the anchored residual edit.
        assert_eq!(
            analogy.predict(&b, "recomparaitre").as_deref(),
            Some("en recomparaissant")
        );
        // Regular `-er` and mixed `-fare` classes do not trigger.
        assert_eq!(analogy.predict(&b, "marcher"), None);
        assert_eq!(analogy.predict(&b, "perfare"), None);
        // Unanchored edit (`suf_del == slice.len()`) must not match.
        let short_rows = [mk_row("ab", "V;PTCP", "xy")];
        let short_refs: Vec<&Row> = short_rows.iter().collect();
        let short = ResidualAnalogy::learn_from_preds(
            &short_refs,
            &[Some("ab".into())],
            Policy {
                edge: Edge::Suffix,
                min_len: 2,
                min_support: 1,
            },
        );
        assert_eq!(short.predict(&b, "zab"), None);
    }

    #[test]
    fn prefix_orientation_transfers_anchored_prefix_residual() {
        let b = bundle("V;PST").expect("bundle");
        // Prefix-local edit: `ka-` -> `ta-` where `a` stays anchored (`ka` len 2, del 1).
        let pref_rows = [mk_row("katalo", "V;PST", "tatalo")];
        let pref_refs: Vec<&Row> = pref_rows.iter().collect();
        let analogy = ResidualAnalogy::learn_from_preds(
            &pref_refs,
            &[Some("katalo".into())],
            Policy {
                edge: Edge::Prefix,
                min_len: 2,
                min_support: 1,
            },
        );
        assert_eq!(analogy.predict(&b, "kapu").as_deref(), Some("tapu"));
    }

    #[test]
    fn evidence_gate_requires_five_nonlosing_folds_and_two_to_one_lemma_precision() {
        let clean = Evidence {
            folds: vec![(100, 102), (100, 101), (100, 100), (100, 101), (100, 100)],
            winning_lemmas: 4,
            losing_lemmas: 2,
        };
        assert!(clean.passes(5));

        // 1.5x lemma precision (like noisy 68-45) must be rejected.
        let noisy = Evidence {
            folds: vec![(100, 105); 5],
            winning_lemmas: 68,
            losing_lemmas: 45,
        };
        assert!(!noisy.passes(5));

        // Any losing fold vetoes promotion.
        let losing_fold = Evidence {
            folds: vec![(100, 110), (100, 110), (100, 110), (100, 110), (100, 99)],
            winning_lemmas: 20,
            losing_lemmas: 1,
        };
        assert!(!losing_fold.passes(5));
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
        // With `generalizing`, the bare grammar misbuilds `gast` as `gasten`,
        // exposing it to residual analogy.
        let preds = bare_predictions(&out.grammar, &cells, &refs);
        let pl_idx = refs
            .iter()
            .position(|r| r.lemma == "gast" && r.raw == "N;NOM(PL)")
            .expect("gast pl");
        assert_ne!(preds[pl_idx].as_deref(), Some("gäste"));
    }
}
