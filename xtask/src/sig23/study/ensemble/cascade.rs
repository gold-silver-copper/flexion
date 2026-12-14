//! Ordered transformation learning on evolving spellings. An alignment proposes
//! edits; the learner scores their actual effects on all matching training
//! words, including correct words and those that proposed different edits.
//! Each row takes at most one correction per stage. The next stage realigns
//! the changed words from scratch, keeping the original lemma for guards.
//!
//! Training order breaks ties. Ordered maps enumerate transformations, and
//! hash tables are only lookup caches. Test words never vote or enter these
//! caches: replaying a stage on one query cannot affect any other prediction.

use super::{Row, Word};
use std::collections::{BTreeMap, BinaryHeap, HashMap};

// Variant order is part of the proposal tie-break. Only edge-relative
// sites permit insertions: First/Last always search for a nonempty pattern.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Site {
    Right(usize),
    Left(usize),
    Last,
    First,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Pattern(Site, Word);

impl Pattern {
    fn find(&self, w: &[char]) -> Option<usize> {
        let n = self.1.len();
        let i = match self.0 {
            Site::Right(k) => w.len().checked_sub(k + n)?,
            Site::Left(k) => k,
            Site::First => return w.windows(n).position(|s| s == self.1),
            Site::Last => return w.windows(n).rposition(|s| s == self.1),
        };
        w.get(i..i + n).filter(|s| *s == self.1).map(|_| i)
    }
}

#[allow(
    clippy::indexing_slicing,
    reason = "Pattern::find checked the entire replaced span in this spelling"
)]
fn rewrite(w: &[char], i: usize, n: usize, replacement: &[char], out: &mut Word) {
    out.clear();
    out.extend_from_slice(&w[..i]);
    out.extend_from_slice(replacement);
    out.extend_from_slice(&w[i + n..]);
}

