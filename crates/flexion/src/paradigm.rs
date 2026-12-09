//! Paradigms: how a group of words inflects, one pattern per cell; and
//! relations, cells whose form comes from another cell's.

use crate::choice::Choice;
use crate::orthography::Orthography;
use crate::pattern::{self, Stems};
use std::borrow::Cow;

/// One way of inflecting: the lemma's pattern, and a pattern per cell (see
/// [`crate::pattern`]). Named after its commonest word. A paradigm can be
/// *like* another (its parent): the cells its own table leaves empty are the
/// parent's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Paradigm<'a> {
    /// The commonest word that inflects this way (`книга`).
    pub name: Cow<'a, str>,
    /// How many of the dictionary's words inflect this way.
    pub words: u32,
    /// The lemma's pattern: which words can inflect this way at all
    /// (`~а` takes words in `-а`).
    pub lemma: Cow<'a, str>,
    /// The paradigm (its place among its part of speech's) this one is like.
    pub parent: Option<u16>,
    /// The values of its part of speech's inherent features its words have,
    /// as `(feature, value)` by their places: Sanskrit `साधन` is neuter.
    pub inherent: Cow<'a, [(u8, u8)]>,
    /// What it has in each cell, in the part of speech's cell order, a tab
    /// after each: a pattern (`~а`, alternatives after `|`), [`DERIVED`],
    /// or nothing, for its stem slot's (where [`Paradigm::stems`] states
    /// it), else the parent's (derived, in a paradigm like no other).
    pub table: Cow<'a, str>,
    /// Per stem slot of its part of speech (see [`crate::Slot`]), a tab
    /// after each: nothing, or the slot's stem as a pattern over the word's
    /// stem pieces and the ending table that builds the slot's cells on it
    /// (`~σ- like λυω`: the aorist of `λύω`'s stem `λυ` is `λυσ`, built as
    /// `λυω`'s table builds it). A cell its own table leaves empty is its
    /// slot's, where it states one.
    pub stems: Cow<'a, str>,
    /// The cell of its parent each of its cells reads where that is another
    /// (a deponent's active cells read as its parent's passive ones), by the
    /// cells' order; `None`: each the same cell.
    pub reads: Option<Cow<'a, [u16]>>,
    /// What it adds after each of its parent's patterns (Russian reflexives:
    /// `~я`, `~ь` after a vowel, the stem's last piece their `с`).
    pub affix: Option<Affix<'a>>,
}

/// What a paradigm adds after each of its parent's patterns: `pattern`, or
/// `other` where the parent's pattern ends in one of `letters`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Affix<'a> {
    pub pattern: Cow<'a, str>,
    pub other: Cow<'a, str>,
    pub letters: Cow<'a, str>,
}

impl Affix<'_> {
    /// `pattern` (its alternatives each) with the affix added.
    pub fn after(&self, pattern: &str) -> String {
        pattern
            .split('|')
            .map(|p| {
                let other = p
                    .chars()
                    .next_back()
                    .is_some_and(|c| self.letters.contains(c));
                format!("{p}{}", if other { &self.other } else { &self.pattern })
            })
            .collect::<Vec<_>>()
            .join("|")
    }
}

/// `pattern`, with the affixes met on the way up to it (innermost first)
/// added.
fn affixed<'s>(pattern: Cow<'s, str>, affixes: &[&Affix<'_>]) -> Cow<'s, str> {
    affixes.iter().fold(pattern, |p, a| Cow::Owned(a.after(&p)))
}

/// A part of speech's stem slots and ending tables, which paradigms state
/// slots with (see [`Paradigm::stems`]).
#[derive(Debug, Clone, Copy, Default)]
pub struct Space<'s, 'a> {
    pub slots: &'s [crate::Slot<'a>],
    pub tables: &'s [crate::EndingTable<'a>],
}

impl<'s, 'a> Space<'s, 'a> {
    /// The slot `cell` is in: its index, the slot, and `cell`'s place in it.
    pub(crate) fn slot_of(&self, cell: usize) -> Option<(usize, &'s crate::Slot<'a>, usize)> {
        self.slots
            .iter()
            .enumerate()
            .find_map(|(s, slot)| Some((s, slot, slot.position(cell)?)))
    }

    /// Ending table `name` for stem slot `slot`.
    pub(crate) fn table(&self, slot: usize, name: &str) -> Option<&'s crate::EndingTable<'a>> {
        self.tables
            .iter()
            .find(|t| usize::from(t.slot) == slot && t.name == name)
    }
}

/// What a paradigm's table writes for a cell whose form comes from another
/// cell's (see [`Relation`]).
pub const DERIVED: &str = "=";

/// What a paradigm has in a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form<'t> {
    /// A pattern (see [`crate::pattern`]): `~а`; alternatives after `|`.
    Pattern(&'t str),
    /// Another cell's form, changed as the cell's [`Relation`] says: the
    /// accusative of `стол` is its nominative, of `кот` its genitive.
    Derived,
}

