//! Where a cell's form comes from: another cell's form of the word, changed.
//! A conjugation that writes `derived` in a cell takes the form this way, and so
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
pub(super) static RELATIONS: [Relation<'static>; 169] = [
    // IND_ACT_1_SG, from IND_ACT_2_SG.
    relation!(IND_ACT_1_SG, [IND_ACT_2_SG], [("ध~क्Bि", "द~ह्मि"), ("~क्Bि", "~B्मि"), ("~क्Bि", "~च्मि"), ("~क्Bि", "~ज्मि"), ("~क्Bि", "~श्मि"), ("~क्Bि", "~ह्मि"), ("~त्Bि", "~द्मि"), ("~ंसि", "~A्मि"), ("~Bि", "~मि"), ("~षि", "~मि"), ("~सि", "~ामि"), ("~ि", "~्मि")], rules {
        "" => [10 478, 8 87, 1 9, 6 7, 2 5, 3 4, 5 3, 9 3, 0 2, 4 2, 7 2, 11 2],
        "षि" => [8 48, 1 9, 2 5, 3 4, 5 3, 9 3, 0 2, 4 2, 11 1],
        "ोषि" => [8 24],
        "्षि" => [1 9, 8 8, 2 5, 3 4, 5 3, 0 2, 4 2, 11 1],
        "र्षि" => [8 7],
        "सि" => [10 478, 8 39, 6 7, 7 2, 11 1],
        "ंसि" => [7 2],
        "यसि" => [10 236],
        "षसि" => [10 38],
        "ासि" => [8 34],
        "्सि" => [6 7, 8 5],
    } listed {
        1 => [
            "द्वेक्षि", "पिनक्षि", "वेक्षि", "वेवेक्षि", "शिनक्षि",
        ],
        2 => [
            "वक्षि",
        ],
        3 => [
            "मार्क्षि",
        ],
        4 => [
            "दिदेक्षि", "वक्षि",
        ],
        5 => [
            "तृणेक्षि", "रेक्षि", "लेक्षि",
        ],
        11 => [
            "ताक्षि",
        ],
    }, false, None),
    // IND_ACT_1_DU, from IND_MID_1_DU.
    relation!(IND_ACT_1_DU, [IND_MID_1_DU], [("~हे", "~ः")], rules {
        "" => [0 546],
    } listed {}, true, None),
    // IND_ACT_1_PL, from IND_ACT_1_DU.
    relation!(IND_ACT_1_PL, [IND_ACT_1_DU], [("~वः", "~मः")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // IND_ACT_2_SG, from IND_ACT_3_SG.
    relation!(IND_ACT_2_SG, [IND_ACT_3_SG], [("द~ग्धि", "ध~क्Bि"), ("~A्ति", "~ंसि"), ("~ष्टि", "~क्Bि"), ("~ढि", "~क्Bि"), ("~ति", "~Bि"), ("~ति", "~षि"), ("~ति", "~सि")], rules {
        "" => [6 524, 4 60, 2 9, 5 3, 0 2, 1 2, 3 2],
        "टि" => [2 9],
        "ढि" => [3 2],
        "ति" => [6 524, 4 60, 5 3, 1 2],
        "यति" => [6 236],
        "षति" => [6 38],
        "ाति" => [6 34],
        "िति" => [4 5],
        "ीति" => [4 4],
        "ेति" => [4 6],
        "ोति" => [4 24],
        "ौति" => [5 2, 4 1],
        "्ति" => [4 20, 6 12, 1 2],
        "क्ति" => [4 13],
        "त्ति" => [6 8],
        "धि" => [0 2],
    } listed {}, true, None),
    // IND_ACT_2_DU, from IND_ACT_3_DU.
    relation!(IND_ACT_2_DU, [IND_ACT_3_DU], [("~टः", "~ठः"), ("~तः", "~थः"), ("~", "~")], rules {
        "" => [1 588, 0 10, 2 7],
        "टः" => [0 10],
        "ढः" => [2 2],
        "तः" => [1 588],
        "धः" => [2 4],
    } listed {}, true, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ः", "~")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // IND_ACT_3_DU, from IND_MID_3_SG.
    relation!(IND_ACT_3_DU, [IND_MID_3_SG], [("~े", "~ः")], rules {
        "" => [0 546],
    } listed {}, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~त्", "~न्ति"), ("~ु", "~न्ति"), ("~्", "~ि")], rules {
        "" => [0 577, 2 27, 1 1],
        "यत्" => [0 240, 2 3],
        "रत्" => [0 25, 2 6],
        "्रत्" => [2 5, 0 1],
    } listed {
        0 => [
            "तक्षत्",
        ],
        2 => [
            "ईरत्", "चिक्यत्", "जिह्रियत्", "तक्षत्", "दिदिशत्", "नेनिजत्", "पापतत्", "बप्सत्",
            "बिभ्यत्", "बोभुवत्", "रोरुवत्", "विषत्", "वेविदत्", "वेविषत्",
        ],
    }, true, None),
    // IND_MID_1_SG, from IMP_MID_1_SG.
    relation!(IND_MID_1_SG, [IMP_MID_1_SG], [("~ABै", "~ंBे"), ("~Aचै", "~ञ्चे"), ("~Aजै", "~ञ्जे"), ("~रवै", "~ुर्वे"), ("~े~ै", "~ि~े"), ("~ो~ै", "~ु~े"), ("~दै", "~्दे"), ("~यै", "~िये"), ("~यै", "~्ये"), ("~रै", "~्रे"), ("~वै", "~ुवे"), ("~वै", "~्वे"), ("~ै", "~े"), ("~", "~")], rules {
        "" => [12 626, 11 12, 10 8, 13 8, 4 6, 2 4, 6 3, 9 3, 0 2, 1 2, 3 2, 5 2, 7 2, 8 2],
        "चै" => [12 11, 1 2],
        "जै" => [12 24, 2 4, 4 1],
        "नजै" => [2 3],
        "नदै" => [6 3],
        "यै" => [12 306, 7 2, 8 2, 13 2],
        "षयै" => [12 8, 7 2],
        "रै" => [12 26, 9 3, 13 1],
        "वै" => [12 17, 11 12, 10 8, 3 2, 13 1],
        "णवै" => [11 6, 10 2],
        "नवै" => [11 5, 10 4],
        "षै" => [12 45, 0 2],
        "नषै" => [0 2],
        "है" => [12 17, 4 3, 5 1],
        "ेहै" => [4 3, 12 1],
    } listed {
        0 => [
            "पिनषै", "शिनषै",
        ],
        4 => [
            "दिदेशै", "देहै", "रेहै", "लेहै",
        ],
        5 => [
            "दोहै",
        ],
    }, false, None),
    // IND_MID_1_DU, from OPT_MID_1_SG.
    relation!(IND_MID_1_DU, [OPT_MID_1_SG], [("~्रीय", "~ृवहे"), ("~यीय", "~वहे"), ("~ीय", "~हे"), ("~ीय", "~िवहे"), ("~ीय", "~्वहे"), ("~ेय", "~ावहे"), ("~ैय", "~ावहे"), ("~य", "~वहे")], rules {
        "" => [5 596, 4 45, 2 20, 7 20, 0 3, 3 3, 1 2, 6 2],
        "ीय" => [4 45, 2 20, 7 20, 0 3, 3 3, 1 2],
        "जीय" => [4 9],
        "णीय" => [7 11],
        "नीय" => [7 7, 4 1],
        "यीय" => [1 2],
        "रीय" => [0 3, 4 1],
        "वीय" => [2 20],
        "ेय" => [5 596],
        "ैय" => [6 2],
    } listed {
        3 => [
            "रुदीय",
        ],
        4 => [
            "हनीय",
        ],
    }, true, None),
    // IND_MID_1_PL, from IND_MID_1_DU.
    relation!(IND_MID_1_PL, [IND_MID_1_DU], [("~वहे", "~महे")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // IND_MID_2_SG, from OPT_MID_1_SG.
    relation!(IND_MID_2_SG, [OPT_MID_1_SG], [("~ञ्चीय", "~ङ्क्Bे"), ("~ञ्जीय", "~ङ्क्Bे"), ("~ंBीय", "~ङ्क्Bे"), ("~्रीय", "~ृषे"), ("~्वीय", "~ुBे"), ("द~हीय", "ध~क्Bे"), ("~Bीय", "~क्Bे"), ("~दीय", "~त्Bे"), ("~धीय", "~त्Bे"), ("~यीय", "~Bे"), ("~वीय", "~Bे"), ("~हीय", "~क्Bे"), ("~ीय", "~िBे"), ("~ीय", "~े"), ("~ीय", "~्Bे"), ("~ेय", "~से"), ("~ेय", "~ाBे"), ("~ैय", "~ाBे"), ("~य", "~Bे")], rules {
        "" => [15 591, 18 20, 4 14, 7 8, 10 7, 14 7, 16 6, 1 5, 12 5, 6 4, 3 3, 13 3, 0 2, 2 2, 5 2, 8 2, 9 2, 11 2, 17 2],
        "ीय" => [18 20, 4 14, 7 8, 10 7, 14 7, 1 5, 12 5, 6 4, 3 3, 13 3, 0 2, 2 2, 5 2, 8 2, 9 2, 11 2],
        "चीय" => [0 2],
        "जीय" => [1 5, 6 3],
        "णीय" => [18 11],
        "दीय" => [7 8, 12 1],
        "धीय" => [8 2],
        "नीय" => [18 7],
        "यीय" => [9 2],
        "रीय" => [3 3, 14 1],
        "वीय" => [4 14, 10 7],
        "ुवीय" => [10 7],
        "्वीय" => [4 14],
        "षीय" => [2 2, 13 2, 6 1],
        "सीय" => [14 4, 12 1, 13 1],
        "हीय" => [5 2, 11 2, 18 1],
        "ेय" => [15 591, 16 6],
        "ैय" => [17 2],
    } listed {
        2 => [
            "पिंषीय", "शिंषीय",
        ],
        6 => [
            "द्विषीय",
        ],
        12 => [
            "ईडीय",
        ],
        13 => [
            "सीय",
        ],
    }, false, None),
    // IND_MID_2_DU, from OPT_MID_1_SG.
    relation!(IND_MID_2_DU, [OPT_MID_1_SG], [("~ीय", "~ाथे"), ("~ेय", "~ाथे"), ("~य", "~थे")], rules {
        "" => [2 593, 0 97, 1 6],
        "ीय" => [0 97],
        "ेय" => [2 591, 1 6],
    } listed {}, true, None),
    // IND_MID_2_PL, from IND_MID_3_SG.
    relation!(IND_MID_2_PL, [IND_MID_3_SG], [("~ंB्टे", "~ण्ड्ढ्वे"), ("~क्ते", "~ग्ध्वे"), ("~त्ते", "~द्B्वे"), ("~ष्टे", "~ड्ढ्वे"), ("~स्ते", "~द्B्वे"), ("~ते", "~ध्वे"), ("द~े", "ध~्वे"), ("~े", "~्वे")], rules {
        "" => [5 654, 1 12, 2 11, 3 5, 4 3, 7 3, 0 2, 6 2],
        "टे" => [3 5, 0 2],
        "ते" => [5 654, 1 12, 2 11, 4 3],
        "यते" => [5 305],
        "्ते" => [1 12, 2 11, 4 3, 5 1],
        "क्ते" => [1 12],
        "त्ते" => [2 11],
        "स्ते" => [4 3],
        "धे" => [6 2, 7 2],
    } listed {
        0 => [
            "पिंष्टे", "शिंष्टे",
        ],
        2 => [
            "दत्ते",
        ],
        3 => [
            "दिदिष्टे", "द्विष्टे",
        ],
    }, true, None),
    // IND_MID_3_SG, from IND_MID_2_SG.
    relation!(IND_MID_3_SG, [IND_MID_2_SG], [("~ङ्क्Bे", "~ंB्टे"), ("ध~क्Bे", "द~ग्धे"), ("~क्Bे", "~ष्टे"), ("~त्Bे", "~द्Bे"), ("~Bे", "~ते"), ("~षे", "~ते"), ("~से", "~ते")], rules {
        "" => [6 615, 4 63, 2 5, 5 3, 0 2, 1 2, 3 2],
        "षे" => [4 63, 2 5, 5 3, 0 2, 1 2],
        "ीषे" => [4 21],
        "ुषे" => [4 21],
        "ृषे" => [5 3],
        "्षे" => [4 13, 2 5, 0 2, 1 2],
        "से" => [6 615, 3 2],
        "्से" => [6 15, 3 2],
    } listed {
        0 => [
            "पिङ्क्षे", "शिङ्क्षे",
        ],
        2 => [
            "दिदिक्षे", "द्विक्षे", "मृक्षे",
        ],
        3 => [
            "इन्त्से", "रुन्त्से",
        ],
        4 => [
            "पिङ्क्षे",
        ],
    }, false, None),
    // IND_MID_3_DU, from IND_MID_2_DU.
    relation!(IND_MID_3_DU, [IND_MID_2_DU], [("~थे", "~ते")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // IND_MID_3_PL, from OPT_MID_1_SG.
    relation!(IND_MID_3_PL, [OPT_MID_1_SG], [("~ीय", "~ते"), ("~ेय", "~न्ते"), ("~ेय", "~ाते"), ("~ैय", "~ाA्ते")], rules {
        "" => [1 591, 0 96, 2 6, 3 2],
        "ीय" => [0 96],
        "ेय" => [1 591, 2 6],
        "ैय" => [3 2],
    } listed {}, false, None),
    // IMP_ACT_1_SG, from IMP_MID_1_SG.
    relation!(IMP_ACT_1_SG, [IMP_MID_1_SG], [("~ै", "~ाAि"), ("~ै", "~ाणि"), ("~ै", "~ानि")], rules {
        "" => [0 540, 2 5, 1 2],
        "डै" => [2 2, 0 1],
    } listed {}, true, None),
    // IMP_ACT_1_DU, from IND_ACT_1_SG.
    relation!(IMP_ACT_1_DU, [IND_ACT_1_SG], [("~िमि", "~ाव"), ("~ीमि", "~ाव"), ("~ेमि", "~याव"), ("~ोमि", "~वाव"), ("~ौमि", "~वाव"), ("~्मि", "~ाव"), ("~मि", "~व")], rules {
        "" => [6 512, 5 46, 3 24, 2 6, 0 4, 1 4, 4 3],
        "ामि" => [6 512],
        "िमि" => [0 4],
        "ीमि" => [1 4],
        "ेमि" => [2 6],
        "ोमि" => [3 24],
        "ौमि" => [4 3],
        "्मि" => [5 46],
    } listed {}, true, None),
    // IMP_ACT_1_PL, from IMP_ACT_1_DU.
    relation!(IMP_ACT_1_PL, [IMP_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // IMP_ACT_2_SG, from IMP_ACT_2_PL.
    relation!(IMP_ACT_2_SG, [IMP_ACT_2_PL], [("~ंB्ट", "~ण्ड्ढि"), ("~्Aीत", "~ाA"), ("~क्त", "~ग्धि"), ("~त्त", "~द्Bि"), ("~त्त", "~ेहि"), ("~ष्ट", "~ड्ढि"), ("~त", "~"), ("~त", "~धि"), ("~त", "~हि"), ("~", "~ि")], rules {
        "" => [6 494, 8 56, 2 13, 3 10, 9 7, 1 6, 5 6, 4 3, 0 2, 7 2],
        "ट" => [5 6, 0 2],
        "ढ" => [9 2],
        "त" => [6 494, 8 56, 2 13, 3 10, 1 6, 4 3, 7 2],
        "जत" => [6 19],
        "दत" => [6 17],
        "यत" => [6 236],
        "रत" => [6 24],
        "षत" => [6 38],
        "हत" => [6 17],
        "ात" => [8 7, 6 2],
        "ित" => [8 8],
        "ीत" => [8 18, 1 6],
        "ुत" => [6 14, 8 13, 7 1],
        "्नुत" => [8 6],
        "ृत" => [8 6],
        "्त" => [2 13, 3 10, 4 3, 7 1],
        "क्त" => [2 13],
        "त्त" => [3 10, 4 3],
        "ध" => [9 4],
    } listed {
        0 => [
            "पिंष्ट", "शिंष्ट",
        ],
        4 => [
            "दत्त", "धत्त", "श्रद्धत्त",
        ],
        7 => [
            "ईर्त",
        ],
        8 => [
            "इत", "गत", "बोभूत", "ब्रूत", "रोरुत",
        ],
    }, true, None),
    // IMP_ACT_2_DU, from IND_ACT_3_DU.
    relation!(IMP_ACT_2_DU, [IND_ACT_3_DU], [("~ः", "~म्")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // IMP_ACT_2_PL, from IND_ACT_3_DU.
    relation!(IMP_ACT_2_PL, [IND_ACT_3_DU], [("~ः", "~")], rules {
        "" => [0 604],
    } listed {}, true, None),
    // IMP_ACT_3_SG, from IND_ACT_3_SG.
    relation!(IMP_ACT_3_SG, [IND_ACT_3_SG], [("~ि", "~ु")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // IMP_ACT_3_DU, from IND_ACT_3_DU.
    relation!(IMP_ACT_3_DU, [IND_ACT_3_DU], [("~ः", "~ाम्")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // IMP_ACT_3_PL, from IND_ACT_3_PL.
    relation!(IMP_ACT_3_PL, [IND_ACT_3_PL], [("~ि", "~ु")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // IMP_MID_1_SG, from IMP_ACT_1_DU.
    relation!(IMP_MID_1_SG, [IMP_ACT_1_DU], [("~ाव", "~ै")], rules {
        "" => [0 547],
    } listed {}, true, None),
    // IMP_MID_1_DU, from IMP_MID_1_SG.
    relation!(IMP_MID_1_DU, [IMP_MID_1_SG], [("~ै", "~ावहै")], rules {
        "" => [0 693],
    } listed {}, true, None),
    // IMP_MID_1_PL, from IMP_MID_1_SG.
    relation!(IMP_MID_1_PL, [IMP_MID_1_SG], [("~ै", "~ामहै")], rules {
        "" => [0 694],
    } listed {}, true, None),
    // IMP_MID_2_SG, from IND_MID_2_SG.
    relation!(IMP_MID_2_SG, [IND_MID_2_SG], [("~े", "~्व")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // IMP_MID_2_DU, from IND_MID_2_DU.
    relation!(IMP_MID_2_DU, [IND_MID_2_DU], [("~े", "~ाम्")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // IMP_MID_2_PL, from IND_MID_2_PL.
    relation!(IMP_MID_2_PL, [IND_MID_2_PL], [("~े", "~म्")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // IMP_MID_3_SG, from IMP_ACT_3_DU.
    relation!(IMP_MID_3_SG, [IMP_ACT_3_DU], [], none, true, None),
    // IMP_MID_3_DU, from IND_MID_2_DU.
    relation!(IMP_MID_3_DU, [IND_MID_2_DU], [("~थे", "~ताम्")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // IMP_MID_3_PL, from IND_MID_3_PL.
    relation!(IMP_MID_3_PL, [IND_MID_3_PL], [("~े", "~ाम्")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // OPT_ACT_1_SG, from IMP_ACT_2_PL.
    relation!(OPT_ACT_1_SG, [IMP_ACT_2_PL], [("~ङ्क्त", "~ञ्च्याम्"), ("~ङ्क्त", "~ञ्ज्याम्"), ("~A्ढ", "~ंह्याम्"), ("~क्त", "~ज्याम्"), ("~ग्ध", "~ह्याम्"), ("~त्त", "~द्याम्"), ("~द्B", "~ध्याम्"), ("~ब्ध", "~प्स्याम्"), ("~ष्ट", "~श्याम्"), ("~ात", "~ैयम्"), ("~ित", "~्याम्"), ("~ीढ", "~िह्याम्"), ("~ुत", "~्याम्"), ("~ट", "~याम्"), ("~त", "~याम्"), ("~त", "~ेयम्")], rules {
        "" => [15 478, 14 76, 5 9, 1 5, 13 5, 10 4, 0 3, 3 2, 4 2, 8 2, 9 2, 12 2, 2 1, 6 1, 7 1, 11 1],
        "ट" => [13 5, 8 2],
        "छत" => [15 13],
        "जत" => [15 19],
        "दत" => [15 17],
        "यत" => [15 236],
        "रत" => [15 24],
        "वत" => [15 12],
        "षत" => [15 38],
        "हत" => [15 17],
        "ात" => [14 7, 9 2],
        "ित" => [10 4, 14 4],
        "ीत" => [14 23],
        "ुत" => [14 26, 12 2],
        "ृत" => [14 6],
        "्त" => [5 9, 14 7, 1 5, 0 3, 3 2],
        "क्त" => [1 5, 0 3, 3 2, 14 1],
        "त्त" => [5 9, 14 2],
        "ध" => [4 2, 6 1, 7 1],
    } listed {
        8 => [
            "उष्ट", "दिदिष्ट",
        ],
    }, false, None),
    // OPT_ACT_1_DU, from IMP_ACT_2_PL.
    relation!(OPT_ACT_1_DU, [IMP_ACT_2_PL], [("~ङ्क्त", "~ञ्च्याव"), ("~ङ्क्त", "~ञ्ज्याव"), ("~A्ढ", "~ंह्याव"), ("~क्त", "~ज्याव"), ("~ग्ध", "~ह्याव"), ("~त्त", "~द्याव"), ("~द्B", "~ध्याव"), ("~ब्ध", "~प्स्याव"), ("~ष्ट", "~श्याव"), ("~ात", "~ैव"), ("~ित", "~्याव"), ("~ीढ", "~िह्याव"), ("~ुत", "~्याव"), ("~ट", "~याव"), ("~त", "~याव"), ("~त", "~ेव")], rules {
        "" => [15 478, 14 76, 5 9, 1 5, 13 5, 10 4, 0 3, 3 2, 4 2, 8 2, 9 2, 12 2, 2 1, 6 1, 7 1, 11 1],
        "ट" => [13 5, 8 2],
        "छत" => [15 13],
        "जत" => [15 19],
        "दत" => [15 17],
        "यत" => [15 236],
        "रत" => [15 24],
        "वत" => [15 12],
        "षत" => [15 38],
        "हत" => [15 17],
        "ात" => [14 7, 9 2],
        "ित" => [10 4, 14 4],
        "ीत" => [14 23],
        "ुत" => [14 26, 12 2],
        "ृत" => [14 6],
        "्त" => [5 9, 14 7, 1 5, 0 3, 3 2],
        "क्त" => [1 5, 0 3, 3 2, 14 1],
        "त्त" => [5 9, 14 2],
        "ध" => [4 2, 6 1, 7 1],
    } listed {
        8 => [
            "उष्ट", "दिदिष्ट",
        ],
    }, false, None),
    // OPT_ACT_1_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_1_PL, [OPT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // OPT_ACT_2_SG, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_SG, [OPT_ACT_1_DU], [("~व", "~ः")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // OPT_ACT_2_DU, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_DU, [OPT_ACT_1_DU], [("~व", "~तम्")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // OPT_ACT_2_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_PL, [OPT_ACT_1_DU], [("~व", "~त")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // OPT_ACT_3_SG, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_SG, [OPT_ACT_1_DU], [("~व", "~त्")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // OPT_ACT_3_DU, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_DU, [OPT_ACT_1_DU], [("~व", "~ताम्")], rules {
        "" => [0 605],
    } listed {}, true, None),
    // OPT_ACT_3_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_PL, [OPT_ACT_1_DU], [("~ाव", "~ुः"), ("~व", "~युः")], rules {
        "" => [1 480, 0 125],
        "ाव" => [0 125],
        "ेव" => [1 478],
    } listed {}, true, None),
    // OPT_MID_1_SG, from OPT_MID_2_PL.
    relation!(OPT_MID_1_SG, [OPT_MID_2_PL], [("~ध्वम्", "~य")], rules {
        "" => [0 677],
    } listed {}, true, None),
    // OPT_MID_1_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_1_DU, [OPT_MID_1_SG], [("~य", "~वहि")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // OPT_MID_1_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_1_PL, [OPT_MID_1_SG], [("~य", "~महि")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // OPT_MID_2_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_2_SG, [OPT_MID_1_SG], [("~य", "~थाः")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // OPT_MID_2_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_2_DU, [OPT_MID_1_SG], [("~", "~ाथाम्")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // OPT_MID_2_PL, from IMP_MID_1_DU.
    relation!(OPT_MID_2_PL, [IMP_MID_1_DU], [("~ABावहै", "~ंBीध्वम्"), ("~Aचावहै", "~ञ्चीध्वम्"), ("~Aजावहै", "~ञ्जीध्वम्"), ("~रवावहै", "~ुर्वीध्वम्"), ("~ेहावहै", "~िहीध्वम्"), ("~दावहै", "~्दीध्वम्"), ("~यावहै", "~ियीध्वम्"), ("~यावहै", "~्यीध्वम्"), ("~रावहै", "~्रीध्वम्"), ("~वावहै", "~ुवीध्वम्"), ("~वावहै", "~्वीध्वम्"), ("~ावहै", "~ीध्वम्"), ("~ावहै", "~ेध्वम्"), ("~ावहै", "~ैध्वम्")], rules {
        "" => [12 597, 11 17, 10 12, 9 8, 2 4, 4 3, 5 3, 8 3, 0 2, 1 2, 3 2, 6 2, 7 2, 13 2],
        "णचावहै" => [1 2],
        "जावहै" => [12 23, 2 4, 11 1],
        "दावहै" => [12 21, 5 3, 11 3],
        "यावहै" => [12 307, 6 2, 7 2, 11 1],
        "्षयावहै" => [6 2, 12 1],
        "रावहै" => [12 27, 8 3],
        "वावहै" => [12 18, 10 12, 9 8, 3 2],
        "नषावहै" => [0 2],
        "हावहै" => [12 17, 4 3],
    } listed {
        0 => [
            "पिनषावहै", "शिनषावहै",
        ],
        4 => [
            "देहावहै", "रेहावहै", "लेहावहै",
        ],
        11 => [
            "ईडावहै", "ददावहै", "दधावहै", "शासावहै", "श्रद्दधावहै", "सम्प्रददावहै",
        ],
    }, false, None),
    // OPT_MID_3_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_3_SG, [OPT_MID_1_SG], [("~य", "~त")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // OPT_MID_3_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_3_DU, [OPT_MID_1_SG], [("~", "~ाताम्")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // OPT_MID_3_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_3_PL, [OPT_MID_1_SG], [("~य", "~रन्")], rules {
        "" => [0 697],
    } listed {}, true, None),
    // SUBJ_ACT_1_SG, from IMP_ACT_1_SG.
    relation!(SUBJ_ACT_1_SG, [IMP_ACT_1_SG], [], none, true, None),
    // SUBJ_ACT_1_DU, from IMP_ACT_1_DU.
    relation!(SUBJ_ACT_1_DU, [IMP_ACT_1_DU], [], none, true, None),
    // SUBJ_ACT_1_PL, from IMP_ACT_1_PL.
    relation!(SUBJ_ACT_1_PL, [IMP_ACT_1_PL], [], none, true, None),
    // SUBJ_ACT_2_SG, from SUBJ_MID_2_SG.
    relation!(SUBJ_ACT_2_SG, [SUBJ_MID_2_SG], [("~से", "~ः")], rules {
        "" => [0 524],
    } listed {}, true, None),
    // SUBJ_ACT_2_DU, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_2_DU, [SUBJ_ACT_2_SG], [("~ः", "~थः")], rules {
        "" => [0 580],
    } listed {}, true, None),
    // SUBJ_ACT_2_PL, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_2_PL, [SUBJ_ACT_2_SG], [("~ः", "~थ")], rules {
        "" => [0 580],
    } listed {}, true, None),
    // SUBJ_ACT_3_SG, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_SG, [SUBJ_ACT_2_SG], [("~ः", "~त्")], rules {
        "" => [0 580],
    } listed {}, true, None),
    // SUBJ_ACT_3_DU, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_DU, [SUBJ_ACT_2_SG], [("~ः", "~तः")], rules {
        "" => [0 580],
    } listed {}, true, None),
    // SUBJ_ACT_3_PL, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_PL, [SUBJ_ACT_2_SG], [("~ः", "~न्")], rules {
        "" => [0 580],
    } listed {}, true, None),
    // SUBJ_MID_1_SG, from IMP_MID_1_SG.
    relation!(SUBJ_MID_1_SG, [IMP_MID_1_SG], [], none, true, None),
    // SUBJ_MID_1_DU, from IMP_MID_1_DU.
    relation!(SUBJ_MID_1_DU, [IMP_MID_1_DU], [], none, true, None),
    // SUBJ_MID_1_PL, from IMP_MID_1_PL.
    relation!(SUBJ_MID_1_PL, [IMP_MID_1_PL], [], none, true, None),
    // SUBJ_MID_2_SG, from IMP_MID_1_SG.
    relation!(SUBJ_MID_2_SG, [IMP_MID_1_SG], [("~ै", "~से"), ("~ै", "~ाBे")], rules {
        "" => [1 597, 0 72],
        "नजै" => [0 3],
        "नदै" => [0 3],
        "यै" => [1 299, 0 6],
        "्षयै" => [0 2, 1 1],
        "वै" => [0 22, 1 18],
        "णवै" => [0 8],
        "नवै" => [0 9],
        "ेहै" => [0 3, 1 1],
    } listed {
        0 => [
            "असै", "आक्षयै", "इनधै", "ईडै", "उच्छ्वस्यै", "कृणतै", "क्षयै", "चिकयै", "तकै",
            "दिदेशै", "देहै", "दोहै", "द्वेषै", "नेनेजै", "पिनषै", "पृणचै", "बिभयै", "मार्जै",
            "रिणचै", "रुणधै", "रेहै", "लेहै", "वचै", "शयै", "शासै", "शिनषै", "हनै", "हिनसै",
        ],
        1 => [
            "शयै", "हनै",
        ],
    }, true, None),
    // SUBJ_MID_2_DU, from IMP_MID_1_SG.
    relation!(SUBJ_MID_2_DU, [IMP_MID_1_SG], [("~", "~थे")], rules {
        "" => [0 669],
    } listed {}, true, None),
    // SUBJ_MID_2_PL, from OPT_MID_1_SG.
    relation!(SUBJ_MID_2_PL, [OPT_MID_1_SG], [("~ुर्वीय", "~रवध्वे"), ("~ञ्चीय", "~Aचध्वे"), ("~ञ्जीय", "~Aजध्वे"), ("~ंBीय", "~ABध्वे"), ("~ि~ीय", "~े~ध्वे"), ("~ियीय", "~यध्वे"), ("~ुवीय", "~वध्वे"), ("~्दीय", "~दB्वे"), ("~्यीय", "~यध्वे"), ("~्रीय", "~रध्वे"), ("~्वीय", "~वध्वे"), ("~ीय", "~ध्वे"), ("~ीय", "~ाध्वे"), ("~ेय", "~ाध्वे"), ("~ेय", "~ाध्वै"), ("~ैय", "~ाध्वै")], rules {
        "" => [14 566, 12 23, 11 13, 10 12, 6 8, 13 6, 4 5, 2 4, 7 3, 9 3, 0 2, 1 2, 3 2, 5 2, 8 2, 15 2],
        "ीय" => [12 23, 11 13, 10 12, 6 8, 4 5, 2 4, 7 3, 9 3, 0 2, 1 2, 3 2, 5 2, 8 2],
        "चीय" => [1 2, 11 1],
        "जीय" => [2 4, 4 1, 11 1],
        "णीय" => [12 11],
        "दीय" => [7 3, 12 2, 11 1],
        "नीय" => [12 7, 11 1],
        "यीय" => [5 2, 8 2, 11 1],
        "रीय" => [9 3],
        "वीय" => [10 12, 6 8, 0 2],
        "ुवीय" => [6 8],
        "्वीय" => [10 12, 0 2],
        "षीय" => [3 2, 11 1],
        "सीय" => [11 3],
        "हीय" => [4 3],
        "ेय" => [14 566, 13 6],
        "ैय" => [15 2],
    } listed {
        4 => [
            "दिदिशीय",
        ],
        11 => [
            "ईडीय",
        ],
    }, false, None),
    // SUBJ_MID_3_SG, from SUBJ_MID_2_SG.
    relation!(SUBJ_MID_3_SG, [SUBJ_MID_2_SG], [("~से", "~ते")], rules {
        "" => [0 669],
    } listed {}, true, None),
    // SUBJ_MID_3_DU, from IMP_MID_1_SG.
    relation!(SUBJ_MID_3_DU, [IMP_MID_1_SG], [("~", "~ते")], rules {
        "" => [0 669],
    } listed {}, true, None),
    // SUBJ_MID_3_PL, from IMP_MID_1_SG.
    relation!(SUBJ_MID_3_PL, [IMP_MID_1_SG], [("~ै", "~न्त"), ("~ै", "~ान्त")], rules {
        "" => [0 638, 1 31],
        "णै" => [1 11, 0 2],
        "ददै" => [1 2],
        "दधै" => [1 2],
        "नै" => [0 7, 1 7],
        "यै" => [0 303, 1 2],
        "षै" => [0 47],
    } listed {}, true, None),
    // IMPERFECT_ACT_1_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_2_SG], [("~ध~क्", "~द~हम्"), ("~क्", "~चम्"), ("~क्", "~जम्"), ("~ट्", "~Bम्"), ("~ट्", "~हम्"), ("~त्", "~दम्"), ("~ीः", "~म्"), ("~ेः", "~यम्"), ("~ोः", "~वम्"), ("~ौः", "~वम्"), ("~ः", "~म्"), ("~ः", "~रम्"), ("~ः", "~सम्"), ("~्", "~म्")], rules {
        "" => [10 465, 8 23, 6 8, 2 7, 11 7, 5 5, 7 5, 1 4, 3 4, 12 4, 4 3, 9 3, 13 3, 0 2],
        "ः" => [10 465, 8 23, 6 8, 11 7, 7 5, 12 4, 9 3],
        "यः" => [10 209, 11 1],
        "षः" => [10 37],
        "ीः" => [6 8],
        "ेः" => [7 5],
        "ोः" => [8 23],
        "ौः" => [9 3],
        "्" => [2 7, 5 5, 1 4, 3 4, 4 3, 13 3, 0 2],
        "क्" => [2 7, 1 4, 0 2, 13 1],
        "ट्" => [3 4, 4 3],
        "त्" => [5 5, 13 1],
    } listed {
        0 => [
            "अधेक्", "अधोक्",
        ],
        1 => [
            "अपृणक्", "अरिणक्",
        ],
        4 => [
            "अतृणेट्", "अरेट्", "अलेट्",
        ],
        12 => [
            "अबभः",
        ],
        13 => [
            "अकृणत्",
        ],
    }, true, None),
    // IMPERFECT_ACT_1_DU, from IMPERFECT_MID_1_DU.
    relation!(IMPERFECT_ACT_1_DU, [IMPERFECT_MID_1_DU], [("~हि", "~")], rules {
        "" => [0 497],
    } listed {}, true, None),
    // IMPERFECT_ACT_1_PL, from IMPERFECT_ACT_1_DU.
    relation!(IMPERFECT_ACT_1_PL, [IMPERFECT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 554],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_PL], [("~ङ्क्त", "~Aक्"), ("~न्त्त", "~Aत्"), ("~ंB्ट", "~Aट्"), ("~धत्त", "~दBाः"), ("~िB्ट", "~ेट्"), ("~ुरुत", "~रोः"), ("~्त्त", "~त्"), ("~Aुत", "~नोः"), ("~त्त", "~दाः"), ("~ब्ध", "~भः"), ("~ि~त", "~े~"), ("~ित", "~ीः"), ("~ित", "~ेः"), ("~ीढ", "~ेट्"), ("~ीत", "~ाः"), ("~ीत", "~ेः"), ("~ुत", "~ोः"), ("~ुत", "~ौः"), ("~ूत", "~वीः"), ("~ृत", "~ः"), ("~्ढ", "~ेट्"), ("~्त", "~ीः"), ("~त", "~"), ("~त", "~A्"), ("~त", "~ः")], rules {
        "" => [24 441, 14 20, 16 18, 0 7, 19 6, 4 3, 6 3, 10 3, 11 3, 15 3, 17 3, 1 2, 2 2, 3 2, 5 2, 7 2, 8 2, 12 2, 18 2, 21 2, 22 2, 23 2, 9 1, 13 1, 20 1],
        "ट" => [4 3, 2 2],
        "जत" => [24 18],
        "दत" => [24 15],
        "यत" => [24 209],
        "रत" => [24 21],
        "षत" => [24 37],
        "ित" => [11 3, 12 2],
        "ीत" => [14 20, 15 3],
        "ुत" => [16 18, 17 3, 5 2, 7 2],
        "ूत" => [18 2],
        "ृत" => [19 6],
        "्त" => [0 7, 6 3, 10 3, 1 2, 3 2, 8 2, 21 2, 22 2],
        "क्त" => [0 7, 22 2, 10 1],
        "्त्त" => [6 3, 1 2],
    } listed {
        1 => [
            "अकृन्त्त", "अच्छृन्त्त",
        ],
        3 => [
            "अधत्त", "अश्रद्धत्त",
        ],
        5 => [
            "अकुरुत",
        ],
        8 => [
            "अदत्त", "सम्प्रादत्त",
        ],
        10 => [
            "अनेनिक्त", "अवित्त", "अवेवित्त",
        ],
        12 => [
            "अक्षित", "अचिकित",
        ],
        15 => [
            "अजिह्रीत", "अबिभीत", "अवीत",
        ],
        18 => [
            "अबोभूत", "अब्रूत",
        ],
        21 => [
            "अपापत्त", "आस्त",
        ],
        23 => [
            "अगत", "अहत",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_MID_2_SG.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_MID_2_SG], [("~ठाः", "~टम्"), ("~थाः", "~तम्"), ("~ाः", "~म्")], rules {
        "" => [1 487, 0 5, 2 5],
        "ठाः" => [0 5],
        "थाः" => [1 487],
        "धाः" => [2 3],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_2_DU], [("~म्", "~")], rules {
        "" => [0 554],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~ः", "~त्"), ("~", "~")], rules {
        "" => [0 508, 1 46],
        "ः" => [0 508, 1 10],
        "्" => [1 36],
    } listed {
        1 => [
            "अबभः",
        ],
    }, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~म्", "~ाम्")], rules {
        "" => [0 554],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_DU.
    relation!(IMPERFECT_ACT_3_PL, [IMPERFECT_ACT_1_DU], [("~A्व", "~न्वन्"), ("~ाव", "~न्"), ("~ाव", "~ुः"), ("~िव", "~A्"), ("~ीव", "~A्"), ("~ीव", "~ुः"), ("~ुव", "~वुः"), ("~ृव", "~रुः"), ("~्व", "~न्"), ("~्व", "~ुः"), ("~", "~न्")], rules {
        "" => [1 432, 8 33, 10 22, 4 18, 9 12, 2 7, 3 4, 7 4, 0 2, 5 2, 6 2],
        "ाव" => [1 432, 2 7],
        "िव" => [3 4],
        "ीव" => [4 18, 5 2],
        "ुव" => [10 11, 6 2],
        "ृव" => [7 4],
        "्व" => [8 33, 9 12, 10 11, 0 2],
        "ण्व" => [0 2, 10 2],
        "न्व" => [10 7],
    } listed {
        2 => [
            "आयाव",
        ],
        6 => [
            "अजुहुव", "अरोरुव",
        ],
        9 => [
            "अतक्ष्व", "अदद्व", "अदध्व", "अदिदिश्व", "अनेनिज्व", "अपापत्व", "अबप्स्व", "अविष्व",
            "अवेविद्व", "अवेविष्व", "अश्रद्दध्व", "सम्प्रादद्व",
        ],
        10 => [
            "अकुर्व",
        ],
    }, true, None),
    // IMPERFECT_MID_1_SG, from IMPERFECT_MID_3_PL.
    relation!(IMPERFECT_MID_1_SG, [IMPERFECT_MID_3_PL], [("~न्त", "~े"), ("~ात", "~े"), ("~त", "~ि")], rules {
        "" => [0 520, 2 92, 1 6],
        "चत" => [2 3],
        "जत" => [2 9],
        "णत" => [2 10],
        "दत" => [2 9],
        "धत" => [2 4],
        "नत" => [2 8],
        "यत" => [2 3],
        "रत" => [2 4],
        "वत" => [2 21],
        "षत" => [2 4],
        "सत" => [2 5],
        "हत" => [2 5],
        "ात" => [1 6],
        "्त" => [0 520],
    } listed {}, true, None),
    // IMPERFECT_MID_1_DU, from IND_MID_1_DU.
    relation!(IMPERFECT_MID_1_DU, [IND_MID_1_DU], [("उत्~े", "उद~ि"), ("उल्~े", "उद~ि"), ("सम्~े", "सम~ि"), ("~ि~े", "~्य~ि"), ("ई~े", "ऐ~ि"), ("उ~े", "औ~ि"), ("~े", "~ि"), ("~े", "अच्~ि"), ("~े", "अ‹~ि")], rules {
        "" => [8 571, 6 12, 4 6, 3 3, 7 3, 0 2, 1 2, 2 2, 5 2],
        "द्वहे" => [8 5, 7 2],
    } listed {
        6 => [
            "आस्वहे",
        ],
        7 => [
            "छृन्द्वहे",
        ],
    }, true, None),
    // IMPERFECT_MID_1_PL, from IMPERFECT_MID_1_DU.
    relation!(IMPERFECT_MID_1_PL, [IMPERFECT_MID_1_DU], [("~वहि", "~महि")], rules {
        "" => [0 620],
    } listed {}, true, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_MID_2_PL.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_MID_2_PL], [("~ण्ड्ढ्वम्", "~ंB्ठाः"), ("~ग्ध्वम्", "~क्थाः"), ("~ड्ढ्वम्", "~ष्ठाः"), ("~द्B्वम्", "~त्थाः"), ("~द्B्वम्", "~स्थाः"), ("अध~्वम्", "अद~ाः"), ("~ध्वम्", "~थाः"), ("~्वम्", "~ाः")], rules {
        "" => [6 578, 1 12, 3 11, 2 4, 4 4, 7 3, 0 2, 5 2],
        "ढ्वम्" => [2 4, 0 2, 7 1],
        "यध्वम्" => [6 262],
        "्ध्वम्" => [1 12, 3 11, 4 4, 5 2, 7 2, 6 1],
        "ग्ध्वम्" => [1 12, 5 2],
        "द्ध्वम्" => [3 11, 4 4, 7 2],
    } listed {
        0 => [
            "अपिण्ड्ढ्वम्", "अशिण्ड्ढ्वम्",
        ],
        3 => [
            "अधद्ध्वम्", "आद्ध्वम्",
        ],
        4 => [
            "अवद्ध्वम्", "अशाद्ध्वम्", "आद्ध्वम्",
        ],
        7 => [
            "अरुन्द्ध्वम्", "ऐन्द्ध्वम्",
        ],
    }, true, None),
    // IMPERFECT_MID_2_DU, from IMP_MID_2_DU.
    relation!(IMPERFECT_MID_2_DU, [IMP_MID_2_DU], [("~A्वाथाम्", "अ~न्वाथाम्"), ("उत्~", "उद~"), ("उल्~", "उद~"), ("सम्~", "सम~"), ("~ि~", "~्य~"), ("ई~", "ऐ~"), ("उ~", "औ~"), ("~", "~"), ("~", "अच्~"), ("~", "अ‹~")], rules {
        "" => [9 570, 7 12, 5 6, 4 3, 8 3, 0 2, 1 2, 2 2, 3 2, 6 2],
    } listed {
        7 => [
            "आसाथाम्",
        ],
        8 => [
            "छृन्दाथाम्",
        ],
    }, true, None),
    // IMPERFECT_MID_2_PL, from IMP_MID_2_PL.
    relation!(IMPERFECT_MID_2_PL, [IMP_MID_2_PL], [("उत्~", "उद~"), ("उल्~", "उद~"), ("सम्~", "सम~"), ("~ि~", "~्य~"), ("ई~", "ऐ~"), ("उ~", "औ~"), ("~", "~"), ("~", "अच्~"), ("~", "अ‹~")], rules {
        "" => [8 572, 6 12, 4 6, 3 3, 7 3, 0 2, 1 2, 2 2, 5 2],
    } listed {
        7 => [
            "छृन्द्ध्वम्",
        ],
    }, true, None),
    // IMPERFECT_MID_3_SG, from IMPERFECT_ACT_2_PL.
    relation!(
        IMPERFECT_MID_3_SG,
        [IMPERFECT_ACT_2_PL],
        [],
        none,
        true,
        None
    ),
    // IMPERFECT_MID_3_DU, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_DU, [IMPERFECT_MID_2_DU], [("~थाम्", "~ताम्")], rules {
        "" => [0 620],
    } listed {}, true, None),
    // IMPERFECT_MID_3_PL, from IND_MID_3_PL.
    relation!(IMPERFECT_MID_3_PL, [IND_MID_3_PL], [("~A्वते", "अ~न्वत"), ("उत्~े", "उद~"), ("उल्~े", "उद~"), ("सम्~े", "सम~"), ("ई~े", "ऐ~"), ("उ~े", "औ~"), ("~े", "~"), ("~े", "अच्~"), ("~े", "अ‹~")], rules {
        "" => [8 570, 6 12, 4 6, 7 3, 0 2, 1 2, 2 2, 3 2, 5 2],
        "दते" => [8 6, 7 2],
        "्वते" => [8 10, 0 2],
    } listed {
        6 => [
            "आसते",
        ],
        7 => [
            "छृन्दते",
        ],
    }, true, None),
    // FUTURE_ACT_1_SG, from IND_ACT_2_SG.
    relation!(FUTURE_ACT_1_SG, [IND_ACT_2_SG], [("~सि", "~िB्यामि"), ("~ि", "~्यामि")], rules {
        "" => [0 123, 1 2],
        "षि" => [1 2],
    } listed {}, true, None),
    // FUTURE_ACT_1_DU, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_1_DU, [FUTURE_ACT_1_SG], [("~मि", "~वः")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_ACT_1_PL, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_1_PL, [FUTURE_ACT_1_SG], [("~ि", "~ः")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_ACT_2_SG, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_2_SG, [FUTURE_ACT_1_SG], [("~ामि", "~सि")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_ACT_2_DU, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_2_DU, [FUTURE_ACT_1_SG], [("~ामि", "~थः")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_ACT_2_PL, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_2_PL, [FUTURE_ACT_1_SG], [("~ामि", "~थ")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_ACT_3_SG, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_3_SG, [FUTURE_ACT_1_SG], [("~ामि", "~ति")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_ACT_3_DU, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_3_DU, [FUTURE_ACT_1_SG], [("~ामि", "~तः")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_ACT_3_PL, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_3_PL, [FUTURE_ACT_1_SG], [("~ामि", "~न्ति")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_MID_1_SG, from FUTURE_ACT_1_SG.
    relation!(FUTURE_MID_1_SG, [FUTURE_ACT_1_SG], [("~ामि", "~े")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // FUTURE_MID_1_DU, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_1_DU, [FUTURE_MID_1_SG], [("~े", "~ावहे")], rules {
        "" => [0 174],
    } listed {}, true, None),
    // FUTURE_MID_1_PL, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_1_PL, [FUTURE_MID_1_SG], [("~े", "~ामहे")], rules {
        "" => [0 174],
    } listed {}, true, None),
    // FUTURE_MID_2_SG, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_2_SG, [FUTURE_MID_1_SG], [("~े", "~से")], rules {
        "" => [0 174],
    } listed {}, true, None),
    // FUTURE_MID_2_DU, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_2_DU, [FUTURE_MID_1_SG], [("~", "~थे")], rules {
        "" => [0 174],
    } listed {}, true, None),
    // FUTURE_MID_2_PL, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_2_PL, [FUTURE_MID_1_SG], [("~े", "~ध्वे")], rules {
        "" => [0 174],
    } listed {}, true, None),
    // FUTURE_MID_3_SG, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_3_SG, [FUTURE_MID_1_SG], [("~े", "~ते")], rules {
        "" => [0 174],
    } listed {}, true, None),
    // FUTURE_MID_3_DU, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_3_DU, [FUTURE_MID_1_SG], [("~", "~ते")], rules {
        "" => [0 174],
    } listed {}, true, None),
    // FUTURE_MID_3_PL, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_3_PL, [FUTURE_MID_1_SG], [("~े", "~न्ते")], rules {
        "" => [0 174],
    } listed {}, true, None),
    // CONDITIONAL_ACT_1_SG, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_ACT_1_SG, [CONDITIONAL_MID_1_SG], [("~े", "~म्")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_ACT_1_DU, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_1_DU, [CONDITIONAL_ACT_1_SG], [("~म्", "~ाव")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // CONDITIONAL_ACT_1_PL, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_1_PL, [CONDITIONAL_ACT_1_SG], [("~म्", "~ाम")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // CONDITIONAL_ACT_2_SG, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_2_SG, [CONDITIONAL_ACT_1_SG], [("~म्", "~ः")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // CONDITIONAL_ACT_2_DU, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_2_DU, [CONDITIONAL_ACT_1_SG], [("~म्", "~तम्")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // CONDITIONAL_ACT_2_PL, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_2_PL, [CONDITIONAL_ACT_1_SG], [("~म्", "~त")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // CONDITIONAL_ACT_3_SG, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_3_SG, [CONDITIONAL_ACT_1_SG], [("~म्", "~त्")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // CONDITIONAL_ACT_3_DU, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_3_DU, [CONDITIONAL_ACT_1_SG], [("~म्", "~ताम्")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // CONDITIONAL_ACT_3_PL, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_3_PL, [CONDITIONAL_ACT_1_SG], [("~म्", "~न्")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // CONDITIONAL_MID_1_SG, from FUTURE_MID_1_SG.
    relation!(CONDITIONAL_MID_1_SG, [FUTURE_MID_1_SG], [("~", "अ‹~")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // CONDITIONAL_MID_1_DU, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_1_DU, [CONDITIONAL_MID_1_SG], [("~े", "~ावहि")], rules {
        "" => [0 170],
    } listed {}, true, None),
    // CONDITIONAL_MID_1_PL, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_1_PL, [CONDITIONAL_MID_1_SG], [("~े", "~ामहि")], rules {
        "" => [0 170],
    } listed {}, true, None),
    // CONDITIONAL_MID_2_SG, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_2_SG, [CONDITIONAL_MID_1_SG], [("~े", "~थाः")], rules {
        "" => [0 170],
    } listed {}, true, None),
    // CONDITIONAL_MID_2_DU, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_2_DU, [CONDITIONAL_MID_1_SG], [("~", "~थाम्")], rules {
        "" => [0 170],
    } listed {}, true, None),
    // CONDITIONAL_MID_2_PL, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_2_PL, [CONDITIONAL_MID_1_SG], [("~े", "~ध्वम्")], rules {
        "" => [0 170],
    } listed {}, true, None),
    // CONDITIONAL_MID_3_SG, from CONDITIONAL_ACT_2_PL.
    relation!(
        CONDITIONAL_MID_3_SG,
        [CONDITIONAL_ACT_2_PL],
        [],
        none,
        true,
        None
    ),
    // CONDITIONAL_MID_3_DU, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_3_DU, [CONDITIONAL_MID_1_SG], [("~", "~ताम्")], rules {
        "" => [0 170],
    } listed {}, true, None),
    // CONDITIONAL_MID_3_PL, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_3_PL, [CONDITIONAL_MID_1_SG], [("~े", "~न्त")], rules {
        "" => [0 170],
    } listed {}, true, None),
    // PERFECT_ACT_1_SG, from IND_ACT_3_SG.
    relation!(PERFECT_ACT_1_SG, [IND_ACT_3_SG], [("~गच्छति", "~जगम"), ("~ढि", "लि~ह"), ("~ति", "~ामाB"), ("~ति", "च~")], rules {
        "" => [2 112, 3 4, 0 2, 1 1],
        "छति" => [0 2],
        "यति" => [2 112],
    } listed {
        0 => [
            "अधिगच्छति", "अवगच्छति",
        ],
    }, true, None),
    // PERFECT_ACT_1_DU, from PERFECT_ACT_2_PL.
    relation!(PERFECT_ACT_1_DU, [PERFECT_ACT_2_PL], [("~्र", "~ृव"), ("~", "~"), ("~", "~िव")], rules {
        "" => [2 212, 1 5, 0 4],
        "र" => [2 9, 0 4],
        "व" => [1 5, 2 5],
        "स" => [2 114],
    } listed {
        0 => [
            "जघ्र",
        ],
    }, true, None),
    // PERFECT_ACT_1_PL, from PERFECT_ACT_1_DU.
    relation!(PERFECT_ACT_1_PL, [PERFECT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 222],
    } listed {}, true, None),
    // PERFECT_ACT_2_SG, from PERFECT_ACT_3_SG.
    relation!(PERFECT_ACT_2_SG, [PERFECT_ACT_3_SG], [("~ाA", "~A्थ"), ("~ाB", "~स्थ"), ("~ात", "~त्थ"), ("~ाद", "~त्थ"), ("~ाप", "~प्थ"), ("~ाम", "~A्थ"), ("~ाय", "~ेथ"), ("~ार", "~र्थ"), ("~ाव", "~ोथ"), ("~ौ", "~ाथ"), ("~", "~िथ")], rules {
        "" => [10 161, 7 10, 6 7, 8 7, 5 6, 9 6, 0 4, 3 3, 1 2, 2 2, 4 2],
        "त" => [10 3, 2 2],
        "द" => [10 6, 3 3],
        "न" => [0 4],
        "प" => [4 2, 10 2],
        "म" => [5 6],
        "य" => [6 7],
        "र" => [7 10, 10 1],
        "ार" => [7 10],
        "व" => [8 7, 10 2],
        "ाव" => [8 7],
        "स" => [10 114, 1 2],
        "ह" => [10 8],
        "ौ" => [9 6],
    } listed {
        2 => [
            "पपात",
        ],
    }, true, None),
    // PERFECT_ACT_2_DU, from PERFECT_ACT_2_PL.
    relation!(PERFECT_ACT_2_DU, [PERFECT_ACT_2_PL], [("~", "~थुः")], rules {
        "" => [0 222],
    } listed {}, true, None),
    // PERFECT_ACT_2_PL, from PERFECT_ACT_3_SG.
    relation!(PERFECT_ACT_2_PL, [PERFECT_ACT_3_SG], [("~चार", "~ेर"), ("~र्च", "~ृच"), ("~र्त", "~ृत"), ("~र्ह", "~ृह"), ("उवा~", "ऊ~"), ("~ाA", "~्A"), ("~ाम", "~्म"), ("~ाय", "~्य"), ("~ार", "~्र"), ("~ाव", "~ुव"), ("~ेद", "~िद"), ("~ोB", "~ुB"), ("~ोच", "~ुच"), ("~ोध", "~ुध"), ("~ोह", "~ुह"), ("~ौ", "~"), ("~", "~")], rules {
        "" => [16 129, 8 8, 9 7, 15 6, 7 5, 4 4, 2 3, 6 3, 10 3, 14 3, 0 2, 1 2, 3 2, 5 2, 11 2, 12 2, 13 2],
        "च" => [1 2, 12 2, 4 1],
        "त" => [2 3],
        "द" => [10 3, 16 3, 4 1],
        "ध" => [13 2, 16 1],
        "न" => [5 2],
        "म" => [6 3],
        "य" => [7 5],
        "र" => [8 8, 0 2, 16 1],
        "व" => [9 7, 16 3],
        "ाव" => [9 7],
        "ष" => [16 3, 11 2],
        "स" => [16 114],
        "ह" => [14 3, 3 2, 16 2, 4 1],
        "ोह" => [14 3],
        "ौ" => [15 6],
    } listed {}, false, None),
    // PERFECT_ACT_3_SG, from PERFECT_ACT_1_SG.
    relation!(PERFECT_ACT_3_SG, [PERFECT_ACT_1_SG], [("~ज", "~ाज"), ("~त", "~ात"), ("~द", "~ाद"), ("~न", "~ाA"), ("~प", "~ाप"), ("~म", "~ाम"), ("~य", "~ाय"), ("~र", "~ार"), ("~व", "~ाव"), ("~स", "~ाB"), ("~ह", "~ाह"), ("~", "~")], rules {
        "" => [11 170, 7 10, 6 7, 8 7, 5 6, 3 5, 2 3, 4 3, 0 2, 1 2, 9 2, 10 2],
        "ज" => [11 3, 0 2],
        "त" => [11 3, 1 2],
        "द" => [11 7, 2 3],
        "न" => [3 5],
        "प" => [4 3, 11 2],
        "म" => [5 6],
        "य" => [6 7],
        "र" => [7 10, 11 1],
        "व" => [8 7, 11 3],
        "स" => [11 114, 9 2],
        "ह" => [11 8, 10 2],
    } listed {
        1 => [
            "पपत",
        ],
        11 => [
            "आव",
        ],
    }, true, None),
    // PERFECT_ACT_3_DU, from PERFECT_ACT_2_PL.
    relation!(PERFECT_ACT_3_DU, [PERFECT_ACT_2_PL], [("~", "~तुः")], rules {
        "" => [0 222],
    } listed {}, true, None),
    // PERFECT_ACT_3_PL, from PERFECT_ACT_2_PL.
    relation!(PERFECT_ACT_3_PL, [PERFECT_ACT_2_PL], [("~", "~ुः")], rules {
        "" => [0 222],
    } listed {}, true, None),
    // PERFECT_MID_1_SG, from PERFECT_ACT_2_PL.
    relation!(PERFECT_MID_1_SG, [PERFECT_ACT_2_PL], [("~माB", "~ंचक्रे"), ("~", "~े")], rules {
        "" => [0 111, 1 97],
        "च" => [1 8],
        "ज" => [1 5],
        "द" => [1 11],
        "ध" => [1 4],
        "प" => [1 6],
        "म" => [1 6],
        "य" => [1 5],
        "र" => [1 11],
        "व" => [1 8],
        "श" => [1 4],
        "ष" => [1 7],
        "स" => [0 111, 1 2],
        "ह" => [1 9],
    } listed {}, true, None),
    // PERFECT_MID_1_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_1_DU, [PERFECT_MID_1_SG], [("~्रे", "~ृवहे"), ("~े", "~हे"), ("~े", "~िवहे")], rules {
        "" => [0 114, 2 96, 1 5],
        "चे" => [2 8],
        "जे" => [2 5],
        "दे" => [2 10],
        "पे" => [2 6],
        "मे" => [2 7],
        "ये" => [2 6],
        "रे" => [0 114, 2 8],
        "क्रे" => [0 112],
        "वे" => [1 5, 2 3],
        "शे" => [2 5],
        "षे" => [2 8],
        "हे" => [2 9],
    } listed {
        2 => [
            "आवे",
        ],
    }, true, None),
    // PERFECT_MID_1_PL, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_1_PL, [PERFECT_MID_1_DU], [("~वहे", "~महे")], rules {
        "" => [0 216],
    } listed {}, true, None),
    // PERFECT_MID_2_SG, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_2_SG, [PERFECT_MID_1_DU], [("~वहे", "~षे")], rules {
        "" => [0 215],
    } listed {}, true, None),
    // PERFECT_MID_2_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_2_DU, [PERFECT_MID_1_SG], [("~े", "~ाथे")], rules {
        "" => [0 216],
    } listed {}, true, None),
    // PERFECT_MID_2_PL, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_2_PL, [PERFECT_MID_1_DU], [("~वहे", "~ध्वे")], rules {
        "" => [0 216],
    } listed {}, true, None),
    // PERFECT_MID_3_SG, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_SG, [PERFECT_MID_1_SG], [], none, true, None),
    // PERFECT_MID_3_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_DU, [PERFECT_MID_1_SG], [("~े", "~ाते")], rules {
        "" => [0 216],
    } listed {}, true, None),
    // PERFECT_MID_3_PL, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_PL, [PERFECT_MID_1_SG], [("~े", "~िरे")], rules {
        "" => [0 216],
    } listed {}, true, None),
    // AORIST_ACT_1_SG, from AORIST_ACT_1_DU.
    relation!(AORIST_ACT_1_SG, [AORIST_ACT_1_DU], [("~ाव", "~म्"), ("~ेव", "~यम्"), ("~्व", "~म्"), ("~व", "~म्")], rules {
        "" => [2 66, 0 24, 3 5, 1 3],
        "ाव" => [0 24, 3 5],
        "ेव" => [1 3],
        "्व" => [2 66],
    } listed {}, false, None),
    // AORIST_ACT_1_DU, from AORIST_MID_1_DU.
    relation!(AORIST_ACT_1_DU, [AORIST_MID_1_DU], [("~ृक्B्वहि", "~्राक्B्व"), ("~ृष्वहि", "~ार्B्व"), ("~िवहि", "~ाव"), ("~ृवहि", "~र्व"), ("~हि", "~")], rules {
        "" => [4 37, 0 3, 1 2, 2 2, 3 2],
        "्ष्वहि" => [0 3],
    } listed {}, false, None),
    // AORIST_ACT_1_PL, from AORIST_ACT_1_DU.
    relation!(AORIST_ACT_1_PL, [AORIST_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 101],
    } listed {}, true, None),
    // AORIST_ACT_2_SG, from AORIST_ACT_2_PL.
    relation!(AORIST_ACT_2_SG, [AORIST_ACT_2_PL], [("~िB्ट", "~ीः"), ("~द्B", "~त्"), ("~ष्ट", "~क्Bीः"), ("~्ट", "~ीः"), ("~्त", "~ीः"), ("~ढ", "~क्Bीः"), ("~त", "~"), ("~त", "~Bीः"), ("~त", "~ः")], rules {
        "" => [8 34, 0 18, 6 12, 3 11, 7 6, 2 4, 4 4, 1 2, 5 1],
        "ट" => [0 18, 3 11, 2 4],
        "ाष्ट" => [2 4],
        "िष्ट" => [0 18],
        "ैष्ट" => [3 5],
        "त" => [8 34, 6 12, 7 6, 4 4],
        "्त" => [6 12, 7 6, 4 4],
        "स्त" => [4 4],
        "ध" => [1 2],
    } listed {}, false, None),
    // AORIST_ACT_2_DU, from AORIST_ACT_1_DU.
    relation!(AORIST_ACT_2_DU, [AORIST_ACT_1_DU], [("~क्B्व", "~ष्टम्"), ("~B्व", "~तम्"), ("~ज्व", "~क्तम्"), ("~द्व", "~त्तम्"), ("~ध्व", "~द्Bम्"), ("~श्व", "~ष्टम्"), ("~ाव", "~तम्"), ("~व", "~टम्"), ("~व", "~तम्")], rules {
        "" => [7 31, 6 24, 8 20, 1 8, 0 4, 2 3, 3 3, 4 2, 5 2],
        "ाव" => [6 24, 8 5],
        "ेव" => [8 3],
        "्व" => [7 31, 8 10, 1 8, 0 4, 2 3, 3 3, 4 2, 5 2],
        "ज्व" => [2 3],
        "द्व" => [3 3],
        "ध्व" => [4 2],
        "श्व" => [5 2],
        "ष्व" => [7 31, 1 6, 0 4],
        "िष्व" => [7 18],
        "्ष्व" => [1 6, 7 5, 0 4],
        "स्व" => [8 5, 1 2],
    } listed {
        8 => [
            "अभूव",
        ],
    }, true, None),
    // AORIST_ACT_2_PL, from AORIST_ACT_2_DU.
    relation!(AORIST_ACT_2_PL, [AORIST_ACT_2_DU], [("~म्", "~")], rules {
        "" => [0 101],
    } listed {}, true, None),
    // AORIST_ACT_3_SG, from AORIST_ACT_2_SG.
    relation!(AORIST_ACT_3_SG, [AORIST_ACT_2_SG], [("~ः", "~त्"), ("~", "~")], rules {
        "" => [0 81, 1 20],
        "ः" => [0 81, 1 3],
        "्" => [1 17],
    } listed {
        1 => [
            "अकः", "अघः",
        ],
    }, true, None),
    // AORIST_ACT_3_DU, from AORIST_ACT_2_DU.
    relation!(AORIST_ACT_3_DU, [AORIST_ACT_2_DU], [("~म्", "~ाम्")], rules {
        "" => [0 101],
    } listed {}, true, None),
    // AORIST_ACT_3_PL, from AORIST_ACT_1_DU.
    relation!(AORIST_ACT_3_PL, [AORIST_ACT_1_DU], [("~ेद्व", "~िदA्"), ("~ोज्व", "~ुजA्"), ("~र्व", "~्रन्"), ("~ाव", "~न्"), ("~ाव", "~ुः"), ("~ेव", "~्यA्"), ("~ोव", "~ुवन्"), ("~्व", "~ुः")], rules {
        "" => [7 51, 3 24, 4 5, 0 2, 1 2, 2 2, 5 2, 6 1],
        "ाव" => [3 24, 4 5],
        "ेव" => [5 2],
        "्व" => [7 51, 0 2, 1 2, 2 2],
        "ज्व" => [1 2],
        "द्व" => [0 2],
        "र्व" => [2 2],
        "ष्व" => [7 42],
    } listed {}, false, None),
    // AORIST_MID_1_SG, from CONDITIONAL_MID_1_SG.
    relation!(AORIST_MID_1_SG, [CONDITIONAL_MID_1_SG], [("~्ये", "~ि")], rules {
        "" => [0 17],
    } listed {}, true, None),
    // AORIST_MID_1_DU, from AORIST_MID_3_PL.
    relation!(AORIST_MID_1_DU, [AORIST_MID_3_PL], [("~न्त", "~ावहि"), ("~रन्", "~वहि"), ("~्Aत", "~A्वहि"), ("~्रत", "~ृवहि"), ("~त", "~्वहि")], rules {
        "" => [4 54, 0 18, 3 3, 2 2, 1 1],
        "नत" => [2 2, 4 1],
        "रत" => [3 3, 4 1],
        "षत" => [4 39],
        "्त" => [0 18],
    } listed {}, false, None),
    // AORIST_MID_1_PL, from AORIST_MID_1_DU.
    relation!(AORIST_MID_1_PL, [AORIST_MID_1_DU], [("~वहि", "~महि")], rules {
        "" => [0 81],
    } listed {}, true, None),
    // AORIST_MID_2_SG, from AORIST_MID_3_PL.
    relation!(AORIST_MID_2_SG, [AORIST_MID_3_PL], [("~क्Bत", "~ष्ठाः"), ("~न्त", "~थाः"), ("~रन्", "~थाः"), ("~्Aत", "~थाः"), ("~्रत", "~ृथाः"), ("~Bत", "~थाः"), ("~जत", "~क्थाः"), ("~त", "~िथाः"), ("~त", "~्ठाः"), ("~त", "~्थाः")], rules {
        "" => [8 30, 1 18, 5 5, 9 5, 0 4, 4 3, 6 3, 3 2, 7 2, 2 1],
        "जत" => [6 3],
        "नत" => [3 2, 9 1],
        "रत" => [4 3, 9 1],
        "षत" => [8 30, 0 4, 5 4],
        "िषत" => [8 23],
        "्षत" => [0 4, 5 4],
        "सत" => [9 3, 5 1],
        "्त" => [1 18],
    } listed {}, false, None),
    // AORIST_MID_2_DU, from AORIST_MID_1_SG.
    relation!(AORIST_MID_2_DU, [AORIST_MID_1_SG], [("~ि", "~ाथाम्"), ("~", "~थाम्")], rules {
        "" => [0 67, 1 14],
        "ि" => [0 67],
        "े" => [1 14],
    } listed {}, true, None),
    // AORIST_MID_2_PL, from AORIST_MID_3_PL.
    relation!(AORIST_MID_2_PL, [AORIST_MID_3_PL], [("~क्Bत", "~ग्ध्वम्"), ("~क्Bत", "~ड्ढ्वम्"), ("~त्Bत", "~द्B्वम्"), ("~ंसत", "~न्ध्वम्"), ("~न्त", "~ध्वम्"), ("~रन्", "~ध्वम्"), ("~्Aत", "~ध्वम्"), ("~्रत", "~ृध्वम्"), ("~जत", "~ग्ध्वम्"), ("~षत", "~ढ्वम्"), ("~त", "~िध्वम्"), ("~त", "~्ध्वम्")], rules {
        "" => [9 29, 4 18, 0 5, 1 4, 2 3, 3 3, 7 3, 8 3, 11 3, 6 2, 10 2, 5 1],
        "जत" => [8 3],
        "नत" => [6 2, 11 1],
        "रत" => [7 3, 11 1],
        "षत" => [9 29, 0 5, 1 4],
        "िषत" => [9 22],
        "्षत" => [0 5, 1 4],
        "सत" => [2 3, 3 3],
        "्त" => [4 18],
    } listed {}, false, None),
    // AORIST_MID_3_SG, from AORIST_MID_3_PL.
    relation!(AORIST_MID_3_SG, [AORIST_MID_3_PL], [("~क्Bत", "~ष्ट"), ("~न्त", "~त"), ("~रन्", "~त"), ("~्Aत", "~त"), ("~्रत", "~ृत"), ("~Bत", "~त"), ("~जत", "~क्त"), ("~त", "~ित"), ("~त", "~्ट"), ("~त", "~्त")], rules {
        "" => [8 30, 1 18, 5 5, 9 5, 0 4, 4 3, 6 3, 3 2, 7 2, 2 1],
        "जत" => [6 3],
        "नत" => [3 2, 9 1],
        "रत" => [4 3, 9 1],
        "षत" => [8 30, 0 4, 5 4],
        "िषत" => [8 23],
        "्षत" => [0 4, 5 4],
        "सत" => [9 3, 5 1],
        "्त" => [1 18],
    } listed {}, false, None),
    // AORIST_MID_3_DU, from AORIST_MID_2_DU.
    relation!(AORIST_MID_3_DU, [AORIST_MID_2_DU], [("~थाम्", "~ताम्")], rules {
        "" => [0 81],
    } listed {}, true, None),
    // AORIST_MID_3_PL, from AORIST_MID_1_SG.
    relation!(AORIST_MID_3_PL, [AORIST_MID_1_SG], [("~ि", "~त"), ("~ि", "~न्त"), ("~े", "~न्त")], rules {
        "" => [0 62, 2 14, 1 4],
        "ि" => [0 62, 1 4],
        "्षि" => [0 9, 1 4],
        "े" => [2 14],
    } listed {
        1 => [
            "अलिक्षि",
        ],
    }, true, None),
    // INFINITIVE, from FUTURE_ACT_1_SG.
    relation!(INFINITIVE, [FUTURE_ACT_1_SG], [("~िB्यामि", "~्तुम्"), ("~B्यामि", "~तुम्")], rules {
        "" => [1 124, 0 3],
    } listed {
        0 => [
            "कर्तिष्यामि", "घरिष्यामि",
        ],
    }, true, None),
    // GERUND, from IMP_MID_1_DU.
    relation!(GERUND, [IMP_MID_1_DU], [("~च्छावहै", "~त्वा"), ("~ावहै", "~ित्वा")], rules {
        "" => [1 120, 0 2],
        "छावहै" => [0 2],
    } listed {}, true, None),
    // PARTICIPLE_PRES_ACT, from OPT_MID_1_SG.
    relation!(PARTICIPLE_PRES_ACT, [OPT_MID_1_SG], [("~ीय", "~त्"), ("~ेय", "~त्"), ("~ेय", "~ात्"), ("~ैय", "~ात्")], rules {
        "" => [1 454, 0 83, 2 6, 3 2],
        "ीय" => [0 83],
        "ेय" => [1 454, 2 6],
        "ैय" => [3 2],
    } listed {}, true, None),
    // PARTICIPLE_PRES_MID, from IND_MID_1_SG.
    relation!(PARTICIPLE_PRES_MID, [IND_MID_1_SG], [("~े", "~माA"), ("~े", "~माण"), ("~े", "~मान"), ("~े", "~ाA"), ("~ै", "~ाA"), ("~ै", "~ामाA")], rules {
        "" => [0 582, 3 95, 4 6, 1 5, 2 5, 5 2],
        "े" => [0 582, 3 95, 1 5, 2 5],
        "ञ्जे" => [3 5, 0 1],
        "डे" => [0 2, 2 2, 3 1],
        "णे" => [3 11, 0 2],
        "ने" => [3 8, 0 7],
        "ये" => [0 300, 3 5, 1 3, 2 2],
        "षिये" => [3 2],
        "्रे" => [3 3],
        "वे" => [3 22, 0 16, 1 1],
        "्वे" => [3 14, 0 2],
        "िहे" => [3 4, 0 1],
        "ै" => [4 6, 5 2],
    } listed {
        0 => [
            "लिहे",
        ],
        3 => [
            "इन्धे", "ईडे", "दिदिशे", "दुहे", "द्विषे", "पिंषे", "मृजे", "रुन्धे", "लिहे", "शासे",
            "शिंषे", "हिंसे",
        ],
    }, false, None),
    // PARTICIPLE_FUT_ACT, from FUTURE_ACT_1_SG.
    relation!(PARTICIPLE_FUT_ACT, [FUTURE_ACT_1_SG], [("~ामि", "~त्")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // PARTICIPLE_FUT_MID, from FUTURE_MID_1_SG.
    relation!(PARTICIPLE_FUT_MID, [FUTURE_MID_1_SG], [("~े", "~माA")], rules {
        "" => [0 174],
    } listed {}, true, None),
    // PARTICIPLE_PERF_ACT, from PERFECT_ACT_2_PL.
    relation!(PARTICIPLE_PERF_ACT, [PERFECT_ACT_2_PL], [("~्म", "~A्वांB्"), ("~्य", "~ीवांB्"), ("~्र", "~ृवांB्"), ("~च", "~क्वांB्"), ("~ज", "~ग्वांB्"), ("~", "~ांB्"), ("~", "~िवांB्"), ("~", "~्वांB्")], rules {
        "" => [6 153, 7 37, 2 8, 5 7, 3 5, 1 4, 0 2, 4 2],
        "च" => [3 5, 6 3],
        "ज" => [4 2, 6 2, 7 1],
        "त" => [7 3, 6 1],
        "द" => [7 6, 6 5],
        "ध" => [7 4, 6 1],
        "म" => [6 4, 0 2],
        "य" => [1 4, 6 1],
        "र" => [2 8, 6 5],
        "्र" => [2 8, 6 1],
        "व" => [5 7, 6 2],
        "ुव" => [5 6],
        "ष" => [7 6, 6 3],
        "स" => [6 111, 7 2],
        "ह" => [7 7, 6 2],
    } listed {
        3 => [
            "रिरिच", "रुरुच", "शुशुच",
        ],
        4 => [
            "आनज", "युयुज",
        ],
        6 => [
            "आव", "ईष", "ऊष", "जक्ष", "देह", "पेत",
        ],
        7 => [
            "आनश", "चखाद", "चाकॢप", "नुनुद", "ममृज", "लिलिख", "ससन", "सुषुप",
        ],
    }, true, None),
    // PARTICIPLE_PERF_MID, from PERFECT_MID_1_SG.
    relation!(PARTICIPLE_PERF_MID, [PERFECT_MID_1_SG], [("~े", "~ाA")], rules {
        "" => [0 216],
    } listed {}, true, None),
];
