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
pub(super) static RELATIONS: [Relation<'static>; 23] = [
    // NOM_DU, from NOM_SG.
    relation!(NOM_DU, [NOM_SG], [], none, false, None),
    // NOM_PL, from NOM_SG.
    relation!(NOM_PL, [NOM_SG], [], none, false, None),
    // ACC_SG, from ABL_SG.
    relation!(ACC_SG, [ABL_SG], [], none, false, None),
    // ACC_DU, from NOM_DU.
    relation!(ACC_DU, [NOM_DU], [], none, true, None),
    // ACC_PL, from NOM_SG.
    relation!(ACC_PL, [NOM_SG], [], none, false, None),
    // INS_SG, from LOC_SG.
    relation!(INS_SG, [LOC_SG], [], none, false, None),
    // INS_DU, from NOM_SG.
    relation!(INS_DU, [NOM_SG], [], none, false, None),
    // INS_PL, from NOM_SG.
    relation!(INS_PL, [NOM_SG], [], none, false, None),
    // DAT_SG, from NOM_SG.
    relation!(DAT_SG, [NOM_SG], [], none, false, None),
    // DAT_DU, from INS_DU.
    relation!(DAT_DU, [INS_DU], [], none, true, None),
    // DAT_PL, from INS_PL.
    relation!(DAT_PL, [INS_PL], [("~िः", "~्यः"), ("~ैः", "~ेभ्यः")], rules {
        "" => [1 3177, 0 1835],
        "िः" => [0 1835],
        "ैः" => [1 3177],
    } listed {}, true, None),
    // ABL_SG, from DAT_SG.
    relation!(ABL_SG, [DAT_SG], [("~ढ्रे", "~ळ्हुः"), ("~्रे", "~ुः"), ("~ये", "~ेः"), ("~वे", "~ोः"), ("~य", "~त्"), ("~े", "~ः"), ("~ै", "~ाः")], rules {
        "" => [4 3177, 6 758, 5 463, 2 393, 3 144, 1 70, 0 2],
        "य" => [4 3177],
        "े" => [5 463, 2 393, 3 144, 1 70, 0 2],
        "चे" => [5 9],
        "जे" => [5 17],
        "णे" => [5 62],
        "ते" => [5 32],
        "दे" => [5 16],
        "धे" => [5 8],
        "ने" => [5 118],
        "पे" => [5 6],
        "ये" => [2 393, 5 9],
        "तये" => [2 183],
        "िये" => [5 8],
        "रे" => [1 70, 5 7, 0 2],
        "्रे" => [1 70, 0 2, 5 1],
        "वे" => [3 144, 5 10],
        "ावे" => [5 3],
        "ुवे" => [5 6],
        "षे" => [5 27],
        "से" => [5 113],
        "हे" => [5 11],
        "ै" => [6 758],
    } listed {
        0 => [
            "वोढ्रे", "साढ्रे",
        ],
        1 => [
            "वोढ्रे", "साढ्रे",
        ],
    }, true, None),
    // ABL_DU, from INS_DU.
    relation!(ABL_DU, [INS_DU], [], none, true, None),
    // ABL_PL, from DAT_PL.
    relation!(ABL_PL, [DAT_PL], [], none, true, None),
    // GEN_SG, from ABL_SG.
    relation!(GEN_SG, [ABL_SG], [("~ात्", "~स्य"), ("~", "~")], rules {
        "" => [0 3177, 1 1833],
        "ः" => [1 1833],
        "्" => [0 3177],
    } listed {}, true, None),
    // GEN_DU, from ABL_SG.
    relation!(GEN_DU, [ABL_SG], [], none, false, None),
    // GEN_PL, from VOC_SG.
    relation!(GEN_PL, [VOC_SG], [], none, false, None),
    // LOC_SG, from ABL_SG.
    relation!(LOC_SG, [ABL_SG], [("~ात्", "~े"), ("~ुः", "~रि"), ("~ेः", "~ौ"), ("~ोः", "~ौ"), ("~ः", "~म्"), ("~ः", "~ि")], rules {
        "" => [0 3177, 4 758, 5 461, 2 392, 3 143, 1 72],
        "ः" => [4 758, 5 461, 2 392, 3 143, 1 72],
        "चः" => [5 9],
        "जः" => [5 17],
        "ञः" => [5 4],
        "णः" => [5 61],
        "तः" => [5 32],
        "दः" => [5 16],
        "धः" => [5 8],
        "नः" => [5 117],
        "पः" => [5 6],
        "भः" => [5 4],
        "यः" => [5 9],
        "रः" => [5 6],
        "वः" => [5 11],
        "शः" => [5 4],
        "षः" => [5 27],
        "सः" => [5 113],
        "हः" => [5 11],
        "ाः" => [4 758],
        "ुः" => [1 72],
        "ेः" => [2 392],
        "ोः" => [3 143],
        "्" => [0 3177],
    } listed {
        5 => [
            "दमः", "पथः",
        ],
    }, true, None),
    // LOC_DU, from GEN_DU.
    relation!(LOC_DU, [GEN_DU], [], none, true, None),
    // LOC_PL, from NOM_SG.
    relation!(LOC_PL, [NOM_SG], [], none, false, None),
    // VOC_SG, from NOM_SG.
    relation!(VOC_SG, [NOM_SG], [("~ान्", "~न्"), ("~म्", "~"), ("~ाः", "~ः"), ("~िः", "~े"), ("~ीः", "~ि"), ("~ुः", "~ो"), ("~ूः", "~ु"), ("~ः", "~"), ("~ा", "~ः"), ("~ा", "~न्"), ("~ा", "~े"), ("~ी", "~ि"), ("~ी", "~िन्"), ("~", "~"), ("~", "~न्")], rules {
        "" => [7 2081, 1 1095, 10 507, 3 392, 13 291, 11 233, 5 143, 8 72, 9 59, 12 49, 14 49, 6 16, 0 10, 2 6, 4 3],
        "ः" => [7 2081, 3 392, 13 158, 5 143, 6 16, 2 6, 4 3],
        "कः" => [7 237, 13 2],
        "खः" => [7 12],
        "गः" => [7 73, 13 3],
        "चः" => [7 17, 13 3],
        "जः" => [7 37, 13 9],
        "ञः" => [7 10],
        "टः" => [7 65],
        "ठः" => [7 19],
        "डः" => [7 38],
        "णः" => [7 83, 13 1],
        "तः" => [7 102, 13 3],
        "थः" => [7 41, 13 2],
        "दः" => [7 73, 13 8],
        "धः" => [7 38, 13 3],
        "नः" => [7 78, 13 10],
        "मनः" => [13 3, 7 1],
        "पः" => [7 70, 13 6],
        "बः" => [7 10],
        "भः" => [7 33, 13 3],
        "मः" => [7 84, 13 2],
        "यः" => [7 134, 13 8],
        "रः" => [7 347, 13 11],
        "ारः" => [7 130],
        "लः" => [7 127],
        "वः" => [7 76, 13 9],
        "शः" => [7 64, 13 2],
        "षः" => [7 69, 13 6],
        "सः" => [7 64, 13 2],
        "हः" => [7 49, 13 10],
        "ाः" => [13 12, 2 6],
        "िः" => [3 392, 13 9],
        "ीः" => [13 10, 4 3],
        "ुः" => [5 143, 13 9],
        "ूः" => [6 16, 13 8],
        "ौः" => [13 5],
        "म" => [14 42],
        "व" => [14 4],
        "ा" => [10 507, 8 72, 9 59],
        "का" => [10 92],
        "ाजा" => [9 3],
        "टा" => [8 5, 10 3],
        "णा" => [10 15],
        "ता" => [10 57, 8 55],
        "यता" => [10 7],
        "ाता" => [8 14],
        "ोता" => [8 6],
        "्ता" => [8 21, 10 7],
        "ना" => [10 25, 8 1],
        "मा" => [9 38, 10 12],
        "या" => [10 54],
        "रा" => [10 42],
        "ला" => [10 31],
        "वा" => [10 14, 9 10, 8 1],
        "षा" => [10 39, 9 3],
        "वसा" => [8 3, 10 1],
        "ि" => [13 7],
        "ी" => [11 233, 12 49],
        "िनी" => [11 17],
        "ामी" => [12 4],
        "ु" => [13 19],
        "्" => [1 1095, 13 106, 0 10],
        "क्" => [13 28],
        "ट्" => [13 18],
        "त्" => [13 44],
        "न्" => [0 10, 13 7],
        "ान्" => [0 10, 13 1],
        "प्" => [13 8],
        "म्" => [1 1095],
    } listed {
        9 => [
            "अर्वा",
        ],
    }, true, None),
    // VOC_DU, from NOM_DU.
    relation!(VOC_DU, [NOM_DU], [], none, true, None),
    // VOC_PL, from NOM_PL.
    relation!(VOC_PL, [NOM_PL], [], none, true, None),
];
