//! Relations between cells: the cell each cell's form is best told from (a
//! tree on the lemma's cell: Cotterell et al.'s spanning tree of a
//! paradigm's implicative structure), and how the end of that form changes,
//! read off its ending (Latin `amāvī` → `amāvistī`).

use crate::HashMap;
use crate::choose::{self, Settings};
use crate::genealogy::{self, Decision, Stage};
use flexion::Relation;
use std::borrow::Cow;

/// The words a pair of cells is scored on, at most: those with the most
/// forms.
const SAMPLE: usize = 3000;
/// The fewest words a change of an ending is learned from.
const MIN_WORDS: usize = 2;
/// The most letters a change reaches past the shared run, at each edge.
const EDGE: usize = 3;

/// The letters each class letter of the harmony laws stands for (`A`: `a`,
/// `ä`).
pub type Classes = [(char, Vec<char>)];

/// The most ways a new ending is written in class letters, tried.
const SPELLINGS: usize = 32;
/// The most ways a source ending is written in class letters, tried.
const OLD_SPELLINGS: usize = 8;

/// A form's last two letters, the last first: the ending a source's change
/// is chosen on when cells are scored.
type End = [Option<char>; 2];

/// Per cell but the root, the relation telling it from another cell's form.
/// `forms`: per word, per cell, its usual form's letters. With `laws` (the
/// grammar's, and their class letters), a change is said through them, as
/// the grammar makes its forms (see [`flexion::Relation::apply`]).
pub fn learn<'s>(
    forms: &[Vec<Option<&str>>],
    cells: usize,
    root: usize,
    settings: Settings,
    laws: Option<(&sound_law::Program<'_>, &Classes)>,
) -> Vec<Relation<'s>> {
    // The words with the most forms, to score pairs of cells on.
    let mut sample: Vec<&Vec<Option<&str>>> = forms.iter().collect();
    sample.sort_by_key(|f| std::cmp::Reverse(f.iter().flatten().count()));
    sample.truncate(SAMPLE);
    // Their forms' letters, read once: every pair of cells is scored on them.
    let letters: Vec<Vec<Option<Vec<char>>>> = sample
        .iter()
        .map(|f| f.iter().map(|a| a.map(|a| a.chars().collect())).collect())
        .collect();
    // How well cell `s`'s form tells cell `c`'s, on words it wasn't read
    // from: the changes after each source's last two letters read off one
    // half of the words, the commonest of them tried on the other half; of
    // equal counts, the source telling more words' forms as they are.
    let score = |s: usize, c: usize| -> ((usize, usize), usize) {
        let pairs: Vec<(&[char], Change<'_>)> = letters
            .iter()
            .filter_map(|w| Some((w.get(s)?.as_deref()?, w.get(c)?.as_deref()?)))
            .map(|(a, b)| (a, change_slices(a, b)))
            .collect();
        let end = |a: &[char]| -> End {
            let mut back = a.iter().rev().copied();
            [back.next(), back.next()]
        };
        let mut counts: HashMap<(End, Change<'_>), usize> = HashMap::default();
        let mut overall: HashMap<Change<'_>, usize> = HashMap::default();
        for &(a, ch) in pairs.iter().step_by(2) {
            *counts.entry((end(a), ch)).or_default() += 1;
            *overall.entry(ch).or_default() += 1;
        }
        let mut best: HashMap<End, (usize, Change<'_>)> = HashMap::default();
        for (&(e, ch), &n) in &counts {
            let b = best.entry(e).or_insert((0, ch));
            if (n, std::cmp::Reverse(ch)) > (b.0, std::cmp::Reverse(b.1)) {
                *b = (n, ch);
            }
        }
        let commonest = overall
            .iter()
            .max_by_key(|&(&ch, &n)| (n, std::cmp::Reverse(ch)))
            .map(|(&ch, _)| ch);
        let mut right = 0;
        let mut same = 0;
        for &(a, ch) in pairs.iter().skip(1).step_by(2) {
            let told = best.get(&end(a)).map(|b| b.1).or(commonest);
            right += usize::from(told == Some(ch));
            same += usize::from(ch.is_same());
        }
        ((right, same), pairs.len() / 2)
    };
    // A cell whose form is an earlier one's for nearly every word is that
    // cell's form, stated once (with all its forms); the tree is grown on
    // the others. Unattested cells are skipped.
    let has: Vec<bool> = (0..cells)
        .map(|c| forms.iter().any(|f| f.get(c).copied().flatten().is_some()))
        .collect();
    let same = sameness(forms, &has, root);
    // The tree, grown from the root: each time the cell told best from one
    // already in it.
    let mut parent: Vec<Option<usize>> = vec![None; cells];
    // The cells not in it yet: each with its best score so far, and source.
    // Scored over threads, a cell at a time: the same tree.
    let others: Vec<usize> = (0..cells)
        .filter(|&c| {
            c != root && has.get(c) == Some(&true) && same.get(c).copied().flatten().is_none()
        })
        .collect();
    let edge_score = |source, cell, (right, copies), tested, selected| {
        genealogy::record(Stage::Relations, || Decision::RelationEdge {
            source,
            cell,
            right,
            copies,
            tested,
            selected,
        });
    };
    let observing = genealogy::active();
    let mut waiting: Vec<_> = others
        .iter()
        .zip(crate::par::map(&others, |&c| score(root, c)))
        .map(|(&c, (n, tested))| {
            if observing {
                edge_score(root, c, n, tested, false);
            }
            (c, n, root, tested)
        })
        .collect();
    while let Some(&(c, n, s, tested)) = waiting
        .iter()
        .max_by_key(|&&(c, n, _, _)| (n, std::cmp::Reverse(c)))
    {
        if observing {
            edge_score(s, c, n, tested, true);
        }
        waiting.retain(|w| w.0 != c);
        if let Some(slot) = parent.get_mut(c) {
            *slot = Some(s);
        }
        let scores = crate::par::map(&waiting, |&(d, _, _, _)| score(c, d));
        for ((d, best, source, old_tested), (n, tested)) in waiting.iter_mut().zip(scores) {
            if observing {
                edge_score(c, *d, n, tested, false);
            }
            if n > *best {
                (*best, *source, *old_tested) = (n, c, tested);
            }
        }
    }
    // `letters` is only for scoring: free it before the edges are learned
    // from `forms`.
    drop(letters);
    // Each edge's changes, and the rules on the source's ending choosing one.
    let copies = same.iter().enumerate().filter_map(|(c, s)| {
        Some(copy(
            u16::try_from(c).ok()?,
            vec![u16::try_from((*s)?).ok()?],
            None,
        ))
    });
    let edges: Vec<(usize, usize)> = parent
        .iter()
        .enumerate()
        .filter_map(|(c, &s)| Some((s?, c)))
        .collect();
    let learned = crate::par::map(&edges, |&(s, c)| edge(forms, s, c, settings, laws));
    let mut out: Vec<Relation<'s>> = learned.into_iter().flatten().chain(copies).collect();
    out.sort_by_key(|r| r.cell);
    out
}

/// The share of the words having both cells' forms that must have the same
/// form in both for the later cell to be the earlier one's.
const SAME_SHARE: f64 = 0.95;
/// The fewest words having both, for that.
const SAME_WORDS: usize = 5;

/// Per cell, the earlier cell (not itself a copy) whose form it is for
/// [`SAME_SHARE`] of the words having both: the one sharing it most often.
fn sameness(forms: &[Vec<Option<&str>>], has: &[bool], root: usize) -> Vec<Option<usize>> {
    let ok = |c: usize| has.get(c) == Some(&true);
    // Per cell, the earlier cells whose form it is for nearly every word,
    // with how many: found over threads.
    let later: Vec<usize> = (0..has.len()).filter(|&c| c != root && ok(c)).collect();
    let like = crate::par::map(&later, |&c| -> Vec<(usize, usize)> {
        (0..c)
            .filter(|&s| ok(s))
            .filter_map(|s| {
                let both = forms.iter().filter_map(|f| {
                    Some((f.get(s).copied().flatten()?, f.get(c).copied().flatten()?))
                });
                let (n, equal) = both.fold((0usize, 0usize), |(n, e), (a, b)| {
                    (n + 1, e + usize::from(a == b))
                });
                // Counts of words; exact as floats.
                #[allow(clippy::cast_precision_loss)]
                let share = equal as f64 / n.max(1) as f64;
                (n >= SAME_WORDS && share >= SAME_SHARE).then_some((s, equal))
            })
            .collect()
    });
    // In order: of those, the one not itself another's, most words.
    let mut same: Vec<Option<usize>> = vec![None; has.len()];
    for (&c, candidates) in later.iter().zip(like) {
        let best = candidates
            .into_iter()
            .filter(|&(s, _)| same.get(s).copied().flatten().is_none())
            .map(|(s, equal)| (equal, std::cmp::Reverse(s)))
            .max()
            .map(|(_, std::cmp::Reverse(s))| s);
        if let Some(slot) = same.get_mut(c) {
            *slot = best;
        }
    }
    same
}

/// The relation telling cell `c` from cell `s`: the changes of the end of
/// `s`'s form into `c`'s the words having both show, and rules on that
/// form's ending choosing one. `None` when no word has both.
fn edge<'s>(
    forms: &[Vec<Option<&str>>],
    s: usize,
    c: usize,
    settings: Settings,
    laws: Option<(&sound_law::Program<'_>, &Classes)>,
) -> Option<Relation<'s>> {
    let pairs = changes(forms, s, c);
    let pairs = match laws {
        Some((laws, classes)) => through(pairs, laws, classes),
        None => pairs,
    };
    let pairs = generalize_two_piece(pairs);
    let laws_prog = laws.map(|(p, _)| p);
    let mut seen: std::collections::BTreeMap<&(String, String), usize> = Default::default();
    for (_, ch) in &pairs {
        *seen.entry(ch).or_default() += 1;
    }
    let mut changes: Vec<(String, String)> = seen
        .iter()
        .filter(|&(_, &n)| n >= MIN_WORDS)
        .map(|(&ch, _)| ch.clone())
        .collect();
    if changes.is_empty() {
        return None;
    }
    // Rescue singleton changes for minority source endings that NO kept change
    // fits (e.g. a sparse cell with many `-ar` verbs and 1 `-ir` verb, or many
    // `~्` Sanskrit roots and 1 `~ा` root): without this, every test word with
    // that ending falls back to the raw source form. Restrict rescue to
    // suffix-only 1-piece patterns (`~` + 1..=EDGE literal chars; specializing a
    // bare `~` on >= 3-char sources by the last char when needed) that match
    // zero already-covered (`>= MIN_WORDS`) training words, longest ending
    // first, keeping each ending that still covers at least one uncovered word.
    let mut orig_covered: Vec<&str> = Vec::new();
    let mut still_uncovered: Vec<&str> = Vec::new();
    let mut uncovered: std::collections::BTreeMap<
        String,
        std::collections::BTreeMap<(String, String), usize>,
    > = Default::default();
    let mut specialized: HashMap<usize, (String, String)> = HashMap::default();
    for (pair_idx, (a, ch)) in pairs.iter().enumerate() {
        if changes
            .iter()
            .any(|(old, _)| Relation::bind_old(old, a, laws_prog).is_some())
        {
            orig_covered.push(*a);
            continue;
        }
        still_uncovered.push(*a);
        let Some(tail) = ch.0.strip_prefix('~') else {
            continue;
        };
        if tail.contains('~') {
            continue;
        }
        let lit_len = tail.chars().count();
        if (1..=EDGE).contains(&lit_len) && Relation::bind_old(&ch.0, a, laws_prog).is_some() {
            *uncovered
                .entry(ch.0.clone())
                .or_default()
                .entry(ch.clone())
                .or_default() += 1;
        } else if lit_len == 0
            && ch.1.matches('~').count() == 1
            && let Some((new_head, new_tail)) = ch.1.split_once('~')
            && a.chars().count() >= 3
            && let Some(last) = a.chars().next_back()
            && !last.is_whitespace()
            && !last.is_uppercase()
            && !flexion::pattern::is_mark(last)
            && last != '~'
            && last != flexion::pattern::COPY
            && last != '|'
        {
            let spec = (format!("~{last}"), format!("{new_head}~{last}{new_tail}"));
            let preserves_laws = |stems: &[&str]| {
                let Some(prog) = laws_prog else {
                    return true;
                };
                let apply_one = |new: &str, s: &[&str]| {
                    let has_law = new
                        .chars()
                        .any(|c| c.is_uppercase() || c == flexion::pattern::FRONT);
                    if has_law {
                        flexion::pattern::unmarked(
                            &prog.apply(&flexion::pattern::fill_marked(new, s)),
                        )
                        .0
                    } else {
                        flexion::pattern::fill(new, s)
                    }
                };
                apply_one(&spec.1, stems) == apply_one(&ch.1, &[a])
            };
            if let Some(stems) = Relation::bind_old(&spec.0, a, laws_prog)
                && preserves_laws(&stems)
            {
                *uncovered
                    .entry(spec.0.clone())
                    .or_default()
                    .entry(spec.clone())
                    .or_default() += 1;
                specialized.insert(pair_idx, spec);
            }
        }
    }
    let mut rescue_order: Vec<String> = uncovered.keys().cloned().collect();
    rescue_order.sort_by(|a, b| {
        b.chars()
            .count()
            .cmp(&a.chars().count())
            .then_with(|| a.cmp(b))
    });
    for old in &rescue_order {
        if still_uncovered.is_empty() {
            break;
        }
        if orig_covered
            .iter()
            .any(|w| Relation::bind_old(old, w, laws_prog).is_some())
        {
            continue;
        }
        if !still_uncovered
            .iter()
            .any(|w| Relation::bind_old(old, w, laws_prog).is_some())
        {
            continue;
        }
        if let Some(by_ch) = uncovered.get(old)
            && let Some((best, _)) = by_ch.iter().max_by_key(|&(ch, &n)| {
                (
                    n,
                    std::cmp::Reverse(ch.1.chars().count()),
                    std::cmp::Reverse(ch),
                )
            })
            && !changes.contains(best)
        {
            changes.push(best.clone());
            still_uncovered.retain(|w| Relation::bind_old(old, w, laws_prog).is_none());
        }
    }
    // Sort more specific `old` patterns first (Elsewhere Principle) so that on
    // probability ties (e.g. two rescued singletons `~uir` vs `~ir`), the
    // longer/more specific pattern gets the lower index and wins tie-breaks.
    let cmp_change = |a: &(String, String), b: &(String, String)| {
        b.0.chars()
            .count()
            .cmp(&a.0.chars().count())
            .then_with(|| a.cmp(b))
    };
    changes.sort_unstable_by(cmp_change);
    changes.dedup();
    let index = |ch: &(String, String)| {
        changes
            .binary_search_by(|x| cmp_change(x, ch))
            .ok()
            .and_then(|i| u16::try_from(i).ok())
    };
    let examples: Vec<(String, u16)> = pairs
        .iter()
        .enumerate()
        .filter_map(|(pair_idx, (a, ch))| {
            let idx = index(ch).or_else(|| specialized.get(&pair_idx).and_then(index))?;
            Some((a.to_string(), idx))
        })
        .collect();
    if examples.is_empty() {
        return None;
    }
    let olds: Vec<&str> = changes.iter().map(|(old, _)| old.as_str()).collect();
    let fits_by_word: HashMap<&str, Vec<bool>> = examples
        .iter()
        .map(|(w, _)| w.as_str())
        .collect::<crate::HashSet<&str>>()
        .into_iter()
        .map(|w| (w, Relation::fits(olds.iter().copied(), w, laws_prog)))
        .collect();
    let fits = |word: &str, i: u16| {
        fits_by_word
            .get(word)
            .and_then(|v| v.get(usize::from(i)))
            .copied()
            .unwrap_or_else(|| {
                Relation::fits(olds.iter().copied(), word, laws_prog)
                    .get(usize::from(i))
                    .copied()
                    .unwrap_or(false)
            })
    };
    let choice = choose::learn(&examples, settings.detail(), fits);
    Some(Relation {
        cell: u16::try_from(c).ok()?,
        from: Cow::Owned(vec![u16::try_from(s).ok()?]),
        changes: Cow::Owned(
            changes
                .iter()
                .map(|(old, new)| (Cow::Owned(old.clone()), Cow::Owned(new.clone())))
                .collect(),
        ),
        change: Some(choice),
        listed: false,
        analogy: None,
    })
}

/// Relations for the cells no relation tells, those too few words have
/// (`forms` as in [`learn`]; `coordinates`: each cell's place on the
/// dimensions cells vary on, see [`crate::learn::Shape`]; `relations`: those
/// learned already; `root`: the cell the others are told from). Such a cell is told from a cell differing from
/// it on one dimension, changed as words change a cell into one differing
/// from it the same way: the future subjunctive from the future indicative,
/// as the present subjunctive from the present indicative. The pair nearest
/// the cell (fewest other dimensions apart), then the one changing in the
/// fewest ways, then one a relation already tells (whose changes it then
/// makes, see [`flexion::Relation::analogy`]), then the one most words have,
/// is chosen; a cell told so can be told from in turn. A cell no such pair
/// tells is the nearest cell's form, as it is.
pub fn analogies<'s>(
    forms: &[Vec<Option<&str>>],
    coordinates: &[Vec<u16>],
    relations: &[Relation<'_>],
    root: usize,
    settings: Settings,
    laws: Option<(&sound_law::Program<'_>, &Classes)>,
) -> Vec<Relation<'s>> {
    // The pairs of cells a relation already tells one from the other: an
    // analogy with one of them makes its changes.
    let edges: crate::HashSet<(usize, usize)> = relations
        .iter()
        .filter(|r| r.analogy.is_none())
        .filter_map(|r| Some((r.source()?, usize::from(r.cell))))
        .collect();
    let cells = coordinates.len();
    let attested: Vec<usize> = (0..cells)
        .map(|c| {
            forms
                .iter()
                .filter(|f| f.get(c).copied().flatten().is_some())
                .count()
        })
        .collect();
    let has = |c: usize| attested.get(c).is_some_and(|&n| n > 0);
    let at = |c: usize| coordinates.get(c).map_or(&[][..], Vec::as_slice);
    let cell_at: HashMap<&[u16], usize> = (0..cells).map(|c| (at(c), c)).collect();
    // How many dimensions two cells differ on, and the last one.
    let apart = |x: usize, y: usize| {
        let (a, b) = (at(x), at(y));
        (0..a.len().max(b.len()))
            .filter(|&k| a.get(k) != b.get(k))
            .fold((0, 0), |(n, _), k| (n + 1, k))
    };
    // How many words have both cells, and how many ways the first's form
    // changes into the second's.
    let mut both: HashMap<(usize, usize), (usize, usize)> = HashMap::default();
    let mut both = |x: usize, y: usize| {
        *both.entry((x, y)).or_insert_with(|| {
            let pairs = changes(forms, x, y);
            let ways: crate::HashSet<&(String, String)> = pairs.iter().map(|p| &p.1).collect();
            (pairs.len(), ways.len())
        })
    };
    let mut told = vec![false; cells];
    for c in relations.iter().map(|r| usize::from(r.cell)).chain([root]) {
        if let Some(t) = told.get_mut(c) {
            *t = true;
        }
    }
    let mut out: Vec<Relation<'s>> = Vec::new();
    // Whether cell `s` is told, through relations, from `c` (a cell whose
    // tree edge no change could be learned for is told by analogy, and must
    // not be from a cell told from it: Finnish verbs' 38 and 39).
    let from_cell = |out: &[Relation<'_>], s: usize, c: usize| {
        let source = |x: usize| {
            let of = |r: &Relation<'_>| (usize::from(r.cell) == x).then(|| r.source());
            relations
                .iter()
                .find_map(of)
                .or_else(|| out.iter().find_map(of))
                .flatten()
        };
        let mut at = Some(s);
        for _ in 0..=cells {
            match at {
                Some(x) if x == c => return true,
                Some(x) => at = source(x),
                None => return false,
            }
        }
        true
    };
    let mut unlearnable: crate::HashSet<(usize, usize)> = crate::HashSet::default();
    loop {
        let before = out.len();
        for c in 0..cells {
            if told.get(c).copied().unwrap_or(true) {
                continue;
            }
            let mut candidates = Vec::new();
            // From a cell words have, never one itself told by analogy.
            for s in (0..cells).filter(|&s| {
                has(s) && told.get(s).copied().unwrap_or(false) && !from_cell(&out, s, c)
            }) {
                let (1, k) = apart(s, c) else { continue };
                let (Some(&from), Some(&to)) = (at(s).get(k), at(c).get(k)) else {
                    continue;
                };
                for a in (0..cells).filter(|&a| a != s && has(a) && at(a).get(k) == Some(&from)) {
                    let mut target = at(a).to_vec();
                    if let Some(slot) = target.get_mut(k) {
                        *slot = to;
                    }
                    let Some(&b) = cell_at.get(target.as_slice()).filter(|&&b| has(b)) else {
                        continue;
                    };
                    let (n, ways) = both(a, b);
                    if n == 0 {
                        continue;
                    }
                    // Other dimensions apart, ways it changes, not a
                    // relation's pair, fewer words; and source, from, to.
                    let fresh = !edges.contains(&(a, b));
                    if fresh && (n < MIN_WORDS || unlearnable.contains(&(a, b))) {
                        continue;
                    }
                    let key = ((apart(a, s).0, ways, fresh, std::cmp::Reverse(n)), s, a, b);
                    candidates.push(key);
                }
            }
            candidates.sort_unstable();
            let Ok(cell) = u16::try_from(c) else {
                continue;
            };
            for ((_, _, fresh, _), s, a, b) in candidates {
                let Ok(from) = u16::try_from(s) else {
                    continue;
                };
                let analogy = u16::try_from(a).ok().zip(u16::try_from(b).ok());
                let mut relation = copy(cell, vec![from], analogy);
                if fresh {
                    if unlearnable.contains(&(a, b)) {
                        continue;
                    }
                    let Some(e) = edge(forms, a, b, settings, laws) else {
                        unlearnable.insert((a, b));
                        continue;
                    };
                    (relation.changes, relation.change) = (e.changes, e.change);
                }
                if let Some(t) = told.get_mut(c) {
                    *t = true;
                }
                out.push(relation);
                break;
            }
        }
        if out.len() == before {
            break;
        }
    }
    // A cell no pair of cells tells: the form of the nearest one, as it is.
    for c in (0..cells).filter(|&c| !told.get(c).copied().unwrap_or(true)) {
        let nearest = (0..cells)
            .filter(|&s| has(s) && told.get(s).copied().unwrap_or(false) && !from_cell(&out, s, c))
            .min_by_key(|&s| {
                (
                    apart(s, c).0,
                    std::cmp::Reverse(attested.get(s).copied()),
                    s,
                )
            });
        if let (Some(Ok(s)), Ok(cell)) = (nearest.map(u16::try_from), u16::try_from(c)) {
            out.push(copy(cell, vec![s], Some((s, s))));
        }
    }
    out
}

/// A relation telling `cell` as the form of `from` (a cell, or one per value
/// of the word's feature), unchanged; `analogy` as in [`Relation::analogy`].
pub fn copy<'s>(cell: u16, from: Vec<u16>, analogy: Option<(u16, u16)>) -> Relation<'s> {
    Relation {
        cell,
        from: Cow::Owned(from),
        changes: Cow::Borrowed(&[]),
        change: None,
        listed: false,
        analogy,
    }
}

/// Per word with forms in cells `s` and `c`: its form of `s`, and how that
/// changes into its form of `c` (see [`change`]).
fn changes<'f>(
    forms: impl IntoIterator<Item = &'f Vec<Option<&'f str>>>,
    s: usize,
    c: usize,
) -> Vec<(&'f str, (String, String))> {
    let both = |f: &'f Vec<Option<&'f str>>| Some((f.get(s).copied()??, f.get(c).copied()??));
    forms
        .into_iter()
        .filter_map(both)
        .map(|(a, b)| (a, change(a, b)))
        .collect()
}