/// A cell whose form comes from another cell's form of the word: from which
/// cell (by the value of a feature of the word, when that decides), and how
/// the end of that form changes (Latin `amāvī` → `amāvistī`). Used where a
/// paradigm derives the cell, and where the word's form of that cell is
/// listed (a principal part) but this one isn't.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Relation<'a> {
    pub cell: u16,
    /// The cell it comes from: one, or one per value of the feature (the
    /// Russian accusative is the genitive of an animate noun, the
    /// nominative of an inanimate one).
    pub from: Cow<'a, [u16]>,
    /// The changes of that form, as patterns `(old, new)` around the letters
    /// they keep (`~`): `("~ī", "~istī")`; the augment, `("~", "ἐ~")`.
    pub changes: Cow<'a, [(Cow<'a, str>, Cow<'a, str>)]>,
    /// Which change, read off that form's ending (its letters), of those
    /// fitting it with the longest beginning; `None`: the form itself.
    pub change: Option<Choice<'a, u16>>,
    /// It tells the form of a word whose form of the cell it comes from is
    /// listed (a principal part), rather than the word's paradigm.
    pub listed: bool,
    /// Few or no words have the cell: the change is the one cell `.0`'s form
    /// makes into cell `.1`'s, the two differing as `from` and `cell` do (a
    /// future subjunctive is the future made as the present subjunctive is
    /// made from the present indicative). Without changes of its own, it
    /// makes those of the relation telling `.1` from `.0`; with `.0` and
    /// `.1` the same, none.
    pub analogy: Option<(u16, u16)>,
}

