use std::borrow::Cow;
use std::ops::RangeInclusive;

use crate::compile::{Atom, CompiledRule, Matcher, Pattern, Quantifier, ReplacementPart};
use crate::{Application, Direction};

/// A validated, executable sequence of sound laws.
///
/// [`RuleSet::compile`](crate::RuleSet::compile) makes one at run time;
/// [`Program::from_rules`] makes one as static data, from rules
/// [`Program::to_rust`] wrote, with no compile step.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Program<'a> {
    rules: Cow<'a, [CompiledRule<'a>]>,
}

impl<'a> Program<'a> {
    /// A program of already compiled rules, usable in a `static`: the rules
    /// as [`Program::to_rust`] writes them.
    ///
    /// ```
    /// use sound_law::compiled::*;
    ///
    /// const RULES: &[CompiledRule<'static>] = &[
    ///     // drop_final[once]: "a" => "" / "" _ "$"
    ///     CompiledRule {
    ///         name: B("drop_final"),
    ///         left: Pattern { atoms: B(&[]), anchored_at_start: false, anchored_at_end: false },
    ///         target: Pattern {
    ///             atoms: B(&[Atom {
    ///                 matcher: Matcher::Literal(B("a")),
    ///                 quantifier: Quantifier::One,
    ///                 capture: None,
    ///             }]),
    ///             anchored_at_start: false,
    ///             anchored_at_end: false,
    ///         },
    ///         right: Pattern { atoms: B(&[]), anchored_at_start: false, anchored_at_end: true },
    ///         excluded_left: None,
    ///         excluded_right: None,
    ///         replacement: B(&[]),
    ///         capture_count: 0,
    ///         direction: Direction::LeftToRight,
    ///         application: Application::Once,
    ///         required: B(&[B("a")]),
    ///     },
    /// ];
    /// static PROGRAM: Program<'static> = Program::from_rules(RULES);
    ///
    /// assert_eq!(PROGRAM.apply("papa"), "pap");
    /// ```
    pub const fn from_rules(rules: &'a [CompiledRule<'a>]) -> Self {
        Self {
            rules: Cow::Borrowed(rules),
        }
    }

    pub(crate) fn new(rules: Vec<CompiledRule<'a>>) -> Self {
        Self {
            rules: Cow::Owned(rules),
        }
    }

    /// The compiled rules, in order.
    pub fn rules(&self) -> &[CompiledRule<'a>] {
        &self.rules
    }

    /// Apply every rule once, in declaration order.
    pub fn apply(&self, input: &str) -> String {
        apply_rules(&self.rules, input)
    }
}

fn apply_rules(rules: &[CompiledRule], input: &str) -> String {
    let mut word = input.to_owned();
    let mut search = Search::new();
    for rule in rules {
        if let Some(next) = apply_rule(rule, &word, &mut search) {
            word = next;
        }
    }
    word
}

#[derive(Clone, Copy)]
struct Span {
    start: usize,
    end: usize,
}

struct FoundMatch {
    start: usize,
    end: usize,
    captures: Vec<Option<Span>>,
}

/// What a search changes as it goes: the captures so far, and the ends the
/// atoms being matched have yet to try (a stack, one run per atom). One
/// serves every rule of a program, so matching allocates nothing once it
/// has grown.
struct Search {
    captures: Vec<Option<Span>>,
    ends: Vec<usize>,
}

impl Search {
    fn new() -> Self {
        Self {
            captures: Vec::new(),
            ends: Vec::new(),
        }
    }
}

/// What follows a match up to a position; `true` ends the search.
type Next<'k> = dyn FnMut(&mut Search, usize) -> bool + 'k;

