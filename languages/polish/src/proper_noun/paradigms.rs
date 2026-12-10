//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~a`, `dąbrowa`: the stem and `a`). A stem in two pieces (`~ó~`, `aleksandrów`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A capital (`I`)
//! is a class letter: a harmony law in `laws.rs` writes it, by the
//! letter before it. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ˇ`: `melchizedek`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~- like zachariasz\"`: the slot's cells are `zachariasz`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom` (sg, pl)
/// `gen_` (sg, pl)
/// `dat` (sg, pl)
/// `acc` (sg, pl)
/// `ins` (sg, pl)
/// `loc` (sg, pl)
/// `voc` (sg, pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem pl: $s1:tt;)?
     $(stem gen_sg: $s2:tt;)?
     $(nom: $c0:tt, $c1:tt;)?
     $(gen_: $c2:tt, $c3:tt;)?
     $(dat: $c4:tt, $c5:tt;)?
     $(acc: $c6:tt, $c7:tt;)?
     $(ins: $c8:tt, $c9:tt;)?
     $(loc: $c10:tt, $c11:tt;)?
     $(voc: $c12:tt, $c13:tt;)?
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
                $(flexion::cell!($c8),)? "\t",
                $(flexion::cell!($c9),)? "\t",
                $(flexion::cell!($c10),)? "\t",
                $(flexion::cell!($c11),)? "\t",
                $(flexion::cell!($c12),)? "\t",
                $(flexion::cell!($c13),)? "\t",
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

/// An inherent feature's value, as `(feature, value)` by their places.
macro_rules! feature {
    (gender: $v:ident) => {
        (0, crate::Gender::$v as u8)
    };
}

