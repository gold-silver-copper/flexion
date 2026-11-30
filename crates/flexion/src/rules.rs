//! Layer 5's tagging rules: in order, what to change in a word's tag and
//! when, learned from a treebank's errors (transformation-based learning,
//! Brill 1995) and written as Rust with [`rule!`](crate::rule).
//!
//! A word starts at its likeliest tag (from the treebank's lexicon, else its
//! ending and Layer 2), then each rule rewrites every word it holds for, all
//! at once, before the next rule runs. A rule only moves a word to one of
//! its candidate tags (what the lexicon, its ending or Layer 2 allow), the
//! one closest to its tag now.

use crate::tagger::Upos;
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::hash::{BuildHasherDefault, Hasher};

/// A rule's text: borrowed in a printed program, owned when learned.
pub type Text = Cow<'static, str>;

/// What a rule changes in a word's tag.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Change {
    /// Its part of speech: to the closest candidate with that one.
    Upos(Upos),
    /// One feature's value (`_`: none), to the closest candidate with `to`.
    Feat { key: Text, from: Text, to: Text },
}

/// What must hold for a rule to change a word. An offset counts words from
/// it (`-1`: the word before, `0`: the word itself); for `NearWord` and
/// `NearFeat` it is how far to look (`-3`: one of the three words before).
/// Words are lowercase; tags are the ones the words have before the rule.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum When {
    /// The word there is this one.
    Word(i8, Text),
    /// The word there ends in these letters (one to three).
    Ends(i8, Text),
    /// The word there is tagged with this part of speech.
    Tag(i8, Upos),
    /// The word there is tagged with this part of speech and feature value.
    Feat(i8, Upos, Text, Text),
    /// There is no word there (the sentence ends).
    Edge(i8),
    /// One of the words there is this one.
    NearWord(i8, Text),
    /// One of the words there is tagged so.
    NearFeat(i8, Upos, Text, Text),
    /// Layer 2 reads the word with this feature value (key `UPOS`: as this
    /// part of speech).
    Reads(Text, Text),
}

/// One rule: words tagged `upos` (and, for a feature change, with its
/// `from` value) change as `change` says where all of `when` hold. `fixes`
/// and `breaks`: how many errors (a wrong part of speech or one wrong
/// feature each) it fixed and made on the training treebank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagRule {
    pub upos: Upos,
    pub change: Change,
    pub when: Cow<'static, [When]>,
    pub fixes: u32,
    pub breaks: u32,
}

/// A tagging rule, as [`TagRule`]s are printed.
///
/// ```
/// use flexion::{Upos, rule, rules::{Change, TagRule, When}};
/// const RULES: &[TagRule] = &[
///     rule!(Noun "Case": "Nom" => "Acc" if tag(-1, Verb), near_word(-3, "в"); 412, 37),
///     rule!(Adj => Noun if edge(1); 20, 3),
/// ];
/// assert_eq!(RULES[1].change, Change::Upos(Upos::Noun));
/// assert_eq!(RULES[0].when[1], When::NearWord(-3, "в".into()));
/// assert_eq!(
///     RULES[0].to_string(),
///     r#"rule!(Noun "Case": "Nom" => "Acc" if tag(-1, Verb), near_word(-3, "в"); 412, 37)"#
/// );
/// ```
#[macro_export]
macro_rules! rule {
    ($u:ident => $to:ident $(if $($c:ident ($($a:tt)*)),+)?; $f:literal, $b:literal) => {
        $crate::rules::TagRule {
            upos: $crate::Upos::$u,
            change: $crate::rules::Change::Upos($crate::Upos::$to),
            when: ::std::borrow::Cow::Borrowed(&[$($($crate::__when!($c($($a)*))),+)?]),
            fixes: $f,
            breaks: $b,
        }
    };
    ($u:ident $k:literal: $from:literal => $to:literal $(if $($c:ident ($($a:tt)*)),+)?;
        $f:literal, $b:literal) => {
        $crate::rules::TagRule {
            upos: $crate::Upos::$u,
            change: $crate::rules::Change::Feat {
                key: ::std::borrow::Cow::Borrowed($k),
                from: ::std::borrow::Cow::Borrowed($from),
                to: ::std::borrow::Cow::Borrowed($to),
            },
            when: ::std::borrow::Cow::Borrowed(&[$($($crate::__when!($c($($a)*))),+)?]),
            fixes: $f,
            breaks: $b,
        }
    };
}