/// The word after one rule, or `None` where the rule doesn't match: a rule
/// costs nothing on a word without its required literals (in flexion, a
/// word without its trigger).
fn apply_rule(rule: &CompiledRule, input: &str, s: &mut Search) -> Option<String> {
    if !rule.required.iter().all(|r| input.contains(r.as_ref())) {
        return None;
    }
    s.captures.clear();
    s.captures.resize(rule.capture_count, None);
    if rule.application == Application::Iterative {
        return apply_iterative(rule, input, s);
    }
    if rule.target.atoms.is_empty() {
        return apply_insertion_rule(rule, input, s);
    }

    let matches = select_matches(rule, input, s);
    if matches.is_empty() {
        return None;
    }

    let mut output = String::with_capacity(input.len());
    let mut cursor = 0;
    for found in matches {
        output.push_str(&input[cursor..found.start]);
        render_replacement(rule, input, &found.captures, &mut output);
        cursor = found.end;
    }
    output.push_str(&input[cursor..]);
    Some(output)
}

/// An [`Application::Iterative`] rule: each match (or insertion) written
/// before the next is sought, past it in the rule's direction, so the
/// context it has passed reads the rule's output and the context ahead its
/// input. Every match consumes input, and an insertion tries each boundary
/// once, so this ends.
fn apply_iterative(rule: &CompiledRule, input: &str, s: &mut Search) -> Option<String> {
    let mut word = input.to_owned();
    let mut changed = false;
    let insertion = rule.target.atoms.is_empty();
    let rtl = rule.direction == Direction::RightToLeft;
    // Where the next match may start (left to right) or must end by.
    let mut at = if rtl { word.len() } else { 0 };
    let firsts = first_letters(&rule.target);
    loop {
        let found = if insertion {
            insertion_captures(rule, &word, at, s).map(|captures| FoundMatch {
                start: at,
                end: at,
                captures,
            })
        } else if rtl {
            find_previous_match(rule, &word, at, firsts.as_deref(), s)
        } else {
            find_next_match(rule, &word, at, firsts.as_deref(), s)
        };
        match found {
            Some(found) => {
                let mut next = String::with_capacity(word.len());
                next.push_str(word.get(..found.start).unwrap_or_default());
                render_replacement(rule, &word, &found.captures, &mut next);
                let written = next.len() - found.start;
                next.push_str(word.get(found.end..).unwrap_or_default());
                changed |= next != word;
                word = next;
                at = if rtl {
                    found.start
                } else {
                    found.start + written
                };
            }
            None if !insertion => break,
            None => {}
        }
        // An insertion tries the next boundary it hasn't passed.
        if insertion {
            let step = if rtl {
                word.get(..at).and_then(|w| w.chars().next_back())
            } else {
                word.get(at..).and_then(|w| w.chars().next())
            };
            match step {
                Some(c) if rtl => at -= c.len_utf8(),
                Some(c) => at += c.len_utf8(),
                None => break,
            }
        }
    }
    changed.then_some(word)
}

fn apply_insertion_rule(rule: &CompiledRule, input: &str, s: &mut Search) -> Option<String> {
    let mut insertions = Vec::new();
    let mut boundaries: Vec<usize> = boundaries(input, 0..=input.len()).collect();
    if rule.direction == Direction::RightToLeft {
        boundaries.reverse();
    }
    for boundary in boundaries {
        if let Some(captures) = insertion_captures(rule, input, boundary, s) {
            insertions.push((boundary, captures));
            if rule.application == Application::Once {
                break;
            }
        }
    }
    if insertions.is_empty() {
        return None;
    }
    insertions.sort_by_key(|(boundary, _)| *boundary);

    let mut output = String::with_capacity(input.len());
    let mut cursor = 0;
    let mut changed = false;

    // Unlike consuming matches, an insertion has no natural "next byte".
    // Enumerating the original boundaries exactly once gives it simultaneous
    // semantics and prevents emitted text from matching this rule recursively.
    for (boundary, captures) in insertions {
        output.push_str(&input[cursor..boundary]);
        let before_replacement = output.len();
        render_replacement(rule, input, &captures, &mut output);
        changed |= output.len() != before_replacement;
        cursor = boundary;
    }

    if !changed {
        return None;
    }
    output.push_str(&input[cursor..]);
    Some(output)
}

