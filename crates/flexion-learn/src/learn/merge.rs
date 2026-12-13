//! Merge compatible partial paradigms before and after learning sound laws.
use super::{Analyzed, Shape, Word, builds, usual};
use crate::HashMap;
use crate::genealogy::{self, Decision, MergeOutcome, Stage};
use flexion::{DERIVED, Orthography, Paradigm, pattern};
use std::{borrow::Cow, collections::BTreeMap};

/// A lemma pattern and the usual pattern of each observed cell.
pub(super) type Signature = (String, Vec<Option<String>>);

/// Minority-import bar (`1/2`): importing a pattern held by at most half of the
/// cell's observers needs all real shared cells to match at most half of words
/// observing all of them; majority imports (`> 1/2`) merge without evidence.
const MERGE_HALF: usize = 2;

/// A cluster in [`merge_partial_clusters`]: cell patterns (`None` for missing),
/// fullness count, and member word indices (empty once absorbed into another).
struct PartialCluster<'a> {
    cells: Vec<Option<&'a str>>,
    full: usize,
    members: Vec<usize>,
}

impl<'a> PartialCluster<'a> {
    fn new(patterns: &'a [Option<String>], members: Vec<usize>) -> Self {
        let cells: Vec<_> = patterns.iter().map(Option::as_deref).collect();
        let full = cells.iter().flatten().count();
        Self {
            cells,
            full,
            members,
        }
    }

    fn absorb(&mut self, other: &mut Self) {
        for (slot, pattern) in self.cells.iter_mut().zip(&other.cells) {
            if slot.is_none() && pattern.is_some() {
                *slot = *pattern;
                self.full += 1;
            }
        }
        self.members.append(&mut other.members);
    }
}

