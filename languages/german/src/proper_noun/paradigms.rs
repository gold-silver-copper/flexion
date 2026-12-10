//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes. A stem in two pieces (`~u~`, `judentum`) has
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
/// `nom` (sg, pl)
/// `gen_` (sg, pl)
/// `dat` (sg, pl)
/// `acc` (sg, pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)?)?;
     $(stem lemma: $s0:tt;)?
     $(nom: $c0:tt, $c1:tt;)?
     $(gen_: $c2:tt, $c3:tt;)?
     $(dat: $c4:tt, $c5:tt;)?
     $(acc: $c6:tt, $c7:tt;)?
    ) => {
        Paradigm {
            name: ::std::borrow::Cow::Borrowed($name),
            words: $words,
            lemma: ::std::borrow::Cow::Borrowed($lemma),
            parent: like!($($parent)?),
            reads: view!($($($view)?)?),
            inherent: ::std::borrow::Cow::Borrowed(&[$($(feature!($f: $v)),*)?]),
            table: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($c0),)? "\t",
                $(flexion::cell!($c1),)? "\t",
                $(flexion::cell!($c2),)? "\t",
                $(flexion::cell!($c3),)? "\t",
                $(flexion::cell!($c4),)? "\t",
                $(flexion::cell!($c5),)? "\t",
                $(flexion::cell!($c6),)? "\t",
                $(flexion::cell!($c7),)? "\t",
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
            )),
            affix: None,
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

/// An inherent feature's value, as `(feature, value)` by their places.
macro_rules! feature {
    (gender: $v:ident) => {
        (0, crate::Gender::$v as u8)
    };
}

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `neustadt`: 2,015 words.
    Neustadt,
    /// Like `debes`: 307 words.
    Debes,
    /// Like `bundesheer`: 105 words.
    Bundesheer,
    /// Like `bayern`: 55 words.
    Bayern,
    /// Like `save`: 54 words.
    Save,
    /// Like `nordholz`: 41 words.
    Nordholz,
    /// Like `neunkirchen`: 31 words.
    Neunkirchen,
    /// Like `weißensee`: 26 words.
    Weißensee,
    /// Like `dornfelder`: 24 words.
    Dornfelder,
    /// Like `judentum`: 14 words.
    Judentum,
    /// Like `aar`: 13 words.
    Aar,
    /// Like `heuet`: 12 words.
    Heuet,
    /// Like `pregel`: 6 words.
    Pregel,
    /// Like `urknall`: 5 words.
    Urknall,
    /// Like `andreas`: 5 words.
    Andreas,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 15] = [
        Declension::Neustadt,
        Declension::Debes,
        Declension::Bundesheer,
        Declension::Bayern,
        Declension::Save,
        Declension::Nordholz,
        Declension::Neunkirchen,
        Declension::Weißensee,
        Declension::Dornfelder,
        Declension::Judentum,
        Declension::Aar,
        Declension::Heuet,
        Declension::Pregel,
        Declension::Urknall,
        Declension::Andreas,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 15] = [
    // Neustadt: 2,015 words (kiribati, nauru, vanuatu, palau, jupiter, guadeloupe).
    declension!("neustadt", 2015, "~";
    nom: "~", "~s";
    gen_: "~s|~", _;
    dat: _, "~s";
    ),
    // Debes: 307 words (nasa, nato, eu, bahamas, belarus, wales). Like Neustadt, except in 3 cells: nom pl, gen sg, dat pl.
    declension!("debes", 307, "~", like Neustadt;
    nom: _, "~";
    gen_: "~", _;
    dat: _, "~";
    ),
    // Bundesheer: 105 words (main, mond, bundesheer, burgenland, fritz, elsass). Like Neustadt, except in 4 cells: nom pl, gen sg, dat sg, dat pl.
    declension!("bundesheer", 105, "~", like Neustadt;
    nom: _, "~e";
    gen_: "~es|~s", _;
    dat: "~|~e", "~en";
    ),
    // Bayern: 55 words (albert, zürich, alfred, arnold, ferdinand, per). Like Neustadt, except in 2 cells: nom pl, dat pl.
    declension!("bayern", 55, "~", like Neustadt;
    nom: _, "~e";
    dat: _, "~en";
    ),
    // Save: 54 words (ukraine, nike, renaissance, zone, rhone, elfenbeinküste). Like Neustadt, except in 1 cell: gen sg.
    declension!("save", 54, "~", like Neustadt;
    gen_: "~", _;
    ),
    // Nordholz: 41 words (eurovision, vpg, judith, antarktis, holocaust, list). Like Debes, except in 2 cells: nom pl, dat pl.
    declension!("nordholz", 41, "~", like Debes;
    nom: _, "~en";
    dat: _, "~en";
    ),
    // Neunkirchen: 31 words (china, vietnam, ragusa, flevoland, david, deutschland). Like Debes, except in 1 cell: gen sg.
    declension!("neunkirchen", 31, "~", like Debes;
    gen_: "~s", _;
    ),
    // Weißensee: 26 words (molise, drenthe, anke, florentine, herne, adele). Like Neustadt, except in 2 cells: nom pl, dat pl.
    declension!("weißensee", 26, "~", like Neustadt;
    nom: _, "~n";
    dat: _, "~n";
    ),
    // Dornfelder: 24 words (niederlande, zwillinge, fische, christel, rainer, reiner). Like Neunkirchen, except in 1 cell: dat pl.
    declension!("dornfelder", 24, "~", like Neunkirchen;
    dat: _, "~n";
    ),
    // Judentum: 14 words (judentum, abschlussdeich, abschlußdeich, volkssturm, untermenschentum, kurfürstendamm).
    declension!("judentum", 14, "~u~";
    nom: "~u~", "~ü~er";
    gen_: "~u~es", _;
    dat: _, "~ü~ern";
    ),
    // Aar: 13 words (ussr, udssr, bundeswehr, reichswehr, ddr, aar). Like Debes, except in 1 cell: dat pl.
    declension!("aar", 13, "~", like Debes;
    dat: _, "~n";
    ),
    // Heuet: 12 words (asean, adrian, spd, bertram, tschad, reinhold). Like Bayern, except in 1 cell: gen sg.
    declension!("heuet", 12, "~", like Bayern;
    gen_: "~|~s", _;
    ),
    // Pregel: 6 words (senegal, nordhalbkugel, südhalbkugel, balkanhalbinsel, ludolfzahl, pregel). Like Weißensee, except in 1 cell: gen sg.
    declension!("pregel", 6, "~", like Weißensee;
    gen_: "~", _;
    ),
    // Urknall: 5 words (urknall, sejmmarschall, friedrichshall, reichenhall, niedernhall). Like Judentum, except in 4 cells: nom sg, nom pl, gen sg, dat pl.
    declension!("urknall", 5, "~a~", like Judentum;
    nom: "~a~", "~ä~e";
    gen_: "~a~s", _;
    dat: _, "~ä~en";
    ),
    // Andreas: 5 words (andreas, johannes, theophilus, vitus, peloponnes). Like Debes, except in 2 cells: nom pl, dat pl.
    declension!("andreas", 5, "~", [gender: Masculine], like Debes;
    nom: _, "~se";
    dat: _, "~sen";
    ),
];
