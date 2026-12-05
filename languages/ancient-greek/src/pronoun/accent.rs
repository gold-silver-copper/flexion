//! Accent. Each word has a class: an accent pattern, which says cell by cell
//! which rule places the accent, and the syllable its stem is accented on,
//! counted from the lemma's end. `Stem`: where the lemma has it (persistent);
//! `Ending`: on the ending's first syllable; `Recessive`: as far from the end
//! as the law of limitation allows; `Last`, `NextToLast`: on that syllable of
//! the word. The law then moves it where it must, and
//! chooses acute or circumflex by the syllables' length.

use super::cell::*;
use flexion::{AccentPattern, Choice, StressClass};
use std::borrow::Cow;

/// Writes one accent pattern: the word it is named after, how many words
/// follow it, the pattern it is like (by its place, if any), then a row of
/// places per line, as the paradigm tables are laid out (`_`, or a row left
/// out: the place of the pattern it is like).
macro_rules! pattern {
    ($name:literal, $words:literal $(, like $parent:literal)?;
     $(nom_m: $c0:tt, $c1:tt, $c2:tt;)?
     $(nom_f: $c3:tt, $c4:tt, $c5:tt;)?
     $(nom_n: $c6:tt, $c7:tt, $c8:tt;)?
     $(gen_m: $c9:tt, $c10:tt, $c11:tt;)?
     $(gen_f: $c12:tt, $c13:tt, $c14:tt;)?
     $(gen_n: $c15:tt, $c16:tt, $c17:tt;)?
     $(dat_m: $c18:tt, $c19:tt, $c20:tt;)?
     $(dat_f: $c21:tt, $c22:tt, $c23:tt;)?
     $(dat_n: $c24:tt, $c25:tt, $c26:tt;)?
     $(acc_m: $c27:tt, $c28:tt, $c29:tt;)?
     $(acc_f: $c30:tt, $c31:tt, $c32:tt;)?
     $(acc_n: $c33:tt, $c34:tt, $c35:tt;)?
     $(voc_m: $c36:tt, $c37:tt, $c38:tt;)?
     $(voc_f: $c39:tt, $c40:tt, $c41:tt;)?
     $(voc_n: $c42:tt, $c43:tt, $c44:tt;)?
    ) => {
        AccentPattern {
            name: Cow::Borrowed($name),
            words: $words,
            parent: like!($($parent)?),
            places: Cow::Borrowed(concat!(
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
            )),
        }
    };
}

/// The pattern an accent pattern is like, by its place.
macro_rules! like {
    () => {
        None
    };
    ($parent:literal) => {
        Some($parent)
    };
}

/// The accent patterns, commonest first.
pub static PATTERNS: [AccentPattern<'static>; 4] = [
    // 0, `ὁδε`: 42 words.
    pattern!("ὁδε", 42;
    nom_m: Stem, Stem, Stem;
    nom_f: Stem, Stem, Stem;
    nom_n: Stem, Stem, Stem;
    gen_m: Stem, Stem, Stem;
    gen_f: Stem, Stem, NextToLast;
    gen_n: Stem, Stem, Stem;
    dat_m: Stem, Stem, Stem;
    dat_f: Stem, Stem, Stem;
    dat_n: Stem, Stem, Stem;
    acc_m: Stem, Stem, Stem;
    acc_f: Stem, Stem, Stem;
    acc_n: Stem, Stem, Stem;
    voc_m: Stem, Stem, Stem;
    voc_f: Stem, Stem, Stem;
    voc_n: Stem, Stem, Stem;
    ),
    // 1, `ἑαυτου`: 10 words. Like 0 (`ὁδε`), except in 9 cells.
    pattern!("ἑαυτου", 10, like 0;
    gen_m: Last, _, _;
    gen_f: Ending, _, _;
    gen_n: Last, _, _;
    dat_m: Last, _, _;
    dat_f: Ending, _, _;
    dat_n: Last, _, _;
    acc_m: Ending, _, _;
    acc_f: Ending, _, _;
    acc_n: Ending, _, _;
    ),
    // 2, `αὐτος`: 4 words. Like 0 (`ὁδε`), except in 1 cell.
    pattern!("αὐτος", 4, like 0;
    gen_f: _, _, Stem;
    ),
    // 3, `σαυτου`: 3 words. Like 1 (`ἑαυτου`), except in 3 cells.
    pattern!("σαυτου", 3, like 1;
    gen_n: Stem, _, _;
    dat_n: Stem, _, _;
    acc_n: Stem, _, _;
    ),
];

