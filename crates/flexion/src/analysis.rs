//! A form read back: the words, paradigms and cells that give it, found by
//! the form's ending and kept only where building the cell forward, as its
//! paradigm builds it, gives the form (analysis by synthesis).

use crate::choice::Status;
use crate::grammar::{Grammar, READINGS};
use crate::orthography::Written;
use crate::paradigm::Tables;
use crate::{Evidence, Label, pattern};
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

/// Maximum cached surface keys held by one [`Index`].
const ANALYZE_CACHE_LIMIT: usize = 4096;

/// Maximum byte length of a surface string cached in [`Index`].
const ANALYZE_CACHE_MAX_BYTES: usize = 256;

/// Among an ending's letters, any letter: a class letter (harmony's `A`).
const ANY: char = '\0';

/// How likely a word the grammar doesn't list is, against one it does.
const UNLISTED: f32 = 0.1;

/// How many forms a form is read back to through the relations, at most.
const STEPS: usize = 128;

/// One reading of a form: a word, and the cells of one of its paradigms
/// (or its listed forms) that give the form.
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis<'g> {
    /// The lemma as the grammar writes it.
    pub lemma: String,
    /// Paradigm index (`None` for listed-only irregular lines without a
    /// paradigm reading).
    pub paradigm: Option<u16>,
    /// Paradigm name (`""` when `paradigm` is `None`).
    pub name: &'g str,
    /// Every verified cell this `(lemma, paradigm)` produces for the surface
    /// form (sorted ascending, deduped).
    pub cells: Vec<u16>,
    /// Normalized within-POS score in `(0.0, 1.0]`.
    pub probability: f32,
    /// `Status::Listed` for forms listed in the index and for paradigms the
    /// grammar lists the word under; otherwise the paradigm rule's status.
    pub status: Status,
    /// Ending-rule evidence when a rule chose the paradigm.
    pub evidence: Option<Evidence<'g>>,
}

/// A form's readings, likeliest first.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Analyses<'g> {
    /// Ranked analyses (every `Status::Listed` reading plus up to `limit`
    /// others), descending by probability.
    pub readings: Vec<Analysis<'g>>,
    /// Probability mass omitted beyond `limit`.
    pub rest: f32,
}

/// Owned snapshot of one [`Analysis`] stored in [`Index::cache`].
#[derive(Debug, Clone)]
struct CachedReading {
    lemma: String,
    paradigm: Option<u16>,
    cells: Vec<u16>,
    probability: f32,
    status: Status,
    evidence: Option<(String, u32, u32)>,
}

/// Cached `(surface -> (limit, readings, rest))` map held by one [`Index`].
type AnalyzeCache = HashMap<String, (usize, Vec<CachedReading>, f32)>;

/// Caller-held reverse & ending index built once from a `Grammar`, read
/// only with the `Grammar` that built it.
#[derive(Debug)]
pub struct Index<'g> {
    /// The forms words' irregular lines give (listed, built on listed stems,
    /// or told from those): `(form's key, word's key, cell)`, sorted.
    reverse: Vec<(String, &'g str, u16)>,
    /// Sorted by cell, then letters.
    endings: Vec<Ending>,
    /// Per cell `c`, `(start, end)` range in `endings` where `e.cell == c`.
    cell_ranges: Vec<(usize, usize)>,
    /// Precomputed unfiltered blends for `self.paradigm.rules`.
    paradigm_blends: Vec<Vec<(usize, f64)>>,
    /// Per paradigm, per cell, its resolved own pattern (precomputed once
    /// during [`Grammar::index`] so [`Grammar::analyze`] never re-splits tables).
    patterns: Vec<Vec<Option<String>>>,
    /// Per paradigm, its lemma-pattern equivalence group id (paradigms with
    /// identical `p.lemma` share a group so `inflections_for_analyze` binds
    /// each distinct lemma pattern at most once per candidate word).
    lemma_group: Vec<usize>,
    /// Number of distinct lemma-pattern groups in `lemma_group`.
    lemma_groups: usize,
    /// Bounded cache of pure `Grammar::analyze(index, surface, limit)` results,
    /// keeping the most recent `limit` per surface (at most
    /// [`ANALYZE_CACHE_LIMIT`] surfaces).
    cache: Mutex<AnalyzeCache>,
}

impl Clone for Index<'_> {
    fn clone(&self) -> Self {
        Self {
            reverse: self.reverse.clone(),
            endings: self.endings.clone(),
            cell_ranges: self.cell_ranges.clone(),
            paradigm_blends: self.paradigm_blends.clone(),
            patterns: self.patterns.clone(),
            lemma_group: self.lemma_group.clone(),
            lemma_groups: self.lemma_groups,
            cache: Mutex::new(HashMap::new()),
        }
    }
}

/// How an [`Ending`] maps a form back to its word.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum EndingKind {
    Relation,
    Paradigm {
        paradigm: u16,
        /// The form, these letters its ending before the laws, bound to the pattern.
        pattern: String,
        ending: String,
    },
}

/// A cell's last letters (folded, backwards), and how a form ending so
/// makes its word.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Ending {
    cell: u16,
    letters: Vec<char>,
    kind: EndingKind,
}

/// The words a form may be of, by key: its letters, and per paradigm
/// (`None`: its listed forms) the cells that may give it.
type Words = BTreeMap<String, (String, BTreeMap<Option<u16>, Vec<u16>>)>;

impl<P: Label + Sync, A: Label + Sync, F: Label + Sync> Grammar<'_, P, A, F> {
    /// The index [`Grammar::analyze`] reads forms with, built once (the
    /// listed forms on a thread of their own, where one can be had).
    pub fn index(&self) -> Index<'_> {
        let o = &self.orthography;
        let indexed_cells = self.total_cells().min(usize::from(u16::MAX) + 1);
        let listed = || {
            let mut reverse = Vec::new();
            for line in self.irregular.table.lines() {
                let Some(word) = line.split('\t').next() else {
                    continue;
                };
                for c in (0..indexed_cells).filter_map(|c| u16::try_from(c).ok()) {
                    let Some(found) = self.line_cell(line, c.into()) else {
                        continue;
                    };
                    match found {
                        crate::grammar::LineCell::Spellings(forms) => reverse.extend(
                            pattern::variants(forms).map(|f| (o.key(&o.read(f).letters), word, c)),
                        ),
                        crate::grammar::LineCell::Built { first, also, .. } => reverse.extend(
                            std::iter::once(first)
                                .chain(also)
                                .map(|(f, _)| (o.key(&f), word, c)),
                        ),
                    }
                }
            }
            reverse.sort_unstable();
            reverse.dedup();
            reverse
        };
        std::thread::scope(|s| {
            let thread = std::thread::Builder::new().spawn_scoped(s, listed);
            let (endings, patterns) = self.endings(indexed_cells);
            let cell_ranges = if endings.is_empty() {
                Vec::new()
            } else {
                (0..indexed_cells)
                    .filter_map(|c| u16::try_from(c).ok())
                    .map(|cell| {
                        (
                            endings.partition_point(|e| e.cell < cell),
                            endings.partition_point(|e| e.cell <= cell),
                        )
                    })
                    .collect()
            };
            let paradigm_blends = self.paradigm.precompute_blends(self.smoothing);
            let mut group_ids: BTreeMap<&str, usize> = BTreeMap::new();
            let mut lemma_group = Vec::with_capacity(self.paradigms.len());
            for p in self.paradigms.iter() {
                let next = group_ids.len();
                let id = *group_ids.entry(p.lemma.as_ref()).or_insert(next);
                lemma_group.push(id);
            }
            let lemma_groups = group_ids.len();
            let reverse = thread.ok().and_then(|t| t.join().ok());
            Index {
                reverse: reverse.unwrap_or_else(listed),
                endings,
                cell_ranges,
                paradigm_blends,
                patterns,
                lemma_group,
                lemma_groups,
                cache: Mutex::new(HashMap::new()),
            }
        })
    }
}

