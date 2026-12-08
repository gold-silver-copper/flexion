//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~a`, `dąbrowa`: the stem and `a`). A stem in two pieces (`~e~`, `malec`) has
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
/// (`stem gen_sg: \"~- like zachariasz\"`: the slot's cells are `zachariasz`'s table's patterns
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
     $(stem nom_sg: $s0:tt;)?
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
    /// Like `zachariasz`: 6,577 words.
    Zachariasz,
    /// Like `dąbrowa`: 1,575 words.
    Dąbrowa,
    /// Like `zełenski`: 1,212 words.
    Zełenski,
    /// Like `melchizedek`: 571 words.
    Melchizedek,
    /// Like `pegaz`: 516 words.
    Pegaz,
    /// Like `grabowiecka`: 488 words.
    Grabowiecka,
    /// Like `goń`: 439 words.
    Goń,
    /// Like `wituś`: 339 words.
    Wituś,
    /// Like `filadelfia`: 314 words.
    Filadelfia,
    /// Like `birmingham`: 298 words.
    Birmingham,
    /// Like `żubr`: 293 words.
    Żubr,
    /// Like `wit`: 281 words.
    Wit,
    /// Like `polana`: 246 words.
    Polana,
    /// Like `lipowiec`: 203 words.
    Lipowiec,
    /// Like `boniec`: 153 words.
    Boniec,
    /// Like `juda`: 144 words.
    Juda,
    /// Like `góra`: 130 words.
    Góra,
    /// Like `kraków`: 116 words.
    Kraków,
    /// Like `natolin`: 112 words.
    Natolin,
    /// Like `grodzisk`: 91 words.
    Grodzisk,
    /// Like `bać`: 86 words.
    Bać,
    /// Like `rak`: 69 words.
    Rak,
    /// Like `bagno`: 68 words.
    Bagno,
    /// Like `racławice`: 62 words.
    Racławice,
    /// Like `lipiny`: 61 words.
    Lipiny,
    /// Like `jabłonka`: 60 words.
    Jabłonka,
    /// Like `buk`: 55 words.
    Buk,
    /// Like `mróz`: 47 words.
    Mróz,
    /// Like `liverpool`: 46 words.
    Liverpool,
    /// Like `horacy`: 44 words.
    Horacy,
    /// Like `depo`: 38 words.
    Depo,
    /// Like `modlibóg`: 36 words.
    Modlibóg,
    /// Like `łabędź`: 35 words.
    Łabędź,
    /// Like `piór`: 34 words.
    Piór,
    /// Like `września`: 33 words.
    Września,
    /// Like `guzy`: 33 words.
    Guzy,
    /// Like `tatary`: 32 words.
    Tatary,
    /// Like `annopol`: 31 words.
    Annopol,
    /// Like `dąbie`: 31 words.
    Dąbie,
    /// Like `kamień`: 30 words.
    Kamień,
    /// Like `kryszna`: 27 words.
    Kryszna,
    /// Like `drost`: 26 words.
    Drost,
    /// Like `wola`: 26 words.
    Wola,
    /// Like `leja`: 25 words.
    Leja,
    /// Like `kościuszko`: 23 words.
    Kościuszko,
    /// Like `oleśnica`: 23 words.
    Oleśnica,
    /// Like `bolko`: 23 words.
    Bolko,
    /// Like `tosia`: 22 words.
    Tosia,
    /// Like `biskaja`: 21 words.
    Biskaja,
    /// Like `anula`: 21 words.
    Anula,
    /// Like `grodzisko`: 19 words.
    Grodzisko,
    /// Like `stoczek`: 19 words.
    Stoczek,
    /// Like `świętokrzyskie`: 18 words.
    Świętokrzyskie,
    /// Like `wąż`: 17 words.
    Wąż,
    /// Like `liberec`: 17 words.
    Liberec,
    /// Like `malec`: 17 words.
    Malec,
    /// Like `pcim`: 16 words.
    Pcim,
    /// Like `wesoła`: 15 words.
    Wesoła,
    /// Like `głód`: 15 words.
    Głód,
    /// Like `ostrowiec`: 15 words.
    Ostrowiec,
    /// Like `magda`: 14 words.
    Magda,
    /// Like `knefel`: 14 words.
    Knefel,
    /// Like `naaman`: 14 words.
    Naaman,
    /// Like `powązki`: 11 words.
    Powązki,
    /// Like `wyszogród`: 11 words.
    Wyszogród,
    /// Like `obed`: 10 words.
    Obed,
    /// Like `noe`: 10 words.
    Noe,
    /// Like `tola`: 10 words.
    Tola,
    /// Like `apacz`: 10 words.
    Apacz,
    /// Like `piaseczno`: 10 words.
    Piaseczno,
    /// Like `aleksandrów`: 10 words.
    Aleksandrów,
    /// Like `ania`: 9 words.
    Ania,
    /// Like `lewi`: 8 words.
    Lewi,
    /// Like `bugiel`: 8 words.
    Bugiel,
    /// Like `sokół`: 8 words.
    Sokół,
    /// Like `wsół`: 7 words.
    Wsół,
    /// Like `stasiek`: 7 words.
    Stasiek,
    /// Like `koziec`: 7 words.
    Koziec,
    /// Like `aśka`: 7 words.
    Aśka,
    /// Like `pompeje`: 7 words.
    Pompeje,
    /// Like `cpn`: 7 words.
    Cpn,
    /// Like `błonie`: 7 words.
    Błonie,
    /// Like `zwierzyniec`: 7 words.
    Zwierzyniec,
    /// Like `głów`: 7 words.
    Głów,
    /// Like `indie`: 6 words.
    Indie,
    /// Like `szerlok`: 6 words.
    Szerlok,
    /// Like `japet`: 6 words.
    Japet,
    /// Like `idec`: 6 words.
    Idec,
    /// Like `bydgoszcz`: 6 words.
    Bydgoszcz,
    /// Like `tadeusz`: 5 words.
    Tadeusz,
    /// Like `stary`: 5 words.
    Stary,
    /// Like `cały`: 5 words.
    Cały,
    /// Like `ali`: 5 words.
    Ali,
    /// Like `stambuł`: 5 words.
    Stambuł,
    /// Like `jacuś`: 5 words.
    Jacuś,
    /// Like `woźniki`: 5 words.
    Woźniki,
    /// Like `biniek`: 5 words.
    Biniek,
    /// Like `triest`: 5 words.
    Triest,
    /// Like `józia`: 4 words.
    Józia,
    /// Like `witek`: 4 words.
    Witek,
    /// Like `nykiel`: 4 words.
    Nykiel,
    /// Like `fiszer`: 4 words.
    Fiszer,
    /// Like `szaweł`: 4 words.
    Szaweł,
    /// Like `prypeć`: 4 words.
    Prypeć,
    /// Like `kieś`: 4 words.
    Kieś,
    /// Like `borki`: 4 words.
    Borki,
    /// Like `borek`: 4 words.
    Borek,
    /// Like `becia`: 4 words.
    Becia,
    /// Like `estera`: 4 words.
    Estera,
    /// Like `maryja`: 4 words.
    Maryja,
    /// Like `iwo`: 3 words.
    Iwo,
    /// Like `węgry`: 3 words.
    Węgry,
    /// Like `ariel`: 3 words.
    Ariel,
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
    /// Like `natalli`: 3 words.
    Natalli,
    /// Like `dauha`: 3 words.
    Dauha,
    /// Like `idzi`: 3 words.
    Idzi,
    /// Like `prl`: 3 words.
    Prl,
    /// Like `iruś`: 3 words.
    Iruś,
    /// Like `gąsiorów`: 3 words.
    Gąsiorów,
    /// Like `cło`: 3 words.
    Cło,
    /// Like `hur`: 3 words.
    Hur,
    /// Like `guzda`: 3 words.
    Guzda,
    /// Like `kuty`: 3 words.
    Kuty,
    /// Like `świder`: 3 words.
    Świder,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 131] = [
        Declension::Zachariasz,
        Declension::Dąbrowa,
        Declension::Zełenski,
        Declension::Melchizedek,
        Declension::Pegaz,
        Declension::Grabowiecka,
        Declension::Goń,
        Declension::Wituś,
        Declension::Filadelfia,
        Declension::Birmingham,
        Declension::Żubr,
        Declension::Wit,
        Declension::Polana,
        Declension::Lipowiec,
        Declension::Boniec,
        Declension::Juda,
        Declension::Góra,
        Declension::Kraków,
        Declension::Natolin,
        Declension::Grodzisk,
        Declension::Bać,
        Declension::Rak,
        Declension::Bagno,
        Declension::Racławice,
        Declension::Lipiny,
        Declension::Jabłonka,
        Declension::Buk,
        Declension::Mróz,
        Declension::Liverpool,
        Declension::Horacy,
        Declension::Depo,
        Declension::Modlibóg,
        Declension::Łabędź,
        Declension::Piór,
        Declension::Września,
        Declension::Guzy,
        Declension::Tatary,
        Declension::Annopol,
        Declension::Dąbie,
        Declension::Kamień,
        Declension::Kryszna,
        Declension::Drost,
        Declension::Wola,
        Declension::Leja,
        Declension::Kościuszko,
        Declension::Oleśnica,
        Declension::Bolko,
        Declension::Tosia,
        Declension::Biskaja,
        Declension::Anula,
        Declension::Grodzisko,
        Declension::Stoczek,
        Declension::Świętokrzyskie,
        Declension::Wąż,
        Declension::Liberec,
        Declension::Malec,
        Declension::Pcim,
        Declension::Wesoła,
        Declension::Głód,
        Declension::Ostrowiec,
        Declension::Magda,
        Declension::Knefel,
        Declension::Naaman,
        Declension::Powązki,
        Declension::Wyszogród,
        Declension::Obed,
        Declension::Noe,
        Declension::Tola,
        Declension::Apacz,
        Declension::Piaseczno,
        Declension::Aleksandrów,
        Declension::Ania,
        Declension::Lewi,
        Declension::Bugiel,
        Declension::Sokół,
        Declension::Wsół,
        Declension::Stasiek,
        Declension::Koziec,
        Declension::Aśka,
        Declension::Pompeje,
        Declension::Cpn,
        Declension::Błonie,
        Declension::Zwierzyniec,
        Declension::Głów,
        Declension::Indie,
        Declension::Szerlok,
        Declension::Japet,
        Declension::Idec,
        Declension::Bydgoszcz,
        Declension::Tadeusz,
        Declension::Stary,
        Declension::Cały,
        Declension::Ali,
        Declension::Stambuł,
        Declension::Jacuś,
        Declension::Woźniki,
        Declension::Biniek,
        Declension::Triest,
        Declension::Józia,
        Declension::Witek,
        Declension::Nykiel,
        Declension::Fiszer,
        Declension::Szaweł,
        Declension::Prypeć,
        Declension::Kieś,
        Declension::Borki,
        Declension::Borek,
        Declension::Becia,
        Declension::Estera,
        Declension::Maryja,
        Declension::Iwo,
        Declension::Węgry,
        Declension::Ariel,
        Declension::Bysiec,
        Declension::Jawor,
        Declension::Azor,
        Declension::Wlazło,
        Declension::Jagiełło,
        Declension::Kiec,
        Declension::Barycza,
        Declension::Natalli,
        Declension::Dauha,
        Declension::Idzi,
        Declension::Prl,
        Declension::Iruś,
        Declension::Gąsiorów,
        Declension::Cło,
        Declension::Hur,
        Declension::Guzda,
        Declension::Kuty,
        Declension::Świder,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 131] = [
    // Zachariasz: 6,577 words (achilles, czech, daniel, allah, zeus, adonis).
    declension!("zachariasz", 6577, "~", [gender: MasculinePersonal];
    stem gen_sg: "~- like zachariasz";
    nom: "~", "~owie";
    ),
    // Dąbrowa: 1,575 words (angola, malta, panama, uganda, abdera, manitoba). Like Zachariasz, except in 1 cell: nom sg.
    declension!("dąbrowa", 1575, "~a", like Zachariasz;
    stem gen_sg: "~- like dąbrowa";
    nom: "~a", _;
    ),
    // Zełenski: 1,212 words (wierzbowski, loki, kowalski, zamojski, owczarkowski, wiśniewski).
    declension!("zełenski", 1212, "~ki", [gender: MasculinePersonal];
    stem gen_sg: "~ki- like zełenski";
    nom: "~ki", "~cy";
    ),
    // Melchizedek: 571 words (melchizedek, marek, janek, radek, strzelec, jacek). Like Zachariasz with `ˇ` after each pattern.
    declension!("melchizedek", 571, "~ˇ", [gender: MasculinePersonal], like Zachariasz with "ˇ";
    ),
    // Pegaz: 516 words (fabian, edward, darwin, leon, milan, jan). Like Zachariasz, except in 2 cells: loc sg, voc sg.
    declension!("pegaz", 516, "~", [gender: MasculinePersonal], like Zachariasz;
    loc: "~ie", _;
    voc: "~ie", _;
    ),
    // Grabowiecka: 488 words (kowalska, wiśniewska, racka, rzeczpospolita, wróblewska, szymańska).
    declension!("grabowiecka", 488, "~a", [gender: Feminine];
    nom: "~a", "~ie";
    gen_: "~iej", "~ich";
    dat: "~iej", "~im";
    acc: "~ą", "~ie";
    ins: "~ą", "~imi";
    loc: "~iej", "~ich";
    voc: "~a", _;
    ),
    // Goń: 439 words (gwiazdoń, dereń, jeleń, cichoń, szerszeń, korzeń).
    declension!("goń", 439, "~ń", [gender: MasculinePersonal];
    stem gen_sg: "~ni- like goń";
    nom: "~ń", "~niowie";
    ),
    // Wituś: 339 words (łoś, adaś, kubuś, grześ, jaś, krzyś).
    declension!("wituś", 339, "~ś", [gender: MasculinePersonal];
    stem gen_sg: "~si- like goń";
    nom: "~ś", "~siowie";
    ),
    // Filadelfia: 314 words (estonia, austria, albania, armenia, gambia, liberia). Like Dąbrowa, except in 6 cells: nom pl, gen sg, gen pl, dat sg, acc pl, loc sg.
    declension!("filadelfia", 314, "~a", [gender: Feminine], like Dąbrowa;
    nom: _, "~e";
    gen_: "~i", "~i";
    dat: "~i", _;
    acc: _, "~e";
    loc: "~i", _;
    ),
    // Birmingham: 298 words (bhutan, gabon, honduras, iran, laos, liechtenstein). Like Pegaz, except in 4 cells: nom pl, gen sg, acc sg, acc pl.
    declension!("birmingham", 298, "~", [gender: MasculineInanimate], like Pegaz;
    nom: _, "~y";
    gen_: "~I", _;
    acc: "~", "~y";
    ),
    // Żubr: 293 words (jupiter, hitler, bor, car, minotaur, singer). Like Zachariasz, except in 2 cells: loc sg, voc sg.
    declension!("żubr", 293, "~", [gender: MasculinePersonal], like Zachariasz;
    loc: "~ze", _;
    voc: "~ze", _;
    ),
    // Wit: 281 words (albert, robert, herbert, gnat, gut, lot).
    declension!("wit", 281, "~t", [gender: MasculinePersonal];
    nom: "~t", "~towie";
    gen_: "~ta", "~tów";
    dat: "~towi", "~tom";
    acc: "~ta", "~tów";
    ins: "~tem", "~tami";
    loc: "~cie", "~tach";
    voc: "~cie", _;
    ),
    // Polana: 246 words (botswana, ghana, rwanda, grenada, alberta, laura). Like Dąbrowa, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("polana", 246, "~a", [gender: Feminine], like Dąbrowa;
    nom: _, "~y";
    gen_: _, "~";
    acc: _, "~y";
    ),
    // Lipowiec: 203 words (niemiec, krawiec, kupiec, samiec, mrowiec, borowiec).
    declension!("lipowiec", 203, "~iec", [gender: MasculinePersonal];
    stem gen_sg: "~c- like lipowiec";
    nom: "~iec", "~cowie";
    ),
    // Boniec: 153 words (chowaniec, marciniec, szymaniec, wawrzyniec, szafraniec, boniec).
    declension!("boniec", 153, "~niec", [gender: MasculinePersonal];
    stem gen_sg: "~ńc- like boniec";
    nom: "~niec", "~ńcowie";
    ),
    // Juda: 144 words (lusaka, polska, alaska, nebraska, dhaka, osaka). Like Dąbrowa, except in 2 cells: dat sg, loc sg.
    declension!("juda", 144, "~a", like Dąbrowa;
    dat: "~zie", _;
    loc: "~zie", _;
    ),
    // Góra: 130 words (spica, podgorica, kambodża, legnica, norymberga, pilica). Like Dąbrowa, except in 2 cells: dat sg, loc sg.
    declension!("góra", 130, "~a", like Dąbrowa;
    dat: "~ze", _;
    loc: "~ze", _;
    ),
    // Kraków: 116 words (kraków, kijów, kot, rzeszów, tarnów, chorzów). Like Natolin with `ˇ` after each pattern.
    declension!("kraków", 116, "~ˇ", [gender: MasculineInanimate], like Natolin with "ˇ";
    ),
    // Natolin: 112 words (berlin, dublin, tallinn, ursus, będzin, szczecin). Like Birmingham, except in 1 cell: gen sg.
    declension!("natolin", 112, "~", [gender: MasculineInanimate], like Birmingham;
    gen_: "~a", _;
    ),
    // Grodzisk: 91 words (johannesburg, hamburg, gdańsk, strasburg, wikisłownik, petersburg). Like Natolin, except in 5 cells: nom pl, acc pl, ins sg, loc sg, voc sg.
    declension!("grodzisk", 91, "~", [gender: MasculineInanimate], like Natolin;
    nom: _, "~i";
    acc: _, "~i";
    ins: "~iem", _;
    loc: "~u", _;
    voc: "~u", _;
    ),
    // Bać: 86 words (zamość, kopeć, kuć, steć, pyć, nogieć).
    declension!("bać", 86, "~ć", [gender: MasculinePersonal];
    stem gen_sg: "~ci- like goń";
    nom: "~ć", "~ciowie";
    ),
    // Rak: 69 words (balzac, oleg, habsburg, delong, hennig, kulig). Like Zachariasz, except in 1 cell: ins sg.
    declension!("rak", 69, "~", [gender: MasculinePersonal], like Zachariasz;
    ins: "~iem", _;
    ),
    // Bagno: 68 words (brno, gestapo, kosowo, wilno, berno, sarajewo). Like Annopol with `` after each pattern (`o` after ~), except in 3 cells: dat sg, loc sg, voc sg.
    declension!("bagno", 68, "~o", [gender: Neuter], like Annopol with "", "o" after "~";
    dat: "~u", _;
    loc: "~ie", _;
    voc: "~o", _;
    ),
    // Racławice: 62 words (katowice, kielce, gliwice, łużyce, police, pardubice).
    declension!("racławice", 62, "~e";
    nom: "~e", "~e";
    gen_: _, "~";
    dat: _, "~om";
    acc: _, "~e";
    ins: _, "~ami";
    loc: _, "~ach";
    ),
    // Lipiny: 61 words (włochy, czechy, chiny, alpy, tatry, karpaty). Like Racławice, except in 3 cells: nom sg, nom pl, acc pl.
    declension!("lipiny", 61, "~y", like Racławice;
    nom: "~y", "~y";
    acc: _, "~y";
    ),
    // Jabłonka: 60 words (blanka, danka, bianka, anka, agnieszka, franciszka).
    declension!("jabłonka", 60, "~ka", [gender: Feminine];
    nom: "~ka", "~ki";
    gen_: "~ki", "~ek";
    dat: "~ce", "~kom";
    acc: "~kę", "~ki";
    ins: "~ką", "~kami";
    loc: "~ce", "~kach";
    voc: "~ko", _;
    ),
    // Buk: 55 words (quebec, bangkok, salzburg, reykjavik, reykjavík, irak). Like Grodzisk, except in 7 cells: nom pl, gen sg, gen pl, dat pl, acc pl, ins pl, ….
    declension!("buk", 55, "~", [gender: MasculineInanimate], like Grodzisk;
    nom: _, derived;
    gen_: "~u", derived;
    dat: _, derived;
    acc: _, derived;
    ins: _, derived;
    loc: _, derived;
    ),
    // Mróz: 47 words (mróz, porzybót, szymków, parzybót, rzeszót, zamróz). Like Pegaz with `ˇ` after each pattern.
    declension!("mróz", 47, "~ˇ", [gender: MasculinePersonal], like Pegaz with "ˇ";
    ),
    // Liverpool: 46 words (nepal, senegal, montreal, kabul, liverpool, tanach). Like Zachariasz, except in 5 cells: nom pl, gen sg, gen pl, acc sg, acc pl.
    declension!("liverpool", 46, "~", [gender: MasculineInanimate], like Zachariasz;
    nom: _, "~e";
    gen_: "~I", "~i";
    acc: "~", "~e";
    ),
    // Horacy: 44 words (hilary, merkury, jerzy, grozny, ksawery, maurycy).
    declension!("horacy", 44, "~y", [gender: MasculinePersonal];
    stem gen_sg: "~- like horacy";
    nom: "~y", "~owie";
    ),
    // Depo: 38 words (ziobro, nabagło, namysło, czuryło, wojdyło, wojtyło). Like Dąbrowa, except in 1 cell: nom sg.
    declension!("depo", 38, "~o", [gender: MasculinePersonal], like Dąbrowa;
    nom: "~o", _;
    ),
    // Modlibóg: 36 words (bóg, modlibóg, koziróg, jamróg, barłóg, zbróg). Like Rak with `ˇ` after each pattern.
    declension!("modlibóg", 36, "~ˇ", [gender: MasculinePersonal], like Rak with "ˇ";
    ),
    // Łabędź: 35 words (łabędź, niedźwiedź, żołądź, wlaź, śliź, paź).
    declension!("łabędź", 35, "~ź", [gender: MasculinePersonal];
    stem gen_sg: "~zi- like goń";
    nom: "~ź", "~ziowie";
    ),
    // Piór: 34 words (aleksander, zoroaster, sylwester, luter, szczypiór, stompór). Like Żubr with `ˇ` after each pattern.
    declension!("piór", 34, "~ˇ", [gender: MasculinePersonal], like Żubr with "ˇ";
    ),
    // Września: 33 words (praia, ziemia, gdynia, bośnia, bogatynia, rędzia). Like Dąbrowa, except in 3 cells: gen sg, dat sg, loc sg.
    declension!("września", 33, "~a", like Dąbrowa;
    gen_: "~", _;
    dat: "~", _;
    loc: "~", _;
    ),
    // Guzy: 33 words (rudy, konieczny, chudy, zimny, tłusty, kościelny). Like Horacy, except in 1 cell: nom pl.
    declension!("guzy", 33, "~y", [gender: MasculinePersonal], like Horacy;
    nom: _, "~i";
    ),
    // Tatary: 32 words (andy, bahamy, falklandy, sudety, malediwy, tychy). Like Lipiny, except in 1 cell: gen pl.
    declension!("tatary", 32, "~y", [gender: MasculineInanimate], like Lipiny;
    gen_: _, "~ów";
    ),
    // Annopol: 31 words (paryż, izrael, kreml, konstantynopol, wałbrzych, grudziądz). Like Buk, except in 4 cells: gen sg, ins sg, loc sg, voc sg.
    declension!("annopol", 31, "~", [gender: MasculineInanimate], like Buk;
    gen_: "~a", _;
    ins: "~em", _;
    loc: "~I", _;
    voc: "~I", _;
    ),
    // Dąbie: 31 words (słońce, google, naddniestrze, zabrze, opole, skopie). Like Annopol with `` after each pattern (`e` after ~), except in 2 cells: dat sg, voc sg.
    declension!("dąbie", 31, "~e", [gender: Neuter], like Annopol with "", "e" after "~";
    dat: "~I", _;
    voc: "~e", _;
    ),
    // Kamień: 30 words (poznań, erywań, toruń, kazań, kamień, zwoleń). Like Goń, except in 7 cells: nom pl, gen pl, dat pl, acc sg, acc pl, ins pl, ….
    declension!("kamień", 30, "~ń", [gender: MasculineInanimate], like Goń;
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    acc: "~ń", derived;
    ins: _, derived;
    loc: _, derived;
    ),
    // Kryszna: 27 words (westa, basta, starosta, kapusta, chrapusta, bembnista). Like Dąbrowa with `ˇ` after each pattern.
    declension!("kryszna", 27, "~aˇ", like Dąbrowa with "ˇ";
    ),
    // Drost: 26 words (ernest, august, drost, chwast, świst, miensopust).
    declension!("drost", 26, "~st", [gender: MasculinePersonal];
    nom: "~st", "~stowie";
    gen_: "~sta", "~stów";
    dat: "~stowI", "~stom";
    acc: "~sta", "~stów";
    ins: "~stem", "~stami";
    loc: "~ście", "~stach";
    voc: "~ście", _;
    ),
    // Wola: 26 words (toskania, zorza, bitynia, kania, kulesza, głowania). Like Dąbrowa, except in 3 cells: gen sg, dat sg, loc sg.
    declension!("wola", 26, "~a", like Dąbrowa;
    gen_: "~i", _;
    dat: "~i", _;
    loc: "~i", _;
    ),
    // Leja: 25 words (freja, adygeja, leja, deja, śmieja, smieja). Like Września with `ˇ` after each pattern (`iˇ` after ~).
    declension!("leja", 25, "~aˇ", like Września with "ˇ", "iˇ" after "~";
    ),
    // Kościuszko: 23 words (legutko, adaśko, szyszko, żelazko, kołodko, pietraszko). Like Jabłonka, except in 4 cells: nom sg, nom pl, gen pl, acc pl.
    declension!("kościuszko", 23, "~ko", [gender: MasculinePersonal], like Jabłonka;
    nom: "~ko", "~kowie";
    gen_: _, "~ków";
    acc: _, "~ków";
    ),
    // Oleśnica: 23 words (kieca, rząca, rzońca, grzeca, gaca, nieróbca). Like Dąbrowa, except in 2 cells: dat sg, loc sg.
    declension!("oleśnica", 23, "~a", like Dąbrowa;
    dat: "~y", _;
    loc: "~y", _;
    ),
    // Bolko: 23 words (romeo, apollo, janko, mieszko, łemko, stanko). Like Zachariasz with `` after each pattern (`o` after ~).
    declension!("bolko", 23, "~o", [gender: MasculinePersonal], like Zachariasz with "", "o" after "~";
    ),
    // Tosia: 22 words (asia, basia, agusia, gosia, małgosia, joasia).
    declension!("tosia", 22, "~sia", [gender: Feminine];
    nom: "~sia", "~sie";
    gen_: "~si", "~ś";
    dat: "~si", "~siom";
    acc: "~się", "~sie";
    ins: "~sią", "~siami";
    loc: "~si", "~siach";
    voc: "~siI", _;
    ),
    // Biskaja: 21 words (soja, troja, gaja, czaja, żmija, ziaja).
    declension!("biskaja", 21, "~ja";
    nom: "~ja", "~jowie";
    gen_: "~i", "~jów";
    dat: "~i", "~jom";
    acc: "~ję", "~jów";
    ins: "~ją", "~jami";
    loc: "~i", "~jach";
    voc: "~jo", _;
    ),
    // Anula: 21 words (manila, daniela, pamela, gabriela, nikola, kamila). Like Filadelfia, except in 1 cell: gen pl.
    declension!("anula", 21, "~a", [gender: Feminine], like Filadelfia;
    gen_: _, "~";
    ),
    // Grodzisko: 19 words (kongo, maroko, portoryko, lipsko, bielsko, giżycko). Like Buk with `` after each pattern (`o` after ~), except in 3 cells: gen sg, dat sg, voc sg.
    declension!("grodzisko", 19, "~o", [gender: Neuter], like Buk with "", "o" after "~";
    gen_: "~a", _;
    dat: "~u", _;
    voc: "~o", _;
    ),
    // Stoczek: 19 words (turek, włocławek, targówek, zbyszek, lądek, ozimek). Like Grodzisk with `ˇ` after each pattern.
    declension!("stoczek", 19, "~ˇ", like Grodzisk with "ˇ";
    ),
    // Świętokrzyskie: 18 words (stare, komory, zakopane, świętokrzyskie, równe, ateneum). Like Buk.
    declension!("świętokrzyskie", 18, "~", like Buk;
    stem gen_sg: "~- like świętokrzyskie";
    ),
    // Wąż: 17 words (gabriel, anatol, wikłacz, babicz, motyl, wąż). Like Zachariasz, except in 2 cells: gen pl, acc pl.
    declension!("wąż", 17, "~", [gender: MasculinePersonal], like Zachariasz;
    gen_: _, "~y";
    acc: _, "~y";
    ),
    // Liberec: 17 words (liberec, homel, dunajec, zgorzelec, racibórz, mielec). Like Annopol with `ˇ` after each pattern.
    declension!("liberec", 17, "~ˇ", [gender: MasculineInanimate], like Annopol with "ˇ";
    ),
    // Malec: 17 words (niger, lew, niemen, malec, michalec, pawelec).
    declension!("malec", 17, "~e~";
    stem gen_sg: "~~- like malec";
    nom: "~e~", "~~owie";
    ),
    // Pcim: 16 words (wrocław, zagrzeb, radom, bytom, oświęcim, jarząb). Like Buk, except in 4 cells: gen sg, dat sg, loc sg, voc sg.
    declension!("pcim", 16, "~", like Buk;
    gen_: "~ia", _;
    dat: "~iowi", _;
    loc: "~iI", _;
    voc: "~iI", _;
    ),
    // Wesoła: 15 words (szczęsna, wolna, górna, biała, fiszerowa, dubna).
    declension!("wesoła", 15, "~a", [gender: Feminine];
    nom: "~a", "~e";
    gen_: "~ej", "~ych";
    dat: "~ej", "~ym";
    acc: "~ą", "~e";
    ins: "~ą", "~ymi";
    loc: "~ej", "~ych";
    voc: "~a", _;
    ),
    // Głód: 15 words (drozd, zaród, mrzygłód, pogłód, wrzód, ziemichód). Like Obed with `ˇ` after each pattern.
    declension!("głód", 15, "~ˇ", [gender: MasculinePersonal], like Obed with "ˇ";
    ),
    // Ostrowiec: 15 words (sosnowiec, królewiec, żywiec, śmigiel, drzewiec, bolesławiec). Like Malec, except in 5 cells: nom sg, nom pl, acc sg, acc pl, voc sg.
    declension!("ostrowiec", 15, "~ie~", like Malec;
    nom: "~ie~", "~~e";
    acc: "~ie~", "~~e";
    voc: "~~I", _;
    ),
    // Magda: 14 words (rebeka, monika, marika, angelika, dominika, ameryka). Like Polana, except in 2 cells: dat sg, loc sg.
    declension!("magda", 14, "~a", [gender: Feminine], like Polana;
    dat: "~zie", _;
    loc: "~zie", _;
    ),
    // Knefel: 14 words (narew, skrzek, kurdziel, grądziel, grondziel, ćwiek). Like Malec, except in 4 cells: nom pl, gen pl, acc pl, voc sg.
    declension!("knefel", 14, "~e~", like Malec;
    nom: _, "~e~owie";
    gen_: _, "~e~ów";
    acc: _, "~e~ów";
    voc: "~~I", _;
    ),
    // Naaman: 14 words (charon, alfred, bernard, enceladus, oberon, kain). Like Pegaz, except in 1 cell: nom pl.
    declension!("naaman", 14, "~", [gender: MasculinePersonal], like Pegaz;
    nom: _, "~i";
    ),
    // Powązki: 11 words (helsinki, murcki, zaduszki, ząbki, błaszki, koluszki).
    declension!("powązki", 11, "~~i", [gender: Feminine];
    nom: "~~i", "~~i";
    gen_: _, "~e~";
    dat: _, "~~om";
    acc: _, "~~i";
    ins: _, "~~ami";
    loc: _, "~~ach";
    ),
    // Wyszogród: 11 words (bóbr, siedmiogród, zachód, kaczogród, carogród, piotrogród).
    declension!("wyszogród", 11, "~ó~", [gender: MasculineInanimate];
    nom: "~ó~", _;
    gen_: "~o~I", _;
    dat: "~o~owi", _;
    acc: "~ó~", _;
    ins: "~o~em", _;
    loc: "~o~zie", _;
    voc: "~o~zie", _;
    ),
    // Obed: 10 words (freud, oswald, romuald, barud, marud, brud). Like Zachariasz, except in 2 cells: loc sg, voc sg.
    declension!("obed", 10, "~", [gender: MasculinePersonal], like Zachariasz;
    loc: "~zie", _;
    voc: "~zie", _;
    ),
    // Noe: 10 words (dante, goethe, noe, lange, nietzsche, jozue). Like Zachariasz, except in 6 cells: nom sg, gen sg, dat sg, acc sg, loc sg, voc sg.
    declension!("noe", 10, "~e", [gender: MasculinePersonal], like Zachariasz;
    nom: "~e", _;
    gen_: "~ego", _;
    dat: "~emI", _;
    acc: "~ego", _;
    loc: "~em", _;
    voc: "~e", _;
    ),
    // Tola: 10 words (ala, ela, ola, lola, madzia, pola). Like Anula, except in 1 cell: voc sg.
    declension!("tola", 10, "~a", [gender: Feminine], like Anula;
    voc: "~I", _;
    ),
    // Apacz: 10 words (mateusz, judasz, arkadiusz, remigiusz, klaudiusz, apacz). Like Wąż, except in 1 cell: nom pl.
    declension!("apacz", 10, "~", [gender: MasculinePersonal], like Wąż;
    nom: _, "~e";
    ),
    // Piaseczno: 10 words (jaworzno, drezno, gniezno, leszno, debrzno, tuczno). Like Annopol with `ˇ` after each pattern (`oˇ` after ~), except in 3 cells: dat sg, loc sg, voc sg.
    declension!("piaseczno", 10, "~oˇ", [gender: Neuter], like Annopol with "ˇ", "oˇ" after "~";
    dat: "~uˇ", _;
    loc: "~ieˇ", _;
    voc: "~oˇ", _;
    ),
    // Aleksandrów: 10 words (kościół, żyrardów, czarnogłów, jeżów, leonardów, syców).
    declension!("aleksandrów", 10, "~ó~", [gender: MasculineInanimate];
    nom: "~ó~", "~o~y";
    gen_: "~o~a", "~o~ów";
    dat: "~o~owi", "~o~om";
    acc: "~ó~", "~o~y";
    ins: "~o~em", "~o~ami";
    loc: "~o~Ie", "~o~ach";
    voc: "~o~Ie", _;
    ),
    // Ania: 9 words (hania, tania, ania, mania, monia, ksenia).
    declension!("ania", 9, "~nia", [gender: Feminine];
    stem gen_sg: "~- like ania";
    nom: "~nia", "~nie";
    ),
    // Lewi: 8 words (bliźnięta, lewi, vivaldi, dostatni, wyszkoni, nędzi).
    declension!("lewi", 8, "~";
    stem gen_sg: "~- like zełenski";
    nom: "~", "~|~owie";
    ),
    // Bugiel: 8 words (kukiel, bugiel, smykiel, pęgiel, pengiel, fogiel).
    declension!("bugiel", 8, "~iel", [gender: MasculinePersonal];
    stem gen_sg: "~l- like zachariasz";
    nom: "~iel", "~lowie";
    ),
    // Sokół: 8 words (sokół, popiół, bawół, wszół, chochół, gogół).
    declension!("sokół", 8, "~łˇ", [gender: MasculinePersonal];
    nom: "~łˇ", "~łowieˇ";
    gen_: "~łaˇ", "~łówˇ";
    dat: "~łowiˇ", "~łomˇ";
    acc: "~łaˇ", "~łówˇ";
    ins: "~łemˇ", "~łamiˇ";
    loc: "~leˇ", "~łachˇ";
    voc: "~leˇ", _;
    ),
    // Wsół: 7 words (suchodół, sudół, gocół, wsół, rosół, prosół).
    declension!("wsół", 7, "~ół";
    stem gen_sg: "~o- like wsół";
    nom: "~ół", "~ołowie";
    ),
    // Stasiek: 7 words (adasiek, wiesiek, jasiek, grzesiek, mgłosiek, bosiek).
    declension!("stasiek", 7, "~siek", [gender: MasculinePersonal];
    stem gen_sg: "~śk- like stasiek";
    nom: "~siek", "~śkowie";
    ),
    // Koziec: 7 words (dudziec, chudziec, koziec, gryziec, maziec, hudziec).
    declension!("koziec", 7, "~ziec", [gender: MasculinePersonal];
    stem gen_sg: "~źc- like boniec";
    nom: "~ziec", "~źcowie";
    ),
    // Aśka: 7 words (zośka, gośka, baśka, kaśka, joaśka, aśka).
    declension!("aśka", 7, "~śka", [gender: Feminine];
    nom: "~śka", "~śki";
    gen_: "~śki", "~siek";
    dat: "~śce", "~śkom";
    acc: "~śkę", "~śki";
    ins: "~śką", "~śkami";
    loc: "~śce", "~śkach";
    voc: "~śko", _;
    ),
    // Pompeje: 7 words (himalaje, pireneje, hawaje, międzyzdroje, czerniowce, pompeje). Like Racławice, except in 1 cell: gen pl.
    declension!("pompeje", 7, "~e", like Racławice;
    gen_: _, "~ów";
    ),
    // Cpn: 7 words (cpn, pis, mops, mon, pwn, zbowid).
    declension!("cpn", 7, "~";
    nom: "~", "~-y";
    gen_: "~-u", "~-ów";
    dat: "~-owi", "~-om";
    acc: "~", "~-y";
    ins: "~-em", "~-ami";
    loc: "~-ie", "~-ach";
    voc: "~-ie", _;
    ),
    // Błonie: 7 words (odrodzenie, wniebowstąpienie, zmartwychwstanie, błonie, ustronie, zwiastowanie). Like Goń, except in 7 cells: nom sg, nom pl, gen pl, dat sg, acc sg, acc pl, ….
    declension!("błonie", 7, "~nie", [gender: Neuter], like Goń;
    nom: "~nie", "~nia";
    gen_: _, "~ń";
    dat: "~niI", _;
    acc: "~nie", "~nia";
    voc: "~nie", _;
    ),
    // Zwierzyniec: 7 words (ołomuniec, kozieniec, zwierzyniec, złocieniec, trzyniec, horyniec).
    declension!("zwierzyniec", 7, "~nie~", [gender: MasculineInanimate];
    nom: "~nie~", "~ń~e";
    gen_: "~ń~a", "~ń~ów";
    dat: "~ń~owi", "~ń~om";
    acc: "~nie~", "~ń~e";
    ins: "~ń~em", "~ń~ami";
    loc: "~ń~u", "~ń~ach";
    voc: "~ń~u", _;
    ),
    // Głów: 7 words (kocój, mosór, stós, krawców, szewców, kozdój). Like Aleksandrów, except in 1 cell: nom pl.
    declension!("głów", 7, "~ó~", [gender: MasculinePersonal], like Aleksandrów as ACC_AS_GEN;
    stem gen_sg: "~o~- like głów";
    nom: _, "~o~owie";
    ),
    // Indie: 6 words (indie, seszele, antyle, karkonosze, dardanele, szawle). Like Racławice, except in 1 cell: gen pl.
    declension!("indie", 6, "~e", like Racławice;
    gen_: _, "~i";
    ),
    // Szerlok: 6 words (ludwik, krzyżak, krawczuk, głombik, błaszak, szerlok).
    declension!("szerlok", 6, "~k", [gender: MasculinePersonal];
    stem gen_sg: "~k- like szerlok";
    nom: "~k", "~cy";
    ),
    // Japet: 6 words (hamlet, hubert, kohelet, paraklet, japet, deputat). Like Naaman with `ˇ` after each pattern.
    declension!("japet", 6, "~ˇ", [gender: MasculinePersonal], like Naaman with "ˇ";
    ),
    // Idec: 6 words (vogel, hegel, fogel, lofek, gruchel, suseł). Like Malec.
    declension!("idec", 6, "~e~", [gender: MasculinePersonal], like Malec;
    stem gen_sg: "~~- like goń";
    ),
    // Bydgoszcz: 6 words (bydgoszcz, choroszcz, mokosz, supraśl, gołańcz, chodzież). Like Buk.
    declension!("bydgoszcz", 6, "~", [gender: Feminine], like Buk;
    stem gen_sg: "~- like bydgoszcz";
    ),
    // Tadeusz: 5 words (tadeusz, andrzej, smalcjusz, zenobiusz, lukianusz). Like Zachariasz, except in 1 cell: nom pl.
    declension!("tadeusz", 5, "~", [gender: MasculinePersonal], like Zachariasz;
    nom: _, "~e|~owie";
    ),
    // Stary: 5 words (stary, szczodry, szary, chytry, makary). Like Horacy, except in 1 cell: nom pl.
    declension!("stary", 5, "~y", [gender: MasculinePersonal], like Horacy;
    nom: _, "~zy";
    ),
    // Cały: 5 words (ciepły, cały, goły, rychły, obiegły).
    declension!("cały", 5, "~ły", [gender: MasculinePersonal];
    stem gen_sg: "~ł- like horacy";
    nom: "~ły", "~li";
    ),
    // Ali: 5 words (ali, aureli, marceli, bazyli, wasyli).
    declension!("ali", 5, "~i", [gender: MasculinePersonal];
    nom: "~i", "~owie";
    gen_: "~ego", "~ich";
    dat: "~emI", "~im";
    acc: "~ego", "~ich";
    ins: "~im", "~imi";
    loc: "~im", "~ich";
    voc: "~i", _;
    ),
    // Stambuł: 5 words (bajkał, komsomoł, stambuł, istambuł, kaguł). Like Bagno, except in 7 cells: nom sg, gen sg, dat sg, acc sg, ins sg, loc sg, ….
    declension!("stambuł", 5, "~ł", [gender: MasculineInanimate], like Bagno;
    nom: "~ł", _;
    gen_: "~łI", _;
    dat: "~łowi", _;
    acc: "~ł", _;
    ins: "~łem", _;
    loc: "~le", _;
    voc: "~le", _;
    ),
    // Jacuś: 5 words (jaruś, piotruś, jacuś, miruś, aguś). Like Wituś, except in 1 cell: nom pl.
    declension!("jacuś", 5, "~ś", [gender: MasculinePersonal], like Wituś;
    nom: _, "~sie|~siowie";
    ),
    // Woźniki: 5 words (saloniki, suwałki, oborniki, panewniki, woźniki). Like Racławice, except in 3 cells: nom sg, nom pl, acc pl.
    declension!("woźniki", 5, "~i", [gender: Feminine], like Racławice;
    nom: "~i", "~i";
    acc: _, "~i";
    ),
    // Biniek: 5 words (bieniek, staniek, heniek, biniek, maniek).
    declension!("biniek", 5, "~niek", [gender: MasculinePersonal];
    stem gen_sg: "~ńk- like stasiek";
    nom: "~niek", "~ńkowie";
    ),
    // Triest: 5 words (belfast, holocaust, triest, holokaust, babimost).
    declension!("triest", 5, "~tˇ", [gender: MasculineInanimate];
    nom: "~tˇ", "~tyˇ";
    gen_: "~tIˇ", "~tówˇ";
    dat: "~towiˇ", "~tomˇ";
    acc: "~tˇ", "~tyˇ";
    ins: "~temˇ", "~tamiˇ";
    loc: "~cieˇ", "~tachˇ";
    voc: "~cieˇ", _;
    ),
    // Józia: 4 words (zuzia, jadzia, kazia, józia).
    declension!("józia", 4, "~zia", [gender: Feminine];
    nom: "~zia", "~zie";
    gen_: "~zi", "~ź";
    dat: "~zi", "~ziom";
    acc: "~zię", "~zie";
    ins: "~zią", "~ziami";
    loc: "~zi", "~ziach";
    voc: "~ziI", _;
    ),
    // Witek: 4 words (witek, adamek, stefanek, antek). Like Idec, except in 1 cell: nom pl.
    declension!("witek", 4, "~e~", [gender: MasculinePersonal], like Idec;
    stem gen_sg: "~~- like szerlok";
    nom: _, "~~i|~~owie";
    ),
    // Nykiel: 4 words (nykiel, brongiel, brągiel, miszkiel). Like Ostrowiec, except in 4 cells: nom pl, gen pl, acc sg, acc pl.
    declension!("nykiel", 4, "~ie~", [gender: MasculinePersonal], like Ostrowiec;
    nom: _, "~ie~owie";
    gen_: _, "~ie~ów";
    acc: "~~a", "~ie~ów";
    ),
    // Fiszer: 4 words (melchior, fiszer, krzysztofor, treder). Like Żubr, except in 1 cell: nom pl.
    declension!("fiszer", 4, "~", [gender: MasculinePersonal], like Żubr;
    nom: _, "~zy";
    ),
    // Szaweł: 4 words (paweł, gaweł, dybeł, szaweł).
    declension!("szaweł", 4, "~eł", [gender: MasculinePersonal];
    stem gen_sg: "~- like wsół";
    nom: "~eł", "~łowie";
    ),
    // Prypeć: 4 words (noteć, prypeć, pakość, solidarność). Like Bagno, except in 7 cells: nom sg, gen sg, dat sg, acc sg, ins sg, loc sg, ….
    declension!("prypeć", 4, "~ć", [gender: Feminine], like Bagno;
    nom: "~ć", _;
    gen_: "~ci", _;
    dat: "~ci", _;
    acc: "~ć", _;
    ins: "~cią", _;
    loc: "~ci", _;
    voc: "~ci", _;
    ),
    // Kieś: 4 words (białoruś, oś, kieś, wszechruś). Like Tosia, except in 4 cells: nom sg, gen pl, acc sg, voc sg.
    declension!("kieś", 4, "~ś", like Tosia;
    nom: "~ś", _;
    gen_: _, "~si";
    acc: "~ś", _;
    voc: "~si", _;
    ),
    // Borki: 4 words (białobrzegi, bobrowniki, beatlesi, borki). Like Woźniki, except in 1 cell: gen pl.
    declension!("borki", 4, "~i", [gender: MasculineInanimate], like Woźniki;
    gen_: _, "~ów";
    ),
    // Borek: 4 words (damaszek, borek, szadek, łek). Like Buk with `ˇ` after each pattern.
    declension!("borek", 4, "~ˇ", [gender: MasculineInanimate], like Buk with "ˇ";
    ),
    // Becia: 4 words (tonia, ewunia, becia, rysia). Like Tola, except in 3 cells: gen sg, dat sg, loc sg.
    declension!("becia", 4, "~a", [gender: Feminine], like Tola;
    gen_: "~", _;
    dat: "~", _;
    loc: "~", _;
    ),
    // Estera: 4 words (kinga, jadwiga, iga, tybinga). Like Polana, except in 2 cells: dat sg, loc sg.
    declension!("estera", 4, "~a", [gender: Feminine], like Polana;
    dat: "~ze", _;
    loc: "~ze", _;
    ),
    // Maryja: 4 words (maja, kaja, maryja, biskaja). Like Biskaja, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("maryja", 4, "~ja", [gender: Feminine], like Biskaja;
    nom: _, "~je";
    gen_: _, "~i";
    acc: _, "~je";
    ),
    // Iwo: 3 words (otto, hugo, iwo).
    declension!("iwo", 3, "~", [gender: MasculinePersonal];
    stem gen_sg: "~n- like głów";
    nom: "~", "~nowie";
    ),
    // Węgry: 3 words (niemcy, węgry, austro-węgry). Like Powązki, except in 5 cells: nom sg, nom pl, gen pl, acc pl, loc pl.
    declension!("węgry", 3, "~~y", like Powązki;
    nom: "~~y", "~~y";
    gen_: _, "~ie~";
    acc: _, "~~y";
    loc: _, "~~zech";
    ),
    // Ariel: 3 words (abel, ariel, umbriel). Like Knefel, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("ariel", 3, "~e~", [gender: MasculinePersonal], like Knefel;
    nom: _, "~e~e";
    gen_: _, "~~i";
    acc: _, "~~i";
    ),
    // Bysiec: 3 words (bysiec, kosiec, misiec).
    declension!("bysiec", 3, "~siec", [gender: MasculinePersonal];
    stem gen_sg: "~śc- like boniec";
    nom: "~siec", "~ścowie";
    ),
    // Jawor: 3 words (arktur, twitter, jawor). Like Annopol, except in 2 cells: loc sg, voc sg.
    declension!("jawor", 3, "~", like Annopol;
    loc: "~ze", _;
    voc: "~ze", _;
    ),
    // Azor: 3 words (tytus, azor, justyn). Like Natolin, except in 1 cell: acc sg.
    declension!("azor", 3, "~", like Natolin;
    acc: "~a", _;
    ),
    // Wlazło: 3 words (wlazło, wlizło, oślizło).
    declension!("wlazło", 3, "~zło", [gender: MasculinePersonal];
    nom: "~zło", "~złowie";
    gen_: "~zły", "~złów";
    dat: "~źle", "~złom";
    acc: "~złę", "~złów";
    ins: "~złą", "~złami";
    loc: "~źle", "~złach";
    voc: "~zło", _;
    ),
    // Jagiełło: 3 words (jagiełło, skirgiełło, dowgiałło).
    declension!("jagiełło", 3, "~łło", [gender: MasculinePersonal];
    nom: "~łło", "~łłowie";
    gen_: "~łły", "~łłów";
    dat: "~lle", "~łłom";
    acc: "~łłę", "~łłów";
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
    // Natalli: 3 words (natalli, bacciarelli, tekieli). Like Ali, except in 1 cell: nom pl.
    declension!("natalli", 3, "~i", [gender: MasculinePersonal], like Ali;
    nom: _, "~i";
    ),
    // Dauha: 3 words (ad-dauha, dauha, sapieha).
    declension!("dauha", 3, "~ha";
    nom: "~ha", "~howie";
    gen_: "~hy", "~hów";
    dat: "~sze|~że", "~hom";
    acc: "~hę", "~hów";
    ins: "~hą", "~hami";
    loc: "~sze|~że", "~hach";
    voc: "~ho", _;
    ),
    // Idzi: 3 words (antoni, bruzi, idzi). Like Lewi, except in 1 cell: nom pl.
    declension!("idzi", 3, "~", [gender: MasculinePersonal], like Lewi;
    nom: _, "~owie";
    ),
    // Prl: 3 words (sok, prl, zus). Like Buk, except in 5 cells: gen sg, dat sg, ins sg, loc sg, voc sg.
    declension!("prl", 3, "~", [gender: MasculineInanimate], like Buk;
    gen_: "~-I", _;
    dat: "~-owi", _;
    ins: "~-em", _;
    loc: "~-I", _;
    voc: "~-I", _;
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
    // Cło: 3 words (kadzidło, cło, gopło). Like Stambuł with `` after each pattern (`o` after ł), except in 3 cells: gen sg, dat sg, voc sg.
    declension!("cło", 3, "~ło", [gender: Neuter], like Stambuł with "", "o" after "ł";
    gen_: "~ła", _;
    dat: "~łI", _;
    voc: "~ło", _;
    ),
    // Hur: 3 words (zbir, hur, bbwr). Like Prl, except in 2 cells: loc sg, voc sg.
    declension!("hur", 3, "~", [gender: MasculineInanimate], like Prl;
    loc: "~-ze", _;
    voc: "~-ze", _;
    ),
    // Guzda: 3 words (guzda, zagozda, gwiozda). Like Juda with `ˇ` after each pattern.
    declension!("guzda", 3, "~aˇ", [gender: MasculinePersonal], like Juda with "ˇ";
    ),
    // Kuty: 3 words (luty, kuty, pyskaty). Like Guzy with `ˇ` after each pattern.
    declension!("kuty", 3, "~yˇ", [gender: MasculinePersonal], like Guzy with "ˇ";
    ),
    // Świder: 3 words (świder, wawer, skamander). Like Jawor with `ˇ` after each pattern.
    declension!("świder", 3, "~ˇ", [gender: MasculineInanimate], like Jawor with "ˇ";
    ),
];