/// One condition of a [`rule!`].
#[doc(hidden)]
#[macro_export]
macro_rules! __when {
    (word($d:literal, $w:literal)) => {
        $crate::rules::When::Word($d, ::std::borrow::Cow::Borrowed($w))
    };
    (ends($d:literal, $s:literal)) => {
        $crate::rules::When::Ends($d, ::std::borrow::Cow::Borrowed($s))
    };
    (tag($d:literal, $u:ident)) => {
        $crate::rules::When::Tag($d, $crate::Upos::$u)
    };
    (tag($d:literal, $u:ident, $k:literal: $v:literal)) => {
        $crate::rules::When::Feat(
            $d,
            $crate::Upos::$u,
            ::std::borrow::Cow::Borrowed($k),
            ::std::borrow::Cow::Borrowed($v),
        )
    };
    (edge($d:literal)) => {
        $crate::rules::When::Edge($d)
    };
    (near_word($d:literal, $w:literal)) => {
        $crate::rules::When::NearWord($d, ::std::borrow::Cow::Borrowed($w))
    };
    (near($d:literal, $u:ident, $k:literal: $v:literal)) => {
        $crate::rules::When::NearFeat(
            $d,
            $crate::Upos::$u,
            ::std::borrow::Cow::Borrowed($k),
            ::std::borrow::Cow::Borrowed($v),
        )
    };
    (reads($k:literal: $v:literal)) => {
        $crate::rules::When::Reads(
            ::std::borrow::Cow::Borrowed($k),
            ::std::borrow::Cow::Borrowed($v),
        )
    };
}

impl fmt::Display for When {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            When::Word(d, w) => write!(f, "word({d}, {w:?})"),
            When::Ends(d, s) => write!(f, "ends({d}, {s:?})"),
            When::Tag(d, u) => write!(f, "tag({d}, {u:?})"),
            When::Feat(d, u, k, v) => write!(f, "tag({d}, {u:?}, {k:?}: {v:?})"),
            When::Edge(d) => write!(f, "edge({d})"),
            When::NearWord(d, w) => write!(f, "near_word({d}, {w:?})"),
            When::NearFeat(d, u, k, v) => write!(f, "near({d}, {u:?}, {k:?}: {v:?})"),
            When::Reads(k, v) => write!(f, "reads({k:?}: {v:?})"),
        }
    }
}

/// The rule as [`rule!`] reads it.
impl fmt::Display for TagRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rule!({:?} ", self.upos)?;
        match &self.change {
            Change::Upos(u) => write!(f, "=> {u:?}")?,
            Change::Feat { key, from, to } => write!(f, "{key:?}: {from:?} => {to:?}")?,
        }
        for (n, w) in self.when.iter().enumerate() {
            write!(f, "{}{w}", if n == 0 { " if " } else { ", " })?;
        }
        write!(f, "; {}, {})", self.fixes, self.breaks)
    }
}

/// `rules` as a Rust module: a `RULES` constant, in the order they run.
pub fn program(rules: &[TagRule], about: &str) -> String {
    let mut out = format!(
        "//! Tagging rules learned from {about}, run in order (see `flexion::rules`).\n\
         //! Each ends with the errors it fixed and made in training.\n\n\
         use flexion::{{rule, rules::TagRule}};\n\npub const RULES: &[TagRule] = &[\n"
    );
    for r in rules {
        out.push_str(&format!("    {r},\n"));
    }
    out.push_str("];\n");
    out
}

// ---- Running and learning rules, on interned symbols. ----

