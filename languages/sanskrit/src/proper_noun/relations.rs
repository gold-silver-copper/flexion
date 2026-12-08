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
    // ACC_SG, from INS_PL.
    relation!(ACC_SG, [INS_PL], [], none, false, None),
    // ACC_DU, from NOM_DU.
    relation!(ACC_DU, [NOM_DU], [], none, true, None),
    // ACC_PL, from NOM_SG.
    relation!(ACC_PL, [NOM_SG], [], none, false, None),
    // INS_SG, from NOM_SG.
    relation!(INS_SG, [NOM_SG], [], none, false, None),
    // INS_DU, from NOM_SG.
    relation!(INS_DU, [NOM_SG], [("~ान्", "~द्भ्याम्"), ("~क्", "~ग्भ्याम्"), ("~ट्", "~ड्भ्याम्"), ("~त्", "~द्भ्याम्"), ("~म्", "~ाभ्याम्"), ("~ाः", "~ोभ्याम्"), ("~ः", "~भ्याम्"), ("~ः", "~ाभ्याम्"), ("~ा", "~भ्याम्"), ("~ा", "~ृभ्याम्"), ("~ी", "~िभ्याम्"), ("~", "~भ्याम्")], rules {
        "" => [7 344, 11 120, 6 73, 4 31, 5 8, 10 7, 8 6, 0 5, 3 4, 9 3, 1 2, 2 2],
        "ः" => [7 344, 6 73, 5 8],
        "कः" => [7 20],
        "णः" => [7 19],
        "तः" => [7 21],
        "नः" => [7 30],
        "मः" => [7 12],
        "यः" => [7 35],
        "रः" => [7 61],
        "लः" => [7 13],
        "वः" => [7 24],
        "शः" => [7 16],
        "ाः" => [5 8],
        "िः" => [6 44],
        "ुः" => [6 27],
        "ा" => [11 67, 8 6, 9 3],
        "वा" => [8 2],
        "ी" => [11 51, 10 7],
        "्" => [4 31, 0 5, 3 4, 1 2, 2 2],
        "क्" => [1 2],
        "ट्" => [2 2],
        "त्" => [3 4],
        "न्" => [0 5],
        "म्" => [4 31],
    } listed {
        6 => [
            "मञ्जुश्रीः",
        ],
    }, true, None),
    // INS_PL, from NOM_SG.
    relation!(INS_PL, [NOM_SG], [("~ान्", "~द्भिः"), ("~क्", "~ग्भिः"), ("~ट्", "~ड्भिः"), ("~त्", "~द्भिः"), ("~म्", "~ैः"), ("~ाः", "~ोभिः"), ("~ः", "~भिः"), ("~ः", "~ैः"), ("~ा", "~भिः"), ("~ा", "~ृभिः"), ("~ी", "~िभिः"), ("~", "~भिः")], rules {
        "" => [7 344, 11 120, 6 73, 4 31, 5 8, 10 7, 8 6, 0 5, 3 4, 9 3, 1 2, 2 2],
        "ः" => [7 344, 6 73, 5 8],
        "कः" => [7 20],
        "णः" => [7 19],
        "तः" => [7 21],
        "नः" => [7 30],
        "मः" => [7 12],
        "यः" => [7 35],
        "रः" => [7 61],
        "लः" => [7 13],
        "वः" => [7 24],
        "शः" => [7 16],
        "ाः" => [5 8],
        "िः" => [6 44],
        "ुः" => [6 27],
        "ा" => [11 67, 8 6, 9 3],
        "वा" => [8 2],
        "ी" => [11 51, 10 7],
        "्" => [4 31, 0 5, 3 4, 1 2, 2 2],
        "क्" => [1 2],
        "ट्" => [2 2],
        "त्" => [3 4],
        "न्" => [0 5],
        "म्" => [4 31],
    } listed {
        6 => [
            "मञ्जुश्रीः",
        ],
    }, true, None),
    // DAT_SG, from NOM_SG.
    relation!(DAT_SG, [NOM_SG], [], none, false, None),
    // DAT_DU, from INS_DU.
    relation!(DAT_DU, [INS_DU], [], none, true, None),
    // DAT_PL, from INS_PL.
    relation!(DAT_PL, [INS_PL], [("~िः", "~्यः"), ("~ैः", "~ेभ्यः")], rules {
        "" => [1 377, 0 231],
        "िः" => [0 231],
        "ैः" => [1 377],
    } listed {}, true, None),
    // ABL_SG, from DAT_SG.
    relation!(ABL_SG, [DAT_SG], [("~्रे", "~ुः"), ("~ये", "~ेः"), ("~वे", "~ोः"), ("~य", "~त्"), ("~े", "~ः"), ("~ै", "~ाः")], rules {
        "" => [3 376, 5 119, 1 44, 4 38, 2 27, 0 3],
        "य" => [3 376],
        "े" => [1 44, 4 38, 2 27, 0 3],
        "णे" => [4 6],
        "ते" => [4 8],
        "ने" => [4 9],
        "ये" => [1 44, 4 1],
        "रे" => [0 3],
        "वे" => [2 27],
        "से" => [4 8],
        "ै" => [5 119],
    } listed {
        4 => [
            "मञ्जुश्रिये",
        ],
    }, true, None),
    // ABL_DU, from INS_DU.
    relation!(ABL_DU, [INS_DU], [], none, true, None),
    // ABL_PL, from DAT_PL.
    relation!(ABL_PL, [DAT_PL], [], none, true, None),
    // GEN_SG, from ABL_SG.
    relation!(GEN_SG, [ABL_SG], [("~ात्", "~स्य"), ("~", "~")], rules {
        "" => [0 376, 1 231],
        "ः" => [1 231],
        "्" => [0 376],
    } listed {}, true, None),
    // GEN_DU, from NOM_SG.
    relation!(GEN_DU, [NOM_SG], [], none, false, None),
    // GEN_PL, from NOM_SG.
    relation!(GEN_PL, [NOM_SG], [], none, false, None),
    // LOC_SG, from DAT_SG.
    relation!(LOC_SG, [DAT_SG], [("~्रे", "~रि"), ("~ये", "~ौ"), ("~वे", "~ौ"), ("~ाय", "~े"), ("~े", "~ि"), ("~ै", "~ाम्")], rules {
        "" => [3 376, 5 119, 1 44, 4 38, 2 27, 0 3],
        "य" => [3 376],
        "े" => [1 44, 4 38, 2 27, 0 3],
        "णे" => [4 6],
        "ते" => [4 8],
        "ने" => [4 9],
        "ये" => [1 44, 4 1],
        "रे" => [0 3],
        "वे" => [2 27],
        "से" => [4 8],
        "ै" => [5 119],
    } listed {
        4 => [
            "मञ्जुश्रिये",
        ],
    }, true, None),
    // LOC_DU, from GEN_DU.
    relation!(LOC_DU, [GEN_DU], [], none, true, None),
    // LOC_PL, from NOM_SG.
    relation!(LOC_PL, [NOM_SG], [("~ान्", "~त्सु"), ("~म्", "~ेषु"), ("~ाः", "~ःसु"), ("~ः", "~षु"), ("~ः", "~ेषु"), ("~ा", "~सु"), ("~ा", "~ृषु"), ("~ी", "~िषु"), ("~", "~षु"), ("~", "~सु")], rules {
        "" => [4 344, 9 74, 3 73, 8 55, 1 31, 2 8, 7 7, 5 6, 0 5, 6 3],
        "ः" => [4 344, 3 73, 2 8, 8 1],
        "कः" => [4 20],
        "णः" => [4 19],
        "तः" => [4 21],
        "नः" => [4 30],
        "मः" => [4 12],
        "यः" => [4 35],
        "रः" => [4 61],
        "लः" => [4 13],
        "वः" => [4 24],
        "शः" => [4 16],
        "ाः" => [2 8],
        "िः" => [3 44],
        "ुः" => [3 27, 8 1],
        "ा" => [9 67, 5 6, 6 3],
        "वा" => [5 2],
        "ी" => [8 51, 7 7],
        "्" => [1 31, 9 6, 0 5, 8 2],
        "क्" => [8 2],
        "त्" => [9 4],
        "न्" => [0 5],
        "म्" => [1 31],
    } listed {
        3 => [
            "मञ्जुश्रीः",
        ],
        8 => [
            "आयुः", "बावेरु",
        ],
    }, true, None),
    // VOC_SG, from NOM_SG.
    relation!(VOC_SG, [NOM_SG], [("~ान्", "~न्"), ("~म्", "~"), ("~ाः", "~ः"), ("~िः", "~े"), ("~ुः", "~ो"), ("~ः", "~"), ("~ा", "~ः"), ("~ा", "~न्"), ("~ा", "~े"), ("~ी", "~ि"), ("~ी", "~िन्"), ("~", "~")], rules {
        "" => [5 345, 8 67, 9 51, 3 44, 1 31, 4 27, 11 11, 2 8, 10 7, 7 6, 0 5, 6 3],
        "ः" => [5 345, 3 44, 4 27, 2 8, 11 2],
        "कः" => [5 20],
        "णः" => [5 19],
        "तः" => [5 21],
        "नः" => [5 30],
        "यः" => [5 36],
        "रः" => [5 61],
        "लः" => [5 13],
        "वः" => [5 24],
        "शः" => [5 16],
        "ाः" => [2 8],
        "िः" => [3 44],
        "ुः" => [4 27, 11 1],
        "ा" => [8 67, 7 6, 6 3],
        "वा" => [7 2],
        "ी" => [9 51, 10 7],
        "्" => [1 31, 11 8, 0 5],
        "त्" => [11 4],
        "न्" => [0 5],
        "म्" => [1 31],
    } listed {
        11 => [
            "आयुः", "मञ्जुश्रीः",
        ],
    }, true, None),
    // VOC_DU, from NOM_DU.
    relation!(VOC_DU, [NOM_DU], [], none, true, None),
    // VOC_PL, from NOM_PL.
    relation!(VOC_PL, [NOM_PL], [], none, true, None),
];