/// Offer a 2-piece stem-internal split (`~a~ir → ~á~ase`, `~ु~् → ~ो~यिष्यथ`)
/// alongside each literal 1-piece change, adopting the 2-piece pattern
/// whenever it strictly raises support across at least [`MIN_WORDS`] pairs.
fn generalize_two_piece(pairs: Vec<(&str, (String, String))>) -> Vec<(&str, (String, String))> {
    use flexion::pattern;
    let lawful = |c: char| c.is_uppercase() || c == pattern::FRONT;
    let alts: Vec<Option<(String, String)>> = pairs
        .iter()
        .map(|(a, ch)| {
            if ch.0.chars().any(lawful) || ch.1.chars().any(lawful) {
                return None;
            }
            let b = pattern::bind(&ch.0, a).map(|stems| pattern::fill(&ch.1, &stems))?;
            two_piece_change(a, &b, ch)
        })
        .collect();
    let mut support: HashMap<&(String, String), usize> = HashMap::default();
    for ((_, own), alt) in pairs.iter().zip(&alts) {
        *support.entry(own).or_default() += 1;
        if let Some(alt) = alt
            && alt != own
        {
            *support.entry(alt).or_default() += 1;
        }
    }
    // Only adopt 2-piece when it genuinely raises support across >= MIN_WORDS
    // pairs (never rewriting singletons).
    let take_alt: Vec<bool> = pairs
        .iter()
        .zip(&alts)
        .map(|((_, own), alt)| {
            let Some(alt) = alt else {
                return false;
            };
            let n_own = support.get(own).copied().unwrap_or(0);
            let n_alt = support.get(alt).copied().unwrap_or(0);
            n_alt > n_own && n_alt >= MIN_WORDS
        })
        .collect();
    drop(support);
    pairs
        .into_iter()
        .zip(alts)
        .zip(take_alt)
        .map(|(((a, own), alt), take)| (a, if take { alt.unwrap_or(own) } else { own }))
        .collect()
}

