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
    relation!(IND_ACT_1_SG, [IND_ACT_2_SG], [("~ंसि", "~A्मि"), ("~क्षि", "~B्मि"), ("~क्षि", "~च्मि"), ("~क्षि", "~ज्मि"), ("~क्षि", "~श्मि"), ("~क्षि", "~ह्मि"), ("~त्सि", "~द्मि"), ("~षि", "~मि"), ("~सि", "~मि"), ("~सि", "~ामि"), ("~ि", "~्मि"), ("ध~क्षि", "द~ह्मि")], rules {
        "" => [9 483, 7 51, 8 39, 1 8, 6 7, 3 6, 2 4, 5 3, 0 2, 4 2, 10 2, 11 2],
        "षि" => [7 51, 1 8, 3 6, 2 4, 5 3, 4 2, 11 2, 10 1],
        "ोषि" => [7 24],
        "्षि" => [1 8, 7 8, 3 6, 2 4, 5 3, 4 2, 11 2, 10 1],
        "र्षि" => [7 7],
        "सि" => [9 483, 8 39, 6 7, 0 2, 10 1],
        "ंसि" => [0 2],
        "यसि" => [9 239],
        "षसि" => [9 39],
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
        10 => [
            "ताक्षि",
        ],
        11 => [
            "धेक्षि", "धोक्षि",
        ],
    }, false, None),
    // IND_ACT_1_DU, from IND_MID_1_DU.
    relation!(IND_ACT_1_DU, [IND_MID_1_DU], [("~हे", "~ः")], rules {
        "" => [0 551],
    } listed {}, true, None),
    // IND_ACT_1_PL, from IND_ACT_1_DU.
    relation!(IND_ACT_1_PL, [IND_ACT_1_DU], [("~वः", "~मः")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // IND_ACT_2_SG, from IND_ACT_3_SG.
    relation!(IND_ACT_2_SG, [IND_ACT_3_SG], [("~ढि", "~क्Bि"), ("~ति", "~Bि"), ("~ति", "~षि"), ("~ति", "~सि"), ("~न्ति", "~ंसि"), ("~ष्टि", "~क्Bि"), ("द~ग्धि", "ध~क्Bि")], rules {
        "" => [3 529, 1 60, 5 9, 2 3, 0 2, 4 2, 6 2],
        "टि" => [5 9],
        "ढि" => [0 2],
        "ति" => [3 529, 1 60, 2 3, 4 2],
        "यति" => [3 239],
        "षति" => [3 39],
        "ाति" => [3 34],
        "िति" => [1 5],
        "ीति" => [1 4],
        "ेति" => [1 6],
        "ोति" => [1 24],
        "ौति" => [2 2, 1 1],
        "्ति" => [1 20, 3 12, 4 2],
        "क्ति" => [1 13],
        "त्ति" => [3 8],
        "धि" => [6 2],
    } listed {}, true, None),
    // IND_ACT_2_DU, from IND_ACT_3_DU.
    relation!(IND_ACT_2_DU, [IND_ACT_3_DU], [("~", "~"), ("~टः", "~ठः"), ("~तः", "~थः")], rules {
        "" => [2 593, 1 10, 0 7],
        "टः" => [1 10],
        "ढः" => [0 2],
        "तः" => [2 593],
        "धः" => [0 4],
    } listed {}, true, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ः", "~")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // IND_ACT_3_DU, from IND_MID_3_SG.
    relation!(IND_ACT_3_DU, [IND_MID_3_SG], [("~े", "~ः")], rules {
        "" => [0 551],
    } listed {}, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~त्", "~न्ति"), ("~्", "~ि")], rules {
        "" => [0 582, 1 27],
        "रत्" => [0 26, 1 6],
        "्रत्" => [1 5, 0 1],
    } listed {
        0 => [
            "तक्षत्",
        ],
        1 => [
            "ईरत्", "चिक्यत्", "जिह्रियत्", "तक्षत्", "दिदिशत्", "नेनिजत्", "पापतत्", "बप्सत्",
            "बिभ्यत्", "बोभुवत्", "रोरुवत्", "विषत्", "वेविदत्", "वेविषत्",
        ],
    }, true, None),
    // IND_MID_1_SG, from IMP_MID_1_DU.
    relation!(IND_MID_1_SG, [IMP_MID_1_DU], [("~णचावहै", "~ञ्चे"), ("~दावहै", "~्दे"), ("~नजावहै", "~ञ्जे"), ("~नषावहै", "~ंBे"), ("~यावहै", "~िये"), ("~यावहै", "~्ये"), ("~रवावहै", "~ुर्वे"), ("~रावहै", "~्रे"), ("~वावहै", "~ुवे"), ("~वावहै", "~्वे"), ("~ावहै", "~े"), ("~ावहै", "~ै"), ("~ेहावहै", "~िहे")], rules {
        "" => [10 632, 9 12, 8 8, 11 8, 1 3, 2 3, 7 3, 12 3, 0 2, 3 2, 4 2, 5 2, 6 2],
        "चावहै" => [10 11, 0 2],
        "जावहै" => [10 24, 2 3],
        "दावहै" => [10 24, 1 3],
        "यावहै" => [10 310, 4 2, 5 2, 11 2],
        "्षयावहै" => [4 2, 10 1],
        "वावहै" => [10 17, 9 12, 8 8, 6 2, 11 1],
        "षावहै" => [10 46, 3 2],
        "हावहै" => [10 17, 12 3],
    } listed {
        3 => [
            "पिनषावहै", "शिनषावहै",
        ],
        12 => [
            "देहावहै", "रेहावहै", "लेहावहै",
        ],
    }, false, None),
    // IND_MID_1_DU, from IMP_MID_1_SG.
    relation!(IND_MID_1_DU, [IMP_MID_1_SG], [("~णचै", "~ञ्च्वहे"), ("~दै", "~्द्वहे"), ("~नजै", "~ञ्ज्वहे"), ("~नषै", "~ंB्वहे"), ("~यै", "~िवहे"), ("~रवै", "~ुर्वहे"), ("~रै", "~ृवहे"), ("~वै", "~ुवहे"), ("~वै", "~्वहे"), ("~ेहै", "~िह्वहे"), ("~ै", "~ावहे"), ("~ै", "~ीवहे"), ("~ै", "~्वहे")], rules {
        "" => [10 605, 11 19, 12 15, 8 11, 7 8, 1 3, 2 3, 4 3, 6 3, 9 3, 0 2, 3 2, 5 2],
        "चै" => [10 10, 0 2, 12 1],
        "जै" => [10 23, 2 3, 12 1],
        "नजै" => [2 3],
        "णै" => [11 11, 10 2],
        "दै" => [10 21, 1 3, 12 3],
        "नदै" => [1 3],
        "दधै" => [12 2],
        "नै" => [10 7, 11 7, 12 1],
        "यै" => [10 311, 4 3],
        "्षयै" => [4 2, 10 1],
        "रै" => [10 28, 6 3],
        "वै" => [10 18, 8 11, 7 8, 5 2],
        "णवै" => [8 6, 7 2],
        "नवै" => [8 5, 7 4],
        "षै" => [10 45, 3 2, 12 1],
        "नषै" => [3 2],
        "सै" => [10 12, 12 3],
        "है" => [10 17, 9 3],
        "ेहै" => [9 3, 10 1],
    } listed {
        0 => [
            "पृणचै", "रिणचै",
        ],
        3 => [
            "पिनषै", "शिनषै",
        ],
        4 => [
            "आक्षयै", "क्षयै", "चिकयै",
        ],
        9 => [
            "देहै", "रेहै", "लेहै",
        ],
        10 => [
            "वसै", "हनै",
        ],
        12 => [
            "आसै", "ईडै", "ईशै", "तकै", "वचै", "वसै", "शासै", "हनै",
        ],
    }, true, None),
    // IND_MID_1_PL, from IND_MID_1_DU.
    relation!(IND_MID_1_PL, [IND_MID_1_DU], [("~वहे", "~महे")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // IND_MID_2_SG, from OPT_MID_1_SG.
    relation!(IND_MID_2_SG, [OPT_MID_1_SG], [("~ंषीय", "~ङ्क्Bे"), ("~जीय", "~क्Bे"), ("~ञ्चीय", "~ङ्क्Bे"), ("~ञ्जीय", "~ङ्क्Bे"), ("~दीय", "~त्Bे"), ("~धीय", "~त्Bे"), ("~य", "~Bे"), ("~यीय", "~Bे"), ("~वीय", "~Bे"), ("~हीय", "~क्Bे"), ("~ीय", "~िBे"), ("~ीय", "~े"), ("~ीय", "~्Bे"), ("~ेय", "~से"), ("~ेय", "~ाBे"), ("~ैय", "~ाBे"), ("~्रीय", "~ृषे"), ("~्वीय", "~ुBे"), ("द~हीय", "ध~क्Bे")], rules {
        "" => [13 597, 6 20, 17 14, 4 8, 8 7, 12 7, 14 6, 3 5, 10 5, 1 4, 11 3, 16 3, 0 2, 2 2, 5 2, 7 2, 9 2, 15 2, 18 2],
        "ीय" => [6 20, 17 14, 4 8, 8 7, 12 7, 3 5, 10 5, 1 4, 11 3, 16 3, 0 2, 2 2, 5 2, 7 2, 9 2, 18 2],
        "चीय" => [2 2],
        "जीय" => [3 5, 1 4],
        "णीय" => [6 11],
        "दीय" => [4 8, 10 1],
        "धीय" => [5 2],
        "नीय" => [6 7],
        "यीय" => [7 2],
        "रीय" => [16 3, 12 1],
        "वीय" => [17 14, 8 7],
        "ुवीय" => [8 7],
        "्वीय" => [17 14],
        "षीय" => [0 2, 11 2],
        "सीय" => [12 4, 10 1, 11 1],
        "हीय" => [9 2, 18 2, 6 1],
        "ेय" => [13 597, 14 6],
        "ैय" => [15 2],
    } listed {
        0 => [
            "पिंषीय", "शिंषीय",
        ],
        10 => [
            "ईडीय",
        ],
        11 => [
            "सीय",
        ],
        18 => [
            "दिहीय", "दुहीय",
        ],
    }, false, None),
    // IND_MID_2_DU, from IND_MID_1_SG.
    relation!(IND_MID_2_DU, [IND_MID_1_SG], [("~", "~थे"), ("~े", "~ाथे"), ("~ै", "~ाथे")], rules {
        "" => [0 599, 1 97, 2 6],
        "े" => [0 597, 1 97],
        "ञ्जे" => [1 5, 0 1],
        "णे" => [1 11, 0 2],
        "ने" => [1 8, 0 7],
        "ये" => [0 309, 1 5],
        "षिये" => [1 2],
        "्रे" => [1 3],
        "वे" => [1 22, 0 17],
        "्वे" => [1 14, 0 2],
        "िहे" => [1 4, 0 1],
        "ै" => [2 6, 0 2],
    } listed {
        0 => [
            "उत्थै", "कृन्ते", "प्सै", "रुदे", "लिहे", "वसे", "शये",
        ],
        1 => [
            "अदे", "आक्षिये", "आसे", "इन्धे", "ईडे", "ईरे", "ईशे", "कृन्ते", "क्षिये", "घ्ने",
            "चिक्ये", "छृन्दे", "तके", "दिदिशे", "दुहे", "द्विषे", "नेनिजे", "पिंषे", "पृञ्चे",
            "बिभ्ये", "मृजे", "रिञ्चे", "रुदे", "रुन्धे", "लिहे", "वचे", "वसे", "विदे", "शये",
            "शासे", "शिंषे", "हिंसे",
        ],
    }, true, None),
    // IND_MID_2_PL, from IND_MID_2_SG.
    relation!(IND_MID_2_PL, [IND_MID_2_SG], [("~क्षे", "~ग्ध्वे"), ("~क्षे", "~ड्ढ्वे"), ("~ङ्क्षे", "~ण्ड्ढ्वे"), ("~त्से", "~द्B्वे"), ("~षे", "~ध्वे"), ("~से", "~ध्वे"), ("~स्से", "~द्B्वे"), ("~िक्षे", "~ीढ्वे")], rules {
        "" => [5 606, 4 55, 0 14, 3 13, 1 5, 6 3, 2 2, 7 2],
        "षे" => [4 55, 0 14, 1 5, 2 2, 7 2],
        "ीषे" => [4 21],
        "ुषे" => [4 21],
        "्षे" => [0 14, 1 5, 2 2, 7 2, 4 1],
        "से" => [5 606, 3 13, 6 3],
        "यसे" => [5 309],
        "्से" => [3 13, 6 3],
        "त्से" => [3 13],
        "स्से" => [6 3],
    } listed {
        0 => [
            "पिङ्क्षे",
        ],
        1 => [
            "दिदिक्षे", "द्विक्षे", "मृक्षे",
        ],
        2 => [
            "पिङ्क्षे", "शिङ्क्षे",
        ],
        7 => [
            "रिक्षे", "लिक्षे",
        ],
    }, true, None),
    // IND_MID_3_SG, from IND_MID_2_SG.
    relation!(IND_MID_3_SG, [IND_MID_2_SG], [("~क्षे", "~ष्टे"), ("~ङ्क्षे", "~ंB्टे"), ("~त्से", "~द्Bे"), ("~षे", "~ते"), ("~से", "~ते"), ("ध~क्षे", "द~ग्धे")], rules {
        "" => [4 621, 3 66, 0 5, 1 2, 2 2, 5 2],
        "षे" => [3 66, 0 5, 1 2, 5 2],
        "ीषे" => [3 21],
        "ुषे" => [3 21],
        "से" => [4 621, 2 2],
        "्से" => [4 15, 2 2],
    } listed {
        0 => [
            "दिदिक्षे", "द्विक्षे", "मृक्षे",
        ],
        1 => [
            "पिङ्क्षे", "शिङ्क्षे",
        ],
        2 => [
            "इन्त्से", "रुन्त्से",
        ],
        3 => [
            "पिङ्क्षे",
        ],
        5 => [
            "धिक्षे", "धुक्षे",
        ],
    }, false, None),
    // IND_MID_3_DU, from IND_MID_2_DU.
    relation!(IND_MID_3_DU, [IND_MID_2_DU], [("~थे", "~ते")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // IND_MID_3_PL, from OPT_MID_1_SG.
    relation!(IND_MID_3_PL, [OPT_MID_1_SG], [("~ीय", "~ते"), ("~ेय", "~न्ते"), ("~ेय", "~ाते"), ("~ैय", "~ाA्ते")], rules {
        "" => [1 597, 0 96, 2 6, 3 2],
        "ीय" => [0 96],
        "ेय" => [1 597, 2 6],
        "ैय" => [3 2],
    } listed {}, false, None),
    // IMP_ACT_1_SG, from IMP_ACT_2_PL.
    relation!(IMP_ACT_1_SG, [IMP_ACT_2_PL], [("~ंष्ट", "~ABाणि"), ("~ङ्क्त", "~AचाAि"), ("~ङ्क्त", "~AजाAि"), ("~त", "~Aि"), ("~त", "~ाAि"), ("~त", "~ाणि"), ("~त", "~ानि"), ("~त्त", "~दाAि"), ("~ित", "~याAि"), ("~ित", "~ाAि"), ("~िष्ट", "~ेBाणि"), ("~ीत", "~याAि"), ("~ीत", "~ाAि"), ("~ुत", "~वाAि"), ("~ुरुत", "~रवाAि"), ("~ूत", "~वाAि"), ("~ृत", "~राAि"), ("~्त", "~ाAि"), ("~्त्त", "~दाAि")], rules {
        "" => [4 475, 13 26, 12 21, 3 9, 6 6, 16 6, 2 5, 7 4, 17 4, 8 3, 9 3, 11 3, 18 3, 0 2, 1 2, 5 2, 10 2, 14 2, 15 2],
        "ट" => [0 2, 10 2],
        "जत" => [4 19],
        "डत" => [6 2, 4 1],
        "दत" => [4 17],
        "यत" => [4 236, 6 2, 5 1],
        "रत" => [4 25],
        "षत" => [4 39],
        "हत" => [4 17],
        "ात" => [3 9],
        "ित" => [8 3, 9 3],
        "ीत" => [12 21, 11 3],
        "ुत" => [13 26, 14 2],
        "ूत" => [15 2],
        "ृत" => [16 6],
        "्त" => [2 5, 7 4, 17 4, 18 3, 1 2],
        "क्त" => [2 5, 1 2, 17 1],
        "त्त" => [7 4, 18 3, 17 1],
    } listed {}, false, None),
    // IMP_ACT_1_DU, from IND_ACT_1_SG.
    relation!(IMP_ACT_1_DU, [IND_ACT_1_SG], [("~मि", "~व"), ("~िमि", "~ाव"), ("~ीमि", "~ाव"), ("~ेमि", "~याव"), ("~ोमि", "~वाव"), ("~ौमि", "~वाव"), ("~्मि", "~ाव")], rules {
        "" => [0 517, 6 46, 4 24, 3 6, 1 4, 2 4, 5 3],
        "ामि" => [0 517],
        "िमि" => [1 4],
        "ीमि" => [2 4],
        "ेमि" => [3 6],
        "ोमि" => [4 24],
        "ौमि" => [5 3],
        "्मि" => [6 46],
    } listed {}, true, None),
    // IMP_ACT_1_PL, from IMP_ACT_1_DU.
    relation!(IMP_ACT_1_PL, [IMP_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // IMP_ACT_2_SG, from IMP_ACT_2_PL.
    relation!(IMP_ACT_2_SG, [IMP_ACT_2_PL], [("~", "~ि"), ("~ंष्ट", "~ण्ड्ढि"), ("~क्त", "~ग्धि"), ("~त", "~"), ("~त", "~धि"), ("~त", "~हि"), ("~त्त", "~द्Bि"), ("~त्त", "~ेहि"), ("~ष्ट", "~ड्ढि"), ("~्णीत", "~ाA"), ("~्नीत", "~ाA")], rules {
        "" => [3 499, 5 56, 2 13, 6 10, 0 7, 8 6, 7 3, 9 3, 10 3, 1 2, 4 2],
        "ट" => [8 6, 1 2],
        "ढ" => [0 2],
        "त" => [3 499, 5 56, 2 13, 6 10, 7 3, 9 3, 10 3, 4 2],
        "जत" => [3 19],
        "दत" => [3 17],
        "यत" => [3 239],
        "रत" => [3 25],
        "षत" => [3 39],
        "हत" => [3 17],
        "ात" => [5 7, 3 2],
        "ित" => [5 8],
        "ीत" => [5 18, 9 3, 10 3],
        "्णीत" => [9 3],
        "्नीत" => [10 3],
        "ुत" => [3 14, 5 13, 4 1],
        "्नुत" => [5 6],
        "ृत" => [5 6],
        "्त" => [2 13, 6 10, 7 3, 4 1],
        "क्त" => [2 13],
        "त्त" => [6 10, 7 3],
        "ध" => [0 4],
    } listed {
        1 => [
            "पिंष्ट", "शिंष्ट",
        ],
        4 => [
            "ईर्त",
        ],
        5 => [
            "इत", "गत", "बोभूत", "ब्रूत", "रोरुत",
        ],
        7 => [
            "दत्त", "धत्त", "श्रद्धत्त",
        ],
    }, true, None),
    // IMP_ACT_2_DU, from IND_ACT_3_DU.
    relation!(IMP_ACT_2_DU, [IND_ACT_3_DU], [("~ः", "~म्")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // IMP_ACT_2_PL, from IND_ACT_3_DU.
    relation!(IMP_ACT_2_PL, [IND_ACT_3_DU], [("~ः", "~")], rules {
        "" => [0 609],
    } listed {}, true, None),
    // IMP_ACT_3_SG, from IND_ACT_3_SG.
    relation!(IMP_ACT_3_SG, [IND_ACT_3_SG], [("~ि", "~ु")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // IMP_ACT_3_DU, from IND_ACT_3_DU.
    relation!(IMP_ACT_3_DU, [IND_ACT_3_DU], [("~ः", "~ाम्")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // IMP_ACT_3_PL, from IND_ACT_3_PL.
    relation!(IMP_ACT_3_PL, [IND_ACT_3_PL], [("~ि", "~ु")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // IMP_MID_1_SG, from IMP_ACT_1_DU.
    relation!(IMP_MID_1_SG, [IMP_ACT_1_DU], [("~ाव", "~ै")], rules {
        "" => [0 552],
    } listed {}, true, None),
    // IMP_MID_1_DU, from IMP_MID_1_SG.
    relation!(IMP_MID_1_DU, [IMP_MID_1_SG], [("~ै", "~ावहै")], rules {
        "" => [0 699],
    } listed {}, true, None),
    // IMP_MID_1_PL, from IMP_MID_1_SG.
    relation!(IMP_MID_1_PL, [IMP_MID_1_SG], [("~ै", "~ामहै")], rules {
        "" => [0 700],
    } listed {}, true, None),
    // IMP_MID_2_SG, from IND_MID_2_SG.
    relation!(IMP_MID_2_SG, [IND_MID_2_SG], [("~े", "~्व")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // IMP_MID_2_DU, from IND_MID_2_DU.
    relation!(IMP_MID_2_DU, [IND_MID_2_DU], [("~े", "~ाम्")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // IMP_MID_2_PL, from IND_MID_2_PL.
    relation!(IMP_MID_2_PL, [IND_MID_2_PL], [("~े", "~म्")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // IMP_MID_3_SG, from IMP_ACT_3_DU.
    relation!(IMP_MID_3_SG, [IMP_ACT_3_DU], [], none, true, None),
    // IMP_MID_3_DU, from IND_MID_2_DU.
    relation!(IMP_MID_3_DU, [IND_MID_2_DU], [("~थे", "~ताम्")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // IMP_MID_3_PL, from IND_MID_3_PL.
    relation!(IMP_MID_3_PL, [IND_MID_3_PL], [("~े", "~ाम्")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // OPT_ACT_1_SG, from IND_ACT_2_PL.
    relation!(OPT_ACT_1_SG, [IND_ACT_2_PL], [("~क्थ", "~ज्याम्"), ("~ग्ध", "~ह्याम्"), ("~ङ्क्थ", "~ञ्च्याम्"), ("~ङ्क्थ", "~ञ्ज्याम्"), ("~ठ", "~याम्"), ("~त्थ", "~द्याम्"), ("~थ", "~याम्"), ("~थ", "~ेयम्"), ("~ष्ठ", "~श्याम्"), ("~ाथ", "~ैयम्"), ("~िथ", "~्याम्"), ("~ुथ", "~्याम्")], rules {
        "" => [7 483, 6 76, 5 9, 4 6, 3 5, 10 4, 0 2, 1 2, 2 2, 8 2, 9 2, 11 2],
        "ठ" => [4 6, 8 2],
        "छथ" => [7 13],
        "जथ" => [7 19],
        "दथ" => [7 17],
        "यथ" => [7 239],
        "रथ" => [7 25],
        "षथ" => [7 39],
        "हथ" => [7 17],
        "ाथ" => [6 7, 9 2],
        "िथ" => [6 4, 10 4],
        "ीथ" => [6 23],
        "ुथ" => [6 26, 11 2],
        "ृथ" => [6 6],
        "्थ" => [5 9, 6 7, 3 5, 0 2, 2 2],
        "क्थ" => [3 5, 0 2, 2 2, 6 1],
        "त्थ" => [5 9, 6 2],
        "ध" => [1 2],
    } listed {
        8 => [
            "उष्ठ", "दिदिष्ठ",
        ],
    }, false, None),
    // OPT_ACT_1_DU, from IND_ACT_2_PL.
    relation!(OPT_ACT_1_DU, [IND_ACT_2_PL], [("~क्थ", "~ज्याव"), ("~ग्ध", "~ह्याव"), ("~ङ्क्थ", "~ञ्च्याव"), ("~ङ्क्थ", "~ञ्ज्याव"), ("~ठ", "~याव"), ("~त्थ", "~द्याव"), ("~थ", "~याव"), ("~थ", "~ेव"), ("~ष्ठ", "~श्याव"), ("~ाथ", "~ैव"), ("~िथ", "~्याव"), ("~ुथ", "~्याव")], rules {
        "" => [7 483, 6 76, 5 9, 4 6, 3 5, 10 4, 0 2, 1 2, 2 2, 8 2, 9 2, 11 2],
        "ठ" => [4 6, 8 2],
        "छथ" => [7 13],
        "जथ" => [7 19],
        "दथ" => [7 17],
        "यथ" => [7 239],
        "रथ" => [7 25],
        "षथ" => [7 39],
        "हथ" => [7 17],
        "ाथ" => [6 7, 9 2],
        "िथ" => [6 4, 10 4],
        "ीथ" => [6 23],
        "ुथ" => [6 26, 11 2],
        "ृथ" => [6 6],
        "्थ" => [5 9, 6 7, 3 5, 0 2, 2 2],
        "क्थ" => [3 5, 0 2, 2 2, 6 1],
        "त्थ" => [5 9, 6 2],
        "ध" => [1 2],
    } listed {
        8 => [
            "उष्ठ", "दिदिष्ठ",
        ],
    }, false, None),
    // OPT_ACT_1_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_1_PL, [OPT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // OPT_ACT_2_SG, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_SG, [OPT_ACT_1_DU], [("~व", "~ः")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // OPT_ACT_2_DU, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_DU, [OPT_ACT_1_DU], [("~व", "~तम्")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // OPT_ACT_2_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_PL, [OPT_ACT_1_DU], [("~व", "~त")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // OPT_ACT_3_SG, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_SG, [OPT_ACT_1_DU], [("~व", "~त्")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // OPT_ACT_3_DU, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_DU, [OPT_ACT_1_DU], [("~व", "~ताम्")], rules {
        "" => [0 610],
    } listed {}, true, None),
    // OPT_ACT_3_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_PL, [OPT_ACT_1_DU], [("~व", "~युः"), ("~ाव", "~ुः")], rules {
        "" => [0 485, 1 125],
        "ाव" => [1 125],
        "ेव" => [0 483],
    } listed {}, true, None),
    // OPT_MID_1_SG, from IMP_MID_1_SG.
    relation!(OPT_MID_1_SG, [IMP_MID_1_SG], [("~", "~य"), ("~णचै", "~ञ्चीय"), ("~दै", "~्दीय"), ("~नजै", "~ञ्जीय"), ("~नषै", "~ंBीय"), ("~यै", "~ियीय"), ("~यै", "~्यीय"), ("~रवै", "~ुर्वीय"), ("~रै", "~्रीय"), ("~वै", "~ुवीय"), ("~वै", "~्वीय"), ("~ेहै", "~िहीय"), ("~ै", "~ीय"), ("~ै", "~ेय")], rules {
        "" => [13 603, 12 36, 10 12, 9 8, 2 3, 3 3, 8 3, 11 3, 0 2, 1 2, 4 2, 5 2, 6 2, 7 2],
        "चै" => [13 10, 1 2, 12 1],
        "जै" => [13 23, 3 3, 12 1],
        "नजै" => [3 3],
        "णै" => [12 11, 13 2],
        "दै" => [13 21, 2 3, 12 3],
        "नदै" => [2 3],
        "नै" => [12 8, 13 7],
        "यै" => [13 311, 5 2, 6 2, 12 1],
        "षयै" => [13 8, 5 2],
        "रै" => [13 28, 8 3],
        "वै" => [13 18, 10 12, 9 8, 7 2],
        "णवै" => [10 6, 9 2],
        "नवै" => [10 5, 9 4],
        "षै" => [13 45, 4 2, 12 1],
        "नषै" => [4 2],
        "है" => [13 17, 11 3],
        "ेहै" => [11 3, 13 1],
    } listed {
        4 => [
            "पिनषै", "शिनषै",
        ],
        11 => [
            "देहै", "रेहै", "लेहै",
        ],
        12 => [
            "ईडै", "शासै",
        ],
    }, false, None),
    // OPT_MID_1_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_1_DU, [OPT_MID_1_SG], [("~य", "~वहि")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // OPT_MID_1_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_1_PL, [OPT_MID_1_SG], [("~य", "~महि")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // OPT_MID_2_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_2_SG, [OPT_MID_1_SG], [("~य", "~थाः")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // OPT_MID_2_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_2_DU, [OPT_MID_1_SG], [("~", "~ाथाम्")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // OPT_MID_2_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_2_PL, [OPT_MID_1_SG], [("~य", "~ध्वम्")], rules {
        "" => [0 685],
    } listed {}, true, None),
    // OPT_MID_3_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_3_SG, [OPT_MID_1_SG], [("~य", "~त")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // OPT_MID_3_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_3_DU, [OPT_MID_1_SG], [("~", "~ाताम्")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // OPT_MID_3_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_3_PL, [OPT_MID_1_SG], [("~य", "~रन्")], rules {
        "" => [0 703],
    } listed {}, true, None),
    // SUBJ_ACT_1_SG, from IMP_ACT_1_SG.
    relation!(SUBJ_ACT_1_SG, [IMP_ACT_1_SG], [], none, true, None),
    // SUBJ_ACT_1_DU, from IMP_ACT_1_DU.
    relation!(SUBJ_ACT_1_DU, [IMP_ACT_1_DU], [], none, true, None),
    // SUBJ_ACT_1_PL, from IMP_ACT_1_PL.
    relation!(SUBJ_ACT_1_PL, [IMP_ACT_1_PL], [], none, true, None),
    // SUBJ_ACT_2_SG, from SUBJ_MID_2_SG.
    relation!(SUBJ_ACT_2_SG, [SUBJ_MID_2_SG], [("~से", "~ः")], rules {
        "" => [0 528],
    } listed {}, true, None),
    // SUBJ_ACT_2_DU, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_2_DU, [SUBJ_ACT_2_SG], [("~ः", "~थः")], rules {
        "" => [0 584],
    } listed {}, true, None),
    // SUBJ_ACT_2_PL, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_2_PL, [SUBJ_ACT_2_SG], [("~ः", "~थ")], rules {
        "" => [0 584],
    } listed {}, true, None),
    // SUBJ_ACT_3_SG, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_SG, [SUBJ_ACT_2_SG], [("~ः", "~त्")], rules {
        "" => [0 584],
    } listed {}, true, None),
    // SUBJ_ACT_3_DU, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_DU, [SUBJ_ACT_2_SG], [("~ः", "~तः")], rules {
        "" => [0 584],
    } listed {}, true, None),
    // SUBJ_ACT_3_PL, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_PL, [SUBJ_ACT_2_SG], [("~ः", "~न्")], rules {
        "" => [0 584],
    } listed {}, true, None),
    // SUBJ_MID_1_SG, from IMP_MID_1_SG.
    relation!(SUBJ_MID_1_SG, [IMP_MID_1_SG], [], none, true, None),
    // SUBJ_MID_1_DU, from IMP_MID_1_DU.
    relation!(SUBJ_MID_1_DU, [IMP_MID_1_DU], [], none, true, None),
    // SUBJ_MID_1_PL, from IMP_MID_1_PL.
    relation!(SUBJ_MID_1_PL, [IMP_MID_1_PL], [], none, true, None),
    // SUBJ_MID_2_SG, from IMP_MID_1_SG.
    relation!(SUBJ_MID_2_SG, [IMP_MID_1_SG], [("~ै", "~से"), ("~ै", "~ाBे")], rules {
        "" => [1 602, 0 72],
        "नजै" => [0 3],
        "नदै" => [0 3],
        "यै" => [1 302, 0 6],
        "्षयै" => [0 2, 1 1],
        "वै" => [0 22, 1 18],
        "णवै" => [0 8],
        "नवै" => [0 9],
        "ेहै" => [0 3, 1 1],
    } listed {
        0 => [
            "असै", "इनधै", "ईडै", "दिदेशै", "देहै", "दोहै", "द्वेषै", "पिनषै", "मार्जै", "रुणधै",
            "रेहै", "लेहै", "शासै", "शिनषै", "हिनसै",
        ],
    }, false, None),
    // SUBJ_MID_2_DU, from IMP_MID_1_SG.
    relation!(SUBJ_MID_2_DU, [IMP_MID_1_SG], [("~", "~थे")], rules {
        "" => [0 674],
    } listed {}, true, None),
    // SUBJ_MID_2_PL, from OPT_MID_1_SG.
    relation!(SUBJ_MID_2_PL, [OPT_MID_1_SG], [("~ंषीय", "~ABध्वे"), ("~ञ्चीय", "~Aचध्वे"), ("~ञ्जीय", "~Aजध्वे"), ("~ियीय", "~यध्वे"), ("~िहीय", "~ेहध्वे"), ("~ीय", "~ध्वे"), ("~ीय", "~ाध्वे"), ("~ुर्वीय", "~रवध्वे"), ("~ुवीय", "~वध्वे"), ("~ेय", "~ाध्वे"), ("~ेय", "~ाध्वै"), ("~ैय", "~ाध्वै"), ("~्दीय", "~दB्वे"), ("~्यीय", "~यध्वे"), ("~्रीय", "~रध्वे"), ("~्वीय", "~वध्वे")], rules {
        "" => [10 571, 6 23, 5 13, 15 12, 8 8, 9 6, 2 4, 4 3, 12 3, 14 3, 0 2, 1 2, 3 2, 7 2, 11 2, 13 2],
        "ीय" => [6 23, 5 13, 15 12, 8 8, 2 4, 4 3, 12 3, 14 3, 0 2, 1 2, 3 2, 7 2, 13 2],
        "चीय" => [1 2, 5 1],
        "जीय" => [2 4, 5 1],
        "णीय" => [6 11],
        "दीय" => [12 3, 6 2, 5 1],
        "नीय" => [6 7, 5 1],
        "यीय" => [3 2, 13 2, 5 1],
        "रीय" => [14 3],
        "वीय" => [15 12, 8 8, 7 2],
        "ुवीय" => [8 8],
        "्वीय" => [15 12, 7 2],
        "षीय" => [0 2, 5 1],
        "सीय" => [5 3],
        "हीय" => [4 3],
        "ेय" => [10 571, 9 6],
        "ैय" => [11 2],
    } listed {
        5 => [
            "अदीय", "ईडीय", "ईशीय", "तकीय", "हनीय",
        ],
        7 => [
            "कुर्वीय",
        ],
    }, true, None),
    // SUBJ_MID_3_SG, from SUBJ_MID_2_SG.
    relation!(SUBJ_MID_3_SG, [SUBJ_MID_2_SG], [("~से", "~ते")], rules {
        "" => [0 674],
    } listed {}, true, None),
    // SUBJ_MID_3_DU, from IMP_MID_1_SG.
    relation!(SUBJ_MID_3_DU, [IMP_MID_1_SG], [("~", "~ते")], rules {
        "" => [0 674],
    } listed {}, true, None),
    // SUBJ_MID_3_PL, from IMP_MID_1_SG.
    relation!(SUBJ_MID_3_PL, [IMP_MID_1_SG], [("~ै", "~न्त"), ("~ै", "~ान्त")], rules {
        "" => [0 643, 1 31],
        "णै" => [1 11, 0 2],
        "ददै" => [1 2],
        "दधै" => [1 2],
        "नै" => [0 7, 1 7],
        "यै" => [0 306, 1 2],
        "षै" => [0 48],
    } listed {}, true, None),
    // IMPERFECT_ACT_1_SG, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_2_PL], [("~ंष्ट", "~ABम्"), ("~ङ्क्त", "~Aचम्"), ("~ङ्क्त", "~Aजम्"), ("~णुत", "~नवम्"), ("~त", "~म्"), ("~त्त", "~दम्"), ("~त्त", "~दाम्"), ("~धत्त", "~दBाम्"), ("~ित", "~म्"), ("~ित", "~यम्"), ("~िष्ट", "~ेBम्"), ("~ीत", "~यम्"), ("~ीत", "~ाम्"), ("~ुत", "~वम्"), ("~ुरुत", "~रवम्"), ("~ृत", "~रम्"), ("~्त", "~म्"), ("~्त्त", "~दम्")], rules {
        "" => [4 445, 13 22, 12 20, 15 6, 2 5, 1 4, 16 4, 8 3, 11 3, 17 3, 0 2, 3 2, 5 2, 6 2, 7 2, 9 2, 10 2, 14 2],
        "ट" => [0 2, 10 2],
        "जत" => [4 18],
        "दत" => [4 15],
        "यत" => [4 212],
        "रत" => [4 22],
        "षत" => [4 38],
        "हत" => [4 16],
        "ित" => [8 3, 9 2],
        "ीत" => [12 20, 11 3],
        "ुत" => [13 22, 3 2, 14 2],
        "नुत" => [13 14],
        "ृत" => [15 6],
        "्त" => [2 5, 1 4, 16 4, 17 3, 5 2, 6 2, 7 2],
        "क्त" => [2 5, 1 4, 16 1],
        "्त्त" => [17 3],
    } listed {
        1 => [
            "अतङ्क्त", "अपृङ्क्त", "अरिङ्क्त",
        ],
        3 => [
            "अघृणुत",
        ],
        5 => [
            "अवेवित्त", "आत्त",
        ],
        6 => [
            "अदत्त", "सम्प्रादत्त",
        ],
        7 => [
            "अधत्त", "अश्रद्धत्त",
        ],
        9 => [
            "अक्षित", "अचिकित",
        ],
        11 => [
            "अजिह्रीत", "अबिभीत", "अवीत",
        ],
        14 => [
            "अकुरुत",
        ],
        16 => [
            "अपापत्त", "असस्त", "आस्त",
        ],
    }, true, None),
    // IMPERFECT_ACT_1_DU, from IMPERFECT_MID_1_DU.
    relation!(IMPERFECT_ACT_1_DU, [IMPERFECT_MID_1_DU], [("~हि", "~")], rules {
        "" => [0 502],
    } listed {}, true, None),
    // IMPERFECT_ACT_1_PL, from IMPERFECT_ACT_1_DU.
    relation!(IMPERFECT_ACT_1_PL, [IMPERFECT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 559],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_PL], [("~ंष्ट", "~Aट्"), ("~ङ्क्त", "~Aक्"), ("~णुत", "~नोः"), ("~त", "~"), ("~त", "~A्"), ("~त", "~ः"), ("~त्त", "~दाः"), ("~धत्त", "~दBाः"), ("~न्त्त", "~Aत्"), ("~ित", "~ीः"), ("~ित", "~ेः"), ("~ित्त", "~ेत्"), ("~िष्ट", "~ेट्"), ("~ीत", "~ाः"), ("~ीत", "~ेः"), ("~ुत", "~ोः"), ("~ुत", "~ौः"), ("~ुरुत", "~रोः"), ("~ूत", "~वीः"), ("~ृत", "~ः"), ("~्त", "~ीः"), ("~्त्त", "~त्")], rules {
        "" => [5 446, 13 20, 15 18, 1 7, 19 6, 9 3, 12 3, 14 3, 16 3, 21 3, 0 2, 2 2, 3 2, 4 2, 6 2, 7 2, 8 2, 10 2, 11 2, 17 2, 18 2, 20 2],
        "ट" => [12 3, 0 2],
        "जत" => [5 18],
        "दत" => [5 15],
        "यत" => [5 212],
        "रत" => [5 22],
        "षत" => [5 38],
        "ित" => [9 3, 10 2],
        "ीत" => [13 20, 14 3],
        "ुत" => [15 18, 16 3, 2 2, 17 2],
        "ूत" => [18 2],
        "ृत" => [19 6],
        "्त" => [1 7, 21 3, 3 2, 6 2, 7 2, 8 2, 11 2, 20 2],
        "क्त" => [1 7, 3 2],
        "्त्त" => [21 3, 8 2],
    } listed {}, false, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_ACT_1_DU.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_ACT_1_DU], [("~ज्व", "~क्तम्"), ("~ञ्च्व", "~ङ्क्तम्"), ("~ञ्ज्व", "~ङ्क्तम्"), ("~दध्व", "~धत्तम्"), ("~द्व", "~त्तम्"), ("~न्व", "~तम्"), ("~व", "~टम्"), ("~व", "~तम्"), ("~श्व", "~ष्टम्"), ("~ह्व", "~ग्धम्"), ("~ाव", "~तम्"), ("~्व", "~ुतम्")], rules {
        "" => [10 437, 7 66, 11 12, 4 9, 6 6, 2 5, 1 4, 0 2, 3 2, 5 2, 8 2, 9 2],
        "ाव" => [10 437, 7 8],
        "िव" => [7 6],
        "ीव" => [7 23],
        "ुव" => [7 13],
        "ृव" => [7 6],
        "्व" => [11 12, 4 9, 7 7, 6 6, 2 5, 1 4, 0 2, 3 2, 5 2, 8 2, 9 2],
        "च्व" => [1 4],
        "ज्व" => [2 5, 0 2],
        "द्व" => [4 9],
        "ध्व" => [3 2],
        "न्व" => [11 7, 5 2],
        "श्व" => [8 2],
        "ष्व" => [6 6],
        "स्व" => [7 3],
        "ह्व" => [9 2],
    } listed {
        5 => [
            "अगन्व", "अहन्व",
        ],
        7 => [
            "अकृन्त्व", "अतक्व", "अपापत्व", "ऐर्व",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_2_DU], [("~म्", "~")], rules {
        "" => [0 559],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~", "~"), ("~ः", "~त्")], rules {
        "" => [1 512, 0 47],
        "ः" => [1 512, 0 11],
        "्" => [0 36],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~म्", "~ाम्")], rules {
        "" => [0 559],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_DU.
    relation!(IMPERFECT_ACT_3_PL, [IMPERFECT_ACT_1_DU], [("~", "~न्"), ("~ण्व", "~न्वन्"), ("~ाव", "~न्"), ("~ाव", "~ुः"), ("~िव", "~A्"), ("~ीव", "~A्"), ("~ीव", "~ुः"), ("~ुव", "~वुः"), ("~ृव", "~रुः"), ("~्व", "~न्"), ("~्व", "~ुः")], rules {
        "" => [2 437, 9 33, 0 22, 5 18, 10 12, 3 7, 4 4, 8 4, 1 2, 6 2, 7 2],
        "ाव" => [2 437, 3 7],
        "िव" => [4 4],
        "ीव" => [5 18, 6 2],
        "ुव" => [0 11, 7 2],
        "ृव" => [8 4],
        "्व" => [9 33, 10 12, 0 11, 1 2],
        "ण्व" => [0 2, 1 2],
        "न्व" => [0 7],
    } listed {
        0 => [
            "अकुर्व",
        ],
        7 => [
            "अजुहुव", "अरोरुव",
        ],
        10 => [
            "अतक्ष्व", "अदद्व", "अदध्व", "अदिदिश्व", "अनेनिज्व", "अपापत्व", "अबप्स्व", "अविष्व",
            "अवेविद्व", "अवेविष्व", "अश्रद्दध्व", "सम्प्रादद्व",
        ],
    }, true, None),
    // IMPERFECT_MID_1_SG, from IMPERFECT_MID_3_PL.
    relation!(IMPERFECT_MID_1_SG, [IMPERFECT_MID_3_PL], [("~त", "~ि"), ("~न्त", "~े"), ("~ात", "~े")], rules {
        "" => [1 526, 0 92, 2 6],
        "चत" => [0 3],
        "जत" => [0 9],
        "णत" => [0 10],
        "दत" => [0 9],
        "धत" => [0 4],
        "नत" => [0 8],
        "यत" => [0 3],
        "रत" => [0 4],
        "वत" => [0 21],
        "षत" => [0 4],
        "सत" => [0 5],
        "हत" => [0 5],
        "ात" => [2 6],
        "्त" => [1 526],
    } listed {}, true, None),
    // IMPERFECT_MID_1_DU, from IND_MID_1_DU.
    relation!(IMPERFECT_MID_1_DU, [IND_MID_1_DU], [("~े", "~ि"), ("~े", "अच्~ि"), ("~े", "अ‹~ि"), ("ई~े", "ऐ~ि"), ("उ~े", "औ~ि"), ("उत्~े", "उद~ि"), ("उल्~े", "उद~ि"), ("सम्~े", "सम~ि")], rules {
        "" => [2 577, 0 12, 3 6, 1 3, 4 2, 5 2, 6 2, 7 2],
        "द्वहे" => [2 5, 1 2],
    } listed {
        0 => [
            "आस्वहे",
        ],
        1 => [
            "छृन्द्वहे",
        ],
        3 => [
            "ईड्वहे", "ईर्वहे", "ईश्वहे",
        ],
    }, true, None),
    // IMPERFECT_MID_1_PL, from IMPERFECT_MID_1_DU.
    relation!(IMPERFECT_MID_1_PL, [IMPERFECT_MID_1_DU], [("~वहि", "~महि")], rules {
        "" => [0 626],
    } listed {}, true, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_MID_2_PL.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_MID_2_PL], [("~ग्ध्वम्", "~क्थाः"), ("~ड्ढ्वम्", "~ष्ठाः"), ("~ण्ड्ढ्वम्", "~ंB्ठाः"), ("~द्ध्वम्", "~त्थाः"), ("~द्ध्वम्", "~स्थाः"), ("~ध्वम्", "~थाः"), ("~्वम्", "~ाः"), ("अध~्वम्", "अद~ाः")], rules {
        "" => [5 584, 0 12, 3 11, 1 4, 4 4, 6 3, 2 2, 7 2],
        "ढ्वम्" => [1 4, 2 2, 6 1],
        "यध्वम्" => [5 266],
        "्ध्वम्" => [0 12, 3 11, 4 4, 6 2, 7 2, 5 1],
        "ग्ध्वम्" => [0 12, 7 2],
        "द्ध्वम्" => [3 11, 4 4, 6 2],
    } listed {
        2 => [
            "अपिण्ड्ढ्वम्", "अशिण्ड्ढ्वम्",
        ],
        3 => [
            "आद्ध्वम्",
        ],
        4 => [
            "अवद्ध्वम्", "अशाद्ध्वम्", "आद्ध्वम्",
        ],
        6 => [
            "अरुन्द्ध्वम्", "ऐन्द्ध्वम्",
        ],
        7 => [
            "अधिग्ध्वम्", "अधुग्ध्वम्",
        ],
    }, true, None),
    // IMPERFECT_MID_2_DU, from IMP_MID_2_DU.
    relation!(IMPERFECT_MID_2_DU, [IMP_MID_2_DU], [("~", "~"), ("~", "अच्~"), ("~", "अ‹~"), ("~ण्वाथाम्", "अ~न्वाथाम्"), ("ई~", "ऐ~"), ("उ~", "औ~"), ("उत्~", "उद~"), ("उल्~", "उद~"), ("सम्~", "सम~")], rules {
        "" => [2 576, 0 12, 4 6, 1 3, 3 2, 5 2, 6 2, 7 2, 8 2],
    } listed {
        0 => [
            "आसाथाम्",
        ],
        1 => [
            "छृन्दाथाम्",
        ],
        4 => [
            "ईडाथाम्", "ईराथाम्", "ईशाथाम्",
        ],
    }, true, None),
    // IMPERFECT_MID_2_PL, from IMP_MID_2_PL.
    relation!(IMPERFECT_MID_2_PL, [IMP_MID_2_PL], [("~", "~"), ("~", "अच्~"), ("~", "अ‹~"), ("ई~", "ऐ~"), ("उ~", "औ~"), ("उत्~", "उद~"), ("उल्~", "उद~"), ("सम्~", "सम~")], rules {
        "" => [2 578, 0 12, 3 6, 1 3, 4 2, 5 2, 6 2, 7 2],
    } listed {
        0 => [
            "आद्ध्वम्",
        ],
        1 => [
            "छृन्द्ध्वम्",
        ],
        3 => [
            "ईड्ढ्वम्", "ईर्ध्वम्", "ईशिध्वम्",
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
        "" => [0 626],
    } listed {}, true, None),
    // IMPERFECT_MID_3_PL, from IND_MID_3_PL.
    relation!(IMPERFECT_MID_3_PL, [IND_MID_3_PL], [("~ण्वते", "अ~न्वत"), ("~े", "~"), ("~े", "अच्~"), ("~े", "अ‹~"), ("ई~े", "ऐ~"), ("उ~े", "औ~"), ("उत्~े", "उद~"), ("उल्~े", "उद~"), ("सम्~े", "सम~")], rules {
        "" => [3 576, 1 12, 4 6, 2 3, 0 2, 5 2, 6 2, 7 2, 8 2],
        "दते" => [3 6, 2 2],
        "्वते" => [3 10, 0 2],
    } listed {
        1 => [
            "आसते",
        ],
        2 => [
            "छृन्दते",
        ],
        4 => [
            "ईडते", "ईरते", "ईशते",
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
    relation!(PERFECT_ACT_1_SG, [IND_ACT_3_SG], [("~गच्छति", "~जगम"), ("~ति", "~ामाB"), ("~ति", "च~")], rules {
        "" => [1 112, 2 4, 0 2],
        "छति" => [0 2],
        "यति" => [1 112],
    } listed {
        0 => [
            "अधिगच्छति", "अवगच्छति",
        ],
    }, true, None),
    // PERFECT_ACT_1_DU, from PERFECT_ACT_2_PL.
    relation!(PERFECT_ACT_1_DU, [PERFECT_ACT_2_PL], [("~", "~"), ("~", "~िव"), ("~्र", "~ृव")], rules {
        "" => [1 215, 0 5, 2 4],
        "र" => [1 9, 2 4],
        "व" => [0 5, 1 5],
        "स" => [1 114],
    } listed {
        2 => [
            "जघ्र",
        ],
    }, true, None),
    // PERFECT_ACT_1_PL, from PERFECT_ACT_1_DU.
    relation!(PERFECT_ACT_1_PL, [PERFECT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 225],
    } listed {}, true, None),
    // PERFECT_ACT_2_SG, from PERFECT_ACT_3_SG.
    relation!(PERFECT_ACT_2_SG, [PERFECT_ACT_3_SG], [("~", "~िथ"), ("~ात", "~त्थ"), ("~ाद", "~त्थ"), ("~ान", "~A्थ"), ("~ाप", "~प्थ"), ("~ाम", "~A्थ"), ("~ाय", "~ेथ"), ("~ार", "~र्थ"), ("~ाव", "~ोथ"), ("~ास", "~स्थ"), ("~ौ", "~ाथ")], rules {
        "" => [0 162, 7 10, 6 7, 8 7, 5 6, 10 6, 3 4, 2 3, 1 2, 4 2, 9 2],
        "त" => [0 3, 1 2],
        "द" => [0 6, 2 3],
        "न" => [3 4],
        "प" => [0 2, 4 2],
        "म" => [5 6],
        "य" => [6 7],
        "र" => [7 10, 0 1],
        "ार" => [7 10],
        "व" => [8 7, 0 2],
        "ाव" => [8 7],
        "स" => [0 114, 9 2],
        "ह" => [0 8],
        "ौ" => [10 6],
    } listed {
        1 => [
            "पपात",
        ],
    }, true, None),
    // PERFECT_ACT_2_DU, from PERFECT_ACT_3_SG.
    relation!(PERFECT_ACT_2_DU, [PERFECT_ACT_3_SG], [("~", "~थुः"), ("~चार", "~ेरथुः"), ("~र्च", "~ृBथुः"), ("~र्त", "~ृतथुः"), ("~र्ह", "~ृहथुः"), ("~ान", "~्Aथुः"), ("~ाम", "~्मथुः"), ("~ाय", "~्यथुः"), ("~ार", "~्रथुः"), ("~ाव", "~ुवथुः"), ("~ेद", "~िदथुः"), ("~ोच", "~ुचथुः"), ("~ोध", "~ुधथुः"), ("~ोष", "~ुBथुः"), ("~ोह", "~ुहथुः"), ("~ौ", "~थुः"), ("उवा~", "ऊ~थुः")], rules {
        "" => [0 130, 8 8, 9 7, 15 6, 7 5, 16 4, 3 3, 6 3, 10 3, 14 3, 1 2, 2 2, 4 2, 5 2, 11 2, 12 2, 13 2],
        "च" => [2 2, 11 2, 16 1],
        "त" => [3 3],
        "द" => [0 3, 10 3, 16 1],
        "ध" => [12 2, 0 1],
        "न" => [5 2],
        "म" => [6 3],
        "य" => [7 5],
        "र" => [8 8, 1 2, 0 1],
        "व" => [9 7, 0 3],
        "ाव" => [9 7],
        "ष" => [0 3, 13 2],
        "स" => [0 114],
        "ह" => [0 3, 14 3, 4 2, 16 1],
        "ोह" => [14 3],
        "ौ" => [15 6],
    } listed {}, false, None),
    // PERFECT_ACT_2_PL, from PERFECT_ACT_2_DU.
    relation!(PERFECT_ACT_2_PL, [PERFECT_ACT_2_DU], [("~थुः", "~")], rules {
        "" => [0 225],
    } listed {}, true, None),
    // PERFECT_ACT_3_SG, from PERFECT_ACT_1_SG.
    relation!(PERFECT_ACT_3_SG, [PERFECT_ACT_1_SG], [("~", "~"), ("~ज", "~ाज"), ("~त", "~ात"), ("~द", "~ाद"), ("~न", "~ाA"), ("~प", "~ाप"), ("~म", "~ाम"), ("~य", "~ाय"), ("~र", "~ार"), ("~व", "~ाव"), ("~स", "~ाB"), ("~ह", "~ाह")], rules {
        "" => [0 171, 8 10, 7 7, 9 7, 6 6, 4 5, 3 3, 5 3, 11 3, 1 2, 2 2, 10 2],
        "ज" => [0 4, 1 2],
        "त" => [0 3, 2 2],
        "द" => [0 7, 3 3],
        "न" => [4 5],
        "प" => [5 3, 0 2],
        "म" => [6 6],
        "य" => [7 7],
        "र" => [8 10, 0 1],
        "व" => [9 7, 0 3],
        "स" => [0 114, 10 2],
        "ह" => [0 8, 11 3],
    } listed {
        0 => [
            "आव",
        ],
        2 => [
            "पपत",
        ],
    }, true, None),
    // PERFECT_ACT_3_DU, from PERFECT_ACT_2_DU.
    relation!(PERFECT_ACT_3_DU, [PERFECT_ACT_2_DU], [("~थुः", "~तुः")], rules {
        "" => [0 226],
    } listed {}, true, None),
    // PERFECT_ACT_3_PL, from PERFECT_ACT_2_DU.
    relation!(PERFECT_ACT_3_PL, [PERFECT_ACT_2_DU], [("~थुः", "~ुः")], rules {
        "" => [0 226],
    } listed {}, true, None),
    // PERFECT_MID_1_SG, from PERFECT_ACT_2_PL.
    relation!(PERFECT_MID_1_SG, [PERFECT_ACT_2_PL], [("~", "~े"), ("~मास", "~ंचक्रे")], rules {
        "" => [1 111, 0 100],
        "च" => [0 8],
        "ज" => [0 6],
        "द" => [0 11],
        "ध" => [0 4],
        "प" => [0 6],
        "म" => [0 6],
        "य" => [0 5],
        "र" => [0 11],
        "व" => [0 8],
        "श" => [0 4],
        "ष" => [0 7],
        "स" => [1 111, 0 2],
        "ह" => [0 10],
    } listed {}, true, None),
    // PERFECT_MID_1_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_1_DU, [PERFECT_MID_1_SG], [("~े", "~हे"), ("~े", "~िवहे"), ("~्रे", "~ृवहे")], rules {
        "" => [2 114, 1 100, 0 5],
        "चे" => [1 8],
        "जे" => [1 7],
        "दे" => [1 10],
        "पे" => [1 6],
        "मे" => [1 7],
        "ये" => [1 6],
        "रे" => [2 114, 1 8],
        "क्रे" => [2 112],
        "वे" => [0 5, 1 3],
        "शे" => [1 5],
        "षे" => [1 8],
        "हे" => [1 10],
    } listed {
        1 => [
            "आवे",
        ],
    }, true, None),
    // PERFECT_MID_1_PL, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_1_PL, [PERFECT_MID_1_DU], [("~वहे", "~महे")], rules {
        "" => [0 220],
    } listed {}, true, None),
    // PERFECT_MID_2_SG, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_2_SG, [PERFECT_MID_1_DU], [("~वहे", "~षे")], rules {
        "" => [0 219],
    } listed {}, true, None),
    // PERFECT_MID_2_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_2_DU, [PERFECT_MID_1_SG], [("~े", "~ाथे")], rules {
        "" => [0 220],
    } listed {}, true, None),
    // PERFECT_MID_2_PL, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_2_PL, [PERFECT_MID_1_DU], [("~वहे", "~ध्वे")], rules {
        "" => [0 220],
    } listed {}, true, None),
    // PERFECT_MID_3_SG, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_SG, [PERFECT_MID_1_SG], [], none, true, None),
    // PERFECT_MID_3_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_DU, [PERFECT_MID_1_SG], [("~े", "~ाते")], rules {
        "" => [0 220],
    } listed {}, true, None),
    // PERFECT_MID_3_PL, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_PL, [PERFECT_MID_1_SG], [("~े", "~िरे")], rules {
        "" => [0 220],
    } listed {}, true, None),
    // AORIST_ACT_1_SG, from AORIST_ACT_1_DU.
    relation!(AORIST_ACT_1_SG, [AORIST_ACT_1_DU], [("~व", "~म्"), ("~ाव", "~म्"), ("~ेव", "~यम्"), ("~्व", "~म्")], rules {
        "" => [3 66, 1 24, 0 5, 2 3],
        "ाव" => [1 24, 0 5],
        "ेव" => [2 3],
        "्व" => [3 66],
    } listed {}, true, None),
    // AORIST_ACT_1_DU, from AORIST_MID_1_DU.
    relation!(AORIST_ACT_1_DU, [AORIST_MID_1_DU], [("~हि", "~"), ("~िवहि", "~ाव"), ("~ृक्ष्वहि", "~्राक्B्व"), ("~ृवहि", "~र्व"), ("~ृष्वहि", "~ार्B्व")], rules {
        "" => [0 37, 2 3, 1 2, 3 2, 4 2],
        "्ष्वहि" => [2 3],
    } listed {}, false, None),
    // AORIST_ACT_1_PL, from AORIST_ACT_1_DU.
    relation!(AORIST_ACT_1_PL, [AORIST_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 101],
    } listed {}, true, None),
    // AORIST_ACT_2_SG, from AORIST_ACT_2_PL.
    relation!(AORIST_ACT_2_SG, [AORIST_ACT_2_PL], [("~त", "~"), ("~त", "~Bीः"), ("~त", "~ः"), ("~द्ध", "~त्"), ("~ष्ट", "~क्Bीः"), ("~िष्ट", "~ीः"), ("~्ट", "~ीः"), ("~्त", "~ीः")], rules {
        "" => [2 34, 5 18, 0 12, 6 11, 1 6, 4 4, 7 4, 3 2],
        "ट" => [5 18, 6 11, 4 4],
        "ाष्ट" => [4 4],
        "िष्ट" => [5 18],
        "ैष्ट" => [6 5],
        "त" => [2 34, 0 12, 1 6, 7 4],
        "्त" => [0 12, 1 6, 7 4],
        "स्त" => [7 4],
        "ध" => [3 2],
    } listed {
        1 => [
            "अकाङ्क्त", "अताप्त", "अधाक्त", "अनौत्त", "अभाक्त", "अवार्क्त",
        ],
    }, true, None),
    // AORIST_ACT_2_DU, from AORIST_ACT_1_DU.
    relation!(AORIST_ACT_2_DU, [AORIST_ACT_1_DU], [("~क्ष्व", "~ष्टम्"), ("~ज्व", "~क्तम्"), ("~द्व", "~त्तम्"), ("~ध्व", "~द्Bम्"), ("~व", "~टम्"), ("~व", "~तम्"), ("~श्व", "~ष्टम्"), ("~ष्व", "~तम्"), ("~स्व", "~तम्"), ("~ाव", "~तम्")], rules {
        "" => [4 31, 9 24, 5 20, 7 6, 0 4, 1 3, 2 3, 3 2, 6 2, 8 2],
        "ाव" => [9 24, 5 5],
        "ेव" => [5 3],
        "्व" => [4 31, 5 10, 7 6, 0 4, 1 3, 2 3, 3 2, 6 2, 8 2],
        "ज्व" => [1 3],
        "द्व" => [2 3],
        "ध्व" => [3 2],
        "श्व" => [6 2],
        "ष्व" => [4 31, 7 6, 0 4],
        "िष्व" => [4 18],
        "्ष्व" => [7 6, 4 5, 0 4],
        "स्व" => [5 5, 8 2],
    } listed {
        5 => [
            "अवर्त्व",
        ],
    }, true, None),
    // AORIST_ACT_2_PL, from AORIST_ACT_2_DU.
    relation!(AORIST_ACT_2_PL, [AORIST_ACT_2_DU], [("~म्", "~")], rules {
        "" => [0 101],
    } listed {}, true, None),
    // AORIST_ACT_3_SG, from AORIST_ACT_2_SG.
    relation!(AORIST_ACT_3_SG, [AORIST_ACT_2_SG], [("~", "~"), ("~ः", "~त्")], rules {
        "" => [1 81, 0 20],
        "ः" => [1 81, 0 3],
        "्" => [0 17],
    } listed {
        0 => [
            "अकः", "अघः",
        ],
    }, true, None),
    // AORIST_ACT_3_DU, from AORIST_ACT_2_DU.
    relation!(AORIST_ACT_3_DU, [AORIST_ACT_2_DU], [("~म्", "~ाम्")], rules {
        "" => [0 101],
    } listed {}, true, None),
    // AORIST_ACT_3_PL, from AORIST_ACT_1_DU.
    relation!(AORIST_ACT_3_PL, [AORIST_ACT_1_DU], [("~र्व", "~्रन्"), ("~ाव", "~न्"), ("~ाव", "~ुः"), ("~ेद्व", "~िदA्"), ("~ेव", "~्यA्"), ("~ोज्व", "~ुजA्"), ("~्व", "~ुः")], rules {
        "" => [6 51, 1 24, 2 5, 0 2, 3 2, 4 2, 5 2],
        "ाव" => [1 24, 2 5],
        "ेव" => [4 2],
        "्व" => [6 51, 0 2, 3 2, 5 2],
        "ज्व" => [5 2],
        "द्व" => [3 2],
        "र्व" => [0 2],
        "ष्व" => [6 42],
    } listed {}, false, None),
    // AORIST_MID_1_SG, from CONDITIONAL_MID_1_SG.
    relation!(AORIST_MID_1_SG, [CONDITIONAL_MID_1_SG], [("~्ये", "~ि")], rules {
        "" => [0 17],
    } listed {}, true, None),
    // AORIST_MID_1_DU, from AORIST_MID_3_PL.
    relation!(AORIST_MID_1_DU, [AORIST_MID_3_PL], [("~त", "~्वहि"), ("~न्त", "~ावहि"), ("~्नत", "~A्वहि"), ("~्रत", "~ृवहि")], rules {
        "" => [0 54, 1 18, 3 3, 2 2],
        "नत" => [2 2, 0 1],
        "रत" => [3 3, 0 1],
        "षत" => [0 39],
        "्त" => [1 18],
    } listed {}, false, None),
    // AORIST_MID_1_PL, from AORIST_MID_1_DU.
    relation!(AORIST_MID_1_PL, [AORIST_MID_1_DU], [("~वहि", "~महि")], rules {
        "" => [0 81],
    } listed {}, true, None),
    // AORIST_MID_2_SG, from AORIST_MID_3_PL.
    relation!(AORIST_MID_2_SG, [AORIST_MID_3_PL], [("~क्षत", "~ष्ठाः"), ("~जत", "~क्थाः"), ("~त", "~िथाः"), ("~त", "~्ठाः"), ("~त", "~्थाः"), ("~न्त", "~थाः"), ("~षत", "~थाः"), ("~्नत", "~थाः"), ("~्रत", "~ृथाः")], rules {
        "" => [3 30, 5 18, 4 5, 0 4, 6 4, 1 3, 8 3, 2 2, 7 2],
        "जत" => [1 3],
        "नत" => [7 2, 4 1],
        "रत" => [8 3, 4 1],
        "षत" => [3 30, 0 4, 6 4],
        "िषत" => [3 23],
        "्षत" => [0 4, 6 4],
        "सत" => [4 3],
        "्त" => [5 18],
    } listed {}, false, None),
    // AORIST_MID_2_DU, from AORIST_MID_1_SG.
    relation!(AORIST_MID_2_DU, [AORIST_MID_1_SG], [("~", "~थाम्"), ("~ि", "~ाथाम्")], rules {
        "" => [1 67, 0 14],
        "ि" => [1 67],
        "े" => [0 14],
    } listed {}, true, None),
    // AORIST_MID_2_PL, from AORIST_MID_3_PL.
    relation!(AORIST_MID_2_PL, [AORIST_MID_3_PL], [("~ंसत", "~न्ध्वम्"), ("~क्षत", "~ग्ध्वम्"), ("~क्षत", "~ड्ढ्वम्"), ("~जत", "~ग्ध्वम्"), ("~त", "~िध्वम्"), ("~त", "~्ध्वम्"), ("~त्सत", "~द्B्वम्"), ("~न्त", "~ध्वम्"), ("~षत", "~ढ्वम्"), ("~्नत", "~ध्वम्"), ("~्रत", "~ृध्वम्")], rules {
        "" => [8 29, 7 18, 1 5, 2 4, 0 3, 3 3, 5 3, 6 3, 10 3, 4 2, 9 2],
        "जत" => [3 3],
        "नत" => [9 2, 5 1],
        "रत" => [10 3, 5 1],
        "षत" => [8 29, 1 5, 2 4],
        "िषत" => [8 22],
        "्षत" => [1 5, 2 4],
        "सत" => [0 3, 6 3],
        "्त" => [7 18],
    } listed {}, false, None),
    // AORIST_MID_3_SG, from AORIST_MID_3_PL.
    relation!(AORIST_MID_3_SG, [AORIST_MID_3_PL], [("~क्षत", "~ष्ट"), ("~जत", "~क्त"), ("~त", "~ित"), ("~त", "~्ट"), ("~त", "~्त"), ("~न्त", "~त"), ("~षत", "~त"), ("~्नत", "~त"), ("~्रत", "~ृत")], rules {
        "" => [3 30, 5 18, 4 5, 0 4, 6 4, 1 3, 8 3, 2 2, 7 2],
        "जत" => [1 3],
        "नत" => [7 2, 4 1],
        "रत" => [8 3, 4 1],
        "षत" => [3 30, 0 4, 6 4],
        "िषत" => [3 23],
        "्षत" => [0 4, 6 4],
        "सत" => [4 3],
        "्त" => [5 18],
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
    relation!(INFINITIVE, [FUTURE_ACT_1_SG], [("~ष्यामि", "~तुम्"), ("~िष्यामि", "~्तुम्")], rules {
        "" => [0 124, 1 3],
    } listed {
        1 => [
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
        "" => [1 459, 0 83, 2 6, 3 2],
        "ीय" => [0 83],
        "ेय" => [1 459, 2 6],
        "ैय" => [3 2],
    } listed {}, true, None),
    // PARTICIPLE_PRES_MID, from IND_MID_1_SG.
    relation!(PARTICIPLE_PRES_MID, [IND_MID_1_SG], [("~े", "~माA"), ("~े", "~माण"), ("~े", "~मान"), ("~े", "~ाA"), ("~ै", "~ाA"), ("~ै", "~ामाA")], rules {
        "" => [0 588, 3 95, 4 6, 1 5, 2 5, 5 2],
        "े" => [0 588, 3 95, 1 5, 2 5],
        "ञ्जे" => [3 5, 0 1],
        "डे" => [0 2, 2 2, 3 1],
        "णे" => [3 11, 0 2],
        "ने" => [3 8, 0 7],
        "ये" => [0 304, 3 5, 1 3, 2 2],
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
    relation!(PARTICIPLE_PERF_ACT, [PERFECT_ACT_2_PL], [("~", "~ांB्"), ("~", "~िवांB्"), ("~", "~्वांB्"), ("~च", "~क्वांB्"), ("~ज", "~ग्वांB्"), ("~्य", "~ीवांB्"), ("~्र", "~ृवांB्")], rules {
        "" => [1 150, 2 44, 6 8, 0 7, 3 5, 5 4, 4 3],
        "च" => [3 5, 1 3],
        "ज" => [4 3, 1 2, 2 1],
        "त" => [2 3, 1 1],
        "द" => [2 7, 1 4],
        "ध" => [2 4, 1 1],
        "म" => [1 6],
        "य" => [5 4, 1 1],
        "र" => [6 8, 1 4, 2 1],
        "्र" => [6 8, 1 1],
        "व" => [0 7, 2 2],
        "ुव" => [0 6],
        "ष" => [2 6, 1 3],
        "स" => [1 111, 2 2],
        "ह" => [2 8, 1 2],
    } listed {
        1 => [
            "ऊच", "ऊष", "पेच", "पेद", "सेद",
        ],
        2 => [
            "आव", "जगृभ", "ससन", "सुषुप",
        ],
        4 => [
            "आनज", "युयुज",
        ],
    }, true, None),
    // PARTICIPLE_PERF_MID, from PERFECT_MID_1_SG.
    relation!(PARTICIPLE_PERF_MID, [PERFECT_MID_1_SG], [("~े", "~ाA")], rules {
        "" => [0 220],
    } listed {}, true, None),
];
