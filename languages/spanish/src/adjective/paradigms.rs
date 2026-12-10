//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~o`, `pelado`: the stem and `o`). A stem in two pieces (`~~`, `simple`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ˇ`: `chingón`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~- like natural\"`: the slot's cells are `natural`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `m` (sg, pl)
/// `f` (sg, pl)
/// `superlative`
/// `before_noun`
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem adjective_pl: $s1:tt;)?
     $(stem superlative: $s2:tt;)?
     $(m: $c0:tt, $c1:tt;)?
     $(f: $c2:tt, $c3:tt;)?
     $(superlative: $c4:tt;)?
     $(before_noun: $c5:tt;)?
    ) => {
        Paradigm {
            name: ::std::borrow::Cow::Borrowed($name),
            words: $words,
            lemma: ::std::borrow::Cow::Borrowed($lemma),
            parent: like!($($parent)?),
            reads: view!($($($view)?)?),
            inherent: ::std::borrow::Cow::Borrowed(&[]),
            table: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($c0),)? "\t",
                $(flexion::cell!($c1),)? "\t",
                $(flexion::cell!($c2),)? "\t",
                $(flexion::cell!($c3),)? "\t",
                $(flexion::cell!($c4),)? "\t",
                $(flexion::cell!($c5),)? "\t",
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
                $(flexion::cell!($s2),)? "\t",
            )),
            affix: affix!($($($affix $(, $other, $letters)?)?)?),
        }
    };
}

/// The declension a declension is like, by its name.
macro_rules! like {
    () => {
        None
    };
    ($parent:ident) => {
        Some(Declension::$parent as u16)
    };
}

/// The cells a declension reads in the one it is like, by the view's name (see
/// the views below); none: the same cells.
macro_rules! view {
    () => {
        None
    };
    ($view:ident) => {
        Some(::std::borrow::Cow::Borrowed(&$view))
    };
}

/// What a declension adds after each pattern of the one it is like (`with "ˇ"`: `ˇ` after every pattern).
macro_rules! affix {
    () => {
        None
    };
    ($affix:literal) => {
        affix!($affix, $affix, "")
    };
    ($affix:literal, $other:literal, $letters:literal) => {
        Some(flexion::Affix {
            pattern: ::std::borrow::Cow::Borrowed($affix),
            other: ::std::borrow::Cow::Borrowed($other),
            letters: ::std::borrow::Cow::Borrowed($letters),
        })
    };
}

/// A view: per cell (in the cells' order), the cell of the declension it is
/// like that it reads (`pl_as_sg`: one value read as another).
const PL_AS_SG: [u16; 6] = [0, 0, 2, 2, 4, 5];

/// A view: per cell (in the cells' order), the cell of the declension it is
/// like that it reads (`f_as_m`: one value read as another).
const F_AS_M: [u16; 6] = [0, 1, 0, 1, 4, 5];

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `pelado`: 13,716 words.
    Pelado,
    /// Like `natural`: 6,243 words.
    Natural,
    /// Like `simple`: 1,096 words.
    Simple,
    /// Like `entrador`: 937 words.
    Entrador,
    /// Like `tuanis`: 478 words.
    Tuanis,
    /// Like `chingón`: 279 words.
    Chingón,
    /// Like `aliancista`: 136 words.
    Aliancista,
    /// Like `santiagués`: 119 words.
    Santiagués,
    /// Like `pelón`: 97 words.
    Pelón,
    /// Like `verde`: 50 words.
    Verde,
    /// Like `rapaz`: 42 words.
    Rapaz,
    /// Like `catrín`: 31 words.
    Catrín,
    /// Like `fácil`: 26 words.
    Fácil,
    /// Like `loco`: 22 words.
    Loco,
    /// Like `bacán`: 20 words.
    Bacán,
    /// Like `sagaz`: 16 words.
    Sagaz,
    /// Like `dejao`: 14 words.
    Dejao,
    /// Like `grandote`: 11 words.
    Grandote,
    /// Like `común`: 6 words.
    Común,
    /// Like `tontolaba`: 6 words.
    Tontolaba,
    /// Like `afín`: 5 words.
    Afín,
    /// Like `ambos`: 3 words.
    Ambos,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 22] = [
        Declension::Pelado,
        Declension::Natural,
        Declension::Simple,
        Declension::Entrador,
        Declension::Tuanis,
        Declension::Chingón,
        Declension::Aliancista,
        Declension::Santiagués,
        Declension::Pelón,
        Declension::Verde,
        Declension::Rapaz,
        Declension::Catrín,
        Declension::Fácil,
        Declension::Loco,
        Declension::Bacán,
        Declension::Sagaz,
        Declension::Dejao,
        Declension::Grandote,
        Declension::Común,
        Declension::Tontolaba,
        Declension::Afín,
        Declension::Ambos,
    ];

    /// Its table.
    pub fn paradigm(self) -> Option<&'static Paradigm<'static>> {
        DECLENSIONS.get(self as usize)
    }
}

