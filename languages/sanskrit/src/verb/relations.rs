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
        "" => [10 468, 8 47, 9 35, 2 8, 6 7, 4 5, 1 4, 5 3, 0 2, 3 2, 7 2, 11 2],
        "षि" => [8 47, 2 8, 4 5, 1 4, 5 3, 0 2, 3 2, 11 1],
        "ोषि" => [8 22],
        "्षि" => [2 8, 8 7, 4 5, 1 4, 5 3, 0 2, 3 2, 11 1],
        "र्षि" => [8 6],
        "सि" => [10 468, 9 35, 6 7, 7 2, 11 1],
        "ंसि" => [7 2],
        "यसि" => [10 233],
        "षसि" => [10 39],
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
            "द्वेक्षि", "पिनक्षि", "विवेक्षि", "वेवेक्षि", "शिनक्षि",
        ],
        5 => [
            "तृणेक्षि", "रेक्षि", "लेक्षि",
        ],
        11 => [
            "ताक्षि",
        ],
    }, false, None),
    // IND_ACT_1_DU, from OPT_ACT_1_DU.
    relation!(IND_ACT_1_DU, [OPT_ACT_1_DU], [("~ुयाव", "~्वः"), ("~्याव", "~िवः"), ("~याव", "~वः"), ("~ेव", "~ावः"), ("~ैव", "~ावः")], rules {
        "" => [3 468, 2 99, 0 12, 1 3, 4 1],
        "ाव" => [2 99, 0 12, 1 3],
        "ुयाव" => [0 12, 2 12],
        "्याव" => [2 49, 1 3],
        "ेव" => [3 468],
    } listed {
        1 => [
            "रुद्याव",
        ],
    }, true, None),
    // IND_ACT_1_PL, from IND_ACT_1_DU.
    relation!(IND_ACT_1_PL, [IND_ACT_1_DU], [("~वः", "~मः")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // IND_ACT_2_SG, from IND_ACT_3_SG.
    relation!(IND_ACT_2_SG, [IND_ACT_3_SG], [("द~ग्धि", "ध~क्षि"), ("~A्ति", "~ंसि"), ("~ष्टि", "~क्षि"), ("~ढि", "~क्षि"), ("~ति", "~षि"), ("~ति", "~सि")], rules {
        "" => [5 510, 4 58, 2 9, 0 2, 1 2, 3 2],
        "टि" => [2 9],
        "ढि" => [3 2],
        "ति" => [5 510, 4 58, 1 2],
        "यति" => [5 233],
        "षति" => [5 39],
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
    // IND_ACT_2_DU, from IND_ACT_2_SG.
    relation!(IND_ACT_2_DU, [IND_ACT_2_SG], [("~Aक्षि", "~ंष्ठः"), ("~Aक्षि", "~ङ्क्थः"), ("~Aत्सि", "~न्त्थः"), ("~ेक्षि", "~िष्ठः"), ("~त्सि", "~्त्थः"), ("~दासि", "~त्थः"), ("~रोषि", "~ुरुथः"), ("~र्षि", "~ृथः"), ("~वीषि", "~ूथः"), ("~ंसि", "~थः"), ("~ासि", "~ीथः"), ("~ेषि", "~िथः"), ("~ेषि", "~ीथः"), ("~ोषि", "~ुथः"), ("~ौषि", "~ुथः"), ("~षि", "~थः"), ("~सि", "~थः")], rules {
        "" => [16 478, 13 20, 10 18, 1 6, 7 5, 15 5, 3 4, 4 3, 11 3, 12 3, 14 3, 0 2, 2 2, 5 2, 6 2, 8 2, 9 2],
        "षि" => [13 20, 1 6, 7 5, 15 5, 3 4, 11 3, 12 3, 14 3, 0 2, 6 2, 8 2],
        "िषि" => [15 3],
        "ीषि" => [8 2],
        "ेषि" => [11 3, 12 3],
        "ोषि" => [13 20, 6 2],
        "ौषि" => [14 3],
        "्षि" => [1 6, 7 5, 3 4, 0 2, 15 2],
        "ेक्षि" => [3 4],
        "र्षि" => [7 5],
        "सि" => [16 478, 10 18, 4 3, 2 2, 5 2, 9 2],
        "ंसि" => [9 2],
        "यसि" => [16 233],
        "ासि" => [10 18, 16 8, 5 2],
        "णासि" => [10 11],
        "्सि" => [4 3, 2 2, 16 2],
    } listed {
        0 => [
            "पिनक्षि", "शिनक्षि",
        ],
    }, false, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ः", "~")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // IND_ACT_3_DU, from IND_ACT_2_DU.
    relation!(IND_ACT_3_DU, [IND_ACT_2_DU], [("~ठः", "~टः"), ("~थः", "~तः"), ("~", "~")], rules {
        "" => [1 569, 0 10, 2 7],
        "ठः" => [0 10],
        "ढः" => [2 2],
        "थः" => [1 569],
        "धः" => [2 4],
    } listed {}, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~त्", "~न्ति"), ("~ु", "~न्ति"), ("~्", "~ि")], rules {
        "" => [0 559, 2 26, 1 1],
        "यत्" => [0 237, 2 3],
        "्रत्" => [2 4, 0 1],
    } listed {
        0 => [
            "तक्षत्",
        ],
        2 => [
            "तक्षत्", "दिदिशत्", "बप्सत्", "रोरुवत्", "विविषत्", "वेविषत्",
        ],
    }, true, None),
    // IND_MID_1_SG, from OPT_MID_1_SG.
    relation!(IND_MID_1_SG, [OPT_MID_1_SG], [("~ीय", "~े"), ("~ेय", "~ै"), ("~य", "~")], rules {
        "" => [2 578, 0 90, 1 6],
        "ीय" => [0 90],
        "ेय" => [2 577, 1 6],
    } listed {}, true, None),
    // IND_MID_1_DU, from IND_ACT_1_DU.
    relation!(IND_MID_1_DU, [IND_ACT_1_DU], [("~ः", "~हे")], rules {
        "" => [0 529],
    } listed {}, true, None),
    // IND_MID_1_PL, from IND_MID_1_DU.
    relation!(IND_MID_1_PL, [IND_MID_1_DU], [("~वहे", "~महे")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // IND_MID_2_SG, from OPT_MID_1_SG.
    relation!(IND_MID_2_SG, [OPT_MID_1_SG], [("~ञ्चीय", "~ङ्क्षे"), ("~ञ्जीय", "~ङ्क्षे"), ("~ंषीय", "~ङ्क्षे"), ("~्रीय", "~ृषे"), ("~्वीय", "~ुषे"), ("द~हीय", "ध~क्षे"), ("~जीय", "~क्षे"), ("~दीय", "~त्से"), ("~धीय", "~त्से"), ("~यीय", "~षे"), ("~वीय", "~षे"), ("~हीय", "~क्षे"), ("~ीय", "~िषे"), ("~ीय", "~े"), ("~ीय", "~्षे"), ("~ीय", "~्से"), ("~ेय", "~से"), ("~ेय", "~ासे"), ("~य", "~षे")], rules {
        "" => [16 577, 18 17, 4 13, 7 8, 10 7, 17 6, 1 5, 12 5, 15 5, 6 4, 13 3, 0 2, 2 2, 3 2, 5 2, 8 2, 9 2, 11 2, 14 2],
        "ीय" => [18 17, 4 13, 7 8, 10 7, 1 5, 12 5, 15 5, 6 4, 13 3, 0 2, 2 2, 3 2, 5 2, 8 2, 9 2, 11 2, 14 2],
        "चीय" => [0 2],
        "जीय" => [1 5, 6 4],
        "णीय" => [18 10],
        "दीय" => [7 8, 12 1],
        "धीय" => [8 2],
        "नीय" => [18 5],
        "यीय" => [9 2],
        "रीय" => [3 2, 14 1],
        "वीय" => [4 13, 10 7],
        "ुवीय" => [10 7],
        "्वीय" => [4 13],
        "षीय" => [2 2, 13 2],
        "सीय" => [15 4, 12 1, 13 1],
        "हीय" => [5 2, 11 2, 18 1],
        "ेय" => [16 577, 17 6],
    } listed {
        2 => [
            "पिंषीय", "शिंषीय",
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
        "" => [2 578, 0 91, 1 6],
        "ीय" => [0 91],
        "ेय" => [2 577, 1 6],
    } listed {}, true, None),
    // IND_MID_2_PL, from IND_MID_2_SG.
    relation!(IND_MID_2_PL, [IND_MID_2_SG], [("~ङ्क्षे", "~ण्ड्ढ्वे"), ("~िक्षे", "~ीढ्वे"), ("~क्षे", "~ग्ध्वे"), ("~क्षे", "~ड्ढ्वे"), ("~त्से", "~द्ध्वे"), ("~स्से", "~द्ध्वे"), ("~षे", "~ध्वे"), ("~से", "~ध्वे")], rules {
        "" => [7 585, 6 50, 2 13, 4 13, 3 5, 5 3, 0 2, 1 2],
        "षे" => [6 50, 2 13, 3 5, 0 2, 1 2],
        "ीषे" => [6 18],
        "ुषे" => [6 20],
        "्षे" => [2 13, 3 5, 0 2, 1 2, 6 1],
        "से" => [7 585, 4 13, 5 3],
        "यसे" => [7 301],
        "्से" => [4 13, 5 3],
        "त्से" => [4 13],
        "स्से" => [5 3],
    } listed {
        0 => [
            "पिङ्क्षे", "शिङ्क्षे",
        ],
        1 => [
            "रिक्षे", "लिक्षे",
        ],
        2 => [
            "पिङ्क्षे",
        ],
        3 => [
            "दिदिक्षे", "द्विक्षे", "मृक्षे",
        ],
    }, true, None),
    // IND_MID_3_SG, from IND_MID_2_SG.
    relation!(IND_MID_3_SG, [IND_MID_2_SG], [("~ङ्क्षे", "~ंष्टे"), ("ध~क्षे", "द~ग्धे"), ("~क्षे", "~ष्टे"), ("~त्से", "~द्धे"), ("~षे", "~ते"), ("~से", "~ते")], rules {
        "" => [5 600, 4 60, 2 5, 0 2, 1 2, 3 2],
        "षे" => [4 60, 2 5, 0 2, 1 2],
        "ुषे" => [4 20],
        "से" => [5 600, 3 2],
        "्से" => [5 15, 3 2],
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
        "" => [0 676],
    } listed {}, true, None),
    // IND_MID_3_PL, from OPT_MID_1_SG.
    relation!(IND_MID_3_PL, [OPT_MID_1_SG], [("~ीय", "~ते"), ("~ेय", "~न्ते"), ("~ेय", "~ाते"), ("~ैय", "~ाA्ते")], rules {
        "" => [1 577, 0 90, 2 6, 3 1],
        "ीय" => [0 90],
        "ेय" => [1 577, 2 6],
    } listed {}, false, None),
    // IMP_ACT_1_SG, from IMP_ACT_2_PL.
    relation!(IMP_ACT_1_SG, [IMP_ACT_2_PL], [("~ङ्क्त", "~AचाAि"), ("~ङ्क्त", "~AजाAि"), ("~ंष्ट", "~AषाAि"), ("~िष्ट", "~ेषाAि"), ("~ुरुत", "~रवाAि"), ("~्त्त", "~दाAि"), ("~त्त", "~दाAि"), ("~ब्ध", "~भसाAि"), ("~ित", "~याAि"), ("~ित", "~ाAि"), ("~ीढ", "~ेहाAि"), ("~ीत", "~याAि"), ("~ीत", "~ाAि"), ("~ुत", "~वाAि"), ("~ूत", "~वाAि"), ("~ृत", "~राAि"), ("~्ढ", "~ेहाAि"), ("~्त", "~ाAि"), ("~त", "~Aि"), ("~त", "~ाAि"), ("~त", "~ाणि"), ("~त", "~ानि")], rules {
        "" => [19 460, 13 24, 12 18, 18 8, 21 6, 1 5, 15 5, 0 4, 6 4, 17 4, 5 3, 8 3, 11 3, 2 2, 3 2, 4 2, 9 2, 14 2, 20 2, 7 1, 10 1, 16 1],
        "ट" => [2 2, 3 2],
        "जत" => [19 17],
        "डत" => [21 2, 19 1],
        "दत" => [19 16],
        "यत" => [19 230, 21 2, 20 1],
        "रत" => [19 23],
        "षत" => [19 39],
        "हत" => [19 17],
        "ात" => [18 8],
        "ित" => [8 3, 9 2],
        "ीत" => [12 18, 11 3],
        "ुत" => [13 24, 4 2],
        "ूत" => [14 2],
        "ृत" => [15 5],
        "्त" => [1 5, 0 4, 6 4, 17 4, 5 3],
        "क्त" => [1 5, 0 4, 17 1],
        "त्त" => [6 4, 5 3, 17 1],
    } listed {}, false, None),
    // IMP_ACT_1_DU, from IMP_ACT_2_PL.
    relation!(IMP_ACT_1_DU, [IMP_ACT_2_PL], [("~ङ्क्त", "~Aचाव"), ("~ङ्क्त", "~Aजाव"), ("~ंष्ट", "~Aषाव"), ("~िष्ट", "~ेषाव"), ("~ुरुत", "~रवाव"), ("~्त्त", "~दाव"), ("~त्त", "~दाव"), ("~ब्ध", "~भसाव"), ("~ित", "~याव"), ("~ित", "~ाव"), ("~ीढ", "~ेहाव"), ("~ीत", "~याव"), ("~ीत", "~ाव"), ("~ुत", "~वाव"), ("~ूत", "~वाव"), ("~ृत", "~राव"), ("~्ढ", "~ेहाव"), ("~्त", "~ाव"), ("~त", "~व"), ("~त", "~ाव")], rules {
        "" => [19 468, 13 24, 12 18, 18 8, 1 5, 15 5, 0 4, 6 4, 17 4, 5 3, 8 3, 11 3, 2 2, 3 2, 4 2, 9 2, 14 2, 7 1, 10 1, 16 1],
        "ट" => [2 2, 3 2],
        "जत" => [19 17],
        "दत" => [19 16],
        "यत" => [19 233],
        "रत" => [19 23],
        "षत" => [19 39],
        "हत" => [19 17],
        "ात" => [18 8],
        "ित" => [8 3, 9 2],
        "ीत" => [12 18, 11 3],
        "ुत" => [13 24, 4 2],
        "ूत" => [14 2],
        "ृत" => [15 5],
        "्त" => [1 5, 0 4, 6 4, 17 4, 5 3],
        "क्त" => [1 5, 0 4, 17 1],
        "त्त" => [6 4, 5 3, 17 1],
    } listed {}, false, None),
    // IMP_ACT_1_PL, from IMP_ACT_1_DU.
    relation!(IMP_ACT_1_PL, [IMP_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // IMP_ACT_2_SG, from IND_ACT_2_PL.
    relation!(IMP_ACT_2_SG, [IND_ACT_2_PL], [("~ंष्ठ", "~ण्ड्ढि"), ("~्Aीथ", "~ाA"), ("~क्थ", "~ग्धि"), ("~त्थ", "~द्धि"), ("~त्थ", "~ेहि"), ("~ष्ठ", "~ड्ढि"), ("~थ", "~"), ("~थ", "~धि"), ("~थ", "~हि"), ("~", "~ि")], rules {
        "" => [6 482, 8 50, 2 12, 3 10, 9 7, 1 6, 5 6, 4 3, 0 2, 7 2],
        "ठ" => [5 6, 0 2],
        "ढ" => [9 2],
        "थ" => [6 482, 8 50, 2 12, 3 10, 1 6, 4 3, 7 2],
        "जथ" => [6 17],
        "दथ" => [6 16],
        "यथ" => [6 233],
        "रथ" => [6 23],
        "षथ" => [6 39],
        "हथ" => [6 17],
        "ाथ" => [8 7, 6 1],
        "िथ" => [8 7],
        "ीथ" => [8 15, 1 6],
        "ुथ" => [6 13, 8 12, 7 1],
        "ृथ" => [8 5],
        "्थ" => [2 12, 3 10, 4 3, 7 1],
        "क्थ" => [2 12],
        "त्थ" => [3 10, 4 3],
        "ध" => [9 4],
    } listed {
        0 => [
            "पिंष्ठ", "शिंष्ठ",
        ],
        4 => [
            "श्रद्धत्थ",
        ],
        8 => [
            "गथ", "रोरुथ", "स्वीकुरुथ",
        ],
    }, true, None),
    // IMP_ACT_2_DU, from IND_ACT_2_DU.
    relation!(IMP_ACT_2_DU, [IND_ACT_2_DU], [("~ठः", "~टम्"), ("~थः", "~तम्"), ("~ः", "~म्")], rules {
        "" => [1 569, 0 10, 2 7],
        "ठः" => [0 10],
        "ढः" => [2 2],
        "थः" => [1 569],
        "धः" => [2 4],
    } listed {}, true, None),
    // IMP_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IMP_ACT_2_PL, [IND_ACT_2_DU], [("~ठः", "~ट"), ("~थः", "~त"), ("~ः", "~")], rules {
        "" => [1 569, 0 9, 2 7],
        "ठः" => [0 9],
        "ढः" => [2 2],
        "थः" => [1 569],
        "धः" => [2 4],
    } listed {}, true, None),
    // IMP_ACT_3_SG, from IND_ACT_3_SG.
    relation!(IMP_ACT_3_SG, [IND_ACT_3_SG], [("~ि", "~ु")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // IMP_ACT_3_DU, from IND_ACT_2_DU.
    relation!(IMP_ACT_3_DU, [IND_ACT_2_DU], [("~ठः", "~टाम्"), ("~थः", "~ताम्"), ("~ः", "~ाम्")], rules {
        "" => [1 569, 0 10, 2 7],
        "ठः" => [0 10],
        "ढः" => [2 2],
        "थः" => [1 569],
        "धः" => [2 4],
    } listed {}, true, None),
    // IMP_ACT_3_PL, from IND_ACT_3_PL.
    relation!(IMP_ACT_3_PL, [IND_ACT_3_PL], [("~ि", "~ु")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // IMP_MID_1_SG, from OPT_MID_1_SG.
    relation!(IMP_MID_1_SG, [OPT_MID_1_SG], [("~ुर्वीय", "~रवै"), ("~ञ्चीय", "~Aचै"), ("~ञ्जीय", "~Aजै"), ("~ंषीय", "~Aषै"), ("~ि~ीय", "~े~ै"), ("~ियीय", "~यै"), ("~ु~ीय", "~ो~ै"), ("~ुवीय", "~वै"), ("~्दीय", "~दै"), ("~्यीय", "~यै"), ("~्रीय", "~रै"), ("~्वीय", "~वै"), ("~ीय", "~ै"), ("~ेय", "~ै")], rules {
        "" => [13 583, 12 32, 11 11, 7 8, 4 7, 2 4, 8 3, 0 2, 1 2, 3 2, 5 2, 6 2, 9 2, 10 2],
        "ीय" => [12 32, 11 11, 7 8, 4 7, 2 4, 8 3, 0 2, 1 2, 3 2, 5 2, 6 2, 9 2, 10 2],
        "चीय" => [1 2],
        "जीय" => [2 4, 4 1, 12 1],
        "णीय" => [12 10],
        "दीय" => [8 3, 12 3, 4 1, 6 1],
        "नीय" => [12 6],
        "यीय" => [5 2, 9 2, 12 1],
        "रीय" => [10 2],
        "वीय" => [11 11, 7 8, 0 2],
        "ुवीय" => [7 8],
        "्वीय" => [11 11, 0 2],
        "ंषीय" => [3 2],
        "हीय" => [4 3, 6 1],
        "ेय" => [13 583],
    } listed {
        4 => [
            "दिदिशीय", "द्विषीय",
        ],
        6 => [
            "दुहीय",
        ],
    }, false, None),
    // IMP_MID_1_DU, from IMP_MID_1_SG.
    relation!(IMP_MID_1_DU, [IMP_MID_1_SG], [("~ै", "~ावहै")], rules {
        "" => [0 672],
    } listed {}, true, None),
    // IMP_MID_1_PL, from IMP_MID_1_SG.
    relation!(IMP_MID_1_PL, [IMP_MID_1_SG], [("~ै", "~ामहै")], rules {
        "" => [0 673],
    } listed {}, true, None),
    // IMP_MID_2_SG, from IND_MID_2_SG.
    relation!(IMP_MID_2_SG, [IND_MID_2_SG], [("~े", "~्व")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // IMP_MID_2_DU, from IND_MID_2_DU.
    relation!(IMP_MID_2_DU, [IND_MID_2_DU], [("~े", "~ाम्")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // IMP_MID_2_PL, from IND_MID_2_PL.
    relation!(IMP_MID_2_PL, [IND_MID_2_PL], [("~े", "~म्")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // IMP_MID_3_SG, from IMP_ACT_3_DU.
    relation!(IMP_MID_3_SG, [IMP_ACT_3_DU], [], none, true, None),
    // IMP_MID_3_DU, from IND_MID_2_DU.
    relation!(IMP_MID_3_DU, [IND_MID_2_DU], [("~थे", "~ताम्")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // IMP_MID_3_PL, from IND_MID_3_PL.
    relation!(IMP_MID_3_PL, [IND_MID_3_PL], [("~े", "~ाम्")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // OPT_ACT_1_SG, from IND_ACT_2_PL.
    relation!(OPT_ACT_1_SG, [IND_ACT_2_PL], [("~ङ्क्थ", "~ञ्च्याम्"), ("~ङ्क्थ", "~ञ्ज्याम्"), ("~A्ढ", "~ंह्याम्"), ("~क्थ", "~ज्याम्"), ("~ग्ध", "~ह्याम्"), ("~त्थ", "~द्याम्"), ("~द्ध", "~ध्याम्"), ("~ब्ध", "~प्स्याम्"), ("~ष्ठ", "~श्याम्"), ("~िथ", "~्याम्"), ("~ीढ", "~िह्याम्"), ("~ुथ", "~्याम्"), ("~ठ", "~याम्"), ("~थ", "~याम्"), ("~थ", "~ेयम्")], rules {
        "" => [14 468, 13 70, 5 9, 12 6, 1 5, 0 4, 9 3, 3 2, 4 2, 8 2, 11 2, 2 1, 6 1, 7 1, 10 1],
        "ठ" => [12 6, 8 2],
        "थ" => [14 468, 13 70, 5 9, 1 5, 0 4, 9 3, 3 2, 11 2],
        "जथ" => [14 17],
        "दथ" => [14 16],
        "यथ" => [14 233],
        "रथ" => [14 23],
        "षथ" => [14 39],
        "हथ" => [14 17],
        "ाथ" => [13 7],
        "िथ" => [13 4, 9 3],
        "ीथ" => [13 20],
        "ुथ" => [13 24, 11 2],
        "ृथ" => [13 5],
        "्थ" => [5 9, 13 7, 1 5, 0 4, 3 2],
        "क्थ" => [1 5, 0 4, 3 2, 13 1],
        "त्थ" => [5 9, 13 2],
        "ध" => [4 2, 6 1, 7 1],
    } listed {
        8 => [
            "उष्ठ", "दिदिष्ठ",
        ],
    }, false, None),
    // OPT_ACT_1_DU, from IND_ACT_2_PL.
    relation!(OPT_ACT_1_DU, [IND_ACT_2_PL], [("~ङ्क्थ", "~ञ्च्याव"), ("~ङ्क्थ", "~ञ्ज्याव"), ("~A्ढ", "~ंह्याव"), ("~क्थ", "~ज्याव"), ("~ग्ध", "~ह्याव"), ("~त्थ", "~द्याव"), ("~द्ध", "~ध्याव"), ("~ब्ध", "~प्स्याव"), ("~ष्ठ", "~श्याव"), ("~िथ", "~्याव"), ("~ीढ", "~िह्याव"), ("~ुथ", "~्याव"), ("~ठ", "~याव"), ("~थ", "~याव"), ("~थ", "~ेव")], rules {
        "" => [14 468, 13 70, 5 9, 12 6, 1 5, 0 4, 9 3, 3 2, 4 2, 8 2, 11 2, 2 1, 6 1, 7 1, 10 1],
        "ठ" => [12 6, 8 2],
        "थ" => [14 468, 13 70, 5 9, 1 5, 0 4, 9 3, 3 2, 11 2],
        "जथ" => [14 17],
        "दथ" => [14 16],
        "यथ" => [14 233],
        "रथ" => [14 23],
        "षथ" => [14 39],
        "हथ" => [14 17],
        "ाथ" => [13 7],
        "िथ" => [13 4, 9 3],
        "ीथ" => [13 20],
        "ुथ" => [13 24, 11 2],
        "ृथ" => [13 5],
        "्थ" => [5 9, 13 7, 1 5, 0 4, 3 2],
        "क्थ" => [1 5, 0 4, 3 2, 13 1],
        "त्थ" => [5 9, 13 2],
        "ध" => [4 2, 6 1, 7 1],
    } listed {
        8 => [
            "उष्ठ", "दिदिष्ठ",
        ],
    }, false, None),
    // OPT_ACT_1_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_1_PL, [OPT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // OPT_ACT_2_SG, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_SG, [OPT_ACT_1_DU], [("~व", "~ः")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // OPT_ACT_2_DU, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_DU, [OPT_ACT_1_DU], [("~व", "~तम्")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // OPT_ACT_2_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_2_PL, [OPT_ACT_1_DU], [("~व", "~त")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // OPT_ACT_3_SG, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_SG, [OPT_ACT_1_DU], [("~व", "~त्")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // OPT_ACT_3_DU, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_DU, [OPT_ACT_1_DU], [("~व", "~ताम्")], rules {
        "" => [0 586],
    } listed {}, true, None),
    // OPT_ACT_3_PL, from OPT_ACT_1_DU.
    relation!(OPT_ACT_3_PL, [OPT_ACT_1_DU], [("~ाव", "~ुः"), ("~व", "~युः")], rules {
        "" => [1 469, 0 117],
        "ाव" => [0 117],
        "ेव" => [1 468],
    } listed {}, true, None),
    // OPT_MID_1_SG, from OPT_MID_2_PL.
    relation!(OPT_MID_1_SG, [OPT_MID_2_PL], [("~ध्वम्", "~य")], rules {
        "" => [0 661],
    } listed {}, true, None),
    // OPT_MID_1_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_1_DU, [OPT_MID_1_SG], [("~य", "~वहि")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // OPT_MID_1_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_1_PL, [OPT_MID_1_SG], [("~य", "~महि")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // OPT_MID_2_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_2_SG, [OPT_MID_1_SG], [("~य", "~थाः")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // OPT_MID_2_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_2_DU, [OPT_MID_1_SG], [("~", "~ाथाम्")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // OPT_MID_2_PL, from IND_MID_1_DU.
    relation!(OPT_MID_2_PL, [IND_MID_1_DU], [("~ावहे", "~ेध्वम्"), ("~िवहे", "~ीध्वम्"), ("~ृवहे", "~्रीध्वम्"), ("~्वहे", "~ीध्वम्"), ("~वहे", "~ध्वम्"), ("~वहे", "~यीध्वम्"), ("~हे", "~ीध्वम्")], rules {
        "" => [0 582, 3 42, 6 19, 1 3, 2 2, 4 2, 5 2],
        "ावहे" => [0 582],
        "िवहे" => [1 3, 5 2],
        "ीवहे" => [4 2],
        "ुवहे" => [6 7],
        "ृवहे" => [2 2],
        "्वहे" => [3 42, 6 12],
        "ण्वहे" => [6 5],
        "न्वहे" => [6 5, 3 1],
    } listed {}, false, None),
    // OPT_MID_3_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_3_SG, [OPT_MID_1_SG], [("~य", "~त")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // OPT_MID_3_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_3_DU, [OPT_MID_1_SG], [("~", "~ाताम्")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // OPT_MID_3_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_3_PL, [OPT_MID_1_SG], [("~य", "~रन्")], rules {
        "" => [0 676],
    } listed {}, true, None),
    // SUBJ_ACT_1_SG, from IMP_ACT_1_SG.
    relation!(SUBJ_ACT_1_SG, [IMP_ACT_1_SG], [], none, true, None),
    // SUBJ_ACT_1_DU, from IMP_ACT_1_DU.
    relation!(SUBJ_ACT_1_DU, [IMP_ACT_1_DU], [], none, true, None),
    // SUBJ_ACT_1_PL, from IMP_ACT_1_PL.
    relation!(SUBJ_ACT_1_PL, [IMP_ACT_1_PL], [], none, true, None),
    // SUBJ_ACT_2_SG, from SUBJ_MID_2_SG.
    relation!(SUBJ_ACT_2_SG, [SUBJ_MID_2_SG], [("~से", "~ः")], rules {
        "" => [0 507],
    } listed {}, true, None),
    // SUBJ_ACT_2_DU, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_2_DU, [SUBJ_ACT_2_SG], [("~ः", "~थः")], rules {
        "" => [0 560],
    } listed {}, true, None),
    // SUBJ_ACT_2_PL, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_2_PL, [SUBJ_ACT_2_SG], [("~ः", "~थ")], rules {
        "" => [0 560],
    } listed {}, true, None),
    // SUBJ_ACT_3_SG, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_SG, [SUBJ_ACT_2_SG], [("~ः", "~त्")], rules {
        "" => [0 560],
    } listed {}, true, None),
    // SUBJ_ACT_3_DU, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_DU, [SUBJ_ACT_2_SG], [("~ः", "~तः")], rules {
        "" => [0 560],
    } listed {}, true, None),
    // SUBJ_ACT_3_PL, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_PL, [SUBJ_ACT_2_SG], [("~ः", "~न्")], rules {
        "" => [0 560],
    } listed {}, true, None),
    // SUBJ_MID_1_SG, from IMP_MID_1_SG.
    relation!(SUBJ_MID_1_SG, [IMP_MID_1_SG], [], none, true, None),
    // SUBJ_MID_1_DU, from IMP_MID_1_DU.
    relation!(SUBJ_MID_1_DU, [IMP_MID_1_DU], [], none, true, None),
    // SUBJ_MID_1_PL, from IMP_MID_1_PL.
    relation!(SUBJ_MID_1_PL, [IMP_MID_1_PL], [], none, true, None),
    // SUBJ_MID_2_SG, from IMP_MID_1_DU.
    relation!(SUBJ_MID_2_SG, [IMP_MID_1_DU], [("~ावहै", "~से"), ("~वहै", "~से")], rules {
        "" => [1 579, 0 69],
        "यावहै" => [1 295, 0 6],
        "वावहै" => [0 21, 1 18],
        "नवावहै" => [0 9],
    } listed {
        0 => [
            "असावहै", "इनधावहै", "ईडावहै", "दिदेशावहै", "देहावहै", "दोहावहै", "द्वेषावहै",
            "पिनषावहै", "मार्जावहै", "रुणधावहै", "रेहावहै", "लेहावहै", "शयावहै", "शासावहै",
            "शिनषावहै", "हनावहै", "हिनसावहै",
        ],
        1 => [
            "शयावहै", "हनावहै",
        ],
    }, true, None),
    // SUBJ_MID_2_DU, from IMP_MID_1_SG.
    relation!(SUBJ_MID_2_DU, [IMP_MID_1_SG], [("~", "~थे")], rules {
        "" => [0 648],
    } listed {}, true, None),
    // SUBJ_MID_2_PL, from OPT_MID_1_SG.
    relation!(SUBJ_MID_2_PL, [OPT_MID_1_SG], [("~ुर्वीय", "~रवध्वे"), ("~ञ्चीय", "~Aचध्वे"), ("~ञ्जीय", "~Aजध्वे"), ("~ंषीय", "~Aषध्वे"), ("~ि~ीय", "~े~ध्वे"), ("~ियीय", "~यध्वे"), ("~ु~ीय", "~ो~ध्वे"), ("~ुवीय", "~वध्वे"), ("~्दीय", "~दध्वे"), ("~्यीय", "~यध्वे"), ("~्रीय", "~रध्वे"), ("~्वीय", "~वध्वे"), ("~ीय", "~ध्वे"), ("~ीय", "~ाध्वे"), ("~ेय", "~ाध्वे"), ("~ेय", "~ाध्वै"), ("~ैय", "~ाध्वै")], rules {
        "" => [15 552, 13 20, 12 12, 11 11, 7 8, 4 7, 14 6, 2 4, 8 3, 0 2, 1 2, 3 2, 5 2, 6 2, 9 2, 10 2, 16 1],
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
        "ेय" => [15 552, 14 6],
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
        "" => [0 648],
    } listed {}, true, None),
    // SUBJ_MID_3_DU, from IMP_MID_1_SG.
    relation!(SUBJ_MID_3_DU, [IMP_MID_1_SG], [("~", "~ते")], rules {
        "" => [0 648],
    } listed {}, true, None),
    // SUBJ_MID_3_PL, from IMP_MID_1_SG.
    relation!(SUBJ_MID_3_PL, [IMP_MID_1_SG], [("~ै", "~न्त"), ("~ै", "~ान्त")], rules {
        "" => [0 621, 1 27],
        "णै" => [1 10, 0 2],
        "ददै" => [1 2],
        "दधै" => [1 2],
        "नै" => [0 7, 1 5],
        "यै" => [0 299, 1 2],
    } listed {
        1 => [
            "प्सै",
        ],
    }, true, None),
    // IMPERFECT_ACT_1_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_2_SG], [("~ध~क्", "~द~हम्"), ("~क्", "~चम्"), ("~क्", "~जम्"), ("~ट्", "~षम्"), ("~ट्", "~हम्"), ("~त्", "~दम्"), ("~ीः", "~म्"), ("~ेः", "~यम्"), ("~ोः", "~वम्"), ("~ौः", "~वम्"), ("~ः", "~म्"), ("~ः", "~रम्"), ("~ः", "~सम्"), ("~्", "~म्")], rules {
        "" => [10 452, 8 21, 2 7, 6 7, 11 6, 5 5, 7 5, 1 4, 3 4, 12 4, 4 3, 9 3, 13 3, 0 2],
        "ः" => [10 452, 8 21, 6 7, 11 6, 7 5, 12 4, 9 3],
        "यः" => [10 205, 11 1],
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
        "" => [0 480],
    } listed {}, true, None),
    // IMPERFECT_ACT_1_PL, from IMPERFECT_ACT_1_DU.
    relation!(IMPERFECT_ACT_1_PL, [IMPERFECT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 536],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_PL], [("~ङ्क्त", "~Aक्"), ("~न्त्त", "~Aत्"), ("~ंष्ट", "~Aट्"), ("~धत्त", "~दधाः"), ("~िष्ट", "~ेट्"), ("~ुरुत", "~रोः"), ("~्त्त", "~त्"), ("~Aुत", "~नोः"), ("~त्त", "~दाः"), ("~ब्ध", "~भः"), ("~ि~त", "~े~"), ("~ित", "~ीः"), ("~ित", "~ेः"), ("~ीढ", "~ेट्"), ("~ीत", "~ाः"), ("~ीत", "~ेः"), ("~ुत", "~ोः"), ("~ुत", "~ौः"), ("~ूत", "~वीः"), ("~ृत", "~ः"), ("~्ढ", "~ेट्"), ("~्त", "~ीः"), ("~त", "~"), ("~त", "~A्"), ("~त", "~ः")], rules {
        "" => [24 431, 14 17, 16 17, 0 8, 19 5, 4 3, 6 3, 10 3, 15 3, 17 3, 1 2, 2 2, 3 2, 5 2, 7 2, 8 2, 11 2, 12 2, 18 2, 21 2, 22 2, 23 2, 9 1, 13 1, 20 1],
        "ट" => [4 3, 2 2],
        "जत" => [24 17],
        "दत" => [24 14],
        "यत" => [24 205],
        "रत" => [24 20],
        "षत" => [24 37],
        "ित" => [11 2, 12 2],
        "ीत" => [14 17, 15 3],
        "ुत" => [16 17, 17 3, 5 2, 7 2],
        "ूत" => [18 2],
        "ृत" => [19 5],
        "्त" => [0 8, 6 3, 10 3, 1 2, 3 2, 8 2, 21 2, 22 2],
        "क्त" => [0 8, 22 2, 10 1],
        "्त्त" => [6 3, 1 2],
    } listed {
        1 => [
            "अकृन्त्त", "अच्छृन्त्त",
        ],
        3 => [
            "अधत्त", "अश्रद्धत्त",
        ],
        5 => [
            "अकुरुत", "स्व्यकुरुत",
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
            "अब्रूत",
        ],
        21 => [
            "आस्त",
        ],
        23 => [
            "अगत", "अहत",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_MID_2_SG.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_MID_2_SG], [("~ठाः", "~टम्"), ("~थाः", "~तम्"), ("~ाः", "~म्")], rules {
        "" => [1 470, 0 5, 2 5],
        "ठाः" => [0 5],
        "थाः" => [1 470],
        "धाः" => [2 3],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_2_DU], [("~म्", "~")], rules {
        "" => [0 536],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~ः", "~त्"), ("~", "~")], rules {
        "" => [0 490, 1 46],
        "ः" => [0 490, 1 10],
        "्" => [1 36],
    } listed {
        1 => [
            "अबभः",
        ],
    }, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~म्", "~ाम्")], rules {
        "" => [0 536],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_DU.
    relation!(IMPERFECT_ACT_3_PL, [IMPERFECT_ACT_1_DU], [("~ाव", "~न्"), ("~ाव", "~ुः"), ("~िव", "~A्"), ("~ीव", "~A्"), ("~ीव", "~ुः"), ("~ुव", "~वुः"), ("~ृव", "~रुः"), ("~्व", "~न्"), ("~्व", "~ुः"), ("~", "~न्")], rules {
        "" => [0 422, 7 32, 9 21, 3 15, 8 12, 1 7, 2 3, 6 3, 4 2, 5 2],
        "ाव" => [0 422, 1 7],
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
            "अतक्ष्व", "अदद्व", "अदध्व", "अदिदिश्व", "अनेनिज्व", "अबप्स्व", "अविविष्व", "अवेविद्व",
            "अवेविष्व", "अश्रद्दध्व", "सम्प्रादद्व",
        ],
        9 => [
            "अकुर्व", "स्व्यकुर्व",
        ],
    }, true, None),
    // IMPERFECT_MID_1_SG, from IMPERFECT_MID_3_PL.
    relation!(IMPERFECT_MID_1_SG, [IMPERFECT_MID_3_PL], [("~न्त", "~े"), ("~ात", "~े"), ("~त", "~ि")], rules {
        "" => [0 507, 2 86, 1 6],
        "जत" => [2 9],
        "णत" => [2 9],
        "दत" => [2 9],
        "धत" => [2 4],
        "नत" => [2 6],
        "यत" => [2 3],
        "रत" => [2 3],
        "वत" => [2 20],
        "षत" => [2 4],
        "सत" => [2 5],
        "हत" => [2 5],
        "ात" => [1 6],
        "्त" => [0 507],
    } listed {}, true, None),
    // IMPERFECT_MID_1_DU, from IND_MID_1_DU.
    relation!(IMPERFECT_MID_1_DU, [IND_MID_1_DU], [("उत्~े", "उद~ि"), ("उल्~े", "उद~ि"), ("सम्~े", "सम~ि"), ("~ि~े", "~्य~ि"), ("~ी~े", "~्य~ि"), ("वि~े", "व्य~ि"), ("ई~े", "ऐ~ि"), ("~े", "~ि"), ("~े", "अच्~ि"), ("~े", "अ‹~ि")], rules {
        "" => [9 552, 7 12, 6 6, 3 3, 8 3, 0 2, 1 2, 2 2, 4 2, 5 2],
        "द्वहे" => [9 5, 8 2],
    } listed {
        4 => [
            "स्वीकुर्वहे",
        ],
        7 => [
            "आस्वहे",
        ],
        8 => [
            "छृन्द्वहे",
        ],
    }, true, None),
    // IMPERFECT_MID_1_PL, from IMPERFECT_MID_1_DU.
    relation!(IMPERFECT_MID_1_PL, [IMPERFECT_MID_1_DU], [("~वहि", "~महि")], rules {
        "" => [0 601],
    } listed {}, true, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_MID_2_PL.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_MID_2_PL], [("~ण्ड्ढ्वम्", "~ंष्ठाः"), ("~ग्ध्वम्", "~क्थाः"), ("~ड्ढ्वम्", "~ष्ठाः"), ("~द्ध्वम्", "~त्थाः"), ("~द्ध्वम्", "~स्थाः"), ("अध~्वम्", "अद~ाः"), ("~ध्वम्", "~थाः"), ("~्वम्", "~ाः")], rules {
        "" => [6 560, 1 11, 3 11, 2 4, 4 4, 7 3, 0 2, 5 2],
        "ढ्वम्" => [2 4, 0 2, 7 1],
        "यध्वम्" => [6 259],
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
        7 => [
            "अरुन्द्ध्वम्", "ऐन्द्ध्वम्",
        ],
    }, true, None),
    // IMPERFECT_MID_2_DU, from IMP_MID_2_DU.
    relation!(IMPERFECT_MID_2_DU, [IMP_MID_2_DU], [("उत्~", "उद~"), ("उल्~", "उद~"), ("सम्~", "सम~"), ("~ि~", "~्य~"), ("~ी~", "~्य~"), ("वि~", "व्य~"), ("ई~", "ऐ~"), ("~", "~"), ("~", "अच्~"), ("~", "अ‹~")], rules {
        "" => [9 552, 7 12, 6 6, 3 3, 8 3, 0 2, 1 2, 2 2, 4 2, 5 2],
    } listed {
        4 => [
            "स्वीकुर्वाथाम्",
        ],
        7 => [
            "आसाथाम्",
        ],
        8 => [
            "छृन्दाथाम्",
        ],
    }, true, None),
    // IMPERFECT_MID_2_PL, from IMP_MID_2_PL.
    relation!(IMPERFECT_MID_2_PL, [IMP_MID_2_PL], [("उत्~", "उद~"), ("उल्~", "उद~"), ("सम्~", "सम~"), ("~ि~", "~्य~"), ("~ी~", "~्य~"), ("वि~", "व्य~"), ("ई~", "ऐ~"), ("~", "~"), ("~", "अच्~"), ("~", "अ‹~")], rules {
        "" => [9 554, 7 12, 6 6, 3 3, 8 3, 0 2, 1 2, 2 2, 4 2, 5 2],
    } listed {
        4 => [
            "स्वीकुरुध्वम्",
        ],
        8 => [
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
        "" => [0 601],
    } listed {}, true, None),
    // IMPERFECT_MID_3_PL, from IND_MID_3_PL.
    relation!(IMPERFECT_MID_3_PL, [IND_MID_3_PL], [("उत्~े", "उद~"), ("उल्~े", "उद~"), ("सम्~े", "सम~"), ("वि~े", "व्य~"), ("ई~े", "ऐ~"), ("~े", "~"), ("~े", "अच्~"), ("~े", "अ‹~")], rules {
        "" => [7 552, 5 12, 4 6, 6 3, 0 2, 1 2, 2 2, 3 2],
        "दते" => [7 6, 6 2],
    } listed {
        5 => [
            "आसते",
        ],
        6 => [
            "छृन्दते",
        ],
    }, true, None),
    // FUTURE_ACT_1_SG, from FUTURE_MID_1_SG.
    relation!(FUTURE_ACT_1_SG, [FUTURE_MID_1_SG], [("~े", "~ामि")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // FUTURE_ACT_1_DU, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_1_DU, [FUTURE_ACT_1_SG], [("~मि", "~वः")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // FUTURE_ACT_1_PL, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_1_PL, [FUTURE_ACT_1_SG], [("~ि", "~ः")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // FUTURE_ACT_2_SG, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_2_SG, [FUTURE_ACT_1_SG], [("~ामि", "~सि")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // FUTURE_ACT_2_DU, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_2_DU, [FUTURE_ACT_1_SG], [("~ामि", "~थः")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // FUTURE_ACT_2_PL, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_2_PL, [FUTURE_ACT_1_SG], [("~ामि", "~थ")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // FUTURE_ACT_3_SG, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_3_SG, [FUTURE_ACT_1_SG], [("~ामि", "~ति")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // FUTURE_ACT_3_DU, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_3_DU, [FUTURE_ACT_1_SG], [("~ामि", "~तः")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // FUTURE_ACT_3_PL, from FUTURE_ACT_1_SG.
    relation!(FUTURE_ACT_3_PL, [FUTURE_ACT_1_SG], [("~ामि", "~न्ति")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // FUTURE_MID_1_SG, from IND_MID_1_DU.
    relation!(FUTURE_MID_1_SG, [IND_MID_1_DU], [("~ावहे", "~िष्ये")], rules {
        "" => [0 123],
    } listed {}, true, None),
    // FUTURE_MID_1_DU, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_1_DU, [FUTURE_MID_1_SG], [("~े", "~ावहे")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_MID_1_PL, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_1_PL, [FUTURE_MID_1_SG], [("~े", "~ामहे")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_MID_2_SG, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_2_SG, [FUTURE_MID_1_SG], [("~े", "~से")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_MID_2_DU, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_2_DU, [FUTURE_MID_1_SG], [("~", "~थे")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_MID_2_PL, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_2_PL, [FUTURE_MID_1_SG], [("~े", "~ध्वे")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_MID_3_SG, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_3_SG, [FUTURE_MID_1_SG], [("~े", "~ते")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_MID_3_DU, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_3_DU, [FUTURE_MID_1_SG], [("~", "~ते")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // FUTURE_MID_3_PL, from FUTURE_MID_1_SG.
    relation!(FUTURE_MID_3_PL, [FUTURE_MID_1_SG], [("~े", "~न्ते")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // CONDITIONAL_ACT_1_SG, from FUTURE_ACT_1_SG.
    relation!(CONDITIONAL_ACT_1_SG, [FUTURE_ACT_1_SG], [("~ामि", "अ‹~म्")], rules {
        "" => [0 160],
    } listed {}, true, None),
    // CONDITIONAL_ACT_1_DU, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_1_DU, [CONDITIONAL_ACT_1_SG], [("~म्", "~ाव")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_ACT_1_PL, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_1_PL, [CONDITIONAL_ACT_1_SG], [("~म्", "~ाम")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_ACT_2_SG, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_2_SG, [CONDITIONAL_ACT_1_SG], [("~म्", "~ः")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_ACT_2_DU, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_2_DU, [CONDITIONAL_ACT_1_SG], [("~म्", "~तम्")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_ACT_2_PL, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_2_PL, [CONDITIONAL_ACT_1_SG], [("~म्", "~त")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_ACT_3_SG, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_3_SG, [CONDITIONAL_ACT_1_SG], [("~म्", "~त्")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_ACT_3_DU, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_3_DU, [CONDITIONAL_ACT_1_SG], [("~म्", "~ताम्")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_ACT_3_PL, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_ACT_3_PL, [CONDITIONAL_ACT_1_SG], [("~म्", "~न्")], rules {
        "" => [0 165],
    } listed {}, true, None),
    // CONDITIONAL_MID_1_SG, from CONDITIONAL_ACT_1_SG.
    relation!(CONDITIONAL_MID_1_SG, [CONDITIONAL_ACT_1_SG], [("~म्", "~े")], rules {
        "" => [0 162],
    } listed {}, true, None),
    // CONDITIONAL_MID_1_DU, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_1_DU, [CONDITIONAL_MID_1_SG], [("~े", "~ावहि")], rules {
        "" => [0 167],
    } listed {}, true, None),
    // CONDITIONAL_MID_1_PL, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_1_PL, [CONDITIONAL_MID_1_SG], [("~े", "~ामहि")], rules {
        "" => [0 167],
    } listed {}, true, None),
    // CONDITIONAL_MID_2_SG, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_2_SG, [CONDITIONAL_MID_1_SG], [("~े", "~थाः")], rules {
        "" => [0 167],
    } listed {}, true, None),
    // CONDITIONAL_MID_2_DU, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_2_DU, [CONDITIONAL_MID_1_SG], [("~", "~थाम्")], rules {
        "" => [0 167],
    } listed {}, true, None),
    // CONDITIONAL_MID_2_PL, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_2_PL, [CONDITIONAL_MID_1_SG], [("~े", "~ध्वम्")], rules {
        "" => [0 167],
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
        "" => [0 167],
    } listed {}, true, None),
    // CONDITIONAL_MID_3_PL, from CONDITIONAL_MID_1_SG.
    relation!(CONDITIONAL_MID_3_PL, [CONDITIONAL_MID_1_SG], [("~े", "~न्त")], rules {
        "" => [0 167],
    } listed {}, true, None),
    // PERFECT_ACT_1_SG, from PERFECT_ACT_2_PL.
    relation!(PERFECT_ACT_1_SG, [PERFECT_ACT_2_PL], [("~िद", "~ेद"), ("~ुच", "~ोच"), ("~ुध", "~ोध"), ("~ुव", "~व"), ("~ुष", "~ोष"), ("~ुह", "~ोह"), ("~ृच", "~र्च"), ("~ृत", "~र्त"), ("~ृह", "~र्ह"), ("~ेर", "~चर"), ("~्A", "~A"), ("~्म", "~म"), ("~्य", "~य"), ("~्र", "~र"), ("ऊ~", "उव~"), ("~", "~"), ("~", "~ौ")], rules {
        "" => [15 129, 13 8, 3 7, 16 6, 12 5, 0 3, 5 3, 7 3, 11 3, 1 2, 2 2, 4 2, 6 2, 8 2, 9 2, 10 2, 14 2],
        "च" => [1 2, 6 2],
        "त" => [7 3],
        "द" => [0 3, 15 3, 14 1, 16 1],
        "िद" => [0 3],
        "ध" => [2 2, 15 1, 16 1],
        "न" => [10 2, 15 1],
        "म" => [11 3],
        "य" => [12 5],
        "र" => [13 8, 9 2, 16 2, 15 1],
        "्र" => [13 8, 16 1],
        "व" => [3 7, 15 3],
        "ुव" => [3 7],
        "ष" => [15 3, 4 2],
        "स" => [15 113],
        "ह" => [5 3, 8 2, 15 2],
    } listed {}, false, None),
    // PERFECT_ACT_1_DU, from PERFECT_ACT_2_PL.
    relation!(PERFECT_ACT_1_DU, [PERFECT_ACT_2_PL], [("~्र", "~ृव"), ("~", "~"), ("~", "~िव")], rules {
        "" => [2 210, 1 5, 0 4],
        "र" => [2 9, 0 4],
        "व" => [1 5, 2 5],
        "स" => [2 113],
    } listed {
        0 => [
            "जघ्र",
        ],
    }, true, None),
    // PERFECT_ACT_1_PL, from PERFECT_ACT_1_DU.
    relation!(PERFECT_ACT_1_PL, [PERFECT_ACT_1_DU], [("~व", "~म")], rules {
        "" => [0 220],
    } listed {}, true, None),
    // PERFECT_ACT_2_SG, from PERFECT_ACT_3_SG.
    relation!(PERFECT_ACT_2_SG, [PERFECT_ACT_3_SG], [("~ाA", "~A्थ"), ("~ात", "~त्थ"), ("~ाद", "~त्थ"), ("~ाम", "~A्थ"), ("~ाय", "~ेथ"), ("~ार", "~र्थ"), ("~ाव", "~ोथ"), ("~ास", "~स्थ"), ("~ौ", "~ाथ"), ("~", "~िथ")], rules {
        "" => [9 161, 5 10, 4 7, 6 7, 3 6, 8 6, 0 4, 2 3, 1 2, 7 2],
        "त" => [9 3, 1 2],
        "द" => [9 6, 2 3],
        "न" => [0 4],
        "म" => [3 6],
        "य" => [4 7],
        "र" => [5 10, 9 1],
        "ार" => [5 10],
        "व" => [6 7, 9 2],
        "ाव" => [6 7],
        "स" => [9 113, 7 2],
        "ह" => [9 8],
        "ौ" => [8 6],
    } listed {
        1 => [
            "पपात",
        ],
    }, true, None),
    // PERFECT_ACT_2_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_ACT_2_DU, [PERFECT_MID_1_SG], [("~ंचक्रे", "~मासथुः"), ("~े", "~थुः")], rules {
        "" => [0 110, 1 96],
        "चे" => [1 7],
        "जे" => [1 6],
        "दे" => [1 11],
        "मे" => [1 6],
        "ये" => [1 5],
        "रे" => [0 110, 1 11],
        "क्रे" => [0 110, 1 1],
        "वे" => [1 8],
        "षे" => [1 7],
        "हे" => [1 9],
    } listed {}, true, None),
    // PERFECT_ACT_2_PL, from PERFECT_ACT_2_DU.
    relation!(PERFECT_ACT_2_PL, [PERFECT_ACT_2_DU], [("~थुः", "~")], rules {
        "" => [0 220],
    } listed {}, true, None),
    // PERFECT_ACT_3_SG, from PERFECT_ACT_1_SG.
    relation!(PERFECT_ACT_3_SG, [PERFECT_ACT_1_SG], [("~ज", "~ाज"), ("~त", "~ात"), ("~द", "~ाद"), ("~न", "~ाA"), ("~प", "~ाप"), ("~म", "~ाम"), ("~य", "~ाय"), ("~र", "~ार"), ("~व", "~ाव"), ("~स", "~ास"), ("~ह", "~ाह"), ("~", "~")], rules {
        "" => [11 170, 7 10, 6 7, 8 7, 5 6, 3 5, 2 3, 0 2, 1 2, 4 2, 9 2, 10 2],
        "ज" => [11 4, 0 2],
        "त" => [11 3, 1 2],
        "द" => [11 7, 2 3],
        "न" => [3 5],
        "प" => [4 2, 11 1],
        "म" => [5 6],
        "य" => [6 7],
        "र" => [7 10, 11 1],
        "व" => [8 7, 11 3],
        "स" => [11 113, 9 2],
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
        "" => [0 221],
    } listed {}, true, None),
    // PERFECT_ACT_3_PL, from PERFECT_ACT_2_DU.
    relation!(PERFECT_ACT_3_PL, [PERFECT_ACT_2_DU], [("~थुः", "~ुः")], rules {
        "" => [0 221],
    } listed {}, true, None),
    // PERFECT_MID_1_SG, from IMPERFECT_MID_1_SG.
    relation!(PERFECT_MID_1_SG, [IMPERFECT_MID_1_SG], [("अ~े", "~ांचक्रे"), ("अच~", "चे~"), ("अ~", "च~")], rules {
        "" => [0 108, 1 2, 2 2],
        "ये" => [0 108],
    } listed {}, true, None),
    // PERFECT_MID_1_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_1_DU, [PERFECT_MID_1_SG], [("~्रे", "~ृवहे"), ("~े", "~हे"), ("~े", "~िवहे")], rules {
        "" => [0 113, 2 96, 1 5],
        "चे" => [2 7],
        "जे" => [2 7],
        "दे" => [2 10],
        "मे" => [2 7],
        "ये" => [2 6],
        "रे" => [0 113, 2 8],
        "क्रे" => [0 111],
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
        "" => [0 215],
    } listed {}, true, None),
    // PERFECT_MID_2_SG, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_2_SG, [PERFECT_MID_1_DU], [("~वहे", "~षे")], rules {
        "" => [0 214],
    } listed {}, true, None),
    // PERFECT_MID_2_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_2_DU, [PERFECT_MID_1_SG], [("~े", "~ाथे")], rules {
        "" => [0 215],
    } listed {}, true, None),
    // PERFECT_MID_2_PL, from PERFECT_MID_1_DU.
    relation!(PERFECT_MID_2_PL, [PERFECT_MID_1_DU], [("~वहे", "~ध्वे")], rules {
        "" => [0 215],
    } listed {}, true, None),
    // PERFECT_MID_3_SG, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_SG, [PERFECT_MID_1_SG], [], none, true, None),
    // PERFECT_MID_3_DU, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_DU, [PERFECT_MID_1_SG], [("~े", "~ाते")], rules {
        "" => [0 215],
    } listed {}, true, None),
    // PERFECT_MID_3_PL, from PERFECT_MID_1_SG.
    relation!(PERFECT_MID_3_PL, [PERFECT_MID_1_SG], [("~े", "~िरे")], rules {
        "" => [0 215],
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
        1 => [
            "अकृषत", "अहृषत",
        ],
        4 => [
            "अक्षत", "अग्मत",
        ],
    }, true, None),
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
        "" => [2 124, 0 2, 1 2],
        "न" => [0 2],
    } listed {
        1 => [
            "कर्तिष्यमाण",
        ],
    }, true, None),
    // GERUND, from IND_MID_1_DU.
    relation!(GERUND, [IND_MID_1_DU], [("~च्छावहे", "~त्वा"), ("~ावहे", "~ित्वा")], rules {
        "" => [1 119, 0 2],
        "छावहे" => [0 2],
    } listed {
        0 => [
            "अधिगच्छावहे",
        ],
    }, true, None),
    // PARTICIPLE_PRES_ACT, from IND_ACT_2_PL.
    relation!(PARTICIPLE_PRES_ACT, [IND_ACT_2_PL], [("~ङ्क्थ", "~ञ्चत्"), ("~ङ्क्थ", "~ञ्जत्"), ("~A्ढ", "~ंहत्"), ("~क्थ", "~जत्"), ("~ग्ध", "~हत्"), ("~त्थ", "~दत्"), ("~द्ध", "~धत्"), ("~ब्ध", "~प्सत्"), ("~ष्ठ", "~शत्"), ("~िथ", "~त्"), ("~ीढ", "~िहत्"), ("~ीथ", "~त्"), ("~ीथ", "~्यत्"), ("~ुथ", "~्वत्"), ("~ूथ", "~ुवत्"), ("~ृथ", "~्रत्"), ("~्ठ", "~त्"), ("~्थ", "~त्"), ("~थ", "~त्"), ("~थ", "~यत्"), ("~थ", "~वत्"), ("~थ", "द~")], rules {
        "" => [18 475, 11 18, 13 15, 20 11, 5 7, 17 7, 1 5, 15 5, 16 5, 0 4, 9 4, 3 2, 4 2, 8 2, 12 2, 14 2, 19 2, 21 2, 2 1, 6 1, 7 1, 10 1],
        "ठ" => [16 5, 8 2],
        "जथ" => [18 17],
        "दथ" => [18 16],
        "यथ" => [18 233],
        "रथ" => [18 23],
        "षथ" => [18 38],
        "हथ" => [18 17],
        "िथ" => [9 4, 19 2],
        "ीथ" => [11 18, 12 2],
        "ुथ" => [13 15, 20 11],
        "ूथ" => [14 2],
        "ृथ" => [15 5],
        "्थ" => [5 7, 17 7, 1 5, 0 4, 3 2, 21 2],
        "क्थ" => [1 5, 0 4, 3 2, 17 1],
        "त्थ" => [5 7, 17 2, 21 2],
        "ध" => [4 2, 6 1, 7 1],
    } listed {
        8 => [
            "उष्ठ", "दिदिष्ठ",
        ],
    }, false, None),
    // PARTICIPLE_PRES_MID, from OPT_MID_1_SG.
    relation!(PARTICIPLE_PRES_MID, [OPT_MID_1_SG], [("~ीय", "~ाA"), ("~ेय", "~माA"), ("~ेय", "~माण"), ("~ेय", "~मान"), ("~ेय", "~ाA"), ("~ैय", "~ामाA")], rules {
        "" => [1 567, 0 89, 4 6, 2 5, 3 5, 5 1],
        "ीय" => [0 89],
        "ेय" => [1 567, 4 6, 2 5, 3 5],
        "डेय" => [1 2, 3 2],
    } listed {}, false, None),
    // PARTICIPLE_FUT_ACT, from FUTURE_ACT_1_SG.
    relation!(PARTICIPLE_FUT_ACT, [FUTURE_ACT_1_SG], [("~ामि", "~त्")], rules {
        "" => [0 168],
    } listed {}, true, None),
    // PARTICIPLE_FUT_MID, from FUTURE_MID_1_SG.
    relation!(PARTICIPLE_FUT_MID, [FUTURE_MID_1_SG], [("~े", "~माA")], rules {
        "" => [0 171],
    } listed {}, true, None),
    // PARTICIPLE_PERF_ACT, from PERFECT_ACT_2_PL.
    relation!(PARTICIPLE_PERF_ACT, [PERFECT_ACT_2_PL], [("~्य", "~ीवांस्"), ("~्र", "~ृवांस्"), ("~च", "~क्वांस्"), ("~ज", "~ग्वांस्"), ("~", "~ांस्"), ("~", "~िवांस्"), ("~", "~्वांस्")], rules {
        "" => [5 146, 6 43, 1 8, 4 7, 2 5, 0 4, 3 3],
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
        "स" => [5 110, 6 2],
        "ह" => [6 8, 5 1],
    } listed {
        3 => [
            "आनज", "युयुज", "ससृज",
        ],
        5 => [
            "ईष", "ऊच", "ऊद", "ऊष", "जक्ष", "देह", "पेच", "पेत", "पेद", "सेद",
        ],
        6 => [
            "आनश", "आव", "तक्षयामास", "तिष्टिघ", "ददृश", "ममृज", "लिलिख", "विविश", "ससन", "सुषुप",
        ],
    }, true, None),
    // PARTICIPLE_PERF_MID, from PERFECT_MID_1_SG.
    relation!(PARTICIPLE_PERF_MID, [PERFECT_MID_1_SG], [("~े", "~ाA")], rules {
        "" => [0 215],
    } listed {}, true, None),
];
