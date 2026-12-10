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
    // INS_DU, from VOC_SG.
    relation!(INS_DU, [VOC_SG], [], none, false, None),
    // INS_PL, from VOC_SG.
    relation!(INS_PL, [VOC_SG], [], none, false, None),
    // DAT_SG, from NOM_SG.
    relation!(DAT_SG, [NOM_SG], [], none, false, None),
    // DAT_DU, from INS_DU.
    relation!(DAT_DU, [INS_DU], [], none, true, None),
    // DAT_PL, from INS_PL.
    relation!(DAT_PL, [INS_PL], [("~िः", "~्यः"), ("~ैः", "~ेभ्यः")], rules {
        "" => [1 3055, 0 1762],
        "िः" => [0 1762],
        "ैः" => [1 3055],
    } listed {}, true, None),
    // ABL_SG, from DAT_SG.
    relation!(ABL_SG, [DAT_SG], [("~ढ्रे", "~ळ्हुः"), ("~्रे", "~ुः"), ("~ये", "~ेः"), ("~वे", "~ोः"), ("~य", "~त्"), ("~े", "~ः"), ("~ै", "~ाः")], rules {
        "" => [4 3054, 6 725, 5 447, 2 375, 3 139, 1 68, 0 2],
        "य" => [4 3054],
        "े" => [5 447, 2 375, 3 139, 1 68, 0 2],
        "चे" => [5 9],
        "जे" => [5 16],
        "णे" => [5 58],
        "ते" => [5 29],
        "दे" => [5 16],
        "धे" => [5 8],
        "ने" => [5 113],
        "पे" => [5 5],
        "ये" => [2 375, 5 9],
        "तये" => [2 172],
        "िये" => [5 8],
        "रे" => [1 68, 5 6, 0 2],
        "त्रे" => [1 53],
        "वे" => [3 139, 5 12],
        "ावे" => [5 4],
        "ुवे" => [5 7],
        "षे" => [5 27],
        "से" => [5 111],
        "हे" => [5 11],
        "ै" => [6 725],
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
        "" => [0 3054, 1 1760],
        "ः" => [1 1760],
        "्" => [0 3054],
    } listed {}, true, None),
    // GEN_DU, from ABL_SG.
    relation!(GEN_DU, [ABL_SG], [], none, false, None),
    // GEN_PL, from VOC_SG.
    relation!(GEN_PL, [VOC_SG], [], none, false, None),
    // LOC_SG, from ABL_SG.
    relation!(LOC_SG, [ABL_SG], [("~ात्", "~े"), ("~ुः", "~रि"), ("~ेः", "~ौ"), ("~ोः", "~वि"), ("~ोः", "~ौ"), ("~ः", "~म्"), ("~ः", "~ि")], rules {
        "" => [0 3054, 5 725, 6 446, 2 374, 4 136, 1 70, 3 3],
        "ः" => [5 725, 6 446, 2 374, 4 136, 1 70, 3 3],
        "चः" => [6 9],
        "जः" => [6 16],
        "ञः" => [6 4],
        "णः" => [6 58],
        "तः" => [6 29],
        "दः" => [6 16],
        "धः" => [6 8],
        "नः" => [6 112],
        "पः" => [6 5],
        "भः" => [6 4],
        "यः" => [6 9],
        "रः" => [6 5],
        "वः" => [6 13],
        "शः" => [6 4],
        "षः" => [6 27],
        "सः" => [6 111],
        "हः" => [6 11],
        "ाः" => [5 725],
        "ुः" => [1 70],
        "ेः" => [2 374],
        "ोः" => [4 136, 3 3],
        "गोः" => [4 5, 3 3],
        "्" => [0 3054],
    } listed {
        6 => [
            "दमः",
        ],
    }, true, None),
    // LOC_DU, from GEN_DU.
    relation!(LOC_DU, [GEN_DU], [], none, true, None),
    // LOC_PL, from VOC_SG.
    relation!(LOC_PL, [VOC_SG], [], none, false, None),
    // VOC_SG, from NOM_SG.
    relation!(VOC_SG, [NOM_SG], [("~ान्", "~न्"), ("~म्", "~"), ("~ाः", "~ः"), ("~िः", "~े"), ("~ीः", "~ि"), ("~ुः", "~ो"), ("~ूः", "~ु"), ("~ः", "~"), ("~ा", "~ः"), ("~ा", "~न्"), ("~ा", "~े"), ("~ी", "~ि"), ("~ी", "~िन्"), ("~", "~"), ("~", "~न्")], rules {
        "" => [7 1994, 1 1059, 10 484, 3 374, 13 282, 11 222, 5 136, 8 70, 9 57, 14 48, 12 47, 6 18, 0 10, 2 7, 4 3],
        "ः" => [7 1994, 3 374, 13 156, 5 136, 6 18, 2 7, 4 3],
        "कः" => [7 226, 13 2],
        "खः" => [7 11],
        "गः" => [7 69, 13 3],
        "चः" => [7 16, 13 3],
        "जः" => [7 36, 13 9],
        "टः" => [7 62],
        "ठः" => [7 20],
        "डः" => [7 37],
        "णः" => [7 77, 13 1],
        "तः" => [7 99, 13 3],
        "थः" => [7 38, 13 2],
        "दः" => [7 70, 13 8],
        "धः" => [7 37, 13 3],
        "नः" => [7 75, 13 10],
        "मनः" => [13 3, 7 1],
        "पः" => [7 65, 13 7],
        "बः" => [7 10],
        "भः" => [7 30, 13 3],
        "मः" => [7 83, 13 1],
        "यः" => [7 129, 13 7],
        "रः" => [7 345, 13 11],
        "ारः" => [7 128],
        "लः" => [7 119],
        "वः" => [7 70, 13 7],
        "शः" => [7 63, 13 2],
        "षः" => [7 66, 13 6],
        "सः" => [7 59, 13 2],
        "हः" => [7 44, 13 9],
        "ाः" => [13 10, 2 7],
        "िः" => [3 374, 13 10],
        "ीः" => [13 9, 4 3],
        "ुः" => [5 136, 13 9],
        "ूः" => [6 18, 13 9],
        "ौः" => [13 8],
        "म" => [14 41],
        "व" => [14 4],
        "ा" => [10 484, 8 70, 9 57],
        "का" => [10 86],
        "ाजा" => [9 3],
        "टा" => [8 5, 10 2],
        "णा" => [10 14],
        "ता" => [10 58, 8 53],
        "यता" => [10 7],
        "ाता" => [8 14],
        "ोता" => [8 6],
        "्ता" => [8 20, 10 7],
        "ना" => [10 24, 8 1],
        "मा" => [9 38, 10 12],
        "या" => [10 53],
        "रा" => [10 39],
        "ला" => [10 29],
        "वा" => [10 14, 9 10, 8 1],
        "षा" => [10 39, 9 1],
        "वसा" => [8 3, 10 1],
        "हा" => [9 3, 8 2, 10 1],
        "ि" => [13 7],
        "ी" => [11 222, 12 47],
        "िनी" => [11 16],
        "ामी" => [12 3],
        "ु" => [13 16],
        "्" => [1 1059, 13 102, 0 10],
        "क्" => [13 27],
        "ट्" => [13 18],
        "त्" => [13 44],
        "न्" => [0 10, 13 5],
        "ान्" => [0 10],
        "प्" => [13 7],
        "म्" => [1 1059],
    } listed {
        9 => [
            "अर्वा",
        ],
    }, true, None),
    // VOC_DU, from NOM_DU.
    relation!(VOC_DU, [NOM_DU], [], none, false, None),
    // VOC_PL, from NOM_PL.
    relation!(VOC_PL, [NOM_PL], [], none, true, None),
];