/// If `own` (`(old, new)` from 1-piece [`change`]) hides a shared internal
/// stem piece between a changed stem vowel and the ending (`debatir`/`debátase`
/// -> `("~a~ir", "~á~ase")`, `कुप्`/`कोपयिष्यथ` -> `("~ु~्", "~ो~यिष्यथ")`),
/// return that 2-piece pattern when it round-trips `(a, b)` exactly.
fn two_piece_change(a: &str, b: &str, own: &(String, String)) -> Option<(String, String)> {
    use flexion::pattern;
    if own.0.matches('~').count() != 1 || own.1.matches('~').count() != 1 {
        return None;
    }
    let (old_head, old_tail) = own.0.split_once('~')?;
    let (new_head, new_tail) = own.1.split_once('~')?;
    let a_suf: Vec<char> = old_tail.chars().collect();
    let b_suf: Vec<char> = new_tail.chars().collect();
    if a_suf.len() < 3 || b_suf.len() < 3 {
        return None;
    }
    // Find the longest shared run `mid` starting after 1..=2 changed chars in
    // `a_suf` and `b_suf`, leaving a short suffix `<= 3` chars in `a_suf`.
    let mut best: Option<(usize, usize, usize)> = None;
    for i in 1..=2usize.min(a_suf.len().saturating_sub(1)) {
        for j in 1..=2usize.min(b_suf.len().saturating_sub(1)) {
            let mid = a_suf
                .get(i..)
                .unwrap_or_default()
                .iter()
                .zip(b_suf.get(j..).unwrap_or_default())
                .take_while(|(x, y)| x == y)
                .count();
            if mid == 0 {
                continue;
            }
            let a_rest = a_suf.len().saturating_sub(i + mid);
            if a_rest > 3 {
                continue;
            }
            if best.is_none_or(|(bm, bi, bj)| {
                (mid, std::cmp::Reverse(i + j)) > (bm, std::cmp::Reverse(bi + bj))
            }) {
                best = Some((mid, i, j));
            }
        }
    }
    let (mid, i, j) = best?;
    let mid_a: String = a_suf.get(..i)?.iter().collect();
    let end_a: String = a_suf.get(i + mid..)?.iter().collect();
    let mid_b: String = b_suf.get(..j)?.iter().collect();
    let end_b: String = b_suf.get(j + mid..)?.iter().collect();
    let old2 = format!("{old_head}~{mid_a}~{end_a}");
    let new2 = format!("{new_head}~{mid_b}~{end_b}");
    let stems = pattern::bind(&old2, a)?;
    if pattern::fill(&new2, &stems) != b {
        return None;
    }
    let rev = pattern::bind(&new2, b)?;
    (pattern::fill(&old2, &rev) == a).then_some((old2, new2))
}