impl Relation<'_> {
    /// The one cell it comes from, if it doesn't depend on a feature.
    pub fn source(&self) -> Option<usize> {
        match self.from.as_ref() {
            &[from] => Some(usize::from(from)),
            _ => None,
        }
    }

    /// The likeliest form `form` gives, and where its change starts.
    pub fn told(
        &self,
        form: &str,
        smoothing: f32,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Option<(String, usize)> {
        self.apply_inner(None, form, smoothing, laws)
            .into_iter()
            .next()
            .map(|(f, at, _)| (f, at))
    }

    /// Like [`Self::told`], ignoring precomposed non-stress dropped marks on
    /// `orthography`.
    pub(crate) fn told_with(
        &self,
        orthography: &Orthography<'_>,
        form: &str,
        smoothing: f32,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Option<(String, usize)> {
        let o = (!orthography.dropped.is_empty()).then_some(orthography);
        self.apply_inner(o, form, smoothing, laws)
            .into_iter()
            .next()
            .map(|(f, at, _)| (f, at))
    }

    /// Bind `form` against a change's `old` pattern. When `laws` are given,
    /// an uppercase class letter in `old` (e.g. `~mEk`) matches a non-uppercase
    /// letter in `form`, and rendering `old` back through `laws` must reproduce
    /// `form` verbatim — preventing non-member letters or literal uppercase
    /// prefixes from falsely matching.
    pub fn bind_old<'w>(
        old: &str,
        form: &'w str,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Option<Stems<'w>> {
        Self::bind_old_inner(None, old, form, laws)
    }

    fn bind_old_inner<'w>(
        orthography: Option<&Orthography<'_>>,
        old: &str,
        form: &'w str,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Option<Stems<'w>> {
        let norm = |c: char| {
            orthography
                .and_then(|o| o.strip_dropped_char(c))
                .unwrap_or(c)
        };
        let class = |a: char, b: char| {
            norm(a) == norm(b) || (laws.is_some() && b.is_uppercase() && !a.is_uppercase())
        };
        let stems = match orthography {
            Some(o) => o.bind_pattern(old, form, class)?,
            None => pattern::bind_by(old, form, class)?,
        };
        if let Some(laws) = laws
            && old.chars().any(char::is_uppercase)
        {
            let rendered = pattern::unmarked(&laws.apply(&pattern::fill_marked(old, &stems))).0;
            if rendered != form
                && !orthography.is_some_and(|o| o.strip_precomposed_dropped(&rendered) == form)
            {
                return None;
            }
        }
        Some(stems)
    }

    /// Which changes in `olds` (by index, up to `u16::MAX + 1`) are eligible
    /// for `form` under rule-based selection: those matching `form` via
    /// [`Relation::bind_old`] with the longest prefix before `~`, and among
    /// 2-piece stem-internal patterns sharing outer `(head, tail)`, those
    /// matching the rightmost (closest to the ending) stem letter.
    pub fn fits<'s>(
        olds: impl IntoIterator<Item = &'s str>,
        form: &str,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Vec<bool> {
        Self::fit_changes(None, olds, form, laws).1
    }

    fn fit_changes<'s, 'w>(
        orthography: Option<&Orthography<'_>>,
        olds: impl IntoIterator<Item = &'s str>,
        form: &'w str,
        laws: Option<&sound_law::Program<'_>>,
    ) -> (Vec<Option<Stems<'w>>>, Vec<bool>) {
        type Meta = (usize, Option<(String, String, usize)>);
        let mut stems_by: Vec<Option<Stems<'w>>> = Vec::new();
        let mut meta: Vec<Option<Meta>> = Vec::new();
        let mut longest: Option<usize> = None;
        let norm_lit = |s: &str| match orthography {
            Some(o) => o.strip_precomposed_dropped(s),
            None => s.to_string(),
        };
        for old in olds.into_iter().take(usize::from(u16::MAX) + 1) {
            let Some(stems) = Self::bind_old_inner(orthography, old, form, laws) else {
                stems_by.push(None);
                meta.push(None);
                continue;
            };
            let clean = old.strip_suffix(pattern::ALTERNATES).unwrap_or(old);
            let head = clean.split('~').next().unwrap_or("");
            let pref = norm_lit(head).chars().count();
            longest = Some(longest.map_or(pref, |l| l.max(pref)));
            let two = Paradigm::two_piece_span(old, &stems)
                .map(|(h, t, span)| (norm_lit(h), norm_lit(t), span));
            stems_by.push(Some(stems));
            meta.push(Some((pref, two)));
        }
        let mut min_span: std::collections::BTreeMap<(&str, &str), usize> =
            std::collections::BTreeMap::new();
        for (pref, two) in meta.iter().flatten() {
            if Some(*pref) == longest
                && let Some((head, tail, span)) = two
            {
                min_span
                    .entry((head.as_str(), tail.as_str()))
                    .and_modify(|m| *m = (*m).min(*span))
                    .or_insert(*span);
            }
        }
        let eligible: Vec<bool> = meta
            .iter()
            .map(|entry| {
                let Some((pref, two)) = entry else {
                    return false;
                };
                if Some(*pref) != longest {
                    return false;
                }
                two.as_ref().is_none_or(|(head, tail, span)| {
                    min_span.get(&(head.as_str(), tail.as_str())) == Some(span)
                })
            })
            .collect();
        (stems_by, eligible)
    }

    /// The forms `form` gives (its letters), likeliest first (the order of
    /// [`Choice::read`], breaking probability ties by change index), each with
    /// where its change starts and how likely it is: the change's new ending
    /// put where the old one was; one that writes a class letter (a capital,
    /// `~Im`), or a literal meeting the form's front (`अ‹~म्`, see
    /// [`pattern::FRONT`]), is run through `laws`, as a paradigm's form is.
    pub fn apply(
        &self,
        form: &str,
        smoothing: f32,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Vec<(String, usize, f32)> {
        self.apply_inner(None, form, smoothing, laws)
    }

    /// Like [`Self::apply`], ignoring precomposed non-stress dropped marks on
    /// `orthography`.
    pub(crate) fn apply_with(
        &self,
        orthography: &Orthography<'_>,
        form: &str,
        smoothing: f32,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Vec<(String, usize, f32)> {
        let o = (!orthography.dropped.is_empty()).then_some(orthography);
        self.apply_inner(o, form, smoothing, laws)
    }

    fn apply_inner(
        &self,
        orthography: Option<&Orthography<'_>>,
        form: &str,
        smoothing: f32,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Vec<(String, usize, f32)> {
        let norm_form = orthography.map(|o| o.strip_precomposed_dropped(form));
        let form = norm_form.as_deref().unwrap_or(form);
        let (stems_by, eligible) = Self::fit_changes(
            orthography,
            self.changes.iter().map(|(old, _)| old.as_ref()),
            form,
            laws,
        );
        // Attested whole-word exceptions only require structural binding so a
        // leftward 2-piece shift is not vetoed by a closer rightward pattern.
        let mut listed: Vec<u16> = Vec::new();
        if let Some(c) = self.change.as_ref() {
            listed.extend(c.listed(form));
            if let Some(o) = orthography {
                for &(ref w, l) in c.exceptions.iter() {
                    if w.as_ref() != form
                        && o.strip_precomposed_dropped(w) == form
                        && !listed.contains(&l)
                    {
                        listed.push(l);
                    }
                }
            }
        }
        let listed_fit: Vec<u16> = listed
            .into_iter()
            .filter(|&c| stems_by.get(usize::from(c)).is_some_and(Option::is_some))
            .collect();
        let chosen: Vec<(u16, f32)> = if !listed_fit.is_empty() {
            #[allow(clippy::cast_precision_loss)]
            let p = 1.0 / listed_fit.len() as f32;
            listed_fit.into_iter().map(|c| (c, p)).collect()
        } else {
            self.change
                .iter()
                .flat_map(|c| {
                    c.read(form, smoothing, |idx| {
                        eligible.get(usize::from(idx)).copied().unwrap_or(false)
                    })
                })
                .map(|r| (r.value, r.probability))
                .collect()
        };
        let out: Vec<(String, usize, f32)> = chosen
            .into_iter()
            .filter_map(|(value, probability)| {
                let (_, new) = self.changes.get(usize::from(value))?;
                let stems = stems_by.get(usize::from(value))?.as_ref()?;
                let lawful = |c: char| c.is_uppercase() || c == pattern::FRONT;
                let (told, at) = match laws.filter(|_| new.chars().any(lawful)) {
                    None => (pattern::fill(new, stems), pattern::ending_start(new, stems)),
                    Some(laws) => pattern::unmarked(&laws.apply(&pattern::fill_marked(new, stems))),
                };
                Some((told, at, probability))
            })
            .collect();
        // No change, or none fits its ending: the form itself (as a guess).
        if out.is_empty() {
            return vec![(form.to_string(), form.len(), 1.0)];
        }
        out
    }

    /// The forms of the cell it comes from that it makes `form` of: a
    /// change's old ending put back where its new one is, where the rules
    /// would make that form `form` again (Latin `audiistī` from `audiī`
    /// through `-ī → -istī` is not one: an `-iī` perfect makes `audīstī`).
    pub fn sources(
        &self,
        form: &str,
        smoothing: f32,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Vec<String> {
        self.sources_inner(None, form, smoothing, laws)
    }

    /// Like [`Self::sources`], ignoring precomposed non-stress dropped marks
    /// declared on `orthography` (such as Latin breves in `~uēsce → ~ŭī`).
    pub(crate) fn sources_with(
        &self,
        orthography: &Orthography<'_>,
        form: &str,
        smoothing: f32,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Vec<String> {
        let o = (!orthography.dropped.is_empty()).then_some(orthography);
        self.sources_inner(o, form, smoothing, laws)
    }

    fn sources_inner(
        &self,
        orthography: Option<&Orthography<'_>>,
        form: &str,
        smoothing: f32,
        laws: Option<&sound_law::Program<'_>>,
    ) -> Vec<String> {
        if self.changes.is_empty() {
            return vec![form.to_string()];
        }
        let norm_form = orthography.map(|o| o.strip_precomposed_dropped(form));
        let form = norm_form.as_deref().unwrap_or(form);
        let mut out: Vec<String> = Vec::new();
        let norm = |c: char| {
            orthography
                .and_then(|o| o.strip_dropped_char(c))
                .unwrap_or(c)
        };
        let class = |a: char, b: char| {
            norm(a) == norm(b) || (laws.is_some() && b.is_uppercase() && !a.is_uppercase())
        };
        let lawful = |c: char| c.is_uppercase() || c == pattern::FRONT;
        for (old, new) in self.changes.iter() {
            let new = new.replace(pattern::FRONT, "");
            let Some(pieces) = (match orthography {
                Some(o) => o.bind_pattern(&new, form, class),
                None => pattern::bind_by(&new, form, class),
            }) else {
                continue;
            };
            let source = match laws.filter(|_| old.chars().any(lawful)) {
                None => pattern::fill(old, &pieces),
                Some(laws) => pattern::unmarked(&laws.apply(&pattern::fill_marked(old, &pieces))).0,
            };
            let again = self
                .apply_inner(orthography, &source, smoothing, laws)
                .into_iter()
                .next()
                .map(|(f, at, _)| (f, at));
            let matches = again.is_some_and(|(again, _)| {
                again == form
                    || orthography.is_some_and(|o| {
                        o.strip_precomposed_dropped(&again) == o.strip_precomposed_dropped(form)
                    })
            });
            if matches && !out.contains(&source) {
                out.push(source);
            }
        }
        out
    }
}

impl<'a> Paradigm<'a> {
    /// The stem pieces of a lemma (its letters) that can inflect this way,
    /// matching letters as `orthography` looks them up.
    pub fn stems<'w>(&self, orthography: &Orthography<'_>, lemma: &'w str) -> Option<Stems<'w>> {
        let o = orthography;
        o.bind_pattern(&self.lemma, lemma, |a, b| a == b || o.fold(a) == o.fold(b))
    }

    /// Outer `(head, tail)` of a 2-piece stem-internal pattern
    /// (`head~mid~tail`, ignoring a trailing [`pattern::ALTERNATES`]),
    /// where `mid` is non-empty and contains no whitespace.
    pub(crate) fn two_piece_outer(pat: &str) -> Option<(&str, &str)> {
        let clean = pat.strip_suffix(pattern::ALTERNATES).unwrap_or(pat);
        let mut parts = clean.split('~');
        let (Some(head), Some(mid), Some(tail), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return None;
        };
        (!mid.is_empty() && !mid.chars().any(char::is_whitespace)).then_some((head, tail))
    }

    /// Outer `(head, tail)` and distance from the changed stem letter to the
    /// ending (`stems[1]` char length) for a 2-piece stem-internal pattern
    /// (`head~mid~tail`).
    pub(crate) fn two_piece_span<'s>(
        pat: &'s str,
        stems: &[&str],
    ) -> Option<(&'s str, &'s str, usize)> {
        let [_, right] = stems else {
            return None;
        };
        let (head, tail) = Self::two_piece_outer(pat)?;
        Some((head, tail, right.chars().count()))
    }

    /// Outer `(head, tail)` when this paradigm's lemma is a 2-piece
    /// stem-internal pattern (`head~mid~tail`) with a non-empty `tail` (e.g.
    /// `~a~ar` vs `~e~ar`). Empty-tail 2-piece patterns (`~a~` vs `~e~`) return
    /// `None` so unrelated patterns do not compete with each other.
    #[doc(hidden)]
    pub fn two_piece_tail_group(&self) -> Option<(&str, &str)> {
        Self::two_piece_outer(self.lemma.as_ref()).filter(|&(_, tail)| !tail.is_empty())
    }

    /// Distance from the changed stem letter to the ending (`stems[1]` char
    /// length) when `self.lemma` is a non-empty-tail 2-piece pattern and
    /// `stems` is its 2-piece binding.
    #[doc(hidden)]
    pub fn two_piece_tail_span(&self, stems: &[&str]) -> Option<usize> {
        Self::two_piece_span(self.lemma.as_ref(), stems)
            .filter(|&(_, tail, _)| !tail.is_empty())
            .map(|(_, _, span)| span)
    }

    /// Whether words with these inherent feature values (`(feature, value)`)
    /// can inflect this way.
    pub fn has(&self, values: &[(u8, u8)]) -> bool {
        values
            .iter()
            .all(|(f, v)| self.inherent.iter().all(|(g, w)| g != f || w == v))
    }

    /// What its own table has in `cell`; `None` where it is the parent's
    /// (at a paradigm like no other, derived).
    pub fn own(&self, cell: usize) -> Option<Form<'_>> {
        form(self.table.split('\t').nth(cell)?)
    }

    /// What it states of `cell` through the cell's stem slot (see
    /// [`Paradigm::stems`]), if it states the slot.
    pub fn stated(&self, space: Space<'_, '_>, cell: usize) -> Option<String> {
        let (s, _, position) = space.slot_of(cell)?;
        let entry = self.stems.split('\t').nth(s).filter(|e| !e.is_empty())?;
        let (stem, name) = crate::stems::listed_stem(entry)?;
        let table = space.table(s, name)?;
        Some(crate::stems::compose(stem, table.pattern(position)?))
    }

    /// The cell's pattern (all its alternatives) as its own table and its
    /// parents' write it (`family`: its part of speech's paradigms), without
    /// what they state through stem slots (see [`Paradigm::pattern_in`]);
    /// `None` for a derived cell (and one no paradigm up the line writes).
    pub fn pattern<'s>(&'s self, family: &'s [Paradigm<'a>], cell: usize) -> Option<Cow<'s, str>> {
        up(self, family, cell, |_, p, cell| {
            p.own(cell).map(|f| f.pattern().map(Cow::Borrowed))
        })
    }

    /// The cell of its parent its `cell` reads (see [`Paradigm::reads`]).
    pub fn read(&self, cell: usize) -> usize {
        self.reads
            .as_ref()
            .and_then(|r| r.get(cell))
            .map_or(cell, |&c| usize::from(c))
    }

    /// The cell's pattern (all its alternatives): its own table's, else its
    /// stem slot's (in `space`), else its parent's (`family`: its part of
    /// speech's paradigms), and so on up the line; `None` for a derived cell
    /// (and one no paradigm up the line writes).
    pub fn pattern_in<'s>(
        &'s self,
        family: &'s [Paradigm<'a>],
        space: Space<'_, '_>,
        cell: usize,
    ) -> Option<Cow<'s, str>> {
        up(self, family, cell, |_, p, cell| match p.own(cell) {
            Some(f) => Some(f.pattern().map(Cow::Borrowed)),
            None => p.stated(space, cell).map(|s| Some(Cow::Owned(s))),
        })
    }

    /// The forms of `cell` for these stems, the usual one first, each with
    /// where its ending starts: the patterns filled, then `laws` applied at
    /// the stem's edge (see [`pattern::BOUNDARY`]) and to copied letters
    /// (see [`pattern::COPIED`]). None for a derived cell.
    pub fn built(
        &self,
        family: &[Paradigm<'a>],
        laws: Option<&sound_law::Program<'_>>,
        cell: usize,
        stems: &[&str],
    ) -> Vec<(String, usize)> {
        self.built_in(family, Space::default(), laws, cell, stems)
    }

    /// [`Paradigm::built`], with what paradigms state through the stem slots
    /// of `space` (see [`Paradigm::pattern_in`]).
    pub fn built_in(
        &self,
        family: &[Paradigm<'a>],
        space: Space<'_, '_>,
        laws: Option<&sound_law::Program<'_>>,
        cell: usize,
        stems: &[&str],
    ) -> Vec<(String, usize)> {
        self.pattern_in(family, space, cell)
            .map_or_else(Vec::new, |p| filled(&p, laws, stems))
    }
}

impl<'t> Form<'t> {
    /// Its pattern; `None` for a derived cell.
    fn pattern(self) -> Option<&'t str> {
        match self {
            Form::Pattern(pattern) => Some(pattern),
            Form::Derived => None,
        }
    }
}

