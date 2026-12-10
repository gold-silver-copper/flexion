//! An outside yardstick: Albright & Hayes's (2003) English nonce verbs with
//! speakers' answers (`xtask nonce`). The SIGMORPHON 2023 scorer is
//! `sig23`.

use flexion_train::cells::Cells;
use flexion_train::corpus::Corpus;
use flexion_train::spec::Language;
use flexion_train::{choose, script};
use std::path::Path;

/// `cargo xtask nonce english <file>`: the English verb grammar's
/// probability for each past form of Albright & Hayes's (2003) nonce verbs
/// against speakers' production probabilities and ratings (Pearson and
/// Spearman), regular and irregular pasts apart, as their Table 4 reports
/// them. The file: `stem, past, regular (1/0), production probability, mean
/// rating`, tab-separated, `#` lines aside. The grammar learns from every
/// dictionary verb.
pub fn nonce(lang: &Language, corpus: &Corpus, file: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let part = (lang.parts.iter())
        .find(|p| p.name == "verb")
        .ok_or("no verbs")?;
    let cells = Cells::new(lang, part)?;
    let past = cells
        .match_tags(&["past".to_string()], &|_| true)
        .into_iter()
        .next()
        .ok_or("no past cell")?;
    let script = script::Script::new(&lang.spelling);
    let settings = choose::Settings::default();
    let all = corpus.all(flexion_train::eval::TEST);
    let marks = flexion_train::marks(lang, &script.orthography(), &all, settings)?;
    let learned = flexion_train::learn_part(
        lang,
        part,
        &all,
        script.orthography(),
        marks.as_ref(),
        settings,
    )?;
    let g = &learned.grammar;
    // (regular, ours, production, rating)
    let mut points: Vec<(bool, f64, f64, f64)> = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let (Some(stem), Some(form), Some(regular), Some(prod), Some(rating)) =
            (f.first(), f.get(1), f.get(2), f.get(3), f.get(4))
        else {
            continue;
        };
        let c = g.candidates(stem, past, &flexion::Known::default());
        let ours: f32 = c
            .iter()
            .filter(|c| c.form == *form)
            .map(|c| c.probability)
            .sum();
        let parse = |s: &str| {
            s.parse::<f64>()
                .map_err(|_| format!("bad number in {line}"))
        };
        points.push((
            *regular == "1",
            f64::from(ours),
            parse(prod)?,
            parse(rating)?,
        ));
    }
    for (name, regular) in [("regular", true), ("irregular", false)] {
        let p: Vec<&(bool, f64, f64, f64)> = points.iter().filter(|x| x.0 == regular).collect();
        let ours: Vec<f64> = p.iter().map(|x| x.1).collect();
        let prod: Vec<f64> = p.iter().map(|x| x.2).collect();
        let rating: Vec<f64> = p.iter().map(|x| x.3).collect();
        println!(
            "{name} pasts ({}): with production probability r = {:.3}, ρ = {:.3}; with ratings r = {:.3}, ρ = {:.3}",
            p.len(),
            pearson(&ours, &prod),
            pearson(&ranks(&ours), &ranks(&prod)),
            pearson(&ours, &rating),
            pearson(&ranks(&ours), &ranks(&rating)),
        );
    }
    Ok(())
}

fn pearson(x: &[f64], y: &[f64]) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let n = x.len().min(y.len()).max(1) as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (a, b) in x.iter().zip(y) {
        sxy += (a - mx) * (b - my);
        sxx += (a - mx) * (a - mx);
        syy += (b - my) * (b - my);
    }
    if sxx > 0.0 && syy > 0.0 {
        sxy / (sxx * syy).sqrt()
    } else {
        0.0
    }
}

/// Ranks, ties sharing their mean rank.
fn ranks(x: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..x.len()).collect();
    order.sort_by(|&a, &b| {
        let (p, q) = (
            x.get(a).copied().unwrap_or(0.0),
            x.get(b).copied().unwrap_or(0.0),
        );
        p.total_cmp(&q)
    });
    let mut out = vec![0.0; x.len()];
    let mut i = 0;
    while i < order.len() {
        let value = |k: usize| order.get(k).and_then(|&o| x.get(o)).copied();
        let mut j = i;
        while j + 1 < order.len() && value(j + 1) == value(i) {
            j += 1;
        }
        #[allow(clippy::cast_precision_loss)]
        let mean = (i + j) as f64 / 2.0 + 1.0;
        for k in i..=j {
            if let Some(slot) = order.get(k).and_then(|&o| out.get_mut(o)) {
                *slot = mean;
            }
        }
        i = j + 1;
    }
    out
}
