//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ście`, `jedenaście`: the stem and `ście`). A stem in two pieces (`~ć~`, `pięćset`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first.

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom_m` (anim, inan)
/// `nom_f` (anim, inan)
/// `nom_n` (anim, inan)
/// `nom_vir` (anim, inan)
/// `nom_nvir` (anim, inan)
/// `gen_m` (anim, inan)
/// `gen_f` (anim, inan)
/// `gen_n` (anim, inan)
/// `gen_vir` (anim, inan)
/// `gen_nvir` (anim, inan)
/// `dat_m` (anim, inan)
/// `dat_f` (anim, inan)
/// `dat_n` (anim, inan)
/// `dat_vir` (anim, inan)
/// `dat_nvir` (anim, inan)
/// `acc_m` (anim, inan)
/// `acc_f` (anim, inan)
/// `acc_n` (anim, inan)
/// `acc_vir` (anim, inan)
/// `acc_nvir` (anim, inan)
/// `ins_m` (anim, inan)
/// `ins_f` (anim, inan)
/// `ins_n` (anim, inan)
/// `ins_vir` (anim, inan)
/// `ins_nvir` (anim, inan)
/// `loc_m` (anim, inan)
/// `loc_f` (anim, inan)
/// `loc_n` (anim, inan)
/// `loc_vir` (anim, inan)
/// `loc_nvir` (anim, inan)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(nom_m: $c0:tt, $c1:tt;)?
     $(nom_f: $c2:tt, $c3:tt;)?
     $(nom_n: $c4:tt, $c5:tt;)?
     $(nom_vir: $c6:tt, $c7:tt;)?
     $(nom_nvir: $c8:tt, $c9:tt;)?
     $(gen_m: $c10:tt, $c11:tt;)?
     $(gen_f: $c12:tt, $c13:tt;)?
     $(gen_n: $c14:tt, $c15:tt;)?
     $(gen_vir: $c16:tt, $c17:tt;)?
     $(gen_nvir: $c18:tt, $c19:tt;)?
     $(dat_m: $c20:tt, $c21:tt;)?
     $(dat_f: $c22:tt, $c23:tt;)?
     $(dat_n: $c24:tt, $c25:tt;)?
     $(dat_vir: $c26:tt, $c27:tt;)?
     $(dat_nvir: $c28:tt, $c29:tt;)?
     $(acc_m: $c30:tt, $c31:tt;)?
     $(acc_f: $c32:tt, $c33:tt;)?
     $(acc_n: $c34:tt, $c35:tt;)?
     $(acc_vir: $c36:tt, $c37:tt;)?
     $(acc_nvir: $c38:tt, $c39:tt;)?
     $(ins_m: $c40:tt, $c41:tt;)?
     $(ins_f: $c42:tt, $c43:tt;)?
     $(ins_n: $c44:tt, $c45:tt;)?
     $(ins_vir: $c46:tt, $c47:tt;)?
     $(ins_nvir: $c48:tt, $c49:tt;)?
     $(loc_m: $c50:tt, $c51:tt;)?
     $(loc_f: $c52:tt, $c53:tt;)?
     $(loc_n: $c54:tt, $c55:tt;)?
     $(loc_vir: $c56:tt, $c57:tt;)?
     $(loc_nvir: $c58:tt, $c59:tt;)?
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
                $(flexion::cell!($c6),)? "\t",
                $(flexion::cell!($c7),)? "\t",
                $(flexion::cell!($c8),)? "\t",
                $(flexion::cell!($c9),)? "\t",
                $(flexion::cell!($c10),)? "\t",
                $(flexion::cell!($c11),)? "\t",
                $(flexion::cell!($c12),)? "\t",
                $(flexion::cell!($c13),)? "\t",
                $(flexion::cell!($c14),)? "\t",
                $(flexion::cell!($c15),)? "\t",
                $(flexion::cell!($c16),)? "\t",
                $(flexion::cell!($c17),)? "\t",
                $(flexion::cell!($c18),)? "\t",
                $(flexion::cell!($c19),)? "\t",
                $(flexion::cell!($c20),)? "\t",
                $(flexion::cell!($c21),)? "\t",
                $(flexion::cell!($c22),)? "\t",
                $(flexion::cell!($c23),)? "\t",
                $(flexion::cell!($c24),)? "\t",
                $(flexion::cell!($c25),)? "\t",
                $(flexion::cell!($c26),)? "\t",
                $(flexion::cell!($c27),)? "\t",
                $(flexion::cell!($c28),)? "\t",
                $(flexion::cell!($c29),)? "\t",
                $(flexion::cell!($c30),)? "\t",
                $(flexion::cell!($c31),)? "\t",
                $(flexion::cell!($c32),)? "\t",
                $(flexion::cell!($c33),)? "\t",
                $(flexion::cell!($c34),)? "\t",
                $(flexion::cell!($c35),)? "\t",
                $(flexion::cell!($c36),)? "\t",
                $(flexion::cell!($c37),)? "\t",
                $(flexion::cell!($c38),)? "\t",
                $(flexion::cell!($c39),)? "\t",
                $(flexion::cell!($c40),)? "\t",
                $(flexion::cell!($c41),)? "\t",
                $(flexion::cell!($c42),)? "\t",
                $(flexion::cell!($c43),)? "\t",
                $(flexion::cell!($c44),)? "\t",
                $(flexion::cell!($c45),)? "\t",
                $(flexion::cell!($c46),)? "\t",
                $(flexion::cell!($c47),)? "\t",
                $(flexion::cell!($c48),)? "\t",
                $(flexion::cell!($c49),)? "\t",
                $(flexion::cell!($c50),)? "\t",
                $(flexion::cell!($c51),)? "\t",
                $(flexion::cell!($c52),)? "\t",
                $(flexion::cell!($c53),)? "\t",
                $(flexion::cell!($c54),)? "\t",
                $(flexion::cell!($c55),)? "\t",
                $(flexion::cell!($c56),)? "\t",
                $(flexion::cell!($c57),)? "\t",
                $(flexion::cell!($c58),)? "\t",
                $(flexion::cell!($c59),)? "\t",
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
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

/// What a declension adds after each pattern of the one it is like (`with "ęciu", "ąt" after "~"`: `ęciu`, or `ąt`
/// where that pattern ends in `~`).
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

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `jedenaście`: 9 words.
    Jedenaście,
    /// Like `pięćdziesiąt`: 5 words.
    Pięćdziesiąt,
    /// Like `szereg`: 5 words.
    Szereg,
    /// Like `pięć`: 3 words.
    Pięć,
    /// Like `pięćset`: 3 words.
    Pięćset,
    /// Like `dwa`: 2 words.
    Dwa,
    /// Like `tyle`: 2 words.
    Tyle,
    /// Like `obydwa`: 2 words.
    Obydwa,
    /// Like `trzydzieści`: 2 words.
    Trzydzieści,
    /// Like `dwanaście`: 1 words.
    Dwanaście,
    /// Like `cztery`: 1 words.
    Cztery,
    /// Like `siedem`: 1 words.
    Siedem,
    /// Like `dwadzieścia`: 1 words.
    Dwadzieścia,
    /// Like `siedemset`: 1 words.
    Siedemset,
    /// Like `osiemset`: 1 words.
    Osiemset,
    /// Like `pińcet`: 1 words.
    Pińcet,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 16] = [
        Declension::Jedenaście,
        Declension::Pięćdziesiąt,
        Declension::Szereg,
        Declension::Pięć,
        Declension::Pięćset,
        Declension::Dwa,
        Declension::Tyle,
        Declension::Obydwa,
        Declension::Trzydzieści,
        Declension::Dwanaście,
        Declension::Cztery,
        Declension::Siedem,
        Declension::Dwadzieścia,
        Declension::Siedemset,
        Declension::Osiemset,
        Declension::Pińcet,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 16] = [
    // Jedenaście: 9 words (piętnaście, jedenaście, trzynaście, czternaście, szesnaście, siedemnaście).
    declension!("jedenaście", 9, "~ście";
    nom_m: _, "~ście";
    nom_vir: "~stu", _;
    acc_vir: _, "~stu";
    ),
    // Pięćdziesiąt: 5 words (sześćdziesiąt, dziewięćdziesiąt, pięćdziesiąt, osiemdziesiąt, siedemdziesiąt). Like Szereg with `ęciu` after each pattern (`ąt` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("pięćdziesiąt", 5, "~ąt", like Szereg with "ęciu", "ąt" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~ęciu", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~ęciu";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Szereg: 5 words (jeden, sto, osiem, szereg, wtóry). Like Jedenaście, except in 12 cells: nom_m inan, nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, ….
    declension!("szereg", 5, "~", like Jedenaście;
    nom_m: _, "~";
    nom_f: "~", _;
    nom_n: "~", _;
    nom_vir: "~", _;
    nom_nvir: _, "~";
    gen_m: "~u", _;
    dat_m: "~owi", _;
    acc_m: "~", _;
    acc_f: "~", _;
    acc_vir: _, "~";
    acc_nvir: "~", _;
    ins_nvir: "~iem", _;
    ),
    // Pięć: 3 words (pięć, dziewięć, dziesięć). Like Szereg with `ciu` after each pattern (`ć` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("pięć", 3, "~ć", like Szereg with "ciu", "ć" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~ciu", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~ciu";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Pięćset: 3 words (dziewięćset, pięćset, sześćset). Like Szereg with `ciu~` after each pattern (`ć~` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("pięćset", 3, "~ć~", like Szereg with "ciu~", "ć~" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~ciu~", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~ciu~";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Dwa: 2 words (oba, dwa). Like Szereg with `a` after each pattern, except in 12 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir anim, nom_nvir inan, gen_m anim, ….
    declension!("dwa", 2, "~a", like Szereg with "a";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: derived, _;
    nom_nvir: "~aj|~a", derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, derived;
    acc_nvir: "~u|~óch|~a", _;
    ins_nvir: "~oma|~u", _;
    ),
    // Tyle: 2 words (wiele, tyle). Like Szereg with `u` after each pattern (`e` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("tyle", 2, "~e", like Szereg with "u", "e" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~u", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~u";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Obydwa: 2 words (trzysta, obydwa). Like Szereg with `u` after each pattern (`a` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("obydwa", 2, "~a", like Szereg with "u", "a" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~u", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~u";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Trzydzieści: 2 words (trzydzieści, czterdzieści). Like Szereg with `stu` after each pattern (`ści` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("trzydzieści", 2, "~ści", like Szereg with "stu", "ści" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~stu", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~stu";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Dwanaście: 1 words (dwanaście). Like Szereg with `u~stu` after each pattern (`a~ście` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("dwanaście", 1, "~a~ście", like Szereg with "u~stu", "a~ście" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~u~stu", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~u~stu";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Cztery: 1 words (cztery). Like Szereg with `ej` after each pattern (`y` after ~), except in 12 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("cztery", 1, "~y", like Szereg with "ej", "y" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~ej", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: "~ech", derived;
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Siedem: 1 words (siedem). Like Szereg with `~iu` after each pattern (`e~` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("siedem", 1, "~e~", like Szereg with "~iu", "e~" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~~iu", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~~iu";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Dwadzieścia: 1 words (dwadzieścia). Like Szereg with `u~stu` after each pattern (`a~ścia` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("dwadzieścia", 1, "~a~ścia", like Szereg with "u~stu", "a~ścia" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~u~stu", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~u~stu";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Siedemset: 1 words (siedemset). Like Szereg with `~iu~` after each pattern (`e~~` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("siedemset", 1, "~e~~", like Szereg with "~iu~", "e~~" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~~iu~", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~~iu~";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Osiemset: 1 words (osiemset). Like Szereg with `ś~iu~` after each pattern (`sie~~` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("osiemset", 1, "~sie~~", like Szereg with "ś~iu~", "sie~~" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~ś~iu~", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~ś~iu~";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
    // Pińcet: 1 words (pińcet). Like Szereg with `ius~` after each pattern (`~` after ~), except in 11 cells: nom_f anim, nom_n anim, nom_vir anim, nom_nvir inan, gen_m anim, dat_m anim, ….
    declension!("pińcet", 1, "~~", like Szereg with "ius~", "~" after "~";
    nom_f: derived, _;
    nom_n: derived, _;
    nom_vir: "~ius~", _;
    nom_nvir: _, derived;
    gen_m: derived, _;
    dat_m: derived, _;
    acc_m: derived, _;
    acc_f: derived, _;
    acc_vir: _, "~ius~";
    acc_nvir: derived, _;
    ins_nvir: derived, _;
    ),
];
