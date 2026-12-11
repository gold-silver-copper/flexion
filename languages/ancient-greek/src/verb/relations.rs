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
        "" => [0 1654],
    } listed {}, true, Some((IND_ACT_2_PL, IND_ACT_2_DU))),
    // IND_ACT_1_PL, from PRESENT_IMPERATIVE_ACT_3_PL.
    relation!(IND_ACT_1_PL, [PRESENT_IMPERATIVE_ACT_3_PL], [("~οντων", "~μεν"), ("~ντον", "~μεν"), ("~ντων", "~μεν"), ("~ντων", "~μερ"), ("~ντω", "~μες"), ("~των", "~μεν")], rules {
        "" => [2 1638, 0 5, 5 4, 1 2, 3 2, 4 1],
        "ον" => [1 2],
        "ῐοντων" => [2 5, 0 4],
        "στων" => [5 4],
    } listed {
        0 => [
            "προϊοντων",
        ],
        3 => [
            "λᾰτρειοντων", "ἐξᾰγρεοντων",
        ],
    }, true, None),
    // IND_ACT_2_SG, from IND_ACT_3_SG.
    relation!(IND_ACT_2_SG, [IND_ACT_3_SG], [("~στι", "~ι"), ("~σῐ", "~"), ("~σῐ", "~ς"), ("~", "~ρ"), ("~", "~ς")], rules {
        "" => [4 1567, 2 74, 1 5, 0 2, 3 2],
        "ι" => [4 1454, 0 2, 3 2],
        "τι" => [0 2],
        "ᾳ" => [4 105],
        "ῐ" => [2 74, 1 5],
        "ησῐ" => [2 39],
        "ισῐ" => [1 5],
    } listed {
        3 => [
            "λᾰτρειει",
        ],
    }, true, None),
    // IND_ACT_2_DU, from OPT_ACT_3_SG.
    relation!(IND_ACT_2_DU, [OPT_ACT_3_SG], [("~αιη", "~ᾰτον"), ("~εοι", "~ητον"), ("~οιη", "~ειτον"), ("~ιη", "~στον"), ("~ιη", "~τον"), ("~ιη", "~υτον"), ("~οι", "~ετον"), ("~οι", "~ιτον"), ("~οι", "~τον"), ("~ῳη", "~ητον"), ("~ῳη", "~ᾱτον"), ("~ῳ", "~ουτον")], rules {
        "" => [6 1000, 2 343, 10 105, 5 96, 8 35, 0 25, 4 19, 7 13, 9 8, 3 3, 1 2, 11 1],
        "η" => [2 343, 10 105, 5 96, 0 25, 4 19, 9 8, 3 3],
        "ιη" => [2 343, 5 96, 0 25, 4 19, 3 3],
        "αιη" => [0 25],
        "ειη" => [4 15, 3 3],
        "οιη" => [2 343, 5 96, 4 4],
        "γοιη" => [2 40, 5 1],
        "δοιη" => [2 10, 4 4, 5 3],
        "ιοιη" => [5 12, 2 7],
        "ῐοιη" => [5 5],
        "ῳη" => [10 105, 9 8],
        "ζῳη" => [9 3, 10 1],
        "ι" => [6 1000, 8 35, 7 13, 1 2],
        "εοι" => [6 14, 7 13, 1 2],
        "ζοι" => [6 266],
        "νοι" => [6 130],
        "τοι" => [6 60],
        "υοι" => [6 106],
        "ῐοι" => [6 5, 8 3],
        "ῠοι" => [8 31, 6 17],
        "νῠοι" => [8 30, 6 5],
    } listed {
        4 => [
            "δῐδοιη", "προδῐδοιη",
        ],
    }, false, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1654],
    } listed {}, true, None),
    // IND_ACT_3_SG, from SUBJ_ACT_3_SG.
    relation!(IND_ACT_3_SG, [SUBJ_ACT_3_SG], [("~ῐῃ", "~εισῐ"), ("~ῠῃ", "~ῡσῐ"), ("~ῃ", "~ει"), ("~ῃ", "~εστι"), ("~ῃ", "~ησῐ"), ("~ῃ", "~ι"), ("~ῳ", "~ωσῐ"), ("~", "~")], rules {
        "" => [2 1348, 7 211, 4 39, 1 31, 5 11, 6 4, 0 3, 3 2],
        "ι" => [7 98],
        "οι" => [7 98],
        "ᾳ" => [7 105],
        "ῃ" => [2 1348, 4 39, 1 31, 5 11, 7 8, 0 3, 3 2],
        "γῃ" => [2 76],
        "εῃ" => [2 16, 5 11],
        "ζῃ" => [2 266, 7 3],
        "θῃ" => [2 36, 4 7],
        "ῐθῃ" => [4 5],
        "κῃ" => [2 66],
        "πῃ" => [2 44],
        "σῃ" => [2 55],
        "τῃ" => [2 97, 4 19],
        "πτῃ" => [2 42],
        "στῃ" => [4 19, 2 8],
        "υῃ" => [2 106],
        "χῃ" => [2 56],
        "ψῃ" => [2 3, 7 2],
        "ῐῃ" => [2 5, 0 3, 4 1],
        "ῑῃ" => [2 6, 4 5],
        "ῠῃ" => [1 31, 2 20],
        "νῠῃ" => [1 30, 2 5],
        "ῳ" => [6 4],
    } listed {
        4 => [
            "κᾰθῑῃ", "ξῠνῑῃ", "προϊῃ", "ἐκτιθῃ", "ἐνῑῃ", "ἐφῑῃ", "ἱῃ",
        ],
        7 => [
            "χρῃ",
        ],
    }, true, None),
    // IND_ACT_3_DU, from IND_ACT_2_DU.
    relation!(IND_ACT_3_DU, [IND_ACT_2_DU], [], none, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~εις", "~ᾱσι"), ("~εις", "~ᾱσῐ"), ("~ις", "~ᾱσῐ"), ("~υς", "~ᾱσῐ"), ("~ων", "~εισι"), ("~ων", "~οντῐ"), ("~ων", "~ουσῐ"), ("~ων", "~ᾱσῐ"), ("~ῡς", "~ῠᾱσῐ"), ("~ν", "~σῐ"), ("~ς", "~σῐ")], rules {
        "" => [6 1450, 9 112, 8 31, 10 24, 2 8, 0 4, 3 4, 7 4, 5 3, 1 2, 4 2],
        "ν" => [6 1450, 9 112, 7 4, 5 3, 4 2],
        "ζων" => [6 266, 9 4],
        "θων" => [6 38],
        "μων" => [6 38, 9 10],
        "σσων" => [6 53],
        "υων" => [6 106],
        "ῐων" => [6 10, 9 8, 7 3],
        "ς" => [8 31, 10 24, 2 8, 0 4, 3 4, 1 2],
        "ις" => [2 8, 0 4, 1 2],
        "θεις" => [2 7],
        "υς" => [3 4],
        "ᾱς" => [10 24],
        "ῡς" => [8 31],
    } listed {
        0 => [
            "ἱεις",
        ],
        4 => [
            "περιων",
        ],
        6 => [
            "ἱνων",
        ],
        7 => [
            "ἐξῐων",
        ],
        9 => [
            "ἱνων",
        ],
    }, true, None),
    // IND_MID_1_SG, from PRESENT_IMPERATIVE_ACT_3_PL.
    relation!(IND_MID_1_SG, [PRESENT_IMPERATIVE_ACT_3_PL], [("~ντων", "~μαι"), ("~ντω", "~μαι")], rules {
        "" => [0 1495, 1 1],
    } listed {}, true, None),
    // IND_MID_1_DU, from IND_MID_1_SG. Few or no words have it: changed as IND_MID_3_SG is into IND_MID_3_DU.
    relation!(IND_MID_1_DU, [IND_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1695],
    } listed {}, true, Some((IND_MID_3_SG, IND_MID_3_DU))),
    // IND_MID_1_PL, from IND_MID_1_SG.
    relation!(IND_MID_1_PL, [IND_MID_1_SG], [("~αι", "~εθα"), ("~αι", "~εθᾰ")], rules {
        "" => [1 1690, 0 5],
        "ιμαι" => [0 5],
    } listed {}, true, None),
    // IND_MID_2_SG, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(IND_MID_2_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~ῑ~ε", "~ι~ῃ"), ("~ῡ~ε", "~υ~ῃ"), ("~ει", "~ῃ"), ("~ε", "~ῃ"), ("~η", "~ᾰσαι"), ("~η", "~ῃ"), ("~ι", "~σαι"), ("~ι", "~ῃ"), ("~υ", "~ι"), ("~υ", "~σαι"), ("~ᾱ", "~ᾳ"), ("~ῡ", "~ῠσαι"), ("~", "~"), ("~", "~αι")], rules {
        "" => [3 882, 12 311, 10 95, 8 93, 11 31, 4 24, 13 17, 6 14, 7 7, 1 5, 9 4, 5 3, 0 2, 2 2],
        "ε" => [3 882, 13 17, 1 5, 0 2],
        "δδε" => [13 2],
        "ῐζε" => [3 118],
        "ῡζε" => [1 3],
        "ιε" => [3 13, 13 3],
        "ττε" => [3 14, 13 3],
        "η" => [4 24, 5 3],
        "τη" => [4 19],
        "ι" => [12 311, 6 14, 7 7, 2 2],
        "θει" => [12 14, 6 7],
        "ῐθει" => [6 5],
        "ρει" => [12 44],
        "ῑει" => [6 5],
        "υ" => [8 93, 9 4],
        "δου" => [9 4, 8 3],
        "ᾱ" => [10 95],
        "ῡ" => [11 31],
        "νῡ" => [11 30],
    } listed {
        9 => [
            "δῐδου", "προδῐδου",
        ],
    }, false, None),
    // IND_MID_2_DU, from IND_ACT_2_DU.
    relation!(IND_MID_2_DU, [IND_ACT_2_DU], [("~τον", "~σθον")], rules {
        "" => [0 1495],
    } listed {}, true, None),
    // IND_MID_2_PL, from IND_MID_2_DU.
    relation!(IND_MID_2_PL, [IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1695],
    } listed {}, true, None),
    // IND_MID_3_SG, from IND_MID_2_DU.
    relation!(IND_MID_3_SG, [IND_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1695],
    } listed {}, true, None),
    // IND_MID_3_DU, from IND_MID_2_DU.
    relation!(IND_MID_3_DU, [IND_MID_2_DU], [], none, true, None),
    // IND_MID_3_PL, from IND_MID_1_SG.
    relation!(IND_MID_3_PL, [IND_MID_1_SG], [("~μαι", "~νται")], rules {
        "" => [0 1694],
    } listed {}, true, None),
    // IND_PASS_1_SG, from IND_MID_1_SG.
    relation!(IND_PASS_1_SG, [IND_MID_1_SG], [], none, true, None),
    // IND_PASS_1_DU, from IND_PASS_1_SG. Few or no words have it: changed as IND_PASS_3_SG is into IND_PASS_3_DU.
    relation!(IND_PASS_1_DU, [IND_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1625],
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
        "" => [5 1569, 2 40, 3 31, 4 4, 0 3, 1 2],
        "ι" => [0 3, 1 2],
        "ω" => [5 1569],
        "ῐ" => [2 40, 3 31, 4 4],
        "ημῐ" => [2 40],
        "ωμῐ" => [4 4],
        "ῡμῐ" => [3 31],
    } listed {}, true, None),
    // SUBJ_ACT_1_DU, from SUBJ_ACT_1_PL. Few or no words have it: changed as SUBJ_ACT_2_PL is into SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_1_DU, [SUBJ_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1654],
    } listed {}, true, Some((SUBJ_ACT_2_PL, SUBJ_ACT_2_DU))),
    // SUBJ_ACT_1_PL, from SUBJ_ACT_1_SG.
    relation!(SUBJ_ACT_1_PL, [SUBJ_ACT_1_SG], [("~", "~μεν"), ("~", "~μερ"), ("~", "~μες")], rules {
        "" => [0 1650, 1 2, 2 2],
    } listed {}, true, None),
    // SUBJ_ACT_2_SG, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_2_SG, [SUBJ_ACT_2_DU], [("~ητον", "~ῃρ"), ("~ητον", "~ῃς"), ("~ωτον", "~οις"), ("~ωτον", "~ῳς"), ("~ᾱτον", "~ᾳς")], rules {
        "" => [1 1444, 4 105, 2 98, 3 4, 0 2],
        "ητον" => [1 1444, 0 2],
        "ωτον" => [2 98, 3 4],
        "δωτον" => [3 4, 2 3],
        "ᾱτον" => [4 105],
    } listed {
        3 => [
            "δῐδωτον", "προδῐδωτον",
        ],
    }, true, None),
    // SUBJ_ACT_2_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_ACT_2_DU, [SUBJ_MID_2_DU], [("~σθον", "~τον")], rules {
        "" => [0 1496],
    } listed {}, true, None),
    // SUBJ_ACT_2_PL, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_2_PL, [SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1654],
    } listed {}, true, None),
    // SUBJ_ACT_3_SG, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_SG, [SUBJ_ACT_2_SG], [("~ρ", "~"), ("~ς", "~")], rules {
        "" => [1 1652, 0 2],
        "ρ" => [0 2],
        "ς" => [1 1652],
    } listed {}, true, None),
    // SUBJ_ACT_3_DU, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_3_DU, [SUBJ_ACT_2_DU], [], none, true, None),
    // SUBJ_ACT_3_PL, from SUBJ_ACT_1_SG.
    relation!(SUBJ_ACT_3_PL, [SUBJ_ACT_1_SG], [("~", "~ντῐ"), ("~", "~σι"), ("~", "~σῐ")], rules {
        "" => [2 1647, 0 3, 1 2],
    } listed {}, true, None),
    // SUBJ_MID_1_SG, from SUBJ_ACT_1_SG.
    relation!(SUBJ_MID_1_SG, [SUBJ_ACT_1_SG], [("~", "~μαι")], rules {
        "" => [0 1496],
    } listed {}, true, None),
    // SUBJ_MID_1_DU, from SUBJ_MID_1_PL. Few or no words have it: changed as SUBJ_MID_2_PL is into SUBJ_MID_2_DU.
    relation!(SUBJ_MID_1_DU, [SUBJ_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1695],
    } listed {}, true, Some((SUBJ_MID_2_PL, SUBJ_MID_2_DU))),
    // SUBJ_MID_1_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_1_PL, [SUBJ_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1693],
    } listed {}, true, None),
    // SUBJ_MID_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_MID_2_SG, [SUBJ_ACT_3_SG], [], none, true, None),
    // SUBJ_MID_2_DU, from OPT_MID_2_SG.
    relation!(SUBJ_MID_2_DU, [OPT_MID_2_SG], [("~εοιο", "~ησθον"), ("~αιο", "~ησθον"), ("~ειο", "~ησθον"), ("~οιο", "~εησθον"), ("~οιο", "~ησθον"), ("~οιο", "~ωσθον"), ("~οις", "~ητον"), ("~ῳο", "~ησθον"), ("~ῳο", "~ᾱσθον")], rules {
        "" => [4 1423, 8 110, 5 105, 1 31, 2 15, 3 4, 7 4, 0 2, 6 1],
        "ιο" => [4 1423, 5 105, 1 31, 2 15, 3 4, 0 2],
        "αιο" => [1 31],
        "ειο" => [2 15],
        "οιο" => [4 1423, 5 105, 3 4, 0 2],
        "ζοιο" => [4 266],
        "ιοιο" => [4 24, 5 13],
        "κοιο" => [4 57, 3 4, 5 3],
        "λοιο" => [4 66, 5 15],
        "ροιο" => [4 83, 5 20],
        "υοιο" => [4 111],
        "ῐοιο" => [5 8, 4 4],
        "ῠοιο" => [4 54],
        "ῳο" => [8 110, 7 4],
    } listed {
        3 => [
            "ξυγκοιο", "προκοιο",
        ],
        4 => [
            "δῐδοιο",
        ],
        5 => [
            "διπλοοιο", "δῐδοιο", "προδῐδοιο", "ἀροιο",
        ],
    }, true, None),
    // SUBJ_MID_2_PL, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_2_PL, [SUBJ_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1695],
    } listed {}, true, None),
    // SUBJ_MID_3_SG, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_3_SG, [SUBJ_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1694],
    } listed {}, true, None),
    // SUBJ_MID_3_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_3_DU, [SUBJ_MID_2_DU], [], none, true, None),
    // SUBJ_MID_3_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_3_PL, [SUBJ_MID_1_SG], [("~ωμαι", "~εωνται"), ("~μαι", "~νται")], rules {
        "" => [1 1689, 0 4],
        "κωμαι" => [1 69, 0 4],
    } listed {}, true, None),
    // SUBJ_PASS_1_SG, from SUBJ_MID_1_SG.
    relation!(SUBJ_PASS_1_SG, [SUBJ_MID_1_SG], [], none, true, None),
    // SUBJ_PASS_1_DU, from SUBJ_PASS_1_SG. Few or no words have it: changed as SUBJ_PASS_3_SG is into SUBJ_PASS_3_DU.
    relation!(SUBJ_PASS_1_DU, [SUBJ_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1625],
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
    // OPT_ACT_1_SG, from OPT_ACT_2_SG.
    relation!(OPT_ACT_1_SG, [OPT_ACT_2_SG], [("~ρ", "~μῐ"), ("~ς", "~μῐ"), ("~ς", "~ν")], rules {
        "" => [1 1050, 2 601, 0 2],
        "ρ" => [0 2],
        "ης" => [2 601],
        "ις" => [1 1050],
    } listed {}, true, None),
    // OPT_ACT_1_DU, from OPT_ACT_1_PL. Few or no words have it: changed as OPT_ACT_2_PL is into OPT_ACT_2_DU.
    relation!(OPT_ACT_1_DU, [OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1654],
    } listed {}, true, Some((OPT_ACT_2_PL, OPT_ACT_2_DU))),
    // OPT_ACT_1_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_1_PL, [OPT_ACT_2_DU], [("~τον", "~μεν"), ("~τον", "~μερ"), ("~τον", "~μες")], rules {
        "" => [0 1650, 1 2, 2 2],
    } listed {}, true, None),
    // OPT_ACT_2_SG, from OPT_ACT_3_SG.
    relation!(OPT_ACT_2_SG, [OPT_ACT_3_SG], [("~", "~ρ"), ("~", "~ς")], rules {
        "" => [1 1652, 0 2],
    } listed {
        0 => [
            "λᾰτρειοι", "ἐξᾰγρεοι",
        ],
    }, true, None),
    // OPT_ACT_2_DU, from PARTICIPLE_PRES_ACT.
    relation!(OPT_ACT_2_DU, [PARTICIPLE_PRES_ACT], [("~υς", "~ιτον"), ("~ων", "~ειητον"), ("~ων", "~οιτον"), ("~ων", "~ῳτον"), ("~ᾱς", "~αιτον"), ("~ῡς", "~ῠοιτον"), ("~ς", "~τον")], rules {
        "" => [2 1460, 3 112, 5 31, 4 25, 6 15, 0 4, 1 2],
        "ν" => [2 1460, 3 112, 1 2],
        "ζων" => [2 266, 3 4],
        "μων" => [2 38, 3 10],
        "σσων" => [2 53],
        "υων" => [2 106],
        "ῐων" => [2 13, 3 8],
        "ς" => [5 31, 4 25, 6 15, 0 4],
        "ις" => [6 15],
        "υς" => [0 4],
        "ᾱς" => [4 25],
        "ῡς" => [5 31],
    } listed {
        1 => [
            "περιων",
        ],
        2 => [
            "ἱνων",
        ],
        3 => [
            "ἱνων",
        ],
    }, true, None),
    // OPT_ACT_2_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_2_PL, [OPT_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1654],
    } listed {}, true, None),
    // OPT_ACT_3_SG, from SUBJ_ACT_3_SG.
    relation!(OPT_ACT_3_SG, [SUBJ_ACT_3_SG], [("~ᾳ", "~ῳη"), ("~ῃ", "~αιη"), ("~ῃ", "~ειη"), ("~ῃ", "~εοι"), ("~ῃ", "~οι"), ("~ῃ", "~οιη"), ("~ῃ", "~ῳη"), ("~ῳ", "~οιη"), ("~", "~η")], rules {
        "" => [4 1048, 5 343, 0 105, 8 96, 1 25, 2 20, 6 8, 3 4, 7 4],
        "ι" => [8 96],
        "οι" => [8 96],
        "ᾳ" => [0 105],
        "ῃ" => [4 1048, 5 343, 1 25, 2 20, 6 8, 3 4],
        "γῃ" => [5 40, 4 36],
        "εγῃ" => [4 10],
        "ογῃ" => [5 11],
        "υργῃ" => [5 9],
        "εῃ" => [4 26, 5 1],
        "ζῃ" => [4 266, 6 3],
        "θῃ" => [4 19, 5 17, 2 7],
        "ῐθῃ" => [2 5],
        "οιῃ" => [5 7],
        "ικῃ" => [5 4],
        "σκῃ" => [4 31, 5 1],
        "ῐκῃ" => [5 4],
        "λῃ" => [5 29, 4 28, 1 1, 3 1],
        "λλῃ" => [4 21],
        "ᾰλῃ" => [5 9],
        "μῃ" => [5 26, 4 5, 6 1],
        "ινῃ" => [4 51, 5 2, 1 1, 6 1],
        "ονῃ" => [5 18],
        "ωνῃ" => [5 4],
        "ᾰνῃ" => [4 32, 5 2],
        "ῡνῃ" => [4 22],
        "οῃ" => [5 8, 4 2],
        "επῃ" => [4 14],
        "οπῃ" => [5 8],
        "ρῃ" => [5 52, 4 33, 2 2, 3 2, 1 1, 6 1],
        "γρῃ" => [3 2, 5 1],
        "φερῃ" => [4 7],
        "ορῃ" => [5 17],
        "ωρῃ" => [5 8],
        "σῃ" => [4 51, 5 4],
        "τῃ" => [4 60, 5 37, 1 19],
        "ετῃ" => [5 9],
        "πτῃ" => [4 42],
        "στῃ" => [1 19, 5 8],
        "ττῃ" => [4 17],
        "ᾰτῃ" => [5 5],
        "υῃ" => [4 106],
        "οφῃ" => [5 4],
        "ᾰφῃ" => [5 5, 4 1],
        "χῃ" => [4 36, 5 20],
        "εχῃ" => [4 12],
        "ᾰχῃ" => [5 8, 4 2],
        "ψῃ" => [5 2, 6 2, 4 1],
        "ᾰῃ" => [4 10],
        "ῑῃ" => [4 6, 2 5],
        "ῠῃ" => [4 48, 5 3],
        "ῡῃ" => [4 28],
        "ῳ" => [7 4],
    } listed {
        1 => [
            "φῃ",
        ],
        2 => [
            "κᾰθῑῃ", "ξῠνῑῃ", "προϊῃ", "πᾰρῃ", "χρῃ", "ἐκτιθῃ", "ἐνῑῃ", "ἐφῑῃ", "ἱῃ",
        ],
        3 => [
            "θωῃ", "μωλῃ", "ἀγρῃ", "ἐξᾰγρῃ",
        ],
        4 => [
            "προϊῃ",
        ],
        5 => [
            "ἱνῃ",
        ],
        6 => [
            "πεινῃ", "χρῃ",
        ],
    }, true, None),
    // OPT_ACT_3_DU, from OPT_ACT_2_DU.
    relation!(OPT_ACT_3_DU, [OPT_ACT_2_DU], [("~ον", "~ην"), ("~ον", "~ᾱν")], rules {
        "" => [0 1647, 1 6],
        "γρεοιτον" => [1 2],
    } listed {}, true, None),
    // OPT_ACT_3_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_3_PL, [OPT_ACT_2_DU], [("~τον", "~εν")], rules {
        "" => [0 1651],
    } listed {}, true, None),
    // OPT_MID_1_SG, from OPT_MID_3_DU.
    relation!(OPT_MID_1_SG, [OPT_MID_3_DU], [("~σθ~", "~μ~"), ("~την", "~μῐ")], rules {
        "" => [0 1693, 1 1],
    } listed {}, true, None),
    // OPT_MID_1_DU, from OPT_MID_1_PL. Few or no words have it: changed as OPT_MID_2_PL is into OPT_MID_2_DU.
    relation!(OPT_MID_1_DU, [OPT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1694],
    } listed {}, true, Some((OPT_MID_2_PL, OPT_MID_2_DU))),
    // OPT_MID_1_PL, from SUBJ_MID_1_SG.
    relation!(OPT_MID_1_PL, [SUBJ_MID_1_SG], [("~ωμαι", "~αιμεθᾰ"), ("~ωμαι", "~ειμεθᾰ"), ("~ωμαι", "~οιμεθᾰ"), ("~ωμαι", "~ῳμεθᾰ"), ("~ω", "~οιμεν")], rules {
        "" => [2 1533, 3 114, 0 30, 1 15, 4 1],
        "ζωμαι" => [2 266],
        "θωμαι" => [2 36, 1 8],
        "ῐθωμαι" => [1 6],
        "μωμαι" => [2 39, 3 10],
        "χρωμαι" => [3 3],
        "τωμαι" => [2 107, 0 20, 3 10],
        "πτωμαι" => [2 43, 3 1],
        "στωμαι" => [0 20, 2 9, 3 1],
        "υωμαι" => [2 111],
        "ῐωμαι" => [2 12, 3 9],
        "ῑωμαι" => [2 6, 1 5],
        "ῠωμαι" => [2 54],
    } listed {}, false, None),
    // OPT_MID_2_SG, from OPT_MID_1_PL.
    relation!(OPT_MID_2_SG, [OPT_MID_1_PL], [("~μεθᾰ", "~ο"), ("~μεν", "~ς")], rules {
        "" => [0 1693, 1 1],
    } listed {}, true, None),
    // OPT_MID_2_DU, from OPT_MID_1_PL.
    relation!(OPT_MID_2_DU, [OPT_MID_1_PL], [("~μεθᾰ", "~σθον"), ("~μεν", "~τον")], rules {
        "" => [0 1693, 1 1],
    } listed {}, true, None),
    // OPT_MID_2_PL, from OPT_MID_2_DU.
    relation!(OPT_MID_2_PL, [OPT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1694],
    } listed {}, true, None),
    // OPT_MID_3_SG, from OPT_MID_1_PL.
    relation!(OPT_MID_3_SG, [OPT_MID_1_PL], [("~μεθᾰ", "~το"), ("~μεν", "~")], rules {
        "" => [0 1693, 1 1],
    } listed {}, true, None),
    // OPT_MID_3_DU, from OPT_MID_2_DU.
    relation!(OPT_MID_3_DU, [OPT_MID_2_DU], [("~ον", "~ην"), ("~ον", "~ᾱν")], rules {
        "" => [0 1692, 1 3],
    } listed {}, true, None),
    // OPT_MID_3_PL, from OPT_MID_1_PL.
    relation!(OPT_MID_3_PL, [OPT_MID_1_PL], [("~μεθᾰ", "~ντο"), ("~μεν", "~εν")], rules {
        "" => [0 1691, 1 1],
    } listed {}, true, None),
    // OPT_PASS_1_SG, from OPT_MID_1_SG.
    relation!(OPT_PASS_1_SG, [OPT_MID_1_SG], [], none, true, None),
    // OPT_PASS_1_DU, from OPT_PASS_1_SG. Few or no words have it: changed as OPT_PASS_2_SG is into OPT_PASS_2_DU.
    relation!(OPT_PASS_1_DU, [OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1625],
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
    // PRESENT_IMPERATIVE_ACT_2_SG, from IND_ACT_2_DU.
    relation!(PRESENT_IMPERATIVE_ACT_2_SG, [IND_ACT_2_DU], [("~εστον", "~ισθι"), ("~υ~τον", "~ῡ~"), ("~ᾰτον", "~η"), ("~ῠτον", "~ῡ"), ("~τον", "~"), ("~τον", "~θῐ"), ("~τον", "~ι"), ("~τον", "~υ")], rules {
        "" => [4 1559, 3 31, 2 24, 6 15, 5 7, 7 4, 1 3, 0 2],
        "ετον" => [4 991, 6 15, 1 3],
        "υζετον" => [1 2],
        "θετον" => [4 19, 6 7],
        "ῐθετον" => [6 5],
        "ῑετον" => [4 6, 6 5],
        "ιτον" => [4 356],
        "οτον" => [7 4],
        "στον" => [0 2, 5 1],
        "υτον" => [4 98],
        "ᾰτον" => [2 24, 5 1],
        "ᾱτον" => [4 104],
        "ῐτον" => [5 4],
        "ῠτον" => [3 31],
    } listed {
        5 => [
            "προϊτον",
        ],
        6 => [
            "προϊετον", "ἐκτιθετον", "ἱετον",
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
        "" => [0 1653],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_DU, from PRESENT_IMPERATIVE_ACT_3_SG.
    relation!(PRESENT_IMPERATIVE_ACT_3_DU, [PRESENT_IMPERATIVE_ACT_3_SG], [("~", "~ν")], rules {
        "" => [0 1655],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_PL, from OPT_ACT_3_SG.
    relation!(PRESENT_IMPERATIVE_ACT_3_PL, [OPT_ACT_3_SG], [("~αιη", "~ᾰντων"), ("~ιη", "~ντων"), ("~ιη", "~στων"), ("~ιη", "~υντων"), ("~οι", "~ντων"), ("~ῳη", "~ωντων"), ("~ι", "~ντον"), ("~ι", "~ντων"), ("~ῳ", "~ουντων")], rules {
        "" => [7 1016, 3 439, 5 113, 4 31, 0 25, 1 19, 2 2, 6 2, 8 1],
        "η" => [3 439, 5 113, 0 25, 1 19, 2 2],
        "ιη" => [3 439, 0 25, 1 19, 2 2],
        "αιη" => [0 25],
        "ειη" => [1 15, 2 2],
        "οιη" => [3 439, 1 4],
        "δοιη" => [3 13, 1 4],
        "ῳη" => [5 113],
        "ι" => [7 1016, 4 31, 6 2],
        "ζοι" => [7 266],
        "νοι" => [7 129],
        "υοι" => [7 106],
        "ῠοι" => [4 31, 7 17],
        "νῠοι" => [4 30, 7 5],
    } listed {
        1 => [
            "δῐδοιη", "προδῐδοιη", "ἀποδῐδοιη",
        ],
        2 => [
            "πᾰρειη",
        ],
        6 => [
            "θναισκοι", "ἀγρεοι",
        ],
    }, true, None),
    // PRESENT_IMPERATIVE_MID_2_SG, from OPT_MID_2_SG.
    relation!(PRESENT_IMPERATIVE_MID_2_SG, [OPT_MID_2_SG], [("~αιο", "~ᾰσο"), ("~οιο", "~εισο"), ("~οιο", "~εο"), ("~οιο", "~σο"), ("~οις", "~θῐ"), ("~ιο", "~σο"), ("~ιο", "~υ"), ("~ῳο", "~ω")], rules {
        "" => [6 1471, 7 114, 3 35, 0 31, 2 19, 5 19, 1 4, 4 1],
        "ιο" => [6 1471, 3 35, 0 31, 2 19, 5 19, 1 4],
        "αιο" => [0 31],
        "ειο" => [5 15],
        "οιο" => [6 1471, 3 35, 2 19, 1 4, 5 4],
        "δοιο" => [6 34, 5 4, 2 3],
        "ζοιο" => [6 266],
        "κοιο" => [6 59, 1 4, 2 1],
        "ῠοιο" => [3 35, 6 19],
        "νῠοιο" => [3 34, 6 5],
        "ῳο" => [7 114],
    } listed {
        1 => [
            "ξυγκοιο", "προκοιο",
        ],
        5 => [
            "δῐδοιο", "προδῐδοιο",
        ],
        6 => [
            "δῐδοιο",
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
        "" => [0 1694],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_MID_3_DU, from PRESENT_IMPERATIVE_MID_3_SG.
    relation!(PRESENT_IMPERATIVE_MID_3_DU, [PRESENT_IMPERATIVE_MID_3_SG], [("~", "~ν")], rules {
        "" => [0 1696],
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
        true,
        None
    ),
    // IMPERFECT_ACT_1_SG, from IMPERFECT_ACT_1_PL.
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_1_PL], [("~εμεν", "~ην"), ("~ᾰμεν", "~ην"), ("~ῠμεν", "~ῡν"), ("~μεν", "~"), ("~μεν", "~ν"), ("~μεν", "~υν"), ("~μεν", "~ᾰ"), ("~μες", "~ν")], rules {
        "" => [4 1337, 2 31, 1 24, 0 13, 6 5, 5 3, 3 2, 7 1],
        "εμεν" => [0 13],
        "ημεν" => [3 2],
        "ομεν" => [4 861, 5 3],
        "δομεν" => [4 12, 5 3],
        "υμεν" => [4 378],
        "ωμεν" => [4 98],
        "ᾰμεν" => [1 24],
        "ῃμεν" => [6 5],
        "ῠμεν" => [2 31],
    } listed {
        5 => [
            "ἀπεδῐδομεν",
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
        "" => [0 1282],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_DU], [("~ᾰτον", "~ης"), ("~ῠτον", "~ῡς"), ("~τον", "~εισθᾰ"), ("~τον", "~θα"), ("~τον", "~ις"), ("~τον", "~ς"), ("~τον", "~υς")], rules {
        "" => [5 1338, 1 31, 0 24, 4 13, 2 5, 6 3, 3 2],
        "ετον" => [5 851, 4 13],
        "θετον" => [5 14, 4 5],
        "ῑετον" => [4 6, 5 6],
        "ιτον" => [5 306],
        "οτον" => [6 3],
        "στον" => [3 2],
        "υτον" => [5 83],
        "ᾰτον" => [0 24],
        "ᾱτον" => [5 92],
        "ῃτον" => [2 5],
        "ῠτον" => [1 31],
    } listed {
        4 => [
            "κᾰθῑετον", "ξῠνῑετον", "προϊετον", "ἐνῑετον", "ἐξετιθετον", "ἐφῑετον", "ἱετον",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_ACT_2_PL], [("~τε", "~στον"), ("~ε", "~ον")], rules {
        "" => [1 1414, 0 3],
        "ητε" => [1 6, 0 2],
    } listed {
        0 => [
            "ἠτε",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_3_PL], [("~ιτε", "~ετε"), ("~ουν", "~ειτε"), ("~σαν", "~τε"), ("~σᾰν", "~τε"), ("~ον", "~ετε"), ("~ον", "~ιτε"), ("~ων", "~ητε"), ("~ων", "~ᾱτε"), ("~ν", "~τε")], rules {
        "" => [4 851, 1 296, 7 92, 8 83, 3 77, 5 9, 6 6, 2 2, 0 1],
        "αν" => [2 2],
        "ον" => [4 851, 5 9],
        "εον" => [4 12, 5 9],
        "υν" => [1 296, 8 83],
        "γουν" => [1 34, 8 1],
        "ιουν" => [8 11, 1 4],
        "ῐουν" => [8 5],
        "ων" => [7 92, 6 6],
        "ᾰν" => [3 77],
    } listed {
        6 => [
            "ἀπεζων", "ἐπεινων",
        ],
        8 => [
            "κᾰκουν", "ἠρουν",
        ],
    }, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~σθα", "~ν"), ("~σθᾰ", "~ν"), ("~ς", "~"), ("~σ", "~ν")], rules {
        "" => [2 1409, 1 5, 0 2, 3 1],
        "α" => [0 2],
        "ς" => [2 1409],
        "ᾰ" => [1 5],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1417],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_SG.
    relation!(IMPERFECT_ACT_3_PL, [IMPERFECT_ACT_1_SG], [("~ην", "~εσᾰν"), ("~ην", "~ᾰσᾰν"), ("~υν", "~σᾰν"), ("~ῡν", "~ῠσᾰν"), ("~ᾰ", "~σᾰν"), ("~", "~"), ("~", "~σαν")], rules {
        "" => [5 1336, 3 31, 1 24, 0 13, 4 5, 2 3, 6 2],
        "η" => [6 2],
        "ν" => [5 1336, 3 31, 1 24, 0 13, 2 3],
        "ην" => [1 24, 0 13],
        "θην" => [0 5],
        "την" => [1 19],
        "ῑην" => [0 6],
        "ον" => [5 860],
        "υν" => [5 378, 2 3],
        "δουν" => [5 10, 2 3],
        "ων" => [5 98],
        "ῡν" => [3 31],
        "ᾰ" => [4 5],
    } listed {
        0 => [
            "ἱην",
        ],
        2 => [
            "προυδῐδουν", "ἀπεδῐδουν", "ἐδῐδουν",
        ],
    }, true, None),
    // IMPERFECT_MID_1_SG, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_MID_1_SG, [IMPERFECT_MID_1_PL], [("~εθα", "~ην"), ("~εθᾰ", "~ην"), ("~μεν", "~ᾰ")], rules {
        "" => [1 1439, 0 5, 2 1],
        "α" => [0 5],
        "ᾰ" => [1 1439],
    } listed {}, true, None),
    // IMPERFECT_MID_1_DU, from IMPERFECT_MID_1_PL. Few or no words have it: changed as IMPERFECT_MID_2_PL is into IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_1_DU, [IMPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1446],
    } listed {}, true, Some((IMPERFECT_MID_2_PL, IMPERFECT_MID_2_DU))),
    // IMPERFECT_MID_1_PL, from IND_MID_1_PL.
    relation!(IMPERFECT_MID_1_PL, [IND_MID_1_PL], [("~ᾰσκευᾰζομεθᾰ", "~εσκευᾰζομεθᾰ"), ("~αλῡομεθᾰ", "~ελῡομεθᾰ"), ("~ερχομεθᾰ", "~ηρχομεθᾰ"), ("~ῐστᾰμεθᾰ", "~ῑστᾰμεθᾰ"), ("~ορωμεθᾰ", "~ωρωμεθᾰ"), ("~χομεθᾰ", "~ιχομεθᾰ"), ("~ᾰομεθᾰ", "ἐ~ωμεθᾰ"), ("~αι~", "~ῃ~"), ("~οι~", "~ῳ~"), ("δῐᾰ~", "δῐε~"), ("ἀνᾰ~", "ἀνε~"), ("ἀνᾰ~", "ἀνη~"), ("ἀπα~", "ἀπη~"), ("ἀπο~", "ἀπε~"), ("ἀφῐ~", "ἀφῑ~"), ("ἐξῐ~", "ἐξῑ~"), ("ἐπῐ~", "ἐπε~"), ("~α~", "~η~"), ("~κ~", "~εκ~"), ("~ᾰ~", "~η~"), ("~ᾰ~", "ἐ~α~"), ("~ᾱ~", "ἐ~α~"), ("~ῐ~", "ἐ~ι~"), ("λᾰ~", "ἐλα~"), ("ἐκ~", "ἐκε~"), ("ἐμ~", "ἐνε~"), ("ἐν~", "ἐνε~"), ("α~", "ε~"), ("γ~", "ἐ~"), ("ε~", "η~"), ("ι~", "ε~"), ("ο~", "ω~"), ("σ~", "σε~"), ("ἀ~", "ε~"), ("ἀ~", "η~"), ("ἐ~", "εἰ~"), ("ἑ~", "ἡ~"), ("ὠ~", "ἐω~"), ("ῐ~", "ῑ~"), ("~", "~"), ("~", "ε~"), ("~", "υ~"), ("~", "ἐ‹~")], rules {
        "" => [42 1066, 39 111, 33 16, 7 11, 3 7, 30 7, 40 7, 5 6, 19 6, 27 6, 34 6, 32 5, 35 4, 2 3, 6 3, 8 3, 9 3, 13 3, 22 3, 26 3, 29 3, 37 3, 38 3, 0 2, 1 2, 4 2, 10 2, 11 2, 12 2, 14 2, 15 2, 16 2, 17 2, 18 2, 20 2, 21 2, 23 2, 24 2, 25 2, 28 2, 31 2, 36 2, 41 2],
        "εμεθᾰ" => [39 7, 42 3, 27 1],
        "υᾰζομεθᾰ" => [0 2, 42 2, 27 1],
        "ινομεθᾰ" => [42 27, 39 6, 40 4, 33 1],
        "σομεθᾰ" => [42 40, 22 2],
        "χομεθᾰ" => [42 17, 5 6, 39 4, 2 3, 12 1, 17 1, 33 1, 35 1],
        "ᾰομεθᾰ" => [42 4, 6 3, 39 1],
        "αλῡομεθᾰ" => [1 2],
        "ικουμεθᾰ" => [8 2],
        "ρουμεθᾰ" => [42 37, 7 7, 39 3, 23 2, 8 1, 24 1, 30 1, 32 1],
        "ιρουμεθᾰ" => [7 7, 42 2, 30 1],
        "ορωμεθᾰ" => [4 2],
        "ᾰμεθᾰ" => [42 9, 3 7, 39 4, 14 1, 15 1],
    } listed {
        4 => [
            "κᾰθορωμεθᾰ",
        ],
        6 => [
            "βοᾰομεθᾰ", "κνᾰομεθᾰ", "μωμᾰομεθᾰ",
        ],
        7 => [
            "ἀφαιρουμεθᾰ",
        ],
        39 => [
            "δῐϊστᾰμεθᾰ", "ἐδρωμεθᾰ", "ἐνῑεμεθᾰ", "ἐφῑεμεθᾰ", "ἱλᾰσκομεθᾰ", "ὠρῡομεθᾰ",
        ],
        42 => [
            "γεινομεθᾰ", "γᾰνῠμεθᾰ", "γῐγνομεθᾰ", "λᾰνθᾰνομεθᾰ", "οκορῐζομεθᾰ", "σεβομεθᾰ",
            "σκεπτομεθᾰ", "στερομεθᾰ", "ἀγωνῐζομεθᾰ", "ἀγᾰλλομεθᾰ", "ἀρουμεθᾰ", "ἀστειευομεθᾰ",
            "ἀττομεθᾰ", "ἀχθομεθᾰ", "ἐκτιθεμεθᾰ", "ἑπομεθᾰ",
        ],
    }, true, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_ACT_3_PL], [("~ιτε", "~ου"), ("~ᾰν", "~ο"), ("~ν", "~"), ("~ν", "~υ")], rules {
        "" => [3 784, 2 428, 1 70, 0 1],
        "ον" => [3 784],
        "υν" => [2 345],
        "ων" => [2 83],
        "ᾰν" => [1 70],
    } listed {}, true, None),
    // IMPERFECT_MID_2_DU, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_MID_2_DU, [IMPERFECT_ACT_2_PL], [("~τε", "~σθον")], rules {
        "" => [0 1283],
    } listed {}, true, None),
    // IMPERFECT_MID_2_PL, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_2_PL, [IMPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1446],
    } listed {}, true, None),
    // IMPERFECT_MID_3_SG, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_SG, [IMPERFECT_MID_2_DU], [("~σθον", "~το"), ("~τον", "~ει")], rules {
        "" => [0 1445, 1 1],
    } listed {}, true, None),
    // IMPERFECT_MID_3_DU, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_DU, [IMPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1445],
    } listed {}, true, None),
    // IMPERFECT_MID_3_PL, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_MID_3_PL, [IMPERFECT_MID_1_PL], [("~μεθα", "~ντο"), ("~μεθᾰ", "~ντο"), ("~μεν", "~σᾰν")], rules {
        "" => [1 1440, 0 4, 2 1],
        "α" => [0 4],
        "ᾰ" => [1 1440],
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
        "" => [0 1386],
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
    // FUTURE_IND_ACT_1_SG, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_IND_ACT_1_SG, [FUTURE_OPT_ACT_1_PL], [("~οιμεν", "~ω"), ("~οιμες", "~ω"), ("~ῳμεν", "~ω")], rules {
        "" => [0 1200, 1 4, 2 2],
        "ν" => [0 1200, 2 2],
        "ῳμεν" => [2 2],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_IND_ACT_1_DU, from FUTURE_IND_ACT_1_PL. Few or no words have it: changed as FUTURE_IND_ACT_2_PL is into FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_1_DU, [FUTURE_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1207],
    } listed {}, true, Some((FUTURE_IND_ACT_2_PL, FUTURE_IND_ACT_2_DU))),
    // FUTURE_IND_ACT_1_PL, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_ACT_1_PL, [FUTURE_OPT_ACT_1_SG], [("~ιην", "~υμεν"), ("~ιμῐ", "~μεν"), ("~ιμῐ", "~μες"), ("~ῳην", "~ωμεν")], rules {
        "" => [1 986, 0 214, 2 4, 3 2],
        "ν" => [0 214, 3 2],
        "ιην" => [0 214],
        "ῳην" => [3 2],
        "ῐ" => [1 986, 2 4],
        "εοιμῐ" => [1 5, 2 4],
    } listed {
        2 => [
            "ἐκστᾱσεοιμῐ",
        ],
    }, true, None),
    // FUTURE_IND_ACT_2_SG, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_IND_ACT_2_SG, [FUTURE_OPT_ACT_1_PL], [("~οιμεν", "~εις"), ("~οιμες", "~ις"), ("~ῳμεν", "~ᾳς")], rules {
        "" => [0 1200, 1 4, 2 2],
        "ν" => [0 1200, 2 2],
        "ῳμεν" => [2 2],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_IND_ACT_2_DU, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_ACT_2_DU, [FUTURE_OPT_ACT_1_SG], [("~οιην", "~ειτον"), ("~οιμῐ", "~ετον"), ("~οιμῐ", "~ιτον"), ("~ῳην", "~ᾱτον")], rules {
        "" => [1 986, 0 214, 2 4, 3 2],
        "ν" => [0 214, 3 2],
        "ιην" => [0 214],
        "ῳην" => [3 2],
        "ῐ" => [1 986, 2 4],
        "εοιμῐ" => [1 5, 2 4],
    } listed {
        2 => [
            "ἐκστᾱσεοιμῐ",
        ],
    }, true, None),
    // FUTURE_IND_ACT_2_PL, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_2_PL, [FUTURE_IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1207],
    } listed {}, true, None),
    // FUTURE_IND_ACT_3_SG, from FUTURE_IND_ACT_2_SG.
    relation!(FUTURE_IND_ACT_3_SG, [FUTURE_IND_ACT_2_SG], [("~ς", "~")], rules {
        "" => [0 1206],
    } listed {}, true, None),
    // FUTURE_IND_ACT_3_DU, from FUTURE_IND_ACT_2_DU.
    relation!(
        FUTURE_IND_ACT_3_DU,
        [FUTURE_IND_ACT_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_IND_ACT_3_PL, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_IND_ACT_3_PL, [FUTURE_OPT_ACT_1_PL], [("~ιμεν", "~υσῐ"), ("~ιμες", "~ντῐ"), ("~ῳμεν", "~ωσῐ")], rules {
        "" => [0 1199, 1 4, 2 2],
        "ν" => [0 1199, 2 2],
        "ῳμεν" => [2 2],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_IND_MID_1_SG, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_IND_MID_1_SG, [FUTURE_OPT_MID_1_SG], [("~ιμην", "~μαι"), ("~ιμην", "~υμαι"), ("~ιμᾱν", "~μαι")], rules {
        "" => [0 1090, 1 241, 2 4],
        "ην" => [0 1090, 1 241],
        "ιοιμην" => [1 11],
        "λοιμην" => [1 23],
        "μοιμην" => [1 10],
        "νοιμην" => [1 60],
        "ξοιμην" => [0 150, 1 2],
        "ροιμην" => [1 19],
        "σοιμην" => [0 832, 1 7],
        "ψοιμην" => [0 101],
        "ῐοιμην" => [1 101],
        "ᾱν" => [2 4],
    } listed {
        1 => [
            "γνωσοιμην", "εκφευξοιμην",
        ],
    }, true, None),
    // FUTURE_IND_MID_1_DU, from FUTURE_IND_MID_1_PL. Few or no words have it: changed as FUTURE_IND_MID_2_PL is into FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_1_DU, [FUTURE_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1336],
    } listed {}, true, Some((FUTURE_IND_MID_2_PL, FUTURE_IND_MID_2_DU))),
    // FUTURE_IND_MID_1_PL, from FUTURE_IND_MID_1_SG.
    relation!(FUTURE_IND_MID_1_PL, [FUTURE_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_SG, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_IND_MID_2_SG, [FUTURE_OPT_MID_1_SG], [("~εοιμᾱν", "~ῃ"), ("~οιμην", "~ει"), ("~οιμην", "~ῃ")], rules {
        "" => [2 1089, 1 241, 0 4],
        "ην" => [2 1089, 1 241],
        "ιοιμην" => [1 11],
        "λοιμην" => [1 23],
        "μοιμην" => [1 10],
        "νοιμην" => [1 60],
        "ξοιμην" => [2 150, 1 2],
        "ροιμην" => [1 19],
        "σοιμην" => [2 832, 1 7],
        "ψοιμην" => [2 100],
        "ῐοιμην" => [1 101],
        "ᾱν" => [0 4],
    } listed {
        1 => [
            "γνωσοιμην", "εκφευξοιμην",
        ],
    }, true, None),
    // FUTURE_IND_MID_2_DU, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_IND_MID_2_DU, [FUTURE_OPT_MID_1_SG], [("~οιμην", "~εισθον"), ("~οιμην", "~εσθον"), ("~οιμᾱν", "~ισθον")], rules {
        "" => [1 1090, 0 241, 2 4],
        "ην" => [1 1090, 0 241],
        "ιοιμην" => [0 11],
        "λοιμην" => [0 23],
        "μοιμην" => [0 10],
        "νοιμην" => [0 60],
        "ξοιμην" => [1 150, 0 2],
        "ροιμην" => [0 19],
        "σοιμην" => [1 832, 0 7],
        "ψοιμην" => [1 101],
        "ῐοιμην" => [0 101],
        "ᾱν" => [2 4],
    } listed {
        0 => [
            "γνωσοιμην", "εκφευξοιμην",
        ],
    }, true, None),
    // FUTURE_IND_MID_2_PL, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_2_PL, [FUTURE_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // FUTURE_IND_MID_3_SG, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_3_SG, [FUTURE_IND_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1335],
    } listed {}, true, None),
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
        "" => [0 1336],
    } listed {}, true, None),
    // FUTURE_IND_PASS_1_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(FUTURE_IND_PASS_1_SG, [AORIST_SUBJ_PASS_3_SG], [("~εφθῃ", "~απησομαι"), ("~ῐσθῃ", "~ισθησομαι"), ("~ῡνθῃ", "~ῠνθησομαι"), ("~α~ῃ", "~ᾰ~ησομαι"), ("~ι~ῃ", "~ῐ~ησομαι"), ("~σθῃ", "~θησομαι"), ("~φθῃ", "~πησομαι"), ("~ᾰθῃ", "~ησομαι"), ("~θῃ", "~ησομαι"), ("~θῃ", "~σθησομαι"), ("~θῃ", "~σομαι"), ("ἐ~ῃ", "~ησομαι"), ("~ῃ", "~ησησομαι"), ("~ῃ", "~ησομαι")], rules {
        "" => [13 801, 8 8, 11 7, 5 5, 7 5, 2 4, 12 4, 0 3, 1 2, 3 2, 4 2, 6 2, 9 2, 10 2],
        "ηθῃ" => [13 253, 11 6, 10 2, 9 1],
        "νθῃ" => [13 13, 2 4, 8 1],
        "σθῃ" => [13 225, 5 5, 1 2, 3 2, 12 1],
        "ησθῃ" => [13 9, 5 4],
        "φθῃ" => [13 43, 8 6, 0 3, 6 2],
        "εφθῃ" => [13 4, 0 3, 6 2],
        "ᾰθῃ" => [13 8, 7 5],
    } listed {
        2 => [
            "πλᾰτῡνθῃ",
        ],
        7 => [
            "περῐστᾰθῃ",
        ],
        13 => [
            "ἐκτεθῃ", "ἐκχυθῃ", "ἐξᾱρθῃ", "ἐρᾰσθῃ",
        ],
    }, false, None),
    // FUTURE_IND_PASS_1_DU, from FUTURE_IND_PASS_1_SG. Few or no words have it: changed as FUTURE_IND_PASS_2_SG is into FUTURE_IND_PASS_2_DU.
    relation!(FUTURE_IND_PASS_1_DU, [FUTURE_IND_PASS_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 939],
    } listed {}, true, Some((FUTURE_IND_PASS_2_SG, FUTURE_IND_PASS_2_DU))),
    // FUTURE_IND_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~ῃ")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθον")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθε")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_IND_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εται")], rules {
        "" => [0 939],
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
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_1_SG, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_1_SG, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιην"), ("~ω", "~οιμῐ"), ("~ω", "~ῳην")], rules {
        "" => [1 990, 0 214, 2 2],
        "ιω" => [0 9],
        "λω" => [0 18],
        "μω" => [0 7],
        "νω" => [0 56],
        "ξω" => [1 134],
        "ρω" => [0 19],
        "σω" => [1 766, 0 2],
        "ψω" => [1 80, 0 1],
        "ϊω" => [0 3],
        "ῐω" => [0 96, 2 1],
    } listed {
        2 => [
            "σκεδω", "σκῐω",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_1_DU, from FUTURE_OPT_ACT_1_PL. Few or no words have it: changed as FUTURE_OPT_ACT_2_PL is into FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_1_DU, [FUTURE_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1206],
    } listed {}, true, Some((FUTURE_OPT_ACT_2_PL, FUTURE_OPT_ACT_2_DU))),
    // FUTURE_OPT_ACT_1_PL, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_ACT_1_PL, [FUTURE_OPT_MID_1_SG], [("~ῐφησοιμην", "~ῑψοιμεν"), ("~ην", "~εν"), ("~ᾱν", "~ες")], rules {
        "" => [1 1110, 2 4, 0 2],
        "ᾱν" => [2 4],
    } listed {
        0 => [
            "ῥῐφησοιμην",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_2_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [0 990, 1 216],
        "ν" => [1 216],
        "ῐ" => [0 990],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_2_DU, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_OPT_ACT_2_DU, [FUTURE_OPT_ACT_1_PL], [("~μεν", "~τον"), ("~μες", "~τον")], rules {
        "" => [0 1202, 1 4],
        "ν" => [0 1202],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_2_PL, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_OPT_ACT_2_PL, [FUTURE_OPT_ACT_1_PL], [("~μεν", "~τε"), ("~μες", "~τε")], rules {
        "" => [0 1202, 1 4],
        "ν" => [0 1202],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_3_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 990, 1 216],
        "ν" => [1 216],
        "ῐ" => [0 990],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_DU, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_OPT_ACT_3_DU, [FUTURE_OPT_ACT_1_PL], [("~μεν", "~την"), ("~μες", "~τᾱν")], rules {
        "" => [0 1202, 1 4],
        "ν" => [0 1202],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_PL, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_OPT_ACT_3_PL, [FUTURE_OPT_ACT_1_PL], [("~μεν", "~εν"), ("~μες", "~εν")], rules {
        "" => [0 1202, 1 4],
        "ν" => [0 1202],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_1_SG, from AORIST_SUBJ_MID_1_PL.
    relation!(FUTURE_OPT_MID_1_SG, [AORIST_SUBJ_MID_1_PL], [("~ενεγκωμεθᾰ", "~οισοιμην"), ("ενεγκωμεθᾰ~", "οισοιμην~"), ("~τᾰσχωμεθᾰ", "~θεξοιμην"), ("~ῐκησωμεθᾰ", "~ιῐησοιμην"), ("~γᾰγωμεθᾰ", "~ξοιμην"), ("~ελωμεθᾰ", "~αιρησοιμην"), ("~εσωμεθᾰ", "~ησοιμην"), ("~εσωμεθᾰ", "~οιμην"), ("~ηλωμεθᾰ", "~ᾰλοιμην"), ("~ηνωμεθᾰ", "~ᾰνοιμην"), ("~ησωμεθᾰ", "~οιμην"), ("~ησωμεθᾰ", "~ᾱσεοιμᾱν"), ("~ιλωμεθᾰ", "~λοιμην"), ("~ινωμεθᾰ", "~νοιμην"), ("~ιπωμεθᾰ", "~ροιμην"), ("~ιρωμεθᾰ", "~ροιμην"), ("~ᾰβωμεθᾰ", "~ηψοιμην"), ("~ᾰσωμεθᾰ", "~οιμην"), ("~ᾱνωμεθᾰ", "~ανοιμην"), ("~ᾱνωμεθᾰ", "~ᾰνοιμην"), ("~ῐδωμεθᾰ", "~οψοιμην"), ("~ῐπωμεθᾰ", "~ειψοιμην"), ("~ῑνωμεθᾰ", "~ῐνοιμην"), ("~ῑψωμεθᾰ", "~ῐφησοιμην"), ("~ῠγωμεθᾰ", "~ευξοιμην"), ("~ῠθωμεθᾰ", "~ευσοιμην"), ("~ῠχωμεθᾰ", "~ευξοιμην"), ("~ῡνωμεθᾰ", "~ῠνοιμην"), ("~θωμεθᾰ", "~σοιμην"), ("~κωμεθᾰ", "~ξοιμην"), ("~κωμεθᾰ", "~σοιμην"), ("~σωμεθᾰ", "~οιμην"), ("ἐ~ωμεθᾰ", "~οιμην"), ("~ωμεθᾰ", "~ησοιμην"), ("~ωμεθᾰ", "~οιμην"), ("~μεθᾰ", "~σοιμην")], rules {
        "" => [34 866, 31 110, 33 25, 27 14, 16 9, 19 7, 9 6, 15 6, 5 5, 7 5, 18 5, 35 5, 11 4, 17 4, 20 4, 22 4, 29 4, 32 4, 0 3, 1 3, 12 3, 13 3, 21 3, 26 3, 30 3, 2 2, 3 2, 4 2, 6 2, 8 2, 10 2, 14 2, 23 2, 24 2, 25 2, 28 2],
        "βωμεθᾰ" => [16 9],
        "γωμεθᾰ" => [4 2, 24 2],
        "δωμεθᾰ" => [35 5, 20 4, 33 1],
        "θωμεθᾰ" => [33 6, 25 2, 28 2],
        "κωμεθᾰ" => [29 4, 0 3, 1 3, 30 3],
        "λωμεθᾰ" => [34 10, 5 5, 12 3, 8 2, 33 1],
        "νωμεθᾰ" => [27 14, 34 11, 19 7, 33 7, 9 6, 18 5, 22 4, 13 3],
        "ενωμεθᾰ" => [33 4],
        "ηνωμεθᾰ" => [9 6],
        "ινωμεθᾰ" => [13 3],
        "ᾱνωμεθᾰ" => [19 7, 18 5],
        "ῑνωμεθᾰ" => [22 4, 33 1],
        "ῡνωμεθᾰ" => [27 14, 34 2],
        "ξωμεθᾰ" => [34 102, 32 1, 33 1],
        "πωμεθᾰ" => [21 3, 14 2],
        "ρωμεθᾰ" => [15 6, 33 4, 34 3],
        "σωμεθᾰ" => [34 664, 31 110, 7 5, 11 4, 17 4, 32 3, 3 2, 6 2, 10 2],
        "εσωμεθᾰ" => [34 16, 7 5, 6 2, 31 1],
        "ησωμεθᾰ" => [34 319, 11 4, 3 2, 10 2, 32 2],
        "υσωμεθᾰ" => [34 84, 32 1],
        "ωσωμεθᾰ" => [34 87, 31 1],
        "ᾰσωμεθᾰ" => [34 69, 17 4],
        "ῐσωμεθᾰ" => [31 97, 34 11],
        "τωμεθᾰ" => [33 3],
        "χωμεθᾰ" => [26 3, 2 2, 33 1],
        "ψωμεθᾰ" => [34 69, 23 2],
    } listed {
        0 => [
            "ἐξενεγκωμεθᾰ",
        ],
        8 => [
            "ψηλωμεθᾰ", "ἰηλωμεθᾰ",
        ],
        24 => [
            "εκφῠγωμεθᾰ",
        ],
        25 => [
            "σελῠθωμεθᾰ",
        ],
        30 => [
            "επῐθηκωμεθᾰ", "νεπῐθηκωμεθᾰ", "ῐθηκωμεθᾰ",
        ],
        33 => [
            "ἀλεξωμεθᾰ", "ἐκθωμεθᾰ",
        ],
        34 => [
            "ἀλεξωμεθᾰ", "ἐξᾱρωμεθᾰ",
        ],
    }, false, None),
    // FUTURE_OPT_MID_1_DU, from FUTURE_OPT_MID_1_SG. Few or no words have it: changed as FUTURE_OPT_MID_2_SG is into FUTURE_OPT_MID_2_DU.
    relation!(FUTURE_OPT_MID_1_DU, [FUTURE_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1336],
    } listed {}, true, Some((FUTURE_OPT_MID_2_SG, FUTURE_OPT_MID_2_DU))),
    // FUTURE_OPT_MID_1_PL, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_1_PL, [FUTURE_OPT_MID_1_SG], [("~ην", "~εθᾰ"), ("~ᾱν", "~εθᾰ")], rules {
        "" => [0 1332, 1 4],
        "ην" => [0 1332],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_SG, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_2_SG, [FUTURE_OPT_MID_1_SG], [("~μην", "~ο"), ("~μᾱν", "~ο")], rules {
        "" => [0 1332, 1 4],
        "ην" => [0 1332],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_DU, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_2_DU, [FUTURE_OPT_MID_1_SG], [("~μην", "~σθον"), ("~μᾱν", "~σθον")], rules {
        "" => [0 1332, 1 4],
        "ην" => [0 1332],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_PL, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_2_PL, [FUTURE_OPT_MID_1_SG], [("~μην", "~σθε"), ("~μᾱν", "~σθε")], rules {
        "" => [0 1332, 1 4],
        "ην" => [0 1332],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_SG, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_3_SG, [FUTURE_OPT_MID_1_SG], [("~μην", "~το"), ("~μᾱν", "~το")], rules {
        "" => [0 1332, 1 4],
        "ην" => [0 1332],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_DU, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_3_DU, [FUTURE_OPT_MID_1_SG], [("~μ~", "~σθ~")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_PL, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_3_PL, [FUTURE_OPT_MID_1_SG], [("~μην", "~ντο"), ("~μᾱν", "~ντο")], rules {
        "" => [0 1332, 1 4],
        "ην" => [0 1332],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμην")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_DU, from FUTURE_OPT_PASS_1_SG. Few or no words have it: changed as FUTURE_OPT_PASS_2_SG is into FUTURE_OPT_PASS_2_DU.
    relation!(FUTURE_OPT_PASS_1_DU, [FUTURE_OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 939],
    } listed {}, true, Some((FUTURE_OPT_PASS_2_SG, FUTURE_OPT_PASS_2_DU))),
    // FUTURE_OPT_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμεθᾰ")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιο")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθον")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθε")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιτο")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθην")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιντο")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // AORIST_IND_ACT_1_SG, from AORIST_IND_ACT_3_PL.
    relation!(AORIST_IND_ACT_1_SG, [AORIST_IND_ACT_3_PL], [("~εσᾰν", "~ηκᾰ"), ("~οσᾰν", "~ωκᾰ"), ("~σᾰν", "~ν"), ("~ν", "~"), ("~", "~")], rules {
        "" => [3 1241, 4 111, 2 15, 0 2, 1 2],
        "ον" => [4 111],
        "ᾰν" => [3 1241, 2 15, 0 2, 1 2],
        "εσᾰν" => [3 30, 0 2],
        "βησᾰν" => [3 4, 2 3],
        "οσᾰν" => [3 4, 1 2],
        "ωσᾰν" => [3 96, 2 6],
        "γνωσᾰν" => [2 4],
    } listed {
        0 => [
            "ενεθεσᾰν", "ἐθεσᾰν",
        ],
        1 => [
            "ἀπεδοσᾰν", "ἐδοσᾰν",
        ],
        2 => [
            "εἰσᾰνεβησᾰν", "ξῠνεστησᾰν", "ἀμφεστησᾰν", "ἐτλησᾰν", "ἑᾱλωσᾰν",
        ],
    }, true, None),
    // AORIST_IND_ACT_1_DU, from AORIST_IND_ACT_1_PL. Few or no words have it: changed as AORIST_IND_ACT_2_PL is into AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_1_DU, [AORIST_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1375],
    } listed {}, true, Some((AORIST_IND_ACT_2_PL, AORIST_IND_ACT_2_DU))),
    // AORIST_IND_ACT_1_PL, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_1_PL, [AORIST_IND_ACT_1_SG], [("~ηκᾰ", "~εμεν"), ("~ωκᾰ", "~ομεν"), ("~ν", "~μεν"), ("~", "~μεν")], rules {
        "" => [3 1241, 2 126, 0 2, 1 2],
        "ν" => [2 126],
        "ᾰ" => [3 1241, 0 2, 1 2],
        "κᾰ" => [3 17, 0 2, 1 2],
        "σᾰ" => [3 911],
    } listed {
        0 => [
            "ενεθηκᾰ", "ἐθηκᾰ",
        ],
        1 => [
            "ἀπεδωκᾰ", "ἐδωκᾰ",
        ],
    }, true, None),
    // AORIST_IND_ACT_2_SG, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_2_SG, [AORIST_IND_ACT_1_SG], [("~ον", "~ες"), ("~ν", "~ς"), ("~", "~ς")], rules {
        "" => [2 1246, 0 111, 1 15],
        "ν" => [0 111, 1 15],
        "ην" => [1 7],
        "ον" => [0 111],
        "ων" => [1 6],
        "ᾰ" => [2 1246],
    } listed {}, true, None),
    // AORIST_IND_ACT_2_DU, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_2_DU, [AORIST_IND_ACT_1_SG], [("~ηκᾰ", "~ετον"), ("~ωκᾰ", "~οτον"), ("~ον", "~ετον"), ("~ν", "~τον"), ("~", "~τον")], rules {
        "" => [4 1241, 2 111, 3 15, 0 2, 1 2],
        "ν" => [2 111, 3 15],
        "ην" => [3 7],
        "ον" => [2 111],
        "ων" => [3 6],
        "ᾰ" => [4 1241, 0 2, 1 2],
        "κᾰ" => [4 17, 0 2, 1 2],
        "σᾰ" => [4 911],
    } listed {
        0 => [
            "ενεθηκᾰ", "ἐθηκᾰ",
        ],
        1 => [
            "ἀπεδωκᾰ", "ἐδωκᾰ",
        ],
    }, true, None),
    // AORIST_IND_ACT_2_PL, from AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_2_PL, [AORIST_IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1375],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_SG, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_3_SG, [AORIST_IND_ACT_1_SG], [("~ον", "~ε"), ("~ν", "~"), ("~ᾰ", "~ε")], rules {
        "" => [2 1246, 0 111, 1 15],
        "ν" => [0 111, 1 15],
        "ην" => [1 7],
        "ον" => [0 111],
        "ων" => [1 6],
        "ᾰ" => [2 1246],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_DU, from AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_3_DU, [AORIST_IND_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1375],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_PL, from IMPERFECT_ACT_3_SG.
    relation!(AORIST_IND_ACT_3_PL, [IMPERFECT_ACT_3_SG], [("~υγχᾰνε", "~ῠχον"), ("~γχᾰνε", "~χον"), ("~θῑστη", "~τεστησᾰν"), ("~μβᾰνε", "~βον"), ("~νθᾰνε", "~θον"), ("~τῐθει", "~θηκᾰν"), ("~αινε", "~ηνᾰν"), ("~αινε", "~ησᾰν"), ("~αινε", "~ᾱνᾰν"), ("~ειπε", "~ῐπον"), ("~ευγε", "~ῠγον"), ("~λεγε", "~ιπον"), ("~φερε", "ην~γκᾰν"), ("~ᾰλλε", "~ηλᾰν"), ("~ῃρει", "~ειλον"), ("~ῐδου", "~οσᾰν"), ("~ῑστη", "~εστησᾰν"), ("ε~ινε", "ἐ~νᾰν"), ("ετ~χε", "εθ~ξᾰν"), ("~αζε", "~ᾰσᾰν"), ("~γνῡ", "~ξᾰν"), ("~ιζε", "~ῐσᾰν"), ("~ινε", "~νᾰν"), ("~ιχε", "~σχον"), ("~λλε", "~ιλᾰν"), ("~ννῡ", "~σᾰν"), ("~πτε", "~ψᾰν"), ("~σκε", "~ξᾰν"), ("~σσε", "~ξον"), ("~σσε", "~ξᾰν"), ("~ττε", "~ξᾰν"), ("~ᾰνε", "~ησᾰν"), ("~ᾰνε", "~ον"), ("~ῑει", "~ηκᾰν"), ("~ῠνε", "~ῡνᾰν"), ("~ῳζε", "~ωσᾰν"), ("~βε", "~ψᾰν"), ("~γε", "~ξᾰν"), ("~δε", "~σᾰν"), ("~εε", "~ησᾰν"), ("~ει", "~ησᾰν"), ("~ει", "ἐ~ησᾰν"), ("~ζε", "~γξᾰν"), ("~ζε", "~ξᾰν"), ("~ζε", "~σᾰν"), ("~θε", "~σᾰν"), ("~ιε", "~υσᾰν"), ("~κε", "~ξᾰν"), ("~λε", "~ον"), ("~με", "~ιμᾰν"), ("~νε", "~ινᾰν"), ("~νε", "~ον"), ("~νε", "~σᾰν"), ("~νῡ", "~σᾰν"), ("~ου", "~ωσᾰν"), ("~πε", "~ψᾰν"), ("~σε", "~ᾰν"), ("~φε", "~ψᾰν"), ("~χε", "~ξᾰν"), ("~ᾰε", "~ησᾰν"), ("~ῠε", "~ῡσᾰν"), ("~ῡε", "~ῠσᾰν"), ("~ε", "~ησᾰν"), ("~ε", "~σᾰν"), ("~ε", "~ᾰγον"), ("~ε", "~ᾰν"), ("~ι", "~σᾰν"), ("~ι", "~υσᾰν"), ("~ι", "~ᾰν"), ("~υ", "~σᾰν"), ("~ᾱ", "~ασᾰν"), ("~ᾱ", "~ησᾰν"), ("~ᾱ", "~ᾰσᾰν"), ("~", "~σᾰν")], rules {
        "" => [40 242, 44 185, 63 118, 54 74, 71 55, 65 37, 26 33, 29 27, 37 21, 66 18, 43 17, 73 17, 55 15, 62 14, 20 11, 57 11, 58 11, 6 10, 8 10, 47 10, 25 9, 3 7, 14 7, 45 7, 60 7, 23 6, 33 6, 38 6, 39 6, 13 5, 16 5, 34 5, 36 5, 56 5, 67 5, 2 4, 19 4, 35 4, 51 4, 72 4, 5 3, 7 3, 9 3, 12 3, 15 3, 21 3, 24 3, 42 3, 61 3, 68 3, 0 2, 1 2, 4 2, 10 2, 11 2, 17 2, 18 2, 22 2, 27 2, 28 2, 30 2, 31 2, 32 2, 41 2, 46 2, 48 2, 49 2, 50 2, 52 2, 53 2, 59 2, 64 2, 69 2, 70 2],
        "ε" => [44 185, 63 118, 65 37, 26 33, 29 27, 37 21, 43 17, 55 15, 62 14, 57 11, 58 11, 6 10, 8 10, 47 10, 3 7, 45 7, 60 7, 23 6, 38 6, 39 6, 13 5, 34 5, 36 5, 56 5, 19 4, 35 4, 51 4, 7 3, 9 3, 12 3, 21 3, 24 3, 42 3, 61 3, 0 2, 1 2, 4 2, 10 2, 11 2, 17 2, 18 2, 22 2, 27 2, 28 2, 30 2, 31 2, 32 2, 46 2, 48 2, 49 2, 50 2, 52 2, 59 2, 64 2, 73 1],
        "βε" => [36 5],
        "γε" => [37 21, 10 2, 11 2, 64 2],
        "υγε" => [10 2],
        "δε" => [38 6, 62 1, 73 1],
        "εε" => [39 6, 63 2, 65 1],
        "ζε" => [44 185, 43 17, 19 4, 35 4, 21 3, 42 3, 62 2],
        "αζε" => [19 4, 44 2],
        "ιζε" => [44 10, 21 3],
        "ῐζε" => [44 101, 43 4],
        "ῳζε" => [35 4],
        "θε" => [45 7],
        "ιε" => [63 5, 46 2],
        "κε" => [47 10, 27 2, 62 1],
        "λε" => [62 6, 13 5, 24 3, 48 2],
        "με" => [49 2],
        "νε" => [65 24, 6 10, 8 10, 3 7, 34 5, 51 4, 7 3, 0 2, 1 2, 4 2, 17 2, 22 2, 31 2, 32 2, 50 2, 52 2],
        "ενε" => [50 2],
        "ινε" => [6 10, 8 10, 65 5, 7 3, 17 2, 22 2],
        "εινε" => [65 4],
        "μνε" => [51 3],
        "ᾰνε" => [3 7, 0 2, 1 2, 4 2, 31 2, 32 2, 52 1],
        "βᾰνε" => [3 7],
        "ῠνε" => [34 5],
        "ῡνε" => [65 16, 52 1],
        "πε" => [55 15, 9 3],
        "ρε" => [65 9, 12 3, 62 2, 63 1],
        "ερε" => [12 3],
        "ειρε" => [65 7],
        "σε" => [29 27, 56 5, 28 2],
        "τε" => [26 33, 30 2],
        "πτε" => [26 33],
        "ττε" => [30 2],
        "υε" => [63 80],
        "φε" => [57 11],
        "χε" => [58 11, 23 6, 18 2, 65 2],
        "ιχε" => [23 6, 58 1],
        "ᾰε" => [59 2],
        "ῑε" => [63 5],
        "ῠε" => [60 7, 63 2],
        "ῡε" => [63 20, 61 3],
        "η" => [73 7, 16 5, 2 4],
        "τη" => [16 5, 2 4],
        "ι" => [40 242, 66 18, 14 7, 33 6, 67 5, 5 3, 68 3, 41 2],
        "γει" => [40 33],
        "θει" => [40 11, 5 3, 41 1],
        "λει" => [40 14, 66 9, 67 3, 68 1],
        "πλει" => [67 3],
        "ᾰλει" => [66 8, 40 1],
        "ρει" => [40 36, 14 7],
        "ῃρει" => [14 7],
        "ῑει" => [33 6],
        "υ" => [54 74, 15 3, 69 2],
        "δου" => [15 3, 54 2],
        "ᾱ" => [71 55, 73 9, 72 4, 70 2],
        "λᾱ" => [72 3, 71 2, 70 1],
        "νᾱ" => [71 10],
        "ῡ" => [20 11, 25 9, 53 2],
        "γνῡ" => [20 11],
        "ννῡ" => [25 9],
    } listed {
        5 => [
            "επετῐθει", "ετῐθει", "νεπετῐθει",
        ],
        10 => [
            "εξεφευγε",
        ],
        15 => [
            "προυδῐδου", "ἀπεδῐδου", "ἐδῐδου",
        ],
    }, false, None),
    // AORIST_IND_MID_1_SG, from AORIST_IND_ACT_1_PL.
    relation!(AORIST_IND_MID_1_SG, [AORIST_IND_ACT_1_PL], [("~ημεν", "~ᾰμην"), ("~μεν", "~σᾰμην"), ("ἠ~εν", "η~ην"), ("~εν", "~ην")], rules {
        "" => [3 1197, 0 3, 1 3, 2 3],
        "ημεν" => [0 3, 1 1],
    } listed {
        0 => [
            "ξῠνεστημεν", "ἀμφεστημεν", "ἀπᾰνεστημεν",
        ],
        1 => [
            "ἐγνωμεν", "ἐφῡμεν",
        ],
        3 => [
            "ἠγᾰγομεν", "ἠειρᾰμεν", "ἠλθησᾰμεν", "ἠλσᾰμεν", "ἠνεγκᾰμεν", "ἠρᾰμεν",
        ],
    }, true, None),
    // AORIST_IND_MID_1_DU, from AORIST_IND_MID_1_SG. Few or no words have it: changed as AORIST_IND_MID_3_SG is into AORIST_IND_MID_3_DU.
    relation!(AORIST_IND_MID_1_DU, [AORIST_IND_MID_1_SG], [("~το", "~σθην")], rules {
        "" => [0 1334],
    } listed {}, true, Some((AORIST_IND_MID_3_SG, AORIST_IND_MID_3_DU))),
    // AORIST_IND_MID_1_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_1_PL, [AORIST_IND_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1334],
    } listed {}, true, None),
    // AORIST_IND_MID_2_SG, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_SG, [AORIST_IND_MID_1_SG], [("~εμην", "~ου"), ("~ᾰμην", "~ω"), ("~μην", "~υ")], rules {
        "" => [1 1223, 2 105, 0 4],
        "εμην" => [0 4],
        "ομην" => [2 105],
        "ᾰμην" => [1 1223],
    } listed {}, true, None),
    // AORIST_IND_MID_2_DU, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_DU, [AORIST_IND_MID_1_SG], [("~ομην", "~εσθον"), ("~μην", "~σθον")], rules {
        "" => [1 1234, 0 100],
        "ομην" => [0 100, 1 5],
        "εδομην" => [1 3],
        "ᾰμην" => [1 1224],
    } listed {
        1 => [
            "προυδομην", "ἐδομην",
        ],
    }, true, None),
    // AORIST_IND_MID_2_PL, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_2_PL, [AORIST_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1334],
    } listed {}, true, None),
    // AORIST_IND_MID_3_SG, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_SG, [AORIST_IND_MID_2_DU], [("~σθον", "~το")], rules {
        "" => [0 1334],
    } listed {}, true, None),
    // AORIST_IND_MID_3_DU, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_DU, [AORIST_IND_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1334],
    } listed {}, true, None),
    // AORIST_IND_MID_3_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_3_PL, [AORIST_IND_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1334],
    } listed {}, true, None),
    // AORIST_IND_PASS_1_SG, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_1_SG, [AORIST_IND_PASS_2_DU], [("~τον", "~ν")], rules {
        "" => [0 1067],
    } listed {}, true, None),
    // AORIST_IND_PASS_1_DU, from AORIST_IND_PASS_1_SG. Few or no words have it: changed as AORIST_IND_PASS_2_SG is into AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_1_DU, [AORIST_IND_PASS_1_SG], [("~ς", "~τον")], rules {
        "" => [0 1067],
    } listed {}, true, Some((AORIST_IND_PASS_2_SG, AORIST_IND_PASS_2_DU))),
    // AORIST_IND_PASS_1_PL, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_1_PL, [AORIST_IND_PASS_2_DU], [("~τον", "~μεν")], rules {
        "" => [0 1067],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_SG, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_2_SG, [AORIST_IND_PASS_2_DU], [("~τον", "~ς")], rules {
        "" => [0 1067],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_DU, from AORIST_SUBJ_PASS_2_DU.
    relation!(AORIST_IND_PASS_2_DU, [AORIST_SUBJ_PASS_2_DU], [("~μπολεμηθητον", "~νεπολεμηθητον"), ("~ᾰσκευᾰσθητον", "~εσκευᾰσθητον"), ("~ᾰστᾰθητον", "~εστᾰθητον"), ("~οφθητον", "~ωφθητον"), ("~αι~", "~ῃ~"), ("~οι~", "~ῳ~"), ("δῐᾰ~", "δῐε~"), ("ἀνᾰ~", "ἀνε~"), ("ἀνᾰ~", "ἀνη~"), ("ἀπο~", "ἀπε~"), ("ἐπῐ~", "ἐπε~"), ("~α~", "~ε~"), ("~ᾰ~", "~ε~"), ("~ῐ~", "~ε~"), ("λᾰ~", "ἐλα~"), ("ἐκ~", "ἐκε~"), ("ἐμ~", "ἐνε~"), ("ἐν~", "ἐνε~"), ("α~", "ε~"), ("γ~", "ἐ~"), ("ε~", "η~"), ("ι~", "ε~"), ("ο~", "ω~"), ("σ~", "σε~"), ("ἀ~", "ε~"), ("ἀ~", "η~"), ("ἐ~", "~"), ("ἐ~", "εἰ~"), ("ὠ~", "ἐω~"), ("~", "~"), ("~", "ἐ~"), ("~", "ἐ‹~"), ("~", "ἠ~")], rules {
        "" => [31 835, 29 57, 24 11, 4 6, 25 6, 12 5, 26 5, 2 4, 9 4, 18 4, 21 4, 3 3, 5 3, 7 3, 10 3, 11 3, 23 3, 27 3, 28 3, 0 2, 1 2, 6 2, 8 2, 13 2, 14 2, 15 2, 16 2, 17 2, 19 2, 20 2, 22 2, 30 2, 32 2],
        "εθητον" => [31 6, 4 5, 18 1, 29 1],
        "ικηθητον" => [5 2],
        "οφθητον" => [3 3],
        "νεχθητον" => [20 2, 31 1],
        "τᾰθητον" => [31 5, 2 4, 6 1, 7 1, 9 1, 10 1, 13 1, 17 1],
        "αλῠθητον" => [11 2],
    } listed {
        25 => [
            "ἀγωνῐσθητον",
        ],
        29 => [
            "ειλκυσθητον", "ἡσθητον", "ἡσσηθητον",
        ],
        31 => [
            "αἰνῐχθητον", "εκτεθητον", "οἰηθητον", "σκλητον", "σσῠθητον", "στορεσθητον", "στᾰθητον",
            "στᾰλητον", "σῠθητον", "ἀγγελθητον", "ἀγᾰσθητον", "ἀερθητον", "ἀμειφθητον", "ἐκτεθητον",
            "ἐρᾰσθητον",
        ],
    }, false, None),
    // AORIST_IND_PASS_2_PL, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_2_PL, [AORIST_IND_PASS_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1067],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_SG, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_3_SG, [AORIST_IND_PASS_2_DU], [("~τον", "~")], rules {
        "" => [0 1067],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_DU, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_3_DU, [AORIST_IND_PASS_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1067],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_PL, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_3_PL, [AORIST_IND_PASS_2_DU], [("~τον", "~σᾰν")], rules {
        "" => [0 1067],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_1_SG, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_1_SG, [AORIST_SUBJ_ACT_2_DU], [("~ητον", "~ω"), ("ητον~", "ω~"), ("~τον", "~")], rules {
        "" => [0 1366, 2 10, 1 2],
        "ητον" => [0 1366, 1 2],
        "ωτον" => [2 10],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_1_DU, from AORIST_SUBJ_ACT_3_DU. Few or no words have it: changed as AORIST_SUBJ_ACT_3_PL is into AORIST_SUBJ_ACT_1_PL.
    relation!(AORIST_SUBJ_ACT_1_DU, [AORIST_SUBJ_ACT_3_DU], [("~σῐ", "~μεν")], rules {
        "" => [0 1380],
    } listed {}, true, Some((AORIST_SUBJ_ACT_3_PL, AORIST_SUBJ_ACT_1_PL))),
    // AORIST_SUBJ_ACT_1_PL, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_ACT_1_PL, [AORIST_SUBJ_ACT_1_SG], [("~", "~μεν")], rules {
        "" => [0 1380],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_SG, from AORIST_SUBJ_ACT_3_SG.
    relation!(AORIST_SUBJ_ACT_2_SG, [AORIST_SUBJ_ACT_3_SG], [("~", "~ς")], rules {
        "" => [0 1379],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_DU, from AORIST_SUBJ_ACT_2_PL.
    relation!(AORIST_SUBJ_ACT_2_DU, [AORIST_SUBJ_ACT_2_PL], [("~ε", "~ον")], rules {
        "" => [0 1379],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_PL, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_2_PL, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ητε"), ("~ῑ~ον", "~ι~ητε"), ("~ῡ~ον", "~υ~ητε"), ("~ες", "~ητε"), ("~θῐ", "~τε"), ("~ον", "~ητε"), ("~ος", "~ωτε"), ("ον~", "ητε~"), ("~ε", "~ητε")], rules {
        "" => [5 1228, 8 103, 4 14, 3 11, 1 4, 6 4, 2 3, 0 2, 7 2],
        "ε" => [8 103],
        "ν" => [5 1228, 1 4, 2 3, 0 2, 7 2],
        "ῡξον" => [5 6, 2 2],
        "ψον" => [5 72, 1 3],
        "ς" => [3 11, 6 4],
        "ες" => [3 11],
        "ος" => [6 4],
        "ῐ" => [4 14],
    } listed {
        0 => [
            "φρᾱξον",
        ],
        1 => [
            "σπῑσον", "στῑλψον",
        ],
        2 => [
            "βλῡσον", "σφῡξον",
        ],
    }, true, None),
    // AORIST_SUBJ_ACT_3_SG, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_ACT_3_SG, [AORIST_SUBJ_ACT_1_SG], [("~ω", "~ῃ"), ("~ω", "~ῳ"), ("ω~", "ῃ~")], rules {
        "" => [0 1365, 1 10, 2 2],
        "δω" => [0 11, 1 4],
        "νω" => [0 73, 1 4],
        "γνω" => [1 4],
        "σω" => [0 915],
    } listed {
        0 => [
            "ωτρῡνω",
        ],
        1 => [
            "δω", "προδω", "ἀδω", "ἀποδω",
        ],
    }, true, None),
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
        "" => [0 1380],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_1_SG, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_SUBJ_MID_1_SG, [AORIST_SUBJ_MID_1_PL], [("~εθᾰ", "~αι")], rules {
        "" => [0 1335],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_1_DU, from AORIST_SUBJ_MID_1_SG. Few or no words have it: changed as AORIST_SUBJ_MID_3_SG is into AORIST_SUBJ_MID_3_DU.
    relation!(AORIST_SUBJ_MID_1_DU, [AORIST_SUBJ_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1336],
    } listed {}, true, Some((AORIST_SUBJ_MID_3_SG, AORIST_SUBJ_MID_3_DU))),
    // AORIST_SUBJ_MID_1_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_SUBJ_MID_1_PL, [AORIST_OPT_MID_1_SG], [("~αιμην", "~ωμεθᾰ"), ("~ειμην", "~ωμεθᾰ"), ("~οιμην", "~ωμεθᾰ"), ("αι~ην", "ω~εθᾰ")], rules {
        "" => [0 1221, 2 105, 1 6, 3 2],
        "αιμην" => [0 1221, 3 2],
        "ειμην" => [1 6],
        "οιμην" => [2 105],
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
        "" => [0 1328, 1 5, 2 2],
        "δωμεθᾰ" => [0 8, 1 5],
    } listed {
        1 => [
            "δωμεθᾰ", "προδωμεθᾰ", "ἀδωμεθᾰ", "ἀποδωμεθᾰ",
        ],
    }, true, None),
    // AORIST_SUBJ_MID_2_PL, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_2_PL, [AORIST_SUBJ_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_3_SG, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_3_SG, [AORIST_SUBJ_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1336],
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
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_1_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_1_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ω")], rules {
        "" => [0 1073],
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
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_2_SG, [AORIST_SUBJ_PASS_3_SG], [("~", "~ς")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_2_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητον")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_2_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητε")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_3_SG, from IND_MID_2_SG.
    relation!(AORIST_SUBJ_PASS_3_SG, [IND_MID_2_SG], [("~θῐστᾰσαι", "~τᾰστᾰθῃ"), ("~ηγνῠσαι", "~ᾰγῃ"), ("πῐμ~ᾰσαι", "~ησθῃ"), ("~γνῠσαι", "~χθῃ"), ("~ννῠσαι", "~σθῃ"), ("~ᾰμβᾰνῃ", "~ηφθῃ"), ("~ῐδοσαι", "~οθῃ"), ("~ῐθεσαι", "~εθῃ"), ("~αι~ῃ", "~ᾱ~θῃ"), ("~αινῃ", "~ᾰθῃ"), ("~αινῃ", "~ᾰνθῃ"), ("~εινῃ", "~ᾰθῃ"), ("~ειρῃ", "~ᾰρῃ"), ("~ᾰλει", "~ληθῃ"), ("~ῐγνῃ", "~ενηθῃ"), ("κρᾰ~ῃ", "κρα~θῃ"), ("~εφῃ", "~ᾰφῃ"), ("~ιζῃ", "~ῐσθῃ"), ("~ινῃ", "~νθῃ"), ("~ιρῃ", "~ρθῃ"), ("~πτῃ", "~φθῃ"), ("~πτῃ", "~φῃ"), ("~σσῃ", "~χθῃ"), ("~ττῃ", "~χθῃ"), ("~ᾰζῃ", "~ασθῃ"), ("~ᾰνῃ", "~ηθῃ"), ("~ῑνῃ", "~ῐθῃ"), ("~ῠνῃ", "~ῡνθῃ"), ("~ῡ~ῃ", "~ῠ~θῃ"), ("~ῡνῃ", "~ῠθῃ"), ("~ῳζῃ", "~ωθῃ"), ("~αι", "~θῃ"), ("~βῃ", "~φθῃ"), ("~γῃ", "~χθῃ"), ("~δῃ", "~σθῃ"), ("~ει", "~ηθῃ"), ("~ει", "~ησθῃ"), ("~ει", "ἐ‹~ηθῃ"), ("~εῃ", "~ηθῃ"), ("~εῃ", "~ῠθῃ"), ("~ζῃ", "~σθῃ"), ("~ζῃ", "~χθῃ"), ("~θῃ", "~σθῃ"), ("~κῃ", "~θῃ"), ("~κῃ", "~χθῃ"), ("~οι", "~ωθῃ"), ("~πῃ", "~φθῃ"), ("~ρᾳ", "~φθῃ"), ("~σῃ", "~θῃ"), ("~τῃ", "~ῃ"), ("~ᾰῃ", "~ηθῃ"), ("~ᾰῃ", "~ησθῃ"), ("~ῠῃ", "~ῡθῃ"), ("~ῡῃ", "~ῠθῃ"), ("~ι", "~θῃ"), ("~ι", "~σθῃ"), ("~ᾳ", "~ασθῃ"), ("~ᾳ", "~ηθῃ"), ("~ᾳ", "~ησθῃ"), ("~ᾳ", "~ᾰσθῃ"), ("~ᾳ", "~ᾱθῃ"), ("~ῃ", "~ηθῃ"), ("~ῃ", "~ησθῃ"), ("~ῃ", "~θῃ"), ("~ῃ", "~σθῃ"), ("~ῃ", "~υσθῃ"), ("~", "~")], rules {
        "" => [35 203, 40 175, 63 81, 45 70, 57 37, 22 26, 20 25, 64 22, 33 21, 53 15, 18 12, 46 12, 54 11, 41 10, 61 10, 4 8, 5 8, 10 8, 13 8, 3 6, 37 6, 38 6, 56 5, 19 4, 26 4, 27 4, 30 4, 32 4, 34 4, 42 4, 44 4, 50 4, 60 4, 66 4, 0 3, 1 3, 7 3, 8 3, 14 3, 21 3, 24 3, 36 3, 48 3, 49 3, 55 3, 58 3, 59 3, 2 2, 6 2, 9 2, 11 2, 12 2, 15 2, 16 2, 17 2, 23 2, 25 2, 28 2, 29 2, 31 2, 39 2, 43 2, 47 2, 51 2, 52 2, 62 2, 65 2],
        "ι" => [35 203, 45 70, 54 11, 4 8, 13 8, 3 6, 37 6, 0 3, 1 3, 7 3, 36 3, 55 3, 2 2, 6 2, 31 2],
        "αι" => [4 8, 3 6, 0 3, 1 3, 7 3, 2 2, 6 2, 31 2],
        "εσαι" => [7 3],
        "ᾰσαι" => [0 3, 2 2, 31 2],
        "ῠσαι" => [4 8, 3 6, 1 3],
        "ννῠσαι" => [4 8],
        "ει" => [35 203, 54 9, 13 8, 37 6, 36 3, 55 3],
        "ᾰγει" => [36 2, 35 1],
        "λει" => [35 11, 13 8, 55 1],
        "ᾰλει" => [13 8, 35 1],
        "ιρει" => [54 3, 35 2],
        "οι" => [45 70, 54 2],
        "ᾳ" => [57 37, 56 5, 60 4, 58 3, 59 3, 47 2],
        "λᾳ" => [56 3, 57 3, 59 2],
        "νᾳ" => [57 7],
        "ορᾳ" => [47 2],
        "ῃ" => [40 175, 63 81, 22 26, 20 25, 64 22, 33 21, 53 15, 18 12, 46 12, 41 10, 61 10, 5 8, 10 8, 38 6, 19 4, 26 4, 27 4, 30 4, 32 4, 34 4, 42 4, 44 4, 50 4, 66 4, 8 3, 14 3, 21 3, 24 3, 48 3, 49 3, 9 2, 11 2, 12 2, 15 2, 16 2, 17 2, 23 2, 25 2, 28 2, 29 2, 39 2, 43 2, 51 2, 52 2, 62 2, 65 2],
        "βῃ" => [32 4],
        "γῃ" => [33 21, 66 2],
        "δῃ" => [34 4],
        "εῃ" => [38 6, 39 2, 64 2, 65 2],
        "ζῃ" => [40 175, 41 10, 30 4, 24 3, 17 2, 62 1],
        "ιζῃ" => [40 9, 17 2],
        "ῐζῃ" => [40 102, 41 3],
        "ῳζῃ" => [30 4],
        "θῃ" => [42 4],
        "ιῃ" => [64 5],
        "κῃ" => [44 4, 43 2, 61 1],
        "λῃ" => [61 4],
        "νῃ" => [18 12, 63 11, 5 8, 10 8, 26 4, 27 4, 14 3, 8 2, 9 2, 11 2, 25 2, 29 2, 15 1, 28 1],
        "γνῃ" => [14 3],
        "ινῃ" => [18 12, 10 8, 8 2, 9 2, 11 2],
        "ᾰνῃ" => [5 8, 25 2],
        "ῑνῃ" => [26 4],
        "ῠνῃ" => [27 4, 63 1],
        "ῡνῃ" => [63 9, 29 2, 15 1, 28 1],
        "πῃ" => [46 12, 66 1],
        "ρῃ" => [19 4, 12 2, 8 1, 28 1, 62 1, 63 1],
        "σῃ" => [22 26, 48 3],
        "τῃ" => [20 25, 21 3, 49 3, 23 2],
        "ττῃ" => [23 2],
        "υῃ" => [63 48, 64 10, 15 1],
        "αυῃ" => [64 4],
        "φῃ" => [63 5, 16 2, 66 1],
        "χῃ" => [63 9],
        "ψῃ" => [61 2],
        "ᾰῃ" => [50 4, 51 2],
        "ῠῃ" => [52 2, 63 2, 64 2],
        "ῡῃ" => [53 15, 63 4, 64 1],
    } listed {
        51 => [
            "κνᾰῃ", "τρῠγᾰῃ",
        ],
        54 => [
            "ἀροι", "ἀφαιρει",
        ],
        58 => [
            "αχρᾳ",
        ],
        61 => [
            "οἰῃ",
        ],
        62 => [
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
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_OPT_ACT_1_SG, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_OPT_ACT_1_SG, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~αιμῐ"), ("~ῑ~ον", "~ι~αιμῐ"), ("~ῡ~ον", "~υ~αιμῐ"), ("~ηθῐ", "~αιην"), ("~ωθῐ", "~οιην"), ("~ᾱθῐ", "~αιην"), ("~ῡθῐ", "~ῠοιμῐ"), ("~ες", "~οιμῐ"), ("~ον", "~αιμῐ"), ("ον~", "αιμῐ~"), ("~ε", "~οιμῐ"), ("~ς", "~ιην")], rules {
        "" => [8 1228, 10 103, 11 12, 3 7, 4 6, 1 4, 2 3, 7 3, 0 2, 9 2, 5 1, 6 1],
        "ε" => [10 103],
        "ν" => [8 1228, 1 4, 2 3, 0 2, 9 2],
        "ῡξον" => [8 6, 2 2],
        "ψον" => [8 72, 1 3],
        "ς" => [11 12, 7 3],
        "χες" => [7 3],
        "ῐ" => [3 7, 4 6, 5 1, 6 1],
        "ηθῐ" => [3 7],
        "ωθῐ" => [4 6],
    } listed {
        0 => [
            "φρᾱξον",
        ],
        1 => [
            "σπῑσον", "στῑλψον",
        ],
        2 => [
            "βλῡσον", "σφῡξον",
        ],
    }, true, None),
    // AORIST_OPT_ACT_1_DU, from AORIST_OPT_ACT_1_PL. Few or no words have it: changed as AORIST_OPT_ACT_2_PL is into AORIST_OPT_ACT_2_DU.
    relation!(AORIST_OPT_ACT_1_DU, [AORIST_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1381],
    } listed {}, true, Some((AORIST_OPT_ACT_2_PL, AORIST_OPT_ACT_2_DU))),
    // AORIST_OPT_ACT_1_PL, from AORIST_OPT_ACT_1_SG.
    relation!(AORIST_OPT_ACT_1_PL, [AORIST_OPT_ACT_1_SG], [("~εν", "~μεν"), ("~ην", "~μεν"), ("~ῐ", "~εν")], rules {
        "" => [2 1352, 1 27, 0 1],
        "ν" => [1 27, 0 1],
        "ην" => [1 27],
        "ῐ" => [2 1352],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_SG, from AORIST_OPT_ACT_3_SG.
    relation!(AORIST_OPT_ACT_2_SG, [AORIST_OPT_ACT_3_SG], [("~ε", "~ᾰς"), ("~", "~ς")], rules {
        "" => [0 1241, 1 139],
        "ε" => [0 1241, 1 1],
        "η" => [1 28],
        "ι" => [1 110],
        "οι" => [1 110],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_DU, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_2_DU, [AORIST_OPT_ACT_1_PL], [("~μεν", "~τον")], rules {
        "" => [0 1381],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_PL, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_2_PL, [AORIST_OPT_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 1381],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_SG, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_OPT_ACT_3_SG, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ειε"), ("~ῑ~ον", "~ι~ειε"), ("~ῡ~ον", "~υ~ειε"), ("~ηθῐ", "~αιη"), ("~ωθῐ", "~οιη"), ("~ᾱθῐ", "~αιη"), ("~ῡθῐ", "~ῠοι"), ("~ες", "~οι"), ("~ον", "~ειε"), ("ον~", "ειε~"), ("~ε", "~οι"), ("~ς", "~ιη")], rules {
        "" => [8 1228, 10 103, 11 12, 3 7, 4 6, 1 4, 2 3, 7 3, 0 2, 9 2, 5 1, 6 1],
        "ε" => [10 103],
        "ν" => [8 1228, 1 4, 2 3, 0 2, 9 2],
        "ῡξον" => [8 6, 2 2],
        "ψον" => [8 72, 1 3],
        "ς" => [11 12, 7 3],
        "χες" => [7 3],
        "ῐ" => [3 7, 4 6, 5 1, 6 1],
        "ηθῐ" => [3 7],
        "ωθῐ" => [4 6],
    } listed {
        0 => [
            "φρᾱξον",
        ],
        1 => [
            "σπῑσον", "στῑλψον",
        ],
        2 => [
            "βλῡσον", "σφῡξον",
        ],
    }, true, None),
    // AORIST_OPT_ACT_3_DU, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_3_DU, [AORIST_OPT_ACT_1_PL], [("~μεν", "~την")], rules {
        "" => [0 1381],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_PL, from AORIST_OPT_ACT_2_SG.
    relation!(AORIST_OPT_ACT_3_PL, [AORIST_OPT_ACT_2_SG], [("~αισ", "~ειᾰν"), ("~ης", "~εν"), ("~ς", "~εν"), ("~ς", "~ν")], rules {
        "" => [3 1242, 2 110, 1 27, 0 1],
        "ης" => [1 27],
        "ις" => [2 110],
        "ᾰς" => [3 1241],
    } listed {}, true, None),
    // AORIST_OPT_MID_1_SG, from AORIST_OPT_ACT_1_SG.
    relation!(AORIST_OPT_MID_1_SG, [AORIST_OPT_ACT_1_SG], [("~ην", "~μην"), ("ἐ~ῐ", "ε~ην"), ("~ῐ", "~ην")], rules {
        "" => [2 1191, 0 15, 1 2],
        "ν" => [0 15],
        "ῐ" => [2 1191, 1 2],
    } listed {
        2 => [
            "ἐγκᾰτᾰστησαιμῐ", "ἐκλῠτροσαιμῐ", "ἐκστησαιμῐ", "ἐκχεαιμῐ", "ἐκῠλῑσαιμῐ", "ἐλσαιμῐ",
            "ἐμηχᾰνησαιμῐ", "ἐμπρησαιμῐ", "ἐνεγκαιμῐ", "ἐνεπηξαιμῐ", "ἐντῠχοιμῐ", "ἐξενεγκοιμῐ",
            "ἐξᾱραιμῐ", "ἐπτῐσαιμῐ", "ἐρεψαιμῐ", "ἐρξαιμῐ", "ἐσολοικισαιμῐ",
        ],
    }, true, None),
    // AORIST_OPT_MID_1_DU, from AORIST_OPT_MID_1_SG. Few or no words have it: changed as AORIST_OPT_MID_2_SG is into AORIST_OPT_MID_2_DU.
    relation!(AORIST_OPT_MID_1_DU, [AORIST_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1336],
    } listed {}, true, Some((AORIST_OPT_MID_2_SG, AORIST_OPT_MID_2_DU))),
    // AORIST_OPT_MID_1_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_1_PL, [AORIST_OPT_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~ο")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθον")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~σθε")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~το")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθην")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1335],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_1_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειην")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_DU, from AORIST_OPT_PASS_1_SG. Few or no words have it: changed as AORIST_OPT_PASS_2_SG is into AORIST_OPT_PASS_2_DU.
    relation!(AORIST_OPT_PASS_1_DU, [AORIST_OPT_PASS_1_SG], [("~ης", "~τον")], rules {
        "" => [0 1073],
    } listed {}, true, Some((AORIST_OPT_PASS_2_SG, AORIST_OPT_PASS_2_DU))),
    // AORIST_OPT_PASS_1_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_1_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειμεν")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_2_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειης")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_2_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειτον")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_2_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειτε")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_3_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειη")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_3_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειτην")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_3_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειεν")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_2_SG, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~υγχᾰνε", "~ῠχε"), ("~αιρει", "~ελε"), ("~γχᾰνε", "~χε"), ("~θῐστη", "~τᾰστησον"), ("~μβᾰνε", "~βε"), ("~νθᾰνε", "~θε"), ("~τῐθει", "~θηκον"), ("~αι~ε", "~η~ον"), ("~αι~ε", "~ᾱ~ον"), ("~αινε", "~ηθῐ"), ("~αινε", "~ᾰνον"), ("~ειπε", "~ῐπε"), ("~ᾰλλε", "~ηλον"), ("~ῐδου", "~ος"), ("~αζε", "~ᾰσον"), ("~γνῡ", "~ξον"), ("~εχε", "~ᾰσχε"), ("~ιζε", "~ῐσον"), ("~ινε", "~νον"), ("~λλε", "~ιλον"), ("~ννῡ", "~σον"), ("~πτε", "~ψον"), ("~σκε", "~ξον"), ("~σσε", "~ξε"), ("~σσε", "~ξον"), ("~ττε", "~ξον"), ("~ᾰνε", "~ε"), ("~ᾰνε", "~ησον"), ("~ῑει", "~ες"), ("~ῠνε", "~ῡνον"), ("~ῳζε", "~ωσον"), ("πῐμ~", "~σον"), ("τ~φε", "θ~ψον"), ("~βε", "~ψον"), ("~γε", "~ξον"), ("~δε", "~σον"), ("~εε", "~ησον"), ("~ει", "~ησον"), ("~ζε", "~γξον"), ("~ζε", "~ξον"), ("~ζε", "~σον"), ("~θε", "~σον"), ("~ιε", "~υσον"), ("~κε", "~ξον"), ("~κε", "~ον"), ("~λε", "~ε"), ("~λε", "~ον"), ("~με", "~ιμον"), ("~νε", "~ε"), ("~νε", "~σον"), ("~νῡ", "~σον"), ("~ου", "~ωσον"), ("~πε", "~ψον"), ("~σε", "~ον"), ("~φε", "~ψον"), ("~χε", "~ξον"), ("~ᾰε", "~ησον"), ("~ῠε", "~ῡθῐ"), ("~ῠε", "~ῡσον"), ("~ῡε", "~ῠσον"), ("~ε", "~ησον"), ("~ε", "~ον"), ("~ε", "~σον"), ("~ε", "~ᾰγε"), ("~ε", "ἐ‹~σον"), ("~ι", "~ον"), ("~ι", "~σον"), ("~ι", "~υσον"), ("~υ", "~σον"), ("~ᾱ", "~ησον"), ("~ᾱ", "~ᾰσον"), ("~ᾱ", "ἐ‹~ησον"), ("~", "~σον")], rules {
        "" => [37 250, 40 191, 62 120, 51 78, 69 56, 61 35, 21 34, 24 28, 34 22, 39 22, 66 19, 52 18, 72 18, 60 14, 8 13, 55 13, 20 11, 54 11, 7 10, 43 10, 15 9, 41 9, 1 7, 4 7, 33 7, 53 7, 12 6, 18 6, 35 6, 36 6, 58 6, 29 5, 67 5, 14 4, 30 4, 48 4, 49 4, 56 4, 70 4, 3 3, 9 3, 17 3, 19 3, 25 3, 26 3, 28 3, 38 3, 59 3, 65 3, 0 2, 2 2, 5 2, 6 2, 10 2, 11 2, 13 2, 16 2, 22 2, 23 2, 27 2, 31 2, 32 2, 42 2, 44 2, 45 2, 46 2, 47 2, 50 2, 57 2, 63 2, 64 2, 68 2, 71 2],
        "ε" => [40 191, 62 120, 61 35, 21 34, 24 28, 34 22, 39 22, 52 18, 60 14, 8 13, 55 13, 54 11, 7 10, 43 10, 41 9, 4 7, 33 7, 53 7, 12 6, 18 6, 35 6, 36 6, 58 6, 29 5, 14 4, 30 4, 48 4, 49 4, 56 4, 9 3, 17 3, 19 3, 25 3, 26 3, 38 3, 59 3, 0 2, 2 2, 5 2, 10 2, 11 2, 16 2, 22 2, 23 2, 27 2, 32 2, 42 2, 44 2, 45 2, 46 2, 47 2, 57 2, 63 2, 64 2, 72 1],
        "βε" => [33 7],
        "γε" => [34 22, 63 2],
        "δε" => [35 6, 60 1, 72 1],
        "εε" => [36 6, 62 2, 61 1],
        "ζε" => [40 191, 39 22, 14 4, 30 4, 17 3, 38 3, 60 2],
        "αζε" => [14 4, 40 2],
        "ιζε" => [40 8, 17 3],
        "λᾰζε" => [40 3, 38 2],
        "ῐζε" => [40 104, 39 6],
        "ῳζε" => [30 4],
        "θε" => [41 9],
        "ιε" => [62 5, 42 2],
        "κε" => [43 10, 22 2, 44 2, 60 1],
        "λε" => [12 6, 60 6, 19 3, 45 2, 46 2],
        "ᾰλλε" => [12 6, 45 1],
        "με" => [47 2],
        "νε" => [61 24, 8 12, 7 9, 4 7, 18 6, 29 5, 48 4, 49 4, 9 3, 26 3, 0 2, 2 2, 5 2, 10 2, 27 2],
        "ινε" => [8 12, 7 9, 18 6, 61 5, 9 3, 10 2],
        "εινε" => [61 4],
        "μνε" => [48 3],
        "ᾰνε" => [4 7, 26 3, 0 2, 2 2, 5 2, 27 2, 49 1],
        "βᾰνε" => [4 7],
        "ῠνε" => [29 5],
        "ῡνε" => [61 16, 49 2],
        "ξε" => [60 2, 61 1],
        "πε" => [52 18, 11 2],
        "ρε" => [61 9, 60 2, 7 1, 8 1, 62 1],
        "σε" => [24 28, 53 7, 23 2],
        "τε" => [21 34, 25 3],
        "πτε" => [21 34],
        "ττε" => [25 3],
        "υε" => [62 78, 64 2],
        "φε" => [54 11, 32 2],
        "χε" => [55 13, 16 2],
        "ᾰε" => [56 4],
        "ῑε" => [62 5],
        "ῠε" => [58 6, 62 4, 57 2],
        "ῡε" => [62 22, 59 3],
        "η" => [72 7, 3 3, 31 2],
        "τη" => [3 3],
        "ι" => [37 250, 66 19, 1 7, 67 5, 28 3, 65 3, 6 2],
        "γει" => [37 32],
        "θει" => [37 14, 6 2],
        "λει" => [37 14, 66 9, 67 3, 65 1],
        "πλει" => [67 3],
        "ᾰλει" => [66 8, 37 1],
        "ρει" => [37 37, 1 7],
        "ιρει" => [1 7, 37 2],
        "ῑει" => [28 3],
        "υ" => [51 78, 13 2, 68 2],
        "δου" => [13 2, 51 2],
        "ᾱ" => [69 56, 72 10, 70 4, 71 2],
        "λᾱ" => [69 3, 70 3, 72 1],
        "νᾱ" => [69 9, 71 2],
        "ῐᾱ" => [72 4, 69 2],
        "ῡ" => [20 11, 15 9, 50 2],
        "γνῡ" => [15 9],
        "ννῡ" => [20 11],
    } listed {
        5 => [
            "λᾰνθᾰνε",
        ],
        6 => [
            "επῐτῐθει", "νεπῐτῐθει",
        ],
        13 => [
            "προδῐδου", "ἀποδῐδου",
        ],
        39 => [
            "σφῡζε",
        ],
        46 => [
            "σκῡλλε",
        ],
        65 => [
            "χει", "ἐκχει",
        ],
        66 => [
            "ζει", "ξει",
        ],
        67 => [
            "νει", "πνει",
        ],
        68 => [
            "ἀρου",
        ],
        69 => [
            "ὠχρῐᾱ",
        ],
        70 => [
            "σπᾱ",
        ],
        72 => [
            "μειδιᾱ",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_ACT_2_DU, from AORIST_IMPERATIVE_ACT_2_PL.
    relation!(AORIST_IMPERATIVE_ACT_2_DU, [AORIST_IMPERATIVE_ACT_2_PL], [("~ε", "~ον")], rules {
        "" => [0 1378],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_2_PL, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_PL, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ᾰτε"), ("~ῑ~ον", "~ι~ᾰτε"), ("~ῡ~ον", "~υ~ᾰτε"), ("~θῐ", "~τε"), ("~ον", "~ᾰτε"), ("ον~", "ᾰτε~"), ("~ς", "~τε"), ("~", "~τε")], rules {
        "" => [4 1228, 7 102, 6 17, 3 16, 1 4, 2 3, 0 2, 5 2],
        "ε" => [7 102],
        "ν" => [4 1228, 1 4, 2 3, 0 2, 5 2],
        "ῡξον" => [4 6, 2 2],
        "ψον" => [4 72, 1 3],
        "ς" => [6 17],
        "ῐ" => [3 16],
    } listed {
        0 => [
            "φρᾱξον",
        ],
        1 => [
            "σπῑσον", "στῑλψον",
        ],
        2 => [
            "βλῡσον", "σφῡξον",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_ACT_3_SG, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_SG, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1380],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_DU, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_DU, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1380],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_PL, from AORIST_OPT_ACT_3_SG.
    relation!(AORIST_IMPERATIVE_ACT_3_PL, [AORIST_OPT_ACT_3_SG], [("~αιη", "~ᾰντων"), ("~ειε", "~ᾰντων"), ("ειε~", "ᾰντων~"), ("~ιη", "~ντων"), ("~ι", "~ντων")], rules {
        "" => [1 1239, 4 110, 3 18, 0 7, 2 2],
        "ε" => [1 1239, 2 2],
        "η" => [3 18, 0 7],
        "αιη" => [0 7],
        "οιη" => [3 11],
        "ι" => [4 110],
        "οι" => [4 110],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_2_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_IMPERATIVE_MID_2_SG, [AORIST_OPT_MID_1_SG], [("~αιμην", "~ω"), ("~ειμην", "~ου"), ("~ιμην", "~υ"), ("~μην", "~")], rules {
        "" => [3 1209, 2 105, 1 6, 0 3],
        "αιμην" => [3 1209, 0 3],
        "ταιμην" => [0 2, 3 1],
        "ειμην" => [1 6],
        "οιμην" => [2 105],
    } listed {
        0 => [
            "ξῠσταιμην", "ἀμφιστησαιμην", "ἀπᾰνᾰσταιμην",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_IMPERATIVE_MID_2_DU, [AORIST_OPT_MID_1_SG], [("~αιμην", "~ᾰσθον"), ("~οιμην", "~εσθον"), ("αιμην~", "ᾰσθον~"), ("~ιμην", "~σθον")], rules {
        "" => [0 1221, 1 100, 3 12, 2 2],
        "αιμην" => [0 1221, 2 2],
        "ειμην" => [3 6],
        "οιμην" => [1 100, 3 5],
        "δοιμην" => [1 8, 3 5],
    } listed {
        3 => [
            "δοιμην", "προδοιμην", "ἀδοιμην", "ἀποδοιμην",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_PL, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_2_PL, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_SG, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_SG, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_DU, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_DU, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1336],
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
        "" => [2 1016, 1 53, 0 2],
        "βῃ" => [1 2],
        "γῃ" => [1 9],
        "θῃ" => [2 1016, 1 11, 0 2],
        "εθῃ" => [2 11, 1 4],
        "ηθῃ" => [2 299],
        "οθῃ" => [1 4, 2 3],
        "σθῃ" => [2 279],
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
            "βλᾰβῃ", "δοθῃ", "εκτεθῃ", "εντεθῃ", "ξῠστᾰθῃ", "προδοθῃ", "τεθῃ", "ἀδοθῃ", "ἀμφιστᾰθῃ",
            "ἀποδοθῃ", "ἐκτεθῃ", "ἡβησῃ",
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
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητων")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~εντων")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // PERFECT_IND_ACT_1_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_ACT_1_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ατησο", "~ᾰτηκᾰ"), ("~ενησο", "~ονᾰ"), ("~εισο", "~ηκᾰ"), ("~ειψο", "~οιπᾰ"), ("~εμψο", "~ομφᾰ"), ("~αψο", "~οφᾰ"), ("~εξο", "~οχᾰ"), ("~εσο", "~οχᾰ"), ("~εσο", "~ᾰ"), ("~ησο", "~εκᾰ"), ("~νσο", "~γκᾰ"), ("~οσο", "~ωκᾰ"), ("~ᾰσο", "~ηκᾰ"), ("~ᾰψο", "~οφᾰ"), ("~ῠσο", "~υφᾰ"), ("~ῠσο", "~ῡκᾰ"), ("~ξο", "~γᾰ"), ("~ξο", "~κᾰ"), ("~ξο", "~χᾰ"), ("~σο", "~θᾰ"), ("~σο", "~κᾰ"), ("~σο", "~ᾰ"), ("~ψο", "~πᾰ"), ("~ψο", "~φᾰ")], rules {
        "" => [20 658, 18 30, 23 24, 1 13, 6 9, 16 5, 17 5, 10 4, 5 3, 11 3, 0 2, 2 2, 3 2, 4 2, 7 2, 8 2, 9 2, 12 2, 13 2, 14 2, 15 2, 19 2, 21 2, 22 2],
        "ξο" => [18 30, 6 9, 16 5, 17 5],
        "εξο" => [6 9, 17 1, 18 1],
        "σο" => [20 658, 1 13, 10 4, 11 3, 0 2, 2 2, 7 2, 8 2, 9 2, 12 2, 14 2, 15 2, 19 2, 21 2],
        "εσο" => [20 6, 7 2, 8 2],
        "ησο" => [20 277, 1 13, 0 2, 9 2, 19 1],
        "νησο" => [20 39, 1 13, 9 2],
        "ενησο" => [1 13, 20 1],
        "ονησο" => [20 18],
        "ατησο" => [0 2, 20 2],
        "ισο" => [20 20, 2 2],
        "νσο" => [10 4, 21 1],
        "οσο" => [11 3, 20 3],
        "υσο" => [20 58],
        "ωσο" => [20 73],
        "βᾰσο" => [12 2, 20 1],
        "ῐσο" => [20 95],
        "ῠσο" => [20 20, 14 2, 15 2],
        "ψο" => [23 24, 5 3, 3 2, 4 2, 13 2, 22 2],
        "αψο" => [5 3],
        "ιψο" => [3 2],
        "μψο" => [4 2],
    } listed {
        2 => [
            "εντεθεισο", "τεθεισο",
        ],
        8 => [
            "ὀρωρεσο",
        ],
        11 => [
            "δεδοσο", "ἀποδεδοσο",
        ],
        17 => [
            "ἐξενηνειξο",
        ],
        19 => [
            "λελησο",
        ],
    }, false, None),
    // PERFECT_IND_ACT_1_DU, from PERFECT_IND_ACT_1_PL. Few or no words have it: changed as PERFECT_IND_ACT_3_PL is into PERFECT_IND_ACT_3_DU.
    relation!(PERFECT_IND_ACT_1_DU, [PERFECT_IND_ACT_1_PL], [("~ᾱσῐ", "~ᾰτον")], rules {
        "" => [0 1002],
    } listed {}, true, Some((PERFECT_IND_ACT_3_PL, PERFECT_IND_ACT_3_DU))),
    // PERFECT_IND_ACT_1_PL, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_1_PL, [PERFECT_IND_ACT_1_SG], [("~", "~μεν")], rules {
        "" => [0 999],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_2_SG, [PERFECT_IND_ACT_1_SG], [("~", "~ς")], rules {
        "" => [0 1000],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_DU, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_IND_ACT_2_DU, [PERFECT_IND_ACT_1_PL], [("~μεν", "~τον")], rules {
        "" => [0 1001],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_PL, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_IND_ACT_2_PL, [PERFECT_IND_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 1002],
    } listed {}, true, None),
    // PERFECT_IND_ACT_3_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_3_SG, [PERFECT_IND_ACT_1_SG], [("~ᾰ", "~ε")], rules {
        "" => [0 1000],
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
    // PERFECT_IND_ACT_3_PL, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_IND_ACT_3_PL, [PERFECT_IND_ACT_1_PL], [("~ᾰμεν", "~ᾱσῐ")], rules {
        "" => [0 1001],
    } listed {}, false, None),
    // PERFECT_IND_MID_1_SG, from PERFECT_IND_MID_1_PL.
    relation!(PERFECT_IND_MID_1_SG, [PERFECT_IND_MID_1_PL], [("~εθᾰ", "~αι")], rules {
        "" => [0 1054],
    } listed {}, true, None),
    // PERFECT_IND_MID_1_DU, from PERFECT_IND_MID_1_PL. Few or no words have it: changed as PERFECT_IND_MID_2_PL is into PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_1_DU, [PERFECT_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1054],
    } listed {}, true, Some((PERFECT_IND_MID_2_PL, PERFECT_IND_MID_2_DU))),
    // PERFECT_IND_MID_1_PL, from PERFECT_IND_MID_3_SG.
    relation!(PERFECT_IND_MID_1_PL, [PERFECT_IND_MID_3_SG], [("~κται", "~γμεθᾰ"), ("~κται", "~μεθᾰ"), ("~νται", "~σμεθᾰ"), ("~πται", "~μεθᾰ"), ("~πται", "~μμεθᾰ"), ("~ται", "~μεθᾰ")], rules {
        "" => [5 874, 0 92, 4 58, 2 24, 3 4, 1 2],
        "ηται" => [5 347],
        "κται" => [0 92, 1 2],
        "γκται" => [1 2],
        "νται" => [2 24],
        "πται" => [4 58, 3 4],
        "μπται" => [3 3],
        "σται" => [5 241],
        "υται" => [5 66],
        "ωται" => [5 83],
        "ῠται" => [5 26],
    } listed {
        1 => [
            "ἐληλεγκται", "ἐφθεγκται",
        ],
    }, true, None),
    // PERFECT_IND_MID_2_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ο", "~αι")], rules {
        "" => [0 1052],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_DU, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_DU, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~χθον"), ("~σο", "~θον"), ("~ψο", "~φθον"), ("~ο", "~θον")], rules {
        "" => [3 854, 0 94, 2 62, 1 43],
        "ξο" => [0 94],
        "σο" => [3 854, 1 43],
        "ησο" => [3 353],
        "λσο" => [1 6],
        "νσο" => [1 23],
        "ρσο" => [1 14],
        "υσο" => [3 77],
        "ωσο" => [3 90],
        "ᾰσο" => [3 87],
        "ῐσο" => [3 107],
        "ψο" => [2 62],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_PL, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_2_PL, [PERFECT_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1054],
    } listed {}, true, None),
    // PERFECT_IND_MID_3_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_3_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~κται"), ("~σο", "~ται"), ("~ψο", "~πται"), ("~ο", "~ται")], rules {
        "" => [1 656, 3 241, 0 94, 2 62],
        "ξο" => [0 94],
        "σο" => [1 656, 3 241],
        "ησο" => [1 347, 3 6],
        "πρησο" => [3 2],
        "νσο" => [1 23],
        "ρσο" => [1 14],
        "ευσο" => [1 60, 3 6],
        "ωσο" => [1 83, 3 7],
        "ϊσο" => [3 4],
        "ᾰσο" => [3 70, 1 17],
        "τᾰσο" => [1 10, 3 8],
        "ᾱσο" => [1 16],
        "ῐσο" => [3 102, 1 5],
        "κρῐσο" => [1 3],
        "ψο" => [2 62],
    } listed {
        1 => [
            "πεφᾰσο",
        ],
        3 => [
            "δεδασο", "δεδοξασο", "διαπεπῠσο", "κεκῠλῑσο", "μεμεθυσο", "νενασο", "πεπλησο",
            "πεπρησο", "πεπῠσο", "συντεθραυσο", "τετισο", "ἐγνωσο", "ἐμπεπρησο", "ἐπτισο", "ἐσχασο",
            "ᾐδεσο",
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
        "" => [6 613, 3 142, 12 89, 0 57, 8 42, 10 30, 11 30, 2 25, 1 12, 5 5, 7 3, 4 2, 9 2],
        "ξο" => [0 57, 2 25, 1 12],
        "σο" => [6 613, 3 142, 12 89, 8 42, 5 5, 7 3, 4 2],
        "εσο" => [12 8, 6 7, 3 1],
        "ησο" => [6 347, 12 4, 3 1, 5 1],
        "ισο" => [6 13, 12 10, 3 2],
        "θεισο" => [6 9],
        "λσο" => [8 6],
        "νσο" => [8 22],
        "ρσο" => [8 14],
        "υσο" => [6 66, 12 9, 3 2],
        "ωσο" => [6 83, 12 5, 5 2],
        "ᾰσο" => [3 47, 12 21, 6 17, 4 1, 5 1],
        "τᾰσο" => [6 10, 3 7, 12 1],
        "ῐᾰσο" => [3 10],
        "ᾱσο" => [6 16],
        "ῐσο" => [3 85, 12 16, 6 5, 4 1],
        "κρῐσο" => [6 3],
        "ψο" => [10 30, 11 30, 9 2],
    } listed {
        0 => [
            "ἐρξο",
        ],
        1 => [
            "δεδειξο", "δεδηξο", "δεδῐδᾰξο", "πεπῐεξο", "τετεξο", "ἐξενηνειξο", "ἐσκῡλευξο",
            "ἡβηξο",
        ],
        2 => [
            "δεδοξο", "ηὐξο", "τετευξο", "ἐληλεγξο", "ἐρξο",
        ],
        3 => [
            "ἐμπεπρησο",
        ],
        4 => [
            "βᾰπτῐσο",
        ],
        5 => [
            "διαπεπῠσο", "λελᾰσο",
        ],
        6 => [
            "πεφᾰσο",
        ],
        7 => [
            "δεδασο",
        ],
        11 => [
            "εἰληψο", "νενῐψο", "ξῠνειληψο", "ἀληλῐψο", "ἀμφῐκεκᾰλῠψο", "ἐστραψο",
        ],
        12 => [
            "δεδοξασο", "εἰργᾰσο", "κεκρεμᾰσο", "κεκῠλῑσο", "μεμεθυσο", "νενασο", "πεπλησο",
            "πεπρησο", "πεπᾰσο", "πεπῠσο", "συντεθραυσο", "τετισο", "ἐγνωσο", "ἐπτισο", "ἐστοχᾰσο",
            "ἐσχασο", "ἠρᾰσο", "ὑσο", "ᾐδεσο", "ῥερᾰντῐσο",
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
        "" => [0 1029],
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
    // PERFECT_SUBJ_ACT_1_SG, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_SUBJ_ACT_1_SG, [PERFECT_IND_ACT_1_PL], [("~ᾰμεν", "~ω")], rules {
        "" => [0 1001],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_1_DU, from PERFECT_SUBJ_ACT_1_SG. Few or no words have it: changed as PERFECT_SUBJ_ACT_2_SG is into PERFECT_SUBJ_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_DU, [PERFECT_SUBJ_ACT_1_SG], [("~ῃς", "~ητον")], rules {
        "" => [0 1002],
    } listed {}, true, Some((PERFECT_SUBJ_ACT_2_SG, PERFECT_SUBJ_ACT_2_DU))),
    // PERFECT_SUBJ_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ωμεν")], rules {
        "" => [0 1002],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_SG, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_SUBJ_ACT_2_SG, [PERFECT_IND_ACT_1_PL], [("~ᾰμεν", "~ῃς")], rules {
        "" => [0 1001],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_DU, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_SUBJ_ACT_2_DU, [PERFECT_IND_ACT_1_PL], [("~ᾰμεν", "~ητον")], rules {
        "" => [0 1001],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_PL, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_SUBJ_ACT_2_PL, [PERFECT_IND_ACT_1_PL], [("~ᾰμεν", "~ητε")], rules {
        "" => [0 1001],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_3_SG, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_SUBJ_ACT_3_SG, [PERFECT_IND_ACT_1_PL], [("~ᾰμεν", "~ῃ")], rules {
        "" => [0 1001],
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
    // PERFECT_SUBJ_ACT_3_PL, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_SUBJ_ACT_3_PL, [PERFECT_IND_ACT_1_PL], [("~ᾰμεν", "~ωσῐ")], rules {
        "" => [0 1000],
    } listed {}, false, None),
    // PERFECT_SUBJ_MID_1_SG, from PERFECT_IND_MID_1_PL.
    relation!(PERFECT_SUBJ_MID_1_SG, [PERFECT_IND_MID_1_PL], [("~εθᾰ", "~ένος ὦ")], rules {
        "" => [0 1049],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_1_DU, from PERFECT_SUBJ_MID_1_SG. Few or no words have it: changed as PERFECT_SUBJ_MID_2_SG is into PERFECT_SUBJ_MID_2_DU.
    relation!(PERFECT_SUBJ_MID_1_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ᾖς", "~ω ἦτον")], rules {
        "" => [0 1053],
    } listed {}, true, Some((PERFECT_SUBJ_MID_2_SG, PERFECT_SUBJ_MID_2_DU))),
    // PERFECT_SUBJ_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ὦμεν"), ("~ς", "~ς")], rules {
        "" => [0 1053, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖς")], rules {
        "" => [1 1053, 0 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω ἦτον"), ("~ς", "~ς")], rules {
        "" => [0 1053, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ἦτε"), ("~ς", "~ς")], rules {
        "" => [0 1053, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖ")], rules {
        "" => [1 1053, 0 1],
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
        "" => [0 1053, 1 1],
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
        "" => [0 1028],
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
    // PERFECT_OPT_ACT_1_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_1_SG, [PERFECT_IND_ACT_1_SG], [("~ᾰ", "~οιμῐ")], rules {
        "" => [0 1000],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_1_DU, from PERFECT_OPT_ACT_1_PL. Few or no words have it: changed as PERFECT_OPT_ACT_2_PL is into PERFECT_OPT_ACT_2_DU.
    relation!(PERFECT_OPT_ACT_1_DU, [PERFECT_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1002],
    } listed {}, true, Some((PERFECT_OPT_ACT_2_PL, PERFECT_OPT_ACT_2_DU))),
    // PERFECT_OPT_ACT_1_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_1_PL, [PERFECT_OPT_ACT_1_SG], [("~ην", "~μεν"), ("~ῐ", "~εν")], rules {
        "" => [1 1000, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1000],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_SG, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_SG, [PERFECT_OPT_ACT_1_SG], [("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [0 1000, 1 2],
        "ν" => [1 2],
        "ῐ" => [0 1000],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_DU, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_DU, [PERFECT_OPT_ACT_1_SG], [("~ην", "~τον"), ("~μῐ", "~τον")], rules {
        "" => [1 1000, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1000],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_PL, [PERFECT_OPT_ACT_1_SG], [("~ην", "~τε"), ("~μῐ", "~τε")], rules {
        "" => [1 1000, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1000],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_SG, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_SG, [PERFECT_OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 1000, 1 2],
        "ν" => [1 2],
        "ῐ" => [0 1000],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_DU, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_DU, [PERFECT_OPT_ACT_1_SG], [("~ην", "~την"), ("~μῐ", "~την")], rules {
        "" => [1 999, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 999],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_PL, [PERFECT_OPT_ACT_1_SG], [("~ην", "~εν"), ("~μῐ", "~εν")], rules {
        "" => [1 1000, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1000],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴην")], rules {
        "" => [1 1053, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_DU, from PERFECT_OPT_MID_1_SG. Few or no words have it: changed as PERFECT_OPT_MID_2_SG is into PERFECT_OPT_MID_2_DU.
    relation!(PERFECT_OPT_MID_1_DU, [PERFECT_OPT_MID_1_SG], [("~ος εἴης", "~ω εἴητον")], rules {
        "" => [0 1053],
    } listed {}, true, Some((PERFECT_OPT_MID_2_SG, PERFECT_OPT_MID_2_DU))),
    // PERFECT_OPT_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴημεν"), ("~ς", "~ς")], rules {
        "" => [0 1053, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴης")], rules {
        "" => [1 1053, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἴητον"), ("~ς", "~ς")], rules {
        "" => [0 1053, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴητε"), ("~ς", "~ς")], rules {
        "" => [0 1053, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴη")], rules {
        "" => [1 1053, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἰήτην"), ("~ς", "~ς")], rules {
        "" => [0 1053, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴησᾰν"), ("~ς", "~ς")], rules {
        "" => [0 1053, 1 1],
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
        "" => [0 1028],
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
    // PERFECT_IMPERATIVE_ACT_2_DU, from PERFECT_IMPERATIVE_ACT_2_PL.
    relation!(PERFECT_IMPERATIVE_ACT_2_DU, [PERFECT_IMPERATIVE_ACT_2_PL], [("~ε", "~ον")], rules {
        "" => [0 1002],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_2_PL, from PERFECT_IND_ACT_2_PL.
    relation!(PERFECT_IMPERATIVE_ACT_2_PL, [PERFECT_IND_ACT_2_PL], [("~ᾰτε", "~ετε"), ("~", "~")], rules {
        "" => [0 999, 1 2],
        "τᾰτε" => [1 2, 0 1],
    } listed {
        1 => [
            "ἀμφεστᾰτε", "ἐγκᾰθεστᾰτε",
        ],
    }, true, None),
    // PERFECT_IMPERATIVE_ACT_3_SG, from PERFECT_IMPERATIVE_ACT_2_PL.
    relation!(PERFECT_IMPERATIVE_ACT_3_SG, [PERFECT_IMPERATIVE_ACT_2_PL], [("~ε", "~ω")], rules {
        "" => [0 1002],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_DU, from PERFECT_IMPERATIVE_ACT_2_PL.
    relation!(PERFECT_IMPERATIVE_ACT_3_DU, [PERFECT_IMPERATIVE_ACT_2_PL], [("~ε", "~ων")], rules {
        "" => [0 1002],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_3_PL, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰντων"), ("~ιμῐ", "~ντων")], rules {
        "" => [1 999, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 999],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_2_SG, from AORIST_IND_MID_2_SG.
    relation!(PERFECT_IMPERATIVE_MID_2_SG, [AORIST_IND_MID_2_SG], [("~νεπολεμησω", "~μπεπολεμησο"), ("~γᾰγου", "~ξο"), ("~εθηκω", "~ῐτεθεισο"), ("~ειλου", "~ῃρησο"), ("~ελῡσω", "~αλελῠσο"), ("~ελῡσω", "~ολελῠσο"), ("~ελῡσω", "~ᾰλελῠσο"), ("~λᾰβου", "~ιληψο"), ("~ει~ω", "~ᾰ~σο"), ("~λεξω", "~ιλεξο"), ("ἐ~ᾱνω", "με~ᾰνσο"), ("ἐ~ᾱνω", "πε~ᾰνσο"), ("ἐ~ῑνω", "κε~ῐσο"), ("ἐ~ῡνω", "με~ῠνσο"), ("ἐ~ῡνω", "πε~ῠνσο"), ("ἐ~ῡσω", "κε~ῠσο"), ("~γκω", "εν~ξο"), ("~εσω", "~ησο"), ("~εψω", "~ᾰψο"), ("~ηκω", "~εισο"), ("~ησω", "~ᾰσο"), ("~κου", "~ξο"), ("ἐν~ω", "ἐμπ~ο"), ("~ξω", "~σο"), ("~ου", "~ησο"), ("~σω", "~ξο"), ("ἐ~ω", "~ο"), ("ἐ~ω", "βε~ο"), ("ἐ~ω", "γε~ο"), ("ἐ~ω", "δε~ο"), ("ἐ~ω", "κε~ο"), ("ἐ~ω", "λε~ο"), ("ἐ~ω", "με~ο"), ("ἐ~ω", "νε~ο"), ("ἐ~ω", "πε~ο"), ("ἐ~ω", "πε~σο"), ("ἐ~ω", "σε~ο"), ("ἐ~ω", "τε~ο"), ("ἠ~ω", "ἐλη~ο"), ("~ο", "~ο"), ("~ω", "~ο"), ("~ω", "~σο"), ("~ω", "οκ~ο")], rules {
        "" => [40 285, 34 99, 30 82, 37 56, 31 50, 29 39, 32 27, 27 18, 33 11, 24 10, 36 10, 28 8, 3 6, 7 6, 41 6, 8 4, 14 4, 26 4, 6 3, 9 3, 12 3, 15 3, 20 3, 21 3, 35 3, 42 3, 0 2, 1 2, 2 2, 4 2, 5 2, 10 2, 11 2, 13 2, 16 2, 17 2, 18 2, 19 2, 22 2, 23 2, 25 2, 38 2, 39 1],
        "υ" => [24 10, 3 6, 7 6, 21 3, 1 2],
        "βου" => [7 6],
        "γου" => [1 2],
        "κου" => [21 3],
        "λου" => [3 6],
        "χου" => [24 7],
        "κω" => [2 2, 16 2, 19 2],
        "λω" => [41 2, 8 1],
        "νω" => [14 4, 12 3, 35 3, 10 2, 11 2, 13 2, 8 1, 41 1],
        "ῑνω" => [12 3],
        "ῡνω" => [14 4, 13 2],
        "ξω" => [40 23, 34 14, 29 7, 9 3, 37 3, 23 2, 32 2, 22 1, 30 1, 31 1, 33 1, 36 1, 38 1],
        "λεξω" => [9 3, 34 1],
        "ρξω" => [40 7],
        "ρω" => [41 3, 8 2],
        "σω" => [40 246, 34 83, 30 76, 37 50, 31 49, 29 31, 32 25, 27 15, 33 10, 36 8, 28 6, 26 4, 6 3, 15 3, 20 3, 0 2, 4 2, 5 2, 17 2, 25 2, 42 2, 22 1, 38 1],
        "εσω" => [40 4, 17 2, 30 1, 37 1],
        "εμησω" => [0 2, 34 1, 40 1],
        "ἐνοησω" => [33 2],
        "στησω" => [20 3, 40 2, 34 1],
        "ῡσω" => [6 3, 15 3, 40 3, 4 2, 5 2, 37 2, 29 1, 30 1, 32 1, 42 1],
        "εψω" => [40 6, 18 2, 27 1, 30 1, 34 1],
    } listed {
        20 => [
            "πᾰρεστησω",
        ],
        29 => [
            "ἐδειξω", "ἐδῠνησω",
        ],
        40 => [
            "ἠγωνῐσω",
        ],
        41 => [
            "ἐξηρω",
        ],
        42 => [
            "εκορῐσω",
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
        "" => [0 1054],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_3_DU, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IMPERATIVE_MID_3_DU, [PERFECT_IND_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1054],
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
    // PLUPERFECT_ACT_1_SG, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_ACT_1_SG, [PLUPERFECT_MID_2_SG], [("~ενησο", "~ονειν"), ("~α~σο", "~ᾰ~κειν"), ("~ειψο", "~οιπειν"), ("~αψο", "~οφειν"), ("~εξο", "~οχειν"), ("~νσο", "~γκειν"), ("~ξο", "~κειν"), ("~ξο", "~χειν"), ("~σο", "~ειν"), ("~σο", "~θειν"), ("~σο", "~ιν"), ("~σο", "~κειν"), ("~ψο", "~φειν"), ("~ο", "~ειν")], rules {
        "" => [11 487, 7 17, 12 16, 4 4, 6 4, 0 3, 1 3, 2 3, 3 2, 5 2, 8 2, 9 2, 10 2, 13 2],
        "ξο" => [7 17, 4 4, 6 4],
        "εξο" => [4 4],
        "σο" => [11 487, 0 3, 1 3, 5 2, 8 2, 9 2, 10 2, 13 2],
        "εσο" => [10 2, 11 2],
        "ελησο" => [9 2, 11 2, 13 1],
        "νησο" => [11 31, 0 3],
        "γενησο" => [0 3],
        "ατησο" => [1 2, 11 1],
        "νσο" => [5 2, 8 1],
        "ψο" => [12 16, 2 3, 3 2],
        "ιψο" => [2 3],
    } listed {
        5 => [
            "ὑφᾰνσο",
        ],
        9 => [
            "ἐλελησο",
        ],
        10 => [
            "ὀρωρεσο",
        ],
        13 => [
            "ελελησο",
        ],
    }, false, None),
    // PLUPERFECT_ACT_1_DU, from PLUPERFECT_ACT_1_SG. Few or no words have it: changed as PLUPERFECT_ACT_2_SG is into PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_1_DU, [PLUPERFECT_ACT_1_SG], [("~ις", "~τον")], rules {
        "" => [0 655],
    } listed {}, true, Some((PLUPERFECT_ACT_2_SG, PLUPERFECT_ACT_2_DU))),
    // PLUPERFECT_ACT_1_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_1_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~μεν")], rules {
        "" => [0 655],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_SG, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_SG, [PLUPERFECT_ACT_1_SG], [("~ν", "~ς")], rules {
        "" => [0 655],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_DU, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_DU, [PLUPERFECT_ACT_1_SG], [("~ιν", "~τον")], rules {
        "" => [0 655],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~τε")], rules {
        "" => [0 655],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_SG, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_SG, [PLUPERFECT_ACT_1_SG], [("~ν", "~")], rules {
        "" => [0 655],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_DU, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_DU, [PLUPERFECT_ACT_1_SG], [("~ιν", "~την")], rules {
        "" => [0 655],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~σᾰν")], rules {
        "" => [0 655],
    } listed {}, true, None),
    // PLUPERFECT_MID_1_SG, from PLUPERFECT_MID_3_SG.
    relation!(PLUPERFECT_MID_1_SG, [PLUPERFECT_MID_3_SG], [("~κτο", "~γμην"), ("~ντο", "~σμην"), ("~πτο", "~μην"), ("~πτο", "~μμην"), ("~το", "~μην")], rules {
        "" => [4 593, 0 41, 3 34, 1 9, 2 4],
        "ητο" => [4 243],
        "κτο" => [0 41],
        "ντο" => [1 9],
        "πτο" => [3 34, 2 4],
        "στο" => [4 184],
        "υτο" => [4 32],
        "ωτο" => [4 58],
    } listed {
        2 => [
            "ἐπεφορπτο",
        ],
    }, true, None),
    // PLUPERFECT_MID_1_DU, from PLUPERFECT_MID_1_PL. Few or no words have it: changed as PLUPERFECT_MID_2_PL is into PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_1_DU, [PLUPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 681],
    } listed {}, true, Some((PLUPERFECT_MID_2_PL, PLUPERFECT_MID_2_DU))),
    // PLUPERFECT_MID_1_PL, from PLUPERFECT_MID_1_SG.
    relation!(PLUPERFECT_MID_1_PL, [PLUPERFECT_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 681],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_SG, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_2_SG, [PLUPERFECT_MID_2_DU], [("~φθον", "~ψο"), ("~χθον", "~ξο"), ("~θον", "~ο"), ("~θον", "~σο")], rules {
        "" => [2 582, 1 41, 0 38, 3 19],
        "λθον" => [3 3],
        "νθον" => [3 8],
        "ρθον" => [3 8],
        "σθον" => [2 582],
        "φθον" => [0 38],
        "χθον" => [1 41],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_DU, from PERFECT_IND_MID_2_DU.
    relation!(PLUPERFECT_MID_2_DU, [PERFECT_IND_MID_2_DU], [("~αλελῠσθον", "~ελελῠσθον"), ("ἐπῐ~", "ἐπε~"), ("~τ~", "~ετ~"), ("κε~", "ἐ~"), ("με~", "ἐ~"), ("πε~", "ἐ~"), ("α~", "ε~"), ("ἀ~", "ε~"), ("~", "~"), ("~", "ε~"), ("~", "ἐ‹~")], rules {
        "" => [10 341, 8 272, 5 5, 3 3, 0 2, 1 2, 2 2, 4 2, 6 2, 7 2, 9 2],
        "υσθον" => [10 32, 8 3, 1 1, 2 1],
        "ᾰσθον" => [8 30, 10 22, 5 5, 3 3, 4 2],
        "λῠσθον" => [10 3, 0 2, 1 1],
        "ηφθον" => [8 7],
    } listed {
        2 => [
            "συντεθραυσθον",
        ],
        8 => [
            "δῐῃρησθον", "ειλεχθον", "εσχησθον", "εἰλεχθον", "εἱλκῠσθον", "εἱσθον", "εῳχθον",
            "κεκᾰλῠφθον", "κᾰθεωρᾱσθον", "ξῠρρηρρηχθον", "πεπᾰσθον", "περῐεστησθον", "ρρηρρηχθον",
            "ἀλᾰλησθον", "ἀτεθεισθον", "ἐδηδοσθον", "ἐζευχθον", "ἐρρῑφθον", "ἐρχθον", "ἐστηρῐχθον",
            "ἐστρωσθον", "ἐστᾰχθον", "ἠγωνῐσθον", "ἠκροασθον", "ἡσσησθον", "ὀρωρεσθον", "ὑφᾰνθον",
            "ὑφῃρησθον", "ὠμορχθον", "ὠργησθον", "ὡρμησθον", "ᾐδεσθον", "ῃτησθον",
        ],
        10 => [
            "κεκλεφθον", "κεκᾰσθον", "κεχρησθον", "κεχῠσθον", "μεμῐχθον", "μεμῡσθον", "πεπαιχθον",
            "πεπηχθον", "πεπλησθον", "πεπᾰσθον", "πεπῠσθον", "πεφᾰνθον",
        ],
    }, false, None),
    // PLUPERFECT_MID_2_PL, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_2_PL, [PLUPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 681],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_SG, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_SG, [PLUPERFECT_MID_2_SG], [("~ξο", "~κτο"), ("~σο", "~το"), ("~ψο", "~πτο"), ("~ο", "~το")], rules {
        "" => [1 417, 3 184, 0 41, 2 38],
        "ξο" => [0 41],
        "σο" => [1 417, 3 184],
        "ησο" => [1 243, 3 4],
        "λησο" => [1 22, 3 4],
        "ευσο" => [1 28, 3 2],
        "ωσο" => [1 58, 3 2],
        "ᾰσο" => [3 58, 1 8],
        "ῐσο" => [3 91, 1 3],
        "ψο" => [2 38],
    } listed {
        1 => [
            "κᾰθεστᾰσο", "πᾰρεστᾰσο", "ἐρρᾰσο", "ἐσπᾰσο",
        ],
        3 => [
            "εἱλκῠσο", "περιεκεκλεισο", "συνετεθραυσο", "ἐπεπλησο", "ἐπεπῠσο", "ὀμωμοσο", "ᾐδεσο",
        ],
    }, false, None),
    // PLUPERFECT_MID_3_DU, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_3_DU, [PLUPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 681],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_PL, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_PL, [PLUPERFECT_MID_2_SG], [("~ξο", "~γᾰτο"), ("~ξο", "~κᾰτο"), ("~ξο", "~χᾰτο"), ("~σο", "~δᾰτο"), ("~σο", "~θᾰτο"), ("~σο", "~ντο"), ("~σο", "~ᾰτο"), ("~ψο", "~βᾰτο"), ("~ψο", "~πᾰτο"), ("~ψο", "~φᾰτο"), ("~ο", "~ᾰτο")], rules {
        "" => [5 398, 3 137, 10 43, 0 19, 6 19, 9 18, 8 17, 2 15, 1 7, 7 3, 4 2],
        "ξο" => [0 19, 2 15, 1 7],
        "σο" => [5 398, 3 137, 10 43, 6 19, 4 2],
        "εσο" => [5 4, 10 4],
        "ησο" => [5 243, 4 2, 10 2],
        "λελησο" => [4 2, 10 1],
        "ισο" => [5 6, 10 5, 3 1],
        "λσο" => [6 3],
        "νσο" => [6 8],
        "ρσο" => [6 8],
        "υσο" => [5 32, 10 6, 3 1],
        "ωσο" => [5 58, 10 2],
        "ᾰσο" => [3 48, 10 9, 5 8],
        "ῐσο" => [3 83, 10 8, 5 3],
        "ψο" => [9 18, 8 17, 7 3],
    } listed {
        1 => [
            "ἐδεδειξο", "ἐδεδηξο", "ἐδεδῐδᾰξο", "ἐκεκαρξο", "ἐτετεξο",
        ],
        2 => [
            "εῳξο", "ηὐξο", "ἐδεδεξο", "ἐδεδοξο", "ἐτετευξο",
        ],
        4 => [
            "ἐλελησο",
        ],
        5 => [
            "κᾰθεστᾰσο", "πᾰρεστᾰσο", "ἐρρᾰσο", "ἐσπᾰσο",
        ],
        7 => [
            "ειληψο", "ἐπεφορψο", "ἐτετρῐψο",
        ],
        8 => [
            "περῐετεθαλψο", "ἐκεκλεψο", "ἐξηψο", "ἐρρῑψο", "ἐτεθᾰψο", "ἐτετῠψο",
        ],
        9 => [
            "ειληψο", "ἐτετῠψο",
        ],
        10 => [
            "εἱλκῠσο", "κεκρεμᾰσο", "κεκῠλῑσο", "πεπᾰσο", "περιεκεκλεισο", "συνετεθραυσο", "ἐγνωσο",
            "ἐδεδοξασο", "ἐπεπλησο", "ἐπεπῠσο", "ἐρερᾰντῐσο", "ἐστοχᾰσο", "ἐσχασο", "ὀμωμοσο",
            "ᾐδεσο",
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
        "" => [0 670],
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
        "" => [4 41, 3 8, 0 5, 1 2, 2 2],
        "ησαι" => [4 21],
        "ᾰσαι" => [0 5, 4 3, 1 2],
        "ῠσαι" => [3 8, 2 2],
    } listed {
        0 => [
            "κᾰθεστᾰσαι", "πᾰρεστᾰσαι", "ἑστᾰσαι",
        ],
        1 => [
            "λελᾰσαι", "πεφᾰσαι",
        ],
        2 => [
            "ἐκκεκρῠσαι",
        ],
    }, true, None),
    // FUTURE_PERFECT_IND_MID_1_DU, from FUTURE_PERFECT_IND_MID_1_SG. Few or no words have it: changed as FUTURE_PERFECT_IND_MID_2_SG is into FUTURE_PERFECT_IND_MID_2_DU.
    relation!(FUTURE_PERFECT_IND_MID_1_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 74],
    } listed {}, true, Some((FUTURE_PERFECT_IND_MID_2_SG, FUTURE_PERFECT_IND_MID_2_DU))),
    // FUTURE_PERFECT_IND_MID_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ῃ")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εσθον")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εσθε")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εται")], rules {
        "" => [0 74],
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
        "" => [0 74],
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
        "" => [0 71],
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
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_1_DU, from FUTURE_PERFECT_OPT_MID_1_SG. Few or no words have it: changed as FUTURE_PERFECT_OPT_MID_2_SG is into FUTURE_PERFECT_OPT_MID_2_DU.
    relation!(FUTURE_PERFECT_OPT_MID_1_DU, [FUTURE_PERFECT_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 74],
    } listed {}, true, Some((FUTURE_PERFECT_OPT_MID_2_SG, FUTURE_PERFECT_OPT_MID_2_DU))),
    // FUTURE_PERFECT_OPT_MID_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιμεθᾰ")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιο")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθον")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθε")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιτο")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθην")], rules {
        "" => [0 74],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιντο")], rules {
        "" => [0 74],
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
        "" => [0 71],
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
    // INFINITIVE_PRES_ACT, from IND_ACT_3_SG.
    relation!(INFINITIVE_PRES_ACT, [IND_ACT_3_SG], [("~εισῐ", "~ῐεναι"), ("~ησῐ", "~εναι"), ("~ησῐ", "~ᾰναι"), ("~στι", "~ιναι"), ("~στῐ", "~ιναι"), ("~ωσῐ", "~οναι"), ("~ῡσῐ", "~ῠναι"), ("~ει", "~ην"), ("~ι", "~υν"), ("~ᾳ", "~ᾱν"), ("~ῃ", "~ην"), ("~", "~ν")], rules {
        "" => [11 1353, 9 105, 8 98, 6 31, 2 24, 1 15, 10 8, 5 4, 7 4, 0 3, 3 2, 4 2],
        "ι" => [11 1353, 8 98, 7 4, 3 2],
        "ει" => [11 1353, 7 4],
        "γρει" => [7 2, 11 1],
        "οι" => [8 98],
        "τι" => [3 2],
        "ᾳ" => [9 105],
        "ῃ" => [10 8],
        "ῐ" => [6 31, 2 24, 1 15, 5 4, 0 3, 4 2],
        "ησῐ" => [2 24, 1 15],
        "θησῐ" => [1 7],
        "τησῐ" => [2 19],
        "ῑησῐ" => [1 5],
        "ισῐ" => [0 3],
        "ωσῐ" => [5 4],
        "ῡσῐ" => [6 31],
        "τῐ" => [4 2],
    } listed {
        1 => [
            "ἱησῐ",
        ],
        3 => [
            "πᾰρεστι",
        ],
        7 => [
            "λᾰτρειει",
        ],
    }, true, None),
    // INFINITIVE_PRES_MID, from IND_MID_2_DU.
    relation!(INFINITIVE_PRES_MID, [IND_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1611],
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
    // INFINITIVE_FUT_ACT, from FUTURE_OPT_ACT_1_PL.
    relation!(INFINITIVE_FUT_ACT, [FUTURE_OPT_ACT_1_PL], [("~οιμεν", "~ειν"), ("~οιμες", "~ιν"), ("~ῳμεν", "~ᾱν")], rules {
        "" => [0 1199, 1 4, 2 2],
        "ν" => [0 1199, 2 2],
        "ῳμεν" => [2 2],
        "ς" => [1 4],
    } listed {}, true, None),
    // INFINITIVE_FUT_MID, from FUTURE_IND_MID_2_DU.
    relation!(INFINITIVE_FUT_MID, [FUTURE_IND_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // INFINITIVE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(INFINITIVE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθαι")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // INFINITIVE_AOR_ACT, from PARTICIPLE_AOR_ACT.
    relation!(INFINITIVE_AOR_ACT, [PARTICIPLE_AOR_ACT], [("~α~ᾱς", "~ᾱ~αι"), ("~ι~ᾱς", "~ῑ~αι"), ("~υ~ᾱς", "~ῡ~αι"), ("~ους", "~ωναι"), ("~ων", "~ειν"), ("~ᾱς", "~αι"), ("~ᾱς", "~ηναι"), ("ᾱς~", "αι~"), ("~ς", "~ναι")], rules {
        "" => [5 1198, 4 110, 0 17, 8 16, 1 14, 2 7, 6 7, 3 6, 7 2],
        "ν" => [4 110],
        "ων" => [4 110],
        "ς" => [5 1198, 0 17, 8 16, 1 14, 2 7, 6 7, 3 6, 7 2],
        "ις" => [8 9],
        "υς" => [3 6, 8 4],
        "ᾱς" => [5 1198, 0 17, 1 14, 2 7, 6 7, 7 2, 8 1],
        "βᾱς" => [6 3, 5 1],
        "νᾱς" => [5 60, 0 6],
        "ανᾱς" => [0 6],
        "αξᾱς" => [0 2],
        "υξᾱς" => [2 3, 5 2],
        "ασᾱς" => [0 6],
        "ησᾱς" => [5 375, 6 1],
        "ισᾱς" => [5 12, 1 10],
        "ῐσᾱς" => [5 112],
        "τᾱς" => [6 2, 5 1],
        "λιψᾱς" => [1 2],
        "υψᾱς" => [2 2],
    } listed {
        0 => [
            "φραξᾱς",
        ],
        1 => [
            "καθισᾱς", "μειλιξᾱς", "σπισᾱς", "στιλψᾱς", "ἐσολοικισᾱς",
        ],
        2 => [
            "βλυσᾱς", "σφυξᾱς",
        ],
        6 => [
            "ξῠστᾱς", "τλᾱς", "ἀμφιστησᾱς", "ἀπᾰνᾰστᾱς",
        ],
        8 => [
            "δους", "προδους", "ἀδους", "ἀποδους",
        ],
    }, true, None),
    // INFINITIVE_AOR_MID, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(INFINITIVE_AOR_MID, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // INFINITIVE_AOR_PASS, from AORIST_SUBJ_PASS_3_SG.
    relation!(INFINITIVE_AOR_PASS, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ηναι")], rules {
        "" => [0 1073],
    } listed {}, true, None),
    // INFINITIVE_PERF_ACT, from PERFECT_IMPERATIVE_ACT_2_PL.
    relation!(INFINITIVE_PERF_ACT, [PERFECT_IMPERATIVE_ACT_2_PL], [("~τε", "~ναι")], rules {
        "" => [0 1001],
    } listed {}, true, None),
    // INFINITIVE_PERF_MID, from PERFECT_IND_MID_2_DU.
    relation!(INFINITIVE_PERF_MID, [PERFECT_IND_MID_2_DU], [("~ισθον", "~ῑσθαι"), ("~α~ον", "~ᾱ~αι"), ("~υ~ον", "~ῡ~αι"), ("~ον", "~αι")], rules {
        "" => [3 975, 1 20, 0 7, 2 4],
        "ανθον" => [1 3, 3 1],
        "αρθον" => [1 3],
        "ασθον" => [1 8],
        "ησθον" => [3 340],
        "ισθον" => [3 17, 0 7],
        "αφθον" => [1 3],
    } listed {
        0 => [
            "τετισθον", "ἐπτισθον",
        ],
        1 => [
            "πεποιμανθον", "περῐτεθαλφθον", "ἠρυθρανθον",
        ],
        2 => [
            "μεμεθυσθον", "ἐκκεχυσθον",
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
        "" => [0 71],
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
        "" => [6 1568, 5 31, 3 25, 2 15, 4 4, 0 3, 1 3],
        "ι" => [0 3, 1 3],
        "ω" => [6 1568],
        "ῐ" => [5 31, 3 25, 2 15, 4 4],
        "ημῐ" => [3 25, 2 15],
        "θημῐ" => [2 7],
        "τημῐ" => [3 19],
        "ῑημῐ" => [2 5],
        "ωμῐ" => [4 4],
        "ῡμῐ" => [5 31],
    } listed {
        0 => [
            "πᾰρειμι",
        ],
    }, true, None),
    // PARTICIPLE_PRES_MID, from IND_MID_1_SG.
    relation!(PARTICIPLE_PRES_MID, [IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1610],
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
        "" => [0 1206],
    } listed {}, true, None),
    // PARTICIPLE_FUT_MID, from FUTURE_IND_MID_1_SG.
    relation!(PARTICIPLE_FUT_MID, [FUTURE_IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1336],
    } listed {}, true, None),
    // PARTICIPLE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(PARTICIPLE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 939],
    } listed {}, true, None),
    // PARTICIPLE_AOR_ACT, from AORIST_OPT_ACT_3_SG.
    relation!(PARTICIPLE_AOR_ACT, [AORIST_OPT_ACT_3_SG], [("~αιη", "~ᾱς"), ("~ειε", "~ᾱς"), ("ειε~", "ᾱς~"), ("~ιη", "~υς"), ("~οι", "~ων"), ("~η", "~ς")], rules {
        "" => [1 1239, 4 110, 3 10, 5 9, 0 8, 2 2],
        "ε" => [1 1239, 2 2],
        "η" => [3 10, 5 9, 0 8],
        "αιη" => [0 8],
        "ειη" => [5 7],
        "οιη" => [3 10],
        "ι" => [4 110],
        "οι" => [4 110],
    } listed {}, true, None),
    // PARTICIPLE_AOR_MID, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(PARTICIPLE_AOR_MID, [AORIST_IMPERATIVE_MID_2_DU], [("~εσθον", "~ομενος"), ("~σθον", "~μενος")], rules {
        "" => [1 1237, 0 99],
        "εσθον" => [0 99, 1 7],
        "ᾰσθον" => [1 1223],
    } listed {
        1 => [
            "εκθεσθον", "ενθεσθον", "θεσθον", "κᾰθεσθον", "ξῠνεσθον", "προεσθον", "ἐκθεσθον",
        ],
    }, true, None),
    // PARTICIPLE_AOR_PASS, from AORIST_SUBJ_PASS_3_SG.
    relation!(PARTICIPLE_AOR_PASS, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~εις")], rules {
        "" => [0 1072],
    } listed {}, true, None),
    // PARTICIPLE_PERF_ACT, from PERFECT_IND_ACT_1_PL.
    relation!(PARTICIPLE_PERF_ACT, [PERFECT_IND_ACT_1_PL], [("~ᾰμεν", "~ως")], rules {
        "" => [0 1001],
    } listed {}, true, None),
    // PARTICIPLE_PERF_MID, from PERFECT_IND_MID_1_PL.
    relation!(PARTICIPLE_PERF_MID, [PERFECT_IND_MID_1_PL], [("~θᾰ", "~νος")], rules {
        "" => [0 1005],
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
        "" => [0 71],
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