/// What a paradigm's table writes in a cell: nothing (the parent's), a
/// pattern, or [`DERIVED`].
fn form(entry: &str) -> Option<Form<'_>> {
    match entry {
        "" => None,
        DERIVED => Some(Form::Derived),
        pattern => Some(Form::Pattern(pattern)),
    }
}

/// The forms `pattern` (alternatives after `|`) builds on `stems`, the usual
/// first, each with where its ending starts, through `laws` (see
/// [`pattern::fill_marked`]).
pub(crate) fn filled(
    pattern: &str,
    laws: Option<&sound_law::Program<'_>>,
    stems: &[&str],
) -> Vec<(String, usize)> {
    pattern::variants(pattern)
        .map(|v| match laws {
            None => (pattern::fill(v, stems), pattern::ending_start(v, stems)),
            Some(laws) => pattern::unmarked(&laws.apply(&pattern::fill_marked(v, stems))),
        })
        .collect()
}

/// The pattern of `cell` up `paradigm`'s line: `has` says what the
/// paradigm `level` steps up (the cell it reads there) has: a pattern,
/// `Some(None)` where it derives the cell, `None` where it is its parent's.
/// The affixes met on the way are added.
fn up<'s, 'a>(
    paradigm: &'s Paradigm<'a>,
    family: &'s [Paradigm<'a>],
    cell: usize,
    mut has: impl FnMut(usize, &'s Paradigm<'a>, usize) -> Option<Option<Cow<'s, str>>>,
) -> Option<Cow<'s, str>> {
    let (mut p, mut cell) = (paradigm, cell);
    let mut affixes: Vec<&Affix<'_>> = Vec::new();
    // Parents come before their children, so this ends.
    for level in 0..=family.len() {
        if let Some(found) = has(level, p, cell) {
            return found.map(|pattern| affixed(pattern, &affixes));
        }
        cell = p.read(cell);
        affixes.splice(0..0, p.affix.as_ref());
        p = family.get(usize::from(p.parent?))?;
    }
    None
}

