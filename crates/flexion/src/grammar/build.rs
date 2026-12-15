//! Realize one reading. Forward generation and reverse verification share this evaluator.
use super::{Forms, Grammar, KEEP, Label, Paradigm, Relation};
#[cfg(feature = "research")]
use crate::derivation::{self as research, Action, Event, Oracle, Site};
use std::borrow::Cow;

type Builds = Vec<(Forms, f32)>;

/// A correction redistributes the source's existing weight. A gap, including
/// an unfinished cycle, contributes nothing. A copy keeps every variant,
/// whereas a change would use just the first spelling of each group.
fn correction_weight(predicted: &[(Forms, f32)], source: &str, copy: bool) -> f32 {
    let mut mass = 0.0;
    for (forms, q) in predicted {
        if *q > 0.0 {
            let mut present = false;
            for (form, _) in forms.iter().take(if copy { usize::MAX } else { 1 }) {
                if form == source {
                    return 0.0;
                }
                present |= !form.is_empty();
            }
            if present {
                mass += q;
            }
        }
    }
    mass
}

/// Only carry the primary prediction's ending over to a supplied source
/// that actually has it. A different stem need not have the same length.
fn supplied_boundary(predicted: &[(Forms, f32)], source: &str) -> Option<usize> {
    let mut groups = predicted.iter().filter(|(_, q)| *q > 0.0);
    if let Some((_, at)) = groups
        .clone()
        .flat_map(|(forms, _)| forms)
        .find(|(f, _)| f == source)
    {
        return Some(*at);
    }
    let (usual, start) = groups.find_map(|(forms, _)| forms.first())?;
    let ending = usual.get(*start..).filter(|s| !s.is_empty())?;
    source.strip_suffix(ending).map(str::len)
}

/// One slot constrained by a clue, for this reading only.
pub(super) struct FixedStem {
    slot: usize,
    endings: Vec<String>,
    stem: String,
}

/// An unambiguous whole-word source, not a predicted variant or a component.
#[derive(Debug)]
pub(super) struct Supplied {
    cell: usize,
    letters: String,
}

impl Supplied {
    pub(super) fn unambiguous(
        orthography: &crate::Orthography<'_>,
        all: &[(usize, &str)],
        informative: &[(usize, &str)],
    ) -> Vec<Self> {
        if informative.is_empty() {
            return Vec::new();
        }
        // A redundant form is still evidence of ambiguity. Check against
        // *all* caller clues before using an informative one as a source.
        let mut sources = Vec::new();
        let mut unique = std::collections::BTreeMap::new();
        for &(cell, form) in all {
            let word = orthography.read(form);
            let spelling = (word.letters, word.stress);
            unique
                .entry(cell)
                .and_modify(|entry: &mut Option<_>| {
                    if entry.as_ref() != Some(&spelling) {
                        *entry = None;
                    }
                })
                .or_insert(Some(spelling));
        }
        for &(cell, _) in informative {
            use unicode_normalization::char::is_combining_mark;
            let Some(Some((letters, _))) = unique.remove(&cell) else {
                continue;
            };
            if letters
                .chars()
                .any(|c| c.is_alphabetic() && !is_combining_mark(c))
                && letters
                    .chars()
                    .all(|c| c.is_alphabetic() || is_combining_mark(c))
            {
                sources.push(Self { cell, letters });
            }
        }
        sources
    }
}

#[derive(Default)]
enum BuildState {
    #[default]
    Unbuilt,
    InProgress,
    Done(Builds, #[cfg(feature = "research")] Option<usize>),
}

#[derive(Default)]
struct BuildMemo {
    dense: Vec<BuildState>,
    // Known.forms can name arbitrary usize cells. Do not size the vector
    // from such indices; the grammar's relation and slot IDs are u16.
    distant: std::collections::HashMap<usize, BuildState>,
}

impl BuildMemo {
    fn get(&self, cell: usize) -> Option<&BuildState> {
        if u16::try_from(cell).is_err() {
            self.distant.get(&cell)
        } else {
            self.dense.get(cell)
        }
    }

