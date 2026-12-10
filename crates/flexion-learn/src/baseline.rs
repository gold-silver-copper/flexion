//! The non-neural baseline of the CoNLL–SIGMORPHON 2017 shared task (Hulden's
//! `baseline.py`), the floor a learned grammar is measured against.
//!
//! Each training pair of lemma and form is aligned by edit distance
//! (substitution 1.1, insertion and deletion 1; equal costs settled as the
//! original's arithmetic settles them, see `align`). The gaps that begin
//! either side are the prefix change, the gaps that end either side the
//! suffix change, and what lies between the stem. Every ending of the aligned
//! pair from the stem on gives a suffix rule (`en>` → `t>`), and the prefix
//! change a prefix rule (`<` → `<ge`) if the stem isn't empty. (The original
//! also teaches the change followed by each proper beginning of the form's
//! stem; only pairs that teach the bare change teach such a rule, and it gives
//! the same answer, so it never decides one.) A lemma takes the longest
//! suffix rule its end matches (the commonest output, then the longest in
//! letters), and then the commonest prefix rule its start matches; a tie left
//! goes to the rule the earliest training pair taught, as the original's
//! dictionaries order them under Python 3. A baseline is one cell's
//! (cells share nothing, so each is learned and scored alone); one no training
//! word has gives the lemma unchanged. Prefixing languages (the original's
//! reversed mode) aren't among ours.
//!
//! Aligning is quadratic, so a pair whose alignment matrix would pass
//! [`CELLS`] cells teaches nothing, and a lemma past it (aligned with itself)
//! is given back unchanged. So is the text of a pair's suffix rules (one per
//! ending), so a pair of more than [`LETTERS`] letters teaches nothing either.
//! Words holding the original's own markers (`_`, `<`, `>`) aren't answered
//! as it answers them: no dictionary headword has one, and the floor's
//! agreement with it was measured without them.

use crate::HashMap;

/// Where a lemma ends and begins, in the rules.
const END: char = '>';
const START: char = '<';

/// The most cells (lemma letters + 1 times form letters + 1) a pair is
/// aligned in: about 16 MB of memo, far past any word.
pub const CELLS: usize = 1 << 20;

/// The most letters (lemma and form together) a pair teaches from: the
/// text of its suffix rules, about their square, at most some 4 MB; far
/// past any word.
pub const LETTERS: usize = 1 << 10;

/// Whether aligning `a` with `b` takes no more than `budget` cells.
fn within(a: &str, b: &str, budget: usize) -> bool {
    let size = |w: &str| w.chars().count().saturating_add(1);
    size(a).checked_mul(size(b)).is_some_and(|c| c <= budget)
}

/// How often a rule was taught, and the first pair that taught it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Seen {
    count: u32,
    first: usize,
}

/// Lemma side → (form side → seen).
type Rules = HashMap<String, HashMap<String, Seen>>;

fn teach(rules: &mut Rules, lhs: String, rhs: String, pair: usize) {
    let seen = rules.entry(lhs).or_default().entry(rhs).or_insert(Seen {
        count: 0,
        first: pair,
    });
    seen.count = seen.count.saturating_add(1);
}

/// The baseline of one cell, learned from training pairs.
#[derive(Debug, Default)]
pub struct Baseline {
    /// Lemma end → (form end → seen).
    suffixes: Rules,
    /// Lemma start → (form start → seen).
    prefixes: Rules,
}

impl Baseline {
    /// Learn from `(lemma, form)` pairs. A pair whose alignment would pass
    /// [`CELLS`] cells, or of more than [`LETTERS`] letters, teaches nothing.
    pub fn learn<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Baseline {
        Baseline::learn_within(pairs, CELLS, LETTERS)
    }