/// The symbol of `_` (no value).
pub(crate) const ABSENT: u32 = 0;
/// The key of a part of speech (its values are [`Upos::index`]es).
pub(crate) const UPOS: u32 = 1;
/// What a word or ending training never saw is.
pub(crate) const UNSEEN: u32 = u32::MAX;
/// What a rule's text training never saw is (never a word's).
pub(crate) const NEVER: u32 = u32::MAX - 1;
/// How far `NearWord` and `NearFeat` look when learned.
const NEAR: i8 = 3;
/// The longest ending a rule tests.
pub(crate) const ENDS: usize = 3;
/// A rule is kept while it fixes at least this many more errors than it makes.
const MIN_GAIN: i64 = 2;
/// Candidates scored exactly in a round once one worth keeping is found.
const SCORED: usize = 64;
/// At most this many rules.
const MAX_RULES: usize = 3000;

/// Words, endings, feature keys and values, by number.
#[derive(Debug, Clone)]
pub(crate) struct Symbols {
    ids: HashMap<String, u32>,
    names: Vec<String>,
}

impl Symbols {
    pub(crate) fn new() -> Self {
        let mut s = Self {
            ids: HashMap::new(),
            names: Vec::new(),
        };
        s.intern("_");
        s.intern("UPOS");
        s
    }

    pub(crate) fn intern(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.ids.get(s) {
            return id;
        }
        let id = u32::try_from(self.names.len()).unwrap_or(NEVER);
        self.ids.insert(s.to_string(), id);
        self.names.push(s.to_string());
        id
    }

    /// `s`'s symbol, [`UNSEEN`] if training never saw it.
    pub(crate) fn get(&self, s: &str) -> u32 {
        self.ids.get(s).copied().unwrap_or(UNSEEN)
    }

    fn name(&self, id: u32) -> Text {
        Cow::Owned(self.names.get(id as usize).cloned().unwrap_or_default())
    }
}

/// A tag by symbols: its part of speech and `(key, value)`s, by key.
#[derive(Debug, Clone)]
pub(crate) struct Sig {
    pub(crate) upos: Upos,
    pub(crate) feats: Vec<(u32, u32)>,
}

impl Sig {
    fn value(&self, key: u32) -> u32 {
        if key == UPOS {
            return self.upos.index() as u32;
        }
        self.feats
            .binary_search_by_key(&key, |p| p.0)
            .ok()
            .and_then(|i| self.feats.get(i))
            .map_or(ABSENT, |p| p.1)
    }
}

/// Errors between `a` and `b`: their part of speech, and each feature.
fn dist(a: &Sig, b: &Sig) -> i64 {
    let mut d = i64::from(a.upos != b.upos);
    let (mut x, mut y) = (a.feats.iter().peekable(), b.feats.iter().peekable());
    loop {
        match (x.peek(), y.peek()) {
            (Some(p), Some(q)) if p.0 == q.0 => {
                d += i64::from(p.1 != q.1);
                x.next();
                y.next();
            }
            (Some(p), Some(q)) if p.0 < q.0 => {
                d += 1;
                x.next();
            }
            (Some(_), Some(_)) | (None, Some(_)) => {
                d += 1;
                y.next();
            }
            (Some(_), None) => {
                d += 1;
                x.next();
            }
            (None, None) => return d,
        }
    }
}

/// What `a` and `b` have in common: their part of speech, and each value.
fn shared(a: &Sig, b: &Sig) -> i64 {
    let same = a
        .feats
        .iter()
        .filter(|p| b.feats.binary_search(p).is_ok())
        .count();
    i64::from(a.upos == b.upos) + i64::try_from(same).unwrap_or(i64::MAX)
}

/// One sentence's words for the rules: their symbols, endings (one to
/// [`ENDS`] letters), what Layer 2 reads each as, and each one's candidate
/// tags (the likeliest first).
#[derive(Debug, Clone, Default)]
pub(crate) struct Words {
    pub(crate) words: Vec<u32>,
    pub(crate) ends: Vec<[u32; ENDS]>,
    pub(crate) reads: Vec<Vec<(u32, u32)>>,
    pub(crate) cands: Vec<Vec<u32>>,
}