/// Core greedy union-merge of compatible partial clusters grouped by lemma
/// pattern (`{A,B} + {B,C} → {A,B,C}`), using the [`MERGE_HALF`] minority-import
/// joint-evidence bar.
///
/// `eligible(lemma_pattern, cluster_id, members)` filters which partial clusters
/// may participate; `accept(a, b, cluster_a, cluster_b)` approves each candidate
/// merge before mutating `clusters` (and records any caller-side state).
/// Returns `true` if at least one merge occurred.
fn merge_partial_clusters<'a>(
    shape: &Shape,
    orig: &[(&'a str, &[Option<String>])],
    clusters: &mut [PartialCluster<'a>],
    stage: Stage,
    eligible: impl Fn(&str, usize, &[usize]) -> bool,
    mut accept: impl FnMut(usize, usize, &PartialCluster<'a>, &PartialCluster<'a>) -> bool,
) -> bool {
    use std::{cmp::Reverse, collections::BinaryHeap};

    let observing = genealogy::active();
    let outcome = |left, right, ca: &PartialCluster<'_>, cb: &PartialCluster<'_>, outcome| {
        if observing {
            genealogy::record(stage, || Decision::Merge {
                left,
                right,
                left_words: ca.members.len(),
                right_words: cb.members.len(),
                outcome,
            });
        }
    };
    let weights: Vec<usize> = clusters.iter().map(|cl| cl.members.len()).collect();
    let mut groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (s, &(lp, _)) in orig.iter().enumerate() {
        groups.entry(lp).or_default().push(s);
    }

    let (mut any_merged, mut shared) = (false, Vec::new());
    for (lp, group) in &groups {
        if group.len() < 2 {
            continue;
        }
        let active: Vec<usize> = group
            .iter()
            .copied()
            .filter(|&s| {
                clusters.get(s).is_some_and(
                    |PartialCluster {
                         cells: cs,
                         full,
                         members: ms,
                     }| {
                        *full < shape.cells
                            && !ms.is_empty()
                            && !group.iter().filter_map(|&c| clusters.get(c)).any(|o| {
                                o.full > *full
                                    && cs.iter().zip(&o.cells).all(|(a, b)| a.is_none() || a == b)
                            })
                            && eligible(lp, s, ms)
                    },
                )
            })
            .collect();
        if active.len() < 2 {
            continue;
        }
        // Per-cell `(total, pattern -> count)` weighted by original cluster.
        let mut stats: Vec<(usize, HashMap<&str, usize>)> =
            vec![(0, HashMap::default()); shape.cells];
        for &s in group {
            if let (Some(&(_, cs)), Some(&w)) = (orig.get(s), weights.get(s)) {
                for ((tot, map), pat) in stats.iter_mut().zip(cs) {
                    if let Some(p) = pat.as_deref().filter(|&p| p != DERIVED) {
                        *tot += w;
                        *map.entry(p).or_default() += w;
                    }
                }
            }
        }
        // Joint `(compat, obs)` cached by `(cell, pattern)` of all real shared cells.
        let mut joint: HashMap<Vec<(usize, &str)>, (usize, usize)> = HashMap::default();
        let mut entry = |a: usize, b: usize, cls: &[PartialCluster<'a>]| {
            let (lo, hi) = (a.min(b), a.max(b));
            let (clo, chi) = (cls.get(lo)?, cls.get(hi)?);
            if clo.members.is_empty() || chi.members.is_empty() {
                return None;
            }
            shared.clear();
            let (mut lo_only, mut hi_only, mut minority) = (false, false, false);
            for (c, ((pa, pb), (tot, map))) in
                clo.cells.iter().zip(&chi.cells).zip(&stats).enumerate()
            {
                let real = |p: &str| shape.lemma_cell != Some(c) && p != DERIVED;
                match (*pa, *pb) {
                    (Some(a), Some(b)) if a != b => {
                        outcome(lo, hi, clo, chi, MergeOutcome::ConflictingCells);
                        return None;
                    }
                    (Some(a), Some(_)) if real(a) => shared.push((c, a)),
                    (Some(p), None) | (None, Some(p)) if real(p) => {
                        lo_only |= pa.is_some();
                        hi_only |= pb.is_some();
                        if let Some(&cnt) = map.get(p) {
                            minority |= MERGE_HALF * cnt <= *tot;
                        }
                    }
                    _ => {} // Both empty, equal lemma/`DERIVED`, or non-real contribution.
                }
            }
            if shared.is_empty() || !lo_only || !hi_only {
                outcome(
                    lo,
                    hi,
                    clo,
                    chi,
                    MergeOutcome::NoComplementarySharedEvidence,
                );
                return None;
            }
            let (compat, obs) = joint.get(shared.as_slice()).copied().unwrap_or_else(|| {
                let (mut compat, mut obs) = (0, 0);
                for &s in group {
                    if let (Some(&(_, cs)), Some(&w)) = (orig.get(s), weights.get(s))
                        && let Some(ok) = shared.iter().try_fold(true, |ok, &(c, pat)| {
                            cs.get(c)
                                .and_then(Option::as_deref)
                                .filter(|&p| p != DERIVED)
                                .map(|p| ok && p == pat)
                        })
                    {
                        obs += w;
                        compat += usize::from(ok) * w;
                    }
                }
                let res = if obs == 0 { (1, 1) } else { (compat, obs) };
                joint.insert(shared.clone(), res);
                res
            });
            if minority && MERGE_HALF * compat > obs {
                outcome(lo, hi, clo, chi, MergeOutcome::MinorityImport);
                return None;
            }
            let share = (compat as u128 * 1_000_000) / obs.max(1) as u128;
            let sc = (
                shared.len(),
                Reverse(share),
                clo.members.len() + chi.members.len(),
            );
            Some((sc, Reverse(lo), Reverse(hi), clo.full, chi.full))
        };

        let mut edges = Vec::new();
        for (idx, &a) in active.iter().enumerate() {
            for &b in active.get(idx + 1..).into_iter().flatten() {
                edges.extend(entry(a, b, clusters));
            }
        }
        let mut heap = BinaryHeap::from(edges);
        while let Some((_, Reverse(a), Reverse(b), fa, fb)) = heap.pop() {
            if let Some((l, r)) = clusters.split_at_mut_checked(b)
                && let (Some(ca), Some(cb)) = (l.get_mut(a), r.first_mut())
                && ca.full == fa
                && cb.full == fb
                && !ca.members.is_empty()
                && !cb.members.is_empty()
            {
                if !accept(a, b, ca, cb) {
                    outcome(a, b, ca, cb, MergeOutcome::IncompatibleBuild);
                    continue;
                }
                outcome(a, b, ca, cb, MergeOutcome::Accepted);
                ca.absorb(cb);
                any_merged = true;
                if ca.full < shape.cells {
                    for &other in active.iter().filter(|&&o| o != a) {
                        heap.extend(entry(a, other, clusters));
                    }
                }
            }
        }
    }
    any_merged
}

/// Merge compatible partial signatures of the same lemma pattern (`{A,B} + {B,C}
/// → {A,B,C}`), leaving strict subsets to [`paradigms`]'s ending-based completion.
///
/// Per lemma group (`G` signatures, `p` partial, `k` active partial, `C` cells):
/// active filtering is `O(p·G·C)`; pair scoring does `O(k²)` checks (`O(k²·(C +
/// log k))` with the heap), and joint evidence is counted once per distinct
/// `(shared cells, patterns)` key (`O(q·G·C)`, where `q ≤ k²`).
pub(super) fn merge_partial(
    words: &[Word],
    analyses: &[Analyzed],
    shape: &Shape,
    signatures: &mut Vec<Signature>,
    own: &mut [usize],
) {
    let has_gap = |(_, c): &Signature| c.iter().any(Option::is_none);
    if signatures.len() < 2 || !signatures.iter().any(has_gap) {
        return;
    }
    let orig = std::mem::take(signatures);
    let mut clusters: Vec<PartialCluster<'_>> = orig
        .iter()
        .map(|(_, cs)| PartialCluster::new(cs, Vec::new()))
        .collect();
    for (i, &s) in own.iter().enumerate() {
        if let Some(cl) = clusters.get_mut(s) {
            cl.members.push(i);
        }
    }
    let builds_sig = |lp: &str, i: usize| -> bool {
        words.get(i).zip(analyses.get(i)).is_some_and(|(w, an)| {
            pattern::bind(lp, &w.letters).is_some_and(|stems| {
                an.cells
                    .iter()
                    .enumerate()
                    .all(|(c, p)| match p.as_deref().map(usual) {
                        None => w.cells.get(c).is_none_or(Vec::is_empty),
                        Some(DERIVED) => true,
                        Some(p) => {
                            let built = pattern::fill(p, &stems);
                            w.cells.get(c).is_some_and(|fs| {
                                !fs.is_empty() && fs.iter().all(|f| built == f.letters)
                            })
                        }
                    })
            })
        })
    };
    let orig_refs: Vec<(&str, &[Option<String>])> = orig
        .iter()
        .map(|(lp, cs)| (lp.as_str(), cs.as_slice()))
        .collect();
    let any_merged = merge_partial_clusters(
        shape,
        &orig_refs,
        &mut clusters,
        Stage::InitialClasses,
        |lp, _, ms| ms.iter().all(|&i| builds_sig(lp, i)),
        |_, _, _, _| true,
    );
    if !any_merged {
        *signatures = orig;
        return;
    }
    let mut seen: HashMap<Signature, usize> = HashMap::default();
    for (
        PartialCluster {
            cells: cs,
            members: ms,
            ..
        },
        (lp, _),
    ) in clusters.into_iter().zip(&orig)
    {
        if !ms.is_empty() {
            let cells = cs.into_iter().map(|p| p.map(str::to_string)).collect();
            let sig = (lp.clone(), cells);
            let id = *seen.entry(sig.clone()).or_insert_with(|| {
                signatures.push(sig);
                signatures.len() - 1
            });
            for i in ms {
                if let Some(slot) = own.get_mut(i) {
                    *slot = id;
                }
            }
        }
    }
}

/// Merge compatible partial paradigms of the same lemma pattern after sound
/// laws (especially harmony) have collapsed formerly contradictory endings
/// (e.g. `~ban` / `~ben` → `~bAn`), using [`merge_partial_clusters`] while
/// preserving referral-derived (`DERIVED`) cells and verifying monotonically
/// that no member word loses a built form or gains an attested mismatch under
/// `program`.
pub(super) fn merge_partial_paradigms<'s>(
    orthography: &Orthography<'_>,
    law_words: &[crate::laws::Word<'_>],
    analyses: &[Analyzed],
    shape: &Shape,
    program: Option<&sound_law::Program<'_>>,
    paradigms: Vec<Paradigm<'s>>,
    mut assignment: Vec<u16>,
) -> (Vec<Paradigm<'s>>, Vec<u16>) {
    let n_pars = paradigms.len();
    if n_pars < 2 || shape.cells == 0 {
        return (paradigms, assignment);
    }
    let mut members_by_par: Vec<Vec<usize>> = vec![Vec::new(); n_pars];
    for (w, &p) in assignment.iter().enumerate() {
        if let Some(ms) = members_by_par.get_mut(usize::from(p)) {
            ms.push(w);
        }
    }
    let raw_cells: Vec<Vec<Option<String>>> = paradigms
        .iter()
        .zip(&members_by_par)
        .map(|(p, ms)| {
            let mut cs: Vec<Option<String>> = p
                .table
                .split('\t')
                .take(shape.cells)
                .enumerate()
                .map(|(c, pat)| {
                    if pat.is_empty() {
                        None
                    } else if pat == DERIVED {
                        // Distinguish explicit referral-derived cells (which
                        // `law_words` masks out) from genuinely unobserved cells.
                        let referred = ms.iter().any(|&w| {
                            analyses
                                .get(w)
                                .and_then(|a| a.cells.get(c))
                                .and_then(Option::as_deref)
                                == Some(DERIVED)
                        });
                        referred.then(|| DERIVED.to_string())
                    } else {
                        Some(pat.to_string())
                    }
                })
                .collect();
            cs.resize(shape.cells, None);
            cs
        })
        .collect();
    if !raw_cells.iter().any(|cs| cs.iter().any(Option::is_none)) {
        return (paradigms, assignment);
    }
    let mut clusters: Vec<PartialCluster<'_>> = raw_cells
        .iter()
        .zip(members_by_par)
        .map(|(cs, ms)| PartialCluster::new(cs, ms))
        .collect();
    let orig_refs: Vec<(&str, &[Option<String>])> = paradigms
        .iter()
        .zip(&raw_cells)
        .map(|(par, cs)| (par.lemma.as_ref(), cs.as_slice()))
        .collect();
    let eligible = |s: usize| {
        paradigms.get(s).is_some_and(|par| {
            par.parent.is_none()
                && par.affix.is_none()
                && par.reads.is_none()
                && par.stems.is_empty()
        })
    };
    let mut current: Vec<Paradigm<'s>> = paradigms.clone();
    let any_merged = merge_partial_clusters(
        shape,
        &orig_refs,
        &mut clusters,
        Stage::Rehome,
        |_, s, _| eligible(s),
        |a, b, ca, cb| {
            let (Some(cur_a), Some(cur_b)) = (current.get(a), current.get(b)) else {
                return false;
            };
            let table: String = ca
                .cells
                .iter()
                .zip(&cb.cells)
                .map(|(pa, pb)| format!("{}\t", pa.or(*pb).unwrap_or(DERIVED)))
                .collect();
            let trial = Paradigm {
                name: cur_a.name.clone(),
                words: u32::try_from(ca.members.len() + cb.members.len()).unwrap_or(u32::MAX),
                lemma: cur_a.lemma.clone(),
                parent: None,
                inherent: Cow::Borrowed(&[]),
                table: Cow::Owned(table),
                stems: Cow::Borrowed(""),
                reads: None,
                affix: None,
            };
            let compatible = |members: &[usize], base: &Paradigm<'_>, old: &[Option<&str>]| {
                members.iter().all(|&w| {
                    let Some(lw) = law_words.get(w) else {
                        return false;
                    };
                    let added_attested = old
                        .iter()
                        .zip(&ca.cells)
                        .zip(&cb.cells)
                        .enumerate()
                        .filter(|&(c, ((was, pa), pb))| {
                            was.is_none()
                                && pa.or(*pb).is_some_and(|p| p != DERIVED)
                                && lw.forms.get(c).is_some_and(Option::is_some)
                        })
                        .count();
                    builds(orthography, &current, program, &trial, lw)
                        >= builds(orthography, &current, program, base, lw) + added_attested
                })
            };
            if !compatible(&ca.members, cur_a, &ca.cells)
                || !compatible(&cb.members, cur_b, &cb.cells)
            {
                return false;
            }
            if let Some(slot) = current.get_mut(a) {
                *slot = trial;
            }
            true
        },
    );
    if !any_merged {
        return (paradigms, assignment);
    }
    // Deduplicate surviving eligible paradigms whose independent merges
    // converged to the same `(lemma, table)`, then write each surviving
    // cluster's destination directly into `assignment`.
    let mut seen: HashMap<(&str, &str), usize> = HashMap::default();
    for (p, cluster) in clusters.iter().enumerate() {
        let ms = &cluster.members;
        if ms.is_empty() {
            continue;
        }
        let dest = if eligible(p)
            && let Some(par) = current.get(p)
        {
            *seen
                .entry((par.lemma.as_ref(), par.table.as_ref()))
                .or_insert(p)
        } else {
            p
        };
        if let Ok(d) = u16::try_from(dest) {
            for &w in ms {
                if let Some(slot) = assignment.get_mut(w) {
                    *slot = d;
                }
            }
        }
    }
    crate::laws::drop_empty(current, assignment)
}
