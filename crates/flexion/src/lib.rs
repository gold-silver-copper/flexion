#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

#[cfg(feature = "research")]
pub mod derivation;

#[cfg(test)]
mod test_observation;

macro_rules! observe {
    ($($args:tt)*) => {
        #[cfg(test)]
        crate::test_observation::record(format_args!($($args)*));
    };
}

macro_rules! trace {
    ($event:expr) => {
        #[cfg(feature = "research")]
        {
            $crate::derivation::event(|| $event);
        }
    };
}

mod analysis;
mod choice;
mod grammar;
mod orthography;
mod paradigm;
pub mod pattern;
mod stems;
mod stress;

pub use analysis::{Analyses, Analysis, Analyzer, Index};
pub use choice::{
    BaseTable, Choice, Cue, CueKind, DISCOUNT, RELATIVE_SEP, Reading, Rule, Side, Status, blend,
    by_ending, min_relative_stem, project_cue, relative_hash, tolerates,
};
#[doc(hidden)]
pub use flexion_macros::listed as __listed;
pub use grammar::{
    Compound, FRONT_LETTERS, Grammar, Heads, Invalid, Irregular, Known, ListedStem, MARK_AFTER,
    MARK_AT, MARK_BEFORE, MIN_PREFIXED_STEM, Marks, Placement, Prefix, PrefixCounts, Prefixes,
    READINGS, Root, Roots, Separation, Sharpness, Trust, WORD_END, restore, restore_without_start,
    sharpen,
};
pub use orthography::{Casing, Orthography, Recension, Stress, Written};
pub use paradigm::{Affix, DERIVED, Form, Paradigm, Relation, Space};
pub use sound_law;
#[doc(hidden)]
pub use sound_law_macros::compiled as __compiled_laws;

/// Sound laws in `sound_law`'s notation (the body
/// [`sound_law::sound_laws!`] reads), compiled when the crate that writes
/// them is built: a `sound_law::Program` constant. A law that doesn't
/// compile is a compile error.
///
/// ```
/// const LAWS: flexion::sound_law::Program<'static> = flexion::laws! {
///     classes {}
///     rules {
///         law0: "к+ы" => "к+и";
///     }
/// };
/// assert_eq!(LAWS.apply("рук+ы"), "рук+и");
/// ```
#[macro_export]
macro_rules! laws {
    ($($body:tt)*) => {
        $crate::__compiled_laws!($crate::sound_law; $($body)*)
    };
}

/// The value a checked constructor ([`Trust::new`], [`Sharpness::new`],
/// [`PrefixCounts::new`]) gives, worked out when the crate is built: a value it
/// refuses is a compile error, never a panic at run time (the constructors
/// show it in use):
///
/// ```compile_fail
/// // 9 + 9 of 10 words.
/// const AUS: flexion::PrefixCounts = flexion::valid!(flexion::PrefixCounts::new(9, 9, 10));
/// ```
///
/// A value known only at run time is no constant, so it is refused too:
///
/// ```compile_fail
/// fn sharpness(power: f32) -> flexion::Sharpness {
///     flexion::valid!(flexion::Sharpness::new(power))
/// }
/// ```
#[macro_export]
macro_rules! valid {
    ($value:expr) => {
        const {
            #[allow(clippy::panic)]
            let value = match $value {
                ::core::result::Result::Ok(value) => value,
                ::core::result::Result::Err(invalid) => ::core::panic!("{}", invalid.message()),
            };
            value
        }
    };
}

pub use stems::{EndingTable, LIKE, Slot, compose, factor, join as join_stem_ending};
pub use stress::{
    Accent, AccentPattern, Finals, Place, Prosody, StressClass, Syllable, place as stress_place,
    position as stress_position, positions as stress_positions, tag as stress_tag,
};

use std::fmt;

/// A value a [`Choice`] gives: a paradigm, a stress pattern, a vowel.
/// Generated crates use their own enums (`Declension::Книга`); the trainer
/// uses plain numbers.
pub trait Label: Copy + Eq + fmt::Debug + 'static {
    /// The value's place in its grammar's table.
    fn index(self) -> usize;
    /// The value at a place in the table.
    fn from_index(index: usize) -> Option<Self>;
}

impl Label for u8 {
    fn index(self) -> usize {
        usize::from(self)
    }
    fn from_index(index: usize) -> Option<Self> {
        u8::try_from(index).ok()
    }
}

/// A letter: what [`Grammar::marks`](crate::Grammar::marks) gives.
impl Label for char {
    fn index(self) -> usize {
        self as usize
    }
    fn from_index(index: usize) -> Option<Self> {
        u32::try_from(index).ok().and_then(char::from_u32)
    }
}