// Prefer unbroken error runs on edit-distance ties. A substitution costs
// slightly less than opening a deletion and an insertion at different sites.
#[allow(
    clippy::indexing_slicing,
    reason = "DP spans both closed prefix ranges; traceback steps consume only existing characters"
)]
fn propose(x: &[char], y: &[char], mut emit: impl FnMut(Pattern, Word)) {
    let mut suggest = |i: usize, j: usize, a: usize, b: usize| {
        if x[i..j] == y[a..b] {
            return;
        }
        let mut at = |site| emit(Pattern(site, x[i..j].to_vec()), y[a..b].to_vec());
        if x.len() - j <= 4 || x.len() - j <= i {
            at(Site::Right(x.len() - j));
        }
        if i <= 4 || i < x.len() - j {
            at(Site::Left(i));
        }
        if j > i && i > 0 && j < x.len() {
            let pattern = Pattern(Site::Last, x[i..j].to_vec());
            if pattern.find(x) == Some(i) {
                at(Site::Last);
            }
            if Pattern(Site::First, pattern.1).find(x) == Some(i) {
                at(Site::First);
            }
        }
    };
    let stride = y.len() + 1;
    let mut dp = vec![(0usize, 0u8); (x.len() + 1) * stride];
    for i in 0..=x.len() {
        for j in 0..=y.len() {
            let t = i * stride + j;
            if t == 0 {
                continue;
            }
            let cost = |k: usize| dp[k].0 + 16 + usize::from(dp[k].1 == 0);
            let mut best = (usize::MAX, 0);
            if i > 0 && j > 0 {
                let k = t - stride - 1;
                best = if x[i - 1] == y[j - 1] {
                    (dp[k].0, 0)
                } else {
                    (cost(k), 1)
                };
            }
            if i > 0 {
                best = best.min((cost(t - stride), 2));
            }
            if j > 0 {
                best = best.min((cost(t - 1), 3));
            }
            dp[t] = best;
        }
    }
    let (mut i, mut j) = (x.len(), y.len());
    while i + j > 0 {
        if dp[i * stride + j].1 == 0 {
            i -= 1;
            j -= 1;
            continue;
        }
        let (end, target) = (i, j);
        while dp[i * stride + j].1 != 0 {
            match dp[i * stride + j].1 {
                1 => {
                    i -= 1;
                    j -= 1;
                }
                2 => i -= 1,
                _ => j -= 1,
            }
        }
        suggest(i, end, j, target);
        // Share edge material even if neighbouring edits fuse in the
        // alignment. Subsequent rounds can repair a new stem/affix junction.
        if end == x.len() && target == y.len() {
            for n in 1..=(target - j).min(2) {
                suggest(end, end, target - n, target);
            }
            if end > i && target > j {
                suggest(i, end, target, target);
            }
        }
        if i == 0 && j == 0 {
            for n in 1..=target.min(2) {
                suggest(0, 0, 0, n);
            }
            if end > 0 && target > 0 {
                suggest(0, end, 0, 0);
            }
        }
    }
    // An affix may contain accidental matches. Include the whole residual
    // edge when there is an unchanged stem on the opposite side.
    let left = x.iter().zip(y).take_while(|(a, b)| a == b).count();
    let right = x
        .iter()
        .rev()
        .zip(y.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    if left >= 2 {
        suggest(left, x.len(), left, y.len());
    }
    if right >= 2 {
        suggest(0, x.len() - right, 0, y.len() - right);
    }
}

#[allow(
    clippy::indexing_slicing,
    reason = "matching ends are nonempty and the scratch row has one cell per target prefix"
)]
fn distance(mut x: &[char], mut y: &[char], line: &mut Vec<usize>) -> usize {
    while !x.is_empty() && x.first() == y.first() {
        x = &x[1..];
        y = &y[1..];
    }
    while !x.is_empty() && x.last() == y.last() {
        x = &x[..x.len() - 1];
        y = &y[..y.len() - 1];
    }
    if x.is_empty() || y.is_empty() {
        return x.len() + y.len();
    }
    line.clear();
    line.extend(0..=y.len());
    for (i, a) in x.iter().enumerate() {
        let mut diag = i;
        line[0] = i + 1;
        for (j, b) in y.iter().enumerate() {
            let prev = line[j + 1];
            line[j + 1] = (diag + usize::from(a != b)).min(1 + prev.min(line[j]));
            diag = prev;
        }
    }
    line[y.len()]
}

fn requests(b: &str) -> Vec<String> {
    let mut depth = 0;
    let atoms: Vec<_> = b
        .split(|c| {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => (),
            }
            c == ';' && depth == 0
        })
        .collect();
    let mut keys = vec![String::new(), format!("={b}")];
    for (j, a) in atoms.iter().enumerate() {
        keys.push(format!("+{a}"));
        for p in atoms.iter().take(j) {
            keys.push(format!("&{p};{a}"));
        }
    }
    keys.sort_unstable();
    keys.dedup();
    keys
}

// The guard can see the current local environment, including material
// written in a previous round, or consult the original lemma after an edge
// has been stripped. Character values occupy 21 bits; zero denotes boundary.
fn contexts(x: &[char], w: &[char], i: usize, n: usize) -> [u64; 17] {
    let get = |s: &[char], k: usize| s.get(k).map_or(0, |&c: &char| c as u64 + 1);
    let l = |k| get(w, i.wrapping_sub(k));
    let r = |k: usize| get(w, i + n + k);
    let e = |k| get(x, x.len().wrapping_sub(k));
    let pair = |a: u64, b: u64| (a << 21) | b;
    [
        0,
        l(1),
        r(0),
        l(2),
        r(1),
        pair(l(2), l(1)),
        pair(r(0), r(1)),
        pair(l(1), r(0)),
        e(1),
        e(2),
        e(3),
        pair(e(2), e(1)),
        get(x, 0),
        pair(get(x, 0), get(x, 1)),
        l(3),
        r(2),
        pair(e(3), e(2)),
    ]
}

