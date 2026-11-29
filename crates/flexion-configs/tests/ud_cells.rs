//! UD features projected from the configs' cells (`ud::cell_ud_feats`).

use flexion::feat_value;
use flexion_train::ud;

#[test]
fn a_possessive_cells_person_and_number_are_the_possessors() -> Result<(), String> {
    let tr = flexion_configs::turkish::language();
    let noun = tr
        .parts
        .iter()
        .find(|p| p.name == "noun")
        .ok_or("no noun")?;
    let cells = ud::cell_ud_feats(&tr, noun)?;
    let possessed: Vec<_> = cells
        .iter()
        .filter(|c| feat_value(c, "Person[psor]").is_some())
        .collect();
    let plain: Vec<_> = cells
        .iter()
        .filter(|c| feat_value(c, "Person[psor]").is_none())
        .collect();
    assert!(!possessed.is_empty() && !plain.is_empty(), "{cells:?}");
    // No noun cell has a person of its own; every possessed one says whose
    // (person and number) and how many things (its own number).
    assert!(
        cells.iter().all(|c| feat_value(c, "Person").is_none()),
        "{cells:?}"
    );
    for c in &possessed {
        assert!(feat_value(c, "Number[psor]").is_some(), "{c:?}");
        assert!(feat_value(c, "Number").is_some(), "{c:?}");
    }
    // `evim`, `evlerim` (my house, my houses): both 1sg possessor, own
    // number singular and plural.
    let mine = |n: &str| {
        possessed.iter().any(|c| {
            feat_value(c, "Case") == Some("Nom")
                && feat_value(c, "Person[psor]") == Some("1")
                && feat_value(c, "Number[psor]") == Some("Sing")
                && feat_value(c, "Number") == Some(n)
        })
    };
    assert!(mine("Sing") && mine("Plur"), "{possessed:?}");
    Ok(())
}