impl Label for u16 {
    fn index(self) -> usize {
        usize::from(self)
    }
    fn from_index(index: usize) -> Option<Self> {
        u16::try_from(index).ok()
    }
}

/// A requested cell index is outside a grammar's public cells (`0..cells`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfRange {
    /// The first invalid cell index in the request.
    pub cell: usize,
    /// The grammar's public cell count.
    pub cells: usize,
}

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cell {} is out of range for a grammar with {} cells",
            self.cell, self.cells
        )
    }
}

impl std::error::Error for OutOfRange {}

pub(crate) fn check_cells(cells: &[usize], count: usize) -> Result<(), OutOfRange> {
    for &cell in cells {
        if cell >= count {
            return Err(OutOfRange { cell, cells: count });
        }
    }
    Ok(())
}

/// How a [`Candidate`]'s score should be interpreted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScoreKind {
    /// Produced under [`Known::default()`] (bare headword regime). Trained
    /// grammars calibrate these scores on held-out headwords; handwritten
    /// grammars carry no calibration guarantee.
    Calibrated,
    /// Produced under non-empty [`Known`] (supplied forms, inherent features,
    /// or `full`, including redundant or ignored clues). Ranks candidates only;
    /// do not treat as calibrated probabilities or render as percentages.
    /// Defaults to `Ordinal` so uncalibrated construction fails safe.
    #[default]
    Ordinal,
}