/// A condition by symbols. `Always` fills a learned rule's unused place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Cond {
    Always,
    Word(i8, u32),
    Ends(i8, u8, u32),
    Tag(i8, Upos),
    Feat(i8, Upos, u32, u32),
    Edge(i8),
    NearWord(i8, u32),
    NearFeat(i8, Upos, u32, u32),
    Reads(u32, u32),
}

/// A rule by symbols (`key` [`UPOS`]: `to` is a part of speech's index).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Compiled {
    upos: Upos,
    key: u32,
    from: u32,
    to: u32,
    when: Vec<Cond>,
}

/// `rule` by `sym`'s symbols; text training never saw never matches.
pub(crate) fn compile(rule: &TagRule, sym: &Symbols) -> Compiled {
    let get = |s: &str| match sym.get(s) {
        UNSEEN => NEVER,
        id => id,
    };
    let value = |k: &str, v: &str| match (k, Upos::parse(v)) {
        ("UPOS", Some(u)) => u.index() as u32,
        ("UPOS", None) => NEVER,
        _ => get(v),
    };
    let (key, from, to) = match &rule.change {
        Change::Upos(u) => (UPOS, ABSENT, u.index() as u32),
        Change::Feat { key, from, to } => (get(key), get(from), get(to)),
    };
    let when = rule
        .when
        .iter()
        .map(|w| match w {
            When::Word(d, s) => Cond::Word(*d, get(s)),
            When::Ends(d, s) => match u8::try_from(s.chars().count()) {
                Ok(n @ 1..=3) => Cond::Ends(*d, n, get(s)),
                _ => Cond::Ends(*d, 1, NEVER),
            },
            When::Tag(d, u) => Cond::Tag(*d, *u),
            When::Feat(d, u, k, v) => Cond::Feat(*d, *u, get(k), get(v)),
            When::Edge(d) => Cond::Edge(*d),
            When::NearWord(d, s) => Cond::NearWord(*d, get(s)),
            When::NearFeat(d, u, k, v) => Cond::NearFeat(*d, *u, get(k), get(v)),
            When::Reads(k, v) => Cond::Reads(get(k), value(k, v)),
        })
        .collect();
    Compiled {
        upos: rule.upos,
        key,
        from,
        to,
        when,
    }
}

/// `rule` as text, with its counts.
fn readable(rule: &Compiled, sym: &Symbols, fixes: u32, breaks: u32) -> TagRule {
    let name = |id: u32| sym.name(id);
    let upos_name = |id: u32| Upos::from_index(id as usize).unwrap_or(Upos::X);
    let change = if rule.key == UPOS {
        Change::Upos(upos_name(rule.to))
    } else {
        Change::Feat {
            key: name(rule.key),
            from: name(rule.from),
            to: name(rule.to),
        }
    };
    let when = rule
        .when
        .iter()
        .filter_map(|c| {
            Some(match *c {
                Cond::Always => return None,
                Cond::Word(d, s) => When::Word(d, name(s)),
                Cond::Ends(d, _, s) => When::Ends(d, name(s)),
                Cond::Tag(d, u) => When::Tag(d, u),
                Cond::Feat(d, u, k, v) => When::Feat(d, u, name(k), name(v)),
                Cond::Edge(d) => When::Edge(d),
                Cond::NearWord(d, s) => When::NearWord(d, name(s)),
                Cond::NearFeat(d, u, k, v) => When::NearFeat(d, u, name(k), name(v)),
                Cond::Reads(UPOS, v) => {
                    When::Reads(name(UPOS), Cow::Owned(upos_name(v).to_string()))
                }
                Cond::Reads(k, v) => When::Reads(name(k), name(v)),
            })
        })
        .collect::<Vec<_>>();
    TagRule {
        upos: rule.upos,
        change,
        when: Cow::Owned(when),
        fixes,
        breaks,
    }
}