/// A paradigm's line (it, the one it is like, and so on up), each table
/// and stated stem slot read once, the first time a cell needs it: what
/// [`Paradigm::pattern_in`] tells, for a word's many cells. The first
/// [`FEW`] cells asked are read where they are: a caller asking one cell
/// doesn't pay for reading every table whole.
pub(crate) struct Tables<'s, 'a> {
    paradigm: &'s Paradigm<'a>,
    family: &'s [Paradigm<'a>],
    space: Space<'s, 'a>,
    /// How many cells were asked.
    asked: usize,
    /// Up the line, each paradigm read.
    levels: Vec<Level<'s>>,
    /// Per cell, its stem slot and its place among the slot's cells.
    slots: Option<Vec<Option<(usize, usize)>>>,
}

/// The cells [`Tables`] reads where they are before reading its tables whole.
const FEW: usize = 4;

/// One paradigm of a line, read: its own table's cells, and per stem slot
/// it states, the stem and its ending table's patterns.
struct Level<'s> {
    own: Vec<&'s str>,
    stated: Vec<Option<(&'s str, Vec<&'s str>)>>,
}

impl<'s> Level<'s> {
    fn new(p: &'s Paradigm<'_>, space: Space<'s, '_>) -> Level<'s> {
        let mut stated: Vec<Option<(&str, Vec<&str>)>> = p
            .stems
            .split('\t')
            .enumerate()
            .map(|(s, entry)| {
                let (stem, name) = crate::stems::listed_stem(entry)?;
                let table = space.table(s, name)?;
                Some((stem, table.table.split('\t').collect()))
            })
            .collect();
        if stated.iter().all(Option::is_none) {
            stated.clear();
        }
        Level {
            own: p.table.split('\t').collect(),
            stated,
        }
    }
}