/// One part of speech's grammar, with its label types erased (object-safe).
pub trait Inflect: Sync {
    /// Number of cells in this part of speech.
    fn cells(&self) -> usize;
    /// Candidate forms for `lemma` in `cell` (empty when `cell >= cells()`,
    /// matching [`Grammar::candidates`]).
    fn candidates(&self, lemma: &str, cell: usize, known: &Known<'_>) -> Vec<Candidate<'_>>;
    /// Candidate forms for `lemma` across all cells.
    fn table(&self, lemma: &str, known: &Known<'_>) -> Vec<Vec<Candidate<'_>>>;
    /// Project [`Inflect::table`] in request order, including repeats and
    /// empty lists for out-of-range cells. Do not substitute independent
    /// [`Inflect::candidates`] calls: cyclic derivations can differ.
    fn table_cells(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Vec<Vec<Candidate<'_>>> {
        if cells.is_empty() {
            return Vec::new();
        }
        let table = self.table(lemma, known);
        cells
            .iter()
            .map(|&i| table.get(i).cloned().unwrap_or_default())
            .collect()
    }
    /// The winning form for each requested cell, or `None` for a gap.
    /// Concrete grammars use [`Grammar::table_cells_top1`]'s fast path.
    fn table_cells_top1(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Vec<Option<String>> {
        self.table_cells(lemma, cells, known)
            .into_iter()
            .map(|list| list.into_iter().next().map(|c| c.form))
            .collect()
    }
    /// Checked [`Inflect::candidates`]: returns `Err(OutOfRange)` when
    /// `cell >= self.cells()`, distinguishing an invalid index from a real
    /// linguistic gap (`Ok(vec![])`).
    fn try_candidates(
        &self,
        lemma: &str,
        cell: usize,
        known: &Known<'_>,
    ) -> Result<Vec<Candidate<'_>>, OutOfRange> {
        check_cells(&[cell], self.cells())?;
        Ok(self.candidates(lemma, cell, known))
    }
    /// Checked [`Inflect::table_cells`]: validates every requested index in
    /// order against `self.cells()` before computing.
    fn try_table_cells(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Result<Vec<Vec<Candidate<'_>>>, OutOfRange> {
        check_cells(cells, self.cells())?;
        Ok(self.table_cells(lemma, cells, known))
    }
    /// Checked [`Inflect::table_cells_top1`]: validates every requested index
    /// in order against `self.cells()` before computing, distinguishing an
    /// invalid index (`Err`) from a real linguistic gap (`Ok(vec![None])`).
    fn try_table_cells_top1(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Result<Vec<Option<String>>, OutOfRange> {
        check_cells(cells, self.cells())?;
        Ok(self.table_cells_top1(lemma, cells, known))
    }
    /// Total dictionary words the grammar's paradigms were learned from
    /// (saturating at `u32::MAX`).
    fn words(&self) -> u32;
}

impl<P: Label + Sync, A: Label + Sync, F: Label + Sync> Inflect for Grammar<'_, P, A, F> {
    fn cells(&self) -> usize {
        self.cells
    }
    fn candidates(&self, lemma: &str, cell: usize, known: &Known<'_>) -> Vec<Candidate<'_>> {
        Grammar::candidates(self, lemma, cell, known)
    }
    fn table(&self, lemma: &str, known: &Known<'_>) -> Vec<Vec<Candidate<'_>>> {
        Grammar::table(self, lemma, known)
    }
    fn table_cells(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Vec<Vec<Candidate<'_>>> {
        Grammar::table_cells(self, lemma, cells, known)
    }
    fn table_cells_top1(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Vec<Option<String>> {
        Grammar::table_cells_top1(self, lemma, cells, known)
    }
    fn try_candidates(
        &self,
        lemma: &str,
        cell: usize,
        known: &Known<'_>,
    ) -> Result<Vec<Candidate<'_>>, OutOfRange> {
        Grammar::try_candidates(self, lemma, cell, known)
    }
    fn try_table_cells(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Result<Vec<Vec<Candidate<'_>>>, OutOfRange> {
        Grammar::try_table_cells(self, lemma, cells, known)
    }
    fn try_table_cells_top1(
        &self,
        lemma: &str,
        cells: &[usize],
        known: &Known<'_>,
    ) -> Result<Vec<Option<String>>, OutOfRange> {
        Grammar::try_table_cells_top1(self, lemma, cells, known)
    }
    fn words(&self) -> u32 {
        self.paradigms
            .iter()
            .map(|p| p.words)
            .fold(0u32, u32::saturating_add)
    }
}

/// One part of speech's grammar read backwards, its label types erased
/// (object-safe): Layer 2 morphological analysis.
pub trait Analyze: Inflect {
    /// The index [`Analyze::analyze`] reads forms with (see
    /// [`Grammar::index`]): build it once.
    fn index(&self) -> Index<'_>;
    /// The readings of `surface` (see [`Grammar::analyze`]).
    fn analyze(&self, index: &Index<'_>, surface: &str, limit: usize) -> Analyses<'_>;
    /// The key `word` is looked up by: its letters after stripping stress and
    /// [`Orthography::dropped`] marks and applying only the case and letter
    /// pairs configured in [`Orthography::case`] and [`Orthography::folded`]
    /// (for example Russian `вода́` and `вода`, or Latin `ā` and `a`; letters
    /// not listed in `folded`, such as `ё` in the shipped Russian grammar,
    /// stay distinct). By default the word lowercased; a grammar gives its
    /// orthography's key.
    fn key(&self, word: &str) -> String {
        word.to_lowercase()
    }
}

impl<P: Label + Sync, A: Label + Sync, F: Label + Sync> Analyze for Grammar<'_, P, A, F> {
    fn index(&self) -> Index<'_> {
        Grammar::index(self)
    }
    fn analyze(&self, index: &Index<'_>, surface: &str, limit: usize) -> Analyses<'_> {
        Grammar::analyze(self, index, surface, limit)
    }
    fn key(&self, word: &str) -> String {
        self.orthography.key(&self.orthography.read(word).letters)
    }
}

/// One possible form, how likely it is, and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate<'g> {
    /// The form, written as the language writes it (stress marks included).
    pub form: String,
    /// Other forms the same reading allows in the cell (`ня́нею` beside
    /// `ня́ней`).
    pub also: Vec<String>,
    /// How likely this form is, from 0 to 1 under [`ScoreKind::Calibrated`],
    /// or an ordinal ranking score under [`ScoreKind::Ordinal`]. An `f32`: by
    /// rounding, a list's may sum to more than one, at most 4 ulps, and so may
    /// one of them.
    pub probability: f32,
    /// Whether [`Candidate::probability`] belongs to the bare headword
    /// calibrated regime ([`ScoreKind::Calibrated`]) or is an ordinal ranking
    /// score produced under non-empty [`Known`] ([`ScoreKind::Ordinal`]).
    pub score_kind: ScoreKind,
    /// Whether the dictionary lists the word, a productive rule gives it, or
    /// the words like it disagree.
    pub status: Status,
    /// The paradigm, named after its commonest word.
    pub paradigm: &'g str,
    /// The rule that chose the paradigm, when no listing did.
    pub evidence: Option<Evidence<'g>>,
    /// The listed stem it is built on, for a word that lists the stem of the
    /// cell's slot (`paradigm` is then the ending table's name).
    pub stem: Option<&'g str>,
}

/// The evidence behind a rule: of the dictionary's `total` words ending in
/// `ending`, `count` inflect this way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evidence<'g> {
    pub ending: &'g str,
    pub count: u32,
    pub total: u32,
}

impl fmt::Display for Evidence<'_> {
    /// `1203 of 1210 words in -га`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} of {} words", self.count, self.total)?;
        if !self.ending.is_empty() {
            write!(f, " in -{}", self.ending)?;
        }
        Ok(())
    }
}

impl Candidate<'_> {
    /// Returns `Some(self.probability)` when `self.score_kind` is
    /// [`ScoreKind::Calibrated`], or `None` when conditioned evidence makes
    /// the score [`ScoreKind::Ordinal`] only.
    #[must_use]
    pub const fn calibrated_probability(&self) -> Option<f32> {
        match self.score_kind {
            ScoreKind::Calibrated => Some(self.probability),
            ScoreKind::Ordinal => None,
        }
    }
}

