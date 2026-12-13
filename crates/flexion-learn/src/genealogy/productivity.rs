//! Denominator accounting for one caller-selected abstraction. No fitting or prediction.

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cohort {
    Teaching,
    Excluded,
}

/// One preselected word for one abstraction and query scope. The caller uses the
/// real grammar/replay to establish applicability and strict correctness. No
/// answer is `Some(false)`; `None` means not applicable, not a missed answer.
pub struct EvidenceRow<'a> {
    pub word: &'a str,
    pub family: Option<&'a str>,
    pub cohort: Cohort,
    pub strict_first: Option<bool>,
    pub stems: &'a [&'a str],
    pub structural_context: Option<&'a str>,
    pub phonological_context: Option<&'a str>,
    pub compound: bool,
    /// A caller-defined plausible-relative cluster, not an official family ID.
    pub relative_cluster: Option<&'a str>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub words: usize,
    pub applicable: usize,
    pub supported: usize,
    pub contradicted: usize,
    pub applicable_without_family: usize,
    pub official_families_applicable: usize,
    pub official_families_supporting: usize,
    pub largest_family_applicable: usize,
    pub largest_family_supporting: usize,
    pub distinct_retained_stems: usize,
    pub structural_contexts: usize,
    pub phonological_contexts: usize,
    pub compounds_applicable: usize,
    pub compounds_supporting: usize,
    pub with_plausible_relatives: usize,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Productivity {
    pub teaching: Counts,
    pub excluded: Counts,
    /// Applicable excluded words with a plausible relative in teaching rows.
    /// The audit is incomplete unless teaching rows cover all possible siblings.
    pub excluded_with_teaching_relative: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductivityError {
    DuplicateWord,
    TeachingFamilyNotInRoster,
    ExcludedFamilyMissing,
    ExcludedFamilyInFit,
}

#[derive(Default)]
struct Tally<'a> {
    counts: Counts,
    families: BTreeMap<&'a str, (usize, usize)>,
    stems: BTreeSet<&'a str>,
    structural: BTreeSet<&'a str>,
    phonological: BTreeSet<&'a str>,
}

impl<'a> Tally<'a> {
    fn add(&mut self, row: EvidenceRow<'a>) {
        let c = &mut self.counts;
        c.words += 1;
        let Some(right) = row.strict_first else {
            return;
        };
        c.applicable += 1;
        c.supported += usize::from(right);
        c.contradicted += usize::from(!right);
        if let Some(family) = row.family {
            let (any, supports) = self.families.entry(family).or_default();
            *any += 1;
            *supports += usize::from(right);
        } else {
            c.applicable_without_family += 1;
        }
        self.stems.extend(row.stems.iter().copied());
        self.structural.extend(row.structural_context);
        self.phonological.extend(row.phonological_context);
        c.compounds_applicable += usize::from(row.compound);
        c.compounds_supporting += usize::from(row.compound && right);
        c.with_plausible_relatives += usize::from(row.relative_cluster.is_some());
    }

    fn finish(mut self) -> Counts {
        let c = &mut self.counts;
        c.official_families_applicable = self.families.len();
        for (applicable, supports) in self.families.into_values() {
            c.official_families_supporting += usize::from(supports > 0);
            c.largest_family_applicable = c.largest_family_applicable.max(applicable);
            c.largest_family_supporting = c.largest_family_supporting.max(supports);
        }
        c.distinct_retained_stems = self.stems.len();
        c.structural_contexts = self.structural.len();
        c.phonological_contexts = self.phonological.len();
        self.counts
    }
}

/// Aggregate evidence for an abstraction. `fitted_families` must cover **every**
/// fitted component, including auxiliary fits and voters, not just teaching rows.
/// IDs are opaque and never serialized. Exclusion is checked against that roster;
/// this function cannot independently verify its completeness or score provenance.
pub fn productivity<'a>(
    rows: impl IntoIterator<Item = EvidenceRow<'a>>,
    fitted_families: impl IntoIterator<Item = &'a str>,
) -> Result<Productivity, ProductivityError> {
    let fitted: BTreeSet<_> = fitted_families.into_iter().collect();
    let mut words = BTreeSet::new();
    let (mut teaching, mut excluded) = (Tally::default(), Tally::default());
    let (mut teaching_relatives, mut excluded_relatives) = (BTreeSet::new(), BTreeMap::new());
    for row in rows {
        if !words.insert(row.word) {
            return Err(ProductivityError::DuplicateWord);
        }
        match row.cohort {
            Cohort::Teaching => {
                if row.family.is_some_and(|f| !fitted.contains(f)) {
                    return Err(ProductivityError::TeachingFamilyNotInRoster);
                }
                teaching_relatives.extend(row.relative_cluster);
                teaching.add(row);
            }
            Cohort::Excluded => {
                let f = row.family.ok_or(ProductivityError::ExcludedFamilyMissing)?;
                if fitted.contains(f) {
                    return Err(ProductivityError::ExcludedFamilyInFit);
                }
                if let Some(relative) = row.relative_cluster.filter(|_| row.strict_first.is_some())
                {
                    *excluded_relatives.entry(relative).or_insert(0) += 1;
                }
                excluded.add(row);
            }
        }
    }
    Ok(Productivity {
        teaching: teaching.finish(),
        excluded: excluded.finish(),
        excluded_with_teaching_relative: excluded_relatives
            .into_iter()
            .filter(|(id, _)| teaching_relatives.contains(id))
            .map(|(_, n)| n)
            .sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row<'a>(
        word: &'a str,
        family: &'a str,
        cohort: Cohort,
        strict_first: Option<bool>,
    ) -> EvidenceRow<'a> {
        EvidenceRow {
            word,
            family: Some(family),
            cohort,
            strict_first,
            stems: &["stem", "stem"],
            structural_context: Some("suffix"),
            phonological_context: Some("after vowel"),
            compound: false,
            relative_cluster: Some("possible siblings"),
        }
    }

    #[test]
    fn applicability_and_family_concentration_have_separate_denominators() {
        let [a, b, c, d, e] = [
            row("a", "f1", Cohort::Teaching, Some(true)),
            row("b", "f1", Cohort::Teaching, Some(false)),
            row("c", "f2", Cohort::Teaching, None),
            row("d", "f3", Cohort::Excluded, Some(true)),
            row("e", "f4", Cohort::Excluded, None),
        ];
        let result = productivity(
            [
                EvidenceRow {
                    compound: true,
                    ..a
                },
                b,
                c,
                d,
                e,
            ],
            ["f1", "f2"],
        );
        assert!(result.as_ref().is_ok_and(|r| {
            r.teaching.words == 3
                && r.teaching.applicable == 2
                && r.teaching.supported == 1
                && r.teaching.contradicted == 1
                && r.teaching.official_families_applicable == 1
                && r.teaching.largest_family_applicable == 2
                && r.teaching.largest_family_supporting == 1
                && r.teaching.compounds_supporting == 1
                && r.teaching.distinct_retained_stems == 1
                && r.excluded.words == 2
                && r.excluded.supported == 1
                && r.excluded_with_teaching_relative == 1
        }));
        assert_eq!(
            productivity([row("z", "aux", Cohort::Excluded, None)], ["aux"]),
            Err(ProductivityError::ExcludedFamilyInFit)
        );
        assert_eq!(
            productivity(
                [
                    row("z", "fit", Cohort::Teaching, None),
                    row("z", "held", Cohort::Excluded, Some(false))
                ],
                ["fit"]
            ),
            Err(ProductivityError::DuplicateWord)
        );
    }
}
