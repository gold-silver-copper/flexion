//! Decide which explicit cells to replace with relations.
use super::{Word, first_form};
use flexion::{DERIVED, Grammar, pattern};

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
    for (paradigm, words) in paradigms.iter().zip(&members) {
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
            // A word listing a stem builds the cell on it: told from a cell
            // of another slot, it would be built on that slot's.
            if slot_of.get(c) != slot_of.get(s) {
                continue;
            }
            let Some(stated) = cells
                .get(c)
                .filter(|m| !m.is_empty() && m.as_str() != DERIVED && !m.contains('|'))
            else {
                continue;
            };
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
                    Some(prices.listing_delta(form, wrong(built), wrong(told)))
                })
                .reduce(|a, b| a + b);
            if let Some(cost) = cost
                && cost < prices.text(stated)
                && let Some(slot) = cells.get_mut(c)
            {
                *slot = DERIVED.to_string();
            }
        }
        tables.push(cells.join("\t"));
    }
    tables
}