fn insertion_captures(
    rule: &CompiledRule,
    input: &str,
    boundary: usize,
    s: &mut Search,
) -> Option<Vec<Option<Span>>> {
    if (rule.target.anchored_at_start && boundary != 0)
        || (rule.target.anchored_at_end && boundary != input.len())
    {
        return None;
    }
    let mut found = None;
    left(&rule.left, input, boundary, s, &mut |s, _| {
        pattern(&rule.right, input, boundary, s, &mut |s, _| {
            let keep = !is_excluded(rule, input, boundary, boundary, s);
            if keep {
                found = Some(s.captures.clone());
            }
            keep
        })
    });
    found
}

fn select_matches(rule: &CompiledRule, input: &str, s: &mut Search) -> Vec<FoundMatch> {
    let mut selected = Vec::new();
    let firsts = first_letters(&rule.target);
    match rule.direction {
        Direction::LeftToRight => {
            let mut cursor = 0;
            while let Some(found) = find_next_match(rule, input, cursor, firsts.as_deref(), s) {
                cursor = found.end;
                selected.push(found);
                if rule.application == Application::Once {
                    break;
                }
            }
        }
        Direction::RightToLeft => {
            let mut edge = input.len();
            while let Some(found) = find_previous_match(rule, input, edge, firsts.as_deref(), s) {
                edge = found.start;
                selected.push(found);
                if rule.application == Application::Once {
                    break;
                }
            }
            selected.sort_by_key(|found| found.start);
        }
    }
    selected
}

fn find_next_match(
    rule: &CompiledRule,
    input: &str,
    search_from: usize,
    firsts: Option<&[char]>,
    s: &mut Search,
) -> Option<FoundMatch> {
    for start in boundaries(input, search_from..=input.len()) {
        if rule.target.anchored_at_start && start != 0 {
            break;
        }
        if !may_begin(firsts, input, start) {
            continue;
        }
        if let Some(found) = match_at(rule, input, start, None, s) {
            return Some(found);
        }
    }
    None
}

fn find_previous_match(
    rule: &CompiledRule,
    input: &str,
    through: usize,
    firsts: Option<&[char]>,
    s: &mut Search,
) -> Option<FoundMatch> {
    for start in boundaries(input, 0..=through).rev() {
        if !may_begin(firsts, input, start) {
            continue;
        }
        if let Some(found) = match_at(rule, input, start, Some(through), s) {
            return Some(found);
        }
    }
    None
}

/// The first match whose target starts at `start`: its left context, the
/// longest target and its right context, in that order (a left context may
/// capture what the target refers back to). The target is tested first, on
/// its own, so most positions cost one comparison.
fn match_at(
    rule: &CompiledRule,
    input: &str,
    start: usize,
    must_end_by: Option<usize>,
    s: &mut Search,
) -> Option<FoundMatch> {
    if !may_start(&rule.target, input, start) {
        return None;
    }
    let mut found = None;
    left(&rule.left, input, start, s, &mut |s, _| {
        pattern(&rule.target, input, start, s, &mut |s, end| {
            // Nullable pieces are useful inside real patterns, but consuming
            // rules must make progress. Pure insertion has a separate path.
            end != start
                && must_end_by.is_none_or(|edge| end <= edge)
                && pattern(&rule.right, input, end, s, &mut |s, _| {
                    let keep = !is_excluded(rule, input, start, end, s);
                    if keep {
                        found = Some(FoundMatch {
                            start,
                            end,
                            captures: s.captures.clone(),
                        });
                    }
                    keep
                })
        })
    });
    found
}