impl fmt::Display for Candidate<'_> {
    /// `книги (97%, regular): like книга; 1203 of 1210 words in -га`; a
    /// listed form: `adiūvistī (100%, listed)`; a form built on a listed
    /// stem: `ἤγγειλᾰ (100%, listed): like λυω; stem ἀγγειλ-`. Under
    /// [`ScoreKind::Ordinal`], omits `%` and prints `(ordinal, ...)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.score_kind {
            ScoreKind::Calibrated => write!(
                f,
                "{} ({:.0}%, {})",
                self.form,
                self.probability * 100.0,
                self.status
            )?,
            ScoreKind::Ordinal => write!(f, "{} (ordinal, {})", self.form, self.status)?,
        }
        if !self.paradigm.is_empty() {
            write!(f, ": like {}", self.paradigm)?;
        }
        if let Some(e) = self.evidence {
            write!(f, "; {e}")?;
        }
        if let Some(stem) = self.stem {
            write!(f, "; stem {stem}-")?;
        }
        Ok(())
    }
}

/// A name that names no value of a feature: `"ablative".parse::<Case>()`
/// in a language without an ablative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownValue {
    /// The feature, `Case`.
    pub feature: &'static str,
    /// The name given.
    pub name: String,
}

impl fmt::Display for UnknownValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no {} is called {:?}", self.feature, self.name)
    }
}

impl std::error::Error for UnknownValue {}

