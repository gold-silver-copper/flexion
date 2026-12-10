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
pub(super) static RELATIONS: [Relation<'static>; 488] = [
    // IND_ACT_1_DU, from IND_ACT_1_PL. Few or no words have it: changed as IND_ACT_2_PL is into IND_ACT_2_DU.
    relation!(IND_ACT_1_DU, [IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1787],
    } listed {}, true, Some((IND_ACT_2_PL, IND_ACT_2_DU))),
    // IND_ACT_1_PL, from INFINITIVE_PRES_ACT.
    relation!(IND_ACT_1_PL, [INFINITIVE_PRES_ACT], [("~εναι", "~μεν"), ("~ιναι", "~σμεν"), ("~ειν", "~ομεν"), ("~ειν", "~ουμεν"), ("~ναι", "~μεν"), ("~ην", "~ωμεν"), ("~ιν", "~ομεν"), ("~ᾱν", "~ωμεν"), ("~ν", "~μεν")], rules {
        "" => [2 1082, 3 367, 7 114, 8 99, 4 85, 6 12, 5 8, 0 6, 1 6],
        "ι" => [4 85, 0 6, 1 6],
        "εναι" => [4 19, 0 6],
        "ιναι" => [1 6],
        "ᾰναι" => [4 26],
        "ῠναι" => [4 36],
        "ν" => [2 1082, 3 367, 7 114, 8 99, 6 12, 5 8],
        "ην" => [5 8],
        "ιν" => [2 1082, 3 367, 6 12],
        "γειν" => [2 46, 3 41],
        "εγειν" => [2 11],
        "ογειν" => [3 12],
        "υργειν" => [3 9],
        "ζειν" => [2 279, 6 1],
        "θειν" => [3 20, 2 19],
        "οιειν" => [3 7],
        "ικειν" => [3 8],
        "σκειν" => [2 33, 3 1],
        "λειν" => [3 34, 2 32, 6 4],
        "λλειν" => [2 25],
        "πλειν" => [6 3],
        "ᾰλειν" => [3 10],
        "μειν" => [3 32, 2 5],
        "ινειν" => [2 53, 3 2],
        "ονειν" => [3 18],
        "ᾰνειν" => [2 37, 3 2],
        "ῡνειν" => [2 29],
        "οειν" => [3 8, 2 2],
        "οπειν" => [3 8],
        "ρειν" => [3 53, 2 43],
        "ερειν" => [2 13, 3 2],
        "ορειν" => [3 17],
        "ωρειν" => [3 9],
        "σειν" => [2 55, 3 4],
        "τειν" => [2 61, 3 38],
        "ετειν" => [3 9],
        "πτειν" => [2 43],
        "στειν" => [3 8],
        "ττειν" => [2 17],
        "υειν" => [2 112],
        "ᾰχειν" => [3 8, 2 2],
        "ῡειν" => [2 29],
        "υν" => [8 99],
        "ᾱν" => [7 114],
    } listed {
        0 => [
            "προϊεναι", "ἀπῐεναι",
        ],
        2 => [
            "δῃοειν",
        ],
        3 => [
            "ἱνειν",
        ],
        4 => [
            "προϊεναι",
        ],
        6 => [
            "ζειν", "θωειν", "μωλειν", "νειν", "ξειν", "πνειν", "χειν", "ἐκχειν", "ῥειν",
        ],
    }, true, None),
    // IND_ACT_2_SG, from IND_ACT_3_SG.
    relation!(IND_ACT_2_SG, [IND_ACT_3_SG], [("~στι", "~ι"), ("~στῐ", "~ι"), ("~σῐ", "~"), ("~σῐ", "~ς"), ("~", "~ρ"), ("~", "~ς")], rules {
        "" => [5 1686, 3 84, 2 6, 0 3, 1 3, 4 2],
        "ι" => [5 1564, 0 3, 4 2],
        "τι" => [0 3],
        "ᾳ" => [5 114],
        "ῐ" => [3 84, 2 6, 1 3],
        "σῐ" => [3 84, 2 6],
        "ισῐ" => [2 6],
        "τῐ" => [1 3],
    } listed {
        4 => [
            "λᾰτρειει",
        ],
    }, true, None),
    // IND_ACT_2_DU, from INFINITIVE_PRES_ACT.
    relation!(IND_ACT_2_DU, [INFINITIVE_PRES_ACT], [("~εναι", "~τον"), ("~ιναι", "~στον"), ("~ναι", "~τον"), ("~ην", "~ετον"), ("~ιν", "~τον"), ("~ν", "~τον")], rules {
        "" => [4 1082, 5 603, 2 85, 0 6, 1 6, 3 2],
        "ι" => [2 85, 0 6, 1 6],
        "εναι" => [2 19, 0 6],
        "ιναι" => [1 6],
        "ᾰναι" => [2 26],
        "ῠναι" => [2 36],
        "ν" => [4 1082, 5 603, 3 2],
        "ην" => [5 10, 3 2],
        "ιν" => [4 1082, 5 379],
        "γειν" => [4 46, 5 41],
        "εγειν" => [4 11],
        "ογειν" => [5 12],
        "υργειν" => [5 9],
        "ζειν" => [4 279, 5 1],
        "θειν" => [5 20, 4 19],
        "οιειν" => [5 7],
        "ικειν" => [5 8],
        "σκειν" => [4 33, 5 1],
        "λειν" => [5 38, 4 32],
        "λλειν" => [4 25],
        "ᾰλειν" => [5 10],
        "μειν" => [5 32, 4 5],
        "ινειν" => [4 53, 5 2],
        "ονειν" => [5 18],
        "ᾰνειν" => [4 37, 5 2],
        "ῡνειν" => [4 29],
        "οειν" => [5 8, 4 2],
        "οπειν" => [5 8],
        "ρειν" => [5 53, 4 44],
        "ερειν" => [4 13, 5 2],
        "ορειν" => [5 17],
        "ωρειν" => [5 9],
        "σειν" => [4 55, 5 4],
        "ετειν" => [5 9],
        "πτειν" => [4 43],
        "στειν" => [5 8],
        "ττειν" => [4 17],
        "ᾰτειν" => [5 5],
        "υειν" => [4 112],
        "ᾰχειν" => [5 8, 4 2],
        "ῡειν" => [4 29],
        "υν" => [5 99],
        "ᾱν" => [5 114],
    } listed {
        0 => [
            "προϊεναι", "ἀπῐεναι",
        ],
        2 => [
            "προϊεναι",
        ],
        3 => [
            "θναισκην", "λᾰτρειην",
        ],
        4 => [
            "δῃοειν",
        ],
        5 => [
            "ζειν", "θωειν", "νειν", "ξειν", "πνειν", "χειν", "ἐκχειν", "ῥειν",
        ],
    }, true, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1787],
    } listed {}, true, None),
    // IND_ACT_3_SG, from INFINITIVE_PRES_ACT.
    relation!(IND_ACT_3_SG, [INFINITIVE_PRES_ACT], [("~ῐεναι", "~εισῐ"), ("~εναι", "~ησῐ"), ("~ιναι", "~στι"), ("~ιναι", "~στῐ"), ("~οναι", "~ωσῐ"), ("~ᾰναι", "~ησῐ"), ("~ῠναι", "~ῡσῐ"), ("~ην", "~ει"), ("~ην", "~ῃ"), ("~υν", "~ι"), ("~ᾱν", "~ᾳ"), ("~ν", "~")], rules {
        "" => [11 1462, 10 114, 9 99, 6 36, 5 25, 1 19, 8 8, 0 5, 3 4, 4 4, 7 4, 2 3],
        "ι" => [6 36, 5 25, 1 19, 0 5, 3 4, 4 4, 2 3],
        "εναι" => [1 19, 0 5],
        "ῐεναι" => [0 5, 1 1],
        "ιναι" => [3 4, 2 3],
        "οναι" => [4 4],
        "ᾰναι" => [5 25],
        "ῠναι" => [6 36],
        "ν" => [11 1462, 10 114, 9 99, 8 8, 7 4],
        "ην" => [8 8, 7 4],
        "ιν" => [11 1462],
        "υν" => [9 99],
        "ᾱν" => [10 114],
    } listed {
        1 => [
            "ἐπᾰνῐεναι",
        ],
        7 => [
            "θναισκην", "λᾰτρειην",
        ],
    }, true, None),
    // IND_ACT_3_DU, from IND_ACT_2_DU.
    relation!(IND_ACT_3_DU, [IND_ACT_2_DU], [], none, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~εις", "~ᾱσι"), ("~εις", "~ᾱσῐ"), ("~ις", "~ᾱσῐ"), ("~υς", "~ᾱσῐ"), ("~ων", "~εισι"), ("~ων", "~εισῐ"), ("~ων", "~οντῐ"), ("~ων", "~ουσῐ"), ("~ων", "~ᾱσῐ"), ("~ῡς", "~ῠᾱσῐ"), ("~ν", "~σῐ"), ("~ς", "~σῐ")], rules {
        "" => [7 1560, 10 121, 9 36, 11 25, 2 10, 0 6, 8 5, 3 4, 4 3, 5 3, 6 3, 1 2],
        "ν" => [7 1560, 10 121, 8 5, 4 3, 5 3, 6 3],
        "ζων" => [7 279, 10 4],
        "θων" => [7 41],
        "μων" => [7 44, 10 11],
        "σσων" => [7 57],
        "ρτων" => [10 3, 7 1],
        "υων" => [7 112],
        "ῐων" => [7 10, 10 8, 8 4],
        "ς" => [9 36, 11 25, 2 10, 0 6, 3 4, 1 2],
        "ις" => [2 10, 0 6, 1 2],
        "θεις" => [2 9],
        "ῑεις" => [0 5, 1 2],
        "υς" => [3 4],
        "ᾱς" => [11 25],
        "ῡς" => [9 36],
    } listed {
        7 => [
            "ἱνων",
        ],
        8 => [
            "προϊων", "ἀπῐων",
        ],
        10 => [
            "ἱνων",
        ],
    }, true, None),
    // IND_MID_1_SG, from PRESENT_IMPERATIVE_ACT_3_PL.
    relation!(IND_MID_1_SG, [PRESENT_IMPERATIVE_ACT_3_PL], [("~ντων", "~μαι"), ("~ντω", "~μαι")], rules {
        "" => [0 1618, 1 1],
    } listed {}, true, None),
    // IND_MID_1_DU, from IND_MID_1_SG. Few or no words have it: changed as IND_MID_3_SG is into IND_MID_3_DU.
    relation!(IND_MID_1_DU, [IND_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1835],
    } listed {}, true, Some((IND_MID_3_SG, IND_MID_3_DU))),
    // IND_MID_1_PL, from IND_MID_1_SG.
    relation!(IND_MID_1_PL, [IND_MID_1_SG], [("~αι", "~εθα"), ("~αι", "~εθᾰ")], rules {
        "" => [1 1829, 0 5],
        "ιμαι" => [0 5],
    } listed {}, true, None),
    // IND_MID_2_SG, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(IND_MID_2_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~ῑ~ε", "~ι~ῃ"), ("~ῡ~ε", "~υ~ῃ"), ("~ει", "~ῃ"), ("~ε", "~ῃ"), ("~η", "~ᾰσαι"), ("~η", "~ῃ"), ("~ι", "~σαι"), ("~ι", "~ῃ"), ("~υ", "~ι"), ("~υ", "~σαι"), ("~ᾱ", "~ᾳ"), ("~ῡ", "~ῠσαι"), ("~", "~"), ("~", "~αι")], rules {
        "" => [3 964, 12 333, 10 103, 8 94, 11 36, 4 25, 6 18, 13 17, 7 8, 1 5, 9 4, 5 3, 0 2, 2 2],
        "ε" => [3 964, 13 17, 1 5, 0 2],
        "δδε" => [13 2],
        "ῐζε" => [3 127],
        "ῡζε" => [1 3],
        "ιε" => [3 13, 13 3],
        "ττε" => [3 14, 13 3],
        "η" => [4 25, 5 3],
        "τη" => [4 20],
        "ι" => [12 333, 6 18, 7 8, 2 2],
        "γει" => [12 36],
        "θει" => [12 17, 6 9],
        "ῐθει" => [6 7],
        "πλει" => [7 2],
        "ρει" => [12 44],
        "τει" => [12 36],
        "ῑει" => [6 7],
        "υ" => [8 94, 9 4],
        "δου" => [9 4, 8 3],
        "ᾱ" => [10 103],
        "ῡ" => [11 36],
        "νῡ" => [11 34],
    } listed {
        9 => [
            "δῐδου", "προδῐδου", "πᾰρᾰδιδου", "ἀντᾰποδῐδου",
        ],
    }, false, None),
    // IND_MID_2_DU, from IND_ACT_2_DU.
    relation!(IND_MID_2_DU, [IND_ACT_2_DU], [("~τον", "~σθον")], rules {
        "" => [0 1618],
    } listed {}, true, None),
    // IND_MID_2_PL, from IND_MID_2_DU.
    relation!(IND_MID_2_PL, [IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1835],
    } listed {}, true, None),
    // IND_MID_3_SG, from IND_MID_2_DU.
    relation!(IND_MID_3_SG, [IND_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1835],
    } listed {}, true, None),
    // IND_MID_3_DU, from IND_MID_2_DU.
    relation!(IND_MID_3_DU, [IND_MID_2_DU], [], none, true, None),
    // IND_MID_3_PL, from IND_MID_1_SG.
    relation!(IND_MID_3_PL, [IND_MID_1_SG], [("~μαι", "~νται")], rules {
        "" => [0 1834],
    } listed {}, true, None),
    // IND_PASS_1_SG, from IND_MID_1_SG.
    relation!(IND_PASS_1_SG, [IND_MID_1_SG], [], none, true, None),
    // IND_PASS_1_DU, from IND_PASS_1_SG. Few or no words have it: changed as IND_PASS_3_SG is into IND_PASS_3_DU.
    relation!(IND_PASS_1_DU, [IND_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1759],
    } listed {}, true, Some((IND_PASS_3_SG, IND_PASS_3_DU))),
    // IND_PASS_1_PL, from IND_MID_1_PL.
    relation!(IND_PASS_1_PL, [IND_MID_1_PL], [], none, true, None),
    // IND_PASS_2_SG, from IND_MID_2_SG.
    relation!(IND_PASS_2_SG, [IND_MID_2_SG], [], none, true, None),
    // IND_PASS_2_DU, from IND_MID_2_DU.
    relation!(IND_PASS_2_DU, [IND_MID_2_DU], [], none, true, None),
    // IND_PASS_2_PL, from IND_MID_2_PL.
    relation!(IND_PASS_2_PL, [IND_MID_2_PL], [], none, true, None),
    // IND_PASS_3_SG, from IND_MID_3_SG.
    relation!(IND_PASS_3_SG, [IND_MID_3_SG], [], none, true, None),
    // IND_PASS_3_DU, from IND_MID_2_DU.
    relation!(IND_PASS_3_DU, [IND_MID_2_DU], [], none, true, None),
    // IND_PASS_3_PL, from IND_MID_3_PL.
    relation!(IND_PASS_3_PL, [IND_MID_3_PL], [], none, true, None),
    // SUBJ_ACT_1_SG, from IND_ACT_1_SG.
    relation!(SUBJ_ACT_1_SG, [IND_ACT_1_SG], [("~ειμι", "~ω"), ("~ειμι", "~ῐω"), ("~ημῐ", "~ω"), ("~ῡμῐ", "~ῠω"), ("~μῐ", "~"), ("~", "~")], rules {
        "" => [5 1688, 2 45, 3 36, 0 5, 4 4, 1 3],
        "ι" => [0 5, 1 3],
        "ω" => [5 1688],
        "ῐ" => [2 45, 3 36, 4 4],
        "ημῐ" => [2 45],
        "ωμῐ" => [4 4],
        "ῡμῐ" => [3 36],
    } listed {}, true, None),
    // SUBJ_ACT_1_DU, from SUBJ_ACT_1_PL. Few or no words have it: changed as SUBJ_ACT_2_PL is into SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_1_DU, [SUBJ_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1787],
    } listed {}, true, Some((SUBJ_ACT_2_PL, SUBJ_ACT_2_DU))),
    // SUBJ_ACT_1_PL, from SUBJ_ACT_1_SG.
    relation!(SUBJ_ACT_1_PL, [SUBJ_ACT_1_SG], [("~", "~μεν"), ("~", "~μερ"), ("~", "~μες")], rules {
        "" => [0 1783, 1 2, 2 2],
    } listed {}, true, None),
    // SUBJ_ACT_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_ACT_2_SG, [SUBJ_ACT_3_SG], [("~", "~ρ"), ("~", "~ς")], rules {
        "" => [1 1785, 0 2],
    } listed {}, true, None),
    // SUBJ_ACT_2_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_ACT_2_DU, [SUBJ_MID_2_DU], [("~σθον", "~τον")], rules {
        "" => [0 1619],
    } listed {}, true, None),
    // SUBJ_ACT_2_PL, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_2_PL, [SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1787],
    } listed {}, true, None),
    // SUBJ_ACT_3_SG, from PARTICIPLE_PRES_ACT.
    relation!(SUBJ_ACT_3_SG, [PARTICIPLE_PRES_ACT], [("~εις", "~ῃ"), ("~εων", "~ῃ"), ("~ους", "~ῳ"), ("~ων", "~οι"), ("~ων", "~ᾳ"), ("~ων", "~ῃ"), ("~ως", "~ῃ"), ("~ᾱς", "~ῃ"), ("~ῡς", "~ῠῃ")], rules {
        "" => [5 1482, 4 113, 3 99, 8 36, 7 26, 0 19, 1 4, 2 4, 6 1],
        "ν" => [5 1482, 4 113, 3 99, 1 4],
        "εων" => [5 26, 1 4, 3 2, 4 1],
        "ζων" => [5 282, 4 1],
        "ιων" => [5 25, 3 12, 4 3],
        "σκων" => [5 35],
        "λων" => [5 66, 3 14, 4 11],
        "μων" => [5 38, 4 10, 3 7],
        "ῡνων" => [5 29],
        "ρων" => [5 99, 3 18, 4 14],
        "ιρων" => [5 33, 4 1],
        "σσων" => [5 56, 3 1],
        "ρτων" => [4 3, 3 1],
        "υων" => [5 112],
        "ῐων" => [5 9, 4 8, 3 5],
        "ῡων" => [5 29],
        "ς" => [8 36, 7 26, 0 19, 2 4, 6 1],
        "ις" => [0 19],
        "υς" => [2 4],
        "ᾱς" => [7 26],
        "ῡς" => [8 36],
    } listed {
        4 => [
            "ἐμπῐμπρων",
        ],
    }, true, None),
    // SUBJ_ACT_3_DU, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_3_DU, [SUBJ_ACT_2_DU], [], none, true, None),
    // SUBJ_ACT_3_PL, from SUBJ_ACT_1_SG.
    relation!(SUBJ_ACT_3_PL, [SUBJ_ACT_1_SG], [("~", "~ντῐ"), ("~", "~σι"), ("~", "~σῐ")], rules {
        "" => [2 1778, 1 4, 0 3],
    } listed {}, true, None),
    // SUBJ_MID_1_SG, from SUBJ_ACT_1_SG.
    relation!(SUBJ_MID_1_SG, [SUBJ_ACT_1_SG], [("~", "~μαι")], rules {
        "" => [0 1619],
    } listed {}, true, None),
    // SUBJ_MID_1_DU, from SUBJ_MID_1_PL. Few or no words have it: changed as SUBJ_MID_2_PL is into SUBJ_MID_2_DU.
    relation!(SUBJ_MID_1_DU, [SUBJ_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1834],
    } listed {}, true, Some((SUBJ_MID_2_PL, SUBJ_MID_2_DU))),
    // SUBJ_MID_1_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_1_PL, [SUBJ_MID_1_SG], [("~αι", "~εθᾰ"), ("~", "~μεν")], rules {
        "" => [0 1830, 1 2],
        "ι" => [0 1830],
        "ω" => [1 2],
    } listed {}, true, None),
    // SUBJ_MID_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_MID_2_SG, [SUBJ_ACT_3_SG], [], none, true, None),
    // SUBJ_MID_2_DU, from PRESENT_IMPERATIVE_MID_2_SG.
    relation!(SUBJ_MID_2_DU, [PRESENT_IMPERATIVE_MID_2_SG], [("~εου", "~ησθον"), ("~εσο", "~ησθον"), ("~ισο", "~ησθον"), ("~οσο", "~ωσθον"), ("~ᾰσο", "~ησθον"), ("~εο", "~ησθον"), ("~θῐ", "~ητον"), ("~ου", "~ησθον"), ("~ου", "~ωσθον"), ("~σο", "~ησθον"), ("~ω", "~ησθον"), ("~ω", "~ᾱσθον")], rules {
        "" => [7 1485, 11 118, 8 103, 9 40, 4 32, 1 19, 5 19, 2 5, 3 4, 10 4, 0 2, 6 2],
        "ο" => [9 40, 4 32, 1 19, 5 19, 2 5, 3 4],
        "εο" => [5 19],
        "σο" => [9 40, 4 32, 1 19, 2 5, 3 4],
        "εσο" => [1 19],
        "ισο" => [2 5],
        "οσο" => [3 4],
        "ᾰσο" => [4 32],
        "ῠσο" => [9 40],
        "υ" => [7 1485, 8 103, 0 2],
        "εου" => [7 23, 0 2, 8 2],
        "ζου" => [7 285],
        "ιου" => [7 21, 8 14],
        "λου" => [7 74, 8 15],
        "ρου" => [7 94, 8 20],
        "τρου" => [8 5, 7 2],
        "υου" => [7 114],
        "ῐου" => [8 8, 7 3],
        "ω" => [11 118, 10 4],
        "χρω" => [10 2, 11 1],
        "ῐ" => [6 2],
    } listed {
        8 => [
            "ἀρου",
        ],
    }, true, None),
    // SUBJ_MID_2_PL, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_2_PL, [SUBJ_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1834],
    } listed {}, true, None),
    // SUBJ_MID_3_SG, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_3_SG, [SUBJ_MID_2_DU], [("~ητον", "~ῃ"), ("~σθον", "~ται")], rules {
        "" => [1 1832, 0 2],
        "τον" => [0 2],
    } listed {}, true, None),
    // SUBJ_MID_3_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_3_DU, [SUBJ_MID_2_DU], [], none, true, None),
    // SUBJ_MID_3_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_3_PL, [SUBJ_MID_1_SG], [("~ωμαι", "~εωνται"), ("~μαι", "~νται"), ("~", "~σῐ")], rules {
        "" => [1 1826, 0 4, 2 2],
        "κωμαι" => [1 83, 0 4],
        "ω" => [2 2],
    } listed {}, true, None),
    // SUBJ_PASS_1_SG, from SUBJ_MID_1_SG.
    relation!(SUBJ_PASS_1_SG, [SUBJ_MID_1_SG], [], none, true, None),
    // SUBJ_PASS_1_DU, from SUBJ_PASS_1_SG. Few or no words have it: changed as SUBJ_PASS_3_SG is into SUBJ_PASS_3_DU.
    relation!(SUBJ_PASS_1_DU, [SUBJ_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1758],
    } listed {}, true, Some((SUBJ_PASS_3_SG, SUBJ_PASS_3_DU))),
    // SUBJ_PASS_1_PL, from SUBJ_MID_1_PL.
    relation!(SUBJ_PASS_1_PL, [SUBJ_MID_1_PL], [], none, true, None),
    // SUBJ_PASS_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_PASS_2_SG, [SUBJ_ACT_3_SG], [], none, true, None),
    // SUBJ_PASS_2_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_PASS_2_DU, [SUBJ_MID_2_DU], [], none, true, None),
    // SUBJ_PASS_2_PL, from SUBJ_MID_2_PL.
    relation!(SUBJ_PASS_2_PL, [SUBJ_MID_2_PL], [], none, true, None),
    // SUBJ_PASS_3_SG, from SUBJ_MID_3_SG.
    relation!(SUBJ_PASS_3_SG, [SUBJ_MID_3_SG], [], none, true, None),
    // SUBJ_PASS_3_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_PASS_3_DU, [SUBJ_MID_2_DU], [], none, true, None),
    // SUBJ_PASS_3_PL, from SUBJ_MID_3_PL.
    relation!(SUBJ_PASS_3_PL, [SUBJ_MID_3_PL], [], none, true, None),
    // OPT_ACT_1_SG, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(OPT_ACT_1_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~ισθι", "~ειην"), ("~ῐσθῐ", "~ειην"), ("~ῑ~ε", "~ι~οιμῐ"), ("~ῡ~ε", "~υ~οιμῐ"), ("~ει", "~οιην"), ("~θῐ", "~οιμῐ"), ("~ε", "~οιμῐ"), ("~η", "~αιην"), ("~η", "~εοιμῐ"), ("~η", "~ῳην"), ("~ι", "~οιμῐ"), ("~υ", "~ιην"), ("~ᾱ", "~ῳην"), ("~ῡ", "~ῠοιμῐ"), ("~", "~ην")], rules {
        "" => [6 1076, 4 367, 12 113, 11 102, 13 36, 7 25, 14 19, 10 13, 9 8, 3 5, 5 5, 0 4, 1 2, 2 2, 8 2],
        "ε" => [6 1076, 3 5, 2 2],
        "ῡζε" => [3 3, 6 1],
        "η" => [7 25, 9 8, 8 2],
        "ζη" => [9 3],
        "γρη" => [8 2],
        "τη" => [7 20],
        "ι" => [4 367, 14 19, 10 13, 0 4],
        "ει" => [4 367, 14 19, 10 13],
        "γει" => [4 41],
        "θει" => [4 20, 14 9, 10 1],
        "ῐθει" => [14 7],
        "πλει" => [10 3],
        "ρει" => [4 53],
        "τει" => [4 38],
        "ῑει" => [14 7],
        "θι" => [0 4],
        "υ" => [11 102],
        "ου" => [11 102],
        "ᾱ" => [12 113],
        "ῐ" => [5 5, 1 2],
        "ῡ" => [13 36],
        "νῡ" => [13 34],
    } listed {}, false, None),
    // OPT_ACT_1_DU, from OPT_ACT_1_PL. Few or no words have it: changed as OPT_ACT_2_PL is into OPT_ACT_2_DU.
    relation!(OPT_ACT_1_DU, [OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1787],
    } listed {}, true, Some((OPT_ACT_2_PL, OPT_ACT_2_DU))),
    // OPT_ACT_1_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_1_PL, [OPT_ACT_2_DU], [("~τον", "~μεν"), ("~τον", "~μερ"), ("~τον", "~μες")], rules {
        "" => [0 1783, 1 2, 2 2],
    } listed {}, true, None),
    // OPT_ACT_2_SG, from OPT_ACT_3_SG.
    relation!(OPT_ACT_2_SG, [OPT_ACT_3_SG], [("~", "~ρ"), ("~", "~ς")], rules {
        "" => [1 1785, 0 2],
    } listed {}, true, None),
    // OPT_ACT_2_DU, from PARTICIPLE_PRES_ACT.
    relation!(OPT_ACT_2_DU, [PARTICIPLE_PRES_ACT], [("~υς", "~ιτον"), ("~ων", "~ειητον"), ("~ων", "~ειτον"), ("~ων", "~οιτον"), ("~ων", "~ῳτον"), ("~ᾱς", "~αιτον"), ("~ῡς", "~ῠοιτον"), ("~ς", "~τον")], rules {
        "" => [3 1571, 4 121, 6 36, 5 26, 7 19, 0 4, 1 4, 2 2],
        "ν" => [3 1571, 4 121, 1 4, 2 2],
        "ζων" => [3 279, 4 4],
        "θων" => [3 41],
        "μων" => [3 44, 4 11],
        "σσων" => [3 57],
        "ρτων" => [4 3, 3 1],
        "υων" => [3 112],
        "ῐων" => [3 14, 4 8],
        "ς" => [6 36, 5 26, 7 19, 0 4],
        "ις" => [7 19],
        "υς" => [0 4],
        "ᾱς" => [5 26],
        "ῡς" => [6 36],
    } listed {
        3 => [
            "ἱνων",
        ],
        4 => [
            "ἐμπῐμπρων", "ἱνων",
        ],
    }, true, None),
    // OPT_ACT_2_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_2_PL, [OPT_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1787],
    } listed {}, true, None),
    // OPT_ACT_3_SG, from OPT_ACT_1_SG.
    relation!(OPT_ACT_3_SG, [OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 1143, 1 643],
        "ν" => [1 643],
        "ῐ" => [0 1143],
    } listed {}, true, None),
    // OPT_ACT_3_DU, from OPT_ACT_2_DU.
    relation!(OPT_ACT_3_DU, [OPT_ACT_2_DU], [("~ον", "~ην"), ("~ον", "~ᾱν")], rules {
        "" => [0 1780, 1 6],
        "γρεοιτον" => [1 2],
    } listed {}, true, None),
    // OPT_ACT_3_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_3_PL, [OPT_ACT_2_DU], [("~τον", "~εν"), ("~τον", "~ησᾰν"), ("~τον", "~σαν")], rules {
        "" => [0 1781, 1 2, 2 2],
        "ητον" => [2 2],
        "ειτον" => [0 20, 1 2],
    } listed {}, true, None),
    // OPT_MID_1_SG, from OPT_MID_3_DU.
    relation!(OPT_MID_1_SG, [OPT_MID_3_DU], [("~σθ~", "~μ~"), ("~την", "~μῐ")], rules {
        "" => [0 1830, 1 2],
        "την" => [1 2],
    } listed {}, true, None),
    // OPT_MID_1_DU, from OPT_MID_1_PL. Few or no words have it: changed as OPT_MID_2_PL is into OPT_MID_2_DU.
    relation!(OPT_MID_1_DU, [OPT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1832],
    } listed {}, true, Some((OPT_MID_2_PL, OPT_MID_2_DU))),
    // OPT_MID_1_PL, from SUBJ_MID_1_SG.
    relation!(OPT_MID_1_PL, [SUBJ_MID_1_SG], [("~ωμαι", "~αιμεθᾰ"), ("~ωμαι", "~ειμεθᾰ"), ("~ωμαι", "~οιμεθᾰ"), ("~ωμαι", "~ῳμεθᾰ"), ("~ω", "~οιμεν")], rules {
        "" => [2 1657, 3 122, 0 31, 1 19, 4 2],
        "ζωμαι" => [2 285],
        "θωμαι" => [2 39, 1 10],
        "ῐθωμαι" => [1 8],
        "μωμαι" => [2 45, 3 11],
        "χρωμαι" => [3 3],
        "τωμαι" => [2 109, 0 21, 3 12],
        "πτωμαι" => [2 44, 3 1],
        "στωμαι" => [0 21, 2 9, 3 1],
        "υωμαι" => [2 115],
        "ῐωμαι" => [2 12, 3 9],
        "ῑωμαι" => [1 7, 2 6],
        "ῠωμαι" => [2 61],
        "ω" => [4 2],
    } listed {
        0 => [
            "δῠνωμαι", "κῐδνωμαι",
        ],
        1 => [
            "κᾰθῑωμαι", "ξῠνῑωμαι", "προϊωμαι", "σῠνῑωμαι", "ἀφῑωμαι", "ἐνῑωμαι", "ἐξῑωμαι",
            "ἐφῑωμαι",
        ],
        2 => [
            "ἀρωμαι", "ἱνωμαι",
        ],
        3 => [
            "ἀρωμαι", "ἐδρωμαι", "ἐμπῐμπρωμαι", "ἱνωμαι",
        ],
    }, true, None),
    // OPT_MID_2_SG, from OPT_MID_1_PL.
    relation!(OPT_MID_2_SG, [OPT_MID_1_PL], [("~μεθᾰ", "~ο"), ("~μεν", "~ς")], rules {
        "" => [0 1830, 1 2],
        "ν" => [1 2],
        "ᾰ" => [0 1830],
    } listed {}, true, None),
    // OPT_MID_2_DU, from OPT_MID_1_PL.
    relation!(OPT_MID_2_DU, [OPT_MID_1_PL], [("~μεθᾰ", "~σθον"), ("~μεν", "~τον")], rules {
        "" => [0 1830, 1 2],
        "ν" => [1 2],
        "ᾰ" => [0 1830],
    } listed {}, true, None),
    // OPT_MID_2_PL, from OPT_MID_2_DU.
    relation!(OPT_MID_2_PL, [OPT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1832],
    } listed {}, true, None),
    // OPT_MID_3_SG, from OPT_MID_1_PL.
    relation!(OPT_MID_3_SG, [OPT_MID_1_PL], [("~μεθᾰ", "~το"), ("~μεν", "~")], rules {
        "" => [0 1830, 1 2],
        "ν" => [1 2],
        "ᾰ" => [0 1830],
    } listed {}, true, None),
    // OPT_MID_3_DU, from OPT_MID_2_DU.
    relation!(OPT_MID_3_DU, [OPT_MID_2_DU], [("~ον", "~ην"), ("~ον", "~ᾱν")], rules {
        "" => [0 1830, 1 3],
    } listed {}, true, None),
    // OPT_MID_3_PL, from OPT_MID_1_PL.
    relation!(OPT_MID_3_PL, [OPT_MID_1_PL], [("~μεθᾰ", "~ντο"), ("~μεν", "~εν")], rules {
        "" => [0 1828, 1 2],
        "ν" => [1 2],
        "ᾰ" => [0 1828],
    } listed {}, true, None),
    // OPT_PASS_1_SG, from OPT_MID_1_SG.
    relation!(OPT_PASS_1_SG, [OPT_MID_1_SG], [], none, true, None),
    // OPT_PASS_1_DU, from OPT_PASS_1_SG. Few or no words have it: changed as OPT_PASS_2_SG is into OPT_PASS_2_DU.
    relation!(OPT_PASS_1_DU, [OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1758],
    } listed {}, true, Some((OPT_PASS_2_SG, OPT_PASS_2_DU))),
    // OPT_PASS_1_PL, from OPT_MID_1_PL.
    relation!(OPT_PASS_1_PL, [OPT_MID_1_PL], [], none, true, None),
    // OPT_PASS_2_SG, from OPT_MID_2_SG.
    relation!(OPT_PASS_2_SG, [OPT_MID_2_SG], [], none, true, None),
    // OPT_PASS_2_DU, from OPT_MID_2_DU.
    relation!(OPT_PASS_2_DU, [OPT_MID_2_DU], [], none, true, None),
    // OPT_PASS_2_PL, from OPT_MID_2_PL.
    relation!(OPT_PASS_2_PL, [OPT_MID_2_PL], [], none, true, None),
    // OPT_PASS_3_SG, from OPT_MID_3_SG.
    relation!(OPT_PASS_3_SG, [OPT_MID_3_SG], [], none, true, None),
    // OPT_PASS_3_DU, from OPT_MID_3_DU.
    relation!(OPT_PASS_3_DU, [OPT_MID_3_DU], [], none, true, None),
    // OPT_PASS_3_PL, from OPT_MID_3_PL.
    relation!(OPT_PASS_3_PL, [OPT_MID_3_PL], [], none, true, None),
    // PRESENT_IMPERATIVE_ACT_2_SG, from PRESENT_IMPERATIVE_ACT_3_SG.
    relation!(PRESENT_IMPERATIVE_ACT_2_SG, [PRESENT_IMPERATIVE_ACT_3_SG], [("~εστω", "~ισθι"), ("~εστω", "~ῐσθῐ"), ("~υ~τω", "~ῡ~"), ("~ᾰτω", "~η"), ("~ῠτω", "~ῡ"), ("~τω", "~"), ("~τω", "~θῐ"), ("~τω", "~ι"), ("~τω", "~υ")], rules {
        "" => [5 1679, 4 36, 3 25, 7 19, 6 7, 0 4, 8 4, 2 3, 1 2],
        "ετω" => [5 1077, 7 19, 2 3],
        "υζετω" => [2 2],
        "θετω" => [5 19, 7 9],
        "ῐθετω" => [7 7],
        "ῑετω" => [7 7, 5 6],
        "ιτω" => [5 380],
        "οτω" => [8 4],
        "στω" => [0 4, 1 2, 6 1],
        "υτω" => [5 99],
        "ᾰτω" => [3 25, 6 1],
        "ᾱτω" => [5 113],
        "ῐτω" => [6 4],
        "ῠτω" => [4 36],
    } listed {
        6 => [
            "προϊτω",
        ],
        7 => [
            "διατιθετω", "κᾰθῑετω", "ξῠνῑετω", "προϊετω", "σῠνῑετω", "ἀφῑετω", "ἐκτιθετω", "ἐνῑετω",
            "ἐξῑετω", "ἐπᾰνῐετω", "ἐφῑετω", "ἱετω",
        ],
    }, true, None),
    // PRESENT_IMPERATIVE_ACT_2_DU, from IND_ACT_2_DU.
    relation!(
        PRESENT_IMPERATIVE_ACT_2_DU,
        [IND_ACT_2_DU],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_ACT_2_PL, from IND_ACT_2_PL.
    relation!(
        PRESENT_IMPERATIVE_ACT_2_PL,
        [IND_ACT_2_PL],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_ACT_3_SG, from IND_ACT_2_DU.
    relation!(PRESENT_IMPERATIVE_ACT_3_SG, [IND_ACT_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1786],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_DU, from PRESENT_IMPERATIVE_ACT_3_SG.
    relation!(PRESENT_IMPERATIVE_ACT_3_DU, [PRESENT_IMPERATIVE_ACT_3_SG], [("~", "~ν")], rules {
        "" => [0 1788],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_PL, from IND_ACT_1_PL.
    relation!(PRESENT_IMPERATIVE_ACT_3_PL, [IND_ACT_1_PL], [("~μεν", "~ντον"), ("~μεν", "~ντων"), ("~μεν", "~οντων"), ("~μεν", "~των"), ("~μερ", "~ντων"), ("~μες", "~ντω")], rules {
        "" => [1 1767, 2 6, 3 6, 0 2, 4 2, 5 1],
        "ομεν" => [1 1098, 0 2],
        "σμεν" => [3 6],
        "υμεν" => [1 466],
        "ῐμεν" => [2 5],
        "ρ" => [4 2],
    } listed {
        2 => [
            "προϊμεν",
        ],
    }, true, None),
    // PRESENT_IMPERATIVE_MID_2_SG, from OPT_MID_2_SG.
    relation!(PRESENT_IMPERATIVE_MID_2_SG, [OPT_MID_2_SG], [("~αιο", "~ᾰσο"), ("~οιο", "~εισο"), ("~οιο", "~εο"), ("~οιο", "~σο"), ("~οις", "~θῐ"), ("~ιο", "~σο"), ("~ιο", "~υ"), ("~ῳο", "~ω")], rules {
        "" => [6 1590, 7 122, 3 40, 0 32, 5 23, 2 19, 1 4, 4 2],
        "ιο" => [6 1590, 3 40, 0 32, 5 23, 2 19, 1 4],
        "αιο" => [0 32],
        "ειο" => [5 19],
        "οιο" => [6 1590, 3 40, 2 19, 1 4, 5 4],
        "δοιο" => [6 35, 5 4, 2 3],
        "ζοιο" => [6 285],
        "κοιο" => [6 73, 1 4, 2 1],
        "τοιο" => [6 105, 2 4],
        "ῠοιο" => [3 40, 6 21],
        "νῠοιο" => [3 38, 6 6],
        "ῳο" => [7 122],
        "ς" => [4 2],
    } listed {
        2 => [
            "αἰδοιο", "δειλοιο",
        ],
        5 => [
            "δῐδοιο", "προδῐδοιο", "πᾰρᾰδιδοιο", "ἀντᾰποδῐδοιο",
        ],
        6 => [
            "αἰδοιο", "δῐδοιο",
        ],
    }, true, None),
    // PRESENT_IMPERATIVE_MID_2_DU, from IND_MID_2_DU.
    relation!(
        PRESENT_IMPERATIVE_MID_2_DU,
        [IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_MID_2_PL, from IND_MID_2_PL.
    relation!(
        PRESENT_IMPERATIVE_MID_2_PL,
        [IND_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_MID_3_SG, from IND_MID_2_DU.
    relation!(PRESENT_IMPERATIVE_MID_3_SG, [IND_MID_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1831],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_MID_3_DU, from PRESENT_IMPERATIVE_MID_3_SG.
    relation!(PRESENT_IMPERATIVE_MID_3_DU, [PRESENT_IMPERATIVE_MID_3_SG], [("~", "~ν")], rules {
        "" => [0 1835],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_MID_3_PL, from PRESENT_IMPERATIVE_MID_3_DU.
    relation!(
        PRESENT_IMPERATIVE_MID_3_PL,
        [PRESENT_IMPERATIVE_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_PASS_2_SG, from PRESENT_IMPERATIVE_MID_2_SG.
    relation!(
        PRESENT_IMPERATIVE_PASS_2_SG,
        [PRESENT_IMPERATIVE_MID_2_SG],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_PASS_2_DU, from IND_MID_2_DU.
    relation!(
        PRESENT_IMPERATIVE_PASS_2_DU,
        [IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_PASS_2_PL, from IND_MID_2_PL.
    relation!(
        PRESENT_IMPERATIVE_PASS_2_PL,
        [IND_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_PASS_3_SG, from PRESENT_IMPERATIVE_MID_3_SG.
    relation!(
        PRESENT_IMPERATIVE_PASS_3_SG,
        [PRESENT_IMPERATIVE_MID_3_SG],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_PASS_3_DU, from PRESENT_IMPERATIVE_MID_3_DU.
    relation!(
        PRESENT_IMPERATIVE_PASS_3_DU,
        [PRESENT_IMPERATIVE_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // PRESENT_IMPERATIVE_PASS_3_PL, from PRESENT_IMPERATIVE_MID_3_DU.
    relation!(
        PRESENT_IMPERATIVE_PASS_3_PL,
        [PRESENT_IMPERATIVE_MID_3_DU],
        [],
        none,
        false,
        None
    ),
    // IMPERFECT_ACT_1_SG, from IMPERFECT_ACT_1_PL.
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_1_PL], [("~εμεν", "~ην"), ("~ᾰμεν", "~ην"), ("~ῠμεν", "~ῡν"), ("~μεν", "~"), ("~μεν", "~ν"), ("~μεν", "~υν"), ("~μεν", "~ᾰ"), ("~μες", "~ν")], rules {
        "" => [4 1450, 2 35, 1 25, 0 16, 6 6, 3 5, 5 3, 7 1],
        "εμεν" => [0 16],
        "ημεν" => [3 5],
        "ομεν" => [4 939, 5 3],
        "δομεν" => [4 13, 5 3],
        "υμεν" => [4 405],
        "ωμεν" => [4 106],
        "ᾰμεν" => [1 25],
        "ῃμεν" => [6 6],
        "ῠμεν" => [2 35],
    } listed {
        5 => [
            "ἀντᾰπεδῐδομεν",
        ],
    }, true, None),
    // IMPERFECT_ACT_1_DU, from IMPERFECT_ACT_1_PL. Few or no words have it: changed as IMPERFECT_ACT_2_PL is into IMPERFECT_ACT_2_DU.
    relation!(
        IMPERFECT_ACT_1_DU,
        [IMPERFECT_ACT_1_PL],
        [],
        none,
        true,
        Some((IMPERFECT_ACT_2_PL, IMPERFECT_ACT_2_DU))
    ),
    // IMPERFECT_ACT_1_PL, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_ACT_1_PL, [IMPERFECT_MID_1_PL], [("~θᾰ", "~ν")], rules {
        "" => [0 1397],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_PL], [("~ᾰτε", "~ης"), ("~ῠτε", "~ῡς"), ("~τε", "~εισθᾰ"), ("~τε", "~ις"), ("~τε", "~ς"), ("~τε", "~σθα"), ("~τε", "~σθᾰ"), ("~τε", "~υς")], rules {
        "" => [4 1450, 1 35, 0 25, 3 16, 2 6, 5 3, 7 3, 6 2],
        "ετε" => [4 929, 3 16],
        "ζετε" => [4 246],
        "θετε" => [4 14, 3 6],
        "ῑετε" => [3 8, 4 6],
        "ητε" => [4 6, 5 3, 6 2],
        "ιτε" => [4 330],
        "οτε" => [7 3],
        "υτε" => [4 85],
        "ᾰτε" => [0 25],
        "ᾱτε" => [4 100],
        "ῃτε" => [2 6],
        "ῠτε" => [1 35],
    } listed {
        3 => [
            "διετιθετε", "κατετῐθετε", "κᾰθῑετε", "ξῠνῑετε", "προϊετε", "σῠνῑετε", "ἀφῑετε",
            "ἐνῑετε", "ἐξετιθετε", "ἐξῑετε", "ἐφῑετε", "ἱετε",
        ],
        6 => [
            "ἐνητε",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_ACT_2_PL], [("~τε", "~στον"), ("~ε", "~ον")], rules {
        "" => [1 1536, 0 6],
        "ετε" => [1 945],
        "ητε" => [1 6, 0 5],
    } listed {
        0 => [
            "ἐνητε", "ἠτε",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_3_PL], [("~ιτε", "~ετε"), ("~ουν", "~ειτε"), ("~σαν", "~τε"), ("~σᾰν", "~τε"), ("~ον", "~ετε"), ("~ον", "~ιτε"), ("~ων", "~ητε"), ("~ων", "~ᾱτε"), ("~ν", "~τε")], rules {
        "" => [4 929, 1 321, 7 100, 3 88, 8 85, 5 9, 6 6, 2 3, 0 1],
        "αν" => [2 3],
        "ον" => [4 929, 5 9],
        "εον" => [4 12, 5 9],
        "υν" => [1 321, 8 85],
        "γουν" => [1 35, 8 1],
        "ιουν" => [8 11, 1 4],
        "ῐουν" => [8 5],
        "ων" => [7 100, 6 6],
        "ψων" => [6 2],
        "ᾰν" => [3 88],
    } listed {
        5 => [
            "ἐζεον", "ἐθεον", "ἐπλεον", "ἐχεον",
        ],
        6 => [
            "ἀπεζων", "ἐπεινων",
        ],
        8 => [
            "κᾰκουν", "ἀπελῠτρουν", "ἀπηκρῑβουν", "ἠρουν",
        ],
    }, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~σθα", "~ν"), ("~σθᾰ", "~ν"), ("~ς", "~"), ("~σ", "~ν")], rules {
        "" => [2 1530, 1 8, 0 3, 3 1],
        "α" => [0 3],
        "ς" => [2 1530],
        "ᾰ" => [1 8],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1542],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_SG.
    relation!(IMPERFECT_ACT_3_PL, [IMPERFECT_ACT_1_SG], [("~ην", "~εσᾰν"), ("~ην", "~ᾰσᾰν"), ("~υν", "~σᾰν"), ("~ῡν", "~ῠσᾰν"), ("~ᾰ", "~σᾰν"), ("~", "~"), ("~", "~σαν"), ("~", "~σᾰν")], rules {
        "" => [5 1449, 3 35, 1 25, 0 16, 4 6, 2 3, 6 3, 7 2],
        "η" => [6 3, 7 2],
        "ν" => [5 1449, 3 35, 1 25, 0 16, 2 3],
        "ην" => [1 25, 0 16],
        "θην" => [0 6],
        "την" => [1 20],
        "ῑην" => [0 8],
        "ον" => [5 938],
        "υν" => [5 405, 2 3],
        "δουν" => [5 10, 2 3],
        "ων" => [5 106],
        "ῡν" => [3 35],
        "ᾰ" => [4 6],
    } listed {
        0 => [
            "προϊην", "ἱην",
        ],
        2 => [
            "προυδῐδουν", "ἀντᾰπεδῐδουν", "ἐδῐδουν",
        ],
    }, true, None),
    // IMPERFECT_MID_1_SG, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_MID_1_SG, [IMPERFECT_MID_1_PL], [("~εθα", "~ην"), ("~εθᾰ", "~ην"), ("~μεν", "~ᾰ")], rules {
        "" => [1 1570, 0 6, 2 2],
        "α" => [0 6],
        "ν" => [2 2],
        "ᾰ" => [1 1570],
    } listed {}, true, None),
    // IMPERFECT_MID_1_DU, from IMPERFECT_MID_1_PL. Few or no words have it: changed as IMPERFECT_MID_2_PL is into IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_1_DU, [IMPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1579],
    } listed {}, true, Some((IMPERFECT_MID_2_PL, IMPERFECT_MID_2_DU))),
    // IMPERFECT_MID_1_PL, from IND_MID_1_PL.
    relation!(IMPERFECT_MID_1_PL, [IND_MID_1_PL], [("~γκινδῡνευομεθᾰ", "~νεκινδῡνευομεθᾰ"), ("~ᾰλαμβᾰνομεθᾰ", "~ελαμβᾰνομεθᾰ"), ("~ᾰλᾰμβᾰνομεθᾰ", "~ελᾰμβᾰνομεθᾰ"), ("~ᾰσκευᾰζομεθᾰ", "~εσκευᾰζομεθᾰ"), ("~ᾰλλᾰσσομεθᾰ", "~ηλλᾰσσομεθᾰ"), ("~ᾰστρεφομεθᾰ", "~εστρεφομεθᾰ"), ("~ᾰβαινομεθᾰ", "~εβαινομεθᾰ"), ("~ᾰκᾰλουμεθᾰ", "~εκᾰλουμεθᾰ"), ("~μφερομεθᾰ", "~νεφερομεθᾰ"), ("~ῐτῐθεμεθᾰ", "~ετῐθεμεθᾰ"), ("~αλῡομεθᾰ", "~ελῡομεθᾰ"), ("~ερχομεθᾰ", "~ηρχομεθᾰ"), ("~ιστᾰμεθᾰ", "~ῑστᾰμεθᾰ"), ("~ομνῠμεθᾰ", "~ωμνῠμεθᾰ"), ("~ᾰλῡομεθᾰ", "~ελῡομεθᾰ"), ("~λκομεθᾰ", "~ιλκομεθᾰ"), ("~ορωμεθᾰ", "~ωρωμεθᾰ"), ("~πομεθᾰ", "~ιπομεθᾰ"), ("~χομεθᾰ", "~ιχομεθᾰ"), ("~ᾰομεθᾰ", "ἐ~ωμεθᾰ"), ("~αι~", "~ῃ~"), ("~οι~", "~εῳ~"), ("~οι~", "~ῳ~"), ("δια~", "διε~"), ("δῐᾰ~", "δῐε~"), ("δῐᾰ~", "δῐη~"), ("ἀνᾰ~", "ἀνε~"), ("ἀνᾰ~", "ἀνη~"), ("ἀπα~", "ἀπη~"), ("ἀπε~", "ἀπη~"), ("ἀπο~", "ἀπε~"), ("ἀπᾰ~", "ἀπη~"), ("ἀφῐ~", "ἀφῑ~"), ("ἐξε~", "ἐξη~"), ("ἐξο~", "ἐξω~"), ("ἐξᾰ~", "ἐξη~"), ("ἐξῐ~", "ἐξῑ~"), ("ἐπε~", "ἐπη~"), ("ἐπι~", "ἐπε~"), ("ἐπο~", "ἐπω~"), ("ἐπᾰ~", "ἐπη~"), ("ἐπῐ~", "ἐπε~"), ("ἐφο~", "ἐφω~"), ("ἑπῐ~", "ἑπε~"), ("ὑπο~", "ὑπε~"), ("ὑπᾰ~", "ὑπη~"), ("~α~", "~η~"), ("~γ~", "~νε~"), ("~κ~", "~εκ~"), ("~κ~", "~ξε~"), ("~λ~", "~ελ~"), ("~ρ~", "~ιρ~"), ("~τ~", "~ετ~"), ("~φ~", "~εφ~"), ("~ᾰ~", "~η~"), ("~ᾰ~", "ἐ~α~"), ("~ᾱ~", "ἐ~α~"), ("~ῐ~", "~ῑ~"), ("~ῐ~", "ἐ~ι~"), ("λᾰ~", "ἐλα~"), ("ἐκ~", "ἐκε~"), ("ἐν~", "ἐνε~"), ("ε~", "η~"), ("ἀ~", "ἡ~"), ("ἐ~", "εἰ~"), ("ἐ~", "ἠ~"), ("~", "~"), ("~", "ε~"), ("~", "υ~"), ("~", "ἐ‹~"), ("~", "ἑ~")], rules {
        "" => [69 1018, 66 120, 65 32, 22 19, 20 18, 54 14, 24 13, 18 8, 30 8, 57 8, 35 7, 67 7, 31 6, 38 6, 41 6, 44 6, 11 5, 33 5, 40 5, 47 5, 51 5, 25 4, 27 4, 28 4, 46 4, 49 4, 53 4, 2 3, 6 3, 15 3, 17 3, 19 3, 23 3, 26 3, 29 3, 34 3, 37 3, 39 3, 42 3, 45 3, 48 3, 58 3, 61 3, 63 3, 70 3, 0 2, 1 2, 3 2, 4 2, 5 2, 7 2, 8 2, 9 2, 10 2, 12 2, 13 2, 14 2, 16 2, 21 2, 32 2, 36 2, 43 2, 50 2, 52 2, 55 2, 56 2, 59 2, 60 2, 62 2, 64 2, 68 2],
        "α" => [47 2, 24 1, 48 1, 69 1],
        "εμεθᾰ" => [66 9, 9 2, 23 1, 41 1, 49 1, 69 1],
        "ᾰγομεθᾰ" => [54 5, 27 1, 31 1, 35 1, 40 1],
        "γᾰζομεθᾰ" => [51 3, 33 1, 65 1, 69 1],
        "υᾰζομεθᾰ" => [3 2, 69 2, 23 1],
        "κῐζομεθᾰ" => [69 7, 22 5, 20 1, 34 1],
        "λκομεθᾰ" => [15 3, 69 1],
        "ινομεθᾰ" => [69 27, 66 6, 67 4, 6 3, 24 1, 65 1],
        "ᾰνομεθᾰ" => [69 11, 2 3, 1 2, 50 2, 24 1, 29 1, 30 1, 41 1, 44 1, 52 1, 57 1, 61 1, 63 1],
        "πομεθᾰ" => [69 13, 66 5, 17 3, 24 1, 49 1, 65 1],
        "ρομεθᾰ" => [69 22, 20 5, 53 3, 8 2, 51 2, 66 2, 24 1, 27 1, 38 1, 44 1, 64 1, 65 1],
        "σομεθᾰ" => [69 40, 4 2, 58 2, 31 1, 45 1, 70 1],
        "νευομεθᾰ" => [69 9, 0 2],
        "φομεθᾰ" => [69 11, 5 2, 65 1],
        "χομεθᾰ" => [69 17, 18 8, 11 5, 66 4, 37 2, 22 1, 26 1, 28 1, 29 1, 33 1, 35 1, 40 1, 45 1, 46 1, 65 1],
        "εχομεθᾰ" => [18 8, 69 3, 66 1],
        "ᾰομεθᾰ" => [69 4, 19 3, 66 1],
        "ῡομεθᾰ" => [69 12, 66 3, 10 2, 14 2, 30 2, 24 1, 35 1, 43 1],
        "κουμεθᾰ" => [69 14, 22 6, 54 2, 66 2, 25 1],
        "ικουμεθᾰ" => [22 6],
        "ομουμεθᾰ" => [69 12, 22 5],
        "ιρουμεθᾰ" => [20 8, 69 2, 38 1],
        "ορωμεθᾰ" => [16 2, 42 1],
        "ᾰμεθᾰ" => [69 9, 57 7, 66 4, 12 2, 32 1, 36 1, 65 1],
        "μνῠμεθᾰ" => [13 2, 69 1],
    } listed {
        16 => [
            "κᾰθορωμεθᾰ",
        ],
        19 => [
            "βοᾰομεθᾰ", "κνᾰομεθᾰ", "μωμᾰομεθᾰ",
        ],
        54 => [
            "ἀντᾰγωνῐζομεθᾰ",
        ],
        66 => [
            "σκεδᾰννῠμεθᾰ", "ἀφῑεμεθᾰ", "ἐδρωμεθᾰ", "ἐνῑεμεθᾰ", "ἐξῑεμεθᾰ", "ἐφῑεμεθᾰ",
            "ἱλᾰσκομεθᾰ", "ὠρῡομεθᾰ",
        ],
        69 => [
            "εὐχομεθᾰ", "λεχομεθᾰ", "λᾰνθᾰνομεθᾰ", "ἀγωνῐζομεθᾰ", "ἀρουμεθᾰ", "ἐκτιθεμεθᾰ",
            "ἐκχεομεθᾰ", "ἐμπῐμπρωμεθᾰ",
        ],
    }, true, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_ACT_3_PL], [("~ιτε", "~ου"), ("~ᾰν", "~ο"), ("~ν", "~"), ("~ν", "~υ")], rules {
        "" => [3 860, 2 459, 1 78, 0 1],
        "ον" => [3 860],
        "υν" => [2 369],
        "ων" => [2 90],
        "ᾰν" => [1 78],
    } listed {}, true, None),
    // IMPERFECT_MID_2_DU, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_MID_2_DU, [IMPERFECT_ACT_2_PL], [("~τε", "~σθον")], rules {
        "" => [0 1398],
    } listed {}, true, None),
    // IMPERFECT_MID_2_PL, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_2_PL, [IMPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1579],
    } listed {}, true, None),
    // IMPERFECT_MID_3_SG, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_SG, [IMPERFECT_MID_2_DU], [("~σθον", "~το"), ("~τον", "~ει")], rules {
        "" => [0 1577, 1 2],
        "τον" => [1 2],
    } listed {}, true, None),
    // IMPERFECT_MID_3_DU, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_DU, [IMPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1578],
    } listed {}, true, None),
    // IMPERFECT_MID_3_PL, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_MID_3_PL, [IMPERFECT_MID_1_PL], [("~μεθα", "~ντο"), ("~μεθᾰ", "~ντο"), ("~μεν", "~σᾰν")], rules {
        "" => [1 1571, 0 5, 2 2],
        "α" => [0 5],
        "ν" => [2 2],
        "ᾰ" => [1 1571],
    } listed {}, true, None),
    // IMPERFECT_PASS_1_SG, from IMPERFECT_MID_1_SG.
    relation!(
        IMPERFECT_PASS_1_SG,
        [IMPERFECT_MID_1_SG],
        [],
        none,
        true,
        None
    ),
    // IMPERFECT_PASS_1_DU, from IMPERFECT_PASS_1_PL. Few or no words have it: changed as IMPERFECT_PASS_2_PL is into IMPERFECT_PASS_2_DU.
    relation!(IMPERFECT_PASS_1_DU, [IMPERFECT_PASS_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1513],
    } listed {}, true, Some((IMPERFECT_PASS_2_PL, IMPERFECT_PASS_2_DU))),
    // IMPERFECT_PASS_1_PL, from IMPERFECT_MID_1_PL.
    relation!(
        IMPERFECT_PASS_1_PL,
        [IMPERFECT_MID_1_PL],
        [],
        none,
        true,
        None
    ),
    // IMPERFECT_PASS_2_SG, from IMPERFECT_MID_2_SG.
    relation!(
        IMPERFECT_PASS_2_SG,
        [IMPERFECT_MID_2_SG],
        [],
        none,
        true,
        None
    ),
    // IMPERFECT_PASS_2_DU, from IMPERFECT_MID_2_DU.
    relation!(
        IMPERFECT_PASS_2_DU,
        [IMPERFECT_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // IMPERFECT_PASS_2_PL, from IMPERFECT_MID_2_PL.
    relation!(
        IMPERFECT_PASS_2_PL,
        [IMPERFECT_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // IMPERFECT_PASS_3_SG, from IMPERFECT_MID_3_SG.
    relation!(
        IMPERFECT_PASS_3_SG,
        [IMPERFECT_MID_3_SG],
        [],
        none,
        true,
        None
    ),
    // IMPERFECT_PASS_3_DU, from IMPERFECT_MID_3_DU.
    relation!(
        IMPERFECT_PASS_3_DU,
        [IMPERFECT_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // IMPERFECT_PASS_3_PL, from IMPERFECT_MID_3_PL.
    relation!(
        IMPERFECT_PASS_3_PL,
        [IMPERFECT_MID_3_PL],
        [],
        none,
        true,
        None
    ),
    // FUTURE_IND_ACT_1_SG, from INFINITIVE_FUT_ACT.
    relation!(FUTURE_IND_ACT_1_SG, [INFINITIVE_FUT_ACT], [("~ειν", "~ω"), ("~ιν", "~ω"), ("~ᾱν", "~ω")], rules {
        "" => [0 1302, 1 4, 2 2],
        "ᾱσειν" => [0 8, 1 4],
        "ᾱν" => [2 2],
    } listed {
        1 => [
            "κᾰτᾰστᾱσειν", "ἐκστᾱσειν", "ἐνστᾱσειν", "ἐπῐστᾱσειν",
        ],
    }, true, None),
    // FUTURE_IND_ACT_1_DU, from FUTURE_IND_ACT_1_PL. Few or no words have it: changed as FUTURE_IND_ACT_2_PL is into FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_1_DU, [FUTURE_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1311],
    } listed {}, true, Some((FUTURE_IND_ACT_2_PL, FUTURE_IND_ACT_2_DU))),
    // FUTURE_IND_ACT_1_PL, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_ACT_1_PL, [FUTURE_OPT_ACT_1_SG], [("~ιην", "~υμεν"), ("~ιμῐ", "~μεν"), ("~ιμῐ", "~μες"), ("~ῳην", "~ωμεν")], rules {
        "" => [1 1063, 0 241, 2 4, 3 2],
        "ν" => [0 241, 3 2],
        "ιην" => [0 241],
        "ῳην" => [3 2],
        "ῐ" => [1 1063, 2 4],
        "εοιμῐ" => [1 5, 2 4],
    } listed {
        2 => [
            "κᾰτᾰστᾱσεοιμῐ", "ἐκστᾱσεοιμῐ", "ἐνστᾱσεοιμῐ", "ἐπῐστᾱσεοιμῐ",
        ],
    }, true, None),
    // FUTURE_IND_ACT_2_SG, from INFINITIVE_FUT_ACT.
    relation!(FUTURE_IND_ACT_2_SG, [INFINITIVE_FUT_ACT], [("~ᾱν", "~ᾳς"), ("~ν", "~ς")], rules {
        "" => [1 1306, 0 2],
        "ᾱν" => [0 2],
    } listed {
        0 => [
            "σκῐᾱν",
        ],
    }, true, None),
    // FUTURE_IND_ACT_2_DU, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_ACT_2_DU, [FUTURE_OPT_ACT_1_SG], [("~οιην", "~ειτον"), ("~οιμῐ", "~ετον"), ("~οιμῐ", "~ιτον"), ("~ῳην", "~ᾱτον")], rules {
        "" => [1 1063, 0 241, 2 4, 3 2],
        "ν" => [0 241, 3 2],
        "ιην" => [0 241],
        "ῳην" => [3 2],
        "ῐ" => [1 1063, 2 4],
        "εοιμῐ" => [1 5, 2 4],
    } listed {}, true, None),
    // FUTURE_IND_ACT_2_PL, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_2_PL, [FUTURE_IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1311],
    } listed {}, true, None),
    // FUTURE_IND_ACT_3_SG, from INFINITIVE_FUT_ACT.
    relation!(FUTURE_IND_ACT_3_SG, [INFINITIVE_FUT_ACT], [("~ᾱν", "~ᾳ"), ("~ν", "~")], rules {
        "" => [1 1307, 0 2],
        "ᾱν" => [0 2],
    } listed {
        0 => [
            "σκῐᾱν",
        ],
    }, true, None),
    // FUTURE_IND_ACT_3_DU, from FUTURE_IND_ACT_2_DU.
    relation!(
        FUTURE_IND_ACT_3_DU,
        [FUTURE_IND_ACT_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_IND_ACT_3_PL, from INFINITIVE_FUT_ACT.
    relation!(FUTURE_IND_ACT_3_PL, [INFINITIVE_FUT_ACT], [("~ειν", "~ουσῐ"), ("~ιν", "~οντῐ"), ("~ᾱν", "~ωσῐ")], rules {
        "" => [0 1301, 1 4, 2 2],
        "ᾱσειν" => [0 8, 1 4],
        "ᾱν" => [2 2],
    } listed {
        1 => [
            "κᾰτᾰστᾱσειν", "ἐκστᾱσειν", "ἐνστᾱσειν", "ἐπῐστᾱσειν",
        ],
    }, true, None),
    // FUTURE_IND_MID_1_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_MID_1_SG, [FUTURE_OPT_ACT_1_SG], [("~ῑψοιμῐ", "~ῐφησομαι"), ("~ιην", "~υμαι"), ("~ιμῐ", "~μαι"), ("~ῳην", "~ωμαι")], rules {
        "" => [2 980, 1 232, 0 2, 3 1],
        "ν" => [1 232, 3 1],
        "ιην" => [1 232],
        "ῐ" => [2 980, 0 2],
        "ῑψοιμῐ" => [2 3, 0 2],
    } listed {}, true, None),
    // FUTURE_IND_MID_1_DU, from FUTURE_IND_MID_1_PL. Few or no words have it: changed as FUTURE_IND_MID_2_PL is into FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_1_DU, [FUTURE_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1464],
    } listed {}, true, Some((FUTURE_IND_MID_2_PL, FUTURE_IND_MID_2_DU))),
    // FUTURE_IND_MID_1_PL, from FUTURE_IND_MID_1_SG.
    relation!(FUTURE_IND_MID_1_PL, [FUTURE_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1464],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_MID_2_SG, [FUTURE_OPT_ACT_1_SG], [("~ῑψοιμῐ", "~ῐφησῃ"), ("~εοιμῐ", "~ῃ"), ("~οιην", "~ει"), ("~οιμῐ", "~ῃ"), ("~ῳην", "~ᾳ")], rules {
        "" => [3 975, 2 232, 1 4, 0 2, 4 1],
        "ν" => [2 232, 4 1],
        "ιην" => [2 232],
        "ῐ" => [3 975, 1 4, 0 2],
        "εοιμῐ" => [1 4, 3 4],
        "σοιμῐ" => [3 748],
        "ῑψοιμῐ" => [3 3, 0 2],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_DU, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_MID_2_DU, [FUTURE_IND_ACT_2_DU], [("~ῑψετον", "~ῐφησεσθον"), ("~τον", "~σθον")], rules {
        "" => [1 1213, 0 2],
        "ῑψετον" => [1 3, 0 2],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_PL, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_2_PL, [FUTURE_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1464],
    } listed {}, true, None),
    // FUTURE_IND_MID_3_SG, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_3_SG, [FUTURE_IND_MID_2_DU], [("~εσθον", "~ται"), ("~σθον", "~ται")], rules {
        "" => [1 1461, 0 3],
    } listed {
        0 => [
            "ἐσεσθον",
        ],
    }, true, None),
    // FUTURE_IND_MID_3_DU, from FUTURE_IND_MID_2_DU.
    relation!(
        FUTURE_IND_MID_3_DU,
        [FUTURE_IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_IND_MID_3_PL, from FUTURE_IND_MID_1_SG.
    relation!(FUTURE_IND_MID_3_PL, [FUTURE_IND_MID_1_SG], [("~μαι", "~νται")], rules {
        "" => [0 1464],
    } listed {}, true, None),
    // FUTURE_IND_PASS_1_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(FUTURE_IND_PASS_1_SG, [AORIST_SUBJ_PASS_3_SG], [("~ενεχθῃ", "~οισθησομαι"), ("~εφθῃ", "~απησομαι"), ("~ληθῃ", "~εκλησομαι"), ("~ῐσθῃ", "~ισθησομαι"), ("~ῡνθῃ", "~ῠνθησομαι"), ("~α~ῃ", "~ᾰ~ησομαι"), ("~ι~ῃ", "~ῐ~ησομαι"), ("~σθῃ", "~θησομαι"), ("~φθῃ", "~πησομαι"), ("~ᾰθῃ", "~ησομαι"), ("~θῃ", "~ησομαι"), ("~θῃ", "~σθησομαι"), ("~θῃ", "~σομαι"), ("ἐ~ῃ", "~ησομαι"), ("~ῃ", "~ησησομαι"), ("~ῃ", "~ησομαι")], rules {
        "" => [15 869, 10 8, 13 7, 7 5, 9 5, 4 4, 14 4, 0 3, 1 3, 2 3, 3 2, 5 2, 6 2, 8 2, 11 2, 12 2],
        "ηθῃ" => [15 268, 13 6, 2 3, 12 2, 11 1],
        "κληθῃ" => [15 5, 2 3],
        "νθῃ" => [15 14, 4 4, 10 1],
        "ῡνθῃ" => [4 4, 15 1],
        "σθῃ" => [15 250, 7 5, 3 2, 5 2, 14 1],
        "ησθῃ" => [15 9, 7 4],
        "φθῃ" => [15 47, 10 6, 1 3, 8 2],
        "εφθῃ" => [15 4, 1 3, 8 2],
        "εχθῃ" => [15 4, 0 3],
        "ᾰθῃ" => [15 8, 9 5],
    } listed {
        8 => [
            "ἐπῐσκεφθῃ",
        ],
        15 => [
            "ἐκτεθῃ", "ἐκχυθῃ", "ἐξεργᾰσθῃ", "ἐρᾰσθῃ",
        ],
    }, false, None),
    // FUTURE_IND_PASS_1_DU, from FUTURE_IND_PASS_1_SG. Few or no words have it: changed as FUTURE_IND_PASS_2_SG is into FUTURE_IND_PASS_2_DU.
    relation!(FUTURE_IND_PASS_1_DU, [FUTURE_IND_PASS_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 1016],
    } listed {}, true, Some((FUTURE_IND_PASS_2_SG, FUTURE_IND_PASS_2_DU))),
    // FUTURE_IND_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~ῃ")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθον")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθε")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_IND_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εται")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_IND_PASS_3_DU, from FUTURE_IND_PASS_2_DU.
    relation!(
        FUTURE_IND_PASS_3_DU,
        [FUTURE_IND_PASS_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_IND_PASS_3_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_3_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~νται")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_1_SG, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_1_SG, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιην"), ("~ω", "~οιμῐ"), ("~ω", "~ῳην")], rules {
        "" => [1 1067, 0 241, 2 2],
        "ιω" => [0 9],
        "λω" => [0 25],
        "μω" => [0 9],
        "νω" => [0 60],
        "ξω" => [1 156],
        "ρω" => [0 25],
        "σω" => [1 818, 0 2],
        "ψω" => [1 82, 0 1],
        "ϊω" => [0 3],
        "ῐω" => [0 104, 2 1],
    } listed {
        0 => [
            "δῐᾰχεω", "ἐπισκευω",
        ],
        2 => [
            "σκεδω", "σκῐω",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_1_DU, from FUTURE_OPT_ACT_1_PL. Few or no words have it: changed as FUTURE_OPT_ACT_2_PL is into FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_1_DU, [FUTURE_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1310],
    } listed {}, true, Some((FUTURE_OPT_ACT_2_PL, FUTURE_OPT_ACT_2_DU))),
    // FUTURE_OPT_ACT_1_PL, from FUTURE_IND_ACT_3_PL.
    relation!(FUTURE_OPT_ACT_1_PL, [FUTURE_IND_ACT_3_PL], [("~ντῐ", "~ιμες"), ("~υσῐ", "~ιμεν"), ("~ωσι", "~ιμεν"), ("~ωσῐ", "~ῳμεν")], rules {
        "" => [1 1303, 0 4, 3 2, 2 1],
        "σῐ" => [1 1303, 3 2],
        "ωσῐ" => [3 2],
        "τῐ" => [0 4],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_2_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [0 1067, 1 243],
        "ν" => [1 243],
        "ῐ" => [0 1067],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_2_DU, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_DU, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιτον"), ("~ω", "~ῳτον")], rules {
        "" => [0 1308, 1 2],
    } listed {
        1 => [
            "σκεδω", "σκῐω",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_2_PL, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_PL, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιτε"), ("~ω", "~ῳτε")], rules {
        "" => [0 1308, 1 2],
    } listed {
        1 => [
            "σκεδω", "σκῐω",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_3_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_3_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 1067, 1 243],
        "ν" => [1 243],
        "ῐ" => [0 1067],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_DU, from FUTURE_IND_ACT_3_PL.
    relation!(FUTURE_OPT_ACT_3_DU, [FUTURE_IND_ACT_3_PL], [("~ντῐ", "~ιτᾱν"), ("~υσῐ", "~ιτην"), ("~ωσι", "~ιτην"), ("~ωσῐ", "~ῳτην")], rules {
        "" => [1 1303, 0 4, 3 2, 2 1],
        "σῐ" => [1 1303, 3 2],
        "ωσῐ" => [3 2],
        "τῐ" => [0 4],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_PL, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_3_PL, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιεν"), ("~ω", "~ῳεν")], rules {
        "" => [0 1308, 1 2],
    } listed {
        1 => [
            "σκεδω", "σκῐω",
        ],
    }, true, None),
    // FUTURE_OPT_MID_1_SG, from FUTURE_IND_ACT_3_PL.
    relation!(FUTURE_OPT_MID_1_SG, [FUTURE_IND_ACT_3_PL], [("~ῑψουσῐ", "~ῐφησοιμην"), ("~ντῐ", "~ιμᾱν"), ("~υσῐ", "~ιμην"), ("~ωσι", "~ιμην"), ("~ωσῐ", "~ῳμην")], rules {
        "" => [2 1208, 1 4, 0 2, 3 1, 4 1],
        "υσῐ" => [2 1208, 0 2],
        "ῑψουσῐ" => [2 3, 0 2],
        "τῐ" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_1_DU, from FUTURE_OPT_MID_1_SG. Few or no words have it: changed as FUTURE_OPT_MID_2_SG is into FUTURE_OPT_MID_2_DU.
    relation!(FUTURE_OPT_MID_1_DU, [FUTURE_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1464],
    } listed {}, true, Some((FUTURE_OPT_MID_2_SG, FUTURE_OPT_MID_2_DU))),
    // FUTURE_OPT_MID_1_PL, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_1_PL, [FUTURE_OPT_MID_1_SG], [("~ην", "~εθᾰ"), ("~ᾱν", "~εθᾰ")], rules {
        "" => [0 1460, 1 4],
        "ην" => [0 1460],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_SG, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_2_SG, [FUTURE_OPT_MID_1_SG], [("~μην", "~ο"), ("~μᾱν", "~ο")], rules {
        "" => [0 1460, 1 4],
        "ην" => [0 1460],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_DU, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_2_DU, [FUTURE_OPT_MID_1_SG], [("~μην", "~σθον"), ("~μᾱν", "~σθον")], rules {
        "" => [0 1460, 1 4],
        "ην" => [0 1460],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_PL, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_2_PL, [FUTURE_OPT_MID_1_SG], [("~μην", "~σθε"), ("~μᾱν", "~σθε")], rules {
        "" => [0 1460, 1 4],
        "ην" => [0 1460],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_SG, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_3_SG, [FUTURE_OPT_MID_1_SG], [("~μην", "~το"), ("~μᾱν", "~το")], rules {
        "" => [0 1460, 1 4],
        "ην" => [0 1460],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_DU, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_3_DU, [FUTURE_OPT_MID_1_SG], [("~μ~", "~σθ~")], rules {
        "" => [0 1464],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_PL, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_3_PL, [FUTURE_OPT_MID_1_SG], [("~μην", "~ντο"), ("~μᾱν", "~ντο")], rules {
        "" => [0 1460, 1 4],
        "ην" => [0 1460],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμην")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_DU, from FUTURE_OPT_PASS_1_SG. Few or no words have it: changed as FUTURE_OPT_PASS_2_SG is into FUTURE_OPT_PASS_2_DU.
    relation!(FUTURE_OPT_PASS_1_DU, [FUTURE_OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1016],
    } listed {}, true, Some((FUTURE_OPT_PASS_2_SG, FUTURE_OPT_PASS_2_DU))),
    // FUTURE_OPT_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμεθᾰ")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιο")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθον")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθε")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιτο")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθην")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιντο")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // AORIST_IND_ACT_1_SG, from AORIST_IND_ACT_3_SG.
    relation!(AORIST_IND_ACT_1_SG, [AORIST_IND_ACT_3_SG], [("~ε", "~ον"), ("~ε", "~ᾰ"), ("~", "~ν")], rules {
        "" => [1 1341, 0 136, 2 17],
        "ε" => [1 1341, 0 136],
        "βε" => [0 13, 1 1],
        "γε" => [0 17, 1 1],
        "δε" => [0 11],
        "θε" => [0 22],
        "λε" => [1 16, 0 11],
        "με" => [0 4, 1 4],
        "ξε" => [1 138, 0 2],
        "πε" => [0 16],
        "σε" => [1 971, 0 2],
        "τε" => [0 3, 1 1],
        "χε" => [0 17, 1 2],
        "ψε" => [1 77],
        "η" => [2 9],
        "ω" => [2 6],
    } listed {
        0 => [
            "εἱλε", "εὑρε", "προεβαλε", "ἐβᾰλε", "ἐδᾰκε", "ἐθᾰνε", "ἐκλῠε", "ἐξηνεγκε", "ἐπῐε",
            "ἐτεκε", "ἐτᾰφε",
        ],
        1 => [
            "ἐπελᾰβε",
        ],
    }, true, None),
    // AORIST_IND_ACT_1_DU, from AORIST_IND_ACT_1_PL. Few or no words have it: changed as AORIST_IND_ACT_2_PL is into AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_1_DU, [AORIST_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1497],
    } listed {}, true, Some((AORIST_IND_ACT_2_PL, AORIST_IND_ACT_2_DU))),
    // AORIST_IND_ACT_1_PL, from AORIST_IND_ACT_2_SG.
    relation!(AORIST_IND_ACT_1_PL, [AORIST_IND_ACT_2_SG], [("~ηκᾰς", "~εμεν"), ("~ωκᾰς", "~ομεν"), ("~ες", "~ομεν"), ("~ς", "~μεν")], rules {
        "" => [3 1353, 2 136, 0 2, 1 2],
        "ες" => [2 136],
        "ᾰς" => [3 1336, 0 2, 1 2],
        "κᾰς" => [3 24, 0 2, 1 2],
    } listed {
        0 => [
            "ἐθηκᾰς", "ἐπενεθηκᾰς",
        ],
        1 => [
            "ἀντᾰπεδωκᾰς", "ἐδωκᾰς",
        ],
    }, true, None),
    // AORIST_IND_ACT_2_SG, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_2_SG, [AORIST_IND_ACT_1_SG], [("~ον", "~ες"), ("~ν", "~ς"), ("~", "~ς")], rules {
        "" => [2 1341, 0 136, 1 17],
        "ν" => [0 136, 1 17],
        "ην" => [1 9],
        "ον" => [0 136],
        "ων" => [1 6],
        "ᾰ" => [2 1341],
    } listed {}, true, None),
    // AORIST_IND_ACT_2_DU, from AORIST_IND_ACT_2_SG.
    relation!(AORIST_IND_ACT_2_DU, [AORIST_IND_ACT_2_SG], [("~ηκᾰς", "~ετον"), ("~ωκᾰς", "~οτον"), ("~ς", "~τον")], rules {
        "" => [2 1489, 0 2, 1 2],
        "κᾰς" => [2 24, 0 2, 1 2],
    } listed {
        0 => [
            "ἐθηκᾰς", "ἐπενεθηκᾰς",
        ],
        1 => [
            "ἀντᾰπεδωκᾰς", "ἐδωκᾰς",
        ],
    }, true, None),
    // AORIST_IND_ACT_2_PL, from AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_2_PL, [AORIST_IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1497],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_SG, from IMPERFECT_ACT_3_SG.
    relation!(AORIST_IND_ACT_3_SG, [IMPERFECT_ACT_3_SG], [("~ιγνωσκε", "~νω"), ("~αμβᾰνε", "~ᾰβε"), ("~υγχᾰνε", "~ῠχε"), ("~γχᾰνε", "~χε"), ("~εφερε", "~ηνεγκε"), ("~θῑστη", "~τεστησε"), ("~μβᾰνε", "~βε"), ("~νθᾰνε", "~θε"), ("~τρεχε", "~θρεξε"), ("~τῐθει", "~θηκε"), ("~αινε", "~η"), ("~αινε", "~ηνε"), ("~αινε", "~ᾰνε"), ("~αινε", "~ᾱνε"), ("~αυνε", "~ᾰσε"), ("~ειπε", "~ῐπε"), ("~ευγε", "~ῠγε"), ("~λεγε", "~ιπε"), ("~ᾰλλε", "~ηλε"), ("~ῃρει", "~ειλε"), ("~ῐδου", "~ωκε"), ("~ῑστη", "~εστη"), ("~ῑστη", "~εστησε"), ("ε~ινε", "ἐ~νε"), ("~αζε", "~ᾰσε"), ("~γνῡ", "~ξε"), ("~θει", "~σε"), ("~ιζε", "~ῐσε"), ("~ινε", "~νε"), ("~ιχε", "~σχε"), ("~λλε", "~ιλε"), ("~ννῡ", "~σε"), ("~πτε", "~ψε"), ("~σκε", "~ξε"), ("~σσε", "~ξε"), ("~ττε", "~ξε"), ("~ᾰνε", "~ε"), ("~ᾰνε", "~ησε"), ("~ῃρε", "~ηρε"), ("~ῑει", "~ηκε"), ("~ῠνε", "~ῡνε"), ("~ῳζε", "~ωσε"), ("~βε", "~ψε"), ("~γε", "~ξε"), ("~δε", "~σε"), ("~εε", "~ησε"), ("~ει", "~ησε"), ("~ει", "ἐ~ησε"), ("~ζε", "~γξε"), ("~ζε", "~ξε"), ("~ζε", "~σε"), ("~θε", "~σε"), ("~ιε", "~υσε"), ("~κε", "~ε"), ("~κε", "~ξε"), ("~λε", "~ε"), ("~με", "~ιμε"), ("~νε", "~ε"), ("~νε", "~ινε"), ("~νε", "~σε"), ("~νῡ", "~οσε"), ("~νῡ", "~σε"), ("~ου", "~ωσε"), ("~πε", "~ψε"), ("~σε", "~ε"), ("~φε", "~ψε"), ("~χε", "~ξε"), ("~ᾰε", "~ησε"), ("~ῠε", "~ῡσε"), ("~ῡε", "~ῠσε"), ("~ε", "~αγε"), ("~ε", "~ησε"), ("~ε", "~σε"), ("~ε", "~υσε"), ("~ε", "~ᾰγε"), ("~ε", "~ῠσε"), ("~ι", "~ε"), ("~ι", "~σε"), ("~ι", "~υσε"), ("~υ", "~σε"), ("~ᾱ", "~ασε"), ("~ᾱ", "~ησε"), ("~ᾱ", "~ᾰσε"), ("~", "~"), ("~", "~σε")], rules {
        "" => [46 262, 50 197, 72 124, 62 75, 81 60, 83 43, 32 34, 34 33, 43 23, 77 21, 84 18, 49 17, 71 16, 63 15, 66 14, 54 13, 25 11, 65 11, 6 10, 13 10, 4 9, 11 9, 31 9, 19 8, 39 8, 51 8, 29 7, 30 7, 9 6, 44 6, 45 6, 68 6, 74 6, 10 5, 38 5, 40 5, 42 5, 64 5, 78 5, 5 4, 8 4, 18 4, 24 4, 41 4, 57 4, 82 4, 1 3, 15 3, 21 3, 22 3, 26 3, 27 3, 35 3, 48 3, 55 3, 61 3, 69 3, 73 3, 76 3, 0 2, 2 2, 3 2, 7 2, 12 2, 14 2, 16 2, 17 2, 20 2, 23 2, 28 2, 33 2, 36 2, 37 2, 47 2, 52 2, 53 2, 56 2, 58 2, 59 2, 60 2, 67 2, 70 2, 75 2, 79 2, 80 2],
        "ε" => [50 197, 72 124, 83 43, 32 34, 34 33, 43 23, 49 17, 71 16, 63 15, 66 14, 54 13, 65 11, 6 10, 13 10, 4 9, 11 9, 51 8, 29 7, 30 7, 44 6, 45 6, 68 6, 74 6, 10 5, 38 5, 40 5, 42 5, 64 5, 8 4, 18 4, 24 4, 41 4, 57 4, 1 3, 15 3, 27 3, 35 3, 48 3, 55 3, 69 3, 73 3, 0 2, 2 2, 3 2, 7 2, 12 2, 14 2, 16 2, 17 2, 23 2, 28 2, 33 2, 36 2, 37 2, 52 2, 53 2, 56 2, 58 2, 59 2, 67 2, 70 2, 75 2, 84 1],
        "βε" => [42 5],
        "γε" => [43 23, 74 6, 16 2, 17 2, 70 2],
        "ηγε" => [74 5, 43 3, 70 2],
        "υγε" => [16 2],
        "δε" => [44 6, 71 2, 84 1],
        "εε" => [45 6, 72 2, 71 1, 73 1, 83 1],
        "ζε" => [50 197, 49 17, 24 4, 41 4, 27 3, 48 3, 71 2],
        "αζε" => [24 4, 50 2],
        "ιζε" => [50 10, 27 3],
        "λᾰζε" => [50 3, 48 2],
        "ῐζε" => [50 109, 49 4],
        "ῳζε" => [41 4],
        "θε" => [51 8],
        "ιε" => [72 5, 52 2],
        "κε" => [54 13, 0 2, 33 2, 53 2, 73 2, 75 2, 71 1],
        "λκε" => [73 2, 75 2],
        "λε" => [30 7, 71 6, 18 4, 55 3],
        "ελλε" => [30 7, 71 1],
        "ᾰλλε" => [18 4, 55 1],
        "με" => [56 2],
        "νε" => [83 29, 6 10, 13 10, 11 9, 10 5, 40 5, 57 4, 1 3, 2 2, 3 2, 7 2, 12 2, 14 2, 23 2, 28 2, 36 2, 37 2, 58 2, 59 2],
        "ενε" => [58 2],
        "ινε" => [13 10, 11 9, 10 5, 83 5, 12 2, 23 2, 28 2],
        "βαινε" => [10 5, 83 1],
        "ραινε" => [13 6, 28 1],
        "εινε" => [83 4],
        "μνε" => [57 3],
        "υνε" => [14 2],
        "ᾰνε" => [6 10, 1 3, 2 2, 3 2, 7 2, 36 2, 37 2, 59 1],
        "βᾰνε" => [6 10, 1 3],
        "ῠνε" => [40 5],
        "ῡνε" => [83 21, 59 1],
        "πε" => [63 15, 15 3],
        "ρε" => [83 10, 4 9, 38 5, 71 2, 72 1],
        "ερε" => [4 9],
        "ιρε" => [83 8, 71 1],
        "ῃρε" => [38 5],
        "σε" => [34 33, 64 5],
        "τε" => [32 34, 35 3],
        "πτε" => [32 34],
        "ττε" => [35 3],
        "υε" => [72 84],
        "φε" => [65 11],
        "χε" => [66 14, 29 7, 8 4, 83 2],
        "εχε" => [8 4],
        "ιχε" => [29 7, 66 1],
        "ᾰε" => [67 2],
        "ῑε" => [72 5],
        "ῠε" => [68 6, 72 3],
        "ῡε" => [72 21, 69 3],
        "η" => [84 7, 5 4, 21 3, 22 3],
        "τη" => [5 4, 21 3, 22 3],
        "ι" => [46 262, 77 21, 19 8, 39 8, 9 6, 78 5, 26 3, 76 3, 47 2],
        "γει" => [46 34],
        "θει" => [46 12, 9 6, 26 3, 47 1],
        "ωθει" => [26 3],
        "ῐθει" => [9 6],
        "λει" => [46 17, 77 11, 78 3, 76 1],
        "πλει" => [78 3],
        "ᾰλει" => [77 9, 46 1],
        "ρει" => [46 38, 19 8],
        "ῃρει" => [19 8],
        "ῑει" => [39 8],
        "υ" => [62 75, 20 2, 79 2],
        "δου" => [20 2, 62 2],
        "ᾱ" => [81 60, 84 10, 82 4, 80 2],
        "λᾱ" => [82 3, 81 2, 80 1],
        "νᾱ" => [81 10],
        "ρᾱ" => [84 4, 81 2],
        "τᾱ" => [81 10],
        "ῡ" => [25 11, 31 9, 61 3, 60 2],
        "γνῡ" => [25 11],
        "ννῡ" => [31 9],
    } listed {
        11 => [
            "ἐτεκταινε",
        ],
        20 => [
            "ἀντᾰπεδῐδου", "ἐδῐδου",
        ],
        71 => [
            "ἐδεε",
        ],
    }, false, None),
    // AORIST_IND_ACT_3_DU, from AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_3_DU, [AORIST_IND_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1497],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_PL, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_3_PL, [AORIST_IND_ACT_1_SG], [("~ηκᾰ", "~εσᾰν"), ("~ωκᾰ", "~οσᾰν"), ("~ν", "~σᾰν"), ("~", "~"), ("~", "~ν")], rules {
        "" => [4 1336, 3 136, 2 17, 0 2, 1 2],
        "ν" => [3 136, 2 17],
        "ην" => [2 9],
        "ον" => [3 136],
        "ων" => [2 6],
        "ᾰ" => [4 1336, 0 2, 1 2],
        "κᾰ" => [4 24, 0 2, 1 2],
        "ωκᾰ" => [1 2],
        "σᾰ" => [4 971],
    } listed {
        0 => [
            "ἐθηκᾰ", "ἐπενεθηκᾰ",
        ],
        1 => [
            "ἀντᾰπεδωκᾰ", "ἐδωκᾰ",
        ],
        2 => [
            "ἐφῡν",
        ],
    }, true, None),
    // AORIST_IND_MID_1_SG, from AORIST_IND_ACT_1_PL.
    relation!(AORIST_IND_MID_1_SG, [AORIST_IND_ACT_1_PL], [("~ημεν", "~ᾰμην"), ("~μεν", "~σᾰμην"), ("~εν", "~ην")], rules {
        "" => [2 1308, 1 5, 0 3],
        "ημεν" => [0 3, 1 3],
        "ᾰμεν" => [2 1203],
    } listed {
        0 => [
            "ἀμφεστημεν", "ἀπᾰνεστημεν",
        ],
        1 => [
            "κᾰτεβημεν", "πᾰρεβημεν", "ἐγνωμεν", "ἐφῡμεν",
        ],
    }, true, None),
    // AORIST_IND_MID_1_DU, from AORIST_IND_MID_1_SG. Few or no words have it: changed as AORIST_IND_MID_3_SG is into AORIST_IND_MID_3_DU.
    relation!(AORIST_IND_MID_1_DU, [AORIST_IND_MID_1_SG], [("~το", "~σθην")], rules {
        "" => [0 1457],
    } listed {}, true, Some((AORIST_IND_MID_3_SG, AORIST_IND_MID_3_DU))),
    // AORIST_IND_MID_1_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_1_PL, [AORIST_IND_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_IND_MID_2_SG, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_SG, [AORIST_IND_MID_1_SG], [("~εμην", "~ου"), ("~ᾰμην", "~ω"), ("~μην", "~υ")], rules {
        "" => [1 1323, 2 128, 0 4],
        "εμην" => [0 4],
        "ομην" => [2 128],
        "ᾰμην" => [1 1323],
    } listed {}, true, None),
    // AORIST_IND_MID_2_DU, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_DU, [AORIST_IND_MID_1_SG], [("~ομην", "~εσθον"), ("~μην", "~σθον")], rules {
        "" => [1 1334, 0 123],
        "ομην" => [0 123, 1 5],
        "δομην" => [0 8, 1 5],
        "ᾰμην" => [1 1324],
    } listed {
        1 => [
            "προυδομην", "πᾰρεδομην", "ἀντᾰπεδομην", "ἀπεδομην", "ἐδομην",
        ],
    }, true, None),
    // AORIST_IND_MID_2_PL, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_2_PL, [AORIST_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_IND_MID_3_SG, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_SG, [AORIST_IND_MID_2_DU], [("~σθον", "~το")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_IND_MID_3_DU, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_DU, [AORIST_IND_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_IND_MID_3_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_3_PL, [AORIST_IND_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_IND_PASS_1_SG, from IMPERFECT_ACT_3_SG.
    relation!(AORIST_IND_PASS_1_SG, [IMPERFECT_ACT_3_SG], [("~αμβᾰνε", "~ηφθην"), ("~ᾰμβᾰνε", "~ηφθην"), ("~εφερε", "~ηνεχθην"), ("~θῑστη", "~τεστᾰθην"), ("ε~αινε", "ἐ~ᾰνθην"), ("~αι~ε", "~ᾰ~ην"), ("~αινε", "~ᾰθην"), ("~αινε", "~ᾰνθην"), ("~αινε", "~ᾱνθην"), ("~αυνε", "~ᾰθην"), ("~εινε", "~ᾰθην"), ("~ειρε", "~ᾰρην"), ("~ηγνῡ", "~ᾰγην"), ("~ᾰλει", "~ληθην"), ("~ῐδου", "~οθην"), ("~ῐθει", "~εθην"), ("~ῑστη", "~εστᾰθην"), ("ε~ινε", "ἐ~νθην"), ("~γνῡ", "~χθην"), ("~ε~ε", "~ᾰ~ην"), ("~θει", "~σθην"), ("~ιζε", "~ῐσθην"), ("~ινε", "~νθην"), ("~ιρε", "~ρθην"), ("~ννῡ", "~σθην"), ("~πτε", "~φην"), ("~πτε", "~φθην"), ("~σσε", "~χθην"), ("~ττε", "~χθην"), ("~ᾰζε", "~ασθην"), ("~ᾰνε", "~ηθην"), ("~ῃρε", "~ηρθην"), ("~ῑνε", "~ῐθην"), ("~ῠνε", "~ῡνθην"), ("~ῡ~ε", "~ῠ~θην"), ("~ῡνε", "~ῠθην"), ("~ῳζε", "~ωθην"), ("ἐ~ει", "~ηθην"), ("~βε", "~φθην"), ("~γε", "~χθην"), ("~δε", "~σθην"), ("~εε", "~ηθην"), ("~ει", "~ηθην"), ("~ει", "~ησθην"), ("~ζε", "~σθην"), ("~ζε", "~χθην"), ("~θε", "~σθην"), ("~κε", "~θην"), ("~κε", "~χθην"), ("~λε", "~θην"), ("~νῡ", "~οσθην"), ("~ου", "~ωθην"), ("~πε", "~φθην"), ("~σε", "~θην"), ("~τε", "~ην"), ("~ῠε", "~ῡθην"), ("~ῡε", "~ῠθην"), ("~ε", "~ηθην"), ("~ε", "~ην"), ("~ε", "~θην"), ("~ε", "~σθην"), ("~ι", "~θην"), ("~ι", "~σθην"), ("~ι", "~υσθην"), ("~υ", "~θην"), ("~ᾱ", "~ασθην"), ("~ᾱ", "~ηθην"), ("~ᾱ", "~ησθην"), ("~ᾱ", "~ᾰσθην"), ("~", "~θην")], rules {
        "" => [42 212, 44 178, 59 80, 51 63, 66 37, 27 27, 39 26, 60 23, 26 21, 56 13, 52 12, 61 10, 1 9, 22 9, 13 8, 16 8, 45 8, 69 7, 2 6, 24 6, 57 6, 18 5, 23 5, 31 5, 34 5, 37 5, 41 5, 49 5, 62 5, 65 5, 3 4, 7 4, 33 4, 36 4, 67 4, 11 3, 12 3, 14 3, 19 3, 20 3, 25 3, 40 3, 43 3, 46 3, 47 3, 48 3, 50 3, 54 3, 58 3, 63 3, 68 3, 0 2, 4 2, 5 2, 6 2, 8 2, 9 2, 10 2, 15 2, 17 2, 21 2, 28 2, 29 2, 30 2, 32 2, 35 2, 38 2, 53 2, 55 2, 64 2],
        "ε" => [44 178, 59 80, 27 27, 39 26, 60 23, 26 21, 56 13, 52 12, 1 9, 22 9, 45 8, 2 6, 57 6, 23 5, 31 5, 34 5, 41 5, 49 5, 7 4, 33 4, 36 4, 11 3, 19 3, 25 3, 40 3, 46 3, 47 3, 48 3, 54 3, 58 3, 0 2, 4 2, 5 2, 6 2, 8 2, 9 2, 10 2, 17 2, 21 2, 28 2, 29 2, 30 2, 32 2, 35 2, 38 2, 53 2, 55 2, 69 1],
        "βε" => [38 2],
        "γε" => [39 26, 58 1],
        "δε" => [40 3],
        "εε" => [41 5],
        "ζε" => [44 178, 45 8, 36 4, 21 2, 29 2],
        "ιζε" => [44 8, 21 2],
        "ῐζε" => [44 105, 45 2],
        "στῐζε" => [45 2],
        "ῳζε" => [36 4],
        "θε" => [46 3],
        "ιε" => [60 5],
        "κε" => [47 3, 48 3, 57 1],
        "λε" => [49 5, 57 3],
        "νε" => [59 11, 1 9, 22 9, 7 4, 33 4, 34 4, 0 2, 4 2, 6 2, 8 2, 9 2, 10 2, 17 2, 30 2, 32 2, 35 2, 5 1],
        "ινε" => [22 9, 7 4, 4 2, 6 2, 8 2, 10 2, 17 2, 5 1],
        "υνε" => [9 2],
        "ᾰνε" => [1 9, 0 2, 30 2],
        "ῑνε" => [32 2],
        "ῠνε" => [33 4, 59 1],
        "ῡνε" => [59 9, 34 4, 35 2],
        "πε" => [52 12, 58 1],
        "ρε" => [2 6, 23 5, 31 5, 11 3, 5 1, 19 1, 34 1],
        "ερε" => [2 6, 19 1],
        "ιρε" => [23 5, 11 3, 5 1],
        "ῃρε" => [31 5],
        "σε" => [27 27, 53 2],
        "τε" => [26 21, 25 3, 54 3, 28 2],
        "ττε" => [28 2],
        "υε" => [59 49, 60 13],
        "αυε" => [60 5],
        "ευε" => [59 48, 60 3],
        "ουε" => [60 5, 59 1],
        "φε" => [59 5, 19 2, 58 1],
        "χε" => [59 9],
        "ῠε" => [55 2, 59 2, 60 2],
        "ῡε" => [56 13, 59 3, 60 1],
        "η" => [16 8, 3 4, 69 1],
        "ι" => [42 212, 61 10, 13 8, 37 5, 62 5, 20 3, 43 3, 63 3, 15 2],
        "ᾰγει" => [43 2, 42 1],
        "θει" => [42 6, 20 3, 15 2],
        "ρκει" => [62 2, 42 1],
        "λει" => [42 13, 13 8, 63 2, 61 1, 62 1],
        "ᾰλει" => [13 8, 42 1],
        "ῃρει" => [61 3],
        "υ" => [51 63, 14 3, 64 2],
        "δου" => [14 3, 51 2],
        "ᾱ" => [66 37, 65 5, 69 5, 67 4, 68 3],
        "λᾱ" => [65 3, 66 2, 68 2],
        "μᾱ" => [66 7],
        "ῡ" => [24 6, 18 5, 12 3, 50 3],
        "γνῡ" => [18 5, 12 3],
        "μνῡ" => [50 3],
        "ννῡ" => [24 6],
    } listed {
        14 => [
            "προυδῐδου", "ἀντᾰπεδῐδου", "ἐδῐδου",
        ],
        48 => [
            "ἐπεκε", "ἐπλεκε", "ἐτηκε",
        ],
    }, false, None),
    // AORIST_IND_PASS_1_DU, from AORIST_IND_PASS_1_SG. Few or no words have it: changed as AORIST_IND_PASS_2_SG is into AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_1_DU, [AORIST_IND_PASS_1_SG], [("~ς", "~τον")], rules {
        "" => [0 1148],
    } listed {}, true, Some((AORIST_IND_PASS_2_SG, AORIST_IND_PASS_2_DU))),
    // AORIST_IND_PASS_1_PL, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_1_PL, [AORIST_IND_PASS_1_SG], [("~ν", "~μεν")], rules {
        "" => [0 1148],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_SG, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_2_SG, [AORIST_IND_PASS_1_SG], [("~ν", "~ς")], rules {
        "" => [0 1148],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_DU, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_2_DU, [AORIST_IND_PASS_1_SG], [("~ν", "~τον")], rules {
        "" => [0 1148],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_PL, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_2_PL, [AORIST_IND_PASS_1_SG], [("~ν", "~τε")], rules {
        "" => [0 1148],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_SG, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_3_SG, [AORIST_IND_PASS_1_SG], [("~ν", "~")], rules {
        "" => [0 1148],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_DU, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_3_DU, [AORIST_IND_PASS_1_SG], [("~ν", "~την")], rules {
        "" => [0 1148],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_PL, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_3_PL, [AORIST_IND_PASS_1_SG], [("~ν", "~σᾰν")], rules {
        "" => [0 1148],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_1_SG, from AORIST_IMPERATIVE_ACT_3_PL.
    relation!(AORIST_SUBJ_ACT_1_SG, [AORIST_IMPERATIVE_ACT_3_PL], [("~εντων", "~ω"), ("~οντων", "~ω"), ("~ᾰντων", "~ω"), ("ᾰντ~ν", "~")], rules {
        "" => [2 1340, 1 146, 0 9, 3 2],
        "εντων" => [0 9],
        "οντων" => [1 146],
        "ᾰντων" => [2 1340, 3 2],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_1_DU, from AORIST_SUBJ_ACT_3_DU. Few or no words have it: changed as AORIST_SUBJ_ACT_3_PL is into AORIST_SUBJ_ACT_1_PL.
    relation!(AORIST_SUBJ_ACT_1_DU, [AORIST_SUBJ_ACT_3_DU], [("~σῐ", "~μεν")], rules {
        "" => [0 1500],
    } listed {}, true, Some((AORIST_SUBJ_ACT_3_PL, AORIST_SUBJ_ACT_1_PL))),
    // AORIST_SUBJ_ACT_1_PL, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_ACT_1_PL, [AORIST_SUBJ_ACT_1_SG], [("~", "~μεν")], rules {
        "" => [0 1500],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_SG, from AORIST_SUBJ_ACT_1_PL.
    relation!(AORIST_SUBJ_ACT_2_SG, [AORIST_SUBJ_ACT_1_PL], [("~ωμεν", "~ῃς"), ("~ωμεν", "~ῳς"), ("ωμεν~", "ῃς~")], rules {
        "" => [0 1485, 1 10, 2 2],
        "δωμεν" => [0 11, 1 4],
        "γνωμεν" => [1 4],
        "σωμεν" => [0 974],
    } listed {
        1 => [
            "δωμεν", "προδωμεν", "πᾰρᾰδωμεν", "ἀντᾰποδωμεν",
        ],
    }, true, None),
    // AORIST_SUBJ_ACT_2_DU, from AORIST_SUBJ_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_2_DU, [AORIST_SUBJ_ACT_2_SG], [("~ᾳς", "~ᾱτον"), ("~ῃς", "~ητον"), ("~ῃσ", "~ητον"), ("~ῳς", "~ωτον"), ("ῃς~", "ητον~")], rules {
        "" => [1 1485, 3 10, 4 2, 0 1, 2 1],
        "ῃς" => [1 1485, 4 2],
        "ῳς" => [3 10],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_PL, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_2_PL, [AORIST_SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1499],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_3_SG, from AORIST_SUBJ_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_3_SG, [AORIST_SUBJ_ACT_2_SG], [("~ς", "~"), ("~σ", "~σῐ")], rules {
        "" => [0 1499, 1 1],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_3_DU, from AORIST_SUBJ_ACT_2_DU.
    relation!(
        AORIST_SUBJ_ACT_3_DU,
        [AORIST_SUBJ_ACT_2_DU],
        [],
        none,
        true,
        None
    ),
    // AORIST_SUBJ_ACT_3_PL, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_ACT_3_PL, [AORIST_SUBJ_ACT_1_SG], [("~", "~σῐ")], rules {
        "" => [0 1500],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_1_SG, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_MID_1_SG, [AORIST_SUBJ_ACT_1_SG], [("~εσω", "~ωμαι"), ("~ω", "~ησωμαι"), ("~", "~μαι")], rules {
        "" => [2 1313, 1 3, 0 2],
        "βω" => [2 13, 1 3],
        "εσω" => [2 29, 0 2],
    } listed {
        0 => [
            "λεσω", "ὀλεσω",
        ],
    }, true, None),
    // AORIST_SUBJ_MID_1_DU, from AORIST_SUBJ_MID_1_SG. Few or no words have it: changed as AORIST_SUBJ_MID_3_SG is into AORIST_SUBJ_MID_3_DU.
    relation!(AORIST_SUBJ_MID_1_DU, [AORIST_SUBJ_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1457],
    } listed {}, true, Some((AORIST_SUBJ_MID_3_SG, AORIST_SUBJ_MID_3_DU))),
    // AORIST_SUBJ_MID_1_PL, from AORIST_SUBJ_MID_1_SG.
    relation!(AORIST_SUBJ_MID_1_PL, [AORIST_SUBJ_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1456],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_2_SG, from AORIST_SUBJ_ACT_3_SG.
    relation!(
        AORIST_SUBJ_MID_2_SG,
        [AORIST_SUBJ_ACT_3_SG],
        [],
        none,
        true,
        None
    ),
    // AORIST_SUBJ_MID_2_DU, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_SUBJ_MID_2_DU, [AORIST_SUBJ_MID_1_PL], [("~ωμεθᾰ", "~ησθον"), ("~μεθᾰ", "~σθον"), ("ωμε~ᾰ", "ησ~ον")], rules {
        "" => [0 1449, 1 5, 2 2],
        "δωμεθᾰ" => [0 8, 1 5],
    } listed {
        1 => [
            "δωμεθᾰ", "προδωμεθᾰ", "πᾰρᾰδωμεθᾰ", "ἀντᾰποδωμεθᾰ",
        ],
    }, true, None),
    // AORIST_SUBJ_MID_2_PL, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_2_PL, [AORIST_SUBJ_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_3_SG, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_3_SG, [AORIST_SUBJ_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_3_DU, from AORIST_SUBJ_MID_2_DU.
    relation!(
        AORIST_SUBJ_MID_3_DU,
        [AORIST_SUBJ_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // AORIST_SUBJ_MID_3_PL, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_SUBJ_MID_3_PL, [AORIST_SUBJ_MID_1_PL], [("~μεθᾰ", "~νται")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_1_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_1_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ω")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_1_DU, from AORIST_SUBJ_PASS_3_DU. Few or no words have it: changed as AORIST_SUBJ_PASS_3_SG is into AORIST_SUBJ_PASS_1_SG.
    relation!(
        AORIST_SUBJ_PASS_1_DU,
        [AORIST_SUBJ_PASS_3_DU],
        [],
        none,
        true,
        Some((AORIST_SUBJ_PASS_3_SG, AORIST_SUBJ_PASS_1_SG))
    ),
    // AORIST_SUBJ_PASS_1_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_1_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ωμεν")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_2_SG, [AORIST_SUBJ_PASS_3_SG], [("~", "~ς")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_2_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητον")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_2_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητε")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_3_SG, from IND_MID_2_SG.
    relation!(AORIST_SUBJ_PASS_3_SG, [IND_MID_2_SG], [("~θῐστᾰσαι", "~τᾰστᾰθῃ"), ("~νιστᾰσαι", "~στᾰθῃ"), ("~ηγνῠσαι", "~ᾰγῃ"), ("πῐμ~ᾰσαι", "~ησθῃ"), ("~αμβᾰνῃ", "~ηφθῃ"), ("~γνῠσαι", "~χθῃ"), ("~ννῠσαι", "~σθῃ"), ("~ᾰμβᾰνῃ", "~ηφθῃ"), ("~ῐδοσαι", "~οθῃ"), ("~ῐθεσαι", "~εθῃ"), ("~μφερῃ", "~νενεχθῃ"), ("~νῠσαι", "~οσθῃ"), ("~αι~ῃ", "~ᾰ~θῃ"), ("~αι~ῃ", "~ᾱ~θῃ"), ("~αινῃ", "~ᾰθῃ"), ("~αυνῃ", "~ᾰθῃ"), ("~εινῃ", "~ᾰθῃ"), ("~ειρῃ", "~ᾰρῃ"), ("~ᾰλει", "~ληθῃ"), ("~ῐγνῃ", "~ενηθῃ"), ("~ῐσκῃ", "~εθῃ"), ("κρᾰ~ῃ", "κρα~θῃ"), ("~εφῃ", "~ᾰφῃ"), ("~θει", "~σθῃ"), ("~ιζῃ", "~ῐσθῃ"), ("~ινῃ", "~νθῃ"), ("~ιρῃ", "~ρθῃ"), ("~πτῃ", "~φθῃ"), ("~πτῃ", "~φῃ"), ("~σσῃ", "~χθῃ"), ("~ττῃ", "~χθῃ"), ("~ᾰζῃ", "~ασθῃ"), ("~ᾰνῃ", "~ηθῃ"), ("~ῑνῃ", "~ῐθῃ"), ("~ῠνῃ", "~ῡνθῃ"), ("~ῡ~ῃ", "~ῠ~θῃ"), ("~ῡνῃ", "~ῠθῃ"), ("~ῳζῃ", "~ωθῃ"), ("~αι", "~θῃ"), ("~βῃ", "~φθῃ"), ("~γῃ", "~χθῃ"), ("~δῃ", "~σθῃ"), ("~ει", "~ηθῃ"), ("~ει", "~ησθῃ"), ("~ει", "ἐ‹~ηθῃ"), ("~εῃ", "~ηθῃ"), ("~εῃ", "~ῠθῃ"), ("~ζῃ", "~σθῃ"), ("~ζῃ", "~χθῃ"), ("~θῃ", "~σθῃ"), ("~κῃ", "~θῃ"), ("~κῃ", "~χθῃ"), ("~λῃ", "~θῃ"), ("~οι", "~ωθῃ"), ("~πῃ", "~φθῃ"), ("~ρᾳ", "~φθῃ"), ("~σῃ", "~θῃ"), ("~τῃ", "~ῃ"), ("~ᾰῃ", "~ηθῃ"), ("~ᾰῃ", "~ησθῃ"), ("~ῠῃ", "~ῡθῃ"), ("~ῡῃ", "~ῠθῃ"), ("~ι", "~θῃ"), ("~ι", "~σθῃ"), ("~ᾳ", "~ασθῃ"), ("~ᾳ", "~ηθῃ"), ("~ᾳ", "~ησθῃ"), ("~ᾳ", "~ᾰσθῃ"), ("~ᾳ", "~ᾱθῃ"), ("~ῃ", "~ηθῃ"), ("~ῃ", "~ησθῃ"), ("~ῃ", "~θῃ"), ("~ῃ", "~σθῃ"), ("~ῃ", "~υσθῃ"), ("~", "~")], rules {
        "" => [42 218, 47 192, 71 83, 53 71, 65 39, 29 30, 27 26, 40 26, 72 25, 61 15, 12 12, 25 12, 54 12, 62 12, 7 10, 48 10, 69 10, 6 8, 18 8, 5 6, 44 6, 45 6, 26 5, 35 5, 52 5, 64 5, 68 5, 33 4, 34 4, 37 4, 39 4, 41 4, 49 4, 51 4, 58 4, 63 4, 74 4, 0 3, 2 3, 9 3, 11 3, 13 3, 19 3, 20 3, 23 3, 28 3, 31 3, 43 3, 50 3, 56 3, 57 3, 66 3, 67 3, 73 3, 1 2, 3 2, 4 2, 8 2, 10 2, 14 2, 15 2, 16 2, 17 2, 21 2, 22 2, 24 2, 30 2, 32 2, 36 2, 38 2, 46 2, 55 2, 59 2, 60 2, 70 2],
        "ι" => [42 218, 53 71, 62 12, 6 8, 18 8, 5 6, 44 6, 63 4, 0 3, 2 3, 9 3, 11 3, 23 3, 43 3, 1 2, 3 2, 8 2, 38 2],
        "αι" => [6 8, 5 6, 0 3, 2 3, 9 3, 11 3, 1 2, 3 2, 8 2, 38 2],
        "εσαι" => [9 3],
        "ᾰσαι" => [0 3, 1 2, 3 2, 38 2],
        "ῠσαι" => [6 8, 5 6, 2 3, 11 3],
        "γνῠσαι" => [5 6, 2 3],
        "ννῠσαι" => [6 8],
        "ει" => [42 218, 62 10, 18 8, 44 6, 63 4, 23 3, 43 3],
        "ᾰγει" => [43 2, 42 1],
        "θει" => [42 6, 23 3],
        "ρκει" => [63 2, 42 1],
        "λει" => [42 13, 18 8, 62 1, 63 1],
        "ᾰλει" => [18 8, 42 1],
        "ιρει" => [62 3, 42 2],
        "οι" => [53 71, 62 2],
        "ᾳ" => [65 39, 64 5, 68 5, 66 3, 67 3, 55 2],
        "λᾳ" => [64 3, 65 3, 67 2],
        "νᾳ" => [65 7],
        "ορᾳ" => [55 2],
        "τᾳ" => [65 7],
        "ῃ" => [47 192, 71 83, 29 30, 27 26, 40 26, 72 25, 61 15, 12 12, 25 12, 54 12, 7 10, 48 10, 69 10, 45 6, 26 5, 35 5, 52 5, 33 4, 34 4, 37 4, 39 4, 41 4, 49 4, 51 4, 58 4, 74 4, 13 3, 19 3, 20 3, 28 3, 31 3, 50 3, 56 3, 57 3, 73 3, 4 2, 10 2, 14 2, 15 2, 16 2, 17 2, 21 2, 22 2, 24 2, 30 2, 32 2, 36 2, 46 2, 59 2, 60 2, 70 2],
        "βῃ" => [39 4],
        "γῃ" => [40 26, 74 2],
        "δῃ" => [41 4],
        "εῃ" => [45 6, 73 3, 46 2, 72 2],
        "ζῃ" => [47 192, 48 10, 37 4, 31 3, 24 2, 70 1],
        "ιζῃ" => [47 9, 24 2],
        "ῐζῃ" => [47 111, 48 3],
        "στῐζῃ" => [48 2],
        "ῳζῃ" => [37 4],
        "θῃ" => [49 4],
        "ιῃ" => [72 5],
        "κῃ" => [51 4, 20 3, 50 3, 69 1],
        "λῃ" => [52 5, 69 4],
        "λλῃ" => [52 5],
        "νῃ" => [25 12, 71 11, 7 10, 12 8, 33 4, 34 4, 35 4, 19 3, 4 2, 13 2, 14 2, 15 2, 16 2, 32 2, 36 2, 21 1],
        "γνῃ" => [19 3],
        "ινῃ" => [25 12, 12 8, 13 2, 14 2, 16 2],
        "υνῃ" => [15 2],
        "ᾰνῃ" => [7 10, 4 2, 32 2],
        "ῑνῃ" => [33 4],
        "ῠνῃ" => [34 4, 71 1],
        "ῡνῃ" => [71 9, 35 4, 36 2, 21 1],
        "πῃ" => [54 12, 74 1],
        "ρῃ" => [26 5, 12 4, 10 2, 17 2, 13 1, 35 1, 70 1, 71 1],
        "ειρῃ" => [26 5, 17 2],
        "σῃ" => [29 30, 56 3],
        "τῃ" => [27 26, 28 3, 57 3, 30 2],
        "ττῃ" => [30 2],
        "υῃ" => [71 49, 72 12, 21 1],
        "αυῃ" => [72 4],
        "ουῃ" => [72 5, 71 1],
        "φῃ" => [71 5, 22 2, 74 1],
        "χῃ" => [71 10],
        "ψῃ" => [69 2],
        "ᾰῃ" => [58 4, 59 2],
        "ῠῃ" => [72 3, 60 2, 71 2],
        "ῡῃ" => [61 15, 71 4, 72 1],
    } listed {
        46 => [
            "δῐᾰχεῃ",
        ],
        59 => [
            "κνᾰῃ", "τρῠγᾰῃ",
        ],
        62 => [
            "ἀροι",
        ],
        66 => [
            "καταχρᾳ",
        ],
        70 => [
            "χρῃ",
        ],
    }, true, None),
    // AORIST_SUBJ_PASS_3_DU, from AORIST_SUBJ_PASS_2_DU.
    relation!(
        AORIST_SUBJ_PASS_3_DU,
        [AORIST_SUBJ_PASS_2_DU],
        [],
        none,
        true,
        None
    ),
    // AORIST_SUBJ_PASS_3_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_3_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ωσῐ")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_OPT_ACT_1_SG, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_1_SG, [AORIST_OPT_ACT_1_PL], [("~μεν", "~ην"), ("~εν", "~ῐ")], rules {
        "" => [1 1469, 0 30],
        "αιμεν" => [1 1334, 0 10],
        "βαιμεν" => [0 5, 1 1],
        "ταιμεν" => [0 2, 1 1],
        "ειμεν" => [0 8],
        "οιμεν" => [1 135, 0 11],
        "γνοιμεν" => [0 4],
    } listed {
        0 => [
            "βῐοιμεν", "δοιμεν", "εἱμεν", "ξῠσταιμεν", "προδοιμεν", "πᾰρᾰδοιμεν", "τλαιμεν",
            "ἀμφιστησαιμεν", "ἀντᾰποδοιμεν", "ἀπᾰνᾰσταιμεν", "ἁλοιμεν",
        ],
        1 => [
            "ἐπῐλᾰβαιμεν",
        ],
    }, true, None),
    // AORIST_OPT_ACT_1_DU, from AORIST_OPT_ACT_1_PL. Few or no words have it: changed as AORIST_OPT_ACT_2_PL is into AORIST_OPT_ACT_2_DU.
    relation!(AORIST_OPT_ACT_1_DU, [AORIST_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1501],
    } listed {}, true, Some((AORIST_OPT_ACT_2_PL, AORIST_OPT_ACT_2_DU))),
    // AORIST_OPT_ACT_1_PL, from AORIST_SUBJ_ACT_3_SG.
    relation!(AORIST_OPT_ACT_1_PL, [AORIST_SUBJ_ACT_3_SG], [("~ῃσῐ", "~αιμεν"), ("~ᾳ", "~αιμεν"), ("~ῃ", "~αιμεν"), ("~ῃ", "~ειμεν"), ("~ῃ", "~οιμεν"), ("~ῳ", "~οιμεν"), ("ῃ~", "αιμεν~")], rules {
        "" => [2 1339, 4 136, 5 10, 3 9, 6 2, 0 1, 1 1],
        "ῃ" => [2 1339, 4 136, 3 9, 6 2],
        "βῃ" => [4 13, 2 6],
        "γῃ" => [4 17],
        "δῃ" => [4 11],
        "θῃ" => [4 22, 3 4, 2 3],
        "λθῃ" => [4 13],
        "λῃ" => [2 17, 4 11],
        "ελῃ" => [4 8],
        "μῃ" => [2 4, 4 4],
        "ῠνῃ" => [3 2, 2 1],
        "ξῃ" => [2 143, 4 2],
        "πῃ" => [4 16],
        "σῃ" => [2 972, 4 2],
        "χῃ" => [4 17],
        "ψῃ" => [2 76],
        "ῳ" => [5 10],
    } listed {
        2 => [
            "ἀπελευθερωθῃ", "ἐπῐλᾰβῃ",
        ],
        3 => [
            "θῃ", "κᾰθῃ", "ἐκθῃ",
        ],
        4 => [
            "βᾰλῃ", "δᾰκῃ", "εὑρῃ", "θᾰνῃ", "κλῠῃ", "προβαλῃ", "πῐῃ", "τεκῃ", "τᾰφῃ", "ἐξενεγκῃ",
            "ἑλῃ",
        ],
    }, true, None),
    // AORIST_OPT_ACT_2_SG, from AORIST_OPT_ACT_3_SG.
    relation!(AORIST_OPT_ACT_2_SG, [AORIST_OPT_ACT_3_SG], [("~ε", "~ᾰς"), ("~", "~ς")], rules {
        "" => [0 1333, 1 167],
        "ε" => [0 1333, 1 1],
        "η" => [1 31],
        "ι" => [1 135],
        "οι" => [1 135],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_DU, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_2_DU, [AORIST_OPT_ACT_1_PL], [("~μεν", "~τον")], rules {
        "" => [0 1501],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_PL, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_2_PL, [AORIST_OPT_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 1501],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_SG, from AORIST_OPT_ACT_3_PL.
    relation!(AORIST_OPT_ACT_3_SG, [AORIST_OPT_ACT_3_PL], [("~εν", "~"), ("~εν", "~η"), ("~ᾰν", "~ε")], rules {
        "" => [2 1334, 0 135, 1 30],
        "εν" => [0 135, 1 30],
        "αιεν" => [1 10],
        "ειεν" => [1 8],
        "οιεν" => [0 135, 1 11],
        "γνοιεν" => [1 4],
        "ᾰν" => [2 1334],
    } listed {
        1 => [
            "βῐοιεν", "δοιεν", "εἱεν", "προδοιεν", "πᾰρᾰδοιεν", "ἀντᾰποδοιεν", "ἁλοιεν",
        ],
    }, true, None),
    // AORIST_OPT_ACT_3_DU, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_3_DU, [AORIST_OPT_ACT_1_PL], [("~μεν", "~την")], rules {
        "" => [0 1501],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_PL, from AORIST_SUBJ_ACT_3_SG.
    relation!(AORIST_OPT_ACT_3_PL, [AORIST_SUBJ_ACT_3_SG], [("~ῃσῐ", "~ειᾰν"), ("~ᾳ", "~αιεν"), ("~ῃ", "~αιεν"), ("~ῃ", "~ειεν"), ("~ῃ", "~ειᾰν"), ("~ῃ", "~οιεν"), ("~ῳ", "~οιεν"), ("ῃ~", "ειᾰν~")], rules {
        "" => [4 1330, 5 136, 6 10, 2 9, 3 9, 7 2, 0 1, 1 1],
        "ῃ" => [4 1330, 5 136, 2 9, 3 9, 7 2],
        "βῃ" => [5 13, 2 5, 4 1],
        "γῃ" => [5 17],
        "δῃ" => [5 11],
        "θῃ" => [5 22, 3 4, 4 3],
        "λθῃ" => [5 13],
        "λῃ" => [4 16, 5 11, 2 1],
        "ελῃ" => [5 8],
        "μῃ" => [4 4, 5 4],
        "ῠνῃ" => [3 2, 4 1],
        "ξῃ" => [4 143, 5 2],
        "πῃ" => [5 16],
        "σῃ" => [4 971, 5 2, 2 1],
        "τῃ" => [5 3, 2 2, 4 1],
        "χῃ" => [5 17],
        "ψῃ" => [4 76],
        "ῳ" => [6 10],
    } listed {
        2 => [
            "τλῃ", "ἀμφιστησῃ",
        ],
        3 => [
            "θῃ", "κᾰθῃ", "ἐκθῃ",
        ],
        4 => [
            "ἀπελευθερωθῃ", "ἐπῐλᾰβῃ",
        ],
        5 => [
            "βᾰλῃ", "δᾰκῃ", "εὑρῃ", "θᾰνῃ", "κλῠῃ", "προβαλῃ", "πῐῃ", "τεκῃ", "τᾰφῃ", "ἐξενεγκῃ",
            "ἑλῃ",
        ],
    }, true, None),
    // AORIST_OPT_MID_1_SG, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_MID_1_SG, [AORIST_OPT_ACT_1_PL], [("~εσαιμεν", "~οιμην"), ("~αιμεν", "~ησαιμην"), ("~εν", "~ην")], rules {
        "" => [2 1314, 0 2, 1 2],
        "βαιμεν" => [1 2, 2 1],
    } listed {
        0 => [
            "λεσαιμεν", "ὀλεσαιμεν",
        ],
    }, true, None),
    // AORIST_OPT_MID_1_DU, from AORIST_OPT_MID_1_SG. Few or no words have it: changed as AORIST_OPT_MID_2_SG is into AORIST_OPT_MID_2_DU.
    relation!(AORIST_OPT_MID_1_DU, [AORIST_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1457],
    } listed {}, true, Some((AORIST_OPT_MID_2_SG, AORIST_OPT_MID_2_DU))),
    // AORIST_OPT_MID_1_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_1_PL, [AORIST_OPT_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~ο")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθον")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~σθε")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~το")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθην")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1456],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_1_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειην")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_DU, from AORIST_OPT_PASS_1_SG. Few or no words have it: changed as AORIST_OPT_PASS_2_SG is into AORIST_OPT_PASS_2_DU.
    relation!(AORIST_OPT_PASS_1_DU, [AORIST_OPT_PASS_1_SG], [("~ης", "~τον")], rules {
        "" => [0 1150],
    } listed {}, true, Some((AORIST_OPT_PASS_2_SG, AORIST_OPT_PASS_2_DU))),
    // AORIST_OPT_PASS_1_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_1_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειμεν")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_2_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειης")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_2_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειτον")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_2_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειτε")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_3_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειη")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_3_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειτην")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_3_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειεν")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_2_SG, from PARTICIPLE_AOR_ACT.
    relation!(AORIST_IMPERATIVE_ACT_2_SG, [PARTICIPLE_AOR_ACT], [("~α~ᾱς", "~ᾱ~ον"), ("~ι~ᾱς", "~ῑ~ον"), ("~υ~ᾱς", "~ῡ~ον"), ("~ους", "~ωθῐ"), ("~ις", "~ς"), ("~υς", "~ς"), ("~ων", "~ε"), ("~ων", "~ες"), ("~ᾱς", "~ηθῐ"), ("~ᾱς", "~ον"), ("ᾱς~", "ον~"), ("~ς", "~θῐ")], rules {
        "" => [9 1320, 6 127, 4 11, 8 9, 3 6, 7 5, 1 4, 5 4, 2 3, 0 2, 10 2, 11 2],
        "ν" => [6 127, 7 5],
        "χων" => [6 12, 7 5],
        "ς" => [9 1320, 4 11, 8 9, 3 6, 1 4, 5 4, 2 3, 0 2, 10 2, 11 2],
        "ις" => [4 11],
        "υς" => [3 6, 5 4],
        "ᾱς" => [9 1320, 8 9, 1 4, 2 3, 0 2, 10 2, 11 1],
        "βᾱς" => [8 5],
        "υξᾱς" => [9 3, 2 2],
        "τᾱς" => [8 2, 9 1],
        "ψᾱς" => [9 73, 1 3],
    } listed {
        5 => [
            "δους", "προδους", "πᾰρᾰδους", "ἀντᾰποδους",
        ],
        8 => [
            "ξῠστᾱς", "τλᾱς", "ἀμφιστησᾱς", "ἀπᾰνᾰστᾱς",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_ACT_2_DU, from AORIST_IMPERATIVE_ACT_2_PL.
    relation!(AORIST_IMPERATIVE_ACT_2_DU, [AORIST_IMPERATIVE_ACT_2_PL], [("~ε", "~ον")], rules {
        "" => [0 1498],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_2_PL, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_PL, [PRESENT_IMPERATIVE_ACT_2_SG], [("~ιγνωσκε", "~νωτε"), ("~αμβᾰνε", "~ᾰβετε"), ("~υγχᾰνε", "~ῠχετε"), ("~αιρει", "~ελετε"), ("~γχᾰνε", "~χετε"), ("~θῐστη", "~τᾰστησᾰτε"), ("~μβᾰνε", "~βετε"), ("~μφερε", "~νενεγκᾰτε"), ("~νθᾰνε", "~θετε"), ("~τρεχε", "~θρεξᾰτε"), ("~τῐθει", "~θηκᾰτε"), ("~αι~ε", "~η~ᾰτε"), ("~αι~ε", "~ᾰ~ᾰτε"), ("~αι~ε", "~ᾱ~ᾰτε"), ("~αινε", "~ητε"), ("~αυνε", "~ᾰσᾰτε"), ("~ειπε", "~ῐπετε"), ("~φερε", "~ενεγκᾰτε"), ("~ᾰλλε", "~ηλᾰτε"), ("~ῐδου", "~οτε"), ("~ῐσκε", "~ετε"), ("~αζε", "~ᾰσᾰτε"), ("~γνῡ", "~ξᾰτε"), ("~εχε", "~σχετε"), ("~εχε", "~ᾰσχετε"), ("~θει", "~σᾰτε"), ("~ιζε", "~ῐσᾰτε"), ("~ινε", "~νᾰτε"), ("~ιρε", "~ρᾰτε"), ("~λλε", "~ιλᾰτε"), ("~ννῡ", "~σᾰτε"), ("~ορᾱ", "~ῐδετε"), ("~πτε", "~ψᾰτε"), ("~σκε", "~ξᾰτε"), ("~σσε", "~ξετε"), ("~σσε", "~ξᾰτε"), ("~ττε", "~ξᾰτε"), ("~ᾰνε", "~ετε"), ("~ᾰνε", "~ησᾰτε"), ("~ῑβε", "~ιψᾰτε"), ("~ῑει", "~ετε"), ("~ῠνε", "~ῡνᾰτε"), ("~ῳζε", "~ωσᾰτε"), ("πῐμ~", "~σᾰτε"), ("τ~φε", "θ~ψᾰτε"), ("~βε", "~ψᾰτε"), ("~γε", "~ξᾰτε"), ("~δε", "~σᾰτε"), ("~εε", "~ησᾰτε"), ("~ει", "~ησᾰτε"), ("~ζε", "~γξᾰτε"), ("~ζε", "~ξᾰτε"), ("~ζε", "~σᾰτε"), ("~θε", "~σᾰτε"), ("~ιε", "~υσᾰτε"), ("~κε", "~ξᾰτε"), ("~κε", "~ᾰτε"), ("~λε", "~ετε"), ("~λε", "~ᾰτε"), ("~λῡ", "~εσᾰτε"), ("~με", "~ιμᾰτε"), ("~νε", "~ετε"), ("~νε", "~σᾰτε"), ("~νῡ", "~οσᾰτε"), ("~νῡ", "~σᾰτε"), ("~ου", "~ωσᾰτε"), ("~πε", "~ψᾰτε"), ("~σε", "~ᾰτε"), ("~φε", "~ψᾰτε"), ("~χε", "~ξᾰτε"), ("~ᾰε", "~ησᾰτε"), ("~ῠε", "~ῡσᾰτε"), ("~ῠε", "~ῡτε"), ("~ῡε", "~ῠσᾰτε"), ("~ε", "~ησᾰτε"), ("~ε", "~σᾰτε"), ("~ε", "~υσᾰτε"), ("~ε", "~ᾰγετε"), ("~ε", "~ᾰτε"), ("~ι", "~σᾰτε"), ("~ι", "~υσᾰτε"), ("~ι", "~ᾰτε"), ("~υ", "~σᾰτε"), ("~ᾱ", "~ασᾰτε"), ("~ᾱ", "~ησᾰτε"), ("~ᾱ", "~ᾰσᾰτε"), ("~", "~σᾰτε")], rules {
        "" => [49 267, 52 201, 75 129, 65 79, 84 61, 78 41, 32 34, 35 31, 46 23, 79 22, 51 21, 66 18, 86 18, 69 16, 74 15, 13 13, 55 13, 30 11, 68 11, 6 10, 11 10, 22 9, 53 9, 77 9, 3 8, 29 7, 67 7, 18 6, 27 6, 47 6, 48 6, 71 6, 10 5, 14 5, 41 5, 80 5, 9 4, 12 4, 17 4, 21 4, 40 4, 42 4, 45 4, 61 4, 62 4, 70 4, 85 4, 1 3, 5 3, 20 3, 24 3, 25 3, 26 3, 36 3, 37 3, 56 3, 64 3, 73 3, 76 3, 81 3, 0 2, 2 2, 4 2, 7 2, 8 2, 15 2, 16 2, 19 2, 23 2, 28 2, 31 2, 33 2, 34 2, 38 2, 39 2, 43 2, 44 2, 50 2, 54 2, 57 2, 58 2, 59 2, 60 2, 63 2, 72 2, 82 2, 83 2],
        "ε" => [52 201, 75 129, 78 41, 32 34, 35 31, 46 23, 51 21, 66 18, 69 16, 74 15, 13 13, 55 13, 68 11, 6 10, 11 10, 53 9, 77 9, 29 7, 67 7, 18 6, 27 6, 47 6, 48 6, 71 6, 14 5, 41 5, 9 4, 12 4, 17 4, 21 4, 42 4, 45 4, 61 4, 62 4, 70 4, 1 3, 20 3, 24 3, 26 3, 36 3, 37 3, 56 3, 73 3, 76 3, 0 2, 2 2, 4 2, 7 2, 8 2, 15 2, 16 2, 23 2, 28 2, 33 2, 34 2, 38 2, 39 2, 44 2, 50 2, 54 2, 57 2, 58 2, 60 2, 72 2, 86 1],
        "βε" => [45 4, 39 2],
        "γε" => [46 23, 77 9],
        "ᾰγε" => [77 8, 46 2],
        "δε" => [47 6, 74 2, 86 1],
        "εε" => [48 6, 75 2, 76 1, 78 1],
        "ζε" => [52 201, 51 21, 21 4, 42 4, 26 3, 50 2, 74 2],
        "αζε" => [21 4, 52 2],
        "ιζε" => [52 8, 26 3],
        "λᾰζε" => [52 3, 50 2],
        "ῐζε" => [52 112, 51 6],
        "ῳζε" => [42 4],
        "θε" => [53 9],
        "ιε" => [75 5, 54 2],
        "κε" => [55 13, 20 3, 56 3, 0 2, 33 2, 76 2, 74 1],
        "σκε" => [20 3, 56 3, 0 2, 33 2, 74 1],
        "λε" => [29 7, 18 6, 74 6, 57 2, 58 2],
        "ελλε" => [29 7, 74 1],
        "ᾰλλε" => [18 6, 57 1],
        "με" => [60 2],
        "νε" => [78 29, 13 12, 6 10, 11 9, 27 6, 14 5, 41 5, 61 4, 62 4, 1 3, 37 3, 2 2, 4 2, 8 2, 12 2, 15 2, 38 2],
        "ινε" => [13 12, 11 9, 27 6, 14 5, 78 5, 12 2],
        "βαινε" => [14 5, 78 1],
        "εινε" => [78 4],
        "μνε" => [61 3],
        "υνε" => [15 2],
        "ᾰνε" => [6 10, 1 3, 37 3, 2 2, 4 2, 8 2, 38 2, 62 1],
        "βᾰνε" => [6 10, 1 3],
        "ῠνε" => [41 5],
        "ῡνε" => [78 21, 62 2],
        "ξε" => [74 2, 78 1],
        "πε" => [66 18, 16 2],
        "ρε" => [78 10, 17 4, 7 2, 12 2, 28 2, 74 2, 11 1, 13 1, 75 1],
        "ερε" => [17 4, 7 2],
        "ειρε" => [78 8],
        "σε" => [35 31, 67 7, 34 2],
        "τε" => [32 34, 36 3],
        "πτε" => [32 34],
        "ττε" => [36 3],
        "υε" => [75 84],
        "φε" => [68 11, 44 2],
        "χε" => [69 16, 9 4, 24 3, 23 2],
        "εχε" => [9 4, 24 3, 23 2],
        "ᾰε" => [70 4],
        "ῑε" => [75 5],
        "ῠε" => [71 6, 75 6, 72 2],
        "ῡε" => [75 23, 73 3],
        "η" => [86 7, 5 3, 43 2],
        "τη" => [5 3],
        "ι" => [49 267, 79 22, 3 8, 10 5, 80 5, 40 4, 25 3, 81 3],
        "γει" => [49 33],
        "θει" => [49 15, 10 5, 25 3],
        "ῐθει" => [10 5],
        "λει" => [49 17, 79 11, 80 3, 81 1],
        "πλει" => [80 3],
        "ᾰλει" => [79 9, 49 1],
        "ρει" => [49 37, 3 8],
        "ιρει" => [3 8, 49 2],
        "ῑει" => [40 4],
        "υ" => [65 79, 19 2, 82 2],
        "δου" => [19 2, 65 2],
        "ᾱ" => [84 61, 86 10, 85 4, 31 2, 83 2],
        "λᾱ" => [84 3, 85 3, 83 1],
        "μᾱ" => [84 10],
        "ρᾱ" => [86 3, 31 2, 84 1],
        "τᾱ" => [84 11],
        "ῐᾱ" => [86 4, 84 2],
        "ῡ" => [30 11, 22 9, 64 3, 59 2, 63 2],
        "λῡ" => [59 2],
        "γνῡ" => [22 9],
        "μνῡ" => [63 2],
        "ννῡ" => [30 11],
    } listed {
        8 => [
            "λᾰνθᾰνε",
        ],
        19 => [
            "προδῐδου", "ἀντᾰποδῐδου",
        ],
    }, false, None),
    // AORIST_IMPERATIVE_ACT_3_SG, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_SG, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1500],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_DU, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_DU, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1500],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_PL, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_PL, [AORIST_IMPERATIVE_ACT_2_DU], [("~ετον", "~οντων"), ("~ητον", "~ᾰντων"), ("~ωτον", "~οντων"), ("~τον", "~ντων")], rules {
        "" => [3 1349, 0 136, 1 9, 2 6],
        "ετον" => [0 136, 3 9],
        "ητον" => [1 9],
        "ωτον" => [2 6],
        "ᾰτον" => [3 1333],
    } listed {
        3 => [
            "θετον", "κᾰθετον", "προετον", "ἐκθετον", "ἐπενθετον",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_SG, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_MID_2_SG, [AORIST_IMPERATIVE_ACT_2_SG], [("~εσον", "~ου"), ("~ηθῐ", "~ω"), ("~ες", "~ου"), ("~θῐ", "~σαι"), ("~ον", "~αι"), ("ον~", "αι~"), ("~ε", "~ου"), ("~ς", "~υ")], rules {
        "" => [4 1198, 6 90, 2 13, 3 5, 7 4, 1 3, 0 2, 5 2],
        "ε" => [6 90],
        "ν" => [4 1198, 0 2, 5 2],
        "εσον" => [4 29, 0 2],
        "ς" => [2 13, 7 4],
        "ες" => [2 13],
        "ος" => [7 4],
        "ῐ" => [3 5, 1 3],
    } listed {
        0 => [
            "λεσον", "ὀλεσον",
        ],
        1 => [
            "ξῠστηθῐ", "ἀμφιστησηθῐ", "ἀπᾰνᾰστηθῐ",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_DU, from PARTICIPLE_AOR_MID.
    relation!(AORIST_IMPERATIVE_MID_2_DU, [PARTICIPLE_AOR_MID], [("~ομενος", "~εσθον"), ("~μενος", "~σθον")], rules {
        "" => [1 1333, 0 124],
        "ομενος" => [0 124, 1 5],
        "ᾰμενος" => [1 1318],
    } listed {
        1 => [
            "δομενος", "προδομενος", "πᾰρᾰδομενος", "ἀντᾰποδομενος", "ἀποδομενος",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_PL, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_2_PL, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_SG, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_SG, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_DU, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_DU, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_PL, from AORIST_IMPERATIVE_MID_3_DU.
    relation!(
        AORIST_IMPERATIVE_MID_3_PL,
        [AORIST_IMPERATIVE_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // AORIST_IMPERATIVE_PASS_2_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_IMPERATIVE_PASS_2_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῠφθῃ", "~υφθητῐ"), ("~ῃ", "~ηθῐ"), ("~ῃ", "~ητῐ")], rules {
        "" => [2 1092, 1 54, 0 2],
        "βῃ" => [1 2],
        "γῃ" => [1 9],
        "θῃ" => [2 1092, 1 12, 0 2],
        "εθῃ" => [2 14, 1 5],
        "ηθῃ" => [2 315],
        "οθῃ" => [1 4, 2 3],
        "σθῃ" => [2 305],
        "ῠφθῃ" => [2 5, 0 2],
        "λῃ" => [1 5],
        "νῃ" => [1 3],
        "πῃ" => [1 5],
        "ρῃ" => [1 5],
        "σῃ" => [1 2],
        "φῃ" => [1 9],
        "ῠῃ" => [1 2],
    } listed {
        1 => [
            "βλᾰβῃ", "δοθῃ", "προδοθῃ", "πᾰρᾰδοθῃ", "τεθῃ", "τρῐβῃ", "ἀμφιστᾰθῃ", "ἀντᾰποδοθῃ",
            "ἀφεθῃ", "ἐκτεθῃ", "ἐπεντεθῃ", "ἡβησῃ",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_PASS_2_DU, from AORIST_SUBJ_PASS_2_DU.
    relation!(
        AORIST_IMPERATIVE_PASS_2_DU,
        [AORIST_SUBJ_PASS_2_DU],
        [],
        none,
        true,
        None
    ),
    // AORIST_IMPERATIVE_PASS_2_PL, from AORIST_SUBJ_PASS_2_PL.
    relation!(
        AORIST_IMPERATIVE_PASS_2_PL,
        [AORIST_SUBJ_PASS_2_PL],
        [],
        none,
        true,
        None
    ),
    // AORIST_IMPERATIVE_PASS_3_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητω")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητων")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~εντων")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // PERFECT_IND_ACT_1_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_ACT_1_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ατησο", "~ᾰτηκᾰ"), ("~ενησο", "~ονᾰ"), ("~εισο", "~ηκᾰ"), ("~ειψο", "~οιπᾰ"), ("~εμψο", "~ομφᾰ"), ("~αψο", "~οφᾰ"), ("~εξο", "~οχᾰ"), ("~εσο", "~οχᾰ"), ("~εσο", "~ᾰ"), ("~ησο", "~εκᾰ"), ("~νσο", "~γκᾰ"), ("~οσο", "~ωκᾰ"), ("~ᾰσο", "~ηκᾰ"), ("~ᾰψο", "~οφᾰ"), ("~ῠσο", "~υφᾰ"), ("~ῠσο", "~ῡκᾰ"), ("~ξο", "~γᾰ"), ("~ξο", "~κᾰ"), ("~ξο", "~χᾰ"), ("~σο", "~θᾰ"), ("~σο", "~κᾰ"), ("~σο", "~ᾰ"), ("~ψο", "~γκᾰ"), ("~ψο", "~πᾰ"), ("~ψο", "~φᾰ")], rules {
        "" => [20 709, 18 36, 24 27, 1 13, 6 9, 16 5, 17 5, 10 4, 5 3, 11 3, 0 2, 2 2, 3 2, 4 2, 7 2, 8 2, 9 2, 12 2, 13 2, 14 2, 15 2, 19 2, 21 2, 22 2, 23 2],
        "ξο" => [18 36, 6 9, 16 5, 17 5],
        "εξο" => [6 9, 17 1, 18 1],
        "σο" => [20 709, 1 13, 10 4, 11 3, 0 2, 2 2, 7 2, 8 2, 9 2, 12 2, 14 2, 15 2, 19 2, 21 2],
        "εσο" => [20 7, 7 2, 8 2],
        "ησο" => [20 296, 1 13, 0 2, 9 2, 19 1],
        "νησο" => [20 39, 1 13, 9 2],
        "ενησο" => [1 13, 20 1],
        "ονησο" => [20 18],
        "ατησο" => [0 2, 20 2],
        "ισο" => [20 22, 2 2],
        "νσο" => [10 4, 21 1],
        "οσο" => [11 3, 20 3],
        "ωσο" => [20 76],
        "βᾰσο" => [12 2, 20 1],
        "ῐσο" => [20 103],
        "ῠσο" => [20 21, 14 2, 15 2],
        "ψο" => [24 27, 5 3, 3 2, 4 2, 13 2, 22 2, 23 2],
        "αψο" => [5 3],
        "ληψο" => [24 11],
        "ιψο" => [3 2],
        "μψο" => [4 2],
    } listed {
        2 => [
            "τεθεισο", "ἐπεντεθεισο",
        ],
        7 => [
            "ξυνενηνεσο", "συνενηνεσο",
        ],
        8 => [
            "ἀρᾰρεσο", "ὀρωρεσο",
        ],
        9 => [
            "πᾰρῃνησο",
        ],
        11 => [
            "δεδοσο", "πεποσο", "ἀντᾰποδεδοσο",
        ],
        13 => [
            "κᾰτεστρᾰψο",
        ],
        14 => [
            "συγκεκρῠσο", "ἐκκεκρῠσο",
        ],
        16 => [
            "ἐμπεπηξο",
        ],
        17 => [
            "πεπῐεξο", "ἐξενηνειξο", "ἡβηξο",
        ],
        19 => [
            "λελησο", "λελᾰσο",
        ],
        21 => [
            "δῐᾰλελοιπσο", "κεκρᾰτῡνσο",
        ],
        22 => [
            "ὠξῠψο",
        ],
        23 => [
            "ἐρηρῐψο",
        ],
    }, true, None),
    // PERFECT_IND_ACT_1_DU, from PERFECT_IND_ACT_1_PL. Few or no words have it: changed as PERFECT_IND_ACT_3_PL is into PERFECT_IND_ACT_3_DU.
    relation!(PERFECT_IND_ACT_1_DU, [PERFECT_IND_ACT_1_PL], [("~ᾱσῐ", "~ᾰτον")], rules {
        "" => [0 1085],
    } listed {}, true, Some((PERFECT_IND_ACT_3_PL, PERFECT_IND_ACT_3_DU))),
    // PERFECT_IND_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IND_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~ῠθᾰτον", "~υμεν"), ("~τον", "~μεν")], rules {
        "" => [1 1083, 0 2],
        "θᾰτον" => [1 15, 0 2],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_2_SG, [PERFECT_IND_ACT_1_SG], [("~", "~ς")], rules {
        "" => [0 1083],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_DU, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_2_DU, [PERFECT_IND_ACT_1_SG], [("~", "~τον")], rules {
        "" => [0 1083],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_PL, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_IND_ACT_2_PL, [PERFECT_IND_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 1085],
    } listed {}, true, None),
    // PERFECT_IND_ACT_3_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_3_SG, [PERFECT_IND_ACT_1_SG], [("~ᾰ", "~ε")], rules {
        "" => [0 1083],
    } listed {}, true, None),
    // PERFECT_IND_ACT_3_DU, from PERFECT_IND_ACT_2_DU.
    relation!(
        PERFECT_IND_ACT_3_DU,
        [PERFECT_IND_ACT_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IND_ACT_3_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IND_ACT_3_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ᾱσῐ")], rules {
        "" => [0 1085],
    } listed {}, true, None),
    // PERFECT_IND_MID_1_SG, from PERFECT_IND_MID_3_SG.
    relation!(PERFECT_IND_MID_1_SG, [PERFECT_IND_MID_3_SG], [("~κται", "~γμαι"), ("~κται", "~μαι"), ("~νται", "~σμαι"), ("~πται", "~μαι"), ("~πται", "~μμαι"), ("~ται", "~μαι")], rules {
        "" => [5 932, 0 100, 4 63, 2 24, 3 4, 1 2],
        "ηται" => [5 367],
        "κται" => [0 100, 1 2],
        "γκται" => [1 2],
        "νται" => [2 24],
        "πται" => [4 63, 3 4],
        "μπται" => [3 3],
        "σται" => [5 262],
        "υται" => [5 68],
        "ωται" => [5 84],
        "ῠται" => [5 26],
    } listed {
        1 => [
            "ἐληλεγκται", "ἐφθεγκται",
        ],
    }, true, None),
    // PERFECT_IND_MID_1_DU, from PERFECT_IND_MID_1_PL. Few or no words have it: changed as PERFECT_IND_MID_2_PL is into PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_1_DU, [PERFECT_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1129],
    } listed {}, true, Some((PERFECT_IND_MID_2_PL, PERFECT_IND_MID_2_DU))),
    // PERFECT_IND_MID_1_PL, from PERFECT_IND_MID_1_SG.
    relation!(PERFECT_IND_MID_1_PL, [PERFECT_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1129],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ο", "~αι")], rules {
        "" => [0 1127],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_DU, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_DU, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~χθον"), ("~σο", "~θον"), ("~ψο", "~φθον"), ("~ο", "~θον")], rules {
        "" => [3 904, 0 104, 2 68, 1 52],
        "ξο" => [0 104],
        "σο" => [3 904, 1 52],
        "ησο" => [3 373],
        "λσο" => [1 10],
        "νσο" => [1 23],
        "ρσο" => [1 19],
        "υσο" => [3 79],
        "ωσο" => [3 93],
        "ᾰσο" => [3 96],
        "ῐσο" => [3 117],
        "ψο" => [2 68],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_PL, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_2_PL, [PERFECT_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1129],
    } listed {}, true, None),
    // PERFECT_IND_MID_3_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_3_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~κται"), ("~σο", "~ται"), ("~ψο", "~πται"), ("~ο", "~ται")], rules {
        "" => [1 694, 3 262, 0 104, 2 68],
        "ξο" => [0 104],
        "σο" => [1 694, 3 262],
        "ησο" => [1 367, 3 6],
        "πρησο" => [3 2],
        "νσο" => [1 23],
        "ρσο" => [1 19],
        "υσο" => [1 68, 3 11],
        "ωσο" => [1 84, 3 9],
        "ϊσο" => [3 4],
        "ᾰσο" => [3 78, 1 18],
        "τᾰσο" => [1 10, 3 8],
        "ᾱσο" => [1 16],
        "ῐσο" => [3 112, 1 5],
        "κρῐσο" => [1 3],
        "ψο" => [2 68],
    } listed {
        1 => [
            "πεφᾰσο", "ἐρρᾰσο",
        ],
        3 => [
            "δεδοξασο", "διαπεπῠσο", "δῐᾰλελοιπσο", "εἱλκῠσο", "εὐηγγελισο", "κεκῠλῑσο",
            "κᾰτειρῠσο", "μεμεθυσο", "νενασο", "ξῠνεσκοτᾰσο", "πεπλησο", "πεπρησο", "πεπῠσο",
            "περικεκλεισο", "προεωσο", "τετισο", "ἀληλεσο", "ἀπεωσο", "ἐγνωσο", "ἐδηδεσο",
            "ἐμπεπρησο", "ἐπτισο", "ἐσπεισο", "ἐσχασο", "ἐωσο", "ὀδωδῠσο",
        ],
    }, true, None),
    // PERFECT_IND_MID_3_DU, from PERFECT_IND_MID_2_DU.
    relation!(
        PERFECT_IND_MID_3_DU,
        [PERFECT_IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IND_MID_3_PL, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_3_PL, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~γᾰται"), ("~ξο", "~κᾰται"), ("~ξο", "~χᾰται"), ("~σο", "~δᾰται"), ("~σο", "~ζᾰται"), ("~σο", "~θᾰται"), ("~σο", "~νται"), ("~σο", "~τᾰται"), ("~σο", "~ᾰται"), ("~ψο", "~βᾰται"), ("~ψο", "~πᾰται"), ("~ψο", "~φᾰται"), ("~ο", "~ᾰται")], rules {
        "" => [6 642, 3 154, 12 94, 0 60, 8 51, 10 33, 2 32, 11 32, 1 12, 5 7, 7 4, 4 3, 9 3],
        "ξο" => [0 60, 2 32, 1 12],
        "λᾰξο" => [2 6, 1 1],
        "σο" => [6 642, 3 154, 12 94, 8 51, 5 7, 7 4, 4 3],
        "εσο" => [6 9, 12 8, 3 1],
        "ησο" => [6 367, 12 4, 3 1, 5 1],
        "ισο" => [6 15, 12 10, 3 2],
        "λσο" => [8 10],
        "νσο" => [8 22],
        "ρσο" => [8 19],
        "υσο" => [6 68, 12 9, 3 2],
        "ραυσο" => [12 3],
        "ωσο" => [6 84, 12 5, 5 4],
        "ᾰσο" => [3 50, 12 25, 6 18, 4 2, 5 1],
        "ρπᾰσο" => [4 2],
        "τᾰσο" => [6 10, 3 7, 12 1],
        "ῐᾰσο" => [3 10],
        "ᾱσο" => [6 16],
        "ῐσο" => [3 94, 12 17, 6 5, 4 1],
        "κρῐσο" => [6 3],
        "νῠσο" => [7 2],
        "ῡσο" => [6 16, 12 1],
        "ψο" => [10 33, 11 32, 9 3],
        "ληψο" => [11 9, 9 2],
    } listed {
        0 => [
            "ἐρξο",
        ],
        1 => [
            "δεδειξο", "δεδηξο", "πεπῐεξο", "τετεξο", "ἐξενηνειξο", "ἐσκῡλευξο", "ἡβηξο",
        ],
        2 => [
            "δεδοξο", "εἰληξο", "κᾰτᾰδεδιωξο", "τετευξο", "ἀνεψῡξο", "ἀνεῳξο", "ἀπηυξο", "ἐληλεγξο",
            "ἐπενηνεξο", "ἐπτῠξο", "ἐρξο", "ἐψῠξο", "ὑπηρξο",
        ],
        3 => [
            "ξῠνεσκοτᾰσο", "ἐμπεπρησο",
        ],
        4 => [
            "βᾰπτῐσο",
        ],
        5 => [
            "διαπεπῠσο", "λελᾰσο", "προεωσο", "ἀπεωσο", "ἐωσο",
        ],
        6 => [
            "πεφᾰσο", "ἐρρᾰσο",
        ],
        7 => [
            "δῐᾰλελοιπσο",
        ],
        9 => [
            "τετρῐψο", "ὑπειληψο",
        ],
        11 => [
            "κᾰτεστρᾰψο", "νενῐψο", "πᾰρεκτετραψο", "ἀληλῐψο", "ἀμφῐκεκᾰλῠψο", "ἀποκεκαλυψο",
            "ἐστραψο",
        ],
        12 => [
            "δεδοξασο", "εἱλκῠσο", "εὐηγγελισο", "κεκρεμᾰσο", "κεκῠλῑσο", "κᾰτειρῠσο",
            "κᾰτηνᾰγκᾰσο", "κᾰτῃκῐσο", "μεμεθυσο", "νενασο", "πεπλησο", "πεπρησο", "πεπῠσο",
            "περικεκλεισο", "τετισο", "ἀληλεσο", "ἐγνωσο", "ἐδηδεσο", "ἐξειργᾰσο", "ἐξῡπνῐσο",
            "ἐπτισο", "ἐσπεισο", "ἐστοχᾰσο", "ἐσχασο", "ἠρᾰσο", "ἡτοιμᾰσο", "ὀδωδῠσο", "ὑσο",
        ],
    }, true, None),
    // PERFECT_IND_PASS_1_SG, from PERFECT_IND_MID_1_SG.
    relation!(
        PERFECT_IND_PASS_1_SG,
        [PERFECT_IND_MID_1_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IND_PASS_1_DU, from PERFECT_IND_PASS_1_PL. Few or no words have it: changed as PERFECT_IND_PASS_2_PL is into PERFECT_IND_PASS_2_DU.
    relation!(PERFECT_IND_PASS_1_DU, [PERFECT_IND_PASS_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1101],
    } listed {}, true, Some((PERFECT_IND_PASS_2_PL, PERFECT_IND_PASS_2_DU))),
    // PERFECT_IND_PASS_1_PL, from PERFECT_IND_MID_1_PL.
    relation!(
        PERFECT_IND_PASS_1_PL,
        [PERFECT_IND_MID_1_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IND_PASS_2_SG, from PERFECT_IND_MID_2_SG.
    relation!(
        PERFECT_IND_PASS_2_SG,
        [PERFECT_IND_MID_2_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IND_PASS_2_DU, from PERFECT_IND_MID_2_DU.
    relation!(
        PERFECT_IND_PASS_2_DU,
        [PERFECT_IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IND_PASS_2_PL, from PERFECT_IND_MID_2_PL.
    relation!(
        PERFECT_IND_PASS_2_PL,
        [PERFECT_IND_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IND_PASS_3_SG, from PERFECT_IND_MID_3_SG.
    relation!(
        PERFECT_IND_PASS_3_SG,
        [PERFECT_IND_MID_3_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IND_PASS_3_DU, from PERFECT_IND_MID_2_DU.
    relation!(
        PERFECT_IND_PASS_3_DU,
        [PERFECT_IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IND_PASS_3_PL, from PERFECT_IND_MID_3_PL.
    relation!(
        PERFECT_IND_PASS_3_PL,
        [PERFECT_IND_MID_3_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_ACT_1_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ω")], rules {
        "" => [0 1085],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_1_DU, from PERFECT_SUBJ_ACT_1_SG. Few or no words have it: changed as PERFECT_SUBJ_ACT_2_SG is into PERFECT_SUBJ_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_DU, [PERFECT_SUBJ_ACT_1_SG], [("~ῃς", "~ητον")], rules {
        "" => [0 1085],
    } listed {}, true, Some((PERFECT_SUBJ_ACT_2_SG, PERFECT_SUBJ_ACT_2_DU))),
    // PERFECT_SUBJ_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ωμεν")], rules {
        "" => [0 1085],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ῃς")], rules {
        "" => [0 1085],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_DU, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_DU, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ητον")], rules {
        "" => [0 1083],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ητε")], rules {
        "" => [0 1085],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_3_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_3_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ῃ")], rules {
        "" => [0 1085],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_3_DU, from PERFECT_SUBJ_ACT_2_DU.
    relation!(
        PERFECT_SUBJ_ACT_3_DU,
        [PERFECT_SUBJ_ACT_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_ACT_3_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_3_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ωσῐ")], rules {
        "" => [0 1084],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_1_SG, from PERFECT_IND_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_1_SG, [PERFECT_IND_MID_1_SG], [("~αι", "~ένος ὦ")], rules {
        "" => [0 1124],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_1_DU, from PERFECT_SUBJ_MID_1_SG. Few or no words have it: changed as PERFECT_SUBJ_MID_2_SG is into PERFECT_SUBJ_MID_2_DU.
    relation!(PERFECT_SUBJ_MID_1_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ᾖς", "~ω ἦτον")], rules {
        "" => [0 1128],
    } listed {}, true, Some((PERFECT_SUBJ_MID_2_SG, PERFECT_SUBJ_MID_2_DU))),
    // PERFECT_SUBJ_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ὦμεν"), ("~ς", "~ς")], rules {
        "" => [0 1128, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖς")], rules {
        "" => [1 1128, 0 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω ἦτον"), ("~ς", "~ς")], rules {
        "" => [0 1128, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ἦτε"), ("~ς", "~ς")], rules {
        "" => [0 1128, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖ")], rules {
        "" => [1 1128, 0 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_3_DU, from PERFECT_SUBJ_MID_2_DU.
    relation!(
        PERFECT_SUBJ_MID_3_DU,
        [PERFECT_SUBJ_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_MID_3_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_3_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ὦσῐ"), ("~ς", "~ς")], rules {
        "" => [0 1128, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_PASS_1_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(
        PERFECT_SUBJ_PASS_1_SG,
        [PERFECT_SUBJ_MID_1_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_PASS_1_DU, from PERFECT_SUBJ_PASS_1_SG. Few or no words have it: changed as PERFECT_SUBJ_PASS_2_SG is into PERFECT_SUBJ_PASS_2_DU.
    relation!(PERFECT_SUBJ_PASS_1_DU, [PERFECT_SUBJ_PASS_1_SG], [("~ος ᾖς", "~ω ἦτον")], rules {
        "" => [0 1100],
    } listed {}, true, Some((PERFECT_SUBJ_PASS_2_SG, PERFECT_SUBJ_PASS_2_DU))),
    // PERFECT_SUBJ_PASS_1_PL, from PERFECT_SUBJ_MID_1_PL.
    relation!(
        PERFECT_SUBJ_PASS_1_PL,
        [PERFECT_SUBJ_MID_1_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_PASS_2_SG, from PERFECT_SUBJ_MID_2_SG.
    relation!(
        PERFECT_SUBJ_PASS_2_SG,
        [PERFECT_SUBJ_MID_2_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_PASS_2_DU, from PERFECT_SUBJ_MID_2_DU.
    relation!(
        PERFECT_SUBJ_PASS_2_DU,
        [PERFECT_SUBJ_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_PASS_2_PL, from PERFECT_SUBJ_MID_2_PL.
    relation!(
        PERFECT_SUBJ_PASS_2_PL,
        [PERFECT_SUBJ_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_PASS_3_SG, from PERFECT_SUBJ_MID_3_SG.
    relation!(
        PERFECT_SUBJ_PASS_3_SG,
        [PERFECT_SUBJ_MID_3_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_PASS_3_DU, from PERFECT_SUBJ_MID_2_DU.
    relation!(
        PERFECT_SUBJ_PASS_3_DU,
        [PERFECT_SUBJ_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_SUBJ_PASS_3_PL, from PERFECT_SUBJ_MID_3_PL.
    relation!(
        PERFECT_SUBJ_PASS_3_PL,
        [PERFECT_SUBJ_MID_3_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_OPT_ACT_1_SG, from PERFECT_SUBJ_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_1_SG, [PERFECT_SUBJ_ACT_1_SG], [("~ω", "~αιην"), ("~ω", "~οιμῐ")], rules {
        "" => [1 1083, 0 2],
        "τω" => [0 2, 1 1],
    } listed {
        0 => [
            "ἀμφεστω", "ἐγκᾰθεστω",
        ],
    }, true, None),
    // PERFECT_OPT_ACT_1_DU, from PERFECT_OPT_ACT_1_PL. Few or no words have it: changed as PERFECT_OPT_ACT_2_PL is into PERFECT_OPT_ACT_2_DU.
    relation!(PERFECT_OPT_ACT_1_DU, [PERFECT_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1085],
    } listed {}, true, Some((PERFECT_OPT_ACT_2_PL, PERFECT_OPT_ACT_2_DU))),
    // PERFECT_OPT_ACT_1_PL, from PERFECT_SUBJ_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_1_PL, [PERFECT_SUBJ_ACT_1_SG], [("~ω", "~αιμεν"), ("~ω", "~οιμεν")], rules {
        "" => [1 1083, 0 2],
        "τω" => [0 2, 1 1],
    } listed {
        0 => [
            "ἀμφεστω",
        ],
    }, true, None),
    // PERFECT_OPT_ACT_2_SG, from PERFECT_SUBJ_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_SG, [PERFECT_SUBJ_ACT_1_SG], [("~ω", "~αιης"), ("~ω", "~οις")], rules {
        "" => [1 1083, 0 2],
        "τω" => [0 2, 1 1],
    } listed {
        0 => [
            "ἀμφεστω", "ἐγκᾰθεστω",
        ],
    }, true, None),
    // PERFECT_OPT_ACT_2_DU, from PERFECT_SUBJ_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_DU, [PERFECT_SUBJ_ACT_1_SG], [("~ω", "~αιτον"), ("~ω", "~οιτον")], rules {
        "" => [1 1083, 0 2],
        "τω" => [0 2, 1 1],
    } listed {
        0 => [
            "ἀμφεστω",
        ],
    }, true, None),
    // PERFECT_OPT_ACT_2_PL, from PERFECT_SUBJ_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_PL, [PERFECT_SUBJ_ACT_1_SG], [("~ω", "~αιτε"), ("~ω", "~οιτε")], rules {
        "" => [1 1083, 0 2],
        "τω" => [0 2, 1 1],
    } listed {
        0 => [
            "ἀμφεστω",
        ],
    }, true, None),
    // PERFECT_OPT_ACT_3_SG, from PERFECT_SUBJ_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_SG, [PERFECT_SUBJ_ACT_1_SG], [("~ω", "~αιη"), ("~ω", "~οι")], rules {
        "" => [1 1083, 0 2],
        "τω" => [0 2, 1 1],
    } listed {
        0 => [
            "ἀμφεστω", "ἐγκᾰθεστω",
        ],
    }, true, None),
    // PERFECT_OPT_ACT_3_DU, from PERFECT_SUBJ_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_DU, [PERFECT_SUBJ_ACT_1_SG], [("~ω", "~αιτην"), ("~ω", "~οιτην")], rules {
        "" => [1 1082, 0 2],
        "τω" => [0 2, 1 1],
    } listed {
        0 => [
            "ἀμφεστω", "ἐγκᾰθεστω",
        ],
    }, true, None),
    // PERFECT_OPT_ACT_3_PL, from PERFECT_SUBJ_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_PL, [PERFECT_SUBJ_ACT_1_SG], [("~ω", "~αιεν"), ("~ω", "~οιεν")], rules {
        "" => [1 1083, 0 2],
        "τω" => [0 2, 1 1],
    } listed {
        0 => [
            "ἀμφεστω",
        ],
    }, true, None),
    // PERFECT_OPT_MID_1_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴην")], rules {
        "" => [1 1128, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_DU, from PERFECT_OPT_MID_1_SG. Few or no words have it: changed as PERFECT_OPT_MID_2_SG is into PERFECT_OPT_MID_2_DU.
    relation!(PERFECT_OPT_MID_1_DU, [PERFECT_OPT_MID_1_SG], [("~ος εἴης", "~ω εἴητον")], rules {
        "" => [0 1128],
    } listed {}, true, Some((PERFECT_OPT_MID_2_SG, PERFECT_OPT_MID_2_DU))),
    // PERFECT_OPT_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴημεν"), ("~ς", "~ς")], rules {
        "" => [0 1128, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴης")], rules {
        "" => [1 1128, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἴητον"), ("~ς", "~ς")], rules {
        "" => [0 1128, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴητε"), ("~ς", "~ς")], rules {
        "" => [0 1128, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴη")], rules {
        "" => [1 1128, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἰήτην"), ("~ς", "~ς")], rules {
        "" => [0 1128, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴησᾰν"), ("~ς", "~ς")], rules {
        "" => [0 1128, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_PASS_1_SG, from PERFECT_OPT_MID_1_SG.
    relation!(
        PERFECT_OPT_PASS_1_SG,
        [PERFECT_OPT_MID_1_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_OPT_PASS_1_DU, from PERFECT_OPT_PASS_1_SG. Few or no words have it: changed as PERFECT_OPT_PASS_2_SG is into PERFECT_OPT_PASS_2_DU.
    relation!(PERFECT_OPT_PASS_1_DU, [PERFECT_OPT_PASS_1_SG], [("~ος εἴης", "~ω εἴητον")], rules {
        "" => [0 1100],
    } listed {}, true, Some((PERFECT_OPT_PASS_2_SG, PERFECT_OPT_PASS_2_DU))),
    // PERFECT_OPT_PASS_1_PL, from PERFECT_OPT_MID_1_PL.
    relation!(
        PERFECT_OPT_PASS_1_PL,
        [PERFECT_OPT_MID_1_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_OPT_PASS_2_SG, from PERFECT_OPT_MID_2_SG.
    relation!(
        PERFECT_OPT_PASS_2_SG,
        [PERFECT_OPT_MID_2_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_OPT_PASS_2_DU, from PERFECT_OPT_MID_2_DU.
    relation!(
        PERFECT_OPT_PASS_2_DU,
        [PERFECT_OPT_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_OPT_PASS_2_PL, from PERFECT_OPT_MID_2_PL.
    relation!(
        PERFECT_OPT_PASS_2_PL,
        [PERFECT_OPT_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_OPT_PASS_3_SG, from PERFECT_OPT_MID_3_SG.
    relation!(
        PERFECT_OPT_PASS_3_SG,
        [PERFECT_OPT_MID_3_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_OPT_PASS_3_DU, from PERFECT_OPT_MID_3_DU.
    relation!(
        PERFECT_OPT_PASS_3_DU,
        [PERFECT_OPT_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_OPT_PASS_3_PL, from PERFECT_OPT_MID_3_PL.
    relation!(
        PERFECT_OPT_PASS_3_PL,
        [PERFECT_OPT_MID_3_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_ACT_2_SG, from PERFECT_IND_ACT_3_SG.
    relation!(
        PERFECT_IMPERATIVE_ACT_2_SG,
        [PERFECT_IND_ACT_3_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_ACT_2_DU, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_2_DU, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰτον"), ("~οιμῐ", "~ετον")], rules {
        "" => [1 1083, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1083],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_2_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_2_PL, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰτε"), ("~οιμῐ", "~ετε")], rules {
        "" => [1 1083, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1083],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_SG, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_3_SG, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰτω"), ("~οιμῐ", "~ετω")], rules {
        "" => [1 1083, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1083],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_DU, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_3_DU, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰτων"), ("~οιμῐ", "~ετων")], rules {
        "" => [1 1083, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1083],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_3_PL, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰντων"), ("~ιμῐ", "~ντων")], rules {
        "" => [1 1082, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1082],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_2_SG, from AORIST_IND_MID_2_SG.
    relation!(PERFECT_IMPERATIVE_MID_2_SG, [AORIST_IND_MID_2_SG], [("~νεπολεμησω", "~μπεπολεμησο"), ("~εβουλευσω", "~ῐβεβουλευσο"), ("~εκᾰλεσω", "~ᾰκεκλησο"), ("~ηνεγκω", "~ενηνεξο"), ("~ηνεγκω", "~ενηνεσο"), ("~γᾰγου", "~ξο"), ("~εβησω", "~ᾰβεβησο"), ("~εθηκω", "~ῐτεθεισο"), ("~ειλου", "~ῃρησο"), ("~ελῡσω", "~αλελῠσο"), ("~ελῡσω", "~ολελῠσο"), ("~ελῡσω", "~ᾰλελῠσο"), ("~λᾰβου", "~ιληψο"), ("~ει~ω", "~ᾰ~σο"), ("~λεξω", "~ιλεξο"), ("ἐ~ᾱνω", "με~ᾰνσο"), ("ἐ~ᾱνω", "πε~ᾰνσο"), ("ἐ~ῑνω", "κε~ῐσο"), ("ἐ~ῡνω", "με~ῠνσο"), ("ἐ~ῡνω", "πε~ῠνσο"), ("ἐ~ῡσω", "κε~ῠσο"), ("~εσω", "~ησο"), ("~εψω", "~ᾰψο"), ("~ηκω", "~εισο"), ("~ησω", "~ᾰσο"), ("~ιλω", "~λσο"), ("~κου", "~ξο"), ("~ῡνω", "~ῠψο"), ("ἐν~ω", "ἐμπ~ο"), ("~ξω", "~σο"), ("~ου", "~ησο"), ("~σω", "~ξο"), ("ἐ~ω", "~ο"), ("ἐ~ω", "βε~ο"), ("ἐ~ω", "γε~ο"), ("ἐ~ω", "δε~ο"), ("ἐ~ω", "κε~ο"), ("ἐ~ω", "λε~ο"), ("ἐ~ω", "με~ο"), ("ἐ~ω", "νε~ο"), ("ἐ~ω", "πε~ο"), ("ἐ~ω", "πε~σο"), ("ἐ~ω", "σε~ο"), ("ἐ~ω", "τε~ο"), ("ἠ~ω", "ἐλη~ο"), ("~ο", "~ο"), ("~ω", "~ο"), ("~ω", "~σο")], rules {
        "" => [46 338, 40 99, 36 81, 43 56, 37 50, 35 39, 38 26, 33 18, 30 11, 39 11, 42 10, 47 10, 34 8, 8 7, 12 7, 25 5, 13 4, 14 4, 19 4, 32 4, 2 3, 5 3, 7 3, 11 3, 17 3, 20 3, 23 3, 24 3, 26 3, 41 3, 0 2, 1 2, 3 2, 4 2, 6 2, 9 2, 10 2, 15 2, 16 2, 18 2, 21 2, 22 2, 27 2, 28 2, 29 2, 31 2, 44 2, 45 1],
        "υ" => [30 11, 8 7, 12 7, 5 3, 26 3],
        "βου" => [12 7],
        "γου" => [5 3],
        "κου" => [26 3],
        "λου" => [8 7],
        "χου" => [30 7],
        "κω" => [7 3, 23 3, 3 2, 4 2],
        "λω" => [25 5, 47 2, 13 1],
        "νω" => [19 4, 17 3, 41 3, 15 2, 16 2, 18 2, 27 2, 13 1, 47 1],
        "ᾱνω" => [15 2, 16 2],
        "ῑνω" => [17 3],
        "ῡνω" => [19 4, 18 2, 27 2],
        "ξω" => [46 32, 40 14, 35 7, 14 4, 43 3, 29 2, 38 2, 28 1, 36 1, 37 1, 39 1, 42 1, 44 1],
        "εξω" => [14 4, 40 2, 35 1, 46 1],
        "ρξω" => [46 9],
        "ρω" => [47 7, 13 2],
        "σω" => [46 289, 40 83, 36 75, 43 50, 37 49, 35 31, 38 24, 33 15, 39 10, 42 8, 34 6, 32 4, 2 3, 11 3, 20 3, 24 3, 0 2, 1 2, 6 2, 9 2, 10 2, 21 2, 31 2, 28 1, 44 1],
        "εσω" => [46 5, 2 3, 21 2, 36 1, 43 1],
        "βησω" => [6 2, 31 1, 40 1, 42 1],
        "ῳκησω" => [46 7],
        "εμησω" => [0 2, 40 1, 46 1],
        "ἐνοησω" => [39 2],
        "στησω" => [24 3, 46 2, 40 1],
        "υλευσω" => [1 2, 33 1, 35 1],
        "ῡσω" => [46 4, 11 3, 20 3, 9 2, 10 2, 43 2, 35 1, 36 1],
        "ψω" => [46 17, 36 5, 33 3, 43 3, 22 2, 34 2, 40 2, 35 1, 42 1],
    } listed {
        35 => [
            "ἐδειξω", "ἐδῠνησω",
        ],
        46 => [
            "ἐπεσκεψω", "ἠγωνῐσω",
        ],
    }, false, None),
    // PERFECT_IMPERATIVE_MID_2_DU, from PERFECT_IND_MID_2_DU.
    relation!(
        PERFECT_IMPERATIVE_MID_2_DU,
        [PERFECT_IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_MID_2_PL, from PERFECT_IND_MID_2_PL.
    relation!(
        PERFECT_IMPERATIVE_MID_2_PL,
        [PERFECT_IND_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_MID_3_SG, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IMPERATIVE_MID_3_SG, [PERFECT_IND_MID_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1129],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_3_DU, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IMPERATIVE_MID_3_DU, [PERFECT_IND_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1129],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_3_PL, from PERFECT_IMPERATIVE_MID_3_DU.
    relation!(
        PERFECT_IMPERATIVE_MID_3_PL,
        [PERFECT_IMPERATIVE_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_PASS_2_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(
        PERFECT_IMPERATIVE_PASS_2_SG,
        [PERFECT_IMPERATIVE_MID_2_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_PASS_2_DU, from PERFECT_IND_MID_2_DU.
    relation!(
        PERFECT_IMPERATIVE_PASS_2_DU,
        [PERFECT_IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_PASS_2_PL, from PERFECT_IND_MID_2_PL.
    relation!(
        PERFECT_IMPERATIVE_PASS_2_PL,
        [PERFECT_IND_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_PASS_3_SG, from PERFECT_IMPERATIVE_MID_3_SG.
    relation!(
        PERFECT_IMPERATIVE_PASS_3_SG,
        [PERFECT_IMPERATIVE_MID_3_SG],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_PASS_3_DU, from PERFECT_IMPERATIVE_MID_3_DU.
    relation!(
        PERFECT_IMPERATIVE_PASS_3_DU,
        [PERFECT_IMPERATIVE_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // PERFECT_IMPERATIVE_PASS_3_PL, from PERFECT_IMPERATIVE_MID_3_DU.
    relation!(
        PERFECT_IMPERATIVE_PASS_3_PL,
        [PERFECT_IMPERATIVE_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // PLUPERFECT_ACT_1_SG, from PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_1_SG, [PLUPERFECT_ACT_2_DU], [("~τον", "~ιν")], rules {
        "" => [0 690],
    } listed {}, true, None),
    // PLUPERFECT_ACT_1_DU, from PLUPERFECT_ACT_1_SG. Few or no words have it: changed as PLUPERFECT_ACT_2_SG is into PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_1_DU, [PLUPERFECT_ACT_1_SG], [("~ις", "~τον")], rules {
        "" => [0 690],
    } listed {}, true, Some((PLUPERFECT_ACT_2_SG, PLUPERFECT_ACT_2_DU))),
    // PLUPERFECT_ACT_1_PL, from PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_1_PL, [PLUPERFECT_ACT_2_DU], [("~τον", "~μεν")], rules {
        "" => [0 690],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_SG, from PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_2_SG, [PLUPERFECT_ACT_2_DU], [("~τον", "~ις")], rules {
        "" => [0 690],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_DU, from PERFECT_IMPERATIVE_ACT_2_DU.
    relation!(PLUPERFECT_ACT_2_DU, [PERFECT_IMPERATIVE_ACT_2_DU], [("~ᾰκεκληκετον", "~εκεκληκετον"), ("~αλελῠκετον", "~ελελῠκετον"), ("~ᾰλελῠκετον", "~ελελῠκετον"), ("~στηκετον", "~ιστηκετον"), ("~ᾰκετον", "~ηκετον"), ("~κετον", "ἐ~ετον"), ("δῐᾰ~", "δῐε~"), ("ἀπο~", "ἀπε~"), ("ἐπῐ~", "ἐπε~"), ("ἑπῐ~", "ἑπε~"), ("~γ~", "~νε~"), ("κε~", "ἐ~"), ("με~", "ἐ~"), ("πε~", "ἐ~"), ("ἐκ~", "ἐκε~"), ("ἐο~", "ἐω~"), ("~", "~"), ("~", "ἐ‹~"), ("~", "ἑ~")], rules {
        "" => [17 326, 16 279, 13 5, 4 4, 11 4, 6 3, 7 3, 0 2, 1 2, 2 2, 3 2, 5 2, 8 2, 9 2, 10 2, 12 2, 14 2, 15 2, 18 2],
        "υκετον" => [17 27, 16 2, 5 1, 9 1],
        "ᾰκετον" => [16 30, 17 21, 13 5, 4 4, 11 4, 12 2],
        "ῐκετον" => [16 52, 17 41],
        "λῠκετον" => [17 3, 1 2, 2 2, 6 1, 7 1, 9 1],
    } listed {
        10 => [
            "σῠγκεκληκετον",
        ],
        16 => [
            "δῐειλοχετον", "δῐῃρηκετον", "εἰλοχετον", "εἱλκῠκετον", "κεκρεμᾰκετον", "κεκᾰλῠφετον",
            "κᾰθεωρᾱκετον", "οἰχωκετον", "προσειληφετον", "ἀνεῳχετον", "ἐδηδοκετον", "ἐζευχετον",
            "ἐζωκετον", "ἐληλῠθετον", "ἐπειληφετον", "ἐρραγκετον", "ἐσβηκετον", "ἐστρωκετον",
            "ἐφωρμηκετον", "ἠρεικετον", "ὀρωρετον", "ὑπειληφετον", "ὑφᾰγκετον", "ὑφῃρηκετον",
            "ὠμορχετον", "ὠργηκετον", "ὡρμηκετον",
        ],
        17 => [
            "κεκαθαρκετον", "κεκευθετον", "κεκλοφετον", "κεκονετον", "κεχᾰλᾰσετον", "κεχῠκετον",
            "μεμῐχετον", "μεμῡκετον", "πεπαιχετον", "πεπετᾰκετον", "πεπηχετον", "πεπληκετον",
            "πεπλᾰκετον", "πεπορδετον", "πεφῡκετον", "ἐκτεθεικετον",
        ],
        18 => [
            "μεμηνῡκετον",
        ],
    }, false, None),
    // PLUPERFECT_ACT_2_PL, from PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_2_PL, [PLUPERFECT_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 690],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_SG, from PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_3_SG, [PLUPERFECT_ACT_2_DU], [("~τον", "~ι")], rules {
        "" => [0 690],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_DU, from PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_3_DU, [PLUPERFECT_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 690],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_PL, from PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_3_PL, [PLUPERFECT_ACT_2_DU], [("~τον", "~σᾰν")], rules {
        "" => [0 690],
    } listed {}, true, None),
    // PLUPERFECT_MID_1_SG, from PLUPERFECT_MID_3_SG.
    relation!(PLUPERFECT_MID_1_SG, [PLUPERFECT_MID_3_SG], [("~κτο", "~γμην"), ("~ντο", "~σμην"), ("~πτο", "~μην"), ("~πτο", "~μμην"), ("~το", "~μην")], rules {
        "" => [4 623, 0 43, 3 36, 1 9, 2 4],
        "ητο" => [4 255],
        "κτο" => [0 43],
        "ντο" => [1 9],
        "πτο" => [3 36, 2 4],
        "στο" => [4 197],
        "υτο" => [4 33],
        "ωτο" => [4 59],
    } listed {
        2 => [
            "ἐπεφορπτο",
        ],
    }, true, None),
    // PLUPERFECT_MID_1_DU, from PLUPERFECT_MID_1_PL. Few or no words have it: changed as PLUPERFECT_MID_2_PL is into PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_1_DU, [PLUPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 715],
    } listed {}, true, Some((PLUPERFECT_MID_2_PL, PLUPERFECT_MID_2_DU))),
    // PLUPERFECT_MID_1_PL, from PLUPERFECT_MID_1_SG.
    relation!(PLUPERFECT_MID_1_PL, [PLUPERFECT_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 715],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_SG, from PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_MID_2_SG, [PLUPERFECT_ACT_2_DU], [("~ᾰτηκετον", "~ατησο"), ("~οιπετον", "~ειψο"), ("~γκετον", "~νσο"), ("~ονετον", "~ενησο"), ("~οφετον", "~αψο"), ("~οχετον", "~εξο"), ("~θετον", "~σο"), ("~κετον", "~ξο"), ("~κετον", "~σο"), ("~φετον", "~ψο"), ("~χετον", "~ξο"), ("~ετον", "~ο"), ("~ετον", "~σο"), ("~τον", "~σο")], rules {
        "" => [8 514, 9 17, 10 17, 5 4, 7 4, 1 3, 3 3, 0 2, 2 2, 4 2, 6 2, 11 2, 12 2, 13 2],
        "θετον" => [6 2],
        "κετον" => [8 514, 7 4, 0 2, 2 2],
        "γκετον" => [2 2],
        "ᾰτηκετον" => [0 2, 8 1],
        "νετον" => [3 3, 12 1],
        "πετον" => [1 3],
        "ρετον" => [13 2],
        "σετον" => [11 2],
        "φετον" => [9 17, 4 2],
        "χετον" => [10 17, 5 4],
    } listed {
        2 => [
            "ὑφᾰγκετον",
        ],
        4 => [
            "πᾰρεξετετροφετον",
        ],
        5 => [
            "δῐειλοχετον", "εἰλοχετον", "ἐνηνοχετον", "ἐπενηνοχετον",
        ],
        7 => [
            "ἐκεκαρκετον", "ἐπεφῠλᾰκετον", "ἐτετηκετον",
        ],
        12 => [
            "ἐτετρᾰγῳδηετον",
        ],
    }, true, None),
    // PLUPERFECT_MID_2_DU, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_2_DU, [PLUPERFECT_MID_2_SG], [("~ξο", "~χθον"), ("~σο", "~θον"), ("~ψο", "~φθον"), ("~ο", "~θον")], rules {
        "" => [3 611, 0 43, 2 40, 1 20],
        "ξο" => [0 43],
        "σο" => [3 611, 1 20],
        "ησο" => [3 259],
        "λσο" => [1 3],
        "νσο" => [1 8],
        "ρσο" => [1 9],
        "ῐσο" => [3 104],
        "ψο" => [2 40],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_PL, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_2_PL, [PLUPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 715],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_SG, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_SG, [PLUPERFECT_MID_2_SG], [("~ξο", "~κτο"), ("~σο", "~το"), ("~ψο", "~πτο"), ("~ο", "~το")], rules {
        "" => [1 434, 3 197, 0 43, 2 40],
        "ξο" => [0 43],
        "σο" => [1 434, 3 197],
        "ησο" => [1 255, 3 4],
        "λησο" => [1 24, 3 4],
        "ευσο" => [1 29, 3 2],
        "ωσο" => [1 59, 3 2],
        "ᾰσο" => [3 60, 1 8],
        "ῐσο" => [3 101, 1 3],
        "ψο" => [2 40],
    } listed {
        1 => [
            "ἐρρᾰσο", "ἐσπᾰσο",
        ],
        3 => [
            "εἱλκῠσο", "εὐηγγελισο", "κεκῠλῑσο", "περιεκεκλεισο", "συνετεθραυσο", "ἀπετεθραυσο",
            "ἐγνωσο", "ἐδεδοξασο", "ἐλελησο", "ἐπελελησο", "ἐπεπλησο", "ἐπεπῠσο", "ἐσχασο", "ἠνῠσο",
            "ὀμωμοσο", "ᾐδεσο",
        ],
    }, true, None),
    // PLUPERFECT_MID_3_DU, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_3_DU, [PLUPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 715],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_PL, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_PL, [PLUPERFECT_MID_2_SG], [("~ξο", "~γᾰτο"), ("~ξο", "~κᾰτο"), ("~ξο", "~χᾰτο"), ("~σο", "~δᾰτο"), ("~σο", "~θᾰτο"), ("~σο", "~ντο"), ("~σο", "~τᾰτο"), ("~σο", "~ᾰτο"), ("~ψο", "~βᾰτο"), ("~ψο", "~πᾰτο"), ("~ψο", "~φᾰτο"), ("~ο", "~ᾰτο")], rules {
        "" => [5 414, 3 147, 11 45, 7 20, 0 19, 9 18, 10 18, 2 17, 1 7, 8 4, 4 2, 6 2],
        "ξο" => [0 19, 2 17, 1 7],
        "σο" => [5 414, 3 147, 11 45, 7 20, 4 2, 6 2],
        "εσο" => [5 5, 11 4],
        "ησο" => [5 255, 4 2, 11 2],
        "λελησο" => [4 2, 11 1],
        "ισο" => [5 7, 11 5, 3 1],
        "λσο" => [7 3],
        "νσο" => [7 8],
        "ρσο" => [7 9],
        "υσο" => [5 33, 11 6, 3 1],
        "ωσο" => [5 59, 11 2],
        "ᾰσο" => [3 49, 11 10, 5 8],
        "ῐσο" => [3 92, 11 9, 5 3],
        "ῠσο" => [5 21, 6 2, 11 2, 3 1],
        "ψο" => [9 18, 10 18, 8 4],
    } listed {
        1 => [
            "ἐδεδειξο", "ἐδεδηξο", "ἐκεκαρξο", "ἐπεφῠλᾰξο", "ἐτετεξο", "ἐτετηξο",
        ],
        2 => [
            "εἰληξο", "ἀνεῳξο", "ἀπηυξο", "ἐδεδοξο", "ἐξεδεδιωξο", "ἐπενηνεξο", "ἐπτῠξο",
            "ἐτετευξο", "ὑπηρξο",
        ],
        4 => [
            "ἐλελησο",
        ],
        5 => [
            "ἐρρᾰσο", "ἐσπᾰσο",
        ],
        6 => [
            "ἠνῠσο",
        ],
        8 => [
            "ἐπεφορψο", "ὑπειληψο",
        ],
        9 => [
            "ἐτετῠψο",
        ],
        10 => [
            "εἰληψο", "κεκᾰλῠψο", "προσειληψο", "πᾰρεξετετραψο", "ἀμφῐκεκᾰλῠψο", "ἀπεκεκαλυψο",
            "ἐπειληψο", "ἐτετῠψο",
        ],
        11 => [
            "εμεμερῐσο", "εἱλκῠσο", "εὐηγγελισο", "κεκρεμᾰσο", "κεκῠλῑσο", "κᾰτηνᾰγκᾰσο",
            "κᾰτῃκῐσο", "πεπᾰσο", "περιεκεκλεισο", "συνετεθραυσο", "ἀπετεθραυσο", "ἐγνωσο",
            "ἐδεδοξασο", "ἐξῡπνῐσο", "ἐπελελησο", "ἐπεπλησο", "ἐπεπῠσο", "ἐστοχᾰσο", "ἐσχασο",
            "ἡτοιμᾰσο", "ὀμωμοσο", "ᾐδεσο",
        ],
    }, true, None),
    // PLUPERFECT_PASS_1_SG, from PLUPERFECT_MID_1_SG.
    relation!(
        PLUPERFECT_PASS_1_SG,
        [PLUPERFECT_MID_1_SG],
        [],
        none,
        true,
        None
    ),
    // PLUPERFECT_PASS_1_DU, from PLUPERFECT_PASS_1_PL. Few or no words have it: changed as PLUPERFECT_PASS_2_PL is into PLUPERFECT_PASS_2_DU.
    relation!(PLUPERFECT_PASS_1_DU, [PLUPERFECT_PASS_1_PL], [("~ε", "~ον")], rules {
        "" => [0 703],
    } listed {}, true, Some((PLUPERFECT_PASS_2_PL, PLUPERFECT_PASS_2_DU))),
    // PLUPERFECT_PASS_1_PL, from PLUPERFECT_MID_1_PL.
    relation!(
        PLUPERFECT_PASS_1_PL,
        [PLUPERFECT_MID_1_PL],
        [],
        none,
        true,
        None
    ),
    // PLUPERFECT_PASS_2_SG, from PLUPERFECT_MID_2_SG.
    relation!(
        PLUPERFECT_PASS_2_SG,
        [PLUPERFECT_MID_2_SG],
        [],
        none,
        true,
        None
    ),
    // PLUPERFECT_PASS_2_DU, from PLUPERFECT_MID_2_DU.
    relation!(
        PLUPERFECT_PASS_2_DU,
        [PLUPERFECT_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // PLUPERFECT_PASS_2_PL, from PLUPERFECT_MID_2_PL.
    relation!(
        PLUPERFECT_PASS_2_PL,
        [PLUPERFECT_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // PLUPERFECT_PASS_3_SG, from PLUPERFECT_MID_3_SG.
    relation!(
        PLUPERFECT_PASS_3_SG,
        [PLUPERFECT_MID_3_SG],
        [],
        none,
        true,
        None
    ),
    // PLUPERFECT_PASS_3_DU, from PLUPERFECT_MID_3_DU.
    relation!(
        PLUPERFECT_PASS_3_DU,
        [PLUPERFECT_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // PLUPERFECT_PASS_3_PL, from PLUPERFECT_MID_3_PL.
    relation!(
        PLUPERFECT_PASS_3_PL,
        [PLUPERFECT_MID_3_PL],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_ACT_1_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_ACT_1_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ω")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_ACT_1_DU, from FUTURE_PERFECT_IND_ACT_1_SG. Few or no words have it: changed as FUTURE_PERFECT_IND_ACT_2_SG is into FUTURE_PERFECT_IND_ACT_2_DU.
    relation!(FUTURE_PERFECT_IND_ACT_1_DU, [FUTURE_PERFECT_IND_ACT_1_SG], [("~ις", "~τον")], rules {
        "" => [0 7],
    } listed {}, true, Some((FUTURE_PERFECT_IND_ACT_2_SG, FUTURE_PERFECT_IND_ACT_2_DU))),
    // FUTURE_PERFECT_IND_ACT_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_ACT_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~αι", "~εν")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_ACT_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_ACT_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εις")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_ACT_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_ACT_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ετον")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_ACT_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_ACT_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ετε")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_ACT_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_ACT_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ει")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_ACT_3_DU, from FUTURE_PERFECT_IND_ACT_2_DU.
    relation!(
        FUTURE_PERFECT_IND_ACT_3_DU,
        [FUTURE_PERFECT_IND_ACT_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_ACT_3_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_ACT_3_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~υσῐ")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_1_SG, from PERFECT_IND_MID_2_SG.
    relation!(FUTURE_PERFECT_IND_MID_1_SG, [PERFECT_IND_MID_2_SG], [("~ᾰσαι", "~ηξομαι"), ("~ᾰσαι", "~ησομαι"), ("~ῠσαι", "~υφομαι"), ("~ῠσαι", "~ῡσομαι"), ("~αι", "~ομαι")], rules {
        "" => [4 42, 3 8, 0 5, 1 2, 2 2],
        "ησαι" => [4 22],
        "ᾰσαι" => [0 5, 4 3, 1 2],
        "ῠσαι" => [3 8, 2 2],
    } listed {
        0 => [
            "ἑστᾰσαι",
        ],
        1 => [
            "πεφᾰσαι",
        ],
    }, false, None),
    // FUTURE_PERFECT_IND_MID_1_DU, from FUTURE_PERFECT_IND_MID_1_SG. Few or no words have it: changed as FUTURE_PERFECT_IND_MID_2_SG is into FUTURE_PERFECT_IND_MID_2_DU.
    relation!(FUTURE_PERFECT_IND_MID_1_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 75],
    } listed {}, true, Some((FUTURE_PERFECT_IND_MID_2_SG, FUTURE_PERFECT_IND_MID_2_DU))),
    // FUTURE_PERFECT_IND_MID_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ῃ")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εσθον")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εσθε")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εται")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_3_DU, from FUTURE_PERFECT_IND_MID_2_DU.
    relation!(
        FUTURE_PERFECT_IND_MID_3_DU,
        [FUTURE_PERFECT_IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_MID_3_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_3_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~νται")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_PASS_1_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(
        FUTURE_PERFECT_IND_PASS_1_SG,
        [FUTURE_PERFECT_IND_MID_1_SG],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_PASS_1_DU, from FUTURE_PERFECT_IND_PASS_1_SG. Few or no words have it: changed as FUTURE_PERFECT_IND_PASS_2_SG is into FUTURE_PERFECT_IND_PASS_2_DU.
    relation!(FUTURE_PERFECT_IND_PASS_1_DU, [FUTURE_PERFECT_IND_PASS_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 72],
    } listed {}, true, Some((FUTURE_PERFECT_IND_PASS_2_SG, FUTURE_PERFECT_IND_PASS_2_DU))),
    // FUTURE_PERFECT_IND_PASS_1_PL, from FUTURE_PERFECT_IND_MID_1_PL.
    relation!(
        FUTURE_PERFECT_IND_PASS_1_PL,
        [FUTURE_PERFECT_IND_MID_1_PL],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_PASS_2_SG, from FUTURE_PERFECT_IND_MID_2_SG.
    relation!(
        FUTURE_PERFECT_IND_PASS_2_SG,
        [FUTURE_PERFECT_IND_MID_2_SG],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_PASS_2_DU, from FUTURE_PERFECT_IND_MID_2_DU.
    relation!(
        FUTURE_PERFECT_IND_PASS_2_DU,
        [FUTURE_PERFECT_IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_PASS_2_PL, from FUTURE_PERFECT_IND_MID_2_PL.
    relation!(
        FUTURE_PERFECT_IND_PASS_2_PL,
        [FUTURE_PERFECT_IND_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_PASS_3_SG, from FUTURE_PERFECT_IND_MID_3_SG.
    relation!(
        FUTURE_PERFECT_IND_PASS_3_SG,
        [FUTURE_PERFECT_IND_MID_3_SG],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_PASS_3_DU, from FUTURE_PERFECT_IND_MID_2_DU.
    relation!(
        FUTURE_PERFECT_IND_PASS_3_DU,
        [FUTURE_PERFECT_IND_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_IND_PASS_3_PL, from FUTURE_PERFECT_IND_MID_3_PL.
    relation!(
        FUTURE_PERFECT_IND_PASS_3_PL,
        [FUTURE_PERFECT_IND_MID_3_PL],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_OPT_ACT_1_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_ACT_1_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιμῐ")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_ACT_1_DU, from FUTURE_PERFECT_OPT_ACT_1_SG. Few or no words have it: changed as FUTURE_PERFECT_OPT_ACT_2_SG is into FUTURE_PERFECT_OPT_ACT_2_DU.
    relation!(FUTURE_PERFECT_OPT_ACT_1_DU, [FUTURE_PERFECT_OPT_ACT_1_SG], [("~ς", "~τον")], rules {
        "" => [0 7],
    } listed {}, true, Some((FUTURE_PERFECT_OPT_ACT_2_SG, FUTURE_PERFECT_OPT_ACT_2_DU))),
    // FUTURE_PERFECT_OPT_ACT_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_ACT_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιμεν")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_ACT_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_ACT_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ις")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_ACT_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_ACT_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιτον")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_ACT_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_ACT_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιτε")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_ACT_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_ACT_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ι")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_ACT_3_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_ACT_3_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιτην")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_ACT_3_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_ACT_3_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιεν")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_1_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_1_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιμην")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_1_DU, from FUTURE_PERFECT_OPT_MID_1_SG. Few or no words have it: changed as FUTURE_PERFECT_OPT_MID_2_SG is into FUTURE_PERFECT_OPT_MID_2_DU.
    relation!(FUTURE_PERFECT_OPT_MID_1_DU, [FUTURE_PERFECT_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 75],
    } listed {}, true, Some((FUTURE_PERFECT_OPT_MID_2_SG, FUTURE_PERFECT_OPT_MID_2_DU))),
    // FUTURE_PERFECT_OPT_MID_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιμεθᾰ")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιο")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθον")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθε")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιτο")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθην")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιντο")], rules {
        "" => [0 75],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_PASS_1_SG, from FUTURE_PERFECT_OPT_MID_1_SG.
    relation!(
        FUTURE_PERFECT_OPT_PASS_1_SG,
        [FUTURE_PERFECT_OPT_MID_1_SG],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_OPT_PASS_1_DU, from FUTURE_PERFECT_OPT_PASS_1_SG. Few or no words have it: changed as FUTURE_PERFECT_OPT_PASS_2_SG is into FUTURE_PERFECT_OPT_PASS_2_DU.
    relation!(FUTURE_PERFECT_OPT_PASS_1_DU, [FUTURE_PERFECT_OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 72],
    } listed {}, true, Some((FUTURE_PERFECT_OPT_PASS_2_SG, FUTURE_PERFECT_OPT_PASS_2_DU))),
    // FUTURE_PERFECT_OPT_PASS_1_PL, from FUTURE_PERFECT_OPT_MID_1_PL.
    relation!(
        FUTURE_PERFECT_OPT_PASS_1_PL,
        [FUTURE_PERFECT_OPT_MID_1_PL],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_OPT_PASS_2_SG, from FUTURE_PERFECT_OPT_MID_2_SG.
    relation!(
        FUTURE_PERFECT_OPT_PASS_2_SG,
        [FUTURE_PERFECT_OPT_MID_2_SG],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_OPT_PASS_2_DU, from FUTURE_PERFECT_OPT_MID_2_DU.
    relation!(
        FUTURE_PERFECT_OPT_PASS_2_DU,
        [FUTURE_PERFECT_OPT_MID_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_OPT_PASS_2_PL, from FUTURE_PERFECT_OPT_MID_2_PL.
    relation!(
        FUTURE_PERFECT_OPT_PASS_2_PL,
        [FUTURE_PERFECT_OPT_MID_2_PL],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_OPT_PASS_3_SG, from FUTURE_PERFECT_OPT_MID_3_SG.
    relation!(
        FUTURE_PERFECT_OPT_PASS_3_SG,
        [FUTURE_PERFECT_OPT_MID_3_SG],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_OPT_PASS_3_DU, from FUTURE_PERFECT_OPT_MID_3_DU.
    relation!(
        FUTURE_PERFECT_OPT_PASS_3_DU,
        [FUTURE_PERFECT_OPT_MID_3_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_PERFECT_OPT_PASS_3_PL, from FUTURE_PERFECT_OPT_MID_3_PL.
    relation!(
        FUTURE_PERFECT_OPT_PASS_3_PL,
        [FUTURE_PERFECT_OPT_MID_3_PL],
        [],
        none,
        true,
        None
    ),
    // INFINITIVE_PRES_ACT, from SUBJ_ACT_3_SG.
    relation!(INFINITIVE_PRES_ACT, [SUBJ_ACT_3_SG], [("~ι", "~υν"), ("~ᾳ", "~ᾱν"), ("~ῃ", "~ειν"), ("~ῃ", "~ειναι"), ("~ῃ", "~εναι"), ("~ῃ", "~ην"), ("~ῃ", "~ιν"), ("~ῃ", "~ναι"), ("~ῃ", "~ᾰναι"), ("~ῳ", "~οναι")], rules {
        "" => [2 1453, 1 114, 0 99, 7 36, 8 26, 4 25, 5 12, 6 10, 3 7, 9 4],
        "ι" => [0 99],
        "οι" => [0 99],
        "ᾳ" => [1 114],
        "ῃ" => [2 1453, 7 36, 8 26, 4 25, 5 12, 6 10, 3 7],
        "γῃ" => [2 87],
        "εῃ" => [2 17, 6 10],
        "ζῃ" => [2 279, 5 3],
        "θῃ" => [2 39, 4 9],
        "ῐθῃ" => [4 7],
        "νῃ" => [2 184, 8 3, 3 2, 5 1],
        "γρῃ" => [5 2, 2 1],
        "σῃ" => [2 59],
        "τῃ" => [2 99, 8 20, 3 1],
        "πτῃ" => [2 43],
        "στῃ" => [8 20, 2 8],
        "υῃ" => [2 112],
        "χῃ" => [2 63],
        "ψῃ" => [2 3, 5 2],
        "ϊῃ" => [4 2, 2 1],
        "ῐῃ" => [2 5, 4 5],
        "ῑῃ" => [4 7, 2 6],
        "ῠῃ" => [7 36, 2 22],
        "νῠῃ" => [7 34, 2 6],
        "ῳ" => [9 4],
    } listed {
        3 => [
            "σῠνῃ",
        ],
        4 => [
            "διατιθῃ", "προειδῃ", "προϊῃ", "ἀπῐῃ", "ἐκτιθῃ", "ἐνῑῃ", "ἱῃ",
        ],
        5 => [
            "πεινῃ",
        ],
    }, true, None),
    // INFINITIVE_PRES_MID, from IND_MID_2_DU.
    relation!(INFINITIVE_PRES_MID, [IND_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1746],
    } listed {}, true, None),
    // INFINITIVE_PRES_PASS, from INFINITIVE_PRES_MID.
    relation!(
        INFINITIVE_PRES_PASS,
        [INFINITIVE_PRES_MID],
        [],
        none,
        true,
        None
    ),
    // INFINITIVE_FUT_ACT, from AORIST_SUBJ_ACT_3_SG.
    relation!(INFINITIVE_FUT_ACT, [AORIST_SUBJ_ACT_3_SG], [("~ενεγκῃ", "~οισειν"), ("~τᾰσχῃ", "~θεξειν"), ("~ῐκησῃ", "~ιῐησειν"), ("~γᾰγῃ", "~ξειν"), ("~κυσῃ", "~ξειν"), ("~αρῃ", "~ᾰρειν"), ("~ελῃ", "~αιρησειν"), ("~εσῃ", "~ησειν"), ("~η~ῃ", "~ε~ειν"), ("~η~ῃ", "~ᾰ~ειν"), ("~ησῃ", "~ᾱσειν"), ("~ιλῃ", "~λειν"), ("~ινῃ", "~νειν"), ("~ιπῃ", "~ρειν"), ("~ιρῃ", "~ρειν"), ("~οσῃ", "~ειν"), ("~σχῃ", "~εξειν"), ("~ᾰ~ῃ", "~α~ειν"), ("~ᾰσῃ", "~ειν"), ("~ᾱνῃ", "~ανειν"), ("~ᾱνῃ", "~ᾰνειν"), ("~ῐπῃ", "~ειψειν"), ("~ῐσῃ", "~ιειν"), ("~ῑνῃ", "~ῐνειν"), ("~ῠ~ῃ", "~υ~ειν"), ("~ῡ~ῃ", "~ῠ~ειν"), ("~θῃ", "~σειν"), ("~κῃ", "~σειν"), ("~σῃ", "~ειν"), ("~σῃ", "~θησειν"), ("~σῃ", "~ιν"), ("ἐ~ῃ", "~ειν"), ("~ῃ", "~ειν"), ("~ῃ", "~ησειν"), ("~ῃ", "~σειν"), ("~ῳ", "~ωσειν")], rules {
        "" => [32 915, 28 115, 33 22, 25 19, 0 10, 3 8, 9 8, 30 8, 11 7, 14 7, 20 7, 6 5, 13 5, 19 5, 27 5, 35 5, 10 4, 18 4, 7 3, 21 3, 29 3, 31 3, 1 2, 2 2, 4 2, 5 2, 8 2, 12 2, 15 2, 16 2, 17 2, 22 2, 23 2, 24 2, 26 2, 34 2],
        "γῃ" => [3 8],
        "θῃ" => [33 4, 26 2],
        "κῃ" => [0 10, 27 5],
        "γκῃ" => [0 10],
        "ηκῃ" => [27 5],
        "λῃ" => [11 7, 32 6, 6 5, 9 2, 8 1],
        "ελῃ" => [6 5, 32 3],
        "ιλῃ" => [11 7],
        "νῃ" => [25 17, 32 14, 20 7, 9 5, 19 5, 33 3, 12 2, 23 2],
        "ανῃ" => [32 4],
        "ηνῃ" => [9 5],
        "ινῃ" => [12 2],
        "ᾱνῃ" => [20 7, 19 5],
        "ῑνῃ" => [23 2],
        "ῡνῃ" => [25 17, 32 4],
        "ξῃ" => [32 114, 17 1, 24 1, 31 1, 33 1],
        "πῃ" => [13 5, 21 3, 33 1],
        "ιπῃ" => [13 5],
        "ρῃ" => [14 7, 32 5, 33 4, 5 2, 25 1],
        "ιρῃ" => [14 7],
        "υρῃ" => [33 3],
        "σῃ" => [32 701, 28 115, 30 8, 10 4, 18 4, 7 3, 29 3, 2 2, 4 2, 15 2, 22 2, 31 2, 8 1, 17 1, 24 1, 25 1, 34 1],
        "εσῃ" => [32 19, 30 8, 7 3, 28 1],
        "ησῃ" => [32 354, 10 4, 2 2, 8 1, 28 1, 31 1],
        "ῐκησῃ" => [2 2, 32 2],
        "τησῃ" => [32 50, 10 4],
        "λισῃ" => [28 3],
        "οσῃ" => [15 2, 32 2, 24 1],
        "υσῃ" => [32 87, 4 2, 31 1],
        "κυσῃ" => [4 2],
        "ωσῃ" => [32 83, 29 2, 28 1],
        "ϊσῃ" => [28 3],
        "ᾰσῃ" => [32 70, 18 4, 17 1, 28 1, 34 1],
        "ῐσῃ" => [28 101, 32 11, 22 2],
        "τῃ" => [33 5],
        "χῃ" => [1 2, 16 2],
        "ψῃ" => [32 70],
        "ῳ" => [35 5],
    } listed {
        9 => [
            "ψηλῃ", "ἰηλῃ",
        ],
        30 => [
            "λεσῃ", "ὀλεσῃ",
        ],
        32 => [
            "ἐκχεῃ", "ἐᾱσῃ",
        ],
        33 => [
            "ἐκθῃ",
        ],
    }, false, None),
    // INFINITIVE_FUT_MID, from FUTURE_IND_MID_2_DU.
    relation!(INFINITIVE_FUT_MID, [FUTURE_IND_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1464],
    } listed {}, true, None),
    // INFINITIVE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(INFINITIVE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθαι")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // INFINITIVE_AOR_ACT, from PARTICIPLE_AOR_ACT.
    relation!(INFINITIVE_AOR_ACT, [PARTICIPLE_AOR_ACT], [("~α~ᾱς", "~ᾱ~αι"), ("~ι~ᾱς", "~ῑ~αι"), ("~υ~ᾱς", "~ῡ~αι"), ("~ους", "~ωναι"), ("~ων", "~ειν"), ("~ᾱς", "~αι"), ("~ᾱς", "~ηναι"), ("ᾱς~", "αι~"), ("~ς", "~ναι")], rules {
        "" => [5 1286, 4 135, 0 20, 8 17, 1 14, 6 9, 2 8, 3 6, 7 2],
        "ν" => [4 135],
        "ων" => [4 135],
        "ς" => [5 1286, 0 20, 8 17, 1 14, 6 9, 2 8, 3 6, 7 2],
        "ις" => [8 10],
        "υς" => [3 6, 8 4],
        "ᾱς" => [5 1286, 0 20, 1 14, 6 9, 2 8, 7 2, 8 1],
        "βᾱς" => [6 5, 5 1],
        "νᾱς" => [5 65, 0 6],
        "ανᾱς" => [0 6],
        "αξᾱς" => [0 2],
        "υξᾱς" => [2 3, 5 2],
        "αρᾱς" => [0 2],
        "ασᾱς" => [0 6],
        "ησᾱς" => [5 400, 6 1],
        "ισᾱς" => [5 12, 1 10],
        "υσᾱς" => [5 103, 2 3],
        "ωσᾱς" => [5 98],
        "ῐσᾱς" => [5 120],
        "τᾱς" => [6 2, 5 1],
        "αψᾱς" => [0 2],
        "λιψᾱς" => [1 2],
        "υψᾱς" => [2 2],
    } listed {
        1 => [
            "μειλιξᾱς", "ἐσολοικισᾱς",
        ],
        5 => [
            "ἐπῐλᾰβᾱς",
        ],
        6 => [
            "ξῠστᾱς", "τλᾱς", "ἀμφιστησᾱς", "ἀπᾰνᾰστᾱς",
        ],
        8 => [
            "δους", "προδους", "πᾰρᾰδους", "ἀντᾰποδους",
        ],
    }, true, None),
    // INFINITIVE_AOR_MID, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(INFINITIVE_AOR_MID, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1457],
    } listed {}, true, None),
    // INFINITIVE_AOR_PASS, from AORIST_SUBJ_PASS_3_SG.
    relation!(INFINITIVE_AOR_PASS, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ηναι")], rules {
        "" => [0 1150],
    } listed {}, true, None),
    // INFINITIVE_PERF_ACT, from PERFECT_OPT_ACT_1_SG.
    relation!(INFINITIVE_PERF_ACT, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰναι"), ("~οιμῐ", "~εναι")], rules {
        "" => [1 1082, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1082],
    } listed {}, true, None),
    // INFINITIVE_PERF_MID, from PERFECT_IND_MID_2_DU.
    relation!(INFINITIVE_PERF_MID, [PERFECT_IND_MID_2_DU], [("~ισθον", "~ῑσθαι"), ("~α~ον", "~ᾱ~αι"), ("~υ~ον", "~ῡ~αι"), ("~ον", "~αι")], rules {
        "" => [3 1048, 1 20, 0 7, 2 4],
        "ανθον" => [1 3, 3 1],
        "αρθον" => [1 3],
        "ασθον" => [1 8],
        "ησθον" => [3 360],
        "ισθον" => [3 19, 0 7],
        "αφθον" => [1 3],
    } listed {
        0 => [
            "εὐηγγελισθον", "τετισθον", "ἐπτισθον",
        ],
        1 => [
            "περῐτεθαλφθον", "ἐξηρανθον", "ἠρυθρανθον",
        ],
        2 => [
            "μεμεθυσθον", "ἀποκεκαλυφθον", "ἐκκεχυσθον",
        ],
    }, true, None),
    // INFINITIVE_PERF_PASS, from INFINITIVE_PERF_MID.
    relation!(
        INFINITIVE_PERF_PASS,
        [INFINITIVE_PERF_MID],
        [],
        none,
        true,
        None
    ),
    // INFINITIVE_FUTP_ACT, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(INFINITIVE_FUTP_ACT, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ειν")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // INFINITIVE_FUTP_MID, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(INFINITIVE_FUTP_MID, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εσθαι")], rules {
        "" => [0 72],
    } listed {}, true, None),
    // INFINITIVE_FUTP_PASS, from INFINITIVE_FUTP_MID.
    relation!(
        INFINITIVE_FUTP_PASS,
        [INFINITIVE_FUTP_MID],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_PRES_ACT, from IND_ACT_1_SG.
    relation!(PARTICIPLE_PRES_ACT, [IND_ACT_1_SG], [("~ειμι", "~ων"), ("~ειμι", "~ῐων"), ("~ημῐ", "~εις"), ("~ημῐ", "~ᾱς"), ("~ωμῐ", "~ους"), ("~μῐ", "~ς"), ("~", "~ν")], rules {
        "" => [6 1687, 5 36, 3 26, 2 19, 0 5, 1 4, 4 4],
        "ι" => [0 5, 1 4],
        "ω" => [6 1687],
        "ῐ" => [5 36, 3 26, 2 19, 4 4],
        "ημῐ" => [3 26, 2 19],
        "θημῐ" => [2 9],
        "τημῐ" => [3 20],
        "ῑημῐ" => [2 7],
        "ωμῐ" => [4 4],
        "ῡμῐ" => [5 36],
    } listed {}, true, None),
    // PARTICIPLE_PRES_MID, from IND_MID_1_SG.
    relation!(PARTICIPLE_PRES_MID, [IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1745],
    } listed {}, true, None),
    // PARTICIPLE_PRES_PASS, from PARTICIPLE_PRES_MID.
    relation!(
        PARTICIPLE_PRES_PASS,
        [PARTICIPLE_PRES_MID],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_FUT_ACT, from FUTURE_IND_ACT_1_SG.
    relation!(PARTICIPLE_FUT_ACT, [FUTURE_IND_ACT_1_SG], [("~", "~ν")], rules {
        "" => [0 1310],
    } listed {}, true, None),
    // PARTICIPLE_FUT_MID, from FUTURE_IND_MID_1_SG.
    relation!(PARTICIPLE_FUT_MID, [FUTURE_IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1464],
    } listed {}, true, None),
    // PARTICIPLE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(PARTICIPLE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1016],
    } listed {}, true, None),
    // PARTICIPLE_AOR_ACT, from AORIST_OPT_ACT_3_SG.
    relation!(PARTICIPLE_AOR_ACT, [AORIST_OPT_ACT_3_SG], [("~αιη", "~ᾱς"), ("~ειε", "~ᾱς"), ("ειε~", "ᾱς~"), ("~ιη", "~υς"), ("~οι", "~ων"), ("~η", "~ς")], rules {
        "" => [1 1331, 4 135, 0 10, 3 10, 5 10, 2 2],
        "ε" => [1 1331, 2 2],
        "η" => [0 10, 3 10, 5 10],
        "αιη" => [0 10],
        "ειη" => [5 9],
        "οιη" => [3 10],
        "ι" => [4 135],
        "οι" => [4 135],
    } listed {}, true, None),
    // PARTICIPLE_AOR_MID, from AORIST_IMPERATIVE_ACT_3_PL.
    relation!(PARTICIPLE_AOR_MID, [AORIST_IMPERATIVE_ACT_3_PL], [("~εσᾰντων", "~ομενος"), ("~ᾰντων", "~ησᾰμενος"), ("~ντων", "~μενος")], rules {
        "" => [2 1314, 1 3, 0 2],
        "βᾰντων" => [1 3, 2 1],
    } listed {
        0 => [
            "λεσᾰντων", "ὀλεσᾰντων",
        ],
    }, true, None),
    // PARTICIPLE_AOR_PASS, from AORIST_SUBJ_PASS_3_SG.
    relation!(PARTICIPLE_AOR_PASS, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~εις")], rules {
        "" => [0 1149],
    } listed {}, true, None),
    // PARTICIPLE_PERF_ACT, from PERFECT_IND_ACT_2_DU.
    relation!(PARTICIPLE_PERF_ACT, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ως")], rules {
        "" => [0 1085],
    } listed {}, true, None),
    // PARTICIPLE_PERF_MID, from PERFECT_IND_MID_1_SG.
    relation!(PARTICIPLE_PERF_MID, [PERFECT_IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1078],
    } listed {}, true, None),
    // PARTICIPLE_PERF_PASS, from PARTICIPLE_PERF_MID.
    relation!(
        PARTICIPLE_PERF_PASS,
        [PARTICIPLE_PERF_MID],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_FUTP_ACT, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(PARTICIPLE_FUTP_ACT, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ων")], rules {
        "" => [0 7],
    } listed {}, true, None),
    // PARTICIPLE_FUTP_MID, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(PARTICIPLE_FUTP_MID, [FUTURE_PERFECT_IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 72],
    } listed {}, true, None),
    // PARTICIPLE_FUTP_PASS, from PARTICIPLE_FUTP_MID.
    relation!(
        PARTICIPLE_FUTP_PASS,
        [PARTICIPLE_FUTP_MID],
        [],
        none,
        true,
        None
    ),
];