/// The letters a match of `target` must start with, when its first atom
/// must match and is a literal or a class of non-empty members: a cheaper
/// test than [`may_start`], run at every position, that rejects no more
/// than it does.
fn first_letters(target: &Pattern) -> Option<Vec<char>> {
    let atom = target.atoms.first()?;
    if !matches!(atom.quantifier, Quantifier::One | Quantifier::OneOrMore) {
        return None;
    }
    match &atom.matcher {
        Matcher::Literal(literal) => literal.chars().next().map(|c| vec![c]),
        Matcher::Class(members) => members.iter().map(|m| m.chars().next()).collect(),
        _ => None,
    }
}

/// Whether a match may begin at `at`: its first letter is one of `firsts`
/// (any, without them).
fn may_begin(firsts: Option<&[char]>, input: &str, at: usize) -> bool {
    firsts.is_none_or(|firsts| {
        input
            .get(at..)
            .and_then(|rest| rest.chars().next())
            .is_some_and(|c| firsts.contains(&c))
    })
}

/// Whether a pattern's first atom, if it must match, matches at `at`
/// (whatever has been captured): a match can't start where it doesn't.
fn may_start(pattern: &Pattern, input: &str, at: usize) -> bool {
    match pattern.atoms.first() {
        Some(atom)
            if matches!(atom.quantifier, Quantifier::One | Quantifier::OneOrMore)
                && !matches!(atom.matcher, Matcher::Backreference(_) | Matcher::Either(_)) =>
        {
            unit_ends(&atom.matcher, input, at, &[]).next().is_some()
        }
        _ => !pattern.anchored_at_start || at == 0,
    }
}

fn is_excluded(
    rule: &CompiledRule,
    input: &str,
    target_start: usize,
    target_end: usize,
    s: &mut Search,
) -> bool {
    let (Some(left_pattern), Some(right)) = (&rule.excluded_left, &rule.excluded_right) else {
        return false;
    };
    left(left_pattern, input, target_start, s, &mut |s, _| {
        pattern(right, input, target_end, s, &mut |_, _| true)
    })
}

/// Matches of a left context ending at `end`, those starting leftmost
/// first.
fn left(context: &Pattern, input: &str, end: usize, s: &mut Search, next: &mut Next) -> bool {
    if nearest_on_tier(context, input, end, s, next) {
        return true;
    }
    let first = if context.atoms.is_empty() {
        end
    } else {
        earliest(context, input, end)
    };
    boundaries(input, first..=end).any(|start| {
        may_start(context, input, start)
            && pattern(context, input, start, s, &mut |s, at| {
                at == end && next(s, at)
            })
    })
}

/// A left context that is a letter of a tier, or none, and then letters off
/// it (`{t:V?}{g:!V*}`: the letter optional, both atoms on one list of
/// single characters, a narrower shape than [`earliest`] takes): the one match
/// the search below finds first, taken directly: the tier's last letter
/// before `end` (or none, at the form's start) and the letters after it.
/// Whether `next` took it; if not, the search runs as for any context.
fn nearest_on_tier(
    context: &Pattern,
    input: &str,
    end: usize,
    s: &mut Search,
    next: &mut Next,
) -> bool {
    let [letter, gap] = context.atoms.as_ref() else {
        return false;
    };
    let (Matcher::Class(on), Matcher::NotClass(off)) = (&letter.matcher, &gap.matcher) else {
        return false;
    };
    let single = |m: &Cow<str>| m.chars().count() == 1;
    if context.anchored_at_start
        || context.anchored_at_end
        || letter.quantifier != Quantifier::Optional
        || gap.quantifier != Quantifier::ZeroOrMore
        || on != off
        || !on.iter().all(single)
    {
        return false;
    }
    let Some(before) = input.get(..end) else {
        return false;
    };
    let on_tier = |c: char| on.iter().any(|m| m.starts_with(c));
    let (start, after) = match before.char_indices().rev().find(|&(_, c)| on_tier(c)) {
        Some((at, c)) => (at, at + c.len_utf8()),
        None => (0, 0),
    };
    let spans = [
        (letter.capture, Span { start, end: after }),
        (gap.capture, Span { start: after, end }),
    ];
    let mut previous = [None, None];
    for ((capture, span), old) in spans.iter().zip(previous.iter_mut()) {
        if let Some(slot) = capture.and_then(|c| s.captures.get_mut(c)) {
            *old = Some(slot.replace(*span));
        }
    }
    let found = next(s, end);
    // Restored last first, as the general search unwinds them (two atoms
    // may share a capture).
    for ((capture, _), old) in spans.iter().zip(previous).rev() {
        if let Some((slot, old)) = capture.and_then(|c| s.captures.get_mut(c)).zip(old) {
            *slot = old;
        }
    }
    found
}