/// Each pair's change as the laws can say it: of its own change, that change
/// with its new ending in class letters (`~ım` → `~Im`), the source kept
/// whole with what follows it in class letters (`kitap` → `kitabım`: `~` →
/// `~Im`, where a law makes `p` `b`), and the source kept whole behind a
/// literal some pair puts before a form, meeting it through the laws
/// (`अविष्यध्वे` → `आविष्यध्वम्`: `~े` → `अ‹~म्`, as `भविष्यध्वे` →
/// `अभविष्यध्वम्`), those that make its form (one writing a class letter
/// or such a literal through the laws), the one the most pairs can say.
fn through<'f>(
    pairs: Vec<(&'f str, (String, String))>,
    laws: &sound_law::Program<'_>,
    classes: &Classes,
) -> Vec<(&'f str, (String, String))> {
    use flexion::pattern::{self, FRONT};
    let told = |a: &str, (old, new): &(String, String)| {
        let stems = Relation::bind_old(old, a, Some(laws))?;
        Some(match new.chars().any(|c| c.is_uppercase() || c == FRONT) {
            true => pattern::unmarked(&laws.apply(&pattern::fill_marked(new, &stems))).0,
            false => pattern::fill(new, &stems),
        })
    };
    // The literals pairs put before a form's front (the augment, `अ~`).
    let mut literals: Vec<String> = pairs
        .iter()
        .filter_map(|(_, (old, new))| {
            let (old_head, new_head) = (old.split_once('~')?.0, new.split_once('~')?.0);
            (old_head.is_empty() && !new_head.is_empty()).then(|| new_head.to_string())
        })
        .collect();
    literals.sort();
    literals.dedup();
    let candidates: Vec<Vec<(String, String)>> = pairs
        .iter()
        .map(|(a, ch)| {
            let Some(b) = pattern::bind(&ch.0, a).map(|stems| pattern::fill(&ch.1, &stems)) else {
                return Vec::new();
            };
            // Leave multi-piece patterns (`~a~ir → ~á~ase`) intact unless
            // single-piece harmony rewriting applies.
            if ch.0.matches('~').count() != 1 || ch.1.matches('~').count() != 1 {
                return vec![ch.clone()];
            }
            let (old_head, old_tail) = ch.0.split_once('~').unwrap_or(("", ""));
            let (new_head, new_tail) = ch.1.split_once('~').unwrap_or(("", ""));
            let new_spellings = spellings(new_tail, classes);
            // Also generalize `old_tail` with harmony class letters when it
            // has at least one literal anchor char (e.g. `~mak` -> `~mEk`,
            // `~mış` -> `~mIş`), always keeping the literal `old_tail` first so
            // long endings with many harmonizing vowels never evict it.
            let mut old_spellings: Vec<String> = vec![old_tail.to_string()];
            old_spellings.extend(
                spellings(old_tail, classes)
                    .into_iter()
                    .filter(|t| t != old_tail && t.chars().any(|c| !c.is_uppercase()))
                    .take(OLD_SPELLINGS.saturating_sub(1)),
            );
            let mut ways: Vec<(String, String)> = vec![ch.clone()];
            for ot in &old_spellings {
                let old_s = format!("{old_head}~{ot}");
                for nt in &new_spellings {
                    ways.push((old_s.clone(), format!("{new_head}~{nt}")));
                }
            }
            // A literal put before the form, or before a front that changes:
            // through the laws where it meets the source.
            let fronted: Vec<&str> = match (old_head.is_empty(), new_head.is_empty()) {
                (true, false) => vec![new_head],
                (false, _) => literals.iter().map(String::as_str).collect(),
                (true, true) => Vec::new(),
            };
            ways.extend(
                fronted
                    .iter()
                    .map(|l| (format!("~{old_tail}"), format!("{l}{FRONT}~{new_tail}"))),
            );
            let kept = old_tail.chars().count();
            if !old_tail.is_empty() && new_tail.chars().count() >= kept {
                let rest: String = new_tail.chars().skip(kept).collect();
                ways.extend(
                    spellings(&rest, classes)
                        .into_iter()
                        .map(|t| (format!("{old_head}~"), format!("{new_head}~{t}"))),
                );
            }
            ways.retain(|w| told(a, w).as_deref() == Some(b.as_str()));
            ways.sort();
            ways.dedup();
            ways
        })
        .collect();
    let mut support: HashMap<&(String, String), usize> = HashMap::default();
    for ways in &candidates {
        for w in ways {
            *support.entry(w).or_default() += 1;
        }
    }
    let said: Vec<Option<(String, String)>> = candidates
        .iter()
        .map(|ways| {
            ways.iter()
                .max_by_key(|w| {
                    let n = support.get(w).copied().unwrap_or(0);
                    let harmonized = w.0.chars().filter(|c| c.is_uppercase()).count()
                        + w.1.chars().filter(|c| c.is_uppercase()).count();
                    (
                        n,
                        std::cmp::Reverse(w.0.chars().count()),
                        harmonized,
                        std::cmp::Reverse(*w),
                    )
                })
                .cloned()
        })
        .collect();
    pairs
        .into_iter()
        .zip(said)
        .map(|((a, own), said)| (a, said.unwrap_or(own)))
        .collect()
}

