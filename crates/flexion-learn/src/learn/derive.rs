//! Decide which explicit cells to replace with relations.
use super::{Word, first_form};
use crate::genealogy::{self, Decision, DelegationVerdict as Verdict, Stage, Witness};
use flexion::{DERIVED, Grammar, pattern};

const WITNESSES_PER_SIDE: usize = 2;

/// Each paradigm's table, with the cells its relation tells from the
/// paradigm's own form of a cell of the same stem slot (`slot_of`) with its
/// one change derived, where the forms
/// of its words the relation tells wrong and the pattern right cost fewer
/// bits listed, less those it tells right and the pattern wrong, than the
/// pattern stated (Finnish `talossani`: `talossa` and `ni`, for every noun).
pub(super) fn derive(
    grammar: &Grammar<'_, u16, u16, u8>,
    assigned: &[(&Word, u16)],
    prices: &crate::bits::Prices,
    smoothing: f32,
    slot_of: &[Option<u16>],
) -> Vec<String> {
    let (orthography, paradigms, laws) = (
        &grammar.orthography,
        &grammar.paradigms,
        grammar.laws.as_ref(),
    );
    let mut members: Vec<Vec<&Word>> = vec![Vec::new(); paradigms.len()];
    for &(w, p) in assigned {
        if let Some(m) = members.get_mut(usize::from(p)) {
            m.push(w);
        }
    }
    let mut tables = Vec::with_capacity(paradigms.len());
    let ablate = genealogy::ablate();
    for (p, (paradigm, words)) in paradigms.iter().zip(&members).enumerate() {
        let mut cells: Vec<String> = paradigm.table.split('\t').map(str::to_string).collect();
        let stems: Vec<Option<pattern::Stems<'_>>> = words
            .iter()
            .map(|w| paradigm.stems(orthography, &w.letters))
            .collect();
        // A relation with one change makes every word's form the same way:
        // a held-out word's too (one choosing by ending may not).
        for r in grammar
            .relations
            .iter()
            .filter(|r| r.analogy.is_none() && r.changes.len() == 1)
        {
            let (c, Some(s)) = (usize::from(r.cell), r.source()) else {
                continue;
            };
            let reject = |verdict| {
                genealogy::record(Stage::Delegation, || Decision::Delegation {
                    paradigm: p,
                    cell: c,
                    source: s,
                    pattern: cells.get(c).cloned(),
                    verdict,
                    assigned: words.len(),
                    paired: 0,
                    direct_matches: 0,
                    relation_matches: 0,
                    listing_delta_bits: None,
                    direct_bits: None,
                    witnesses: Vec::new(),
                });
            };
            // A word listing a stem builds the cell on it: told from a cell
            // of another slot, it would be built on that slot's.
            if slot_of.get(c) != slot_of.get(s) {
                reject(Verdict::DifferentSlots);
                continue;
            }
            let Some(stated) = cells
                .get(c)
                .filter(|m| !m.is_empty() && m.as_str() != DERIVED && !m.contains('|'))
            else {
                reject(Verdict::NotSingleDirectPattern);
                continue;
            };
            let observe = genealogy::room();
            let mut witnesses = Vec::new();
            let (mut paired, mut direct_matches, mut relation_matches) = (0, 0, 0);
            let mut sampled = [0; 4];
            // Require at least one observation. A tie keeps the stated form.
            let cost = words
                .iter()
                .zip(&stems)
                .filter_map(|(w, stems)| {
                    let (from, form) = (first_form(w, s)?, first_form(w, c)?);
                    let told = r.told(from, smoothing, laws);
                    let built = stems.as_ref().and_then(|pieces| {
                        paradigm
                            .built(paradigms, laws, c, pieces)
                            .into_iter()
                            .next()
                    });
                    let wrong =
                        |answer: Option<(String, usize)>| answer.is_none_or(|(f, _)| f != form);
                    let (direct_wrong, relation_wrong) = (wrong(built), wrong(told));
                    if observe {
                        paired += 1;
                        direct_matches += usize::from(!direct_wrong);
                        relation_matches += usize::from(!relation_wrong);
                        let stratum = usize::from(direct_wrong) * 2 + usize::from(relation_wrong);
                        if let Some(n) = sampled.get_mut(stratum)
                            && *n < WITNESSES_PER_SIDE
                        {
                            *n += 1;
                            witnesses.push(Witness {
                                key: w.key.clone(),
                                direct_matches: !direct_wrong,
                                relation_matches: !relation_wrong,
                            });
                        }
                    }
                    Some(prices.listing_delta(form, direct_wrong, relation_wrong))
                })
                .reduce(|a, b| a + b);
            let direct_bits = prices.text(stated);
            let verdict = match cost {
                None => Verdict::NoPairedEvidence,
                Some(cost) if cost < direct_bits && ablate => Verdict::KeptByAblation,
                Some(cost) if cost < direct_bits => Verdict::Delegated,
                Some(_) => Verdict::NoStrictSavings,
            };
            genealogy::record(Stage::Delegation, || Decision::Delegation {
                paradigm: p,
                cell: c,
                source: s,
                pattern: Some(stated.clone()),
                verdict,
                assigned: words.len(),
                paired,
                direct_matches,
                relation_matches,
                listing_delta_bits: cost,
                direct_bits: Some(direct_bits),
                witnesses,
            });
            match verdict {
                Verdict::KeptByAblation => genealogy::prevented(),
                Verdict::Delegated => {
                    if let Some(slot) = cells.get_mut(c) {
                        *slot = DERIVED.to_string();
                    }
                }
                _ => {}
            }
        }
        tables.push(cells.join("\t"));
    }
    tables
}
