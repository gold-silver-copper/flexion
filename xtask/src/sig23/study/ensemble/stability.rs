//! Four teaching-key omissions, with the original fit breaking ties.
use super::*;
use std::collections::BTreeMap;

const OMISSIONS: usize = 4;

// Gaps count toward a tie but cannot displace an answer.
fn plurality(primary: Option<String>, others: Vec<Option<String>>) -> Option<String> {
    let mut counts = BTreeMap::new();
    for vote in std::iter::once(primary.clone()).chain(others) {
        *counts.entry(vote).or_insert(0usize) += 1;
    }
    let best = counts.values().copied().max().unwrap_or_default();
    let mut winners = counts.into_iter().filter(|(_, count)| *count == best);
    match (winners.next(), winners.next()) {
        (Some((Some(form), _)), None) if !form.is_empty() => Some(form),
        _ => primary,
    }
}

pub(super) struct Decision {
    pub(super) answer: Option<String>,
    pub(super) omissions: Vec<Option<String>>,
}

pub(super) fn stable(
    data: &Data,
    train: &[(List, String)],
    primary: &[Option<List>],
    questions: &[TaskRow],
    full: bool,
) -> Result<Vec<Decision>, String> {
    let script = script::Script::new(&data.spelling);
    let key = |r: &TaskRow| lemma_key(script.orthography(), &r.lemma);
    let eligible: Vec<_> = data
        .train
        .iter()
        .zip(&data.folds)
        .filter_map(|(r, f)| (full || f.is_some()).then_some(r))
        .collect();
    let mut keys: Vec<_> = eligible
        .iter()
        .map(|r| key(r))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    keys.sort_by_cached_key(|k| flexion_learn::eval::hash(&format!("sig23-transfer-e71\x1f{k}")));
    if keys.len() < OMISSIONS {
        return Err("too few teaching keys for omission fits".into());
    }
    let groups: BTreeMap<_, _> = keys
        .into_iter()
        .enumerate()
        .map(|(i, k)| (k, i % OMISSIONS))
        .collect();
    let copy = |r: &TaskRow, teaching: bool| TaskRow {
        lemma: r.lemma.clone(),
        bundle: r.bundle.clone(),
        raw: r.raw.clone(),
        form: if teaching {
            r.form.clone()
        } else {
            String::new()
        },
        unencodable: teaching && r.unencodable,
    };
    let blank: Vec<_> = questions.iter().map(|r| copy(r, false)).collect();
    let held: Vec<_> = blank.iter().collect();
    let mut decisions: Vec<_> = answers(train, primary)?
        .into_iter()
        .map(|answer| Decision {
            answer,
            omissions: Vec::with_capacity(OMISSIONS),
        })
        .collect();
    for omitted in 0..OMISSIONS {
        let keep = |r: &TaskRow| groups.get(&key(r)) != Some(&omitted);
        let fit: Vec<_> = eligible
            .iter()
            .filter(|r| keep(r))
            .map(|r| copy(r, true))
            .collect();
        let report = screen(&data.spelling, &fit, &blank, false)?;
        let donors: Vec<_> = if full {
            fit.iter().collect()
        } else {
            discovery(data)
                .filter_map(|(_, r)| keep(r).then_some(r))
                .collect()
        };
        let options = lists(data, &donors, &held, &report)?;
        for (d, answer) in decisions.iter_mut().zip(answers(train, &options)?) {
            d.omissions.push(answer);
        }
    }
    for d in &mut decisions {
        d.answer = plurality(d.answer.take(), d.omissions.clone());
    }
    Ok(decisions)
}

#[cfg(test)]
mod tests {
    use super::plurality;
    #[test]
    fn only_a_unique_nonempty_winner_can_override() {
        let vote = |primary: Option<&str>, others: [Option<&str>; 4]| {
            plurality(
                primary.map(str::to_owned),
                others.into_iter().map(|s| s.map(str::to_owned)).collect(),
            )
        };
        let (a, b, c, d) = (Some("a"), Some("b"), Some("c"), Some("d"));
        assert_eq!(vote(a, [b, c, d, b]).as_deref(), b);
        assert_eq!(vote(a, [b, c, c, b]).as_deref(), a);
        assert_eq!(vote(a, [None, None, None, b]).as_deref(), a);
        assert_eq!(vote(None, [b, c, b, d]).as_deref(), b);
        assert_eq!(vote(a, [a, b, b, c]).as_deref(), a);
    }
}