/// The ways `ending` can be written with class letters for some of its
/// letters (each letter a class letter standing for it, or as it is), the
/// most class letters first; at most [`SPELLINGS`].
fn spellings(ending: &str, classes: &Classes) -> Vec<String> {
    let mut out = vec![String::new()];
    for c in ending.chars() {
        let options = classes
            .iter()
            .filter(|(_, values)| values.contains(&c))
            .map(|(class, _)| *class)
            .chain(std::iter::once(c));
        let options: Vec<char> = options.collect();
        out = out
            .iter()
            .flat_map(|o| options.iter().map(move |x| format!("{o}{x}")))
            .take(SPELLINGS)
            .collect();
    }
    out
}

/// How `a` changes into `b`, as patterns around the letters they share (`~`):
/// the most of them in a row, with at most three letters before them in
/// either (`("~ī", "~istī")` for `amāvī`, `amāvistī`; `("~", "ἐ~")` for the
/// augment, `λύομεν`, `ἐλύομεν`).
fn change(a: &str, b: &str) -> (String, String) {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    change_slices(&a, &b).into_strings()
}

/// Borrowed representation of a change `(old, new)` from [`change_slices`],
/// avoiding heap allocations when scoring pairs of cells.
#[derive(Clone, Copy)]
enum Change<'a> {
    /// Reduplication (`"~"`, `"~{sep}~"`).
    Double(char),
    /// Prefix/suffix around the shared run: `(a_pre + "~" + a_suf, b_pre + "~" + b_suf)`.
    Split {
        a_pre: &'a [char],
        a_suf: &'a [char],
        b_pre: &'a [char],
        b_suf: &'a [char],
    },
}

