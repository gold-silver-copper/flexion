//! Learn which single observation to request for a pair of targets.
use flexion::{Known, Orthography};
use flexion_learn::flat;

fn main() -> Result<(), String> {
    // Invented classes: the connecting vowel is not specified by the lemma.
    let roots = [
        "bav", "dal", "fom", "gez", "hup", "jex", "kil", "lom", "mun", "nov", "poz", "rav",
    ];
    let tables = || {
        (0_u64..).zip(roots).map(|(family, stem)| {
            let vowel = if family % 2 == 0 { 'a' } else { 'i' };
            let row = vec![
                vec![stem.to_owned()],
                vec![format!("{stem}{vowel}k")],
                vec![format!("{stem}{vowel}l")],
                vec![format!("{stem}{vowel}m")],
                vec![format!("{stem}u")],
            ];
            (family, row)
        })
    };
    let names = ["lemma", "one", "two", "three", "four"];
    let targets = [1, 2];
    let spelling = Orthography::default();
    let study = flat::questions::study(spelling, "token", &names, tables(), &targets)?;
    println!(
        "{} complete of {} before asking",
        study.bare, study.eligible
    );
    for (cell, effect) in &study.effects {
        println!("cell {cell}: {effect:?}");
    }

    // The caller knows only the citation and can answer some questions.
    // No response (or no recommendation) means no additional evidence.
    let request = study.recommendation();
    let response = match request {
        Some(3) => Some((3, "nepim")),
        Some(4) | None => None,
        _ => return Err("requested the citation or a target".into()),
    };
    let learned = flat::learn(spelling, "token", &names, tables().map(|(_, row)| row))?;
    let known = Known {
        forms: response.as_slice(),
        ..Known::default()
    };
    let forms = learned.grammar.table_cells_top1("nep", &targets, &known);
    println!("requested {request:?}, received {response:?}: {forms:?}");
    if forms.len() != targets.len() || forms.iter().any(Option::is_none) {
        return Err("missing requested form".into());
    }
    Ok(())
}