/// Where a match of a left context ending at `end` can start, at the
/// earliest. A context that is a letter (or none) and then letters off a
/// tier (`{t:V?}{g:!V*}`: the nearest vowel before, or none) can't start
/// before the last tier letter before `end`, less its first letter's
/// length: its gap can't cross that letter. Any other: the start of the
/// form.
fn earliest(context: &Pattern, input: &str, end: usize) -> usize {
    if context.anchored_at_start {
        return 0;
    }
    // A context of bounded length starts at most that far back.
    if let Some(longest) = longest(context) {
        return end.saturating_sub(longest);
    }
    let [first, gap] = context.atoms.as_ref() else {
        return 0;
    };
    let (Matcher::Class(on), Matcher::NotClass(off)) = (&first.matcher, &gap.matcher) else {
        return 0;
    };
    if !matches!(first.quantifier, Quantifier::One | Quantifier::Optional)
        || gap.quantifier != Quantifier::ZeroOrMore
    {
        return 0;
    }
    let begins = |i: usize| {
        let rest = input.get(i..).unwrap_or_default();
        off.iter().any(|m| rest.starts_with(m.as_ref()))
    };
    let last = (0..end)
        .rev()
        .find(|&i| input.is_char_boundary(i) && begins(i));
    let longest = on.iter().map(|m| m.len()).max().unwrap_or(0);
    last.map_or(0, |i| (i + 1).saturating_sub(longest))
}

/// The most bytes a match of `pattern` can span, if it is bounded: no
/// atom repeats, and none refers back to a capture.
fn longest(pattern: &Pattern) -> Option<usize> {
    pattern.atoms.iter().try_fold(0usize, |n, atom| {
        if matches!(
            atom.quantifier,
            Quantifier::ZeroOrMore | Quantifier::OneOrMore
        ) {
            return None;
        }
        let most = match &atom.matcher {
            Matcher::Literal(l) => l.len(),
            Matcher::Class(members) => members.iter().map(|m| m.len()).max().unwrap_or(0),
            Matcher::NotClass(_) | Matcher::Any => char::MAX.len_utf8(),
            Matcher::WordBoundary | Matcher::NotAhead(_) => 0,
            // Unbounded if any branch is.
            Matcher::Either(patterns) => patterns
                .iter()
                .try_fold(0, |most, p| Some(most.max(longest(p)?)))?,
            Matcher::Backreference(_) => return None,
        };
        Some(n + most)
    })
}

/// Matches of a pattern from `start`, greediest first, each passed on to
/// `next` until it ends the search.
fn pattern(pattern: &Pattern, input: &str, start: usize, s: &mut Search, next: &mut Next) -> bool {
    (!pattern.anchored_at_start || start == 0) && atoms(pattern, 0, input, start, s, next)
}

