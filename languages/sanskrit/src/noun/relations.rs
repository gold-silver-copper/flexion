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
    // ACC_SG, from NOM_SG.
    relation!(ACC_SG, [NOM_SG], [], none, false, None),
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
    // DAT_SG, from ABL_SG.
    relation!(DAT_SG, [ABL_SG], [("~ळ्हुः", "~ढ्रे"), ("~त्", "~य"), ("~ाः", "~ै"), ("~ुः", "~्रे"), ("~ेः", "~ये"), ("~ोः", "~वे"), ("~ः", "~े")], rules {
        "" => [1 3209, 2 770, 6 466, 4 397, 5 147, 3 70, 0 2],
        "ः" => [2 770, 6 466, 4 397, 5 147, 3 70, 0 2],
        "चः" => [6 9],
        "जः" => [6 17],
        "ञः" => [6 4],
        "णः" => [6 61],
        "तः" => [6 31],
        "दः" => [6 16],
        "धः" => [6 8],
        "नः" => [6 118],
        "पः" => [6 5],
        "भः" => [6 4],
        "यः" => [6 9],
        "रः" => [6 7],
        "वः" => [6 13],
        "शः" => [6 4],
        "षः" => [6 28],
        "सः" => [6 116],
        "हः" => [6 11],
        "ाः" => [2 770],
        "ुः" => [3 70, 0 2],
        "तुः" => [3 55],
        "हुः" => [0 2],
        "ेः" => [4 397],
        "ोः" => [5 147],
        "्" => [1 3209],
    } listed {}, true, None),
    // DAT_DU, from INS_DU.
    relation!(DAT_DU, [INS_DU], [], none, true, None),
    // DAT_PL, from INS_PL.
    relation!(DAT_PL, [INS_PL], [("~िः", "~्यः"), ("~ैः", "~ेभ्यः")], rules {
        "" => [1 3210, 0 1858],
        "िः" => [0 1858],
        "ैः" => [1 3210],
    } listed {}, true, None),
    // ABL_SG, from NOM_SG.
    relation!(ABL_SG, [NOM_SG], [], none, false, None),
    // ABL_DU, from INS_DU.
    relation!(ABL_DU, [INS_DU], [], none, true, None),
    // ABL_PL, from DAT_PL.
    relation!(ABL_PL, [DAT_PL], [], none, true, None),
    // GEN_SG, from ABL_SG.
    relation!(GEN_SG, [ABL_SG], [("~ात्", "~स्य"), ("~", "~")], rules {
        "" => [0 3209, 1 1855],
        "ः" => [1 1855],
        "्" => [0 3209],
    } listed {}, true, None),
    // GEN_DU, from NOM_SG.
    relation!(GEN_DU, [NOM_SG], [], none, false, None),
    // GEN_PL, from LOC_SG.
    relation!(GEN_PL, [LOC_SG], [], none, false, None),
    // LOC_SG, from ABL_SG.
    relation!(LOC_SG, [ABL_SG], [("~ात्", "~े"), ("~ुः", "~रि"), ("~ेः", "~ौ"), ("~ोः", "~वि"), ("~ोः", "~ौ"), ("~ः", "~म्"), ("~ः", "~ि")], rules {
        "" => [0 3209, 5 770, 6 465, 2 396, 4 144, 1 72, 3 3],
        "ः" => [5 770, 6 465, 2 396, 4 144, 1 72, 3 3],
        "चः" => [6 9],
        "जः" => [6 17],
        "ञः" => [6 4],
        "णः" => [6 61],
        "तः" => [6 31],
        "दः" => [6 16],
        "धः" => [6 8],
        "नः" => [6 117],
        "पः" => [6 5],
        "भः" => [6 4],
        "यः" => [6 9],
        "रः" => [6 6],
        "वः" => [6 14],
        "शः" => [6 4],
        "षः" => [6 28],
        "सः" => [6 116],
        "हः" => [6 11],
        "ाः" => [5 770],
        "ुः" => [1 72],
        "ेः" => [2 396],
        "ोः" => [4 144, 3 3],
        "गोः" => [4 6, 3 3],
        "्" => [0 3209],
    } listed {
        6 => [
            "दमः",
        ],
    }, true, None),
    // LOC_DU, from GEN_DU.
    relation!(LOC_DU, [GEN_DU], [], none, true, None),
    // LOC_PL, from NOM_SG.
    relation!(LOC_PL, [NOM_SG], [], none, false, None),
    // VOC_SG, from NOM_SG.
    relation!(VOC_SG, [NOM_SG], [("~ान्", "~न्"), ("~म्", "~"), ("~ाः", "~ः"), ("~िः", "~े"), ("~ीः", "~ि"), ("~ुः", "~ो"), ("~ूः", "~ु"), ("~ः", "~"), ("~ा", "~ः"), ("~ा", "~न्"), ("~ा", "~े"), ("~ी", "~ि"), ("~ी", "~िन्"), ("~", "~"), ("~", "~न्")], rules {
        "" => [7 2103, 1 1105, 10 513, 3 396, 13 296, 11 236, 5 144, 8 72, 9 60, 12 49, 14 48, 6 19, 0 10, 2 7, 4 3],
        "ः" => [7 2103, 3 396, 13 164, 5 144, 6 19, 2 7, 4 3],
        "कः" => [7 240, 13 2],
        "खः" => [7 12],
        "गः" => [7 75, 13 3],
        "चः" => [7 17, 13 3],
        "जः" => [7 37, 13 9],
        "ञः" => [7 10],
        "टः" => [7 66],
        "ठः" => [7 20],
        "डः" => [7 40],
        "णः" => [7 83, 13 1],
        "तः" => [7 103, 13 3],
        "थः" => [7 41, 13 2],
        "दः" => [7 72, 13 8],
        "धः" => [7 38, 13 3],
        "नः" => [7 79, 13 10],
        "मनः" => [13 3, 7 1],
        "पः" => [7 70, 13 7],
        "बः" => [7 10],
        "भः" => [7 33, 13 3],
        "मः" => [7 84, 13 2],
        "यः" => [7 134, 13 8],
        "रः" => [7 356, 13 11],
        "ारः" => [7 133],
        "लः" => [7 129],
        "वः" => [7 75, 13 9],
        "शः" => [7 64, 13 2],
        "षः" => [7 71, 13 6],
        "सः" => [7 64, 13 2],
        "हः" => [7 49, 13 10],
        "ाः" => [13 11, 2 7],
        "िः" => [3 396, 13 10],
        "ीः" => [13 10, 4 3],
        "ुः" => [5 144, 13 9],
        "ूः" => [6 19, 13 9],
        "ौः" => [13 9],
        "म" => [14 41],
        "व" => [14 4],
        "ा" => [10 513, 8 72, 9 60],
        "का" => [10 93],
        "ाजा" => [9 3],
        "टा" => [8 5, 10 3],
        "णा" => [10 15],
        "ता" => [10 61, 8 55],
        "यता" => [10 7],
        "रता" => [10 7],
        "ाता" => [8 14],
        "ोता" => [8 6],
        "्ता" => [8 21, 10 7],
        "ना" => [10 25, 8 1],
        "मा" => [9 39, 10 12],
        "या" => [10 54],
        "रा" => [10 42],
        "ला" => [10 31],
        "वा" => [10 15, 9 10, 8 1],
        "षा" => [10 39, 9 3],
        "वसा" => [8 3, 10 1],
        "हा" => [9 3, 8 2, 10 1],
        "ि" => [13 7],
        "ी" => [11 236, 12 49],
        "िनी" => [11 17],
        "ामी" => [12 4],
        "ु" => [13 19],
        "्" => [1 1105, 13 105, 0 10],
        "क्" => [13 28],
        "ट्" => [13 18],
        "त्" => [13 44],
        "न्" => [0 10, 13 7],
        "ान्" => [0 10, 13 1],
        "प्" => [13 7],
        "म्" => [1 1105],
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
