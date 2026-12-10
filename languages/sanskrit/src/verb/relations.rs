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
    relation!(IND_ACT_1_SG, [IND_ACT_2_SG], [("ध~क्षि", "द~ह्मि"), ("~क्षि", "~च्मि"), ("~क्षि", "~ज्मि"), ("~क्षि", "~श्मि"), ("~क्षि", "~ष्मि"), ("~क्षि", "~ह्मि"), ("~त्सि", "~द्मि"), ("~ंसि", "~A्मि"), ("~षि", "~मि"), ("~सि", "~मि"), ("~सि", "~ामि"), ("~ि", "~्मि")], rules {
        "" => [10 459, 8 47, 9 35, 2 8, 6 7, 4 5, 1 4, 5 3, 0 2, 3 2, 7 2, 11 2],
        "षि" => [8 47, 2 8, 4 5, 1 4, 5 3, 0 2, 3 2, 11 1],
        "ोषि" => [8 22],
        "्षि" => [2 8, 8 7, 4 5, 1 4, 5 3, 0 2, 3 2, 11 1],
        "र्षि" => [8 6],
        "सि" => [10 459, 9 35, 6 7, 7 2, 11 1],
        "ंसि" => [7 2],
        "यसि" => [10 229],
        "षसि" => [10 38],
        "ासि" => [9 30],
        "्सि" => [6 7, 9 5],
    } listed {
        2 => [
            "मार्क्षि",
        ],
        3 => [
            "दिदेक्षि", "वक्षि",
        ],
        4 => [
            "द्वेक्षि", "पिनक्षि", "वेक्षि", "वेवेक्षि", "शिनक्षि",
        ],
        5 => [
            "तृणेक्षि", "रेक्षि", "लेक्षि",
        ],
        11 => [
            "ताक्षि",
        ],
    }, false, None),
    // IND_ACT_1_DU, from OPT_ACT_1_PL.
    relation!(IND_ACT_1_DU, [OPT_ACT_1_PL], [("~ुयाम", "~्वः"), ("~्याम", "~िवः"), ("~याम", "~वः"), ("~ेम", "~ावः"), ("~ैम", "~ावः")], rules {
        "" => [3 459, 2 100, 0 12, 1 3, 4 1],
        "ाम" => [2 100, 0 12, 1 3],
        "ुयाम" => [0 12, 2 12],
        "्याम" => [2 49, 1 3],
        "ेम" => [3 459],
    } listed {
        1 => [
            "रुद्याम",
        ],
    }, true, None),
    // IND_ACT_1_PL, from IND_ACT_1_DU.
    relation!(IND_ACT_1_PL, [IND_ACT_1_DU], [("~वः", "~मः")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // IND_ACT_2_SG, from IND_ACT_3_SG.
    relation!(IND_ACT_2_SG, [IND_ACT_3_SG], [("द~ग्धि", "ध~क्षि"), ("~A्ति", "~ंसि"), ("~ष्टि", "~क्षि"), ("~ढि", "~क्षि"), ("~ति", "~षि"), ("~ति", "~सि")], rules {
        "" => [5 501, 4 58, 2 9, 0 2, 1 2, 3 2],
        "टि" => [2 9],
        "ढि" => [3 2],
        "ति" => [5 501, 4 58, 1 2],
        "यति" => [5 229],
        "षति" => [5 38],
        "ाति" => [5 30],
        "िति" => [4 4],
        "ीति" => [4 4],
        "ेति" => [4 6],
        "ोति" => [4 22],
        "ौति" => [4 3],
        "्ति" => [4 18, 5 12, 1 2],
        "क्ति" => [4 12],
        "त्ति" => [5 8],
        "धि" => [0 2],
    } listed {}, true, None),
    // IND_ACT_2_DU, from IND_ACT_3_DU.
    relation!(IND_ACT_2_DU, [IND_ACT_3_DU], [("~टः", "~ठः"), ("~तः", "~थः"), ("~", "~")], rules {
        "" => [1 560, 0 10, 2 7],
        "टः" => [0 10],
        "ढः" => [2 2],
        "तः" => [1 560],
        "धः" => [2 4],
    } listed {}, true, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ः", "~")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // IND_ACT_3_DU, from IMP_ACT_2_PL.
    relation!(IND_ACT_3_DU, [IMP_ACT_2_PL], [("~", "~ः")], rules {
        "" => [0 576],
    } listed {}, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~त्", "~न्ति"), ("~ु", "~न्ति"), ("~्", "~ि")], rules {
        "" => [0 550, 2 26, 1 1],
        "यत्" => [0 233, 2 3],
        "्रत्" => [2 4, 0 1],
    } listed {
        0 => [
            "तक्षत्",
        ],
        2 => [
            "ईरत्", "जिह्रियत्", "तक्षत्", "दिदिशत्", "पापतत्", "बप्सत्", "बिभ्यत्", "बोभुवत्",
            "रोरुवत्", "विषत्", "वेविदत्", "वेविषत्",
        ],
    }, true, None),
    // IND_MID_1_SG, from IMP_MID_1_SG.
    relation!(IND_MID_1_SG, [IMP_MID_1_SG], [("~Aचै", "~ञ्चे"), ("~Aजै", "~ञ्जे"), ("~Aषै", "~ंषे"), ("~रवै", "~ुर्वे"), ("~े~ै", "~ि~े"), ("~ो~ै", "~ु~े"), ("~दै", "~्दे"), ("~यै", "~िये"), ("~यै", "~्ये"), ("~रै", "~्रे"), ("~वै", "~ुवे"), ("~वै", "~्वे"), ("~ै", "~े"), ("~", "~")], rules {
        "" => [12 597, 11 11, 10 8, 4 7, 13 7, 1 4, 6 3, 0 2, 2 2, 3 2, 5 2, 7 2, 8 2, 9 2],
        "चै" => [12 10, 0 2],
        "जै" => [12 19, 1 4, 4 1],
        "नजै" => [1 3],
        "नदै" => [6 3],
        "यै" => [12 297, 7 2, 8 2, 13 2],
        "षयै" => [12 8, 7 2],
        "वै" => [12 17, 11 11, 10 8, 3 2, 13 1],
        "णवै" => [11 5, 10 2],
        "नवै" => [11 5, 10 4],
        "नषै" => [2 2],
        "है" => [12 17, 4 3, 5 1],
        "ेहै" => [4 3, 12 1],
    } listed {
        2 => [
            "पिनषै", "शिनषै",
        ],
        4 => [
            "दिदेशै", "देहै", "द्वेषै", "रेहै", "लेहै",
        ],
        5 => [
            "दोहै",
        ],
        8 => [
            "बिभयै",
        ],
        13 => [
            "प्सै",
        ],
    }, true, None),
    // IND_MID_1_DU, from IND_MID_2_SG.
    relation!(IND_MID_1_DU, [IND_MID_2_SG], [("~ङ्क्षे", "~ंष्वहे"), ("~ङ्क्षे", "~ञ्च्वहे"), ("~ङ्क्षे", "~ञ्ज्वहे"), ("ध~क्षे", "द~ह्वहे"), ("~क्षे", "~ज्वहे"), ("~क्षे", "~ह्वहे"), ("~त्से", "~द्वहे"), ("~त्से", "~ध्वहे"), ("~िषे", "~्वहे"), ("~ुषे", "~्वहे"), ("~षे", "~वहे"), ("~से", "~वहे"), ("~से", "~ावहे"), ("~े", "~्वहे")], rules {
        "" => [12 566, 10 38, 9 12, 11 12, 6 8, 2 5, 4 4, 13 3, 0 2, 1 2, 3 2, 5 2, 7 2, 8 2],
        "षे" => [10 38, 9 12, 2 5, 4 4, 0 2, 1 2, 3 2, 5 2, 8 2, 13 2],
        "िषे" => [10 6, 8 2],
        "ीषे" => [10 18],
        "ुषे" => [9 12, 10 8],
        "्षे" => [2 5, 4 4, 0 2, 1 2, 3 2, 5 2, 10 2, 13 2],
        "से" => [12 566, 11 12, 6 8, 7 2, 13 1],
        "यसे" => [12 296],
        "ासे" => [11 7],
        "्से" => [6 8, 11 5, 7 2],
    } listed {
        0 => [
            "पिङ्क्षे", "शिङ्क्षे",
        ],
        2 => [
            "पिङ्क्षे",
        ],
        4 => [
            "मृक्षे",
        ],
        5 => [
            "रिक्षे", "लिक्षे",
        ],
        7 => [
            "इन्त्से", "रुन्त्से",
        ],
        8 => [
            "ईडिषे", "ईशिषे",
        ],
    }, true, None),
    // IND_MID_1_PL, from IND_MID_1_DU.
    relation!(IND_MID_1_PL, [IND_MID_1_DU], [("~वहे", "~महे")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // IND_MID_2_SG, from IND_MID_3_SG.
    relation!(IND_MID_2_SG, [IND_MID_3_SG], [("~ंष्टे", "~ङ्क्षे"), ("द~ग्धे", "ध~क्षे"), ("~द्धे", "~त्से"), ("~ष्टे", "~क्षे"), ("~ीढे", "~िक्षे"), ("~ते", "~षे"), ("~ते", "~से")], rules {
        "" => [6 589, 5 60, 3 5, 0 2, 1 2, 2 2, 4 1],
        "टे" => [3 5, 0 2],
        "ते" => [6 589, 5 60],
        "यते" => [6 296],
        "षते" => [6 43],
        "िते" => [5 6],
        "ीते" => [5 18],
        "ुते" => [5 20],
        "्ते" => [6 15, 5 12],
        "क्ते" => [5 11],
        "त्ते" => [6 11],
        "धे" => [1 2, 2 2],
    } listed {
        0 => [
            "पिंष्टे", "शिंष्टे",
        ],
    }, false, None),
    // IND_MID_2_DU, from OPT_MID_1_SG.
    relation!(IND_MID_2_DU, [OPT_MID_1_SG], [("~ीय", "~ाथे"), ("~ेय", "~ाथे"), ("~य", "~थे")], rules {
        "" => [2 567, 0 91, 1 6],
        "ीय" => [0 91],
        "ेय" => [2 566, 1 6],
    } listed {}, true, None),
    // IND_MID_2_PL, from IND_MID_3_SG.
    relation!(IND_MID_2_PL, [IND_MID_3_SG], [("~ंष्टे", "~ण्ड्ढ्वे"), ("~क्ते", "~ग्ध्वे"), ("~त्ते", "~द्ध्वे"), ("~ष्टे", "~ड्ढ्वे"), ("~स्ते", "~द्ध्वे"), ("~ते", "~ध्वे"), ("द~े", "ध~्वे"), ("~े", "~्वे")], rules {
        "" => [5 623, 1 11, 2 11, 3 5, 4 3, 7 3, 0 2, 6 2],
        "टे" => [3 5, 0 2],
        "ते" => [5 623, 1 11, 2 11, 4 3],
        "यते" => [5 296],
        "्ते" => [1 11, 2 11, 4 3, 5 1],
        "क्ते" => [1 11],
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
    // IND_MID_3_SG, from IMP_ACT_2_PL.
    relation!(IND_MID_3_SG, [IMP_ACT_2_PL], [("~", "~े")], rules {
        "" => [0 522],
    } listed {}, true, None),
    // IND_MID_3_DU, from OPT_MID_1_SG.
    relation!(IND_MID_3_DU, [OPT_MID_1_SG], [("~ीय", "~ाते"), ("~ेय", "~ाते"), ("~य", "~ते")], rules {
        "" => [2 567, 0 91, 1 6],
        "ीय" => [0 91],
        "ेय" => [2 566, 1 6],
    } listed {}, true, None),
    // IND_MID_3_PL, from IND_MID_2_SG.
    relation!(IND_MID_3_PL, [IND_MID_2_SG], [("~ङ्क्षे", "~ंषते"), ("~ङ्क्षे", "~ञ्चते"), ("~ङ्क्षे", "~ञ्जते"), ("ध~क्षे", "द~हते"), ("~क्षे", "~जते"), ("~क्षे", "~हते"), ("~त्से", "~दते"), ("~त्से", "~धते"), ("~िषे", "~ते"), ("~ीषे", "~ते"), ("~ुषे", "~्वते"), ("~ृषे", "~्रते"), ("~्षे", "~ते"), ("~्से", "~ते"), ("~्से", "द~े"), ("~षे", "~यते"), ("~षे", "~वते"), ("~से", "~ते"), ("~से", "~न्ते"), ("~े", "~ते")], rules {
        "" => [18 567, 9 17, 10 13, 6 7, 16 7, 17 6, 2 5, 8 5, 13 5, 4 4, 19 3, 0 2, 1 2, 3 2, 5 2, 7 2, 11 2, 12 2, 14 2, 15 2],
        "षे" => [9 17, 10 13, 16 7, 2 5, 8 5, 4 4, 0 2, 1 2, 3 2, 5 2, 11 2, 12 2, 15 2, 19 2],
        "िषे" => [8 5, 15 2],
        "ीषे" => [9 17],
        "ुषे" => [10 13, 16 7],
        "ृषे" => [11 2],
        "्षे" => [2 5, 4 4, 0 2, 1 2, 3 2, 5 2, 12 2, 19 2],
        "से" => [18 567, 6 7, 17 6, 13 5, 7 2, 14 2, 19 1],
        "यसे" => [18 296],
        "ासे" => [17 6, 18 1],
        "्से" => [6 7, 13 5, 7 2, 14 2],
        "स्से" => [13 4],
    } listed {
        0 => [
            "पिङ्क्षे", "शिङ्क्षे",
        ],
        2 => [
            "पिङ्क्षे",
        ],
        5 => [
            "रिक्षे", "लिक्षे",
        ],
        7 => [
            "इन्त्से", "रुन्त्से",
        ],
        12 => [
            "ईर्षे",
        ],
        14 => [
            "दत्से",
        ],
    }, true, None),
    // IMP_ACT_1_SG, from IMP_MID_1_SG.
    relation!(IMP_ACT_1_SG, [IMP_MID_1_SG], [("~ै", "~ाAि"), ("~ै", "~ाणि"), ("~ै", "~ानि")], rules {
        "" => [0 515, 2 5, 1 2],
        "डै" => [2 2, 0 1],
    } listed {}, true, None),
    // IMP_ACT_1_DU, from IMP_MID_1_SG.
    relation!(IMP_ACT_1_DU, [IMP_MID_1_SG], [("~ै", "~ाव")], rules {
        "" => [0 522],
    } listed {}, true, None),
    // IMP_ACT_1_PL, from IMP_ACT_1_DU.
    relation!(IMP_ACT_1_PL, [IMP_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // IMP_ACT_2_SG, from IMP_ACT_2_PL.
    relation!(IMP_ACT_2_SG, [IMP_ACT_2_PL], [("~ंष्ट", "~ण्ड्ढि"), ("~्Aीत", "~ाA"), ("~क्त", "~ग्धि"), ("~त्त", "~द्धि"), ("~त्त", "~ेहि"), ("~ष्ट", "~ड्ढि"), ("~त", "~"), ("~त", "~धि"), ("~त", "~हि"), ("~", "~ि")], rules {
        "" => [6 473, 8 50, 2 12, 3 10, 9 7, 1 6, 5 6, 4 3, 0 2, 7 2],
        "ट" => [5 6, 0 2],
        "ढ" => [9 2],
        "त" => [6 473, 8 50, 2 12, 3 10, 1 6, 4 3, 7 2],
        "जत" => [6 16],
        "दत" => [6 16],
        "यत" => [6 229],
        "रत" => [6 22],
        "षत" => [6 38],
        "हत" => [6 17],
        "ात" => [8 7, 6 1],
        "ित" => [8 7],
        "ीत" => [8 15, 1 6],
        "ुत" => [6 13, 8 12, 7 1],
        "ृत" => [8 5],
        "्त" => [2 12, 3 10, 4 3, 7 1],
        "क्त" => [2 12],
        "त्त" => [3 10, 4 3],
        "ध" => [9 4],
    } listed {
        0 => [
            "पिंष्ट", "शिंष्ट",
        ],
        4 => [
            "दत्त",
        ],
        7 => [
            "ईर्त",
        ],
        8 => [
            "इत", "गत", "बोभूत", "रोरुत",
        ],
    }, true, None),
    // IMP_ACT_2_DU, from IND_ACT_3_DU.
    relation!(IMP_ACT_2_DU, [IND_ACT_3_DU], [("~ः", "~म्")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // IMP_ACT_2_PL, from IND_ACT_2_SG.
    relation!(IMP_ACT_2_PL, [IND_ACT_2_SG], [("~Aक्षि", "~ंष्ट"), ("~Aक्षि", "~ङ्क्त"), ("~Aत्सि", "~न्त्त"), ("~ेक्षि", "~िष्ट"), ("~त्सि", "~्त्त"), ("~दासि", "~त्त"), ("~रोषि", "~ुरुत"), ("~र्षि", "~ृत"), ("~वीषि", "~ूत"), ("~ंसि", "~त"), ("~ासि", "~ीत"), ("~ेषि", "~ित"), ("~ेषि", "~ीत"), ("~ोषि", "~ुत"), ("~ौषि", "~ुत"), ("~षि", "~त"), ("~सि", "~त")], rules {
        "" => [16 470, 13 20, 10 18, 1 5, 7 5, 15 5, 3 4, 4 3, 11 3, 12 3, 14 3, 0 2, 2 2, 5 2, 6 2, 8 2, 9 2],
        "षि" => [13 20, 1 5, 7 5, 15 5, 3 4, 11 3, 12 3, 14 3, 0 2, 6 2, 8 2],
        "िषि" => [15 3],
        "ीषि" => [8 2],
        "ेषि" => [11 3, 12 3],
        "ोषि" => [13 20, 6 2],
        "ौषि" => [14 3],
        "्षि" => [1 5, 7 5, 3 4, 0 2, 15 2],
        "ेक्षि" => [3 4],
        "र्षि" => [7 5],
        "सि" => [16 470, 10 18, 4 3, 2 2, 5 2, 9 2],
        "ंसि" => [9 2],
        "यसि" => [16 229],
        "ासि" => [10 18, 16 8, 5 2],
        "णासि" => [10 11],
        "्सि" => [4 3, 16 3, 2 2],
    } listed {
        0 => [
            "पिनक्षि", "शिनक्षि",
        ],
    }, false, None),
    // IMP_ACT_3_SG, from IND_ACT_3_SG.
    relation!(IMP_ACT_3_SG, [IND_ACT_3_SG], [("~ि", "~ु")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // IMP_ACT_3_DU, from IND_ACT_3_DU.
    relation!(IMP_ACT_3_DU, [IND_ACT_3_DU], [("~ः", "~ाम्")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // IMP_ACT_3_PL, from IND_ACT_3_PL.
    relation!(IMP_ACT_3_PL, [IND_ACT_3_PL], [("~ि", "~ु")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // IMP_MID_1_SG, from IND_MID_2_SG.
    relation!(IMP_MID_1_SG, [IND_MID_2_SG], [("~ङ्क्षे", "~Aचै"), ("~ङ्क्षे", "~Aजै"), ("~ङ्क्षे", "~Aषै"), ("~िक्षे", "~ेहै"), ("~ुरुषे", "~रवै"), ("~्त्से", "~दै"), ("~त्से", "~दै"), ("~ासे", "~ै"), ("~िषे", "~यै"), ("~िषे", "~ै"), ("~ीषे", "~ै"), ("~ुषे", "~वै"), ("~ूषे", "~वै"), ("~ृषे", "~रै"), ("~ेषे", "~यै"), ("~्से", "~ै"), ("~से", "~ै")], rules {
        "" => [16 566, 11 18, 10 16, 7 7, 1 4, 5 3, 6 3, 8 3, 9 3, 15 3, 0 2, 2 2, 3 2, 4 2, 13 2, 12 1, 14 1],
        "षे" => [11 18, 10 16, 1 4, 8 3, 9 3, 0 2, 2 2, 3 2, 4 2, 13 2, 12 1, 14 1],
        "िषे" => [8 3, 9 3],
        "ीषे" => [10 16],
        "ुषे" => [11 18, 4 2],
        "ृषे" => [13 2],
        "्षे" => [1 4, 0 2, 2 2, 3 2],
        "से" => [16 566, 7 7, 5 3, 6 3, 15 3],
        "यसे" => [16 296],
        "ासे" => [7 7],
        "्से" => [5 3, 6 3, 15 3],
    } listed {
        2 => [
            "पिङ्क्षे", "शिङ्क्षे",
        ],
        9 => [
            "ईडिषे",
        ],
        15 => [
            "शास्से",
        ],
    }, false, None),
    // IMP_MID_1_DU, from IMP_MID_1_PL.
    relation!(IMP_MID_1_DU, [IMP_MID_1_PL], [("~महै", "~वहै")], rules {
        "" => [0 662],
    } listed {}, true, None),
    // IMP_MID_1_PL, from IMP_MID_1_SG.
    relation!(IMP_MID_1_PL, [IMP_MID_1_SG], [("~ै", "~ामहै")], rules {
        "" => [0 662],
    } listed {}, true, None),
    // IMP_MID_2_SG, from IND_MID_2_SG.
    relation!(IMP_MID_2_SG, [IND_MID_2_SG], [("~े", "~्व")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // IMP_MID_2_DU, from OPT_MID_1_SG.
    relation!(IMP_MID_2_DU, [OPT_MID_1_SG], [("~ीय", "~ाथाम्"), ("~ेय", "~ाथाम्"), ("~य", "~थाम्")], rules {
        "" => [2 567, 0 91, 1 6],
        "ीय" => [0 91],
        "ेय" => [2 566, 1 6],
    } listed {}, true, None),
    // IMP_MID_2_PL, from IND_MID_2_PL.
    relation!(IMP_MID_2_PL, [IND_MID_2_PL], [("~े", "~म्")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // IMP_MID_3_SG, from IMP_ACT_3_DU.
    relation!(IMP_MID_3_SG, [IMP_ACT_3_DU], [], none, true, None),
    // IMP_MID_3_DU, from OPT_MID_1_SG.
    relation!(IMP_MID_3_DU, [OPT_MID_1_SG], [("~ीय", "~ाताम्"), ("~ेय", "~ाताम्"), ("~य", "~ताम्")], rules {
        "" => [2 567, 0 91, 1 6],
        "ीय" => [0 91],
        "ेय" => [2 566, 1 6],
    } listed {}, true, None),
    // IMP_MID_3_PL, from IND_MID_3_PL.
    relation!(IMP_MID_3_PL, [IND_MID_3_PL], [("~े", "~ाम्")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // OPT_ACT_1_SG, from IND_ACT_2_PL.
    relation!(OPT_ACT_1_SG, [IND_ACT_2_PL], [("~ङ्क्थ", "~ञ्च्याम्"), ("~ङ्क्थ", "~ञ्ज्याम्"), ("~A्ढ", "~ंह्याम्"), ("~क्थ", "~ज्याम्"), ("~ग्ध", "~ह्याम्"), ("~त्थ", "~द्याम्"), ("~द्ध", "~ध्याम्"), ("~ब्ध", "~प्स्याम्"), ("~ष्ठ", "~श्याम्"), ("~िथ", "~्याम्"), ("~ीढ", "~िह्याम्"), ("~ुथ", "~्याम्"), ("~ठ", "~याम्"), ("~थ", "~याम्"), ("~थ", "~ेयम्")], rules {
        "" => [14 459, 13 70, 5 9, 12 6, 1 5, 0 3, 9 3, 3 2, 4 2, 8 2, 11 2, 2 1, 6 1, 7 1, 10 1],
        "ठ" => [12 6, 8 2],
        "थ" => [14 459, 13 70, 5 9, 1 5, 0 3, 9 3, 3 2, 11 2],
        "जथ" => [14 16],
        "दथ" => [14 16],
        "यथ" => [14 229],
        "रथ" => [14 22],
        "षथ" => [14 38],
        "हथ" => [14 17],
        "ाथ" => [13 7],
        "िथ" => [13 4, 9 3],
        "ीथ" => [13 20],
        "ुथ" => [13 24, 11 2],
        "ृथ" => [13 5],
        "्थ" => [5 9, 13 7, 1 5, 0 3, 3 2],
        "क्थ" => [1 5, 0 3, 3 2, 13 1],
        "त्थ" => [5 9, 13 2],
        "ध" => [4 2, 6 1, 7 1],
    } listed {
        8 => [
            "उष्ठ", "दिदिष्ठ",
        ],
    }, false, None),
    // OPT_ACT_1_DU, from IND_ACT_2_PL.
    relation!(OPT_ACT_1_DU, [IND_ACT_2_PL], [("~ङ्क्थ", "~ञ्च्याव"), ("~ङ्क्थ", "~ञ्ज्याव"), ("~A्ढ", "~ंह्याव"), ("~क्थ", "~ज्याव"), ("~ग्ध", "~ह्याव"), ("~त्थ", "~द्याव"), ("~द्ध", "~ध्याव"), ("~ब्ध", "~प्स्याव"), ("~ष्ठ", "~श्याव"), ("~िथ", "~्याव"), ("~ीढ", "~िह्याव"), ("~ुथ", "~्याव"), ("~ठ", "~याव"), ("~थ", "~याव"), ("~थ", "~ेव")], rules {
        "" => [14 459, 13 70, 5 9, 12 6, 1 5, 0 3, 9 3, 3 2, 4 2, 8 2, 11 2, 2 1, 6 1, 7 1, 10 1],
        "ठ" => [12 6, 8 2],
        "थ" => [14 459, 13 70, 5 9, 1 5, 0 3, 9 3, 3 2, 11 2],
        "जथ" => [14 16],
        "दथ" => [14 16],
        "यथ" => [14 229],
        "रथ" => [14 22],
        "षथ" => [14 38],
        "हथ" => [14 17],
        "ाथ" => [13 7],
        "िथ" => [13 4, 9 3],
        "ीथ" => [13 20],
        "ुथ" => [13 24, 11 2],
        "ृथ" => [13 5],
        "्थ" => [5 9, 13 7, 1 5, 0 3, 3 2],
        "क्थ" => [1 5, 0 3, 3 2, 13 1],
        "त्थ" => [5 9, 13 2],
        "ध" => [4 2, 6 1, 7 1],
    } listed {
        8 => [
            "उष्ठ", "दिदिष्ठ",
        ],
    }, false, None),
    // OPT_ACT_1_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_1_PL, [OPT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // OPT_ACT_2_SG, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_SG, [OPT_ACT_1_DU], [("~व", "~ः")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // OPT_ACT_2_DU, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_DU, [OPT_ACT_1_DU], [("~व", "~तम्")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // OPT_ACT_2_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_PL, [OPT_ACT_1_DU], [("~व", "~त")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // OPT_ACT_3_SG, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_SG, [OPT_ACT_1_DU], [("~व", "~त्")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // OPT_ACT_3_DU, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_DU, [OPT_ACT_1_DU], [("~व", "~ताम्")], rules {
        "" => [0 577],
    } listed {}, true, None),
    // OPT_ACT_3_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_PL, [OPT_ACT_1_DU], [("~ाव", "~ुः"), ("~व", "~युः")], rules {
        "" => [1 460, 0 117],
        "ाव" => [0 117],
        "ेव" => [1 459],
    } listed {}, true, None),
    // OPT_MID_1_SG, from OPT_MID_2_PL.
    relation!(OPT_MID_1_SG, [OPT_MID_2_PL], [("~ध्वम्", "~य")], rules {
        "" => [0 650],
    } listed {}, true, None),
    // OPT_MID_1_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_1_DU, [OPT_MID_1_SG], [("~य", "~वहि")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // OPT_MID_1_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_1_PL, [OPT_MID_1_SG], [("~य", "~महि")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // OPT_MID_2_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_2_SG, [OPT_MID_1_SG], [("~य", "~थाः")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // OPT_MID_2_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_2_DU, [OPT_MID_1_SG], [("~", "~ाथाम्")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // OPT_MID_2_PL, from IND_MID_2_SG.
    relation!(OPT_MID_2_PL, [IND_MID_2_SG], [("~ङ्क्षे", "~ंषीध्वम्"), ("~ङ्क्षे", "~ञ्चीध्वम्"), ("~ङ्क्षे", "~ञ्जीध्वम्"), ("ध~क्षे", "द~हीध्वम्"), ("~क्षे", "~जीध्वम्"), ("~क्षे", "~हीध्वम्"), ("~त्से", "~दीध्वम्"), ("~त्से", "~धीध्वम्"), ("~ासे", "~ेध्वम्"), ("~िषे", "~ीध्वम्"), ("~ुषे", "~्वीध्वम्"), ("~ृषे", "~्रीध्वम्"), ("~्षे", "~ीध्वम्"), ("~्से", "~ीध्वम्"), ("~षे", "~ध्वम्"), ("~षे", "~यीध्वम्"), ("~षे", "~वीध्वम्"), ("~से", "~ेध्वम्"), ("~े", "~ीध्वम्")], rules {
        "" => [17 566, 10 13, 6 8, 16 7, 8 6, 2 5, 9 5, 13 5, 4 4, 18 3, 0 2, 1 2, 3 2, 5 2, 7 2, 11 2, 12 2, 14 2, 15 2],
        "षे" => [10 13, 16 7, 2 5, 9 5, 4 4, 0 2, 1 2, 3 2, 5 2, 11 2, 12 2, 14 2, 15 2, 18 2],
        "िषे" => [9 5, 15 2],
        "ीषे" => [14 2],
        "ुषे" => [10 13, 16 7],
        "ृषे" => [11 2],
        "्षे" => [2 5, 4 4, 0 2, 1 2, 3 2, 5 2, 12 2, 18 2],
        "से" => [17 566, 6 8, 8 6, 13 5, 7 2, 18 1],
        "यसे" => [17 296],
        "ासे" => [8 6],
        "्से" => [6 8, 13 5, 7 2],
    } listed {
        0 => [
            "पिङ्क्षे", "शिङ्क्षे",
        ],
        2 => [
            "पिङ्क्षे",
        ],
        5 => [
            "रिक्षे", "लिक्षे",
        ],
        7 => [
            "इन्त्से", "रुन्त्से",
        ],
        12 => [
            "ईर्षे",
        ],
    }, true, None),
    // OPT_MID_3_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_3_SG, [OPT_MID_1_SG], [("~य", "~त")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // OPT_MID_3_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_3_DU, [OPT_MID_1_SG], [("~", "~ाताम्")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // OPT_MID_3_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_3_PL, [OPT_MID_1_SG], [("~य", "~रन्")], rules {
        "" => [0 665],
    } listed {}, true, None),
    // SUBJ_ACT_1_SG, from IMP_ACT_1_SG.
    relation!(SUBJ_ACT_1_SG, [IMP_ACT_1_SG], [], none, true, None),
    // SUBJ_ACT_1_DU, from IMP_ACT_1_DU.
    relation!(SUBJ_ACT_1_DU, [IMP_ACT_1_DU], [], none, true, None),
    // SUBJ_ACT_1_PL, from IMP_ACT_1_PL.
    relation!(SUBJ_ACT_1_PL, [IMP_ACT_1_PL], [], none, true, None),
    // SUBJ_ACT_2_SG, from SUBJ_MID_2_SG.
    relation!(SUBJ_ACT_2_SG, [SUBJ_MID_2_SG], [("~से", "~ः")], rules {
        "" => [0 500],
    } listed {}, true, None),
    // SUBJ_ACT_2_DU, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_2_DU, [SUBJ_ACT_2_SG], [("~ः", "~थः")], rules {
        "" => [0 553],
    } listed {}, true, None),
    // SUBJ_ACT_2_PL, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_2_PL, [SUBJ_ACT_2_SG], [("~ः", "~थ")], rules {
        "" => [0 553],
    } listed {}, true, None),
    // SUBJ_ACT_3_SG, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_SG, [SUBJ_ACT_2_SG], [("~ः", "~त्")], rules {
        "" => [0 553],
    } listed {}, true, None),
    // SUBJ_ACT_3_DU, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_DU, [SUBJ_ACT_2_SG], [("~ः", "~तः")], rules {
        "" => [0 553],
    } listed {}, true, None),
    // SUBJ_ACT_3_PL, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_PL, [SUBJ_ACT_2_SG], [("~ः", "~न्")], rules {
        "" => [0 553],
    } listed {}, true, None),
    // SUBJ_MID_1_SG, from IMP_MID_1_SG.
    relation!(SUBJ_MID_1_SG, [IMP_MID_1_SG], [], none, true, None),
    // SUBJ_MID_1_DU, from IMP_MID_1_DU.
    relation!(SUBJ_MID_1_DU, [IMP_MID_1_DU], [], none, true, None),
    // SUBJ_MID_1_PL, from IMP_MID_1_PL.
    relation!(SUBJ_MID_1_PL, [IMP_MID_1_PL], [], none, true, None),
    // SUBJ_MID_2_SG, from IMP_MID_1_PL.
    relation!(SUBJ_MID_2_SG, [IMP_MID_1_PL], [("~ामहै", "~से"), ("~महै", "~से")], rules {
        "" => [1 569, 0 69],
        "यामहै" => [1 290, 0 6],
        "वामहै" => [0 21, 1 18],
        "नवामहै" => [0 9],
    } listed {
        0 => [
            "असामहै", "इनधामहै", "ईडामहै", "ईशामहै", "दिदेशामहै", "देहामहै", "दोहामहै", "द्वेषामहै",
            "पिनषामहै", "बिभयामहै", "मार्जामहै", "रुणधामहै", "रेहामहै", "लेहामहै", "शासामहै",
            "शिनषामहै", "हिनसामहै",
        ],
    }, true, None),
    // SUBJ_MID_2_DU, from IMP_MID_1_SG.
    relation!(SUBJ_MID_2_DU, [IMP_MID_1_SG], [("~", "~थे")], rules {
        "" => [0 638],
    } listed {}, true, None),
    // SUBJ_MID_2_PL, from OPT_MID_1_SG.
    relation!(SUBJ_MID_2_PL, [OPT_MID_1_SG], [("~ुर्वीय", "~रवध्वे"), ("~ञ्चीय", "~Aचध्वे"), ("~ञ्जीय", "~Aजध्वे"), ("~ंषीय", "~Aषध्वे"), ("~ि~ीय", "~े~ध्वे"), ("~ियीय", "~यध्वे"), ("~ु~ीय", "~ो~ध्वे"), ("~ुवीय", "~वध्वे"), ("~्दीय", "~दध्वे"), ("~्यीय", "~यध्वे"), ("~्रीय", "~रध्वे"), ("~्वीय", "~वध्वे"), ("~ीय", "~ध्वे"), ("~ीय", "~ाध्वे"), ("~ेय", "~ाध्वे"), ("~ेय", "~ाध्वै"), ("~ैय", "~ाध्वै")], rules {
        "" => [15 542, 13 20, 12 12, 11 11, 7 8, 4 7, 14 6, 2 4, 8 3, 0 2, 1 2, 3 2, 5 2, 6 2, 9 2, 10 2, 16 1],
        "ीय" => [13 20, 12 12, 11 11, 7 8, 4 7, 2 4, 8 3, 0 2, 1 2, 3 2, 5 2, 6 2, 9 2, 10 2],
        "चीय" => [1 2],
        "जीय" => [2 4, 4 1, 12 1],
        "णीय" => [13 10],
        "्दीय" => [8 3],
        "नीय" => [13 5, 12 1],
        "यीय" => [5 2, 9 2, 12 1],
        "रीय" => [10 2],
        "वीय" => [11 11, 7 8, 0 2],
        "ुवीय" => [7 8],
        "्वीय" => [11 11, 0 2],
        "ंषीय" => [3 2],
        "सीय" => [12 3],
        "हीय" => [4 3, 6 1],
        "ेय" => [15 542, 14 6],
    } listed {
        4 => [
            "दिदिशीय", "द्विषीय",
        ],
        6 => [
            "दुहीय",
        ],
        12 => [
            "ईडीय",
        ],
    }, false, None),
    // SUBJ_MID_3_SG, from SUBJ_MID_2_SG.
    relation!(SUBJ_MID_3_SG, [SUBJ_MID_2_SG], [("~से", "~ते")], rules {
        "" => [0 638],
    } listed {}, true, None),
    // SUBJ_MID_3_DU, from IMP_MID_1_SG.
    relation!(SUBJ_MID_3_DU, [IMP_MID_1_SG], [("~", "~ते")], rules {
        "" => [0 638],
    } listed {}, true, None),
    // SUBJ_MID_3_PL, from IMP_MID_1_SG.
    relation!(SUBJ_MID_3_PL, [IMP_MID_1_SG], [("~ै", "~न्त"), ("~ै", "~ान्त")], rules {
        "" => [0 611, 1 27],
        "णै" => [1 10, 0 2],
        "ददै" => [1 2],
        "दधै" => [1 2],
        "नै" => [0 7, 1 5],
        "यै" => [0 294, 1 2],
    } listed {
        1 => [
            "प्सै",
        ],
    }, true, None),
    // IMPERFECT_ACT_1_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_2_SG], [("~ध~क्", "~द~हम्"), ("~क्", "~चम्"), ("~क्", "~जम्"), ("~ट्", "~षम्"), ("~ट्", "~हम्"), ("~त्", "~दम्"), ("~ीः", "~म्"), ("~ेः", "~यम्"), ("~ोः", "~वम्"), ("~ौः", "~वम्"), ("~ः", "~म्"), ("~ः", "~रम्"), ("~ः", "~सम्"), ("~्", "~म्")], rules {
        "" => [10 446, 8 21, 2 7, 6 7, 11 6, 5 5, 7 5, 1 4, 3 4, 12 4, 4 3, 9 3, 13 3, 0 2],
        "ः" => [10 446, 8 21, 6 7, 11 6, 7 5, 12 4, 9 3],
        "यः" => [10 202, 11 1],
        "षः" => [10 37],
        "ीः" => [6 7],
        "ेः" => [7 5],
        "ोः" => [8 21],
        "ौः" => [9 3],
        "्" => [2 7, 5 5, 1 4, 3 4, 4 3, 13 3, 0 2],
        "क्" => [2 7, 1 4, 0 2, 13 1],
        "ट्" => [3 4, 4 3],
        "त्" => [5 5, 13 1],
    } listed {
        0 => [
            "अधेक्", "अधोक्",
        ],
        4 => [
            "अतृणेट्", "अरेट्", "अलेट्",
        ],
    }, true, None),
    // IMPERFECT_ACT_1_DU, from IMPERFECT_MID_1_DU.
    relation!(IMPERFECT_ACT_1_DU, [IMPERFECT_MID_1_DU], [("~हि", "~")], rules {
        "" => [0 475],
    } listed {}, true, None),
    // IMPERFECT_ACT_1_PL, from IMPERFECT_ACT_1_DU.
    relation!(IMPERFECT_ACT_1_PL, [IMPERFECT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 530],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_PL], [("~ङ्क्त", "~Aक्"), ("~न्त्त", "~Aत्"), ("~ंष्ट", "~Aट्"), ("~धत्त", "~दधाः"), ("~िष्ट", "~ेट्"), ("~ुरुत", "~रोः"), ("~्त्त", "~त्"), ("~Aुत", "~नोः"), ("~त्त", "~दाः"), ("~ब्ध", "~भः"), ("~ि~त", "~े~"), ("~ित", "~ीः"), ("~ित", "~ेः"), ("~ीढ", "~ेट्"), ("~ीत", "~ाः"), ("~ीत", "~ेः"), ("~ुत", "~ोः"), ("~ुत", "~ौः"), ("~ूत", "~वीः"), ("~ृत", "~ः"), ("~्ढ", "~ेट्"), ("~्त", "~ीः"), ("~त", "~"), ("~त", "~A्"), ("~त", "~ः")], rules {
        "" => [24 425, 14 17, 16 17, 0 7, 19 5, 4 3, 6 3, 10 3, 15 3, 17 3, 1 2, 2 2, 3 2, 5 2, 7 2, 8 2, 11 2, 12 2, 18 2, 21 2, 22 2, 23 2, 9 1, 13 1, 20 1],
        "ट" => [4 3, 2 2],
        "जत" => [24 16],
        "दत" => [24 14],
        "यत" => [24 202],
        "रत" => [24 19],
        "षत" => [24 37],
        "ित" => [11 2, 12 2],
        "ीत" => [14 17, 15 3],
        "ुत" => [16 17, 17 3, 5 2, 7 2],
        "ूत" => [18 2],
        "ृत" => [19 5],
        "्त" => [0 7, 6 3, 10 3, 1 2, 3 2, 8 2, 21 2, 22 2],
        "क्त" => [0 7, 22 2, 10 1],
        "्त्त" => [6 3, 1 2],
    } listed {}, false, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_MID_2_SG.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_MID_2_SG], [("~ठाः", "~टम्"), ("~थाः", "~तम्"), ("~ाः", "~म्")], rules {
        "" => [1 465, 0 5, 2 5],
        "ठाः" => [0 5],
        "थाः" => [1 465],
        "धाः" => [2 3],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_2_DU], [("~म्", "~")], rules {
        "" => [0 530],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~ः", "~त्"), ("~", "~")], rules {
        "" => [0 484, 1 46],
        "ः" => [0 484, 1 10],
        "्" => [1 36],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~म्", "~ाम्")], rules {
        "" => [0 530],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_DU.
    relation!(IMPERFECT_ACT_3_PL, [IMPERFECT_ACT_1_DU], [("~ाव", "~न्"), ("~ाव", "~ुः"), ("~िव", "~A्"), ("~ीव", "~A्"), ("~ीव", "~ुः"), ("~ुव", "~वुः"), ("~ृव", "~रुः"), ("~्व", "~न्"), ("~्व", "~ुः"), ("~", "~न्")], rules {
        "" => [0 416, 7 32, 9 21, 3 15, 8 12, 1 7, 2 3, 6 3, 4 2, 5 2],
        "ाव" => [0 416, 1 7],
        "िव" => [2 3],
        "ीव" => [3 15, 4 2],
        "ुव" => [9 10, 5 2],
        "ृव" => [6 3],
        "्व" => [7 32, 8 12, 9 11],
        "न्व" => [9 7],
    } listed {
        1 => [
            "आयाव",
        ],
        5 => [
            "अजुहुव", "अरोरुव",
        ],
        8 => [
            "अतक्ष्व", "अदद्व", "अदध्व", "अदिदिश्व", "अनेनिज्व", "अपापत्व", "अबप्स्व", "अविष्व",
            "अवेविद्व", "अवेविष्व", "अश्रद्दध्व", "सम्प्रादद्व",
        ],
        9 => [
            "अकुर्व",
        ],
    }, true, None),
    // IMPERFECT_MID_1_SG, from OPT_MID_1_SG.
    relation!(IMPERFECT_MID_1_SG, [OPT_MID_1_SG], [("उत्~य", "उद~"), ("उल्~य", "उद~"), ("सम्~य", "सम~"), ("~ि~य", "~्य~"), ("ई~ीय", "ऐ~ि"), ("~ीय", "~ि"), ("~ीय", "अच्~ि"), ("~ीय", "अ‹~ि"), ("ई~य", "ऐ~"), ("उ~य", "औ~"), ("~य", "~"), ("~य", "अ‹~")], rules {
        "" => [11 473, 7 73, 10 10, 3 3, 4 3, 8 3, 0 2, 1 2, 2 2, 5 2, 6 2, 9 2],
        "ीय" => [7 73, 4 3, 5 2, 6 2],
        "ेय" => [11 472, 10 10, 3 3, 8 3, 0 2, 1 2, 2 2, 9 2],
    } listed {
        5 => [
            "आसीय",
        ],
        6 => [
            "छृन्दीय",
        ],
    }, true, None),
    // IMPERFECT_MID_1_DU, from IMPERFECT_MID_1_SG.
    relation!(IMPERFECT_MID_1_DU, [IMPERFECT_MID_1_SG], [("~्रि", "~ृवहि"), ("~ि", "~हि"), ("~ि", "~ीवहि"), ("~ि", "~्वहि"), ("~े", "~ावहि"), ("~", "~वहि")], rules {
        "" => [4 506, 3 42, 1 16, 2 16, 0 2, 5 2],
        "ि" => [3 42, 1 16, 2 16, 0 2, 5 2],
        "जि" => [3 9],
        "णि" => [2 9],
        "दि" => [3 8, 5 1],
        "नि" => [2 5],
        "रि" => [0 2, 3 1],
        "वि" => [1 16],
        "सि" => [3 5],
        "े" => [4 506],
    } listed {
        5 => [
            "अरुदि",
        ],
    }, true, None),
    // IMPERFECT_MID_1_PL, from IMPERFECT_MID_1_DU.
    relation!(IMPERFECT_MID_1_PL, [IMPERFECT_MID_1_DU], [("~वहि", "~महि")], rules {
        "" => [0 594],
    } listed {}, true, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_MID_2_PL.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_MID_2_PL], [("~ण्ड्ढ्वम्", "~ंष्ठाः"), ("~ग्ध्वम्", "~क्थाः"), ("~ड्ढ्वम्", "~ष्ठाः"), ("~द्ध्वम्", "~त्थाः"), ("~द्ध्वम्", "~स्थाः"), ("अध~्वम्", "अद~ाः"), ("~ध्वम्", "~थाः"), ("~्वम्", "~ाः")], rules {
        "" => [6 553, 1 11, 3 11, 2 4, 4 4, 7 3, 0 2, 5 2],
        "ढ्वम्" => [2 4, 0 2, 7 1],
        "यध्वम्" => [6 255],
        "्ध्वम्" => [1 11, 3 11, 4 4, 5 2, 7 2, 6 1],
        "ग्ध्वम्" => [1 11, 5 2],
        "द्ध्वम्" => [3 11, 4 4, 7 2],
    } listed {
        0 => [
            "अपिण्ड्ढ्वम्", "अशिण्ड्ढ्वम्",
        ],
        3 => [
            "आद्ध्वम्",
        ],
        4 => [
            "अवद्ध्वम्", "अशाद्ध्वम्", "आद्ध्वम्",
        ],
        6 => [
            "अध्यगच्छध्वम्",
        ],
        7 => [
            "अरुन्द्ध्वम्", "ऐन्द्ध्वम्",
        ],
    }, true, None),
    // IMPERFECT_MID_2_DU, from IMP_MID_2_DU.
    relation!(IMPERFECT_MID_2_DU, [IMP_MID_2_DU], [("उत्~", "उद~"), ("उल्~", "उद~"), ("सम्~", "सम~"), ("~ि~", "~्य~"), ("ई~", "ऐ~"), ("उ~", "औ~"), ("~", "~"), ("~", "अच्~"), ("~", "अ‹~")], rules {
        "" => [8 547, 6 12, 4 6, 3 3, 7 3, 0 2, 1 2, 2 2, 5 2],
    } listed {
        6 => [
            "आसाथाम्",
        ],
        7 => [
            "छृन्दाथाम्",
        ],
    }, true, None),
    // IMPERFECT_MID_2_PL, from IMP_MID_2_PL.
    relation!(IMPERFECT_MID_2_PL, [IMP_MID_2_PL], [("उत्~", "उद~"), ("उल्~", "उद~"), ("सम्~", "सम~"), ("~ि~", "~्य~"), ("ई~", "ऐ~"), ("उ~", "औ~"), ("~", "~"), ("~", "अच्~"), ("~", "अ‹~")], rules {
        "" => [8 549, 6 12, 4 6, 3 3, 7 3, 0 2, 1 2, 2 2, 5 2],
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
        "" => [0 594],
    } listed {}, true, None),
    // IMPERFECT_MID_3_PL, from IMPERFECT_MID_1_SG.
    relation!(IMPERFECT_MID_3_PL, [IMPERFECT_MID_1_SG], [("~ि", "~त"), ("~े", "~न्त"), ("~े", "~ात"), ("~ै", "~ाA्त")], rules {
        "" => [1 500, 0 86, 2 6, 3 1],
        "ि" => [0 86],
        "े" => [1 500, 2 6],
    } listed {
        2 => [
            "आये",
        ],
    }, true, None),
    // FUTURE_ACT_1_SG, from FUTURE_MID_1_SG.
    relation!(FUTURE_ACT_1_SG, [FUTURE_MID_1_SG], [("~े", "~ामि")], rules {
        "" => [0 163],
    } listed {}, true, None),
    // FUTURE_ACT_1_DU, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_1_DU, [FUTURE_ACT_1_SG], [("~मि", "~वः")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // FUTURE_ACT_1_PL, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_1_PL, [FUTURE_ACT_1_SG], [("~ि", "~ः")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // FUTURE_ACT_2_SG, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_2_SG, [FUTURE_ACT_1_SG], [("~ामि", "~सि")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // FUTURE_ACT_2_DU, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_2_DU, [FUTURE_ACT_1_SG], [("~ामि", "~थः")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // FUTURE_ACT_2_PL, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_2_PL, [FUTURE_ACT_1_SG], [("~ामि", "~थ")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // FUTURE_ACT_3_SG, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_3_SG, [FUTURE_ACT_1_SG], [("~ामि", "~ति")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // FUTURE_ACT_3_DU, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_3_DU, [FUTURE_ACT_1_SG], [("~ामि", "~तः")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // FUTURE_ACT_3_PL, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_3_PL, [FUTURE_ACT_1_SG], [("~ामि", "~न्ति")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // FUTURE_MID_1_SG, from IND_MID_3_SG.
    relation!(FUTURE_MID_1_SG, [IND_MID_3_SG], [("~ीढे", "~ेक्ष्ये"), ("~ते", "~िष्ये")], rules {
        "" => [1 121, 0 1],
    } listed {}, true, None),
    // FUTURE_MID_1_DU, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_1_DU, [FUTURE_MID_1_SG], [("~े", "~ावहे")], rules {
        "" => [0 169],
    } listed {}, true, None),
    // FUTURE_MID_1_PL, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_1_PL, [FUTURE_MID_1_SG], [("~े", "~ामहे")], rules {
        "" => [0 169],
    } listed {}, true, None),
    // FUTURE_MID_2_SG, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_2_SG, [FUTURE_MID_1_SG], [("~े", "~से")], rules {
        "" => [0 169],
    } listed {}, true, None),
    // FUTURE_MID_2_DU, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_2_DU, [FUTURE_MID_1_SG], [("~", "~थे")], rules {
        "" => [0 169],
    } listed {}, true, None),
    // FUTURE_MID_2_PL, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_2_PL, [FUTURE_MID_1_SG], [("~े", "~ध्वे")], rules {
        "" => [0 169],
    } listed {}, true, None),
    // FUTURE_MID_3_SG, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_3_SG, [FUTURE_MID_1_SG], [("~े", "~ते")], rules {
        "" => [0 169],
    } listed {}, true, None),
    // FUTURE_MID_3_DU, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_3_DU, [FUTURE_MID_1_SG], [("~", "~ते")], rules {
        "" => [0 169],
    } listed {}, true, None),
    // FUTURE_MID_3_PL, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_3_PL, [FUTURE_MID_1_SG], [("~े", "~न्ते")], rules {
        "" => [0 169],
    } listed {}, true, None),
    // CONDITIONAL_ACT_1_SG, from FUTURE_ACT_1_SG.
    relation!(CONDITIONAL_ACT_1_SG, [FUTURE_ACT_1_SG], [("~ामि", "अ‹~म्")], rules {
        "" => [0 158],
    } listed {}, true, None),
    // CONDITIONAL_ACT_1_DU, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_1_DU, [CONDITIONAL_ACT_1_SG], [("~म्", "~ाव")], rules {
        "" => [0 163],
    } listed {}, true, None),
    // CONDITIONAL_ACT_1_PL, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_1_PL, [CONDITIONAL_ACT_1_SG], [("~म्", "~ाम")], rules {
        "" => [0 163],
    } listed {}, true, None),
    // CONDITIONAL_ACT_2_SG, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_2_SG, [CONDITIONAL_ACT_1_SG], [("~म्", "~ः")], rules {
        "" => [0 163],
    } listed {}, true, None),
    // CONDITIONAL_ACT_2_DU, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_2_DU, [CONDITIONAL_ACT_1_SG], [("~म्", "~तम्")], rules {
        "" => [0 163],
    } listed {}, true, None),
    // CONDITIONAL_ACT_2_PL, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_2_PL, [CONDITIONAL_ACT_1_SG], [("~म्", "~त")], rules {
        "" => [0 163],
    } listed {}, true, None),
    // CONDITIONAL_ACT_3_SG, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_3_SG, [CONDITIONAL_ACT_1_SG], [("~म्", "~त्")], rules {
        "" => [0 163],
    } listed {}, true, None),
    // CONDITIONAL_ACT_3_DU, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_3_DU, [CONDITIONAL_ACT_1_SG], [("~म्", "~ताम्")], rules {
        "" => [0 163],
    } listed {}, true, None),
    // CONDITIONAL_ACT_3_PL, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_3_PL, [CONDITIONAL_ACT_1_SG], [("~म्", "~न्")], rules {
        "" => [0 163],
    } listed {}, true, None),
    // CONDITIONAL_MID_1_SG, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_MID_1_SG, [CONDITIONAL_ACT_1_SG], [("~म्", "~े")], rules {
        "" => [0 160],
    } listed {}, true, None),
    // CONDITIONAL_MID_1_DU, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_1_DU, [CONDITIONAL_MID_1_SG], [("~े", "~ावहि")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_MID_1_PL, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_1_PL, [CONDITIONAL_MID_1_SG], [("~े", "~ामहि")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_MID_2_SG, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_2_SG, [CONDITIONAL_MID_1_SG], [("~े", "~थाः")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_MID_2_DU, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_2_DU, [CONDITIONAL_MID_1_SG], [("~", "~थाम्")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_MID_2_PL, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_2_PL, [CONDITIONAL_MID_1_SG], [("~े", "~ध्वम्")], rules {
        "" => [0 165],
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
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_MID_3_PL, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_3_PL, [CONDITIONAL_MID_1_SG], [("~े", "~न्त")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // PERFECT_ACT_1_SG, from IND_ACT_3_SG.
    relation!(PERFECT_ACT_1_SG, [IND_ACT_3_SG], [("~गच्छति", "~जगम"), ("~ढि", "लि~ह"), ("~ति", "~ामास"), ("~ति", "च~")], rules {
        "" => [2 109, 3 4, 0 2, 1 1],
        "छति" => [0 2],
        "यति" => [2 109],
    } listed {}, true, None),
    // PERFECT_ACT_1_DU, from PERFECT_ACT_2_PL.
    relation!(PERFECT_ACT_1_DU, [PERFECT_ACT_2_PL], [("~्र", "~ृव"), ("~", "~"), ("~", "~िव")], rules {
        "" => [2 207, 1 5, 0 4],
        "र" => [2 9, 0 4],
        "व" => [1 5, 2 5],
        "स" => [2 111],
    } listed {
        0 => [
            "जघ्र",
        ],
    }, true, None),
    // PERFECT_ACT_1_PL, from PERFECT_ACT_1_DU.
    relation!(PERFECT_ACT_1_PL, [PERFECT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 217],
    } listed {}, true, None),
    // PERFECT_ACT_2_SG, from PERFECT_ACT_3_SG.
    relation!(PERFECT_ACT_2_SG, [PERFECT_ACT_3_SG], [("~ाA", "~A्थ"), ("~ात", "~त्थ"), ("~ाद", "~त्थ"), ("~ाम", "~A्थ"), ("~ाय", "~ेथ"), ("~ार", "~र्थ"), ("~ाव", "~ोथ"), ("~ास", "~स्थ"), ("~ौ", "~ाथ"), ("~", "~िथ")], rules {
        "" => [9 158, 5 10, 4 7, 6 7, 3 6, 8 6, 0 4, 2 3, 1 2, 7 2],
        "त" => [9 3, 1 2],
        "द" => [9 6, 2 3],
        "न" => [0 4],
        "म" => [3 6],
        "य" => [4 7],
        "र" => [5 10, 9 1],
        "ार" => [5 10],
        "व" => [6 7, 9 2],
        "ाव" => [6 7],
        "स" => [9 111, 7 2],
        "ह" => [9 8],
        "ौ" => [8 6],
    } listed {
        1 => [
            "पपात",
        ],
    }, true, None),
    // PERFECT_ACT_2_DU, from PERFECT_ACT_3_SG.
    relation!(PERFECT_ACT_2_DU, [PERFECT_ACT_3_SG], [("~चा~", "~े~थुः"), ("~पा~", "~े~थुः"), ("~र्~", "~ृ~थुः"), ("उवा~", "ऊ~थुः"), ("~ाA", "~्Aथुः"), ("~ाम", "~्मथुः"), ("~ाय", "~्यथुः"), ("~ार", "~्रथुः"), ("~ाव", "~ुवथुः"), ("~ेद", "~िदथुः"), ("~ोच", "~ुचथुः"), ("~ोध", "~ुधथुः"), ("~ोष", "~ुषथुः"), ("~ोह", "~ुहथुः"), ("~ौ", "~थुः"), ("~", "~थुः")], rules {
        "" => [15 127, 2 11, 7 8, 8 7, 14 6, 6 5, 0 3, 5 3, 9 3, 13 3, 1 2, 3 2, 4 2, 10 2, 11 2, 12 2],
        "च" => [2 2, 10 2],
        "त" => [2 3, 1 1],
        "द" => [9 3, 15 3, 1 1, 3 1],
        "ेद" => [9 3],
        "ध" => [11 2, 2 1, 15 1],
        "न" => [4 2],
        "म" => [5 3, 0 1],
        "य" => [6 5],
        "र" => [7 8, 0 2, 15 1],
        "व" => [8 7, 15 3],
        "ाव" => [8 7],
        "ष" => [15 3, 12 2, 2 1],
        "स" => [15 111],
        "ह" => [13 3, 15 3, 2 2],
        "ोह" => [13 3],
        "ौ" => [14 6],
    } listed {}, true, None),
    // PERFECT_ACT_2_PL, from PERFECT_ACT_2_DU.
    relation!(PERFECT_ACT_2_PL, [PERFECT_ACT_2_DU], [("~थुः", "~")], rules {
        "" => [0 217],
    } listed {}, true, None),
    // PERFECT_ACT_3_SG, from PERFECT_ACT_1_SG.
    relation!(PERFECT_ACT_3_SG, [PERFECT_ACT_1_SG], [("~ज", "~ाज"), ("~त", "~ात"), ("~द", "~ाद"), ("~न", "~ाA"), ("~प", "~ाप"), ("~म", "~ाम"), ("~य", "~ाय"), ("~र", "~ार"), ("~व", "~ाव"), ("~स", "~ास"), ("~ह", "~ाह"), ("~", "~")], rules {
        "" => [11 167, 7 10, 6 7, 8 7, 5 6, 3 5, 2 3, 0 2, 1 2, 4 2, 9 2, 10 2],
        "ज" => [11 4, 0 2],
        "त" => [11 3, 1 2],
        "द" => [11 7, 2 3],
        "न" => [3 5],
        "प" => [4 2, 11 1],
        "म" => [5 6],
        "य" => [6 7],
        "र" => [7 10, 11 1],
        "व" => [8 7, 11 3],
        "स" => [11 111, 9 2],
        "ह" => [11 8, 10 2],
    } listed {
        1 => [
            "पपत",
        ],
        11 => [
            "आव",
        ],
    }, true, None),
    // PERFECT_ACT_3_DU, from PERFECT_ACT_2_DU.
    relation!(PERFECT_ACT_3_DU, [PERFECT_ACT_2_DU], [("~थुः", "~तुः")], rules {
        "" => [0 218],
    } listed {}, true, None),
    // PERFECT_ACT_3_PL, from PERFECT_ACT_2_DU.
    relation!(PERFECT_ACT_3_PL, [PERFECT_ACT_2_DU], [("~थुः", "~ुः")], rules {
        "" => [0 218],
    } listed {}, true, None),
    // PERFECT_MID_1_SG, from PERFECT_ACT_2_PL.
    relation!(PERFECT_MID_1_SG, [PERFECT_ACT_2_PL], [("~मास", "~ंचक्रे"), ("~", "~े")], rules {
        "" => [0 108, 1 95],
        "च" => [1 7],
        "ज" => [1 6],
        "द" => [1 11],
        "ध" => [1 4],
        "प" => [1 4],
        "म" => [1 6],
        "य" => [1 5],
        "र" => [1 11],
        "व" => [1 8],
        "श" => [1 4],
        "ष" => [1 7],
        "स" => [0 108, 1 2],
        "ह" => [1 9],
    } listed {}, true, None),
    // PERFECT_MID_1_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_1_DU, [PERFECT_MID_1_SG], [("~्रे", "~ृवहे"), ("~े", "~हे"), ("~े", "~िवहे")], rules {
        "" => [0 111, 2 95, 1 5],
        "चे" => [2 7],
        "जे" => [2 7],
        "दे" => [2 10],
        "मे" => [2 7],
        "ये" => [2 6],
        "रे" => [0 111, 2 8],
        "क्रे" => [0 109],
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
        "" => [0 212],
    } listed {}, true, None),
    // PERFECT_MID_2_SG, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_2_SG, [PERFECT_MID_1_DU], [("~वहे", "~षे")], rules {
        "" => [0 211],
    } listed {}, true, None),
    // PERFECT_MID_2_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_2_DU, [PERFECT_MID_1_SG], [("~े", "~ाथे")], rules {
        "" => [0 212],
    } listed {}, true, None),
    // PERFECT_MID_2_PL, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_2_PL, [PERFECT_MID_1_DU], [("~वहे", "~ध्वे")], rules {
        "" => [0 212],
    } listed {}, true, None),
    // PERFECT_MID_3_SG, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_SG, [PERFECT_MID_1_SG], [], none, true, None),
    // PERFECT_MID_3_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_DU, [PERFECT_MID_1_SG], [("~े", "~ाते")], rules {
        "" => [0 212],
    } listed {}, true, None),
    // PERFECT_MID_3_PL, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_PL, [PERFECT_MID_1_SG], [("~े", "~िरे")], rules {
        "" => [0 212],
    } listed {}, true, None),
    // AORIST_ACT_1_SG, from AORIST_ACT_3_PL.
    relation!(AORIST_ACT_1_SG, [AORIST_ACT_3_PL], [("~िदA्", "~ेदम्"), ("~ुजA्", "~ोजम्"), ("~्यA्", "~यम्"), ("~्रन्", "~रम्"), ("~न्", "~म्"), ("~ुः", "~म्"), ("~ुः", "~ाम्")], rules {
        "" => [5 49, 4 24, 6 5, 0 2, 1 2, 2 2, 3 2],
        "ः" => [5 49, 6 5],
        "षुः" => [5 41],
        "्" => [4 24, 0 2, 1 2, 2 2, 3 2],
        "जन्" => [1 2],
        "यन्" => [2 2],
    } listed {}, false, None),
    // AORIST_ACT_1_DU, from AORIST_ACT_3_PL.
    relation!(AORIST_ACT_1_DU, [AORIST_ACT_3_PL], [("~िदA्", "~ेद्व"), ("~ुजA्", "~ोज्व"), ("~्यA्", "~ेव"), ("~्रन्", "~र्व"), ("~न्", "~ाव"), ("~ुः", "~ाव"), ("~ुः", "~्व")], rules {
        "" => [6 49, 4 22, 5 5, 0 2, 1 2, 2 2, 3 2],
        "ः" => [6 49, 5 5],
        "षुः" => [6 41],
        "्" => [4 22, 0 2, 1 2, 2 2, 3 2],
        "जन्" => [1 2],
        "यन्" => [2 2],
    } listed {}, false, None),
    // AORIST_ACT_1_PL, from AORIST_ACT_1_DU.
    relation!(AORIST_ACT_1_PL, [AORIST_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 97],
    } listed {}, true, None),
    // AORIST_ACT_2_SG, from AORIST_ACT_2_PL.
    relation!(AORIST_ACT_2_SG, [AORIST_ACT_2_PL], [("~िष्ट", "~ीः"), ("~द्ध", "~त्"), ("~ष्ट", "~क्षीः"), ("~्ट", "~ीः"), ("~्त", "~ीः"), ("~त", "~"), ("~त", "~ः"), ("~त", "~षीः")], rules {
        "" => [6 32, 0 18, 5 12, 3 11, 2 4, 4 4, 7 4, 1 2],
        "ट" => [0 18, 3 11, 2 4],
        "ाष्ट" => [2 4],
        "िष्ट" => [0 18],
        "ैष्ट" => [3 5],
        "त" => [6 32, 5 12, 4 4, 7 4],
        "्त" => [5 12, 4 4, 7 4],
        "स्त" => [4 4],
        "ध" => [1 2],
    } listed {}, false, None),
    // AORIST_ACT_2_DU, from AORIST_ACT_3_PL.
    relation!(AORIST_ACT_2_DU, [AORIST_ACT_3_PL], [("~क्षुः", "~ष्टम्"), ("~िदA्", "~ेत्तम्"), ("~ुजA्", "~ोक्तम्"), ("~्यA्", "~ेतम्"), ("~्रन्", "~र्तम्"), ("~षुः", "~तम्"), ("~न्", "~तम्"), ("~ुः", "~ातम्"), ("~ुः", "~्टम्"), ("~ुः", "~्तम्")], rules {
        "" => [8 31, 6 22, 5 6, 7 5, 0 4, 9 4, 1 2, 2 2, 3 2, 4 2],
        "ः" => [8 31, 5 6, 7 5, 0 4, 9 4],
        "षुः" => [8 31, 5 6, 0 4],
        "िषुः" => [8 18],
        "्षुः" => [5 6, 8 5, 0 4],
        "सुः" => [9 4],
        "्" => [6 22, 1 2, 2 2, 3 2, 4 2],
        "जन्" => [2 2],
        "यन्" => [3 2],
    } listed {}, false, None),
    // AORIST_ACT_2_PL, from AORIST_ACT_2_DU.
    relation!(AORIST_ACT_2_PL, [AORIST_ACT_2_DU], [("~म्", "~")], rules {
        "" => [0 97],
    } listed {}, true, None),
    // AORIST_ACT_3_SG, from AORIST_ACT_2_SG.
    relation!(AORIST_ACT_3_SG, [AORIST_ACT_2_SG], [("~ः", "~त्"), ("~", "~")], rules {
        "" => [0 77, 1 20],
        "ः" => [0 77, 1 3],
        "्" => [1 17],
    } listed {
        1 => [
            "अकः", "अघः",
        ],
    }, true, None),
    // AORIST_ACT_3_DU, from AORIST_ACT_2_DU.
    relation!(AORIST_ACT_3_DU, [AORIST_ACT_2_DU], [("~म्", "~ाम्")], rules {
        "" => [0 97],
    } listed {}, true, None),
    // AORIST_ACT_3_PL, from AORIST_MID_3_PL.
    relation!(AORIST_ACT_3_PL, [AORIST_MID_3_PL], [("~ृक्षत", "~्राक्षुः"), ("~ृषत", "~ार्षुः"), ("~ेषत", "~ैषुः"), ("~त", "~"), ("~त", "~न्"), ("~त", "~ुः")], rules {
        "" => [5 19, 3 17, 4 9, 2 4, 0 3, 1 2],
        "जत" => [4 3],
        "षत" => [5 16, 2 4, 0 3, 1 2, 4 1],
        "िषत" => [5 15],
        "ेषत" => [2 4],
        "्षत" => [0 3, 4 1],
        "्त" => [3 17],
    } listed {
        4 => [
            "अक्षत",
        ],
    }, false, None),
    // AORIST_MID_1_SG, from CONDITIONAL_MID_1_SG.
    relation!(AORIST_MID_1_SG, [CONDITIONAL_MID_1_SG], [("~्ये", "~ि")], rules {
        "" => [0 17],
    } listed {}, true, None),
    // AORIST_MID_1_DU, from AORIST_MID_3_PL.
    relation!(AORIST_MID_1_DU, [AORIST_MID_3_PL], [("~न्त", "~ावहि"), ("~रन्", "~वहि"), ("~्Aत", "~A्वहि"), ("~्रत", "~ृवहि"), ("~त", "~्वहि")], rules {
        "" => [4 54, 0 17, 3 3, 2 2, 1 1],
        "नत" => [2 2, 4 1],
        "रत" => [3 3, 4 1],
        "षत" => [4 39],
        "्त" => [0 17],
    } listed {}, true, None),
    // AORIST_MID_1_PL, from AORIST_MID_1_DU.
    relation!(AORIST_MID_1_PL, [AORIST_MID_1_DU], [("~वहि", "~महि")], rules {
        "" => [0 80],
    } listed {}, true, None),
    // AORIST_MID_2_SG, from AORIST_MID_3_PL.
    relation!(AORIST_MID_2_SG, [AORIST_MID_3_PL], [("~क्षत", "~ष्ठाः"), ("~न्त", "~थाः"), ("~रन्", "~थाः"), ("~्Aत", "~थाः"), ("~्रत", "~ृथाः"), ("~जत", "~क्थाः"), ("~षत", "~थाः"), ("~त", "~िथाः"), ("~त", "~्ठाः"), ("~त", "~्थाः")], rules {
        "" => [8 30, 1 17, 9 5, 0 4, 6 4, 4 3, 5 3, 3 2, 7 2, 2 1],
        "जत" => [5 3],
        "नत" => [3 2, 9 1],
        "रत" => [4 3, 9 1],
        "षत" => [8 30, 0 4, 6 4],
        "िषत" => [8 23],
        "्षत" => [0 4, 6 4],
        "सत" => [9 3],
        "्त" => [1 17],
    } listed {
        6 => [
            "अभक्षत", "अवृक्षत",
        ],
    }, true, None),
    // AORIST_MID_2_DU, from AORIST_MID_1_SG.
    relation!(AORIST_MID_2_DU, [AORIST_MID_1_SG], [("~ि", "~ाथाम्"), ("~", "~थाम्")], rules {
        "" => [0 67, 1 13],
        "ि" => [0 67],
        "े" => [1 13],
    } listed {}, true, None),
    // AORIST_MID_2_PL, from AORIST_MID_3_PL.
    relation!(AORIST_MID_2_PL, [AORIST_MID_3_PL], [("~क्षत", "~ग्ध्वम्"), ("~क्षत", "~ड्ढ्वम्"), ("~त्सत", "~द्ध्वम्"), ("~ंसत", "~न्ध्वम्"), ("~न्त", "~ध्वम्"), ("~रन्", "~ध्वम्"), ("~्Aत", "~ध्वम्"), ("~्रत", "~ृध्वम्"), ("~जत", "~ग्ध्वम्"), ("~षत", "~ढ्वम्"), ("~त", "~िध्वम्"), ("~त", "~्ध्वम्")], rules {
        "" => [9 29, 4 17, 0 5, 1 4, 2 3, 3 3, 7 3, 8 3, 11 3, 6 2, 10 2, 5 1],
        "जत" => [8 3],
        "नत" => [6 2, 11 1],
        "रत" => [7 3, 11 1],
        "षत" => [9 29, 0 5, 1 4],
        "िषत" => [9 22],
        "्षत" => [0 5, 1 4],
        "सत" => [2 3, 3 3],
        "्त" => [4 17],
    } listed {
        1 => [
            "अदृक्षत", "अप्रक्षत", "अयक्षत", "असृक्षत",
        ],
    }, true, None),
    // AORIST_MID_3_SG, from AORIST_MID_3_PL.
    relation!(AORIST_MID_3_SG, [AORIST_MID_3_PL], [("~क्षत", "~ष्ट"), ("~न्त", "~त"), ("~रन्", "~त"), ("~्Aत", "~त"), ("~्रत", "~ृत"), ("~जत", "~क्त"), ("~षत", "~त"), ("~त", "~ित"), ("~त", "~्ट"), ("~त", "~्त")], rules {
        "" => [8 30, 1 17, 9 5, 0 4, 6 4, 4 3, 5 3, 3 2, 7 2, 2 1],
        "जत" => [5 3],
        "नत" => [3 2, 9 1],
        "रत" => [4 3, 9 1],
        "षत" => [8 30, 0 4, 6 4],
        "िषत" => [8 23],
        "्षत" => [0 4, 6 4],
        "सत" => [9 3],
        "्त" => [1 17],
    } listed {
        6 => [
            "अभक्षत", "अवृक्षत",
        ],
    }, true, None),
    // AORIST_MID_3_DU, from AORIST_MID_2_DU.
    relation!(AORIST_MID_3_DU, [AORIST_MID_2_DU], [("~थाम्", "~ताम्")], rules {
        "" => [0 80],
    } listed {}, true, None),
    // AORIST_MID_3_PL, from AORIST_MID_1_SG.
    relation!(AORIST_MID_3_PL, [AORIST_MID_1_SG], [("~ि", "~त"), ("~ि", "~न्त"), ("~े", "~न्त")], rules {
        "" => [0 62, 2 13, 1 4],
        "ि" => [0 62, 1 4],
        "्षि" => [0 9, 1 4],
        "े" => [2 13],
    } listed {
        1 => [
            "अलिक्षि",
        ],
    }, true, None),
    // INFINITIVE, from PARTICIPLE_FUT_MID.
    relation!(INFINITIVE, [PARTICIPLE_FUT_MID], [("~ंस्यमाA", "~न्तुम्"), ("~िष्यमाA", "~्तुम्"), ("~ष्यमाA", "~तुम्")], rules {
        "" => [2 122, 0 2, 1 2],
        "न" => [0 2],
    } listed {
        1 => [
            "कर्तिष्यमाण",
        ],
    }, true, None),
    // GERUND, from IND_MID_3_SG.
    relation!(GERUND, [IND_MID_3_SG], [("~च्छते", "~त्वा"), ("~ते", "~ित्वा")], rules {
        "" => [1 117, 0 2],
        "छते" => [0 2],
    } listed {}, true, None),
    // PARTICIPLE_PRES_ACT, from IMP_ACT_2_PL.
    relation!(PARTICIPLE_PRES_ACT, [IMP_ACT_2_PL], [("~ङ्क्त", "~ञ्चत्"), ("~ङ्क्त", "~ञ्जत्"), ("~क्त", "~जत्"), ("~ग्ध", "~हत्"), ("~त्त", "~दत्"), ("~ष्ट", "~शत्"), ("~ित", "~त्"), ("~ीत", "~त्"), ("~ीत", "~्यत्"), ("~ुत", "~्वत्"), ("~ूत", "~ुवत्"), ("~ृत", "~्रत्"), ("~्ट", "~त्"), ("~्त", "~त्"), ("~त", "~यत्"), ("~त", "~वत्"), ("~त", "द~"), ("~", "~्")], rules {
        "" => [17 466, 7 18, 9 15, 15 11, 13 8, 4 7, 1 5, 11 5, 12 5, 6 4, 0 3, 2 2, 3 2, 5 2, 8 2, 10 2, 14 2, 16 2],
        "ट" => [12 5, 5 2],
        "जत" => [17 16],
        "दत" => [17 16],
        "यत" => [17 229],
        "रत" => [17 22],
        "षत" => [17 37],
        "हत" => [17 17],
        "ित" => [6 4, 14 2],
        "ीत" => [7 18, 8 2],
        "ुत" => [9 15, 15 11],
        "ूत" => [10 2],
        "ृत" => [11 5],
        "्त" => [13 8, 4 7, 1 5, 0 3, 2 2, 16 2],
        "क्त" => [1 5, 0 3, 2 2, 13 1],
        "त्त" => [4 7, 13 2, 16 2],
        "स्त" => [13 4],
        "ध" => [3 2],
    } listed {
        3 => [
            "दिग्ध", "दुग्ध",
        ],
        5 => [
            "उष्ट", "दिदिष्ट",
        ],
    }, false, None),
    // PARTICIPLE_PRES_MID, from OPT_MID_1_SG.
    relation!(PARTICIPLE_PRES_MID, [OPT_MID_1_SG], [("~ीय", "~ाA"), ("~ेय", "~माA"), ("~ेय", "~माण"), ("~ेय", "~मान"), ("~ेय", "~ाA"), ("~ैय", "~ामाA")], rules {
        "" => [1 556, 0 89, 4 6, 2 5, 3 5, 5 1],
        "ीय" => [0 89],
        "ेय" => [1 556, 4 6, 2 5, 3 5],
        "डेय" => [1 2, 3 2],
    } listed {}, false, None),
    // PARTICIPLE_FUT_ACT, from FUTURE_ACT_1_SG.
    relation!(PARTICIPLE_FUT_ACT, [FUTURE_ACT_1_SG], [("~ामि", "~त्")], rules {
        "" => [0 166],
    } listed {}, true, None),
    // PARTICIPLE_FUT_MID, from FUTURE_MID_1_SG.
    relation!(PARTICIPLE_FUT_MID, [FUTURE_MID_1_SG], [("~े", "~माA")], rules {
        "" => [0 169],
    } listed {}, true, None),
    // PARTICIPLE_PERF_ACT, from PERFECT_ACT_2_PL.
    relation!(PARTICIPLE_PERF_ACT, [PERFECT_ACT_2_PL], [("~्य", "~ीवांस्"), ("~्र", "~ृवांस्"), ("~च", "~क्वांस्"), ("~ज", "~ग्वांस्"), ("~", "~ांस्"), ("~", "~िवांस्"), ("~", "~्वांस्")], rules {
        "" => [5 144, 6 42, 1 8, 4 7, 2 5, 0 4, 3 3],
        "च" => [2 5, 5 2],
        "ज" => [3 3, 5 2, 6 1],
        "त" => [6 3, 5 1],
        "द" => [6 7, 5 4],
        "ध" => [6 4, 5 1],
        "म" => [5 6],
        "य" => [0 4, 5 1],
        "र" => [1 8, 5 4, 6 1],
        "्र" => [1 8, 5 1],
        "व" => [4 7, 6 2],
        "ुव" => [4 6],
        "ष" => [6 6, 5 3],
        "स" => [5 108, 6 2],
        "ह" => [6 8, 5 1],
    } listed {
        3 => [
            "आनज", "युयुज",
        ],
        5 => [
            "ईष", "ऊच", "ऊद", "ऊष", "जक्ष", "देह", "पेच", "पेत", "पेद", "सेद",
        ],
        6 => [
            "आनश", "आव", "ममृज", "लिलिख", "ससन", "सुषुप",
        ],
    }, true, None),
    // PARTICIPLE_PERF_MID, from PERFECT_MID_1_SG.
    relation!(PARTICIPLE_PERF_MID, [PERFECT_MID_1_SG], [("~े", "~ाA")], rules {
        "" => [0 212],
    } listed {}, true, None),
];
