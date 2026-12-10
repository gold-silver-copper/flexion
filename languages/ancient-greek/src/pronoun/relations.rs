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
    // NOM_M_DU, from GEN_M_SG.
    relation!(NOM_M_DU, [GEN_M_SG], [("~ος", "~ε"), ("~ου", "~ω"), ("οὑ~", "ὡ~")], rules {
        "" => [1 26, 0 4, 2 2],
        "ς" => [0 4],
        "υ" => [1 26],
    } listed {
        2 => [
            "οὑ",
        ],
    }, false, None),
    // NOM_M_PL, from ACC_M_PL.
    relation!(NOM_M_PL, [ACC_M_PL], [("~υς", "~ι"), ("~ὑς", "~ἱ"), ("~ᾰς", "~ες"), ("~ᾱς", "~εις")], rules {
        "" => [0 25, 2 5, 3 4, 1 1],
        "υς" => [0 25],
        "ᾰς" => [2 5],
        "ᾱς" => [3 4],
    } listed {}, true, None),
    // NOM_F_SG, from ACC_F_SG.
    relation!(NOM_F_SG, [ACC_F_SG], [("~ονᾰ", "~ων"), ("την~", "ἡ~"), ("~με", "~γω"), ("~νᾰ", "~ς"), ("~ν", "~")], rules {
        "" => [4 28, 1 2, 0 1, 2 1, 3 1],
    } listed {}, true, None),
    // NOM_F_DU, from GEN_F_SG.
    relation!(NOM_F_DU, [GEN_F_SG], [("~αυτΗς", "~ουτω"), ("~Ης", "~ᾱ"), ("~ης", "~ω"), ("~ος", "~ε"), ("~ου", "~ω"), ("~ς", "~")], rules {
        "" => [5 12, 1 10, 0 2, 2 2, 3 2, 4 1],
        "ης" => [1 10, 0 2, 2 2],
        "ος" => [3 2],
        "ᾱς" => [5 12],
    } listed {
        0 => [
            "τοιαυτης", "τοσαυτης",
        ],
    }, true, None),
    // NOM_F_PL, from DAT_F_PL.
    relation!(NOM_F_PL, [DAT_F_PL], [("~ῐσῐ", "~εις"), ("~σῐ", "~νες"), ("~ῑν", "~εις"), ("~ς", "~")], rules {
        "" => [3 29, 0 2, 1 2, 2 2],
        "ν" => [2 2],
        "ς" => [3 29],
        "ῐ" => [0 2, 1 2],
    } listed {}, true, None),
    // NOM_N_SG, from ACC_N_SG.
    relation!(NOM_N_SG, [ACC_N_SG], [("~", "~")], rules {
        "" => [0 35],
    } listed {}, true, None),
    // NOM_N_DU, from NOM_M_DU.
    relation!(NOM_N_DU, [NOM_M_DU], [], none, true, None),
    // NOM_N_PL, from ACC_N_PL.
    relation!(NOM_N_PL, [ACC_N_PL], [("~ᾱς", "~εις"), ("~", "~")], rules {
        "" => [1 36, 0 4],
        "ς" => [0 4],
        "ᾰ" => [1 33],
    } listed {}, true, None),
    // GEN_M_SG, from ACC_M_SG.
    relation!(GEN_M_SG, [ACC_M_SG], [("ὁν~", "οὑ~"), ("~ε", "~ου"), ("~ν", "~υ"), ("~ᾰ", "~ος")], rules {
        "" => [2 35, 3 6, 0 2, 1 2],
        "ε" => [1 2],
        "ν" => [2 35, 0 1],
        "ᾰ" => [3 6],
    } listed {}, true, None),
    // GEN_M_DU, from GEN_M_SG.
    relation!(GEN_M_DU, [GEN_M_SG], [("~υδε", "~ινδε"), ("~ς", "~ιν"), ("~υ", "~ιν"), ("~ὑ", "~ἱν")], rules {
        "" => [2 29, 1 4, 0 1, 3 1],
        "ς" => [1 4],
        "υ" => [2 29],
    } listed {}, true, None),
    // GEN_M_PL, from ACC_M_SG.
    relation!(GEN_M_PL, [ACC_M_SG], [("~ον", "~ων"), ("~ᾰ", "~ων"), ("ὁ~", "ὡ~")], rules {
        "" => [0 29, 1 5, 2 2],
        "ν" => [0 29, 2 1],
        "ᾰ" => [1 5],
    } listed {}, true, None),
    // GEN_F_SG, from DAT_F_SG.
    relation!(GEN_F_SG, [DAT_F_SG], [("~ι", "~υ"), ("~ἱ", "~ὑ"), ("~ᾳ", "~Ης"), ("~ῃ", "~ης"), ("~ῐ", "~ος"), ("~ῳ", "~ου")], rules {
        "" => [3 25, 2 13, 0 2, 4 2, 1 1, 5 1],
        "ι" => [0 2],
        "ᾳ" => [2 13],
        "ῃ" => [3 25],
        "ῐ" => [4 2],
    } listed {}, true, None),
    // GEN_F_DU, from GEN_F_SG.
    relation!(GEN_F_DU, [GEN_F_SG], [("~αυτΗς", "~ουτοιν"), ("~Ης", "~αιν"), ("~ης", "~οιν"), ("~ς", "~ιν"), ("~υ", "~ιν")], rules {
        "" => [1 25, 0 2, 2 2, 3 2, 4 1],
        "ος" => [3 2],
        "ᾱς" => [1 12],
    } listed {
        0 => [
            "τοιαυτης", "τοσαυτης",
        ],
    }, true, None),
    // GEN_F_PL, from GEN_M_PL.
    relation!(GEN_F_PL, [GEN_M_PL], [("~ᾰντων", "~ᾱσων"), ("~", "~")], rules {
        "" => [1 39, 0 2],
    } listed {}, true, None),
    // GEN_N_SG, from GEN_M_SG.
    relation!(GEN_N_SG, [GEN_M_SG], [], none, true, None),
    // GEN_N_DU, from GEN_M_DU.
    relation!(GEN_N_DU, [GEN_M_DU], [], none, true, None),
    // GEN_N_PL, from GEN_M_PL.
    relation!(GEN_N_PL, [GEN_M_PL], [], none, true, None),
    // DAT_M_SG, from ACC_M_SG.
    relation!(DAT_M_SG, [ACC_M_SG], [("~ον", "~ῳ"), ("ὁν~", "ᾡ~"), ("~ε", "~οι"), ("~ᾰ", "~ῐ")], rules {
        "" => [0 35, 3 5, 1 2, 2 2],
        "ε" => [2 2],
        "ν" => [0 35, 1 1],
        "ᾰ" => [3 5],
    } listed {}, true, None),
    // DAT_M_DU, from GEN_M_DU.
    relation!(DAT_M_DU, [GEN_M_DU], [], none, true, None),
    // DAT_M_PL, from ACC_M_SG.
    relation!(DAT_M_PL, [ACC_M_SG], [("~ᾰντᾰ", "~ᾱσῐ"), ("~νδε", "~ισδε"), ("~νᾰ", "~σῐ"), ("~ν", "~ις")], rules {
        "" => [3 29, 0 2, 2 2, 1 1],
        "ν" => [3 29],
        "ᾰ" => [0 2, 2 2],
    } listed {}, true, None),
    // DAT_F_SG, from DAT_M_SG.
    relation!(DAT_F_SG, [DAT_M_SG], [("~ουτῳ", "~αυτῃ"), ("~ᾰντῐ", "~ᾱσῃ"), ("~ῳ", "~ᾳ"), ("~ῳ", "~ῃ"), ("ᾡ~", "ᾑ~"), ("~", "~")], rules {
        "" => [3 20, 2 11, 5 7, 4 3, 0 2, 1 2],
        "τῐ" => [1 2],
        "ῳ" => [3 20, 2 11, 0 2, 5 1],
        "ιῳ" => [2 4],
        "ρῳ" => [2 6],
        "τῳ" => [3 15, 0 2],
    } listed {}, true, None),
    // DAT_F_DU, from GEN_F_DU.
    relation!(DAT_F_DU, [GEN_F_DU], [], none, true, None),
    // DAT_F_PL, from GEN_F_SG.
    relation!(DAT_F_PL, [GEN_F_SG], [("~νος", "~σῐ"), ("~Ης", "~αις"), ("~υ", "~ις"), ("ἡ~", "αἱ~")], rules {
        "" => [1 29, 0 2, 3 2, 2 1],
        "ης" => [1 17],
        "ος" => [0 2],
    } listed {}, true, None),
    // DAT_N_SG, from DAT_M_SG.
    relation!(DAT_N_SG, [DAT_M_SG], [], none, true, None),
    // DAT_N_DU, from GEN_M_DU.
    relation!(DAT_N_DU, [GEN_M_DU], [], none, true, None),
    // DAT_N_PL, from DAT_M_PL.
    relation!(DAT_N_PL, [DAT_M_PL], [], none, true, None),
    // ACC_M_SG, from NOM_M_SG.
    relation!(ACC_M_SG, [NOM_M_SG], [("~γω", "~με"), ("~ις", "~νᾰ"), ("~ᾱς", "~ᾰντᾰ"), ("~ς", "~ν"), ("~ῠ", "~ε"), ("ὁ~", "τον~")], rules {
        "" => [3 25, 1 2, 2 2, 5 2, 0 1, 4 1],
        "ις" => [1 2],
        "ος" => [3 24],
        "ᾱς" => [2 2],
    } listed {
        1 => [
            "μηδεις", "οὐδεις",
        ],
    }, false, None),
    // ACC_M_DU, from NOM_M_DU.
    relation!(ACC_M_DU, [NOM_M_DU], [], none, true, None),
    // ACC_M_PL, from ACC_M_SG.
    relation!(ACC_M_PL, [ACC_M_SG], [("~ν", "~υς"), ("~", "~ς")], rules {
        "" => [0 29, 1 5],
        "ν" => [0 29],
        "ᾰ" => [1 5],
    } listed {}, true, None),
    // ACC_F_SG, from GEN_F_SG.
    relation!(ACC_F_SG, [GEN_F_SG], [("~σδε", "~νδε"), ("~Ης", "~ᾰν"), ("~ος", "~ᾰ"), ("~ου", "~ε"), ("~ς", "~ν")], rules {
        "" => [4 35, 1 4, 2 2, 3 2, 0 1],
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
    // ACC_F_PL, from GEN_F_SG.
    relation!(ACC_F_PL, [GEN_F_SG], [("~ης", "~ᾱς"), ("~ος", "~ᾰς"), ("ἡ~", "ἁ~"), ("~", "~")], rules {
        "" => [0 19, 3 11, 1 2, 2 2],
        "ης" => [0 19],
        "ος" => [1 2],
        "ᾱς" => [3 11],
    } listed {}, true, None),
    // ACC_N_SG, from ACC_M_SG.
    relation!(ACC_N_SG, [ACC_M_SG], [("~ν", "~"), ("~ᾰ", "~"), ("~", "~")], rules {
        "" => [2 25, 0 11, 1 3],
        "ν" => [2 22, 0 11],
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
        "" => [1 27, 2 5, 3 4, 0 2],
        "υς" => [1 27, 0 2],
        "ᾰς" => [2 5],
        "ᾱς" => [3 4],
    } listed {}, true, None),
    // VOC_M_SG, from NOM_M_SG.
    relation!(VOC_M_SG, [NOM_M_SG], [("~ος", "~ε"), ("~", "~")], rules {
        "" => [0 19, 1 4],
    } listed {}, true, None),
    // VOC_M_DU, from NOM_M_DU.
    relation!(VOC_M_DU, [NOM_M_DU], [], none, true, None),
    // VOC_M_PL, from NOM_M_PL.
    relation!(VOC_M_PL, [NOM_M_PL], [], none, true, None),
    // VOC_F_SG, from NOM_F_SG.
    relation!(VOC_F_SG, [NOM_F_SG], [("~", "~")], rules {
        "" => [0 22],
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
