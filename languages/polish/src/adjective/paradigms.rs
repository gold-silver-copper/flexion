//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~y`, `pełny`: the stem and `y`). A stem in two pieces (`~~ki`, `niski`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~yˇ`: `party`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~- like pełny\"`: the slot's cells are `pełny`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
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
/// `comparative`
/// `superlative`
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem adjective_nom_vir_anim: $s1:tt;)?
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
     $(comparative: $c60:tt;)?
     $(superlative: $c61:tt;)?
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
                $(flexion::cell!($c60),)? "\t",
                $(flexion::cell!($c61),)? "\t",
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

/// What a declension adds after each pattern of the one it is like (`with "", "y" after "~"`: ``, or `y`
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
    /// Like `pełny`: 7,604 words.
    Pełny,
    /// Like `słaby`: 1,579 words.
    Słaby,
    /// Like `niski`: 1,266 words.
    Niski,
    /// Like `party`: 1,022 words.
    Party,
    /// Like `ciężki`: 573 words.
    Ciężki,
    /// Like `odpowiedni`: 229 words.
    Odpowiedni,
    /// Like `prosty`: 47 words.
    Prosty,
    /// Like `długi`: 46 words.
    Długi,
    /// Like `stały`: 44 words.
    Stały,
    /// Like `mały`: 30 words.
    Mały,
    /// Like `soboli`: 23 words.
    Soboli,
    /// Like `otwarty`: 20 words.
    Otwarty,
    /// Like `uczulony`: 20 words.
    Uczulony,
    /// Like `ostry`: 14 words.
    Ostry,
    /// Like `herbaciany`: 13 words.
    Herbaciany,
    /// Like `zajęczy`: 12 words.
    Zajęczy,
    /// Like `wart`: 8 words.
    Wart,
    /// Like `zwięzły`: 7 words.
    Zwięzły,
    /// Like `wązki`: 4 words.
    Wązki,
    /// Like `nędzny`: 4 words.
    Nędzny,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 20] = [
        Declension::Pełny,
        Declension::Słaby,
        Declension::Niski,
        Declension::Party,
        Declension::Ciężki,
        Declension::Odpowiedni,
        Declension::Prosty,
        Declension::Długi,
        Declension::Stały,
        Declension::Mały,
        Declension::Soboli,
        Declension::Otwarty,
        Declension::Uczulony,
        Declension::Ostry,
        Declension::Herbaciany,
        Declension::Zajęczy,
        Declension::Wart,
        Declension::Zwięzły,
        Declension::Wązki,
        Declension::Nędzny,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 20] = [
    // Pełny: 7,604 words (jenny, bury, bezwstydny, homoseksualny, uszny, dobry).
    declension!("pełny", 7604, "~y";
    stem lemma: "~- like pełny";
    nom_f: _, derived;
    nom_n: _, derived;
    nom_vir: "~i", _;
    nom_nvir: derived, derived;
    gen_m: _, derived;
    gen_f: _, derived;
    gen_n: derived, derived;
    gen_vir: _, derived;
    gen_nvir: derived, derived;
    dat_m: _, derived;
    dat_f: derived, derived;
    dat_n: derived, derived;
    dat_vir: _, derived;
    dat_nvir: derived, derived;
    acc_m: derived, _;
    acc_n: derived, derived;
    acc_vir: derived, derived;
    acc_nvir: derived, derived;
    ins_m: derived, derived;
    ins_n: derived, derived;
    ins_vir: _, derived;
    ins_nvir: derived, derived;
    loc_m: derived, derived;
    loc_f: derived, derived;
    loc_n: derived, derived;
    loc_vir: derived, derived;
    loc_nvir: derived, derived;
    comparative: "~iejszy";
    ),
    // Słaby: 1,579 words (mulczujący, różowy, żółty, chory, stary, ciepły). Like Wart with `` after each pattern (`y` after ~), except in 1 cell: comparative.
    declension!("słaby", 1579, "~y", like Wart with "", "y" after "~";
    comparative: "~szy";
    ),
    // Niski: 1,266 words (polski, rosyjski, norweski, ruski, łaciński, morski). Like Wart with `~ki` after each pattern, except in 13 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("niski", 1266, "~~ki", like Wart with "~ki";
    nom_f: "~~ka", _;
    nom_n: "~~kie", _;
    nom_vir: "~~cy", _;
    gen_m: "~~kiego", _;
    gen_f: "~~kiej", _;
    gen_vir: "~~kich", _;
    dat_m: "~~kiemu", _;
    dat_vir: "~~kim", _;
    acc_f: _, "~~ką";
    ins_f: "~~ką", "~~ką";
    ins_vir: "~~kimi", _;
    comparative: "~ż~zy";
    ),
    // Party: 1,022 words (party, złoty, pity, ciasny, czwarty, piąty). Like Pełny with `ˇ` after each pattern.
    declension!("party", 1022, "~yˇ", like Pełny with "ˇ";
    ),
    // Ciężki: 573 words (słodki, jaki, malutki, niemiecki, ciężki, grecki). Like Wart with `ki` after each pattern, except in 13 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("ciężki", 573, "~ki", like Wart with "ki";
    nom_f: "~ka", _;
    nom_n: "~kie", _;
    nom_vir: "~cy", _;
    gen_m: "~kiego", _;
    gen_f: "~kiej", _;
    gen_vir: "~kich", _;
    dat_m: "~kiemu", _;
    dat_vir: "~kim", _;
    acc_f: _, "~ką";
    ins_f: "~ką", "~ką";
    ins_vir: "~kimi", _;
    comparative: "~szy";
    ),
    // Odpowiedni: 229 words (psi, kani, babi, kuni, tani, dropi). Like Pełny, except in 7 cells: nom_m inan, nom_vir anim, gen_vir anim, dat_vir anim, acc_m inan, ins_vir anim, ….
    declension!("odpowiedni", 229, "~", like Pełny;
    nom_m: _, "~";
    nom_vir: "~", _;
    gen_vir: "~ch", _;
    dat_vir: "~m", _;
    acc_m: _, "~";
    ins_vir: "~mi", _;
    comparative: "~ejszy";
    ),
    // Prosty: 47 words (hardy, prosty, pusty, szósty, twardy, chudy). Like Pełny with `ˇ` after each pattern, except in 1 cell: comparative.
    declension!("prosty", 47, "~yˇ", like Pełny with "ˇ";
    comparative: "~szyˇ";
    ),
    // Długi: 46 words (nagi, długi, mnogi, wrogi, ubogi, błogi). Like Wart with `gi` after each pattern, except in 13 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("długi", 46, "~gi", like Wart with "gi";
    nom_f: "~ga", _;
    nom_n: "~gie", _;
    nom_vir: "~dzy", _;
    gen_m: "~giego", _;
    gen_f: "~giej", _;
    gen_vir: "~gich", _;
    dat_m: "~giemu", _;
    dat_vir: "~gim", _;
    acc_f: _, "~gą";
    ins_f: "~gą", "~gą";
    ins_vir: "~gimi", _;
    comparative: "~ższy";
    ),
    // Stały: 44 words (miły, spleśniały, były, dojrzały, stały, doskonały). Like Wart with `ły` after each pattern, except in 13 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("stały", 44, "~ły", like Wart with "ły";
    nom_f: "~ła", _;
    nom_n: "~łe", _;
    nom_vir: "~li", _;
    gen_m: "~łego", _;
    gen_f: "~łej", _;
    gen_vir: "~łych", _;
    dat_m: "~łemu", _;
    dat_vir: "~łym", _;
    acc_f: _, "~łą";
    ins_f: "~łą", "~łą";
    ins_vir: "~łymi", _;
    comparative: "~lszy";
    ),
    // Mały: 30 words (zwykły, ciekły, niezwykły, ścisły, nikły, smukły). Like Wart with `ły` after each pattern, except in 13 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("mały", 30, "~ły", like Wart with "ły";
    nom_f: "~ła", _;
    nom_n: "~łe", _;
    nom_vir: "~li", _;
    gen_m: "~łego", _;
    gen_f: "~łej", _;
    gen_vir: "~łych", _;
    dat_m: "~łemu", _;
    dat_vir: "~łym", _;
    acc_f: _, "~łą";
    ins_f: "~łą", "~łą";
    ins_vir: "~łymi", _;
    comparative: "~lejszy";
    ),
    // Soboli: 23 words (orli, muli, karli, ośli, krokodyli, pszczeli). Like Wart with `` after each pattern (`i` after ~), except in 3 cells: gen_vir anim, dat_vir anim, ins_vir anim.
    declension!("soboli", 23, "~i", like Wart with "", "i" after "~";
    gen_vir: "~ich", _;
    dat_vir: "~im", _;
    ins_vir: "~imi", _;
    ),
    // Otwarty: 20 words (szyty, uszyty, umyty, myty, zmyty, wymyty). Like Wart with `ty` after each pattern, except in 14 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("otwarty", 20, "~ty", like Wart with "ty";
    nom_f: "~ta", _;
    nom_n: "~te", _;
    nom_vir: "~ci", _;
    gen_m: "~tego", _;
    gen_f: "~tej", _;
    gen_vir: "~tych", _;
    dat_m: "~temu", _;
    dat_vir: "~tym", _;
    acc_f: _, "~tą";
    ins_f: "~tą", "~tą";
    ins_vir: "~tymi", _;
    comparative: "~tszy";
    superlative: "naj~tszy";
    ),
    // Uczulony: 20 words (ulubiony, szalony, uczony, wyszczerbiony, wrony, lubiony). Like Wart with `ony` after each pattern, except in 13 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("uczulony", 20, "~ony", like Wart with "ony";
    nom_f: "~ona", _;
    nom_n: "~one", _;
    nom_vir: "~eni", _;
    gen_m: "~onego", _;
    gen_f: "~onej", _;
    gen_vir: "~onych", _;
    dat_m: "~onemu", _;
    dat_vir: "~onym", _;
    acc_f: _, "~oną";
    ins_f: "~oną", "~oną";
    ins_vir: "~onymi", _;
    comparative: "~eńszy";
    ),
    // Ostry: 14 words (mokry, ostry, mądry, bystry, pstry, modry). Like Wart with `` after each pattern (`y` after ~), except in 2 cells: nom_vir anim, comparative.
    declension!("ostry", 14, "~y", like Wart with "", "y" after "~";
    nom_vir: "~zy", _;
    comparative: "~zejszy";
    ),
    // Herbaciany: 13 words (słony, jasnozielony, ciemnoczerwony, biało-czerwony, infraczerwony, zimozielony). Like Wart with `ny` after each pattern, except in 13 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("herbaciany", 13, "~ny", like Wart with "ny";
    nom_f: "~na", _;
    nom_n: "~ne", _;
    nom_vir: "~ni", _;
    gen_m: "~nego", _;
    gen_f: "~nej", _;
    gen_vir: "~nych", _;
    dat_m: "~nemu", _;
    dat_vir: "~nym", _;
    acc_f: _, "~ną";
    ins_f: "~ną", "~ną";
    ins_vir: "~nymi", _;
    comparative: "~ńszy";
    ),
    // Zajęczy: 12 words (bosy, łasy, rusy, krasy, kusy, kosy). Like Wart with `` after each pattern (`y` after ~), except in 3 cells: nom_vir anim, comparative, superlative.
    declension!("zajęczy", 12, "~y", like Wart with "", "y" after "~";
    nom_vir: "~y", _;
    comparative: "~szy";
    superlative: "naj~szy";
    ),
    // Wart: 8 words (wart, rad, syt, łaskaw, miłościw, kontent). Like Pełny, except in 3 cells: nom_m inan, acc_m inan, comparative.
    declension!("wart", 8, "~", like Pełny;
    nom_m: _, "~";
    acc_m: _, "~";
    comparative: derived;
    ),
    // Zwięzły: 7 words (zwięzły, rozwiązły, niezły, rozlazły, spełzły, wypełzły). Like Wart with `zły` after each pattern, except in 13 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("zwięzły", 7, "~zły", like Wart with "zły";
    nom_f: "~zła", _;
    nom_n: "~złe", _;
    nom_vir: "~źli", _;
    gen_m: "~złego", _;
    gen_f: "~złej", _;
    gen_vir: "~złych", _;
    dat_m: "~złemu", _;
    dat_vir: "~złym", _;
    acc_f: _, "~złą";
    ins_f: "~złą", "~złą";
    ins_vir: "~złymi", _;
    comparative: "~źlejszy";
    ),
    // Wązki: 4 words (sąsiedzki, wązki, dobrosąsiedzki, grudziądzki). Like Odpowiedni with `~ką` after each pattern (`ą~ki` after ~), except in 10 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("wązki", 4, "~ą~ki", like Odpowiedni with "~ką", "ą~ki" after "~";
    nom_f: "~ą~ka", _;
    nom_n: "~ą~kie", _;
    nom_vir: "~ą~cy", _;
    gen_m: "~ą~kiego", _;
    gen_f: "~ą~kiej", _;
    gen_vir: "~ą~kich", _;
    dat_m: "~ą~kiemu", _;
    dat_vir: "~ą~kim", _;
    ins_vir: "~ą~kimi", _;
    comparative: "~ężs~y";
    ),
    // Nędzny: 4 words (żelazny, nędzny, nieprzyjazny, nieżelazny). Like Wart with `z~y` after each pattern, except in 13 cells: nom_f anim, nom_n anim, nom_vir anim, gen_m anim, gen_f anim, gen_vir anim, ….
    declension!("nędzny", 4, "~z~y", like Wart with "z~y";
    nom_f: "~z~a", _;
    nom_n: "~z~e", _;
    nom_vir: "~ź~i", _;
    gen_m: "~z~ego", _;
    gen_f: "~z~ej", _;
    gen_vir: "~z~ych", _;
    dat_m: "~z~emu", _;
    dat_vir: "~z~ym", _;
    acc_f: _, "~z~ą";
    ins_f: "~z~ą", "~z~ą";
    ins_vir: "~z~ymi", _;
    comparative: "~z~iejszy";
    ),
];