/// Every accent class: a pattern and the stem's accented syllable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccentClass {
    /// Pattern `ὁδε`, the stem accented on its next-to-last: 22 words.
    Ὁδε,
    /// Pattern `ὁδε`, the stem accented on its syllable 3 from the end: 9 words.
    Ὁποτερος,
    /// Pattern `ἑαυτου`, never on the stem: 9 words.
    Ἑαυτου,
    /// Pattern `ὁδε`, the stem accented on the lemma's last syllable: 6 words.
    Μηδεις,
    /// Pattern `ὁδε`, never on the stem: 5 words.
    Σφεις,
    /// Pattern `αὐτος`, the stem accented on the lemma's last syllable: 4 words.
    Αὐτος,
    /// Pattern `σαυτου`, never on the stem: 3 words.
    Σαυτου,
    /// Pattern `ἑαυτου`, the stem accented on the lemma's last syllable: 1 words.
    Πᾱς,
}

impl AccentClass {
    /// Every class, in order.
    pub const ALL: [AccentClass; 8] = [
        AccentClass::Ὁδε,
        AccentClass::Ὁποτερος,
        AccentClass::Ἑαυτου,
        AccentClass::Μηδεις,
        AccentClass::Σφεις,
        AccentClass::Αὐτος,
        AccentClass::Σαυτου,
        AccentClass::Πᾱς,
    ];
}

impl flexion::Label for AccentClass {
    fn index(self) -> usize {
        self as usize
    }
    fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

/// The classes' patterns and stem syllables.
pub static CLASSES: [StressClass<'static>; 8] = [
    StressClass {
        name: Cow::Borrowed("ὁδε"),
        pattern: 0, // ὁδε
        vowel: Some(1),
        words: 22,
    },
    StressClass {
        name: Cow::Borrowed("ὁποτερος"),
        pattern: 0, // ὁδε
        vowel: Some(2),
        words: 9,
    },
    StressClass {
        name: Cow::Borrowed("ἑαυτου"),
        pattern: 1, // ἑαυτου
        vowel: None,
        words: 9,
    },
    StressClass {
        name: Cow::Borrowed("μηδεις"),
        pattern: 0, // ὁδε
        vowel: Some(0),
        words: 6,
    },
    StressClass {
        name: Cow::Borrowed("σφεις"),
        pattern: 0, // ὁδε
        vowel: None,
        words: 5,
    },
    StressClass {
        name: Cow::Borrowed("αὐτος"),
        pattern: 2, // αὐτος
        vowel: Some(0),
        words: 4,
    },
    StressClass {
        name: Cow::Borrowed("σαυτου"),
        pattern: 3, // σαυτου
        vowel: None,
        words: 3,
    },
    StressClass {
        name: Cow::Borrowed("πᾱς"),
        pattern: 1, // ἑαυτου
        vowel: Some(0),
        words: 1,
    },
];

use AccentClass::*;

/// Which class a word is of: 5 rules and 40 listed words.
pub const CLASS: Choice<'static, AccentClass> = flexion::choice! {
    rules {
        "" => [Ὁδε 22, Ὁποτερος 9, Ἑαυτου 9, Μηδεις 6, Σφεις 5, Αὐτος 4, Σαυτου 3, Πᾱς 1],
        "ισ" => [Σφεις 3, Μηδεις 2, Ὁδε 1],
        "οσ" => [Ὁδε 14, Ὁποτερος 9, Αὐτος 4, Μηδεις 1],
        "ροσ" => [Ὁποτερος 6],
        "υ" => [Ἑαυτου 7, Σαυτου 3, Μηδεις 1],
    }
    listed {
        Ὁδε => [
            "αλληλων", "απασ", "εκεινοσ", "οδε", "οσαπλασιων", "οσπερ", "οστισ", "ουτοσ", "ποιοσ",
            "τοιουτοσ", "τοσουτοσ",
        ],
        Ὁποτερος => [
            "αυτοτατοσ", "εκαστοσ", "οσαπλασιοσ",
        ],
        Ἑαυτου => [
            "αυτου", "εαυτου", "εμαυτου", "εμεωυτου", "εμωυτου", "εωυτου", "ο",
        ],
        Μηδεις => [
            "εγω", "ι", "μηδεισ", "οσ", "ουδεισ", "συ",
        ],
        Σφεις => [
            "ημεισ", "νω", "σφεισ", "σφω", "υμεισ",
        ],
        Αὐτος => [
            "αυτοσ", "εοσ", "ποιοσ", "ταυτοσ",
        ],
        Σαυτου => [
            "σαυτου", "σεαυτου", "σεωυτου",
        ],
        Πᾱς => [
            "πασ",
        ],
    }
};