/// A [`Choice`] written as data: its rules (`ending => [value count, …]`,
/// sorted by ending read backwards; or `starts { beginning => … }`, sorted)
/// and its listed words, grouped by value (`value => [word, …]`; sorted
/// into one list when the crate is built).
///
/// For a beginning-based choice shared by several grammars, `starts [char; 2]`
/// instead of `starts` gives the label type and number of rules. The array
/// then has one static address even if the choice itself is a constant.
///
/// ```
/// use flexion::{Choice, choice};
/// static GENDER: Choice<'static, u8> = choice! {
///     rules {
///         "" => [0 120, 1 80],
///         "а" => [1 75, 0 5],
///     }
///     listed {
///         0 => ["папа", "дядя"],
///     }
/// };
/// assert_eq!(GENDER.read("мама", 2.0, |_| true)[0].value, 1);
/// assert_eq!(GENDER.read("папа", 2.0, |_| true)[0].value, 0);
/// assert_eq!(GENDER.read("дядя", 2.0, |_| true)[0].value, 0);
/// ```
#[macro_export]
macro_rules! choice {
    (
        rules { $( $ending:literal => [ $( $value:tt $count:literal ),* $(,)? ] $($regular:ident)? ),* $(,)? }
        listed { $( $listed:tt => [ $( $word:literal ),* $(,)? ] ),* $(,)? }
    ) => {
        $crate::choice!(@ $crate::Side::End; { $( $ending => [ $( $value $count ),* ] ($($regular)?) ),* } { $( $listed => [ $( $word ),* ] ),* } {})
    };
    (
        rules { $( $ending:literal => [ $( $value:tt $count:literal ),* $(,)? ] $($regular:ident)? ),* $(,)? }
        listed { $( $listed:tt => [ $( $word:literal ),* $(,)? ] ),* $(,)? }
        cues { $( $kind:ident $weight:literal { $( $c_ending:literal => [ $( $c_value:tt $c_count:literal ),* $(,)? ] ),* $(,)? } $( base { prefixes [ $( $b_pre:literal ),* $(,)? ], sibling ( $b_sib_h:literal, $b_sib_m:literal ), simplex ( $b_sim_h:literal, $b_sim_m:literal ), stems $b_stems:expr $(,)? } )? $( hashes $c_hashes:expr )? ),* $(,)? }
    ) => {
        $crate::choice!(@ $crate::Side::End; { $( $ending => [ $( $value $count ),* ] ($($regular)?) ),* } { $( $listed => [ $( $word ),* ] ),* } { $( $kind $weight { $( $c_ending => [ $( $c_value $c_count ),* ] ),* } ($($c_hashes)?) ($([ $($b_pre),* ], $b_sib_h, $b_sib_m, $b_sim_h, $b_sim_m, $b_stems)?) ),* })
    };
    (
        starts $([ $ty:ty; $len:literal ])? { $( $ending:literal => [ $( $value:tt $count:literal ),* $(,)? ] $($regular:ident)? ),* $(,)? }
        listed { $( $listed:tt => [ $( $word:literal ),* $(,)? ] ),* $(,)? }
    ) => {
        $crate::choice!(@ $crate::Side::Start; $([$ty; $len])? { $( $ending => [ $( $value $count ),* ] ($($regular)?) ),* } { $( $listed => [ $( $word ),* ] ),* } {})
    };
    (
        starts $([ $ty:ty; $len:literal ])? { $( $ending:literal => [ $( $value:tt $count:literal ),* $(,)? ] $($regular:ident)? ),* $(,)? }
        listed { $( $listed:tt => [ $( $word:literal ),* $(,)? ] ),* $(,)? }
        cues { $( $kind:ident $weight:literal { $( $c_ending:literal => [ $( $c_value:tt $c_count:literal ),* $(,)? ] ),* $(,)? } $( base { prefixes [ $( $b_pre:literal ),* $(,)? ], sibling ( $b_sib_h:literal, $b_sib_m:literal ), simplex ( $b_sim_h:literal, $b_sim_m:literal ), stems $b_stems:expr $(,)? } )? $( hashes $c_hashes:expr )? ),* $(,)? }
    ) => {
        $crate::choice!(@ $crate::Side::Start; $([$ty; $len])? { $( $ending => [ $( $value $count ),* ] ($($regular)?) ),* } { $( $listed => [ $( $word ),* ] ),* } { $( $kind $weight { $( $c_ending => [ $( $c_value $c_count ),* ] ),* } ($($c_hashes)?) ($([ $($b_pre),* ], $b_sib_h, $b_sib_m, $b_sim_h, $b_sim_m, $b_stems)?) ),* })
    };
    // A const choice can be inlined into several grammars. When the printer
    // supplies the array type, give every use the very same backing storage.
    (@storage shared [$ty:ty; $len:literal] $rows:expr) => {{
        // Expanding thousands of droppable Rule temporaries in one static
        // exhausts the compiler memory budget. Expand plain borrowed rows
        // instead, and populate the statically sized array at compile time.
        static __FLEXION_RULES: [$crate::Rule<'static, $ty>; $len] = {
            let rows: &[(&str, &[($ty, u32)], bool); $len] = &$rows;
            let mut rules = [const { $crate::Rule {
                ending: ::std::borrow::Cow::Borrowed(""),
                counts: ::std::borrow::Cow::Borrowed(&[]),
                regular: false,
            } }; $len];
            let mut src: &[_] = rows;
            let mut dst: &mut [_] = &mut rules;
            while let (::core::option::Option::Some((&(text, values, regular), more)),
                       ::core::option::Option::Some((rule, rest))) =
                (src.split_first(), dst.split_first_mut())
            {
                // Both fields were initialized as borrowed above. Update
                // the references in place: const evaluation cannot drop Cow.
                use ::std::borrow::Cow::Borrowed;
                if let (Borrowed(ending), Borrowed(counts)) = (&mut rule.ending, &mut rule.counts) {
                    *ending = text;
                    *counts = values;
                    rule.regular = regular;
                }
                src = more;
                dst = rest;
            }
            rules
        };
        &__FLEXION_RULES
    }};
    (@storage [ $( ($ending:expr, $counts:expr, $regular:expr) ),* ]) => {
        &[ $( $crate::Rule {
            ending: ::std::borrow::Cow::Borrowed($ending),
            counts: ::std::borrow::Cow::Borrowed($counts),
            regular: $regular,
        } ),* ]
    };
    (@regular regular) => { true };
    (@regular) => { false };
    (@hashes $h:expr) => { $h };
    (@hashes) => { &[] };
    (@base [ $( $pre:literal ),* ], $sib_h:literal, $sib_m:literal, $sim_h:literal, $sim_m:literal, $stems:expr) => {
        ::core::option::Option::Some($crate::BaseTable {
            prefixes: ::std::borrow::Cow::Borrowed(&[ $( ::std::borrow::Cow::Borrowed($pre) ),* ]),
            stems: ::std::borrow::Cow::Borrowed($stems),
            sibling: ($sib_h, $sib_m),
            simplex: ($sim_h, $sim_m),
        })
    };
    (@base) => { ::core::option::Option::None };
    (@ $side:expr; $([$ty:ty; $len:literal])? { $( $ending:literal => [ $( $value:tt $count:literal ),* ] ($($regular:ident)?) ),* } { $( $listed:tt => [ $( $word:literal ),* ] ),* } { $( $kind:ident $weight:literal { $( $c_ending:literal => [ $( $c_value:tt $c_count:literal ),* ] ),* } ($($c_hashes:expr)?) ($([ $($b_pre:literal),* ], $b_sib_h:literal, $b_sib_m:literal, $b_sim_h:literal, $b_sim_m:literal, $b_stems:expr)?) ),* }) => {
        $crate::Choice {
            side: $side,
            rules: ::std::borrow::Cow::Borrowed($crate::choice!(@storage $(shared [$ty; $len])? [ $(
                ($ending, &[ $( ($value, $count) ),* ], $crate::choice!(@regular $($regular)?))
            ),* ])),
            exceptions: ::std::borrow::Cow::Borrowed($crate::__listed!( $( $listed => [ $( $word ),* ] ),* )),
            cues: ::std::borrow::Cow::Borrowed(&[ $(
                $crate::Cue {
                    kind: $crate::CueKind::$kind,
                    weight: $weight,
                    rules: ::std::borrow::Cow::Borrowed(&[ $(
                        $crate::Rule {
                            ending: ::std::borrow::Cow::Borrowed($c_ending),
                            counts: ::std::borrow::Cow::Borrowed(&[ $( ($c_value, $c_count) ),* ]),
                            regular: false,
                        }
                    ),* ]),
                    hashes: ::std::borrow::Cow::Borrowed($crate::choice!(@hashes $($c_hashes)?)),
                    base: $crate::choice!(@base $([ $($b_pre),* ], $b_sib_h, $b_sib_m, $b_sim_h, $b_sim_m, $b_stems)?),
                }
            ),* ]),
        }
    };
}