impl<'a, P: Label, A: Label, F: Label> Grammar<'a, P, A, F> {
    /// [`Index::endings`] and [`Index::patterns`]: of the relations' changes,
    /// and of each paradigm's cells, as its patterns write them and as the
    /// laws make them of its own word (`рук+ы`, `руки`).
    fn endings(&self, indexed_cells: usize) -> (Vec<Ending>, Vec<Vec<Option<String>>>) {
        let o = &self.orthography;
        let laws = self.laws.as_ref();
        let class = |l: char| laws.is_some() && l.is_uppercase();
        let fold = |l: char| if class(l) { ANY } else { o.fold(l) };
        let backwards = |ending: &str| -> Vec<char> {
            if o.dropped.is_empty() {
                ending.chars().rev().map(fold).collect()
            } else {
                o.strip_precomposed_dropped(ending)
                    .chars()
                    .rev()
                    .map(fold)
                    .collect()
            }
        };
        let mut out = Vec::new();
        let mut all_patterns = if self.paradigms.is_empty() {
            Vec::new()
        } else {
            vec![vec![None; indexed_cells]; self.paradigms.len()]
        };
        for r in self.relations.iter() {
            let changing = Some(self.changing(r)).filter(|r| r.change.is_some());
            for (_, new) in changing.iter().flat_map(|r| r.changes.iter()) {
                let letters = backwards(ending(&new.replace(pattern::FRONT, "")));
                out.push(Ending {
                    cell: r.cell,
                    letters,
                    kind: EndingKind::Relation,
                });
            }
        }
        for (at, p) in (self.paradigms.iter().enumerate())
            .filter_map(|(at, p)| Some((u16::try_from(at).ok()?, p)))
        {
            let name = o.read(&p.name).letters;
            let stems = p.stems(o, &name);
            let mut tables = Tables::new(p, &self.paradigms, self.space());
            let mut own_patterns = all_patterns.get_mut(usize::from(at));
            for c in (0..indexed_cells).filter_map(|c| u16::try_from(c).ok()) {
                // Its own patterns, or, where it is another cell's form
                // unchanged (an animate accusative, the genitive), that cell's.
                let unchanged = self
                    .relation(c.into())
                    .filter(|r| self.changing(r).change.is_none());
                let own = tables.pattern(c.into()).map(std::borrow::Cow::into_owned);
                if let Some(slot) = own_patterns
                    .as_deref_mut()
                    .and_then(|v| v.get_mut(usize::from(c)))
                {
                    *slot = own.clone();
                }
                let patterns: Vec<String> = match own {
                    Some(own) => vec![own],
                    None => (unchanged.iter().flat_map(|r| r.from.iter()))
                        .filter_map(|&s| Some(tables.pattern(s.into())?.into_owned()))
                        .collect(),
                };
                for v in patterns.iter().flat_map(|p| pattern::variants(p)) {
                    let bound = |letters, end: &str| Ending {
                        cell: c,
                        letters,
                        kind: EndingKind::Paradigm {
                            paradigm: at,
                            pattern: v.to_string(),
                            ending: end.to_string(),
                        },
                    };
                    let raw_end = ending(v);
                    if o.dropped.is_empty() {
                        out.push(bound(backwards(raw_end), raw_end));
                    } else {
                        let norm_end = o.strip_precomposed_dropped(raw_end);
                        out.push(bound(backwards(&norm_end), &norm_end));
                    }
                    let (Some(laws), Some(stems)) = (laws, &stems) else {
                        continue;
                    };
                    // Where the laws change it: its letters from there.
                    let plain = pattern::fill(v, stems);
                    let (form, _) = pattern::unmarked(&laws.apply(&pattern::fill_marked(v, stems)));
                    let same = plain.chars().zip(form.chars());
                    let common = same.take_while(|(a, b)| o.fold(*a) == o.fold(*b)).count();
                    if common > 0 && plain != form {
                        let tail = form.chars().count().saturating_sub(common);
                        let letters = form.chars().rev().take(tail).map(|l| o.fold(l));
                        out.push(bound(
                            letters.collect(),
                            &plain.chars().skip(common).collect::<String>(),
                        ));
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        (out, all_patterns)
    }

    /// The readings of `surface` (see [`Analysis`]): every form `index`
    /// lists, and the `limit` likeliest of the others. Each one's cells give
    /// the form built forward, with its stress where it is typed with one.
    /// `index` must be this grammar's ([`Grammar::index`]).
    pub fn analyze(&self, index: &Index<'_>, surface: &str, limit: usize) -> Analyses<'_> {
        // Poisoned mutex falls through to uncached analysis rather than panicking.
        if let Ok(cache) = index.cache.lock()
            && let Some((cached_limit, readings, rest)) = cache.get(surface)
            && *cached_limit == limit
        {
            let readings = readings
                .iter()
                .map(|r| Analysis {
                    lemma: r.lemma.clone(),
                    paradigm: r.paradigm,
                    name: r
                        .paradigm
                        .and_then(|p| self.paradigms.get(usize::from(p)))
                        .map_or("", |p| p.name.as_ref()),
                    cells: r.cells.clone(),
                    probability: r.probability,
                    status: r.status,
                    evidence: r.evidence.as_ref().and_then(|(ending, count, total)| {
                        Some(Evidence {
                            ending: self.paradigm.rule_ending(ending)?,
                            count: *count,
                            total: *total,
                        })
                    }),
                })
                .collect();
            return Analyses {
                readings,
                rest: *rest,
            };
        }
        let out = self.analyze_uncached(index, surface, limit);
        if surface.len() <= ANALYZE_CACHE_MAX_BYTES
            && let Ok(mut cache) = index.cache.lock()
            && (cache.contains_key(surface) || cache.len() < ANALYZE_CACHE_LIMIT)
        {
            let cached: Vec<CachedReading> = out
                .readings
                .iter()
                .map(|r| CachedReading {
                    lemma: r.lemma.clone(),
                    paradigm: r.paradigm,
                    cells: r.cells.clone(),
                    probability: r.probability,
                    status: r.status,
                    evidence: r
                        .evidence
                        .as_ref()
                        .map(|e| (e.ending.to_string(), e.count, e.total)),
                })
                .collect();
            cache.insert(surface.to_string(), (limit, cached, out.rest));
        }
        out
    }

    fn analyze_uncached(&self, index: &Index<'_>, surface: &str, limit: usize) -> Analyses<'_> {
        let o = &self.orthography;
        let typed = o.read(surface);
        let key = o.key(&typed.letters);
        // No letter, no form (`-`, a mark alone).
        if !key.chars().any(char::is_alphabetic) {
            return Analyses::default();
        }
        let stress = typed.stress.filter(|_| self.accent.is_some());
        let all: Vec<usize> = if stress.is_some() {
            (0..self.cells).collect()
        } else {
            Vec::new()
        };
        let mut words = Words::new();
        for &(_, word, cell) in listing(index, &key, None) {
            if usize::from(cell) >= self.cells {
                continue;
            }
            let paradigms = &mut words.entry(word.to_string()).or_default().1;
            paradigms.entry(None).or_default().push(cell);
        }
        self.propose(index, &typed.letters, &mut words);
        let (mut found, mut tables) = (Vec::new(), BTreeMap::new());
        for (k, (word, paradigms)) in &words {
            let word = self
                .spelling(k, k)
                .unwrap_or(if word.is_empty() { k } else { word });
            let line = self.irregular.line(k);
            let weight = if self.lists(k) { 1.0 } else { UNLISTED };
            let need_inflections =
                stress.and(line).is_some() || paradigms.keys().any(Option::is_some);
            // The readings the grammar builds the word's forms from.
            let readings = if need_inflections {
                self.inflections_for_analyze(
                    word,
                    k,
                    &index.paradigm_blends,
                    &index.lemma_group,
                    index.lemma_groups,
                    READINGS,
                )
            } else {
                Vec::new()
            };
            let lemma = stress.map(|_| Written {
                letters: word.to_string(),
                ..Written::default()
            });
            // The likeliest reading's stresses, as `candidates` gives a
            // listed word's forms built on its stems or told from its forms.
            let lead = (stress.and(line))
                .and(readings.first())
                .zip(lemma.as_ref())
                .map(|(inf, lemma)| (inf.reading.value, self.accent_classes(lemma, inf, &all)));
            // Whether what its line gives `cell` matches the typed form.
            let gives = |found: &crate::grammar::LineCell<'_>, cell: usize| match found {
                crate::grammar::LineCell::Spellings(forms) => pattern::variants(forms).any(|f| {
                    let w = o.read(f);
                    o.key_eq(&w.letters, &key)
                        && stress.is_none_or(|s| w.stress.is_none_or(|t| t == s))
                }),
                crate::grammar::LineCell::Built { first, also, .. } => {
                    std::iter::once(first).chain(also).any(|(letters, end)| {
                        o.key_eq(letters, &key)
                            && stress.is_none_or(|s| {
                                lead.as_ref().is_some_and(|(value, classes)| {
                                    self.stresses(*value, classes, cell, letters, *end)
                                        .iter()
                                        .any(|e| e.0 == Some(s) && e.1 > 0.0)
                                })
                            })
                    })
                }
            };
            let mut listed: Vec<u16> = Vec::new();
            for (&p, cells) in paradigms {
                let mut cells: Vec<usize> = cells.iter().map(|&c| c.into()).collect();
                cells.sort_unstable();
                cells.dedup();
                // A cell the word's line gives is the line's.
                cells.retain(|&c| {
                    let Some(found) = line.and_then(|l| self.line_cell(l, c)) else {
                        return p.is_some();
                    };
                    listed.extend(u16::try_from(c).ok().filter(|_| gives(&found, c)));
                    false
                });
                if cells.is_empty() {
                    continue;
                }
                let at = p.map(usize::from);
                let Some(inf) = readings
                    .iter()
                    .find(|i| Some(i.reading.value.index()) == at)
                else {
                    continue;
                };
                let classes = lemma
                    .as_ref()
                    .map(|lemma| self.accent_classes(lemma, inf, &cells))
                    .unwrap_or_default();
                let built = tables.entry(p).or_insert_with(|| {
                    let pre = p
                        .and_then(|i| index.patterns.get(usize::from(i)))
                        .map(Vec::as_slice);
                    self.built_with_patterns(inf.paradigm, pre)
                });
                built.cells.clear();
                let (mut mass, mut verified) = (0.0, Vec::new());
                // Each cell built forward: how likely it gives the form.
                for c in cells {
                    let mut q = 0.0;
                    for (forms, r) in self.build_ref(&inf.stems, k, &[], c, built) {
                        // Any spelling, stressed as the first is (as built).
                        let Some((f, end)) = forms.first() else {
                            continue;
                        };
                        if !forms.iter().any(|(f, _)| o.key_eq(f, &key)) {
                            continue;
                        }
                        let placed = |s| {
                            let at = self.stresses(inf.reading.value, &classes, c, f, *end);
                            at.iter().filter(|e| e.0 == Some(s)).map(|e| e.1).sum()
                        };
                        q += *r * stress.map_or(1.0, placed);
                    }
                    if let (true, Ok(c)) = (q > 0.0, u16::try_from(c)) {
                        mass += q;
                        verified.push(c);
                    }
                }
                if verified.is_empty() {
                    continue;
                }
                #[allow(clippy::cast_precision_loss)]
                let probability = weight * inf.reading.probability * mass / verified.len() as f32;
                let evidence = inf.reading.evidence();
                found.push(Analysis {
                    lemma: word.to_string(),
                    paradigm: p,
                    name: inf.paradigm.name.as_ref(),
                    cells: verified,
                    probability,
                    status: inf.reading.status,
                    evidence,
                });
            }
            listed.sort_unstable();
            listed.dedup();
            if !listed.is_empty() {
                found.push(Analysis {
                    lemma: word.to_string(),
                    paradigm: None,
                    name: "",
                    cells: listed,
                    probability: 1.0,
                    status: Status::Listed,
                    evidence: None,
                });
            }
        }
        ranked(found, limit)
    }

    /// The words, paradigms and cells the endings of `index` say may give
    /// the form `letters`, added to `words`; and those of the forms a
    /// relation tells it from, of the cells they come from, the nearest
    /// first ([`STEPS`] such forms at most).
    fn propose(&self, index: &Index<'_>, letters: &str, words: &mut Words) {
        let record = |words: &mut Words, word: &str, p: Option<u16>, cell: u16| {
            let entry = if self.orthography.folded.is_empty() && self.orthography.dropped.is_empty()
            {
                if let Some(entry) = words.get_mut(word) {
                    entry
                } else {
                    words.entry(word.to_string()).or_default()
                }
            } else {
                words.entry(self.orthography.key(word)).or_default()
            };
            if p.is_some() || entry.0.is_empty() {
                entry.0.clear();
                entry.0.push_str(word);
            }
            entry.1.entry(p).or_default().push(cell);
        };
        let (found, told) = self.read_back(index, letters, None);
        for (word, p, cell) in &found {
            record(words, word, *p, *cell);
        }
        if told.is_empty() {
            return;
        }
        // Each form, the cell it is of, and the one it is said of; each form
        // of a cell read once (the root counts as 1).
        let mut queue = std::collections::VecDeque::new();
        let (mut read, mut queued) = (BTreeMap::new(), std::collections::BTreeSet::new());
        let norm_source = |s: String| {
            if self.orthography.dropped.is_empty() {
                s
            } else {
                self.orthography.strip_precomposed_dropped(&s)
            }
        };
        for (cell, source, s) in told {
            let next = (norm_source(source), s, cell);
            if queued.insert(next.clone()) {
                queue.push_back(next);
            }
        }
        while let Some((letters, of, says)) = queue.pop_front() {
            let steps = 1 + read.len();
            let entry = read.entry((letters.clone(), of));
            let (found, told) = match entry {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(_) if steps >= STEPS => continue,
                std::collections::btree_map::Entry::Vacant(e) => {
                    e.insert(self.read_back(index, &letters, Some(of)))
                }
            };
            for (word, p, _) in found.iter() {
                record(words, word, *p, says);
            }
            for (_, source, s) in told.iter() {
                let next = (norm_source(source.clone()), *s, says);
                if queued.insert(next.clone()) {
                    queue.push_back(next);
                }
            }
        }
    }

    /// The words the endings of `index` bind the form `letters` (of cell
    /// `of`, or any) to: `(word, paradigm, cell)`, `None` for a listed form;
    /// and the forms the relations tell it from: `(cell, form, its cell)`.
    #[allow(clippy::type_complexity)]
    fn read_back(
        &self,
        index: &Index<'_>,
        letters: &str,
        of: Option<u16>,
    ) -> (Vec<(String, Option<u16>, u16)>, Vec<(u16, String, u16)>) {
        let o = &self.orthography;
        let chars: Vec<char> = letters.chars().collect();
        let key = o.key(letters);
        let backwards: Vec<char> = key.chars().rev().collect();
        let mut ends = Vec::new();
        if !index.endings.is_empty() {
            let max_cells = self.cells.min(usize::from(u16::MAX) + 1);
            let cells = of.map_or(0..max_cells, |s| s.into()..usize::from(s) + 1);
            for cell in cells {
                if let Some(&(from, to)) = index.cell_ranges.get(cell)
                    && from < to
                {
                    matching(
                        index.endings.get(from..to).unwrap_or_default(),
                        &backwards,
                        0,
                        &mut ends,
                    );
                }
            }
        }
        // A form a word lists, of the cell others are told from.
        let listed = of.iter().flat_map(|&s| listing(index, &key, Some(s)));
        let mut found: Vec<_> = listed.map(|e| (e.1.to_string(), None, e.2)).collect();
        let mut told = Vec::new();
        let mut last_rel_cell: Option<u16> = None;
        let mut bound_cache: BTreeMap<(u16, &str, &str, usize), Option<String>> = BTreeMap::new();
        let mut form_buf = String::with_capacity(letters.len() + 8);
        for e in ends {
            let EndingKind::Paradigm {
                paradigm,
                pattern: v,
                ending: end,
            } = &e.kind
            else {
                // `ends` is emitted in cell order; each relation cell's changes
                // need only run once per `read_back` call.
                if last_rel_cell == Some(e.cell) {
                    continue;
                }
                last_rel_cell = Some(e.cell);
                let Some(r) = self.relation(e.cell.into()) else {
                    continue;
                };
                for source in
                    self.changing(r)
                        .sources_with(o, letters, self.smoothing, self.laws.as_ref())
                {
                    told.extend(r.from.iter().map(|&s| (e.cell, source.clone(), s)));
                }
                continue;
            };
            // The paradigm's lemma on the stems the pattern finds (memoized
            // across syncretic cells sharing the same bind recipe).
            let recipe = (*paradigm, v.as_str(), end.as_str(), e.letters.len());
            let word = bound_cache.entry(recipe).or_insert_with(|| {
                let n = chars.len().checked_sub(e.letters.len())?;
                form_buf.clear();
                form_buf.extend(chars.get(..n)?.iter().copied());
                form_buf.push_str(end);
                let stems =
                    o.bind_pattern(v, &form_buf, |a, b| a == b || o.fold(a) == o.fold(b))?;
                let lemma = self.paradigms.get(usize::from(*paradigm))?.lemma.as_ref();
                let filled = pattern::fill(pattern::variants(lemma).next()?, &stems);
                Some(if o.dropped.is_empty() {
                    filled
                } else {
                    o.strip_precomposed_dropped(&filled)
                })
            });
            found.extend(word.as_ref().map(|w| (w.clone(), Some(*paradigm), e.cell)));
        }
        (found, told)
    }
}

/// The entries of `index` listing the form looked up as `key` (in `cell`).
fn listing<'i, 'g>(
    index: &'i Index<'g>,
    key: &str,
    cell: Option<u16>,
) -> Vec<&'i (String, &'g str, u16)> {
    let at = index.reverse.partition_point(|e| e.0.as_str() < key);
    let hits = index.reverse.get(at..).unwrap_or_default().iter();
    hits.take_while(|e| e.0 == key)
        .filter(|e| cell.is_none_or(|c| c == e.2))
        .collect()
}

/// A pattern's ending: what it writes after its last stem piece.
fn ending(pattern: &str) -> &str {
    let end = pattern.rsplit('~').next().unwrap_or(pattern);
    end.trim_end_matches(pattern::ALTERNATES)
}

/// The endings of `endings` (sorted, beginning with `word`'s first `depth`
/// letters) that `word` (backwards) begins with, added to `out`: a sorted
/// list read as a trie.
fn matching<'i>(endings: &'i [Ending], word: &[char], depth: usize, out: &mut Vec<&'i Ending>) {
    let ended = endings.partition_point(|e| e.letters.len() <= depth);
    let Some((done, longer)) = endings.split_at_checked(ended) else {
        return;
    };
    out.extend(done);
    let Some(&letter) = word.get(depth) else {
        return;
    };
    let at = |l: char, or: bool| {
        longer.partition_point(|e| {
            e.letters
                .get(depth)
                .is_some_and(|&x| x < l || (or && x == l))
        })
    };
    for want in [ANY, letter]
        .into_iter()
        .take(1 + usize::from(letter != ANY))
    {
        if let Some(those) = longer
            .get(at(want, false)..at(want, true))
            .filter(|t| !t.is_empty())
        {
            matching(those, word, depth + 1, out);
        }
    }
}

/// `found` made to sum to one, likeliest first: the listed readings and the
/// `limit` likeliest others.
fn ranked(mut found: Vec<Analysis<'_>>, limit: usize) -> Analyses<'_> {
    found.retain(|a| a.probability > 0.0);
    let total: f32 = found.iter().map(|a| a.probability).sum();
    found.iter_mut().for_each(|a| a.probability /= total);
    found.retain(|a| a.probability > 0.0 && a.probability.is_finite());
    let order = |a: &Analysis<'_>, b: &Analysis<'_>| {
        (b.probability.total_cmp(&a.probability))
            .then_with(|| (&a.lemma, a.paradigm).cmp(&(&b.lemma, b.paradigm)))
    };
    found.sort_by(order);
    let (mut kept, mut rest) = (0, 0.0);
    found.retain(|a| {
        let listed = a.status == Status::Listed;
        let keep = listed || kept < limit;
        kept += usize::from(keep && !listed);
        rest += if keep { 0.0 } else { a.probability };
        keep
    });
    Analyses {
        readings: found,
        rest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Analyze, Irregular, Known, Orthography, Paradigm, Relation, Stress, choice};
    use std::borrow::Cow::{Borrowed, Owned};

    /// Nouns like `река` (`~а`, its plural its genitive) and `стол` (`~`):
    /// nominative, nominative plural, genitive, an accusative that is the
    /// genitive, instrumental; `к+ы` is written `к+и`; `человек` and `люд`
    /// list `люди` (`человек` its genitive `людей` too, the accusative's as
    /// well); `стол` is listed under its paradigm.
    fn grammar() -> Grammar<'static, u8> {
        let paradigm = |name: &'static str, lemma: &'static str, table: &'static str| Paradigm {
            name: Borrowed(name),
            words: 10,
            lemma: Borrowed(lemma),
            parent: None,
            inherent: Borrowed(&[]),
            table: Borrowed(table),
            stems: Borrowed(""),
            reads: None,
            affix: None,
        };
        let law = [sound_law::Rule::new("law0", "к+ы", "к+и")];
        let listed = |w: &str, c, f: &str| (w.to_string(), c, f.to_string());
        Grammar {
            orthography: Orthography {
                case: Some(&[]),
                vowels: "аеиоуыя",
                ..Orthography::default()
            },
            paradigms: Owned(vec![
                paradigm("река", "~а", "~а\t~ы\t~ы\t=\t~ой\t"),
                paradigm("стол", "~", "~\t~ы\t~а\t=\t~ом\t"),
            ]),
            paradigm: choice! {
                rules { "" => [1 60, 0 40], "а" => [0 50, 1 1] } listed { 1 => ["#стол"] }
            },
            relations: Owned(vec![Relation {
                cell: 3,
                from: Borrowed(&[2]),
                changes: Borrowed(&[]),
                change: None,
                listed: true,
                analogy: None,
            }]),
            laws: sound_law::RuleSet::new(&[], &law).compile().ok(),
            irregular: Irregular::new(
                &[
                    listed("человек", 1, "люди"),
                    listed("человек", 2, "людей"),
                    listed("люд", 1, "люди"),
                ],
                &[],
            ),
            ..Grammar::bare(5)
        }
    }

    /// [`grammar`] accented: the nominative plural on the stem, the rest on
    /// the ending; `человек` lists `лю́ди`, `ребенок` the plural stem `дет`.
    fn accented() -> Grammar<'static, u8> {
        let g = grammar();
        let stem = |w: &str, s: &str| (w.into(), "pl".into(), s.into(), "люд".into());
        Grammar {
            orthography: Orthography {
                vowels: "аеиоуыяю",
                stress_marks: "\u{301}",
                ..g.orthography
            },
            accent: Some(crate::Accent {
                patterns: Owned(vec![crate::AccentPattern {
                    name: Borrowed("a"),
                    words: 1,
                    parent: None,
                    places: Borrowed("Ending\tStem\tEnding\tEnding\tEnding\t"),
                }]),
                classes: Owned(vec![crate::StressClass {
                    name: Borrowed("a"),
                    pattern: 0,
                    vowel: Some(1),
                    words: 1,
                }]),
                class: choice! { rules { "" => [0 1] } listed {} },
                circumflex: Borrowed(&[]),
                long_finals: Borrowed(&[]),
            }),
            slots: Owned(vec![crate::Slot {
                name: Borrowed("pl"),
                cells: Borrowed(&[1, 2]),
            }]),
            tables: Owned(vec![crate::EndingTable {
                name: Borrowed("люд"),
                words: 1,
                slot: 0,
                table: Borrowed("~и\t~ей\t"),
            }]),
            irregular: Irregular::new(
                &[("человек".into(), 1, "лю́ди".into())],
                &[stem("ребенок", "дет")],
            ),
            ..g
        }
    }

    /// `surface`'s readings, each productive one's cells checked to give it
    /// built forward in its paradigm, and the readings found again alike,
    /// through `&dyn Analyze` too.
    fn analyze<'g>(g: &'g Grammar<'static, u8>, surface: &str, limit: usize) -> Analyses<'g> {
        let (index, d) = (g.index(), g as &dyn Analyze);
        let a = g.analyze(&index, surface, limit);
        assert_eq!(a, d.analyze(&d.index(), surface, limit), "{surface}");
        let key = |w: &str| g.orthography.key(&g.orthography.read(w).letters);
        for r in a.readings.iter().filter(|r| r.paradigm.is_some()) {
            let built = g.built_as(&r.lemma, r.paradigm.map_or(0, usize::from));
            let gives = |c: &u16| {
                built[usize::from(*c)]
                    .iter()
                    .any(|f| key(f) == key(surface))
            };
            assert!(r.cells.iter().all(gives), "{surface}: {r:?}");
        }
        a
    }

    #[test]
    fn every_form_built_reads_back_as_its_word_and_cell() {
        let g = grammar();
        for (lemma, p) in [("рука", 0), ("река", 0), ("стол", 1), ("кот", 1)] {
            for (c, forms) in g.built_as(lemma, p).iter().enumerate() {
                let a = analyze(&g, &forms[0], 100);
                let of = |r: &Analysis<'_>| r.lemma == lemma && r.paradigm == Some(p as u16);
                assert!(
                    a.readings
                        .iter()
                        .any(|r| of(r) && r.cells.contains(&(c as u16))),
                    "{forms:?}"
                );
            }
        }
        // Through the law, `руки` is `рука`'s; `рукы` before it is nobody's.
        let hand = |a: Analyses<'_>| {
            a.readings
                .into_iter()
                .find(|r| r.lemma == "рука")
                .map(|r| r.cells)
        };
        assert_eq!(hand(analyze(&g, "руки", 100)), Some(vec![1, 2, 3]));
        assert_eq!(hand(analyze(&g, "рукы", 100)), None);
    }