    fn entry(&mut self, cell: usize) -> Option<&mut BuildState> {
        if u16::try_from(cell).is_err() {
            return Some(self.distant.entry(cell).or_default());
        }
        if self.dense.len() <= cell {
            self.dense.resize_with(cell + 1, BuildState::default);
        }
        self.dense.get_mut(cell)
    }
}

/// A single reading's decoded tables, memoized predictions and supplied evidence.
pub(crate) struct Built<'g, 'a> {
    tables: crate::paradigm::Tables<'g, 'a>,
    patterns: Option<&'g [Option<String>]>,
    cells: BuildMemo,
    pub(super) cold_budget: Option<usize>,
    pub(super) needs_full_table: bool,
    pub(super) fixed: Vec<FixedStem>,
    #[cfg(feature = "research")]
    pub(super) trace_reading: Option<(&'g str, usize, Option<usize>)>,
    pub(super) given: &'g [Supplied],
}

impl Built<'_, '_> {
    /// Reverse verification can reuse this paradigm's decoded tables, but
    /// never the cells computed for a different lemma.
    pub(crate) fn clear_cells(&mut self) {
        self.cells.dense.clear();
        self.cells.distant.clear();
    }

    fn direct(
        &mut self,
        cell: usize,
        stems: &[&str],
        laws: Option<&sound_law::Program<'_>>,
    ) -> Forms {
        if !self.fixed.is_empty()
            && let Some((slot, position)) = self.tables.slot(cell)
            && let Some(fixed) = self.fixed.iter().find(|f| f.slot == slot)
            && let Some(p) = fixed.endings.get(position).filter(|p| !p.is_empty())
        {
            observe!("fixed slot {slot} cell {cell} stem={:?}", fixed.stem);
            return crate::paradigm::filled(p, laws, &[&fixed.stem]);
        }
        // A cached absence means delegate; a cache miss means read the tables.
        match self.patterns.and_then(|ps| ps.get(cell)) {
            Some(Some(p)) => crate::paradigm::filled(p, laws, stems),
            Some(None) => Vec::new(),
            None => self.tables.built(laws, cell, stems),
        }
    }
}

struct Source {
    cell: u16,
    weight: f32,
}

/// Most relations have one unambiguous source. No allocation for that edge.
enum Sources {
    One(Source),
    Many(Vec<Source>),
}

impl Sources {
    fn one(cell: u16) -> Self {
        Self::One(Source { cell, weight: 1.0 })
    }

    fn as_slice(&self) -> &[Source] {
        match self {
            Self::One(source) => std::slice::from_ref(source),
            Self::Many(sources) => sources,
        }
    }
}

impl<'a, P: Label, A: Label, F: Label> Grammar<'a, P, A, F> {
    /// A reading of `paradigm`, nothing built yet.
    pub(crate) fn built<'g>(&'g self, paradigm: &'g Paradigm<'a>) -> Built<'g, 'a> {
        self.built_with_patterns(paradigm, None)
    }

    /// A reading of `paradigm`, using precomputed per-cell patterns when
    /// available.
    pub(crate) fn built_with_patterns<'g>(
        &'g self,
        paradigm: &'g Paradigm<'a>,
        patterns: Option<&'g [Option<String>]>,
    ) -> Built<'g, 'a> {
        Built {
            tables: crate::paradigm::Tables::new(paradigm, &self.paradigms, self.space()),
            patterns,
            cells: BuildMemo::default(),
            cold_budget: None,
            needs_full_table: false,
            fixed: Vec::new(),
            given: &[],
            #[cfg(feature = "research")]
            trace_reading: None,
        }
    }

