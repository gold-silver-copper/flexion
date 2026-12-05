//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ˇ`, `ant`: the stem and `ˇ`). A stem in two pieces (`~i~`, `devir`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A capital (`I`, `A`)
//! is a class letter: a harmony law in `laws.rs` writes it, by the
//! letter before it. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ˇ`: `ant`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem acc_sg: \"~- like dalga\"`: the slot's cells are `dalga`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom` (sg, pl)
/// `acc` (sg, pl)
/// `dat` (sg, pl)
/// `loc` (sg, pl)
/// `abl` (sg, pl)
/// `gen_` (sg, pl)
/// `adjective_possessive_nom_one` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_nom_many` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_acc_one` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_acc_many` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_dat_one` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_dat_many` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_loc_one` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_loc_many` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_abl_one` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_abl_many` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_gen_one` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
/// `adjective_possessive_gen_many` (_1sg, _2sg, _3sg, _1pl, _2pl, _3pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem acc_sg: $s1:tt;)?
     $(nom: $c0:tt, $c1:tt;)?
     $(acc: $c2:tt, $c3:tt;)?
     $(dat: $c4:tt, $c5:tt;)?
     $(loc: $c6:tt, $c7:tt;)?
     $(abl: $c8:tt, $c9:tt;)?
     $(gen_: $c10:tt, $c11:tt;)?
     $(adjective_possessive_nom_one: $c12:tt, $c13:tt, $c14:tt, $c15:tt, $c16:tt, $c17:tt;)?
     $(adjective_possessive_nom_many: $c18:tt, $c19:tt, $c20:tt, $c21:tt, $c22:tt, $c23:tt;)?
     $(adjective_possessive_acc_one: $c24:tt, $c25:tt, $c26:tt, $c27:tt, $c28:tt, $c29:tt;)?
     $(adjective_possessive_acc_many: $c30:tt, $c31:tt, $c32:tt, $c33:tt, $c34:tt, $c35:tt;)?
     $(adjective_possessive_dat_one: $c36:tt, $c37:tt, $c38:tt, $c39:tt, $c40:tt, $c41:tt;)?
     $(adjective_possessive_dat_many: $c42:tt, $c43:tt, $c44:tt, $c45:tt, $c46:tt, $c47:tt;)?
     $(adjective_possessive_loc_one: $c48:tt, $c49:tt, $c50:tt, $c51:tt, $c52:tt, $c53:tt;)?
     $(adjective_possessive_loc_many: $c54:tt, $c55:tt, $c56:tt, $c57:tt, $c58:tt, $c59:tt;)?
     $(adjective_possessive_abl_one: $c60:tt, $c61:tt, $c62:tt, $c63:tt, $c64:tt, $c65:tt;)?
     $(adjective_possessive_abl_many: $c66:tt, $c67:tt, $c68:tt, $c69:tt, $c70:tt, $c71:tt;)?
     $(adjective_possessive_gen_one: $c72:tt, $c73:tt, $c74:tt, $c75:tt, $c76:tt, $c77:tt;)?
     $(adjective_possessive_gen_many: $c78:tt, $c79:tt, $c80:tt, $c81:tt, $c82:tt, $c83:tt;)?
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
                $(flexion::cell!($c62),)? "\t",
                $(flexion::cell!($c63),)? "\t",
                $(flexion::cell!($c64),)? "\t",
                $(flexion::cell!($c65),)? "\t",
                $(flexion::cell!($c66),)? "\t",
                $(flexion::cell!($c67),)? "\t",
                $(flexion::cell!($c68),)? "\t",
                $(flexion::cell!($c69),)? "\t",
                $(flexion::cell!($c70),)? "\t",
                $(flexion::cell!($c71),)? "\t",
                $(flexion::cell!($c72),)? "\t",
                $(flexion::cell!($c73),)? "\t",
                $(flexion::cell!($c74),)? "\t",
                $(flexion::cell!($c75),)? "\t",
                $(flexion::cell!($c76),)? "\t",
                $(flexion::cell!($c77),)? "\t",
                $(flexion::cell!($c78),)? "\t",
                $(flexion::cell!($c79),)? "\t",
                $(flexion::cell!($c80),)? "\t",
                $(flexion::cell!($c81),)? "\t",
                $(flexion::cell!($c82),)? "\t",
                $(flexion::cell!($c83),)? "\t",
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

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `dalga`: 3,990 words.
    Dalga,
    /// Like `sav`: 2,952 words.
    Sav,
    /// Like `ant`: 1,740 words.
    Ant,
    /// Like `makas`: 762 words.
    Makas,
    /// Like `kiriş`: 686 words.
    Kiriş,
    /// Like `yer`: 105 words.
    Yer,
    /// Like `devir`: 47 words.
    Devir,
    /// Like `göz`: 28 words.
    Göz,
    /// Like `akıl`: 25 words.
    Akıl,
    /// Like `ekolog`: 17 words.
    Ekolog,
    /// Like `gönül`: 17 words.
    Gönül,
    /// Like `mazak`: 14 words.
    Mazak,
    /// Like `kıskaç`: 13 words.
    Kıskaç,
    /// Like `hesap`: 12 words.
    Hesap,
    /// Like `keyif`: 12 words.
    Keyif,
    /// Like `kâğıt`: 11 words.
    Kâğıt,
    /// Like `nakış`: 9 words.
    Nakış,
    /// Like `efkâr`: 7 words.
    Efkâr,
    /// Like `burun`: 5 words.
    Burun,
    /// Like `set`: 4 words.
    Set,
    /// Like `ahit`: 3 words.
    Ahit,
    /// Like `ufuk`: 3 words.
    Ufuk,
    /// Like `işkâl`: 3 words.
    Işkâl,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 23] = [
        Declension::Dalga,
        Declension::Sav,
        Declension::Ant,
        Declension::Makas,
        Declension::Kiriş,
        Declension::Yer,
        Declension::Devir,
        Declension::Göz,
        Declension::Akıl,
        Declension::Ekolog,
        Declension::Gönül,
        Declension::Mazak,
        Declension::Kıskaç,
        Declension::Hesap,
        Declension::Keyif,
        Declension::Kâğıt,
        Declension::Nakış,
        Declension::Efkâr,
        Declension::Burun,
        Declension::Set,
        Declension::Ahit,
        Declension::Ufuk,
        Declension::Işkâl,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 23] = [
    // Dalga: 3,990 words (abide, bone, nine, sela, banko, yeti).
    declension!("dalga", 3990, "~";
    stem acc_sg: "~- like dalga";
    nom: "~", "~lAr";
    loc: "~dA", _;
    adjective_possessive_nom_one: _, _, _, _, _, "~lArI";
    adjective_possessive_nom_many: _, "~lArIn", "~lArI", _, _, "~lArI";
    adjective_possessive_acc_many: _, "~lArInI", "~lArInI", _, _, "~lArInI";
    adjective_possessive_dat_many: _, "~lArInA", "~lArInA", _, _, "~lArInA";
    adjective_possessive_loc_many: _, "~lArIndA", "~lArIndA", _, _, "~lArIndA";
    adjective_possessive_abl_many: _, "~lArIndAn", "~lArIndAn", _, _, "~lArIndAn";
    adjective_possessive_gen_many: _, "~lArInIn", "~lArInIn", _, _, "~lArInIn";
    ),
    // Sav: 2,952 words (pound, ab, abdal, en, in, seven). Like Dalga.
    declension!("sav", 2952, "~", like Dalga;
    stem acc_sg: "~- like sav";
    ),
    // Ant: 1,740 words (ant, art, bap, şibidak, müzik, kayak). Like Makas with `ˇ` after each pattern.
    declension!("ant", 1740, "~ˇ", like Makas with "ˇ";
    ),
    // Makas: 762 words (robot, port, bot, bank, but, mars). Like Sav.
    declension!("makas", 762, "~", like Sav;
    stem lemma: "~- like makas";
    ),
    // Kiriş: 686 words (abdest, lens, planet, bit, is, market). Like Makas, except in 19 cells: adjective_possessive_nom_one _3pl, adjective_possessive_nom_many _2sg, adjective_possessive_nom_many _3sg, adjective_possessive_nom_many _3pl, adjective_possessive_acc_many _2sg, adjective_possessive_acc_many _3sg, ….
    declension!("kiriş", 686, "~", like Makas;
    stem acc_sg: "~- like kiriş";
    adjective_possessive_nom_one: _, _, _, _, _, "~lerI";
    adjective_possessive_nom_many: _, "~lerIn", "~lerI", _, _, "~lerI";
    adjective_possessive_acc_many: _, "~lerInI", "~lerInI", _, _, "~lerInI";
    adjective_possessive_dat_many: _, "~lerInA", "~lerInA", _, _, "~lerInA";
    adjective_possessive_loc_many: _, "~lerIndA", "~lerIndA", _, _, "~lerIndA";
    adjective_possessive_abl_many: _, "~lerIndAn", "~lerIndAn", _, _, "~lerIndAn";
    adjective_possessive_gen_many: _, "~lerInIn", "~lerInIn", _, _, "~lerInIn";
    ),
    // Yer: 105 words (general, montreal, chat, ideal, metal, terminal). Like Kiriş, except in 2 cells: nom pl, loc sg.
    declension!("yer", 105, "~", like Kiriş;
    nom: _, "~ler";
    loc: "~de", _;
    ),
    // Devir: 47 words (zehir, emir, isim, dahil, devir, aciz).
    declension!("devir", 47, "~i~";
    stem lemma: "~i~- like devir";
    stem acc_sg: "~~- like kiriş";
    ),
    // Göz: 28 words (petrol, spoiler, gol, kabul, ampul, ful). Like Yer.
    declension!("göz", 28, "~", like Yer;
    stem acc_sg: "~- like göz";
    ),
    // Akıl: 25 words (hayır, ağız, akıl, asır, bağır, kayın).
    declension!("akıl", 25, "~ı~";
    stem lemma: "~ı~- like akıl";
    stem acc_sg: "~~- like sav";
    ),
    // Ekolog: 17 words (monolog, antropolog, ekolog, klimatolog, arkeolog, katalog). Like Sav with `ˇ` after each pattern.
    declension!("ekolog", 17, "~ˇ", like Sav with "ˇ";
    ),
    // Gönül: 17 words (göğüs, ömür, şükür, zulüm, gönül, özür).
    declension!("gönül", 17, "~ü~";
    stem lemma: "~ü~- like devir";
    stem acc_sg: "~~- like göz";
    ),
    // Mazak: 14 words (gök, olgunluk, lakayıtlık, yorgunluk, basketbolculuk, soğukkanlılık).
    declension!("mazak", 14, "~k";
    stem lemma: "~k- like makas";
    stem acc_sg: "~ğ- like sav";
    ),
    // Kıskaç: 13 words (öç, güç, felç, zangoç, ilâç, harç).
    declension!("kıskaç", 13, "~ç";
    stem lemma: "~ç- like makas";
    stem acc_sg: "~c- like sav";
    ),
    // Hesap: 12 words (kalıp, kulüp, celp, teyp, kütüp, mutaassıp).
    declension!("hesap", 12, "~p";
    stem lemma: "~p- like makas";
    stem acc_sg: "~b- like sav";
    ),
    // Keyif: 12 words (vakit, akis, beyit, hapis, bahis, nefis). Like Devir.
    declension!("keyif", 12, "~i~", like Devir;
    stem lemma: "~i~- like keyif";
    ),
    // Kâğıt: 11 words (aft, ametist, cilt, külot, sergüzeşt, metot).
    declension!("kâğıt", 11, "~t";
    stem lemma: "~t- like makas";
    stem acc_sg: "~d- like sav";
    ),
    // Nakış: 9 words (vakıf, şahıs, satıh, kasıt, vasıf, nakış). Like Akıl, except in 1 cell: loc sg.
    declension!("nakış", 9, "~ı~", like Akıl;
    loc: "~ı~ta", _;
    ),
    // Efkâr: 7 words (abanozgiller, efkâr, evsaf, sübyancılık, ağyar, fokgiller). Like Sav, except in 24 cells: nom pl, acc sg, dat sg, loc sg, gen_ sg, adjective_possessive_nom_one _3pl, ….
    declension!("efkâr", 7, "~", like Sav;
    nom: _, "~";
    acc: derived, _;
    dat: derived, _;
    loc: derived, _;
    gen_: derived, _;
    adjective_possessive_nom_one: _, _, _, _, _, "~ı";
    adjective_possessive_nom_many: _, "~ın", "~ı", _, _, "~ı";
    adjective_possessive_acc_many: _, "~ını", "~ını", _, _, "~ını";
    adjective_possessive_dat_many: _, "~ına", "~ına", _, _, "~ına";
    adjective_possessive_loc_many: _, "~ında", "~ında", _, _, "~ında";
    adjective_possessive_abl_many: _, "~ından", "~ından", _, _, "~ından";
    adjective_possessive_gen_many: _, "~ının", "~ının", _, _, "~ının";
    ),
    // Burun: 5 words (burun, oğul, uğur, boyun, omuz). Like Akıl.
    declension!("burun", 5, "~u~", like Akıl;
    stem lemma: "~u~- like akıl";
    ),
    // Set: 4 words (met, set, ret, cet). Like Kâğıt.
    declension!("set", 4, "~t", like Kâğıt;
    stem acc_sg: "~dd- like set";
    ),
    // Ahit: 3 words (nakit, lahit, ahit).
    declension!("ahit", 3, "~it";
    stem lemma: "~it- like makas";
    stem acc_sg: "~d- like kiriş";
    ),
    // Ufuk: 3 words (ufuk, nutuk, lütuf). Like Burun, except in 1 cell: loc sg.
    declension!("ufuk", 3, "~u~", like Burun;
    stem acc_sg: "~~- like ufuk";
    loc: "~u~ta", _;
    ),
    // Işkâl: 3 words (zül, suistimal, işkâl). Like Yer.
    declension!("işkâl", 3, "~", like Yer;
    stem acc_sg: "~l- like kiriş";
    ),
];
