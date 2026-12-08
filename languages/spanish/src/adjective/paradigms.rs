//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~o`, `duro`: the stem and `o`). A stem in two pieces (`~~`, `simple`) has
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
    /// Like `duro`: 14,477 words.
    Duro,
    /// Like `natural`: 6,569 words.
    Natural,
    /// Like `simple`: 1,143 words.
    Simple,
    /// Like `entrador`: 982 words.
    Entrador,
    /// Like `tuanis`: 488 words.
    Tuanis,
    /// Like `chingón`: 283 words.
    Chingón,
    /// Like `piola`: 156 words.
    Piola,
    /// Like `santiagués`: 137 words.
    Santiagués,
    /// Like `pelón`: 112 words.
    Pelón,
    /// Like `verde`: 51 words.
    Verde,
    /// Like `rapaz`: 41 words.
    Rapaz,
    /// Like `catrín`: 31 words.
    Catrín,
    /// Like `fácil`: 27 words.
    Fácil,
    /// Like `bacán`: 22 words.
    Bacán,
    /// Like `loco`: 21 words.
    Loco,
    /// Like `sagaz`: 18 words.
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
        Declension::Duro,
        Declension::Natural,
        Declension::Simple,
        Declension::Entrador,
        Declension::Tuanis,
        Declension::Chingón,
        Declension::Piola,
        Declension::Santiagués,
        Declension::Pelón,
        Declension::Verde,
        Declension::Rapaz,
        Declension::Catrín,
        Declension::Fácil,
        Declension::Bacán,
        Declension::Loco,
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
    // Duro: 14,477 words (chiapaneco, perro, centavo, derecho, monetario, paceño).
    declension!("duro", 14477, "~o";
    m: "~o", "~os";
    f: "~a", "~as";
    superlative: "~ísimo";
    before_noun: "~";
    ),
    // Natural: 6,569 words (deal, abactinal, abaxial, abdominal, aboral, accidental).
    declension!("natural", 6569, "~";
    stem lemma: "~- like natural";
    stem adjective_pl: "~es- like natural";
    superlative: "~ísimo";
    ),
    // Simple: 1,143 words (abominable, abrogable, acceptable, viable, vegetable, habitable).
    declension!("simple", 1143, "~~";
    stem lemma: "~~- like natural";
    stem adjective_pl: "~~es- like natural";
    superlative: "~d~ísimo";
    ),
    // Entrador: 982 words (accelerator, bel, español, tractor, semiconductor, computador). Like Natural, except in 2 cells: f sg, superlative.
    declension!("entrador", 982, "~", like Natural;
    stem adjective_pl: "~- like entrador";
    f: "~a", _;
    superlative: derived;
    ),
    // Tuanis: 488 words (gratis, tao, bio, beige, magenta, hot). Like Natural.
    declension!("tuanis", 488, "~", like Natural as PL_AS_SG;
    ),
    // Chingón: 283 words (chingón, catalán, japonés, luxemburgués, inglés, francés). Like Entrador with `ˇ` after each pattern.
    declension!("chingón", 283, "~ˇ", like Entrador with "ˇ";
    ),
    // Piola: 156 words (acid, god, touch, hard, fit, heavy). Like Natural, except in 1 cell: superlative.
    declension!("piola", 156, "~", like Natural;
    stem adjective_pl: "~s- like natural";
    superlative: "~lísimo";
    ),
    // Santiagués: 137 words (bumangués, martiniqués, limburgués, anglofrancés, annobonés, piamontés).
    declension!("santiagués", 137, "~é~";
    stem adjective_pl: "~e~- like entrador";
    m: "~é~", _;
    f: "~e~a", _;
    ),
    // Pelón: 112 words (simpaticón, comelón, gigantón, renegón, gordiflón, cachetón).
    declension!("pelón", 112, "~ó~";
    stem adjective_pl: "~o~- like entrador";
    m: "~ó~", _;
    f: "~o~a", _;
    ),
    // Verde: 51 words (padre, breve, fome, triste, grave, grande). Like Natural with `` after each pattern (`e` after ~).
    declension!("verde", 51, "~e", like Natural with "", "e" after "~";
    ),
    // Rapaz: 41 words (rapaz, fugaz, feliz, locuaz, capaz, cortés). Like Chingón, except in 1 cell: superlative.
    declension!("rapaz", 41, "~ˇ", like Chingón as F_AS_M;
    superlative: "~ísimoˇ";
    ),
    // Catrín: 31 words (parlanchín, chiquitín, comodín, bailarín, borrachín, pequeñín).
    declension!("catrín", 31, "~í~";
    stem adjective_pl: "~i~- like entrador";
    m: "~í~", _;
    f: "~i~a", _;
    ),
    // Fácil: 27 words (grácil, versátil, hábil, fácil, estándar, frágil).
    declension!("fácil", 27, "~á~";
    stem lemma: "~á~- like natural";
    stem adjective_pl: "~á~es- like natural";
    superlative: "~a~ísimo";
    ),
    // Bacán: 22 words (talibán, francoalemán, alamán, chimán, jayán, caxcán).
    declension!("bacán", 22, "~á~";
    stem adjective_pl: "~a~- like entrador";
    m: "~á~", _;
    f: "~a~a", _;
    ),
    // Loco: 21 words (loco, seco, macaco, choco, flaco, foco).
    declension!("loco", 21, "~co";
    m: "~co", "~cos";
    f: "~ca", "~cas";
    superlative: "~quísimo";
    ),
    // Sagaz: 18 words (precoz, veloz, atroz, feroz, soez, psicomotriz).
    declension!("sagaz", 18, "~z";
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