#[derive(Clone, Copy, Default)]
struct Score {
    gain: i32,
    wins: usize,
}

impl Score {
    fn add(&mut self, change: i32) {
        self.gain += change;
        self.wins += usize::from(change > 0);
    }
    fn rank(self, guarded: bool) -> i32 {
        if self.wins < 2 {
            0
        } else {
            self.gain - if guarded { 8 } else { 5 }
        }
    }
}

struct Rule {
    pattern: Pattern,
    write: Word,
    request: usize,
    guard: (usize, u64),
    hits: Vec<(usize, i32)>,
}

impl Rule {
    #[allow(
        clippy::indexing_slicing,
        reason = "hits and taken share the current training row enumeration"
    )]
    fn score(&self, taken: &[bool]) -> i32 {
        let mut score = Score::default();
        for &(row, gain) in &self.hits {
            if !taken[row] {
                score.add(gain);
            }
        }
        score.rank(self.guard.0 != 0)
    }
}

// One vote per (pattern, replacement, row), even when several alignment
// paths of proposal generation suggest the same operation.
type Votes = BTreeMap<Pattern, BTreeMap<Word, Vec<usize>>>;

#[allow(
    clippy::indexing_slicing,
    reason = "postings index parallel training arrays; request and context IDs come from dense interners"
)]
fn induce(train: &[&Row], words: &[Word], keys: &[Vec<usize>], groups: usize) -> Vec<Rule> {
    let mut votes = Votes::new();
    let mut line = Vec::new();
    let mut errors = Vec::new();
    for (id, (row, word)) in train.iter().zip(words).enumerate() {
        errors.push(distance(word, &row.y, &mut line));
        if word != &row.y {
            propose(word, &row.y, |pattern, write| {
                let ids = votes.entry(pattern).or_default().entry(write).or_default();
                if ids.last() != Some(&id) {
                    ids.push(id);
                }
            });
        }
    }
    let mut rules = Vec::new();
    let mut positions = vec![0; train.len()];
    let mut postings = vec![Vec::new(); groups];
    let mut support = vec![0usize; groups];
    let mut touched = Vec::new();
    let mut out = Word::new();
    // Delta is valid for one (pattern, replacement) epoch. Encoded guards
    // depend on the matched site, so they are reusable across replacements
    // but must be invalidated whenever the pattern changes.
    let mut delta = vec![(0usize, 0i32); train.len()];
    let mut epoch = 0;
    let mut codes = HashMap::<(usize, u64), usize>::new();
    let mut guards = Vec::new();
    let mut stats = Vec::<Score>::new();
    let mut encoded = vec![[0usize; 17]; train.len()];
    let mut ready = vec![false; train.len()];
    let mut seen = Vec::new();
    let mut relevant = vec![false; groups];
    for (pattern, mut outputs) in votes {
        outputs.retain(|_, rows| rows.len() >= 2);
        if outputs.is_empty() {
            continue;
        }
        // Build posting lists only for requests for which there is an
        // actual alternative. Reuse the match across competing mutations.
        for rows in outputs.values() {
            for &id in rows {
                for &key in &keys[id] {
                    relevant[key] = true;
                }
            }
        }
        let n = pattern.1.len();
        ready.fill(false);
        for (id, w) in words.iter().enumerate() {
            if let Some(pos) = pattern.find(w) {
                positions[id] = pos;
                for &key in &keys[id] {
                    if relevant[key] {
                        postings[key].push(id);
                    }
                }
            }
        }
        for (write, rows) in outputs {
            epoch += 1;
            for id in rows {
                for &key in &keys[id] {
                    if support[key] == 0 {
                        touched.push(key);
                    }
                    support[key] += 1;
                }
            }
            // Equivalent posting lists keep the first request in traversal
            // order, even when the requests could diverge on unseen words.
            let mut distinct = std::collections::HashSet::new();
            for key in touched.drain(..) {
                let count = std::mem::take(&mut support[key]);
                let matches = &postings[key];
                if count < 2 || matches.len() > count * 16 || !distinct.insert(matches.as_slice()) {
                    continue;
                }
                let mut total = Score::default();
                for &id in matches {
                    let row = train[id];
                    let w = &words[id];
                    let pos = positions[id];
                    if delta[id].0 != epoch {
                        rewrite(w, pos, n, &write, &mut out);
                        let before = errors[id];
                        let after = distance(&out, &row.y, &mut line);
                        let change = 5 * (before as i32 - after as i32).clamp(-4, 4)
                            + 6 * i32::from(after == 0)
                            - 8 * i32::from(before == 0)
                            - i32::from(before == after);
                        delta[id] = (epoch, change);
                    }
                    total.add(delta[id].1);
                }
                if total.wins < 2 {
                    continue;
                }
                let mut best = total.rank(false);
                let mut guard = (0, 0);
                if total.wins < matches.len() {
                    for &id in matches {
                        if !ready[id] {
                            let features = contexts(&train[id].x, &words[id], positions[id], n);
                            for (kind, value) in features.iter().copied().enumerate().skip(1) {
                                let candidate = (kind, value);
                                encoded[id][kind] = *codes.entry(candidate).or_insert_with(|| {
                                    guards.push(candidate);
                                    stats.push(Score::default());
                                    guards.len() - 1
                                });
                            }
                            ready[id] = true;
                        }
                        for &code in &encoded[id][1..] {
                            let score = &mut stats[code];
                            if score.wins == 0 && score.gain == 0 {
                                seen.push(code);
                            }
                            score.add(delta[id].1);
                        }
                    }
                    // Strict improvement only: tied contexts prefer the earliest
                    // in a fixed row/feature traversal, never hash iteration.
                    for code in seen.drain(..) {
                        let rank = std::mem::take(&mut stats[code]).rank(true);
                        if rank > best {
                            best = rank;
                            guard = guards[code];
                        }
                    }
                }
                if best > 0 {
                    let hits = matches
                        .iter()
                        .copied()
                        .filter(|&id| {
                            guard.0 == 0
                                || contexts(&train[id].x, &words[id], positions[id], n)[guard.0]
                                    == guard.1
                        })
                        .map(|id| (id, delta[id].1))
                        .collect();
                    rules.push(Rule {
                        pattern: pattern.clone(),
                        write: write.clone(),
                        request: key,
                        guard,
                        hits,
                    });
                }
            }
        }
        for (flag, list) in relevant.iter_mut().zip(&mut postings) {
            *flag = false;
            list.clear();
        }
    }
    rules
}

