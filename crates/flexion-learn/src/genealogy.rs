//! Opt-in fitting evidence. Records describe actual learner decisions, not predictions.
//! Keep detailed artifacts private: patterns and witnesses may contain dictionary text.

use serde::Serialize;
use std::cell::RefCell;
use std::collections::BTreeMap;

mod productivity;
pub use productivity::{
    Cohort, Counts, EvidenceRow, Productivity, ProductivityError, productivity,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Segmentation,
    Phrase,
    InitialClasses,
    Laws,
    Rehome,
    Reassignment,
    Relations,
    Slots,
    Delegation,
    Exceptions,
    Compression,
    Final,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub schema: u8,
    /// The only intervention in schema 1: keep direct cells that would delegate on cost.
    pub ablate: bool,
    pub limit: usize,
    pub fits_started: usize,
    pub fits_finished: usize,
    pub substitutions_prevented: usize,
    pub omitted: usize,
    pub by_stage: BTreeMap<Stage, StageCounts>,
    pub records: Vec<Record>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct StageCounts {
    pub recorded: usize,
    pub omitted: usize,
}

impl Report {
    fn new(ablate: bool, limit: usize) -> Self {
        Self {
            schema: 1,
            ablate,
            limit,
            fits_started: 0,
            fits_finished: 0,
            substitutions_prevented: 0,
            omitted: 0,
            by_stage: BTreeMap::new(),
            records: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Record {
    /// Zero-based fit within this capture, not a cross-run grammar identity.
    pub fit: usize,
    /// Zero-based phrase/classification pass. Downstream records refer to the last pass.
    pub pass: u8,
    pub stage: Stage,
    pub decision: Decision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DelegationVerdict {
    DifferentSlots,
    NotSingleDirectPattern,
    NoPairedEvidence,
    NoStrictSavings,
    Delegated,
    KeptByAblation,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Witness {
    pub key: String,
    pub direct_matches: bool,
    pub relation_matches: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Decision {
    Segmentation {
        input_words: usize,
        compounds: usize,
        separated: usize,
        structure_words: usize,
    },
    Phrase {
        candidate_relations: usize,
        rerun: bool,
    },
    Classes {
        words: usize,
        paradigms: usize,
    },
    Law {
        law: crate::laws::Law,
    },
    /// Cluster indices are local to this pass and stage; neither is a final paradigm index.
    Merge {
        left: usize,
        right: usize,
        left_words: usize,
        right_words: usize,
        outcome: MergeOutcome,
    },
    /// An evaluated edge (`selected: false`) or its subsequent selection.
    /// This alternating-word split does not exclude official families.
    RelationEdge {
        source: usize,
        cell: usize,
        right: usize,
        copies: usize,
        tested: usize,
        selected: bool,
    },
    Relation {
        cell: u16,
        from: Vec<u16>,
        changes: usize,
        analogy: Option<(u16, u16)>,
    },
    RelationChange {
        cell: u16,
        index: usize,
        old: String,
        new: String,
    },
    Slot {
        cell: usize,
        slot: Option<u16>,
    },
    Delegation {
        /// Index in the returned grammar for the same fit.
        paradigm: usize,
        cell: usize,
        source: usize,
        pattern: Option<String>,
        verdict: DelegationVerdict,
        assigned: usize,
        paired: usize,
        direct_matches: usize,
        relation_matches: usize,
        /// The learner's asymmetric listing delta, not measured file size.
        listing_delta_bits: Option<f64>,
        direct_bits: Option<f64>,
        witnesses: Vec<Witness>,
    },
    ListingTableRejected {
        slot: String,
        table: String,
        net_bits: f64,
        groups: usize,
    },
    Exceptions {
        forms: usize,
        stems: usize,
        paradigm_exceptions: usize,
    },
    Compression {
        tables_before: usize,
        tables_after: usize,
    },
    CompressionCandidate {
        slot: u16,
        table: String,
        gross_bits: f64,
        table_bits: f64,
        already_listed: bool,
        accepted: bool,
    },
    CompressionUse {
        paradigm: usize,
        slot: u16,
        table: String,
        gross_bits: f64,
    },
    RelationPruned {
        cell: u16,
        changes_removed: usize,
        exceptions_removed: usize,
    },
    /// Final paradigm index, valid only in the returned grammar of this fit.
    Paradigm {
        paradigm: usize,
        lemma_pattern: String,
        parent: Option<u16>,
        words: u32,
    },
    /// Final ending-table identity within the returned grammar, not a stable offset.
    Table {
        slot: u16,
        name: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MergeOutcome {
    ConflictingCells,
    NoComplementarySharedEvidence,
    MinorityImport,
    IncompatibleBuild,
    Accepted,
}

struct Scope {
    report: Report,
    fit: Option<usize>,
    pass: u8,
    shared_used: usize,
}

impl Scope {
    /// Keep space for the decisions needed to follow a prediction back into
    /// learning, even when early proposal search floods the shared pool.
    fn uses_reserve(&self, stage: Stage) -> bool {
        matches!(
            stage,
            Stage::Slots | Stage::Delegation | Stage::Compression | Stage::Final
        ) && self.report.by_stage.get(&stage).map_or(0, |c| c.recorded) < self.report.limit / 8
    }

    fn shared_room(&self) -> bool {
        self.shared_used < self.report.limit - 4 * (self.report.limit / 8)
    }
}

thread_local! {
    static SCOPE: RefCell<Option<Scope>> = const { RefCell::new(None) };
}

/// Run a fit with scoped capture. Call *inside* each parallel fitting job; only
/// fits entered on this thread are captured. Worker computations are recorded by
/// the coordinating thread in learner order. Nested scopes restore on unwind.
/// Retains up to `limit` records in fit order. Slots, delegation, compression,
/// and final bindings each reserve one eighth of the budget (rounded down);
/// remaining space is first-come. Stage counts include omitted records. A zero
/// limit records counters only; it does not disable the requested ablation.
pub fn capture<T>(ablate: bool, limit: usize, fit: impl FnOnce() -> T) -> (T, Report) {
    struct Restore(Option<Scope>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCOPE.replace(self.0.take());
        }
    }
    let report = Report::new(ablate, limit);
    let restore = Restore(SCOPE.replace(Some(Scope {
        report,
        fit: None,
        pass: 0,
        shared_used: 0,
    })));
    let result = fit();
    let report = SCOPE
        .replace(None)
        .map_or_else(|| Report::new(ablate, limit), |s| s.report);
    drop(restore);
    (result, report)
}

pub(crate) struct Fit(Option<(Option<usize>, u8)>);

impl Fit {
    pub(crate) fn start() -> Self {
        SCOPE.with_borrow_mut(|scope| {
            Self(scope.as_mut().map(|s| {
                let old = (s.fit, s.pass);
                s.fit = Some(s.report.fits_started);
                s.pass = 0;
                s.report.fits_started += 1;
                old
            }))
        })
    }

    pub(crate) fn finish(&self) {
        if self.0.is_some() {
            SCOPE.with_borrow_mut(|s| {
                if let Some(s) = s {
                    s.report.fits_finished += 1;
                }
            });
        }
    }
}

impl Drop for Fit {
    fn drop(&mut self) {
        if let Some((fit, pass)) = self.0 {
            SCOPE.with_borrow_mut(|scope| {
                if let Some(s) = scope {
                    (s.fit, s.pass) = (fit, pass);
                }
            });
        }
    }
}

pub(crate) fn pass(pass: u8) {
    SCOPE.with_borrow_mut(|s| {
        if let Some(s) = s {
            s.pass = pass;
        }
    });
}

pub(crate) fn active() -> bool {
    SCOPE.with_borrow(|s| s.as_ref().is_some_and(|s| s.fit.is_some()))
}

/// Whether the next delegation record can retain its detailed witnesses.
pub(crate) fn room() -> bool {
    SCOPE.with_borrow(|s| {
        s.as_ref().is_some_and(|s| {
            s.fit.is_some() && (s.uses_reserve(Stage::Delegation) || s.shared_room())
        })
    })
}

pub(crate) fn ablate() -> bool {
    SCOPE.with_borrow(|s| {
        s.as_ref()
            .is_some_and(|s| s.fit.is_some() && s.report.ablate)
    })
}

pub(crate) fn prevented() {
    SCOPE.with_borrow_mut(|s| {
        if let Some(s) = s {
            s.report.substitutions_prevented += 1;
        }
    });
}

pub(crate) fn record(stage: Stage, decision: impl FnOnce() -> Decision) {
    SCOPE.with_borrow_mut(|scope| {
        let Some(s) = scope else { return };
        let Some(fit) = s.fit else { return };
        let reserved = s.uses_reserve(stage);
        let retain = reserved || s.shared_room();
        let counts = s.report.by_stage.entry(stage).or_default();
        if !retain {
            s.report.omitted += 1;
            counts.omitted += 1;
        } else {
            s.shared_used += usize::from(!reserved);
            counts.recorded += 1;
            s.report.records.push(Record {
                fit,
                pass: s.pass,
                stage,
                decision: decision(),
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relation_proposals_cannot_starve_downstream_evidence() {
        let ((), report) = capture(false, 16, || {
            let fit = Fit::start();
            for cell in 0..100 {
                record(Stage::Relations, || Decision::RelationEdge {
                    source: 0,
                    cell,
                    right: 0,
                    copies: 0,
                    tested: 0,
                    selected: false,
                });
            }
            for cell in 0..3 {
                record(Stage::Slots, || Decision::Slot { cell, slot: None });
                assert_eq!(room(), cell < 2);
                record(Stage::Delegation, || Decision::Delegation {
                    paradigm: 0,
                    cell,
                    source: 0,
                    pattern: None,
                    verdict: DelegationVerdict::NoPairedEvidence,
                    assigned: 0,
                    paired: 0,
                    direct_matches: 0,
                    relation_matches: 0,
                    listing_delta_bits: None,
                    direct_bits: None,
                    witnesses: Vec::new(),
                });
                record(Stage::Compression, || Decision::Compression {
                    tables_before: 0,
                    tables_after: 0,
                });
                record(Stage::Final, || Decision::Table {
                    slot: 0,
                    name: String::new(),
                });
            }
            assert!(!room());
            fit.finish();
        });
        assert_eq!(report.records.len(), report.limit);
        assert_eq!(report.omitted, 100 + 12 - report.limit);
        for stage in [
            Stage::Slots,
            Stage::Delegation,
            Stage::Compression,
            Stage::Final,
        ] {
            assert_eq!(
                report.by_stage.get(&stage),
                Some(&StageCounts {
                    recorded: 2,
                    omitted: 1
                })
            );
        }
    }

    #[test]
    fn scopes_isolate_nested_parallel_and_unwound_captures() {
        let ((), outer) = capture(false, 1, || {
            let fit = Fit::start();
            pass(2);
            let (_, inner) = capture(true, 0, || {
                let inner_fit = Fit::start();
                assert!(ablate());
                record(Stage::Slots, || unreachable!());
                inner_fit.finish();
            });
            assert_eq!((inner.fits_finished, inner.omitted), (1, 1));
            let aborted = std::panic::catch_unwind(|| {
                capture(true, 1, || {
                    let _fit = Fit::start();
                    std::panic::resume_unwind(Box::new("test unwind"));
                })
            });
            assert!(aborted.is_err());
            let isolated = crate::par::map(&[0, 1, 2], |&cell| {
                capture(true, 1, || {
                    let fit = Fit::start();
                    record(Stage::Slots, || Decision::Slot { cell, slot: None });
                    fit.finish();
                })
                .1
            });
            for (cell, report) in isolated.iter().enumerate() {
                assert_eq!(report.fits_finished, 1);
                assert!(
                    matches!(report.records.as_slice(), [Record { decision: Decision::Slot { cell: c, .. }, .. }] if *c == cell)
                );
            }
            assert!(!ablate());
            record(Stage::Slots, || Decision::Slot {
                cell: 42,
                slot: None,
            });
            record(Stage::Slots, || unreachable!());
            fit.finish();
        });
        assert_eq!(
            (outer.fits_started, outer.fits_finished, outer.omitted),
            (1, 1, 1)
        );
        assert_eq!(
            outer.by_stage.get(&Stage::Slots),
            Some(&StageCounts {
                recorded: 1,
                omitted: 1
            })
        );
        assert!(matches!(
            outer.records.as_slice(),
            [Record {
                fit: 0,
                pass: 2,
                decision: Decision::Slot { cell: 42, .. },
                ..
            }]
        ));
        assert!(!active());
    }
}