/// Whether `c` holds for word `i` of `w`, its words tagged `tags`.
fn holds(c: Cond, w: &Words, tags: &[u32], sigs: &[Sig], i: usize) -> bool {
    let n = w.words.len();
    let at = |d: i8| i.checked_add_signed(isize::from(d)).filter(|&j| j < n);
    let sig = |j: usize| tags.get(j).and_then(|&t| sigs.get(t as usize));
    let near = |d: i8, test: &dyn Fn(usize) -> bool| {
        (1..=d.unsigned_abs()).any(|k| {
            let step = i8::try_from(k).unwrap_or(i8::MAX) * d.signum();
            at(step).is_some_and(test)
        })
    };
    match c {
        Cond::Always => true,
        Cond::Word(d, s) => at(d).and_then(|j| w.words.get(j)) == Some(&s),
        Cond::Ends(d, len, s) => {
            at(d)
                .and_then(|j| w.ends.get(j))
                .and_then(|e| e.get(usize::from(len).wrapping_sub(1)))
                == Some(&s)
        }
        Cond::Tag(d, u) => at(d).and_then(sig).is_some_and(|g| g.upos == u),
        Cond::Feat(d, u, k, v) => at(d)
            .and_then(sig)
            .is_some_and(|g| g.upos == u && g.value(k) == v),
        Cond::Edge(d) => at(d).is_none(),
        Cond::NearWord(d, s) => near(d, &|j| w.words.get(j) == Some(&s)),
        Cond::NearFeat(d, u, k, v) => near(d, &|j| {
            sig(j).is_some_and(|g| g.upos == u && g.value(k) == v)
        }),
        Cond::Reads(k, v) => w.reads.get(i).is_some_and(|r| r.contains(&(k, v))),
    }
}

/// The candidate of word `i` that `rule` moves it to, if it changes it: of
/// the candidates with the rule's part of speech or value, the one closest
/// to its tag now (ties to the likelier).
fn target(rule: &Compiled, w: &Words, tags: &[u32], sigs: &[Sig], i: usize) -> Option<u32> {
    let cur = *tags.get(i)?;
    let now = sigs.get(cur as usize)?;
    if now.upos != rule.upos || (rule.key != UPOS && now.value(rule.key) != rule.from) {
        return None;
    }
    if !rule.when.iter().all(|&c| holds(c, w, tags, sigs, i)) {
        return None;
    }
    let mut best: Option<(i64, u32)> = None;
    for &c in w.cands.get(i)? {
        let Some(s) = sigs.get(c as usize) else {
            continue;
        };
        if c == cur || s.value(rule.key) != rule.to || (rule.key != UPOS && s.upos != now.upos) {
            continue;
        }
        let near = shared(now, s);
        if best.is_none_or(|(b, _)| near > b) {
            best = Some((near, c));
        }
    }
    best.map(|b| b.1)
}

/// Run `rules` over one sentence's `tags`, in order.
pub(crate) fn run(rules: &[Compiled], w: &Words, tags: &mut [u32], sigs: &[Sig]) {
    let mut moves = Vec::new();
    for r in rules {
        moves.clear();
        moves.extend((0..tags.len()).filter_map(|i| target(r, w, tags, sigs, i).map(|t| (i, t))));
        for &(i, t) in &moves {
            if let Some(x) = tags.get_mut(i) {
                *x = t;
            }
        }
    }
}