pub(super) fn fit(train: &[&Row], test: &[Row]) -> Vec<Word> {
    run(train, test, 9)
}

#[allow(
    clippy::indexing_slicing,
    clippy::expect_used,
    reason = "heap indices enumerate this stage’s rules; hits and queries index their own parallel arrays; only untouched hits are replayed"
)]
fn run(train: &[&Row], test: &[Row], stages: usize) -> Vec<Word> {
    let mut dict = BTreeMap::new();
    let keys: Vec<Vec<_>> = train
        .iter()
        .map(|row| {
            requests(&row.b)
                .into_iter()
                .map(|key| {
                    let next = dict.len();
                    *dict.entry(key).or_insert(next)
                })
                .collect()
        })
        .collect();
    let queries: Vec<Vec<_>> = test
        .iter()
        .map(|row| {
            requests(&row.b)
                .iter()
                .filter_map(|key| dict.get(key).copied())
                .collect()
        })
        .collect();
    let mut words: Vec<_> = train.iter().map(|r| r.x.clone()).collect();
    let mut result: Vec<_> = test.iter().map(|r| r.x.clone()).collect();
    let mut out = Word::new();
    for _ in 0..stages {
        let rules = induce(train, &words, &keys, dict.len());
        let mut taken = vec![false; words.len()];
        let mut applied = vec![false; test.len()];
        let mut queue = BinaryHeap::new();
        for (id, rule) in rules.iter().enumerate() {
            queue.push((rule.score(&taken), std::cmp::Reverse(id)));
        }
        // Rescore stale proposals before committing; later exceptions may
        // only claim examples not already consumed in this stage. A rule
        // can gain by losing negative hits; accept increases immediately
        // rather than rebuilding the queue for an exact global maximum.
        while let Some((old, index)) = queue.pop() {
            let rule = &rules[index.0];
            let gain = rule.score(&taken);
            if gain <= 0 {
                continue;
            }
            if gain < old {
                queue.push((gain, index));
                continue;
            }
            let n = rule.pattern.1.len();
            for &(id, _) in &rule.hits {
                if !taken[id] {
                    let w = &mut words[id];
                    let pos = rule
                        .pattern
                        .find(w)
                        .expect("untaken hit still has its stage-start spelling");
                    rewrite(w, pos, n, &rule.write, &mut out);
                    std::mem::swap(w, &mut out);
                    taken[id] = true;
                }
            }
            for (id, w) in result.iter_mut().enumerate() {
                if applied[id] || !queries[id].contains(&rule.request) {
                    continue;
                }
                if let Some(pos) = rule.pattern.find(w) {
                    let (kind, value) = rule.guard;
                    if contexts(&test[id].x, w, pos, n)[kind] == value {
                        rewrite(w, pos, n, &rule.write, &mut out);
                        std::mem::swap(w, &mut out);
                        applied[id] = true;
                    }
                }
            }
        }
        if !taken.contains(&true) {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(s: &str) -> Word {
        s.chars().collect()
    }

    fn row(x: &str, b: &str, y: &str) -> Row {
        Row {
            x: word(x),
            b: b.to_owned(),
            y: word(y),
        }
    }

    #[test]
    fn successive_stages_preserve_the_previous_rewrite() {
        let rows = [row("abc", "A", "pabczz"), row("defgh", "A", "pdefghzz")];
        let train: Vec<_> = rows.iter().collect();
        let test = [row("αβγδ", "A", "")];
        // Appending two letters makes a larger distance gain than adding
        // the prefix. Both rules match, but only one may fire per stage.
        assert_eq!(run(&train, &test, 1), [word("αβγδzz")]);
        assert_eq!(run(&train, &test, 2), [word("pαβγδzz")]);
        assert_eq!(fit(&train, &test), run(&train, &test, 2));
    }

    #[test]
    fn queries_are_independent_of_order_duplicates_and_reference_fields() {
        let rows = [
            row("abc", "A", "abcz"),
            row("defgh", "A", "defghz"),
            row("abc", "B", "abcq"),
            row("defgh", "B", "defghq"),
        ];
        let train: Vec<_> = rows.iter().collect();
        let a = row("stem", "A", "");
        let b = row("stem", "B", "");
        let alone_a = fit(&train, std::slice::from_ref(&a));
        let alone_b = fit(&train, std::slice::from_ref(&b));
        assert_eq!(alone_a, [word("stemz")]);
        assert_eq!(alone_b, [word("stemq")]);
        let batch = [b, row("stem", "A", "stemq"), row("stem", "B", "stemz"), a];
        let expected: Vec<_> = alone_b
            .iter()
            .chain(&alone_a)
            .cycle()
            .take(batch.len())
            .cloned()
            .collect();
        let first = fit(&train, &batch);
        assert_eq!(first, expected);
        assert_eq!(fit(&train, &batch), first);
    }

    #[test]
    fn a_single_supporting_row_cannot_license_a_rewrite() {
        let only = row("ab", "A", "abzz");
        let query = [row("cd", "A", "")];
        assert_eq!(fit(&[&only], &query), [word("cd")]);
        assert_eq!(fit(&[], &query), [word("cd")]);
    }
}
