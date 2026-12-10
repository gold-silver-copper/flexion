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
        "" => [0 1868],
    } listed {}, true, Some((IND_ACT_2_PL, IND_ACT_2_DU))),
    // IND_ACT_1_PL, from PRESENT_IMPERATIVE_ACT_3_PL.
    relation!(IND_ACT_1_PL, [PRESENT_IMPERATIVE_ACT_3_PL], [("~οντων", "~μεν"), ("~ντον", "~μεν"), ("~ντων", "~μεν"), ("~ντων", "~μερ"), ("~ντω", "~μες"), ("~των", "~μεν")], rules {
        "" => [2 1847, 5 7, 0 6, 1 2, 3 2, 4 1],
        "ον" => [1 2],
        "ντων" => [2 1847, 0 6, 3 2],
        "ῐοντων" => [0 5, 2 5],
        "στων" => [5 7],
    } listed {
        0 => [
            "προϊοντων",
        ],
        3 => [
            "λᾰτρειοντων",
        ],
    }, true, None),
    // IND_ACT_2_SG, from IND_ACT_3_SG.
    relation!(IND_ACT_2_SG, [IND_ACT_3_SG], [("~στι", "~ι"), ("~στῐ", "~ι"), ("~δε", "~σθᾰ"), ("~σῐ", "~"), ("~σῐ", "~ς"), ("~", "~ρ"), ("~", "~ς")], rules {
        "" => [6 1765, 4 85, 3 6, 0 3, 1 3, 2 2, 5 2],
        "ε" => [2 2],
        "ι" => [6 1639, 0 3, 5 2],
        "τι" => [0 3],
        "ᾳ" => [6 118],
        "ῐ" => [4 85, 3 6, 1 3],
        "σῐ" => [4 85, 3 6],
        "ισῐ" => [3 6],
        "τῐ" => [1 3],
    } listed {
        2 => [
            "ξῠνοιδε", "προοιδε",
        ],
        5 => [
            "λᾰτρειει",
        ],
    }, true, None),
    // IND_ACT_2_DU, from INFINITIVE_PRES_ACT.
    relation!(IND_ACT_2_DU, [INFINITIVE_PRES_ACT], [("~εναι", "~τον"), ("~ιναι", "~στον"), ("~ναι", "~τον"), ("~ην", "~ετον"), ("~ιν", "~τον"), ("~ν", "~τον")], rules {
        "" => [4 1139, 5 625, 2 86, 0 6, 1 6, 3 2],
        "ι" => [2 86, 0 6, 1 6],
        "εναι" => [2 19, 0 6],
        "ιναι" => [1 6],
        "ᾰναι" => [2 27],
        "ῠναι" => [2 36],
        "ν" => [4 1139, 5 625, 3 2],
        "ην" => [5 10, 3 2],
        "ιν" => [4 1139, 5 395],
        "γειν" => [4 49, 5 44],
        "εγειν" => [4 13],
        "ογειν" => [5 14],
        "υργειν" => [5 10],
        "ζειν" => [4 292, 5 1],
        "θειν" => [4 20, 5 20],
        "οιειν" => [5 7],
        "ικειν" => [5 9],
        "σκειν" => [4 33, 5 1],
        "ῐκειν" => [5 5],
        "λειν" => [5 39, 4 38],
        "λλειν" => [4 30],
        "ᾰλειν" => [5 10],
        "μειν" => [5 33, 4 5],
        "ινειν" => [4 56, 5 2],
        "ονειν" => [5 18],
        "ᾰνειν" => [4 38, 5 2],
        "ῡνειν" => [4 30],
        "οειν" => [5 8, 4 2],
        "οπειν" => [5 8],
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
        "υειν" => [4 119],
        "ᾰφειν" => [5 6, 4 1],
        "ᾰχειν" => [5 8, 4 2],
        "ῡειν" => [4 33],
        "υν" => [5 101],
        "ᾱν" => [5 118],
    } listed {
        3 => [
            "θναισκην", "λᾰτρειην",
        ],
        4 => [
            "δῃοειν", "φᾱρειν",
        ],
        5 => [
            "ζειν", "θωειν", "μωλειν", "νειν", "ξειν", "πλειν", "πνειν", "χειν", "ἀντεπιπλειν",
            "ἐκχειν", "ῥειν",
        ],
    }, true, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1868],
    } listed {}, true, None),
    // IND_ACT_3_SG, from SUBJ_ACT_2_SG.
    relation!(IND_ACT_3_SG, [SUBJ_ACT_2_SG], [("~ειδῃς", "~οιδε"), ("~ῐῃς", "~εισῐ"), ("~ῠῃς", "~ῡσῐ"), ("~ῃρ", "~ει"), ("~ῃς", "~ει"), ("~ῃς", "~εστι"), ("~ῃς", "~εστῐ"), ("~ῃς", "~ησῐ"), ("~ῃς", "~ι"), ("~ῳς", "~ωσῐ"), ("~ς", "~")], rules {
        "" => [4 1526, 10 227, 7 45, 2 36, 8 12, 1 4, 9 4, 5 3, 6 3, 0 2, 3 2],
        "ρ" => [3 2],
        "ις" => [10 101],
        "ᾳς" => [10 118],
        "ῃς" => [4 1526, 7 45, 2 36, 8 12, 10 8, 1 4, 5 3, 6 3, 0 2],
        "γῃς" => [4 93],
        "δῃς" => [4 28, 0 2],
        "εῃς" => [4 15, 8 12],
        "ζῃς" => [4 292, 10 3],
        "θῃς" => [4 40, 7 9],
        "ῐθῃς" => [7 7],
        "κῃς" => [4 85],
        "σῃς" => [4 63],
        "τῃς" => [4 104, 7 21, 5 1],
        "πτῃς" => [4 45],
        "στῃς" => [7 21, 4 8],
        "υῃς" => [4 119],
        "χῃς" => [4 64],
        "ψῃς" => [4 3, 10 2],
        "ῐῃς" => [4 5, 1 4, 7 1],
        "ῑῃς" => [7 7, 4 6],
        "ῠῃς" => [2 36, 4 24],
        "νῠῃς" => [2 34, 4 7],
        "ῳς" => [9 4],
    } listed {
        0 => [
            "ξῠνειδῃς", "προειδῃς",
        ],
        7 => [
            "διατιθῃς", "κᾰθῑῃς", "ξῠνῑῃς", "προϊῃς", "σῠνῑῃς", "ἀφῑῃς", "ἐκτιθῃς", "ἐνῑῃς",
            "ἐξῑῃς", "ἐπᾰνῐῃς", "ἐφῑῃς", "ἱῃς",
        ],
        10 => [
            "χρῃς",
        ],
    }, true, None),
    // IND_ACT_3_DU, from IND_ACT_2_DU.
    relation!(IND_ACT_3_DU, [IND_ACT_2_DU], [], none, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~εις", "~ᾱσι"), ("~εις", "~ᾱσῐ"), ("~ις", "~ᾱσῐ"), ("~υς", "~ᾱσῐ"), ("~ων", "~εισι"), ("~ων", "~εισῐ"), ("~ων", "~οντῐ"), ("~ων", "~ουσῐ"), ("~ων", "~ᾱσῐ"), ("~ῡς", "~ῠᾱσῐ"), ("~ν", "~σῐ"), ("~ς", "~σῐ")], rules {
        "" => [7 1635, 10 125, 9 36, 11 26, 2 10, 0 6, 8 5, 3 4, 4 3, 5 3, 6 3, 1 2],
        "ν" => [7 1635, 10 125, 8 5, 4 3, 5 3, 6 3],
        "δων" => [7 31, 10 8],
        "ζων" => [7 292, 10 4],
        "θων" => [7 42],
        "μων" => [7 45, 10 11],
        "σσων" => [7 61],
        "ρτων" => [10 3, 7 1],
        "υων" => [7 119],
        "ῐων" => [7 10, 10 9, 8 4],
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
    }, true, None),
    // IND_MID_1_SG, from PRESENT_IMPERATIVE_MID_2_SG.
    relation!(IND_MID_1_SG, [PRESENT_IMPERATIVE_MID_2_SG], [("~εο", "~ομαι"), ("~σο", "~μαι"), ("~υ", "~μαι"), ("~", "~μαι")], rules {
        "" => [2 1186, 3 608, 1 103, 0 19],
        "ο" => [1 103, 0 19],
        "εο" => [0 19],
        "σο" => [1 103],
        "υ" => [2 1186, 3 481],
        "γου" => [2 51, 3 45],
        "εγου" => [2 13],
        "ογου" => [3 12],
        "υργου" => [3 10],
        "ζου" => [2 299],
        "ιου" => [3 22, 2 15],
        "οιου" => [3 10],
        "ικου" => [3 8],
        "σκου" => [2 26, 3 1],
        "ῐκου" => [3 5],
        "λου" => [3 54, 2 42],
        "λλου" => [2 33, 3 1],
        "ᾰλου" => [3 11],
        "μου" => [3 40, 2 6],
        "εμου" => [2 6, 3 3],
        "ινου" => [2 58, 3 4],
        "ονου" => [3 18],
        "ᾰνου" => [2 34, 3 2],
        "ῡνου" => [2 28],
        "οου" => [3 8, 2 1],
        "επου" => [2 15],
        "οπου" => [3 8],
        "ρου" => [3 66, 2 53],
        "φερου" => [2 12],
        "ιρου" => [2 26, 3 11],
        "ορου" => [3 16],
        "σου" => [2 66, 3 6],
        "του" => [2 63, 3 47],
        "ετου" => [3 9, 2 1],
        "πτου" => [2 45],
        "στου" => [3 9],
        "ττου" => [2 16],
        "ᾰτου" => [3 6],
        "υου" => [2 118, 3 1],
        "ᾰφου" => [3 6, 2 1],
        "ῐου" => [3 8, 2 3],
        "ῡου" => [2 33],
        "ω" => [3 127],
    } listed {
        2 => [
            "δῃοου",
        ],
    }, true, None),
    // IND_MID_1_DU, from IND_MID_1_SG. Few or no words have it: changed as IND_MID_3_SG is into IND_MID_3_DU.
    relation!(IND_MID_1_DU, [IND_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1920],
    } listed {}, true, Some((IND_MID_3_SG, IND_MID_3_DU))),
    // IND_MID_1_PL, from IND_MID_1_SG.
    relation!(IND_MID_1_PL, [IND_MID_1_SG], [("~αι", "~εθα"), ("~αι", "~εθᾰ")], rules {
        "" => [1 1913, 0 5],
        "ιμαι" => [0 5],
    } listed {}, true, None),
    // IND_MID_2_SG, from PRESENT_IMPERATIVE_ACT_2_SG.
    relation!(IND_MID_2_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~ῑ~ε", "~ι~ῃ"), ("~ῡ~ε", "~υ~ῃ"), ("~ει", "~ῃ"), ("~ε", "~ῃ"), ("~η", "~ᾰσαι"), ("~η", "~ῃ"), ("~ι", "~σαι"), ("~ι", "~ῃ"), ("~υ", "~ι"), ("~υ", "~σαι"), ("~ᾱ", "~ᾳ"), ("~ῡ", "~ῠσαι"), ("~", "~"), ("~", "~αι")], rules {
        "" => [3 1016, 12 348, 10 108, 8 96, 11 36, 4 26, 6 18, 13 17, 7 8, 1 5, 9 4, 5 3, 0 2, 2 2],
        "ε" => [3 1016, 13 17, 1 5, 0 2],
        "δδε" => [13 2],
        "ῐζε" => [3 131],
        "ῡζε" => [1 3],
        "ιε" => [3 15, 13 3],
        "ττε" => [3 15, 13 3],
        "η" => [4 26, 5 3],
        "τη" => [4 21],
        "ι" => [12 348, 6 18, 7 8, 2 2],
        "γει" => [12 39],
        "θει" => [12 17, 6 9],
        "ῐθει" => [6 7],
        "τει" => [12 38],
        "ῑει" => [6 7],
        "υ" => [8 96, 9 4],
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
        "" => [0 1915],
    } listed {}, true, None),
    // IND_MID_2_PL, from IND_MID_2_DU.
    relation!(IND_MID_2_PL, [IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1920],
    } listed {}, true, None),
    // IND_MID_3_SG, from IND_MID_2_DU.
    relation!(IND_MID_3_SG, [IND_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1920],
    } listed {}, true, None),
    // IND_MID_3_DU, from IND_MID_2_DU.
    relation!(IND_MID_3_DU, [IND_MID_2_DU], [], none, true, None),
    // IND_MID_3_PL, from IND_MID_1_SG.
    relation!(IND_MID_3_PL, [IND_MID_1_SG], [("~μαι", "~νται")], rules {
        "" => [0 1919],
    } listed {}, true, None),
    // IND_PASS_1_SG, from IND_MID_1_SG.
    relation!(IND_PASS_1_SG, [IND_MID_1_SG], [], none, true, None),
    // IND_PASS_1_DU, from IND_PASS_1_SG. Few or no words have it: changed as IND_PASS_3_SG is into IND_PASS_3_DU.
    relation!(IND_PASS_1_DU, [IND_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1841],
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
        "" => [6 1767, 3 46, 4 36, 0 5, 5 4, 1 3, 2 2],
        "ι" => [0 5, 1 3],
        "ω" => [6 1767],
        "ᾰ" => [2 2],
        "ῐ" => [3 46, 4 36, 5 4],
        "ημῐ" => [3 46],
        "ωμῐ" => [5 4],
        "ῡμῐ" => [4 36],
    } listed {}, true, None),
    // SUBJ_ACT_1_DU, from SUBJ_ACT_1_PL. Few or no words have it: changed as SUBJ_ACT_2_PL is into SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_1_DU, [SUBJ_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1868],
    } listed {}, true, Some((SUBJ_ACT_2_PL, SUBJ_ACT_2_DU))),
    // SUBJ_ACT_1_PL, from SUBJ_ACT_1_SG.
    relation!(SUBJ_ACT_1_PL, [SUBJ_ACT_1_SG], [("~", "~μεν"), ("~", "~μερ"), ("~", "~μες")], rules {
        "" => [0 1864, 1 2, 2 2],
    } listed {}, true, None),
    // SUBJ_ACT_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_ACT_2_SG, [SUBJ_ACT_3_SG], [("~", "~ρ"), ("~", "~ς")], rules {
        "" => [1 1866, 0 2],
    } listed {
        0 => [
            "λᾰτρειῃ",
        ],
    }, true, None),
    // SUBJ_ACT_2_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_ACT_2_DU, [SUBJ_MID_2_DU], [("~σθον", "~τον")], rules {
        "" => [0 1696],
    } listed {}, true, None),
    // SUBJ_ACT_2_PL, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_2_PL, [SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1868],
    } listed {}, true, None),
    // SUBJ_ACT_3_SG, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_3_SG, [SUBJ_ACT_2_DU], [("~ητον", "~ῃ"), ("~ωτον", "~οι"), ("~ωτον", "~ῳ"), ("~ᾱτον", "~ᾳ")], rules {
        "" => [0 1644, 3 118, 1 101, 2 4],
        "ητον" => [0 1644],
        "ωτον" => [1 101, 2 4],
        "δωτον" => [2 4, 1 3],
        "ᾱτον" => [3 118],
    } listed {
        2 => [
            "δῐδωτον", "προδῐδωτον", "πᾰρᾰδιδωτον", "ἀντᾰποδῐδωτον",
        ],
    }, true, None),
    // SUBJ_ACT_3_DU, from SUBJ_ACT_2_DU.
    relation!(SUBJ_ACT_3_DU, [SUBJ_ACT_2_DU], [], none, true, None),
    // SUBJ_ACT_3_PL, from SUBJ_ACT_1_SG.
    relation!(SUBJ_ACT_3_PL, [SUBJ_ACT_1_SG], [("~", "~ντῐ"), ("~", "~σι"), ("~", "~σῐ")], rules {
        "" => [2 1859, 1 4, 0 3],
    } listed {}, true, None),
    // SUBJ_MID_1_SG, from SUBJ_ACT_1_SG.
    relation!(SUBJ_MID_1_SG, [SUBJ_ACT_1_SG], [("~", "~μαι")], rules {
        "" => [0 1696],
    } listed {}, true, None),
    // SUBJ_MID_1_DU, from SUBJ_MID_1_PL. Few or no words have it: changed as SUBJ_MID_2_PL is into SUBJ_MID_2_DU.
    relation!(SUBJ_MID_1_DU, [SUBJ_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1918],
    } listed {}, true, Some((SUBJ_MID_2_PL, SUBJ_MID_2_DU))),
    // SUBJ_MID_1_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_1_PL, [SUBJ_MID_1_SG], [("~αι", "~εθᾰ"), ("~", "~μεν")], rules {
        "" => [0 1914, 1 2],
        "ι" => [0 1914],
        "ω" => [1 2],
    } listed {}, true, None),
    // SUBJ_MID_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_MID_2_SG, [SUBJ_ACT_3_SG], [], none, true, None),
    // SUBJ_MID_2_DU, from OPT_MID_2_SG.
    relation!(SUBJ_MID_2_DU, [OPT_MID_2_SG], [("~εοιο", "~ησθον"), ("~αιο", "~ησθον"), ("~ειο", "~ησθον"), ("~οιο", "~εησθον"), ("~οιο", "~ησθον"), ("~οιο", "~ωσθον"), ("~οις", "~ητον"), ("~ῳο", "~ησθον"), ("~ῳο", "~ᾱσθον")], rules {
        "" => [4 1620, 8 123, 5 109, 1 34, 2 19, 3 4, 7 4, 0 2, 6 2],
        "ιο" => [4 1620, 5 109, 1 34, 2 19, 3 4, 0 2],
        "αιο" => [1 34],
        "ειο" => [2 19],
        "οιο" => [4 1620, 5 109, 3 4, 0 2],
        "ῐδοιο" => [5 3, 4 1],
        "ζοιο" => [4 299],
        "ιοιο" => [4 26, 5 14],
        "κοιο" => [4 76, 3 4, 5 3],
        "λοιο" => [4 82, 5 15],
        "ροιο" => [4 100, 5 21],
        "υοιο" => [4 120],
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
        "" => [0 1918],
    } listed {}, true, None),
    // SUBJ_MID_3_SG, from SUBJ_MID_2_PL.
    relation!(SUBJ_MID_3_SG, [SUBJ_MID_2_PL], [("~ητε", "~ῃ"), ("~σθε", "~ται")], rules {
        "" => [1 1916, 0 2],
        "τε" => [0 2],
    } listed {}, true, None),
    // SUBJ_MID_3_DU, from SUBJ_MID_2_DU.
    relation!(SUBJ_MID_3_DU, [SUBJ_MID_2_DU], [], none, true, None),
    // SUBJ_MID_3_PL, from SUBJ_MID_1_SG.
    relation!(SUBJ_MID_3_PL, [SUBJ_MID_1_SG], [("~ωμαι", "~εωνται"), ("~μαι", "~νται"), ("~", "~σῐ")], rules {
        "" => [1 1910, 0 4, 2 2],
        "κωμαι" => [1 88, 0 4],
        "ω" => [2 2],
    } listed {}, true, None),
    // SUBJ_PASS_1_SG, from SUBJ_MID_1_SG.
    relation!(SUBJ_PASS_1_SG, [SUBJ_MID_1_SG], [], none, true, None),
    // SUBJ_PASS_1_DU, from SUBJ_PASS_1_SG. Few or no words have it: changed as SUBJ_PASS_3_SG is into SUBJ_PASS_3_DU.
    relation!(SUBJ_PASS_1_DU, [SUBJ_PASS_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1839],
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
        "" => [6 1132, 4 382, 12 117, 11 104, 13 36, 7 26, 14 19, 10 14, 9 8, 3 5, 5 5, 0 4, 1 2, 2 2, 8 2],
        "ε" => [6 1132, 3 5, 2 2],
        "ῡζε" => [3 3, 6 1],
        "η" => [7 26, 9 8, 8 2],
        "ζη" => [9 3],
        "γρη" => [8 2],
        "τη" => [7 21],
        "ι" => [4 382, 14 19, 10 14, 0 4],
        "ει" => [4 382, 14 19, 10 14],
        "γει" => [4 44],
        "θει" => [4 20, 14 9, 10 1],
        "ῐθει" => [14 7],
        "πλει" => [10 3],
        "τει" => [4 40],
        "ῑει" => [14 7],
        "θι" => [0 4],
        "υ" => [11 104],
        "ου" => [11 104],
        "ᾱ" => [12 117],
        "ῐ" => [5 5, 1 2],
        "ῡ" => [13 36],
        "νῡ" => [13 34],
    } listed {}, false, None),
    // OPT_ACT_1_DU, from OPT_ACT_1_PL. Few or no words have it: changed as OPT_ACT_2_PL is into OPT_ACT_2_DU.
    relation!(OPT_ACT_1_DU, [OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1868],
    } listed {}, true, Some((OPT_ACT_2_PL, OPT_ACT_2_DU))),
    // OPT_ACT_1_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_1_PL, [OPT_ACT_2_DU], [("~τον", "~μεν"), ("~τον", "~μερ"), ("~τον", "~μες")], rules {
        "" => [0 1864, 1 2, 2 2],
    } listed {}, true, None),
    // OPT_ACT_2_SG, from OPT_ACT_3_SG.
    relation!(OPT_ACT_2_SG, [OPT_ACT_3_SG], [("~", "~ρ"), ("~", "~ς")], rules {
        "" => [1 1866, 0 2],
    } listed {}, true, None),
    // OPT_ACT_2_DU, from PARTICIPLE_PRES_ACT.
    relation!(OPT_ACT_2_DU, [PARTICIPLE_PRES_ACT], [("~υς", "~ιτον"), ("~ων", "~ειητον"), ("~ων", "~ειτον"), ("~ων", "~οιτον"), ("~ων", "~ῳτον"), ("~ως", "~ειτον"), ("~ᾱς", "~αιτον"), ("~ῡς", "~ῠοιτον"), ("~ς", "~τον")], rules {
        "" => [3 1646, 4 125, 7 36, 6 27, 8 19, 0 4, 1 4, 2 2, 5 2],
        "ν" => [3 1646, 4 125, 1 4, 2 2],
        "ζων" => [3 292, 4 4],
        "θων" => [3 42],
        "μων" => [3 45, 4 11],
        "σσων" => [3 61],
        "ρτων" => [4 3, 3 1],
        "υων" => [3 119],
        "ῐων" => [3 14, 4 9],
        "ς" => [7 36, 6 27, 8 19, 0 4, 5 2],
        "ις" => [8 19],
        "υς" => [0 4],
        "ως" => [5 2],
        "ᾱς" => [6 27],
        "ῡς" => [7 36],
    } listed {
        4 => [
            "ἐμπῐμπρων",
        ],
    }, true, None),
    // OPT_ACT_2_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_2_PL, [OPT_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1868],
    } listed {}, true, None),
    // OPT_ACT_3_SG, from OPT_ACT_1_SG.
    relation!(OPT_ACT_3_SG, [OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 1201, 1 666],
        "ν" => [1 666],
        "ῐ" => [0 1201],
    } listed {}, true, None),
    // OPT_ACT_3_DU, from OPT_ACT_2_DU.
    relation!(OPT_ACT_3_DU, [OPT_ACT_2_DU], [("~ον", "~ην"), ("~ον", "~ᾱν")], rules {
        "" => [0 1861, 1 6],
        "γρεοιτον" => [1 2],
    } listed {}, true, None),
    // OPT_ACT_3_PL, from OPT_ACT_2_DU.
    relation!(OPT_ACT_3_PL, [OPT_ACT_2_DU], [("~τον", "~εν"), ("~τον", "~ησᾰν"), ("~τον", "~σαν")], rules {
        "" => [0 1862, 1 2, 2 2],
        "ητον" => [2 2],
        "ειτον" => [0 21, 1 2],
    } listed {}, true, None),
    // OPT_MID_1_SG, from SUBJ_MID_1_SG.
    relation!(OPT_MID_1_SG, [SUBJ_MID_1_SG], [("~ωμαι", "~αιμην"), ("~ωμαι", "~ειμην"), ("~ωμαι", "~οιμην"), ("~ωμαι", "~οιμᾱν"), ("~ωμαι", "~ῳμην"), ("~ω", "~οιμῐ")], rules {
        "" => [2 1732, 4 127, 0 33, 1 19, 3 3, 5 2],
        "ζωμαι" => [2 299],
        "θωμαι" => [2 40, 1 10],
        "ῐθωμαι" => [1 8],
        "μωμαι" => [2 46, 4 11],
        "χρωμαι" => [4 3],
        "τωμαι" => [2 114, 0 22, 4 13],
        "πτωμαι" => [2 46, 4 1],
        "στωμαι" => [0 22, 2 9, 4 1],
        "υωμαι" => [2 120],
        "ῐωμαι" => [2 12, 4 10],
        "ῑωμαι" => [1 7, 2 6],
        "ῠωμαι" => [2 63],
        "ω" => [5 2],
    } listed {
        0 => [
            "δῠνωμαι", "κῐδνωμαι",
        ],
        1 => [
            "κᾰθῑωμαι", "ξῠνῑωμαι", "προϊωμαι", "σῠνῑωμαι", "ἀφῑωμαι", "ἐνῑωμαι", "ἐξῑωμαι",
            "ἐφῑωμαι",
        ],
        2 => [
            "ἀρωμαι",
        ],
        4 => [
            "ἀντῐωμαι", "ἀρωμαι", "ἐδρωμαι", "ἐμπῐμπρωμαι",
        ],
    }, true, None),
    // OPT_MID_1_DU, from OPT_MID_1_PL. Few or no words have it: changed as OPT_MID_2_PL is into OPT_MID_2_DU.
    relation!(OPT_MID_1_DU, [OPT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1916],
    } listed {}, true, Some((OPT_MID_2_PL, OPT_MID_2_DU))),
    // OPT_MID_1_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_1_PL, [OPT_MID_1_SG], [("~ην", "~εθᾰ"), ("~ᾱν", "~εθᾰ"), ("~ῐ", "~εν")], rules {
        "" => [0 1911, 1 3, 2 2],
        "ην" => [0 1911],
        "ᾱν" => [1 3],
        "ῐ" => [2 2],
    } listed {}, true, None),
    // OPT_MID_2_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_2_SG, [OPT_MID_1_SG], [("~μην", "~ο"), ("~μᾱν", "~ο"), ("~μῐ", "~ς")], rules {
        "" => [0 1912, 1 3, 2 2],
        "ην" => [0 1912],
        "ᾱν" => [1 3],
        "ῐ" => [2 2],
    } listed {}, true, None),
    // OPT_MID_2_DU, from OPT_MID_1_SG.
    relation!(OPT_MID_2_DU, [OPT_MID_1_SG], [("~μην", "~σθον"), ("~μᾱν", "~σθον"), ("~μῐ", "~τον")], rules {
        "" => [0 1911, 1 3, 2 2],
        "ην" => [0 1911],
        "ᾱν" => [1 3],
        "ῐ" => [2 2],
    } listed {}, true, None),
    // OPT_MID_2_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_2_PL, [OPT_MID_1_SG], [("~μην", "~σθε"), ("~μᾱν", "~σθε"), ("~μῐ", "~τε")], rules {
        "" => [0 1912, 1 3, 2 2],
        "ην" => [0 1912],
        "ᾱν" => [1 3],
        "ῐ" => [2 2],
    } listed {}, true, None),
    // OPT_MID_3_SG, from OPT_MID_1_SG.
    relation!(OPT_MID_3_SG, [OPT_MID_1_SG], [("~μην", "~το"), ("~μᾱν", "~το"), ("~μῐ", "~")], rules {
        "" => [0 1912, 1 3, 2 2],
        "ην" => [0 1912],
        "ᾱν" => [1 3],
        "ῐ" => [2 2],
    } listed {}, true, None),
    // OPT_MID_3_DU, from OPT_MID_2_DU.
    relation!(OPT_MID_3_DU, [OPT_MID_2_DU], [("~ον", "~ην"), ("~ον", "~ᾱν")], rules {
        "" => [0 1914, 1 3],
    } listed {
        1 => [
            "λᾰτρειοισθον", "σᾱμαινοισθον", "φᾱροισθον",
        ],
    }, true, None),
    // OPT_MID_3_PL, from OPT_MID_1_SG.
    relation!(OPT_MID_3_PL, [OPT_MID_1_SG], [("~μην", "~ντο"), ("~μᾱν", "~ντο"), ("~μῐ", "~εν")], rules {
        "" => [0 1911, 1 2, 2 2],
        "ην" => [0 1911],
        "ᾱν" => [1 2],
        "ῐ" => [2 2],
    } listed {}, true, None),
    // OPT_PASS_1_SG, from OPT_MID_1_SG.
    relation!(OPT_PASS_1_SG, [OPT_MID_1_SG], [], none, true, None),
    // OPT_PASS_1_DU, from OPT_PASS_1_SG. Few or no words have it: changed as OPT_PASS_2_SG is into OPT_PASS_2_DU.
    relation!(OPT_PASS_1_DU, [OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1839],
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
    relation!(PRESENT_IMPERATIVE_ACT_2_SG, [IND_ACT_2_DU], [("~εστον", "~ισθι"), ("~εστον", "~ῐσθῐ"), ("~υ~τον", "~ῡ~"), ("~ᾰτον", "~η"), ("~ῠτον", "~ῡ"), ("~τον", "~"), ("~τον", "~θῐ"), ("~τον", "~ι"), ("~τον", "~υ")], rules {
        "" => [5 1756, 4 36, 3 26, 7 19, 6 9, 0 4, 8 4, 2 3, 1 2],
        "ετον" => [5 1132, 7 19, 2 3],
        "υζετον" => [2 2],
        "θετον" => [5 20, 7 9],
        "ῐθετον" => [7 7],
        "ῑετον" => [7 7, 5 6],
        "ιτον" => [5 396],
        "οτον" => [8 4],
        "στον" => [0 4, 1 2, 6 2],
        "υτον" => [5 101],
        "ᾰτον" => [3 26, 6 1],
        "ᾱτον" => [5 117],
        "ῐτον" => [6 5],
        "ῠτον" => [4 36],
    } listed {
        1 => [
            "ἐπεστον",
        ],
        7 => [
            "διατιθετον", "κᾰθῑετον", "ξῠνῑετον", "προϊετον", "σῠνῑετον", "ἀφῑετον", "ἐκτιθετον",
            "ἐνῑετον", "ἐξῑετον", "ἐπᾰνῐετον", "ἐφῑετον", "ἱετον",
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
        "" => [0 1867],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_DU, from PRESENT_IMPERATIVE_ACT_3_SG.
    relation!(PRESENT_IMPERATIVE_ACT_3_DU, [PRESENT_IMPERATIVE_ACT_3_SG], [("~", "~ν")], rules {
        "" => [0 1869],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_ACT_3_PL, from IND_MID_1_SG.
    relation!(PRESENT_IMPERATIVE_ACT_3_PL, [IND_MID_1_SG], [("~μαι", "~ντων")], rules {
        "" => [0 1695],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_MID_2_SG, from OPT_MID_2_SG.
    relation!(PRESENT_IMPERATIVE_MID_2_SG, [OPT_MID_2_SG], [("~αιο", "~ᾰσο"), ("~οιο", "~εισο"), ("~οιο", "~εο"), ("~οιο", "~σο"), ("~οις", "~θῐ"), ("~ιο", "~σο"), ("~ιο", "~υ"), ("~ῳο", "~ω")], rules {
        "" => [6 1667, 7 127, 3 40, 0 34, 5 23, 2 19, 1 4, 4 2],
        "ιο" => [6 1667, 3 40, 0 34, 5 23, 2 19, 1 4],
        "αιο" => [0 34],
        "ειο" => [5 19],
        "οιο" => [6 1667, 3 40, 2 19, 1 4, 5 4],
        "δοιο" => [6 35, 5 4, 2 3],
        "ζοιο" => [6 299],
        "κοιο" => [6 78, 1 4, 2 1],
        "τοιο" => [6 110, 2 4],
        "ῠοιο" => [3 40, 6 23],
        "νῠοιο" => [3 38, 6 7],
        "ῳο" => [7 127],
        "ς" => [4 2],
    } listed {
        2 => [
            "αἰδοιο", "δειλοιο", "λᾰτρειοιο", "σᾱμαινοιο", "φᾱροιο",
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
        "" => [0 1696],
    } listed {}, true, None),
    // PRESENT_IMPERATIVE_MID_3_DU, from PRESENT_IMPERATIVE_MID_3_SG.
    relation!(PRESENT_IMPERATIVE_MID_3_DU, [PRESENT_IMPERATIVE_MID_3_SG], [("~", "~ν")], rules {
        "" => [0 1919],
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
    // IMPERFECT_ACT_1_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_2_SG], [("~εισθᾰ", "~ᾰ"), ("~εις", "~ην"), ("~εις", "~ουν"), ("~σθα", "~"), ("~σθᾰ", "~"), ("~ες", "~ον"), ("~ης", "~ων"), ("~ις", "~ον"), ("~ᾱς", "~ων"), ("~ς", "~ν")], rules {
        "" => [5 981, 2 333, 9 150, 8 104, 1 16, 7 12, 6 7, 0 6, 4 4, 3 3],
        "α" => [3 3],
        "ς" => [5 981, 2 333, 9 150, 8 104, 1 16, 7 12, 6 7],
        "ες" => [5 981],
        "ης" => [9 26, 6 7],
        "ζης" => [6 3],
        "της" => [9 21],
        "ις" => [2 333, 1 16, 7 12],
        "ῐθεις" => [1 4, 2 2],
        "πλεις" => [7 3],
        "ῑεις" => [1 8],
        "υς" => [9 89],
        "ᾱς" => [8 104],
        "ῡς" => [9 35],
        "ᾰ" => [0 6, 4 4],
    } listed {
        1 => [
            "διετιθεις", "κατετῐθεις", "προϊεις", "ἐξετιθεις", "ἱεις",
        ],
        6 => [
            "ἐπεινης",
        ],
        7 => [
            "ἐζεις", "ἐνεις", "ἐξεις", "ἐξερρεις", "ἐξεχεις", "ἐπνεις", "ἐρρεις",
        ],
    }, true, None),
    // IMPERFECT_ACT_1_DU, from IMPERFECT_ACT_1_PL. Few or no words have it: changed as IMPERFECT_ACT_2_PL is into IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_1_DU, [IMPERFECT_ACT_1_PL], [("~τε", "~στον"), ("~ε", "~ον")], rules {
        "" => [1 1610, 0 6],
        "ετε" => [1 997],
        "ητε" => [1 7, 0 5],
    } listed {}, true, Some((IMPERFECT_ACT_2_PL, IMPERFECT_ACT_2_DU))),
    // IMPERFECT_ACT_1_PL, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_ACT_1_PL, [IMPERFECT_ACT_3_PL], [("~ιτε", "~ομεν"), ("~σαν", "~μεν"), ("~σᾰν", "~μεν"), ("~ᾰν", "~μεν"), ("~ν", "~μεν")], rules {
        "" => [4 1520, 2 89, 1 3, 3 2, 0 1],
        "αν" => [1 3],
        "ον" => [4 990],
        "υν" => [4 419],
        "ων" => [4 111],
        "ᾰν" => [2 89, 3 2],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_DU], [("~στον", "~δησθᾰ"), ("~ᾰτον", "~ης"), ("~ῠτον", "~ῡς"), ("~τον", "~εισθᾰ"), ("~τον", "~θα"), ("~τον", "~θᾰ"), ("~τον", "~ις"), ("~τον", "~ς"), ("~τον", "~υς")], rules {
        "" => [7 1523, 2 35, 1 26, 6 16, 3 6, 4 3, 8 3, 0 2, 5 2],
        "ετον" => [7 981, 6 16],
        "θετον" => [7 14, 6 6],
        "ῑετον" => [6 8, 7 6],
        "ιτον" => [7 345],
        "οτον" => [8 3],
        "στον" => [4 3, 0 2, 5 2],
        "υτον" => [7 86],
        "ᾰτον" => [1 26],
        "ᾱτον" => [7 104],
        "ῃτον" => [3 6],
        "ῠτον" => [2 35],
    } listed {
        6 => [
            "διετιθετον", "κατετῐθετον", "προϊετον", "ἐξετιθετον", "ἱετον",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_MID_2_DU], [("~σθον", "~τον")], rules {
        "" => [0 1466],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_2_DU], [("~στον", "~τε"), ("~ον", "~ε")], rules {
        "" => [1 1610, 0 6],
        "ετον" => [1 997],
        "στον" => [0 6, 1 2],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~ησθᾰ", "~ει"), ("~σθα", "~ν"), ("~σθᾰ", "~ν"), ("~ς", "~"), ("~σ", "~ν")], rules {
        "" => [3 1603, 2 8, 1 3, 0 2, 4 1],
        "α" => [1 3],
        "ς" => [3 1603],
        "ᾰ" => [2 8, 0 2],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1616],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_SG.
    relation!(IMPERFECT_ACT_3_PL, [IMPERFECT_ACT_1_SG], [("~δη", "~σᾰν"), ("~ην", "~εσᾰν"), ("~ην", "~ᾰσᾰν"), ("~υν", "~σᾰν"), ("~ῡν", "~ῠσᾰν"), ("~ᾰ", "~σᾰν"), ("~", "~"), ("~", "~σαν"), ("~", "~σᾰν")], rules {
        "" => [6 1521, 4 35, 2 26, 1 16, 5 6, 3 3, 7 3, 0 2, 8 2],
        "η" => [7 3, 0 2, 8 2],
        "ν" => [6 1521, 4 35, 2 26, 1 16, 3 3],
        "ην" => [2 26, 1 16],
        "θην" => [1 6],
        "την" => [2 21],
        "ῑην" => [1 8],
        "ον" => [6 991],
        "υν" => [6 419, 3 3],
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
        8 => [
            "ἐνη",
        ],
    }, true, None),
    // IMPERFECT_MID_1_SG, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_MID_1_SG, [IMPERFECT_MID_1_PL], [("~εθα", "~ην"), ("~εθᾰ", "~ην"), ("~μεν", "~ᾰ")], rules {
        "" => [1 1643, 0 6, 2 2],
        "α" => [0 6],
        "ν" => [2 2],
        "ᾰ" => [1 1643],
    } listed {}, true, None),
    // IMPERFECT_MID_1_DU, from IMPERFECT_MID_1_PL. Few or no words have it: changed as IMPERFECT_MID_2_PL is into IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_1_DU, [IMPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1652],
    } listed {}, true, Some((IMPERFECT_MID_2_PL, IMPERFECT_MID_2_DU))),
    // IMPERFECT_MID_1_PL, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_MID_1_PL, [IMPERFECT_ACT_3_PL], [("~ιτε", "~ομεθᾰ"), ("~σᾰν", "~μεθᾰ"), ("~ν", "~μεθᾰ")], rules {
        "" => [2 1387, 1 79, 0 1],
        "ον" => [2 909],
        "υν" => [2 383],
        "ων" => [2 95],
        "ᾰν" => [1 79],
    } listed {}, true, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_ACT_3_PL], [("~ιτε", "~ου"), ("~ᾰν", "~ο"), ("~ν", "~"), ("~ν", "~υ")], rules {
        "" => [3 909, 2 478, 1 79, 0 1],
        "ον" => [3 909],
        "υν" => [2 383],
        "ων" => [2 95],
        "ᾰν" => [1 79],
    } listed {}, true, None),
    // IMPERFECT_MID_2_DU, from IND_MID_2_DU.
    relation!(IMPERFECT_MID_2_DU, [IND_MID_2_DU], [("~γκινδῡνευεσθον", "~νεκινδῡνευεσθον"), ("~ᾰλαμβᾰνεσθον", "~ελαμβᾰνεσθον"), ("~ᾰλᾰμβᾰνεσθον", "~ελᾰμβᾰνεσθον"), ("~ᾰσκευᾰζεσθον", "~εσκευᾰζεσθον"), ("~ᾰλλᾰσσεσθον", "~ηλλᾰσσεσθον"), ("~ᾰστρεφεσθον", "~εστρεφεσθον"), ("~ᾰβαινεσθον", "~εβαινεσθον"), ("~ᾰκᾰλεισθον", "~εκᾰλεισθον"), ("~μφερεσθον", "~νεφερεσθον"), ("~ῐτῐθεσθον", "~ετῐθεσθον"), ("~αλῡεσθον", "~ελῡεσθον"), ("~ερχεσθον", "~ηρχεσθον"), ("~ιστᾰσθον", "~ῑστᾰσθον"), ("~ομνῠσθον", "~ωμνῠσθον"), ("~ᾰλῡεσθον", "~ελῡεσθον"), ("~λκεσθον", "~ιλκεσθον"), ("~ορᾱσθον", "~ωρᾱσθον"), ("~πεσθον", "~ιπεσθον"), ("~χεσθον", "~ιχεσθον"), ("~ᾰεσθον", "ἐ~ᾱσθον"), ("~αι~", "~ῃ~"), ("~οι~", "~εῳ~"), ("~οι~", "~ῳ~"), ("δια~", "διε~"), ("δῐα~", "δῐε~"), ("δῐᾰ~", "δῐε~"), ("δῐᾰ~", "δῐη~"), ("ἀνα~", "ἀνε~"), ("ἀνε~", "ἀνη~"), ("ἀνᾰ~", "ἀνε~"), ("ἀνᾰ~", "ἀνη~"), ("ἀπα~", "ἀπη~"), ("ἀπε~", "ἀπη~"), ("ἀπο~", "ἀπε~"), ("ἀπᾰ~", "ἀπη~"), ("ἀφῐ~", "ἀφῑ~"), ("ἐξε~", "ἐξη~"), ("ἐξο~", "ἐξω~"), ("ἐξᾰ~", "ἐξη~"), ("ἐξῐ~", "ἐξῑ~"), ("ἐπε~", "ἐπη~"), ("ἐπι~", "ἐπε~"), ("ἐπο~", "ἐπω~"), ("ἐπᾰ~", "ἐπη~"), ("ἐπῐ~", "ἐπε~"), ("ἐφο~", "ἐφω~"), ("ἑπῐ~", "ἑπε~"), ("ὑπο~", "ὑπε~"), ("ὑπᾰ~", "ὑπη~"), ("~α~", "~η~"), ("~γ~", "~νε~"), ("~κ~", "~εκ~"), ("~κ~", "~ξε~"), ("~λ~", "~ελ~"), ("~μ~", "~εμ~"), ("~ρ~", "~ιρ~"), ("~τ~", "~ετ~"), ("~φ~", "~εφ~"), ("~ᾰ~", "~ε~"), ("~ᾰ~", "~η~"), ("~ᾰ~", "ἐ~α~"), ("~ᾱ~", "ἐ~α~"), ("~ῐ~", "~ῑ~"), ("~ῐ~", "ἐ~ι~"), ("λᾰ~", "ἐλα~"), ("ἐκ~", "ἐκε~"), ("ἐν~", "ἐνε~"), ("ε~", "η~"), ("ἀ~", "ἡ~"), ("ἐ~", "εἰ~"), ("ἐ~", "ἠ~"), ("~", "~"), ("~", "ε~"), ("~", "υ~"), ("~", "ἐ‹~"), ("~", "ἑ~")], rules {
        "" => [74 1059, 71 126, 70 32, 22 21, 20 20, 59 16, 25 13, 62 9, 18 8, 33 8, 38 8, 72 7, 11 6, 34 6, 41 6, 44 6, 47 6, 31 5, 36 5, 43 5, 50 5, 55 5, 23 4, 26 4, 30 4, 32 4, 49 4, 57 4, 2 3, 6 3, 15 3, 17 3, 19 3, 29 3, 37 3, 40 3, 42 3, 45 3, 48 3, 51 3, 52 3, 60 3, 63 3, 66 3, 0 2, 1 2, 3 2, 4 2, 5 2, 7 2, 8 2, 9 2, 10 2, 12 2, 13 2, 14 2, 16 2, 21 2, 24 2, 27 2, 28 2, 35 2, 39 2, 46 2, 53 2, 54 2, 56 2, 58 2, 61 2, 64 2, 65 2, 67 2, 68 2, 69 2, 73 2, 75 2],
        "ᾰγεσθον" => [59 6, 30 1, 34 1, 38 1, 43 1],
        "ᾰζεσθον" => [74 66, 55 3, 71 3, 3 2, 23 1, 26 1, 36 1, 42 1, 70 1],
        "κῐζεσθον" => [74 7, 22 5, 20 1, 37 1, 38 1],
        "ῐθεσθον" => [9 2, 44 1, 52 1],
        "ηκεσθον" => [71 5, 74 1],
        "λκεσθον" => [15 3, 74 1],
        "ινεσθον" => [74 30, 71 6, 72 4, 6 3, 25 1, 70 1],
        "ᾰνεσθον" => [74 11, 2 3, 1 2, 53 2, 25 1, 32 1, 33 1, 44 1, 47 1, 56 1, 62 1, 66 1, 68 1],
        "πεσθον" => [74 13, 71 5, 17 3, 25 1, 52 1, 70 1],
        "ρεσθον" => [74 23, 20 5, 57 3, 8 2, 55 2, 71 2, 25 1, 28 1, 30 1, 41 1, 47 1, 69 1, 70 1],
        "σεσθον" => [74 41, 4 2, 63 2, 34 1, 48 1, 75 1],
        "νευεσθον" => [74 9, 0 2],
        "φεσθον" => [74 12, 5 2, 70 1],
        "χεσθον" => [74 17, 18 8, 11 6, 71 4, 40 2, 22 1, 28 1, 29 1, 31 1, 32 1, 36 1, 38 1, 43 1, 48 1, 49 1, 70 1],
        "εχεσθον" => [18 8, 74 3, 71 1],
        "ᾰεσθον" => [74 4, 19 3, 71 1],
        "ῑεσθον" => [71 7, 74 5],
        "ῡεσθον" => [74 14, 71 3, 10 2, 14 2, 33 2, 25 1, 38 1, 46 1],
        "κεισθον" => [74 13, 22 7, 50 2, 59 2, 24 1, 26 1, 51 1, 60 1, 71 1],
        "ικεισθον" => [22 7],
        "μεισθον" => [74 21, 22 6, 71 2, 40 1, 45 1, 70 1],
        "ρεισθον" => [74 24, 20 8, 71 3, 64 2, 22 1, 25 1, 41 1, 75 1],
        "ιρεισθον" => [20 8, 41 1, 74 1],
        "τεισθον" => [74 24, 71 5, 20 3],
        "ᾰσθον" => [74 9, 62 8, 71 4, 12 2, 35 1, 39 1, 70 1],
        "ορᾱσθον" => [16 2, 45 1, 71 1],
        "μνῠσθον" => [13 2, 74 1],
    } listed {
        16 => [
            "κᾰθορᾱσθον",
        ],
        59 => [
            "ἀντᾰγωνῐζεσθον",
        ],
        74 => [
            "λᾰνθᾰνεσθον", "ἀγωνῐζεσθον",
        ],
    }, false, None),
    // IMPERFECT_MID_2_PL, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_2_PL, [IMPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1652],
    } listed {}, true, None),
    // IMPERFECT_MID_3_SG, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_SG, [IMPERFECT_MID_2_DU], [("~σθον", "~το"), ("~τον", "~ει")], rules {
        "" => [0 1650, 1 2],
        "τον" => [1 2],
    } listed {}, true, None),
    // IMPERFECT_MID_3_DU, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_MID_3_DU, [IMPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1651],
    } listed {}, true, None),
    // IMPERFECT_MID_3_PL, from IMPERFECT_MID_1_PL.
    relation!(IMPERFECT_MID_3_PL, [IMPERFECT_MID_1_PL], [("~μεθα", "~ντο"), ("~μεθᾰ", "~ντο"), ("~μεν", "~σᾰν")], rules {
        "" => [1 1644, 0 5, 2 2],
        "α" => [0 5],
        "ν" => [2 2],
        "ᾰ" => [1 1644],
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
        "" => [0 1585],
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
    // FUTURE_IND_ACT_1_SG, from AORIST_SUBJ_ACT_1_SG.
    relation!(FUTURE_IND_ACT_1_SG, [AORIST_SUBJ_ACT_1_SG], [("~ενεγκω", "~οισω"), ("~τᾰσχω", "~θεξω"), ("~ῐκησω", "~ιῐησω"), ("~γᾰγω", "~ξω"), ("~κυσω", "~ξω"), ("~αρω", "~ᾰρω"), ("~ελω", "~αιρησω"), ("~εσω", "~ησω"), ("~εσω", "~ω"), ("~ησω", "~ᾱσεω"), ("~ιλω", "~λω"), ("~ινω", "~νω"), ("~ιπω", "~ρω"), ("~ιρω", "~ρω"), ("~οσω", "~ω"), ("~σχω", "~εξω"), ("~ᾰσω", "~ω"), ("~ᾱνω", "~ανω"), ("~ᾱνω", "~ᾰνω"), ("~ῐπω", "~ειψω"), ("~ῐσω", "~ιω"), ("~ῑνω", "~ῐνω"), ("~η~", "~ε~"), ("~η~", "~ᾰ~"), ("~θω", "~σω"), ("~κω", "~σω"), ("~σω", "~θησω"), ("~σω", "~ω"), ("~ᾰ~", "~α~"), ("~ῠ~", "~υ~"), ("~ῡ~", "~ῠ~"), ("~ω", "~ησω"), ("ἐ~", "~"), ("~", "~"), ("~", "~σω")], rules {
        "" => [33 967, 27 119, 31 23, 30 18, 0 10, 3 8, 8 8, 13 8, 10 7, 18 7, 23 7, 12 6, 16 6, 34 6, 6 5, 17 5, 25 5, 9 4, 11 4, 7 3, 19 3, 28 3, 32 3, 1 2, 2 2, 4 2, 5 2, 14 2, 15 2, 20 2, 21 2, 22 2, 24 2, 26 2, 29 2],
        "γω" => [3 8],
        "δω" => [34 4, 31 1],
        "θω" => [31 4, 24 2],
        "κω" => [0 10, 25 5],
        "γκω" => [0 10],
        "ηκω" => [25 5],
        "λω" => [33 8, 10 7, 6 5, 22 1, 23 1],
        "ελω" => [6 5, 33 3],
        "ιλω" => [10 7],
        "νω" => [30 17, 33 14, 18 7, 23 6, 17 5, 11 4, 31 3, 21 2, 34 2],
        "ανω" => [33 4],
        "γνω" => [34 2],
        "ηνω" => [23 6],
        "ινω" => [11 4],
        "ᾱνω" => [18 7, 17 5],
        "ῑνω" => [21 2],
        "ῡνω" => [30 17, 33 4],
        "ξω" => [33 124, 28 2, 29 1, 31 1, 32 1],
        "πω" => [12 6, 19 3, 31 1],
        "ιπω" => [12 6],
        "ρω" => [13 8, 33 5, 31 4, 5 2],
        "ιρω" => [13 8],
        "υρω" => [31 3],
        "σω" => [33 739, 27 119, 8 8, 16 6, 9 4, 7 3, 2 2, 4 2, 14 2, 20 2, 26 2, 32 2, 22 1, 28 1, 29 1, 30 1],
        "εσω" => [33 19, 8 8, 7 3, 27 1],
        "ησω" => [33 368, 9 4, 2 2, 22 1, 27 1, 32 1],
        "ῐκησω" => [2 2, 33 2],
        "τησω" => [33 53, 9 4],
        "λισω" => [27 3],
        "οσω" => [14 2, 33 2, 29 1],
        "υσω" => [33 94, 4 2, 32 1],
        "κυσω" => [4 2],
        "ωσω" => [33 84, 26 2, 27 1],
        "ϊσω" => [27 3],
        "ᾰσω" => [33 77, 16 6, 27 1, 28 1],
        "ῐσω" => [27 105, 33 11, 20 2],
        "τω" => [31 6],
        "χω" => [1 2, 15 2],
        "ψω" => [33 72],
    } listed {
        0 => [
            "ἐξενεγκω",
        ],
        8 => [
            "λεσω", "ὀλεσω",
        ],
        31 => [
            "ἐκθω",
        ],
        33 => [
            "ἐκχεω",
        ],
    }, false, None),
    // FUTURE_IND_ACT_1_DU, from FUTURE_IND_ACT_1_PL. Few or no words have it: changed as FUTURE_IND_ACT_2_PL is into FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_1_DU, [FUTURE_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1381],
    } listed {}, true, Some((FUTURE_IND_ACT_2_PL, FUTURE_IND_ACT_2_DU))),
    // FUTURE_IND_ACT_1_PL, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_ACT_1_PL, [FUTURE_OPT_ACT_1_SG], [("~ιην", "~υμεν"), ("~ιμῐ", "~μεν"), ("~ιμῐ", "~μες"), ("~ῳην", "~ωμεν")], rules {
        "" => [1 1119, 0 255, 2 4, 3 2],
        "ν" => [0 255, 3 2],
        "ιην" => [0 255],
        "ῳην" => [3 2],
        "ῐ" => [1 1119, 2 4],
        "εοιμῐ" => [1 5, 2 4],
    } listed {
        2 => [
            "κᾰτᾰστᾱσεοιμῐ", "ἐκστᾱσεοιμῐ", "ἐνστᾱσεοιμῐ", "ἐπῐστᾱσεοιμῐ",
        ],
    }, true, None),
    // FUTURE_IND_ACT_2_SG, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_IND_ACT_2_SG, [FUTURE_OPT_ACT_1_PL], [("~οιμεν", "~εις"), ("~οιμες", "~ις"), ("~ῳμεν", "~ᾳς")], rules {
        "" => [0 1374, 1 4, 2 2],
        "ν" => [0 1374, 2 2],
        "ῳμεν" => [2 2],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_IND_ACT_2_DU, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_ACT_2_DU, [FUTURE_OPT_ACT_1_SG], [("~οιην", "~ειτον"), ("~οιμῐ", "~ετον"), ("~οιμῐ", "~ιτον"), ("~ῳην", "~ᾱτον")], rules {
        "" => [1 1119, 0 255, 2 4, 3 2],
        "ν" => [0 255, 3 2],
        "ιην" => [0 255],
        "ῳην" => [3 2],
        "ῐ" => [1 1119, 2 4],
        "εοιμῐ" => [1 5, 2 4],
    } listed {}, true, None),
    // FUTURE_IND_ACT_2_PL, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_ACT_2_PL, [FUTURE_IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1381],
    } listed {}, true, None),
    // FUTURE_IND_ACT_3_SG, from FUTURE_IND_ACT_2_SG.
    relation!(FUTURE_IND_ACT_3_SG, [FUTURE_IND_ACT_2_SG], [("~ς", "~")], rules {
        "" => [0 1380],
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
        "" => [0 1373, 1 4, 2 2],
        "ν" => [0 1373, 2 2],
        "ῳμεν" => [2 2],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_IND_MID_1_SG, from FUTURE_IND_ACT_1_PL.
    relation!(FUTURE_IND_MID_1_SG, [FUTURE_IND_ACT_1_PL], [("~ῑψομεν", "~ῐφησομαι"), ("~μεν", "~υμαι"), ("~εν", "~αι"), ("~ες", "~αι")], rules {
        "" => [2 1273, 3 4, 0 2, 1 2],
        "ῑψομεν" => [2 3, 0 2],
        "ς" => [3 4],
    } listed {}, true, None),
    // FUTURE_IND_MID_1_DU, from FUTURE_IND_MID_1_PL. Few or no words have it: changed as FUTURE_IND_MID_2_PL is into FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_1_DU, [FUTURE_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1536],
    } listed {}, true, Some((FUTURE_IND_MID_2_PL, FUTURE_IND_MID_2_DU))),
    // FUTURE_IND_MID_1_PL, from FUTURE_IND_MID_1_SG.
    relation!(FUTURE_IND_MID_1_PL, [FUTURE_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_IND_MID_2_SG, [FUTURE_OPT_ACT_1_SG], [("~ῑψοιμῐ", "~ῐφησῃ"), ("~εοιμῐ", "~ῃ"), ("~οιην", "~ει"), ("~οιμῐ", "~ει"), ("~οιμῐ", "~ῃ"), ("~ῳην", "~ᾳ")], rules {
        "" => [4 1025, 2 246, 1 4, 0 2, 3 2, 5 1],
        "ν" => [2 246, 5 1],
        "ιην" => [2 246],
        "ῐ" => [4 1025, 1 4, 0 2, 3 2],
        "εοιμῐ" => [1 4, 4 4],
        "ῑψοιμῐ" => [4 3, 0 2],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_DU, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_MID_2_DU, [FUTURE_IND_ACT_2_DU], [("~ῑψετον", "~ῐφησεσθον"), ("~τον", "~ισθον"), ("~τον", "~σθον")], rules {
        "" => [2 1277, 0 2, 1 2],
        "ῑψετον" => [2 3, 0 2],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_PL, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_2_PL, [FUTURE_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // FUTURE_IND_MID_3_SG, from FUTURE_IND_MID_2_DU.
    relation!(FUTURE_IND_MID_3_SG, [FUTURE_IND_MID_2_DU], [("~εσθον", "~ται"), ("~σθον", "~ται")], rules {
        "" => [1 1533, 0 3],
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
        "" => [0 1536],
    } listed {}, true, None),
    // FUTURE_IND_PASS_1_SG, from AORIST_SUBJ_PASS_1_PL.
    relation!(FUTURE_IND_PASS_1_SG, [AORIST_SUBJ_PASS_1_PL], [("~ενεχθωμεν", "~οισθησομαι"), ("~εφθωμεν", "~απησομαι"), ("~ληθωμεν", "~εκλησομαι"), ("~ῡνθωμεν", "~ῠνθησομαι"), ("~σθωμεν", "~θησομαι"), ("~φθωμεν", "~πησομαι"), ("~ᾰθωμεν", "~ησομαι"), ("~θωμεν", "~ησομαι"), ("~θωμεν", "~σθησομαι"), ("~θωμεν", "~σομαι"), ("ἐ~ωμεν", "~ησομαι"), ("~ωμεν", "~ησησομαι"), ("~ωμεν", "~ησομαι")], rules {
        "" => [12 913, 7 8, 10 7, 6 6, 4 5, 11 5, 3 4, 0 3, 1 3, 2 3, 5 2, 8 2, 9 2],
        "ηθωμεν" => [12 285, 10 6, 2 3, 9 2, 8 1],
        "κληθωμεν" => [12 5, 2 3],
        "νθωμεν" => [12 16, 3 4, 7 1],
        "σθωμεν" => [12 262, 4 5, 11 1],
        "ησθωμεν" => [12 9, 4 4],
        "φθωμεν" => [12 48, 7 6, 1 3, 5 2],
        "εχθωμεν" => [12 5, 0 3],
        "ᾰθωμεν" => [12 8, 6 6],
        "λωμεν" => [11 2, 12 2],
    } listed {
        0 => [
            "ἐξενεχθωμεν",
        ],
        3 => [
            "πλᾰτῡνθωμεν",
        ],
        5 => [
            "ἐπῐσκεφθωμεν",
        ],
        12 => [
            "ἐκτεθωμεν", "ἐκχυθωμεν", "ἐξεργᾰσθωμεν", "ἐρᾰσθωμεν",
        ],
    }, false, None),
    // FUTURE_IND_PASS_1_DU, from FUTURE_IND_PASS_1_SG. Few or no words have it: changed as FUTURE_IND_PASS_2_SG is into FUTURE_IND_PASS_2_DU.
    relation!(FUTURE_IND_PASS_1_DU, [FUTURE_IND_PASS_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 1065],
    } listed {}, true, Some((FUTURE_IND_PASS_2_SG, FUTURE_IND_PASS_2_DU))),
    // FUTURE_IND_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~ῃ")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθον")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_IND_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθε")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_IND_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_IND_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εται")], rules {
        "" => [0 1065],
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
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_1_SG, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_1_SG, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιην"), ("~ω", "~οιμῐ"), ("~ω", "~ῳην")], rules {
        "" => [1 1123, 0 255, 2 2],
        "ιω" => [0 9],
        "λω" => [0 28],
        "μω" => [0 9],
        "νω" => [0 64],
        "ξω" => [1 168],
        "ρω" => [0 27],
        "σω" => [1 860, 0 3],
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
        "" => [0 1380],
    } listed {}, true, Some((FUTURE_OPT_ACT_2_PL, FUTURE_OPT_ACT_2_DU))),
    // FUTURE_OPT_ACT_1_PL, from FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_1_PL, [FUTURE_OPT_ACT_2_DU], [("~τον", "~μεν"), ("~τον", "~μες")], rules {
        "" => [0 1376, 1 4],
        "εοιτον" => [0 6, 1 4],
    } listed {
        1 => [
            "κᾰτᾰστᾱσεοιτον", "ἐκστᾱσεοιτον", "ἐνστᾱσεοιτον", "ἐπῐστᾱσεοιτον",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_2_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~ς"), ("~ν", "~ς")], rules {
        "" => [0 1123, 1 257],
        "ν" => [1 257],
        "ῐ" => [0 1123],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_2_DU, from FUTURE_IND_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_2_DU, [FUTURE_IND_ACT_1_SG], [("~ω", "~οιτον"), ("~ω", "~ῳτον")], rules {
        "" => [0 1378, 1 2],
    } listed {
        1 => [
            "σκεδω", "σκῐω",
        ],
    }, true, None),
    // FUTURE_OPT_ACT_2_PL, from FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_2_PL, [FUTURE_OPT_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1380],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_SG, from FUTURE_OPT_ACT_1_SG.
    relation!(FUTURE_OPT_ACT_3_SG, [FUTURE_OPT_ACT_1_SG], [("~μῐ", "~"), ("~ν", "~")], rules {
        "" => [0 1123, 1 257],
        "ν" => [1 257],
        "ῐ" => [0 1123],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_DU, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_OPT_ACT_3_DU, [FUTURE_OPT_ACT_1_PL], [("~μεν", "~την"), ("~μες", "~τᾱν")], rules {
        "" => [0 1376, 1 4],
        "ν" => [0 1376],
        "ς" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_ACT_3_PL, from FUTURE_OPT_ACT_2_DU.
    relation!(FUTURE_OPT_ACT_3_PL, [FUTURE_OPT_ACT_2_DU], [("~τον", "~εν")], rules {
        "" => [0 1380],
    } listed {}, true, None),
    // FUTURE_OPT_MID_1_SG, from FUTURE_OPT_ACT_1_PL.
    relation!(FUTURE_OPT_MID_1_SG, [FUTURE_OPT_ACT_1_PL], [("~ῑψοιμεν", "~ῐφησοιμην"), ("~εν", "~ην"), ("~ες", "~ᾱν")], rules {
        "" => [1 1275, 2 4, 0 2],
        "ν" => [1 1275, 0 2],
        "ῑψοιμεν" => [1 3, 0 2],
        "ς" => [2 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_1_DU, from FUTURE_OPT_MID_1_SG. Few or no words have it: changed as FUTURE_OPT_MID_2_SG is into FUTURE_OPT_MID_2_DU.
    relation!(FUTURE_OPT_MID_1_DU, [FUTURE_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1536],
    } listed {}, true, Some((FUTURE_OPT_MID_2_SG, FUTURE_OPT_MID_2_DU))),
    // FUTURE_OPT_MID_1_PL, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_1_PL, [FUTURE_OPT_MID_1_SG], [("~ην", "~εθᾰ"), ("~ᾱν", "~εθᾰ")], rules {
        "" => [0 1532, 1 4],
        "ην" => [0 1532],
        "ᾱν" => [1 4],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_SG, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_2_SG, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~ο")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_DU, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_2_DU, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~σθον")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // FUTURE_OPT_MID_2_PL, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_2_PL, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~σθε")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_SG, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_3_SG, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~το")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_DU, from FUTURE_OPT_MID_1_SG.
    relation!(FUTURE_OPT_MID_3_DU, [FUTURE_OPT_MID_1_SG], [("~μ~", "~σθ~")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // FUTURE_OPT_MID_3_PL, from FUTURE_OPT_MID_1_PL.
    relation!(FUTURE_OPT_MID_3_PL, [FUTURE_OPT_MID_1_PL], [("~μεθᾰ", "~ντο")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμην")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_1_DU, from FUTURE_OPT_PASS_1_SG. Few or no words have it: changed as FUTURE_OPT_PASS_2_SG is into FUTURE_OPT_PASS_2_DU.
    relation!(FUTURE_OPT_PASS_1_DU, [FUTURE_OPT_PASS_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1065],
    } listed {}, true, Some((FUTURE_OPT_PASS_2_SG, FUTURE_OPT_PASS_2_DU))),
    // FUTURE_OPT_PASS_1_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_1_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιμεθᾰ")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιο")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθον")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_2_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_2_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθε")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_SG, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_SG, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιτο")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_DU, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_DU, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ισθην")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // FUTURE_OPT_PASS_3_PL, from FUTURE_IND_PASS_1_SG.
    relation!(FUTURE_OPT_PASS_3_PL, [FUTURE_IND_PASS_1_SG], [("~μαι", "~ιντο")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // AORIST_IND_ACT_1_SG, from AORIST_IND_ACT_3_PL.
    relation!(AORIST_IND_ACT_1_SG, [AORIST_IND_ACT_3_PL], [("~εσᾰν", "~ηκᾰ"), ("~οσᾰν", "~ωκᾰ"), ("~σᾰν", "~ν"), ("~ν", "~"), ("~", "~")], rules {
        "" => [3 1402, 4 143, 2 17, 0 2, 1 2],
        "ον" => [4 143],
        "ᾰν" => [3 1402, 2 17, 0 2, 1 2],
        "εσᾰν" => [3 34, 0 2],
        "βησᾰν" => [2 5, 3 4],
        "οσᾰν" => [3 5, 1 2],
        "ωσᾰν" => [3 101, 2 6],
        "γνωσᾰν" => [2 4],
    } listed {
        0 => [
            "ἐθεσᾰν", "ἐπενεθεσᾰν",
        ],
        1 => [
            "ἀντᾰπεδοσᾰν", "ἐδοσᾰν",
        ],
        2 => [
            "εἰσᾰνεβησᾰν", "κᾰτεβησᾰν", "πᾰρεβησᾰν", "ἀμφεστησᾰν", "ἐπεξεβησᾰν", "ἐτλησᾰν",
            "ἑᾱλωσᾰν",
        ],
    }, true, None),
    // AORIST_IND_ACT_1_DU, from AORIST_IND_ACT_1_PL. Few or no words have it: changed as AORIST_IND_ACT_2_PL is into AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_1_DU, [AORIST_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1570],
    } listed {}, true, Some((AORIST_IND_ACT_2_PL, AORIST_IND_ACT_2_DU))),
    // AORIST_IND_ACT_1_PL, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_1_PL, [AORIST_IND_ACT_1_SG], [("~ηκᾰ", "~εμεν"), ("~ωκᾰ", "~ομεν"), ("~ν", "~μεν"), ("~", "~μεν")], rules {
        "" => [3 1402, 2 160, 0 2, 1 2],
        "ν" => [2 160],
        "ᾰ" => [3 1402, 0 2, 1 2],
        "κᾰ" => [3 24, 0 2, 1 2],
        "ωκᾰ" => [1 2],
        "σᾰ" => [3 1017],
    } listed {
        0 => [
            "ἐθηκᾰ", "ἐπενεθηκᾰ",
        ],
        1 => [
            "ἀντᾰπεδωκᾰ", "ἐδωκᾰ",
        ],
    }, true, None),
    // AORIST_IND_ACT_2_SG, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_2_SG, [AORIST_IND_ACT_1_SG], [("~ον", "~ες"), ("~ν", "~ς"), ("~", "~ς")], rules {
        "" => [2 1407, 0 143, 1 17],
        "ν" => [0 143, 1 17],
        "ην" => [1 9],
        "ον" => [0 143],
        "ων" => [1 6],
        "ᾰ" => [2 1407],
    } listed {}, true, None),
    // AORIST_IND_ACT_2_DU, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_2_DU, [AORIST_IND_ACT_1_SG], [("~ηκᾰ", "~ετον"), ("~ωκᾰ", "~οτον"), ("~ον", "~ετον"), ("~ν", "~τον"), ("~", "~τον")], rules {
        "" => [4 1402, 2 143, 3 17, 0 2, 1 2],
        "ν" => [2 143, 3 17],
        "ην" => [3 9],
        "ον" => [2 143],
        "ων" => [3 6],
        "ᾰ" => [4 1402, 0 2, 1 2],
        "κᾰ" => [4 24, 0 2, 1 2],
        "ωκᾰ" => [1 2],
        "σᾰ" => [4 1017],
    } listed {
        0 => [
            "ἐθηκᾰ", "ἐπενεθηκᾰ",
        ],
        1 => [
            "ἀντᾰπεδωκᾰ", "ἐδωκᾰ",
        ],
    }, true, None),
    // AORIST_IND_ACT_2_PL, from AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_2_PL, [AORIST_IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1570],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_SG, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_3_SG, [AORIST_IND_ACT_1_SG], [("~ον", "~ε"), ("~ν", "~"), ("~ᾰ", "~ε")], rules {
        "" => [2 1407, 0 143, 1 17],
        "ν" => [0 143, 1 17],
        "ην" => [1 9],
        "ον" => [0 143],
        "ων" => [1 6],
        "ᾰ" => [2 1407],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_DU, from AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_3_DU, [AORIST_IND_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1570],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_PL, from IMPERFECT_ACT_3_SG.
    relation!(AORIST_IND_ACT_3_PL, [IMPERFECT_ACT_3_SG], [("~ιγνωσκε", "~νωσᾰν"), ("~αμβᾰνε", "~ᾰβον"), ("~υγχᾰνε", "~ῠχον"), ("~γχᾰνε", "~χον"), ("~εφερε", "~ηνεγκᾰν"), ("~θῑστη", "~τεστησᾰν"), ("~μβᾰνε", "~βον"), ("~νθᾰνε", "~θον"), ("~τρεχε", "~θρεξᾰν"), ("~τῐθει", "~θηκᾰν"), ("~αινε", "~ηνᾰν"), ("~αινε", "~ησᾰν"), ("~αινε", "~ᾱνᾰν"), ("~αυνε", "~ᾰσᾰν"), ("~ειπε", "~ῐπον"), ("~ευγε", "~ῠγον"), ("~λεγε", "~ιπον"), ("~ᾰλλε", "~ηλᾰν"), ("~ῃρει", "~ειλον"), ("~ῐδου", "~οσᾰν"), ("~ῑστη", "~εστησᾰν"), ("ε~ινε", "ἐ~νᾰν"), ("~αζε", "~ᾰσᾰν"), ("~γνῡ", "~ξᾰν"), ("~θει", "~σᾰν"), ("~ιζε", "~ῐσᾰν"), ("~ινε", "~νᾰν"), ("~ιχε", "~σχον"), ("~λλε", "~ιλᾰν"), ("~ννῡ", "~σᾰν"), ("~πτε", "~ψᾰν"), ("~σκε", "~ξᾰν"), ("~σσε", "~ξον"), ("~σσε", "~ξᾰν"), ("~ττε", "~ξᾰν"), ("~ᾰνε", "~ησᾰν"), ("~ᾰνε", "~ον"), ("~ῃρε", "~ηρᾰν"), ("~ῑει", "~ηκᾰν"), ("~ῠνε", "~ῡνᾰν"), ("~ῳζε", "~ωσᾰν"), ("~βε", "~ψᾰν"), ("~γε", "~ξᾰν"), ("~δε", "~σᾰν"), ("~εε", "~ησᾰν"), ("~ει", "~ησᾰν"), ("~ει", "ἐ~ησᾰν"), ("~ζε", "~γξᾰν"), ("~ζε", "~ξᾰν"), ("~ζε", "~σᾰν"), ("~θε", "~σᾰν"), ("~ιε", "~υσᾰν"), ("~κε", "~ξᾰν"), ("~κε", "~ᾰν"), ("~λε", "~ον"), ("~με", "~ιμᾰν"), ("~νε", "~ινᾰν"), ("~νε", "~ον"), ("~νε", "~σᾰν"), ("~νῡ", "~οσᾰν"), ("~νῡ", "~σᾰν"), ("~ου", "~ωσᾰν"), ("~πε", "~ψᾰν"), ("~σε", "~ᾰν"), ("~φε", "~ψᾰν"), ("~χε", "~ξᾰν"), ("~ᾰε", "~ησᾰν"), ("~ῠε", "~ῡσᾰν"), ("~ῡε", "~ῠσᾰν"), ("~ε", "~αγον"), ("~ε", "~ησᾰν"), ("~ε", "~σᾰν"), ("~ε", "~υσᾰν"), ("~ε", "~ᾰγον"), ("~ε", "~ᾰν"), ("~ε", "~ῠσᾰν"), ("~ι", "~σᾰν"), ("~ι", "~υσᾰν"), ("~ι", "~ᾰν"), ("~υ", "~σᾰν"), ("~ᾱ", "~ασᾰν"), ("~ᾱ", "~ησᾰν"), ("~ᾱ", "~ᾰσᾰν"), ("~", "~σᾰν")], rules {
        "" => [45 273, 49 208, 71 135, 61 77, 81 60, 74 44, 30 35, 33 34, 42 26, 76 21, 83 21, 48 19, 70 16, 52 15, 62 15, 65 15, 10 12, 12 11, 23 11, 64 11, 6 9, 29 9, 67 9, 4 8, 18 8, 38 8, 27 7, 28 7, 50 7, 17 6, 20 6, 43 6, 44 6, 73 6, 77 6, 5 5, 11 5, 37 5, 39 5, 41 5, 63 5, 82 5, 8 4, 9 4, 22 4, 40 4, 57 4, 1 3, 14 3, 19 3, 24 3, 25 3, 34 3, 36 3, 47 3, 54 3, 60 3, 68 3, 72 3, 78 3, 0 2, 2 2, 3 2, 7 2, 13 2, 15 2, 16 2, 21 2, 26 2, 31 2, 32 2, 35 2, 46 2, 51 2, 53 2, 55 2, 56 2, 58 2, 59 2, 66 2, 69 2, 75 2, 79 2, 80 2],
        "ε" => [49 208, 71 135, 74 44, 30 35, 33 34, 42 26, 48 19, 70 16, 52 15, 62 15, 65 15, 10 12, 12 11, 64 11, 6 9, 67 9, 4 8, 27 7, 28 7, 50 7, 17 6, 43 6, 44 6, 73 6, 11 5, 37 5, 39 5, 41 5, 63 5, 8 4, 22 4, 40 4, 57 4, 1 3, 14 3, 25 3, 34 3, 36 3, 47 3, 54 3, 68 3, 72 3, 0 2, 2 2, 3 2, 7 2, 13 2, 15 2, 16 2, 21 2, 26 2, 31 2, 32 2, 35 2, 51 2, 53 2, 55 2, 56 2, 58 2, 66 2, 69 2, 75 2, 83 1],
        "βε" => [41 5],
        "γε" => [42 26, 73 6, 15 2, 16 2, 69 2],
        "ηγε" => [73 5, 42 4, 69 2],
        "υγε" => [15 2],
        "δε" => [43 6, 70 2, 83 1],
        "εε" => [44 6, 71 2, 72 1, 74 1],
        "ζε" => [49 208, 48 19, 22 4, 40 4, 25 3, 47 3, 70 2],
        "αζε" => [22 4, 49 2],
        "ιζε" => [49 11, 25 3],
        "λᾰζε" => [49 3, 47 2],
        "ῐζε" => [49 113, 48 4],
        "ῳζε" => [40 4],
        "θε" => [50 7],
        "ιε" => [71 7, 51 2],
        "κε" => [52 15, 0 2, 31 2, 53 2, 72 2, 75 2, 70 1],
        "ηκε" => [52 6],
        "λκε" => [72 2, 75 2],
        "λε" => [28 7, 70 7, 17 6, 54 3],
        "ελλε" => [28 7, 70 1],
        "ᾰλλε" => [17 6, 54 1],
        "με" => [55 2],
        "νε" => [74 29, 10 12, 12 11, 6 9, 11 5, 39 5, 57 4, 1 3, 36 3, 2 2, 3 2, 7 2, 13 2, 21 2, 26 2, 35 2, 56 2, 58 2],
        "ενε" => [56 2],
        "ινε" => [10 12, 12 11, 11 5, 74 5, 21 2, 26 2],
        "βαινε" => [11 5, 74 1],
        "ραινε" => [12 7, 26 1],
        "εινε" => [74 4],
        "μνε" => [57 3],
        "υνε" => [13 2],
        "ᾰνε" => [6 9, 1 3, 36 3, 2 2, 3 2, 7 2, 35 2, 58 1],
        "βᾰνε" => [6 9, 1 3],
        "ῠνε" => [39 5],
        "ῡνε" => [74 21, 58 1],
        "πε" => [62 15, 14 3],
        "ρε" => [74 11, 4 8, 37 5, 70 2, 71 1],
        "ερε" => [4 8],
        "ιρε" => [74 9, 70 1],
        "ῃρε" => [37 5],
        "σε" => [33 34, 63 5, 32 2],
        "τε" => [30 35, 34 3],
        "πτε" => [30 35],
        "ττε" => [34 3],
        "υε" => [71 90],
        "φε" => [64 11],
        "χε" => [65 15, 27 7, 8 4, 74 2],
        "εχε" => [8 4],
        "ιχε" => [27 7, 65 2],
        "ᾰε" => [66 2],
        "ῑε" => [71 5],
        "ῠε" => [67 9, 71 3],
        "ῡε" => [71 24, 68 3],
        "η" => [83 8, 20 6, 5 5],
        "τη" => [20 6, 5 5],
        "ι" => [45 273, 76 21, 18 8, 38 8, 77 6, 9 4, 24 3, 78 3, 46 2],
        "γει" => [45 37],
        "θει" => [45 12, 9 4, 24 3, 46 1],
        "ωθει" => [24 3],
        "ῐθει" => [9 4],
        "λει" => [45 18, 76 11, 77 3, 78 1],
        "πλει" => [77 3],
        "ᾰλει" => [76 9, 45 1],
        "ρει" => [45 38, 18 8, 77 1],
        "ῃρει" => [18 8],
        "ῑει" => [38 8],
        "υ" => [61 77, 19 3, 79 2],
        "δου" => [19 3, 61 2],
        "ᾱ" => [81 60, 83 12, 82 5, 80 2],
        "λᾱ" => [82 3, 81 2, 80 1],
        "μᾱ" => [81 9],
        "νᾱ" => [81 10],
        "ρᾱ" => [83 6, 81 2],
        "τᾱ" => [81 10],
        "ῡ" => [23 11, 29 9, 60 3, 59 2],
        "γνῡ" => [23 11],
        "ννῡ" => [29 9],
    } listed {
        15 => [
            "ὑπεξεφευγε",
        ],
        19 => [
            "προυδῐδου", "ἀντᾰπεδῐδου", "ἐδῐδου",
        ],
    }, false, None),
    // AORIST_IND_MID_1_SG, from AORIST_IND_ACT_1_PL.
    relation!(AORIST_IND_MID_1_SG, [AORIST_IND_ACT_1_PL], [("~ημεν", "~ᾰμην"), ("~μεν", "~σᾰμην"), ("~εν", "~ην")], rules {
        "" => [2 1377, 1 5, 0 3],
        "ημεν" => [0 3, 1 3],
        "ᾰμεν" => [2 1266],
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
        "" => [0 1529],
    } listed {}, true, Some((AORIST_IND_MID_3_SG, AORIST_IND_MID_3_DU))),
    // AORIST_IND_MID_1_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_1_PL, [AORIST_IND_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_IND_MID_2_SG, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_SG, [AORIST_IND_MID_1_SG], [("~εμην", "~ου"), ("~ᾰμην", "~ω"), ("~μην", "~υ")], rules {
        "" => [1 1388, 2 135, 0 4],
        "εμην" => [0 4],
        "ομην" => [2 135],
        "ᾰμην" => [1 1388],
    } listed {}, true, None),
    // AORIST_IND_MID_2_DU, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_DU, [AORIST_IND_MID_1_SG], [("~ομην", "~εσθον"), ("~μην", "~σθον")], rules {
        "" => [1 1399, 0 130],
        "ομην" => [0 130, 1 5],
        "δομην" => [0 9, 1 5],
        "ᾰμην" => [1 1389],
    } listed {
        1 => [
            "προυδομην", "πᾰρεδομην", "ἀντᾰπεδομην", "ἐδομην",
        ],
    }, true, None),
    // AORIST_IND_MID_2_PL, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_2_PL, [AORIST_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_IND_MID_3_SG, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_SG, [AORIST_IND_MID_2_DU], [("~σθον", "~το")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_IND_MID_3_DU, from AORIST_IND_MID_2_DU.
    relation!(AORIST_IND_MID_3_DU, [AORIST_IND_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_IND_MID_3_PL, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_3_PL, [AORIST_IND_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_IND_PASS_1_SG, from IMPERFECT_ACT_3_SG.
    relation!(AORIST_IND_PASS_1_SG, [IMPERFECT_ACT_3_SG], [("~αμβᾰνε", "~ηφθην"), ("~ᾰμβᾰνε", "~ηφθην"), ("~εφερε", "~ηνεχθην"), ("~θῑστη", "~τεστᾰθην"), ("ε~αινε", "ἐ~ᾰνθην"), ("~αι~ε", "~ᾰ~ην"), ("~αινε", "~ᾰθην"), ("~αινε", "~ᾰνθην"), ("~αινε", "~ᾱνθην"), ("~αλλε", "~ληθην"), ("~αυνε", "~ᾰθην"), ("~εινε", "~ᾰθην"), ("~ειρε", "~ᾰρην"), ("~ηγνῡ", "~ᾰγην"), ("~ᾰλει", "~ληθην"), ("~ῐδου", "~οθην"), ("~ῐθει", "~εθην"), ("~ῑστη", "~εστᾰθην"), ("ε~ινε", "ἐ~νθην"), ("~γνῡ", "~χθην"), ("~ε~ε", "~ᾰ~ην"), ("~θει", "~σθην"), ("~ιζε", "~ῐσθην"), ("~ινε", "~νθην"), ("~ιρε", "~ρθην"), ("~ννῡ", "~σθην"), ("~πτε", "~φην"), ("~πτε", "~φθην"), ("~σσε", "~χθην"), ("~ττε", "~χθην"), ("~ᾰζε", "~ασθην"), ("~ᾰνε", "~ηθην"), ("~ῃρε", "~ηρθην"), ("~ῑνε", "~ῐθην"), ("~ῠνε", "~ῡνθην"), ("~ῡ~ε", "~ῠ~θην"), ("~ῡνε", "~ῠθην"), ("~ῳζε", "~ωθην"), ("ἐ~ει", "~ηθην"), ("~βε", "~φθην"), ("~γε", "~χθην"), ("~δε", "~σθην"), ("~εε", "~ηθην"), ("~ει", "~ηθην"), ("~ει", "~ησθην"), ("~ει", "~ῠην"), ("~ζε", "~σθην"), ("~ζε", "~χθην"), ("~θε", "~σθην"), ("~κε", "~θην"), ("~κε", "~χθην"), ("~λε", "~ην"), ("~λε", "~θην"), ("~νῡ", "~οσθην"), ("~ου", "~ωθην"), ("~πε", "~φθην"), ("~σε", "~θην"), ("~τε", "~ην"), ("~ῠε", "~ῡθην"), ("~ῡε", "~ῠθην"), ("~ε", "~ηθην"), ("~ε", "~ην"), ("~ε", "~θην"), ("~ε", "~σθην"), ("~ι", "~θην"), ("~ι", "~σθην"), ("~ι", "~υσθην"), ("~υ", "~θην"), ("~ᾱ", "~ασθην"), ("~ᾱ", "~ηθην"), ("~ᾱ", "~ησθην"), ("~ᾱ", "~ᾰσθην"), ("~", "~θην")], rules {
        "" => [43 223, 46 189, 62 86, 54 64, 69 38, 28 28, 40 28, 63 25, 27 21, 59 13, 55 12, 23 10, 47 10, 64 10, 1 9, 72 9, 14 8, 17 8, 60 7, 2 6, 7 6, 24 6, 25 6, 3 5, 19 5, 32 5, 35 5, 38 5, 42 5, 52 5, 65 5, 68 5, 34 4, 37 4, 58 4, 70 4, 12 3, 13 3, 15 3, 20 3, 21 3, 26 3, 31 3, 41 3, 44 3, 48 3, 49 3, 50 3, 53 3, 57 3, 61 3, 66 3, 71 3, 0 2, 4 2, 5 2, 6 2, 8 2, 9 2, 10 2, 11 2, 16 2, 18 2, 22 2, 29 2, 30 2, 33 2, 36 2, 39 2, 45 2, 51 2, 56 2, 67 2],
        "ε" => [46 189, 62 86, 28 28, 40 28, 63 25, 27 21, 59 13, 55 12, 23 10, 47 10, 1 9, 60 7, 2 6, 7 6, 24 6, 32 5, 35 5, 42 5, 52 5, 34 4, 37 4, 58 4, 12 3, 20 3, 26 3, 31 3, 41 3, 48 3, 49 3, 50 3, 57 3, 61 3, 0 2, 4 2, 5 2, 6 2, 8 2, 9 2, 10 2, 11 2, 18 2, 22 2, 29 2, 30 2, 33 2, 36 2, 39 2, 51 2, 56 2, 72 1],
        "βε" => [39 2],
        "γε" => [40 28, 61 1],
        "δε" => [41 3],
        "εε" => [42 5],
        "ζε" => [46 189, 47 10, 37 4, 22 2, 30 2],
        "ιζε" => [46 9, 22 2],
        "πᾰζε" => [46 3, 47 3],
        "ῐζε" => [46 109, 47 2],
        "στῐζε" => [47 2],
        "ῳζε" => [37 4],
        "θε" => [48 3],
        "ιε" => [63 7],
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
        "υε" => [62 52, 63 13],
        "αυε" => [63 5],
        "ευε" => [62 50, 63 3],
        "ουε" => [63 5, 62 2],
        "φε" => [62 5, 20 2, 61 1],
        "χε" => [62 9],
        "ῠε" => [58 4, 62 2, 63 2],
        "ῡε" => [59 13, 62 6, 63 1],
        "η" => [17 8, 3 5, 72 1],
        "θῑστη" => [3 5],
        "ι" => [43 223, 64 10, 14 8, 38 5, 65 5, 21 3, 44 3, 66 3, 16 2, 45 2],
        "ᾰγει" => [44 2, 43 1],
        "θει" => [43 6, 21 3, 16 2],
        "ρκει" => [65 2, 43 1],
        "λει" => [43 14, 14 8, 66 2, 64 1, 65 1],
        "ᾰλει" => [14 8, 43 1],
        "ρρει" => [45 2],
        "ῃρει" => [64 3],
        "υ" => [54 64, 15 3, 67 2],
        "δου" => [15 3, 54 2],
        "ᾱ" => [69 38, 72 7, 68 5, 70 4, 71 3],
        "λᾱ" => [68 3, 69 2, 71 2],
        "μᾱ" => [69 7],
        "ρᾱ" => [72 4, 68 1, 69 1, 70 1],
        "τᾱ" => [69 7],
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
        "" => [0 1209],
    } listed {}, true, Some((AORIST_IND_PASS_2_SG, AORIST_IND_PASS_2_DU))),
    // AORIST_IND_PASS_1_PL, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_1_PL, [AORIST_IND_PASS_1_SG], [("~ν", "~μεν")], rules {
        "" => [0 1209],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_SG, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_2_SG, [AORIST_IND_PASS_1_SG], [("~ν", "~ς")], rules {
        "" => [0 1209],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_DU, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_2_DU, [AORIST_IND_PASS_1_SG], [("~ν", "~τον")], rules {
        "" => [0 1209],
    } listed {}, true, None),
    // AORIST_IND_PASS_2_PL, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_2_PL, [AORIST_IND_PASS_1_SG], [("~ν", "~τε")], rules {
        "" => [0 1209],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_SG, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_3_SG, [AORIST_IND_PASS_1_SG], [("~ν", "~")], rules {
        "" => [0 1209],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_DU, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_3_DU, [AORIST_IND_PASS_1_SG], [("~ν", "~την")], rules {
        "" => [0 1209],
    } listed {}, true, None),
    // AORIST_IND_PASS_3_PL, from AORIST_IND_PASS_1_SG.
    relation!(AORIST_IND_PASS_3_PL, [AORIST_IND_PASS_1_SG], [("~ν", "~σᾰν")], rules {
        "" => [0 1209],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_1_SG, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_SUBJ_ACT_1_SG, [AORIST_SUBJ_MID_1_PL], [("~ησωμεθᾰ", "~ω"), ("~ωμεθᾰ", "~εσω"), ("~μεθᾰ", "~")], rules {
        "" => [2 1383, 0 3, 1 2],
        "βησωμεθᾰ" => [0 3, 2 3],
    } listed {
        1 => [
            "λωμεθᾰ", "ὀλωμεθᾰ",
        ],
    }, true, None),
    // AORIST_SUBJ_ACT_1_DU, from AORIST_SUBJ_ACT_3_DU. Few or no words have it: changed as AORIST_SUBJ_ACT_3_PL is into AORIST_SUBJ_ACT_1_PL.
    relation!(AORIST_SUBJ_ACT_1_DU, [AORIST_SUBJ_ACT_3_DU], [("~σῐ", "~μεν")], rules {
        "" => [0 1573],
    } listed {}, true, Some((AORIST_SUBJ_ACT_3_PL, AORIST_SUBJ_ACT_1_PL))),
    // AORIST_SUBJ_ACT_1_PL, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_ACT_1_PL, [AORIST_SUBJ_ACT_1_SG], [("~", "~μεν")], rules {
        "" => [0 1573],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_SG, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_SUBJ_ACT_2_SG, [AORIST_SUBJ_ACT_1_SG], [("~ω", "~ῃς"), ("~ω", "~ῳς"), ("ω~", "ῃς~")], rules {
        "" => [0 1558, 1 10, 2 2],
        "δω" => [0 12, 1 4],
        "νω" => [0 81, 1 4],
        "γνω" => [1 4],
        "σω" => [0 1020],
    } listed {
        1 => [
            "δω", "προδω", "πᾰρᾰδω", "ἀντᾰποδω",
        ],
        2 => [
            "ω",
        ],
    }, true, None),
    // AORIST_SUBJ_ACT_2_DU, from AORIST_SUBJ_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_2_DU, [AORIST_SUBJ_ACT_2_SG], [("~ᾳς", "~ᾱτον"), ("~ῃς", "~ητον"), ("~ῃσ", "~ητον"), ("~ῳς", "~ωτον"), ("ῃς~", "ητον~")], rules {
        "" => [1 1558, 3 10, 4 2, 0 1, 2 1],
        "ῃς" => [1 1558, 4 2],
        "ῳς" => [3 10],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_PL, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_2_PL, [AORIST_SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1572],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_3_SG, from AORIST_SUBJ_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_3_SG, [AORIST_SUBJ_ACT_2_SG], [("~ς", "~"), ("~σ", "~σῐ")], rules {
        "" => [0 1572, 1 1],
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
        "" => [0 1573],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_1_SG, from AORIST_SUBJ_MID_1_PL.
    relation!(AORIST_SUBJ_MID_1_SG, [AORIST_SUBJ_MID_1_PL], [("~εθᾰ", "~αι")], rules {
        "" => [0 1528],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_1_DU, from AORIST_SUBJ_MID_1_SG. Few or no words have it: changed as AORIST_SUBJ_MID_3_SG is into AORIST_SUBJ_MID_3_DU.
    relation!(AORIST_SUBJ_MID_1_DU, [AORIST_SUBJ_MID_1_SG], [("~ται", "~σθον")], rules {
        "" => [0 1529],
    } listed {}, true, Some((AORIST_SUBJ_MID_3_SG, AORIST_SUBJ_MID_3_DU))),
    // AORIST_SUBJ_MID_1_PL, from IND_MID_2_SG.
    relation!(AORIST_SUBJ_MID_1_PL, [IND_MID_2_SG], [("~θῐστᾰσαι", "~τᾰστησωμεθᾰ"), ("~τῐθεσαι", "~θηκωμεθᾰ"), ("~τῐθεσαι", "~θωμεθᾰ"), ("~ῐστᾰσαι", "~στησωμεθᾰ"), ("~ῐστᾰσαι", "~ᾰστησωμεθᾰ"), ("πῐμ~ᾰσαι", "~ησωμεθᾰ"), ("~αμβᾰνῃ", "~ᾰβωμεθᾰ"), ("~γνῠσαι", "~ξωμεθᾰ"), ("~ννῠσαι", "~σωμεθᾰ"), ("~υγχᾰνῃ", "~ῠχωμεθᾰ"), ("~ῐδοσαι", "~ωμεθᾰ"), ("~αιρει", "~ελωμεθᾰ"), ("~γχᾰνῃ", "~χωμεθᾰ"), ("~λῠσαι", "~ωμεθᾰ"), ("~μβᾰνῃ", "~βωμεθᾰ"), ("~μφερῃ", "~νενεγκωμεθᾰ"), ("~νθᾰνῃ", "~θωμεθᾰ"), ("~νῠσαι", "~οσωμεθᾰ"), ("~νῠσαι", "~σωμεθᾰ"), ("~ῑεσαι", "~ωμεθᾰ"), ("~αι~ῃ", "~η~ωμεθᾰ"), ("~αι~ῃ", "~ᾰ~ωμεθᾰ"), ("~αι~ῃ", "~ᾱ~ωμεθᾰ"), ("~αινῃ", "~ησωμεθᾰ"), ("~αυνῃ", "~ᾰσωμεθᾰ"), ("~ειπῃ", "~ῐπωμεθᾰ"), ("~ευγῃ", "~ῠγωμεθᾰ"), ("~νεπῃ", "~σπωμεθᾰ"), ("~οπει", "~εψωμεθᾰ"), ("~φερῃ", "~ενεγκωμεθᾰ"), ("~ᾰλλῃ", "~ηλωμεθᾰ"), ("~ῐγνῃ", "~ενωμεθᾰ"), ("~ῐσκῃ", "~ωμεθᾰ"), ("ἀ~σσῃ", "~ξωμεθᾰ"), ("~αζῃ", "~ᾰσωμεθᾰ"), ("~εχῃ", "~σχωμεθᾰ"), ("~εχῃ", "~ᾰσχωμεθᾰ"), ("~θει", "~σωμεθᾰ"), ("~ιζῃ", "~ῐσωμεθᾰ"), ("~ινῃ", "~νωμεθᾰ"), ("~ιρῃ", "~ρωμεθᾰ"), ("~λλῃ", "~ιλωμεθᾰ"), ("~νει", "~ωμεθᾰ"), ("~ορᾳ", "~ῐδωμεθᾰ"), ("~πτῃ", "~ψωμεθᾰ"), ("~ρχῃ", "~λθωμεθᾰ"), ("~σσῃ", "~ξωμεθᾰ"), ("~τει", "~σωμεθᾰ"), ("~ττῃ", "~ξωμεθᾰ"), ("~ᾰνῃ", "~ωμεθᾰ"), ("~ῑβῃ", "~ιψωμεθᾰ"), ("~ῠνῃ", "~ῡνωμεθᾰ"), ("~ῳζῃ", "~ωσωμεθᾰ"), ("τ~φῃ", "θ~ψωμεθᾰ"), ("~βῃ", "~ψωμεθᾰ"), ("~γῃ", "~ξωμεθᾰ"), ("~δῃ", "~σωμεθᾰ"), ("~ει", "~ησωμεθᾰ"), ("~εῃ", "~ησωμεθᾰ"), ("~ζῃ", "~γξωμεθᾰ"), ("~ζῃ", "~ξωμεθᾰ"), ("~ζῃ", "~σωμεθᾰ"), ("~θῃ", "~σωμεθᾰ"), ("~ιῃ", "~υσωμεθᾰ"), ("~κῃ", "~ξωμεθᾰ"), ("~κῃ", "~ωμεθᾰ"), ("~λῃ", "~ωμεθᾰ"), ("~μῃ", "~ιμωμεθᾰ"), ("~νῃ", "~σωμεθᾰ"), ("~νῃ", "~ωμεθᾰ"), ("~οι", "~ωσωμεθᾰ"), ("~πῃ", "~ψωμεθᾰ"), ("~σῃ", "~ωμεθᾰ"), ("~φῃ", "~ψωμεθᾰ"), ("~χῃ", "~ξωμεθᾰ"), ("~ᾰῃ", "~ησωμεθᾰ"), ("~ᾰῃ", "~ᾱσωμεθᾰ"), ("~ῠῃ", "~ῡσωμεθᾰ"), ("~ῡῃ", "~ῠσωμεθᾰ"), ("~ι", "~σωμεθᾰ"), ("~ᾳ", "~ασωμεθᾰ"), ("~ᾳ", "~ησωμεθᾰ"), ("~ᾳ", "~ᾰσωμεθᾰ"), ("~ᾳ", "~ᾱσωμεθᾰ"), ("~ῃ", "~εσωμεθᾰ"), ("~ῃ", "~ησωμεθᾰ"), ("~ῃ", "~σωμεθᾰ"), ("~ῃ", "~υσωμεθᾰ"), ("~ῃ", "~ωμεθᾰ"), ("~ῃ", "~ᾰγωμεθᾰ")], rules {
        "" => [57 261, 61 218, 86 136, 70 80, 81 60, 88 52, 46 38, 44 37, 55 27, 79 21, 74 18, 85 18, 60 16, 71 16, 64 15, 20 14, 22 14, 83 13, 8 11, 73 11, 14 10, 56 10, 77 10, 7 9, 89 9, 11 8, 62 8, 72 8, 30 7, 41 7, 66 7, 39 6, 75 6, 82 6, 1 5, 34 5, 51 5, 19 4, 21 4, 23 4, 29 4, 31 4, 52 4, 54 4, 58 4, 69 4, 87 4, 0 3, 6 3, 10 3, 16 3, 18 3, 25 3, 28 3, 32 3, 35 3, 36 3, 37 3, 40 3, 42 3, 48 3, 49 3, 65 3, 68 3, 78 3, 84 3, 2 2, 3 2, 4 2, 5 2, 9 2, 12 2, 13 2, 15 2, 17 2, 24 2, 26 2, 27 2, 33 2, 38 2, 43 2, 45 2, 47 2, 50 2, 53 2, 59 2, 63 2, 67 2, 76 2, 80 2],
        "ι" => [57 261, 70 80, 79 21, 8 11, 7 9, 11 8, 1 5, 19 4, 0 3, 10 3, 18 3, 28 3, 37 3, 42 3, 2 2, 3 2, 4 2, 5 2, 13 2, 17 2, 47 2],
        "αι" => [8 11, 7 9, 1 5, 19 4, 0 3, 10 3, 18 3, 2 2, 3 2, 4 2, 5 2, 13 2, 17 2],
        "εσαι" => [1 5, 19 4, 2 2],
        "οσαι" => [10 3],
        "ᾰσαι" => [0 3, 3 2, 4 2, 5 2],
        "ῠσαι" => [8 11, 7 9, 18 3, 13 2, 17 2],
        "γνῠσαι" => [7 9],
        "ννῠσαι" => [8 11],
        "ει" => [57 261, 79 19, 11 8, 28 3, 37 3, 42 3, 47 2],
        "γει" => [57 35],
        "θει" => [57 12, 37 3],
        "λει" => [57 19, 79 11],
        "ᾰλει" => [79 9, 57 1],
        "κνει" => [42 3],
        "πει" => [57 7, 28 3],
        "ρει" => [57 31, 11 8],
        "ιρει" => [11 8, 57 2],
        "ᾰτει" => [57 4, 47 2],
        "οι" => [70 80, 79 2],
        "ᾳ" => [81 60, 83 13, 82 6, 43 2, 80 2],
        "λᾳ" => [82 4, 81 3, 80 1],
        "μᾳ" => [81 9],
        "νᾳ" => [81 11],
        "ρᾳ" => [83 5, 43 2, 81 2],
        "τᾳ" => [81 9],
        "ῃ" => [61 218, 86 136, 88 52, 46 38, 44 37, 55 27, 74 18, 85 18, 60 16, 71 16, 64 15, 20 14, 22 14, 73 11, 14 10, 56 10, 77 10, 89 9, 62 8, 72 8, 30 7, 41 7, 66 7, 39 6, 75 6, 34 5, 51 5, 21 4, 23 4, 29 4, 31 4, 52 4, 54 4, 58 4, 69 4, 87 4, 6 3, 16 3, 25 3, 32 3, 35 3, 36 3, 40 3, 48 3, 49 3, 65 3, 68 3, 78 3, 84 3, 9 2, 12 2, 15 2, 24 2, 26 2, 27 2, 33 2, 38 2, 45 2, 50 2, 53 2, 59 2, 63 2, 67 2, 76 2],
        "βῃ" => [54 4, 50 2],
        "γῃ" => [55 27, 89 9, 26 2],
        "εγῃ" => [55 10],
        "ᾰγῃ" => [89 8, 55 2],
        "δῃ" => [56 10, 85 2, 84 1],
        "εῃ" => [58 4, 88 3, 86 2, 87 2],
        "ζῃ" => [61 218, 60 16, 34 5, 52 4, 38 2, 59 2, 88 2, 85 1],
        "αζῃ" => [34 5, 61 1],
        "ιζῃ" => [61 9, 38 2],
        "πᾰζῃ" => [60 4, 61 4],
        "ῐζῃ" => [61 121, 60 6],
        "ῳζῃ" => [52 4],
        "θῃ" => [62 8],
        "ιῃ" => [86 7, 63 2],
        "κῃ" => [64 15, 32 3, 65 3, 87 2, 85 1],
        "σκῃ" => [32 3, 65 3, 85 1],
        "λῃ" => [30 7, 41 7, 66 7, 85 6],
        "ιλῃ" => [85 3],
        "ελλῃ" => [41 7, 85 1],
        "ᾰλλῃ" => [30 7, 66 3],
        "μῃ" => [67 2, 85 1],
        "νῃ" => [88 31, 22 13, 20 12, 14 10, 39 6, 51 5, 23 4, 31 4, 69 4, 6 3, 16 3, 49 3, 68 3, 9 2, 12 2, 21 2, 24 2],
        "γνῃ" => [31 4],
        "ινῃ" => [22 13, 20 12, 39 6, 88 5, 23 4, 21 2],
        "ραινῃ" => [22 7, 39 1],
        "εινῃ" => [88 4],
        "μνῃ" => [69 3],
        "υνῃ" => [24 2],
        "ᾰνῃ" => [14 10, 6 3, 16 3, 49 3, 9 2, 12 2, 68 1],
        "βᾰνῃ" => [14 10, 6 3],
        "νθᾰνῃ" => [16 3],
        "ῑνῃ" => [88 5],
        "ῠνῃ" => [51 5],
        "ῡνῃ" => [88 20, 68 1],
        "ξῃ" => [85 2, 88 1],
        "πῃ" => [71 16, 25 3, 27 2],
        "ιπῃ" => [25 3, 71 1],
        "ρῃ" => [88 15, 29 4, 40 3, 15 2, 20 2, 21 2, 85 2, 22 1, 86 1],
        "ερῃ" => [29 4, 15 2, 88 2],
        "χρῃ" => [85 2],
        "σῃ" => [46 38, 72 8, 33 2],
        "τῃ" => [44 37, 48 3, 85 1],
        "ττῃ" => [48 3],
        "υῃ" => [86 86],
        "φῃ" => [73 11, 53 2],
        "χῃ" => [74 18, 35 3, 36 3, 45 2, 84 2],
        "εχῃ" => [35 3, 36 3, 74 1],
        "ᾰχῃ" => [84 2],
        "ᾰῃ" => [75 6, 76 2],
        "ῑῃ" => [86 4],
        "ῠῃ" => [77 10, 86 5],
        "ῡῃ" => [86 27, 78 3],
    } listed {
        2 => [
            "ἐπεντῐθεσαι",
        ],
        26 => [
            "ὑπεκφευγῃ",
        ],
        45 => [
            "δῐερχῃ", "πᾰρερχῃ",
        ],
        76 => [
            "θεᾰῃ", "ἀᾰῃ",
        ],
        79 => [
            "ἀροι",
        ],
        82 => [
            "ἀντῐᾳ",
        ],
        85 => [
            "κελῃ", "οἰῃ",
        ],
        87 => [
            "πνεῃ", "ἐκρεῃ",
        ],
        88 => [
            "χεῃ",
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
        "" => [0 1521, 1 5, 2 2],
        "δωμεθᾰ" => [0 9, 1 5],
    } listed {
        1 => [
            "δωμεθᾰ", "προδωμεθᾰ", "πᾰρᾰδωμεθᾰ", "ἀντᾰποδωμεθᾰ",
        ],
    }, true, None),
    // AORIST_SUBJ_MID_2_PL, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_2_PL, [AORIST_SUBJ_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_SUBJ_MID_3_SG, from AORIST_SUBJ_MID_2_DU.
    relation!(AORIST_SUBJ_MID_3_SG, [AORIST_SUBJ_MID_2_DU], [("~σθον", "~ται")], rules {
        "" => [0 1529],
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
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_1_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_1_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ω")], rules {
        "" => [0 1211],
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
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_2_SG, [AORIST_SUBJ_PASS_3_SG], [("~", "~ς")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_2_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητον")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_2_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_SUBJ_PASS_2_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητε")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_SUBJ_PASS_3_SG, from IND_MID_2_SG.
    relation!(AORIST_SUBJ_PASS_3_SG, [IND_MID_2_SG], [("~θῐστᾰσαι", "~τᾰστᾰθῃ"), ("~νιστᾰσαι", "~στᾰθῃ"), ("~ηγνῠσαι", "~ᾰγῃ"), ("πῐμ~ᾰσαι", "~ησθῃ"), ("~αμβᾰνῃ", "~ηφθῃ"), ("~γνῠσαι", "~χθῃ"), ("~ννῠσαι", "~σθῃ"), ("~ᾰμβᾰνῃ", "~ηφθῃ"), ("~ῐδοσαι", "~οθῃ"), ("~ῐθεσαι", "~εθῃ"), ("~μφερῃ", "~νενεχθῃ"), ("~νῠσαι", "~οσθῃ"), ("~αι~ῃ", "~ᾰ~θῃ"), ("~αι~ῃ", "~ᾱ~θῃ"), ("~αινῃ", "~ᾰθῃ"), ("~αλλῃ", "~ληθῃ"), ("~αυνῃ", "~ᾰθῃ"), ("~εινῃ", "~ᾰθῃ"), ("~ειρῃ", "~ᾰρῃ"), ("~ᾰλει", "~ληθῃ"), ("~ῐγνῃ", "~ενηθῃ"), ("~ῐσκῃ", "~εθῃ"), ("κρᾰ~ῃ", "κρα~θῃ"), ("ἀ~σσῃ", "~χθῃ"), ("~εφῃ", "~ᾰφῃ"), ("~θει", "~σθῃ"), ("~ιζῃ", "~ῐσθῃ"), ("~ινῃ", "~νθῃ"), ("~ιρῃ", "~ρθῃ"), ("~πτῃ", "~φθῃ"), ("~πτῃ", "~φῃ"), ("~σσῃ", "~χθῃ"), ("~ττῃ", "~χθῃ"), ("~ᾰζῃ", "~ασθῃ"), ("~ᾰνῃ", "~ηθῃ"), ("~ῑνῃ", "~ῐθῃ"), ("~ῠνῃ", "~ῡνθῃ"), ("~ῡ~ῃ", "~ῠ~θῃ"), ("~ῡνῃ", "~ῠθῃ"), ("~ῳζῃ", "~ωθῃ"), ("~αι", "~θῃ"), ("~βῃ", "~φθῃ"), ("~γῃ", "~χθῃ"), ("~δῃ", "~σθῃ"), ("~ει", "~ηθῃ"), ("~ει", "~ησθῃ"), ("~ει", "ἐ‹~ηθῃ"), ("~εῃ", "~ηθῃ"), ("~εῃ", "~ῠθῃ"), ("~εῃ", "~ῠῃ"), ("~ζῃ", "~σθῃ"), ("~ζῃ", "~χθῃ"), ("~θῃ", "~σθῃ"), ("~κῃ", "~θῃ"), ("~κῃ", "~χθῃ"), ("~λῃ", "~θῃ"), ("~λῃ", "~ῃ"), ("~οι", "~ωθῃ"), ("~πῃ", "~φθῃ"), ("~ρᾳ", "~φθῃ"), ("~σῃ", "~θῃ"), ("~τῃ", "~ῃ"), ("~ᾰῃ", "~ηθῃ"), ("~ᾰῃ", "~ησθῃ"), ("~ῠῃ", "~ῡθῃ"), ("~ῡῃ", "~ῠθῃ"), ("~ι", "~θῃ"), ("~ι", "~σθῃ"), ("~ᾳ", "~ασθῃ"), ("~ᾳ", "~ηθῃ"), ("~ᾳ", "~ησθῃ"), ("~ᾳ", "~ᾰσθῃ"), ("~ᾳ", "~ᾱθῃ"), ("~ῃ", "~ηθῃ"), ("~ῃ", "~ησθῃ"), ("~ῃ", "~θῃ"), ("~ῃ", "~σθῃ"), ("~ῃ", "~υσθῃ"), ("~", "~")], rules {
        "" => [44 230, 50 203, 75 91, 57 72, 69 40, 31 31, 42 28, 76 27, 29 26, 65 16, 12 14, 27 13, 51 12, 58 12, 66 12, 73 11, 7 10, 6 8, 19 8, 72 7, 5 6, 28 6, 46 6, 47 6, 37 5, 55 5, 68 5, 78 5, 35 4, 36 4, 39 4, 41 4, 43 4, 52 4, 54 4, 62 4, 64 4, 67 4, 0 3, 2 3, 9 3, 11 3, 13 3, 20 3, 21 3, 25 3, 30 3, 33 3, 34 3, 45 3, 53 3, 60 3, 61 3, 70 3, 71 3, 1 2, 3 2, 4 2, 8 2, 10 2, 14 2, 15 2, 16 2, 17 2, 18 2, 22 2, 23 2, 24 2, 26 2, 32 2, 38 2, 40 2, 48 2, 49 2, 56 2, 59 2, 63 2, 74 2, 77 2],
        "ι" => [44 230, 57 72, 66 12, 6 8, 19 8, 5 6, 46 6, 67 4, 0 3, 2 3, 9 3, 11 3, 25 3, 45 3, 1 2, 3 2, 8 2, 40 2],
        "αι" => [6 8, 5 6, 0 3, 2 3, 9 3, 11 3, 1 2, 3 2, 8 2, 40 2],
        "εσαι" => [9 3],
        "ᾰσαι" => [0 3, 1 2, 3 2, 40 2],
        "ῠσαι" => [6 8, 5 6, 2 3, 11 3],
        "γνῠσαι" => [5 6, 2 3],
        "ννῠσαι" => [6 8],
        "ει" => [44 230, 66 10, 19 8, 46 6, 67 4, 25 3, 45 3],
        "ᾰγει" => [45 2, 44 1],
        "θει" => [44 6, 25 3],
        "ρκει" => [67 2, 44 1],
        "λει" => [44 14, 19 8, 66 1, 67 1],
        "ᾰλει" => [19 8, 44 1],
        "ιρει" => [66 3, 44 2],
        "οι" => [57 72, 66 2],
        "ᾳ" => [69 40, 72 7, 68 5, 70 3, 71 3, 59 2],
        "λᾳ" => [68 3, 69 3, 71 2],
        "νᾳ" => [69 7],
        "ρᾳ" => [72 4, 59 2, 68 1, 69 1, 70 1],
        "τᾳ" => [69 8],
        "ῃ" => [50 203, 75 91, 31 31, 42 28, 76 27, 29 26, 65 16, 12 14, 27 13, 51 12, 58 12, 73 11, 7 10, 28 6, 47 6, 37 5, 55 5, 78 5, 35 4, 36 4, 39 4, 41 4, 43 4, 52 4, 54 4, 62 4, 64 4, 13 3, 20 3, 21 3, 30 3, 33 3, 34 3, 53 3, 60 3, 61 3, 4 2, 10 2, 14 2, 15 2, 16 2, 17 2, 18 2, 22 2, 23 2, 24 2, 26 2, 32 2, 38 2, 48 2, 49 2, 56 2, 63 2, 74 2, 77 2],
        "βῃ" => [41 4],
        "γῃ" => [42 28, 78 2],
        "δῃ" => [43 4],
        "εῃ" => [47 6, 48 2, 49 2, 76 2, 77 2],
        "ζῃ" => [50 203, 51 12, 39 4, 33 3, 26 2, 74 1],
        "ιζῃ" => [50 10, 26 2],
        "πᾰζῃ" => [51 4, 50 3],
        "ῐζῃ" => [50 115, 51 3],
        "στῐζῃ" => [51 2],
        "ῳζῃ" => [39 4],
        "θῃ" => [52 4],
        "ιῃ" => [76 7],
        "κῃ" => [54 4, 21 3, 53 3, 73 1],
        "λῃ" => [55 5, 73 5, 15 2, 56 2],
        "ελλῃ" => [55 5],
        "νῃ" => [27 13, 75 11, 7 10, 12 10, 35 4, 36 4, 37 4, 20 3, 34 3, 4 2, 13 2, 14 2, 16 2, 17 2, 38 2, 22 1],
        "γνῃ" => [20 3],
        "ινῃ" => [27 13, 12 10, 13 2, 14 2, 17 2],
        "υνῃ" => [16 2],
        "ᾰνῃ" => [7 10, 34 3, 4 2],
        "ῑνῃ" => [35 4],
        "ῠνῃ" => [36 4, 75 1],
        "ῡνῃ" => [75 9, 37 4, 38 2, 22 1],
        "πῃ" => [58 12, 78 1],
        "ρῃ" => [28 6, 12 4, 10 2, 18 2, 75 2, 13 1, 37 1, 74 1],
        "ειρῃ" => [28 6, 18 2],
        "σῃ" => [31 31, 60 3, 23 2],
        "τῃ" => [29 26, 30 3, 61 3, 32 2],
        "ττῃ" => [32 2],
        "υῃ" => [75 52, 76 12, 22 1],
        "αυῃ" => [76 4],
        "ουῃ" => [76 5, 75 2],
        "φῃ" => [75 6, 24 2, 78 1],
        "χῃ" => [75 10],
        "ψῃ" => [73 2],
        "ᾰῃ" => [62 4, 63 2],
        "ῠῃ" => [64 4, 76 3, 75 2, 78 1],
        "ῡῃ" => [65 16, 75 7, 76 1],
    } listed {
        15 => [
            "διαβαλλῃ", "ἐμβαλλῃ",
        ],
        48 => [
            "δῐᾰχεῃ",
        ],
        49 => [
            "ἐκρεῃ", "ῥεῃ",
        ],
        56 => [
            "τῐλλῃ",
        ],
        63 => [
            "κνᾰῃ", "τρῠγᾰῃ",
        ],
        66 => [
            "ἀροι",
        ],
        70 => [
            "καταχρᾳ",
        ],
        74 => [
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
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_OPT_ACT_1_SG, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_1_SG, [AORIST_OPT_ACT_1_PL], [("~μεν", "~ην"), ("~εν", "~ῐ")], rules {
        "" => [1 1542, 0 30],
        "αιμεν" => [1 1400, 0 10],
        "βαιμεν" => [0 5, 1 1],
        "ταιμεν" => [0 2, 1 1],
        "ειμεν" => [0 8],
        "οιμεν" => [1 142, 0 11],
        "γνοιμεν" => [0 4],
    } listed {
        0 => [
            "βῐοιμεν", "δοιμεν", "εἱμεν", "ξῠσταιμεν", "προδοιμεν", "πᾰρᾰδοιμεν", "τλαιμεν",
            "ἀμφιστησαιμεν", "ἀντᾰποδοιμεν", "ἀπᾰνᾰσταιμεν", "ἁλοιμεν",
        ],
    }, true, None),
    // AORIST_OPT_ACT_1_DU, from AORIST_OPT_ACT_1_PL. Few or no words have it: changed as AORIST_OPT_ACT_2_PL is into AORIST_OPT_ACT_2_DU.
    relation!(AORIST_OPT_ACT_1_DU, [AORIST_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1574],
    } listed {}, true, Some((AORIST_OPT_ACT_2_PL, AORIST_OPT_ACT_2_DU))),
    // AORIST_OPT_ACT_1_PL, from AORIST_SUBJ_ACT_3_SG.
    relation!(AORIST_OPT_ACT_1_PL, [AORIST_SUBJ_ACT_3_SG], [("~ῃσῐ", "~αιμεν"), ("~ᾳ", "~αιμεν"), ("~ῃ", "~αιμεν"), ("~ῃ", "~ειμεν"), ("~ῃ", "~οιμεν"), ("~ῳ", "~οιμεν"), ("ῃ~", "αιμεν~")], rules {
        "" => [2 1405, 4 143, 5 10, 3 9, 6 2, 0 1, 1 1],
        "ῃ" => [2 1405, 4 143, 3 9, 6 2],
        "βῃ" => [4 13, 2 6],
        "γῃ" => [4 17],
        "δῃ" => [4 12],
        "θῃ" => [4 24, 3 4, 2 3],
        "λθῃ" => [4 15],
        "λῃ" => [2 18, 4 13],
        "ελῃ" => [4 8],
        "ηλῃ" => [2 8],
        "μῃ" => [2 4, 4 4],
        "ῠνῃ" => [3 2, 2 1],
        "ξῃ" => [2 155, 4 2],
        "πῃ" => [4 17],
        "σῃ" => [2 1018, 4 2],
        "τῃ" => [4 4, 2 3],
        "χῃ" => [4 17],
        "ψῃ" => [2 79],
        "ῳ" => [5 10],
    } listed {
        2 => [
            "ἀπελευθερωθῃ",
        ],
        3 => [
            "θῃ", "ἐκθῃ",
        ],
        4 => [
            "βλαστῃ", "βᾰλῃ", "δᾰκῃ", "θᾰνῃ", "τεκῃ", "τᾰφῃ", "χᾰνῃ", "ἐμβᾰλῃ", "ἐξενεγκῃ",
        ],
    }, true, None),
    // AORIST_OPT_ACT_2_SG, from AORIST_OPT_ACT_3_SG.
    relation!(AORIST_OPT_ACT_2_SG, [AORIST_OPT_ACT_3_SG], [("~ε", "~ᾰς"), ("~", "~ς")], rules {
        "" => [0 1399, 1 174],
        "ε" => [0 1399, 1 1],
        "η" => [1 31],
        "ι" => [1 142],
        "οι" => [1 142],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_DU, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_2_DU, [AORIST_OPT_ACT_1_PL], [("~μεν", "~τον")], rules {
        "" => [0 1574],
    } listed {}, true, None),
    // AORIST_OPT_ACT_2_PL, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_2_PL, [AORIST_OPT_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 1574],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_SG, from AORIST_SUBJ_ACT_3_SG.
    relation!(AORIST_OPT_ACT_3_SG, [AORIST_SUBJ_ACT_3_SG], [("~ῃσῐ", "~ειε"), ("~ᾳ", "~αιη"), ("~ῃ", "~αιη"), ("~ῃ", "~ειε"), ("~ῃ", "~ειη"), ("~ῃ", "~οι"), ("~ῳ", "~οιη"), ("ῃ~", "ειε~")], rules {
        "" => [3 1398, 5 142, 6 10, 2 9, 4 8, 7 2, 0 1, 1 1],
        "ῃ" => [3 1398, 5 142, 2 9, 4 8, 7 2],
        "βῃ" => [5 13, 2 5, 3 1],
        "γῃ" => [5 17],
        "δῃ" => [5 12],
        "θῃ" => [5 24, 4 4, 3 3],
        "λθῃ" => [5 15],
        "λῃ" => [3 17, 5 13, 2 1],
        "ελῃ" => [5 8],
        "ηλῃ" => [3 8],
        "μῃ" => [3 4, 5 4],
        "νῃ" => [3 74, 5 4, 4 3],
        "ξῃ" => [3 155, 5 2],
        "πῃ" => [5 17],
        "σῃ" => [3 1018, 5 2, 2 1],
        "τῃ" => [5 4, 2 2, 3 1],
        "χῃ" => [5 16],
        "ψῃ" => [3 79],
        "ῳ" => [6 10],
    } listed {
        2 => [
            "εἰσᾰνᾰβῃ", "ξῠστῃ", "τλῃ", "ἀμφιστησῃ", "ἀπᾰνᾰστῃ",
        ],
        3 => [
            "ἀπελευθερωθῃ",
        ],
        4 => [
            "θῃ", "ξῠνῃ", "σῠνῃ", "ἀφῃ", "ἐκθῃ", "ἐπενθῃ", "ἐπᾰνῃ",
        ],
        5 => [
            "βᾰλῃ", "δᾰκῃ", "θᾰνῃ", "τεκῃ", "τᾰφῃ", "χᾰνῃ", "ἐμβᾰλῃ", "ἐξενεγκῃ",
        ],
    }, true, None),
    // AORIST_OPT_ACT_3_DU, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_3_DU, [AORIST_OPT_ACT_1_PL], [("~μεν", "~την")], rules {
        "" => [0 1574],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_PL, from AORIST_OPT_ACT_2_SG.
    relation!(AORIST_OPT_ACT_3_PL, [AORIST_OPT_ACT_2_SG], [("~αισ", "~ειᾰν"), ("~ης", "~εν"), ("~ς", "~εν"), ("~ς", "~ν")], rules {
        "" => [3 1400, 2 142, 1 30, 0 1],
        "ης" => [1 30],
        "ις" => [2 142],
        "ᾰς" => [3 1399],
    } listed {}, true, None),
    // AORIST_OPT_MID_1_SG, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_MID_1_SG, [AORIST_OPT_ACT_1_PL], [("~εσαιμεν", "~οιμην"), ("~αιμεν", "~ησαιμην"), ("~εν", "~ην")], rules {
        "" => [2 1383, 0 2, 1 2],
        "βαιμεν" => [1 2, 2 1],
    } listed {
        0 => [
            "λεσαιμεν", "ὀλεσαιμεν",
        ],
    }, true, None),
    // AORIST_OPT_MID_1_DU, from AORIST_OPT_MID_1_SG. Few or no words have it: changed as AORIST_OPT_MID_2_SG is into AORIST_OPT_MID_2_DU.
    relation!(AORIST_OPT_MID_1_DU, [AORIST_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 1529],
    } listed {}, true, Some((AORIST_OPT_MID_2_SG, AORIST_OPT_MID_2_DU))),
    // AORIST_OPT_MID_1_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_1_PL, [AORIST_OPT_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~ο")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθον")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_OPT_MID_2_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_2_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~σθε")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_SG, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_SG, [AORIST_OPT_MID_1_SG], [("~μην", "~το")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_DU, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_DU, [AORIST_OPT_MID_1_SG], [("~μην", "~σθην")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_OPT_MID_3_PL, from AORIST_OPT_MID_1_SG.
    relation!(AORIST_OPT_MID_3_PL, [AORIST_OPT_MID_1_SG], [("~μην", "~ντο")], rules {
        "" => [0 1528],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_1_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειην")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_OPT_PASS_1_DU, from AORIST_OPT_PASS_1_SG. Few or no words have it: changed as AORIST_OPT_PASS_2_SG is into AORIST_OPT_PASS_2_DU.
    relation!(AORIST_OPT_PASS_1_DU, [AORIST_OPT_PASS_1_SG], [("~ης", "~τον")], rules {
        "" => [0 1211],
    } listed {}, true, Some((AORIST_OPT_PASS_2_SG, AORIST_OPT_PASS_2_DU))),
    // AORIST_OPT_PASS_1_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_1_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειμεν")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_2_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειης")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_2_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειτον")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_OPT_PASS_2_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_2_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειτε")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_SG, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_3_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειη")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_3_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειτην")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_OPT_PASS_3_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_OPT_PASS_3_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ειεν")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_2_SG, from AORIST_OPT_ACT_3_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_SG, [AORIST_OPT_ACT_3_SG], [("~α~ειε", "~ᾱ~ον"), ("~ι~ειε", "~ῑ~ον"), ("~υ~ειε", "~ῡ~ον"), ("~αιη", "~ηθῐ"), ("~ειε", "~ον"), ("~οιη", "~ωθῐ"), ("ειε~", "ον~"), ("~ιη", "~ς"), ("~οι", "~ε"), ("~οι", "~ες")], rules {
        "" => [4 1386, 8 134, 7 13, 3 9, 5 6, 1 4, 9 4, 2 3, 0 2, 6 2],
        "ε" => [4 1386, 1 4, 2 3, 0 2, 6 2],
        "υξειε" => [4 3, 2 2],
        "ψειε" => [4 76, 1 3],
        "η" => [7 13, 3 9, 5 6],
        "αιη" => [3 9],
        "ειη" => [7 9],
        "οιη" => [5 6, 7 4],
        "ι" => [8 134, 9 4],
        "χοι" => [8 12, 9 4],
    } listed {
        7 => [
            "δοιη", "προδοιη", "πᾰρᾰδοιη", "ἀντᾰποδοιη",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_ACT_2_DU, from AORIST_SUBJ_ACT_3_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_DU, [AORIST_SUBJ_ACT_3_SG], [("~ῃσῐ", "~ᾰτον"), ("~ᾳ", "~ᾱτον"), ("~ῃ", "~ετον"), ("~ῃ", "~ητον"), ("~ῃ", "~ᾰτον"), ("~ῳ", "~οτον"), ("~ῳ", "~ωτον"), ("ῃ~", "ᾰτον~")], rules {
        "" => [4 1396, 2 152, 3 9, 6 6, 5 4, 7 2, 0 1, 1 1],
        "ῃ" => [4 1396, 2 152, 3 9, 7 2],
        "βῃ" => [2 13, 3 5, 4 1],
        "γῃ" => [2 17],
        "δῃ" => [2 12],
        "θῃ" => [2 28, 4 3],
        "λῃ" => [4 17, 2 13, 3 1],
        "ελῃ" => [2 8],
        "ηλῃ" => [4 8],
        "μῃ" => [2 4, 4 4],
        "ᾰνῃ" => [2 4, 4 3],
        "ξῃ" => [4 155, 2 2],
        "πῃ" => [2 17],
        "σῃ" => [4 1017, 2 2, 3 1],
        "τῃ" => [2 4, 3 2, 4 1],
        "φῃ" => [2 3],
        "χῃ" => [2 17],
        "ψῃ" => [4 79],
        "ῳ" => [6 6, 5 4],
        "δῳ" => [5 4],
    } listed {
        2 => [
            "βᾰλῃ", "δᾰκῃ", "θᾰνῃ", "ξῠνῃ", "σῠνῃ", "τεκῃ", "χᾰνῃ", "ἐμβᾰλῃ", "ἐξενεγκῃ", "ἐπᾰνῃ",
        ],
        3 => [
            "εἰσᾰνᾰβῃ", "ξῠστῃ", "τλῃ", "ἀμφιστησῃ", "ἀπᾰνᾰστῃ",
        ],
        4 => [
            "ἀπελευθερωθῃ",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_ACT_2_PL, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_2_PL, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1571],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_SG, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_SG, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1573],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_DU, from AORIST_IMPERATIVE_ACT_2_DU.
    relation!(AORIST_IMPERATIVE_ACT_3_DU, [AORIST_IMPERATIVE_ACT_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1573],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_ACT_3_PL, from AORIST_SUBJ_ACT_1_SG.
    relation!(AORIST_IMPERATIVE_ACT_3_PL, [AORIST_SUBJ_ACT_1_SG], [("~ω", "~εντων"), ("~ω", "~οντων"), ("~ω", "~ᾰντων"), ("~", "ᾰντ~ν")], rules {
        "" => [2 1406, 1 153, 0 9, 3 2],
        "βω" => [1 13, 2 6],
        "γω" => [1 17],
        "δω" => [1 16],
        "θω" => [1 24, 0 4, 2 3],
        "λθω" => [1 15],
        "λω" => [2 18, 1 14],
        "ελω" => [1 8],
        "ηλω" => [2 8],
        "μω" => [1 4, 2 4],
        "γνω" => [1 4],
        "ῠνω" => [0 2, 2 1],
        "ξω" => [2 155, 1 2],
        "πω" => [1 17],
        "σω" => [2 1019, 1 2],
        "τω" => [1 4, 2 3],
        "χω" => [1 17],
        "ψω" => [2 79],
    } listed {
        0 => [
            "θω", "ξῠνω", "προω", "σῠνω", "ἀφω", "ἐκθω", "ἐπενθω", "ἐπᾰνω",
        ],
        1 => [
            "βλαστω", "βᾰλω", "βῐω", "δᾰκω", "θᾰνω", "τεκω", "τᾰφω", "χᾰνω", "ἁλω", "ἐμβᾰλω",
            "ἐξενεγκω",
        ],
        2 => [
            "εἰσᾰνᾰβω", "ἀπελευθερωθω",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_SG, from PARTICIPLE_AOR_ACT.
    relation!(AORIST_IMPERATIVE_MID_2_SG, [PARTICIPLE_AOR_ACT], [("~α~ᾱς", "~ᾱ~αι"), ("~εσᾱς", "~ου"), ("~ι~ᾱς", "~ῑ~αι"), ("~υ~ᾱς", "~ῡ~αι"), ("~εις", "~ου"), ("~ων", "~ου"), ("~ᾱς", "~αι"), ("~ᾱς", "~ησαι"), ("~ᾱς", "~ω"), ("ᾱς~", "αι~"), ("~ς", "~")], rules {
        "" => [6 1252, 5 103, 4 8, 2 4, 10 4, 3 3, 7 3, 8 3, 0 2, 1 2, 9 2],
        "ν" => [5 103],
        "ων" => [5 103],
        "ς" => [6 1252, 4 8, 2 4, 10 4, 3 3, 7 3, 8 3, 0 2, 1 2, 9 2],
        "ις" => [4 8],
        "υς" => [10 4],
        "βᾱς" => [7 3, 6 1],
        "υξᾱς" => [6 3, 3 2],
        "εσᾱς" => [6 29, 1 2],
        "τᾱς" => [8 2, 6 1],
        "ψᾱς" => [6 70, 2 3],
    } listed {
        1 => [
            "λεσᾱς", "ὀλεσᾱς",
        ],
        8 => [
            "ξῠστᾱς", "ἀμφιστησᾱς", "ἀπᾰνᾰστᾱς",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_DU, from PARTICIPLE_AOR_MID.
    relation!(AORIST_IMPERATIVE_MID_2_DU, [PARTICIPLE_AOR_MID], [("~ομενος", "~εσθον"), ("~μενος", "~σθον")], rules {
        "" => [1 1398, 0 131],
        "ομενος" => [0 131, 1 5],
        "ᾰμενος" => [1 1383],
    } listed {
        1 => [
            "δομενος", "προδομενος", "πᾰρᾰδομενος", "ἀντᾰποδομενος", "ἀποδομενος",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_PL, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_2_PL, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_SG, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_SG, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_MID_3_DU, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(AORIST_IMPERATIVE_MID_3_DU, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1529],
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
        "" => [2 1150, 1 57, 0 2],
        "βῃ" => [1 2],
        "γῃ" => [1 9],
        "θῃ" => [2 1150, 1 12, 0 2],
        "εθῃ" => [2 14, 1 5],
        "ηθῃ" => [2 334],
        "οθῃ" => [1 4, 2 3],
        "σθῃ" => [2 318],
        "ῠφθῃ" => [2 5, 0 2],
        "λῃ" => [1 6],
        "νῃ" => [1 3],
        "πῃ" => [1 5],
        "ρῃ" => [1 5],
        "σῃ" => [1 2],
        "φῃ" => [1 9],
        "ῠῃ" => [1 4],
    } listed {
        1 => [
            "βλᾰβῃ", "δοθῃ", "προδοθῃ", "πᾰρᾰδοθῃ", "τεθῃ", "τρῐβῃ", "ἀμφιστᾰθῃ", "ἀντᾰποδοθῃ",
            "ἀπορηθησῃ", "ἀφεθῃ", "ἐκτεθῃ", "ἐπεντεθῃ", "ἡβησῃ",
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
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_DU, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_DU, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ητων")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // AORIST_IMPERATIVE_PASS_3_PL, from AORIST_SUBJ_PASS_3_SG.
    relation!(AORIST_IMPERATIVE_PASS_3_PL, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~εντων")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // PERFECT_IND_ACT_1_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_ACT_1_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ατησο", "~ᾰτηκᾰ"), ("~ενησο", "~ονᾰ"), ("~εισο", "~ηκᾰ"), ("~ειψο", "~οιπᾰ"), ("~εμψο", "~ομφᾰ"), ("~αψο", "~οφᾰ"), ("~εξο", "~οχᾰ"), ("~εσο", "~οχᾰ"), ("~εσο", "~ᾰ"), ("~ησο", "~εκᾰ"), ("~ησο", "~ᾰφᾰ"), ("~νσο", "~γκᾰ"), ("~οσο", "~ωκᾰ"), ("~ᾰσο", "~ηκᾰ"), ("~ᾰψο", "~οφᾰ"), ("~ῠσο", "~υφᾰ"), ("~ῠσο", "~ῡκᾰ"), ("~ξο", "~γᾰ"), ("~ξο", "~κᾰ"), ("~ξο", "~χᾰ"), ("~σο", "~θᾰ"), ("~σο", "~κᾰ"), ("~σο", "~χᾰ"), ("~σο", "~ᾰ"), ("~ψο", "~γκᾰ"), ("~ψο", "~πᾰ"), ("~ψο", "~φᾰ")], rules {
        "" => [21 749, 19 35, 26 27, 1 14, 6 10, 17 5, 18 5, 11 4, 5 3, 12 3, 22 3, 0 2, 2 2, 3 2, 4 2, 7 2, 8 2, 9 2, 10 2, 13 2, 14 2, 15 2, 16 2, 20 2, 23 2, 24 2, 25 2],
        "ξο" => [19 35, 6 10, 17 5, 18 5],
        "εξο" => [6 10, 18 1, 19 1],
        "σο" => [21 749, 1 14, 11 4, 12 3, 22 3, 0 2, 2 2, 7 2, 8 2, 9 2, 10 2, 13 2, 15 2, 16 2, 20 2, 23 2],
        "εσο" => [21 7, 7 2, 8 2],
        "νησο" => [21 41, 1 14, 9 2, 22 2, 10 1],
        "ενησο" => [1 14, 21 1],
        "ονησο" => [21 18],
        "τησο" => [21 30, 0 2],
        "ισο" => [21 25, 2 2],
        "νσο" => [11 4, 23 1],
        "οσο" => [12 3, 21 3],
        "υσο" => [21 64],
        "ωσο" => [21 77],
        "βᾰσο" => [13 2, 21 1],
        "ῐσο" => [21 107],
        "ῠσο" => [21 21, 15 2, 16 2, 22 1],
        "ψο" => [26 27, 5 3, 3 2, 4 2, 14 2, 24 2, 25 2],
        "αψο" => [5 3],
        "ληψο" => [26 11],
        "ιψο" => [3 2],
        "μψο" => [4 2],
    } listed {
        2 => [
            "τεθεισο", "ἐπεντεθεισο",
        ],
        8 => [
            "ὀρωρεσο",
        ],
        10 => [
            "κεκνησο", "λελησο",
        ],
        12 => [
            "δεδοσο", "ἀντᾰποδεδοσο",
        ],
        15 => [
            "συγκεκρῠσο", "ἐκκεκρῠσο",
        ],
        17 => [
            "ἐμπεπηξο",
        ],
        18 => [
            "πεπῐεξο", "ἐξενηνειξο", "ἡβηξο",
        ],
        20 => [
            "λελησο", "λελᾰσο",
        ],
        21 => [
            "κεκνησο",
        ],
        22 => [
            "ξῠνησο", "σῠνησο", "ὀρωρῠσο",
        ],
        23 => [
            "δῐᾰλελοιπσο", "κεκρᾰτῡνσο",
        ],
        24 => [
            "ὠξῠψο",
        ],
    }, true, None),
    // PERFECT_IND_ACT_1_DU, from PERFECT_IND_ACT_1_PL. Few or no words have it: changed as PERFECT_IND_ACT_3_PL is into PERFECT_IND_ACT_3_DU.
    relation!(PERFECT_IND_ACT_1_DU, [PERFECT_IND_ACT_1_PL], [("~ᾱσῐ", "~ᾰτον")], rules {
        "" => [0 1139],
    } listed {}, true, Some((PERFECT_IND_ACT_3_PL, PERFECT_IND_ACT_3_DU))),
    // PERFECT_IND_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IND_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~ῠθᾰτον", "~υμεν"), ("~τον", "~μεν")], rules {
        "" => [1 1137, 0 2],
        "ῠθᾰτον" => [1 9, 0 2],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_2_SG, [PERFECT_IND_ACT_1_SG], [("~", "~ς")], rules {
        "" => [0 1137],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_DU, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_2_DU, [PERFECT_IND_ACT_1_SG], [("~", "~τον")], rules {
        "" => [0 1137],
    } listed {}, true, None),
    // PERFECT_IND_ACT_2_PL, from PERFECT_IND_ACT_1_PL.
    relation!(PERFECT_IND_ACT_2_PL, [PERFECT_IND_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_IND_ACT_3_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IND_ACT_3_SG, [PERFECT_IND_ACT_1_SG], [("~ᾰ", "~ε")], rules {
        "" => [0 1137],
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
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_IND_MID_1_SG, from PERFECT_IND_MID_1_PL.
    relation!(PERFECT_IND_MID_1_SG, [PERFECT_IND_MID_1_PL], [("~εθᾰ", "~αι")], rules {
        "" => [0 1179],
    } listed {}, true, None),
    // PERFECT_IND_MID_1_DU, from PERFECT_IND_MID_1_PL. Few or no words have it: changed as PERFECT_IND_MID_2_PL is into PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_1_DU, [PERFECT_IND_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1179],
    } listed {}, true, Some((PERFECT_IND_MID_2_PL, PERFECT_IND_MID_2_DU))),
    // PERFECT_IND_MID_1_PL, from PERFECT_IND_MID_3_SG.
    relation!(PERFECT_IND_MID_1_PL, [PERFECT_IND_MID_3_SG], [("~κται", "~γμεθᾰ"), ("~κται", "~μεθᾰ"), ("~νται", "~σμεθᾰ"), ("~πται", "~μεθᾰ"), ("~πται", "~μμεθᾰ"), ("~ται", "~μεθᾰ")], rules {
        "" => [5 980, 0 104, 4 64, 2 25, 3 4, 1 2],
        "ηται" => [5 389],
        "κται" => [0 104, 1 2],
        "γκται" => [1 2],
        "νται" => [2 25],
        "πται" => [4 64, 3 4],
        "μπται" => [3 3],
        "σται" => [5 274],
        "υται" => [5 72],
        "ωται" => [5 85],
        "ῠται" => [5 26],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ο", "~αι")], rules {
        "" => [0 1177],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_DU, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_DU, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~χθον"), ("~σο", "~θον"), ("~ψο", "~φθον"), ("~ο", "~θον")], rules {
        "" => [3 949, 0 106, 2 68, 1 55],
        "ξο" => [0 106],
        "σο" => [3 949, 1 55],
        "ησο" => [3 395],
        "λσο" => [1 11],
        "νσο" => [1 24],
        "ρσο" => [1 20],
        "υσο" => [3 83],
        "ωσο" => [3 94],
        "ᾰσο" => [3 104],
        "ῐσο" => [3 121],
        "ψο" => [2 68],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_PL, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_2_PL, [PERFECT_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1179],
    } listed {}, true, None),
    // PERFECT_IND_MID_3_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_3_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~κται"), ("~σο", "~ται"), ("~ψο", "~πται"), ("~ο", "~ται")], rules {
        "" => [1 730, 3 274, 0 106, 2 68],
        "ξο" => [0 106],
        "σο" => [1 730, 3 274],
        "ησο" => [1 389, 3 6],
        "πρησο" => [3 2],
        "λσο" => [1 11],
        "νσο" => [1 24],
        "ρσο" => [1 20],
        "υσο" => [1 72, 3 11],
        "ωσο" => [1 85, 3 9],
        "ϊσο" => [3 4],
        "ᾰσο" => [3 85, 1 19],
        "τᾰσο" => [1 10, 3 9],
        "ᾱσο" => [1 16],
        "ῐσο" => [3 116, 1 5],
        "κρῐσο" => [1 3],
        "ψο" => [2 68],
    } listed {
        1 => [
            "πεφᾰσο", "ἑστᾰσο",
        ],
        3 => [
            "δεδοξασο", "δῐᾰλελοιπσο", "εἱλκῠσο", "εὐηγγελισο", "κεκῠλῑσο", "μεμεθυσο", "πεπλησο",
            "πεπρησο", "περικεκλεισο", "προεωσο", "τετισο", "ἐγνωσο", "ἐμπεπρησο", "ἐσχασο", "ἐωσο",
            "ἡρμοσο", "ᾐδεσο",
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
        "" => [6 675, 3 165, 12 94, 0 62, 8 54, 10 33, 2 32, 11 32, 1 12, 5 7, 4 4, 7 4, 9 3],
        "ξο" => [0 62, 2 32, 1 12],
        "λᾰξο" => [2 6, 1 1],
        "σο" => [6 675, 3 165, 12 94, 8 54, 5 7, 4 4, 7 4],
        "εσο" => [6 9, 12 8, 3 1],
        "ησο" => [6 389, 12 4, 3 1, 5 1],
        "ισο" => [6 17, 12 10, 3 3],
        "λσο" => [8 11],
        "νσο" => [8 23],
        "ρσο" => [8 20],
        "υσο" => [6 72, 12 9, 3 2],
        "ραυσο" => [12 3],
        "ωσο" => [6 85, 12 5, 5 4],
        "ᾰσο" => [3 56, 12 25, 6 19, 4 3, 5 1],
        "ρπᾰσο" => [4 3],
        "τᾰσο" => [6 10, 3 8, 12 1],
        "ῐᾰσο" => [3 11],
        "ᾱσο" => [6 16],
        "ῐσο" => [3 98, 12 17, 6 5, 4 1],
        "κρῐσο" => [6 3],
        "νῠσο" => [7 2],
        "ῡσο" => [6 19, 12 1],
        "ψο" => [10 33, 11 32, 9 3],
        "ληψο" => [11 9, 9 2],
    } listed {
        1 => [
            "δεδειξο", "δεδηξο", "πεπῐεξο", "τετεξο", "ἐξενηνειξο", "ἐσκῡλευξο", "ἡβηξο",
        ],
        2 => [
            "δεδοξο", "τετευξο", "ἀπηυξο",
        ],
        3 => [
            "ξῠνεσκοτᾰσο", "ἐμπεπρησο",
        ],
        4 => [
            "βᾰπτῐσο",
        ],
        5 => [
            "λελᾰσο", "προεωσο", "ἐωσο",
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
            "νενῐψο", "πᾰρεκτετραψο", "ἀμφῐκεκᾰλῠψο", "ἀποκεκαλυψο",
        ],
        12 => [
            "δεδοξασο", "εἱλκῠσο", "εὐηγγελισο", "κεκρεμᾰσο", "κεκῠλῑσο", "κᾰτηνᾰγκᾰσο", "κᾰτῃκῐσο",
            "μεμεθυσο", "πεπλησο", "πεπρησο", "περικεκλεισο", "τετισο", "ἐγνωσο", "ἐξῡπνῐσο",
            "ἐστοχᾰσο", "ἐσχασο", "ἠρᾰσο", "ἡτοιμᾰσο", "ὑσο", "ᾐδεσο",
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
        "" => [0 1152],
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
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_1_DU, from PERFECT_SUBJ_ACT_1_SG. Few or no words have it: changed as PERFECT_SUBJ_ACT_2_SG is into PERFECT_SUBJ_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_DU, [PERFECT_SUBJ_ACT_1_SG], [("~ῃς", "~ητον")], rules {
        "" => [0 1139],
    } listed {}, true, Some((PERFECT_SUBJ_ACT_2_SG, PERFECT_SUBJ_ACT_2_DU))),
    // PERFECT_SUBJ_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ωμεν")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ῃς")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_DU, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_DU, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ητον")], rules {
        "" => [0 1137],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_2_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_2_PL, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ητε")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_SUBJ_ACT_3_SG, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_SUBJ_ACT_3_SG, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ῃ")], rules {
        "" => [0 1139],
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
        "" => [0 1138],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_1_SG, from PERFECT_IND_MID_1_PL.
    relation!(PERFECT_SUBJ_MID_1_SG, [PERFECT_IND_MID_1_PL], [("~εθᾰ", "~ένος ὦ")], rules {
        "" => [0 1174],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_1_DU, from PERFECT_SUBJ_MID_1_SG. Few or no words have it: changed as PERFECT_SUBJ_MID_2_SG is into PERFECT_SUBJ_MID_2_DU.
    relation!(PERFECT_SUBJ_MID_1_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ᾖς", "~ω ἦτον")], rules {
        "" => [0 1178],
    } listed {}, true, Some((PERFECT_SUBJ_MID_2_SG, PERFECT_SUBJ_MID_2_DU))),
    // PERFECT_SUBJ_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ὦμεν"), ("~ς", "~ς")], rules {
        "" => [0 1178, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖς")], rules {
        "" => [1 1178, 0 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω ἦτον"), ("~ς", "~ς")], rules {
        "" => [0 1178, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ἦτε"), ("~ς", "~ς")], rules {
        "" => [0 1178, 1 1],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~ᾖ")], rules {
        "" => [1 1178, 0 1],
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
        "" => [0 1178, 1 1],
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
        "" => [0 1151],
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
        "" => [0 1137],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_1_DU, from PERFECT_OPT_ACT_1_PL. Few or no words have it: changed as PERFECT_OPT_ACT_2_PL is into PERFECT_OPT_ACT_2_DU.
    relation!(PERFECT_OPT_ACT_1_DU, [PERFECT_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1139],
    } listed {}, true, Some((PERFECT_OPT_ACT_2_PL, PERFECT_OPT_ACT_2_DU))),
    // PERFECT_OPT_ACT_1_PL, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_1_PL, [PERFECT_IND_ACT_1_SG], [("~ᾰ", "~οιμεν")], rules {
        "" => [0 1137],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_SG, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_OPT_ACT_2_SG, [PERFECT_IND_ACT_1_SG], [("~ᾰ", "~οις")], rules {
        "" => [0 1137],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_DU, from PERFECT_OPT_ACT_1_PL.
    relation!(PERFECT_OPT_ACT_2_DU, [PERFECT_OPT_ACT_1_PL], [("~μεν", "~τον")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_2_PL, from PERFECT_OPT_ACT_1_PL.
    relation!(PERFECT_OPT_ACT_2_PL, [PERFECT_OPT_ACT_1_PL], [("~μεν", "~τε")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_SG, from PERFECT_OPT_ACT_2_SG.
    relation!(PERFECT_OPT_ACT_3_SG, [PERFECT_OPT_ACT_2_SG], [("~ς", "~")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_DU, from PERFECT_OPT_ACT_1_PL.
    relation!(PERFECT_OPT_ACT_3_DU, [PERFECT_OPT_ACT_1_PL], [("~μεν", "~την")], rules {
        "" => [0 1138],
    } listed {}, true, None),
    // PERFECT_OPT_ACT_3_PL, from PERFECT_OPT_ACT_1_PL.
    relation!(PERFECT_OPT_ACT_3_PL, [PERFECT_OPT_ACT_1_PL], [("~μεν", "~εν")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴην")], rules {
        "" => [1 1178, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_DU, from PERFECT_OPT_MID_1_SG. Few or no words have it: changed as PERFECT_OPT_MID_2_SG is into PERFECT_OPT_MID_2_DU.
    relation!(PERFECT_OPT_MID_1_DU, [PERFECT_OPT_MID_1_SG], [("~ος εἴης", "~ω εἴητον")], rules {
        "" => [0 1178],
    } listed {}, true, Some((PERFECT_OPT_MID_2_SG, PERFECT_OPT_MID_2_DU))),
    // PERFECT_OPT_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴημεν"), ("~ς", "~ς")], rules {
        "" => [0 1178, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴης")], rules {
        "" => [1 1178, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἴητον"), ("~ς", "~ς")], rules {
        "" => [0 1178, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴητε"), ("~ς", "~ς")], rules {
        "" => [0 1178, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ς", "~ς"), ("~ὦ", "~εἴη")], rules {
        "" => [1 1178, 0 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἰήτην"), ("~ς", "~ς")], rules {
        "" => [0 1178, 1 1],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴησᾰν"), ("~ς", "~ς")], rules {
        "" => [0 1178, 1 1],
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
        "" => [0 1151],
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
    // PERFECT_IMPERATIVE_ACT_2_DU, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_2_DU, [PERFECT_IND_ACT_1_SG], [("~ᾰ", "~ετον")], rules {
        "" => [0 1137],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_2_PL, from PERFECT_IMPERATIVE_ACT_2_DU.
    relation!(PERFECT_IMPERATIVE_ACT_2_PL, [PERFECT_IMPERATIVE_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_SG, from PERFECT_IMPERATIVE_ACT_2_DU.
    relation!(PERFECT_IMPERATIVE_ACT_3_SG, [PERFECT_IMPERATIVE_ACT_2_DU], [("~ον", "~ω")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_DU, from PERFECT_IMPERATIVE_ACT_2_DU.
    relation!(PERFECT_IMPERATIVE_ACT_3_DU, [PERFECT_IMPERATIVE_ACT_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_ACT_3_PL, from PERFECT_IND_ACT_1_SG.
    relation!(PERFECT_IMPERATIVE_ACT_3_PL, [PERFECT_IND_ACT_1_SG], [("~ᾰ", "~οντων")], rules {
        "" => [0 1136],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_2_SG, from AORIST_IND_MID_2_SG.
    relation!(PERFECT_IMPERATIVE_MID_2_SG, [AORIST_IND_MID_2_SG], [("~νεπολεμησω", "~μπεπολεμησο"), ("~εβουλευσω", "~ῐβεβουλευσο"), ("~εκᾰλεσω", "~ᾰκεκλησο"), ("~ηγειρω", "~εγηγερσο"), ("~ηνεγκω", "~ενηνεξο"), ("~ηνεγκω", "~ενηνεσο"), ("~γᾰγου", "~ξο"), ("~εβησω", "~ᾰβεβησο"), ("~εθηκω", "~ῐτεθεισο"), ("~ειλου", "~ῃρησο"), ("~ελῡσω", "~αλελῠσο"), ("~ελῡσω", "~ολελῠσο"), ("~ελῡσω", "~ᾰλελῠσο"), ("~λᾰβου", "~ιληψο"), ("~ει~ω", "~ᾰ~σο"), ("~λεξω", "~ιλεξο"), ("ἐ~ᾱνω", "με~ᾰνσο"), ("ἐ~ᾱνω", "πε~ᾰνσο"), ("ἐ~ῑνω", "κε~ῐσο"), ("ἐ~ῡνω", "με~ῠνσο"), ("ἐ~ῡνω", "πε~ῠνσο"), ("ἐ~ῡσω", "κε~ῠσο"), ("~εσω", "~ησο"), ("~εψω", "~ᾰψο"), ("~η~ω", "~ᾰ~σο"), ("~ηκω", "~εισο"), ("~ησω", "~ᾰσο"), ("~ιλω", "~λσο"), ("~κου", "~ξο"), ("~που", "~ρησο"), ("~ῡνω", "~ῠψο"), ("ἐν~ω", "ἐμπ~ο"), ("~ξω", "~σο"), ("~ου", "~ησο"), ("~σω", "~ξο"), ("ἐ~ω", "~ο"), ("ἐ~ω", "βε~ο"), ("ἐ~ω", "γε~ο"), ("ἐ~ω", "δε~ο"), ("ἐ~ω", "κε~ο"), ("ἐ~ω", "λε~ο"), ("ἐ~ω", "με~ο"), ("ἐ~ω", "νε~ο"), ("ἐ~ω", "πε~ο"), ("ἐ~ω", "πε~σο"), ("ἐ~ω", "σε~ο"), ("ἐ~ω", "τε~ο"), ("ἠ~ω", "ἐλη~ο"), ("~ο", "~ο"), ("~ω", "~ο"), ("~ω", "~σο")], rules {
        "" => [49 355, 43 102, 39 85, 46 62, 40 51, 38 40, 41 27, 36 19, 42 12, 33 11, 45 10, 50 10, 37 8, 9 7, 13 7, 27 5, 32 5, 14 4, 15 4, 20 4, 35 4, 2 3, 6 3, 8 3, 12 3, 18 3, 21 3, 25 3, 26 3, 28 3, 44 3, 0 2, 1 2, 3 2, 4 2, 5 2, 7 2, 10 2, 11 2, 16 2, 17 2, 19 2, 22 2, 23 2, 24 2, 29 2, 30 2, 31 2, 34 2, 47 2, 48 1],
        "υ" => [33 11, 9 7, 13 7, 6 3, 28 3, 29 2],
        "βου" => [13 7],
        "γου" => [6 3],
        "κου" => [28 3],
        "λου" => [9 7],
        "που" => [29 2],
        "χου" => [33 7],
        "κω" => [8 3, 25 3, 4 2, 5 2],
        "λω" => [27 5, 50 2, 14 1, 24 1],
        "νω" => [20 4, 18 3, 44 3, 16 2, 17 2, 19 2, 30 2, 14 1, 24 1, 50 1],
        "ᾱνω" => [16 2, 17 2],
        "ῑνω" => [18 3],
        "ῡνω" => [20 4, 19 2, 30 2],
        "ξω" => [49 32, 43 14, 38 7, 32 5, 15 4, 46 3, 41 2, 42 2, 31 1, 39 1, 40 1, 45 1, 47 1],
        "εξω" => [15 4, 43 2, 49 2, 38 1],
        "ρξω" => [49 9],
        "ρω" => [50 7, 3 2, 14 2],
        "σω" => [49 306, 43 86, 39 79, 46 56, 40 50, 38 32, 41 25, 36 16, 42 10, 45 8, 37 6, 35 4, 2 3, 12 3, 21 3, 26 3, 0 2, 1 2, 7 2, 10 2, 11 2, 22 2, 34 2, 31 1, 47 1],
        "εσω" => [49 5, 2 3, 22 2, 39 1, 46 1],
        "βησω" => [7 2, 34 1, 43 1, 45 1],
        "ῳκησω" => [49 8],
        "εμησω" => [0 2, 43 1, 49 1],
        "ἐνοησω" => [42 2],
        "στησω" => [26 3, 49 2, 43 1],
        "υλευσω" => [1 2, 36 1, 38 1],
        "τευσω" => [43 5, 41 3, 49 2, 38 1, 39 1],
        "ῡσω" => [49 5, 12 3, 21 3, 10 2, 11 2, 46 2, 38 1, 39 1, 41 1],
        "ψω" => [49 17, 39 5, 36 3, 46 3, 23 2, 37 2, 43 2, 38 1, 45 1],
    } listed {
        38 => [
            "ἐδειξω", "ἐδῠνησω",
        ],
        49 => [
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
        "" => [0 1179],
    } listed {}, true, None),
    // PERFECT_IMPERATIVE_MID_3_DU, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IMPERATIVE_MID_3_DU, [PERFECT_IND_MID_2_DU], [("~ον", "~ων")], rules {
        "" => [0 1179],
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
    // PLUPERFECT_ACT_1_SG, from PERFECT_IND_ACT_3_SG.
    relation!(PLUPERFECT_ACT_1_SG, [PERFECT_IND_ACT_3_SG], [("~ᾰκεκληκε", "~εκεκληκειν"), ("~αλελῠκε", "~ελελῠκειν"), ("~ᾰλελῠκε", "~ελελῠκειν"), ("~στηκε", "~ιστηκειν"), ("~ᾰκε", "~ηκειν"), ("δῐᾰ~", "δῐε~ιν"), ("ἀπο~", "ἀπε~ιν"), ("ἐπῐ~", "ἐπε~ιν"), ("ἑπῐ~", "ἑπε~ιν"), ("~γ~", "~νε~ιν"), ("~κε", "ἐ~ειν"), ("κε~", "ἐ~ιν"), ("με~", "ἐ~ιν"), ("πε~", "ἐ~ιν"), ("τε~", "ἐ~ιν"), ("ἐκ~", "ἐκε~ιν"), ("ἐο~", "ἐω~ιν"), ("~", "~ιν"), ("~", "ἐ‹~ιν")], rules {
        "" => [18 338, 17 294, 13 5, 4 4, 5 4, 11 4, 6 3, 14 3, 0 2, 1 2, 2 2, 3 2, 7 2, 8 2, 9 2, 10 2, 12 2, 15 2, 16 2],
        "κληκε" => [0 2, 7 1, 9 1, 17 1, 18 1],
        "στηκε" => [17 4, 3 2, 18 2],
        "υκε" => [18 28, 17 2, 8 1, 10 1],
        "ᾰκε" => [17 33, 18 22, 13 5, 4 4, 11 4, 14 3, 12 2],
        "στᾰκε" => [4 4, 17 4, 12 1],
        "ῐκε" => [17 54, 18 43],
        "λῠκε" => [18 3, 1 2, 2 2, 5 1, 6 1, 8 1],
        "ηφε" => [17 6],
    } listed {
        1 => [
            "ἐξαναλελῠκε", "ἐπαναλελῠκε",
        ],
        9 => [
            "συγκεκρυφε", "σῠγκεκληκε",
        ],
        17 => [
            "δῐειλοχε", "δῐᾰκεχῠκε", "δῐῃρηκε", "εἰλοχε", "εἱλκῠκε", "εὐηγγελικε", "ηὐξηκε",
            "κεκρεμᾰκε", "κεκᾰλῠφε", "κᾰθεωρᾱκε", "μεθεστηκε", "μεμηκῠκε", "ξῠνερρωγε", "οἰχωκε",
            "περῐεστηκε", "προσεχωρηκε", "προσηκε", "προωφειληκε", "πρωφειληκε", "ἀμφῐκεκᾰλῠφε",
            "ἀνεγηγερκε", "ἀνεῳχε", "ἀντεγηγερκε", "ἀπηγχονηκε", "ἀπηκρῑβωκε", "ἐγηγερκε", "ἐγνωκε",
            "ἐδηδοκε", "ἐζευχε", "ἐζωκε", "ἐκτῐκε", "ἐληλῠθε", "ἐξηρτηκε", "ἐξηρτῡκε", "ἐξησθενηκε",
            "ἐρραγκε", "ἐρροφηκε", "ἐρρᾰφᾰνῑδωκε", "ἐρρῑγε", "ἐσβηκε", "ἐσκληκε", "ἐσκᾰφε",
            "ἐσπικε", "ἐστρωκε", "ἐστᾰλκε", "ἐφωρμηκε", "ἐωκε", "ἠθεληκε", "ἠλῐσχε", "ἠρεικε",
            "ἠριθμηκε", "ὀρωρε", "ὑπᾰκηκοε", "ὑφᾰγκε", "ὑφῃρηκε", "ὠλισθηκε", "ὠμορχε", "ὠργηκε",
            "ὡμοιωκε", "ὡρμηκε", "ᾠκειωκε", "ῑσοθεωκε",
        ],
        18 => [
            "βεβλαστηκε", "κεκαθαρκε", "κεκαρκε", "κεκευθε", "κεκλοφε", "κεκονε", "κεκρᾰτῡνε",
            "κεκρῐκε", "κεχηνε", "κεχρησιμευκε", "κεχᾰλᾰσε", "κεχῠκε", "μεμνηκε", "μεμῐχε",
            "μεμῡκε", "πεπετᾰκε", "πεπηχε", "πεπληθε", "πεπληκε", "πεπλᾰκε", "πεπορδε", "πεπρᾱγε",
            "πεσμᾰρᾰγηκε", "πεσᾰβᾰζηκε", "πεφρῑκε", "πεφῠλᾰκε", "πεφῡκε", "τεθηλε", "τεθνηκε",
            "τετηκε", "τετοκε", "τετροφε", "τετρῐφε", "ἐκκεχυκε", "ἐκτεθεικε",
        ],
    }, true, None),
    // PLUPERFECT_ACT_1_DU, from PLUPERFECT_ACT_1_SG. Few or no words have it: changed as PLUPERFECT_ACT_2_SG is into PLUPERFECT_ACT_2_DU.
    relation!(PLUPERFECT_ACT_1_DU, [PLUPERFECT_ACT_1_SG], [("~ις", "~τον")], rules {
        "" => [0 721],
    } listed {}, true, Some((PLUPERFECT_ACT_2_SG, PLUPERFECT_ACT_2_DU))),
    // PLUPERFECT_ACT_1_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_1_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~μεν")], rules {
        "" => [0 721],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_SG, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_SG, [PLUPERFECT_ACT_1_SG], [("~ν", "~ς")], rules {
        "" => [0 721],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_DU, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_DU, [PLUPERFECT_ACT_1_SG], [("~ιν", "~τον")], rules {
        "" => [0 721],
    } listed {}, true, None),
    // PLUPERFECT_ACT_2_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_2_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~τε")], rules {
        "" => [0 721],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_SG, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_SG, [PLUPERFECT_ACT_1_SG], [("~ν", "~")], rules {
        "" => [0 721],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_DU, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_DU, [PLUPERFECT_ACT_1_SG], [("~ιν", "~την")], rules {
        "" => [0 721],
    } listed {}, true, None),
    // PLUPERFECT_ACT_3_PL, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_ACT_3_PL, [PLUPERFECT_ACT_1_SG], [("~ιν", "~σᾰν")], rules {
        "" => [0 721],
    } listed {}, true, None),
    // PLUPERFECT_MID_1_SG, from PLUPERFECT_MID_3_SG.
    relation!(PLUPERFECT_MID_1_SG, [PLUPERFECT_MID_3_SG], [("~κτο", "~γμην"), ("~ντο", "~σμην"), ("~πτο", "~μην"), ("~πτο", "~μμην"), ("~το", "~μην")], rules {
        "" => [4 656, 0 44, 3 36, 1 9, 2 4],
        "ητο" => [4 267],
        "κτο" => [0 44],
        "ντο" => [1 9],
        "πτο" => [3 36, 2 4],
        "στο" => [4 208],
        "υτο" => [4 35],
        "ωτο" => [4 60],
    } listed {
        2 => [
            "ἐπεφορπτο",
        ],
    }, true, None),
    // PLUPERFECT_MID_1_DU, from PLUPERFECT_MID_1_PL. Few or no words have it: changed as PLUPERFECT_MID_2_PL is into PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_1_DU, [PLUPERFECT_MID_1_PL], [("~ε", "~ον")], rules {
        "" => [0 749],
    } listed {}, true, Some((PLUPERFECT_MID_2_PL, PLUPERFECT_MID_2_DU))),
    // PLUPERFECT_MID_1_PL, from PLUPERFECT_MID_1_SG.
    relation!(PLUPERFECT_MID_1_PL, [PLUPERFECT_MID_1_SG], [("~ην", "~εθᾰ")], rules {
        "" => [0 749],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_SG, from PLUPERFECT_ACT_1_SG.
    relation!(PLUPERFECT_MID_2_SG, [PLUPERFECT_ACT_1_SG], [("~ᾰτηκειν", "~ατησο"), ("~οιπειν", "~ειψο"), ("~γκειν", "~νσο"), ("~ονειν", "~ενησο"), ("~οφειν", "~αψο"), ("~οχειν", "~εξο"), ("~θειν", "~σο"), ("~κειν", "~ξο"), ("~κειν", "~σο"), ("~φειν", "~ψο"), ("~χειν", "~ξο"), ("~ειν", "~ο"), ("~ειν", "~σο"), ("~ιν", "~σο")], rules {
        "" => [8 542, 9 17, 10 17, 5 4, 7 4, 1 3, 3 3, 0 2, 2 2, 4 2, 6 2, 11 2, 12 2, 13 2],
        "θειν" => [6 2],
        "κειν" => [8 542, 7 4, 0 2, 2 2],
        "γκειν" => [2 2],
        "ᾰτηκειν" => [0 2, 8 1],
        "νειν" => [3 3, 12 1],
        "πειν" => [1 3],
        "ρειν" => [13 2],
        "σειν" => [11 2],
        "φειν" => [9 17, 4 2],
        "χειν" => [10 17, 5 4],
    } listed {
        2 => [
            "ὑφᾰγκειν",
        ],
        4 => [
            "πᾰρεξετετροφειν", "ἐτετροφειν",
        ],
        5 => [
            "δῐειλοχειν", "εἰλοχειν",
        ],
        7 => [
            "ἐκεκαρκειν", "ἐπεφῠλᾰκειν", "ἐτετηκειν",
        ],
        12 => [
            "ἐτετρᾰγῳδηειν",
        ],
    }, true, None),
    // PLUPERFECT_MID_2_DU, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_2_DU, [PLUPERFECT_MID_2_SG], [("~ξο", "~χθον"), ("~σο", "~θον"), ("~ψο", "~φθον"), ("~ο", "~θον")], rules {
        "" => [3 642, 0 44, 2 40, 1 22],
        "ξο" => [0 44],
        "σο" => [3 642, 1 22],
        "ησο" => [3 271],
        "λσο" => [1 4],
        "νσο" => [1 8],
        "ρσο" => [1 10],
        "ῐσο" => [3 108],
        "ψο" => [2 40],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_PL, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_2_PL, [PLUPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 749],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_SG, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_SG, [PLUPERFECT_MID_2_SG], [("~ξο", "~κτο"), ("~σο", "~το"), ("~ψο", "~πτο"), ("~ο", "~το")], rules {
        "" => [1 456, 3 208, 0 44, 2 40],
        "ξο" => [0 44],
        "σο" => [1 456, 3 208],
        "ησο" => [1 267, 3 4],
        "λησο" => [1 26, 3 4],
        "ρσο" => [1 10],
        "ευσο" => [1 30, 3 2],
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
            "ἐγνωσο", "ἐδεδοξασο", "ἐλελησο", "ἐπελελησο", "ἐπεπλησο", "ἐπεπῠσο", "ἐσχασο", "ἠνῠσο",
            "ὀμωμοσο", "ᾐδεσο",
        ],
    }, true, None),
    // PLUPERFECT_MID_3_DU, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_3_DU, [PLUPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 749],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_PL, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_PL, [PLUPERFECT_MID_2_SG], [("~ξο", "~γᾰτο"), ("~ξο", "~κᾰτο"), ("~ξο", "~χᾰτο"), ("~σο", "~δᾰτο"), ("~σο", "~ζᾰτο"), ("~σο", "~θᾰτο"), ("~σο", "~ντο"), ("~σο", "~τᾰτο"), ("~σο", "~ᾰτο"), ("~ψο", "~βᾰτο"), ("~ψο", "~πᾰτο"), ("~ψο", "~φᾰτο"), ("~ο", "~ᾰτο")], rules {
        "" => [6 434, 3 157, 12 45, 8 22, 0 19, 10 18, 11 18, 2 17, 1 8, 9 4, 4 2, 5 2, 7 2],
        "ξο" => [0 19, 2 17, 1 8],
        "σο" => [6 434, 3 157, 12 45, 8 22, 4 2, 5 2, 7 2],
        "εσο" => [6 5, 12 4],
        "ησο" => [6 267, 5 2, 12 2],
        "λελησο" => [5 2, 12 1],
        "ισο" => [6 7, 12 5, 3 1],
        "λσο" => [8 4],
        "νσο" => [8 8],
        "ρσο" => [8 10],
        "υσο" => [6 35, 12 6, 3 1],
        "ωσο" => [6 60, 12 2],
        "ᾰσο" => [3 55, 12 10, 6 8, 4 2],
        "ρπᾰσο" => [4 2],
        "ῐσο" => [3 96, 12 9, 6 3],
        "ῠσο" => [6 21, 7 2, 12 2, 3 1],
        "ῡσο" => [6 9],
        "ψο" => [10 18, 11 18, 9 4],
    } listed {
        1 => [
            "διεβεβληξο", "ἐδεδειξο", "ἐδεδηξο", "ἐκεκαρξο", "ἐπεφῠλᾰξο", "ἐτετεξο", "ἐτετηξο",
        ],
        2 => [
            "ἀνεῳξο", "ἀπηυξο", "ἐδεδοξο", "ἐτετευξο",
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
            "κεκᾰλῠψο", "προσειληψο", "πᾰρεξετετραψο", "ἀμφῐκεκᾰλῠψο", "ἀπεκεκαλυψο", "ἐπειληψο",
            "ἐσκᾰψο", "ἐτετραψο", "ἐτετῠψο",
        ],
        12 => [
            "εμεμερῐσο", "εἱλκῠσο", "εὐηγγελισο", "κεκρεμᾰσο", "κεκῠλῑσο", "κᾰτηνᾰγκᾰσο",
            "κᾰτῃκῐσο", "πεπᾰσο", "περιεκεκλεισο", "συνετεθραυσο", "ἀπετεθραυσο", "ἐγνωσο",
            "ἐδεδοξασο", "ἐξῡπνῐσο", "ἐπελελησο", "ἐπεπλησο", "ἐπεπῠσο", "ἐστοχᾰσο", "ἐσχασο",
            "ἠλπῐσο", "ἠνᾰγκᾰσο", "ἡτοιμᾰσο", "ὀμωμοσο", "ᾐδεσο",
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
        "" => [0 737],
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
    // FUTURE_PERFECT_IND_MID_1_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(FUTURE_PERFECT_IND_MID_1_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ᾰσο", "~ηξομαι"), ("~ᾰσο", "~ησομαι"), ("~ῠσο", "~υφομαι"), ("~ῠσο", "~ῡσομαι"), ("~", "~μαι")], rules {
        "" => [4 43, 3 8, 0 5, 1 2, 2 2],
        "ησο" => [4 23],
        "ᾰσο" => [0 5, 4 3, 1 2],
        "ῠσο" => [3 8, 2 2],
    } listed {
        0 => [
            "ἑστᾰσο",
        ],
        1 => [
            "λελᾰσο", "πεφᾰσο",
        ],
        2 => [
            "συγκεκρῠσο", "ἐκκεκρῠσο",
        ],
    }, true, None),
    // FUTURE_PERFECT_IND_MID_1_DU, from FUTURE_PERFECT_IND_MID_1_SG. Few or no words have it: changed as FUTURE_PERFECT_IND_MID_2_SG is into FUTURE_PERFECT_IND_MID_2_DU.
    relation!(FUTURE_PERFECT_IND_MID_1_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~ῃ", "~εσθον")], rules {
        "" => [0 76],
    } listed {}, true, Some((FUTURE_PERFECT_IND_MID_2_SG, FUTURE_PERFECT_IND_MID_2_DU))),
    // FUTURE_PERFECT_IND_MID_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~αι", "~εθᾰ")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~ῃ")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εσθον")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εσθε")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_IND_MID_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_IND_MID_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~ομαι", "~εται")], rules {
        "" => [0 76],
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
        "" => [0 76],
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
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_1_DU, from FUTURE_PERFECT_OPT_MID_1_SG. Few or no words have it: changed as FUTURE_PERFECT_OPT_MID_2_SG is into FUTURE_PERFECT_OPT_MID_2_DU.
    relation!(FUTURE_PERFECT_OPT_MID_1_DU, [FUTURE_PERFECT_OPT_MID_1_SG], [("~ο", "~σθον")], rules {
        "" => [0 76],
    } listed {}, true, Some((FUTURE_PERFECT_OPT_MID_2_SG, FUTURE_PERFECT_OPT_MID_2_DU))),
    // FUTURE_PERFECT_OPT_MID_1_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_1_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιμεθᾰ")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιο")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθον")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_2_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_2_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθε")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_SG, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_SG, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιτο")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_DU, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_DU, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ισθην")], rules {
        "" => [0 76],
    } listed {}, true, None),
    // FUTURE_PERFECT_OPT_MID_3_PL, from FUTURE_PERFECT_IND_MID_1_SG.
    relation!(FUTURE_PERFECT_OPT_MID_3_PL, [FUTURE_PERFECT_IND_MID_1_SG], [("~μαι", "~ιντο")], rules {
        "" => [0 76],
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
        "" => [12 1535, 10 118, 9 101, 7 36, 3 26, 2 19, 11 8, 0 5, 5 4, 6 4, 8 4, 4 3, 1 2],
        "ε" => [1 2],
        "ι" => [12 1535, 9 101, 8 4, 4 3],
        "ει" => [12 1535, 8 4],
        "γρει" => [8 2, 12 1],
        "οι" => [9 101],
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
        "" => [0 1827],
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
        "" => [0 1372, 1 4, 2 2],
        "ν" => [0 1372, 2 2],
        "ῳμεν" => [2 2],
        "ς" => [1 4],
    } listed {}, true, None),
    // INFINITIVE_FUT_MID, from FUTURE_IND_MID_2_DU.
    relation!(INFINITIVE_FUT_MID, [FUTURE_IND_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // INFINITIVE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(INFINITIVE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~ομαι", "~εσθαι")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // INFINITIVE_AOR_ACT, from AORIST_IMPERATIVE_ACT_2_SG.
    relation!(INFINITIVE_AOR_ACT, [AORIST_IMPERATIVE_ACT_2_SG], [("~α~ον", "~ᾱ~αι"), ("~ι~ον", "~ῑ~αι"), ("~υ~ον", "~ῡ~αι"), ("~θῐ", "~ναι"), ("~ον", "~αι"), ("ον~", "αι~"), ("~ς", "~ιν"), ("~ς", "~ιναι"), ("~ς", "~υναι"), ("~", "~ιν")], rules {
        "" => [4 1359, 9 133, 0 19, 3 17, 1 11, 7 10, 2 5, 6 5, 8 4, 5 2],
        "ε" => [9 133],
        "ν" => [4 1359, 0 19, 1 11, 2 5, 5 2],
        "νον" => [4 68, 0 6],
        "ανον" => [0 6],
        "αξον" => [0 2],
        "αρον" => [0 2],
        "ασον" => [0 5],
        "ησον" => [4 415],
        "ισον" => [4 14, 1 10],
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
            "ἐσολοικισον",
        ],
    }, true, None),
    // INFINITIVE_AOR_MID, from AORIST_IMPERATIVE_MID_2_DU.
    relation!(INFINITIVE_AOR_MID, [AORIST_IMPERATIVE_MID_2_DU], [("~ον", "~αι")], rules {
        "" => [0 1529],
    } listed {}, true, None),
    // INFINITIVE_AOR_PASS, from AORIST_SUBJ_PASS_3_SG.
    relation!(INFINITIVE_AOR_PASS, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ηναι")], rules {
        "" => [0 1211],
    } listed {}, true, None),
    // INFINITIVE_PERF_ACT, from PERFECT_IMPERATIVE_ACT_2_DU.
    relation!(INFINITIVE_PERF_ACT, [PERFECT_IMPERATIVE_ACT_2_DU], [("~τον", "~ναι")], rules {
        "" => [0 1138],
    } listed {}, true, None),
    // INFINITIVE_PERF_MID, from PERFECT_IND_MID_2_DU.
    relation!(INFINITIVE_PERF_MID, [PERFECT_IND_MID_2_DU], [("~ισθον", "~ῑσθαι"), ("~α~ον", "~ᾱ~αι"), ("~υ~ον", "~ῡ~αι"), ("~ον", "~αι")], rules {
        "" => [3 1097, 1 21, 0 8, 2 4],
        "νθον" => [3 20, 1 4],
        "ανθον" => [1 4, 3 1],
        "αρθον" => [1 3],
        "ασθον" => [1 8],
        "ησθον" => [3 382],
        "ισθον" => [3 21, 0 8],
        "αφθον" => [1 3],
    } listed {
        0 => [
            "εὐηγγελισθον", "τετισθον", "ἀνακεχρισθον",
        ],
        1 => [
            "περῐτεθαλφθον",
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
        "" => [7 1766, 6 36, 4 27, 3 19, 0 5, 1 4, 5 4, 2 2],
        "ι" => [0 5, 1 4],
        "ω" => [7 1766],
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
        "" => [0 1827],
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
        "" => [0 1380],
    } listed {}, true, None),
    // PARTICIPLE_FUT_MID, from FUTURE_IND_MID_1_SG.
    relation!(PARTICIPLE_FUT_MID, [FUTURE_IND_MID_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1536],
    } listed {}, true, None),
    // PARTICIPLE_FUT_PASS, from FUTURE_IND_PASS_1_SG.
    relation!(PARTICIPLE_FUT_PASS, [FUTURE_IND_PASS_1_SG], [("~αι", "~ενος")], rules {
        "" => [0 1065],
    } listed {}, true, None),
    // PARTICIPLE_AOR_ACT, from AORIST_OPT_ACT_3_SG.
    relation!(PARTICIPLE_AOR_ACT, [AORIST_OPT_ACT_3_SG], [("~αιη", "~ᾱς"), ("~ειε", "~ᾱς"), ("ειε~", "ᾱς~"), ("~ιη", "~υς"), ("~οι", "~ων"), ("~η", "~ς")], rules {
        "" => [1 1397, 4 142, 0 10, 3 10, 5 10, 2 2],
        "ε" => [1 1397, 2 2],
        "η" => [0 10, 3 10, 5 10],
        "αιη" => [0 10],
        "ειη" => [5 9],
        "οιη" => [3 10],
        "ι" => [4 142],
        "οι" => [4 142],
    } listed {}, true, None),
    // PARTICIPLE_AOR_MID, from AORIST_IMPERATIVE_ACT_3_PL.
    relation!(PARTICIPLE_AOR_MID, [AORIST_IMPERATIVE_ACT_3_PL], [("~εσᾰντων", "~ομενος"), ("~ᾰντων", "~ησᾰμενος"), ("~ντων", "~μενος")], rules {
        "" => [2 1383, 1 3, 0 2],
        "βᾰντων" => [1 3, 2 1],
    } listed {
        0 => [
            "λεσᾰντων", "ὀλεσᾰντων",
        ],
    }, true, None),
    // PARTICIPLE_AOR_PASS, from AORIST_SUBJ_PASS_3_SG.
    relation!(PARTICIPLE_AOR_PASS, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~εις")], rules {
        "" => [0 1210],
    } listed {}, true, None),
    // PARTICIPLE_PERF_ACT, from PERFECT_IND_ACT_2_DU.
    relation!(PARTICIPLE_PERF_ACT, [PERFECT_IND_ACT_2_DU], [("~ᾰτον", "~ως")], rules {
        "" => [0 1139],
    } listed {}, true, None),
    // PARTICIPLE_PERF_MID, from PERFECT_IND_MID_1_PL.
    relation!(PARTICIPLE_PERF_MID, [PERFECT_IND_MID_1_PL], [("~θᾰ", "~νος")], rules {
        "" => [0 1129],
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