    fn learn_within<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
        budget: usize,
        letters: usize,
    ) -> Baseline {
        let mut rules = Baseline::default();
        for (pair, (lemma, form)) in pairs.into_iter().enumerate() {
            let long = lemma.chars().count().saturating_add(form.chars().count()) > letters;
            if long || !within(lemma, form, budget) {
                continue;
            }
            let (a, f) = align(lemma, form);
            let n = a.len();
            let gaps = |side: &[Option<char>], rev: bool| {
                let run = |c: &&Option<char>| c.is_none();
                if rev {
                    side.iter().rev().take_while(run).count()
                } else {
                    side.iter().take_while(run).count()
                }
            };
            // The stem: from past the leading gaps to before the trailing ones.
            let begin = gaps(&a, false).max(gaps(&f, false));
            let end = n.saturating_sub(gaps(&a, true).max(gaps(&f, true)));
            let text = |side: &[Option<char>], from: usize, to: usize| -> String {
                side.get(from..to)
                    .unwrap_or_default()
                    .iter()
                    .flatten()
                    .collect()
            };
            for i in begin.min(end)..=n {
                let lhs = format!("{}{END}", text(&a, i, n));
                let rhs = format!("{}{END}", text(&f, i, n));
                teach(&mut rules.suffixes, lhs, rhs, pair);
            }
            if begin < end {
                let (pa, pf) = (text(&a, 0, begin), text(&f, 0, begin));
                teach(
                    &mut rules.prefixes,
                    format!("{START}{pa}"),
                    format!("{START}{pf}"),
                    pair,
                );
            }
        }
        rules
    }

    /// The cell's form for `lemma`: the lemma itself if aligning it with
    /// itself would pass [`CELLS`] cells.
    pub fn inflect(&self, lemma: &str) -> String {
        self.inflect_within(lemma, CELLS)
    }

    fn inflect_within(&self, lemma: &str, budget: usize) -> String {
        if self.suffixes.is_empty() || !within(lemma, lemma, budget) {
            return lemma.to_string();
        }
        let word = format!("{lemma}{END}");
        // The longest matching lemma end; its commonest, then longest, output.
        let suffixed = word
            .char_indices()
            .filter_map(|(i, _)| Some((i, self.suffixes.get(word.get(i..)?)?)))
            .next()
            .and_then(|(i, outputs)| {
                let (rhs, _) = outputs.iter().max_by(|a, b| {
                    a.1.count
                        .cmp(&b.1.count)
                        .then(a.0.chars().count().cmp(&b.0.chars().count()))
                        .then(b.1.first.cmp(&a.1.first))
                        .then(b.0.cmp(a.0))
                })?;
                Some(format!("{}{rhs}", word.get(..i)?))
            })
            .unwrap_or(word);
        // The commonest matching prefix rule.
        let word = format!("{START}{suffixed}");
        let prefixed = word
            .char_indices()
            .map(|(i, c)| i + c.len_utf8())
            .filter_map(|end| {
                let lhs = word.get(..end)?;
                Some(
                    self.prefixes
                        .get(lhs)?
                        .iter()
                        .map(move |(rhs, n)| ((lhs, rhs.as_str()), n)),
                )
            })
            .flatten()
            .max_by(|a, b| {
                a.1.count
                    .cmp(&b.1.count)
                    .then(b.1.first.cmp(&a.1.first))
                    .then(b.0.cmp(&a.0))
            })
            .and_then(|((lhs, rhs), _)| Some(format!("{rhs}{}", word.get(lhs.len()..)?)))
            .unwrap_or_else(|| word.clone());
        prefixed
            .chars()
            .filter(|&c| c != START && c != END)
            .collect()
    }
}

/// One column of an alignment: a letter of each word, of the form's only, or
/// of the lemma's only.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    Both,
    Inserted,
    Deleted,
}

