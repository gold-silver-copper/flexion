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
        "" => [0 1527],
    } listed {}, true, Some((IND_ACT_2_PL, IND_ACT_2_DU))),
    // IND_ACT_1_PL, from INFINITIVE_PRES_ACT.
    relation!(IND_ACT_1_PL, [INFINITIVE_PRES_ACT], [("~εναι", "~μεν"), ("~ειν", "~ομεν"), ("~ειν", "~ουμεν"), ("~ναι", "~μεν"), ("~ην", "~ωμεν"), ("~ιν", "~ομεν"), ("~ᾱν", "~ωμεν"), ("~ν", "~μεν")], rules {
        "" => [1 913, 2 328, 6 103, 7 95, 3 57, 5 10, 4 8, 0 5],
        "ι" => [3 57, 0 5],
        "εναι" => [0 5, 3 5],
        "ν" => [1 913, 2 328, 6 103, 7 95, 5 10, 4 8],
        "ην" => [4 8],
        "ιν" => [1 913, 2 328, 5 10],
        "γειν" => [2 39, 1 28],
        "εγειν" => [1 7],
        "ογειν" => [2 11],
        "ζειν" => [1 250, 5 1],
        "οιειν" => [2 7],
        "σκειν" => [1 27, 2 1],
        "λειν" => [2 31, 1 27, 5 2],
        "λλειν" => [1 20],
        "ᾰλειν" => [2 10],
        "μειν" => [2 24, 1 5],
        "ινειν" => [1 49, 2 2],
        "ονειν" => [2 17],
        "ῡνειν" => [1 22],
        "οειν" => [2 7, 1 2],
        "οπειν" => [2 8],
        "ρειν" => [2 50, 1 32, 5 1],
        "φερειν" => [1 8],
        "ορειν" => [2 16],
        "σειν" => [1 50, 2 4],
        "τειν" => [1 51, 2 36],
        "ετειν" => [2 8],
        "πτειν" => [1 33],
        "στειν" => [2 8],
        "ττειν" => [1 17],
        "υειν" => [1 100],
        "ῡειν" => [1 19],
        "υν" => [7 95],
        "ᾱν" => [6 103],
    } listed {
        0 => [
            "προϊεναι", "ἀπῐεναι", "ἐξῐεναι",
        ],
        1 => [
            "δῃοειν",
        ],
        2 => [
            "ἱνειν",
        ],
        5 => [
            "δῐαρρειν", "ζειν", "θωειν", "μωλειν", "νειν", "ξειν", "πλειν", "πνειν", "χειν", "ῥειν",
        ],
    }, true, None),
    // IND_ACT_2_SG, from IND_ACT_3_SG.
    relation!(IND_ACT_2_SG, [IND_ACT_3_SG], [("~σῐ", "~"), ("~σῐ", "~ς"), ("~", "~ρ"), ("~", "~ς")], rules {
        "" => [3 1461, 1 56, 0 5, 2 2],
        "ι" => [3 1350, 2 2],
        "ᾳ" => [3 103],
        "ῐ" => [1 56, 0 5],
        "ησῐ" => [1 27],
        "ισῐ" => [0 5],
        "ῡσῐ" => [1 28],
    } listed {
        2 => [
            "λᾰτρειει",
        ],
    }, true, None),
    // IND_ACT_2_DU, from INFINITIVE_PRES_ACT.
    relation!(IND_ACT_2_DU, [INFINITIVE_PRES_ACT], [("~εναι", "~τον"), ("~ναι", "~τον"), ("~ην", "~ετον"), ("~ιν", "~τον"), ("~ν", "~τον")], rules {
        "" => [3 913, 4 547, 1 57, 0 5, 2 2],
        "ι" => [1 57, 0 5],
        "εναι" => [0 5, 1 5],
        "ν" => [3 913, 4 547, 2 2],
        "ην" => [4 10, 2 2],
        "ιν" => [3 913, 4 338],
        "γειν" => [4 39, 3 28],
        "εγειν" => [3 7],
        "ογειν" => [4 11],
        "ζειν" => [3 250, 4 1],
        "οιειν" => [4 7],
        "σκειν" => [3 27, 4 1],
        "λειν" => [4 33, 3 27],
        "λλειν" => [3 20],
        "ᾰλειν" => [4 10],
        "μειν" => [4 24, 3 5],
        "ινειν" => [3 49, 4 2],
        "ονειν" => [4 17],
        "ῡνειν" => [3 22],
        "οειν" => [4 7, 3 2],
        "οπειν" => [4 8],
        "ρειν" => [4 51, 3 33],
        "φερειν" => [3 8],
        "ορειν" => [4 16],
        "σειν" => [3 50, 4 4],
        "ετειν" => [4 8],
        "πτειν" => [3 33],
        "στειν" => [4 8],
        "ττειν" => [3 17],
        "ᾰτειν" => [4 5],
        "υειν" => [3 100],
        "ῡειν" => [3 19],
        "υν" => [4 95],
        "ᾱν" => [4 103],
    } listed {
        0 => [
            "προϊεναι", "ἀπῐεναι", "ἐξῐεναι",
        ],
        2 => [
            "θναισκην", "λᾰτρειην",
        ],
        3 => [
            "δῃοειν", "φᾱρειν",
        ],
        4 => [
            "ζειν", "θωειν", "νειν", "ξειν", "πνειν", "χειν", "ῥειν",
        ],
    }, true, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1527],
    } listed {}, true, None),
    // IND_ACT_3_SG, from SUBJ_ACT_3_SG.
    relation!(IND_ACT_3_SG, [SUBJ_ACT_3_SG], [("~ῐῃ", "~εισῐ"), ("~ῠῃ", "~ῡσῐ"), ("~ῃ", "~ει"), ("~ῃ", "~ησῐ"), ("~ῃ", "~ι"), ("~", "~")], rules {
        "" => [2 1249, 5 206, 1 28, 3 27, 4 9, 0 3],
        "ι" => [5 95],
        "οι" => [5 95],
        "ᾳ" => [5 103],
        "ῃ" => [2 1249, 1 28, 3 27, 4 9, 5 8, 0 3],
        "γῃ" => [2 67],
        "εῃ" => [2 17, 4 9],
        "ζῃ" => [2 250, 5 3],
        "θῃ" => [2 35, 3 4],
        "ῐθῃ" => [3 4],
        "κῃ" => [2 58],
        "πῃ" => [2 39],
        "σῃ" => [2 54],
        "τῃ" => [2 87, 3 17],
        "πτῃ" => [2 33],
        "στῃ" => [3 17, 2 8],
        "υῃ" => [2 100],
        "χῃ" => [2 47],
        "ψῃ" => [2 3, 5 2],
        "ῐῃ" => [2 5, 0 3],
        "ῠῃ" => [1 28, 2 17],
        "νῠῃ" => [1 27, 2 5],
    } listed {
        1 => [
            "ὀμνῠῃ",
        ],
        2 => [
            "ὀμνῠῃ",
        ],
        3 => [
            "ἱῃ",
        ],
        5 => [
            "χρῃ",
        ],
    }, true, None),
    // IND_ACT_3_DU, from IND_ACT_2_DU.
    relation!(IND_ACT_3_DU, [IND_ACT_2_DU], [], none, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~ις", "~ᾱσῐ"), ("~ων", "~οντῐ"), ("~ων", "~ουσῐ"), ("~ων", "~ᾱσῐ"), ("~ῡς", "~ῠᾱσῐ"), ("~ν", "~σῐ"), ("~ς", "~σῐ")], rules {
        "" => [2 1346, 5 110, 4 28, 6 22, 0 4, 3 4, 1 3],
        "ν" => [2 1346, 5 110, 3 4, 1 3],
        "ζων" => [2 250, 5 4],
        "θων" => [2 37],
        "μων" => [2 36, 5 10],
        "σσων" => [2 52],
        "υων" => [2 100],
        "ῐων" => [2 9, 5 8, 3 3],
        "ς" => [4 28, 6 22, 0 4],
        "ις" => [0 4],
        "ᾱς" => [6 22],
        "ῡς" => [4 28],
    } listed {
        2 => [
            "ἱνων",
        ],
        3 => [
            "κᾰτῐων", "προϊων", "ἀπῐων", "ἐξῐων",
        ],
        5 => [
            "ἱνων", "ὠχρῐων",
        ],
    }, true, None),
    // IND_MID_1_SG, from PRESENT_IMPERATIVE_ACT_3_PL.
    relation!(IND_MID_1_SG, [PRESENT_IMPERATIVE_ACT_3_PL], [("~ντων", "~μαι"), ("~ντω", "~μαι")], rules {
        "" => [0 1385, 1 1],
    } listed {}, true, None),
    // IND_MID_1_DU, from IND_MID_1_SG. Few or no words have it: changed as IND_MID_3_SG is into IND_MID_3_DU.
    relation!(IND_MID_1_DU, [IND_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1562],
    } listed {}, true, Some((IND_MID_3_SG, IND_MID_3_DU))),
    // IND_MID_1_PL, from IND_MID_1_SG.
    relation!(IND_MID_1_PL, [IND_MID_1_SG], [("~αι", "~εθα"), ("~αι", "~εθᾰ")], rules {
        "" => [1 1560, 0 2],
        "ιμαι" => [0 2],
    } listed {
        0 => [
            "κειμαι",
        ],
    }, true, None),
    // IND_MID_2_SG, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(IND_MID_2_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~ῑ~ε", "~ι~ῃ"), ("~ῡ~ε", "~υ~ῃ"), ("~ει", "~ῃ"), ("~ε", "~ῃ"), ("~η", "~ᾰσαι"), ("~η", "~ῃ"), ("~ι", "~σαι"), ("~ι", "~ῃ"), ("~υ", "~ι"), ("~ᾱ", "~ᾳ"), ("~ῡ", "~ῠσαι"), ("~", "~"), ("~", "~αι")], rules {
        "" => [3 803, 11 301, 9 94, 8 91, 10 28, 4 22, 12 17, 7 7, 1 5, 6 5, 5 3, 0 2, 2 2],
        "ε" => [3 803, 12 17, 1 5, 0 2],
        "δδε" => [12 2],
        "ῐζε" => [3 112],
        "ῡζε" => [1 3],
        "ιε" => [3 12, 12 3],
        "η" => [4 22, 5 3],
        "τη" => [4 17],
        "ι" => [11 301, 7 7, 6 5, 2 2],
        "θει" => [11 13, 6 4],
        "ῐθει" => [6 4],
        "υ" => [8 91],
        "ου" => [8 91],
        "ᾱ" => [9 94],
        "ῡ" => [10 28],
        "νῡ" => [10 27],
    } listed {
        0 => [
            "σπῑζε", "στῑλβε",
        ],
        1 => [
            "βρῡχε", "σκῡλλε",
        ],
        5 => [
            "χρη",
        ],
        6 => [
            "ἱει",
        ],
        7 => [
            "δῐαρρει", "ζει", "ξει", "πλει", "πνει", "χει", "ῥει",
        ],
        12 => [
            "λᾰτρειε", "σᾱμαινε", "φᾱρε",
        ],
    }, true, None),
    // IND_MID_2_DU, from IND_ACT_2_DU.
    relation!(IND_MID_2_DU, [IND_ACT_2_DU], [("~τον", "~σθον")], rules {
        "" => [0 1385],
    } listed {}, true, None),
    // IND_MID_2_PL, from IND_MID_2_DU.
    relation!(IND_MID_2_PL, [IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1562],
    } listed {}, true, None),
    // IND_MID_3_SG, from IND_MID_2_DU.
    relation!(IND_MID_3_SG, [IND_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1562],
    } listed {}, true, None),
    // IND_MID_3_DU, from IND_MID_2_DU.
    relation!(IND_MID_3_DU, [IND_MID_2_DU], [], none, true, None),
    // IND_MID_3_PL, from IND_MID_1_SG.
    relation!(IND_MID_3_PL, [IND_MID_1_SG], [("~μαι", "~νται")], rules {
        "" => [0 1561],
    } listed {}, true, None),
    // IND_PASS_1_SG, from IND_MID_1_SG.
    relation!(IND_PASS_1_SG, [IND_MID_1_SG], [], none, true, None),
    // IND_PASS_1_DU, from IND_PASS_1_SG. Few or no words have it: changed as IND_PASS_3_SG is into IND_PASS_3_DU.
    relation!(IND_PASS_1_DU, [IND_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1497],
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
    relation!(SUBJ_ACT_1_SG, [IND_ACT_1_SG], [], none, false, None),
    // SUBJ_ACT_1_DU, from SUBJ_ACT_1_PL. Few or no words have it: changed as SUBJ_ACT_2_PL is into SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_1_DU, [SUBJ_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1527],
    } listed {}, true, Some((SUBJ_ACT_2_PL, SUBJ_ACT_2_DU))),
    // SUBJ_ACT_1_PL, from PARTICIPLE_PRES_ACT.
    relation!(SUBJ_ACT_1_PL, [PARTICIPLE_PRES_ACT], [("~εις", "~ωμεν"), ("~ους", "~ωμεν"), ("~ᾱς", "~ωμεν"), ("~ῡς", "~ῠωμεν"), ("~ν", "~μεν"), ("~ν", "~μερ"), ("~ν", "~μες")], rules {
        "" => [4 1463, 3 28, 2 23, 0 5, 5 2, 6 2, 1 1],
        "ν" => [4 1463, 5 2, 6 2],
        "ς" => [3 28, 2 23, 0 5, 1 1],
        "ις" => [0 5],
        "ᾱς" => [2 23],
        "ῡς" => [3 28],
    } listed {}, true, None),
    // SUBJ_ACT_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_ACT_2_SG, [SUBJ_ACT_3_SG], [("~", "~ρ"), ("~", "~ς")], rules {
        "" => [1 1525, 0 2],
    } listed {
        0 => [
            "λᾰτρειῃ",
        ],
    }, true, None),
    // SUBJ_ACT_2_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_ACT_2_DU, [SUBJ_MID_2_DU], [("~σθον", "~τον")], rules {
        "" => [0 1386],
    } listed {}, true, None),
    // SUBJ_ACT_2_PL, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_2_PL, [SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1527],
    } listed {}, true, None),
    // SUBJ_ACT_3_SG, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_3_SG, [SUBJ_ACT_2_DU], [("~ητον", "~ῃ"), ("~ωτον", "~οι"), ("~ᾱτον", "~ᾳ")], rules {
        "" => [0 1327, 2 103, 1 95],
        "ητον" => [0 1327],
        "ωτον" => [1 95],
        "ᾱτον" => [2 103],
    } listed {}, true, None),
    // SUBJ_ACT_3_DU, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_3_DU, [SUBJ_ACT_2_DU], [], none, true, None),
    // SUBJ_ACT_3_PL, from SUBJ_ACT_1_PL.
    relation!(SUBJ_ACT_3_PL, [SUBJ_ACT_1_PL], [("~μεν", "~σῐ"), ("~μερ", "~ντῐ"), ("~μες", "~δῐ")], rules {
        "" => [0 1522, 1 2, 2 1],
        "ν" => [0 1522],
        "ρ" => [1 2],
    } listed {}, true, None),
    // SUBJ_MID_1_SG, from SUBJ_ACT_3_PL.
    relation!(SUBJ_MID_1_SG, [SUBJ_ACT_3_PL], [("~ντῐ", "~μαι"), ("~δῐ", "~μαι"), ("~σῐ", "~μαι")], rules {
        "" => [2 1383, 0 2, 1 1],
        "σῐ" => [2 1383],
        "τῐ" => [0 2],
    } listed {}, true, None),
    // SUBJ_MID_1_DU, from SUBJ_MID_1_PL. Few or no words have it: changed as SUBJ_MID_2_PL is into SUBJ_MID_2_DU.
    relation!(SUBJ_MID_1_DU, [SUBJ_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1562],
    } listed {}, true, Some((SUBJ_MID_2_PL, SUBJ_MID_2_DU))),
    // SUBJ_MID_1_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_1_PL, [SUBJ_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1560],
    } listed {}, true, None),
    // SUBJ_MID_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_MID_2_SG, [SUBJ_ACT_3_SG], [], none, true, None),
    // SUBJ_MID_2_DU, from OPT_MID_2_SG.
    relation!(SUBJ_MID_2_DU, [OPT_MID_2_SG], [("~εοιο", "~ησθον"), ("~αιο", "~ησθον"), ("~ειο", "~ησθον"), ("~οιο", "~ησθον"), ("~οιο", "~ωσθον"), ("~οις", "~ητον"), ("~ῳο", "~ησθον"), ("~ῳο", "~ᾱσθον")], rules {
        "" => [3 1310, 7 109, 4 100, 1 29, 2 6, 6 4, 0 2, 5 1],
        "ιο" => [3 1310, 4 100, 1 29, 2 6, 0 2],
        "αιο" => [1 29],
        "ειο" => [2 6],
        "οιο" => [3 1310, 4 100, 0 2],
        "ζοιο" => [3 248],
        "ιοιο" => [3 23, 4 13],
        "λοιο" => [3 65, 4 15],
        "ροιο" => [3 82, 4 19],
        "υοιο" => [3 105],
        "ῐοιο" => [4 7, 3 4],
        "ῳο" => [7 109, 6 4],
    } listed {
        3 => [
            "δῐδοιο",
        ],
        4 => [
            "γῠμνοιο", "διπλοοιο", "δῐδοιο", "ἀροιο", "ἐκλῠτροιο",
        ],
    }, true, None),
    // SUBJ_MID_2_PL, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_2_PL, [SUBJ_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1562],
    } listed {}, true, None),
    // SUBJ_MID_3_SG, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_3_SG, [SUBJ_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1561],
    } listed {}, true, None),
    // SUBJ_MID_3_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_3_DU, [SUBJ_MID_2_DU], [], none, true, None),
    // SUBJ_MID_3_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_3_PL, [SUBJ_MID_1_SG], [("~μαι", "~νται")], rules {
        "" => [0 1559],
    } listed {}, true, None),
    // SUBJ_PASS_1_SG, from SUBJ_MID_1_SG.
    relation!(SUBJ_PASS_1_SG, [SUBJ_MID_1_SG], [], none, true, None),
    // SUBJ_PASS_1_DU, from SUBJ_PASS_1_SG. Few or no words have it: changed as SUBJ_PASS_3_SG is into SUBJ_PASS_3_DU.
    relation!(SUBJ_PASS_1_DU, [SUBJ_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1497],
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
    relation!(OPT_ACT_1_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~ῑ~ε", "~ι~οιμῐ"), ("~ῡ~ε", "~υ~οιμῐ"), ("~ει", "~οιην"), ("~θῐ", "~οιμῐ"), ("~ε", "~οιμῐ"), ("~η", "~αιην"), ("~η", "~εοιμῐ"), ("~η", "~ῳην"), ("~ι", "~οιμῐ"), ("~υ", "~ιην"), ("~ᾱ", "~ῳην"), ("~ῡ", "~ῠοιμῐ"), ("~", "~ην")], rules {
        "" => [4 907, 2 328, 10 102, 9 95, 11 28, 5 22, 8 11, 7 8, 1 5, 12 5, 3 4, 0 2, 6 2],
        "ε" => [4 907, 1 5, 0 2],
        "ῡζε" => [1 3, 4 1],
        "η" => [5 22, 7 8, 6 2],
        "ζη" => [7 3],
        "γρη" => [6 2],
        "τη" => [5 17],
        "ι" => [2 328, 8 11, 12 5],
        "θει" => [2 16, 12 4, 8 1],
        "ῐθει" => [12 4],
        "υ" => [9 95],
        "ου" => [9 95],
        "ᾱ" => [10 102],
        "ῐ" => [3 4],
        "ῡ" => [11 28],
        "νῡ" => [11 27],
    } listed {
        0 => [
            "σπῑζε", "στῑλβε",
        ],
        1 => [
            "βλῡζε", "βρῡχε", "λῡζε", "σκῡλλε", "σφῡζε",
        ],
        7 => [
            "πεινη", "χρη",
        ],
        8 => [
            "δῐαρρει", "ζει", "θει", "θωει", "μωλει", "νει", "ξει", "πλει", "πνει", "χει", "ῥει",
        ],
        12 => [
            "ἱει",
        ],
    }, true, None),
    // OPT_ACT_1_DU, from OPT_ACT_1_PL. Few or no words have it: changed as OPT_ACT_2_PL is into OPT_ACT_2_DU.
    relation!(OPT_ACT_1_DU, [OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1527],
    } listed {}, true, Some((OPT_ACT_2_PL, OPT_ACT_2_DU))),
    // OPT_ACT_1_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_1_PL, [OPT_ACT_2_DU], [("~τον", "~μεν"), ("~τον", "~μερ"), ("~τον", "~μες")], rules {
        "" => [0 1523, 1 2, 2 2],
    } listed {}, true, None),
    // OPT_ACT_2_SG, from OPT_ACT_1_SG.
    relation!(OPT_ACT_2_SG, [OPT_ACT_1_SG], [("~μῐ", "~ρ"), ("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [1 961, 2 563, 0 2],
        "ν" => [2 563],
        "ῐ" => [1 961, 0 2],
    } listed {
        0 => [
            "λᾰτρειοιμῐ", "ἐξᾰγρεοιμῐ",
        ],
    }, true, None),
    // OPT_ACT_2_DU, from PARTICIPLE_PRES_ACT.
    relation!(OPT_ACT_2_DU, [PARTICIPLE_PRES_ACT], [("~ων", "~οιτον"), ("~ων", "~ῳτον"), ("~ᾱς", "~αιτον"), ("~ῡς", "~ῠοιτον"), ("~ς", "~τον")], rules {
        "" => [0 1356, 1 110, 3 28, 2 23, 4 5],
        "ν" => [0 1356, 1 110],
        "ζων" => [0 250, 1 4],
        "μων" => [0 36, 1 10],
        "σσων" => [0 52],
        "υων" => [0 100],
        "ῐων" => [0 12, 1 8],
        "ς" => [3 28, 2 23, 4 5],
        "ις" => [4 5],
        "ᾱς" => [2 23],
        "ῡς" => [3 28],
    } listed {
        0 => [
            "ἱνων",
        ],
        1 => [
            "ἐμπῐμπρων", "ἱνων", "ὠχρῐων",
        ],
    }, true, None),
    // OPT_ACT_2_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_2_PL, [OPT_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1527],
    } listed {}, true, None),
    // OPT_ACT_3_SG, from OPT_ACT_1_SG.
    relation!(OPT_ACT_3_SG, [OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 963, 1 563],
        "ν" => [1 563],
        "ῐ" => [0 963],
    } listed {}, true, None),
    // OPT_ACT_3_DU, from OPT_ACT_1_PL.
    relation!(OPT_ACT_3_DU, [OPT_ACT_1_PL], [("~μεν", "~την"), ("~μεν", "~τᾱν"), ("~μερ", "~τᾱν"), ("~μες", "~τᾱν")], rules {
        "" => [0 1520, 1 2, 2 2, 3 2],
        "ν" => [0 1520, 1 2],
        "ρ" => [2 2],
        "ς" => [3 2],
    } listed {}, true, None),
    // OPT_ACT_3_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_3_PL, [OPT_ACT_2_DU], [("~τον", "~εν")], rules {
        "" => [0 1527],
    } listed {}, true, None),
    // OPT_MID_1_SG, from OPT_MID_2_SG.
    relation!(OPT_MID_1_SG, [OPT_MID_2_SG], [("~ο", "~μην"), ("~ο", "~μᾱν"), ("~ς", "~μῐ")], rules {
        "" => [0 1558, 1 3, 2 1],
    } listed {
        1 => [
            "λᾰτρειοιο", "σᾱμαινοιο", "φᾱροιο",
        ],
    }, true, None),
    // OPT_MID_1_DU, from OPT_MID_1_PL. Few or no words have it: changed as OPT_MID_2_PL is into OPT_MID_2_DU.
    relation!(
        OPT_MID_1_DU,
        [OPT_MID_1_PL],
        [],
        none,
        true,
        Some((OPT_MID_2_PL, OPT_MID_2_DU))
    ),
    // OPT_MID_1_PL, from OPT_MID_2_SG.
    relation!(OPT_MID_1_PL, [OPT_MID_2_SG], [("~ο", "~μεθᾰ"), ("~ς", "~μεν")], rules {
        "" => [0 1560, 1 1],
    } listed {}, true, None),
    // OPT_MID_2_SG, from SUBJ_MID_1_SG.
    relation!(OPT_MID_2_SG, [SUBJ_MID_1_SG], [("~ωμαι", "~αιο"), ("~ωμαι", "~ειο"), ("~ωμαι", "~οιο"), ("~ωμαι", "~ῳο"), ("~ω", "~οις")], rules {
        "" => [2 1413, 3 113, 0 28, 1 6, 4 1],
        "ζωμαι" => [2 248],
        "θωμαι" => [2 35, 1 5],
        "ῐθωμαι" => [1 5],
        "μωμαι" => [2 39, 3 10],
        "χρωμαι" => [3 3],
        "τωμαι" => [2 96, 0 18, 3 10],
        "στωμαι" => [0 18, 2 9, 3 1],
        "υωμαι" => [2 105],
        "ῐωμαι" => [2 11, 3 9],
        "ῠωμαι" => [2 48],
    } listed {
        0 => [
            "δῠνωμαι",
        ],
        1 => [
            "ἱωμαι",
        ],
        2 => [
            "ἀρωμαι", "ἱνωμαι",
        ],
        3 => [
            "ἀρωμαι", "ἱνωμαι", "ὠχρῐωμαι",
        ],
    }, true, None),
    // OPT_MID_2_DU, from OPT_MID_2_PL.
    relation!(OPT_MID_2_DU, [OPT_MID_2_PL], [("~ε", "~ον")], rules {
        "" => [0 1561],
    } listed {}, true, None),
    // OPT_MID_2_PL, from OPT_MID_2_SG.
    relation!(OPT_MID_2_PL, [OPT_MID_2_SG], [("~ο", "~σθε"), ("~ς", "~τε")], rules {
        "" => [0 1561, 1 1],
    } listed {}, true, None),
    // OPT_MID_3_SG, from OPT_MID_2_SG.
    relation!(OPT_MID_3_SG, [OPT_MID_2_SG], [("~ο", "~το"), ("~ς", "~")], rules {
        "" => [0 1561, 1 1],
    } listed {}, true, None),
    // OPT_MID_3_DU, from OPT_MID_2_DU.
    relation!(OPT_MID_3_DU, [OPT_MID_2_DU], [("~ον", "~ην"), ("~ον", "~ᾱν")], rules {
        "" => [0 1559, 1 3],
    } listed {
        1 => [
            "λᾰτρειοισθον", "σᾱμαινοισθον", "φᾱροισθον",
        ],
    }, true, None),
    // OPT_MID_3_PL, from OPT_MID_2_SG.
    relation!(OPT_MID_3_PL, [OPT_MID_2_SG], [("~ο", "~ντο"), ("~ς", "~εν")], rules {
        "" => [0 1559, 1 1],
    } listed {}, true, None),
    // OPT_PASS_1_SG, from OPT_MID_1_SG.
    relation!(OPT_PASS_1_SG, [OPT_MID_1_SG], [], none, true, None),
    // OPT_PASS_1_DU, from OPT_PASS_1_SG. Few or no words have it: changed as OPT_PASS_2_SG is into OPT_PASS_2_DU.
    relation!(OPT_PASS_1_DU, [OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1497],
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
    relation!(PRESENT_IMPERATIVE_ACT_2_SG, [PRESENT_IMPERATIVE_ACT_3_SG], [("~υ~τω", "~ῡ~"), ("~ᾰτω", "~η"), ("~ῠτω", "~ῡ"), ("~τω", "~"), ("~τω", "~θῐ"), ("~τω", "~ι")], rules {
        "" => [3 1454, 2 28, 1 22, 4 6, 5 5, 0 3],
        "ετω" => [3 908, 5 5, 0 3],
        "υζετω" => [0 2],
        "θετω" => [3 19, 5 4],
        "ῐθετω" => [5 4],
        "ιτω" => [3 339],
        "υτω" => [3 95],
        "ᾰτω" => [1 22, 4 1],
        "ᾱτω" => [3 102],
        "ῐτω" => [4 3],
        "ῠτω" => [2 28],
    } listed {
        4 => [
            "προϊτω",
        ],
        5 => [
            "ἱετω",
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
        "" => [0 1526],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_DU, from PRESENT_IMPERATIVE_ACT_3_SG.
    relation!(PRESENT_IMPERATIVE_ACT_3_DU, [PRESENT_IMPERATIVE_ACT_3_SG], [("~", "~ν")], rules {
        "" => [0 1528],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_PL, from IND_ACT_1_PL.
    relation!(PRESENT_IMPERATIVE_ACT_3_PL, [IND_ACT_1_PL], [("~μεν", "~ντον"), ("~μεν", "~ντων"), ("~μεν", "~οντων"), ("~μεν", "~των"), ("~μερ", "~ντων"), ("~μες", "~ντω")], rules {
        "" => [1 1514, 2 5, 0 2, 3 2, 4 2, 5 1],
        "ομεν" => [1 924, 0 2],
        "σμεν" => [3 2],
        "ῐμεν" => [2 4],
        "ρ" => [4 2],
    } listed {
        2 => [
            "προϊμεν",
        ],
        3 => [
            "ἐσμεν",
        ],
    }, true, None),
    // PRESENT_IMPERATIVE_MID_2_SG, from OPT_MID_2_SG.
    relation!(PRESENT_IMPERATIVE_MID_2_SG, [OPT_MID_2_SG], [("~αιο", "~ᾰσο"), ("~οιο", "~εο"), ("~οιο", "~σο"), ("~οις", "~θῐ"), ("~ιο", "~σο"), ("~ιο", "~υ"), ("~ῳο", "~ω")], rules {
        "" => [5 1359, 6 113, 2 32, 0 29, 1 19, 4 7, 3 1],
        "ιο" => [5 1359, 2 32, 0 29, 1 19, 4 7],
        "αιο" => [0 29],
        "ειο" => [4 6],
        "οιο" => [5 1359, 2 32, 1 19, 4 1],
        "δδοιο" => [1 2],
        "ζοιο" => [5 248],
        "ῠοιο" => [2 32, 5 16],
        "ῳο" => [6 113],
    } listed {
        1 => [
            "λᾰτρειοιο", "σᾱμαινοιο", "φᾱροιο",
        ],
        2 => [
            "ὀμνῠοιο",
        ],
        4 => [
            "δῐδοιο",
        ],
        5 => [
            "δῐδοιο", "ὀμνῠοιο",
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
        "" => [0 1561],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_MID_3_DU, from PRESENT_IMPERATIVE_MID_3_SG.
    relation!(PRESENT_IMPERATIVE_MID_3_DU, [PRESENT_IMPERATIVE_MID_3_SG], [("~", "~ν")], rules {
        "" => [0 1563],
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
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_1_PL], [("~εμεν", "~ην"), ("~ᾰμεν", "~ην"), ("~ῠμεν", "~ῡν"), ("~μεν", "~ν"), ("~μεν", "~ᾰ"), ("~μες", "~ν")], rules {
        "" => [3 1248, 2 28, 1 22, 4 5, 0 3, 5 1],
        "εμεν" => [0 3],
        "ομεν" => [3 787],
        "υμεν" => [3 363],
        "ωμεν" => [3 98],
        "ᾰμεν" => [1 22],
        "ῃμεν" => [4 5],
        "ῠμεν" => [2 28],
    } listed {}, true, None),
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
        "" => [0 1187],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_DU], [("~ᾰτον", "~ης"), ("~ῠτον", "~ῡς"), ("~τον", "~εισθᾰ"), ("~τον", "~ις"), ("~τον", "~ς")], rules {
        "" => [4 1249, 1 28, 0 22, 2 5, 3 3],
        "ετον" => [4 779, 3 3],
        "ῐθετον" => [3 2],
        "ιτον" => [4 291],
        "υτον" => [4 81],
        "ᾰτον" => [0 22],
        "ᾱτον" => [4 92],
        "ῃτον" => [2 5],
        "ῠτον" => [1 28],
    } listed {
        3 => [
            "κατετῐθετον", "ἐπετῐθετον", "ἱετον",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_ACT_2_PL], [("~ε", "~ον")], rules {
        "" => [0 1308],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_1_SG.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_1_SG], [("~ουν", "~ειτε"), ("~δη", "~στε"), ("~ην", "~ετε"), ("~ην", "~ᾰτε"), ("~ον", "~ετε"), ("~ον", "~ιτε"), ("~ων", "~ητε"), ("~ων", "~ᾱτε"), ("~ῡν", "~ῠτε"), ("~ν", "~τε"), ("~ᾰ", "~τε")], rules {
        "" => [4 780, 0 282, 7 92, 9 81, 8 28, 3 22, 5 8, 6 6, 10 5, 2 3, 1 1],
        "ην" => [3 22, 2 3],
        "την" => [3 17],
        "ον" => [4 780, 5 8],
        "εον" => [4 13, 5 8],
        "υν" => [0 282, 9 81],
        "γουν" => [0 33, 9 1],
        "ιουν" => [9 11, 0 4],
        "ῐουν" => [9 4],
        "ων" => [7 92, 6 6],
        "ῡν" => [8 28],
        "ᾰ" => [10 5],
    } listed {
        2 => [
            "κατετῐθην", "ἐπετῐθην", "ἱην",
        ],
        5 => [
            "δῐερρεον", "ἐζεον", "ἐθεον", "ἐπλεον", "ἐχεον",
        ],
        6 => [
            "ἀπεζων", "ἐπεινων",
        ],
        9 => [
            "κᾰκουν", "ἠρουν",
        ],
    }, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~σθᾰ", "~ν"), ("~ς", "~"), ("~σ", "~ν")], rules {
        "" => [1 1303, 0 5, 2 1],
        "ς" => [1 1303],
        "ᾰ" => [0 5],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1309],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_SG.
    relation!(
        IMPERFECT_ACT_3_PL,
        [IMPERFECT_ACT_1_SG],
        [],
        none,
        true,
        None
    ),
    // IMPERFECT_MID_1_SG, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_MID_1_SG, [IMPERFECT_MID_1_PL], [("~εθα", "~ην"), ("~εθᾰ", "~ην"), ("~μεν", "~ᾰ")], rules {
        "" => [1 1330, 0 2, 2 1],
        "α" => [0 2],
        "ᾰ" => [1 1330],
    } listed {}, true, None),
    // IMPERFECT_MID_1_DU, from IMPERFECT_MID_1_PL. Few or no words have it: changed as IMPERFECT_MID_2_PL is into IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_1_DU, [IMPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1334],
    } listed {}, true, Some((IMPERFECT_MID_2_PL, IMPERFECT_MID_2_DU))),
    // IMPERFECT_MID_1_PL, from IND_MID_1_PL.
    relation!(IMPERFECT_MID_1_PL, [IND_MID_1_PL], [("~ᾰβαινομεθᾰ", "~εβαινομεθᾰ"), ("~ᾰκᾰλουμεθᾰ", "~εκᾰλουμεθᾰ"), ("~μφερομεθᾰ", "~νεφερομεθᾰ"), ("~ερχομεθᾰ", "~ηρχομεθᾰ"), ("~ῐστᾰμεθᾰ", "~ῑστᾰμεθᾰ"), ("~ορωμεθᾰ", "~ωρωμεθᾰ"), ("~χομεθᾰ", "~ιχομεθᾰ"), ("~ᾰομεθᾰ", "ἐ~ωμεθᾰ"), ("~αι~", "~ῃ~"), ("δῐᾰ~", "δῐε~"), ("ἀνᾰ~", "ἀνε~"), ("ἀπο~", "ἀπε~"), ("ἐπι~", "ἐπε~"), ("ἐπῐ~", "ἐπε~"), ("ὑπο~", "ὑπε~"), ("~γ~", "~νε~"), ("~κ~", "~εκ~"), ("~ᾰ~", "ἐ~α~"), ("~ᾱ~", "ἐ~α~"), ("~ῐ~", "ἐ~ι~"), ("λᾰ~", "ἐλα~"), ("ἐγ~", "ἐνε~"), ("ἐκ~", "ἐξε~"), ("ἐμ~", "ἐνε~"), ("ε~", "η~"), ("ἀ~", "η~"), ("ἐ~", "εἰ~"), ("ἑ~", "ἡ~"), ("ὠ~", "ἐω~"), ("~", "~"), ("~", "ε~"), ("~", "ἐ~"), ("~", "ἐ‹~")], rules {
        "" => [32 1050, 29 95, 8 10, 25 8, 4 7, 9 7, 30 7, 6 5, 26 4, 3 3, 7 3, 14 3, 19 3, 28 3, 0 2, 1 2, 2 2, 5 2, 10 2, 11 2, 12 2, 13 2, 15 2, 16 2, 17 2, 18 2, 20 2, 21 2, 22 2, 23 2, 24 2, 27 2, 31 2],
        "νομεθᾰ" => [32 79, 29 11, 30 4, 0 2, 9 1],
        "σομεθᾰ" => [32 42, 19 2],
        "χομεθᾰ" => [32 17, 6 5, 3 3, 26 1, 29 1],
        "ᾰομεθᾰ" => [32 4, 7 3, 29 1],
        "ρουμεθᾰ" => [32 38, 8 7, 29 3, 20 2, 21 1],
        "ιρουμεθᾰ" => [8 7, 32 2, 21 1],
        "ορωμεθᾰ" => [5 2],
        "ᾰμεθᾰ" => [32 10, 4 7, 29 3],
        "ῐστᾰμεθᾰ" => [4 7],
    } listed {
        5 => [
            "κᾰθορωμεθᾰ",
        ],
        7 => [
            "βοᾰομεθᾰ", "κνᾰομεθᾰ", "μωμᾰομεθᾰ",
        ],
        29 => [
            "δῐϊστᾰμεθᾰ", "σκεδᾰννῠμεθᾰ", "ἀλθαινομεθᾰ", "ἐδρωμεθᾰ", "ἱεμεθᾰ",
        ],
        32 => [
            "λᾰνθᾰνομεθᾰ", "ἀγωνῐζομεθᾰ", "ἀμειβομεθᾰ", "ἀρουμεθᾰ", "ἀρχομεθᾰ",
        ],
    }, true, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_ACT_1_SG.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_ACT_1_SG], [("~ην", "~εσο"), ("~ην", "~ᾰσο"), ("~ῃᾰ", "~ηρχου"), ("~ῡν", "~ῠσο"), ("~ν", "~"), ("~ν", "~υ")], rules {
        "" => [5 714, 4 420, 3 28, 1 22, 0 3, 2 1],
        "ην" => [1 22, 0 3],
        "την" => [1 17],
        "ον" => [5 714],
        "υν" => [4 336],
        "ων" => [4 84],
        "ῡν" => [3 28],
    } listed {
        0 => [
            "κατετῐθην", "ἐπετῐθην", "ἱην",
        ],
    }, true, None),
    // IMPERFECT_MID_2_DU, from IMPERFECT_ACT_2_PL.
    relation!(IMPERFECT_MID_2_DU, [IMPERFECT_ACT_2_PL], [("~τε", "~σθον")], rules {
        "" => [0 1188],
    } listed {}, true, None),
    // IMPERFECT_MID_2_PL, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_2_PL, [IMPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1334],
    } listed {}, true, None),
    // IMPERFECT_MID_3_SG, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_SG, [IMPERFECT_MID_2_DU], [("~σθον", "~το"), ("~τον", "~ει")], rules {
        "" => [0 1333, 1 1],
    } listed {}, true, None),
    // IMPERFECT_MID_3_DU, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_DU, [IMPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1333],
    } listed {}, true, None),
    // IMPERFECT_MID_3_PL, from IMPERFECT_MID_1_SG.
    relation!(IMPERFECT_MID_3_PL, [IMPERFECT_MID_1_SG], [("~μην", "~ντο"), ("~μᾱν", "~ντο"), ("~ᾰ", "~σᾰν")], rules {
        "" => [0 1331, 1 1, 2 1],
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
        "" => [0 1278],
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
    // FUTURE_IND_ACT_1_SG, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_IND_ACT_1_SG, [FUTURE_OPT_MID_1_SG], [("~ῐφησοιμην", "~ῑψω"), ("~οιμην", "~ω"), ("~οιμᾱν", "~ω")], rules {
        "" => [1 1021, 2 3, 0 2],
        "ᾱν" => [2 3],
    } listed {
        0 => [
            "ῥῐφησοιμην",
        ],
    }, true, None),
    // FUTURE_IND_ACT_1_DU, from FUTURE_IND_ACT_1_PL. Few or no words have it: changed as FUTURE_IND_ACT_2_PL is into FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_1_DU, [FUTURE_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1110],
    } listed {}, true, Some((FUTURE_IND_ACT_2_PL, FUTURE_IND_ACT_2_DU))),
    // FUTURE_IND_ACT_1_PL, from FUTURE_OPT_ACT_3_SG.
    relation!(FUTURE_IND_ACT_1_PL, [FUTURE_OPT_ACT_3_SG], [("~ιη", "~υμεν"), ("~ῳη", "~ωμεν"), ("~ι", "~μεν"), ("~ι", "~μες")], rules {
        "" => [2 895, 0 209, 3 3, 1 2],
        "η" => [0 209, 1 2],
        "ιη" => [0 209],
        "ῳη" => [1 2],
        "ι" => [2 895, 3 3],
        "εοι" => [2 4, 3 3],
    } listed {
        3 => [
            "ἐκστᾱσεοι", "ἐπῐστᾱσεοι",
        ],
    }, true, None),
    // FUTURE_IND_ACT_2_SG, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_IND_ACT_2_SG, [FUTURE_IND_ACT_1_SG], [("~ω", "~εις"), ("~ω", "~ις"), ("~ω", "~ᾳς")], rules {
        "" => [0 1105, 1 3, 2 2],
        "εω" => [0 5, 1 3],
        "σω" => [0 710],
    } listed {
        2 => [
            "σκῐω",
        ],
    }, true, None),
    // FUTURE_IND_ACT_2_DU, from FUTURE_OPT_ACT_3_SG.
    relation!(FUTURE_IND_ACT_2_DU, [FUTURE_OPT_ACT_3_SG], [("~οιη", "~ειτον"), ("~οι", "~ετον"), ("~οι", "~ιτον"), ("~ῳη", "~ᾱτον")], rules {
        "" => [1 895, 0 209, 2 3, 3 2],
        "η" => [0 209, 3 2],
        "ιη" => [0 209],
        "ῳη" => [3 2],
        "ι" => [1 895, 2 3],
        "εοι" => [1 4, 2 3],
    } listed {}, true, None),
    // FUTURE_IND_ACT_2_PL, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_2_PL, [FUTURE_IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1110],
    } listed {}, true, None),
    // FUTURE_IND_ACT_3_SG, from FUTURE_IND_ACT_2_SG.
    relation!(FUTURE_IND_ACT_3_SG, [FUTURE_IND_ACT_2_SG], [("~ς", "~")], rules {
        "" => [0 1109],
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
    // FUTURE_IND_ACT_3_PL, from FUTURE_IND_ACT_2_SG.
    relation!(FUTURE_IND_ACT_3_PL, [FUTURE_IND_ACT_2_SG], [("~εις", "~ουσῐ"), ("~ις", "~οντῐ"), ("~ᾳς", "~ωσῐ")], rules {
        "" => [0 1104, 1 3, 2 2],
        "ᾱσεις" => [0 8, 1 3],
        "ᾳς" => [2 2],
    } listed {
        1 => [
            "ἐκστᾱσεις", "ἐπῐστᾱσεις",
        ],
    }, true, None),
    // FUTURE_IND_MID_1_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_MID_1_SG, [FUTURE_OPT_ACT_1_SG], [("~ῑψοιμῐ", "~ῐφησομαι"), ("~ιην", "~υμαι"), ("~ιμῐ", "~μαι"), ("~ιμῐ", "~υμαι"), ("~ῳην", "~ωμαι")], rules {
        "" => [2 821, 1 201, 0 2, 3 2, 4 1],
        "ν" => [1 201, 4 1],
        "ιην" => [1 201],
        "ῐ" => [2 821, 0 2, 3 2],
        "ῑψοιμῐ" => [0 2, 2 2],
    } listed {
        3 => [
            "γνωσοιμῐ",
        ],
    }, true, None),
    // FUTURE_IND_MID_1_DU, from FUTURE_IND_MID_1_PL. Few or no words have it: changed as FUTURE_IND_MID_2_PL is into FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_1_DU, [FUTURE_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1214],
    } listed {}, true, Some((FUTURE_IND_MID_2_PL, FUTURE_IND_MID_2_DU))),
    // FUTURE_IND_MID_1_PL, from FUTURE_IND_MID_1_SG.
    relation!(FUTURE_IND_MID_1_PL, [FUTURE_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_MID_2_SG, [FUTURE_OPT_ACT_1_SG], [("~ῑψοιμῐ", "~ῐφησῃ"), ("~εοιμῐ", "~ῃ"), ("~οιην", "~ει"), ("~οιμῐ", "~ει"), ("~οιμῐ", "~ῃ"), ("~ῳην", "~ᾳ")], rules {
        "" => [4 817, 2 201, 1 3, 0 2, 3 2, 5 1],
        "ν" => [2 201, 5 1],
        "ιην" => [2 201],
        "ῐ" => [4 817, 1 3, 0 2, 3 2],
        "εοιμῐ" => [1 3, 4 3],
        "ῑψοιμῐ" => [0 2, 4 2],
    } listed {
        3 => [
            "γνωσοιμῐ",
        ],
    }, true, None),
    // FUTURE_IND_MID_2_DU, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_MID_2_DU, [FUTURE_IND_ACT_2_DU], [("~ῑψετον", "~ῐφησεσθον"), ("~τον", "~ισθον"), ("~τον", "~σθον")], rules {
        "" => [2 1023, 0 2, 1 2],
        "ῑψετον" => [0 2, 2 2],
    } listed {
        1 => [
            "γνωσετον",
        ],
    }, true, None),
    // FUTURE_IND_MID_2_PL, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_2_PL, [FUTURE_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // FUTURE_IND_MID_3_SG, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_3_SG, [FUTURE_IND_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1213],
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
        "" => [0 1214],
    } listed {}, true, None),
    // FUTURE_IND_PASS_1_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(FUTURE_IND_PASS_1_SG, [AORIST_SUBJ_PASS_1_SG], [("~ενεχθω", "~οισθησομαι"), ("~εφθω", "~απησομαι"), ("~ληθω", "~εκλησομαι"), ("~ῐσθω", "~ισθησομαι"), ("~ῡνθω", "~ῠνθησομαι"), ("~α~ω", "~ᾰ~ησομαι"), ("~ι~ω", "~ῐ~ησομαι"), ("~σθω", "~θησομαι"), ("~ᾰθω", "~ησομαι"), ("~θω", "~ησομαι"), ("~θω", "~σθησομαι"), ("~θω", "~σομαι"), ("ἐ~ω", "~ησομαι"), ("~ω", "~ησησομαι"), ("~ω", "~ησομαι")], rules {
        "" => [14 736, 9 8, 12 7, 7 5, 8 5, 4 4, 13 4, 2 3, 0 2, 1 2, 3 2, 5 2, 6 2, 10 2, 11 2],
        "ηθω" => [14 239, 12 6, 2 3, 11 2, 10 1],
        "κληθω" => [14 5, 2 3],
        "νθω" => [14 13, 4 4, 9 1],
        "σθω" => [14 217, 7 5, 3 2, 5 2, 13 1],
        "ησθω" => [14 9, 7 4],
        "φθω" => [14 30, 9 6, 1 2],
        "εχθω" => [14 4, 0 2],
        "ᾰθω" => [14 8, 8 5],
    } listed {
        4 => [
            "πλᾰτῡνθω",
        ],
        14 => [
            "ἐκλῠτροθω", "ἐρᾰσθω",
        ],
    }, false, None),
    // FUTURE_IND_PASS_1_DU, from FUTURE_IND_PASS_1_SG. Few or no words have it: changed as FUTURE_IND_PASS_2_SG is into FUTURE_IND_PASS_2_DU.
    relation!(FUTURE_IND_PASS_1_DU, [FUTURE_IND_PASS_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 867],
    } listed {}, true, Some((FUTURE_IND_PASS_2_SG, FUTURE_IND_PASS_2_DU))),
    // FUTURE_IND_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~ῃ")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθον")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθε")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_IND_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εται")], rules {
        "" => [0 867],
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
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_1_SG, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_1_SG, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιην"), ("~ω", "~οιμῐ"), ("~ω", "~ῳην")], rules {
        "" => [1 898, 0 209, 2 2],
        "ιω" => [0 8],
        "λω" => [0 18],
        "μω" => [0 7],
        "νω" => [0 56],
        "ξω" => [1 119],
        "ρω" => [0 19],
        "σω" => [1 706, 0 3],
        "ψω" => [1 65, 0 1],
        "ϊω" => [0 3],
        "ῐω" => [0 92, 2 1],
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
        "" => [0 1109],
    } listed {}, true, Some((FUTURE_OPT_ACT_2_PL, FUTURE_OPT_ACT_2_DU))),
    // FUTURE_OPT_ACT_1_PL, from FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_1_PL, [FUTURE_OPT_ACT_2_DU], [("~τον", "~μεν"), ("~τον", "~μες")], rules {
        "" => [0 1106, 1 3],
        "εοιτον" => [0 5, 1 3],
    } listed {
        1 => [
            "ἐκστᾱσεοιτον", "ἐπῐστᾱσεοιτον",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_2_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [0 898, 1 211],
        "ν" => [1 211],
        "ῐ" => [0 898],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_2_DU, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_DU, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιτον"), ("~ω", "~ῳτον")], rules {
        "" => [0 1107, 1 2],
    } listed {
        1 => [
            "σκεδω", "σκῐω",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_2_PL, from FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_2_PL, [FUTURE_OPT_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1109],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_3_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 898, 1 211],
        "ν" => [1 211],
        "ῐ" => [0 898],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_DU, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_OPT_ACT_3_DU, [FUTURE_OPT_ACT_1_PL], [("~μεν", "~την"), ("~μες", "~τᾱν")], rules {
        "" => [0 1106, 1 3],
        "ν" => [0 1106],
        "ς" => [1 3],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_PL, from FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_3_PL, [FUTURE_OPT_ACT_2_DU], [("~τον", "~εν")], rules {
        "" => [0 1109],
    } listed {}, true, None),
    // FUTURE_OPT_MID_1_SG, from AORIST_SUBJ_MID_1_PL.
    relation!(FUTURE_OPT_MID_1_SG, [AORIST_SUBJ_MID_1_PL], [("~ενεγκωμεθᾰ", "~οισοιμην"), ("~τᾰσχωμεθᾰ", "~θεξοιμην"), ("~ελωμεθᾰ", "~αιρησοιμην"), ("~εσωμεθᾰ", "~ησοιμην"), ("~εσωμεθᾰ", "~οιμην"), ("~ηλωμεθᾰ", "~ᾰλοιμην"), ("~ηνωμεθᾰ", "~ᾰνοιμην"), ("~ησωμεθᾰ", "~οιμην"), ("~ησωμεθᾰ", "~ᾱσεοιμᾱν"), ("~ιλωμεθᾰ", "~λοιμην"), ("~ινωμεθᾰ", "~νοιμην"), ("~ιπωμεθᾰ", "~ροιμην"), ("~ιρωμεθᾰ", "~ροιμην"), ("~ᾰβωμεθᾰ", "~ηψοιμην"), ("~ᾰσωμεθᾰ", "~οιμην"), ("~ᾱνωμεθᾰ", "~ανοιμην"), ("~ᾱνωμεθᾰ", "~ᾰνοιμην"), ("~ῐδωμεθᾰ", "~οψοιμην"), ("~ῐπωμεθᾰ", "~ειψοιμην"), ("~ῑνωμεθᾰ", "~ῐνοιμην"), ("~ῑψωμεθᾰ", "~ῐφησοιμην"), ("~ῠθωμεθᾰ", "~ευσοιμην"), ("~ῡνωμεθᾰ", "~ῠνοιμην"), ("~θωμεθᾰ", "~σοιμην"), ("~κωμεθᾰ", "~ξοιμην"), ("~κωμεθᾰ", "~σοιμην"), ("~σωμεθᾰ", "~οιμην"), ("ἐ~ωμεθᾰ", "~οιμην"), ("~ωμεθᾰ", "~ησοιμην"), ("~ωμεθᾰ", "~οιμην"), ("~μεθᾰ", "~σοιμην")], rules {
        "" => [29 801, 26 107, 28 16, 22 15, 16 7, 0 6, 12 6, 2 5, 4 5, 6 5, 15 5, 13 4, 27 4, 3 3, 8 3, 9 3, 10 3, 14 3, 17 3, 18 3, 19 3, 25 3, 1 2, 5 2, 7 2, 11 2, 20 2, 21 2, 23 2, 24 2, 30 2],
        "βωμεθᾰ" => [13 4],
        "δωμεθᾰ" => [17 3, 30 2, 28 1],
        "θωμεθᾰ" => [28 3, 21 2, 23 2],
        "κωμεθᾰ" => [0 6, 25 3, 24 2],
        "λωμεθᾰ" => [29 7, 2 5, 9 3, 5 2, 28 1],
        "νωμεθᾰ" => [22 15, 29 11, 16 7, 6 5, 15 5, 10 3, 19 3, 28 2],
        "ηνωμεθᾰ" => [6 5],
        "ινωμεθᾰ" => [10 3],
        "ᾱνωμεθᾰ" => [16 7, 15 5],
        "ῡνωμεθᾰ" => [22 15, 29 2],
        "ξωμεθᾰ" => [29 92, 27 1, 28 1],
        "πωμεθᾰ" => [18 3, 11 2],
        "ρωμεθᾰ" => [12 6, 28 4, 29 2],
        "σωμεθᾰ" => [29 628, 26 107, 4 5, 3 3, 8 3, 14 3, 27 3, 7 2],
        "εσωμεθᾰ" => [29 16, 4 5, 3 3, 26 1],
        "ησωμεθᾰ" => [29 308, 8 3, 7 2, 27 2],
        "υσωμεθᾰ" => [29 79, 27 1],
        "ωσωμεθᾰ" => [29 82, 26 1],
        "ᾰσωμεθᾰ" => [29 66, 14 3],
        "ῐσωμεθᾰ" => [26 94, 29 11],
        "τωμεθᾰ" => [28 3],
        "χωμεθᾰ" => [1 2, 28 1],
        "ψωμεθᾰ" => [29 55, 20 2],
    } listed {
        5 => [
            "ψηλωμεθᾰ", "ἰηλωμεθᾰ",
        ],
        21 => [
            "σελῠθωμεθᾰ",
        ],
        28 => [
            "θωμεθᾰ", "ἀλεξωμεθᾰ",
        ],
        30 => [
            "δωμεθᾰ",
        ],
    }, false, None),
    // FUTURE_OPT_MID_1_DU, from FUTURE_OPT_MID_1_SG. Few or no words have it: changed as FUTURE_OPT_MID_2_SG is into FUTURE_OPT_MID_2_DU.
    relation!(FUTURE_OPT_MID_1_DU, [FUTURE_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1214],
    } listed {}, true, Some((FUTURE_OPT_MID_2_SG, FUTURE_OPT_MID_2_DU))),
    // FUTURE_OPT_MID_1_PL, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_1_PL, [FUTURE_OPT_MID_1_SG], [("~ην", "~εθᾰ"), ("~ᾱν", "~εθᾰ")], rules {
        "" => [0 1211, 1 3],
        "ην" => [0 1211],
        "ᾱν" => [1 3],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_SG, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_2_SG, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~ο")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_DU, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_2_DU, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~σθον")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_PL, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_2_PL, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~σθε")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_SG, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_3_SG, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~το")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_DU, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_3_DU, [FUTURE_OPT_MID_1_SG], [("~μ~", "~σθ~")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_PL, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_3_PL, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~ντο")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμην")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_DU, from FUTURE_OPT_PASS_1_SG. Few or no words have it: changed as FUTURE_OPT_PASS_2_SG is into FUTURE_OPT_PASS_2_DU.
    relation!(FUTURE_OPT_PASS_1_DU, [FUTURE_OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 867],
    } listed {}, true, Some((FUTURE_OPT_PASS_2_SG, FUTURE_OPT_PASS_2_DU))),
    // FUTURE_OPT_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμεθᾰ")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιο")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθον")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθε")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιτο")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθην")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιντο")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // AORIST_IND_ACT_1_SG, from AORIST_IND_ACT_2_SG.
    relation!(AORIST_IND_ACT_1_SG, [AORIST_IND_ACT_2_SG], [("~ες", "~ον"), ("~ς", "~"), ("~ς", "~ν")], rules {
        "" => [1 1160, 0 92, 2 12],
        "ες" => [0 92],
        "ης" => [2 7],
        "ως" => [2 3],
        "ᾰς" => [1 1160],
    } listed {
        2 => [
            "ἐφῡς",
        ],
    }, true, None),
    // AORIST_IND_ACT_1_DU, from AORIST_IND_ACT_1_PL. Few or no words have it: changed as AORIST_IND_ACT_2_PL is into AORIST_IND_ACT_2_DU.
    relation!(
        AORIST_IND_ACT_1_DU,
        [AORIST_IND_ACT_1_PL],
        [],
        none,
        true,
        Some((AORIST_IND_ACT_2_PL, AORIST_IND_ACT_2_DU))
    ),
    // AORIST_IND_ACT_1_PL, from AORIST_IND_ACT_2_SG.
    relation!(AORIST_IND_ACT_1_PL, [AORIST_IND_ACT_2_SG], [("~ες", "~ομεν"), ("~ς", "~μεν")], rules {
        "" => [1 1169, 0 92],
        "ες" => [0 92],
        "ᾰς" => [1 1157],
    } listed {}, true, None),
    // AORIST_IND_ACT_2_SG, from AORIST_IND_ACT_2_PL.
    relation!(AORIST_IND_ACT_2_SG, [AORIST_IND_ACT_2_PL], [("~τε", "~ς")], rules {
        "" => [0 1261],
    } listed {}, true, None),
    // AORIST_IND_ACT_2_DU, from AORIST_IND_ACT_2_PL.
    relation!(AORIST_IND_ACT_2_DU, [AORIST_IND_ACT_2_PL], [("~ε", "~ον")], rules {
        "" => [0 1264],
    } listed {}, true, None),
    // AORIST_IND_ACT_2_PL, from AORIST_IMPERATIVE_ACT_2_PL.
    relation!(AORIST_IND_ACT_2_PL, [AORIST_IMPERATIVE_ACT_2_PL], [("~ᾰκᾰλεσᾰτε", "~εκᾰλεσᾰτε"), ("~ενεγκᾰτε", "~ηνεγκᾰτε"), ("~ᾰστησᾰτε", "~εστησᾰτε"), ("~ελθετε", "~ηλθετε"), ("~ᾰσχετε", "~εσχετε"), ("~ῐδετε", "~ειδετε"), ("~λετε", "~ιλετε"), ("~ξᾰτε", "ἐ~χᾰτε"), ("~αι~", "~ῃ~"), ("δῐᾰ~", "δῐε~"), ("ἀνᾰ~", "ἀνε~"), ("ἀπο~", "ἀπε~"), ("ἐξε~", "ἐξη~"), ("ἐπε~", "ἐπη~"), ("ἐπι~", "ἐπε~"), ("ἐπῐ~", "ἐπε~"), ("ὑπο~", "ὑπε~"), ("~γ~", "~νε~"), ("~ᾰ~", "~ε~"), ("λᾰ~", "ἐλα~"), ("ἐγ~", "ἐνε~"), ("ἐκ~", "ἐξε~"), ("ἀ~", "η~"), ("ἐ~", "εἰ~"), ("ἑ~", "ἡ~"), ("ὠ~", "ἐω~"), ("~", "~"), ("~", "ε~"), ("~", "ἐ~"), ("~", "ἐ‹~"), ("~", "ἠ~")], rules {
        "" => [29 1003, 26 87, 6 7, 22 7, 9 6, 15 6, 27 5, 2 4, 5 3, 8 3, 10 3, 11 3, 14 3, 16 3, 18 3, 23 3, 0 2, 1 2, 3 2, 4 2, 7 2, 12 2, 13 2, 17 2, 19 2, 20 2, 21 2, 24 2, 25 2, 28 2, 30 2],
        "ετε" => [29 45, 26 8, 6 7, 5 3, 3 2, 4 2, 12 2, 27 2, 9 1, 11 1, 13 1, 14 1, 15 1],
        "δετε" => [5 3, 27 2, 29 2, 26 1],
        "λετε" => [6 7, 29 2],
        "πετε" => [26 5, 9 1, 14 1, 29 1],
        "ητε" => [18 3, 29 2],
        "κᾰτε" => [1 2, 13 1, 15 1, 29 1],
        "νεσᾰτε" => [8 2],
        "ᾰστησᾰτε" => [2 4, 9 1, 10 1, 29 1],
        "υσᾰτε" => [29 82, 26 6],
    } listed {
        26 => [
            "εἰξᾰτε", "ωτρῡνᾰτε", "ἐτεκτηνᾰτε",
        ],
        29 => [
            "ἐλθετε", "ἐρυγετε",
        ],
    }, false, None),
    // AORIST_IND_ACT_3_SG, from AORIST_IND_ACT_2_SG.
    relation!(AORIST_IND_ACT_3_SG, [AORIST_IND_ACT_2_SG], [("~ᾰς", "~ε"), ("~ς", "~")], rules {
        "" => [0 1160, 1 104],
        "ες" => [1 92],
        "ης" => [1 7],
        "ως" => [1 3],
        "ᾰς" => [0 1160],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_DU, from AORIST_IND_ACT_2_PL.
    relation!(AORIST_IND_ACT_3_DU, [AORIST_IND_ACT_2_PL], [("~ε", "~ην")], rules {
        "" => [0 1264],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_PL, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_3_PL, [AORIST_IND_ACT_1_SG], [("~ν", "~σᾰν"), ("~", "~"), ("~", "~ν")], rules {
        "" => [2 1157, 1 92, 0 12],
        "ν" => [1 92, 0 12],
        "ην" => [0 7],
        "ον" => [1 92],
        "ων" => [0 3],
        "ᾰ" => [2 1157],
    } listed {
        0 => [
            "ἐφῡν",
        ],
    }, true, None),
    // AORIST_IND_MID_1_SG, from AORIST_IND_ACT_1_PL.
    relation!(AORIST_IND_MID_1_SG, [AORIST_IND_ACT_1_PL], [("~ημεν", "~ᾰμην"), ("~μεν", "~σᾰμην"), ("ἠ~εν", "η~ην"), ("~εν", "~ην")], rules {
        "" => [3 1106, 1 5, 0 3, 2 3],
        "ημεν" => [0 3, 1 3],
        "ᾰμεν" => [3 1042, 2 2],
    } listed {
        0 => [
            "ξῠνεστημεν", "ἀπᾰνεστημεν",
        ],
        1 => [
            "κᾰτεβημεν", "πᾰρεβημεν", "ἐβημεν", "ἐγνωμεν", "ἐφῡμεν",
        ],
        3 => [
            "ἠγαλλιᾱσᾰμεν", "ἠλεᾰμεν", "ἠλθησᾰμεν", "ἠνεγκᾰμεν", "ἠρεσᾰμεν", "ἠρᾰμεν", "ἠσητᾰμεν",
        ],
    }, true, None),
    // AORIST_IND_MID_1_DU, from AORIST_IND_MID_1_SG. Few or no words have it: changed as AORIST_IND_MID_3_SG is into AORIST_IND_MID_3_DU.
    relation!(AORIST_IND_MID_1_DU, [AORIST_IND_MID_1_SG], [("~το", "~σθην")], rules {
        "" => [0 1229],
    } listed {}, true, Some((AORIST_IND_MID_3_SG, AORIST_IND_MID_3_DU))),
    // AORIST_IND_MID_1_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_1_PL, [AORIST_IND_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1229],
    } listed {}, true, None),
    // AORIST_IND_MID_2_SG, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_SG, [AORIST_IND_MID_1_SG], [("~εμην", "~ου"), ("~ᾰμην", "~ω"), ("~μην", "~υ")], rules {
        "" => [1 1147, 2 78, 0 2],
        "εμην" => [0 2],
        "ομην" => [2 78],
        "ᾰμην" => [1 1147],
    } listed {}, true, None),
    // AORIST_IND_MID_2_DU, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_DU, [AORIST_IND_MID_1_SG], [("~ομην", "~εσθον"), ("~μην", "~σθον")], rules {
        "" => [1 1153, 0 76],
        "ομην" => [0 76, 1 2],
        "ᾰμην" => [1 1148],
    } listed {
        1 => [
            "ἐδομην",
        ],
    }, true, None),
    // AORIST_IND_MID_2_PL, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_2_PL, [AORIST_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1229],
    } listed {}, true, None),
    // AORIST_IND_MID_3_SG, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_SG, [AORIST_IND_MID_2_DU], [("~σθον", "~το")], rules {
        "" => [0 1229],
    } listed {}, true, None),
    // AORIST_IND_MID_3_DU, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_DU, [AORIST_IND_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1229],
    } listed {}, true, None),
    // AORIST_IND_MID_3_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_3_PL, [AORIST_IND_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1229],
    } listed {}, true, None),
    // AORIST_IND_PASS_1_SG, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_1_SG, [AORIST_IND_PASS_2_DU], [("~τον", "~ν")], rules {
        "" => [0 984],
    } listed {}, true, None),
    // AORIST_IND_PASS_1_DU, from AORIST_IND_PASS_1_SG. Few or no words have it: changed as AORIST_IND_PASS_2_SG is into AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_1_DU, [AORIST_IND_PASS_1_SG], [("~ς", "~τον")], rules {
        "" => [0 984],
    } listed {}, true, Some((AORIST_IND_PASS_2_SG, AORIST_IND_PASS_2_DU))),
    // AORIST_IND_PASS_1_PL, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_1_PL, [AORIST_IND_PASS_2_DU], [("~τον", "~μεν")], rules {
        "" => [0 984],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_SG, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_2_SG, [AORIST_IND_PASS_2_DU], [("~τον", "~ς")], rules {
        "" => [0 984],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_DU, from AORIST_SUBJ_PASS_2_DU.
    relation!(AORIST_IND_PASS_2_DU, [AORIST_SUBJ_PASS_2_DU], [("~ενεχθητον", "~ηνεχθητον"), ("~ᾰστᾰθητον", "~εστᾰθητον"), ("~οφθητον", "~ωφθητον"), ("~αι~", "~ῃ~"), ("δῐᾰ~", "δῐε~"), ("ἐπῐ~", "ἐπε~"), ("ὑπο~", "ὑπε~"), ("~γ~", "~νε~"), ("~ᾰ~", "~ε~"), ("λᾰ~", "ἐλα~"), ("ἐγ~", "ἐνε~"), ("ἐκ~", "ἐξε~"), ("ἐμ~", "ἐνε~"), ("ἀ~", "η~"), ("ἐ~", "~"), ("ἐ~", "εἰ~"), ("ὠ~", "ἐω~"), ("~", "~"), ("~", "ἐ~"), ("~", "ἐ‹~"), ("~", "ἠ~")], rules {
        "" => [19 820, 17 51, 13 8, 3 6, 8 5, 14 5, 1 4, 4 4, 2 3, 5 3, 6 3, 15 3, 16 3, 0 2, 7 2, 9 2, 10 2, 11 2, 12 2, 18 2, 20 2],
        "εθητον" => [3 5, 19 5, 17 1],
        "οφθητον" => [2 3],
        "εχθητον" => [19 8, 0 2],
        "ᾰθητον" => [19 6, 1 4, 4 1, 5 1, 6 1, 11 1],
    } listed {
        0 => [
            "ξυνενεχθητον", "συνενεχθητον",
        ],
        1 => [
            "ἀντῐκᾰτᾰστᾰθητον", "ἐγκᾰτᾰστᾰθητον",
        ],
        13 => [
            "ἀμειφθητον",
        ],
        17 => [
            "ειλκυσθητον", "εἱστῐᾱθητον", "εὑρεθητον", "ἀπεθραυσθητον", "ἀρθητον", "ἀᾱσθητον",
            "ἐπτῠχθητον", "ἐρχθητον", "ἡβησητον", "ἡσθητον", "ἡσσηθητον", "ἱλασθητον", "ὠχηθητον",
        ],
        19 => [
            "ἀγγελθητον", "ἀγερθητον", "ἀγᾰσθητον", "ἀδῐκησθητον", "ἀερθητον", "ἀμειφθητον",
            "ἀπορηθησητον", "ἀρεσθητον", "ἀρθητον", "ἀχθεσθητον", "ἐγερθητον", "ἐμεθητον",
            "ἐνεχθητον", "ἐρασθητον", "ἐρειθητον", "ἐρᾰσθητον",
        ],
        20 => [
            "φῠχθητον",
        ],
    }, true, None),
    // AORIST_IND_PASS_2_PL, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_2_PL, [AORIST_IND_PASS_2_DU], [("~ον", "~ε")], rules {
        "" => [0 984],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_SG, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_3_SG, [AORIST_IND_PASS_2_DU], [("~τον", "~")], rules {
        "" => [0 984],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_DU, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_3_DU, [AORIST_IND_PASS_2_DU], [("~ον", "~ην")], rules {
        "" => [0 984],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_PL, from AORIST_IND_PASS_2_DU.
    relation!(AORIST_IND_PASS_3_PL, [AORIST_IND_PASS_2_DU], [("~τον", "~σᾰν")], rules {
        "" => [0 984],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_1_SG, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_1_SG, [AORIST_SUBJ_ACT_2_DU], [("~ητον", "~ω"), ("ητον~", "ω~"), ("~τον", "~")], rules {
        "" => [0 1257, 2 4, 1 2],
        "ωτον" => [2 4],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_1_DU, from AORIST_SUBJ_ACT_3_DU. Few or no words have it: changed as AORIST_SUBJ_ACT_3_PL is into AORIST_SUBJ_ACT_1_PL.
    relation!(AORIST_SUBJ_ACT_1_DU, [AORIST_SUBJ_ACT_3_DU], [("~σῐ", "~μεν")], rules {
        "" => [0 1265],
    } listed {}, true, Some((AORIST_SUBJ_ACT_3_PL, AORIST_SUBJ_ACT_1_PL))),
    // AORIST_SUBJ_ACT_1_PL, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_ACT_1_PL, [AORIST_SUBJ_ACT_1_SG], [("~", "~μεν")], rules {
        "" => [0 1265],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_SG, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_2_SG, [AORIST_SUBJ_ACT_2_DU], [("~ητον", "~ῃς"), ("~ωτον", "~ῳς"), ("ητον~", "ῃς~")], rules {
        "" => [0 1256, 1 4, 2 2],
        "ωτον" => [1 4],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_DU, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_2_DU, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ητον"), ("~ῑ~ον", "~ι~ητον"), ("~ῡ~ον", "~υ~ητον"), ("~ῡθῐ", "~ῠητον"), ("~ες", "~ητον"), ("~θῐ", "~τον"), ("~ον", "~ητον"), ("~ε", "~ητον"), ("~", "ητ~")], rules {
        "" => [6 1145, 7 85, 5 11, 1 4, 4 4, 2 3, 0 2, 3 2, 8 2],
        "ε" => [7 85],
        "ν" => [6 1145, 1 4, 2 3, 0 2, 8 2],
        "ῡξον" => [6 5, 2 2],
        "ψον" => [6 59, 1 3],
        "ς" => [4 4],
        "ῐ" => [5 11, 3 2],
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
            "κλῡθῐ", "φῡθῐ",
        ],
    }, true, None),
    // AORIST_SUBJ_ACT_2_PL, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_2_PL, [AORIST_SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1264],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_3_SG, from AORIST_SUBJ_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_3_SG, [AORIST_SUBJ_ACT_2_SG], [("~ς", "~"), ("~σ", "~σῐ")], rules {
        "" => [0 1264, 1 1],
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
        "" => [0 1265],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_1_SG, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_SUBJ_MID_1_SG, [AORIST_SUBJ_MID_1_PL], [("~εθᾰ", "~αι")], rules {
        "" => [0 1229],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_1_DU, from AORIST_SUBJ_MID_1_SG. Few or no words have it: changed as AORIST_SUBJ_MID_3_SG is into AORIST_SUBJ_MID_3_DU.
    relation!(AORIST_SUBJ_MID_1_DU, [AORIST_SUBJ_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1230],
    } listed {}, true, Some((AORIST_SUBJ_MID_3_SG, AORIST_SUBJ_MID_3_DU))),
    // AORIST_SUBJ_MID_1_PL, from AORIST_SUBJ_ACT_1_PL.
    relation!(AORIST_SUBJ_MID_1_PL, [AORIST_SUBJ_ACT_1_PL], [("~ωμεν", "~ησωμεθᾰ"), ("ἐ~ν", "ε~θᾰ"), ("~ν", "~θᾰ")], rules {
        "" => [2 1111, 0 2, 1 2],
        "βωμεν" => [2 4, 0 2],
    } listed {}, false, None),
    // AORIST_SUBJ_MID_2_SG, from AORIST_SUBJ_ACT_3_SG.
    relation!(
        AORIST_SUBJ_MID_2_SG,
        [AORIST_SUBJ_ACT_3_SG],
        [],
        none,
        false,
        None
    ),
    // AORIST_SUBJ_MID_2_DU, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_SUBJ_MID_2_DU, [AORIST_SUBJ_MID_1_PL], [("~ωμεθᾰ", "~ησθον"), ("~μεθᾰ", "~σθον"), ("ωμε~ᾰ", "ησ~ον")], rules {
        "" => [0 1224, 2 3, 1 2],
        "δωμεθᾰ" => [0 7, 1 2],
    } listed {
        1 => [
            "δωμεθᾰ",
        ],
    }, true, None),
    // AORIST_SUBJ_MID_2_PL, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_2_PL, [AORIST_SUBJ_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_3_SG, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_3_SG, [AORIST_SUBJ_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1230],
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
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_1_SG, from IND_MID_2_SG.
    relation!(AORIST_SUBJ_PASS_1_SG, [IND_MID_2_SG], [("~θῐστᾰσαι", "~τᾰστᾰθω"), ("~ηγνῠσαι", "~ᾰγω"), ("πῐμ~ᾰσαι", "~ησθω"), ("~γνῠσαι", "~χθω"), ("~ννῠσαι", "~σθω"), ("~ᾰμβᾰνῃ", "~ηφθω"), ("~ῐθεσαι", "~εθω"), ("~μφερῃ", "~νενεχθω"), ("~αι~ῃ", "~ᾰ~ω"), ("~αινῃ", "~ᾰνθω"), ("~αινῃ", "~ᾱνθω"), ("~ειρῃ", "~ᾰρω"), ("~ᾰλει", "~ληθω"), ("κρᾰ~ῃ", "κρα~θω"), ("μῐ~κῃ", "~θω"), ("~ιζῃ", "~ῐσθω"), ("~ινῃ", "~νθω"), ("~ιρῃ", "~ρθω"), ("~πτῃ", "~φθω"), ("~πτῃ", "~φω"), ("~σσῃ", "~χθω"), ("~ττῃ", "~χθω"), ("~ᾰζῃ", "~ασθω"), ("~ᾰνῃ", "~ηθω"), ("~ῑνῃ", "~ῐθω"), ("~ῠνῃ", "~ῡνθω"), ("~ῡ~ῃ", "~ῠ~θω"), ("~ῡνῃ", "~ῠθω"), ("~ῳζῃ", "~ωθω"), ("~αι", "~θω"), ("~βῃ", "~φθω"), ("~γῃ", "~χθω"), ("~δῃ", "~σθω"), ("~ει", "~ηθω"), ("~ει", "~ησθω"), ("~ει", "ἐ‹~ηθω"), ("~εῃ", "~ηθω"), ("~εῃ", "~ῠθω"), ("~εῃ", "~ῠω"), ("~ζῃ", "~σθω"), ("~ζῃ", "~χθω"), ("~θῃ", "~σθω"), ("~κῃ", "~θω"), ("~κῃ", "~χθω"), ("~οι", "~ωθω"), ("~πῃ", "~φθω"), ("~ρᾳ", "~φθω"), ("~σῃ", "~θω"), ("~τῃ", "~ω"), ("~ᾰῃ", "~ηθω"), ("~ᾰῃ", "~ησθω"), ("~ῠῃ", "~ῡθω"), ("~ῡῃ", "~ῠθω"), ("~ι", "~θω"), ("~ι", "~σθω"), ("~ᾳ", "~ασθω"), ("~ᾳ", "~ηθω"), ("~ᾳ", "~ησθω"), ("~ᾳ", "~ᾰσθω"), ("~ᾳ", "~ᾱθω"), ("~ῃ", "~ηθω"), ("~ῃ", "~ησθω"), ("~ῃ", "~θω"), ("~ῃ", "~σθω"), ("~ῃ", "~υσθω"), ("~ῃ", "~ω")], rules {
        "" => [33 195, 39 168, 62 73, 44 68, 56 37, 20 26, 63 19, 18 17, 31 16, 16 12, 53 11, 40 10, 60 10, 45 9, 12 8, 4 7, 9 7, 52 7, 35 6, 36 6, 3 5, 5 4, 17 4, 25 4, 30 4, 32 4, 41 4, 43 4, 49 4, 55 4, 59 4, 0 3, 11 3, 22 3, 24 3, 34 3, 47 3, 48 3, 54 3, 57 3, 58 3, 65 3, 1 2, 2 2, 6 2, 7 2, 8 2, 10 2, 13 2, 14 2, 15 2, 19 2, 21 2, 23 2, 26 2, 27 2, 28 2, 29 2, 37 2, 38 2, 42 2, 46 2, 50 2, 51 2, 61 2, 64 2],
        "ι" => [33 195, 44 68, 53 11, 12 8, 4 7, 35 6, 3 5, 0 3, 34 3, 54 3, 1 2, 2 2, 6 2, 29 2],
        "αι" => [4 7, 3 5, 0 3, 1 2, 2 2, 6 2, 29 2],
        "ᾰσαι" => [0 3, 2 2, 29 2],
        "ῠσαι" => [4 7, 3 5, 1 2],
        "ει" => [33 195, 53 9, 12 8, 35 6, 34 3, 54 3],
        "ᾰγει" => [34 2, 33 1],
        "λει" => [33 12, 12 8, 53 1, 54 1],
        "ᾰλει" => [12 8, 33 1],
        "ιρει" => [53 3, 33 2],
        "οι" => [44 68, 53 2],
        "ᾳ" => [56 37, 55 4, 59 4, 57 3, 58 3, 46 2],
        "ορᾳ" => [46 2],
        "ῃ" => [39 168, 62 73, 20 26, 63 19, 18 17, 31 16, 16 12, 40 10, 60 10, 45 9, 9 7, 52 7, 36 6, 5 4, 17 4, 25 4, 30 4, 32 4, 41 4, 43 4, 49 4, 11 3, 22 3, 24 3, 47 3, 48 3, 65 3, 7 2, 8 2, 10 2, 13 2, 14 2, 15 2, 19 2, 21 2, 23 2, 26 2, 27 2, 28 2, 37 2, 38 2, 42 2, 50 2, 51 2, 61 2, 64 2],
        "βῃ" => [30 4],
        "γῃ" => [31 16, 65 1],
        "δῃ" => [32 4],
        "εῃ" => [36 6, 37 2, 38 2, 63 2, 64 2],
        "ζῃ" => [39 168, 40 10, 22 3, 15 2, 28 2, 61 1],
        "ιζῃ" => [39 8, 15 2],
        "ῐζῃ" => [39 99, 40 3],
        "ῳζῃ" => [28 2],
        "θῃ" => [41 4],
        "ιῃ" => [63 4],
        "κῃ" => [43 4, 14 2, 42 2, 60 1],
        "λῃ" => [60 4],
        "νῃ" => [16 12, 62 11, 9 7, 5 4, 25 4, 24 3, 10 2, 23 2, 27 2, 8 1, 13 1, 26 1],
        "ινῃ" => [16 12, 9 7, 10 2, 8 1],
        "ᾰνῃ" => [5 4, 23 2],
        "ῑνῃ" => [24 3],
        "ῠνῃ" => [25 4, 62 1],
        "ῡνῃ" => [62 9, 27 2, 13 1, 26 1],
        "πῃ" => [45 9, 65 1],
        "ρῃ" => [17 4, 11 3, 7 2, 8 1, 26 1, 61 1, 62 1],
        "σῃ" => [20 26, 47 3],
        "τῃ" => [18 17, 48 3, 19 2, 21 2],
        "υῃ" => [62 45, 63 8, 13 1],
        "αυῃ" => [63 3],
        "φῃ" => [62 5, 65 1],
        "χῃ" => [62 7],
        "ψῃ" => [60 2],
        "ᾰῃ" => [49 4, 50 2],
        "ῠῃ" => [51 2, 63 2],
        "ῡῃ" => [52 7, 62 3, 63 1],
    } listed {
        37 => [
            "δῐᾰχεῃ",
        ],
        57 => [
            "καταχρᾳ",
        ],
        60 => [
            "οἰῃ",
        ],
        61 => [
            "χρῃ",
        ],
    }, false, None),
    // AORIST_SUBJ_PASS_1_DU, from AORIST_SUBJ_PASS_1_SG. Few or no words have it: changed as AORIST_SUBJ_PASS_2_SG is into AORIST_SUBJ_PASS_2_DU.
    relation!(AORIST_SUBJ_PASS_1_DU, [AORIST_SUBJ_PASS_1_SG], [("~ῃς", "~ητον")], rules {
        "" => [0 985],
    } listed {}, true, Some((AORIST_SUBJ_PASS_2_SG, AORIST_SUBJ_PASS_2_DU))),
    // AORIST_SUBJ_PASS_1_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_1_PL, [AORIST_SUBJ_PASS_1_SG], [("~", "~μεν")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_2_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ῃς")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_DU, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_2_DU, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ητον")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_2_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ητε")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_3_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_SUBJ_PASS_3_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ῃ")], rules {
        "" => [0 985],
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
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_OPT_ACT_1_SG, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_OPT_ACT_1_SG, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~αιμῐ"), ("~ῑ~ον", "~ι~αιμῐ"), ("~ῡ~ον", "~υ~αιμῐ"), ("~ηθῐ", "~αιην"), ("~ωθῐ", "~οιην"), ("~ᾱθῐ", "~αιην"), ("~ῡθῐ", "~ῠοιμῐ"), ("~ες", "~οιμῐ"), ("~ον", "~αιμῐ"), ("ον~", "αιμῐ~"), ("~ε", "~οιμῐ"), ("~ς", "~ιην")], rules {
        "" => [8 1146, 10 85, 3 7, 1 4, 2 3, 4 3, 0 2, 7 2, 9 2, 11 2, 5 1, 6 1],
        "ε" => [10 85],
        "ν" => [8 1146, 1 4, 2 3, 0 2, 9 2],
        "ῡξον" => [8 5, 2 2],
        "ψον" => [8 59, 1 3],
        "ς" => [7 2, 11 2],
        "ῐ" => [3 7, 4 3, 5 1, 6 1],
        "ηθῐ" => [3 7],
        "ωθῐ" => [4 3],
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
        11 => [
            "θες",
        ],
    }, true, None),
    // AORIST_OPT_ACT_1_DU, from AORIST_OPT_ACT_1_PL. Few or no words have it: changed as AORIST_OPT_ACT_2_PL is into AORIST_OPT_ACT_2_DU.
    relation!(AORIST_OPT_ACT_1_DU, [AORIST_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1265],
    } listed {}, true, Some((AORIST_OPT_ACT_2_PL, AORIST_OPT_ACT_2_DU))),
    // AORIST_OPT_ACT_1_PL, from AORIST_OPT_ACT_1_SG.
    relation!(AORIST_OPT_ACT_1_PL, [AORIST_OPT_ACT_1_SG], [("~ην", "~μεν"), ("~ῐ", "~εν")], rules {
        "" => [1 1250, 0 15],
        "ν" => [0 15],
        "ῐ" => [1 1250],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_SG, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_OPT_ACT_2_SG, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ειᾰς"), ("~ῑ~ον", "~ι~ειᾰς"), ("~ῡ~ον", "~υ~ειᾰς"), ("~ηθῐ", "~αιης"), ("~ωθῐ", "~οιης"), ("~ᾱθῐ", "~αιης"), ("~ῡθῐ", "~ῠοις"), ("~ες", "~οις"), ("~ον", "~ειᾰς"), ("ον~", "ειᾰς~"), ("~ε", "~οις"), ("~ς", "~ιης")], rules {
        "" => [8 1145, 10 85, 3 7, 1 4, 2 3, 4 3, 0 2, 7 2, 9 2, 11 2, 5 1, 6 1],
        "ε" => [10 85],
        "ν" => [8 1145, 1 4, 2 3, 0 2, 9 2],
        "ῡξον" => [8 5, 2 2],
        "ψον" => [8 59, 1 3],
        "ς" => [7 2, 11 2],
        "ῐ" => [3 7, 4 3, 5 1, 6 1],
        "ηθῐ" => [3 7],
        "ωθῐ" => [4 3],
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
        11 => [
            "θες",
        ],
    }, true, None),
    // AORIST_OPT_ACT_2_DU, from AORIST_OPT_ACT_1_SG.
    relation!(AORIST_OPT_ACT_2_DU, [AORIST_OPT_ACT_1_SG], [("~ην", "~τον"), ("~μῐ", "~τον")], rules {
        "" => [1 1250, 0 15],
        "ν" => [0 15],
        "ῐ" => [1 1250],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_PL, from AORIST_OPT_ACT_1_SG.
    relation!(AORIST_OPT_ACT_2_PL, [AORIST_OPT_ACT_1_SG], [("~ην", "~τε"), ("~μῐ", "~τε")], rules {
        "" => [1 1250, 0 15],
        "ν" => [0 15],
        "ῐ" => [1 1250],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_SG, from AORIST_OPT_ACT_2_SG.
    relation!(AORIST_OPT_ACT_3_SG, [AORIST_OPT_ACT_2_SG], [("~αισ", "~ειε"), ("~ᾰς", "~ε"), ("~ς", "~")], rules {
        "" => [1 1158, 2 106, 0 1],
        "ης" => [2 15],
        "ις" => [2 91],
        "ᾰς" => [1 1158],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_DU, from AORIST_OPT_ACT_1_SG.
    relation!(AORIST_OPT_ACT_3_DU, [AORIST_OPT_ACT_1_SG], [("~ην", "~την"), ("~μῐ", "~την")], rules {
        "" => [1 1250, 0 15],
        "ν" => [0 15],
        "ῐ" => [1 1250],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_PL, from AORIST_OPT_ACT_2_SG.
    relation!(AORIST_OPT_ACT_3_PL, [AORIST_OPT_ACT_2_SG], [("~αισ", "~ειᾰν"), ("~ης", "~εν"), ("~ς", "~εν"), ("~ς", "~ν")], rules {
        "" => [3 1158, 2 91, 1 15, 0 1],
        "ης" => [1 15],
        "ις" => [2 91],
        "ᾰς" => [3 1158],
    } listed {}, true, None),
    // AORIST_OPT_MID_1_SG, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_OPT_MID_1_SG, [AORIST_SUBJ_MID_1_PL], [("~ωμεθᾰ", "~αιμην"), ("~ωμεθᾰ", "~ειμην"), ("~ωμεθᾰ", "~οιμην"), ("ω~εθᾰ", "αι~ην")], rules {
        "" => [0 1146, 2 78, 3 3, 1 2],
        "βωμεθᾰ" => [2 4],
        "γωμεθᾰ" => [2 4],
        "δωμεθᾰ" => [2 9],
        "θωμεθᾰ" => [2 7, 0 3, 1 2],
        "λωμεθᾰ" => [0 13, 2 11],
        "πωμεθᾰ" => [2 10],
        "σωμεθᾰ" => [0 852, 2 1],
        "χωμεθᾰ" => [2 11],
    } listed {
        0 => [
            "ωτρῡνωμεθᾰ", "ἀπελευθερωθωμεθᾰ", "ἀρωμεθᾰ",
        ],
        1 => [
            "θωμεθᾰ",
        ],
        2 => [
            "βᾰλωμεθᾰ", "γενωμεθᾰ", "δᾰκωμεθᾰ", "εὑρωμεθᾰ", "πτωμεθᾰ", "πῐωμεθᾰ", "τεκωμεθᾰ",
            "ἀρωμεθᾰ", "ἐξενεγκωμεθᾰ", "ἑλωμεθᾰ", "ἱκωμεθᾰ", "ὀλωμεθᾰ",
        ],
    }, true, None),
    // AORIST_OPT_MID_1_DU, from AORIST_OPT_MID_1_SG. Few or no words have it: changed as AORIST_OPT_MID_2_SG is into AORIST_OPT_MID_2_DU.
    relation!(AORIST_OPT_MID_1_DU, [AORIST_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1230],
    } listed {}, true, Some((AORIST_OPT_MID_2_SG, AORIST_OPT_MID_2_DU))),
    // AORIST_OPT_MID_1_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_1_PL, [AORIST_OPT_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~ο")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθον")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~σθε")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~το")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθην")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1229],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_1_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειην")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_DU, from AORIST_OPT_PASS_1_SG. Few or no words have it: changed as AORIST_OPT_PASS_2_SG is into AORIST_OPT_PASS_2_DU.
    relation!(AORIST_OPT_PASS_1_DU, [AORIST_OPT_PASS_1_SG], [("~ης", "~τον")], rules {
        "" => [0 985],
    } listed {}, true, Some((AORIST_OPT_PASS_2_SG, AORIST_OPT_PASS_2_DU))),
    // AORIST_OPT_PASS_1_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_1_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειμεν")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_2_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειης")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_DU, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_2_DU, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειτον")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_2_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειτε")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_SG, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_3_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειη")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_DU, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_3_DU, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειτην")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_OPT_PASS_3_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ειεν")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_2_SG, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~αιρει", "~ελε"), ("~γχᾰνε", "~χε"), ("~θῐστη", "~τᾰστησον"), ("~μβᾰνε", "~βε"), ("~μφερε", "~νενεγκον"), ("~νθᾰνε", "~θε"), ("~τρεχε", "~θρεξον"), ("~τῐθει", "~θηκον"), ("~αι~ε", "~η~ον"), ("~αινε", "~ηθῐ"), ("~αινε", "~ᾰνον"), ("~αινε", "~ᾱνον"), ("~ειπε", "~ῐπε"), ("~ᾰλλε", "~ηλον"), ("~αζε", "~ᾰσον"), ("~γνῡ", "~ξον"), ("~εχε", "~ᾰσχε"), ("~ιζε", "~ῐσον"), ("~ινε", "~νον"), ("~λλε", "~ιλον"), ("~ννῡ", "~σον"), ("~πτε", "~ψον"), ("~σκε", "~ξον"), ("~σσε", "~ξε"), ("~σσε", "~ξον"), ("~ττε", "~ξον"), ("~ᾰνε", "~ε"), ("~ᾰνε", "~ησον"), ("~ῠνε", "~ῡνον"), ("~ῳζε", "~ωσον"), ("πῐμ~", "~σον"), ("τ~φε", "θ~ψον"), ("~βε", "~ψον"), ("~γε", "~ξον"), ("~δε", "~σον"), ("~εε", "~ησον"), ("~ει", "~ησον"), ("~ζε", "~γξον"), ("~ζε", "~ξον"), ("~ζε", "~σον"), ("~θε", "~σον"), ("~ιε", "~υσον"), ("~κε", "~ξον"), ("~κε", "~ον"), ("~λε", "~ον"), ("~με", "~ιμον"), ("~νε", "~ε"), ("~νε", "~σον"), ("~νῡ", "~σον"), ("~ου", "~ωσον"), ("~πε", "~ψον"), ("~σε", "~ον"), ("~φε", "~ψον"), ("~χε", "~ξον"), ("~ᾰε", "~ησον"), ("~ῠε", "~ῡθῐ"), ("~ῠε", "~ῡσον"), ("~ῡε", "~ῠσον"), ("~ε", "~ησον"), ("~ε", "~ον"), ("~ε", "~σον"), ("~ι", "~ον"), ("~ι", "~σον"), ("~ι", "~υσον"), ("~υ", "~σον"), ("~ᾱ", "~ησον"), ("~ᾱ", "~ᾰσον"), ("~", "~σον")], rules {
        "" => [36 233, 39 183, 60 106, 49 75, 65 56, 59 35, 24 27, 21 26, 38 22, 62 21, 67 18, 33 16, 50 15, 58 14, 11 12, 20 10, 53 10, 8 9, 40 9, 42 9, 52 9, 0 7, 15 7, 32 7, 51 7, 13 6, 18 6, 34 6, 35 6, 28 5, 3 4, 6 4, 46 4, 47 4, 54 4, 63 4, 2 3, 7 3, 9 3, 14 3, 19 3, 25 3, 37 3, 56 3, 57 3, 66 3, 1 2, 4 2, 5 2, 10 2, 12 2, 16 2, 17 2, 22 2, 23 2, 26 2, 27 2, 29 2, 30 2, 31 2, 41 2, 43 2, 44 2, 45 2, 48 2, 55 2, 61 2, 64 2],
        "ε" => [39 183, 60 106, 59 35, 24 27, 21 26, 38 22, 33 16, 50 15, 58 14, 11 12, 53 10, 8 9, 40 9, 42 9, 52 9, 32 7, 51 7, 13 6, 18 6, 34 6, 35 6, 28 5, 3 4, 6 4, 46 4, 47 4, 54 4, 9 3, 14 3, 19 3, 25 3, 37 3, 56 3, 57 3, 1 2, 4 2, 5 2, 10 2, 12 2, 16 2, 17 2, 22 2, 23 2, 26 2, 27 2, 29 2, 31 2, 41 2, 43 2, 44 2, 45 2, 55 2, 67 1],
        "βε" => [32 7],
        "γε" => [33 16],
        "δε" => [34 6, 58 1, 67 1],
        "εε" => [35 6, 60 2, 59 1],
        "ζε" => [39 183, 38 22, 14 3, 37 3, 17 2, 29 2, 58 2],
        "αζε" => [14 3, 39 2],
        "ιζε" => [39 7, 17 2],
        "ῐζε" => [39 101, 38 6],
        "ῳζε" => [29 2],
        "θε" => [40 9],
        "ιε" => [60 4, 41 2],
        "κε" => [42 9, 22 2, 43 2, 58 1],
        "λε" => [13 6, 58 6, 19 3, 44 2],
        "ᾰλλε" => [13 6],
        "με" => [45 2],
        "νε" => [59 24, 11 12, 8 8, 18 6, 28 5, 3 4, 46 4, 47 4, 9 3, 1 2, 5 2, 10 2, 26 2, 27 2],
        "ινε" => [11 12, 8 8, 18 6, 59 4, 9 3, 10 2],
        "εινε" => [59 3],
        "μνε" => [46 3],
        "ᾰνε" => [3 4, 1 2, 5 2, 26 2, 27 2, 47 1],
        "βᾰνε" => [3 4],
        "ῠνε" => [28 5],
        "ῡνε" => [59 17, 47 2],
        "ξε" => [58 2, 59 1],
        "πε" => [50 15, 12 2],
        "ρε" => [59 9, 4 2, 58 2, 8 1, 60 1],
        "ειρε" => [59 7],
        "σε" => [24 27, 51 7, 23 2],
        "τε" => [21 26, 25 3],
        "πτε" => [21 26],
        "ττε" => [25 3],
        "υε" => [60 73],
        "φε" => [52 9, 31 2],
        "χε" => [53 10, 6 4, 16 2],
        "εχε" => [6 4, 16 2],
        "ᾰε" => [54 4],
        "ῑε" => [60 5],
        "ῠε" => [60 4, 56 3, 55 2],
        "ῡε" => [60 14, 57 3],
        "η" => [67 7, 2 3, 30 2],
        "τη" => [2 3],
        "ι" => [36 233, 62 21, 0 7, 63 4, 7 3, 61 2],
        "γει" => [36 31],
        "θει" => [36 13, 7 3],
        "ῐθει" => [7 3],
        "λει" => [36 14, 62 11, 61 1, 63 1],
        "ᾰλει" => [62 9, 36 1],
        "ρει" => [36 35, 0 7, 63 1],
        "ιρει" => [0 7, 36 2],
        "υ" => [49 75, 64 2],
        "ᾱ" => [65 56, 67 10, 66 3],
        "ῐᾱ" => [67 4, 65 2],
        "ῡ" => [20 10, 15 7, 48 2],
        "γνῡ" => [15 7],
        "ννῡ" => [20 10],
    } listed {
        38 => [
            "σφῡζε",
        ],
        44 => [
            "σκῡλλε",
        ],
        47 => [
            "κᾰτᾰδῡνε",
        ],
        61 => [
            "χει",
        ],
        62 => [
            "ζει", "ξει",
        ],
        63 => [
            "δῐαρρει", "νει", "πλει", "πνει",
        ],
        64 => [
            "ἀρου", "ἐκλῠτρου",
        ],
        65 => [
            "ὠχρῐᾱ",
        ],
        66 => [
            "σπᾱ",
        ],
        67 => [
            "μειδιᾱ",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_ACT_2_DU, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_DU, [AORIST_IMPERATIVE_ACT_2_SG], [("~ᾱ~ον", "~α~ᾰτον"), ("~ῑ~ον", "~ι~ᾰτον"), ("~ῡ~ον", "~υ~ᾰτον"), ("~θῐ", "~τον"), ("~ον", "~ᾰτον"), ("~ς", "~τον"), ("~", "~τον"), ("~", "ᾰτ~")], rules {
        "" => [4 1145, 6 85, 3 12, 5 6, 1 4, 2 3, 0 2, 7 2],
        "ε" => [6 85],
        "ν" => [4 1145, 1 4, 2 3, 0 2, 7 2],
        "ῡξον" => [4 5, 2 2],
        "ψον" => [4 59, 1 3],
        "ς" => [5 6],
        "ῐ" => [3 12],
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
    // AORIST_IMPERATIVE_ACT_2_PL, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_2_PL, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1263],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_SG, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_SG, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1265],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_DU, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_DU, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1265],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_PL, from AORIST_OPT_ACT_3_PL.
    relation!(AORIST_IMPERATIVE_ACT_3_PL, [AORIST_OPT_ACT_3_PL], [("~αιεν", "~ᾰντων"), ("~ειᾰν", "~ᾰντων"), ("~ιεν", "~ντων"), ("ει~", "~των")], rules {
        "" => [1 1155, 2 97, 0 7, 3 2],
        "εν" => [2 97, 0 7],
        "αιεν" => [0 7],
        "οιεν" => [2 96],
        "ᾰν" => [1 1155, 3 2],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_2_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_IMPERATIVE_MID_2_SG, [AORIST_OPT_MID_1_SG], [("~αιμην", "~ω"), ("~ειμην", "~ου"), ("~ιμην", "~υ"), ("~μην", "~")], rules {
        "" => [3 1135, 2 78, 0 3, 1 2],
        "αιμην" => [3 1135, 0 3],
        "ταιμην" => [0 2, 3 1],
        "ειμην" => [1 2],
        "οιμην" => [2 78],
    } listed {
        0 => [
            "ξῠσταιμην", "ἀπᾰνᾰσταιμην",
        ],
        1 => [
            "θειμην",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_DU, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_IMPERATIVE_MID_2_DU, [AORIST_SUBJ_MID_1_PL], [("~ωμεθᾰ", "~εσθον"), ("~ωμεθᾰ", "~οσθον"), ("~ωμεθᾰ", "~ᾰσθον"), ("ωμε~ᾰ", "ᾰσ~ον")], rules {
        "" => [2 1146, 0 78, 3 3, 1 2],
        "βωμεθᾰ" => [0 4],
        "γωμεθᾰ" => [0 4],
        "δωμεθᾰ" => [0 7, 1 2],
        "θωμεθᾰ" => [0 9, 2 3],
        "λωμεθᾰ" => [2 13, 0 11],
        "πωμεθᾰ" => [0 10],
        "σωμεθᾰ" => [2 852, 0 1],
        "χωμεθᾰ" => [0 11],
    } listed {
        0 => [
            "βᾰλωμεθᾰ", "γενωμεθᾰ", "δᾰκωμεθᾰ", "εὑρωμεθᾰ", "πτωμεθᾰ", "πῐωμεθᾰ", "τεκωμεθᾰ",
            "ἐξενεγκωμεθᾰ", "ἑλωμεθᾰ", "ἱκωμεθᾰ", "ὀλωμεθᾰ",
        ],
        1 => [
            "δωμεθᾰ",
        ],
        2 => [
            "ἀπελευθερωθωμεθᾰ",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_PL, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_2_PL, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_SG, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_SG, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_DU, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_DU, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1230],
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
    relation!(AORIST_IMPERATIVE_PASS_2_SG, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ηθῐ"), ("~ω", "~ητῐ")], rules {
        "" => [1 939, 0 44],
        "βω" => [0 2],
        "γω" => [0 7],
        "θω" => [1 939, 0 6],
        "τεθω" => [0 2, 1 1],
        "λω" => [0 5],
        "νω" => [0 3],
        "πω" => [0 5],
        "ρω" => [0 5],
        "σω" => [0 2],
        "φω" => [0 6],
        "ῠω" => [0 3],
    } listed {
        0 => [
            "βλᾰβω", "δοθω", "ξῠστᾰθω", "τεθω", "ἀπορηθησω", "ἡβησω",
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
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_DU, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_DU, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ητων")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_PL, from AORIST_SUBJ_PASS_1_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_PL, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~εντων")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // PERFECT_IND_ACT_1_SG, from AORIST_IND_ACT_3_SG.
    relation!(PERFECT_IND_ACT_1_SG, [AORIST_IND_ACT_3_SG], [("~εκᾰλεσε", "~ᾰκεκληκᾰ"), ("~ηνεγκε", "~ενηνοχᾰ"), ("~ει~ε", "~ᾰ~κᾰ"), ("~ειλε", "~ῃρηκᾰ"), ("~ηλθε", "~εληλῠθᾰ"), ("~λᾰβε", "~ιληφᾰ"), ("ἐ~ισε", "~δοικᾰ"), ("ἐ~ῑνε", "κε~ῐκᾰ"), ("ἐ~ῡσε", "κε~ῠκᾰ"), ("~εβη", "~ᾰβεβηκᾰ"), ("~ησε", "~ᾰ"), ("~ησε", "~ᾰκᾰ"), ("~ιδε", "~ωρᾱκᾰ"), ("η~σε", "ε~κᾰ"), ("ἐ~ξε", "δε~χᾰ"), ("ἐ~ξε", "ε~χᾰ"), ("ἐ~ξε", "κε~γᾰ"), ("ἐ~ξε", "με~χᾰ"), ("ἐ~ξε", "πε~γᾰ"), ("ἐ~ξε", "πε~χᾰ"), ("ἐ~ξε", "τε~χᾰ"), ("ἐ~σε", "~κᾰ"), ("ἐ~σε", "βε~κᾰ"), ("ἐ~σε", "γε~κᾰ"), ("ἐ~σε", "δε~κᾰ"), ("ἐ~σε", "κε~κᾰ"), ("ἐ~σε", "λε~κᾰ"), ("ἐ~σε", "με~κᾰ"), ("ἐ~σε", "νε~κᾰ"), ("ἐ~σε", "πε~κᾰ"), ("ἐ~σε", "σε~κᾰ"), ("ἐ~σε", "τε~κᾰ"), ("ἐ~ψε", "βε~φᾰ"), ("ἐ~ψε", "κε~φᾰ"), ("~ξε", "~κᾰ"), ("~ξε", "~χᾰ"), ("~πε", "~ρηκᾰ"), ("~σε", "~κᾰ"), ("~σε", "δε~κᾰ"), ("~ψε", "~φᾰ"), ("ἐ~ε", "δε~ᾰ"), ("ἐ~ε", "κε~ᾰ"), ("ἐ~ε", "τε~ᾰ"), ("~ε", "~ηκᾰ"), ("~ε", "~κᾰ"), ("ἐ~", "βε~κᾰ"), ("~", "~κᾰ")], rules {
        "" => [37 226, 29 84, 25 64, 31 48, 26 44, 24 27, 27 25, 22 14, 28 9, 35 8, 30 7, 43 7, 3 5, 23 5, 39 5, 1 4, 4 4, 14 4, 18 4, 33 4, 0 3, 2 3, 8 3, 10 3, 11 3, 20 3, 21 3, 36 3, 42 3, 5 2, 6 2, 7 2, 9 2, 12 2, 13 2, 15 2, 16 2, 17 2, 19 2, 32 2, 34 2, 38 2, 40 2, 41 2, 44 2, 45 2, 46 2],
        "βε" => [5 2],
        "δε" => [12 2],
        "θε" => [4 4],
        "κε" => [1 4, 40 1, 42 1],
        "λε" => [3 5, 2 1, 42 1],
        "νε" => [7 2, 41 1],
        "ξε" => [35 8, 14 4, 18 4, 20 3, 15 2, 16 2, 17 2, 19 2, 34 2],
        "πε" => [36 3],
        "ρε" => [2 2, 44 2, 42 1, 43 1],
        "σε" => [37 226, 29 84, 25 64, 31 48, 26 44, 24 27, 27 25, 22 14, 28 9, 30 7, 23 5, 0 3, 8 3, 10 3, 11 3, 21 3, 6 2, 13 2, 38 2, 40 1, 41 1],
        "εσε" => [0 3, 37 3, 29 1, 31 1],
        "τησε" => [37 14, 29 4, 11 3, 31 3, 25 2, 26 2, 38 2, 27 1],
        "εισε" => [6 2, 37 2, 25 1, 29 1, 30 1],
        "ἐνευσε" => [28 2],
        "ῡσε" => [37 4, 8 3, 24 2, 31 2, 25 1, 27 1],
        "χε" => [43 5],
        "ψε" => [39 5, 33 4, 32 2],
        "η" => [9 2, 45 1, 46 1],
    } listed {
        24 => [
            "ἐδῐψησε",
        ],
        25 => [
            "ἐκρεμᾰσε",
        ],
        29 => [
            "ἐπεισε",
        ],
        37 => [
            "ἐζωσε", "ἐσπευσε", "ἐσπᾰσε", "ἐστησε", "ἐστρωσε",
        ],
        39 => [
            "ἐρρῑψε",
        ],
        40 => [
            "ἐδωκε",
        ],
    }, false, None),
    // PERFECT_IND_ACT_1_DU, from PERFECT_IND_ACT_1_PL. Few or no words have it: changed as PERFECT_IND_ACT_3_PL is into PERFECT_IND_ACT_3_DU.
    relation!(PERFECT_IND_ACT_1_DU, [PERFECT_IND_ACT_1_PL], [("~ᾱσῐ", "~ᾰτον")], rules {
        "" => [0 913],
    } listed {}, true, Some((PERFECT_IND_ACT_3_PL, PERFECT_IND_ACT_3_DU))),
    // PERFECT_IND_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IND_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~τον", "~μεν")], rules {
        "" => [0 912],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_2_SG, [PERFECT_IND_ACT_1_SG], [("~", "~ς")], rules {
        "" => [0 911],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_DU, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_2_DU, [PERFECT_IND_ACT_1_SG], [("~", "~τον")], rules {
        "" => [0 911],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_PL, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_IND_ACT_2_PL, [PERFECT_IND_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 913],
    } listed {}, true, None),
    // PERFECT_IND_ACT_3_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_3_SG, [PERFECT_IND_ACT_1_SG], [("~ᾰ", "~ε")], rules {
        "" => [0 911],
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
        "" => [0 913],
    } listed {}, true, None),
    // PERFECT_IND_MID_1_SG, from PERFECT_IND_MID_3_SG.
    relation!(PERFECT_IND_MID_1_SG, [PERFECT_IND_MID_3_SG], [("~κται", "~γμαι"), ("~κται", "~μαι"), ("~νται", "~σμαι"), ("~πται", "~μαι"), ("~πται", "~μμαι"), ("~ται", "~μαι")], rules {
        "" => [5 809, 0 75, 4 41, 2 23, 3 3, 1 2],
        "ηται" => [5 333],
        "κται" => [0 75, 1 2],
        "γκται" => [1 2],
        "νται" => [2 23],
        "πται" => [4 41, 3 3],
        "σται" => [5 226],
        "υται" => [5 60],
        "ωται" => [5 79],
    } listed {
        1 => [
            "ἐληλεγκται", "ἐφθεγκται",
        ],
    }, true, None),
    // PERFECT_IND_MID_1_DU, from PERFECT_IND_MID_1_PL. Few or no words have it: changed as PERFECT_IND_MID_2_PL is into PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_1_DU, [PERFECT_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 958],
    } listed {}, true, Some((PERFECT_IND_MID_2_PL, PERFECT_IND_MID_2_DU))),
    // PERFECT_IND_MID_1_PL, from PERFECT_IND_MID_1_SG.
    relation!(PERFECT_IND_MID_1_PL, [PERFECT_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 958],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_MID_2_SG, [PERFECT_IND_ACT_1_SG], [("~ᾰτηκᾰ", "~ατησαι"), ("~οιπᾰ", "~ειψαι"), ("~γκᾰ", "~νσαι"), ("~εκᾰ", "~ησαι"), ("~ονᾰ", "~ενησαι"), ("~οφᾰ", "~αψαι"), ("~οχᾰ", "~εξαι"), ("~οχᾰ", "~εσαι"), ("~ωκᾰ", "~οσαι"), ("~γᾰ", "~ξαι"), ("~θᾰ", "~σαι"), ("~κᾰ", "~ξαι"), ("~κᾰ", "~σαι"), ("~πᾰ", "~ψαι"), ("~φᾰ", "~ψαι"), ("~χᾰ", "~ξαι"), ("~ᾰ", "~εσαι"), ("~ᾰ", "~σαι")], rules {
        "" => [12 613, 15 23, 14 17, 4 11, 6 5, 9 5, 11 5, 2 4, 0 2, 1 2, 3 2, 5 2, 7 2, 8 2, 10 2, 13 2, 16 2, 17 2],
        "γᾰ" => [9 5],
        "θᾰ" => [10 2],
        "κᾰ" => [12 613, 11 5, 2 4, 0 2, 3 2, 8 2],
        "γκᾰ" => [2 4],
        "εκᾰ" => [12 6, 3 2, 11 1],
        "ᾰτηκᾰ" => [0 2, 12 1],
        "νᾰ" => [4 11, 17 1],
        "πᾰ" => [1 2, 13 2, 17 1],
        "ρᾰ" => [16 2],
        "φᾰ" => [14 17, 5 2],
        "χᾰ" => [15 23, 6 5, 7 2],
        "οχᾰ" => [6 5, 7 2, 15 1],
    } listed {
        5 => [
            "ἐστροφᾰ",
        ],
        7 => [
            "ξυνενηνοχᾰ", "συνενηνοχᾰ",
        ],
        8 => [
            "δεδωκᾰ", "πεπωκᾰ",
        ],
        11 => [
            "πεφῠλᾰκᾰ", "τετηκᾰ", "ἐξενηνεικᾰ",
        ],
        15 => [
            "δεδοχᾰ",
        ],
        17 => [
            "δῐᾰλελοιπᾰ",
        ],
    }, true, None),
    // PERFECT_IND_MID_2_DU, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_DU, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~χθον"), ("~σο", "~θον"), ("~ψο", "~φθον"), ("~ο", "~θον")], rules {
        "" => [3 791, 0 79, 2 45, 1 42],
        "ξο" => [0 79],
        "σο" => [3 791, 1 42],
        "ησο" => [3 339],
        "λσο" => [1 6],
        "νσο" => [1 23],
        "ρσο" => [1 13],
        "υσο" => [3 69],
        "ωσο" => [3 83],
        "ᾰσο" => [3 81],
        "ῐσο" => [3 102],
        "ψο" => [2 45],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_PL, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_2_PL, [PERFECT_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 958],
    } listed {}, true, None),
    // PERFECT_IND_MID_3_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_3_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~κται"), ("~σο", "~ται"), ("~ψο", "~πται"), ("~ο", "~ται")], rules {
        "" => [1 607, 3 226, 0 79, 2 45],
        "ξο" => [0 79],
        "σο" => [1 607, 3 226],
        "ησο" => [1 333, 3 6],
        "πρησο" => [3 2],
        "ισο" => [3 11, 1 7],
        "νσο" => [1 23],
        "ρσο" => [1 13],
        "υσο" => [1 60, 3 9],
        "ωσο" => [1 79, 3 4],
        "ϊσο" => [3 4],
        "ᾰσο" => [3 66, 1 15],
        "τᾰσο" => [1 9, 3 7],
        "ᾱσο" => [1 16],
        "ῐσο" => [3 98, 1 4],
        "ψο" => [2 45],
    } listed {
        1 => [
            "βεβᾰσο", "κεκρῐσο", "πεφᾰσο", "πᾰρᾰτεθεισο", "τεθεισο", "ἐπῐτεθεισο",
        ],
        3 => [
            "δεδασο", "δεδοξασο", "δῐᾰλελοιπσο", "εἱλκῠσο", "κεκῠλῑσο", "λελησο", "νενασο",
            "πεπλησο", "πεπρησο", "πεπῠσο", "πᾰρᾰκεκελευσο", "ἀληλεσο", "ἀποτεθραυσο", "ἐγνωσο",
            "ἐδηδεσο", "ἐμημεσο", "ἐμπεπρησο", "ἐσχασο", "ᾐδεσο",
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
    relation!(PERFECT_IND_MID_3_PL, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~γᾰται"), ("~ξο", "~κᾰται"), ("~ξο", "~χᾰται"), ("~σο", "~δᾰται"), ("~σο", "~ζᾰται"), ("~σο", "~θᾰται"), ("~σο", "~νται"), ("~σο", "~τᾰται"), ("~σο", "~ᾰται"), ("~ψο", "~πᾰται"), ("~ψο", "~φᾰται"), ("~ο", "~ᾰται")], rules {
        "" => [6 565, 3 138, 11 78, 0 46, 8 41, 9 24, 2 21, 10 20, 1 12, 5 4, 4 3, 7 3],
        "ξο" => [0 46, 2 21, 1 12],
        "σο" => [6 565, 3 138, 11 78, 8 41, 5 4, 4 3, 7 3],
        "εσο" => [11 8, 6 7, 3 1],
        "ησο" => [6 333, 11 4, 3 1, 5 1],
        "ισο" => [11 9, 6 7, 3 2],
        "λσο" => [8 6],
        "νσο" => [8 22],
        "ρσο" => [8 13],
        "υσο" => [6 60, 11 7, 3 2],
        "ωσο" => [6 79, 5 2, 11 2],
        "ᾰσο" => [3 45, 11 18, 6 15, 4 2, 5 1],
        "ρπᾰσο" => [4 2],
        "τᾰσο" => [6 9, 3 6, 11 1],
        "ῐᾰσο" => [3 10],
        "ᾱσο" => [6 16],
        "ῐσο" => [3 83, 11 14, 6 4, 4 1],
        "ψο" => [9 24, 10 20],
    } listed {
        0 => [
            "ἐρξο",
        ],
        1 => [
            "δεδειξο", "δεδηξο", "δεδῐδᾰξο", "πεπλεξο", "πεπῐεξο", "πεφῠλᾰξο", "τετεξο", "τετηξο",
            "ἐξενηνειξο", "ἐσκῡλευξο", "ἡβηξο",
        ],
        2 => [
            "δεδοξο", "εἰληξο", "ηὐξο", "τετευξο", "ἐληλεγξο", "ἐπενηνεξο", "ἐπτῠξο", "ἐρξο",
            "ἐψῠξο",
        ],
        3 => [
            "ἐμπεπρησο",
        ],
        4 => [
            "βᾰπτῐσο",
        ],
        5 => [
            "λελησο", "λελᾰσο",
        ],
        6 => [
            "βεβᾰσο", "κεκρῐσο", "πεφᾰσο",
        ],
        7 => [
            "δεδασο", "δῐᾰλελοιπσο",
        ],
        10 => [
            "εἰληψο", "νενῐψο", "ξῠνειληψο", "ἀληλῐψο", "ἐσκηψο", "ἐστραψο",
        ],
        11 => [
            "δεδοξασο", "εἱλκῠσο", "εὐηγγελισο", "κεκρεμᾰσο", "κεκῠλῑσο", "νενασο", "πεπλησο",
            "πεπρησο", "πεπᾰσο", "πεπῠσο", "πᾰρᾰκεκελευσο", "τετισο", "ἀληλεσο", "ἀποτεθραυσο",
            "ἐγνωσο", "ἐδηδεσο", "ἐμημεσο", "ἐπτισο", "ἐσπεισο", "ἐστοχᾰσο", "ἐσχασο", "ἠρᾰσο",
            "ὑσο", "ᾐδεσο", "ῥερᾰντῐσο",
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
        "" => [0 935],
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
        "" => [0 913],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_1_DU, from PERFECT_SUBJ_ACT_1_SG. Few or no words have it: changed as PERFECT_SUBJ_ACT_2_SG is into PERFECT_SUBJ_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_DU, [PERFECT_SUBJ_ACT_1_SG], [("~ῃς", "~ητον")], rules {
        "" => [0 913],
    } listed {}, true, Some((PERFECT_SUBJ_ACT_2_SG, PERFECT_SUBJ_ACT_2_DU))),
    // PERFECT_SUBJ_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ωμεν")], rules {
        "" => [0 913],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ῃς")], rules {
        "" => [0 913],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_DU, from PERFECT_IND_ACT_3_PL.
    relation!(PERFECT_SUBJ_ACT_2_DU, [PERFECT_IND_ACT_3_PL], [("~ᾱσῐ", "~ητον")], rules {
        "" => [0 913],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ητε")], rules {
        "" => [0 913],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_3_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_3_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ῃ")], rules {
        "" => [0 913],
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
        "" => [0 912],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_1_SG, from PERFECT_IND_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_1_SG, [PERFECT_IND_MID_1_SG], [("~αι", "~ένος ὦ")], rules {
        "" => [0 953],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_1_DU, from PERFECT_SUBJ_MID_1_SG. Few or no words have it: changed as PERFECT_SUBJ_MID_2_SG is into PERFECT_SUBJ_MID_2_DU.
    relation!(PERFECT_SUBJ_MID_1_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ᾖς", "~ω ἦτον")], rules {
        "" => [0 957],
    } listed {}, true, Some((PERFECT_SUBJ_MID_2_SG, PERFECT_SUBJ_MID_2_DU))),
    // PERFECT_SUBJ_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ὦμεν"), ("~ς", "~ς")], rules {
        "" => [0 957, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖς")], rules {
        "" => [1 957, 0 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω ἦτον"), ("~ς", "~ς")], rules {
        "" => [0 957, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ἦτε"), ("~ς", "~ς")], rules {
        "" => [0 957, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖ")], rules {
        "" => [1 957, 0 1],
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
        "" => [0 957, 1 1],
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
        "" => [0 934],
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
        "" => [0 911],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_1_DU, from PERFECT_OPT_ACT_1_PL. Few or no words have it: changed as PERFECT_OPT_ACT_2_PL is into PERFECT_OPT_ACT_2_DU.
    relation!(PERFECT_OPT_ACT_1_DU, [PERFECT_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 913],
    } listed {}, true, Some((PERFECT_OPT_ACT_2_PL, PERFECT_OPT_ACT_2_DU))),
    // PERFECT_OPT_ACT_1_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_1_PL, [PERFECT_OPT_ACT_1_SG], [("~ην", "~μεν"), ("~ῐ", "~εν")], rules {
        "" => [1 911, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 911],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_SG, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_SG, [PERFECT_OPT_ACT_1_SG], [("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [0 911, 1 2],
        "ν" => [1 2],
        "ῐ" => [0 911],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_DU, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_DU, [PERFECT_OPT_ACT_1_SG], [("~ην", "~τον"), ("~μῐ", "~τον")], rules {
        "" => [1 911, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 911],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_PL, [PERFECT_OPT_ACT_1_SG], [("~ην", "~τε"), ("~μῐ", "~τε")], rules {
        "" => [1 911, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 911],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_SG, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_SG, [PERFECT_OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 911, 1 2],
        "ν" => [1 2],
        "ῐ" => [0 911],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_DU, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_DU, [PERFECT_OPT_ACT_1_SG], [("~ην", "~την"), ("~μῐ", "~την")], rules {
        "" => [1 910, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 910],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_3_PL, [PERFECT_OPT_ACT_1_SG], [("~ην", "~εν"), ("~μῐ", "~εν")], rules {
        "" => [1 911, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 911],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴην")], rules {
        "" => [1 957, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_DU, from PERFECT_OPT_MID_1_SG. Few or no words have it: changed as PERFECT_OPT_MID_2_SG is into PERFECT_OPT_MID_2_DU.
    relation!(PERFECT_OPT_MID_1_DU, [PERFECT_OPT_MID_1_SG], [("~ος εἴης", "~ω εἴητον")], rules {
        "" => [0 957],
    } listed {}, true, Some((PERFECT_OPT_MID_2_SG, PERFECT_OPT_MID_2_DU))),
    // PERFECT_OPT_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴημεν"), ("~ς", "~ς")], rules {
        "" => [0 957, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴης")], rules {
        "" => [1 957, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἴητον"), ("~ς", "~ς")], rules {
        "" => [0 957, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴητε"), ("~ς", "~ς")], rules {
        "" => [0 957, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴη")], rules {
        "" => [1 957, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἰήτην"), ("~ς", "~ς")], rules {
        "" => [0 957, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴησᾰν"), ("~ς", "~ς")], rules {
        "" => [0 957, 1 1],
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
        "" => [0 934],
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
        "" => [1 911, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 911],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_2_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_2_PL, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰτε"), ("~οιμῐ", "~ετε")], rules {
        "" => [1 911, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 911],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_SG, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_3_SG, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰτω"), ("~οιμῐ", "~ετω")], rules {
        "" => [1 911, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 911],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_DU, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_3_DU, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰτων"), ("~οιμῐ", "~ετων")], rules {
        "" => [1 911, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 911],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_PL, from PERFECT_OPT_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_3_PL, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰντων"), ("~ιμῐ", "~ντων")], rules {
        "" => [1 910, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 910],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_2_SG, from PERFECT_IND_MID_2_SG.
    relation!(PERFECT_IMPERATIVE_MID_2_SG, [PERFECT_IND_MID_2_SG], [("~αι", "~ο"), ("~εἶ", "~ἴσθῐ")], rules {
        "" => [0 956, 1 1],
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
        "" => [0 958],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_3_DU, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IMPERATIVE_MID_3_DU, [PERFECT_IND_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 958],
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
    relation!(PLUPERFECT_ACT_1_SG, [PLUPERFECT_MID_2_SG], [("~α~σο", "~ᾰ~κειν"), ("~ειψο", "~οιπειν"), ("~εξο", "~οχειν"), ("~νσο", "~γκειν"), ("~ξο", "~κειν"), ("~ξο", "~χειν"), ("~σο", "~ειν"), ("~σο", "~θειν"), ("~σο", "~ιν"), ("~σο", "~κειν"), ("~σο", "ἐ‹~κειν"), ("~ψο", "~φειν"), ("~ο", "~ειν")], rules {
        "" => [9 469, 5 16, 11 9, 4 4, 0 3, 1 3, 2 3, 3 2, 6 2, 7 2, 8 2, 10 2, 12 2],
        "ξο" => [5 16, 4 4, 2 3],
        "εξο" => [2 3],
        "σο" => [9 469, 0 3, 3 2, 6 2, 7 2, 8 2, 10 2, 12 2],
        "εσο" => [9 3, 8 2],
        "ελησο" => [7 2, 9 2, 12 1],
        "ατησο" => [0 2, 9 1],
        "νσο" => [3 2, 6 1],
        "ψο" => [11 9, 1 3],
        "ιψο" => [1 3],
    } listed {
        7 => [
            "ἐλελησο",
        ],
        8 => [
            "ὀρωρεσο",
        ],
        10 => [
            "ὀμωμοσο",
        ],
        12 => [
            "ἐπελελησο",
        ],
    }, false, None),
    // PLUPERFECT_ACT_1_DU, from PLUPERFECT_ACT_1_SG. Few or no words have it: changed as PLUPERFECT_ACT_2_SG is into PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_1_DU, [PLUPERFECT_ACT_1_SG], [("~ις", "~τον")], rules {
        "" => [0 621],
    } listed {}, true, Some((PLUPERFECT_ACT_2_SG, PLUPERFECT_ACT_2_DU))),
    // PLUPERFECT_ACT_1_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_1_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~μεν")], rules {
        "" => [0 621],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_SG, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_SG, [PLUPERFECT_ACT_1_SG], [("~ν", "~ς")], rules {
        "" => [0 621],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_DU, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_DU, [PLUPERFECT_ACT_1_SG], [("~ιν", "~τον")], rules {
        "" => [0 621],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~τε")], rules {
        "" => [0 621],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_SG, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_SG, [PLUPERFECT_ACT_1_SG], [("~ν", "~")], rules {
        "" => [0 621],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_DU, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_DU, [PLUPERFECT_ACT_1_SG], [("~ιν", "~την")], rules {
        "" => [0 621],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~σᾰν")], rules {
        "" => [0 621],
    } listed {}, true, None),
    // PLUPERFECT_MID_1_SG, from PLUPERFECT_MID_1_PL.
    relation!(PLUPERFECT_MID_1_SG, [PLUPERFECT_MID_1_PL], [("~εθᾰ", "~ην")], rules {
        "" => [0 643],
    } listed {}, true, None),
    // PLUPERFECT_MID_1_DU, from PLUPERFECT_MID_1_PL. Few or no words have it: changed as PLUPERFECT_MID_2_PL is into PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_1_DU, [PLUPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 643],
    } listed {}, true, Some((PLUPERFECT_MID_2_PL, PLUPERFECT_MID_2_DU))),
    // PLUPERFECT_MID_1_PL, from PERFECT_IND_MID_1_PL.
    relation!(PLUPERFECT_MID_1_PL, [PERFECT_IND_MID_1_PL], [("~ᾰκεκλημεθᾰ", "~εκεκλημεθᾰ"), ("κε~", "ἐ~"), ("με~", "ἐ~"), ("πε~", "ἐ~"), ("~", "~"), ("~", "ἐ‹~")], rules {
        "" => [5 338, 4 248, 3 5, 1 3, 0 2, 2 2],
        "κλημεθᾰ" => [0 2, 5 1],
        "ᾰσμεθᾰ" => [4 22, 5 21, 3 5, 1 3, 2 2],
        "υμεθᾰ" => [5 28, 4 1],
    } listed {
        4 => [
            "δῐῃρημεθᾰ", "εσχημεθᾰ", "εἰλεγμεθᾰ", "εἱλκῠσμεθᾰ", "εἱμεθᾰ", "εῳγμεθᾰ", "κεκᾰλῠμμεθᾰ",
            "κᾰθεωρᾱμεθᾰ", "πεπᾰσμεθᾰ", "ρρηρρηγμεθᾰ", "ἀλᾰλημεθᾰ", "ἐδηδομεθᾰ", "ἐζευγμεθᾰ",
            "ἐξηρασμεθᾰ", "ἐργμεθᾰ", "ἐρρᾰμεθᾰ", "ἐρρῑμμεθᾰ", "ἐσπᾰμεθᾰ", "ἐστηρῐγμεθᾰ",
            "ἐστρωμεθᾰ", "ἐστᾰγμεθᾰ", "ἠγωνῐσμεθᾰ", "ἠκροαμεθᾰ", "ἡσσημεθᾰ", "ὀρωρεμεθᾰ",
            "ὑφῃρημεθᾰ", "ὠμοργμεθᾰ", "ὠργημεθᾰ", "ὡρμημεθᾰ", "ᾐδεσμεθᾰ",
        ],
        5 => [
            "κεκλεμμεθᾰ", "κεκᾰσμεθᾰ", "κεχρημεθᾰ", "κεχῠμεθᾰ", "μεμνημεθᾰ", "μεμῐγμεθᾰ",
            "μεμῡμεθᾰ", "πεπαιγμεθᾰ", "πεπηγμεθᾰ", "πεπᾰσμεθᾰ", "πεπῠσμεθᾰ", "πεφᾰσμεθᾰ",
        ],
    }, false, None),
    // PLUPERFECT_MID_2_SG, from PLUPERFECT_MID_3_SG.
    relation!(PLUPERFECT_MID_2_SG, [PLUPERFECT_MID_3_SG], [("~κτο", "~ξο"), ("~πτο", "~ψο"), ("~το", "~ο"), ("~το", "~σο")], rules {
        "" => [3 401, 2 177, 0 38, 1 26],
        "ητο" => [3 240],
        "κτο" => [0 38],
        "ντο" => [3 8],
        "πτο" => [1 26],
        "ρτο" => [3 8],
        "στο" => [2 177],
        "υτο" => [3 29],
        "ωτο" => [3 57],
        "ᾰτο" => [3 8],
        "ῠτο" => [3 11],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_DU, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_2_DU, [PLUPERFECT_MID_2_SG], [("~ξο", "~χθον"), ("~σο", "~θον"), ("~ψο", "~φθον"), ("~ο", "~θον")], rules {
        "" => [3 559, 0 38, 2 26, 1 19],
        "ξο" => [0 38],
        "σο" => [3 559, 1 19],
        "ησο" => [3 244],
        "λσο" => [1 3],
        "νσο" => [1 8],
        "ρσο" => [1 8],
        "ῐσο" => [3 93],
        "ψο" => [2 26],
    } listed {}, false, None),
    // PLUPERFECT_MID_2_PL, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_2_PL, [PLUPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 643],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_SG, from PLUPERFECT_MID_1_PL.
    relation!(PLUPERFECT_MID_3_SG, [PLUPERFECT_MID_1_PL], [("~γμεθᾰ", "~κτο"), ("~μμεθᾰ", "~πτο"), ("~σμεθᾰ", "~ντο"), ("~μεθᾰ", "~πτο"), ("~μεθᾰ", "~το")], rules {
        "" => [4 570, 0 38, 1 23, 2 9, 3 3],
        "γμεθᾰ" => [0 38],
        "ημεθᾰ" => [4 240],
        "μμεθᾰ" => [1 23, 3 1],
        "σμεθᾰ" => [4 177, 2 9],
        "ωμεθᾰ" => [4 57],
    } listed {
        2 => [
            "μεμηκῠσμεθᾰ", "ἐκεκρᾰτῡσμεθᾰ", "ἐξηρασμεθᾰ", "ἐπεφᾰσμεθᾰ", "ἠρυθρασμεθᾰ",
        ],
        3 => [
            "ἐπεφορμεθᾰ",
        ],
    }, true, None),
    // PLUPERFECT_MID_3_DU, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_3_DU, [PLUPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 643],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_PL, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_PL, [PLUPERFECT_MID_2_SG], [("~ξο", "~γᾰτο"), ("~ξο", "~κᾰτο"), ("~ξο", "~χᾰτο"), ("~σο", "~δᾰτο"), ("~σο", "~θᾰτο"), ("~σο", "~ντο"), ("~σο", "~ᾰτο"), ("~ψο", "~βᾰτο"), ("~ψο", "~πᾰτο"), ("~ψο", "~φᾰτο"), ("~ο", "~ᾰτο")], rules {
        "" => [5 382, 3 134, 10 39, 6 19, 0 17, 2 14, 8 13, 9 11, 1 7, 4 2, 7 2],
        "ξο" => [0 17, 2 14, 1 7],
        "σο" => [5 382, 3 134, 10 39, 6 19, 4 2],
        "εσο" => [5 5, 10 4],
        "ησο" => [5 240, 4 2, 10 2],
        "λελησο" => [4 2, 10 1],
        "ισο" => [5 5, 10 4, 3 1],
        "λσο" => [6 3],
        "νσο" => [6 8],
        "ρσο" => [6 8],
        "υσο" => [5 29, 10 5, 3 1],
        "ωσο" => [5 57, 10 2],
        "ᾰσο" => [3 46, 5 8, 10 7],
        "ῐσο" => [3 82, 10 8, 5 3],
        "ψο" => [8 13, 9 11, 7 2],
    } listed {
        1 => [
            "ἐδεδειξο", "ἐδεδηξο", "ἐδεδῐδᾰξο", "ἐκεκαρξο", "ἐτετεξο",
        ],
        2 => [
            "εἰληξο", "εῳξο", "ηὐξο", "ἐδεδεξο", "ἐδεδοξο", "ἐπενηνεξο", "ἐπτῠξο", "ἐτετευξο",
            "ἠρξο",
        ],
        4 => [
            "ἐλελησο",
        ],
        5 => [
            "ἐβεβᾰσο", "ἐκεκρῐσο", "ἐκτῐσο", "ἐρρᾰσο", "ἐσπᾰσο",
        ],
        7 => [
            "ἐπεφορψο",
        ],
        8 => [
            "ἐτετῠψο",
        ],
        9 => [
            "εἰληψο", "κεκᾰλῠψο", "προκᾰτειληψο", "ἐστεψο", "ἐτετῠψο",
        ],
        10 => [
            "εἱλκῠσο", "εὐηγγελισο", "κεκρεμᾰσο", "κεκρουσο", "κεκῠλῑσο", "πεπᾰσο", "ἀπετεθραυσο",
            "ἐγνωσο", "ἐδεδοξασο", "ἐπελελησο", "ἐπεπῠσο", "ἐρερᾰντῐσο", "ἐστοχᾰσο", "ἐσχασο",
            "ἐτεθραυσο", "ὀμωμοσο", "ᾐδεσο",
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
        "" => [0 630],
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
    relation!(FUTURE_PERFECT_IND_MID_1_SG, [PERFECT_IND_MID_2_SG], [("~ᾰσαι", "~ηξομαι"), ("~ᾰσαι", "~ησομαι"), ("~ῠσαι", "~ῡσομαι"), ("~αι", "~ομαι")], rules {
        "" => [3 41, 0 5, 2 3, 1 2],
        "ησαι" => [3 21],
        "ᾰσαι" => [0 5, 3 3, 1 2],
        "ῠσαι" => [2 3],
    } listed {}, false, None),
    // FUTURE_PERFECT_IND_MID_1_DU, from FUTURE_PERFECT_IND_MID_1_SG. Few or no words have it: changed as FUTURE_PERFECT_IND_MID_2_SG is into FUTURE_PERFECT_IND_MID_2_DU.
    relation!(FUTURE_PERFECT_IND_MID_1_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 67],
    } listed {}, true, Some((FUTURE_PERFECT_IND_MID_2_SG, FUTURE_PERFECT_IND_MID_2_DU))),
    // FUTURE_PERFECT_IND_MID_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ῃ")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εσθον")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εσθε")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εται")], rules {
        "" => [0 67],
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
        "" => [0 67],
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
        "" => [0 64],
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
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_1_DU, from FUTURE_PERFECT_OPT_MID_1_SG. Few or no words have it: changed as FUTURE_PERFECT_OPT_MID_2_SG is into FUTURE_PERFECT_OPT_MID_2_DU.
    relation!(FUTURE_PERFECT_OPT_MID_1_DU, [FUTURE_PERFECT_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 67],
    } listed {}, true, Some((FUTURE_PERFECT_OPT_MID_2_SG, FUTURE_PERFECT_OPT_MID_2_DU))),
    // FUTURE_PERFECT_OPT_MID_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιμεθᾰ")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιο")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθον")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθε")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιτο")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθην")], rules {
        "" => [0 67],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιντο")], rules {
        "" => [0 67],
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
        "" => [0 64],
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
    relation!(INFINITIVE_PRES_ACT, [IND_ACT_3_SG], [("~εισῐ", "~ῐεναι"), ("~ησῐ", "~εναι"), ("~ησῐ", "~ᾰναι"), ("~ῡσῐ", "~ῠναι"), ("~ει", "~ην"), ("~ι", "~υν"), ("~ᾳ", "~ᾱν"), ("~ῃ", "~ην"), ("~", "~ν")], rules {
        "" => [8 1252, 6 103, 5 95, 3 28, 2 22, 7 8, 1 5, 4 4, 0 3],
        "ι" => [8 1252, 5 95, 4 4],
        "ει" => [8 1252, 4 4],
        "γρει" => [4 2, 8 1],
        "οι" => [5 95],
        "ᾳ" => [6 103],
        "ῃ" => [7 8],
        "ῐ" => [3 28, 2 22, 1 5, 0 3],
        "ησῐ" => [2 22, 1 5],
        "θησῐ" => [1 4],
        "τησῐ" => [2 17],
        "ισῐ" => [0 3],
        "ῡσῐ" => [3 28],
    } listed {
        1 => [
            "ἱησῐ",
        ],
        4 => [
            "λᾰτρειει",
        ],
    }, true, None),
    // INFINITIVE_PRES_MID, from IND_MID_2_DU.
    relation!(INFINITIVE_PRES_MID, [IND_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1483],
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
    // INFINITIVE_FUT_ACT, from FUTURE_IND_ACT_2_SG.
    relation!(INFINITIVE_FUT_ACT, [FUTURE_IND_ACT_2_SG], [("~ᾳς", "~ᾱν"), ("~ς", "~ν")], rules {
        "" => [1 1106, 0 2],
        "ᾳς" => [0 2],
    } listed {
        0 => [
            "σκῐᾳς",
        ],
    }, true, None),
    // INFINITIVE_FUT_MID, from FUTURE_IND_MID_2_DU.
    relation!(INFINITIVE_FUT_MID, [FUTURE_IND_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // INFINITIVE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(INFINITIVE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθαι")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // INFINITIVE_AOR_ACT, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(INFINITIVE_AOR_ACT, [AORIST_IMPERATIVE_ACT_2_SG], [("~α~ον", "~ᾱ~αι"), ("~ι~ον", "~ῑ~αι"), ("~υ~ον", "~ῡ~αι"), ("~θῐ", "~ναι"), ("~ον", "~αι"), ("ον~", "αι~"), ("~ς", "~ιν"), ("~", "~ιν")], rules {
        "" => [4 1130, 7 84, 0 13, 3 12, 1 9, 6 3, 2 2, 5 2],
        "ε" => [7 84],
        "ν" => [4 1130, 0 13, 1 9, 2 2, 5 2],
        "νον" => [4 60, 0 6],
        "ανον" => [0 6],
        "ασον" => [0 5],
        "ησον" => [4 355],
        "ισον" => [4 11, 1 8],
        "ς" => [6 3],
        "ῐ" => [3 12],
    } listed {
        1 => [
            "καθισον",
        ],
    }, true, None),
    // INFINITIVE_AOR_MID, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(INFINITIVE_AOR_MID, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1230],
    } listed {}, true, None),
    // INFINITIVE_AOR_PASS, from AORIST_SUBJ_PASS_1_SG.
    relation!(INFINITIVE_AOR_PASS, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~ηναι")], rules {
        "" => [0 985],
    } listed {}, true, None),
    // INFINITIVE_PERF_ACT, from PERFECT_OPT_ACT_1_SG.
    relation!(INFINITIVE_PERF_ACT, [PERFECT_OPT_ACT_1_SG], [("~αιην", "~ᾰναι"), ("~οιμῐ", "~εναι")], rules {
        "" => [1 910, 0 2],
        "ν" => [0 2],
        "ῐ" => [1 910],
    } listed {}, true, None),
    // INFINITIVE_PERF_MID, from PERFECT_IND_MID_2_DU.
    relation!(INFINITIVE_PERF_MID, [PERFECT_IND_MID_2_DU], [("~ισθον", "~ῑσθαι"), ("~α~ον", "~ᾱ~αι"), ("~υ~ον", "~ῡ~αι"), ("~ον", "~αι")], rules {
        "" => [3 887, 1 17, 0 7, 2 2],
        "ανθον" => [1 3, 3 1],
        "ρθον" => [3 10, 1 3],
        "ασθον" => [1 7],
        "ησθον" => [3 326],
        "ισθον" => [3 10, 0 7],
        "αφθον" => [1 2],
    } listed {
        0 => [
            "εὐηγγελισθον", "τετισθον", "ἐπτισθον",
        ],
        1 => [
            "εἱμαρθον", "κεκαρθον", "πεφραχθον", "ἐστραφθον", "ἠρυθρανθον",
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
        "" => [0 64],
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
    relation!(PARTICIPLE_PRES_ACT, [IND_ACT_1_SG], [("~ειμι", "~ῐων"), ("~ημῐ", "~εις"), ("~ημῐ", "~ᾱς"), ("~μῐ", "~ς"), ("~", "~ν")], rules {
        "" => [4 1462, 3 28, 2 23, 1 5, 0 3],
        "ι" => [0 3],
        "ω" => [4 1462],
        "ῐ" => [3 28, 2 23, 1 5],
        "ημῐ" => [2 23, 1 5],
        "θημῐ" => [1 4],
        "τημῐ" => [2 17],
        "ῡμῐ" => [3 28],
    } listed {}, true, None),
    // PARTICIPLE_PRES_MID, from IND_MID_1_SG.
    relation!(PARTICIPLE_PRES_MID, [IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1482],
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
        "" => [0 1109],
    } listed {}, true, None),
    // PARTICIPLE_FUT_MID, from FUTURE_IND_MID_1_SG.
    relation!(PARTICIPLE_FUT_MID, [FUTURE_IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1214],
    } listed {}, true, None),
    // PARTICIPLE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(PARTICIPLE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 867],
    } listed {}, true, None),
    // PARTICIPLE_AOR_ACT, from AORIST_OPT_ACT_2_SG.
    relation!(PARTICIPLE_AOR_ACT, [AORIST_OPT_ACT_2_SG], [("~αιης", "~ᾱς"), ("~ειᾰς", "~ᾱς"), ("~αισ", "~ᾱς"), ("~ιης", "~υς"), ("~οις", "~ων"), ("ειᾰ~", "ᾱ~"), ("~ης", "~ς")], rules {
        "" => [1 1155, 4 91, 0 8, 3 4, 5 2, 6 2, 2 1],
        "ης" => [0 8, 3 4, 6 2],
        "αιης" => [0 8],
        "οιης" => [3 4],
        "ις" => [4 91],
        "ᾰς" => [1 1155, 5 2],
    } listed {
        6 => [
            "θειης",
        ],
    }, true, None),
    // PARTICIPLE_AOR_MID, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(PARTICIPLE_AOR_MID, [AORIST_IMPERATIVE_MID_2_DU], [("~εσθον", "~ομενος"), ("~σθον", "~μενος")], rules {
        "" => [1 1154, 0 76],
        "εσθον" => [0 76, 1 2],
        "ᾰσθον" => [1 1149],
    } listed {
        1 => [
            "θεσθον",
        ],
    }, true, None),
    // PARTICIPLE_AOR_PASS, from AORIST_SUBJ_PASS_1_SG.
    relation!(PARTICIPLE_AOR_PASS, [AORIST_SUBJ_PASS_1_SG], [("~ω", "~εις")], rules {
        "" => [0 984],
    } listed {}, true, None),
    // PARTICIPLE_PERF_ACT, from PERFECT_IND_ACT_2_DU.
    relation!(PARTICIPLE_PERF_ACT, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ως")], rules {
        "" => [0 913],
    } listed {}, true, None),
    // PARTICIPLE_PERF_MID, from PERFECT_IND_MID_1_SG.
    relation!(PARTICIPLE_PERF_MID, [PERFECT_IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 912],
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
        "" => [0 64],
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