impl<'a> Change<'a> {
    fn old_chars(self) -> impl Iterator<Item = char> + 'a {
        let (pre, suf): (&'a [char], &'a [char]) = match self {
            Change::Double(_) => (&[], &[]),
            Change::Split { a_pre, a_suf, .. } => (a_pre, a_suf),
        };
        pre.iter()
            .copied()
            .chain(std::iter::once('~'))
            .chain(suf.iter().copied())
    }

    fn new_chars(self) -> impl Iterator<Item = char> + 'a {
        let (pre, mid, suf): (&'a [char], Option<char>, &'a [char]) = match self {
            Change::Double(sep) => (&[], Some(sep), &[]),
            Change::Split { b_pre, b_suf, .. } => (b_pre, None, b_suf),
        };
        pre.iter()
            .copied()
            .chain(std::iter::once('~'))
            .chain(mid)
            .chain(mid.map(|_| '~'))
            .chain(suf.iter().copied())
    }

    fn is_same(self) -> bool {
        self.old_chars().eq(self.new_chars())
    }

    fn into_strings(self) -> (String, String) {
        match self {
            Change::Double(sep) => ("~".to_string(), format!("~{sep}~")),
            Change::Split {
                a_pre,
                a_suf,
                b_pre,
                b_suf,
            } => {
                let build = |pre: &[char], suf: &[char]| {
                    let mut out = String::with_capacity((pre.len() + suf.len()) * 4 + 1);
                    out.extend(pre.iter().copied());
                    out.push('~');
                    out.extend(suf.iter().copied());
                    out
                };
                (build(a_pre, a_suf), build(b_pre, b_suf))
            }
        }
    }
}

impl PartialEq for Change<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.old_chars().eq(other.old_chars()) && self.new_chars().eq(other.new_chars())
    }
}

impl Eq for Change<'_> {}

impl std::hash::Hash for Change<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        for c in self.old_chars() {
            state.write_u32(u32::from(c));
        }
        state.write_u32(u32::MAX);
        for c in self.new_chars() {
            state.write_u32(u32::from(c));
        }
    }
}

impl PartialOrd for Change<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Change<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.old_chars()
            .cmp(other.old_chars())
            .then_with(|| self.new_chars().cmp(other.new_chars()))
    }
}

/// Zero-allocation change over letter slices.
fn change_slices<'a>(a: &'a [char], b: &'a [char]) -> Change<'a> {
    // A form that is the other written twice (Turkish `gele gele` of
    // `gele`): `~` into `~ ~`.
    if let Some(sep) = b
        .strip_prefix(a)
        .and_then(|rest| rest.strip_suffix(a))
        .and_then(|sep| match sep {
            [sep @ (' ' | '-')] => Some(*sep),
            _ => None,
        })
        .filter(|_| !a.is_empty())
    {
        return Change::Double(sep);
    }
    // The longest run; of equally long, smallest `j + k`; on an exact tie,
    // the last `(j, k)` pair visited (matching `Iterator::max_by_key`).
    let (mut best_n, mut best_j, mut best_k) = (0usize, 0usize, 0usize);
    let mut best_sum = usize::MAX;
    for j in 0..=EDGE {
        let rem_a = a.len().saturating_sub(j);
        for k in 0..=EDGE {
            let max_n = rem_a.min(b.len().saturating_sub(k));
            let sum = j + k;
            if max_n < best_n || (max_n == best_n && sum > best_sum) {
                continue;
            }
            let n = a
                .get(j..)
                .unwrap_or(&[])
                .iter()
                .zip(b.get(k..).unwrap_or(&[]))
                .take_while(|(x, y)| x == y)
                .count();
            if n > best_n || (n == best_n && sum <= best_sum) {
                best_n = n;
                best_j = j;
                best_k = k;
                best_sum = sum;
            }
        }
    }
    if best_n == 0 {
        return Change::Split {
            a_pre: a,
            a_suf: &[],
            b_pre: b,
            b_suf: &[],
        };
    }
    Change::Split {
        a_pre: a.get(..best_j).unwrap_or(&[]),
        a_suf: a.get(best_j + best_n..).unwrap_or(&[]),
        b_pre: b.get(..best_k).unwrap_or(&[]),
        b_suf: b.get(best_k + best_n..).unwrap_or(&[]),
    }
}