    /// The stems the forms the caller gives (`given`, as letters) fix, per
    /// slot, for a word `lemma` (letters) read as `paradigm`.
    /// A given form's stem is what the paradigm's own table
    /// for the slot (see [`crate::factor`]) leaves of it, where the table
    /// builds it; the stem's first letter may be the lemma's, where a
    /// template before the stem changed it (an augment). Another paradigm's
    /// table is that paradigm's reading's to use, not this one's; a form
    /// the paradigm builds itself fixes nothing.
    pub(super) fn fixed(
        &self,
        paradigm: &Paradigm<'a>,
        stems: &[&str],
        given: &[(usize, String)],
        lemma: &str,
    ) -> Vec<FixedStem> {
        let mut out = Vec::<FixedStem>::new();
        for (cell, form) in given {
            // A word written in parts has no one stem; nor has a form written
            // in two words where the paradigm writes one (a separated prefix:
            // German `richtete zugrunde` fixes no stem `zugrunderichtete` is
            // built on).
            let pattern = paradigm.pattern_in(&self.paradigms, self.space(), *cell);
            let phrase = pattern.as_ref().is_some_and(|p| p.contains(' '));
            if lemma.contains('-') || form.contains('-') || (form.contains(' ') && !phrase) {
                continue;
            }
            // A form the paradigm builds fixes nothing it doesn't.
            let built = pattern.map_or_else(Vec::new, |p| {
                crate::paradigm::filled(&p, self.laws.as_ref(), stems)
            });
            if built.iter().any(|(b, _)| b == form) {
                continue;
            }
            let Some((s, slot, position)) = self.space().slot_of(*cell) else {
                continue;
            };
            if out.iter().any(|f| f.slot == s) {
                continue;
            }
            let owned: Vec<Option<Cow<'_, str>>> = slot
                .cells
                .iter()
                .map(|&c| paradigm.pattern_in(&self.paradigms, self.space(), usize::from(c)))
                .collect();
            let patterns: Vec<Option<&str>> = owned.iter().map(|p| p.as_deref()).collect();
            let found = crate::stems::factor(&patterns).and_then(|(_, table)| {
                let entry = |at: usize| table.split('\t').nth(at).filter(|p| !p.is_empty());
                // A cell the paradigm derives: its source's entry, the form
                // taken back through the relation (the Latin supine `iussum`,
                // from the infinitive `iussum esse`), where the paradigm
                // doesn't build that source form itself (Finnish `madon`
                // from `madot`, which `mato` builds: its stem alternates).
                let stem = match entry(position) {
                    Some(p) => crate::stems::stem_of(p, form, lemma, self.laws.as_ref())?,
                    None => {
                        let edge = self.relation(*cell)?;
                        let source = edge.source()?;
                        let relation = self.changing(edge);
                        let p = entry(slot.position(source)?)?;
                        let backs = relation.sources(form, self.smoothing, self.laws.as_ref());
                        let built = paradigm.built_in(
                            &self.paradigms,
                            self.space(),
                            self.laws.as_ref(),
                            source,
                            stems,
                        );
                        if backs.iter().any(|b| built.iter().any(|(f, _)| f == b)) {
                            return None;
                        }
                        backs.iter().find_map(|back| {
                            crate::stems::stem_of(p, back, lemma, self.laws.as_ref())
                        })?
                    }
                };
                Some((table, stem))
            });
            if let Some((table, stem)) = found {
                out.push(FixedStem {
                    slot: s,
                    endings: table.split('\t').map(str::to_owned).collect(),
                    stem,
                });
            }
        }
        out
    }