/// The conditions a rule fixing word `i` may have (one or two), for a
/// change of `key` to `to`. Neighbours' values are tested on `key` and
/// `agree` (case, if the treebank has it).
#[allow(clippy::too_many_arguments)]
fn conditions(
    w: &Words,
    tags: &[u32],
    sigs: &[Sig],
    i: usize,
    key: u32,
    to: u32,
    agree: u32,
    out: &mut Vec<(Cond, Cond)>,
) {
    let n = w.words.len();
    let at = |d: i8| i.checked_add_signed(isize::from(d)).filter(|&j| j < n);
    let sig = |j: usize| tags.get(j).and_then(|&t| sigs.get(t as usize));
    let keys: Vec<u32> = [key, agree]
        .into_iter()
        .filter(|&k| k != UPOS && k != UNSEEN)
        .fold(Vec::new(), |mut v, k| {
            if !v.contains(&k) {
                v.push(k);
            }
            v
        });
    let mut one: Vec<Cond> = vec![Cond::Always];
    if let Some(&x) = w.words.get(i) {
        one.push(Cond::Word(0, x));
    }
    let ends = w.ends.get(i).copied().unwrap_or([UNSEEN; ENDS]);
    let mut end2 = None;
    for (len, e) in (1u8..).zip(ends) {
        if e != UNSEEN {
            one.push(Cond::Ends(0, len, e));
            if len == 2 {
                end2 = Some(Cond::Ends(0, len, e));
            }
        }
    }
    let (mut tag_of, mut word_of, mut feat_of) = ([None; 2], [None; 2], [None; 2]);
    for d in [-2i8, -1, 1, 2] {
        let side = usize::from(d > 0);
        match at(d) {
            Some(j) => {
                if let Some(&x) = w.words.get(j) {
                    one.push(Cond::Word(d, x));
                    if d.abs() == 1
                        && let Some(slot) = word_of.get_mut(side)
                    {
                        *slot = Some(Cond::Word(d, x));
                    }
                }
                if let Some(s) = sig(j) {
                    one.push(Cond::Tag(d, s.upos));
                    if d.abs() == 1
                        && let Some(slot) = tag_of.get_mut(side)
                    {
                        *slot = Some(Cond::Tag(d, s.upos));
                    }
                    for &k in &keys {
                        let v = s.value(k);
                        if v != ABSENT {
                            one.push(Cond::Feat(d, s.upos, k, v));
                            if d.abs() == 1
                                && k == key
                                && let Some(slot) = feat_of.get_mut(side)
                            {
                                *slot = Some(Cond::Feat(d, s.upos, k, v));
                            }
                        }
                    }
                }
            }
            None if d.abs() == 1 => one.push(Cond::Edge(d)),
            None => {}
        }
    }
    let mut left_words = Vec::new();
    for d in [-NEAR, NEAR] {
        for k in 1..=NEAR {
            let Some(j) = at(k * d.signum()) else {
                break;
            };
            if let Some(&x) = w.words.get(j) {
                one.push(Cond::NearWord(d, x));
                if d < 0 {
                    left_words.push(Cond::NearWord(d, x));
                }
            }
            if let Some(s) = sig(j) {
                for &k in &keys {
                    let v = s.value(k);
                    if v != ABSENT {
                        one.push(Cond::NearFeat(d, s.upos, k, v));
                    }
                }
            }
        }
    }
    let reads = w
        .reads
        .get(i)
        .is_some_and(|r| r.contains(&(key, to)))
        .then_some(Cond::Reads(key, to));
    out.extend(one.iter().map(|&c| (c, Cond::Always)));
    if let Some(r) = reads {
        out.push((r, Cond::Always));
    }
    let mut pair = |a: Option<Cond>, b: Option<Cond>| {
        if let (Some(a), Some(b)) = (a, b) {
            out.push((a, b));
        }
    };
    let [tag_l, tag_r] = tag_of;
    let [word_l, word_r] = word_of;
    let [feat_l, feat_r] = feat_of;
    pair(tag_l, tag_r);
    pair(feat_l, feat_r);
    pair(word_l, end2);
    pair(tag_l, end2);
    pair(tag_r, end2);
    for &l in &left_words {
        pair(Some(l), end2);
    }
    for c in [tag_l, tag_r, word_l, word_r, end2] {
        pair(reads, c);
    }
    out.sort_unstable();
    out.dedup();
}

/// A learned rule: by symbols, with the errors it fixed and made.
pub(crate) struct Learned {
    pub(crate) rule: Compiled,
    pub(crate) fixes: u32,
    pub(crate) breaks: u32,
}

impl Learned {
    pub(crate) fn readable(&self, sym: &Symbols) -> TagRule {
        readable(&self.rule, sym, self.fixes, self.breaks)
    }
}

/// A rule candidate while learning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Key {
    upos: Upos,
    key: u32,
    from: u32,
    to: u32,
    a: Cond,
    b: Cond,
}

