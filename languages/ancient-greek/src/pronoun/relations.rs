//! Where a cell's form comes from: another cell's form of the word, changed.
//! A declension that writes `derived` in a cell takes the form this way, and so
//! does a word whose form of the other cell is listed but not this one's.
//! Each relation lists its changes, as patterns around the letters they keep
//! (`("~ī", "~istī")`, numbered in order; one writing `‹` meets the
//! form's front through the sound laws, the augment's `("~ि", "अ‹~्")`), and
//! the rules on that form's ending choosing one.

use super::cell::*;
use flexion::{Relation, relation};

// Each relation: its cell, the cells it comes from (by the word's feature,
// in order, if several), its changes, then the rules choosing one and the
// words they get wrong (`none`: the form itself), whether it tells listed
// words' forms, and the pair of cells it is by analogy with.
pub(super) static RELATIONS: [Relation<'static>; 44] = [
    // NOM_M_DU, from ACC_M_PL.
    relation!(NOM_M_DU, [ACC_M_PL], [("~ους", "~ω"), ("~ᾰς", "~ε")], rules {
        "" => [0 27, 1 4],
        "υς" => [0 27],
        "ᾰς" => [1 4],
    } listed {}, false, None),
    // NOM_M_PL, from NOM_M_SG.
    relation!(NOM_M_PL, [NOM_M_SG], [("~ᾱς", "~ᾰντες"), ("~ς", "~ι"), ("ὁ~", "οἱ~")], rules {
        "" => [1 26, 0 2, 2 2],
        "ος" => [1 26],
        "ᾱς" => [0 2],
    } listed {}, true, None),
    // NOM_F_SG, from ACC_F_SG.
    relation!(NOM_F_SG, [ACC_F_SG], [("~ονᾰ", "~ων"), ("την~", "ἡ~"), ("~με", "~γω"), ("~νᾰ", "~ς"), ("~ν", "~")], rules {
        "" => [4 29, 1 2, 0 1, 2 1, 3 1],
    } listed {}, true, None),
    // NOM_F_DU, from GEN_F_SG.
    relation!(NOM_F_DU, [GEN_F_SG], [("~αυτΗς", "~ουτω"), ("~Ης", "~ᾱ"), ("~ης", "~ω"), ("~ος", "~ε"), ("~ου", "~ω"), ("~ς", "~")], rules {
        "" => [5 12, 1 11, 0 2, 2 2, 3 2, 4 1],
        "ης" => [1 11, 0 2, 2 2],
        "ος" => [3 2],
        "ᾱς" => [5 12],
    } listed {
        0 => [
            "τοιαυτης", "τοσαυτης",
        ],
    }, true, None),
    // NOM_F_PL, from GEN_F_SG.
    relation!(NOM_F_PL, [GEN_F_SG], [("~Ης", "~αι"), ("~ος", "~ες"), ("~υ", "~ι")], rules {
        "" => [0 26, 1 2, 2 1],
        "ος" => [1 2],
    } listed {}, true, None),
    // NOM_N_SG, from ACC_N_SG.
    relation!(NOM_N_SG, [ACC_N_SG], [("~", "~")], rules {
        "" => [0 36],
    } listed {}, true, None),
    // NOM_N_DU, from NOM_M_DU.
    relation!(NOM_N_DU, [NOM_M_DU], [], none, true, None),
    // NOM_N_PL, from ACC_N_PL.
    relation!(NOM_N_PL, [ACC_N_PL], [("~ᾱς", "~εις"), ("~", "~")], rules {
        "" => [1 37, 0 4],
        "ς" => [0 4],
        "ᾰ" => [1 34],
    } listed {}, true, None),
    // GEN_M_SG, from ACC_M_PL.
    relation!(GEN_M_SG, [ACC_M_PL], [("~σδε", "~δε"), ("~ᾰς", "~ος"), ("~ς", "~")], rules {
        "" => [2 31, 1 5, 0 1],
        "υς" => [2 30],
        "ᾰς" => [1 5],
    } listed {}, true, None),
    // GEN_M_DU, from GEN_M_PL.
    relation!(GEN_M_DU, [GEN_M_PL], [("~ων", "~οιν"), ("ὡ~", "οἱ~")], rules {
        "" => [0 35, 1 2],
    } listed {}, true, None),
    // GEN_M_PL, from NOM_M_PL.
    relation!(GEN_M_PL, [NOM_M_PL], [("~εις", "~ων"), ("~ες", "~ων"), ("~οι", "~ων"), ("οἱ~", "των~"), ("οἱ~", "ὡν~")], rules {
        "" => [2 26, 1 5, 0 4, 3 2, 4 2],
        "ι" => [2 26],
        "ς" => [1 5, 0 4],
        "ες" => [1 5],
        "ις" => [0 4],
    } listed {
        4 => [
            "οἱπερ",
        ],
    }, true, None),
    // GEN_F_SG, from DAT_F_SG.
    relation!(GEN_F_SG, [DAT_F_SG], [("~ι", "~υ"), ("~ἱ", "~ὑ"), ("~ᾳ", "~Ης"), ("~ῃ", "~ης"), ("~ῐ", "~ος"), ("~ῳ", "~ου")], rules {
        "" => [3 26, 2 13, 0 2, 4 2, 1 1, 5 1],
        "ι" => [0 2],
        "ᾳ" => [2 13],
        "ῃ" => [3 26],
        "ῐ" => [4 2],
    } listed {}, true, None),
    // GEN_F_DU, from GEN_F_SG.
    relation!(GEN_F_DU, [GEN_F_SG], [("~αυτΗς", "~ουτοιν"), ("~Ης", "~αιν"), ("~ης", "~οιν"), ("~ς", "~ιν"), ("~υ", "~ιν")], rules {
        "" => [1 26, 0 2, 2 2, 3 2, 4 1],
        "ος" => [3 2],
        "ᾱς" => [1 12],
    } listed {
        0 => [
            "τοιαυτης", "τοσαυτης",
        ],
    }, true, None),
    // GEN_F_PL, from GEN_M_PL.
    relation!(GEN_F_PL, [GEN_M_PL], [("~ᾰντων", "~ᾱσων"), ("~", "~")], rules {
        "" => [1 41, 0 2],
    } listed {}, true, None),
    // GEN_N_SG, from GEN_M_SG.
    relation!(GEN_N_SG, [GEN_M_SG], [], none, true, None),
    // GEN_N_DU, from GEN_M_DU.
    relation!(GEN_N_DU, [GEN_M_DU], [], none, true, None),
    // GEN_N_PL, from GEN_M_PL.
    relation!(GEN_N_PL, [GEN_M_PL], [], none, true, None),
    // DAT_M_SG, from GEN_M_SG.
    relation!(DAT_M_SG, [GEN_M_SG], [("~ος", "~ῐ"), ("~ου", "~ῳ"), ("οὑ~", "ᾡ~"), ("~υ", "~ι"), ("~ὑ", "~ἱ")], rules {
        "" => [1 36, 0 5, 2 2, 3 2, 4 1],
        "ς" => [0 5],
        "υ" => [1 36, 3 2],
    } listed {
        3 => [
            "ἐμου",
        ],
    }, true, None),
    // DAT_M_DU, from GEN_M_DU.
    relation!(DAT_M_DU, [GEN_M_DU], [], none, true, None),
    // DAT_M_PL, from ACC_M_PL.
    relation!(DAT_M_PL, [ACC_M_PL], [("~ᾰντᾰς", "~ᾱσῐ"), ("~νᾰς", "~σῐ"), ("~υς", "~ις"), ("~ὑς", "~ἱς"), ("~ᾱς", "~ῐσῐ"), ("~ᾱς", "~ῑν")], rules {
        "" => [2 32, 0 2, 1 2, 4 2, 5 2, 3 1],
        "υς" => [2 32],
        "ᾰς" => [0 2, 1 2],
        "ᾱς" => [4 2, 5 2],
    } listed {}, true, None),
    // DAT_F_SG, from DAT_M_SG.
    relation!(DAT_F_SG, [DAT_M_SG], [("~ουτῳ", "~αυτῃ"), ("~ᾰντῐ", "~ᾱσῃ"), ("~ῳ", "~ᾳ"), ("~ῳ", "~ῃ"), ("ᾡ~", "ᾑ~"), ("~", "~")], rules {
        "" => [3 21, 2 11, 5 7, 4 3, 0 2, 1 2],
        "τῐ" => [1 2],
        "ῳ" => [3 21, 2 11, 0 2, 5 1],
        "ιῳ" => [2 4],
        "ρῳ" => [2 6],
        "τῳ" => [3 15, 0 2],
    } listed {}, true, None),
    // DAT_F_DU, from GEN_F_DU.
    relation!(DAT_F_DU, [GEN_F_DU], [], none, true, None),
    // DAT_F_PL, from GEN_F_SG.
    relation!(DAT_F_PL, [GEN_F_SG], [("~νος", "~σῐ"), ("~Ης", "~αις"), ("~υ", "~ις"), ("ἡ~", "αἱ~")], rules {
        "" => [1 30, 0 2, 3 2, 2 1],
        "ης" => [1 18],
        "ος" => [0 2],
    } listed {}, true, None),
    // DAT_N_SG, from DAT_M_SG.
    relation!(DAT_N_SG, [DAT_M_SG], [], none, true, None),
    // DAT_N_DU, from GEN_M_DU.
    relation!(DAT_N_DU, [GEN_M_DU], [], none, true, None),
    // DAT_N_PL, from DAT_M_PL.
    relation!(DAT_N_PL, [DAT_M_PL], [], none, true, None),
    // ACC_M_SG, from GEN_M_SG.
    relation!(ACC_M_SG, [GEN_M_SG], [("~υδε", "~νδε"), ("~ος", "~ᾰ"), ("~ου", "~ε"), ("οὑ~", "ὁν~"), ("~υ", "~ν")], rules {
        "" => [4 36, 1 6, 2 2, 3 2, 0 1],
        "ς" => [1 6],
        "υ" => [4 36, 2 2],
    } listed {
        2 => [
            "ἐμου",
        ],
        3 => [
            "οὑ",
        ],
    }, true, None),
    // ACC_M_DU, from NOM_M_DU.
    relation!(ACC_M_DU, [NOM_M_DU], [], none, true, None),
    // ACC_M_PL, from NOM_M_PL.
    relation!(ACC_M_PL, [NOM_M_PL], [("~εις", "~ᾱς"), ("~ἱδε", "τ~υσδε"), ("~ες", "~ᾰς"), ("~ι", "~υς"), ("~ἱ", "~ὑς")], rules {
        "" => [3 26, 2 5, 0 4, 1 1, 4 1],
        "ι" => [3 26],
        "ς" => [2 5, 0 4],
        "ες" => [2 5],
        "ις" => [0 4],
    } listed {}, true, None),
    // ACC_F_SG, from GEN_F_SG.
    relation!(ACC_F_SG, [GEN_F_SG], [("~σδε", "~νδε"), ("~Ης", "~ᾰν"), ("~ος", "~ᾰ"), ("~ου", "~ε"), ("~ς", "~ν")], rules {
        "" => [4 36, 1 4, 2 2, 3 2, 0 1],
        "της" => [4 18],
        "ος" => [2 2],
        "υ" => [3 2],
    } listed {
        1 => [
            "μηδεμῐᾱς", "οὐδεμιᾱς",
        ],
    }, true, None),
    // ACC_F_DU, from NOM_F_DU.
    relation!(ACC_F_DU, [NOM_F_DU], [], none, true, None),
    // ACC_F_PL, from ACC_N_PL.
    relation!(ACC_F_PL, [ACC_N_PL], [("~ᾰντᾰ", "~ᾱσᾱς"), ("~ᾰ", "~ᾱς"), ("~", "~"), ("~", "~ς")], rules {
        "" => [1 31, 2 4, 3 3, 0 2],
        "ς" => [2 4],
        "ντᾰ" => [0 2],
    } listed {
        3 => [
            "ἁ",
        ],
    }, true, None),
    // ACC_N_SG, from ACC_M_SG.
    relation!(ACC_N_SG, [ACC_M_SG], [("~ν", "~"), ("~ᾰ", "~"), ("~", "~")], rules {
        "" => [2 26, 0 11, 1 3],
        "ν" => [2 23, 0 11],
        "ᾰ" => [1 3],
    } listed {
        0 => [
            "τουτον", "ὁν",
        ],
    }, true, None),
    // ACC_N_DU, from NOM_M_DU.
    relation!(ACC_N_DU, [NOM_M_DU], [], none, true, None),
    // ACC_N_PL, from ACC_M_PL.
    relation!(ACC_N_PL, [ACC_M_PL], [("~ουτους", "~αυτᾰ"), ("~ους", "~ᾰ"), ("~ς", "~"), ("~", "~")], rules {
        "" => [1 29, 2 5, 3 4, 0 2],
        "υς" => [1 29, 0 2],
        "ᾰς" => [2 5],
        "ᾱς" => [3 4],
    } listed {}, true, None),
    // VOC_M_SG, from NOM_M_SG.
    relation!(VOC_M_SG, [NOM_M_SG], [("~ος", "~ε"), ("~", "~")], rules {
        "" => [0 20, 1 4],
    } listed {}, true, None),
    // VOC_M_DU, from NOM_M_DU.
    relation!(VOC_M_DU, [NOM_M_DU], [], none, true, None),
    // VOC_M_PL, from NOM_M_PL.
    relation!(VOC_M_PL, [NOM_M_PL], [], none, true, None),
    // VOC_F_SG, from NOM_F_SG.
    relation!(VOC_F_SG, [NOM_F_SG], [("~", "~")], rules {
        "" => [0 23],
    } listed {}, true, None),
    // VOC_F_DU, from NOM_F_DU.
    relation!(VOC_F_DU, [NOM_F_DU], [], none, true, None),
    // VOC_F_PL, from NOM_F_PL.
    relation!(VOC_F_PL, [NOM_F_PL], [], none, true, None),
    // VOC_N_SG, from NOM_N_SG.
    relation!(VOC_N_SG, [NOM_N_SG], [], none, true, None),
    // VOC_N_DU, from NOM_M_DU.
    relation!(VOC_N_DU, [NOM_M_DU], [], none, true, None),
    // VOC_N_PL, from NOM_N_PL.
    relation!(VOC_N_PL, [NOM_N_PL], [], none, true, None),
];