fn atoms(
    pattern: &Pattern,
    index: usize,
    input: &str,
    at: usize,
    s: &mut Search,
    next: &mut Next,
) -> bool {
    let Some(atom) = pattern.atoms.get(index) else {
        return (!pattern.anchored_at_end || at == input.len()) && next(s, at);
    };
    let base = s.ends.len();
    push_ends(atom, input, at, s);
    let top = s.ends.len();
    let mut found = false;
    for i in base..top {
        let Some(&end) = s.ends.get(i) else { break };
        let span = Some(Span { start: at, end });
        let previous = atom
            .capture
            .and_then(|c| s.captures.get_mut(c))
            .map(|slot| std::mem::replace(slot, span));
        found = atoms(pattern, index + 1, input, end, s, next);
        if let Some((slot, previous)) = atom
            .capture
            .and_then(|c| s.captures.get_mut(c))
            .zip(previous)
        {
            *slot = previous;
        }
        if found {
            break;
        }
    }
    s.ends.truncate(base);
    found
}

/// Push the ends `atom` reaches from `at`, each once, greatest first: greedy.
fn push_ends(atom: &Atom, input: &str, at: usize, s: &mut Search) {
    // Where any of several patterns ends, the farthest first.
    if let Matcher::Either(patterns) = &atom.matcher {
        let mut ends = Vec::new();
        for p in patterns.iter() {
            pattern(p, input, at, s, &mut |_, end| {
                ends.push(end);
                false
            });
        }
        ends.sort_unstable_by(|a, b| b.cmp(a));
        ends.dedup();
        s.ends.extend(ends);
        return;
    }
    let base = s.ends.len();
    let (zero, many) = match atom.quantifier {
        Quantifier::One => (false, false),
        Quantifier::Optional => (true, false),
        Quantifier::ZeroOrMore => (true, true),
        Quantifier::OneOrMore => (false, true),
    };
    // A class can reach one end along two paths; anything else steps along
    // one, never back.
    let check = !many || matches!(atom.matcher, Matcher::Class(_));
    let (mut position, mut expanded) = (at, base);
    loop {
        for end in unit_ends(&atom.matcher, input, position, &s.captures) {
            // Quantified matchers must make progress. A one-shot empty
            // backreference remains valid, but cannot make `*` loop forever.
            if !(many && end == position)
                && !(check && s.ends.get(base..).is_some_and(|e| e.contains(&end)))
            {
                s.ends.push(end);
            }
        }
        match s.ends.get(expanded) {
            Some(&end) if many => (position, expanded) = (end, expanded + 1),
            _ => break,
        }
    }
    if zero && !s.ends.get(base..).is_some_and(|e| e.contains(&at)) {
        s.ends.push(at);
    }
    if let Some(ends) = s.ends.get_mut(base..) {
        ends.sort_unstable_by(|a, b| b.cmp(a));
    }
}

/// Where one unit of `matcher` can end, matched at `at`.
fn unit_ends<'m, 'p>(
    matcher: &'m Matcher<'p>,
    input: &'m str,
    at: usize,
    captures: &[Option<Span>],
) -> impl Iterator<Item = usize> + use<'m, 'p> {
    let rest = input.get(at..).unwrap_or_default();
    let next_char = || rest.chars().next().map(|ch| at + ch.len_utf8());
    let (members, one): (&[Cow<str>], _) = match matcher {
        Matcher::Class(members) => (members, None),
        Matcher::Literal(literal) => (
            &[],
            rest.starts_with(literal.as_ref())
                .then(|| at + literal.len()),
        ),
        Matcher::NotClass(members) => (
            &[],
            next_char().filter(|_| !members.iter().any(|m| rest.starts_with(m.as_ref()))),
        ),
        Matcher::Any => (&[], next_char()),
        Matcher::WordBoundary => (&[], is_word_boundary(input, at).then_some(at)),
        Matcher::Backreference(capture) => (
            &[],
            captured(input, captures, *capture)
                .filter(|text| rest.starts_with(text))
                .map(|text| at + text.len()),
        ),
        Matcher::NotAhead(members) => (
            &[],
            (!members.iter().any(|m| rest.starts_with(m.as_ref()))).then_some(at),
        ),
        // Patterns, matched by `push_ends`.
        Matcher::Either(_) => (&[], None),
    };
    members
        .iter()
        .filter(move |member| rest.starts_with(member.as_ref()))
        .map(move |member| at + member.len())
        .chain(one)
}