impl<'s, 'a> Tables<'s, 'a> {
    /// `paradigm`'s line in `family`, with the stem slots of `space`.
    pub fn new(
        paradigm: &'s Paradigm<'a>,
        family: &'s [Paradigm<'a>],
        space: Space<'s, 'a>,
    ) -> Tables<'s, 'a> {
        Tables {
            paradigm,
            family,
            space,
            asked: 0,
            levels: Vec::new(),
            slots: None,
        }
    }

    /// The stem slot `cell` is in, and its place among the slot's cells.
    pub fn slot(&mut self, cell: usize) -> Option<(usize, usize)> {
        slot(&mut self.slots, self.space, cell)
    }

    /// [`Paradigm::pattern_in`] of `cell`.
    pub(crate) fn pattern(&mut self, cell: usize) -> Option<Cow<'s, str>> {
        if self.asked < FEW {
            self.asked += 1;
            return self.paradigm.pattern_in(self.family, self.space, cell);
        }
        let Tables {
            paradigm,
            family,
            space,
            levels,
            slots,
            ..
        } = self;
        up(paradigm, family, cell, |level, p, cell| {
            if levels.len() == level {
                levels.push(Level::new(p, *space));
            }
            let read = levels.get(level)?;
            if let Some(f) = read.own.get(cell).copied().and_then(form) {
                return Some(f.pattern().map(Cow::Borrowed));
            }
            if read.stated.is_empty() {
                return None;
            }
            let (s, position) = slot(slots, *space, cell)?;
            let (stem, table) = read.stated.get(s)?.as_ref()?;
            let pattern = table.get(position).filter(|p| !p.is_empty())?;
            Some(Some(Cow::Owned(crate::stems::compose(stem, pattern))))
        })
    }

    /// [`Paradigm::built_in`] of `cell`.
    pub fn built(
        &mut self,
        laws: Option<&sound_law::Program<'_>>,
        cell: usize,
        stems: &[&str],
    ) -> Vec<(String, usize)> {
        self.pattern(cell)
            .map_or_else(Vec::new, |p| filled(&p, laws, stems))
    }
}