impl flexion::Label for Declension {
    fn index(self) -> usize {
        self as usize
    }
    fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

pub(super) static DECLENSIONS: [Paradigm<'static>; 22] = [
    // Pelado: 13,716 words (chiapaneco, perro, derecho, monetario, paceño, bancario).
    declension!("pelado", 13716, "~o";
    m: "~o", "~os";
    f: "~a", "~as";
    superlative: "~ísimo";
    before_noun: "~";
    ),
    // Natural: 6,243 words (deal, abactinal, abaxial, abdominal, aboral, accidental).
    declension!("natural", 6243, "~";
    stem lemma: "~- like natural";
    stem adjective_pl: "~es- like natural";
    superlative: "~ísimo";
    ),
    // Simple: 1,096 words (abominable, abrogable, acceptable, viable, vegetable, habitable).
    declension!("simple", 1096, "~~";
    stem lemma: "~~- like natural";
    stem adjective_pl: "~~es- like natural";
    superlative: "~d~ísimo";
    ),
    // Entrador: 937 words (accelerator, bel, tractor, semiconductor, computador, bon). Like Natural, except in 2 cells: f sg, superlative.
    declension!("entrador", 937, "~", like Natural;
    stem adjective_pl: "~- like entrador";
    f: "~a", _;
    superlative: derived;
    ),
    // Tuanis: 478 words (gratis, acid, tao, bio, beige, magenta). Like Natural.
    declension!("tuanis", 478, "~", like Natural as PL_AS_SG;
    ),
    // Chingón: 279 words (chingón, catalán, japonés, inglés, francés, ugandés). Like Entrador with `ˇ` after each pattern.
    declension!("chingón", 279, "~ˇ", like Entrador with "ˇ";
    ),
    // Aliancista: 136 words (touch, fit, heavy, teen, gourmet, pop). Like Natural, except in 1 cell: superlative.
    declension!("aliancista", 136, "~", like Natural;
    stem adjective_pl: "~s- like natural";
    superlative: "~lísimo";
    ),
    // Santiagués: 119 words (suazilandés, tokelaués, reunionés, iroqués, asturleonés, bahamés).
    declension!("santiagués", 119, "~é~";
    stem adjective_pl: "~e~- like entrador";
    m: "~é~", _;
    f: "~e~a", _;
    ),
    // Pelón: 97 words (mancarrón, gascón, borrachón, rumbón, orejón, tetón).
    declension!("pelón", 97, "~ó~";
    stem adjective_pl: "~o~- like entrador";
    m: "~ó~", _;
    f: "~o~a", _;
    ),
    // Verde: 50 words (padre, breve, fome, triste, grave, grande). Like Natural with `` after each pattern (`e` after ~).
    declension!("verde", 50, "~e", like Natural with "", "e" after "~";
    ),
    // Rapaz: 42 words (rapaz, fugaz, feliz, locuaz, capaz, cortés). Like Chingón, except in 1 cell: superlative.
    declension!("rapaz", 42, "~ˇ", like Chingón as F_AS_M;
    superlative: "~ísimoˇ";
    ),
    // Catrín: 31 words (parlanchín, chiquitín, comodín, bailarín, borrachín, pequeñín).
    declension!("catrín", 31, "~í~";
    stem adjective_pl: "~i~- like entrador";
    m: "~í~", _;
    f: "~i~a", _;
    ),
    // Fácil: 26 words (grácil, versátil, hábil, fácil, estándar, frágil).
    declension!("fácil", 26, "~á~";
    stem lemma: "~á~- like natural";
    stem adjective_pl: "~á~es- like natural";
    superlative: "~a~ísimo";
    ),
    // Loco: 22 words (loco, seco, macaco, choco, flaco, foco).
    declension!("loco", 22, "~co";
    m: "~co", "~cos";
    f: "~ca", "~cas";
    superlative: "~quísimo";
    ),
    // Bacán: 20 words (talibán, alamán, chimán, jayán, caxcán, antialemán).
    declension!("bacán", 20, "~á~";
    stem adjective_pl: "~a~- like entrador";
    m: "~á~", _;
    f: "~a~a", _;
    ),
    // Sagaz: 16 words (precoz, veloz, atroz, feroz, soez, rosacruz).
    declension!("sagaz", 16, "~z";
    stem lemma: "~z- like natural";
    stem adjective_pl: "~ces- like natural";
    superlative: "~císimo";
    ),
    // Dejao: 14 words (culiao, pringao, aweonao, ahueonao, deguabinao, pelao).
    declension!("dejao", 14, "~ao";
    m: "~ao", "~aos";
    f: "~á", "~ás";
    ),
    // Grandote: 11 words (grandote, cerote, chilote, regordete, franchute, hugonote). Like Entrador with `` after each pattern (`e` after ~).
    declension!("grandote", 11, "~e", like Entrador with "", "e" after "~";
    ),
    // Común: 6 words (incomún, cajún, bidún, putún, tungús, fiacún).
    declension!("común", 6, "~ú~";
    stem lemma: "~ú~- like natural";
    stem adjective_pl: "~u~es- like natural";
    ),
    // Tontolaba: 6 words (tropecientos, tontolaba, cuchucientos, sopotocientos, chorrocientos, tontolava).
    declension!("tontolaba", 6, "~o~";
    m: "~o~", "~o~s";
    f: "~a~", "~a~s";
    ),
    // Afín: 5 words (machín, argentafín, cinzolín, coronigrís, carigrís). Like Catrín, except in 2 cells: f sg, f pl.
    declension!("afín", 5, "~í~", like Catrín;
    f: "~í~", "~i~es";
    ),
    // Ambos: 3 words (ambos, entrambos, entreambos). Like Tontolaba, except in 3 cells: m pl, f sg, f pl.
    declension!("ambos", 3, "~o~", like Tontolaba;
    m: _, derived;
    f: derived, "~a~";
    ),
];