/// The cells in the order their relations can be followed: each after the
/// one it comes from.
pub fn order(relations: &[Relation<'_>], cells: usize) -> Vec<usize> {
    let from = |c: usize| {
        let r = relations.iter().find(|r| usize::from(r.cell) == c);
        r.and_then(Relation::source)
    };
    let mut out: Vec<usize> = Vec::with_capacity(cells);
    let mut placed = vec![false; cells];
    loop {
        let before = out.len();
        for c in 0..cells {
            let done = |c: usize| placed.get(c).copied().unwrap_or(true);
            if !done(c) && from(c).is_none_or(done) {
                out.push(c);
                if let Some(p) = placed.get_mut(c) {
                    *p = true;
                }
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_that_is_another_written_twice_is_told_so() {
        // Turkish: the doubled converb is the `-(y)A` form twice.
        let words: Vec<Vec<Option<&str>>> = [
            ["gelmek", "gele", "gele gele"],
            ["okumak", "okuya", "okuya okuya"],
            ["koşmak", "koşa", "koşa koşa"],
            ["bakmak", "baka", "baka baka"],
            ["gülmek", "güle", "güle güle"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let relations = learn(&words, 3, 0, Settings::default(), None);
        let doubled = relations.iter().find(|r| r.cell == 2).expect("a relation");
        assert_eq!(doubled.from.as_ref(), [1]);
        assert_eq!(
            doubled
                .apply("düşüne", 2.0, None)
                .first()
                .map(|f| f.0.as_str()),
            Some("düşüne düşüne")
        );
    }

    #[test]
    fn tells_a_cell_from_the_one_that_predicts_it() {
        // Latin perfects: the 2nd person is told from the 1st, which the
        // present doesn't tell.
        let words: Vec<Vec<Option<&str>>> = [
            ["amō", "amāvī", "amāvistī"],
            ["dō", "dedī", "dedistī"],
            ["stō", "stetī", "stetistī"],
            ["veniō", "vēnī", "vēnistī"],
            ["capiō", "cēpī", "cēpistī"],
            ["moneō", "monuī", "monuistī"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let relations = learn(&words, 3, 0, Settings::default(), None);
        let second = relations.iter().find(|r| r.cell == 2).expect("a relation");
        assert_eq!(second.from.as_ref(), [1]);
        assert_eq!(
            second
                .apply("portāvī", 2.0, None)
                .first()
                .map(|f| f.0.as_str()),
            Some("portāvistī")
        );
        assert_eq!(change("amāvī", "amāvistī"), ("~ī".into(), "~istī".into()));
        // The augment: before the stem.
        assert_eq!(change("λυομεν", "ελυομεν"), ("~".into(), "ε~".into()));
    }

    #[test]
    fn an_augment_meets_the_form_through_the_front_laws() {
        // Sanskrit: the conditional is the future behind the augment `अ`,
        // which a vowel-initial form meets through the laws (`अविष्यति`,
        // `आविष्यत्`): one change, where a vowel no word showed goes too.
        let words: Vec<Vec<Option<&str>>> = [
            ["भविष्यति", "अभविष्यत्"],
            ["करिष्यति", "अकरिष्यत्"],
            ["गमिष्यति", "अगमिष्यत्"],
            ["अविष्यति", "आविष्यत्"],
            ["अशिष्यति", "आशिष्यत्"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let augment = crate::laws::Change::Front {
            literal: "अ".into(),
            map: vec![("अ".into(), "आ".into()), ("उ".into(), "औ".into())],
            plain: Vec::new(),
        };
        let laws = crate::laws::compile(&[augment]).expect("a program");
        let relations = learn(&words, 2, 0, Settings::default(), Some((&laws, &[])));
        let conditional = relations.iter().find(|r| r.cell == 1).expect("a relation");
        assert_eq!(conditional.changes.as_ref(), [("~ि".into(), "अ‹~्".into())]);
        assert_eq!(
            conditional.told("उक्ष्यति", 2.0, Some(&laws)).map(|t| t.0),
            Some("औक्ष्यत्".to_string())
        );
    }

    #[test]
    fn a_change_is_said_through_the_harmony() {
        // Turkish `-Im` "my": one ending, its vowel the harmony's.
        let words: Vec<Vec<Option<&str>>> = [
            ["ev", "evim"],
            ["el", "elim"],
            ["kız", "kızım"],
            ["baş", "başım"],
            ["göl", "gölüm"],
            ["söz", "sözüm"],
            ["okul", "okulum"],
            ["yol", "yolum"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let map = [
            ('e', 'i'),
            ('i', 'i'),
            ('ı', 'ı'),
            ('a', 'ı'),
            ('ö', 'ü'),
            ('ü', 'ü'),
        ]
        .into_iter()
        .chain([('o', 'u'), ('u', 'u')])
        .map(|(after, value)| ('I', Some(after), value))
        .chain([('I', None, 'i')])
        .collect();
        let harmony = crate::laws::Change::Harmony {
            tier: "eiıaöüou".chars().collect(),
            map,
            adjacent: false,
        };
        let laws = crate::laws::compile(&[harmony]).expect("a program");
        let classes = [('I', "iıüu".chars().collect())];
        let relations = learn(&words, 2, 0, Settings::default(), Some((&laws, &classes)));
        let mine = relations.iter().find(|r| r.cell == 1).expect("a relation");
        assert_eq!(mine.changes.as_ref(), [("~".into(), "~Im".into())]);
        assert_eq!(
            mine.told("kitap", 2.0, Some(&laws)).map(|t| t.0),
            Some("kitapım".to_string())
        );
    }

    #[test]
    fn change_slices_matches_string_order_and_equality() {
        use std::hash::BuildHasher;

        // Exact tie on `(run length, j + k) = (1, 1)` keeps the last `(j, k)` visited.
        assert_eq!(change("ab", "ba"), ("a~".to_string(), "~a".to_string()));

        let pairs = [
            ("amāvī", "amāvistī"),
            ("λύομεν", "ἐλύομεν"),
            ("gele", "gele gele"),
            ("gele", "gele ~"),
            ("gele", "gele-gele"),
            ("a", "a-~"),
            ("ev", "ev"),
            ("abc", "xyz"),
            ("a", ""),
            ("", "b"),
        ];
        let chars: Vec<(Vec<char>, Vec<char>)> = pairs
            .iter()
            .map(|(a, b)| (a.chars().collect(), b.chars().collect()))
            .collect();
        let slices: Vec<Change<'_>> = chars.iter().map(|(a, b)| change_slices(a, b)).collect();
        let strings: Vec<(String, String)> = slices.iter().map(|c| c.into_strings()).collect();
        let hasher = crate::Fixed::new();
        for i in 0..slices.len() {
            assert_eq!(slices[i].is_same(), strings[i].0 == strings[i].1);
            for j in 0..slices.len() {
                assert_eq!(slices[i] == slices[j], strings[i] == strings[j]);
                assert_eq!(slices[i].cmp(&slices[j]), strings[i].cmp(&strings[j]));
                if slices[i] == slices[j] {
                    assert_eq!(hasher.hash_one(slices[i]), hasher.hash_one(slices[j]));
                }
            }
        }
    }

    #[test]
    fn edge_generalizes_two_piece_and_rescues_uncovered_endings() {
        // Two `-ir` verbs sharing a 2-piece stem-vowel accent shift (`~u~ir` -> `~ú~ase`)
        // plus `-ar` verbs (`~ar` -> `~émoslas`) and a single uncovered `-ir` verb
        // (`admitir` -> `admitámoslas`) on a second cell.
        let shift_words: Vec<Vec<Option<&str>>> = [
            ["bruñir", "brúñase"],
            ["embutir", "embútase"],
            ["ganar", "gánese"],
            ["tomar", "tómese"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let rel = edge(&shift_words, 0, 1, Settings::default(), None).expect("shift relation");
        assert!(
            rel.changes
                .iter()
                .any(|(o, n)| o == "~u~ir" && n == "~ú~ase"),
            "changes={:?}",
            rel.changes
        );
        assert_eq!(
            rel.told("suplir", 2.0, None).map(|t| t.0),
            Some("súplase".to_string())
        );

        // Sparse cell with 4 `-ar` verbs, 1 uncovered `-ir` verb, and
        // pathological irregulars:
        // - `admitir` (`~ir`) IS rescued because `-ir` is suffix-only and
        //   disjoint from all covered `-ar` words.
        // - `ir -> vayamos` (whole-word irregular), `sein -> bin` (prefix
        //   `se~`), `do -> done` (bare catch-all `~`), and `ser -> seamos`
        //   (overlapping suffix `~r` matching covered `-ar` verbs) are all
        //   rejected.
        let sparse_words: Vec<Vec<Option<&str>>> = [
            ["hablar", "hablémoslas"],
            ["cantar", "cantémoslas"],
            ["tomar", "tomémoslas"],
            ["ganar", "ganémoslas"],
            ["ir", "vayamos"],
            ["sein", "bin"],
            ["do", "done"],
            ["ser", "seamos"],
            ["admitir", "admitámoslas"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let rel2 = edge(&sparse_words, 0, 1, Settings::default(), None).expect("sparse relation");
        assert_eq!(
            rel2.told("aplaudir", 2.0, None).map(|t| t.0),
            Some("aplaudámoslas".to_string())
        );
        assert_eq!(
            rel2.told("sedar", 2.0, None).map(|t| t.0),
            Some("sedémoslas".to_string())
        );
        for forbidden in ["ir", "se~", "~", "~o", "~r"] {
            assert!(
                !rel2.changes.iter().any(|(o, _)| o == forbidden),
                "should not rescue `{forbidden}`: {:?}",
                rel2.changes
            );
        }

        // Reverse round-trip guard: `pppaxézir -> pppéxézase` fails reverse
        // binding because rightmost `é` splits at the second `é`.
        assert_eq!(
            two_piece_change(
                "pppaxézir",
                "pppéxézase",
                &("~axézir".to_string(), "~éxézase".to_string())
            ),
            None
        );

        // Train/runtime agreement: an attested leftward 2-piece shift
        // (`transcubirir -> transcúbirase`) survives as a listed exception even
        // when rightward `~i~ir` also fits it.
        let leftward_words: Vec<Vec<Option<&str>>> = [
            ["bruñir", "brúñase"],
            ["embutir", "embútase"],
            ["transcubirir", "transcúbirase"],
            ["vivir", "vívase"],
            ["dirigir", "dirígase"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let rel3 =
            edge(&leftward_words, 0, 1, Settings::default(), None).expect("leftward relation");
        assert_eq!(
            rel3.told("transcubirir", 2.0, None).map(|t| t.0),
            Some("transcúbirase".to_string())
        );
        assert_eq!(
            rel3.told("subscribir", 2.0, None).map(|t| t.0),
            Some("subscríbase".to_string())
        );
    }

    #[test]
    fn through_harmonizes_old_ending_across_sparse_harmony_classes() {
        // Training only has back-vowel `-mak` verbs; harmonizing `old` to
        // `~mEk` allows unseen front-vowel `-mek` verbs to inflect and invert,
        // while rejecting words whose vowel does not match the harmony law.
        let words: Vec<Vec<Option<&str>>> = [["yapmak", "yapıyor"], ["bakmak", "bakıyor"]]
            .iter()
            .map(|w| w.iter().map(|f| Some(*f)).collect())
            .collect();
        let map: Vec<(char, Option<char>, char)> = [
            ('E', Some('a'), 'a'),
            ('E', Some('e'), 'e'),
            ('E', Some('ü'), 'e'),
            ('E', None, 'e'),
            ('I', Some('a'), 'ı'),
            ('I', Some('e'), 'i'),
            ('I', Some('ü'), 'ü'),
            ('I', None, 'i'),
        ]
        .into_iter()
        .collect();
        let harmony = crate::laws::Change::Harmony {
            tier: "aeü".chars().collect(),
            map,
            adjacent: false,
        };
        let laws = crate::laws::compile(&[harmony]).expect("program");
        let classes = [('E', vec!['a', 'e']), ('I', vec!['ı', 'i', 'ü'])];
        let rel = edge(&words, 0, 1, Settings::default(), Some((&laws, &classes)))
            .expect("harmonized relation");
        assert_eq!(
            rel.told("düşünmek", 2.0, Some(&laws)).map(|t| t.0),
            Some("düşünüyor".to_string())
        );
        assert_eq!(rel.sources("düşünüyor", 2.0, Some(&laws)), ["düşünmek"]);
        assert_eq!(
            rel.told("pamuk", 2.0, Some(&laws)).map(|t| t.0),
            Some("pamuk".to_string())
        );

        // Literal `old_tail` is never evicted even when it has >= 4 harmonizing
        // vowels (`OLD_SPELLINGS = 8`), so disharmonic stems still inflect.
        let long_old: Vec<Vec<Option<&str>>> = [["kalamamae", "kalam"], ["talamamae", "talam"]]
            .iter()
            .map(|w| w.iter().map(|f| Some(*f)).collect())
            .collect();
        let rel_long = edge(
            &long_old,
            0,
            1,
            Settings::default(),
            Some((&laws, &classes)),
        )
        .expect("long old relation");
        assert_eq!(
            rel_long.told("kalamamae", 2.0, Some(&laws)).map(|t| t.0),
            Some("kalam".to_string())
        );
    }

    #[test]
    fn rescue_keeps_both_specific_and_general_minority_endings_and_specializes_bare_tilde() {
        // Rescuing `~zir -> ~scámonos` (for `traduzir`) must not block rescuing
        // `~ir -> ~ámonos` (for `ascondir`), and Elsewhere-Principle sorting
        // ensures unseen `conduzir` prefers the more specific `~zir` over `~ir`
        // even though `"~ir" < "~zir"` lexicographically.
        let words: Vec<Vec<Option<&str>>> = [
            ["hablar", "hablémonos"],
            ["cantar", "cantémonos"],
            ["saltar", "saltémonos"],
            ["traduzir", "traduscámonos"],
            ["ascondir", "ascondámonos"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let rel = edge(&words, 0, 1, Settings::default(), None).expect("rescued relation");
        assert!(rel.changes.iter().any(|(o, _)| o == "~zir"));
        assert!(rel.changes.iter().any(|(o, _)| o == "~ir"));
        assert_eq!(
            rel.told("suplir", 2.0, None).map(|t| t.0),
            Some("suplámonos".to_string())
        );
        assert_eq!(
            rel.told("conduzir", 2.0, None).map(|t| t.0),
            Some("conduscámonos".to_string())
        );

        // An uncovered bare-`~` singleton on a >= 3-char stem (`श्रा -> श्रापयिष्यामि`)
        // specializes to `~ा -> ~ापयिष्यामि`, applying to unseen `मा` without
        // disturbing `~्`.
        let san_words: Vec<Vec<Option<&str>>> = [
            ["चल्", "चलयिष्यामि"],
            ["पठ्", "पठयिष्यामि"],
            ["हस्", "हसयिष्यामि"],
            ["श्रा", "श्रापयिष्यामि"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let san_rel = edge(&san_words, 0, 1, Settings::default(), None).expect("san relation");
        assert_eq!(
            san_rel.told("मा", 2.0, None).map(|t| t.0),
            Some("मापयिष्यामि".to_string())
        );
        assert_eq!(
            san_rel.told("गम्", 2.0, None).map(|t| t.0),
            Some("गमयिष्यामि".to_string())
        );

        // Prefixed 2-piece stem-vowel generalization preserves both `new_head`
        // (`~e~ar -> no ~ie~es`) and `old_head` (`no ~e~ar -> ~ie~es`).
        let neg_words: Vec<Vec<Option<&str>>> = [
            ["cerrar", "no cierres"],
            ["negar", "no niegues"],
            ["temblar", "no tiembles"],
            ["pensar", "no pienses"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let neg_rel = edge(&neg_words, 0, 1, Settings::default(), None).expect("neg relation");
        assert_eq!(
            neg_rel.told("sentar", 2.0, None).map(|t| t.0),
            Some("no sientes".to_string())
        );
        let rev_neg_words: Vec<Vec<Option<&str>>> = [
            ["no cerrar", "cierres"],
            ["no negar", "niegues"],
            ["no temblar", "tiembles"],
            ["no pensar", "pienses"],
        ]
        .iter()
        .map(|w| w.iter().map(|f| Some(*f)).collect())
        .collect();
        let rev_neg =
            edge(&rev_neg_words, 0, 1, Settings::default(), None).expect("old_head relation");
        assert!(rev_neg.changes.iter().any(|(o, _)| o == "no ~e~ar"));
        assert_eq!(
            rev_neg.told("no sentar", 2.0, None).map(|t| t.0),
            Some("sientes".to_string())
        );
        assert_eq!(rev_neg.sources("sientes", 2.0, None), ["no sentar"]);
        assert_eq!(
            rev_neg.told("sentar", 2.0, None).map(|t| t.0),
            Some("sentar".to_string())
        );

        // `analogies()` skips fresh pairs whose `edge()` cannot reach `MIN_WORDS`
        // (both `n == 1` and `n == 2` with 2 distinct ways), falling through to
        // a learnable farther pair `(6, 7)`.
        let forms: Vec<Vec<Option<&str>>> = vec![
            vec![
                Some("a"),
                None,
                Some("ba"),
                Some("bax"),
                Some("da"),
                Some("dax"),
                Some("ca"),
                Some("cay"),
            ],
            vec![
                Some("d"),
                None,
                None,
                None,
                Some("dd"),
                Some("ddq"),
                Some("cd"),
                Some("cdy"),
            ],
            vec![
                Some("e"),
                None,
                None,
                None,
                None,
                None,
                Some("ce"),
                Some("cez"),
            ],
            vec![
                Some("f"),
                None,
                None,
                None,
                None,
                None,
                Some("cf"),
                Some("cfw"),
            ],
        ];
        let coords = vec![
            vec![0, 0],
            vec![0, 1],
            vec![1, 0],
            vec![1, 1],
            vec![2, 0],
            vec![2, 1],
            vec![3, 0],
            vec![3, 1],
        ];
        let rels = analogies(&forms, &coords, &[], 0, Settings::default(), None);
        let r1 = rels.iter().find(|r| r.cell == 1).expect("cell 1 analogy");
        assert_eq!(r1.analogy, Some((6, 7)));
    }
}