/// The stem slot `cell` is in (the first, as [`Paradigm::stated`] finds
/// it), and its place among the slot's cells: `slots`, every cell's, read
/// from `space` the first time.
fn slot(
    slots: &mut Option<Vec<Option<(usize, usize)>>>,
    space: Space<'_, '_>,
    cell: usize,
) -> Option<(usize, usize)> {
    let slots = slots.get_or_insert_with(|| {
        let mut out: Vec<Option<(usize, usize)>> = Vec::new();
        for (s, slot) in space.slots.iter().enumerate() {
            for (position, &c) in slot.cells.iter().enumerate() {
                let c = usize::from(c);
                if out.len() <= c {
                    out.resize(c + 1, None);
                }
                if let Some(at @ None) = out.get_mut(c) {
                    *at = Some((s, position));
                }
            }
        }
        out
    });
    slots.get(cell).copied().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::{Rule, Side};

    #[test]
    fn a_source_is_a_form_the_relation_makes_the_given_one_of() {
        // The Latin perfect's second person from its first: `-ī → -istī`,
        // but `-iī → -īstī` after `i`.
        let relation = Relation {
            cell: 1,
            from: Cow::Borrowed(&[0]),
            changes: Cow::Owned(vec![
                (Cow::Borrowed("~ī"), Cow::Borrowed("~istī")),
                (Cow::Borrowed("~iī"), Cow::Borrowed("~īstī")),
            ]),
            change: Some(Choice {
                side: Side::End,
                rules: Cow::Owned(vec![
                    Rule {
                        ending: "".into(),
                        counts: Cow::Owned(vec![(0, 100)]),
                        regular: true,
                    },
                    Rule {
                        ending: "iī".into(),
                        counts: Cow::Owned(vec![(1, 30)]),
                        regular: true,
                    },
                ]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            }),
            listed: true,
            analogy: None,
        };
        let sources = |form| relation.sources(form, 2.0, None);
        assert_eq!(sources("amāvistī"), ["amāvī"]);
        assert_eq!(sources("audīstī"), ["audiī"]);
        // `audiī` fits `-ī → -istī`, but makes `audīstī`.
        assert!(sources("audiistī").is_empty());

        // With sound laws, an uppercase class letter in `new` matches the
        // harmonized surface letter when inverting.
        let harmonized = Relation {
            cell: 1,
            from: Cow::Borrowed(&[0]),
            changes: Cow::Owned(vec![(Cow::Borrowed("~"), Cow::Borrowed("~A"))]),
            change: Some(Choice {
                side: Side::End,
                rules: Cow::Owned(vec![Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            }),
            listed: true,
            analogy: None,
        };
        let laws = sound_law::sound_laws! {
            classes { V = ["a", "e"]; }
            agreements { H = [("A", "a") => "a", ("A", "e") => "e", ("A", "") => "a"]; }
            rules { harm[iterative]: "{x:[A]}" => "{x|H[v]}" / "{v:V?}{g:!V*}" _ ""; }
        }
        .compile()
        .ok();
        assert_eq!(harmonized.sources("kele", 2.0, laws.as_ref()), ["kel"]);

        // Harmonized `old` pattern (`~mAk` -> `~A`) applies and inverts
        // cleanly across both front and back stems, while rejecting non-member
        // letters (`gelmxk`, `pamuk`) that do not round-trip through `laws`.
        let harm_old = Relation {
            cell: 1,
            from: Cow::Borrowed(&[0]),
            changes: Cow::Owned(vec![(Cow::Borrowed("~mAk"), Cow::Borrowed("~A"))]),
            change: Some(Choice {
                side: Side::End,
                rules: Cow::Owned(vec![Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            }),
            listed: true,
            analogy: None,
        };
        assert_eq!(
            harm_old.told("gelmek", 2.0, laws.as_ref()).map(|t| t.0),
            Some("gele".to_string())
        );
        assert_eq!(harm_old.sources("gele", 2.0, laws.as_ref()), ["gelmek"]);
        assert_eq!(
            harm_old.told("kalmak", 2.0, laws.as_ref()).map(|t| t.0),
            Some("kala".to_string())
        );
        assert_eq!(harm_old.sources("kala", 2.0, laws.as_ref()), ["kalmak"]);
        assert_eq!(
            harm_old.told("gelmxk", 2.0, laws.as_ref()).map(|t| t.0),
            Some("gelmxk".to_string())
        );
        assert_eq!(
            harm_old.told("pamuk", 2.0, laws.as_ref()).map(|t| t.0),
            Some("pamuk".to_string())
        );

        // Literal uppercase prefix (`B~`) in a cased grammar with sound laws
        // does not match lowercase words (`baum`), while still matching `Baum`.
        let cased_prefix = Relation {
            cell: 1,
            from: Cow::Borrowed(&[0]),
            changes: Cow::Owned(vec![
                (Cow::Borrowed("B~"), Cow::Borrowed("B~en")),
                (Cow::Borrowed("~"), Cow::Borrowed("~e")),
            ]),
            change: Some(Choice {
                side: Side::End,
                rules: Cow::Owned(vec![Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 5), (1, 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Borrowed(&[]),
                cues: Cow::Borrowed(&[]),
            }),
            listed: false,
            analogy: None,
        };
        assert_eq!(
            cased_prefix.told("baum", 2.0, laws.as_ref()).map(|t| t.0),
            Some("baume".to_string())
        );
        assert_eq!(
            cased_prefix.told("Baum", 2.0, laws.as_ref()).map(|t| t.0),
            Some("Baumen".to_string())
        );

        // Competing 2-piece patterns with the same outer `(head, tail)` prefer
        // the rightmost/closest stem letter (`subscribir` matches `~i~ir`,
        // `stems[1] = "b"`, over `~u~ir`, `stems[1] = "bscrib"`), while an
        // explicit whole-word exception can still select a leftward shift.
        let two_piece = Relation {
            cell: 1,
            from: Cow::Borrowed(&[0]),
            changes: Cow::Owned(vec![
                (Cow::Borrowed("~u~ir"), Cow::Borrowed("~ú~ame")),
                (Cow::Borrowed("~i~ir"), Cow::Borrowed("~í~ame")),
            ]),
            change: Some(Choice {
                side: Side::End,
                rules: Cow::Owned(vec![Rule {
                    ending: "".into(),
                    counts: Cow::Owned(vec![(0, 50), (1, 10)]),
                    regular: true,
                }]),
                exceptions: Cow::Owned(vec![(Cow::Borrowed("fundirir"), 0)]),
                cues: Cow::Borrowed(&[]),
            }),
            listed: false,
            analogy: None,
        };
        assert_eq!(
            two_piece.told("subscribir", 2.0, None).map(|t| t.0),
            Some("subscríbame".to_string())
        );
        assert_eq!(two_piece.sources("subscríbame", 2.0, None), ["subscribir"]);
        assert_eq!(
            two_piece.told("fundirir", 2.0, None).map(|t| t.0),
            Some("fúndirame".to_string())
        );
    }

    #[test]
    fn paradigm_two_piece_tail_group_and_min_span() {
        let orth = Orthography::default();
        let mk = |lemma: &'static str| Paradigm {
            name: Cow::Borrowed(lemma),
            words: 1,
            lemma: Cow::Borrowed(lemma),
            parent: None,
            inherent: Cow::Borrowed(&[]),
            table: Cow::Borrowed(""),
            stems: Cow::Borrowed(""),
            reads: None,
            affix: None,
        };
        let pars = [
            mk("~a~ar"),
            mk("~e~ar"),
            mk("~ar"),
            mk("~a~"),
            mk("~e~"),
            mk("~ ~ar"),
            mk("~a~e~ar"),
        ];
        assert_eq!(pars[0].two_piece_tail_group(), Some(("", "ar")));
        assert_eq!(pars[1].two_piece_tail_group(), Some(("", "ar")));
        assert_eq!(pars[2].two_piece_tail_group(), None);
        // Empty-tail 2-piece patterns, whitespace middle, and 3-piece patterns are excluded.
        assert_eq!(pars[3].two_piece_tail_group(), None);
        assert_eq!(pars[4].two_piece_tail_group(), None);
        assert_eq!(pars[5].two_piece_tail_group(), None);
        assert_eq!(pars[6].two_piece_tail_group(), None);
        // `ALTERNATES` suffix is stripped before parsing.
        assert_eq!(mk("~a~ar\u{02c7}").two_piece_tail_group(), Some(("", "ar")));

        // `afrancesar`: `~e~ar` has stems[1]="s" (len 1) vs `~a~ar` stems[1]="nces" (len 4).
        assert_eq!(
            pars[0].two_piece_tail_span(&pars[0].stems(&orth, "afrancesar").unwrap()),
            Some(4)
        );
        assert_eq!(
            pars[1].two_piece_tail_span(&pars[1].stems(&orth, "afrancesar").unwrap()),
            Some(1)
        );
        // Empty-tail 2-piece patterns return `None` from `two_piece_tail_span`.
        assert_eq!(
            pars[3].two_piece_tail_span(&pars[3].stems(&orth, "vater").unwrap()),
            None
        );

        // `repasar`: `~a~ar` has stems[1]="s" (len 1) vs `~e~ar` stems[1]="pas" (len 3).
        assert_eq!(
            pars[0].two_piece_tail_span(&pars[0].stems(&orth, "repasar").unwrap()),
            Some(1)
        );
        assert_eq!(
            pars[1].two_piece_tail_span(&pars[1].stems(&orth, "repasar").unwrap()),
            Some(3)
        );
    }
}
