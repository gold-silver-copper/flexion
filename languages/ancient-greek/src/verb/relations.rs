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
        "" => [0 1855],
    } listed {}, true, Some((IND_ACT_2_PL, IND_ACT_2_DU))),
    // IND_ACT_1_PL, from INFINITIVE_PRES_ACT.
    relation!(IND_ACT_1_PL, [INFINITIVE_PRES_ACT], [("~εναι", "~μεν"), ("~ιναι", "~σμεν"), ("~ειν", "~ομεν"), ("~ειν", "~ουμεν"), ("~ναι", "~μεν"), ("~ην", "~ωμεν"), ("~ιν", "~ομεν"), ("~ᾱν", "~ωμεν"), ("~ν", "~μεν")], rules {
        "" => [2 1133, 3 376, 7 118, 8 100, 4 86, 6 13, 5 8, 0 6, 1 6],
        "ι" => [4 86, 0 6, 1 6],
        "εναι" => [4 19, 0 6],
        "ιναι" => [1 6],
        "ᾰναι" => [4 27],
        "ῠναι" => [4 36],
        "ν" => [2 1133, 3 376, 7 118, 8 100, 6 13, 5 8],
        "ην" => [5 8],
        "ιν" => [2 1133, 3 376, 6 13],
        "γειν" => [2 49, 3 43],
        "εγειν" => [2 13],
        "ογειν" => [3 14],
        "υργειν" => [3 10],
        "ζειν" => [2 291, 6 1],
        "θειν" => [2 20, 3 20],
        "οιειν" => [3 7],
        "ικειν" => [3 8],
        "σκειν" => [2 33, 3 1],
        "ῐκειν" => [3 5],
        "λειν" => [2 38, 3 34, 6 4],
        "λλειν" => [2 30],
        "πλειν" => [6 3],
        "ᾰλειν" => [3 9],
        "μειν" => [3 33, 2 5],
        "ινειν" => [2 56, 3 2],
        "ονειν" => [3 18],
        "ᾰνειν" => [2 38, 3 2],
        "ῡνειν" => [2 31],
        "οειν" => [3 8, 2 2],
        "οπειν" => [3 7],
        "ρειν" => [3 54, 2 45, 6 1],
        "ερειν" => [2 14, 3 2],
        "ορειν" => [3 18],
        "ωρειν" => [3 9],
        "σειν" => [2 59, 3 4],
        "τειν" => [2 64, 3 40],
        "ετειν" => [3 9],
        "πτειν" => [2 45],
        "στειν" => [3 8],
        "ττειν" => [2 18],
        "υειν" => [2 116],
        "ᾰφειν" => [3 6, 2 1],
        "ᾰχειν" => [3 8, 2 2],
        "ῡειν" => [2 33],
        "υν" => [8 100],
        "ᾱν" => [7 118],
    } listed {
        2 => [
            "δῃοειν",
        ],
        6 => [
            "ζειν", "θωειν", "μωλειν", "νειν", "ξειν", "πνειν", "χειν", "ἐκρειν", "ἐκχειν", "ῥειν",
        ],
    }, true, None),
    // IND_ACT_2_SG, from SUBJ_ACT_2_SG.
    relation!(IND_ACT_2_SG, [SUBJ_ACT_2_SG], [("~ειδῃς", "~οισθᾰ"), ("~ῐῃς", "~ει"), ("~ῠῃς", "~ῡς"), ("~ῃρ", "~ειρ"), ("~ῃς", "~ει"), ("~ῃς", "~εις"), ("~ῃς", "~ης"), ("~ῃς", "~ις"), ("~ῳς", "~ως"), ("~", "~")], rules {
        "" => [5 1514, 9 227, 6 45, 2 36, 7 12, 4 6, 1 4, 8 4, 0 2, 3 2],
        "ρ" => [3 2],
        "ις" => [9 100],
        "ᾳς" => [9 118],
        "ῃς" => [5 1514, 6 45, 2 36, 7 12, 9 9, 4 6, 1 4, 0 2],
        "γῃς" => [5 92],
        "δῃς" => [5 28, 0 2],
        "εῃς" => [5 15, 7 12],
        "ζῃς" => [5 291, 9 3],
        "θῃς" => [5 40, 6 9],
        "ῐθῃς" => [6 7],
        "κῃς" => [5 84],
        "σῃς" => [5 63],
        "τῃς" => [5 104, 6 21, 4 1],
        "πτῃς" => [5 45],
        "στῃς" => [6 21, 5 8],
        "υῃς" => [5 116],
        "χῃς" => [5 63],
        "ψῃς" => [5 3, 9 2],
        "ῐῃς" => [5 5, 1 4, 6 1],
        "ῑῃς" => [6 7, 5 6],
        "ῠῃς" => [2 36, 5 24],
        "νῠῃς" => [2 34, 5 7],
        "ῳς" => [8 4],
    } listed {
        0 => [
            "ξῠνειδῃς", "προειδῃς",
        ],
        6 => [
            "διατιθῃς", "κᾰθῑῃς", "προϊῃς", "ἀφῑῃς", "ἐκτιθῃς", "ἐνῑῃς", "ἐξῑῃς", "ἐπᾰνῐῃς",
            "ἐφῑῃς", "ἱῃς",
        ],
        9 => [
            "φῃς", "χρῃς",
        ],
    }, true, None),
    // IND_ACT_2_DU, from INFINITIVE_PRES_ACT.
    relation!(IND_ACT_2_DU, [INFINITIVE_PRES_ACT], [("~εναι", "~τον"), ("~ιναι", "~στον"), ("~ναι", "~τον"), ("~ην", "~ετον"), ("~ιν", "~τον"), ("~ν", "~τον")], rules {
        "" => [4 1133, 5 618, 2 86, 0 6, 1 6, 3 2],
        "ι" => [2 86, 0 6, 1 6],
        "εναι" => [2 19, 0 6],
        "ιναι" => [1 6],
        "ᾰναι" => [2 27],
        "ῠναι" => [2 36],
        "ν" => [4 1133, 5 618, 3 2],
        "ην" => [5 10, 3 2],
        "ιν" => [4 1133, 5 389],
        "γειν" => [4 49, 5 43],
        "εγειν" => [4 13],
        "ογειν" => [5 14],
        "υργειν" => [5 10],
        "ζειν" => [4 291, 5 1],
        "θειν" => [4 20, 5 20],
        "οιειν" => [5 7],
        "ικειν" => [5 8],
        "σκειν" => [4 33, 5 1],
        "ῐκειν" => [5 5],
        "λειν" => [4 38, 5 38],
        "λλειν" => [4 30],
        "ᾰλειν" => [5 9],
        "μειν" => [5 33, 4 5],
        "ινειν" => [4 56, 5 2],
        "ονειν" => [5 18],
        "ᾰνειν" => [4 38, 5 2],
        "ῡνειν" => [4 31],
        "οειν" => [5 8, 4 2],
        "οπειν" => [5 7],
        "ρειν" => [5 55, 4 46],
        "ερειν" => [4 14, 5 2],
        "ορειν" => [5 18],
        "ωρειν" => [5 9],
        "σειν" => [4 59, 5 4],
        "ετειν" => [5 9],
        "πτειν" => [4 45],
        "στειν" => [5 8],
        "ττειν" => [4 18],
        "ᾰτειν" => [5 5],
        "υειν" => [4 116],
        "ᾰφειν" => [5 6, 4 1],
        "ᾰχειν" => [5 8, 4 2],
        "ῡειν" => [4 33],
        "υν" => [5 100],
        "ᾱν" => [5 118],
    } listed {
        3 => [
            "θναισκην", "λᾰτρειην",
        ],
        4 => [
            "δῃοειν",
        ],
        5 => [
            "ζειν", "θωειν", "μωλειν", "νειν", "ξειν", "πλειν", "πνειν", "χειν", "ἀντεπιπλειν",
            "ἐκχειν", "ῥειν",
        ],
    }, true, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1855],
    } listed {}, true, None),
    // IND_ACT_3_SG, from IND_ACT_2_SG.
    relation!(IND_ACT_3_SG, [IND_ACT_2_SG], [("~σθᾰ", "~δε"), ("~ι", "~στι"), ("~ι", "~στῐ"), ("~ρ", "~"), ("~ς", "~"), ("~ς", "~σῐ"), ("~", "~σῐ")], rules {
        "" => [4 1752, 5 85, 6 6, 1 3, 2 3, 0 2, 3 2],
        "ι" => [6 6, 1 3, 2 3],
        "ρ" => [3 2],
        "ς" => [4 1752, 5 85],
        "ης" => [5 45],
        "ις" => [4 1626],
        "ως" => [5 4],
        "ᾳς" => [4 118],
        "ῡς" => [5 36],
        "ᾰ" => [0 2],
    } listed {
        1 => [
            "μετει", "πᾰρει",
        ],
        2 => [
            "ἐνει",
        ],
    }, true, None),
    // IND_ACT_3_DU, from IND_ACT_2_DU.
    relation!(IND_ACT_3_DU, [IND_ACT_2_DU], [], none, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~εις", "~ᾱσι"), ("~εις", "~ᾱσῐ"), ("~ις", "~ᾱσῐ"), ("~υς", "~ᾱσῐ"), ("~ων", "~εισι"), ("~ων", "~εισῐ"), ("~ων", "~οντῐ"), ("~ων", "~ουσῐ"), ("~ων", "~ᾱσῐ"), ("~ῡς", "~ῠᾱσῐ"), ("~ν", "~σῐ"), ("~ς", "~σῐ")], rules {
        "" => [7 1622, 10 125, 9 36, 11 26, 2 10, 0 6, 8 5, 3 4, 4 3, 5 3, 6 3, 1 2],
        "ν" => [7 1622, 10 125, 8 5, 4 3, 5 3, 6 3],
        "ζων" => [7 291, 10 4],
        "θων" => [7 42],
        "μων" => [7 45, 10 11],
        "σσων" => [7 61],
        "ρτων" => [10 3, 7 1],
        "υων" => [7 116],
        "ῐων" => [7 10, 10 8, 8 4],
        "ς" => [9 36, 11 26, 2 10, 0 6, 3 4, 1 2],
        "ις" => [2 10, 0 6, 1 2],
        "θεις" => [2 9],
        "ῑεις" => [0 5, 1 2],
        "υς" => [3 4],
        "ᾱς" => [11 26],
        "ῡς" => [9 36],
    } listed {
        8 => [
            "προϊων", "ἀπῐων",
        ],
        10 => [
            "παρορων",
        ],
    }, true, None),
    // IND_MID_1_SG, from PRESENT_IMPERATIVE_ACT_3_PL.
    relation!(IND_MID_1_SG, [PRESENT_IMPERATIVE_ACT_3_PL], [("~ντων", "~μαι"), ("~ντω", "~μαι")], rules {
        "" => [0 1683, 1 1],
    } listed {}, true, None),
    // IND_MID_1_DU, from IND_MID_1_SG. Few or no words have it: changed as IND_MID_3_SG is into IND_MID_3_DU.
    relation!(IND_MID_1_DU, [IND_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1906],
    } listed {}, true, Some((IND_MID_3_SG, IND_MID_3_DU))),
    // IND_MID_1_PL, from IND_MID_1_SG.
    relation!(IND_MID_1_PL, [IND_MID_1_SG], [("~αι", "~εθα"), ("~αι", "~εθᾰ")], rules {
        "" => [1 1899, 0 5],
        "ιμαι" => [0 5],
    } listed {}, true, None),
    // IND_MID_2_SG, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(IND_MID_2_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~ῑ~ε", "~ι~ῃ"), ("~ῡ~ε", "~υ~ῃ"), ("~ει", "~ῃ"), ("~ε", "~ῃ"), ("~η", "~ᾰσαι"), ("~η", "~ῃ"), ("~ι", "~σαι"), ("~ι", "~ῃ"), ("~υ", "~ι"), ("~υ", "~σαι"), ("~ᾱ", "~ᾳ"), ("~ῡ", "~ῠσαι"), ("~", "~"), ("~", "~αι")], rules {
        "" => [3 1011, 12 342, 10 108, 8 95, 11 36, 4 26, 6 18, 13 17, 7 8, 1 5, 9 4, 5 3, 0 2, 2 2],
        "ε" => [3 1011, 13 17, 1 5, 0 2],
        "δδε" => [13 2],
        "ῐζε" => [3 130],
        "ῡζε" => [1 3],
        "ιε" => [3 14, 13 3],
        "ττε" => [3 15, 13 3],
        "η" => [4 26, 5 3],
        "τη" => [4 21],
        "ι" => [12 342, 6 18, 7 8, 2 2],
        "γει" => [12 38],
        "θει" => [12 17, 6 9],
        "ῐθει" => [6 7],
        "τει" => [12 38],
        "ῑει" => [6 7],
        "υ" => [8 95, 9 4],
        "δου" => [9 4, 8 3],
        "ᾱ" => [10 108],
        "ῡ" => [11 36],
        "νῡ" => [11 34],
    } listed {
        9 => [
            "δῐδου", "προδῐδου", "πᾰρᾰδιδου", "ἀντᾰποδῐδου",
        ],
    }, false, None),
    // IND_MID_2_DU, from PRESENT_IMPERATIVE_MID_3_SG.
    relation!(IND_MID_2_DU, [PRESENT_IMPERATIVE_MID_3_SG], [("~ω", "~ον")], rules {
        "" => [0 1901],
    } listed {}, true, None),
    // IND_MID_2_PL, from IND_MID_2_DU.
    relation!(IND_MID_2_PL, [IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1906],
    } listed {}, true, None),
    // IND_MID_3_SG, from IND_MID_2_DU.
    relation!(IND_MID_3_SG, [IND_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1906],
    } listed {}, true, None),
    // IND_MID_3_DU, from IND_MID_2_DU.
    relation!(IND_MID_3_DU, [IND_MID_2_DU], [], none, true, None),
    // IND_MID_3_PL, from IND_MID_1_SG.
    relation!(IND_MID_3_PL, [IND_MID_1_SG], [("~μαι", "~νται")], rules {
        "" => [0 1905],
    } listed {}, true, None),
    // IND_PASS_1_SG, from IND_MID_1_SG.
    relation!(IND_PASS_1_SG, [IND_MID_1_SG], [], none, true, None),
    // IND_PASS_1_DU, from IND_PASS_1_SG. Few or no words have it: changed as IND_PASS_3_SG is into IND_PASS_3_DU.
    relation!(IND_PASS_1_DU, [IND_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1827],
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
    relation!(SUBJ_ACT_1_SG, [IND_ACT_1_SG], [("~ειμι", "~ω"), ("~ειμι", "~ῐω"), ("~οιδᾰ", "~ειδω"), ("~ημῐ", "~ω"), ("~ῡμῐ", "~ῠω"), ("~μῐ", "~"), ("~", "~")], rules {
        "" => [6 1754, 3 46, 4 36, 0 5, 5 4, 1 3, 2 2],
        "ι" => [0 5, 1 3],
        "ω" => [6 1754],
        "ᾰ" => [2 2],
        "ῐ" => [3 46, 4 36, 5 4],
        "ημῐ" => [3 46],
        "ωμῐ" => [5 4],
        "ῡμῐ" => [4 36],
    } listed {}, true, None),
    // SUBJ_ACT_1_DU, from SUBJ_ACT_1_PL. Few or no words have it: changed as SUBJ_ACT_2_PL is into SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_1_DU, [SUBJ_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1855],
    } listed {}, true, Some((SUBJ_ACT_2_PL, SUBJ_ACT_2_DU))),
    // SUBJ_ACT_1_PL, from SUBJ_ACT_1_SG.
    relation!(SUBJ_ACT_1_PL, [SUBJ_ACT_1_SG], [("~", "~μεν"), ("~", "~μερ"), ("~", "~μες")], rules {
        "" => [0 1851, 1 2, 2 2],
    } listed {}, true, None),
    // SUBJ_ACT_2_SG, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_2_SG, [SUBJ_ACT_2_DU], [("~ητον", "~ῃρ"), ("~ητον", "~ῃς"), ("~ωτον", "~οις"), ("~ωτον", "~ῳς"), ("~ᾱτον", "~ᾳς")], rules {
        "" => [1 1630, 4 118, 2 100, 3 4, 0 2],
        "ητον" => [1 1630, 0 2],
        "ωτον" => [2 100, 3 4],
        "δωτον" => [3 4, 2 3],
        "ᾱτον" => [4 118],
    } listed {
        3 => [
            "δῐδωτον", "προδῐδωτον", "πᾰρᾰδιδωτον", "ἀντᾰποδῐδωτον",
        ],
    }, true, None),
    // SUBJ_ACT_2_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_ACT_2_DU, [SUBJ_MID_2_DU], [("~σθον", "~τον")], rules {
        "" => [0 1684],
    } listed {}, true, None),
    // SUBJ_ACT_2_PL, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_2_PL, [SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1855],
    } listed {}, true, None),
    // SUBJ_ACT_3_SG, from SUBJ_ACT_2_SG.
    relation!(SUBJ_ACT_3_SG, [SUBJ_ACT_2_SG], [("~ρ", "~"), ("~ς", "~")], rules {
        "" => [1 1853, 0 2],
        "ρ" => [0 2],
        "ς" => [1 1853],
    } listed {}, true, None),
    // SUBJ_ACT_3_DU, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_3_DU, [SUBJ_ACT_2_DU], [], none, true, None),
    // SUBJ_ACT_3_PL, from SUBJ_ACT_1_SG.
    relation!(SUBJ_ACT_3_PL, [SUBJ_ACT_1_SG], [("~", "~ντῐ"), ("~", "~σι"), ("~", "~σῐ")], rules {
        "" => [2 1846, 1 4, 0 3],
    } listed {}, true, None),
    // SUBJ_MID_1_SG, from SUBJ_ACT_1_SG.
    relation!(SUBJ_MID_1_SG, [SUBJ_ACT_1_SG], [("~", "~μαι")], rules {
        "" => [0 1684],
    } listed {}, true, None),
    // SUBJ_MID_1_DU, from SUBJ_MID_1_PL. Few or no words have it: changed as SUBJ_MID_2_PL is into SUBJ_MID_2_DU.
    relation!(SUBJ_MID_1_DU, [SUBJ_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1904],
    } listed {}, true, Some((SUBJ_MID_2_PL, SUBJ_MID_2_DU))),
    // SUBJ_MID_1_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_1_PL, [SUBJ_MID_1_SG], [("~αι", "~εθᾰ"), ("~", "~μεν")], rules {
        "" => [0 1900, 1 2],
        "ι" => [0 1900],
        "ω" => [1 2],
    } listed {}, true, None),
    // SUBJ_MID_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_MID_2_SG, [SUBJ_ACT_3_SG], [], none, true, None),
    // SUBJ_MID_2_DU, from OPT_MID_2_SG.
    relation!(SUBJ_MID_2_DU, [OPT_MID_2_SG], [("~εοιο", "~ησθον"), ("~αιο", "~ησθον"), ("~ειο", "~ησθον"), ("~οιο", "~εησθον"), ("~οιο", "~ησθον"), ("~οιο", "~ωσθον"), ("~οις", "~ητον"), ("~ῳο", "~ησθον"), ("~ῳο", "~ᾱσθον")], rules {
        "" => [4 1607, 8 123, 5 108, 1 34, 2 19, 3 4, 7 4, 0 2, 6 2],
        "ιο" => [4 1607, 5 108, 1 34, 2 19, 3 4, 0 2],
        "αιο" => [1 34],
        "ειο" => [2 19],
        "οιο" => [4 1607, 5 108, 3 4, 0 2],
        "ῐδοιο" => [5 3, 4 1],
        "ζοιο" => [4 298],
        "ιοιο" => [4 25, 5 14],
        "κοιο" => [4 75, 3 4, 5 3],
        "λοιο" => [4 81, 5 15],
        "ροιο" => [4 100, 5 20],
        "υοιο" => [4 117],
        "ῐοιο" => [5 8, 4 4],
        "ῠοιο" => [4 63],
        "ῳο" => [8 123, 7 4],
        "ς" => [6 2],
    } listed {
        4 => [
            "δῐδοιο",
        ],
        5 => [
            "δῐδοιο", "προδῐδοιο", "πᾰρᾰδιδοιο", "ἀντᾰποδῐδοιο", "ἀροιο",
        ],
    }, true, None),
    // SUBJ_MID_2_PL, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_2_PL, [SUBJ_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1904],
    } listed {}, true, None),
    // SUBJ_MID_3_SG, from SUBJ_MID_2_PL.
    relation!(SUBJ_MID_3_SG, [SUBJ_MID_2_PL], [("~ητε", "~ῃ"), ("~σθε", "~ται")], rules {
        "" => [1 1902, 0 2],
        "τε" => [0 2],
    } listed {}, true, None),
    // SUBJ_MID_3_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_3_DU, [SUBJ_MID_2_DU], [], none, true, None),
    // SUBJ_MID_3_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_3_PL, [SUBJ_MID_1_SG], [("~ωμαι", "~εωνται"), ("~μαι", "~νται"), ("~", "~σῐ")], rules {
        "" => [1 1896, 0 4, 2 2],
        "κωμαι" => [1 87, 0 4],
        "ω" => [2 2],
    } listed {}, true, None),
    // SUBJ_PASS_1_SG, from SUBJ_MID_1_SG.
    relation!(SUBJ_PASS_1_SG, [SUBJ_MID_1_SG], [], none, true, None),
    // SUBJ_PASS_1_DU, from SUBJ_PASS_1_SG. Few or no words have it: changed as SUBJ_PASS_3_SG is into SUBJ_PASS_3_DU.
    relation!(SUBJ_PASS_1_DU, [SUBJ_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1825],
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
        "" => [6 1126, 4 376, 12 117, 11 103, 13 36, 7 26, 14 19, 10 14, 9 8, 3 5, 5 5, 0 4, 1 2, 2 2, 8 2],
        "ε" => [6 1126, 3 5, 2 2],
        "ῡζε" => [3 3, 6 1],
        "η" => [7 26, 9 8, 8 2],
        "ζη" => [9 3],
        "γρη" => [8 2],
        "τη" => [7 21],
        "ι" => [4 376, 14 19, 10 14, 0 4],
        "ει" => [4 376, 14 19, 10 14],
        "γει" => [4 43],
        "θει" => [4 20, 14 9, 10 1],
        "ῐθει" => [14 7],
        "πλει" => [10 3],
        "τει" => [4 40],
        "ῑει" => [14 7],
        "θι" => [0 4],
        "υ" => [11 103],
        "ου" => [11 103],
        "ᾱ" => [12 117],
        "ῐ" => [5 5, 1 2],
        "ῡ" => [13 36],
        "νῡ" => [13 34],
    } listed {}, false, None),
    // OPT_ACT_1_DU, from OPT_ACT_1_PL. Few or no words have it: changed as OPT_ACT_2_PL is into OPT_ACT_2_DU.
    relation!(OPT_ACT_1_DU, [OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1855],
    } listed {}, true, Some((OPT_ACT_2_PL, OPT_ACT_2_DU))),
    // OPT_ACT_1_PL, from PARTICIPLE_PRES_ACT.
    relation!(OPT_ACT_1_PL, [PARTICIPLE_PRES_ACT], [("~υς", "~ιμεν"), ("~ων", "~ειημεν"), ("~ων", "~ειμεν"), ("~ων", "~οιμεν"), ("~ων", "~οιμερ"), ("~ων", "~οιμες"), ("~ων", "~ῳμεν"), ("~ως", "~ειμεν"), ("~ᾱς", "~αιμεν"), ("~ῡς", "~ῠοιμεν"), ("~ς", "~μεν")], rules {
        "" => [3 1629, 6 125, 9 36, 8 27, 10 19, 0 4, 1 4, 2 2, 4 2, 5 2, 7 2],
        "ν" => [3 1629, 6 125, 1 4, 2 2, 4 2, 5 2],
        "ζων" => [3 291, 6 4],
        "θων" => [3 42],
        "μων" => [3 45, 6 11],
        "σσων" => [3 61],
        "ρτων" => [6 3, 3 1],
        "υων" => [3 116],
        "ῐων" => [3 14, 6 8],
        "ς" => [9 36, 8 27, 10 19, 0 4, 7 2],
        "ις" => [10 19],
        "υς" => [0 4],
        "ως" => [7 2],
        "ᾱς" => [8 27],
        "ῡς" => [9 36],
    } listed {
        6 => [
            "παρορων", "ἐμπῐμπρων", "ὠχρῐων",
        ],
    }, true, None),
    // OPT_ACT_2_SG, from OPT_ACT_1_SG.
    relation!(OPT_ACT_2_SG, [OPT_ACT_1_SG], [("~μῐ", "~ρ"), ("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [1 1193, 2 659, 0 2],
        "ν" => [2 659],
        "ῐ" => [1 1193, 0 2],
    } listed {}, true, None),
    // OPT_ACT_2_DU, from OPT_ACT_1_PL.
    relation!(OPT_ACT_2_DU, [OPT_ACT_1_PL], [("~μεν", "~τον"), ("~μερ", "~τον"), ("~μες", "~τον")], rules {
        "" => [0 1851, 1 2, 2 2],
        "ν" => [0 1851],
        "ρ" => [1 2],
        "ς" => [2 2],
    } listed {}, true, None),
    // OPT_ACT_2_PL, from OPT_ACT_1_PL.
    relation!(OPT_ACT_2_PL, [OPT_ACT_1_PL], [("~μεν", "~τε"), ("~μερ", "~τε"), ("~μες", "~τε")], rules {
        "" => [0 1851, 1 2, 2 2],
        "ν" => [0 1851],
        "ρ" => [1 2],
        "ς" => [2 2],
    } listed {}, true, None),
    // OPT_ACT_3_SG, from OPT_ACT_1_SG.
    relation!(OPT_ACT_3_SG, [OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 1195, 1 659],
        "ν" => [1 659],
        "ῐ" => [0 1195],
    } listed {}, true, None),
    // OPT_ACT_3_DU, from OPT_ACT_1_PL.
    relation!(OPT_ACT_3_DU, [OPT_ACT_1_PL], [("~μεν", "~την"), ("~μεν", "~τᾱν"), ("~μερ", "~τᾱν"), ("~μες", "~τᾱν")], rules {
        "" => [0 1848, 1 2, 2 2, 3 2],
        "ν" => [0 1848, 1 2],
        "ρ" => [2 2],
        "ς" => [3 2],
    } listed {}, true, None),
    // OPT_ACT_3_PL, from OPT_ACT_1_PL.
    relation!(OPT_ACT_3_PL, [OPT_ACT_1_PL], [("~μεν", "~εν"), ("~μεν", "~ησᾰν"), ("~μεν", "~σαν"), ("~μερ", "~εν"), ("~μες", "~εν")], rules {
        "" => [0 1845, 1 2, 2 2, 3 2, 4 2],
        "ημεν" => [2 2],
        "ειμεν" => [0 21, 1 2],
        "οιμεν" => [0 1670],
        "ρ" => [3 2],
        "ς" => [4 2],
    } listed {}, true, None),
    // OPT_MID_1_SG, from OPT_MID_2_SG.
    relation!(OPT_MID_1_SG, [OPT_MID_2_SG], [("~ο", "~μην"), ("~ο", "~μᾱν"), ("~ς", "~μῐ")], rules {
        "" => [0 1898, 1 3, 2 2],
        "ς" => [2 2],
    } listed {}, true, None),
    // OPT_MID_1_DU, from OPT_MID_1_PL. Few or no words have it: changed as OPT_MID_2_PL is into OPT_MID_2_DU.
    relation!(OPT_MID_1_DU, [OPT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1902],
    } listed {}, true, Some((OPT_MID_2_PL, OPT_MID_2_DU))),
    // OPT_MID_1_PL, from OPT_MID_2_SG.
    relation!(OPT_MID_1_PL, [OPT_MID_2_SG], [("~ο", "~μεθᾰ"), ("~ς", "~μεν")], rules {
        "" => [0 1900, 1 2],
        "ο" => [0 1900],
        "ς" => [1 2],
    } listed {}, true, None),
    // OPT_MID_2_SG, from SUBJ_MID_1_SG.
    relation!(OPT_MID_2_SG, [SUBJ_MID_1_SG], [("~ωμαι", "~αιο"), ("~ωμαι", "~ειο"), ("~ωμαι", "~οιο"), ("~ωμαι", "~ῳο"), ("~ω", "~οις")], rules {
        "" => [2 1721, 3 127, 0 33, 1 19, 4 2],
        "ζωμαι" => [2 298],
        "θωμαι" => [2 40, 1 10],
        "ῐθωμαι" => [1 8],
        "μωμαι" => [2 46, 3 11],
        "χρωμαι" => [3 3],
        "τωμαι" => [2 113, 0 22, 3 14],
        "πτωμαι" => [2 46, 3 1],
        "στωμαι" => [0 22, 2 9, 3 1],
        "υωμαι" => [2 117],
        "ῐωμαι" => [2 12, 3 9],
        "ῑωμαι" => [1 7, 2 6],
        "ῠωμαι" => [2 63],
        "ω" => [4 2],
    } listed {
        0 => [
            "δῠνωμαι", "κῐδνωμαι",
        ],
        1 => [
            "προϊωμαι",
        ],
        2 => [
            "ἀρωμαι",
        ],
        3 => [
            "παρορωμαι", "ἀρωμαι", "ὠχρῐωμαι",
        ],
    }, true, None),
    // OPT_MID_2_DU, from OPT_MID_2_SG.
    relation!(OPT_MID_2_DU, [OPT_MID_2_SG], [("~ο", "~σθον"), ("~ς", "~τον")], rules {
        "" => [0 1900, 1 2],
        "ο" => [0 1900],
        "ς" => [1 2],
    } listed {}, true, None),
    // OPT_MID_2_PL, from OPT_MID_2_SG.
    relation!(OPT_MID_2_PL, [OPT_MID_2_SG], [("~ο", "~σθε"), ("~ς", "~τε")], rules {
        "" => [0 1901, 1 2],
        "ο" => [0 1901],
        "ς" => [1 2],
    } listed {}, true, None),
    // OPT_MID_3_SG, from OPT_MID_2_SG.
    relation!(OPT_MID_3_SG, [OPT_MID_2_SG], [("~ο", "~το"), ("~ς", "~")], rules {
        "" => [0 1901, 1 2],
        "ο" => [0 1901],
        "ς" => [1 2],
    } listed {}, true, None),
    // OPT_MID_3_DU, from OPT_MID_2_DU.
    relation!(OPT_MID_3_DU, [OPT_MID_2_DU], [("~ον", "~ην"), ("~ον", "~ᾱν")], rules {
        "" => [0 1900, 1 3],
    } listed {}, true, None),
    // OPT_MID_3_PL, from OPT_MID_2_SG.
    relation!(OPT_MID_3_PL, [OPT_MID_2_SG], [("~ο", "~ντο"), ("~ς", "~εν")], rules {
        "" => [0 1899, 1 2],
        "ο" => [0 1899],
        "ς" => [1 2],
    } listed {}, true, None),
    // OPT_PASS_1_SG, from OPT_MID_1_SG.
    relation!(OPT_PASS_1_SG, [OPT_MID_1_SG], [], none, true, None),
    // OPT_PASS_1_DU, from OPT_PASS_1_SG. Few or no words have it: changed as OPT_PASS_2_SG is into OPT_PASS_2_DU.
    relation!(OPT_PASS_1_DU, [OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1825],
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
        "" => [5 1744, 4 36, 3 26, 7 19, 6 8, 0 4, 8 4, 2 3, 1 2],
        "ετω" => [5 1127, 7 19, 2 3],
        "υζετω" => [2 2],
        "θετω" => [5 20, 7 9],
        "ῐθετω" => [7 7],
        "ῑετω" => [7 7, 5 6],
        "ιτω" => [5 390],
        "οτω" => [8 4],
        "στω" => [0 4, 1 2, 6 2],
        "υτω" => [5 100],
        "ᾰτω" => [3 26, 6 1],
        "ᾱτω" => [5 117],
        "ῐτω" => [6 4],
        "ῠτω" => [4 36],
    } listed {
        1 => [
            "ἐπεστω",
        ],
        7 => [
            "διατιθετω", "κᾰθῑετω", "προϊετω", "ἀφῑετω", "ἐκτιθετω", "ἐνῑετω", "ἐξῑετω", "ἐπᾰνῐετω",
            "ἐφῑετω", "ἱετω",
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
        "" => [0 1854],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_DU, from PRESENT_IMPERATIVE_ACT_3_SG.
    relation!(PRESENT_IMPERATIVE_ACT_3_DU, [PRESENT_IMPERATIVE_ACT_3_SG], [("~", "~ν")], rules {
        "" => [0 1856],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_PL, from IND_ACT_1_PL.
    relation!(PRESENT_IMPERATIVE_ACT_3_PL, [IND_ACT_1_PL], [("~μεν", "~ντον"), ("~μεν", "~ντων"), ("~μεν", "~οντων"), ("~μεν", "~των"), ("~μερ", "~ντων"), ("~μες", "~ντω")], rules {
        "" => [1 1834, 3 7, 2 6, 0 2, 4 2, 5 1],
        "ομεν" => [1 1150, 0 2],
        "σμεν" => [3 7],
        "υμεν" => [1 476],
        "ῐμεν" => [2 5],
        "ρ" => [4 2],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_MID_2_SG, from OPT_MID_2_SG.
    relation!(PRESENT_IMPERATIVE_MID_2_SG, [OPT_MID_2_SG], [("~αιο", "~ᾰσο"), ("~οιο", "~εισο"), ("~οιο", "~εο"), ("~οιο", "~σο"), ("~οις", "~θῐ"), ("~ιο", "~σο"), ("~ιο", "~υ"), ("~ῳο", "~ω")], rules {
        "" => [6 1653, 7 127, 3 40, 0 34, 5 23, 2 19, 1 4, 4 2],
        "ιο" => [6 1653, 3 40, 0 34, 5 23, 2 19, 1 4],
        "αιο" => [0 34],
        "ειο" => [5 19],
        "οιο" => [6 1653, 3 40, 2 19, 1 4, 5 4],
        "δοιο" => [6 35, 5 4, 2 3],
        "ζοιο" => [6 298],
        "κοιο" => [6 77, 1 4, 2 1],
        "τοιο" => [6 109, 2 4],
        "ῠοιο" => [3 40, 6 23],
        "νῠοιο" => [3 38, 6 7],
        "ῳο" => [7 127],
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
    // PRESENT_IMPERATIVE_MID_3_SG, from PRESENT_IMPERATIVE_ACT_3_SG.
    relation!(PRESENT_IMPERATIVE_MID_3_SG, [PRESENT_IMPERATIVE_ACT_3_SG], [("~τω", "~σθω")], rules {
        "" => [0 1684],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_MID_3_DU, from PRESENT_IMPERATIVE_MID_3_SG.
    relation!(PRESENT_IMPERATIVE_MID_3_DU, [PRESENT_IMPERATIVE_MID_3_SG], [("~", "~ν")], rules {
        "" => [0 1905],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_MID_3_PL, from PRESENT_IMPERATIVE_MID_3_DU.
    relation!(
        PRESENT_IMPERATIVE_MID_3_PL,
        [PRESENT_IMPERATIVE_MID_3_DU],
        [],
        none,
        false,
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
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_1_PL], [("~εμεν", "~ην"), ("~σμεν", "~δη"), ("~ᾰμεν", "~ην"), ("~ῠμεν", "~ῡν"), ("~μεν", "~"), ("~μεν", "~ν"), ("~μεν", "~υν"), ("~μεν", "~ᾰ"), ("~μες", "~ν")], rules {
        "" => [5 1511, 3 35, 2 26, 0 16, 7 6, 4 5, 6 3, 1 2, 8 1],
        "εμεν" => [0 16],
        "ημεν" => [4 5],
        "ομεν" => [5 987, 6 3],
        "δομεν" => [5 13, 6 3],
        "σμεν" => [1 2],
        "υμεν" => [5 413],
        "ωμεν" => [5 111],
        "ᾰμεν" => [2 26],
        "ῃμεν" => [7 6],
        "ῠμεν" => [3 35],
    } listed {
        6 => [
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
        "" => [0 1455],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_DU], [("~στον", "~δησθᾰ"), ("~ᾰτον", "~ης"), ("~ῠτον", "~ῡς"), ("~τον", "~εισθᾰ"), ("~τον", "~θα"), ("~τον", "~θᾰ"), ("~τον", "~ις"), ("~τον", "~ς"), ("~τον", "~υς")], rules {
        "" => [7 1512, 2 35, 1 26, 6 16, 3 6, 4 3, 8 3, 0 2, 5 2],
        "ετον" => [7 976, 6 16],
        "θετον" => [7 14, 6 6],
        "ῑετον" => [6 8, 7 6],
        "ιτον" => [7 340],
        "οτον" => [8 3],
        "στον" => [4 3, 0 2, 5 2],
        "υτον" => [7 85],
        "ᾰτον" => [1 26],
        "ᾱτον" => [7 104],
        "ῃτον" => [3 6],
        "ῠτον" => [2 35],
    } listed {
        5 => [
            "ἐνηστον",
        ],
        6 => [
            "διετιθετον", "κατετῐθετον", "προϊετον", "ἀφῑετον", "ἐξετιθετον", "ἱετον",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_ACT_2_PL], [("~τε", "~στον"), ("~ε", "~ον")], rules {
        "" => [1 1599, 0 6],
        "ετε" => [1 992],
        "ητε" => [1 7, 0 5],
    } listed {
        0 => [
            "ἐνητε", "ἠτε",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_3_PL], [("~ιτε", "~ετε"), ("~ουν", "~ειτε"), ("~σαν", "~τε"), ("~σᾰν", "~τε"), ("~ον", "~ετε"), ("~ον", "~ιτε"), ("~ων", "~ητε"), ("~ων", "~ᾱτε"), ("~ᾰν", "~τε"), ("~ν", "~τε")], rules {
        "" => [4 976, 1 329, 7 104, 3 89, 9 85, 5 10, 6 7, 2 3, 8 2, 0 1],
        "αν" => [2 3],
        "ον" => [4 976, 5 10],
        "εον" => [4 12, 5 10],
        "ζον" => [4 258],
        "υν" => [1 329, 9 85],
        "γουν" => [1 37, 9 1],
        "ιουν" => [9 11, 1 4],
        "ῐουν" => [9 5],
        "ων" => [7 104, 6 7],
        "ζων" => [6 3, 7 1],
        "ᾰν" => [3 89, 8 2],
    } listed {
        6 => [
            "ἀπεζων",
        ],
        9 => [
            "ἀπελῠτρουν", "ἠρουν",
        ],
    }, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~ησθᾰ", "~ει"), ("~σθα", "~ν"), ("~σθᾰ", "~ν"), ("~ς", "~"), ("~σ", "~ν")], rules {
        "" => [3 1592, 2 8, 1 3, 0 2, 4 1],
        "α" => [1 3],
        "ς" => [3 1592],
        "ᾰ" => [2 8, 0 2],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1605],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_SG.
    relation!(IMPERFECT_ACT_3_PL, [IMPERFECT_ACT_1_SG], [("~δη", "~σᾰν"), ("~ην", "~εσᾰν"), ("~ην", "~ᾰσᾰν"), ("~υν", "~σᾰν"), ("~ῡν", "~ῠσᾰν"), ("~ᾰ", "~σᾰν"), ("~", "~"), ("~", "~σαν"), ("~", "~σᾰν")], rules {
        "" => [6 1510, 4 35, 2 26, 1 16, 5 6, 3 3, 7 3, 0 2, 8 2],
        "η" => [7 3, 0 2, 8 2],
        "ν" => [6 1510, 4 35, 2 26, 1 16, 3 3],
        "ην" => [2 26, 1 16],
        "θην" => [1 6],
        "την" => [2 21],
        "ῑην" => [1 8],
        "ον" => [6 986],
        "υν" => [6 413, 3 3],
        "δουν" => [6 10, 3 3],
        "ων" => [6 111],
        "ῡν" => [4 35],
        "ᾰ" => [5 6],
    } listed {
        1 => [
            "ἱην",
        ],
        3 => [
            "προυδῐδουν", "ἀντᾰπεδῐδουν", "ἐδῐδουν",
        ],
    }, true, None),
    // IMPERFECT_MID_1_SG, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_MID_1_SG, [IMPERFECT_MID_1_PL], [("~εθα", "~ην"), ("~εθᾰ", "~ην"), ("~μεν", "~ᾰ")], rules {
        "" => [1 1631, 0 6, 2 2],
        "α" => [0 6],
        "ν" => [2 2],
        "ᾰ" => [1 1631],
    } listed {}, true, None),
    // IMPERFECT_MID_1_DU, from IMPERFECT_MID_1_PL. Few or no words have it: changed as IMPERFECT_MID_2_PL is into IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_1_DU, [IMPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1640],
    } listed {}, true, Some((IMPERFECT_MID_2_PL, IMPERFECT_MID_2_DU))),
    // IMPERFECT_MID_1_PL, from IND_MID_1_PL.
    relation!(IMPERFECT_MID_1_PL, [IND_MID_1_PL], [("~γκινδῡνευομεθᾰ", "~νεκινδῡνευομεθᾰ"), ("~ᾰλαμβᾰνομεθᾰ", "~ελαμβᾰνομεθᾰ"), ("~ᾰλᾰμβᾰνομεθᾰ", "~ελᾰμβᾰνομεθᾰ"), ("~ᾰσκευᾰζομεθᾰ", "~εσκευᾰζομεθᾰ"), ("~ᾰλλᾰσσομεθᾰ", "~ηλλᾰσσομεθᾰ"), ("~ᾰστρεφομεθᾰ", "~εστρεφομεθᾰ"), ("~ᾰβαινομεθᾰ", "~εβαινομεθᾰ"), ("~ᾰκᾰλουμεθᾰ", "~εκᾰλουμεθᾰ"), ("~μφερομεθᾰ", "~νεφερομεθᾰ"), ("~ῐτῐθεμεθᾰ", "~ετῐθεμεθᾰ"), ("~αλῡομεθᾰ", "~ελῡομεθᾰ"), ("~ερχομεθᾰ", "~ηρχομεθᾰ"), ("~ιστᾰμεθᾰ", "~ῑστᾰμεθᾰ"), ("~ομνῠμεθᾰ", "~ωμνῠμεθᾰ"), ("~ᾰλῡομεθᾰ", "~ελῡομεθᾰ"), ("~λκομεθᾰ", "~ιλκομεθᾰ"), ("~ορωμεθᾰ", "~ωρωμεθᾰ"), ("~πομεθᾰ", "~ιπομεθᾰ"), ("~χομεθᾰ", "~ιχομεθᾰ"), ("~ᾰομεθᾰ", "ἐ~ωμεθᾰ"), ("~αι~", "~ῃ~"), ("~οι~", "~εῳ~"), ("~οι~", "~ῳ~"), ("δια~", "διε~"), ("δῐᾰ~", "δῐε~"), ("δῐᾰ~", "δῐη~"), ("ἀνε~", "ἀνη~"), ("ἀνᾰ~", "ἀνε~"), ("ἀνᾰ~", "ἀνη~"), ("ἀπα~", "ἀπη~"), ("ἀπε~", "ἀπη~"), ("ἀπο~", "ἀπε~"), ("ἀπᾰ~", "ἀπη~"), ("ἀφῐ~", "ἀφῑ~"), ("ἐξε~", "ἐξη~"), ("ἐξο~", "ἐξω~"), ("ἐξᾰ~", "ἐξη~"), ("ἐξῐ~", "ἐξῑ~"), ("ἐπε~", "ἐπη~"), ("ἐπι~", "ἐπε~"), ("ἐπο~", "ἐπω~"), ("ἐπᾰ~", "ἐπη~"), ("ἐπῐ~", "ἐπε~"), ("ἐφο~", "ἐφω~"), ("ἑπῐ~", "ἑπε~"), ("ὑπο~", "ὑπε~"), ("ὑπᾰ~", "ὑπη~"), ("~α~", "~η~"), ("~γ~", "~νε~"), ("~κ~", "~εκ~"), ("~κ~", "~ξε~"), ("~λ~", "~ελ~"), ("~ρ~", "~ιρ~"), ("~τ~", "~ετ~"), ("~φ~", "~εφ~"), ("~ᾰ~", "~η~"), ("~ᾰ~", "ἐ~α~"), ("~ᾱ~", "ἐ~α~"), ("~ῐ~", "~ῑ~"), ("~ῐ~", "ἐ~ι~"), ("λᾰ~", "ἐλα~"), ("ἐκ~", "ἐκε~"), ("ἐν~", "ἐνε~"), ("ε~", "η~"), ("ἀ~", "ἡ~"), ("ἐ~", "εἰ~"), ("ἐ~", "ἠ~"), ("~", "~"), ("~", "ε~"), ("~", "υ~"), ("~", "ἐ‹~"), ("~", "ἑ~")], rules {
        "" => [70 1050, 67 126, 66 32, 22 21, 20 20, 55 16, 24 14, 58 9, 18 8, 31 8, 36 8, 39 7, 68 7, 11 6, 32 6, 45 6, 29 5, 34 5, 41 5, 42 5, 48 5, 52 5, 23 4, 25 4, 28 4, 30 4, 47 4, 54 4, 2 3, 6 3, 15 3, 17 3, 19 3, 27 3, 35 3, 38 3, 40 3, 43 3, 46 3, 49 3, 50 3, 56 3, 59 3, 62 3, 71 3, 0 2, 1 2, 3 2, 4 2, 5 2, 7 2, 8 2, 9 2, 10 2, 12 2, 13 2, 14 2, 16 2, 21 2, 26 2, 33 2, 37 2, 44 2, 51 2, 53 2, 57 2, 60 2, 61 2, 63 2, 64 2, 65 2, 69 2],
        "α" => [48 2, 24 1, 49 1, 70 1],
        "εμεθᾰ" => [67 9, 9 2, 23 1, 42 1, 50 1, 70 1],
        "ᾰγομεθᾰ" => [55 6, 28 1, 32 1, 36 1, 41 1],
        "ᾰζομεθᾰ" => [70 66, 52 3, 67 3, 3 2, 23 1, 25 1, 34 1, 40 1, 66 1],
        "κῐζομεθᾰ" => [70 7, 22 5, 20 1, 35 1, 36 1],
        "ηκομεθᾰ" => [67 5, 70 1],
        "λκομεθᾰ" => [15 3, 70 1],
        "ινομεθᾰ" => [70 30, 67 6, 68 4, 6 3, 24 1, 66 1],
        "ᾰνομεθᾰ" => [70 11, 2 3, 1 2, 51 2, 24 1, 30 1, 31 1, 42 1, 45 1, 53 1, 58 1, 62 1, 64 1],
        "πομεθᾰ" => [70 13, 67 5, 17 3, 24 1, 50 1, 66 1],
        "ρομεθᾰ" => [70 23, 20 5, 54 3, 8 2, 52 2, 67 2, 24 1, 26 1, 28 1, 39 1, 45 1, 65 1, 66 1],
        "σομεθᾰ" => [70 41, 4 2, 59 2, 32 1, 46 1, 71 1],
        "νευομεθᾰ" => [70 9, 0 2],
        "φομεθᾰ" => [70 11, 5 2, 66 1],
        "χομεθᾰ" => [70 17, 18 8, 11 6, 67 4, 38 2, 22 1, 26 1, 27 1, 29 1, 30 1, 34 1, 36 1, 41 1, 46 1, 47 1, 66 1],
        "εχομεθᾰ" => [18 8, 70 3, 67 1],
        "ᾰομεθᾰ" => [19 3, 70 3, 67 1],
        "ῡομεθᾰ" => [70 14, 67 3, 10 2, 14 2, 31 2, 24 1, 36 1, 44 1],
        "κουμεθᾰ" => [70 14, 22 7, 55 2, 67 2, 25 1, 56 1],
        "ικουμεθᾰ" => [22 7],
        "μουμεθᾰ" => [70 25, 22 6, 66 2, 67 2, 38 1, 43 1],
        "ιρουμεθᾰ" => [20 8, 70 2, 39 1],
        "τουμεθᾰ" => [70 30, 67 5, 20 3],
        "ορωμεθᾰ" => [16 2, 43 1, 67 1],
        "ᾰμεθᾰ" => [70 9, 58 8, 67 4, 12 2, 33 1, 37 1, 66 1],
        "μνῠμεθᾰ" => [13 2, 70 1],
    } listed {
        16 => [
            "κᾰθορωμεθᾰ",
        ],
        70 => [
            "λᾰνθᾰνομεθᾰ",
        ],
    }, false, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_ACT_3_PL], [("~ιτε", "~ου"), ("~ᾰν", "~ο"), ("~ν", "~"), ("~ν", "~υ")], rules {
        "" => [3 904, 2 472, 1 79, 0 1],
        "ον" => [3 904],
        "υν" => [2 377],
        "ων" => [2 95],
        "ᾰν" => [1 79],
    } listed {}, true, None),
    // IMPERFECT_MID_2_DU, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_MID_2_DU, [IMPERFECT_ACT_2_PL], [("~τε", "~σθον")], rules {
        "" => [0 1456],
    } listed {}, true, None),
    // IMPERFECT_MID_2_PL, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_2_PL, [IMPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1640],
    } listed {}, true, None),
    // IMPERFECT_MID_3_SG, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_SG, [IMPERFECT_MID_2_DU], [("~σθον", "~το"), ("~τον", "~ει")], rules {
        "" => [0 1638, 1 2],
        "τον" => [1 2],
    } listed {}, true, None),
    // IMPERFECT_MID_3_DU, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_DU, [IMPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1639],
    } listed {}, true, None),
    // IMPERFECT_MID_3_PL, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_MID_3_PL, [IMPERFECT_MID_1_PL], [("~μεθα", "~ντο"), ("~μεθᾰ", "~ντο"), ("~μεν", "~σᾰν")], rules {
        "" => [1 1632, 0 5, 2 2],
        "α" => [0 5],
        "ν" => [2 2],
        "ᾰ" => [1 1632],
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
        "" => [0 1573],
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
    // FUTURE_IND_ACT_1_SG, from FUTURE_IND_ACT_2_SG.
    relation!(FUTURE_IND_ACT_1_SG, [FUTURE_IND_ACT_2_SG], [("~εις", "~ω"), ("~ις", "~ω"), ("~ᾳς", "~ω")], rules {
        "" => [0 1364, 1 4, 2 2],
        "ᾱσεις" => [0 9, 1 4],
        "ᾳς" => [2 2],
    } listed {
        1 => [
            "κᾰτᾰστᾱσεις", "ἐκστᾱσεις", "ἐνστᾱσεις", "ἐπῐστᾱσεις",
        ],
    }, true, None),
    // FUTURE_IND_ACT_1_DU, from FUTURE_IND_ACT_1_PL. Few or no words have it: changed as FUTURE_IND_ACT_2_PL is into FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_1_DU, [FUTURE_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1370],
    } listed {}, true, Some((FUTURE_IND_ACT_2_PL, FUTURE_IND_ACT_2_DU))),
    // FUTURE_IND_ACT_1_PL, from FUTURE_OPT_ACT_3_SG.
    relation!(FUTURE_IND_ACT_1_PL, [FUTURE_OPT_ACT_3_SG], [("~ιη", "~υμεν"), ("~ῳη", "~ωμεν"), ("~ι", "~μεν"), ("~ι", "~μες")], rules {
        "" => [2 1107, 0 256, 3 4, 1 2],
        "η" => [0 256, 1 2],
        "ιη" => [0 256],
        "ῳη" => [1 2],
        "ι" => [2 1107, 3 4],
        "εοι" => [2 5, 3 4],
        "σοι" => [2 848],
    } listed {
        3 => [
            "κᾰτᾰστᾱσεοι", "ἐκστᾱσεοι", "ἐνστᾱσεοι", "ἐπῐστᾱσεοι",
        ],
    }, true, None),
    // FUTURE_IND_ACT_2_SG, from FUTURE_IND_ACT_3_SG.
    relation!(FUTURE_IND_ACT_2_SG, [FUTURE_IND_ACT_3_SG], [("~", "~ς")], rules {
        "" => [0 1369],
    } listed {}, true, None),
    // FUTURE_IND_ACT_2_DU, from FUTURE_OPT_ACT_3_SG.
    relation!(FUTURE_IND_ACT_2_DU, [FUTURE_OPT_ACT_3_SG], [("~οιη", "~ειτον"), ("~οι", "~ετον"), ("~οι", "~ιτον"), ("~ῳη", "~ᾱτον")], rules {
        "" => [1 1107, 0 256, 2 4, 3 2],
        "η" => [0 256, 3 2],
        "ιη" => [0 256],
        "ῳη" => [3 2],
        "ι" => [1 1107, 2 4],
        "εοι" => [1 5, 2 4],
        "σοι" => [1 848],
    } listed {}, true, None),
    // FUTURE_IND_ACT_2_PL, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_2_PL, [FUTURE_IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1370],
    } listed {}, true, None),
    // FUTURE_IND_ACT_3_SG, from AORIST_SUBJ_ACT_3_SG.
    relation!(FUTURE_IND_ACT_3_SG, [AORIST_SUBJ_ACT_3_SG], [("~ενεγκῃ", "~οισει"), ("~τᾰσχῃ", "~θεξει"), ("~ῐκησῃ", "~ιῐησει"), ("~γᾰγῃ", "~ξει"), ("~κυσῃ", "~ξει"), ("~αρῃ", "~ᾰρει"), ("~ελῃ", "~αιρησει"), ("~εσῃ", "~ησει"), ("~η~ῃ", "~ᾰ~ει"), ("~ησῃ", "~ᾱσει"), ("~ιλῃ", "~λει"), ("~ινῃ", "~νει"), ("~ιπῃ", "~ρει"), ("~ιρῃ", "~ρει"), ("~οσῃ", "~ει"), ("~σχῃ", "~εξει"), ("~ᾰ~ῃ", "~α~ει"), ("~ᾰσῃ", "~ει"), ("~ᾱνῃ", "~ανει"), ("~ᾱνῃ", "~ᾰνει"), ("~ῐπῃ", "~ειψει"), ("~ῐσῃ", "~ιει"), ("~ῑνῃ", "~ῐνει"), ("~ῠ~ῃ", "~υ~ει"), ("~ῡ~ῃ", "~ῠ~ει"), ("~θῃ", "~σει"), ("~κῃ", "~σει"), ("~σῃ", "~ει"), ("~σῃ", "~θησει"), ("~σῃ", "~ι"), ("ἐ~ῃ", "~ει"), ("~ῃ", "~ει"), ("~ῃ", "~ησει"), ("~ῃ", "~σει"), ("~ῳ", "~ωσει")], rules {
        "" => [31 957, 27 119, 32 23, 24 20, 8 11, 0 10, 3 8, 13 8, 19 8, 29 8, 10 7, 12 6, 34 6, 6 5, 17 5, 18 5, 26 5, 9 4, 11 4, 7 3, 16 3, 20 3, 28 3, 30 3, 1 2, 2 2, 4 2, 5 2, 14 2, 15 2, 21 2, 22 2, 23 2, 25 2, 33 2],
        "γῃ" => [3 8],
        "θῃ" => [32 4, 25 2],
        "κῃ" => [0 10, 26 5],
        "γκῃ" => [0 10],
        "ηκῃ" => [26 5],
        "λῃ" => [31 8, 10 7, 6 5, 8 3],
        "ελῃ" => [6 5, 31 3],
        "ηλῃ" => [8 3],
        "ιλῃ" => [10 7],
        "νῃ" => [24 18, 31 14, 19 8, 8 7, 18 5, 11 4, 32 3, 22 2],
        "ανῃ" => [31 4],
        "ηνῃ" => [8 7],
        "ινῃ" => [11 4],
        "ᾱνῃ" => [19 8, 18 5],
        "ῑνῃ" => [22 2],
        "ῡνῃ" => [24 18, 31 4],
        "ξῃ" => [31 124, 16 2, 23 1, 30 1, 32 1],
        "πῃ" => [12 6, 20 3, 32 1],
        "ιπῃ" => [12 6],
        "ρῃ" => [13 8, 31 5, 32 4, 5 2, 24 1],
        "ιρῃ" => [13 8],
        "υρῃ" => [32 3],
        "σῃ" => [31 729, 27 119, 29 8, 17 5, 9 4, 7 3, 28 3, 2 2, 4 2, 14 2, 21 2, 30 2, 16 1, 23 1, 24 1, 33 1],
        "εσῃ" => [31 19, 29 8, 7 3, 27 1],
        "ησῃ" => [31 366, 9 4, 2 2, 27 1, 30 1],
        "ῐκησῃ" => [2 2, 31 2],
        "τησῃ" => [31 53, 9 4],
        "λισῃ" => [27 3],
        "οσῃ" => [14 2, 31 2, 23 1],
        "υσῃ" => [31 91, 4 2, 30 1],
        "κυσῃ" => [4 2],
        "ωσῃ" => [31 83, 28 2, 27 1],
        "ϊσῃ" => [27 3],
        "ᾰσῃ" => [31 76, 17 5, 16 1, 27 1, 33 1],
        "ῐσῃ" => [27 105, 31 10, 21 2],
        "τῃ" => [32 6],
        "χῃ" => [1 2, 15 2],
        "ψῃ" => [31 72],
        "ῳ" => [34 6],
    } listed {
        0 => [
            "ἐξενεγκῃ",
        ],
        29 => [
            "λεσῃ", "ὀλεσῃ",
        ],
        31 => [
            "ἐκχεῃ",
        ],
        32 => [
            "ἐκθῃ",
        ],
    }, false, None),
    // FUTURE_IND_ACT_3_DU, from FUTURE_IND_ACT_2_DU.
    relation!(
        FUTURE_IND_ACT_3_DU,
        [FUTURE_IND_ACT_2_DU],
        [],
        none,
        true,
        None
    ),
    // FUTURE_IND_ACT_3_PL, from FUTURE_IND_ACT_2_SG.
    relation!(FUTURE_IND_ACT_3_PL, [FUTURE_IND_ACT_2_SG], [("~εις", "~ουσῐ"), ("~ις", "~οντῐ"), ("~ᾳς", "~ωσῐ")], rules {
        "" => [0 1363, 1 4, 2 2],
        "ᾱσεις" => [0 9, 1 4],
        "ᾳς" => [2 2],
    } listed {
        1 => [
            "κᾰτᾰστᾱσεις", "ἐκστᾱσεις", "ἐνστᾱσεις", "ἐπῐστᾱσεις",
        ],
    }, true, None),
    // FUTURE_IND_MID_1_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_MID_1_SG, [FUTURE_OPT_ACT_1_SG], [("~ῑψοιμῐ", "~ῐφησομαι"), ("~ιην", "~υμαι"), ("~ιμῐ", "~μαι"), ("~ιμῐ", "~υμαι"), ("~ῳην", "~ωμαι")], rules {
        "" => [2 1019, 1 247, 0 2, 3 2, 4 1],
        "ν" => [1 247, 4 1],
        "ιην" => [1 247],
        "ῐ" => [2 1019, 0 2, 3 2],
        "ῑψοιμῐ" => [2 3, 0 2],
    } listed {}, true, None),
    // FUTURE_IND_MID_1_DU, from FUTURE_IND_MID_1_PL. Few or no words have it: changed as FUTURE_IND_MID_2_PL is into FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_1_DU, [FUTURE_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1524],
    } listed {}, true, Some((FUTURE_IND_MID_2_PL, FUTURE_IND_MID_2_DU))),
    // FUTURE_IND_MID_1_PL, from FUTURE_IND_MID_1_SG.
    relation!(FUTURE_IND_MID_1_PL, [FUTURE_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_MID_2_SG, [FUTURE_OPT_ACT_1_SG], [("~ῑψοιμῐ", "~ῐφησῃ"), ("~εοιμῐ", "~ῃ"), ("~οιην", "~ει"), ("~οιμῐ", "~ει"), ("~οιμῐ", "~ῃ"), ("~ῳην", "~ᾳ")], rules {
        "" => [4 1014, 2 247, 1 4, 0 2, 3 2, 5 1],
        "ν" => [2 247, 5 1],
        "ιην" => [2 247],
        "ῐ" => [4 1014, 1 4, 0 2, 3 2],
        "εοιμῐ" => [1 4, 4 4],
        "ῑψοιμῐ" => [4 3, 0 2],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_DU, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_MID_2_DU, [FUTURE_IND_ACT_2_DU], [("~ῑψετον", "~ῐφησεσθον"), ("~τον", "~ισθον"), ("~τον", "~σθον")], rules {
        "" => [2 1267, 0 2, 1 2],
        "ῑψετον" => [2 3, 0 2],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_PL, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_2_PL, [FUTURE_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // FUTURE_IND_MID_3_SG, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_3_SG, [FUTURE_IND_MID_2_DU], [("~εσθον", "~ται"), ("~σθον", "~ται")], rules {
        "" => [1 1521, 0 3],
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
        "" => [0 1524],
    } listed {}, true, None),
    // FUTURE_IND_PASS_1_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(FUTURE_IND_PASS_1_SG, [AORIST_SUBJ_PASS_1_SG], [("~ενεχθω", "~οισθησομαι"), ("~εφθω", "~απησομαι"), ("~ληθω", "~εκλησομαι"), ("~ῡνθω", "~ῠνθησομαι"), ("~α~ω", "~ᾰ~ησομαι"), ("~ι~ω", "~ῐ~ησομαι"), ("~σθω", "~θησομαι"), ("~φθω", "~πησομαι"), ("~ᾰθω", "~ησομαι"), ("~θω", "~ησομαι"), ("~θω", "~σθησομαι"), ("~θω", "~σομαι"), ("ἐ~ω", "~ησομαι"), ("~ω", "~ησησομαι"), ("~ω", "~ησομαι")], rules {
        "" => [14 907, 9 8, 12 7, 8 6, 3 5, 6 5, 13 5, 0 3, 2 3, 1 2, 4 2, 5 2, 7 2, 10 2, 11 2],
        "ηθω" => [14 280, 12 6, 2 3, 11 2, 10 1],
        "κληθω" => [14 5, 2 3],
        "νθω" => [14 16, 3 5, 9 1],
        "ῡνθω" => [3 5, 14 1],
        "σθω" => [14 261, 6 5, 4 2, 13 1],
        "ησθω" => [14 9, 6 4],
        "φθω" => [14 49, 9 6, 1 2, 7 2],
        "εχθω" => [14 5, 0 3],
        "ᾰθω" => [14 8, 8 6],
        "λω" => [13 2, 14 2],
    } listed {
        0 => [
            "ἐξενεχθω",
        ],
        14 => [
            "ἐκτεθω", "ἐκχυθω", "ἐξεργᾰσθω", "ἐρᾰσθω",
        ],
    }, false, None),
    // FUTURE_IND_PASS_1_DU, from FUTURE_IND_PASS_1_SG. Few or no words have it: changed as FUTURE_IND_PASS_2_SG is into FUTURE_IND_PASS_2_DU.
    relation!(FUTURE_IND_PASS_1_DU, [FUTURE_IND_PASS_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 1058],
    } listed {}, true, Some((FUTURE_IND_PASS_2_SG, FUTURE_IND_PASS_2_DU))),
    // FUTURE_IND_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~ῃ")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθον")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθε")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_IND_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εται")], rules {
        "" => [0 1058],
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
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_1_SG, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_1_SG, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιην"), ("~ω", "~οιμῐ"), ("~ω", "~ῳην")], rules {
        "" => [1 1111, 0 256, 2 2],
        "ιω" => [0 9],
        "λω" => [0 28],
        "μω" => [0 9],
        "νω" => [0 65],
        "ξω" => [1 168],
        "ρω" => [0 27],
        "σω" => [1 848, 0 3],
        "ψω" => [1 84, 0 1],
        "ϊω" => [0 3],
        "ῐω" => [0 108, 2 1],
    } listed {
        0 => [
            "δῐᾰχεω",
        ],
        2 => [
            "σκεδω", "σκῐω",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_1_DU, from FUTURE_OPT_ACT_1_PL. Few or no words have it: changed as FUTURE_OPT_ACT_2_PL is into FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_1_DU, [FUTURE_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1369],
    } listed {}, true, Some((FUTURE_OPT_ACT_2_PL, FUTURE_OPT_ACT_2_DU))),
    // FUTURE_OPT_ACT_1_PL, from FUTURE_IND_ACT_2_SG.
    relation!(FUTURE_OPT_ACT_1_PL, [FUTURE_IND_ACT_2_SG], [("~εις", "~οιμεν"), ("~ις", "~οιμες"), ("~ᾳς", "~ῳμεν")], rules {
        "" => [0 1363, 1 4, 2 2],
        "ᾱσεις" => [0 9, 1 4],
        "ᾳς" => [2 2],
    } listed {
        1 => [
            "κᾰτᾰστᾱσεις", "ἐκστᾱσεις", "ἐνστᾱσεις", "ἐπῐστᾱσεις",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_2_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [0 1111, 1 258],
        "ν" => [1 258],
        "ῐ" => [0 1111],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_2_DU, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_DU, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιτον"), ("~ω", "~ῳτον")], rules {
        "" => [0 1367, 1 2],
    } listed {
        1 => [
            "σκεδω", "σκῐω",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_2_PL, from FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_2_PL, [FUTURE_OPT_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1369],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_3_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 1111, 1 258],
        "ν" => [1 258],
        "ῐ" => [0 1111],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_DU, from FUTURE_IND_ACT_2_SG.
    relation!(FUTURE_OPT_ACT_3_DU, [FUTURE_IND_ACT_2_SG], [("~εις", "~οιτην"), ("~ις", "~οιτᾱν"), ("~ᾳς", "~ῳτην")], rules {
        "" => [0 1363, 1 4, 2 2],
        "ᾱσεις" => [0 9, 1 4],
        "ᾳς" => [2 2],
    } listed {
        1 => [
            "κᾰτᾰστᾱσεις", "ἐκστᾱσεις", "ἐνστᾱσεις", "ἐπῐστᾱσεις",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_3_PL, from FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_3_PL, [FUTURE_OPT_ACT_2_DU], [("~τον", "~εν")], rules {
        "" => [0 1369],
    } listed {}, true, None),
    // FUTURE_OPT_MID_1_SG, from FUTURE_OPT_MID_3_SG.
    relation!(FUTURE_OPT_MID_1_SG, [FUTURE_OPT_MID_3_SG], [("~το", "~μην"), ("~το", "~μᾱν")], rules {
        "" => [0 1520, 1 4],
        "εοιτο" => [0 6, 1 4],
    } listed {
        1 => [
            "κᾰτᾰστᾱσεοιτο", "ἐκστᾱσεοιτο", "ἐνστᾱσεοιτο", "ἐπῐστᾱσεοιτο",
        ],
    }, true, None),
    // FUTURE_OPT_MID_1_DU, from FUTURE_OPT_MID_1_SG. Few or no words have it: changed as FUTURE_OPT_MID_2_SG is into FUTURE_OPT_MID_2_DU.
    relation!(FUTURE_OPT_MID_1_DU, [FUTURE_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1524],
    } listed {}, true, Some((FUTURE_OPT_MID_2_SG, FUTURE_OPT_MID_2_DU))),
    // FUTURE_OPT_MID_1_PL, from FUTURE_OPT_MID_3_SG.
    relation!(FUTURE_OPT_MID_1_PL, [FUTURE_OPT_MID_3_SG], [("~το", "~μεθᾰ")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_SG, from FUTURE_OPT_MID_3_SG.
    relation!(FUTURE_OPT_MID_2_SG, [FUTURE_OPT_MID_3_SG], [("~το", "~ο")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_DU, from FUTURE_OPT_MID_3_SG.
    relation!(FUTURE_OPT_MID_2_DU, [FUTURE_OPT_MID_3_SG], [("~το", "~σθον")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_PL, from FUTURE_OPT_MID_3_SG.
    relation!(FUTURE_OPT_MID_2_PL, [FUTURE_OPT_MID_3_SG], [("~το", "~σθε")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_SG, from FUTURE_OPT_ACT_3_SG.
    relation!(FUTURE_OPT_MID_3_SG, [FUTURE_OPT_ACT_3_SG], [("~ῑψοι", "~ῐφησοιτο"), ("~η", "~το"), ("~", "~το")], rules {
        "" => [2 1022, 1 248, 0 2],
        "η" => [1 248],
        "ι" => [2 1022, 0 2],
        "ῑψοι" => [2 3, 0 2],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_DU, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_3_DU, [FUTURE_OPT_MID_1_SG], [("~μ~", "~σθ~")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_PL, from FUTURE_OPT_MID_3_SG.
    relation!(FUTURE_OPT_MID_3_PL, [FUTURE_OPT_MID_3_SG], [("~το", "~ντο")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμην")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_DU, from FUTURE_OPT_PASS_1_SG. Few or no words have it: changed as FUTURE_OPT_PASS_2_SG is into FUTURE_OPT_PASS_2_DU.
    relation!(FUTURE_OPT_PASS_1_DU, [FUTURE_OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1058],
    } listed {}, true, Some((FUTURE_OPT_PASS_2_SG, FUTURE_OPT_PASS_2_DU))),
    // FUTURE_OPT_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμεθᾰ")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιο")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθον")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθε")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιτο")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθην")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιντο")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // AORIST_IND_ACT_1_SG, from AORIST_IND_ACT_3_PL.
    relation!(AORIST_IND_ACT_1_SG, [AORIST_IND_ACT_3_PL], [("~εσᾰν", "~ηκᾰ"), ("~οσᾰν", "~ωκᾰ"), ("~σᾰν", "~ν"), ("~ν", "~"), ("~", "~")], rules {
        "" => [3 1390, 4 143, 2 17, 0 2, 1 2],
        "ον" => [4 143],
        "ᾰν" => [3 1390, 2 17, 0 2, 1 2],
        "εσᾰν" => [3 34, 0 2],
        "βησᾰν" => [2 5, 3 4],
        "οσᾰν" => [3 5, 1 2],
        "ωσᾰν" => [3 100, 2 6],
        "γνωσᾰν" => [2 4],
    } listed {
        0 => [
            "ἐθεσᾰν", "ἐπενεθεσᾰν",
        ],
        1 => [
            "ἀντᾰπεδοσᾰν", "ἐδοσᾰν",
        ],
        2 => [
            "εἰσᾰνεβησᾰν", "κᾰτεβησᾰν", "πᾰρεβησᾰν", "ἀμφεστησᾰν", "ἀπᾰνεστησᾰν", "ἐβῐωσᾰν",
            "ἐπεξεβησᾰν", "ἐτλησᾰν", "ἐφῡσᾰν", "ἑᾱλωσᾰν",
        ],
    }, true, None),
    // AORIST_IND_ACT_1_DU, from AORIST_IND_ACT_1_PL. Few or no words have it: changed as AORIST_IND_ACT_2_PL is into AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_1_DU, [AORIST_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1558],
    } listed {}, true, Some((AORIST_IND_ACT_2_PL, AORIST_IND_ACT_2_DU))),
    // AORIST_IND_ACT_1_PL, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IND_ACT_1_PL, [AORIST_IMPERATIVE_ACT_2_SG], [("~γκινδῡνευσον", "~νεκινδῡνευσᾰμεν"), ("~μπολεμησον", "~νεπολεμησᾰμεν"), ("~ναυμᾰχησον", "~εναυμᾰχησᾰμεν"), ("~ᾰσκευᾰσον", "~εσκευᾰσᾰμεν"), ("~ᾰδῐκησον", "~ηδῐκησᾰμεν"), ("~ᾰκᾰλεσον", "~εκᾰλεσᾰμεν"), ("~ᾰστρεψον", "~εστρεψᾰμεν"), ("~ενεγκον", "~ηνεγκᾰμεν"), ("~ᾰλλᾰξον", "~ηλλᾰξᾰμεν"), ("~ομοσον", "~ωμοσᾰμεν"), ("~αι~ον", "~ῃ~ᾰμεν"), ("~οι~ον", "~ῳ~ᾰμεν"), ("~ᾰγᾰγε", "~ηγαγομεν"), ("~ᾰγᾰγε", "~ηγᾰγομεν"), ("~ᾰλᾰβε", "~ελᾰβομεν"), ("δῐε~ον", "δῐη~ᾰμεν"), ("δῐᾰ~ον", "δῐε~ᾰμεν"), ("δῐᾰ~ον", "δῐη~ᾰμεν"), ("ἀνᾰ~ον", "ἀνε~ᾰμεν"), ("ἀπα~ον", "ἀπη~ᾰμεν"), ("ἀπο~ον", "ἀπε~ᾰμεν"), ("ἀπᾰ~ον", "ἀπη~ᾰμεν"), ("ἐξε~ον", "ἐξη~ᾰμεν"), ("ἐξο~ον", "ἐξω~ᾰμεν"), ("ἐξᾰ~ον", "ἐξη~ᾰμεν"), ("ἐπε~ον", "ἐπη~ᾰμεν"), ("ἐπι~ον", "ἐπε~ᾰμεν"), ("ἐπᾰ~ον", "ἐπη~ᾰμεν"), ("ἐπῐ~ον", "ἐπε~ᾰμεν"), ("ἐφο~ον", "ἐφω~ᾰμεν"), ("ἑπῐ~ον", "ἑπε~ᾰμεν"), ("ὑπο~ον", "ὑπε~ᾰμεν"), ("ὑπᾰ~ον", "ὑπη~ᾰμεν"), ("~α~ον", "~ε~ᾰμεν"), ("~α~ον", "~η~ᾰμεν"), ("~γ~ον", "~νε~ᾰμεν"), ("~ε~ον", "~η~ᾰμεν"), ("~θ~ον", "~εθ~ᾰμεν"), ("~κ~ον", "~εκ~ᾰμεν"), ("~λ~ον", "~ιλ~ᾰμεν"), ("~λᾰβε", "~ελᾰβομεν"), ("~ο~ον", "~ω~ᾰμεν"), ("~ρ~ον", "~ιρ~ᾰμεν"), ("~ωσον", "~εωσᾰμεν"), ("~ᾰ~θῐ", "~ε~μεν"), ("~ᾰ~ον", "~ε~ᾰμεν"), ("~ᾰ~ον", "~η~ᾰμεν"), ("~ᾰ~ον", "ἐ~α~ᾰμεν"), ("~ᾱ~ον", "~η~ᾰμεν"), ("~ᾱ~ον", "ἐ~α~ᾰμεν"), ("~ῐ~ον", "~ε~ᾰμεν"), ("~ῑ~ον", "ἐ~ι~ᾰμεν"), ("~ῡ~ον", "ἐ~υ~ᾰμεν"), ("λᾰ~ον", "ἐλα~ᾰμεν"), ("ἀνᾰ~ε", "ἀνε~ομεν"), ("ἐκ~ον", "ἐκε~ᾰμεν"), ("ἐν~ον", "ἐνε~ᾰμεν"), ("~ε~ε", "~η~ομεν"), ("~ι~ε", "~ε~ομεν"), ("~ιδε", "~ειδομεν"), ("~ξον", "ἐ~χᾰμεν"), ("~ᾰ~ε", "~ε~ομεν"), ("~ῐδε", "~ειδομεν"), ("ἐ~ον", "εἰ~ᾰμεν"), ("ἐ~ον", "ἠ~ᾰμεν"), ("ἑ~ον", "ἡ~ᾰμεν"), ("ὠ~ον", "ἐω~ᾰμεν"), ("~ες", "~ηκᾰμεν"), ("~θῐ", "ἐ~μεν"), ("~λε", "~ιλομεν"), ("~ον", "~ᾰμεν"), ("~ον", "ε~ᾰμεν"), ("~ον", "ἐ‹~ᾰμεν"), ("~ον", "ἑ~ᾰμεν"), ("~ον", "ἠ~ᾰμεν"), ("ἐ~ε", "ἠ~ομεν"), ("~ε", "~ομεν"), ("~ε", "ε~ομεν"), ("~ε", "ἐ‹~ομεν"), ("~ς", "ἐ‹~μεν")], rules {
        "" => [72 946, 70 96, 78 39, 64 28, 76 19, 11 18, 45 15, 57 15, 46 13, 16 8, 69 8, 20 7, 67 7, 7 6, 10 6, 21 6, 24 6, 33 6, 34 6, 68 6, 14 5, 18 5, 26 5, 44 5, 28 4, 41 4, 48 4, 50 4, 51 4, 13 3, 17 3, 22 3, 23 3, 27 3, 31 3, 35 3, 36 3, 37 3, 39 3, 52 3, 56 3, 61 3, 71 3, 74 3, 75 3, 79 3, 0 2, 1 2, 2 2, 3 2, 4 2, 5 2, 6 2, 8 2, 9 2, 12 2, 15 2, 19 2, 25 2, 29 2, 30 2, 32 2, 38 2, 40 2, 42 2, 43 2, 47 2, 49 2, 53 2, 54 2, 55 2, 58 2, 59 2, 60 2, 62 2, 63 2, 65 2, 66 2, 73 2, 77 2],
        "ε" => [78 39, 76 19, 57 15, 69 8, 14 5, 13 3, 61 3, 75 3, 12 2, 40 2, 54 2, 58 2, 59 2, 62 2, 77 2],
        "βε" => [14 5, 40 2, 54 1, 76 1, 78 1],
        "γε" => [78 6, 13 3, 12 2, 75 1],
        "δε" => [59 2, 62 2, 77 2, 78 2, 76 1],
        "θε" => [57 14, 78 4, 75 2, 76 2],
        "ᾰθε" => [78 4, 76 1],
        "λε" => [69 8, 78 2],
        "με" => [78 4],
        "νε" => [78 4],
        "πε" => [76 13, 58 1, 78 1],
        "χε" => [61 3, 78 2, 58 1],
        "ν" => [72 946, 70 96, 64 28, 11 18, 45 15, 46 13, 16 8, 20 7, 7 6, 10 6, 21 6, 24 6, 33 6, 34 6, 18 5, 26 5, 28 4, 41 4, 48 4, 50 4, 51 4, 17 3, 22 3, 23 3, 27 3, 31 3, 35 3, 36 3, 37 3, 39 3, 52 3, 56 3, 71 3, 74 3, 0 2, 1 2, 2 2, 3 2, 4 2, 5 2, 6 2, 8 2, 9 2, 15 2, 19 2, 25 2, 29 2, 30 2, 32 2, 38 2, 42 2, 43 2, 47 2, 49 2, 53 2, 55 2, 60 2, 63 2, 65 2, 66 2, 73 2],
        "κον" => [7 6, 50 2, 15 1, 25 1, 28 1, 33 1, 45 1, 64 1],
        "ηξον" => [72 10, 70 6, 60 1],
        "ρξον" => [72 4, 46 3, 70 3, 34 1, 42 1, 60 1],
        "ϊξον" => [48 2, 72 2],
        "ᾰξον" => [72 22, 8 2, 46 2, 21 1, 32 1],
        "ῠξον" => [72 4, 74 2],
        "ῡξον" => [72 4, 52 2, 18 1, 70 1],
        "αρον" => [34 2],
        "ᾰρον" => [46 2],
        "ᾰλεσον" => [5 2, 72 2, 18 1, 35 1, 38 1],
        "νεσον" => [10 2],
        "κησον" => [72 16, 11 7, 4 2, 47 1, 70 1],
        "ικησον" => [11 7],
        "μησον" => [72 27, 11 5, 1 2, 29 2, 25 1, 70 1],
        "ιτησον" => [10 3, 72 1],
        "ᾰστησον" => [45 4, 16 1, 18 1, 72 1],
        "χησον" => [72 12, 70 4, 2 2, 47 1],
        "οσον" => [9 2, 72 2, 55 1],
        "ευσον" => [72 71, 70 5, 0 2, 30 1, 64 1],
        "κυσον" => [39 2],
        "υᾰσον" => [3 2, 72 2, 26 1],
        "κῐσον" => [72 7, 11 5, 10 1, 23 1, 24 1],
        "ῡσον" => [72 16, 70 5, 20 3, 45 3, 16 2, 33 2, 24 1, 30 1, 52 1, 56 1],
        "εψον" => [72 12, 6 2, 64 1],
        "ᾰψον" => [72 12, 46 3, 70 1],
        "ῑψον" => [72 4, 51 2],
        "ς" => [67 7, 79 3],
        "ῐ" => [68 6, 44 5],
    } listed {
        70 => [
            "εἰξον", "ἐτεκτηνον",
        ],
        79 => [
            "ἐκθες",
        ],
    }, false, None),
    // AORIST_IND_ACT_2_SG, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_2_SG, [AORIST_IND_ACT_1_SG], [("~ον", "~ες"), ("~ν", "~ς"), ("~", "~ς")], rules {
        "" => [2 1395, 0 143, 1 17],
        "ν" => [0 143, 1 17],
        "ην" => [1 9],
        "ον" => [0 143],
        "ων" => [1 6],
        "ᾰ" => [2 1395],
    } listed {}, true, None),
    // AORIST_IND_ACT_2_DU, from AORIST_IND_ACT_2_SG.
    relation!(AORIST_IND_ACT_2_DU, [AORIST_IND_ACT_2_SG], [("~ηκᾰς", "~ετον"), ("~ωκᾰς", "~οτον"), ("~ς", "~τον")], rules {
        "" => [2 1550, 0 2, 1 2],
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
        "" => [0 1558],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_SG, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_3_SG, [AORIST_IND_ACT_1_SG], [("~ον", "~ε"), ("~ν", "~"), ("~ᾰ", "~ε")], rules {
        "" => [2 1395, 0 143, 1 17],
        "ν" => [0 143, 1 17],
        "ην" => [1 9],
        "ον" => [0 143],
        "ων" => [1 6],
        "ᾰ" => [2 1395],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_DU, from AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_3_DU, [AORIST_IND_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1558],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_PL, from AORIST_IND_ACT_1_PL.
    relation!(AORIST_IND_ACT_3_PL, [AORIST_IND_ACT_1_PL], [("~μεν", "~ν"), ("~μεν", "~σᾰν")], rules {
        "" => [0 1533, 1 25],
        "εμεν" => [1 3],
        "ημεν" => [1 9],
        "δομεν" => [0 12, 1 4],
        "ωμεν" => [1 6],
        "ᾰμεν" => [0 1390],
    } listed {
        1 => [
            "εἱμεν", "προυδομεν", "πᾰρεδομεν", "ἀντᾰπεδομεν", "ἐδομεν", "ἐφῡμεν",
        ],
    }, true, None),
    // AORIST_IND_MID_1_SG, from AORIST_IND_ACT_1_PL.
    relation!(AORIST_IND_MID_1_SG, [AORIST_IND_ACT_1_PL], [("~ημεν", "~ᾰμην"), ("~μεν", "~σᾰμην"), ("~εν", "~ην")], rules {
        "" => [2 1365, 1 5, 0 3],
        "ημεν" => [0 3, 1 3],
        "ᾰμεν" => [2 1254],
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
        "" => [0 1516],
    } listed {}, true, Some((AORIST_IND_MID_3_SG, AORIST_IND_MID_3_DU))),
    // AORIST_IND_MID_1_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_1_PL, [AORIST_IND_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1516],
    } listed {}, true, None),
    // AORIST_IND_MID_2_SG, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_SG, [AORIST_IND_MID_1_SG], [("~εμην", "~ου"), ("~ᾰμην", "~ω"), ("~μην", "~υ")], rules {
        "" => [1 1375, 2 135, 0 4],
        "εμην" => [0 4],
        "ομην" => [2 135],
        "ᾰμην" => [1 1375],
    } listed {}, true, None),
    // AORIST_IND_MID_2_DU, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_DU, [AORIST_IND_MID_1_SG], [("~ομην", "~εσθον"), ("~μην", "~σθον")], rules {
        "" => [1 1386, 0 130],
        "ομην" => [0 130, 1 5],
        "δομην" => [0 9, 1 5],
        "ᾰμην" => [1 1376],
    } listed {
        1 => [
            "προυδομην", "πᾰρεδομην", "ἀντᾰπεδομην", "ἀπεδομην", "ἐδομην",
        ],
    }, true, None),
    // AORIST_IND_MID_2_PL, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_2_PL, [AORIST_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1516],
    } listed {}, true, None),
    // AORIST_IND_MID_3_SG, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_SG, [AORIST_IND_MID_2_DU], [("~σθον", "~το")], rules {
        "" => [0 1516],
    } listed {}, true, None),
    // AORIST_IND_MID_3_DU, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_DU, [AORIST_IND_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1516],
    } listed {}, true, None),
    // AORIST_IND_MID_3_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_3_PL, [AORIST_IND_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1516],
    } listed {}, true, None),
    // AORIST_IND_PASS_1_SG, from IMPERFECT_ACT_3_SG.
    relation!(AORIST_IND_PASS_1_SG, [IMPERFECT_ACT_3_SG], [("~αμβᾰνε", "~ηφθην"), ("~ᾰμβᾰνε", "~ηφθην"), ("~εφερε", "~ηνεχθην"), ("~θῑστη", "~τεστᾰθην"), ("ε~αινε", "ἐ~ᾰνθην"), ("~αι~ε", "~ᾰ~ην"), ("~αινε", "~ᾰθην"), ("~αινε", "~ᾰνθην"), ("~αινε", "~ᾱνθην"), ("~αλλε", "~ληθην"), ("~αυνε", "~ᾰθην"), ("~εινε", "~ᾰθην"), ("~ειρε", "~ᾰρην"), ("~ηγνῡ", "~ᾰγην"), ("~ᾰλει", "~ληθην"), ("~ῐδου", "~οθην"), ("~ῐθει", "~εθην"), ("~ῑστη", "~εστᾰθην"), ("ε~ινε", "ἐ~νθην"), ("~γνῡ", "~χθην"), ("~ε~ε", "~ᾰ~ην"), ("~θει", "~σθην"), ("~ιζε", "~ῐσθην"), ("~ινε", "~νθην"), ("~ιρε", "~ρθην"), ("~ννῡ", "~σθην"), ("~πτε", "~φην"), ("~πτε", "~φθην"), ("~σσε", "~χθην"), ("~ττε", "~χθην"), ("~ᾰζε", "~ασθην"), ("~ᾰνε", "~ηθην"), ("~ῃρε", "~ηρθην"), ("~ῑνε", "~ῐθην"), ("~ῠνε", "~ῡνθην"), ("~ῡ~ε", "~ῠ~θην"), ("~ῡνε", "~ῠθην"), ("~ῳζε", "~ωθην"), ("ἐ~ει", "~ηθην"), ("~βε", "~φθην"), ("~γε", "~χθην"), ("~δε", "~σθην"), ("~εε", "~ηθην"), ("~ει", "~ηθην"), ("~ει", "~ησθην"), ("~ει", "~ῠην"), ("~ζε", "~σθην"), ("~ζε", "~χθην"), ("~θε", "~σθην"), ("~κε", "~θην"), ("~κε", "~χθην"), ("~λε", "~ην"), ("~λε", "~θην"), ("~νῡ", "~οσθην"), ("~ου", "~ωθην"), ("~πε", "~φθην"), ("~σε", "~θην"), ("~τε", "~ην"), ("~ῠε", "~ῡθην"), ("~ῡε", "~ῠθην"), ("~ε", "~ηθην"), ("~ε", "~ην"), ("~ε", "~θην"), ("~ε", "~σθην"), ("~ι", "~θην"), ("~ι", "~σθην"), ("~ι", "~υσθην"), ("~υ", "~θην"), ("~ᾱ", "~ασθην"), ("~ᾱ", "~ηθην"), ("~ᾱ", "~ησθην"), ("~ᾱ", "~ᾰσθην"), ("~", "~θην")], rules {
        "" => [43 218, 46 188, 62 85, 54 63, 69 39, 28 28, 40 28, 63 24, 27 21, 59 13, 55 12, 23 10, 47 10, 64 10, 1 9, 17 8, 72 8, 14 7, 60 7, 2 6, 7 6, 24 6, 25 6, 3 5, 19 5, 32 5, 35 5, 38 5, 42 5, 52 5, 65 5, 68 5, 34 4, 37 4, 58 4, 70 4, 12 3, 13 3, 15 3, 20 3, 21 3, 26 3, 31 3, 41 3, 44 3, 48 3, 49 3, 50 3, 53 3, 57 3, 61 3, 66 3, 71 3, 0 2, 4 2, 5 2, 6 2, 8 2, 9 2, 10 2, 11 2, 16 2, 18 2, 22 2, 29 2, 30 2, 33 2, 36 2, 39 2, 45 2, 51 2, 56 2, 67 2],
        "ε" => [46 188, 62 85, 28 28, 40 28, 63 24, 27 21, 59 13, 55 12, 23 10, 47 10, 1 9, 60 7, 2 6, 7 6, 24 6, 32 5, 35 5, 42 5, 52 5, 34 4, 37 4, 58 4, 12 3, 20 3, 26 3, 31 3, 41 3, 48 3, 49 3, 50 3, 57 3, 61 3, 0 2, 4 2, 5 2, 6 2, 8 2, 9 2, 10 2, 11 2, 18 2, 22 2, 29 2, 30 2, 33 2, 36 2, 39 2, 51 2, 56 2, 72 1],
        "βε" => [39 2],
        "γε" => [40 28, 61 1],
        "δε" => [41 3],
        "εε" => [42 5],
        "ζε" => [46 188, 47 10, 37 4, 22 2, 30 2],
        "ιζε" => [46 9, 22 2],
        "πᾰζε" => [46 3, 47 3],
        "ῐζε" => [46 108, 47 2],
        "στῐζε" => [47 2],
        "ῳζε" => [37 4],
        "θε" => [48 3],
        "ιε" => [63 6],
        "κε" => [49 3, 50 3, 60 1],
        "λε" => [52 5, 60 4, 9 2, 51 2],
        "ελλε" => [52 5],
        "νε" => [62 11, 23 10, 1 9, 7 6, 34 4, 35 4, 31 3, 0 2, 4 2, 6 2, 8 2, 10 2, 11 2, 18 2, 33 2, 36 2, 5 1],
        "ινε" => [23 10, 7 6, 4 2, 6 2, 8 2, 11 2, 18 2, 5 1],
        "υνε" => [10 2],
        "ᾰνε" => [1 9, 31 3, 0 2],
        "ῑνε" => [33 2],
        "ῠνε" => [34 4, 62 1],
        "ῡνε" => [62 9, 35 4, 36 2],
        "πε" => [55 12, 61 1],
        "ρε" => [2 6, 24 6, 32 5, 12 3, 5 1, 20 1, 35 1],
        "ερε" => [2 6, 20 1],
        "ιρε" => [24 6, 12 3, 5 1],
        "ῃρε" => [32 5],
        "σε" => [28 28, 56 2],
        "τε" => [27 21, 26 3, 57 3, 29 2],
        "ττε" => [29 2],
        "υε" => [62 51, 63 13],
        "αυε" => [63 5],
        "ευε" => [62 49, 63 3],
        "ουε" => [63 5, 62 2],
        "φε" => [62 5, 20 2, 61 1],
        "χε" => [62 9],
        "ῠε" => [58 4, 62 2, 63 2],
        "ῡε" => [59 13, 62 6, 63 1],
        "η" => [17 8, 3 5, 72 1],
        "θῑστη" => [3 5],
        "ι" => [43 218, 64 10, 14 7, 38 5, 65 5, 21 3, 44 3, 66 3, 16 2, 45 2],
        "ᾰγει" => [44 2, 43 1],
        "θει" => [43 6, 21 3, 16 2],
        "ρκει" => [65 2, 43 1],
        "λει" => [43 12, 14 7, 66 2, 64 1, 65 1],
        "ᾰλει" => [14 7, 43 1],
        "ρρει" => [45 2],
        "ῃρει" => [64 3],
        "υ" => [54 63, 15 3, 67 2],
        "δου" => [15 3, 54 2],
        "ᾱ" => [69 39, 72 6, 68 5, 70 4, 71 3],
        "λᾱ" => [68 3, 69 2, 71 2],
        "μᾱ" => [69 7],
        "ρᾱ" => [72 4, 68 1, 69 1, 70 1],
        "τᾱ" => [69 8],
        "ῡ" => [25 6, 19 5, 13 3, 53 3],
        "γνῡ" => [19 5, 13 3],
        "μνῡ" => [53 3],
        "ννῡ" => [25 6],
    } listed {
        9 => [
            "διεβαλλε", "ἐνεβαλλε",
        ],
        15 => [
            "προυδῐδου", "ἀντᾰπεδῐδου", "ἐδῐδου",
        ],
        50 => [
            "ἐπεκε", "ἐπλεκε", "ἐτηκε",
        ],
        51 => [
            "ἐτῐλλε",
        ],
    }, false, None),
    // AORIST_IND_PASS_1_DU, from AORIST_IND_PASS_1_SG. Few or no words have it: changed as AORIST_IND_PASS_2_SG is into AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_1_DU, [AORIST_IND_PASS_1_SG], [("~ς", "~τον")], rules {
        "" => [0 1198],
    } listed {}, true, Some((AORIST_IND_PASS_2_SG, AORIST_IND_PASS_2_DU))),
    // AORIST_IND_PASS_1_PL, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_1_PL, [AORIST_IND_PASS_1_SG], [("~ν", "~μεν")], rules {
        "" => [0 1198],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_SG, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_2_SG, [AORIST_IND_PASS_1_SG], [("~ν", "~ς")], rules {
        "" => [0 1198],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_DU, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_2_DU, [AORIST_IND_PASS_1_SG], [("~ν", "~τον")], rules {
        "" => [0 1198],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_PL, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_2_PL, [AORIST_IND_PASS_1_SG], [("~ν", "~τε")], rules {
        "" => [0 1198],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_SG, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_3_SG, [AORIST_IND_PASS_1_SG], [("~ν", "~")], rules {
        "" => [0 1198],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_DU, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_3_DU, [AORIST_IND_PASS_1_SG], [("~ν", "~την")], rules {
        "" => [0 1198],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_PL, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_3_PL, [AORIST_IND_PASS_1_SG], [("~ν", "~σᾰν")], rules {
        "" => [0 1198],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_1_SG, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_1_SG, [AORIST_SUBJ_ACT_2_DU], [("~ητον", "~ω"), ("ητον~", "ω~"), ("~τον", "~")], rules {
        "" => [0 1548, 2 10, 1 2],
        "ητον" => [0 1548, 1 2],
        "ωτον" => [2 10],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_1_DU, from AORIST_SUBJ_ACT_3_DU. Few or no words have it: changed as AORIST_SUBJ_ACT_3_PL is into AORIST_SUBJ_ACT_1_PL.
    relation!(AORIST_SUBJ_ACT_1_DU, [AORIST_SUBJ_ACT_3_DU], [("~σῐ", "~μεν")], rules {
        "" => [0 1562],
    } listed {}, true, Some((AORIST_SUBJ_ACT_3_PL, AORIST_SUBJ_ACT_1_PL))),
    // AORIST_SUBJ_ACT_1_PL, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_ACT_1_PL, [AORIST_SUBJ_ACT_1_SG], [("~", "~μεν")], rules {
        "" => [0 1562],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_SG, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_2_SG, [AORIST_SUBJ_ACT_2_DU], [("~ητον", "~ῃς"), ("~ωτον", "~ῳς"), ("ητον~", "ῃς~")], rules {
        "" => [0 1547, 1 10, 2 2],
        "ητον" => [0 1547, 2 2],
        "ωτον" => [1 10],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_DU, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_2_DU, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ητον"), ("~ῑ~ον", "~ι~ητον"), ("~ῡ~ον", "~υ~ητον"), ("~ῡθῐ", "~ῠητον"), ("~ες", "~ητον"), ("~θῐ", "~τον"), ("~ον", "~ητον"), ("~ος", "~ωτον"), ("~ε", "~ητον"), ("~", "ητ~")], rules {
        "" => [6 1374, 8 134, 5 16, 4 14, 1 4, 7 4, 2 3, 0 2, 3 2, 9 2],
        "ε" => [8 134],
        "ν" => [6 1374, 1 4, 2 3, 0 2, 9 2],
        "ῡξον" => [6 6, 2 2],
        "ψον" => [6 76, 1 3],
        "ς" => [4 14, 7 4],
        "ες" => [4 14],
        "ος" => [7 4],
        "ῐ" => [5 16, 3 2],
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
        3 => [
            "φῡθῐ",
        ],
    }, true, None),
    // AORIST_SUBJ_ACT_2_PL, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_2_PL, [AORIST_SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1561],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_3_SG, from AORIST_SUBJ_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_3_SG, [AORIST_SUBJ_ACT_2_SG], [("~ς", "~"), ("~σ", "~σῐ")], rules {
        "" => [0 1561, 1 1],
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
        "" => [0 1562],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_1_SG, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_SUBJ_MID_1_SG, [AORIST_SUBJ_MID_1_PL], [("~εθᾰ", "~αι")], rules {
        "" => [0 1516],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_1_DU, from AORIST_SUBJ_MID_1_SG. Few or no words have it: changed as AORIST_SUBJ_MID_3_SG is into AORIST_SUBJ_MID_3_DU.
    relation!(AORIST_SUBJ_MID_1_DU, [AORIST_SUBJ_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1517],
    } listed {}, true, Some((AORIST_SUBJ_MID_3_SG, AORIST_SUBJ_MID_3_DU))),
    // AORIST_SUBJ_MID_1_PL, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_MID_1_PL, [AORIST_SUBJ_ACT_1_SG], [("~εσω", "~ωμεθᾰ"), ("~ω", "~ησωμεθᾰ"), ("~", "~μεθᾰ")], rules {
        "" => [2 1372, 1 3, 0 2],
        "βω" => [2 13, 1 3],
        "εσω" => [2 29, 0 2],
    } listed {
        0 => [
            "λεσω", "ὀλεσω",
        ],
    }, true, None),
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
        "" => [0 1509, 1 5, 2 2],
        "δωμεθᾰ" => [0 9, 1 5],
    } listed {
        1 => [
            "δωμεθᾰ", "προδωμεθᾰ", "πᾰρᾰδωμεθᾰ", "ἀντᾰποδωμεθᾰ",
        ],
    }, true, None),
    // AORIST_SUBJ_MID_2_PL, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_2_PL, [AORIST_SUBJ_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_3_SG, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_3_SG, [AORIST_SUBJ_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1517],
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
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_1_SG, from IND_MID_2_SG.
    relation!(AORIST_SUBJ_PASS_1_SG, [IND_MID_2_SG], [("~θῐστᾰσαι", "~τᾰστᾰθω"), ("~νιστᾰσαι", "~στᾰθω"), ("~ηγνῠσαι", "~ᾰγω"), ("πῐμ~ᾰσαι", "~ησθω"), ("~αμβᾰνῃ", "~ηφθω"), ("~γνῠσαι", "~χθω"), ("~ννῠσαι", "~σθω"), ("~ᾰμβᾰνῃ", "~ηφθω"), ("~ῐδοσαι", "~οθω"), ("~ῐθεσαι", "~εθω"), ("~μφερῃ", "~νενεχθω"), ("~νῠσαι", "~οσθω"), ("~αι~ῃ", "~ᾰ~θω"), ("~αι~ῃ", "~ᾰ~ω"), ("~αι~ῃ", "~ᾱ~θω"), ("~αινῃ", "~ᾰθω"), ("~αλλῃ", "~ληθω"), ("~αυνῃ", "~ᾰθω"), ("~εινῃ", "~ᾰθω"), ("~ειρῃ", "~ᾰρω"), ("~ᾰλει", "~ληθω"), ("~ῐγνῃ", "~ενηθω"), ("~ῐσκῃ", "~εθω"), ("κρᾰ~ῃ", "κρα~θω"), ("ἀ~σσῃ", "~χθω"), ("~ε~ῃ", "~ᾰ~ω"), ("~θει", "~σθω"), ("~ιζῃ", "~ῐσθω"), ("~ινῃ", "~νθω"), ("~ιρῃ", "~ρθω"), ("~πτῃ", "~φθω"), ("~πτῃ", "~φω"), ("~σσῃ", "~χθω"), ("~ττῃ", "~χθω"), ("~ᾰζῃ", "~ασθω"), ("~ᾰνῃ", "~ηθω"), ("~ῑνῃ", "~ῐθω"), ("~ῠνῃ", "~ῡνθω"), ("~ῡ~ῃ", "~ῠ~θω"), ("~ῡνῃ", "~ῠθω"), ("~ῳζῃ", "~ωθω"), ("~αι", "~θω"), ("~βῃ", "~φθω"), ("~γῃ", "~χθω"), ("~δῃ", "~σθω"), ("~ει", "~ηθω"), ("~ει", "~ησθω"), ("~ει", "ἐ‹~ηθω"), ("~εῃ", "~ηθω"), ("~εῃ", "~ῠθω"), ("~εῃ", "~ῠω"), ("~ζῃ", "~σθω"), ("~ζῃ", "~χθω"), ("~θῃ", "~σθω"), ("~κῃ", "~θω"), ("~κῃ", "~χθω"), ("~λῃ", "~θω"), ("~λῃ", "~ω"), ("~οι", "~ωθω"), ("~πῃ", "~φθω"), ("~ρᾳ", "~φθω"), ("~σῃ", "~θω"), ("~τῃ", "~ω"), ("~ᾰῃ", "~ηθω"), ("~ᾰῃ", "~ησθω"), ("~ῠῃ", "~ῡθω"), ("~ῡῃ", "~ῠθω"), ("~ι", "~θω"), ("~ι", "~σθω"), ("~ᾳ", "~ασθω"), ("~ᾳ", "~ηθω"), ("~ᾳ", "~ησθω"), ("~ᾳ", "~ᾰσθω"), ("~ᾳ", "~ᾱθω"), ("~ῃ", "~ηθω"), ("~ῃ", "~ησθω"), ("~ῃ", "~θω"), ("~ῃ", "~σθω"), ("~ῃ", "~υσθω"), ("~ῃ", "~ω")], rules {
        "" => [45 225, 51 202, 76 89, 58 71, 70 41, 32 30, 43 28, 30 26, 77 26, 66 16, 12 14, 28 13, 52 12, 59 12, 67 12, 74 11, 7 10, 6 8, 20 7, 73 7, 5 6, 29 6, 47 6, 48 6, 38 5, 56 5, 69 5, 79 5, 36 4, 37 4, 40 4, 42 4, 44 4, 53 4, 55 4, 65 4, 68 4, 0 3, 2 3, 9 3, 11 3, 14 3, 19 3, 21 3, 22 3, 25 3, 26 3, 31 3, 34 3, 35 3, 46 3, 54 3, 61 3, 62 3, 63 3, 71 3, 72 3, 1 2, 3 2, 4 2, 8 2, 10 2, 13 2, 15 2, 16 2, 17 2, 18 2, 23 2, 24 2, 27 2, 33 2, 39 2, 41 2, 49 2, 50 2, 57 2, 60 2, 64 2, 75 2, 78 2],
        "ι" => [45 225, 58 71, 67 12, 6 8, 20 7, 5 6, 47 6, 68 4, 0 3, 2 3, 9 3, 11 3, 26 3, 46 3, 1 2, 3 2, 8 2, 41 2],
        "αι" => [6 8, 5 6, 0 3, 2 3, 9 3, 11 3, 1 2, 3 2, 8 2, 41 2],
        "εσαι" => [9 3],
        "ᾰσαι" => [0 3, 1 2, 3 2, 41 2],
        "ῠσαι" => [6 8, 5 6, 2 3, 11 3],
        "γνῠσαι" => [5 6, 2 3],
        "ννῠσαι" => [6 8],
        "ει" => [45 225, 67 10, 20 7, 47 6, 68 4, 26 3, 46 3],
        "ᾰγει" => [46 2, 45 1],
        "θει" => [45 6, 26 3],
        "ρκει" => [68 2, 45 1],
        "λει" => [45 12, 20 7, 67 1, 68 1],
        "ᾰλει" => [20 7, 45 1],
        "ιρει" => [67 3, 45 2],
        "οι" => [58 71, 67 2],
        "ᾳ" => [70 41, 73 7, 69 5, 71 3, 72 3, 60 2],
        "λᾳ" => [69 3, 70 3, 72 2],
        "νᾳ" => [70 7],
        "ρᾳ" => [73 4, 60 2, 69 1, 70 1, 71 1],
        "τᾳ" => [70 9],
        "ῃ" => [51 202, 76 89, 32 30, 43 28, 30 26, 77 26, 66 16, 12 14, 28 13, 52 12, 59 12, 74 11, 7 10, 29 6, 48 6, 38 5, 56 5, 79 5, 36 4, 37 4, 40 4, 42 4, 44 4, 53 4, 55 4, 65 4, 14 3, 19 3, 21 3, 22 3, 25 3, 31 3, 34 3, 35 3, 54 3, 61 3, 62 3, 63 3, 4 2, 10 2, 13 2, 15 2, 16 2, 17 2, 18 2, 23 2, 24 2, 27 2, 33 2, 39 2, 49 2, 50 2, 57 2, 64 2, 75 2, 78 2],
        "βῃ" => [42 4],
        "γῃ" => [43 28, 79 2],
        "δῃ" => [44 4],
        "εῃ" => [48 6, 49 2, 50 2, 77 2, 78 2],
        "ζῃ" => [51 202, 52 12, 40 4, 34 3, 27 2, 75 1],
        "ιζῃ" => [51 10, 27 2],
        "πᾰζῃ" => [52 4, 51 3],
        "ῐζῃ" => [51 114, 52 3],
        "στῐζῃ" => [52 2],
        "ῳζῃ" => [40 4],
        "θῃ" => [53 4],
        "ιῃ" => [77 6],
        "κῃ" => [55 4, 22 3, 54 3, 74 1],
        "λῃ" => [56 5, 74 5, 16 2, 57 2],
        "ελλῃ" => [56 5],
        "νῃ" => [28 13, 76 11, 7 10, 12 10, 36 4, 37 4, 38 4, 21 3, 35 3, 4 2, 14 2, 15 2, 17 2, 18 2, 39 2, 13 1, 23 1],
        "γνῃ" => [21 3],
        "ινῃ" => [28 13, 12 10, 14 2, 15 2, 18 2, 13 1],
        "υνῃ" => [17 2],
        "ᾰνῃ" => [7 10, 35 3, 4 2],
        "ῑνῃ" => [36 4],
        "ῠνῃ" => [37 4, 76 1],
        "ῡνῃ" => [76 9, 38 4, 39 2, 23 1],
        "πῃ" => [59 12, 79 1],
        "ρῃ" => [29 6, 12 4, 19 3, 10 2, 76 2, 13 1, 14 1, 25 1, 38 1, 75 1],
        "ειρῃ" => [29 6, 19 3],
        "σῃ" => [32 30, 61 3, 24 2],
        "τῃ" => [30 26, 31 3, 62 3, 33 2],
        "ττῃ" => [33 2],
        "υῃ" => [76 50, 77 12, 23 1],
        "αυῃ" => [77 4],
        "ουῃ" => [77 5, 76 2],
        "φῃ" => [76 6, 25 2, 79 1],
        "χῃ" => [76 10],
        "ψῃ" => [74 2],
        "ᾰῃ" => [63 3, 64 2],
        "ῠῃ" => [65 4, 77 3, 76 2, 79 1],
        "ῡῃ" => [66 16, 76 7, 77 1],
    } listed {
        16 => [
            "διαβαλλῃ", "ἐμβαλλῃ",
        ],
        49 => [
            "δῐᾰχεῃ",
        ],
        50 => [
            "ἐκρεῃ", "ῥεῃ",
        ],
        57 => [
            "τῐλλῃ",
        ],
        60 => [
            "παρορᾳ",
        ],
        67 => [
            "ἀροι",
        ],
        71 => [
            "καταχρᾳ",
        ],
        75 => [
            "χρῃ",
        ],
    }, true, None),
    // AORIST_SUBJ_PASS_1_DU, from AORIST_SUBJ_PASS_1_SG. Few or no words have it: changed as AORIST_SUBJ_PASS_2_SG is into AORIST_SUBJ_PASS_2_DU.
    relation!(AORIST_SUBJ_PASS_1_DU, [AORIST_SUBJ_PASS_1_SG], [("~ῃς", "~ητον")], rules {
        "" => [0 1200],
    } listed {}, true, Some((AORIST_SUBJ_PASS_2_SG, AORIST_SUBJ_PASS_2_DU))),
    // AORIST_SUBJ_PASS_1_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_1_PL, [AORIST_SUBJ_PASS_1_SG], [("~", "~μεν")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_2_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ῃς")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_DU, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_2_DU, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ητον")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_2_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ητε")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_3_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_3_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ῃ")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_3_DU, from AORIST_SUBJ_PASS_2_DU.
    relation!(
        AORIST_SUBJ_PASS_3_DU,
        [AORIST_SUBJ_PASS_2_DU],
        [],
        none,
        true,
        None
    ),
    // AORIST_SUBJ_PASS_3_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_3_PL, [AORIST_SUBJ_PASS_1_SG], [("~", "~σῐ")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_OPT_ACT_1_SG, from PARTICIPLE_AOR_ACT.
    relation!(AORIST_OPT_ACT_1_SG, [PARTICIPLE_AOR_ACT], [("~υς", "~ιην"), ("~ων", "~οιμῐ"), ("~ᾱς", "~αιην"), ("~ᾱς", "~αιμῐ"), ("ᾱς~", "αιμῐ~"), ("~ς", "~ην")], rules {
        "" => [3 1386, 1 142, 5 11, 0 10, 2 10, 4 2],
        "ν" => [1 142],
        "ων" => [1 142],
        "ς" => [3 1386, 5 11, 0 10, 2 10, 4 2],
        "ις" => [5 10],
        "υς" => [0 10],
        "ᾱς" => [3 1386, 2 10, 4 2],
        "βᾱς" => [2 5, 3 1],
        "τᾱς" => [2 2, 3 1],
    } listed {
        2 => [
            "τλᾱς", "ἀμφιστησᾱς", "ἀπᾰνᾰστᾱς",
        ],
    }, true, None),
    // AORIST_OPT_ACT_1_DU, from AORIST_OPT_ACT_1_PL. Few or no words have it: changed as AORIST_OPT_ACT_2_PL is into AORIST_OPT_ACT_2_DU.
    relation!(AORIST_OPT_ACT_1_DU, [AORIST_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1563],
    } listed {}, true, Some((AORIST_OPT_ACT_2_PL, AORIST_OPT_ACT_2_DU))),
    // AORIST_OPT_ACT_1_PL, from PARTICIPLE_AOR_ACT.
    relation!(AORIST_OPT_ACT_1_PL, [PARTICIPLE_AOR_ACT], [("~υς", "~ιμεν"), ("~ων", "~οιμεν"), ("~ᾱς", "~αιμεν"), ("ᾱς~", "αιμεν~"), ("~ς", "~μεν")], rules {
        "" => [2 1396, 1 143, 0 10, 4 10, 3 2],
        "ν" => [1 143],
        "ων" => [1 143],
        "ς" => [2 1396, 0 10, 4 10, 3 2],
        "ις" => [4 9],
        "υς" => [0 10],
        "ᾱς" => [2 1396, 3 2],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_SG, from AORIST_OPT_ACT_3_SG.
    relation!(AORIST_OPT_ACT_2_SG, [AORIST_OPT_ACT_3_SG], [("~ε", "~ᾰς"), ("~", "~ς")], rules {
        "" => [0 1388, 1 174],
        "ε" => [0 1388, 1 1],
        "η" => [1 31],
        "ι" => [1 142],
        "οι" => [1 142],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_DU, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_2_DU, [AORIST_OPT_ACT_1_PL], [("~μεν", "~τον")], rules {
        "" => [0 1563],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_PL, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_2_PL, [AORIST_OPT_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 1563],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_SG, from PARTICIPLE_AOR_ACT.
    relation!(AORIST_OPT_ACT_3_SG, [PARTICIPLE_AOR_ACT], [("~υς", "~ιη"), ("~ων", "~οι"), ("~ᾱς", "~αιη"), ("~ᾱς", "~ειε"), ("ᾱς~", "ειε~"), ("~ς", "~η")], rules {
        "" => [3 1386, 1 142, 0 10, 2 10, 5 10, 4 2],
        "ν" => [1 142],
        "ων" => [1 142],
        "ς" => [3 1386, 0 10, 2 10, 5 10, 4 2],
        "ις" => [5 9],
        "υς" => [0 10],
        "ᾱς" => [3 1386, 2 10, 4 2],
        "βᾱς" => [2 5, 3 1],
        "τᾱς" => [2 2, 3 1],
    } listed {
        2 => [
            "τλᾱς", "ἀμφιστησᾱς", "ἀπᾰνᾰστᾱς",
        ],
    }, true, None),
    // AORIST_OPT_ACT_3_DU, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_3_DU, [AORIST_OPT_ACT_1_PL], [("~μεν", "~την")], rules {
        "" => [0 1563],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_PL, from PARTICIPLE_AOR_ACT.
    relation!(AORIST_OPT_ACT_3_PL, [PARTICIPLE_AOR_ACT], [("~υς", "~ιεν"), ("~ων", "~οιεν"), ("~ᾱς", "~αιεν"), ("~ᾱς", "~ειᾰν"), ("ᾱς~", "ειᾰν~"), ("~ς", "~εν")], rules {
        "" => [3 1386, 1 143, 0 10, 2 10, 5 10, 4 2],
        "ν" => [1 143],
        "ων" => [1 143],
        "ς" => [3 1386, 0 10, 2 10, 5 10, 4 2],
        "ις" => [5 9],
        "υς" => [0 10],
        "ᾱς" => [3 1386, 2 10, 4 2],
        "βᾱς" => [2 5, 3 1],
        "τᾱς" => [2 2, 3 1],
    } listed {
        2 => [
            "τλᾱς", "ἀμφιστησᾱς",
        ],
    }, true, None),
    // AORIST_OPT_MID_1_SG, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_MID_1_SG, [AORIST_OPT_ACT_1_PL], [("~εσαιμεν", "~οιμην"), ("~αιμεν", "~ησαιμην"), ("~εν", "~ην")], rules {
        "" => [2 1372, 0 2, 1 2],
        "βαιμεν" => [1 2, 2 1],
    } listed {
        0 => [
            "λεσαιμεν", "ὀλεσαιμεν",
        ],
    }, true, None),
    // AORIST_OPT_MID_1_DU, from AORIST_OPT_MID_1_SG. Few or no words have it: changed as AORIST_OPT_MID_2_SG is into AORIST_OPT_MID_2_DU.
    relation!(AORIST_OPT_MID_1_DU, [AORIST_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1517],
    } listed {}, true, Some((AORIST_OPT_MID_2_SG, AORIST_OPT_MID_2_DU))),
    // AORIST_OPT_MID_1_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_1_PL, [AORIST_OPT_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~ο")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθον")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~σθε")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~το")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθην")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1516],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_1_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειην")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_DU, from AORIST_OPT_PASS_1_SG. Few or no words have it: changed as AORIST_OPT_PASS_2_SG is into AORIST_OPT_PASS_2_DU.
    relation!(AORIST_OPT_PASS_1_DU, [AORIST_OPT_PASS_1_SG], [("~ης", "~τον")], rules {
        "" => [0 1200],
    } listed {}, true, Some((AORIST_OPT_PASS_2_SG, AORIST_OPT_PASS_2_DU))),
    // AORIST_OPT_PASS_1_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_1_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειμεν")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_2_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειης")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_DU, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_2_DU, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειτον")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_2_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειτε")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_3_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειη")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_DU, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_3_DU, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειτην")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_3_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειεν")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_2_SG, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~ιγνωσκε", "~νωθῐ"), ("~αμβᾰνε", "~ᾰβε"), ("~υγχᾰνε", "~ῠχε"), ("~αιρει", "~ελε"), ("~γχᾰνε", "~χε"), ("~θῐστη", "~τᾰστησον"), ("~μβᾰνε", "~βε"), ("~μφερε", "~νενεγκον"), ("~νθᾰνε", "~θε"), ("~τρεχε", "~θρεξον"), ("~τῐθει", "~θηκον"), ("~αι~ε", "~η~ον"), ("~αι~ε", "~ᾰ~ον"), ("~αι~ε", "~ᾱ~ον"), ("~αινε", "~ηθῐ"), ("~αυνε", "~ᾰσον"), ("~ειπε", "~ῐπε"), ("~φερε", "~ενεγκον"), ("~ᾰλλε", "~ηλον"), ("~ῐδου", "~ος"), ("~ῐσκε", "~ε"), ("ἀ~σσε", "~ξον"), ("~αζε", "~ᾰσον"), ("~γνῡ", "~ξον"), ("~εχε", "~ᾰσχε"), ("~θει", "~σον"), ("~ιζε", "~ῐσον"), ("~ινε", "~νον"), ("~ιρε", "~ρον"), ("~λλε", "~ιλον"), ("~ννῡ", "~σον"), ("~ορᾱ", "~ιδε"), ("~πτε", "~ψον"), ("~σκε", "~ξον"), ("~σσε", "~ξε"), ("~σσε", "~ξον"), ("~ττε", "~ξον"), ("~ᾰνε", "~ε"), ("~ᾰνε", "~ησον"), ("~ῑει", "~ες"), ("~ῠνε", "~ῡνον"), ("~ῳζε", "~ωσον"), ("πῐμ~", "~σον"), ("τ~φε", "θ~ψον"), ("~βε", "~ψον"), ("~γε", "~ξον"), ("~δε", "~σον"), ("~εε", "~ησον"), ("~ει", "~ησον"), ("~ζε", "~γξον"), ("~ζε", "~ξον"), ("~ζε", "~σον"), ("~θε", "~σον"), ("~ιε", "~υσον"), ("~κε", "~ξον"), ("~κε", "~ον"), ("~λε", "~ε"), ("~λε", "~ον"), ("~λῡ", "~εσον"), ("~με", "~ιμον"), ("~νε", "~ε"), ("~νε", "~σον"), ("~νῡ", "~οσον"), ("~νῡ", "~σον"), ("~ου", "~ωσον"), ("~πε", "~ψον"), ("~σε", "~ον"), ("~φε", "~ψον"), ("~χε", "~ξον"), ("~ᾰε", "~ησον"), ("~ῠε", "~ῡθῐ"), ("~ῠε", "~ῡσον"), ("~ῡε", "~ῠσον"), ("~ε", "~ησον"), ("~ε", "~ον"), ("~ε", "~σον"), ("~ε", "~υσον"), ("~ε", "~ᾰγε"), ("~ι", "~ον"), ("~ι", "~σον"), ("~ι", "~υσον"), ("~υ", "~σον"), ("~ᾱ", "~ησον"), ("~ᾱ", "~ᾰσον"), ("~", "~σον")], rules {
        "" => [48 274, 51 213, 75 136, 64 79, 82 62, 74 42, 32 37, 35 35, 45 26, 50 24, 79 22, 84 20, 65 18, 68 17, 73 16, 54 15, 13 14, 11 12, 30 11, 67 11, 6 10, 23 9, 52 9, 77 9, 3 8, 71 8, 18 7, 29 7, 44 7, 66 7, 27 6, 46 6, 47 6, 80 6, 10 5, 14 5, 39 5, 40 5, 83 5, 9 4, 12 4, 17 4, 22 4, 37 4, 41 4, 60 4, 61 4, 1 3, 5 3, 20 3, 25 3, 26 3, 36 3, 49 3, 55 3, 56 3, 63 3, 69 3, 72 3, 76 3, 78 3, 0 2, 2 2, 4 2, 7 2, 8 2, 15 2, 16 2, 19 2, 21 2, 24 2, 28 2, 31 2, 33 2, 34 2, 38 2, 42 2, 43 2, 53 2, 57 2, 58 2, 59 2, 62 2, 70 2, 81 2],
        "ε" => [51 213, 75 136, 74 42, 32 37, 35 35, 45 26, 50 24, 65 18, 68 17, 73 16, 54 15, 13 14, 11 12, 67 11, 6 10, 52 9, 77 9, 71 8, 18 7, 29 7, 44 7, 66 7, 27 6, 46 6, 47 6, 14 5, 40 5, 9 4, 12 4, 17 4, 22 4, 37 4, 41 4, 60 4, 61 4, 1 3, 20 3, 26 3, 36 3, 49 3, 55 3, 56 3, 69 3, 72 3, 76 3, 0 2, 2 2, 4 2, 7 2, 8 2, 15 2, 16 2, 21 2, 24 2, 28 2, 33 2, 34 2, 38 2, 43 2, 53 2, 57 2, 59 2, 70 2, 84 1],
        "βε" => [44 7],
        "γε" => [45 26, 77 9],
        "εγε" => [45 10],
        "ᾰγε" => [77 8, 45 2],
        "δε" => [46 6, 73 2, 84 1],
        "εε" => [47 6, 75 2, 74 1, 76 1],
        "ζε" => [51 213, 50 24, 22 4, 41 4, 26 3, 49 3, 73 2],
        "αζε" => [22 4, 51 2],
        "ιζε" => [51 9, 26 3],
        "λᾰζε" => [51 3, 49 2],
        "ρπᾰζε" => [50 4, 51 1],
        "ῐζε" => [51 115, 50 6],
        "ῳζε" => [41 4],
        "θε" => [52 9],
        "ιε" => [75 6, 53 2],
        "κε" => [54 15, 20 3, 55 3, 0 2, 33 2, 76 2, 73 1],
        "ηκε" => [54 6],
        "λκε" => [76 2],
        "σκε" => [20 3, 55 3, 0 2, 33 2, 73 1],
        "λε" => [18 7, 29 7, 73 7, 56 3, 57 2],
        "ελλε" => [29 7, 73 1],
        "ᾰλλε" => [18 7, 56 1],
        "με" => [59 2],
        "νε" => [74 29, 13 13, 11 11, 6 10, 27 6, 14 5, 40 5, 37 4, 60 4, 61 4, 1 3, 2 2, 4 2, 8 2, 12 2, 15 2, 38 2],
        "ινε" => [13 13, 11 11, 27 6, 14 5, 74 5, 12 2],
        "βαινε" => [14 5, 74 1],
        "ραινε" => [13 7, 27 1],
        "εινε" => [74 4],
        "μνε" => [60 3],
        "υνε" => [15 2],
        "ᾰνε" => [6 10, 37 4, 1 3, 2 2, 4 2, 8 2, 38 2, 61 1],
        "βᾰνε" => [6 10, 1 3],
        "τᾰνε" => [37 3],
        "ῠνε" => [40 5],
        "ῡνε" => [74 21, 61 2],
        "ξε" => [73 2, 74 1],
        "πε" => [65 18, 16 2],
        "ρε" => [74 11, 17 4, 7 2, 12 2, 28 2, 73 2, 11 1, 13 1, 75 1],
        "ερε" => [17 4, 7 2],
        "ειρε" => [74 9],
        "σε" => [35 35, 66 7, 21 2, 34 2],
        "τε" => [32 37, 36 3],
        "πτε" => [32 37],
        "ττε" => [36 3],
        "υε" => [75 86],
        "φε" => [67 11, 43 2],
        "χε" => [68 17, 9 4, 24 2],
        "εχε" => [9 4, 24 2],
        "ᾰε" => [69 3],
        "ῑε" => [75 5],
        "ῠε" => [71 8, 75 6, 70 2],
        "ῡε" => [75 27, 72 3],
        "η" => [84 7, 5 3, 42 2],
        "τη" => [5 3],
        "ι" => [48 274, 79 22, 3 8, 80 6, 10 5, 39 5, 25 3, 78 3],
        "γει" => [48 35],
        "θει" => [48 15, 10 5, 25 3],
        "ῐθει" => [10 5],
        "λει" => [48 17, 79 11, 80 3, 78 1],
        "πλει" => [80 3],
        "ᾰλει" => [79 8, 48 1],
        "ρει" => [48 37, 3 8, 80 1],
        "ιρει" => [3 8, 48 2],
        "ῑει" => [39 5],
        "υ" => [64 79, 19 2, 81 2],
        "δου" => [19 2, 64 2],
        "ᾱ" => [82 62, 84 12, 83 5, 31 2],
        "μᾱ" => [82 10],
        "ρᾱ" => [84 5, 31 2, 82 1],
        "τᾱ" => [82 12],
        "ῡ" => [30 11, 23 9, 63 3, 58 2, 62 2],
        "λῡ" => [58 2],
        "γνῡ" => [23 9],
        "μνῡ" => [62 2],
        "ννῡ" => [30 11],
    } listed {
        8 => [
            "λᾰνθᾰνε",
        ],
        19 => [
            "προδῐδου", "ἀντᾰποδῐδου",
        ],
        31 => [
            "παρορᾱ",
        ],
        50 => [
            "σφῡζε",
        ],
        61 => [
            "κᾰτᾰδῡνε",
        ],
        78 => [
            "χει", "ἐκχει",
        ],
        79 => [
            "ζει", "ξει",
        ],
        80 => [
            "νει", "πνει", "ἐκρει",
        ],
        81 => [
            "ἀρου",
        ],
        83 => [
            "σπᾱ", "ἀντῐᾱ",
        ],
        84 => [
            "μειδιᾱ",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_ACT_2_DU, from AORIST_IMPERATIVE_ACT_2_PL.
    relation!(AORIST_IMPERATIVE_ACT_2_DU, [AORIST_IMPERATIVE_ACT_2_PL], [("~ε", "~ον")], rules {
        "" => [0 1560],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_2_PL, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_PL, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ᾰτε"), ("~ῑ~ον", "~ι~ᾰτε"), ("~ῡ~ον", "~υ~ᾰτε"), ("~θῐ", "~τε"), ("~ον", "~ᾰτε"), ("ον~", "ᾰτε~"), ("~ς", "~τε"), ("~", "~τε")], rules {
        "" => [4 1375, 7 133, 6 19, 3 18, 1 4, 2 3, 0 2, 5 2],
        "ε" => [7 133],
        "ν" => [4 1375, 1 4, 2 3, 0 2, 5 2],
        "ῡξον" => [4 6, 2 2],
        "ψον" => [4 76, 1 3],
        "ς" => [6 19],
        "ῐ" => [3 18],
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
        "" => [0 1562],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_DU, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_DU, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1562],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_PL, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_ACT_3_PL, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ᾰντων"), ("~ῑ~ον", "~ι~ᾰντων"), ("~ῡ~ον", "~υ~ᾰντων"), ("~ηθῐ", "~ᾰντων"), ("~ωθῐ", "~οντων"), ("~ες", "~οντων"), ("~θῐ", "~ντων"), ("~ον", "~ᾰντων"), ("~ε", "~οντων"), ("~ς", "~ντων"), ("ο~", "ᾰ~των")], rules {
        "" => [7 1375, 8 134, 9 14, 3 9, 4 6, 5 5, 1 4, 2 3, 0 2, 6 2, 10 2],
        "ε" => [8 134],
        "ν" => [7 1375, 1 4, 2 3, 0 2, 10 2],
        "ῡξον" => [7 6, 2 2],
        "ψον" => [7 76, 1 3],
        "ς" => [9 14, 5 5],
        "χες" => [5 5],
        "ῐ" => [3 9, 4 6, 6 2],
        "ηθῐ" => [3 9],
        "ωθῐ" => [4 6],
    } listed {}, false, None),
    // AORIST_IMPERATIVE_MID_2_SG, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_MID_2_SG, [AORIST_IMPERATIVE_ACT_2_SG], [("~εσον", "~ου"), ("~ηθῐ", "~ω"), ("~ες", "~ου"), ("~θῐ", "~σαι"), ("~ον", "~αι"), ("ον~", "αι~"), ("~ε", "~ου"), ("~ς", "~υ")], rules {
        "" => [4 1250, 6 96, 2 13, 3 5, 7 4, 1 3, 0 2, 5 2],
        "ε" => [6 96],
        "ν" => [4 1250, 0 2, 5 2],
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
            "ἀμφιστησηθῐ", "ἀπᾰνᾰστηθῐ",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_DU, from PARTICIPLE_AOR_MID.
    relation!(AORIST_IMPERATIVE_MID_2_DU, [PARTICIPLE_AOR_MID], [("~ομενος", "~εσθον"), ("~μενος", "~σθον")], rules {
        "" => [1 1386, 0 131],
        "ομενος" => [0 131, 1 5],
        "ᾰμενος" => [1 1371],
    } listed {
        1 => [
            "δομενος", "προδομενος", "πᾰρᾰδομενος", "ἀντᾰποδομενος", "ἀποδομενος",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_PL, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_2_PL, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_SG, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_SG, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_DU, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_DU, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1517],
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
    // AORIST_IMPERATIVE_PASS_2_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_IMPERATIVE_PASS_2_SG, [AORIST_SUBJ_PASS_1_SG], [("~ῠφθω", "~υφθητῐ"), ("~ω", "~ηθῐ"), ("~ω", "~ητῐ")], rules {
        "" => [2 1139, 1 57, 0 2],
        "βω" => [1 2],
        "γω" => [1 9],
        "θω" => [2 1139, 1 12, 0 2],
        "εθω" => [2 14, 1 5],
        "ηθω" => [2 329],
        "οθω" => [1 4, 2 3],
        "σθω" => [2 316],
        "ῠφθω" => [2 5, 0 2],
        "λω" => [1 6],
        "νω" => [1 3],
        "πω" => [1 5],
        "ρω" => [1 5],
        "σω" => [1 2],
        "φω" => [1 9],
        "ῠω" => [1 4],
    } listed {
        1 => [
            "βλᾰβω", "δοθω", "προδοθω", "πᾰρᾰδοθω", "τεθω", "τρῐβω", "ἀμφιστᾰθω", "ἀντᾰποδοθω",
            "ἀπορηθησω", "ἀφεθω", "ἐκτεθω", "ἐπεντεθω",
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
    // AORIST_IMPERATIVE_PASS_3_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ητω")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_DU, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_DU, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ητων")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~εντων")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // PERFECT_IND_ACT_1_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IND_ACT_1_SG, [PERFECT_IND_ACT_2_DU], [("~τον", "~")], rules {
        "" => [0 1124],
    } listed {}, true, None),
    // PERFECT_IND_ACT_1_DU, from PERFECT_IND_ACT_1_PL. Few or no words have it: changed as PERFECT_IND_ACT_3_PL is into PERFECT_IND_ACT_3_DU.
    relation!(PERFECT_IND_ACT_1_DU, [PERFECT_IND_ACT_1_PL], [("~ᾱσῐ", "~ᾰτον")], rules {
        "" => [0 1126],
    } listed {}, true, Some((PERFECT_IND_ACT_3_PL, PERFECT_IND_ACT_3_DU))),
    // PERFECT_IND_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IND_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~ῠθᾰτον", "~υμεν"), ("~τον", "~μεν")], rules {
        "" => [1 1124, 0 2],
        "ῠθᾰτον" => [1 9, 0 2],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IND_ACT_2_SG, [PERFECT_IND_ACT_2_DU], [("~τον", "~ς")], rules {
        "" => [0 1124],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_DU, from AORIST_IND_ACT_3_SG.
    relation!(PERFECT_IND_ACT_2_DU, [AORIST_IND_ACT_3_SG], [("~νεκινδῡνευσε", "~γκεκινδῡνευκᾰτον"), ("~νεπολεμησε", "~μπεπολεμηκᾰτον"), ("~εβουλευσε", "~ῐβεβουλευκᾰτον"), ("~εκᾰλεσε", "~ᾰκεκληκᾰτον"), ("~εχωρησε", "~ᾰκεχωρηκᾰτον"), ("~ηγειρε", "~εγηγερκᾰτον"), ("~ηκουσε", "~ᾰκηκοᾰτον"), ("~ηνεγκε", "~ενηνοχᾰτον"), ("~εθηκε", "~ῐτεθεικᾰτον"), ("~ελῡσε", "~αλελῠκᾰτον"), ("~ελῡσε", "~ολελῠκᾰτον"), ("~ελῡσε", "~ᾰλελῠκᾰτον"), ("~ηρᾱσε", "~ερᾱκᾰτον"), ("~ωμοσε", "~ομωμοκᾰτον"), ("~γᾰγε", "~χᾰτον"), ("~ει~ε", "~ᾰ~κᾰτον"), ("~ειλε", "~ῃρηκᾰτον"), ("~ευσε", "~υηκᾰτον"), ("~ηλθε", "~εληλυθᾰτον"), ("~ηλθε", "~εληλῠθᾰτον"), ("~λεξε", "~ιλοχᾰτον"), ("~λᾰβε", "~ιληφᾰτον"), ("ἐ~ισε", "~δοικᾰτον"), ("ἐ~ῑνε", "κε~ῐκᾰτον"), ("ἐ~ῡσε", "κε~ῠκᾰτον"), ("ἐν~σε", "ἐνδ~κᾰτον"), ("~εβη", "~ᾰβεβηκᾰτον"), ("~εψε", "~οφᾰτον"), ("~ηκε", "~εικᾰτον"), ("~ηξε", "~ωγᾰτον"), ("~ησε", "~ᾰκᾰτον"), ("~ησε", "~ᾰτον"), ("~ιδε", "~ωρᾱκᾰτον"), ("~ιλε", "~λκᾰτον"), ("~υσε", "~ῠκᾰτον"), ("~ῡνε", "~ῠγκᾰτον"), ("ἐ~ξε", "δε~χᾰτον"), ("ἐ~ξε", "ε~χᾰτον"), ("ἐ~ξε", "κε~γᾰτον"), ("ἐ~ξε", "με~χᾰτον"), ("ἐ~ξε", "πε~γᾰτον"), ("ἐ~ξε", "πε~χᾰτον"), ("ἐ~ξε", "τε~χᾰτον"), ("ἐ~σε", "~κᾰτον"), ("ἐ~σε", "βε~κᾰτον"), ("ἐ~σε", "γε~κᾰτον"), ("ἐ~σε", "δε~κᾰτον"), ("ἐ~σε", "κε~κᾰτον"), ("ἐ~σε", "λε~κᾰτον"), ("ἐ~σε", "με~κᾰτον"), ("ἐ~σε", "νε~κᾰτον"), ("ἐ~σε", "πε~κᾰτον"), ("ἐ~σε", "σε~κᾰτον"), ("ἐ~σε", "τε~κᾰτον"), ("ἐ~ψε", "βε~φᾰτον"), ("ἐ~ψε", "κε~φᾰτον"), ("~ξε", "~κᾰτον"), ("~ξε", "~χᾰτον"), ("~πε", "~ρηκᾰτον"), ("~σε", "~κᾰτον"), ("~σε", "δε~κᾰτον"), ("~ψε", "~φᾰτον"), ("ἐ~ε", "δε~ᾰτον"), ("ἐ~ε", "κε~ᾰτον"), ("ἐ~ε", "τε~ᾰτον"), ("~ε", "~ηκᾰτον"), ("~ε", "~κᾰτον"), ("ἐ~", "βε~κᾰτον"), ("~", "~κᾰτον")], rules {
        "" => [59 289, 51 83, 47 67, 53 52, 48 45, 46 27, 49 25, 57 18, 44 14, 19 10, 65 10, 21 9, 50 9, 52 7, 66 7, 16 6, 56 6, 20 5, 28 5, 33 5, 45 5, 58 5, 61 5, 68 5, 7 4, 30 4, 36 4, 40 4, 43 4, 55 4, 3 3, 8 3, 11 3, 14 3, 15 3, 24 3, 26 3, 27 3, 31 3, 42 3, 64 3, 0 2, 1 2, 2 2, 4 2, 5 2, 6 2, 9 2, 10 2, 12 2, 13 2, 17 2, 18 2, 22 2, 23 2, 25 2, 29 2, 32 2, 34 2, 35 2, 37 2, 38 2, 39 2, 41 2, 54 2, 60 2, 62 2, 63 2, 67 2],
        "βε" => [21 9],
        "γε" => [14 3],
        "δε" => [32 2],
        "θε" => [19 10, 18 2],
        "κε" => [28 5, 7 4, 8 3, 62 1, 64 1],
        "γκε" => [7 4],
        "λε" => [16 6, 33 5, 15 1, 64 1],
        "γειλε" => [33 5],
        "νε" => [23 2, 35 2, 63 1],
        "ξε" => [57 18, 56 6, 20 5, 36 4, 40 4, 42 3, 29 2, 37 2, 38 2, 39 2, 41 2],
        "εξε" => [20 5, 41 1],
        "λᾰξε" => [57 5],
        "πε" => [58 5],
        "ρε" => [66 7, 5 2, 15 2, 65 2, 64 1],
        "ηρε" => [66 5],
        "σε" => [59 289, 51 83, 47 67, 53 52, 48 45, 46 27, 49 25, 44 14, 50 9, 52 7, 45 5, 30 4, 43 4, 3 3, 11 3, 24 3, 31 3, 0 2, 1 2, 2 2, 4 2, 6 2, 9 2, 10 2, 12 2, 13 2, 17 2, 22 2, 25 2, 34 2, 60 2, 62 1, 63 1],
        "εσε" => [3 3, 59 3, 51 1, 53 1],
        "ῳκησε" => [59 7],
        "εμησε" => [1 2, 51 1, 59 1],
        "ωρησε" => [53 3, 4 2, 59 2, 46 1, 47 1],
        "τησε" => [59 19, 30 4, 51 4, 53 3, 47 2, 48 2, 60 2, 49 1],
        "εισε" => [22 2, 59 2, 47 1, 51 1, 52 1],
        "οσε" => [13 2, 59 1],
        "υσε" => [51 13, 47 9, 59 9, 53 7, 48 6, 43 3, 46 3, 0 2, 2 2, 6 2, 17 2, 34 2, 49 2, 50 2, 44 1, 52 1],
        "κυσε" => [34 2],
        "κουσε" => [6 2],
        "ᾱσε" => [51 3, 12 2, 45 1, 46 1, 47 1, 53 1, 59 1],
        "ῡσε" => [59 6, 11 3, 24 3, 9 2, 10 2, 53 2, 25 1, 46 1, 47 1, 49 1],
        "χε" => [65 7],
        "ψε" => [61 5, 55 4, 27 3, 54 2],
        "η" => [26 3, 67 1, 68 1],
        "ω" => [68 4, 67 1],
    } listed {
        13 => [
            "ξῠνωμοσε", "σῠνωμοσε",
        ],
        20 => [
            "ἐξελεξε",
        ],
        46 => [
            "ἐδῐψησε",
        ],
        47 => [
            "ἐκρεμᾰσε",
        ],
        51 => [
            "ἐπεισε",
        ],
        59 => [
            "ἐζωσε", "ἐσπευσε", "ἐσπᾰσε", "ἐστρωσε",
        ],
        62 => [
            "ἐδωκε",
        ],
    }, false, None),
    // PERFECT_IND_ACT_2_PL, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_IND_ACT_2_PL, [PERFECT_IND_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 1126],
    } listed {}, true, None),
    // PERFECT_IND_ACT_3_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IND_ACT_3_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ε")], rules {
        "" => [0 1124],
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
        "" => [0 1126],
    } listed {}, true, None),
    // PERFECT_IND_MID_1_SG, from PERFECT_IND_MID_3_SG.
    relation!(PERFECT_IND_MID_1_SG, [PERFECT_IND_MID_3_SG], [("~κται", "~γμαι"), ("~κται", "~μαι"), ("~νται", "~σμαι"), ("~πται", "~μαι"), ("~πται", "~μμαι"), ("~ται", "~μαι")], rules {
        "" => [5 966, 0 102, 4 63, 2 25, 3 4, 1 2],
        "ηται" => [5 384],
        "κται" => [0 102, 1 2],
        "γκται" => [1 2],
        "νται" => [2 25],
        "πται" => [4 63, 3 4],
        "μπται" => [3 3],
        "σται" => [5 274],
        "υται" => [5 68],
        "ωται" => [5 84],
        "ῠται" => [5 26],
    } listed {}, true, None),
    // PERFECT_IND_MID_1_DU, from PERFECT_IND_MID_1_PL. Few or no words have it: changed as PERFECT_IND_MID_2_PL is into PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_1_DU, [PERFECT_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1166],
    } listed {}, true, Some((PERFECT_IND_MID_2_PL, PERFECT_IND_MID_2_DU))),
    // PERFECT_IND_MID_1_PL, from PERFECT_IND_MID_1_SG.
    relation!(PERFECT_IND_MID_1_PL, [PERFECT_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1166],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_SG, from PERFECT_SUBJ_ACT_1_SG.
    relation!(PERFECT_IND_MID_2_SG, [PERFECT_SUBJ_ACT_1_SG], [("~ᾰτηκω", "~ατησαι"), ("~οιπω", "~ειψαι"), ("~ομφω", "~εμψαι"), ("~γκω", "~νσαι"), ("~γκω", "~ψαι"), ("~εκω", "~ησαι"), ("~ηκω", "~εισαι"), ("~ηκω", "~ᾰσαι"), ("~ονω", "~ενησαι"), ("~οφω", "~αψαι"), ("~οφω", "~ᾰψαι"), ("~οχω", "~εξαι"), ("~οχω", "~εσαι"), ("~υφω", "~ῠσαι"), ("~ωκω", "~οσαι"), ("~ᾰφω", "~ησαι"), ("~ῡκω", "~ῠσαι"), ("~γω", "~ξαι"), ("~θω", "~σαι"), ("~κω", "~ξαι"), ("~κω", "~σαι"), ("~πω", "~ψαι"), ("~φω", "~ψαι"), ("~χω", "~ξαι"), ("~χω", "~σαι"), ("~ω", "~εσαι"), ("~ω", "~σαι")], rules {
        "" => [20 738, 23 35, 22 27, 8 14, 11 10, 17 5, 19 5, 3 4, 9 3, 14 3, 24 3, 0 2, 1 2, 2 2, 4 2, 5 2, 6 2, 7 2, 10 2, 12 2, 13 2, 15 2, 16 2, 18 2, 21 2, 25 2, 26 2],
        "γω" => [17 5],
        "θω" => [18 2],
        "κω" => [20 738, 19 5, 3 4, 14 3, 0 2, 4 2, 5 2, 6 2, 7 2, 16 2],
        "γκω" => [3 4, 4 2],
        "εκω" => [20 7, 5 2, 19 1],
        "βηκω" => [20 5, 7 2, 19 1],
        "θηκω" => [20 7, 6 2],
        "ᾰτηκω" => [0 2, 20 2],
        "ωκω" => [20 76, 14 3],
        "ῐκω" => [20 107],
        "ῡκω" => [20 15, 16 2],
        "νω" => [8 14, 26 1],
        "πω" => [1 2, 21 2, 26 1],
        "ρω" => [25 2],
        "φω" => [22 27, 9 3, 2 2, 10 2, 13 2, 15 2],
        "ηφω" => [22 12],
        "μφω" => [2 2],
        "οφω" => [9 3, 10 2, 22 1],
        "χω" => [23 35, 11 10, 24 3, 12 2],
        "οχω" => [11 10, 12 2, 23 1],
        "ᾰχω" => [23 9],
    } listed {
        14 => [
            "δεδωκω", "ἀντᾰποδεδωκω",
        ],
        19 => [
            "ἐξενηνεικω",
        ],
    }, false, None),
    // PERFECT_IND_MID_2_DU, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_DU, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~χθον"), ("~σο", "~θον"), ("~ψο", "~φθον"), ("~ο", "~θον")], rules {
        "" => [3 936, 0 106, 2 68, 1 55],
        "ξο" => [0 106],
        "σο" => [3 936, 1 55],
        "ησο" => [3 390],
        "λσο" => [1 11],
        "νσο" => [1 24],
        "ρσο" => [1 20],
        "υσο" => [3 79],
        "ωσο" => [3 93],
        "ᾰσο" => [3 103],
        "ῐσο" => [3 121],
        "ψο" => [2 68],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_PL, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_2_PL, [PERFECT_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1166],
    } listed {}, true, None),
    // PERFECT_IND_MID_3_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_3_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~κται"), ("~σο", "~ται"), ("~ψο", "~πται"), ("~ο", "~ται")], rules {
        "" => [1 717, 3 274, 0 106, 2 68],
        "ξο" => [0 106],
        "σο" => [1 717, 3 274],
        "ησο" => [1 384, 3 6],
        "πρησο" => [3 2],
        "λσο" => [1 11],
        "νσο" => [1 24],
        "ρσο" => [1 20],
        "υσο" => [1 68, 3 11],
        "ωσο" => [1 84, 3 9],
        "ϊσο" => [3 4],
        "ᾰσο" => [3 85, 1 18],
        "τᾰσο" => [1 10, 3 9],
        "ᾱσο" => [1 15],
        "ῐσο" => [3 116, 1 5],
        "κρῐσο" => [1 3],
        "ῡσο" => [1 19, 3 1],
        "ψο" => [2 68],
    } listed {
        1 => [
            "πεφᾰσο", "ἑστᾰσο",
        ],
        3 => [
            "δεδοξασο", "δῐᾰλελοιπσο", "εἱλκῠσο", "εὐηγγελισο", "κεκῠλῑσο", "μεμεθυσο", "πεπλησο",
            "πεπρησο", "ἐγνωσο", "ἐμπεπρησο", "ἐσχασο", "ἡρμοσο", "ᾐδεσο",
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
        "" => [6 662, 3 165, 12 94, 0 62, 8 54, 10 33, 2 32, 11 32, 1 12, 5 7, 4 4, 7 4, 9 3],
        "ξο" => [0 62, 2 32, 1 12],
        "λᾰξο" => [2 6, 1 1],
        "σο" => [6 662, 3 165, 12 94, 8 54, 5 7, 4 4, 7 4],
        "εσο" => [6 9, 12 8, 3 1],
        "ησο" => [6 384, 12 4, 3 1, 5 1],
        "ισο" => [6 16, 12 10, 3 3],
        "λσο" => [8 11],
        "νσο" => [8 23],
        "ρσο" => [8 20],
        "υσο" => [6 68, 12 9, 3 2],
        "ραυσο" => [12 3],
        "ωσο" => [6 84, 12 5, 5 4],
        "ᾰσο" => [3 56, 12 25, 6 18, 4 3, 5 1],
        "ρπᾰσο" => [4 3],
        "τᾰσο" => [6 10, 3 8, 12 1],
        "ῐᾰσο" => [3 11],
        "ᾱσο" => [6 15],
        "ῐσο" => [3 98, 12 17, 6 5, 4 1],
        "κρῐσο" => [6 3],
        "νῠσο" => [7 2],
        "ῡσο" => [6 19, 12 1],
        "ψο" => [10 33, 11 32, 9 3],
        "ληψο" => [11 9, 9 2],
    } listed {
        1 => [
            "δεδειξο", "δεδηξο", "πεπῐεξο", "τετεξο", "ἐξενηνειξο",
        ],
        2 => [
            "ἀπηυξο",
        ],
        3 => [
            "ἐμπεπρησο",
        ],
        6 => [
            "πεφᾰσο",
        ],
        7 => [
            "δῐᾰλελοιπσο",
        ],
        9 => [
            "τετρῐψο",
        ],
        11 => [
            "νενῐψο", "ἀμφῐκεκᾰλῠψο", "ἀποκεκαλυψο",
        ],
        12 => [
            "δεδοξασο", "εἱλκῠσο", "εὐηγγελισο", "κεκρεμᾰσο", "κεκῠλῑσο", "μεμεθυσο", "πεπλησο",
            "πεπρησο", "ἐγνωσο", "ἐστοχᾰσο", "ἐσχασο", "ἠρᾰσο", "ὑσο", "ᾐδεσο",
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
        "" => [0 1139],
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
        "" => [0 1126],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_1_DU, from PERFECT_SUBJ_ACT_1_SG. Few or no words have it: changed as PERFECT_SUBJ_ACT_2_SG is into PERFECT_SUBJ_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_DU, [PERFECT_SUBJ_ACT_1_SG], [("~ῃς", "~ητον")], rules {
        "" => [0 1126],
    } listed {}, true, Some((PERFECT_SUBJ_ACT_2_SG, PERFECT_SUBJ_ACT_2_DU))),
    // PERFECT_SUBJ_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ωμεν")], rules {
        "" => [0 1126],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ῃς")], rules {
        "" => [0 1126],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_DU, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_DU, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ητον")], rules {
        "" => [0 1124],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ητε")], rules {
        "" => [0 1126],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_3_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_3_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ῃ")], rules {
        "" => [0 1126],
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
        "" => [0 1125],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_1_SG, from PERFECT_IND_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_1_SG, [PERFECT_IND_MID_1_SG], [("~αι", "~ένος ὦ")], rules {
        "" => [0 1161],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_1_DU, from PERFECT_SUBJ_MID_1_SG. Few or no words have it: changed as PERFECT_SUBJ_MID_2_SG is into PERFECT_SUBJ_MID_2_DU.
    relation!(PERFECT_SUBJ_MID_1_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ᾖς", "~ω ἦτον")], rules {
        "" => [0 1165],
    } listed {}, true, Some((PERFECT_SUBJ_MID_2_SG, PERFECT_SUBJ_MID_2_DU))),
    // PERFECT_SUBJ_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ὦμεν"), ("~ς", "~ς")], rules {
        "" => [0 1165, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖς")], rules {
        "" => [1 1165, 0 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω ἦτον"), ("~ς", "~ς")], rules {
        "" => [0 1165, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ἦτε"), ("~ς", "~ς")], rules {
        "" => [0 1165, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖ")], rules {
        "" => [1 1165, 0 1],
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
        "" => [0 1165, 1 1],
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
        "" => [0 1138],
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
    // PERFECT_OPT_ACT_1_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_OPT_ACT_1_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~αιην"), ("~ᾰτον", "~οιμῐ")], rules {
        "" => [1 1124, 0 2],
        "τᾰτον" => [0 2, 1 1],
    } listed {
        0 => [
            "ἀμφεστᾰτον", "ἐγκᾰθεστᾰτον",
        ],
    }, true, None),
    // PERFECT_OPT_ACT_1_DU, from PERFECT_OPT_ACT_1_PL. Few or no words have it: changed as PERFECT_OPT_ACT_2_PL is into PERFECT_OPT_ACT_2_DU.
    relation!(PERFECT_OPT_ACT_1_DU, [PERFECT_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1126],
    } listed {}, true, Some((PERFECT_OPT_ACT_2_PL, PERFECT_OPT_ACT_2_DU))),
    // PERFECT_OPT_ACT_1_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_1_PL, [PERFECT_OPT_ACT_1_SG], [("~ην", "~μεν"), ("~ῐ", "~εν")], rules {
        "" => [1 1124, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1124],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_SG, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_SG, [PERFECT_OPT_ACT_1_SG], [("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [0 1124, 1 2],
        "ν" => [1 2],
        "ῐ" => [0 1124],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_DU, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_DU, [PERFECT_OPT_ACT_1_SG], [("~ην", "~τον"), ("~μῐ", "~τον")], rules {
        "" => [1 1124, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1124],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_PL, [PERFECT_OPT_ACT_1_SG], [("~ην", "~τε"), ("~μῐ", "~τε")], rules {
        "" => [1 1124, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1124],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_SG, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_SG, [PERFECT_OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 1124, 1 2],
        "ν" => [1 2],
        "ῐ" => [0 1124],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_DU, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_DU, [PERFECT_OPT_ACT_1_SG], [("~ην", "~την"), ("~μῐ", "~την")], rules {
        "" => [1 1123, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1123],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_PL, [PERFECT_OPT_ACT_1_SG], [("~ην", "~εν"), ("~μῐ", "~εν")], rules {
        "" => [1 1124, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1124],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴην")], rules {
        "" => [1 1165, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_DU, from PERFECT_OPT_MID_1_SG. Few or no words have it: changed as PERFECT_OPT_MID_2_SG is into PERFECT_OPT_MID_2_DU.
    relation!(PERFECT_OPT_MID_1_DU, [PERFECT_OPT_MID_1_SG], [("~ος εἴης", "~ω εἴητον")], rules {
        "" => [0 1165],
    } listed {}, true, Some((PERFECT_OPT_MID_2_SG, PERFECT_OPT_MID_2_DU))),
    // PERFECT_OPT_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴημεν"), ("~ς", "~ς")], rules {
        "" => [0 1165, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴης")], rules {
        "" => [1 1165, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἴητον"), ("~ς", "~ς")], rules {
        "" => [0 1165, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴητε"), ("~ς", "~ς")], rules {
        "" => [0 1165, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴη")], rules {
        "" => [1 1165, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἰήτην"), ("~ς", "~ς")], rules {
        "" => [0 1165, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴησᾰν"), ("~ς", "~ς")], rules {
        "" => [0 1165, 1 1],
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
        "" => [0 1138],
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
    // PERFECT_IMPERATIVE_ACT_2_DU, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IMPERATIVE_ACT_2_DU, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ετον"), ("~", "~")], rules {
        "" => [0 1122, 1 2],
        "τᾰτον" => [1 2, 0 1],
    } listed {
        1 => [
            "ἀμφεστᾰτον", "ἐγκᾰθεστᾰτον",
        ],
    }, true, None),
    // PERFECT_IMPERATIVE_ACT_2_PL, from PERFECT_IMPERATIVE_ACT_2_DU.
    relation!(PERFECT_IMPERATIVE_ACT_2_PL, [PERFECT_IMPERATIVE_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1126],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_SG, from PERFECT_IMPERATIVE_ACT_2_DU.
    relation!(PERFECT_IMPERATIVE_ACT_3_SG, [PERFECT_IMPERATIVE_ACT_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1126],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_DU, from PERFECT_IMPERATIVE_ACT_2_DU.
    relation!(PERFECT_IMPERATIVE_ACT_3_DU, [PERFECT_IMPERATIVE_ACT_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1126],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_3_PL, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰντων"), ("~ιμῐ", "~ντων")], rules {
        "" => [1 1123, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 1123],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_2_SG, from PERFECT_IND_MID_2_SG.
    relation!(PERFECT_IMPERATIVE_MID_2_SG, [PERFECT_IND_MID_2_SG], [("~αι", "~ο"), ("~εἶ", "~ἴσθῐ")], rules {
        "" => [0 1164, 1 1],
    } listed {}, true, None),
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
        "" => [0 1166],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_3_DU, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IMPERATIVE_MID_3_DU, [PERFECT_IND_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1166],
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
        false,
        None
    ),
    // PERFECT_IMPERATIVE_PASS_3_DU, from PERFECT_IMPERATIVE_MID_3_DU.
    relation!(
        PERFECT_IMPERATIVE_PASS_3_DU,
        [PERFECT_IMPERATIVE_MID_3_DU],
        [],
        none,
        false,
        None
    ),
    // PERFECT_IMPERATIVE_PASS_3_PL, from PERFECT_IMPERATIVE_MID_3_DU.
    relation!(
        PERFECT_IMPERATIVE_PASS_3_PL,
        [PERFECT_IMPERATIVE_MID_3_DU],
        [],
        none,
        false,
        None
    ),
    // PLUPERFECT_ACT_1_SG, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_ACT_1_SG, [PLUPERFECT_MID_2_SG], [("~ενησο", "~ονειν"), ("~α~σο", "~ᾰ~κειν"), ("~ειψο", "~οιπειν"), ("~αψο", "~οφειν"), ("~εξο", "~οχειν"), ("~νσο", "~γκειν"), ("~ξο", "~κειν"), ("~ξο", "~χειν"), ("~σο", "~ειν"), ("~σο", "~θειν"), ("~σο", "~ιν"), ("~σο", "~κειν"), ("~ψο", "~φειν"), ("~ο", "~ειν")], rules {
        "" => [11 536, 7 17, 12 17, 4 4, 0 3, 1 3, 2 3, 6 3, 3 2, 5 2, 8 2, 9 2, 10 2, 13 2],
        "ξο" => [7 17, 4 4, 6 3],
        "εξο" => [4 4],
        "σο" => [11 536, 0 3, 1 3, 5 2, 8 2, 9 2, 10 2, 13 2],
        "εσο" => [11 3, 10 2],
        "ελησο" => [11 3, 9 2, 13 1],
        "νησο" => [11 32, 0 3],
        "γενησο" => [0 3],
        "ατησο" => [1 2, 11 1],
        "νσο" => [5 2, 8 1],
        "ψο" => [12 17, 2 3, 3 2],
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
            "ἐπελελησο",
        ],
    }, false, None),
    // PLUPERFECT_ACT_1_DU, from PLUPERFECT_ACT_1_SG. Few or no words have it: changed as PLUPERFECT_ACT_2_SG is into PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_1_DU, [PLUPERFECT_ACT_1_SG], [("~ις", "~τον")], rules {
        "" => [0 712],
    } listed {}, true, Some((PLUPERFECT_ACT_2_SG, PLUPERFECT_ACT_2_DU))),
    // PLUPERFECT_ACT_1_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_1_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~μεν")], rules {
        "" => [0 712],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_SG, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_SG, [PLUPERFECT_ACT_1_SG], [("~ν", "~ς")], rules {
        "" => [0 712],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_DU, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_DU, [PLUPERFECT_ACT_1_SG], [("~ιν", "~τον")], rules {
        "" => [0 712],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~τε")], rules {
        "" => [0 712],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_SG, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_SG, [PLUPERFECT_ACT_1_SG], [("~ν", "~")], rules {
        "" => [0 712],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_DU, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_DU, [PLUPERFECT_ACT_1_SG], [("~ιν", "~την")], rules {
        "" => [0 712],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~σᾰν")], rules {
        "" => [0 712],
    } listed {}, true, None),
    // PLUPERFECT_MID_1_SG, from PLUPERFECT_MID_3_SG.
    relation!(PLUPERFECT_MID_1_SG, [PLUPERFECT_MID_3_SG], [("~κτο", "~γμην"), ("~ντο", "~σμην"), ("~πτο", "~μην"), ("~πτο", "~μμην"), ("~το", "~μην")], rules {
        "" => [4 649, 0 43, 3 36, 1 9, 2 4],
        "ητο" => [4 261],
        "κτο" => [0 43],
        "ντο" => [1 9],
        "πτο" => [3 36, 2 4],
        "στο" => [4 208],
        "υτο" => [4 34],
        "ωτο" => [4 60],
    } listed {
        2 => [
            "ἐπεφορπτο",
        ],
    }, true, None),
    // PLUPERFECT_MID_1_DU, from PLUPERFECT_MID_1_PL. Few or no words have it: changed as PLUPERFECT_MID_2_PL is into PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_1_DU, [PLUPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 741],
    } listed {}, true, Some((PLUPERFECT_MID_2_PL, PLUPERFECT_MID_2_DU))),
    // PLUPERFECT_MID_1_PL, from PLUPERFECT_MID_1_SG.
    relation!(PLUPERFECT_MID_1_PL, [PLUPERFECT_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 741],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PLUPERFECT_MID_2_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ᾰκεκλησο", "~εκεκλησο"), ("~αλελῠσο", "~ελελῠσο"), ("~ᾰλελῠσο", "~ελελῠσο"), ("δῐᾰ~", "δῐε~"), ("ἀπο~", "ἀπε~"), ("ἐπι~", "ἐπε~"), ("ἑπῐ~", "ἑπε~"), ("ὑπο~", "ὑπε~"), ("~τ~", "~ετ~"), ("κε~", "ἐ~"), ("με~", "ἐ~"), ("πε~", "ἐ~"), ("τε~", "ἐ~"), ("~", "~"), ("~", "ἐ‹~")], rules {
        "" => [14 341, 13 318, 11 5, 4 4, 3 3, 9 3, 12 3, 0 2, 1 2, 2 2, 5 2, 6 2, 7 2, 8 2, 10 2],
        "γησο" => [14 23, 13 8],
        "κλησο" => [0 2, 5 1, 14 1],
        "υσο" => [14 32, 13 3, 4 1, 6 1, 8 1],
        "ᾰσο" => [13 38, 14 23, 11 5, 9 3, 12 3, 10 2],
        "λῠσο" => [14 3, 1 2, 2 2, 3 1, 4 1, 6 1],
        "ηψο" => [13 9],
    } listed {
        1 => [
            "ἐξαναλελῠσο", "ἐπαναλελῠσο",
        ],
        8 => [
            "συντεθραυσο",
        ],
        13 => [
            "δῐειλεξο", "δῐᾰκεχῠσο", "δῐῃρησο", "εἰλεξο", "εἱλκῠσο", "εἱσο", "εὐηγγελισο",
            "ηττικῐσο", "ηὐξησο", "κεκρεμᾰσο", "κεκᾰλῠψο", "κεκῠλῑσο", "κᾰθεωρᾱσο", "παρεωρᾱσο",
            "πεπᾰσο", "περῐεστησο", "πᾰρᾰτεθεισο", "πᾰρῃτησο", "συγκεκρῠσο", "τετρησο", "ἀλᾰλησο",
            "ἀμφῐκεκᾰλῠψο", "ἀνεῳξο", "ἀπηγχονησο", "ἀρηροσο", "ἀφεισο", "ἐγνωσο", "ἐδηδοσο",
            "ἐζευξο", "ἐκκεκρῠσο", "ἐξηρανσο", "ἐξηρτησο", "ἐξηφᾰνῐσο", "ἐρξο", "ἐσκᾰψο",
            "ἐστηρῐξο", "ἐστρωσο", "ἐστᾰλσο", "ἐστᾰξο", "ἐσχασο", "ἐφωρμησο", "ἐωχρῐησο", "ἠκροασο",
            "ἠλπῐσο", "ἠρεισο", "ἠριθμησο", "ἠρυθρανσο", "ἡσσησο", "ὀρωρεσο", "ὑπεσχησο", "ὑφᾰνσο",
            "ὑφῃρησο", "ὠμορξο", "ὠργησο", "ὡρμησο", "ᾐδεσο",
        ],
        14 => [
            "κεκαθαρσο", "κεκλεψο", "κεκνησο", "κεκρᾰτῡνσο", "κεκρῐσο", "κεκτησο", "κεκᾰσο",
            "κεχρησο", "κεχῠσο", "μεμνησο", "μεμῐξο", "μεμῡσο", "πεπηξο", "πεπλησο", "πεπᾰσο",
            "πεπῠσο", "τεθεισο", "τεθῡμησο", "τετεξο", "τετευξο", "τετρῐψο", "τετῠψο", "ἀσπᾰσο",
        ],
    }, true, None),
    // PLUPERFECT_MID_2_DU, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_2_DU, [PLUPERFECT_MID_2_SG], [("~ξο", "~χθον"), ("~σο", "~θον"), ("~ψο", "~φθον"), ("~ο", "~θον")], rules {
        "" => [3 635, 0 43, 2 40, 1 22],
        "ξο" => [0 43],
        "σο" => [3 635, 1 22],
        "ησο" => [3 265],
        "λσο" => [1 4],
        "νσο" => [1 8],
        "ρσο" => [1 10],
        "ῐσο" => [3 108],
        "ψο" => [2 40],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_PL, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_2_PL, [PLUPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 741],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_SG, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_SG, [PLUPERFECT_MID_2_SG], [("~ξο", "~κτο"), ("~σο", "~το"), ("~ψο", "~πτο"), ("~ο", "~το")], rules {
        "" => [1 449, 3 208, 0 43, 2 40],
        "ξο" => [0 43],
        "σο" => [1 449, 3 208],
        "ησο" => [1 261, 3 4],
        "λησο" => [1 24, 3 4],
        "ρσο" => [1 10],
        "ευσο" => [1 29, 3 2],
        "ωσο" => [1 60, 3 2],
        "ᾰσο" => [3 67, 1 8],
        "ῐσο" => [3 105, 1 3],
        "ψο" => [2 40],
    } listed {
        1 => [
            "ἐκεκρῐσο", "ἐρρᾰσο", "ἐσπᾰσο",
        ],
        3 => [
            "εἱλκῠσο", "εὐηγγελισο", "κεκῠλῑσο", "περιεκεκλεισο", "συνετεθραυσο", "ἀπετεθραυσο",
            "ἐγνωσο", "ἐδεδοξασο", "ἐλελησο", "ἐπεπλησο", "ἐπεπῠσο", "ἐσχασο", "ἠνῠσο", "ὀμωμοσο",
            "ᾐδεσο",
        ],
    }, true, None),
    // PLUPERFECT_MID_3_DU, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_3_DU, [PLUPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 741],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_PL, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_PL, [PLUPERFECT_MID_2_SG], [("~ξο", "~γᾰτο"), ("~ξο", "~κᾰτο"), ("~ξο", "~χᾰτο"), ("~σο", "~δᾰτο"), ("~σο", "~ζᾰτο"), ("~σο", "~θᾰτο"), ("~σο", "~ντο"), ("~σο", "~τᾰτο"), ("~σο", "~ᾰτο"), ("~ψο", "~βᾰτο"), ("~ψο", "~πᾰτο"), ("~ψο", "~φᾰτο"), ("~ο", "~ᾰτο")], rules {
        "" => [6 427, 3 157, 12 45, 8 22, 0 18, 10 18, 11 18, 2 17, 1 8, 9 4, 4 2, 5 2, 7 2],
        "ξο" => [0 18, 2 17, 1 8],
        "σο" => [6 427, 3 157, 12 45, 8 22, 4 2, 5 2, 7 2],
        "εσο" => [6 5, 12 4],
        "ησο" => [6 261, 5 2, 12 2],
        "λελησο" => [5 2, 12 1],
        "ισο" => [6 7, 12 5, 3 1],
        "λσο" => [8 4],
        "νσο" => [8 8],
        "ρσο" => [8 10],
        "υσο" => [6 34, 12 6, 3 1],
        "ωσο" => [6 60, 12 2],
        "ᾰσο" => [3 55, 12 10, 6 8, 4 2],
        "ρπᾰσο" => [4 2],
        "ῐσο" => [3 96, 12 9, 6 3],
        "ῠσο" => [6 21, 7 2, 12 2, 3 1],
        "ῡσο" => [6 9],
        "ψο" => [10 18, 11 18, 9 4],
    } listed {
        1 => [
            "διεβεβληξο", "ἐδεδειξο", "ἐδεδηξο", "ἐκεκαρξο", "ἐτετεξο",
        ],
        2 => [
            "ἀνεῳξο", "ἀπηυξο", "ἐρξο", "ἐτετευξο",
        ],
        4 => [
            "ἡρπᾰσο",
        ],
        5 => [
            "ἐλελησο",
        ],
        6 => [
            "ἐκεκρῐσο", "ἐρρᾰσο", "ἐσπᾰσο",
        ],
        7 => [
            "ἠνῠσο",
        ],
        9 => [
            "ἐπεφορψο", "ἐτετρῐψο", "ὑπειληψο",
        ],
        10 => [
            "ἐτετῠψο",
        ],
        11 => [
            "κεκᾰλῠψο", "προσειληψο", "ἀμφῐκεκᾰλῠψο", "ἀπεκεκαλυψο", "ἐπειληψο", "ἐσκᾰψο",
            "ἐτετῠψο",
        ],
        12 => [
            "εμεμερῐσο", "εἱλκῠσο", "εὐηγγελισο", "κεκρεμᾰσο", "κεκῠλῑσο", "πεπᾰσο",
            "περιεκεκλεισο", "συνετεθραυσο", "ἀπετεθραυσο", "ἐγνωσο", "ἐδεδοξασο", "ἐπεπλησο",
            "ἐπεπῠσο", "ἐστοχᾰσο", "ἐσχασο", "ἠλπῐσο", "ἠνᾰγκᾰσο", "ὀμωμοσο", "ᾐδεσο",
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
        "" => [0 729],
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
    relation!(FUTURE_PERFECT_IND_MID_1_SG, [PERFECT_IND_MID_2_SG], [("~ᾰσαι", "~ηξομαι"), ("~ῠσαι", "~υφομαι"), ("~ῠσαι", "~ῡσομαι"), ("~αι", "~ομαι")], rules {
        "" => [3 43, 2 8, 0 5, 1 2],
        "ησαι" => [3 23],
        "ᾰσαι" => [0 5, 3 3],
        "ῠσαι" => [2 8, 1 2],
    } listed {
        1 => [
            "συγκεκρῠσαι", "ἐκκεκρῠσαι",
        ],
        3 => [
            "πεπᾰσαι",
        ],
    }, true, None),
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
        "" => [0 73],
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
        "" => [0 73],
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
    relation!(INFINITIVE_PRES_ACT, [IND_ACT_3_SG], [("~εισῐ", "~ῐεναι"), ("~οιδε", "~ειδεναι"), ("~ησῐ", "~εναι"), ("~ησῐ", "~ᾰναι"), ("~στι", "~ιναι"), ("~στῐ", "~ιναι"), ("~ωσῐ", "~οναι"), ("~ῡσῐ", "~ῠναι"), ("~ει", "~ην"), ("~ι", "~υν"), ("~ᾳ", "~ᾱν"), ("~ῃ", "~ην"), ("~", "~ν")], rules {
        "" => [12 1523, 10 118, 9 100, 7 36, 3 26, 2 19, 11 8, 0 5, 5 4, 6 4, 8 4, 4 3, 1 2],
        "ε" => [1 2],
        "ι" => [12 1523, 9 100, 8 4, 4 3],
        "ει" => [12 1523, 8 4],
        "γρει" => [8 2, 12 1],
        "οι" => [9 100],
        "τι" => [4 3],
        "ᾳ" => [10 118],
        "ῃ" => [11 8],
        "ῐ" => [7 36, 3 26, 2 19, 0 5, 5 4, 6 4],
        "σῐ" => [7 36, 3 26, 2 19, 0 5, 6 4],
        "ησῐ" => [3 26, 2 19],
        "θησῐ" => [2 9],
        "τησῐ" => [3 21],
        "ῑησῐ" => [2 7],
        "ισῐ" => [0 5],
        "ωσῐ" => [6 4],
        "ῡσῐ" => [7 36],
        "τῐ" => [5 4],
    } listed {
        1 => [
            "ξῠνοιδε", "προοιδε",
        ],
        2 => [
            "ἱησῐ",
        ],
        8 => [
            "λᾰτρειει",
        ],
    }, true, None),
    // INFINITIVE_PRES_MID, from IND_MID_2_DU.
    relation!(INFINITIVE_PRES_MID, [IND_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1813],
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
    // INFINITIVE_FUT_ACT, from FUTURE_IND_ACT_3_SG.
    relation!(INFINITIVE_FUT_ACT, [FUTURE_IND_ACT_3_SG], [("~ᾳ", "~ᾱν"), ("~", "~ν")], rules {
        "" => [1 1366, 0 2],
        "ι" => [1 1366],
        "ᾳ" => [0 2],
    } listed {
        0 => [
            "σκῐᾳ",
        ],
    }, true, None),
    // INFINITIVE_FUT_MID, from FUTURE_IND_MID_2_DU.
    relation!(INFINITIVE_FUT_MID, [FUTURE_IND_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // INFINITIVE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(INFINITIVE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθαι")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // INFINITIVE_AOR_ACT, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(INFINITIVE_AOR_ACT, [AORIST_IMPERATIVE_ACT_2_SG], [("~α~ον", "~ᾱ~αι"), ("~ι~ον", "~ῑ~αι"), ("~υ~ον", "~ῡ~αι"), ("~θῐ", "~ναι"), ("~ον", "~αι"), ("ον~", "αι~"), ("~ς", "~ιν"), ("~ς", "~ιναι"), ("~ς", "~υναι"), ("~", "~ιν")], rules {
        "" => [4 1349, 9 133, 0 19, 3 17, 1 10, 7 10, 2 5, 6 5, 8 4, 5 2],
        "ε" => [9 133],
        "ν" => [4 1349, 0 19, 1 10, 2 5, 5 2],
        "νον" => [4 69, 0 6],
        "ανον" => [0 6],
        "αξον" => [0 2],
        "αρον" => [0 2],
        "ασον" => [0 5],
        "ησον" => [4 411],
        "ισον" => [4 14, 1 9],
        "κυσον" => [2 2],
        "αψον" => [0 2],
        "υψον" => [2 2],
        "ς" => [7 10, 6 5, 8 4],
        "ες" => [7 10, 6 5],
        "χες" => [6 5],
        "ος" => [8 4],
        "ῐ" => [3 17],
    } listed {
        1 => [
            "καθισον",
        ],
    }, true, None),
    // INFINITIVE_AOR_MID, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(INFINITIVE_AOR_MID, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1517],
    } listed {}, true, None),
    // INFINITIVE_AOR_PASS, from AORIST_SUBJ_PASS_1_SG.
    relation!(INFINITIVE_AOR_PASS, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ηναι")], rules {
        "" => [0 1200],
    } listed {}, true, None),
    // INFINITIVE_PERF_ACT, from PERFECT_IMPERATIVE_ACT_2_DU.
    relation!(INFINITIVE_PERF_ACT, [PERFECT_IMPERATIVE_ACT_2_DU], [("~τον", "~ναι")], rules {
        "" => [0 1125],
    } listed {}, true, None),
    // INFINITIVE_PERF_MID, from PERFECT_IND_MID_2_DU.
    relation!(INFINITIVE_PERF_MID, [PERFECT_IND_MID_2_DU], [("~ισθον", "~ῑσθαι"), ("~α~ον", "~ᾱ~αι"), ("~υ~ον", "~ῡ~αι"), ("~ον", "~αι")], rules {
        "" => [3 1086, 1 21, 0 7, 2 4],
        "νθον" => [3 20, 1 4],
        "ανθον" => [1 4, 3 1],
        "αρθον" => [1 3],
        "ασθον" => [1 8],
        "ησθον" => [3 377],
        "ισθον" => [3 21, 0 7],
        "αφθον" => [1 3],
    } listed {
        0 => [
            "εὐηγγελισθον",
        ],
        2 => [
            "μεμεθυσθον", "ἀποκεκαλυφθον", "ἐκκεχυσθον",
        ],
        3 => [
            "μεμιανθον",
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
        "" => [0 73],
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
    relation!(PARTICIPLE_PRES_ACT, [IND_ACT_1_SG], [("~ειμι", "~ων"), ("~ειμι", "~ῐων"), ("~οιδᾰ", "~ειδως"), ("~ημῐ", "~εις"), ("~ημῐ", "~ᾱς"), ("~ωμῐ", "~ους"), ("~μῐ", "~ς"), ("~", "~ν")], rules {
        "" => [7 1753, 6 36, 4 27, 3 19, 0 5, 1 4, 5 4, 2 2],
        "ι" => [0 5, 1 4],
        "ω" => [7 1753],
        "ᾰ" => [2 2],
        "ῐ" => [6 36, 4 27, 3 19, 5 4],
        "ημῐ" => [4 27, 3 19],
        "θημῐ" => [3 9],
        "τημῐ" => [4 21],
        "ῑημῐ" => [3 7],
        "ωμῐ" => [5 4],
        "ῡμῐ" => [6 36],
    } listed {}, true, None),
    // PARTICIPLE_PRES_MID, from IND_MID_1_SG.
    relation!(PARTICIPLE_PRES_MID, [IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1813],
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
        "" => [0 1369],
    } listed {}, true, None),
    // PARTICIPLE_FUT_MID, from FUTURE_IND_MID_1_SG.
    relation!(PARTICIPLE_FUT_MID, [FUTURE_IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1524],
    } listed {}, true, None),
    // PARTICIPLE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(PARTICIPLE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1058],
    } listed {}, true, None),
    // PARTICIPLE_AOR_ACT, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(PARTICIPLE_AOR_ACT, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ᾱς"), ("~ῑ~ον", "~ι~ᾱς"), ("~ῡ~ον", "~υ~ᾱς"), ("~ηθῐ", "~ᾱς"), ("~ωθῐ", "~ους"), ("~ες", "~ων"), ("~θῐ", "~ς"), ("~ον", "~ᾱς"), ("ον~", "ᾱς~"), ("~ε", "~ων"), ("~ς", "~ις"), ("~ς", "~υς")], rules {
        "" => [7 1375, 9 134, 10 11, 3 9, 4 6, 5 5, 1 4, 11 4, 2 3, 0 2, 6 2, 8 2],
        "ε" => [9 134],
        "ν" => [7 1375, 1 4, 2 3, 0 2, 8 2],
        "ῡξον" => [7 6, 2 2],
        "ψον" => [7 76, 1 3],
        "ς" => [10 11, 5 5, 11 4],
        "ες" => [10 11, 5 5],
        "χες" => [5 5],
        "ος" => [11 4],
        "ῐ" => [3 9, 4 6, 6 2],
        "ηθῐ" => [3 9],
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
    // PARTICIPLE_AOR_MID, from AORIST_IMPERATIVE_ACT_3_PL.
    relation!(PARTICIPLE_AOR_MID, [AORIST_IMPERATIVE_ACT_3_PL], [("~εσᾰντων", "~ομενος"), ("~ᾰντων", "~ησᾰμενος"), ("~ντων", "~μενος")], rules {
        "" => [2 1372, 1 3, 0 2],
        "βᾰντων" => [1 3, 2 1],
    } listed {
        0 => [
            "λεσᾰντων", "ὀλεσᾰντων",
        ],
    }, true, None),
    // PARTICIPLE_AOR_PASS, from AORIST_SUBJ_PASS_1_SG.
    relation!(PARTICIPLE_AOR_PASS, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~εις")], rules {
        "" => [0 1199],
    } listed {}, true, None),
    // PARTICIPLE_PERF_ACT, from PERFECT_IND_ACT_2_DU.
    relation!(PARTICIPLE_PERF_ACT, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ως")], rules {
        "" => [0 1126],
    } listed {}, true, None),
    // PARTICIPLE_PERF_MID, from PERFECT_IND_MID_1_SG.
    relation!(PARTICIPLE_PERF_MID, [PERFECT_IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1117],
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
        "" => [0 73],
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