    #[test]
    fn syncretic_cells_are_one_reading_and_homographs_and_listings_are_others() {
        let g = grammar();
        let cells = |a: &Analyses<'_>, lemma, p| -> Vec<Vec<u16>> {
            let of = a
                .readings
                .iter()
                .filter(|r| r.lemma == lemma && r.paradigm == p);
            of.map(|r| r.cells.clone()).collect()
        };
        let a = analyze(&g, "лампы", 100);
        assert_eq!(cells(&a, "лампа", Some(0)), [vec![1, 2, 3]]);
        assert_eq!(cells(&a, "ламп", Some(1)), [vec![1]]);
        assert_eq!(cells(&a, "лампы", Some(1)), [vec![0]]);
        // Every listing, whatever the limit.
        for limit in [0, 1] {
            let a = analyze(&g, "люди", limit);
            assert_eq!(cells(&a, "человек", None), [vec![1]]);
            assert_eq!(cells(&a, "люд", None), [vec![1]]);
            assert!(
                a.readings
                    .iter()
                    .all(|r| (r.status == Status::Listed) == r.paradigm.is_none())
            );
            assert_eq!(
                a.readings.iter().filter(|r| r.paradigm.is_some()).count(),
                limit
            );
            assert_eq!(a.rest > 0.0, limit == 0);
        }
    }

    #[test]
    fn readings_are_a_distribution_the_same_each_time_whatever_is_typed() {
        let g = grammar();
        for surface in [
            "руки",
            "лампы",
            "люди",
            "столом",
            "ыыы",
            "a b",
            "ἵ",
            "",
            "-",
            "\u{301}",
        ] {
            for limit in [0, 1, 2, 100] {
                let a = analyze(&g, surface, limit);
                assert_eq!(a, analyze(&g, surface, limit), "{surface}");
                let total: f32 = a.readings.iter().map(|r| r.probability).sum::<f32>() + a.rest;
                assert!(
                    (a.readings.is_empty() && a.rest == 0.0) || (total - 1.0).abs() < 1e-4,
                    "{surface}: {total}"
                );
                assert!(
                    a.readings
                        .windows(2)
                        .all(|r| r[0].probability >= r[1].probability)
                );
                for r in &a.readings {
                    assert!(
                        r.probability > 0.0 && r.probability <= 1.0,
                        "{surface}: {r:?}"
                    );
                    assert!(!r.cells.is_empty() && r.cells.windows(2).all(|c| c[0] < c[1]));
                }
            }
        }
        for nothing in ["", "-", "\u{301}"] {
            assert_eq!(analyze(&g, nothing, 5), Analyses::default());
        }
        // Every reading left out: all of it the rest.
        let a = analyze(&g, "лампы", 0);
        assert!(a.readings.is_empty() && (a.rest - 1.0).abs() < 1e-4);
    }

    #[test]
    fn a_word_listed_under_its_paradigm_or_by_a_copied_form_is_read_whatever_the_limit() {
        let g = grammar();
        let a = analyze(&g, "столом", 0);
        let table = a.readings.iter().find(|r| r.lemma == "стол");
        assert!(
            table.is_some_and(|r| r.status == Status::Listed && r.paradigm == Some(1)),
            "{a:?}"
        );
        // The accusative is the genitive `человек` lists, as built forward.
        assert_eq!(
            g.candidates("человек", 3, &Known::default())[0].form,
            "людей"
        );
        let a = analyze(&g, "людей", 0);
        let listed = a.readings.iter().find(|r| r.lemma == "человек");
        assert_eq!(listed.map(|r| r.cells.clone()), Some(vec![2, 3]), "{a:?}");
    }

    #[test]
    fn a_typed_accent_reads_back_only_where_the_form_has_it() {
        let g = accented();
        let o = &g.orthography;
        let of = |form: &str, lemma: &str, cell: u16| {
            let a = analyze(&g, form, usize::MAX);
            let mut of = a.readings.iter().filter(|r| r.cells.contains(&cell));
            of.find(|r| r.lemma == lemma).map(|r| r.status)
        };
        // A listed form; forms built on a listed stem, and told from those;
        // forms built by rule, one cell's accent another's not (`лампа`).
        for (lemma, cell) in [
            ("человек", 1),
            ("ребенок", 1),
            ("ребенок", 2),
            ("ребенок", 3),
            ("кот", 4),
            ("лампа", 1),
            ("лампа", 2),
        ] {
            let form = &g.candidates(lemma, cell.into(), &Known::default())[0].form;
            let written = o.read(form);
            let s = written.stress.map(|s| Stress {
                vowel: 1 - s.vowel,
                ..s
            });
            let elsewhere = o.write(&written.letters, Some(s.expect(form)), written.casing);
            let listed = lemma != "кот" && lemma != "лампа";
            let status = of(form, lemma, cell).map(|s| s == Status::Listed);
            assert_eq!(status, Some(listed), "{form}");
            assert_eq!(of(&elsewhere, lemma, cell), None, "{elsewhere}");
        }
        let both = |c: usize| g.candidates("лампа", c, &Known::default())[0].form.clone();
        assert_ne!(both(1), both(2));
        assert_eq!(of(&both(1), "лампа", 2), None);
    }

    #[test]
    fn index_caps_cell_allocation_and_handles_out_of_range_relation_sources() {
        // An empty grammar and a 1-paradigm grammar with `usize::MAX` cells
        // must both cap allocations and root traversal to representable cells.
        let huge_empty: Grammar<'static, u8> = Grammar::bare(usize::MAX);
        let idx = huge_empty.index();
        assert!(huge_empty.analyze(&idx, "cat", 4).readings.is_empty());

        let p = |table: &'static str| Paradigm {
            name: Borrowed("p"),
            words: 10,
            lemma: Borrowed("~"),
            parent: None,
            inherent: Borrowed(&[]),
            table: Borrowed(table),
            stems: Borrowed(""),
            reads: None,
            affix: None,
        };
        let huge_one: Grammar<'static, u8> = Grammar {
            paradigms: Owned(vec![p("~\t~s")]),
            ..Grammar::bare(usize::MAX)
        };
        let idx = huge_one.index();
        assert!(
            huge_one
                .analyze(&idx, "cats", 4)
                .readings
                .iter()
                .any(|r| r.lemma == "cat" && r.cells == vec![1])
        );
        let chained: Grammar<'static, u8> = Grammar {
            paradigms: Owned(vec![p("~\t=")]),
            relations: Owned(vec![
                Relation {
                    cell: 1,
                    from: Borrowed(&[2]),
                    changes: Borrowed(&[(Borrowed("~s"), Borrowed("~ed"))]),
                    change: Some(choice! { rules { "" => [0 10] } listed {} }),
                    listed: true,
                    analogy: None,
                },
                Relation {
                    cell: 2,
                    from: Borrowed(&[0]),
                    changes: Borrowed(&[(Borrowed("~"), Borrowed("~s"))]),
                    change: Some(choice! { rules { "" => [0 10] } listed {} }),
                    listed: true,
                    analogy: None,
                },
            ]),
            ..Grammar::bare(2)
        };
        let idx = chained.index();
        let got = chained.analyze(&idx, "cated", 4);
        assert!(
            got.readings
                .iter()
                .any(|r| r.lemma == "cat" && r.paradigm == Some(0) && r.cells == vec![1]),
            "chained out-of-range relation missed: {got:?}"
        );

        let unchanged: Grammar<'static, u8> = Grammar {
            paradigms: Owned(vec![p("~\t=\t~s")]),
            relations: Owned(vec![Relation {
                cell: 1,
                from: Borrowed(&[2]),
                changes: Borrowed(&[]),
                change: None,
                listed: true,
                analogy: None,
            }]),
            ..Grammar::bare(2)
        };
        let idx = unchanged.index();
        let got = unchanged.analyze(&idx, "cats", 4);
        assert!(
            got.readings
                .iter()
                .any(|r| r.lemma == "cat" && r.paradigm == Some(0) && r.cells == vec![1]),
            "unchanged out-of-range relation missed: {got:?}"
        );
    }

    #[test]
    fn index_cache_bounds_entries_and_preserves_evidence() {
        let g = grammar();
        let idx = g.index();
        // Rule-decided word: cache hit reconstructs identical `Evidence`.
        let first = g.analyze(&idx, "реки", 4);
        let second = g.analyze(&idx, "реки", 4);
        assert_eq!(first, second);
        assert!(first.readings.iter().any(|r| r.evidence.is_some()));

        // Oversized surface is analyzed but never retained in the cache.
        let long = "а".repeat(ANALYZE_CACHE_MAX_BYTES + 1);
        let _ = g.analyze(&idx, &long, 4);
        assert!(!idx.cache.lock().expect("lock").contains_key(&long));

        // Distinct limits on one surface replace rather than growing the map.
        for limit in 0..=8 {
            let _ = g.analyze(&idx, "-", limit);
        }
        assert!(idx.cache.lock().expect("lock").contains_key("-"));

        // Distinct surfaces are capped at ANALYZE_CACHE_LIMIT.
        for i in 0..=ANALYZE_CACHE_LIMIT {
            let s = format!("-{i}");
            let _ = g.analyze(&idx, &s, 4);
        }
        assert_eq!(idx.cache.lock().expect("lock").len(), ANALYZE_CACHE_LIMIT);
    }

    #[test]
    fn built_listed_forms_with_precomposed_dropped_marks_analyze_consistently() {
        // Mirrors Latin `coniux` whose checked-in stem builds `coniŭx` while
        // `Orthography::read` strips precomposed breves (`\u{306}`).
        let latin_mini = Orthography {
            case: Some(&[]),
            vowels: "aeiouyāēīōūȳ",
            dropped: "\u{306}\u{304}",
            folded: &[('ā', 'a'), ('ē', 'e'), ('ī', 'i'), ('ō', 'o'), ('ū', 'u')],
            ..Orthography::default()
        };
        let g: Grammar<'static, u8> = Grammar {
            orthography: latin_mini,
            slots: Borrowed(&[crate::Slot {
                name: Borrowed("lemma"),
                cells: Borrowed(&[0, 1]),
            }]),
            tables: Borrowed(&[crate::EndingTable {
                name: Borrowed("p0"),
                words: 1,
                slot: 0,
                table: Borrowed("~\t~is"),
            }]),
            irregular: Irregular {
                table: Borrowed("coniux\tlemma\tconiŭx- like p0"),
            },
            paradigms: Owned(vec![
                Paradigm {
                    name: Borrowed("p0"),
                    words: 1,
                    lemma: Borrowed("~"),
                    parent: None,
                    inherent: Borrowed(&[]),
                    table: Borrowed("~\t~is"),
                    stems: Borrowed(""),
                    reads: None,
                    affix: None,
                },
                // Mirrors shipped Latin paradigms containing precomposed breves
                // in prefixes (`ĭā~a` / `Iadera`) and endings (`~ĭus` / `commissōrĭus`).
                Paradigm {
                    name: Borrowed("iadera"),
                    words: 1,
                    lemma: Borrowed("ĭā~a"),
                    parent: None,
                    inherent: Borrowed(&[]),
                    table: Borrowed("ĭā~a\tĭā~ae"),
                    stems: Borrowed(""),
                    reads: None,
                    affix: None,
                },
                Paradigm {
                    name: Borrowed("commissorius"),
                    words: 1,
                    lemma: Borrowed("~ĭus"),
                    parent: None,
                    inherent: Borrowed(&[]),
                    table: Borrowed("~ĭus\t~ĭī"),
                    stems: Borrowed(""),
                    reads: None,
                    affix: None,
                },
            ]),
            relations: Owned(vec![Relation {
                cell: 1,
                from: Borrowed(&[0]),
                changes: Borrowed(&[(Borrowed("~uēsce"), Borrowed("~ŭī"))]),
                change: Some(choice! { rules { "" => [0 10] } listed {} }),
                listed: true,
                analogy: None,
            }]),
            ..Grammar::bare(2)
        };
        let idx = g.index();
        for query in ["coniŭx", "coniux"] {
            let got = g.analyze(&idx, query, 4);
            assert!(
                got.readings
                    .iter()
                    .any(|r| r.lemma == "coniux" && r.cells.contains(&0)),
                "missed {query}: {got:?}"
            );
        }
        for query in ["ĭādera", "iādera", "iadera"] {
            let got = g.analyze(&idx, query, 4);
            assert!(
                got.readings
                    .iter()
                    .any(|r| r.paradigm == Some(1) && r.cells.contains(&0)),
                "missed regular prefix-breve paradigm for {query}: {got:?}"
            );
            // Forward generation and known-form filtering agree on both spellings.
            assert!(
                g.built_as(query, 1)
                    .get(1)
                    .is_some_and(|fs| fs.iter().any(|f| f == "ĭāderae"))
            );
            let known_gen = Known {
                forms: &[(1, "ĭāderae")],
                ..Known::default()
            };
            assert!(
                g.readings(query, &known_gen).iter().any(|r| r.value == 1),
                "known genitive excluded paradigm 1 for {query}"
            );
        }
        for (query, expected_gen) in [
            ("commissōrĭus", "commissōrĭī"),
            ("commissorius", "commissorĭī"),
        ] {
            let got = g.analyze(&idx, query, 4);
            assert!(
                got.readings
                    .iter()
                    .any(|r| r.paradigm == Some(2) && r.cells.contains(&0)),
                "missed regular ending-breve paradigm for {query}: {got:?}"
            );
            assert!(
                g.built_as(query, 2)
                    .get(1)
                    .is_some_and(|fs| fs.iter().any(|f| f == expected_gen)),
                "forward built_as failed for {query}"
            );
        }
        // Relation reverse-binding (`~uēsce → ~ŭī`) and forward application
        // (`~ŭ → ~ī`) both match dropped-mark-stripped inputs.
        let rel_sources = g.relations[0].sources_with(&g.orthography, "consuī", 2.0, None);
        assert_eq!(rel_sources, vec!["consuēsce"]);
        let fwd_rel = Relation {
            cell: 1,
            from: Borrowed(&[0]),
            changes: Borrowed(&[(Borrowed("~ŭ"), Borrowed("~ī"))]),
            change: Some(choice! { rules { "" => [0 10] } listed {} }),
            listed: true,
            analogy: None,
        };
        assert_eq!(
            fwd_rel
                .told_with(&g.orthography, "rosu", 2.0, None)
                .map(|(f, _)| f)
                .as_deref(),
            Some("rosī")
        );
        // Prefix specificity ranks by matched character count, not UTF-8 bytes
        // (`in~` beats `ĭ~` on `inter` even when `ĭ~` has higher rule weight).
        let pref_rel = Relation {
            cell: 1,
            from: Borrowed(&[0]),
            changes: Borrowed(&[
                (Borrowed("ĭ~"), Borrowed("short~")),
                (Borrowed("in~"), Borrowed("long~")),
            ]),
            change: Some(choice! { rules { "" => [0 90, 1 10] } listed {} }),
            listed: true,
            analogy: None,
        };
        assert_eq!(
            pref_rel
                .told_with(&g.orthography, "inter", 2.0, None)
                .map(|(f, _)| f)
                .as_deref(),
            Some("longter")
        );
        // Two-piece outer grouping normalizes dropped marks so `ĭ~a~` and
        // `i~b~` share one group and the rightmost change (`b`) wins.
        let two_rel = Relation {
            cell: 1,
            from: Borrowed(&[0]),
            changes: Borrowed(&[
                (Borrowed("ĭ~a~"), Borrowed("ĭ~A~")),
                (Borrowed("i~b~"), Borrowed("i~B~")),
            ]),
            change: Some(choice! { rules { "" => [0 90, 1 10] } listed {} }),
            listed: true,
            analogy: None,
        };
        assert_eq!(
            two_rel
                .told_with(&g.orthography, "ixaybz", 2.0, None)
                .map(|(f, _)| f)
                .as_deref(),
            Some("ixayBz")
        );
        // Supplied principal part fixes a breve-marked stem (`stem_of`).
        assert_eq!(
            crate::stems::stem_of(&g.orthography, "ĭā~ae", "iādertae", "iādera", None).as_deref(),
            Some("dert")
        );
        // Multi-hop sources_with: `~ēs → ~u` + `~ŭ → ~a` on `rosa` (`sources`
        // normalizes both `again` and `form` when round-tripping).
        let hop_rel = Relation {
            cell: 1,
            from: Borrowed(&[0]),
            changes: Borrowed(&[
                (Borrowed("~ēs"), Borrowed("~u")),
                (Borrowed("~ŭ"), Borrowed("~a")),
            ]),
            change: Some(choice! { rules { "" => [1 10] } listed {} }),
            listed: true,
            analogy: None,
        };
        assert_eq!(
            hop_rel.sources_with(&g.orthography, "rosa", 2.0, None),
            vec!["rosŭ"]
        );
        // Listed relation exceptions keyed with a precomposed dropped mark
        // (`rŏsa`) still apply when the caller supplies the read form `rosa`.
        let exc_rel = Relation {
            cell: 1,
            from: Borrowed(&[0]),
            changes: Borrowed(&[
                (Borrowed("~a"), Borrowed("~ae")),
                (Borrowed("~a"), Borrowed("~ārum")),
            ]),
            change: Some(choice! { rules { "" => [0 90] } listed { 1 => ["rŏsa"] } }),
            listed: true,
            analogy: None,
        };
        assert_eq!(
            exc_rel
                .told_with(&g.orthography, "rosa", 2.0, None)
                .map(|(f, _)| f)
                .as_deref(),
            Some("rosārum")
        );
        // Paradigm selection groups two-piece patterns after stripping
        // dropped marks (`ĭ~a~s` and `i~b~s` share one group; closer `b` wins).
        let group_g: Grammar<'static, u8> = Grammar {
            orthography: g.orthography,
            paradigms: Owned(vec![
                Paradigm {
                    name: Borrowed("left"),
                    words: 90,
                    lemma: Borrowed("ĭ~a~s"),
                    parent: None,
                    inherent: Borrowed(&[]),
                    table: Borrowed("ĭ~a~s\tĭ~A~s"),
                    stems: Borrowed(""),
                    reads: None,
                    affix: None,
                },
                Paradigm {
                    name: Borrowed("right"),
                    words: 10,
                    lemma: Borrowed("i~b~s"),
                    parent: None,
                    inherent: Borrowed(&[]),
                    table: Borrowed("i~b~s\ti~B~s"),
                    stems: Borrowed(""),
                    reads: None,
                    affix: None,
                },
            ]),
            paradigm: choice! { rules { "" => [0 90, 1 10] } listed {} },
            ..Grammar::bare(2)
        };
        let group_readings = group_g.readings("ixaybzs", &Known::default());
        assert_eq!(
            group_readings.first().map(|r| r.value),
            Some(1),
            "rightmost pattern `i~b~s` should beat `ĭ~a~s`: {group_readings:?}"
        );
        // Empty `folded` with non-empty `dropped` (Russian `ѐ` -> `е`) still
        // keys `propose` through `Orthography::key` so listed overrides apply,
        // and cluster-reducing patterns (`~ѐ\u{308}` -> `~ё`) bind, build, and
        // reverse-analyze their own literal spelling.
        let ru_grave: Grammar<'static, u8> = Grammar {
            orthography: Orthography {
                case: Some(&[]),
                vowels: "аеёиоуыэюя",
                stress_marks: "\u{301}",
                dropped: "\u{301}\u{300}",
                ..Orthography::default()
            },
            paradigms: Owned(vec![
                Paradigm {
                    name: Borrowed("ru0"),
                    words: 1,
                    lemma: Borrowed("сѐве~"),
                    parent: None,
                    inherent: Borrowed(&[]),
                    table: Borrowed("сѐве~\tсѐве~е"),
                    stems: Borrowed(""),
                    reads: None,
                    affix: None,
                },
                Paradigm {
                    name: Borrowed("ru1"),
                    words: 1,
                    lemma: Borrowed("~ѐ\u{308}"),
                    parent: None,
                    inherent: Borrowed(&[]),
                    table: Borrowed("~ѐ\u{308}\t~ѐ\u{308}м"),
                    stems: Borrowed(""),
                    reads: None,
                    affix: None,
                },
            ]),
            paradigm: choice! { rules { "" => [0 1, 1 1] } listed {} },
            irregular: Irregular::new(&[("север".into(), 1, "северу".into())], &[]),
            ..Grammar::bare(2)
        };
        let ru_idx = ru_grave.index();
        assert!(
            ru_grave
                .analyze(&ru_idx, "севеке", 4)
                .readings
                .iter()
                .any(|r| r.paradigm == Some(0) && r.cells.contains(&1)),
            "unlisted stem should analyze through paradigm 0"
        );
        let ru_got = ru_grave.analyze(&ru_idx, "севере", 4);
        assert!(
            !ru_got
                .readings
                .iter()
                .any(|r| ru_grave.orthography.key(&r.lemma) == "север" && r.cells.contains(&1)),
            "override should suppress regular cell 1 for север: {ru_got:?}"
        );
        for query in ["всѐ\u{308}", "всё"] {
            assert!(
                ru_grave
                    .built_as(query, 1)
                    .get(1)
                    .is_some_and(|fs| fs.iter().any(|f| f == "всѐ\u{308}м")),
                "cluster-normalized pattern `~ѐ\\u{{308}}` failed to build for {query}"
            );
            for surface in ["всём", "всѐ\u{308}м"] {
                let analyzed = ru_grave.analyze(&ru_idx, surface, 4);
                assert!(
                    analyzed
                        .readings
                        .iter()
                        .any(|r| r.paradigm == Some(1) && r.cells.contains(&1)),
                    "cluster-normalized pattern `~ѐ\\u{{308}}` failed to analyze {surface}: {analyzed:?}"
                );
            }
        }
    }
}