/// Per declension, the cells whose ending takes the circumflex when accented on
/// its last syllable (`θεοῦ`).
pub static CIRCUMFLEX: [Cow<'static, [u16]>; 19] = [
    Cow::Borrowed(&[
        GEN_M_SG, GEN_M_DU, GEN_M_PL, GEN_F_SG, GEN_F_DU, GEN_F_PL, GEN_N_SG, GEN_N_DU, GEN_N_PL,
        DAT_M_SG, DAT_M_DU, DAT_M_PL, DAT_F_SG, DAT_F_DU, DAT_F_PL, DAT_N_SG, DAT_N_DU, DAT_N_PL,
    ]), // Οἱος
    Cow::Borrowed(&[
        GEN_M_SG, GEN_M_DU, GEN_M_PL, GEN_F_SG, GEN_F_DU, GEN_F_PL, GEN_N_SG, GEN_N_DU, GEN_N_PL,
        DAT_M_SG, DAT_M_DU, DAT_M_PL, DAT_F_SG, DAT_F_DU, DAT_F_PL, DAT_N_SG, DAT_N_DU, DAT_N_PL,
    ]), // Ὁσος
    Cow::Borrowed(&[GEN_M_SG, GEN_F_SG, GEN_N_SG, DAT_M_SG, DAT_F_SG, DAT_N_SG]), // Ἐμαυτου
    Cow::Borrowed(&[
        GEN_M_SG, GEN_M_DU, GEN_M_PL, GEN_F_SG, GEN_F_DU, GEN_F_PL, GEN_N_SG, GEN_N_DU, GEN_N_PL,
        DAT_M_SG, DAT_M_DU, DAT_M_PL, DAT_F_SG, DAT_F_DU, DAT_F_PL, DAT_N_SG, DAT_N_DU, DAT_N_PL,
    ]), // Αὐτος
    Cow::Borrowed(&[
        NOM_M_PL, NOM_F_PL, NOM_N_PL, GEN_M_PL, GEN_F_PL, GEN_N_PL, DAT_M_PL, DAT_F_PL, DAT_N_PL,
        ACC_M_PL, ACC_F_PL, ACC_N_PL, VOC_M_PL, VOC_F_PL, VOC_N_PL,
    ]), // Σφεις
    Cow::Borrowed(&[GEN_M_DU, GEN_F_DU, GEN_N_DU, DAT_M_DU, DAT_F_DU, DAT_N_DU]), // Σφω
    Cow::Borrowed(&[
        GEN_M_SG, GEN_M_DU, GEN_M_PL, GEN_F_SG, GEN_F_DU, GEN_F_PL, GEN_N_SG, GEN_N_DU, GEN_N_PL,
        DAT_M_SG, DAT_M_DU, DAT_M_PL, DAT_F_SG, DAT_F_DU, DAT_F_PL, DAT_N_SG, DAT_N_DU, DAT_N_PL,
    ]), // Αὑτου
    Cow::Borrowed(&[NOM_M_SG, NOM_N_SG, GEN_F_PL, ACC_N_SG, VOC_M_SG, VOC_N_SG]), // Ἁπᾱς
    Cow::Borrowed(&[]),                                                           // Ὁδε
    Cow::Borrowed(&[]),                                                           // Ὁστῐς
    Cow::Borrowed(&[
        GEN_M_SG, GEN_M_DU, GEN_M_PL, GEN_F_SG, GEN_F_DU, GEN_F_PL, GEN_N_SG, GEN_N_DU, GEN_N_PL,
        DAT_M_SG, DAT_M_DU, DAT_M_PL, DAT_F_SG, DAT_F_DU, DAT_F_PL, DAT_N_SG, DAT_N_DU, DAT_N_PL,
    ]), // Ὁ
    Cow::Borrowed(&[GEN_M_SG, GEN_F_SG, GEN_N_SG, VOC_M_SG, VOC_F_SG, VOC_N_SG]), // Σῠ
    Cow::Borrowed(&[]),                                                           // Τῐς
    Cow::Borrowed(&[GEN_M_SG, GEN_F_SG, GEN_N_SG]),                               // Ἱ
    Cow::Borrowed(&[
        NOM_M_PL, NOM_F_PL, NOM_N_PL, GEN_M_SG, GEN_M_PL, GEN_F_SG, GEN_F_PL, GEN_N_SG, GEN_N_PL,
        DAT_M_SG, DAT_F_SG, DAT_N_SG, ACC_M_PL, ACC_F_PL, ACC_N_PL, VOC_M_PL, VOC_F_PL, VOC_N_PL,
    ]), // Οὑ
    Cow::Borrowed(&[
        GEN_M_SG, GEN_M_DU, GEN_M_PL, GEN_F_SG, GEN_F_DU, GEN_F_PL, GEN_N_SG, GEN_N_DU, GEN_N_PL,
        DAT_M_SG, DAT_M_DU, DAT_M_PL, DAT_F_SG, DAT_F_DU, DAT_F_PL, DAT_N_SG, DAT_N_DU, DAT_N_PL,
    ]), // Ἑαυτου
    Cow::Borrowed(&[]),                                                           // Ἀλληλων
    Cow::Borrowed(&[]),                                                           // Ἐνῐοι
    Cow::Borrowed(&[]),                                                           // Ὁσᾰπλᾰσῐων
];

/// The cells whose final `-αι`, `-οι` counts as long.
pub static LONG_FINALS: [u16; 0] = [];
