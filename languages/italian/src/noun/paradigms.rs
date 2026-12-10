//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~o`, `mano`: the stem and `o`). A stem in two pieces (`~o~`, `capolista`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first.

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem pl: \"~- like programma\"`: the slot's cells are `programma`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `noun` (sg, pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem sg: $s0:tt;)?
     $(stem pl: $s1:tt;)?
     $(noun: $c0:tt, $c1:tt;)?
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
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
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

/// What a declension adds after each pattern of the one it is like (`with "", "ia" after "~"`: ``, or `ia`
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

/// An inherent feature's value, as `(feature, value)` by their places.
macro_rules! feature {
    (noun_gender: $v:ident) => {
        (0, crate::NounGender::$v as u8)
    };
}

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `mano`: 15,847 words.
    Mano,
    /// Like `mercatanzia`: 14,950 words.
    Mercatanzia,
    /// Like `lume`: 12,852 words.
    Lume,
    /// Like `autorità`: 6,930 words.
    Autorità,
    /// Like `testimonio`: 3,503 words.
    Testimonio,
    /// Like `programma`: 2,187 words.
    Programma,
    /// Like `mosca`: 1,270 words.
    Mosca,
    /// Like `banco`: 710 words.
    Banco,
    /// Like `traccia`: 277 words.
    Traccia,
    /// Like `capolista`: 78 words.
    Capolista,
    /// Like `mezzaluna`: 34 words.
    Mezzaluna,
    /// Like `gerarca`: 33 words.
    Gerarca,
    /// Like `spoiler`: 29 words.
    Spoiler,
    /// Like `braccio`: 21 words.
    Braccio,
    /// Like `proboviro`: 13 words.
    Proboviro,
    /// Like `uomo`: 12 words.
    Uomo,
    /// Like `acquaforte`: 10 words.
    Acquaforte,
    /// Like `superficie`: 8 words.
    Superficie,
    /// Like `cartasuga`: 7 words.
    Cartasuga,
    /// Like `scuolaguida`: 6 words.
    Scuolaguida,
    /// Like `capoccia`: 4 words.
    Capoccia,
    /// Like `heroon`: 4 words.
    Heroon,
    /// Like `capsa`: 3 words.
    Capsa,
    /// Like `doppiosenso`: 3 words.
    Doppiosenso,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 24] = [
        Declension::Mano,
        Declension::Mercatanzia,
        Declension::Lume,
        Declension::Autorità,
        Declension::Testimonio,
        Declension::Programma,
        Declension::Mosca,
        Declension::Banco,
        Declension::Traccia,
        Declension::Capolista,
        Declension::Mezzaluna,
        Declension::Gerarca,
        Declension::Spoiler,
        Declension::Braccio,
        Declension::Proboviro,
        Declension::Uomo,
        Declension::Acquaforte,
        Declension::Superficie,
        Declension::Cartasuga,
        Declension::Scuolaguida,
        Declension::Capoccia,
        Declension::Heroon,
        Declension::Capsa,
        Declension::Doppiosenso,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 24] = [
    // Mano: 15,847 words (zero, sabato, peso, centavo, libero, euro).
    declension!("mano", 15847, "~o", [noun_gender: Masculine];
    noun: "~o", "~i";
    ),
    // Mercatanzia: 14,950 words (aquila, acicula, aria, arietta, guerra, acacia).
    declension!("mercatanzia", 14950, "~a", [noun_gender: Feminine];
    noun: "~a", "~e";
    ),
    // Lume: 12,852 words (abate, lente, decade, seme, are, andante). Like Mano, except in 1 cell: noun sg.
    declension!("lume", 12852, "~e", like Mano;
    noun: "~e", _;
    ),
    // Autorità: 6,930 words (fa, abaca, abracadabra, quiz, nu, robot).
    declension!("autorità", 6930, "~";
    noun: "~", "~";
    ),
    // Testimonio: 3,503 words (radio, bancario, curio, scenario, pugio, sorcio). Like Mano, except in 1 cell: noun pl.
    declension!("testimonio", 3503, "~o", [noun_gender: Masculine], like Mano;
    noun: _, "~";
    ),
    // Programma: 2,187 words (abada, comma, plasma, miasma, papa, poeta). Like Mercatanzia.
    declension!("programma", 2187, "~a", like Mercatanzia;
    stem pl: "~- like programma";
    ),
    // Mosca: 1,270 words (replica, musica, pesca, riga, vacca, fuga). Like Mercatanzia, except in 1 cell: noun pl.
    declension!("mosca", 1270, "~a", [noun_gender: Feminine], like Mercatanzia;
    noun: _, "~he";
    ),
    // Banco: 710 words (guanaco, bongo, abaco, loco, mango, vinco). Like Mano, except in 1 cell: noun pl.
    declension!("banco", 710, "~o", [noun_gender: Masculine], like Mano;
    noun: _, "~hi";
    ),
    // Traccia: 277 words (faccia, pioggia, pronuncia, fascia, lancia, goccia). Like Capsa with `` after each pattern (`ia` after ~).
    declension!("traccia", 277, "~ia", [noun_gender: Feminine], like Capsa with "", "ia" after "~";
    ),
    // Capolista: 78 words (capotavola, capobranco, caporeparto, capolinea, bagnoschiuma, capogruppo). Like Mano with `~` after each pattern.
    declension!("capolista", 78, "~o~", like Mano with "~";
    ),
    // Mezzaluna: 34 words (terracotta, belladonna, capasanta, mezzaluna, primadonna, terraferma). Like Mercatanzia with `~a` after each pattern (`~e` after e).
    declension!("mezzaluna", 34, "~a~a", [noun_gender: Feminine], like Mercatanzia with "~a", "~e" after "e";
    ),
    // Gerarca: 33 words (transfuga, auriga, collega, monarca, tetrarca, gerarca). Like Mercatanzia, except in 1 cell: noun pl.
    declension!("gerarca", 33, "~a", like Mercatanzia;
    noun: _, "~hi";
    ),
    // Spoiler: 29 words (boy, croissant, fan, magazine, manager, noodle). Like Autorità, except in 1 cell: noun pl.
    declension!("spoiler", 29, "~", like Autorità;
    noun: _, "~s";
    ),
    // Braccio: 21 words (uovo, labbro, braccio, centinaio, migliaio, ginocchio). Like Mano, except in 1 cell: noun pl.
    declension!("braccio", 21, "~o", [noun_gender: Masculine], like Mano;
    noun: _, "~a";
    ),
    // Proboviro: 13 words (altoforno, bassofondo, camposanto, caposcarico, collotorto, proboviro). Like Mano with `~i` after each pattern (`~o` after o).
    declension!("proboviro", 13, "~o~o", [noun_gender: Masculine], like Mano with "~i", "~o" after "o";
    ),
    // Uomo: 12 words (homo, uomo, galantuomo, gentiluomo, superuomo, nobiluomo). Like Mano, except in 1 cell: noun pl.
    declension!("uomo", 12, "~o", [noun_gender: Masculine], like Mano;
    noun: _, "~ini";
    ),
    // Acquaforte: 10 words (mezzanotte, malafede, cassaforte, mezzanave, acquaforte, piazzaforte). Like Mercatanzia with `~e` after each pattern (`~i` after e).
    declension!("acquaforte", 10, "~a~e", like Mercatanzia with "~e", "~i" after "e";
    ),
    // Superficie: 8 words (moglie, superficie, effigie, aviosuperficie, ipersuperficie, isosuperficie). Like Lume, except in 1 cell: noun pl.
    declension!("superficie", 8, "~e", [noun_gender: Feminine], like Lume;
    noun: _, "~";
    ),
    // Cartasuga: 7 words (cappalunga, cassapanca, cartasuga, gambasecca, mezzasega, puntasecca). Like Mercatanzia with `~a` after each pattern (`~he` after e).
    declension!("cartasuga", 7, "~a~a", [noun_gender: Feminine], like Mercatanzia with "~a", "~he" after "e";
    ),
    // Scuolaguida: 6 words (cartacarbone, scuolaguida, spinacristi, zappacavallo, bimbaminkia, mostramercato). Like Mercatanzia with `~` after each pattern.
    declension!("scuolaguida", 6, "~a~", [noun_gender: Feminine], like Mercatanzia with "~";
    ),
    // Capoccia: 4 words (maracaia, capoccia, correggia, porteria). Like Mercatanzia, except in 1 cell: noun pl.
    declension!("capoccia", 4, "~a", like Mercatanzia;
    noun: _, "~";
    ),
    // Heroon: 4 words (rhyton, heroon, megaron, abaton). Like Testimonio with `a` after each pattern (`n` after o).
    declension!("heroon", 4, "~on", [noun_gender: Masculine], like Testimonio with "a", "n" after "o";
    ),
    // Capsa: 3 words (tabula, fabula, capsa). Like Mercatanzia, except in 1 cell: noun sg.
    declension!("capsa", 3, "~", [noun_gender: Feminine], like Mercatanzia;
    noun: "~", _;
    ),
    // Doppiosenso: 3 words (doppiovetro, occhiogrosso, doppiosenso). Like Testimonio with `~i` after each pattern (`~o` after o).
    declension!("doppiosenso", 3, "~o~o", [noun_gender: Masculine], like Testimonio with "~i", "~o" after "o";
    ),
];