/// A relation's changes written as data: `(old ending, new ending)`.
#[macro_export]
macro_rules! changes {
    ( $( ($old:literal, $new:literal) ),* $(,)? ) => {
        ::std::borrow::Cow::Borrowed(&[ $( (::std::borrow::Cow::Borrowed($old), ::std::borrow::Cow::Borrowed($new)) ),* ])
    };
}

/// One [`Relation`]: its cell, the cells it comes from (by the word's
/// feature, in order, if several), its changes, then the rules choosing one
/// and the words they get wrong (`none`: the form itself), whether it tells
/// listed words' forms, and the pair of cells it is by analogy with.
///
/// ```
/// use flexion::{Relation, relation};
/// const PERF_2_SG: u16 = 1;
/// const PERF_1_SG: u16 = 0;
/// static SECOND: Relation<'static> = relation!(PERF_2_SG, [PERF_1_SG], [("~ī", "~istī"), ("~iī", "~īstī")], rules {
///     "" => [0 100],
///     "iī" => [1 30],
/// } listed {}, true, None);
/// assert_eq!(SECOND.told("amāvī", 2.0, None).map(|t| t.0).as_deref(), Some("amāvistī"));
/// assert_eq!(SECOND.told("audiī", 2.0, None).map(|t| t.0).as_deref(), Some("audīstī"));
/// ```
#[macro_export]
macro_rules! relation {
    ($cell:path, [$($from:path),*], [$(($old:literal, $new:literal)),*], none, $listed:literal, $analogy:expr) => {
        $crate::Relation {
            cell: $cell,
            from: ::std::borrow::Cow::Borrowed(&[$($from),*]),
            changes: $crate::changes![$(($old, $new)),*],
            change: None,
            listed: $listed,
            analogy: $analogy,
        }
    };
    ($cell:path, [$($from:path),*], [$(($old:literal, $new:literal)),*], rules { $($rules:tt)* } listed { $($words:tt)* }, $listed:literal, $analogy:expr) => {
        $crate::Relation {
            cell: $cell,
            from: ::std::borrow::Cow::Borrowed(&[$($from),*]),
            changes: $crate::changes![$(($old, $new)),*],
            change: Some($crate::choice! { rules { $($rules)* } listed { $($words)* } }),
            listed: $listed,
            analogy: $analogy,
        }
    };
}

/// Spellings written as data: `key => letters`, sorted by key.
#[macro_export]
macro_rules! spellings {
    ( $( $key:literal => $letters:literal ),* $(,)? ) => {
        &[ $( (::std::borrow::Cow::Borrowed($key), ::std::borrow::Cow::Borrowed($letters)) ),* ]
    };
}

/// Roots and how they write their letter, as `Marks::roots`,
/// `Marks::short`, and `Marks::inner` keep them (third from the end,
/// second from the end, and in the middle, respectively).
#[macro_export]
macro_rules! roots {
    ( $( $root:literal => $letter:literal ),* $(,)? ) => {
        &[ $( (::std::borrow::Cow::Borrowed($root), $letter) ),* ]
    };
}

/// A list of words, as `Heads::words` keeps them.
#[macro_export]
macro_rules! words {
    ( $( $word:literal ),* $(,)? ) => {
        &[ $( ::std::borrow::Cow::Borrowed($word) ),* ]
    };
}

