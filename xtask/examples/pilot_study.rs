//! In-memory bridge for comparing the shared-question pilot with the Rust API.
//! Only independent teaching families enter; no development data is needed.
use flexion::Orthography;
use flexion_learn::flat::questions;
use serde_json::json;
use std::collections::BTreeMap;

type Table = (u64, Vec<Vec<String>>);
type Input = (Vec<String>, Vec<Table>, Vec<Vec<usize>>);

#[allow(
    clippy::disallowed_methods,
    reason = "independent morphology pilot only, not the guarded dictionary corpus"
)]
fn main() -> Result<(), String> {
    let input = std::io::stdin().lock();
    let (names, tables, requests): Input =
        serde_json::from_reader(input).map_err(|_| "invalid pilot study input")?;
    let o = Orthography::default();
    let studies = questions::study_many(o, "verb", &names, tables, &requests)?;
    let results: Vec<_> = studies
        .iter()
        .map(|study| {
            let effects: BTreeMap<_, _> = study
                .effects
                .iter()
                .map(|(i, e)| (i, [e.answered, e.rescued, e.broken, e.fixes, e.losses]))
                .collect();
            let support: BTreeMap<_, _> = study
                .effects
                .iter()
                .map(|(i, e)| (i, [e.winning_families, e.losing_families, e.largest_gain]))
                .collect();
            json!({
                "eligible": study.eligible,
                "families": study.families,
                "support": support,
                "bare": study.bare,
                "effects": effects,
                "choice": study.recommendation(),
            })
        })
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &results).map_err(|e| e.to_string())
}