fn is_word_boundary(input: &str, position: usize) -> bool {
    let previous = input[..position].chars().next_back();
    let next = input[position..].chars().next();
    match (previous, next) {
        (None, _) | (_, None) => true,
        (Some(previous), Some(next)) => previous.is_whitespace() != next.is_whitespace(),
    }
}

fn render_replacement(
    rule: &CompiledRule,
    input: &str,
    captures: &[Option<Span>],
    output: &mut String,
) {
    for part in rule.replacement.iter() {
        match part {
            ReplacementPart::Literal(literal) => output.push_str(literal),
            // Every successful match sets the captures a compiled
            // replacement names, and compiling checks that a map covers its
            // capture: nothing here is ever missing.
            ReplacementPart::Capture(capture) => {
                if let Some(captured) = captured(input, captures, *capture) {
                    output.push_str(captured);
                }
            }
            ReplacementPart::MappedCapture { capture, entries } => {
                if let Some((_, mapped)) = captured(input, captures, *capture)
                    .and_then(|c| entries.iter().find(|(source, _)| source == c))
                {
                    output.push_str(mapped);
                }
            }
            // An optional key that matched nothing is the empty key.
            ReplacementPart::AgreeingCapture {
                capture,
                key,
                entries,
            } => {
                let k = captured(input, captures, *key).unwrap_or_default();
                if let Some((_, _, mapped)) = captured(input, captures, *capture)
                    .and_then(|c| entries.iter().find(|(source, x, _)| source == c && x == k))
                {
                    output.push_str(mapped);
                }
            }
        }
    }
}

/// The text capture `capture` matched.
fn captured<'i>(input: &'i str, captures: &[Option<Span>], capture: usize) -> Option<&'i str> {
    let span = captures.get(capture).copied().flatten()?;
    input.get(span.start..span.end)
}

/// The character boundaries of `input` in `range`.
fn boundaries(
    input: &str,
    range: RangeInclusive<usize>,
) -> impl DoubleEndedIterator<Item = usize> + '_ {
    range.filter(|&index| input.is_char_boundary(index))
}

#[cfg(test)]
mod tests {
    use super::longest;
    use crate::compile::{Atom, Matcher, Pattern, Quantifier};
    use std::borrow::Cow::Borrowed;

    fn pattern(atoms: &'static [Atom<'static>]) -> Pattern<'static> {
        Pattern {
            atoms: Borrowed(atoms),
            anchored_at_start: false,
            anchored_at_end: false,
        }
    }

    #[test]
    fn an_alternative_with_an_unbounded_branch_is_unbounded() {
        const STAR: Atom<'static> = Atom {
            matcher: Matcher::Literal(Borrowed("c")),
            quantifier: Quantifier::ZeroOrMore,
            capture: None,
        };
        const A: Atom<'static> = Atom {
            matcher: Matcher::Literal(Borrowed("a")),
            quantifier: Quantifier::One,
            capture: None,
        };
        let either = |branches: Vec<Pattern<'static>>| Pattern {
            atoms: std::borrow::Cow::Owned(vec![Atom {
                matcher: Matcher::Either(std::borrow::Cow::Owned(branches)),
                quantifier: Quantifier::One,
                capture: None,
            }]),
            anchored_at_start: false,
            anchored_at_end: false,
        };
        assert_eq!(
            longest(&either(vec![pattern(&[STAR]), pattern(&[A])])),
            None
        );
        assert_eq!(
            longest(&either(vec![pattern(&[A]), pattern(&[STAR])])),
            None
        );
        assert_eq!(
            longest(&either(vec![pattern(&[A]), pattern(&[A, A])])),
            Some(2)
        );
    }
}