    /// Build `cell` into `built.cells` (if not already present) and borrow
    /// the resulting slice directly without cloning.
    pub(crate) fn build_ref<'b>(
        &self,
        stems: &[&str],
        key: &str,
        inherent: &[(u8, u8)],
        cell: usize,
        built: &'b mut Built<'_, 'a>,
    ) -> &'b [(Forms, f32)] {
        match built.cells.entry(cell) {
            Some(state @ BuildState::Unbuilt) => {
                let budget = built.cold_budget;
                if let Some(remaining) = budget {
                    if remaining == 0 || built.needs_full_table {
                        built.needs_full_table = true;
                        trace!(Event::Rejected {
                            reason: "projection_depth"
                        });
                        return &[];
                    }
                    built.cold_budget = Some(remaining - 1);
                }
                observe!("build cell {cell}");
                #[cfg(feature = "research")]
                let scope = research::scope(|| Event::Build { cell });
                *state = BuildState::InProgress;
                let out = self.build_uncached(stems, key, inherent, cell, built);
                built.cold_budget = budget;
                if let Some(state) = built.cells.entry(cell) {
                    *state = BuildState::Done(
                        out,
                        #[cfg(feature = "research")]
                        scope.id,
                    );
                }
            }
            Some(BuildState::InProgress) => {
                trace!(Event::Cycle { cell });
                observe!("cycle cell {cell}");
                built.needs_full_table = true;
                return &[];
            }
            #[cfg(feature = "research")]
            Some(BuildState::Done(_, target)) => {
                trace!(Event::Reuse {
                    cell,
                    target: *target
                });
            }
            _ => {}
        }
        match built.cells.get(cell) {
            Some(BuildState::Done(out, ..)) => out,
            _ => &[],
        }
    }

    /// Choose possible parents before resolving an analogy's transformation:
    /// an analogy borrows the change, not the other relation's inputs.
    fn dependencies(&self, edge: &Relation<'_>, key: &str, inherent: &[(u8, u8)]) -> Sources {
        let from = edge.from.as_ref();
        if let [cell] = from {
            return Sources::one(*cell);
        }
        let Some((feature, choice)) = &self.feature else {
            return Sources::Many(Vec::new());
        };
        if let Some(&(_, value)) = inherent.iter().find(|(f, _)| f == feature) {
            return from
                .get(usize::from(value))
                .copied()
                .map_or_else(|| Sources::Many(Vec::new()), Sources::one);
        }
        let mut sources: Vec<_> = choice
            .read(key, self.smoothing, |_| true)
            .into_iter()
            .filter_map(|r| {
                Some(Source {
                    cell: *from.get(r.value.index())?,
                    weight: r.probability,
                })
            })
            .collect();
        // Without evidence for the feature, give each possible source equal mass.
        if sources.is_empty() {
            #[allow(clippy::cast_precision_loss)]
            let weight = 1.0 / from.len().max(1) as f32;
            sources.extend(from.iter().map(|&cell| Source { cell, weight }));
        }
        Sources::Many(sources)
    }

    fn build_uncached(
        &self,
        stems: &[&str],
        key: &str,
        inherent: &[(u8, u8)],
        cell: usize,
        built: &mut Built<'_, 'a>,
    ) -> Builds {
        let laws = self.laws.as_ref();
        #[cfg(feature = "research")]
        let (forms, laws, delegate) = if let Some((spelling, class, _)) = built.trace_reading {
            self.edit_direct(built, spelling, class, cell, stems, laws)
        } else {
            (built.direct(cell, stems, laws), laws, false)
        };
        #[cfg(not(feature = "research"))]
        let (forms, delegate) = (built.direct(cell, stems, laws), false);
        if !forms.is_empty() && !delegate {
            trace!(Event::Direct {
                cell,
                masks_relation: self.relation(cell).is_some()
            });
            observe!("direct cell {cell} {forms:?}");
            return vec![(forms, 1.0)];
        }
        let Some(edge) = self.relation(cell) else {
            return Vec::new();
        };
        let change = self.changing(edge);
        let mut out = Vec::new();
        let sources = self.dependencies(edge, key, inherent);
        #[cfg(feature = "research")]
        let parent = built.trace_reading.and_then(|(spelling, class, _)| {
            let mut parent = None;
            if sources.as_slice().len() > 1 {
                for s in sources.as_slice() {
                    research::suggest(|| Action::Parent {
                        site: Site::new(spelling, class, cell),
                        from: usize::from(s.cell),
                    });
                }
            }
            research::edits(|a| match a {
                Action::Parent { site, from } if site.matches(spelling, class, cell) => Some(
                    if sources
                        .as_slice()
                        .iter()
                        .any(|s| usize::from(s.cell) == *from)
                    {
                        parent = Some(*from);
                        Ok(())
                    } else {
                        Err("parent_not_eligible")
                    },
                ),
                _ => None,
            });
            parent
        });
        for source in sources.as_slice() {
            let from = usize::from(source.cell);
            observe!(
                "edge {cell} <- {from} change={} weight={}",
                change.cell,
                source.weight
            );
            #[cfg(feature = "research")]
            let followed = parent.is_none_or(|p| p == from);
            #[cfg(feature = "research")]
            let _edge = research::scope(|| Event::Dependency {
                cell,
                from,
                change: change.cell,
                weight: source.weight,
                followed,
            });
            #[cfg(feature = "research")]
            if !followed {
                continue;
            }
            let given = built.given.iter().find(|s| s.cell == from);
            #[cfg(feature = "research")]
            let oracle = built.trace_reading.and_then(|(spelling, class, _)| {
                research::oracle(|o| match o {
                    Oracle::Source {
                        site,
                        from: parent,
                        letters,
                    } if site.matches(spelling, class, cell) && *parent == from => Some(Supplied {
                        cell: from,
                        letters: letters.clone(),
                    }),
                    _ => None,
                })
            });
            #[cfg(feature = "research")]
            let given = oracle.as_ref().or(given);
            let predicted = self.build_ref(stems, key, inherent, from, built);
            self.derive(change, source.weight, predicted, given, laws, &mut out);
        }
        // Along a chain alternatives would multiply. Ties keep source order.
        out.sort_by(|a, b| b.1.total_cmp(&a.1));
        #[cfg(feature = "research")]
        if research::active() {
            for (i, (forms, weight)) in out.iter().enumerate() {
                trace!(Event::BuildResult {
                    forms: forms.clone(),
                    weight: *weight,
                    retained: i < KEEP
                });
            }
        }
        out.truncate(KEEP);
        out
    }

    /// Apply one dependency, without consulting the memo or recursing. A
    /// principal part can correct a prediction, never supply mass to a gap.
    #[cfg(feature = "research")]
    fn edit_direct<'s>(
        &'s self,
        built: &mut Built<'_, 'a>,
        spelling: &str,
        class: usize,
        cell: usize,
        stems: &[&str],
        mut laws: Option<&'s sound_law::Program<'static>>,
    ) -> (Forms, Option<&'s sound_law::Program<'static>>, bool) {
        let site = || Site::new(spelling, class, cell);
        let slot = self.space().slot_of(cell);
        let fixed = slot.is_some_and(|(s, _, pos)| {
            built
                .fixed
                .iter()
                .any(|f| f.slot == s && f.endings.get(pos).is_some_and(|p| !p.is_empty()))
        });
        let mut replacements = None;
        let mut ending = None;
        if laws.is_some() {
            research::suggest(|| Action::WithoutLaws { site: site() });
        }
        research::edits(|a| match a {
            Action::WithoutLaws { site } if site.matches(spelling, class, cell) => {
                Some(if laws.take().is_some() {
                    Ok(())
                } else {
                    Err("no_law_program")
                })
            }
            Action::Stem { site, piece, donor } if site.matches(spelling, class, cell) => {
                Some(if fixed {
                    Err("caller_fixed_stem")
                } else if let (Some(_), Some(value)) = (stems.get(*piece), stems.get(*donor)) {
                    let stems = replacements.get_or_insert_with(|| stems.to_vec());
                    if let Some(stem) = stems.get_mut(*piece) {
                        *stem = value;
                    }
                    Ok(())
                } else {
                    Err("capture_out_of_range")
                })
            }
            Action::Ending { site, table } if site.matches(spelling, class, cell) => {
                Some(if fixed || stems.len() != 1 {
                    Err("ending_needs_one_unfixed_stem")
                } else if let Some(p) = slot
                    .and_then(|(s, _, pos)| self.space().table(s, table)?.pattern(pos))
                    .filter(|p| {
                        *p != crate::DERIVED
                            && crate::pattern::variants(p).all(|p| crate::pattern::pieces(p) == 1)
                    })
                {
                    ending = Some(p);
                    Ok(())
                } else {
                    Err("no_compatible_slot_ending")
                })
            }
            _ => None,
        });
        let stems = replacements.as_deref().unwrap_or(stems);
        let forms = ending.map_or_else(
            || built.direct(cell, stems, laws),
            |p| crate::paradigm::filled(p, laws, stems),
        );
        let relation = self.relation(cell).is_some();
        let has_direct = !forms.is_empty();
        if has_direct && relation {
            research::suggest(|| Action::Delegate { site: site() });
        }
        if has_direct && !fixed {
            for (piece, a) in stems.iter().enumerate() {
                for (donor, b) in stems.iter().enumerate() {
                    if a != b {
                        research::suggest(|| Action::Stem {
                            site: site(),
                            piece,
                            donor,
                        });
                    }
                }
            }
            if let Some((s, _, pos)) = slot.filter(|_| stems.len() == 1) {
                for t in self
                    .space()
                    .tables
                    .iter()
                    .filter(|t| usize::from(t.slot) == s)
                {
                    if t.pattern(pos).is_some_and(|p| {
                        p != crate::DERIVED
                            && crate::pattern::variants(p).all(|p| crate::pattern::pieces(p) == 1)
                    }) {
                        research::suggest(|| Action::Ending {
                            site: site(),
                            table: t.name.to_string(),
                        });
                    }
                }
            }
        }
        let mut delegate = false;
        research::edits(|a| match a {
            Action::Delegate { site } if site.matches(spelling, class, cell) => {
                Some(if has_direct && relation {
                    delegate = true;
                    Ok(())
                } else {
                    Err("needs_direct_and_relation")
                })
            }
            _ => None,
        });
        if delegate {
            trace!(Event::Rejected {
                reason: "direct_superseded_by_intervention"
            });
        }
        (forms, laws, delegate)
    }

    fn derive(
        &self,
        relation: &Relation<'_>,
        p: f32,
        predicted: &[(Forms, f32)],
        given: Option<&Supplied>,
        laws: Option<&sound_law::Program<'_>>,
        out: &mut Builds,
    ) {
        let copy = relation.change.is_none();
        if let Some(Supplied { letters, .. }) = given {
            let weight = correction_weight(predicted, letters, copy);
            if weight > 0.0 {
                let boundary = supplied_boundary(predicted, letters);
                if copy {
                    let at = boundary.unwrap_or(letters.len());
                    observe!("supplied copy {letters:?} at {at}");
                    trace!(Event::Correction {
                        letters: letters.clone(),
                        boundary,
                        mass: weight,
                        used: true
                    });
                    out.push((vec![(letters.clone(), at)], p * weight));
                    return;
                }
                // The unchanged fallback of `apply` is not evidence that
                // the change accepts this spelling.
                let changes = relation.matching_changes(letters, self.smoothing, laws, boundary);
                if !changes.is_empty() {
                    observe!("supplied change {letters:?} -> {changes:?}");
                    trace!(Event::Correction {
                        letters: letters.clone(),
                        boundary,
                        mass: weight,
                        used: true
                    });
                    for (changed, at, r) in changes {
                        out.push((vec![(changed, at)], p * weight * r));
                    }
                    return;
                }
            }
            trace!(Event::Correction {
                letters: letters.clone(),
                boundary: None,
                mass: weight,
                used: false
            });
        }
        observe!("use predicted groups {predicted:?}");
        for (forms, q) in predicted {
            if copy {
                out.push((forms.clone(), p * q));
            } else if let Some((usual, ending)) = forms.first() {
                for (changed, at, r) in relation.apply(usual, self.smoothing, laws) {
                    out.push((vec![(changed, (*ending).min(at))], p * q * r));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corrected_source_keeps_only_the_mass_of_real_answers() {
        let predicted = [
            (vec![("cats".into(), 3), ("kats".into(), 3)], 0.5),
            (Vec::new(), 0.5),
            (vec![("dogs".into(), 3)], 0.0),
        ];
        assert_eq!(correction_weight(&predicted, "dogs", true), 0.5);
        assert_eq!(correction_weight(&predicted, "kats", true), 0.0);
        assert_eq!(correction_weight(&predicted, "kats", false), 0.5);
    }

    #[test]
    fn supplied_stem_moves_the_ending_boundary() {
        let predicted = [(vec![("catavimus".to_string(), 3)], 1.0)];
        assert_eq!(
            supplied_boundary(&predicted, "dōgavimus"),
            Some("dōg".len())
        );
        assert_eq!(supplied_boundary(&predicted, "tulī"), None);
        for (old, new, source, start, want) in [
            ("~imus", "~istis", "dōgavimus", 4, 4),
            ("~", "re~x", "dōgavimus", 4, 6),
            ("~", "~es", "dogs", 3, 3),
            ("bon~", "~x", "bonbon", 4, 1),
            ("~", "~~", "dogs", 3, 8),
        ] {
            let change = Relation {
                cell: 1,
                from: Cow::Borrowed(&[0]),
                changes: Cow::Owned(vec![(old.into(), new.into())]),
                change: Some(crate::choice! { rules { "" => [0 10] } listed {} }),
                listed: true,
                analogy: None,
            };
            let forms = change.matching_changes(source, 1.0, None, Some(start));
            assert_eq!(forms.first().map(|(_, at, _)| *at), Some(want));
        }
    }
}