/// `a` and `b` aligned by edit distance (substitution 1.1, insertion and
/// deletion 1): the two sides, a gap as `None`.
///
/// Of equal-cost alignments this picks the original's, which its arithmetic
/// decides: a memoised recursion from the start that adds the costs as
/// floating-point numbers, remembers for each pair of remainders what it cost
/// past the cost it was first reached at, and takes the first of substitution,
/// insertion and deletion whose total is least. Exact costs align many pairs
/// otherwise (rounding makes some equal totals unequal) and change a few
/// answers. The recursion runs on a stack of its own, as one long word would
/// nest it a million deep.
fn align(a: &str, b: &str) -> (Vec<Option<char>>, Vec<Option<char>>) {
    struct Frame {
        i: usize,
        j: usize,
        cost: f64,
        next: usize,
        best: Option<(f64, Step)>,
    }
    const STEPS: [Step; 3] = [Step::Both, Step::Inserted, Step::Deleted];
    let (x, y): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (n, m) = (x.len(), y.len());
    let width = m + 1;
    // Per remainder: its cost past the cost first met at, and its first step.
    let mut memo: Vec<Option<(f64, Step)>> = vec![None; (n + 1) * width];
    let mut stack = vec![Frame {
        i: 0,
        j: 0,
        cost: 0.0,
        next: 0,
        best: None,
    }];
    // The total the last finished frame returned.
    let mut back = 0.0;
    while let Some(mut f) = stack.pop() {
        let at = f.i * width + f.j;
        if f.next == 0 {
            if let Some(&Some((rest, _))) = memo.get(at) {
                back = f.cost + rest;
                continue;
            }
            if f.i == n || f.j == m {
                // The rest all insertions, or all deletions.
                let left = u32::try_from(n - f.i + m - f.j).map_or(f64::MAX, f64::from);
                let rest = (f.cost + left) - f.cost;
                let step = if f.i == n {
                    Step::Inserted
                } else {
                    Step::Deleted
                };
                if let Some(slot) = memo.get_mut(at) {
                    *slot = Some((rest, step));
                }
                back = f.cost + rest;
                continue;
            }
        } else if let Some(&step) = STEPS.get(f.next - 1)
            && f.best.is_none_or(|(best, _)| back < best)
        {
            f.best = Some((back, step));
        }
        if let Some(&step) = STEPS.get(f.next) {
            let (i, j, cost) = match step {
                Step::Both if x.get(f.i) == y.get(f.j) => (f.i + 1, f.j + 1, f.cost),
                Step::Both => (f.i + 1, f.j + 1, f.cost + 1.1),
                Step::Inserted => (f.i, f.j + 1, f.cost + 1.0),
                Step::Deleted => (f.i + 1, f.j, f.cost + 1.0),
            };
            f.next += 1;
            stack.push(f);
            stack.push(Frame {
                i,
                j,
                cost,
                next: 0,
                best: None,
            });
        } else {
            let (total, step) = f.best.unwrap_or((f.cost, Step::Both));
            let rest = total - f.cost;
            if let Some(slot) = memo.get_mut(at) {
                *slot = Some((rest, step));
            }
            back = f.cost + rest;
        }
    }
    let (mut i, mut j) = (0, 0);
    let (mut l, mut r) = (Vec::new(), Vec::new());
    while i < n || j < m {
        let step = memo.get(i * width + j).copied().flatten().map(|(_, s)| s);
        match step {
            Some(Step::Both) if i < n && j < m => {
                l.push(x.get(i).copied());
                r.push(y.get(j).copied());
                (i, j) = (i + 1, j + 1);
            }
            _ if j < m && (i == n || step == Some(Step::Inserted)) => {
                l.push(None);
                r.push(y.get(j).copied());
                j += 1;
            }
            _ => {
                l.push(x.get(i).copied());
                r.push(None);
                i += 1;
            }
        }
    }
    (l, r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_suffix_and_prefix_rules() {
        let b = Baseline::learn([
            ("schielen", "geschielt"),
            ("machen", "gemacht"),
            ("sagen", "gesagt"),
        ]);
        assert_eq!(b.inflect("lachen"), "gelacht");
        // A cell nothing was learned for gives the lemma.
        assert_eq!(Baseline::learn([]).inflect("lachen"), "lachen");
    }

    // The answers below are the reference baseline.py's on the same pairs.
    #[test]
    fn edges_are_cut_at_gaps_as_the_original_aligns() {
        // `p` against `b` is a substitution, not a gap: stem, not prefix.
        let b = Baseline::learn([("pa", "ba")]);
        assert_eq!(
            (b.inflect("pi"), b.inflect("pa")),
            ("pi".into(), "ba".into())
        );
        // Of equal-cost alignments the original's float sums pick
        // `a__ch_įʼ`, not `a__chį_ʼ`, which would teach `ʼ>` → `ąʼ>`.
        let b = Baseline::learn([("achįʼ", "azhchąąʼ")]);
        assert_eq!(b.inflect("xʼ"), "xʼ");
        // An empty lemma: its gaps both begin and end the pair, which is
        // all suffix (`>` → `ab>`).
        let b = Baseline::learn([("", "ab")]);
        assert_eq!(b.inflect("q"), "qab");
    }

    #[test]
    fn ties_go_to_more_letters_then_the_earlier_pair() {
        // `bcde>` has more letters than `ééé>`, though fewer bytes.
        let b = Baseline::learn([("ta", "tééé"), ("ma", "mbcde")]);
        assert_eq!(b.inflect("pa"), "pbcde");
        let b = Baseline::learn([("ta", "tbc"), ("ma", "mde")]);
        assert_eq!(b.inflect("pa"), "pbc");
        let b = Baseline::learn([("ma", "mde"), ("ta", "tbc")]);
        assert_eq!(b.inflect("pa"), "pde");
        // Prefix rules too: `<` → `<x`, `<y` and `<` once each.
        let b = Baseline::learn([("a", "xa"), ("b", "yb"), ("kat", "katzzz")]);
        assert_eq!(b.inflect("c"), "xc");
        let b = Baseline::learn([("b", "yb"), ("a", "xa"), ("kat", "katzzz")]);
        assert_eq!(b.inflect("c"), "yc");
    }

    #[test]
    fn words_past_the_cell_budget_are_not_aligned() {
        // 3 × 4 cells fit in 100; 11 × 12 don't.
        const BUDGET: usize = 100;
        let long = ("abcdefghij", "abcdefghijs");
        let b = Baseline::learn_within([("ab", "abs"), long], BUDGET, LETTERS);
        let short = Baseline::learn_within([("ab", "abs")], BUDGET, LETTERS);
        assert_eq!((b.suffixes, b.prefixes), (short.suffixes, short.prefixes));
        let b = Baseline::learn_within([long], BUDGET, LETTERS);
        assert!(b.suffixes.is_empty() && b.prefixes.is_empty());
        // The form counts as the lemma does: 2 × 51 cells don't fit either.
        let form = "a".repeat(50);
        let b = Baseline::learn_within([("a", form.as_str())], BUDGET, LETTERS);
        assert!(b.suffixes.is_empty() && b.prefixes.is_empty());
        // A lemma past it is given back as it is.
        let b = Baseline::learn([("ab", "abs")]);
        assert_eq!(b.inflect_within("cd", BUDGET), "cds");
        assert_eq!(b.inflect_within("abcdefghij", BUDGET), "abcdefghij");
        assert_eq!(b.inflect("abcdefghij"), "abcdefghijs");
        // Exactly on the limits: 2 × 3 cells learned in 6, 2 × 2 asked in 4.
        let b = Baseline::learn_within([("a", "ab")], 6, LETTERS);
        assert_eq!(b.inflect_within("a", 4), "ab");
    }

    #[test]
    fn a_pair_past_the_letter_limit_teaches_nothing() {
        // An empty lemma and a long form fit in few cells, but would teach
        // one suffix rule per letter, their text the square of them.
        let form = "b".repeat(11);
        let b = Baseline::learn_within([("", form.as_str())], CELLS, 10);
        assert!(b.suffixes.is_empty() && b.prefixes.is_empty());
        // Up to the limit, it teaches.
        let b = Baseline::learn_within([("", &form[1..])], CELLS, 10);
        assert_eq!(b.inflect("q"), format!("q{}", &form[1..]));
    }
}