/// A view: per cell (in the cells' order), the cell of the declension it is
/// like that it reads (`acc_as_gen`: one value read as another).
const ACC_AS_GEN: [u16; 14] = [0, 1, 2, 3, 4, 5, 2, 3, 8, 9, 10, 11, 12, 13];

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `zachariasz`: 6,228 words.
    Zachariasz,
    /// Like `dąbrowa`: 1,510 words.
    Dąbrowa,
    /// Like `zełenski`: 1,157 words.
    Zełenski,
    /// Like `melchizedek`: 502 words.
    Melchizedek,
    /// Like `jeroboam`: 482 words.
    Jeroboam,
    /// Like `grabowiecka`: 465 words.
    Grabowiecka,
    /// Like `goń`: 417 words.
    Goń,
    /// Like `wituś`: 321 words.
    Wituś,
    /// Like `filadelfia`: 299 words.
    Filadelfia,
    /// Like `birmingham`: 280 words.
    Birmingham,
    /// Like `żubr`: 280 words.
    Żubr,
    /// Like `wit`: 277 words.
    Wit,
    /// Like `góra`: 245 words.
    Góra,
    /// Like `polana`: 226 words.
    Polana,
    /// Like `lipowiec`: 184 words.
    Lipowiec,
    /// Like `boniec`: 144 words.
    Boniec,
    /// Like `aleksandrów`: 113 words.
    Aleksandrów,
    /// Like `natolin`: 90 words.
    Natolin,
    /// Like `bać`: 81 words.
    Bać,
    /// Like `grodzisk`: 80 words.
    Grodzisk,
    /// Like `bagno`: 65 words.
    Bagno,
    /// Like `rak`: 64 words.
    Rak,
    /// Like `racławice`: 59 words.
    Racławice,
    /// Like `lipiny`: 54 words.
    Lipiny,
    /// Like `jabłonka`: 54 words.
    Jabłonka,
    /// Like `buk`: 50 words.
    Buk,
    /// Like `liverpool`: 45 words.
    Liverpool,
    /// Like `krzyż`: 40 words.
    Krzyż,
    /// Like `horacy`: 40 words.
    Horacy,
    /// Like `biskaja`: 38 words.
    Biskaja,
    /// Like `idec`: 38 words.
    Idec,
    /// Like `depo`: 38 words.
    Depo,
    /// Like `łabędź`: 35 words.
    Łabędź,
    /// Like `modlibóg`: 35 words.
    Modlibóg,
    /// Like `głów`: 35 words.
    Głów,
    /// Like `guzy`: 33 words.
    Guzy,
    /// Like `piór`: 33 words.
    Piór,
    /// Like `września`: 32 words.
    Września,
    /// Like `tatary`: 31 words.
    Tatary,
    /// Like `wola`: 30 words.
    Wola,
    /// Like `kamień`: 29 words.
    Kamień,
    /// Like `dąbie`: 28 words.
    Dąbie,
    /// Like `drost`: 26 words.
    Drost,
    /// Like `kryszna`: 26 words.
    Kryszna,
    /// Like `oleśnica`: 23 words.
    Oleśnica,
    /// Like `kościuszko`: 21 words.
    Kościuszko,
    /// Like `tosia`: 21 words.
    Tosia,
    /// Like `bolko`: 21 words.
    Bolko,
    /// Like `anula`: 20 words.
    Anula,
    /// Like `grodzisko`: 19 words.
    Grodzisko,
    /// Like `stoczek`: 18 words.
    Stoczek,
    /// Like `wąż`: 17 words.
    Wąż,
    /// Like `świętokrzyskie`: 17 words.
    Świętokrzyskie,
    /// Like `pcim`: 16 words.
    Pcim,
    /// Like `malec`: 16 words.
    Malec,
    /// Like `ostrowiec`: 15 words.
    Ostrowiec,
    /// Like `liberec`: 15 words.
    Liberec,
    /// Like `wesoła`: 14 words.
    Wesoła,
    /// Like `szaweł`: 14 words.
    Szaweł,
    /// Like `naaman`: 14 words.
    Naaman,
    /// Like `magda`: 13 words.
    Magda,
    /// Like `głód`: 13 words.
    Głód,
    /// Like `powązki`: 12 words.
    Powązki,
    /// Like `obed`: 11 words.
    Obed,
    /// Like `tola`: 11 words.
    Tola,
    /// Like `noe`: 10 words.
    Noe,
    /// Like `apacz`: 10 words.
    Apacz,
    /// Like `wyszogród`: 10 words.
    Wyszogród,
    /// Like `knefel`: 10 words.
    Knefel,
    /// Like `piaseczno`: 10 words.
    Piaseczno,
    /// Like `wywrót`: 10 words.
    Wywrót,
    /// Like `ania`: 9 words.
    Ania,
    /// Like `lewi`: 8 words.
    Lewi,
    /// Like `mól`: 8 words.
    Mól,
    /// Like `kokot`: 8 words.
    Kokot,
    /// Like `pompeje`: 7 words.
    Pompeje,
    /// Like `koziec`: 7 words.
    Koziec,
    /// Like `bugiel`: 7 words.
    Bugiel,
    /// Like `aśka`: 7 words.
    Aśka,
    /// Like `szerlok`: 6 words.
    Szerlok,
    /// Like `stasiek`: 6 words.
    Stasiek,
    /// Like `triest`: 6 words.
    Triest,
    /// Like `japet`: 6 words.
    Japet,
    /// Like `grójec`: 6 words.
    Grójec,
    /// Like `bydgoszcz`: 6 words.
    Bydgoszcz,
    /// Like `trzyniec`: 5 words.
    Trzyniec,
    /// Like `stambuł`: 5 words.
    Stambuł,
    /// Like `woźniki`: 5 words.
    Woźniki,
    /// Like `cpn`: 5 words.
    Cpn,
    /// Like `biniek`: 5 words.
    Biniek,
    /// Like `stary`: 5 words.
    Stary,
    /// Like `cały`: 5 words.
    Cały,
    /// Like `jacuś`: 5 words.
    Jacuś,
    /// Like `ustronie`: 5 words.
    Ustronie,
    /// Like `antyle`: 5 words.
    Antyle,
    /// Like `maryja`: 5 words.
    Maryja,
    /// Like `śnieżka`: 4 words.
    Śnieżka,
    /// Like `wsół`: 4 words.
    Wsół,
    /// Like `witek`: 4 words.
    Witek,
    /// Like `ali`: 4 words.
    Ali,
    /// Like `tadeusz`: 4 words.
    Tadeusz,
    /// Like `prypeć`: 4 words.
    Prypeć,
    /// Like `józia`: 4 words.
    Józia,
    /// Like `nykiel`: 4 words.
    Nykiel,
    /// Like `kieś`: 4 words.
    Kieś,
    /// Like `borek`: 4 words.
    Borek,
    /// Like `estera`: 4 words.
    Estera,
    /// Like `iwo`: 3 words.
    Iwo,
    /// Like `węgry`: 3 words.
    Węgry,
    /// Like `ariel`: 3 words.
    Ariel,
    /// Like `fiszer`: 3 words.
    Fiszer,
    /// Like `idzi`: 3 words.
    Idzi,
    /// Like `bysiec`: 3 words.
    Bysiec,
    /// Like `jawor`: 3 words.
    Jawor,
    /// Like `azor`: 3 words.
    Azor,
    /// Like `wlazło`: 3 words.
    Wlazło,
    /// Like `jagiełło`: 3 words.
    Jagiełło,
    /// Like `kiec`: 3 words.
    Kiec,
    /// Like `barycza`: 3 words.
    Barycza,
    /// Like `prl`: 3 words.
    Prl,
    /// Like `natalli`: 3 words.
    Natalli,
    /// Like `dauha`: 3 words.
    Dauha,
    /// Like `cło`: 3 words.
    Cło,
    /// Like `iruś`: 3 words.
    Iruś,
    /// Like `gąsiorów`: 3 words.
    Gąsiorów,
    /// Like `bbwr`: 3 words.
    Bbwr,
    /// Like `guzda`: 3 words.
    Guzda,
    /// Like `kuty`: 3 words.
    Kuty,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 128] = [
        Declension::Zachariasz,
        Declension::Dąbrowa,
        Declension::Zełenski,
        Declension::Melchizedek,
        Declension::Jeroboam,
        Declension::Grabowiecka,
        Declension::Goń,
        Declension::Wituś,
        Declension::Filadelfia,
        Declension::Birmingham,
        Declension::Żubr,
        Declension::Wit,
        Declension::Góra,
        Declension::Polana,
        Declension::Lipowiec,
        Declension::Boniec,
        Declension::Aleksandrów,
        Declension::Natolin,
        Declension::Bać,
        Declension::Grodzisk,
        Declension::Bagno,
        Declension::Rak,
        Declension::Racławice,
        Declension::Lipiny,
        Declension::Jabłonka,
        Declension::Buk,
        Declension::Liverpool,
        Declension::Krzyż,
        Declension::Horacy,
        Declension::Biskaja,
        Declension::Idec,
        Declension::Depo,
        Declension::Łabędź,
        Declension::Modlibóg,
        Declension::Głów,
        Declension::Guzy,
        Declension::Piór,
        Declension::Września,
        Declension::Tatary,
        Declension::Wola,
        Declension::Kamień,
        Declension::Dąbie,
        Declension::Drost,
        Declension::Kryszna,
        Declension::Oleśnica,
        Declension::Kościuszko,
        Declension::Tosia,
        Declension::Bolko,
        Declension::Anula,
        Declension::Grodzisko,
        Declension::Stoczek,
        Declension::Wąż,
        Declension::Świętokrzyskie,
        Declension::Pcim,
        Declension::Malec,
        Declension::Ostrowiec,
        Declension::Liberec,
        Declension::Wesoła,
        Declension::Szaweł,
        Declension::Naaman,
        Declension::Magda,
        Declension::Głód,
        Declension::Powązki,
        Declension::Obed,
        Declension::Tola,
        Declension::Noe,
        Declension::Apacz,
        Declension::Wyszogród,
        Declension::Knefel,
        Declension::Piaseczno,
        Declension::Wywrót,
        Declension::Ania,
        Declension::Lewi,
        Declension::Mól,
        Declension::Kokot,
        Declension::Pompeje,
        Declension::Koziec,
        Declension::Bugiel,
        Declension::Aśka,
        Declension::Szerlok,
        Declension::Stasiek,
        Declension::Triest,
        Declension::Japet,
        Declension::Grójec,
        Declension::Bydgoszcz,
        Declension::Trzyniec,
        Declension::Stambuł,
        Declension::Woźniki,
        Declension::Cpn,
        Declension::Biniek,
        Declension::Stary,
        Declension::Cały,
        Declension::Jacuś,
        Declension::Ustronie,
        Declension::Antyle,
        Declension::Maryja,
        Declension::Śnieżka,
        Declension::Wsół,
        Declension::Witek,
        Declension::Ali,
        Declension::Tadeusz,
        Declension::Prypeć,
        Declension::Józia,
        Declension::Nykiel,
        Declension::Kieś,
        Declension::Borek,
        Declension::Estera,
        Declension::Iwo,
        Declension::Węgry,
        Declension::Ariel,
        Declension::Fiszer,
        Declension::Idzi,
        Declension::Bysiec,
        Declension::Jawor,
        Declension::Azor,
        Declension::Wlazło,
        Declension::Jagiełło,
        Declension::Kiec,
        Declension::Barycza,
        Declension::Prl,
        Declension::Natalli,
        Declension::Dauha,
        Declension::Cło,
        Declension::Iruś,
        Declension::Gąsiorów,
        Declension::Bbwr,
        Declension::Guzda,
        Declension::Kuty,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 128] = [
    // Zachariasz: 6,228 words (achilles, daniel, allah, zeus, adonis, sokrates).
    declension!("zachariasz", 6228, "~", [gender: MasculinePersonal];
    stem lemma: "~- like zachariasz";
    stem gen_sg: "~- like zachariasz";
    nom: _, "~owie";
    ),
    // Dąbrowa: 1,510 words (angola, malta, panama, rwanda, uganda, abdera). Like Zachariasz, except in 5 cells: gen sg, dat sg, ins sg, loc sg, voc sg.
    declension!("dąbrowa", 1510, "~a", like Zachariasz;
    stem lemma: "~- like dąbrowa";
    gen_: "~y", _;
    dat: "~ie", _;
    ins: "~ą", _;
    loc: "~ie", _;
    voc: "~o", _;
    ),
    // Zełenski: 1,157 words (wierzbowski, loki, kowalski, zamojski, wiśniewski, dąbrowski).
    declension!("zełenski", 1157, "~ki", [gender: MasculinePersonal];
    stem gen_sg: "~ki- like zełenski";
    nom: "~ki", "~cy";
    acc: "~kiego", _;
    ),
    // Melchizedek: 502 words (melchizedek, marek, janek, radek, strzelec, jacek). Like Zachariasz with `ˇ` after each pattern.
    declension!("melchizedek", 502, "~ˇ", [gender: MasculinePersonal], like Zachariasz with "ˇ";
    ),
    // Jeroboam: 482 words (fabian, edward, darwin, leon, milan, jan). Like Zachariasz, except in 2 cells: loc sg, voc sg.
    declension!("jeroboam", 482, "~", [gender: MasculinePersonal], like Zachariasz;
    loc: "~ie", _;
    voc: "~ie", _;
    ),
    // Grabowiecka: 465 words (kowalska, wiśniewska, racka, rzeczpospolita, wróblewska, szymańska).
    declension!("grabowiecka", 465, "~a", [gender: Feminine];
    nom: "~a", "~ie";
    gen_: "~iej", "~ich";
    dat: "~iej", "~im";
    acc: "~ą", "~ie";
    ins: "~ą", "~imi";
    loc: "~iej", "~ich";
    voc: "~a", _;
    ),
    // Goń: 417 words (gwiazdoń, dereń, jeleń, cichoń, szerszeń, korzeń).
    declension!("goń", 417, "~ń", [gender: MasculinePersonal];
    stem gen_sg: "~ni- like goń";
    nom: "~ń", "~niowie";
    acc: "~nia", _;
    ),
    // Wituś: 321 words (łoś, adaś, kubuś, grześ, jaś, krzyś).
    declension!("wituś", 321, "~ś", [gender: MasculinePersonal];
    stem gen_sg: "~si- like goń";
    nom: "~ś", "~siowie";
    acc: "~sia", _;
    ),
    // Filadelfia: 299 words (estonia, albania, armenia, gambia, liberia, mongolia). Like Dąbrowa, except in 6 cells: nom pl, gen sg, gen pl, dat sg, acc pl, loc sg.
    declension!("filadelfia", 299, "~a", [gender: Feminine], like Dąbrowa;
    nom: _, "~e";
    gen_: "~i", "~i";
    dat: "~i", _;
    acc: _, "~e";
    loc: "~i", _;
    ),
    // Birmingham: 280 words (bhutan, honduras, iran, laos, liechtenstein, mauritius). Like Jeroboam, except in 2 cells: nom pl, acc sg.
    declension!("birmingham", 280, "~", [gender: MasculineInanimate], like Jeroboam;
    stem gen_sg: "~- like birmingham";
    nom: _, "~y";
    acc: "~", _;
    ),
    // Żubr: 280 words (jupiter, hitler, bor, car, minotaur, weber). Like Zachariasz, except in 2 cells: loc sg, voc sg.
    declension!("żubr", 280, "~", [gender: MasculinePersonal], like Zachariasz;
    loc: "~ze", _;
    voc: "~ze", _;
    ),
    // Wit: 277 words (albert, robert, herbert, gnat, gut, lot).
    declension!("wit", 277, "~t", [gender: MasculinePersonal];
    stem lemma: "~t- like zachariasz";
    nom: _, "~towie";
    gen_: "~ta", "~tów";
    dat: "~towi", "~tom";
    acc: _, "~tów";
    ins: "~tem", "~tami";
    loc: "~cie", "~tach";
    voc: "~cie", _;
    ),
    // Góra: 245 words (lusaka, polska, alaska, nebraska, spica, dhaka). Like Dąbrowa, except in 2 cells: dat sg, loc sg.
    declension!("góra", 245, "~a", like Dąbrowa;
    dat: "~ze", _;
    loc: "~ze", _;
    ),
    // Polana: 226 words (botswana, ghana, grenada, alberta, laura, barcelona). Like Dąbrowa, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("polana", 226, "~a", [gender: Feminine], like Dąbrowa;
    nom: _, "~y";
    gen_: _, "~";
    acc: _, "~y";
    ),
    // Lipowiec: 184 words (niemiec, krawiec, kupiec, samiec, mrowiec, adamiec).
    declension!("lipowiec", 184, "~iec", [gender: MasculinePersonal];
    stem lemma: "~- like lipowiec";
    stem gen_sg: "~c- like lipowiec";
    nom: _, "~cowie";
    ),
    // Boniec: 144 words (chowaniec, marciniec, szymaniec, wawrzyniec, szafraniec, boniec).
    declension!("boniec", 144, "~niec", [gender: MasculinePersonal];
    stem gen_sg: "~ńc- like boniec";
    nom: "~niec", "~ńcowie";
    acc: "~ńca", _;
    ),
    // Aleksandrów: 113 words (kraków, kijów, kościół, tarnów, chorzów, kiszyniów).
    declension!("aleksandrów", 113, "~ó~", [gender: MasculineInanimate];
    stem lemma: "~ó~- like birmingham";
    stem gen_sg: "~o~- like aleksandrów";
    nom: _, "~o~y";
    ),
    // Natolin: 90 words (berlin, dublin, tallinn, ursus, będzin, szczecin). Like Birmingham, except in 1 cell: gen sg.
    declension!("natolin", 90, "~", [gender: MasculineInanimate], like Birmingham;
    gen_: "~a", _;
    ),
    // Bać: 81 words (zamość, kopeć, kuć, steć, pyć, nogieć).
    declension!("bać", 81, "~ć", [gender: MasculinePersonal];
    stem gen_sg: "~ci- like goń";
    nom: "~ć", "~ciowie";
    acc: "~cia", _;
    ),
    // Grodzisk: 80 words (johannesburg, hamburg, gdańsk, strasburg, wikisłownik, petersburg). Like Natolin, except in 5 cells: nom pl, acc pl, ins sg, loc sg, voc sg.
    declension!("grodzisk", 80, "~", [gender: MasculineInanimate], like Natolin;
    nom: _, "~i";
    acc: _, "~i";
    ins: "~iem", _;
    loc: "~u", _;
    voc: "~u", _;
    ),
    // Bagno: 65 words (brno, gestapo, kosowo, wilno, berno, sarajewo). Like Krzyż with `` after each pattern (`o` after ~), except in 3 cells: dat sg, loc sg, voc sg.
    declension!("bagno", 65, "~o", [gender: Neuter], like Krzyż with "", "o" after "~";
    dat: "~u", _;
    loc: "~ie", _;
    voc: "~o", _;
    ),
    // Rak: 64 words (balzac, oleg, habsburg, delong, śnieg, maciąg). Like Zachariasz, except in 1 cell: ins sg.
    declension!("rak", 64, "~", [gender: MasculinePersonal], like Zachariasz;
    ins: "~iem", _;
    ),
    // Racławice: 59 words (katowice, gliwice, łużyce, police, pardubice, wilamowice).
    declension!("racławice", 59, "~e";
    nom: "~e", "~e";
    gen_: _, "~";
    dat: _, "~om";
    acc: _, "~e";
    ins: _, "~ami";
    loc: _, "~ach";
    ),
    // Lipiny: 54 words (włochy, chiny, alpy, karpaty, ryby, ateny). Like Racławice, except in 3 cells: nom sg, nom pl, acc pl.
    declension!("lipiny", 54, "~y", like Racławice;
    nom: "~y", "~y";
    acc: _, "~y";
    ),
    // Jabłonka: 54 words (blanka, danka, bianka, anka, agnieszka, franciszka).
    declension!("jabłonka", 54, "~ka", [gender: Feminine];
    stem lemma: "~k- like dąbrowa";
    nom: _, "~ki";
    gen_: "~ki", "~ek";
    dat: "~ce", "~kom";
    acc: _, "~ki";
    ins: "~ką", "~kami";
    loc: "~ce", "~kach";
    voc: "~ko", _;
    ),
    // Buk: 50 words (quebec, bangkok, salzburg, reykjavik, reykjavík, irak). Like Grodzisk, except in 6 cells: nom pl, gen pl, dat pl, acc pl, ins pl, loc pl.
    declension!("buk", 50, "~", [gender: MasculineInanimate], like Grodzisk;
    stem gen_sg: "~- like buk";
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    acc: _, derived;
    ins: _, derived;
    loc: _, derived;
    ),
    // Liverpool: 45 words (nepal, senegal, kabul, liverpool, tanach, bristol). Like Zachariasz, except in 5 cells: nom pl, gen sg, gen pl, acc sg, acc pl.
    declension!("liverpool", 45, "~", [gender: MasculineInanimate], like Zachariasz;
    nom: _, "~e";
    gen_: "~I", "~i";
    acc: "~", "~e";
    ),
    // Krzyż: 40 words (paryż, izrael, kreml, konstantynopol, wałbrzych, czarnobyl). Like Buk, except in 4 cells: gen sg, ins sg, loc sg, voc sg.
    declension!("krzyż", 40, "~", [gender: MasculineInanimate], like Buk;
    gen_: "~a", _;
    ins: "~em", _;
    loc: "~I", _;
    voc: "~I", _;
    ),
    // Horacy: 40 words (hilary, merkury, jerzy, grozny, ksawery, maurycy).
    declension!("horacy", 40, "~y", [gender: MasculinePersonal];
    stem gen_sg: "~- like horacy";
    nom: "~y", "~owie";
    acc: "~ego", _;
    ),
    // Biskaja: 38 words (gaja, adygeja, czaja, leja, żmija, śmieja).
    declension!("biskaja", 38, "~ja";
    stem lemma: "~j- like dąbrowa";
    nom: _, "~jowie";
    gen_: "~i", "~jów";
    dat: "~i", "~jom";
    acc: _, "~jów";
    ins: "~ją", "~jami";
    loc: "~i", "~jach";
    voc: "~jo", _;
    ),
    // Idec: 38 words (vogel, nobel, riedel, hegel, fogel, wróbel).
    declension!("idec", 38, "~e~", [gender: MasculinePersonal];
    stem gen_sg: "~~- like goń";
    nom: "~e~", "~~owie";
    acc: "~~a", _;
    ),
    // Depo: 38 words (ziobro, nabagło, namysło, czuryło, wojdyło, wojtyło). Like Dąbrowa.
    declension!("depo", 38, "~o", [gender: MasculinePersonal], like Dąbrowa;
    stem lemma: "~- like szczerbo";
    ),
    // Łabędź: 35 words (łabędź, niedźwiedź, żołądź, wlaź, śliź, paź).
    declension!("łabędź", 35, "~ź", [gender: MasculinePersonal];
    stem gen_sg: "~zi- like goń";
    nom: "~ź", "~ziowie";
    acc: "~zia", _;
    ),
    // Modlibóg: 35 words (bóg, modlibóg, koziróg, barłóg, zbróg, sajnóg). Like Rak with `ˇ` after each pattern.
    declension!("modlibóg", 35, "~ˇ", [gender: MasculinePersonal], like Rak with "ˇ";
    ),
    // Głów: 35 words (bóbr, mosór, szymków, tomków, głów, myśków). Like Aleksandrów, except in 1 cell: nom pl.
    declension!("głów", 35, "~ó~", like Aleksandrów as ACC_AS_GEN;
    stem gen_sg: "~o~- like głów";
    nom: _, "~o~owie";
    ),
    // Guzy: 33 words (rudy, konieczny, chudy, zimny, tłusty, kościelny). Like Horacy, except in 1 cell: nom pl.
    declension!("guzy", 33, "~y", [gender: MasculinePersonal], like Horacy;
    nom: _, "~i";
    ),
    // Piór: 33 words (aleksander, sylwester, luter, szczypiór, stompór, stąpór). Like Żubr with `ˇ` after each pattern.
    declension!("piór", 33, "~ˇ", [gender: MasculinePersonal], like Żubr with "ˇ";
    ),
    // Września: 32 words (praia, ziemia, gdynia, bośnia, bogatynia, rędzia). Like Dąbrowa, except in 3 cells: gen sg, dat sg, loc sg.
    declension!("września", 32, "~a", like Dąbrowa;
    gen_: "~", _;
    dat: "~", _;
    loc: "~", _;
    ),
    // Tatary: 31 words (andy, bahamy, sudety, malediwy, tychy, azory). Like Lipiny, except in 1 cell: gen pl.
    declension!("tatary", 31, "~y", [gender: MasculineInanimate], like Lipiny;
    gen_: _, "~ów";
    ),
    // Wola: 30 words (soja, troja, toskania, zorza, bitynia, kania). Like Dąbrowa, except in 3 cells: gen sg, dat sg, loc sg.
    declension!("wola", 30, "~a", like Dąbrowa;
    gen_: "~i", _;
    dat: "~i", _;
    loc: "~i", _;
    ),
    // Kamień: 29 words (poznań, erywań, toruń, kazań, kamień, zwoleń). Like Goń, except in 7 cells: nom pl, gen pl, dat pl, acc sg, acc pl, ins pl, ….
    declension!("kamień", 29, "~ń", [gender: MasculineInanimate], like Goń;
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    acc: "~ń", derived;
    ins: _, derived;
    loc: _, derived;
    ),
    // Dąbie: 28 words (słońce, google, naddniestrze, zabrze, opole, mazowsze). Like Krzyż with `` after each pattern (`e` after ~), except in 2 cells: dat sg, voc sg.
    declension!("dąbie", 28, "~e", [gender: Neuter], like Krzyż with "", "e" after "~";
    dat: "~I", _;
    voc: "~e", _;
    ),
    // Drost: 26 words (ernest, august, drost, chwast, świst, miensopust).
    declension!("drost", 26, "~st", [gender: MasculinePersonal];
    stem lemma: "~st- like zachariasz";
    nom: _, "~stowie";
    gen_: "~sta", "~stów";
    dat: "~stowI", "~stom";
    acc: _, "~stów";
    ins: "~stem", "~stami";
    loc: "~ście", "~stach";
    voc: "~ście", _;
    ),
    // Kryszna: 26 words (westa, basta, starosta, kapusta, chrapusta, bembnista). Like Dąbrowa with `ˇ` after each pattern.
    declension!("kryszna", 26, "~aˇ", like Dąbrowa with "ˇ";
    ),
    // Oleśnica: 23 words (kieca, rząca, rzońca, grzeca, gaca, nieróbca). Like Dąbrowa, except in 2 cells: dat sg, loc sg.
    declension!("oleśnica", 23, "~a", like Dąbrowa;
    dat: "~y", _;
    loc: "~y", _;
    ),
    // Kościuszko: 21 words (legutko, adaśko, żelazko, kołodko, florko, hatko). Like Jabłonka, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("kościuszko", 21, "~ko", [gender: MasculinePersonal], like Jabłonka;
    stem lemma: "~k- like szczerbo";
    nom: _, "~kowie";
    gen_: _, "~ków";
    acc: _, "~ków";
    ),
    // Tosia: 21 words (asia, basia, małgosia, joasia, kasia, krysia).
    declension!("tosia", 21, "~sia", [gender: Feminine];
    stem lemma: "~si- like dąbrowa";
    nom: _, "~sie";
    gen_: "~si", "~ś";
    dat: "~si", "~siom";
    acc: _, "~sie";
    ins: "~sią", "~siami";
    loc: "~si", "~siach";
    voc: "~siI", _;
    ),
    // Bolko: 21 words (romeo, apollo, janko, łemko, stanko, gucio). Like Zachariasz with `` after each pattern (`o` after ~).
    declension!("bolko", 21, "~o", [gender: MasculinePersonal], like Zachariasz with "", "o" after "~";
    ),
    // Anula: 20 words (manila, daniela, pamela, gabriela, nikola, kamila). Like Filadelfia, except in 1 cell: gen pl.
    declension!("anula", 20, "~a", [gender: Feminine], like Filadelfia;
    gen_: _, "~";
    ),
    // Grodzisko: 19 words (kongo, maroko, portoryko, lipsko, bielsko, giżycko). Like Buk with `` after each pattern (`o` after ~), except in 3 cells: gen sg, dat sg, voc sg.
    declension!("grodzisko", 19, "~o", [gender: Neuter], like Buk with "", "o" after "~";
    gen_: "~a", _;
    dat: "~u", _;
    voc: "~o", _;
    ),
    // Stoczek: 18 words (turek, włocławek, targówek, lądek, ozimek, koziołeczek). Like Grodzisk with `ˇ` after each pattern.
    declension!("stoczek", 18, "~ˇ", like Grodzisk with "ˇ";
    ),
    // Wąż: 17 words (gabriel, anatol, wikłacz, babicz, motyl, wąż). Like Zachariasz, except in 2 cells: gen pl, acc pl.
    declension!("wąż", 17, "~", [gender: MasculinePersonal], like Zachariasz;
    gen_: _, "~y";
    acc: _, "~y";
    ),
    // Świętokrzyskie: 17 words (stare, komory, świętokrzyskie, równe, ateneum, kamieńskie). Like Buk.
    declension!("świętokrzyskie", 17, "~", like Buk;
    stem gen_sg: "~- like świętokrzyskie";
    ),
    // Pcim: 16 words (wrocław, zagrzeb, radom, bytom, oświęcim, jarząb). Like Buk, except in 4 cells: gen sg, dat sg, loc sg, voc sg.
    declension!("pcim", 16, "~", like Buk;
    gen_: "~ia", _;
    dat: "~iowi", _;
    loc: "~iI", _;
    voc: "~iI", _;
    ),
    // Malec: 16 words (niger, malec, michalec, pawelec, kawalec, wujec). Like Idec, except in 1 cell: voc sg.
    declension!("malec", 16, "~e~", like Idec;
    voc: "~~ze", _;
    ),
    // Ostrowiec: 15 words (sosnowiec, królewiec, żywiec, śmigiel, drzewiec, bolesławiec). Like Idec, except in 2 cells: nom pl, acc pl.
    declension!("ostrowiec", 15, "~ie~", like Idec;
    stem lemma: "~ie~- like birmingham";
    nom: _, "~~e";
    acc: _, "~~e";
    ),
    // Liberec: 15 words (liberec, narew, dunajec, zgorzelec, racibórz, mielec). Like Krzyż with `ˇ` after each pattern.
    declension!("liberec", 15, "~ˇ", like Krzyż with "ˇ";
    ),
    // Wesoła: 14 words (szczęsna, górna, biała, fiszerowa, dubna, iłowa).
    declension!("wesoła", 14, "~a", [gender: Feminine];
    stem gen_sg: "~- like wesoła";
    nom: "~a", "~e";
    acc: "~ą", _;
    ),
    // Szaweł: 14 words (paweł, sokół, popiół, gaweł, bawół, suchodół).
    declension!("szaweł", 14, "~łˇ", [gender: MasculinePersonal];
    nom: "~łˇ", "~łowieˇ";
    gen_: "~łaˇ", "~łówˇ";
    dat: "~łowiˇ", "~łomˇ";
    acc: "~łaˇ", "~łówˇ";
    ins: "~łemˇ", "~łamiˇ";
    loc: "~leˇ", "~łachˇ";
    voc: "~leˇ", _;
    ),
    // Naaman: 14 words (charon, alfred, bernard, enceladus, oberon, kain). Like Jeroboam, except in 1 cell: nom pl.
    declension!("naaman", 14, "~", [gender: MasculinePersonal], like Jeroboam;
    nom: _, "~i";
    ),
    // Magda: 13 words (rebeka, monika, marika, dominika, ameryka, lubeka). Like Polana, except in 2 cells: dat sg, loc sg.
    declension!("magda", 13, "~a", [gender: Feminine], like Polana;
    dat: "~zie", _;
    loc: "~zie", _;
    ),
    // Głód: 13 words (drozd, zaród, mrzygłód, pogłód, wrzód, ziemichód). Like Obed with `ˇ` after each pattern.
    declension!("głód", 13, "~ˇ", [gender: MasculinePersonal], like Obed with "ˇ";
    ),
    // Powązki: 12 words (helsinki, murcki, zaduszki, ząbki, koluszki, trąbki).
    declension!("powązki", 12, "~~i";
    nom: "~~i", "~~i";
    gen_: _, "~e~";
    dat: _, "~~om";
    acc: _, "~~i";
    ins: _, "~~ami";
    loc: _, "~~ach";
    ),
    // Obed: 11 words (freud, oswald, romuald, barud, marud, brud). Like Zachariasz, except in 2 cells: loc sg, voc sg.
    declension!("obed", 11, "~", [gender: MasculinePersonal], like Zachariasz;
    loc: "~zie", _;
    voc: "~zie", _;
    ),
    // Tola: 11 words (ala, ela, ola, lola, madzia, pola). Like Anula, except in 1 cell: voc sg.
    declension!("tola", 11, "~a", [gender: Feminine], like Anula;
    voc: "~I", _;
    ),
    // Noe: 10 words (dante, goethe, noe, lange, nietzsche, jozue). Like Zachariasz, except in 4 cells: gen sg, dat sg, loc sg, voc sg.
    declension!("noe", 10, "~e", [gender: MasculinePersonal], like Zachariasz;
    stem lemma: "~e- like noe";
    gen_: "~ego", _;
    dat: "~emI", _;
    loc: "~em", _;
    voc: "~e", _;
    ),
    // Apacz: 10 words (mateusz, judasz, arkadiusz, remigiusz, klaudiusz, apacz). Like Wąż, except in 1 cell: nom pl.
    declension!("apacz", 10, "~", [gender: MasculinePersonal], like Wąż;
    nom: _, "~e";
    ),
    // Wyszogród: 10 words (siedmiogród, zachód, kaczogród, carogród, piotrogród, wschód).
    declension!("wyszogród", 10, "~ó~", [gender: MasculineInanimate];
    stem lemma: "~ó~- like birmingham";
    gen_: "~o~I", _;
    dat: "~o~owi", _;
    ins: "~o~em", _;
    loc: "~o~zie", _;
    voc: "~o~zie", _;
    ),
    // Knefel: 10 words (skrzek, kurdziel, grądziel, grondziel, ćwiek, suchmiel). Like Idec, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("knefel", 10, "~e~", [gender: MasculinePersonal], like Idec;
    nom: _, "~e~owie";
    gen_: _, "~e~ów";
    acc: _, "~e~ów";
    ),
    // Piaseczno: 10 words (jaworzno, drezno, gniezno, leszno, debrzno, tuczno). Like Krzyż with `ˇ` after each pattern (`oˇ` after ~), except in 3 cells: dat sg, loc sg, voc sg.
    declension!("piaseczno", 10, "~oˇ", [gender: Neuter], like Krzyż with "ˇ", "oˇ" after "~";
    dat: "~uˇ", _;
    loc: "~ieˇ", _;
    voc: "~oˇ", _;
    ),
    // Wywrót: 10 words (lew, mróz, porzybót, parzybót, rzeszót, zamróz). Like Jeroboam with `ˇ` after each pattern.
    declension!("wywrót", 10, "~ˇ", like Jeroboam with "ˇ";
    ),
    // Ania: 9 words (hania, tania, tonia, ania, mania, monia).
    declension!("ania", 9, "~nia", [gender: Feminine];
    stem lemma: "~ni- like dąbrowa";
    nom: _, "~nie";
    gen_: "~ni", "~ń";
    dat: "~ni", "~niom";
    acc: _, "~nie";
    ins: "~nią", "~niami";
    loc: "~ni", "~niach";
    voc: "~niI", _;
    ),
    // Lewi: 8 words (bliźnięta, lewi, vivaldi, dostatni, wyszkoni, nędzi).
    declension!("lewi", 8, "~";
    stem gen_sg: "~- like zełenski";
    nom: "~", "~|~owie";
    acc: "~ego", _;
    ),
    // Mól: 8 words (soból, zagól, mól, wróż, sąkól, gogól). Like Głów, except in 2 cells: loc sg, voc sg.
    declension!("mól", 8, "~ó~", [gender: MasculinePersonal], like Głów;
    loc: "~o~u", _;
    voc: "~o~u", _;
    ),
    // Kokot: 8 words (kot, tyber, kokot, wawer, łańcut, łobez). Like Natolin with `ˇ` after each pattern.
    declension!("kokot", 8, "~ˇ", [gender: MasculineInanimate], like Natolin with "ˇ";
    ),
    // Pompeje: 7 words (himalaje, pireneje, hawaje, międzyzdroje, czerniowce, pompeje). Like Racławice, except in 1 cell: gen pl.
    declension!("pompeje", 7, "~e", like Racławice;
    gen_: _, "~ów";
    ),
    // Koziec: 7 words (dudziec, chudziec, koziec, gryziec, maziec, hudziec).
    declension!("koziec", 7, "~ziec", [gender: MasculinePersonal];
    stem gen_sg: "~źc- like boniec";
    nom: "~ziec", "~źcowie";
    acc: "~źca", _;
    ),
    // Bugiel: 7 words (kukiel, bugiel, smykiel, pęgiel, pengiel, fogiel).
    declension!("bugiel", 7, "~iel", [gender: MasculinePersonal];
    stem gen_sg: "~l- like zachariasz";
    nom: "~iel", "~lowie";
    acc: "~la", _;
    ),
    // Aśka: 7 words (zośka, gośka, baśka, kaśka, joaśka, aśka).
    declension!("aśka", 7, "~śka", [gender: Feminine];
    stem lemma: "~śk- like dąbrowa";
    nom: _, "~śki";
    gen_: "~śki", "~siek";
    dat: "~śce", "~śkom";
    acc: _, "~śki";
    ins: "~śką", "~śkami";
    loc: "~śce", "~śkach";
    voc: "~śko", _;
    ),
    // Szerlok: 6 words (ludwik, krzyżak, krawczuk, głombik, błaszak, szerlok).
    declension!("szerlok", 6, "~k", [gender: MasculinePersonal];
    stem lemma: "~k- like zachariasz";
    stem gen_sg: "~k- like szerlok";
    nom: _, "~cy";
    ),
    // Stasiek: 6 words (adasiek, wiesiek, jasiek, grzesiek, mgłosiek, stasiek).
    declension!("stasiek", 6, "~siek", [gender: MasculinePersonal];
    stem gen_sg: "~śk- like stasiek";
    nom: "~siek", "~śkowie";
    acc: "~śka", _;
    ),
    // Triest: 6 words (belfast, holocaust, triest, holokaust, babimost, zawichost).
    declension!("triest", 6, "~tˇ", [gender: MasculineInanimate];
    stem lemma: "~tˇ- like birmingham";
    nom: _, "~tyˇ";
    gen_: "~tIˇ", "~tówˇ";
    dat: "~towiˇ", "~tomˇ";
    acc: _, "~tyˇ";
    ins: "~temˇ", "~tamiˇ";
    loc: "~cieˇ", "~tachˇ";
    voc: "~cieˇ", _;
    ),
    // Japet: 6 words (hamlet, hubert, kohelet, paraklet, japet, deputat). Like Naaman with `ˇ` after each pattern.
    declension!("japet", 6, "~ˇ", [gender: MasculinePersonal], like Naaman with "ˇ";
    ),
    // Grójec: 6 words (niemen, homel, kowel, rewel, chociwel, reszel). Like Idec, except in 7 cells: nom pl, gen pl, dat pl, acc sg, acc pl, ins pl, ….
    declension!("grójec", 6, "~e~", [gender: MasculineInanimate], like Idec;
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    acc: "~e~", derived;
    ins: _, derived;
    loc: _, derived;
    ),
    // Bydgoszcz: 6 words (bydgoszcz, choroszcz, mokosz, supraśl, gołańcz, chodzież). Like Buk.
    declension!("bydgoszcz", 6, "~", [gender: Feminine], like Buk;
    stem gen_sg: "~- like bydgoszcz";
    ),
    // Trzyniec: 5 words (ołomuniec, złocieniec, trzyniec, horyniec, chotyniec). Like Wyszogród, except in 5 cells: gen sg, dat sg, ins sg, loc sg, voc sg.
    declension!("trzyniec", 5, "~nie~", [gender: MasculineInanimate], like Wyszogród;
    stem lemma: "~nie~- like birmingham";
    gen_: "~ń~a", _;
    dat: "~ń~owi", _;
    ins: "~ń~em", _;
    loc: "~ń~u", _;
    voc: "~ń~u", _;
    ),
    // Stambuł: 5 words (bajkał, komsomoł, stambuł, istambuł, kaguł). Like Bagno, except in 5 cells: gen sg, dat sg, ins sg, loc sg, voc sg.
    declension!("stambuł", 5, "~ł", [gender: MasculineInanimate], like Bagno;
    stem lemma: "~ł- like birmingham";
    gen_: "~łI", _;
    dat: "~łowi", _;
    ins: "~łem", _;
    loc: "~le", _;
    voc: "~le", _;
    ),
    // Woźniki: 5 words (saloniki, suwałki, oborniki, panewniki, woźniki). Like Racławice, except in 3 cells: nom sg, nom pl, acc pl.
    declension!("woźniki", 5, "~i", [gender: Feminine], like Racławice;
    nom: "~i", "~i";
    acc: _, "~i";
    ),
    // Cpn: 5 words (cpn, mops, mon, pwn, wośp).
    declension!("cpn", 5, "~";
    stem lemma: "~- like birmingham";
    stem gen_sg: "~-- like cpn";
    nom: _, "~-y";
    ),
    // Biniek: 5 words (bieniek, staniek, heniek, biniek, maniek).
    declension!("biniek", 5, "~niek", [gender: MasculinePersonal];
    stem gen_sg: "~ńk- like stasiek";
    nom: "~niek", "~ńkowie";
    acc: "~ńka", _;
    ),
    // Stary: 5 words (stary, szczodry, szary, chytry, makary). Like Horacy, except in 1 cell: nom pl.
    declension!("stary", 5, "~y", [gender: MasculinePersonal], like Horacy;
    nom: _, "~zy";
    ),
    // Cały: 5 words (ciepły, cały, goły, rychły, obiegły).
    declension!("cały", 5, "~ły", [gender: MasculinePersonal];
    stem gen_sg: "~ł- like horacy";
    nom: "~ły", "~li";
    acc: "~łego", _;
    ),
    // Jacuś: 5 words (jaruś, piotruś, jacuś, miruś, aguś). Like Wituś, except in 1 cell: nom pl.
    declension!("jacuś", 5, "~ś", [gender: MasculinePersonal], like Wituś;
    nom: _, "~sie|~siowie";
    ),
    // Ustronie: 5 words (wniebowstąpienie, zmartwychwstanie, ustronie, zwiastowanie, stronie). Like Goń, except in 5 cells: nom pl, gen pl, dat sg, acc pl, voc sg.
    declension!("ustronie", 5, "~nie", [gender: Neuter], like Goń;
    stem lemma: "~nie- like birmingham";
    nom: _, "~nia";
    gen_: _, "~ń";
    dat: "~niI", _;
    acc: _, "~nia";
    voc: "~nie", _;
    ),
    // Antyle: 5 words (seszele, antyle, karkonosze, dardanele, szawle). Like Racławice, except in 1 cell: gen pl.
    declension!("antyle", 5, "~e", like Racławice;
    gen_: _, "~i";
    ),
    // Maryja: 5 words (maja, kaja, maryja, nadzieja, biskaja). Like Biskaja, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("maryja", 5, "~ja", [gender: Feminine], like Biskaja;
    nom: _, "~je";
    gen_: _, "~i";
    acc: _, "~je";
    ),
    // Śnieżka: 4 words (mońka, miśka, zawadka, bańka). Like Kościuszko.
    declension!("śnieżka", 4, "~ka", [gender: MasculinePersonal], like Kościuszko;
    stem lemma: "~k- like dąbrowa";
    ),
    // Wsół: 4 words (wsół, rosół, prosół, kikół).
    declension!("wsół", 4, "~ół";
    stem gen_sg: "~o- like wsół";
    nom: "~ół", "~ołowie";
    acc: "~oła", _;
    ),
    // Witek: 4 words (witek, adamek, stefanek, antek). Like Idec, except in 1 cell: nom pl.
    declension!("witek", 4, "~e~", [gender: MasculinePersonal], like Idec;
    stem gen_sg: "~~- like szerlok";
    nom: _, "~~i|~~owie";
    ),
    // Ali: 4 words (ali, aureli, marceli, wasyli).
    declension!("ali", 4, "~i", [gender: MasculinePersonal];
    nom: "~i", "~owie";
    gen_: "~ego", "~ich";
    dat: "~emI", "~im";
    acc: "~ego", "~ich";
    ins: "~im", "~imi";
    loc: "~im", "~ich";
    voc: "~i", _;
    ),
    // Tadeusz: 4 words (tadeusz, andrzej, zenobiusz, lukianusz). Like Zachariasz, except in 1 cell: nom pl.
    declension!("tadeusz", 4, "~", [gender: MasculinePersonal], like Zachariasz;
    nom: _, "~e|~owie";
    ),
    // Prypeć: 4 words (noteć, prypeć, pakość, solidarność). Like Bagno.
    declension!("prypeć", 4, "~ć", [gender: Feminine], like Bagno;
    stem lemma: "~ć- like birmingham";
    stem gen_sg: "~ci- like prypeć";
    ),
    // Józia: 4 words (zuzia, jadzia, kazia, józia).
    declension!("józia", 4, "~zia", [gender: Feminine];
    stem lemma: "~zi- like dąbrowa";
    nom: _, "~zie";
    gen_: "~zi", "~ź";
    dat: "~zi", "~ziom";
    acc: _, "~zie";
    ins: "~zią", "~ziami";
    loc: "~zi", "~ziach";
    voc: "~ziI", _;
    ),
    // Nykiel: 4 words (nykiel, brongiel, brągiel, miszkiel). Like Idec, except in 4 cells: nom sg, nom pl, gen pl, acc pl.
    declension!("nykiel", 4, "~ie~", [gender: MasculinePersonal], like Idec;
    nom: "~ie~", "~ie~owie";
    gen_: _, "~ie~ów";
    acc: _, "~ie~ów";
    ),
    // Kieś: 4 words (białoruś, oś, kieś, wszechruś). Like Tosia, except in 2 cells: gen pl, voc sg.
    declension!("kieś", 4, "~ś", like Tosia;
    stem lemma: "~ś- like birmingham";
    gen_: _, "~si";
    voc: "~si", _;
    ),
    // Borek: 4 words (damaszek, borek, szadek, łek). Like Buk with `ˇ` after each pattern.
    declension!("borek", 4, "~ˇ", [gender: MasculineInanimate], like Buk with "ˇ";
    ),
    // Estera: 4 words (kinga, olga, helga, tybinga). Like Polana, except in 2 cells: dat sg, loc sg.
    declension!("estera", 4, "~a", [gender: Feminine], like Polana;
    dat: "~ze", _;
    loc: "~ze", _;
    ),
    // Iwo: 3 words (otto, hugo, iwo).
    declension!("iwo", 3, "~", [gender: MasculinePersonal];
    stem gen_sg: "~n- like głów";
    nom: "~", "~nowie";
    acc: "~na", _;
    ),
    // Węgry: 3 words (niemcy, węgry, austro-węgry). Like Powązki, except in 5 cells: nom sg, nom pl, gen pl, acc pl, loc pl.
    declension!("węgry", 3, "~~y", like Powązki;
    nom: "~~y", "~~y";
    gen_: _, "~ie~";
    acc: _, "~~y";
    loc: _, "~~zech";
    ),
    // Ariel: 3 words (abel, ariel, umbriel). Like Idec, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("ariel", 3, "~e~", [gender: MasculinePersonal], like Idec;
    nom: _, "~e~e";
    gen_: _, "~~i";
    acc: _, "~~i";
    ),
    // Fiszer: 3 words (melchior, fiszer, treder). Like Żubr, except in 1 cell: nom pl.
    declension!("fiszer", 3, "~", [gender: MasculinePersonal], like Żubr;
    nom: _, "~zy";
    ),
    // Idzi: 3 words (antoni, bruzi, idzi). Like Lewi, except in 1 cell: nom pl.
    declension!("idzi", 3, "~", [gender: MasculinePersonal], like Lewi;
    nom: _, "~owie";
    ),
    // Bysiec: 3 words (bysiec, kosiec, misiec).
    declension!("bysiec", 3, "~siec", [gender: MasculinePersonal];
    stem gen_sg: "~śc- like boniec";
    nom: "~siec", "~ścowie";
    acc: "~śca", _;
    ),
    // Jawor: 3 words (arktur, twitter, jawor). Like Krzyż, except in 2 cells: loc sg, voc sg.
    declension!("jawor", 3, "~", like Krzyż;
    loc: "~ze", _;
    voc: "~ze", _;
    ),
    // Azor: 3 words (tytus, azor, justyn). Like Natolin.
    declension!("azor", 3, "~", like Natolin;
    stem lemma: "~- like zachariasz";
    ),
    // Wlazło: 3 words (wlazło, wlizło, oślizło).
    declension!("wlazło", 3, "~zło", [gender: MasculinePersonal];
    stem lemma: "~zł- like szczerbo";
    nom: _, "~złowie";
    gen_: "~zły", "~złów";
    dat: "~źle", "~złom";
    acc: _, "~złów";
    ins: "~złą", "~złami";
    loc: "~źle", "~złach";
    voc: "~zło", _;
    ),
    // Jagiełło: 3 words (jagiełło, skirgiełło, dowgiałło).
    declension!("jagiełło", 3, "~łło", [gender: MasculinePersonal];
    stem lemma: "~łł- like szczerbo";
    nom: _, "~łłowie";
    gen_: "~łły", "~łłów";
    dat: "~lle", "~łłom";
    acc: _, "~łłów";
    ins: "~łłą", "~łłami";
    loc: "~lle", "~łłach";
    voc: "~łło", _;
    ),
    // Kiec: 3 words (piec, kiec, świec). Like Nykiel, except in 1 cell: voc sg.
    declension!("kiec", 3, "~ie~", [gender: MasculinePersonal], like Nykiel;
    voc: "~~ze", _;
    ),
    // Barycza: 3 words (jessica, barycza, maciesza). Like Dąbrowa, except in 2 cells: dat sg, loc sg.
    declension!("barycza", 3, "~a", like Dąbrowa;
    dat: "~e", _;
    loc: "~e", _;
    ),
    // Prl: 3 words (sok, prl, zus). Like Buk, except in 5 cells: gen sg, dat sg, ins sg, loc sg, voc sg.
    declension!("prl", 3, "~", [gender: MasculineInanimate], like Buk;
    gen_: "~-I", _;
    dat: "~-owi", _;
    ins: "~-em", _;
    loc: "~-I", _;
    voc: "~-I", _;
    ),
    // Natalli: 3 words (natalli, bacciarelli, tekieli). Like Ali, except in 1 cell: nom pl.
    declension!("natalli", 3, "~i", [gender: MasculinePersonal], like Ali;
    nom: _, "~i";
    ),
    // Dauha: 3 words (ad-dauha, dauha, sapieha).
    declension!("dauha", 3, "~ha";
    stem lemma: "~h- like dąbrowa";
    nom: _, "~howie";
    gen_: "~hy", "~hów";
    dat: "~sze|~że", "~hom";
    acc: _, "~hów";
    ins: "~hą", "~hami";
    loc: "~sze|~że", "~hach";
    voc: "~ho", _;
    ),
    // Cło: 3 words (kadzidło, cło, gopło). Like Stambuł with `` after each pattern (`o` after ł), except in 3 cells: gen sg, dat sg, voc sg.
    declension!("cło", 3, "~ło", [gender: Neuter], like Stambuł with "", "o" after "ł";
    gen_: "~ła", _;
    dat: "~łI", _;
    voc: "~ło", _;
    ),
    // Iruś: 3 words (antoś, iruś, jorguś). Like Jacuś, except in 2 cells: gen pl, acc pl.
    declension!("iruś", 3, "~ś", [gender: MasculinePersonal], like Jacuś;
    gen_: _, "~si";
    acc: _, "~si";
    ),
    // Gąsiorów: 3 words (przewodów, biskupów, gąsiorów). Like Wyszogród, except in 3 cells: gen sg, loc sg, voc sg.
    declension!("gąsiorów", 3, "~ó~", [gender: MasculineInanimate], like Wyszogród;
    gen_: "~o~u", _;
    loc: "~o~Ie", _;
    voc: "~o~Ie", _;
    ),
    // Bbwr: 3 words (zbir, hur, bbwr). Like Prl, except in 3 cells: gen sg, loc sg, voc sg.
    declension!("bbwr", 3, "~", [gender: MasculineInanimate], like Prl;
    gen_: "~-u", _;
    loc: "~-ze", _;
    voc: "~-ze", _;
    ),
    // Guzda: 3 words (guzda, zagozda, gwiozda). Like Września with `ˇ` after each pattern (`zieˇ` after ~), except in 1 cell: gen sg.
    declension!("guzda", 3, "~aˇ", [gender: MasculinePersonal], like Września with "ˇ", "zieˇ" after "~";
    gen_: "~yˇ", _;
    ),
    // Kuty: 3 words (luty, kuty, pyskaty). Like Guzy with `ˇ` after each pattern.
    declension!("kuty", 3, "~yˇ", [gender: MasculinePersonal], like Guzy with "ˇ";
    ),
];