/// A cell of a paradigm table, as text: a pattern (`"~а"`), `derived` (see
/// [`Relation`]), an accent's place (`Stem`), or `_` for the parent's.
#[macro_export]
macro_rules! cell {
    // `concat!` takes literals only: this is `DERIVED`.
    (derived) => {
        "="
    };
    (_) => {
        ""
    };
    ($pattern:literal) => {
        $pattern
    };
    ($place:ident) => {
        stringify!($place)
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow::{Borrowed, Owned};

    #[test]
    fn a_shared_choice_keeps_one_rule_array() {
        // The macro's backing array must not shadow a caller's label.
        const RULES: char = 'ā';
        const MARKS: Choice<'static, char> = choice! {
            starts [char; 2] { "|a" => [RULES 5, 'a' 2], "|e" => ['ē' 7] regular }
            listed {}
        };
        let (left, right) = (MARKS, MARKS);
        assert!(std::ptr::eq(left.rules.as_ref(), right.rules.as_ref()));
        let ordinary = choice! {
            starts { "|a" => [RULES 5, 'a' 2], "|e" => ['ē' 7] regular }
            listed {}
        };
        assert_eq!(left, ordinary);
    }

    fn grammar(words: &[u32]) -> Grammar<'static, u8> {
        let paradigm = |(i, &words): (usize, &u32)| Paradigm {
            name: Owned(format!("p{i}")),
            words,
            lemma: Borrowed("~"),
            parent: None,
            inherent: Borrowed(&[]),
            table: Owned(format!(
                "~\t~{}\t",
                "yie".get(i % 3..i % 3 + 1).unwrap_or("")
            )),
            stems: Borrowed(""),
            reads: None,
            affix: None,
        };
        let counts: Vec<(u8, u32)> = (0..).zip(words.iter().copied()).collect();
        Grammar {
            paradigms: Owned(words.iter().enumerate().map(paradigm).collect()),
            paradigm: Choice {
                side: Side::End,
                rules: Owned(vec![Rule {
                    ending: Borrowed(""),
                    counts: Owned(counts),
                    regular: true,
                }]),
                exceptions: Borrowed(&[]),
                cues: Borrowed(&[]),
            },
            ..Grammar::bare(2)
        }
    }

    #[test]
    fn best_candidate_distinguishes_identity_from_fallback() {
        let g = grammar(&[7, 3]);
        let known = Known::default();
        assert_eq!(g.best("kot", 0, &known), g.best("kot", g.cells, &known));
        let identity = g.best_candidate("kot", 0, &known);
        assert_eq!(identity.as_ref().map(|c| c.form.as_str()), Some("kot"));
        assert!(g.best_candidate("kot", g.cells, &known).is_none());
        for forms in [&[][..], &[(1, "koti")][..]] {
            let k = Known { forms, ..known };
            let candidates = g.candidates("kot", 1, &k);
            assert_eq!(g.best_candidate("kot", 1, &k).as_ref(), candidates.first());
        }
    }

    #[test]
    fn erased_projection_matches_table_even_with_only_the_required_methods() {
        struct Wrapper(Grammar<'static, u8>);
        impl Inflect for Wrapper {
            fn cells(&self) -> usize {
                self.0.cells
            }
            fn words(&self) -> u32 {
                self.0.words()
            }
            fn candidates(&self, _: &str, _: usize, _: &Known<'_>) -> Vec<Candidate<'_>> {
                // Isolated calls deliberately disagree with the table.
                Vec::new()
            }
            fn table(&self, lemma: &str, known: &Known<'_>) -> Vec<Vec<Candidate<'_>>> {
                self.0.table(lemma, known)
            }
        }
        let wrapped = Wrapper(grammar(&[7, 3]));
        let grammars: [&dyn Inflect; 2] = [&wrapped, &wrapped.0];
        for forms in [&[][..], &[(1, "koti")][..]] {
            let known = Known {
                forms,
                ..Known::default()
            };
            let table = wrapped.0.table("kot", &known);
            for cells in [&[][..], &[1, usize::MAX, 0, 1][..]] {
                let expected: Vec<_> = cells
                    .iter()
                    .map(|&i| table.get(i).cloned().unwrap_or_default())
                    .collect();
                let top: Vec<_> = expected
                    .iter()
                    .map(|list| list.first().map(|c| c.form.clone()))
                    .collect();
                for g in grammars {
                    assert_eq!(g.table_cells("kot", cells, &known), expected);
                    assert_eq!(g.table_cells_top1("kot", cells, &known), top);
                }
            }
        }
    }

    #[test]
    fn inflect_answers_as_the_grammar_does() {
        let g = grammar(&[7, 3, 0]);
        let d: &dyn Inflect = &g;
        for forms in [&[][..], &[(1, "koti")][..]] {
            let k = Known {
                forms,
                ..Known::default()
            };
            assert_eq!(d.cells(), g.cells);
            for l in ["kot", "lis", ""] {
                assert_eq!(d.table(l, &k), g.table(l, &k));
                for c in 0..g.cells {
                    assert_eq!(d.candidates(l, c, &k), g.candidates(l, c, &k));
                }
            }
        }
        assert!(!d.candidates("kot", 1, &Known::default()).is_empty());
        assert!(d.candidates("kot", d.cells(), &Known::default()).is_empty());
        assert_eq!(d.words(), g.paradigms.iter().map(|p| p.words).sum::<u32>());
        assert_eq!((&grammar(&[]) as &dyn Inflect).words(), 0);
        assert_eq!((&grammar(&[u32::MAX, 1]) as &dyn Inflect).words(), u32::MAX);
        // Verify non-default label types coerce into the same `&dyn Inflect` slice.
        let wide: Grammar<'static, u16, u16, u8> = Grammar::bare(1);
        let slice: [&dyn Inflect; 2] = [&g, &wide];
        assert_eq!(slice.first().map(|x| x.cells()), Some(2));
        assert_eq!(slice.get(1).map(|x| x.cells()), Some(1));
    }

    #[test]
    fn checked_inflect_methods_separate_out_of_range_from_gaps() {
        struct DefaultOnly(Grammar<'static, u8, u8, u8>);
        impl Inflect for DefaultOnly {
            fn cells(&self) -> usize {
                self.0.cells()
            }
            fn words(&self) -> u32 {
                self.0.words()
            }
            fn candidates(
                &self,
                lemma: &str,
                cell: usize,
                known: &Known<'_>,
            ) -> Vec<Candidate<'_>> {
                self.0.candidates(lemma, cell, known)
            }
            fn table(&self, lemma: &str, known: &Known<'_>) -> Vec<Vec<Candidate<'_>>> {
                self.0.table(lemma, known)
            }
        }

        let mut g = grammar(&[7, 3]);
        g.paradigms.to_mut().iter_mut().for_each(|p| {
            p.table = "~\t".into();
        });
        let wrapped = DefaultOnly(g.clone());
        let grammars: [&dyn Inflect; 2] = [&g, &wrapped];
        let known = Known::default();

        for inf in grammars {
            assert_eq!(inf.try_table_cells("kot", &[], &known), Ok(vec![]));
            assert_eq!(inf.try_table_cells_top1("kot", &[], &known), Ok(vec![]));
            // Cell 1 is in range and is a genuine gap.
            assert_eq!(inf.try_candidates("kot", 1, &known), Ok(vec![]));
            assert_eq!(inf.try_table_cells("kot", &[1], &known), Ok(vec![vec![]]));
            assert_eq!(
                inf.try_table_cells_top1("kot", &[1, 0, 1], &known),
                Ok(vec![None, Some("kot".into()), None])
            );
            // Out-of-range cells return the first invalid index in request order.
            let err_end = OutOfRange { cell: 2, cells: 2 };
            assert_eq!(inf.try_candidates("kot", 2, &known), Err(err_end));
            assert_eq!(
                inf.try_table_cells("kot", &[0, usize::MAX, 2], &known),
                Err(OutOfRange {
                    cell: usize::MAX,
                    cells: 2,
                })
            );
            assert_eq!(
                inf.try_table_cells_top1("kot", &[1, 2, usize::MAX], &known),
                Err(err_end)
            );
            assert_eq!(
                err_end.to_string(),
                "cell 2 is out of range for a grammar with 2 cells"
            );
            // Legacy unchecked methods remain unchanged.
            assert!(inf.candidates("kot", 2, &known).is_empty());
            assert_eq!(inf.table_cells_top1("kot", &[2], &known), vec![None]);
        }
        assert_eq!(g.try_best_candidate("kot", 1, &known), Ok(None));
        assert_eq!(
            g.try_best_candidate("kot", 2, &known),
            Err(OutOfRange { cell: 2, cells: 2 })
        );
    }

    #[test]
    fn analyze_key_respects_configured_folds_and_dropped_marks() {
        let mut g_ru: Grammar<'static, u8, u8, u8> = Grammar::bare(1);
        g_ru.orthography = Orthography {
            case: Some(&[]),
            vowels: "аеиоуыэюяё",
            dropped: "\u{301}\u{300}",
            folded: &[],
            ..Orthography::default()
        };
        let ru: &dyn Analyze = &g_ru;
        assert_eq!(ru.key("вода\u{301}"), ru.key("вода"));
        assert_ne!(ru.key("ёлка"), ru.key("елка"));

        let mut g_fold = g_ru.clone();
        g_fold.orthography.folded = &[('ā', 'a'), ('ё', 'е')];
        let folded: &dyn Analyze = &g_fold;
        assert_eq!(folded.key("ёлка"), folded.key("елка"));
        assert_eq!(folded.key("amāre"), folded.key("amare"));
    }
}