impl Key {
    fn rule(&self) -> Compiled {
        let when = [self.a, self.b]
            .into_iter()
            .filter(|c| *c != Cond::Always)
            .collect();
        Compiled {
            upos: self.upos,
            key: self.key,
            from: self.from,
            to: self.to,
            when,
        }
    }
}

/// A map hashed by [`Fx`].
type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

/// Where each part of speech is (key [`UPOS`], [`ABSENT`]) and each of its
/// values: `(sentence, word)`s.
type Places = FastMap<(Upos, u32, u32), Vec<(usize, usize)>>;

/// A fast hash for rule candidates (their order never matters: they are
/// sorted before use).
#[derive(Default)]
struct Fx(u64);

impl Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(u64::from(b));
        }
    }
    fn write_u8(&mut self, x: u8) {
        self.write_u64(u64::from(x));
    }
    fn write_u32(&mut self, x: u32) {
        self.write_u64(u64::from(x));
    }
    fn write_i8(&mut self, x: i8) {
        self.write_u64(x as u64);
    }
    fn write_isize(&mut self, x: isize) {
        self.write_u64(x as u64);
    }
    fn write_usize(&mut self, x: usize) {
        self.write_u64(x as u64);
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

/// What candidate `k` fixes and breaks over the words it may change.
fn score(
    k: &Key,
    at: &Places,
    sents: &[Words],
    tags: &[Vec<u32>],
    gold: &[Vec<u32>],
    sigs: &[Sig],
) -> (i64, i64) {
    // A value to change: the words with it; adding one: every word of the
    // part of speech.
    let from = if k.key == UPOS || k.from == ABSENT {
        (k.upos, UPOS, ABSENT)
    } else {
        (k.upos, k.key, k.from)
    };
    let rule = k.rule();
    let (mut fixes, mut breaks) = (0i64, 0i64);
    for &(s, i) in at.get(&from).map_or(&[][..], Vec::as_slice) {
        let (Some(w), Some(t), Some(g)) = (sents.get(s), tags.get(s), gold.get(s)) else {
            continue;
        };
        let Some(m) = target(&rule, w, t, sigs, i) else {
            continue;
        };
        let (Some(gs), Some(now), Some(moved)) = (
            g.get(i).and_then(|&x| sigs.get(x as usize)),
            t.get(i).and_then(|&x| sigs.get(x as usize)),
            sigs.get(m as usize),
        ) else {
            continue;
        };
        let delta = dist(now, gs) - dist(moved, gs);
        if delta > 0 {
            fixes += delta;
        } else {
            breaks -= delta;
        }
    }
    (fixes, breaks)
}

/// Learn rules that turn `tags` (each sentence's words' starting tags) into
/// `gold`, greedily: each time, the rule fixing the most more errors than it
/// makes, run over `tags` before the next is found. `agree`: the key
/// neighbours are also compared on (case).
pub(crate) fn learn(
    sents: &[Words],
    gold: &[Vec<u32>],
    tags: &mut [Vec<u32>],
    sigs: &[Sig],
    agree: u32,
) -> Vec<Learned> {
    let mut out: Vec<Learned> = Vec::new();
    let mut conds = Vec::new();
    // What each candidate broke when last scored: most that fix many
    // errors break nearly as many, and keep doing so.
    let mut broke: FastMap<Key, i64> = FastMap::default();
    while out.len() < MAX_RULES {
        // What each candidate rule would fix, where words are wrong.
        let mut good: FastMap<Key, i64> = HashMap::default();
        // Where each part of speech is (key `UPOS`, `_`), and each of its values.
        let mut at: Places = HashMap::default();
        for (s, (w, (g, t))) in sents.iter().zip(gold.iter().zip(tags.iter())).enumerate() {
            for (i, (&gi, &ti)) in g.iter().zip(t).enumerate() {
                let (Some(gs), Some(ts)) = (sigs.get(gi as usize), sigs.get(ti as usize)) else {
                    continue;
                };
                at.entry((ts.upos, UPOS, ABSENT)).or_default().push((s, i));
                for &(k, v) in &ts.feats {
                    at.entry((ts.upos, k, v)).or_default().push((s, i));
                }
                if gi == ti {
                    continue;
                }
                let before = dist(ts, gs);
                let mut changes: Vec<(u32, u32, u32)> = Vec::new();
                if ts.upos != gs.upos {
                    changes.push((UPOS, ABSENT, gs.upos.index() as u32));
                } else {
                    let mut keys: Vec<u32> =
                        ts.feats.iter().chain(&gs.feats).map(|p| p.0).collect();
                    keys.sort_unstable();
                    keys.dedup();
                    for k in keys {
                        let (from, to) = (ts.value(k), gs.value(k));
                        if from != to {
                            changes.push((k, from, to));
                        }
                    }
                }
                for (key, from, to) in changes {
                    let bare = Compiled {
                        upos: ts.upos,
                        key,
                        from,
                        to,
                        when: Vec::new(),
                    };
                    let Some(moved) =
                        target(&bare, w, t, sigs, i).and_then(|m| sigs.get(m as usize))
                    else {
                        continue;
                    };
                    let gain = before - dist(moved, gs);
                    if gain <= 0 {
                        continue;
                    }
                    conds.clear();
                    conditions(w, t, sigs, i, key, to, agree, &mut conds);
                    for &(a, b) in &conds {
                        let k = Key {
                            upos: ts.upos,
                            key,
                            from,
                            to,
                            a,
                            b,
                        };
                        *good.entry(k).or_default() += gain;
                    }
                }
            }
        }
        // Ranked by what each fixes less what it last broke (an estimate).
        let mut ranked: Vec<(Key, i64, i64)> = good
            .into_iter()
            .filter(|p| p.1 >= MIN_GAIN)
            .map(|(k, g)| (k, g, g - broke.get(&k).copied().unwrap_or(0)))
            .collect();
        ranked.sort_unstable_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));

        // The best by what it fixes less what it makes, everywhere it holds,
        // of the first [`SCORED`] scored (more if none is worth keeping); a
        // candidate fixing no more than the best so far is not scored.
        // Candidates are scored a chunk at a time on several threads.
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
        let mut best: Option<(Compiled, i64, i64)> = None;
        let mut scored = 0usize;
        let mut pending: Vec<(Key, i64, i64)> = Vec::with_capacity(SCORED);
        let mut rest = ranked.into_iter();
        loop {
            let net = best.as_ref().map_or(i64::MIN, |b| b.1 - b.2);
            if scored >= SCORED && net >= MIN_GAIN {
                break;
            }
            pending.clear();
            pending.extend(rest.by_ref().filter(|c| c.1 > net).take(SCORED));
            if pending.is_empty() {
                break;
            }
            let chunk = pending.as_slice();
            let per = chunk.len().div_ceil(threads).max(1);
            let scores: Vec<(i64, i64)> = std::thread::scope(|scope| {
                let jobs: Vec<_> = chunk
                    .chunks(per)
                    .map(|part| {
                        let at = &at;
                        let tags: &[Vec<u32>] = tags;
                        scope.spawn(move || {
                            part.iter()
                                .map(|(k, _, _)| score(k, at, sents, tags, gold, sigs))
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                jobs.into_iter()
                    .flat_map(|j| j.join().unwrap_or_default())
                    .collect()
            });
            scored += chunk.len();
            for ((k, _, _), (fixes, breaks)) in chunk.iter().zip(scores) {
                broke.insert(*k, breaks);
                if best.as_ref().is_none_or(|b| fixes - breaks > b.1 - b.2) {
                    best = Some((k.rule(), fixes, breaks));
                }
            }
        }
        let Some((rule, fixes, breaks)) = best.filter(|b| b.1 - b.2 >= MIN_GAIN) else {
            break;
        };
        for (w, t) in sents.iter().zip(tags.iter_mut()) {
            run(std::slice::from_ref(&rule), w, t, sigs);
        }
        out.push(Learned {
            rule,
            fixes: u32::try_from(fixes).unwrap_or(u32::MAX),
            breaks: u32::try_from(breaks).unwrap_or(u32::MAX),
        });
    }
    out
}
