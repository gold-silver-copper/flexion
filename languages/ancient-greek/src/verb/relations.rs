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
    relation!(IND_ACT_1_PL, [PRESENT_IMPERATIVE_ACT_3_PL], [("~ντον", "~μεν"), ("~ντων", "~μεν"), ("~ντων", "~μερ"), ("~οντων", "~μεν"), ("~των", "~μεν")], rules {
        "" => [1 1847, 4 7, 3 6, 0 2, 2 2],
        "ον" => [0 2],
        "ντων" => [1 1847, 3 6, 2 2],
        "ῐοντων" => [1 5, 3 5],
        "στων" => [4 7],
    } listed {
        2 => [
            "λᾰτρειοντων",
        ],
        3 => [
            "προϊοντων",
        ],
    }, true, None),
    // IND_ACT_2_SG, from IND_ACT_3_SG.
    relation!(IND_ACT_2_SG, [IND_ACT_3_SG], [("~", "~ρ"), ("~", "~ς"), ("~δε", "~σθᾰ"), ("~στι", "~ι"), ("~στῐ", "~ι"), ("~σῐ", "~"), ("~σῐ", "~ς")], rules {
        "" => [1 1765, 6 85, 5 6, 3 3, 4 3, 0 2, 2 2],
        "ε" => [2 2],
        "ι" => [1 1639, 3 3, 0 2],
        "τι" => [3 3],
        "ᾳ" => [1 118],
        "ῐ" => [6 85, 5 6, 4 3],
        "σῐ" => [6 85, 5 6],
        "ισῐ" => [5 6],
        "τῐ" => [4 3],
    } listed {
        0 => [
            "λᾰτρειει",
        ],
        2 => [
            "ξῠνοιδε", "προοιδε",
        ],
    }, true, None),
    // IND_ACT_2_DU, from INFINITIVE_PRES_ACT.
    relation!(IND_ACT_2_DU, [INFINITIVE_PRES_ACT], [("~εναι", "~τον"), ("~ην", "~ετον"), ("~ιν", "~τον"), ("~ιναι", "~στον"), ("~ν", "~τον"), ("~ναι", "~τον")], rules {
        "" => [2 1139, 4 625, 5 86, 0 6, 3 6, 1 2],
        "ι" => [5 86, 0 6, 3 6],
        "εναι" => [5 19, 0 6],
        "ιναι" => [3 6],
        "ᾰναι" => [5 27],
        "ῠναι" => [5 36],
        "ν" => [2 1139, 4 625, 1 2],
        "ην" => [4 10, 1 2],
        "ιν" => [2 1139, 4 395],
        "γειν" => [2 49, 4 44],
        "εγειν" => [2 13],
        "ογειν" => [4 14],
        "υργειν" => [4 10],
        "ζειν" => [2 292, 4 1],
        "θειν" => [2 20, 4 20],
        "οιειν" => [4 7],
        "ικειν" => [4 9],
        "σκειν" => [2 33, 4 1],
        "ῐκειν" => [4 5],
        "λειν" => [4 39, 2 38],
        "λλειν" => [2 30],
        "ᾰλειν" => [4 10],
        "μειν" => [4 33, 2 5],
        "ινειν" => [2 56, 4 2],
        "ονειν" => [4 18],
        "ᾰνειν" => [2 38, 4 2],
        "ῡνειν" => [2 30],
        "οειν" => [4 8, 2 2],
        "οπειν" => [4 8],
        "ρειν" => [4 55, 2 46],
        "ερειν" => [2 14, 4 2],
        "ορειν" => [4 18],
        "ωρειν" => [4 9],
        "σειν" => [2 59, 4 4],
        "ετειν" => [4 9],
        "πτειν" => [2 45],
        "στειν" => [4 8],
        "ττειν" => [2 18],
        "ᾰτειν" => [4 5],
        "υειν" => [2 119],
        "ᾰφειν" => [4 6, 2 1],
        "ᾰχειν" => [4 8, 2 2],
        "ῡειν" => [2 33],
        "υν" => [4 101],
        "ᾱν" => [4 118],
    } listed {
        0 => [
            "προϊεναι",
        ],
        1 => [
            "θναισκην", "λᾰτρειην",
        ],
        2 => [
            "δῃοειν", "φᾱρειν",
        ],
        4 => [
            "ζειν", "θωειν", "μωλειν", "νειν", "ξειν", "πλειν", "πνειν", "χειν", "ἀντεπιπλειν",
            "ἐκχειν", "ῥειν",
        ],
        5 => [
            "προϊεναι",
        ],
    }, true, None),
    // IND_ACT_2_PL, from IND_ACT_2_DU.
    relation!(IND_ACT_2_PL, [IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1868],
    } listed {}, true, None),
    // IND_ACT_3_SG, from SUBJ_ACT_2_SG.
    relation!(IND_ACT_3_SG, [SUBJ_ACT_2_SG], [("~ειδῃς", "~οιδε"), ("~ς", "~"), ("~ῃρ", "~ει"), ("~ῃς", "~ει"), ("~ῃς", "~εστι"), ("~ῃς", "~εστῐ"), ("~ῃς", "~ησῐ"), ("~ῃς", "~ι"), ("~ῐῃς", "~εισῐ"), ("~ῠῃς", "~ῡσῐ"), ("~ῳς", "~ωσῐ")], rules {
        "" => [3 1526, 1 227, 6 45, 9 36, 7 12, 8 4, 10 4, 4 3, 5 3, 0 2, 2 2],
        "ρ" => [2 2],
        "ις" => [1 101],
        "ᾳς" => [1 118],
        "ῃς" => [3 1526, 6 45, 9 36, 7 12, 1 8, 8 4, 4 3, 5 3, 0 2],
        "γῃς" => [3 93],
        "δῃς" => [3 28, 0 2],
        "εῃς" => [3 15, 7 12],
        "ζῃς" => [3 292, 1 3],
        "θῃς" => [3 40, 6 9],
        "ῐθῃς" => [6 7],
        "κῃς" => [3 85],
        "σῃς" => [3 63],
        "τῃς" => [3 104, 6 21, 4 1],
        "πτῃς" => [3 45],
        "στῃς" => [6 21, 3 8],
        "υῃς" => [3 119],
        "χῃς" => [3 64],
        "ψῃς" => [3 3, 1 2],
        "ῐῃς" => [3 5, 8 4, 6 1],
        "ῑῃς" => [6 7, 3 6],
        "ῠῃς" => [9 36, 3 24],
        "νῠῃς" => [9 34, 3 7],
        "ῳς" => [10 4],
    } listed {
        0 => [
            "ξῠνειδῃς", "προειδῃς",
        ],
        1 => [
            "χρῃς",
        ],
        6 => [
            "διατιθῃς", "κᾰθῑῃς", "προϊῃς", "ἀφῑῃς", "ἐκτιθῃς", "ἐνῑῃς", "ἐξῑῃς", "ἐπᾰνῐῃς",
            "ἐφῑῃς", "ἱῃς",
        ],
    }, true, None),
    // IND_ACT_3_DU, from IND_ACT_2_DU.
    relation!(IND_ACT_3_DU, [IND_ACT_2_DU], [], none, true, None),
    // IND_ACT_3_PL, from PARTICIPLE_PRES_ACT.
    relation!(IND_ACT_3_PL, [PARTICIPLE_PRES_ACT], [("~εις", "~ᾱσι"), ("~εις", "~ᾱσῐ"), ("~ις", "~ᾱσῐ"), ("~ν", "~σῐ"), ("~ς", "~σῐ"), ("~υς", "~ᾱσῐ"), ("~ων", "~εισι"), ("~ων", "~εισῐ"), ("~ων", "~οντῐ"), ("~ων", "~ουσῐ"), ("~ων", "~ᾱσῐ"), ("~ῡς", "~ῠᾱσῐ")], rules {
        "" => [9 1635, 3 125, 11 36, 4 26, 2 10, 0 6, 10 5, 5 4, 6 3, 7 3, 8 3, 1 2],
        "ν" => [9 1635, 3 125, 10 5, 6 3, 7 3, 8 3],
        "δων" => [9 31, 3 8],
        "ζων" => [9 292, 3 4],
        "θων" => [9 42],
        "μων" => [9 45, 3 11],
        "σσων" => [9 61],
        "ρτων" => [3 3, 9 1],
        "υων" => [9 119],
        "ῐων" => [9 10, 3 9, 10 4],
        "ς" => [11 36, 4 26, 2 10, 0 6, 5 4, 1 2],
        "ις" => [2 10, 0 6, 1 2],
        "θεις" => [2 9],
        "ῑεις" => [0 5, 1 2],
        "υς" => [5 4],
        "ᾱς" => [4 26],
        "ῡς" => [11 36],
    } listed {
        10 => [
            "προϊων", "ἀπῐων",
        ],
    }, true, None),
    // IND_MID_1_SG, from PRESENT_IMPERATIVE_MID_2_SG.
    relation!(IND_MID_1_SG, [PRESENT_IMPERATIVE_MID_2_SG], [("~", "~μαι"), ("~εο", "~ομαι"), ("~σο", "~μαι"), ("~υ", "~μαι")], rules {
        "" => [3 1186, 0 608, 2 103, 1 19],
        "ο" => [2 103, 1 19],
        "εο" => [1 19],
        "σο" => [2 103],
        "υ" => [3 1186, 0 481],
        "γου" => [3 51, 0 45],
        "εγου" => [3 13],
        "ογου" => [0 12],
        "υργου" => [0 10],
        "ζου" => [3 299],
        "ιου" => [0 22, 3 15],
        "οιου" => [0 10],
        "ικου" => [0 8],
        "σκου" => [3 26, 0 1],
        "ῐκου" => [0 5],
        "λου" => [0 54, 3 42],
        "λλου" => [3 33, 0 1],
        "ᾰλου" => [0 11],
        "μου" => [0 40, 3 6],
        "εμου" => [3 6, 0 3],
        "ινου" => [3 58, 0 4],
        "ονου" => [0 18],
        "ᾰνου" => [3 34, 0 2],
        "ῡνου" => [3 28],
        "οου" => [0 8, 3 1],
        "επου" => [3 15],
        "οπου" => [0 8],
        "ρου" => [0 66, 3 53],
        "φερου" => [3 12],
        "ιρου" => [3 26, 0 11],
        "ορου" => [0 16],
        "σου" => [3 66, 0 6],
        "του" => [3 63, 0 47],
        "ετου" => [0 9, 3 1],
        "πτου" => [3 45],
        "στου" => [0 9],
        "ττου" => [3 16],
        "ᾰτου" => [0 6],
        "υου" => [3 118, 0 1],
        "ᾰφου" => [0 6, 3 1],
        "ῐου" => [0 8, 3 3],
        "ῡου" => [3 33],
        "ω" => [0 127],
    } listed {
        3 => [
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
    relation!(IND_MID_2_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~", "~"), ("~", "~αι"), ("~ε", "~ῃ"), ("~ει", "~ῃ"), ("~η", "~ᾰσαι"), ("~η", "~ῃ"), ("~ι", "~σαι"), ("~ι", "~ῃ"), ("~υ", "~ι"), ("~υ", "~σαι"), ("~ᾱ", "~ᾳ"), ("~ῡ", "~ῠσαι"), ("~ῡζε", "~υζῃ")], rules {
        "" => [2 1016, 0 348, 10 108, 8 96, 11 36, 4 26, 6 18, 1 17, 7 8, 9 4, 5 3, 12 3, 3 2],
        "ε" => [2 1016, 1 17, 12 3],
        "δδε" => [1 2],
        "ζε" => [2 263, 12 3],
        "ῡζε" => [12 3],
        "ιε" => [2 15, 1 3],
        "ττε" => [2 15, 1 3],
        "η" => [4 26, 5 3],
        "τη" => [4 21],
        "ι" => [0 348, 6 18, 7 8, 3 2],
        "γει" => [0 39],
        "θει" => [0 17, 6 9],
        "ῐθει" => [6 7],
        "τει" => [0 38],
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
    relation!(SUBJ_ACT_1_SG, [IND_ACT_1_SG], [("~", "~"), ("~ειμι", "~ω"), ("~ειμι", "~ῐω"), ("~ημῐ", "~ω"), ("~μῐ", "~"), ("~οιδᾰ", "~ειδω"), ("~ῡμῐ", "~ῠω")], rules {
        "" => [0 1767, 3 46, 6 36, 1 5, 4 4, 2 3, 5 2],
        "ι" => [1 5, 2 3],
        "ω" => [0 1767],
        "ᾰ" => [5 2],
        "ῐ" => [3 46, 6 36, 4 4],
        "ημῐ" => [3 46],
        "ωμῐ" => [4 4],
        "ῡμῐ" => [6 36],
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
    relation!(SUBJ_MID_1_PL, [SUBJ_MID_1_SG], [("~", "~μεν"), ("~αι", "~εθᾰ")], rules {
        "" => [1 1914, 0 2],
        "ι" => [1 1914],
        "ω" => [0 2],
    } listed {}, true, None),
    // SUBJ_MID_2_SG, from SUBJ_ACT_3_SG.
    relation!(SUBJ_MID_2_SG, [SUBJ_ACT_3_SG], [], none, true, None),
    // SUBJ_MID_2_DU, from OPT_MID_2_SG.
    relation!(SUBJ_MID_2_DU, [OPT_MID_2_SG], [("~αιο", "~ησθον"), ("~ειο", "~ησθον"), ("~εοιο", "~ησθον"), ("~οιο", "~εησθον"), ("~οιο", "~ησθον"), ("~οιο", "~ωσθον"), ("~οις", "~ητον"), ("~ῳο", "~ησθον"), ("~ῳο", "~ᾱσθον")], rules {
        "" => [4 1620, 8 123, 5 109, 0 34, 1 19, 3 4, 7 4, 2 2, 6 2],
        "ιο" => [4 1620, 5 109, 0 34, 1 19, 3 4, 2 2],
        "αιο" => [0 34],
        "ειο" => [1 19],
        "οιο" => [4 1620, 5 109, 3 4, 2 2],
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
    relation!(SUBJ_MID_3_PL, [SUBJ_MID_1_SG], [("~", "~σῐ"), ("~μαι", "~νται"), ("~ωμαι", "~εωνται")], rules {
        "" => [1 1910, 2 4, 0 2],
        "κωμαι" => [1 88, 2 4],
        "ω" => [0 2],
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
    relation!(OPT_ACT_1_SG, [PRESENT_IMPERATIVE_ACT_2_SG], [("~", "~ην"), ("~ε", "~οιμῐ"), ("~ει", "~οιην"), ("~η", "~αιην"), ("~η", "~εοιμῐ"), ("~η", "~ῳην"), ("~θῐ", "~οιμῐ"), ("~ι", "~οιμῐ"), ("~ισθι", "~ειην"), ("~υ", "~ιην"), ("~ᾱ", "~ῳην"), ("~ῐσθῐ", "~ειην"), ("~ῡ", "~ῠοιμῐ"), ("~ῡζε", "~υζοιμῐ")], rules {
        "" => [1 1132, 2 382, 10 117, 9 104, 12 36, 3 26, 0 19, 7 14, 5 8, 6 5, 8 4, 13 3, 4 2, 11 2],
        "ε" => [1 1132, 13 3],
        "ῡζε" => [13 3, 1 1],
        "η" => [3 26, 5 8, 4 2],
        "ζη" => [5 3],
        "γρη" => [4 2],
        "τη" => [3 21],
        "ι" => [2 382, 0 19, 7 14, 8 4],
        "ει" => [2 382, 0 19, 7 14],
        "γει" => [2 44],
        "θει" => [2 20, 0 9, 7 1],
        "ῐθει" => [0 7],
        "πλει" => [7 3],
        "τει" => [2 40],
        "ῑει" => [0 7],
        "θι" => [8 4],
        "υ" => [9 104],
        "ου" => [9 104],
        "ᾱ" => [10 117],
        "ῐ" => [6 5, 11 2],
        "ῡ" => [12 36],
        "νῡ" => [12 34],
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
    relation!(OPT_ACT_2_DU, [PARTICIPLE_PRES_ACT], [("~ς", "~τον"), ("~υς", "~ιτον"), ("~ων", "~ειητον"), ("~ων", "~ειτον"), ("~ων", "~οιτον"), ("~ων", "~ῳτον"), ("~ως", "~ειτον"), ("~ᾱς", "~αιτον"), ("~ῡς", "~ῠοιτον")], rules {
        "" => [4 1646, 5 125, 8 36, 7 27, 0 19, 1 4, 2 4, 3 2, 6 2],
        "ν" => [4 1646, 5 125, 2 4, 3 2],
        "ζων" => [4 292, 5 4],
        "θων" => [4 42],
        "μων" => [4 45, 5 11],
        "σσων" => [4 61],
        "ρτων" => [5 3, 4 1],
        "υων" => [4 119],
        "ῐων" => [4 14, 5 9],
        "ς" => [8 36, 7 27, 0 19, 1 4, 6 2],
        "ις" => [0 19],
        "υς" => [1 4],
        "ως" => [6 2],
        "ᾱς" => [7 27],
        "ῡς" => [8 36],
    } listed {
        5 => [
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
    relation!(OPT_MID_1_SG, [SUBJ_MID_1_SG], [("~ω", "~οιμῐ"), ("~ωμαι", "~αιμην"), ("~ωμαι", "~ειμην"), ("~ωμαι", "~οιμην"), ("~ωμαι", "~οιμᾱν"), ("~ωμαι", "~ῳμην")], rules {
        "" => [3 1732, 5 127, 1 33, 2 19, 4 3, 0 2],
        "ζωμαι" => [3 299],
        "θωμαι" => [3 40, 2 10],
        "ῐθωμαι" => [2 8],
        "μωμαι" => [3 46, 5 11],
        "χρωμαι" => [5 3],
        "τωμαι" => [3 114, 1 22, 5 13],
        "πτωμαι" => [3 46, 5 1],
        "στωμαι" => [1 22, 3 9, 5 1],
        "υωμαι" => [3 120],
        "ῐωμαι" => [3 12, 5 10],
        "ῑωμαι" => [2 7, 3 6],
        "ῠωμαι" => [3 63],
        "ω" => [0 2],
    } listed {
        1 => [
            "δῠνωμαι", "κῐδνωμαι",
        ],
        2 => [
            "κᾰθῑωμαι", "προϊωμαι", "ἀφῑωμαι", "ἐνῑωμαι", "ἐξῑωμαι", "ἐφῑωμαι",
        ],
        5 => [
            "ἀντῐωμαι", "ἐδρωμαι", "ἐμπῐμπρωμαι",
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
    relation!(PRESENT_IMPERATIVE_ACT_2_SG, [IND_ACT_2_DU], [("~εστον", "~ισθι"), ("~εστον", "~ῐσθῐ"), ("~τον", "~"), ("~τον", "~θῐ"), ("~τον", "~ι"), ("~τον", "~υ"), ("~υζετον", "~ῡζε"), ("~ᾰτον", "~η"), ("~ῠτον", "~ῡ")], rules {
        "" => [2 1756, 8 36, 7 26, 4 19, 3 9, 0 4, 5 4, 1 2, 6 2],
        "ετον" => [2 1132, 4 19, 6 2],
        "υζετον" => [6 2],
        "θετον" => [2 20, 4 9],
        "ῐθετον" => [4 7],
        "ῑετον" => [4 7, 2 6],
        "ιτον" => [2 396],
        "οτον" => [5 4],
        "στον" => [0 4, 1 2, 3 2],
        "υτον" => [2 101],
        "ᾰτον" => [7 26, 3 1],
        "ᾱτον" => [2 117],
        "ῐτον" => [3 5],
        "ῠτον" => [8 36],
    } listed {
        1 => [
            "ἐπεστον",
        ],
        3 => [
            "προϊτον",
        ],
        4 => [
            "διατιθετον", "κᾰθῑετον", "προϊετον", "ἀφῑετον", "ἐκτιθετον", "ἐνῑετον", "ἐξῑετον",
            "ἐπᾰνῐετον", "ἐφῑετον", "ἱετον",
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
    relation!(PRESENT_IMPERATIVE_MID_2_SG, [OPT_MID_2_SG], [("~αιο", "~ᾰσο"), ("~ιο", "~σο"), ("~ιο", "~υ"), ("~οιο", "~εισο"), ("~οιο", "~εο"), ("~οιο", "~σο"), ("~οις", "~θῐ"), ("~ῳο", "~ω")], rules {
        "" => [2 1667, 7 127, 5 40, 0 34, 1 23, 4 19, 3 4, 6 2],
        "ιο" => [2 1667, 5 40, 0 34, 1 23, 4 19, 3 4],
        "αιο" => [0 34],
        "ειο" => [1 19],
        "οιο" => [2 1667, 5 40, 4 19, 1 4, 3 4],
        "δοιο" => [2 35, 1 4, 4 3],
        "ζοιο" => [2 299],
        "κοιο" => [2 78, 3 4, 4 1],
        "τοιο" => [2 110, 4 4],
        "ῠοιο" => [5 40, 2 23],
        "νῠοιο" => [5 38, 2 7],
        "ῳο" => [7 127],
        "ς" => [6 2],
    } listed {
        1 => [
            "δῐδοιο", "προδῐδοιο", "πᾰρᾰδιδοιο", "ἀντᾰποδῐδοιο",
        ],
        2 => [
            "αἰδοιο", "δῐδοιο",
        ],
        4 => [
            "αἰδοιο", "δειλοιο", "λᾰτρειοιο", "σᾱμαινοιο", "φᾱροιο",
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
    relation!(IMPERFECT_ACT_1_SG, [IMPERFECT_ACT_2_SG], [("~εις", "~ην"), ("~εις", "~ουν"), ("~εισθᾰ", "~ᾰ"), ("~ες", "~ον"), ("~ης", "~ων"), ("~ις", "~ον"), ("~ς", "~ν"), ("~σθα", "~"), ("~σθᾰ", "~"), ("~ᾱς", "~ων")], rules {
        "" => [3 981, 1 333, 6 150, 9 104, 0 16, 5 12, 4 7, 2 6, 8 4, 7 3],
        "α" => [7 3],
        "ς" => [3 981, 1 333, 6 150, 9 104, 0 16, 5 12, 4 7],
        "ες" => [3 981],
        "ης" => [6 26, 4 7],
        "ζης" => [4 3],
        "της" => [6 21],
        "ις" => [1 333, 0 16, 5 12],
        "ῐθεις" => [0 4, 1 2],
        "πλεις" => [5 3],
        "ῑεις" => [0 8],
        "υς" => [6 89],
        "ᾱς" => [9 104],
        "ῡς" => [6 35],
        "ᾰ" => [2 6, 8 4],
    } listed {
        0 => [
            "διετιθεις", "κατετῐθεις", "προϊεις", "ἐξετιθεις", "ἱεις",
        ],
        4 => [
            "ἐπεινης",
        ],
        5 => [
            "ἐζεις", "ἐνεις", "ἐξεις", "ἐξερρεις", "ἐξεχεις", "ἐπνεις", "ἐρρεις",
        ],
    }, true, None),
    // IMPERFECT_ACT_1_DU, from IMPERFECT_ACT_1_PL. Few or no words have it: changed as IMPERFECT_ACT_2_PL is into IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_1_DU, [IMPERFECT_ACT_1_PL], [("~ε", "~ον"), ("~τε", "~στον")], rules {
        "" => [0 1610, 1 6],
        "ετε" => [0 997],
        "ητε" => [0 7, 1 5],
    } listed {}, true, Some((IMPERFECT_ACT_2_PL, IMPERFECT_ACT_2_DU))),
    // IMPERFECT_ACT_1_PL, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_ACT_1_PL, [IMPERFECT_ACT_3_PL], [("~ν", "~μεν"), ("~σαν", "~μεν"), ("~σᾰν", "~μεν"), ("~ᾰν", "~μεν")], rules {
        "" => [0 1520, 2 89, 1 3, 3 2],
        "αν" => [1 3],
        "ον" => [0 990],
        "υν" => [0 419],
        "ων" => [0 111],
        "ᾰν" => [2 89, 3 2],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_SG, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_SG, [IMPERFECT_ACT_2_DU], [("~στον", "~δησθᾰ"), ("~τον", "~εισθᾰ"), ("~τον", "~θα"), ("~τον", "~θᾰ"), ("~τον", "~ις"), ("~τον", "~ς"), ("~τον", "~υς"), ("~ᾰτον", "~ης"), ("~ῠτον", "~ῡς")], rules {
        "" => [5 1523, 8 35, 7 26, 4 16, 1 6, 2 3, 6 3, 0 2, 3 2],
        "ετον" => [5 981, 4 16],
        "θετον" => [5 14, 4 6],
        "ῑετον" => [4 8, 5 6],
        "ιτον" => [5 345],
        "οτον" => [6 3],
        "στον" => [2 3, 0 2, 3 2],
        "υτον" => [5 86],
        "ᾰτον" => [7 26],
        "ᾱτον" => [5 104],
        "ῃτον" => [1 6],
        "ῠτον" => [8 35],
    } listed {
        4 => [
            "διετιθετον", "κατετῐθετον", "προϊετον", "ἐξετιθετον", "ἱετον",
        ],
    }, true, None),
    // IMPERFECT_ACT_2_DU, from IMPERFECT_MID_2_DU.
    relation!(IMPERFECT_ACT_2_DU, [IMPERFECT_MID_2_DU], [("~σθον", "~τον")], rules {
        "" => [0 1466],
    } listed {}, true, None),
    // IMPERFECT_ACT_2_PL, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_2_PL, [IMPERFECT_ACT_2_DU], [("~ον", "~ε"), ("~στον", "~τε")], rules {
        "" => [0 1610, 1 6],
        "ετον" => [0 997],
        "στον" => [1 6, 0 2],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_SG, from IMPERFECT_ACT_2_SG.
    relation!(IMPERFECT_ACT_3_SG, [IMPERFECT_ACT_2_SG], [("~ησθᾰ", "~ει"), ("~ς", "~"), ("~σθα", "~ν"), ("~σθᾰ", "~ν")], rules {
        "" => [1 1603, 3 8, 2 3, 0 2],
        "α" => [2 3],
        "ς" => [1 1603],
        "ᾰ" => [3 8, 0 2],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_DU, from IMPERFECT_ACT_2_DU.
    relation!(IMPERFECT_ACT_3_DU, [IMPERFECT_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1616],
    } listed {}, true, None),
    // IMPERFECT_ACT_3_PL, from IMPERFECT_ACT_1_SG.
    relation!(IMPERFECT_ACT_3_PL, [IMPERFECT_ACT_1_SG], [("~", "~"), ("~", "~σαν"), ("~", "~σᾰν"), ("~δη", "~σᾰν"), ("~ην", "~εσᾰν"), ("~ην", "~ᾰσᾰν"), ("~υν", "~σᾰν"), ("~ᾰ", "~σᾰν"), ("~ῡν", "~ῠσᾰν")], rules {
        "" => [0 1521, 8 35, 5 26, 4 16, 7 6, 1 3, 6 3, 2 2, 3 2],
        "η" => [1 3, 2 2, 3 2],
        "ν" => [0 1521, 8 35, 5 26, 4 16, 6 3],
        "ην" => [5 26, 4 16],
        "θην" => [4 6],
        "την" => [5 21],
        "ῑην" => [4 8],
        "ον" => [0 991],
        "υν" => [0 419, 6 3],
        "δουν" => [0 10, 6 3],
        "ων" => [0 111],
        "ῡν" => [8 35],
        "ᾰ" => [7 6],
    } listed {
        2 => [
            "ἐνη",
        ],
        4 => [
            "ἱην",
        ],
        6 => [
            "προυδῐδουν", "ἀντᾰπεδῐδουν", "ἐδῐδουν",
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
    relation!(IMPERFECT_MID_1_PL, [IMPERFECT_ACT_3_PL], [("~ν", "~μεθᾰ"), ("~σᾰν", "~μεθᾰ")], rules {
        "" => [0 1387, 1 79],
        "ον" => [0 909],
        "υν" => [0 383],
        "ων" => [0 95],
        "ᾰν" => [1 79],
    } listed {}, false, None),
    // IMPERFECT_MID_2_SG, from IMPERFECT_ACT_3_PL.
    relation!(IMPERFECT_MID_2_SG, [IMPERFECT_ACT_3_PL], [("~ν", "~"), ("~ν", "~υ"), ("~ᾰν", "~ο")], rules {
        "" => [1 909, 0 478, 2 79],
        "ον" => [1 909],
        "υν" => [0 383],
        "ων" => [0 95],
        "ᾰν" => [2 79],
    } listed {}, true, None),
    // IMPERFECT_MID_2_DU, from IND_MID_2_DU.
    relation!(IMPERFECT_MID_2_DU, [IND_MID_2_DU], [("~", "~"), ("~", "ε~"), ("~", "υ~"), ("~", "ἐ‹~"), ("~", "ἑ~"), ("~αινεισθον", "~ῃνεισθον"), ("~αιρεισθον", "~ῃρεισθον"), ("~αιρεσθον", "~ῃρεσθον"), ("~αιτεισθον", "~ῃτεισθον"), ("~αλῡεσθον", "~ελῡεσθον"), ("~γκεισθον", "~νεκεισθον"), ("~γκινδῡνευεσθον", "~νεκινδῡνευεσθον"), ("~ερχεσθον", "~ηρχεσθον"), ("~ιστᾰσθον", "~ῑστᾰσθον"), ("~λκεσθον", "~ιλκεσθον"), ("~μφερεσθον", "~νεφερεσθον"), ("~οικεισθον", "~ῳκεισθον"), ("~οικοδομεισθον", "~ῳκοδομεισθον"), ("~οικῐζεσθον", "~ῳκῐζεσθον"), ("~ομνῠσθον", "~ωμνῠσθον"), ("~ορᾱσθον", "~ωρᾱσθον"), ("~πεσθον", "~ιπεσθον"), ("~ργᾰζεσθον", "~ιργᾰζεσθον"), ("~ρεσθον", "~ιρεσθον"), ("~φερεσθον", "~εφερεσθον"), ("~χεσθον", "~ιχεσθον"), ("~ᾰβαινεσθον", "~εβαινεσθον"), ("~ᾰγεσθον", "~ηγεσθον"), ("~ᾰδῐκεισθον", "~ηδῐκεισθον"), ("~ᾰεσθον", "ἐ~ᾱσθον"), ("~ᾰκᾰλεισθον", "~εκᾰλεισθον"), ("~ᾰλαμβᾰνεσθον", "~ελαμβᾰνεσθον"), ("~ᾰλλᾰσσεσθον", "~ηλλᾰσσεσθον"), ("~ᾰλᾰμβᾰνεσθον", "~ελᾰμβᾰνεσθον"), ("~ᾰλῡεσθον", "~ελῡεσθον"), ("~ᾰπτεσθον", "~ηπτεσθον"), ("~ᾰσκευᾰζεσθον", "~εσκευᾰζεσθον"), ("~ᾰστρεφεσθον", "~εστρεφεσθον"), ("~ῐσσεσθον", "ἐ~ισσεσθον"), ("~ῐστᾰσθον", "~ῑστᾰσθον"), ("~ῐτῐθεσθον", "~ετῐθεσθον"), ("δια~", "διε~"), ("δῐα~", "δῐε~"), ("δῐᾰ~", "δῐε~"), ("δῐᾰ~", "δῐη~"), ("ε~", "η~"), ("λᾰ~", "ἐλα~"), ("ἀ~", "ἡ~"), ("ἀνα~", "ἀνε~"), ("ἀνε~", "ἀνη~"), ("ἀνᾰ~", "ἀνε~"), ("ἀνᾰ~", "ἀνη~"), ("ἀπα~", "ἀπη~"), ("ἀπε~", "ἀπη~"), ("ἀπο~", "ἀπε~"), ("ἀπᾰ~", "ἀπη~"), ("ἀφῐ~", "ἀφῑ~"), ("ἐ~", "εἰ~"), ("ἐ~", "ἠ~"), ("ἐκ~", "ἐκε~"), ("ἐν~", "ἐνε~"), ("ἐξε~", "ἐξη~"), ("ἐξο~", "ἐξω~"), ("ἐξᾰ~", "ἐξη~"), ("ἐξῐ~", "ἐξῑ~"), ("ἐπε~", "ἐπη~"), ("ἐπι~", "ἐπε~"), ("ἐπο~", "ἐπω~"), ("ἐπᾰ~", "ἐπη~"), ("ἐπῐ~", "ἐπε~"), ("ἐφο~", "ἐφω~"), ("ἑπῐ~", "ἑπε~"), ("ὑπο~", "ὑπε~"), ("ὑπᾰ~", "ὑπη~")], rules {
        "" => [3 1059, 0 126, 58 32, 43 13, 6 8, 25 8, 39 8, 54 8, 63 8, 1 7, 16 7, 12 6, 27 6, 55 6, 66 6, 69 6, 72 6, 7 5, 17 5, 18 5, 52 5, 61 5, 68 5, 41 4, 44 4, 51 4, 53 4, 8 3, 14 3, 21 3, 22 3, 24 3, 26 3, 29 3, 33 3, 50 3, 60 3, 62 3, 65 3, 67 3, 70 3, 73 3, 2 2, 4 2, 5 2, 9 2, 10 2, 11 2, 13 2, 15 2, 19 2, 20 2, 23 2, 28 2, 30 2, 31 2, 32 2, 34 2, 35 2, 36 2, 37 2, 38 2, 40 2, 42 2, 45 2, 46 2, 47 2, 48 2, 49 2, 56 2, 57 2, 59 2, 64 2, 71 2],
        "ᾰγεσθον" => [27 6, 51 1, 55 1, 63 1, 68 1],
        "ζεσθον" => [3 197, 0 12, 58 7, 18 5, 22 3, 72 3, 36 2, 44 2, 63 2, 1 1, 2 1, 41 1, 43 1, 48 1, 61 1, 62 1, 66 1, 67 1],
        "κῐζεσθον" => [3 7, 18 5, 62 1, 63 1],
        "ῐθεσθον" => [40 2, 69 1],
        "ηκεσθον" => [0 5, 3 1],
        "λκεσθον" => [14 3, 3 1],
        "ινεσθον" => [3 30, 0 6, 1 4, 26 3, 43 1, 58 1],
        "βᾰνεσθον" => [33 3, 31 2, 3 1, 54 1, 69 1, 72 1],
        "πεσθον" => [3 13, 0 5, 21 3, 43 1, 58 1],
        "ρεσθον" => [3 23, 7 5, 24 3, 0 2, 15 2, 23 2, 43 1, 49 1, 51 1, 57 1, 58 1, 66 1, 72 1],
        "σεσθον" => [3 41, 32 2, 38 2, 4 1, 55 1, 73 1],
        "ευεσθον" => [3 66, 0 3, 11 2, 1 1, 42 1, 71 1],
        "φεσθον" => [3 12, 37 2, 58 1],
        "χεσθον" => [3 17, 25 8, 12 6, 0 4, 65 2, 49 1, 50 1, 52 1, 53 1, 58 1, 61 1, 63 1, 68 1, 73 1],
        "εχεσθον" => [25 8, 3 3, 0 1],
        "ᾰεσθον" => [3 4, 29 3, 0 1],
        "ῑεσθον" => [0 7, 3 5],
        "ῡεσθον" => [3 14, 0 3, 9 2, 34 2, 54 2, 43 1, 63 1, 71 1],
        "κεισθον" => [3 13, 16 7, 10 2, 28 2, 0 1, 42 1, 44 1],
        "ικεισθον" => [16 7],
        "μεισθον" => [3 21, 17 5, 0 2, 58 1, 65 1, 70 1],
        "ινεισθον" => [5 2],
        "ρεισθον" => [3 24, 6 8, 0 3, 46 2, 4 1, 43 1, 66 1],
        "ιρεισθον" => [6 8, 3 1, 66 1],
        "τεισθον" => [3 24, 0 5, 8 3],
        "ᾰσθον" => [3 9, 39 8, 0 4, 13 2, 56 1, 58 1, 64 1],
        "ορᾱσθον" => [20 2, 0 1, 70 1],
        "μνῠσθον" => [19 2, 3 1],
    } listed {
        20 => [
            "κᾰθορᾱσθον",
        ],
        69 => [
            "ἐπῐσκεπτεσθον",
        ],
        72 => [
            "ὑποκορῐζεσθον",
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
    relation!(FUTURE_IND_ACT_1_SG, [AORIST_SUBJ_ACT_1_SG], [("~", "~"), ("~", "~σω"), ("~αρω", "~ᾰρω"), ("~γᾰγω", "~ξω"), ("~ελω", "~αιρησω"), ("~ενεγκω", "~οισω"), ("~εσω", "~ησω"), ("~εσω", "~ω"), ("~ηνω", "~ᾰνω"), ("~ησω", "~ᾱσεω"), ("~θω", "~σω"), ("~ιλω", "~λω"), ("~ινω", "~νω"), ("~ιπω", "~ρω"), ("~ιρω", "~ρω"), ("~κυσω", "~ξω"), ("~κω", "~σω"), ("~οσω", "~ω"), ("~σχω", "~εξω"), ("~σω", "~θησω"), ("~σω", "~ω"), ("~τᾰσχω", "~θεξω"), ("~ω", "~ησω"), ("~ᾰξω", "~αξω"), ("~ᾰσω", "~ω"), ("~ᾱνω", "~ανω"), ("~ᾱνω", "~ᾰνω"), ("~ῐκησω", "~ιῐησω"), ("~ῐπω", "~ειψω"), ("~ῐσω", "~ιω"), ("~ῑνω", "~ῐνω"), ("~ῡνω", "~ῠνω"), ("ἐ~", "~")], rules {
        "" => [0 967, 20 119, 22 23, 31 17, 5 10, 3 8, 7 8, 14 8, 11 7, 26 7, 1 6, 8 6, 13 6, 24 6, 4 5, 16 5, 25 5, 9 4, 12 4, 6 3, 28 3, 32 3, 2 2, 10 2, 15 2, 17 2, 18 2, 19 2, 21 2, 23 2, 27 2, 29 2, 30 2],
        "γω" => [3 8],
        "δω" => [1 4, 22 1],
        "θω" => [22 4, 10 2],
        "κω" => [5 10, 16 5],
        "γκω" => [5 10],
        "ηκω" => [16 5],
        "λω" => [0 8, 11 7, 4 5],
        "ελω" => [4 5, 0 3],
        "ιλω" => [11 7],
        "νω" => [31 17, 0 14, 26 7, 8 6, 25 5, 12 4, 22 3, 1 2, 30 2],
        "ανω" => [0 4],
        "γνω" => [1 2],
        "ηνω" => [8 6],
        "ινω" => [12 4],
        "ᾱνω" => [26 7, 25 5],
        "ῑνω" => [30 2],
        "ῡνω" => [31 17, 0 4],
        "ξω" => [0 124, 23 2, 22 1, 32 1],
        "πω" => [13 6, 28 3, 22 1],
        "ιπω" => [13 6],
        "ρω" => [14 8, 0 5, 22 4, 2 2],
        "ιρω" => [14 8],
        "υρω" => [22 3],
        "σω" => [0 739, 20 119, 7 8, 24 6, 9 4, 6 3, 15 2, 17 2, 19 2, 27 2, 29 2, 32 2],
        "εσω" => [0 19, 7 8, 6 3, 20 1],
        "ησω" => [0 368, 9 4, 27 2, 20 1, 32 1],
        "ῐκησω" => [0 2, 27 2],
        "τησω" => [0 53, 9 4],
        "λισω" => [20 3],
        "οσω" => [0 2, 17 2],
        "υσω" => [0 94, 15 2, 32 1],
        "κυσω" => [15 2],
        "ωσω" => [0 84, 19 2, 20 1],
        "ϊσω" => [20 3],
        "ᾰσω" => [0 77, 24 6, 20 1],
        "ῐσω" => [20 105, 0 11, 29 2],
        "ῡσω" => [0 32],
        "τω" => [22 6],
        "χω" => [18 2, 21 2],
        "ψω" => [0 72],
    } listed {
        7 => [
            "λεσω", "ὀλεσω",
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
    relation!(FUTURE_IND_MID_1_SG, [FUTURE_IND_ACT_1_PL], [("~εν", "~αι"), ("~ες", "~αι"), ("~μεν", "~υμαι"), ("~ῑψομεν", "~ῐφησομαι")], rules {
        "" => [0 1273, 1 4, 2 2, 3 2],
        "ῑψομεν" => [0 3, 3 2],
        "ς" => [1 4],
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
    relation!(FUTURE_IND_MID_2_SG, [FUTURE_OPT_ACT_1_SG], [("~εοιμῐ", "~ῃ"), ("~οιην", "~ει"), ("~οιμῐ", "~ει"), ("~οιμῐ", "~ῃ"), ("~ῑψοιμῐ", "~ῐφησῃ")], rules {
        "" => [3 1025, 1 246, 0 4, 2 2, 4 2],
        "ν" => [1 246],
        "ῐ" => [3 1025, 0 4, 2 2, 4 2],
        "εοιμῐ" => [0 4, 3 4],
        "ῑψοιμῐ" => [3 3, 4 2],
    } listed {}, true, None),
    // FUTURE_IND_MID_2_DU, from FUTURE_IND_ACT_2_DU.
    relation!(FUTURE_IND_MID_2_DU, [FUTURE_IND_ACT_2_DU], [("~τον", "~ισθον"), ("~τον", "~σθον"), ("~ῑψετον", "~ῐφησεσθον")], rules {
        "" => [1 1277, 0 2, 2 2],
        "ῑψετον" => [1 3, 2 2],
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
    relation!(FUTURE_IND_PASS_1_SG, [AORIST_SUBJ_PASS_1_PL], [("~ενεχθωμεν", "~οισθησομαι"), ("~εφθωμεν", "~απησομαι"), ("~θωμεν", "~ησομαι"), ("~θωμεν", "~σθησομαι"), ("~θωμεν", "~σομαι"), ("~ληθωμεν", "~εκλησομαι"), ("~σθωμεν", "~θησομαι"), ("~φθωμεν", "~πησομαι"), ("~ωμεν", "~ησησομαι"), ("~ωμεν", "~ησομαι"), ("~ᾰθωμεν", "~ησομαι"), ("~ῡνθωμεν", "~ῠνθησομαι"), ("ἐ~ωμεν", "~ησομαι")], rules {
        "" => [9 913, 2 8, 12 7, 10 6, 6 5, 8 5, 11 4, 0 3, 1 3, 5 3, 3 2, 4 2, 7 2],
        "ηθωμεν" => [9 285, 12 6, 5 3, 4 2, 3 1],
        "κληθωμεν" => [9 5, 5 3],
        "νθωμεν" => [9 16, 11 4, 2 1],
        "σθωμεν" => [9 262, 6 5, 8 1],
        "ησθωμεν" => [9 9, 6 4],
        "φθωμεν" => [9 48, 2 6, 1 3, 7 2],
        "εχθωμεν" => [9 5, 0 3],
        "ᾰθωμεν" => [9 8, 10 6],
        "λωμεν" => [8 2, 9 2],
    } listed {
        0 => [
            "ἐξενεχθωμεν",
        ],
        7 => [
            "ἐπῐσκεφθωμεν",
        ],
        11 => [
            "πλᾰτῡνθωμεν",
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
    relation!(FUTURE_OPT_MID_1_SG, [FUTURE_OPT_ACT_1_PL], [("~εν", "~ην"), ("~ες", "~ᾱν"), ("~ῑψοιμεν", "~ῐφησοιμην")], rules {
        "" => [0 1275, 1 4, 2 2],
        "ν" => [0 1275, 2 2],
        "ῑψοιμεν" => [0 3, 2 2],
        "ς" => [1 4],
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
    relation!(FUTURE_OPT_MID_3_DU, [FUTURE_OPT_MID_1_SG], [("~μην", "~σθην"), ("~μᾱν", "~σθᾱν")], rules {
        "" => [0 1532, 1 4],
        "ην" => [0 1532],
        "ᾱν" => [1 4],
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
    relation!(AORIST_IND_ACT_1_SG, [AORIST_IND_ACT_3_PL], [("~", "~"), ("~εσᾰν", "~ηκᾰ"), ("~ν", "~"), ("~οσᾰν", "~ωκᾰ"), ("~σᾰν", "~ν")], rules {
        "" => [2 1402, 0 143, 4 17, 1 2, 3 2],
        "ον" => [0 143],
        "ᾰν" => [2 1402, 4 17, 1 2, 3 2],
        "εσᾰν" => [2 34, 1 2],
        "βησᾰν" => [4 5, 2 4],
        "οσᾰν" => [2 5, 3 2],
        "ωσᾰν" => [2 101, 4 6],
        "γνωσᾰν" => [4 4],
    } listed {
        1 => [
            "ἐθεσᾰν", "ἐπενεθεσᾰν",
        ],
        3 => [
            "ἀντᾰπεδοσᾰν", "ἐδοσᾰν",
        ],
        4 => [
            "εἰσᾰνεβησᾰν", "κᾰτεβησᾰν", "πᾰρεβησᾰν", "ἀμφεστησᾰν", "ἐπεξεβησᾰν", "ἐτλησᾰν",
            "ἑᾱλωσᾰν",
        ],
    }, true, None),
    // AORIST_IND_ACT_1_DU, from AORIST_IND_ACT_1_PL. Few or no words have it: changed as AORIST_IND_ACT_2_PL is into AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_1_DU, [AORIST_IND_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1570],
    } listed {}, true, Some((AORIST_IND_ACT_2_PL, AORIST_IND_ACT_2_DU))),
    // AORIST_IND_ACT_1_PL, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_1_PL, [AORIST_IND_ACT_1_SG], [("~", "~μεν"), ("~ηκᾰ", "~εμεν"), ("~ν", "~μεν"), ("~ωκᾰ", "~ομεν")], rules {
        "" => [0 1402, 2 160, 1 2, 3 2],
        "ν" => [2 160],
        "ᾰ" => [0 1402, 1 2, 3 2],
        "κᾰ" => [0 24, 1 2, 3 2],
        "ωκᾰ" => [3 2],
        "σᾰ" => [0 1017],
    } listed {
        1 => [
            "ἐθηκᾰ", "ἐπενεθηκᾰ",
        ],
        3 => [
            "ἀντᾰπεδωκᾰ", "ἐδωκᾰ",
        ],
    }, true, None),
    // AORIST_IND_ACT_2_SG, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_2_SG, [AORIST_IND_ACT_1_SG], [("~", "~ς"), ("~ν", "~ς"), ("~ον", "~ες")], rules {
        "" => [0 1407, 2 143, 1 17],
        "ν" => [2 143, 1 17],
        "ην" => [1 9],
        "ον" => [2 143],
        "ων" => [1 6],
        "ᾰ" => [0 1407],
    } listed {}, true, None),
    // AORIST_IND_ACT_2_DU, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_2_DU, [AORIST_IND_ACT_1_SG], [("~", "~τον"), ("~ηκᾰ", "~ετον"), ("~ν", "~τον"), ("~ον", "~ετον"), ("~ωκᾰ", "~οτον")], rules {
        "" => [0 1402, 3 143, 2 17, 1 2, 4 2],
        "ν" => [3 143, 2 17],
        "ην" => [2 9],
        "ον" => [3 143],
        "ων" => [2 6],
        "ᾰ" => [0 1402, 1 2, 4 2],
        "κᾰ" => [0 24, 1 2, 4 2],
        "ωκᾰ" => [4 2],
        "σᾰ" => [0 1017],
    } listed {
        1 => [
            "ἐθηκᾰ", "ἐπενεθηκᾰ",
        ],
        4 => [
            "ἀντᾰπεδωκᾰ", "ἐδωκᾰ",
        ],
    }, true, None),
    // AORIST_IND_ACT_2_PL, from AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_2_PL, [AORIST_IND_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1570],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_SG, from AORIST_IND_ACT_1_SG.
    relation!(AORIST_IND_ACT_3_SG, [AORIST_IND_ACT_1_SG], [("~ν", "~"), ("~ον", "~ε"), ("~ᾰ", "~ε")], rules {
        "" => [2 1407, 1 143, 0 17],
        "ν" => [1 143, 0 17],
        "ην" => [0 9],
        "ον" => [1 143],
        "ων" => [0 6],
        "ᾰ" => [2 1407],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_DU, from AORIST_IND_ACT_2_DU.
    relation!(AORIST_IND_ACT_3_DU, [AORIST_IND_ACT_2_DU], [("~ον", "~ην")], rules {
        "" => [0 1570],
    } listed {}, true, None),
    // AORIST_IND_ACT_3_PL, from IMPERFECT_ACT_3_SG.
    relation!(AORIST_IND_ACT_3_PL, [IMPERFECT_ACT_3_SG], [("~", "~σᾰν"), ("~αζε", "~ᾰσᾰν"), ("~αινε", "~ηνᾰν"), ("~αινε", "~ησᾰν"), ("~αινε", "~ᾱνᾰν"), ("~αμβᾰνε", "~ᾰβον"), ("~αυνε", "~ᾰσᾰν"), ("~βε", "~ψᾰν"), ("~γε", "~ξᾰν"), ("~γνῡ", "~ξᾰν"), ("~γχᾰνε", "~χον"), ("~δε", "~σᾰν"), ("~ε", "~αγον"), ("~ε", "~ησᾰν"), ("~ε", "~σᾰν"), ("~ε", "~υσᾰν"), ("~ε", "~ᾰγον"), ("~ε", "~ᾰν"), ("~ε", "~ῠσᾰν"), ("~εε", "~ησᾰν"), ("~ει", "~ησᾰν"), ("~ει", "ἐ~ησᾰν"), ("~ειπε", "~ῐπον"), ("~ευγε", "~ῠγον"), ("~εφερε", "~ηνεγκᾰν"), ("~ζε", "~γξᾰν"), ("~ζε", "~ξᾰν"), ("~ζε", "~σᾰν"), ("~θε", "~σᾰν"), ("~θει", "~σᾰν"), ("~θῑστη", "~τεστησᾰν"), ("~ι", "~σᾰν"), ("~ι", "~υσᾰν"), ("~ι", "~ᾰν"), ("~ιγνωσκε", "~νωσᾰν"), ("~ιε", "~υσᾰν"), ("~ιζε", "~ῐσᾰν"), ("~ινε", "~νᾰν"), ("~ιχε", "~σχον"), ("~κε", "~ξᾰν"), ("~κε", "~ᾰν"), ("~λε", "~ον"), ("~λεγε", "~ιπον"), ("~λλε", "~ιλᾰν"), ("~μβᾰνε", "~βον"), ("~με", "~ιμᾰν"), ("~νε", "~ινᾰν"), ("~νε", "~ον"), ("~νε", "~σᾰν"), ("~νθᾰνε", "~θον"), ("~ννῡ", "~σᾰν"), ("~νῡ", "~οσᾰν"), ("~νῡ", "~σᾰν"), ("~ου", "~ωσᾰν"), ("~πε", "~ψᾰν"), ("~πτε", "~ψᾰν"), ("~σε", "~ᾰν"), ("~σκε", "~ξᾰν"), ("~σσε", "~ξον"), ("~σσε", "~ξᾰν"), ("~τρεχε", "~θρεξᾰν"), ("~ττε", "~ξᾰν"), ("~τῐθει", "~θηκᾰν"), ("~υ", "~σᾰν"), ("~υγχᾰνε", "~ῠχον"), ("~φε", "~ψᾰν"), ("~χε", "~ξᾰν"), ("~ᾰε", "~ησᾰν"), ("~ᾰλλε", "~ηλᾰν"), ("~ᾰνε", "~ησᾰν"), ("~ᾰνε", "~ον"), ("~ᾱ", "~ασᾰν"), ("~ᾱ", "~ησᾰν"), ("~ᾱ", "~ᾰσᾰν"), ("~ῃρε", "~ηρᾰν"), ("~ῃρει", "~ειλον"), ("~ῐδου", "~οσᾰν"), ("~ῑει", "~ηκᾰν"), ("~ῑστη", "~εστησᾰν"), ("~ῠε", "~ῡσᾰν"), ("~ῠνε", "~ῡνᾰν"), ("~ῡε", "~ῠσᾰν"), ("~ῳζε", "~ωσᾰν"), ("ε~ινε", "ἐ~νᾰν")], rules {
        "" => [20 273, 27 208, 14 135, 53 77, 72 60, 17 44, 55 35, 59 34, 8 26, 0 21, 31 21, 26 19, 13 16, 39 15, 54 15, 66 15, 2 12, 4 11, 9 11, 65 11, 44 9, 50 9, 79 9, 24 8, 75 8, 77 8, 28 7, 38 7, 43 7, 11 6, 16 6, 19 6, 32 6, 68 6, 78 6, 3 5, 7 5, 30 5, 56 5, 73 5, 74 5, 80 5, 1 4, 47 4, 60 4, 62 4, 82 4, 5 3, 15 3, 22 3, 25 3, 29 3, 33 3, 36 3, 41 3, 52 3, 61 3, 70 3, 76 3, 81 3, 6 2, 10 2, 12 2, 18 2, 21 2, 23 2, 34 2, 35 2, 37 2, 40 2, 42 2, 45 2, 46 2, 48 2, 49 2, 51 2, 57 2, 58 2, 63 2, 64 2, 67 2, 69 2, 71 2, 83 2],
        "ε" => [27 208, 14 135, 17 44, 55 35, 59 34, 8 26, 26 19, 13 16, 39 15, 54 15, 66 15, 2 12, 4 11, 65 11, 44 9, 79 9, 24 8, 28 7, 38 7, 43 7, 11 6, 16 6, 19 6, 68 6, 3 5, 7 5, 56 5, 74 5, 80 5, 1 4, 47 4, 60 4, 82 4, 5 3, 15 3, 22 3, 25 3, 36 3, 41 3, 61 3, 70 3, 81 3, 6 2, 10 2, 12 2, 18 2, 23 2, 34 2, 35 2, 37 2, 40 2, 42 2, 45 2, 46 2, 48 2, 49 2, 57 2, 58 2, 64 2, 67 2, 69 2, 83 2, 0 1],
        "βε" => [7 5],
        "γε" => [8 26, 16 6, 12 2, 23 2, 42 2],
        "ηγε" => [16 5, 8 4, 12 2],
        "υγε" => [23 2],
        "δε" => [11 6, 13 2, 0 1],
        "εε" => [19 6, 14 2, 15 1, 17 1],
        "ζε" => [27 208, 26 19, 1 4, 82 4, 25 3, 36 3, 13 2],
        "αζε" => [1 4, 27 2],
        "ιζε" => [27 11, 36 3],
        "λᾰζε" => [27 3, 25 2],
        "ῐζε" => [27 113, 26 4],
        "ῳζε" => [82 4],
        "θε" => [28 7],
        "ιε" => [14 7, 35 2],
        "κε" => [39 15, 15 2, 18 2, 34 2, 40 2, 57 2, 13 1],
        "ηκε" => [39 6],
        "λκε" => [15 2, 18 2],
        "λε" => [13 7, 43 7, 68 6, 41 3],
        "ελλε" => [43 7, 13 1],
        "ᾰλλε" => [68 6, 41 1],
        "με" => [45 2],
        "νε" => [17 29, 2 12, 4 11, 44 9, 3 5, 80 5, 47 4, 5 3, 70 3, 6 2, 10 2, 37 2, 46 2, 48 2, 49 2, 64 2, 69 2, 83 2],
        "ενε" => [46 2],
        "ινε" => [2 12, 4 11, 3 5, 17 5, 37 2, 83 2],
        "βαινε" => [3 5, 17 1],
        "ραινε" => [4 7, 37 1],
        "εινε" => [17 4],
        "μνε" => [47 3],
        "υνε" => [6 2],
        "ᾰνε" => [44 9, 5 3, 70 3, 10 2, 49 2, 64 2, 69 2, 48 1],
        "βᾰνε" => [44 9, 5 3],
        "ῠνε" => [80 5],
        "ῡνε" => [17 21, 48 1],
        "πε" => [54 15, 22 3],
        "ρε" => [17 11, 24 8, 74 5, 13 2, 14 1],
        "ερε" => [24 8],
        "ιρε" => [17 9, 13 1],
        "ῃρε" => [74 5],
        "σε" => [59 34, 56 5, 58 2],
        "τε" => [55 35, 61 3],
        "πτε" => [55 35],
        "ττε" => [61 3],
        "υε" => [14 90],
        "φε" => [65 11],
        "χε" => [66 15, 38 7, 60 4, 17 2],
        "εχε" => [60 4],
        "ιχε" => [38 7, 66 2],
        "ᾰε" => [67 2],
        "ῑε" => [14 5],
        "ῠε" => [79 9, 14 3],
        "ῡε" => [14 24, 81 3],
        "η" => [0 8, 78 6, 30 5],
        "τη" => [78 6, 30 5],
        "ι" => [20 273, 31 21, 75 8, 77 8, 32 6, 62 4, 29 3, 33 3, 21 2],
        "γει" => [20 37],
        "θει" => [20 12, 62 4, 29 3, 21 1],
        "ωθει" => [29 3],
        "ῐθει" => [62 4],
        "λει" => [20 18, 31 11, 32 3, 33 1],
        "πλει" => [32 3],
        "ᾰλει" => [31 9, 20 1],
        "ρει" => [20 38, 75 8, 32 1],
        "ῃρει" => [75 8],
        "ῑει" => [77 8],
        "υ" => [53 77, 76 3, 63 2],
        "δου" => [76 3, 53 2],
        "ᾱ" => [72 60, 0 12, 73 5, 71 2],
        "λᾱ" => [73 3, 72 2, 71 1],
        "μᾱ" => [72 9],
        "νᾱ" => [72 10],
        "ρᾱ" => [0 6, 72 2],
        "τᾱ" => [72 10],
        "ῡ" => [9 11, 50 9, 52 3, 51 2],
        "γνῡ" => [9 11],
        "ννῡ" => [50 9],
    } listed {
        23 => [
            "ὑπεξεφευγε",
        ],
        76 => [
            "προυδῐδου", "ἀντᾰπεδῐδου", "ἐδῐδου",
        ],
    }, false, None),
    // AORIST_IND_MID_1_SG, from AORIST_IND_ACT_1_PL.
    relation!(AORIST_IND_MID_1_SG, [AORIST_IND_ACT_1_PL], [("~εν", "~ην"), ("~ημεν", "~ᾰμην"), ("~μεν", "~σᾰμην")], rules {
        "" => [0 1377, 2 5, 1 3],
        "ημεν" => [1 3, 2 3],
        "ᾰμεν" => [0 1266],
    } listed {
        1 => [
            "ἀμφεστημεν", "ἀπᾰνεστημεν",
        ],
        2 => [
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
    relation!(AORIST_IND_MID_2_SG, [AORIST_IND_MID_1_SG], [("~εμην", "~ου"), ("~μην", "~υ"), ("~ᾰμην", "~ω")], rules {
        "" => [2 1388, 1 135, 0 4],
        "εμην" => [0 4],
        "ομην" => [1 135],
        "ᾰμην" => [2 1388],
    } listed {}, true, None),
    // AORIST_IND_MID_2_DU, from AORIST_IND_MID_1_SG.
    relation!(AORIST_IND_MID_2_DU, [AORIST_IND_MID_1_SG], [("~μην", "~σθον"), ("~ομην", "~εσθον")], rules {
        "" => [0 1399, 1 130],
        "ομην" => [1 130, 0 5],
        "δομην" => [1 9, 0 5],
        "ᾰμην" => [0 1389],
    } listed {
        0 => [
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
    relation!(AORIST_IND_PASS_1_SG, [IMPERFECT_ACT_3_SG], [("~", "~θην"), ("~αινε", "~ᾰθην"), ("~αινε", "~ᾰνθην"), ("~αινε", "~ᾱνθην"), ("~αλλε", "~ληθην"), ("~αμβᾰνε", "~ηφθην"), ("~αυνε", "~ᾰθην"), ("~βε", "~φθην"), ("~γε", "~χθην"), ("~γνῡ", "~χθην"), ("~δε", "~σθην"), ("~ε", "~ηθην"), ("~ε", "~ην"), ("~ε", "~θην"), ("~ε", "~σθην"), ("~εε", "~ηθην"), ("~ει", "~ηθην"), ("~ει", "~ησθην"), ("~ει", "~ῠην"), ("~εινε", "~ᾰθην"), ("~ειρε", "~ᾰρην"), ("~εφε", "~ᾰφην"), ("~εφερε", "~ηνεχθην"), ("~ζε", "~σθην"), ("~ζε", "~χθην"), ("~ηγνῡ", "~ᾰγην"), ("~θε", "~σθην"), ("~θει", "~σθην"), ("~θῑστη", "~τεστᾰθην"), ("~ι", "~θην"), ("~ι", "~σθην"), ("~ι", "~υσθην"), ("~ιζε", "~ῐσθην"), ("~ινε", "~νθην"), ("~ιρε", "~ρθην"), ("~κε", "~θην"), ("~κε", "~χθην"), ("~λε", "~ην"), ("~λε", "~θην"), ("~ννῡ", "~σθην"), ("~νῡ", "~οσθην"), ("~ου", "~ωθην"), ("~πε", "~φθην"), ("~πτε", "~φην"), ("~πτε", "~φθην"), ("~σε", "~θην"), ("~σσε", "~χθην"), ("~τε", "~ην"), ("~ττε", "~χθην"), ("~υ", "~θην"), ("~ᾰζε", "~ασθην"), ("~ᾰλει", "~ληθην"), ("~ᾰμβᾰνε", "~ηφθην"), ("~ᾰνε", "~ηθην"), ("~ᾱ", "~ασθην"), ("~ᾱ", "~ηθην"), ("~ᾱ", "~ησθην"), ("~ᾱ", "~ᾰσθην"), ("~ῃρε", "~ηρθην"), ("~ῐδου", "~οθην"), ("~ῐθει", "~εθην"), ("~ῑνε", "~ῐθην"), ("~ῑστη", "~εστᾰθην"), ("~ῠε", "~ῡθην"), ("~ῠνε", "~ῡνθην"), ("~ῡε", "~ῠθην"), ("~ῡνε", "~ῠθην"), ("~ῡνε", "~ῠνθην"), ("~ῳζε", "~ωθην"), ("ε~αινε", "ἐ~ᾰνθην"), ("ε~ινε", "ἐ~νθην"), ("ἐ~ει", "~ηθην")], rules {
        "" => [16 223, 23 189, 13 86, 41 64, 55 38, 8 28, 46 28, 14 25, 44 21, 65 13, 42 12, 24 10, 29 10, 33 10, 0 9, 52 9, 51 8, 62 8, 11 7, 2 6, 22 6, 34 6, 39 6, 9 5, 15 5, 28 5, 30 5, 38 5, 54 5, 58 5, 71 5, 56 4, 63 4, 64 4, 67 4, 68 4, 10 3, 12 3, 17 3, 20 3, 25 3, 26 3, 27 3, 31 3, 35 3, 36 3, 40 3, 43 3, 47 3, 53 3, 57 3, 59 3, 1 2, 3 2, 4 2, 5 2, 6 2, 7 2, 18 2, 19 2, 21 2, 32 2, 37 2, 45 2, 48 2, 49 2, 50 2, 60 2, 61 2, 66 2, 69 2, 70 2],
        "ε" => [23 189, 13 86, 8 28, 46 28, 14 25, 44 21, 65 13, 42 12, 24 10, 33 10, 52 9, 11 7, 2 6, 22 6, 34 6, 15 5, 38 5, 58 5, 63 4, 64 4, 67 4, 68 4, 10 3, 12 3, 20 3, 26 3, 35 3, 36 3, 43 3, 47 3, 53 3, 1 2, 3 2, 4 2, 5 2, 6 2, 7 2, 19 2, 21 2, 32 2, 37 2, 45 2, 48 2, 50 2, 61 2, 66 2, 69 2, 70 2, 0 1],
        "βε" => [7 2],
        "γε" => [8 28, 12 1],
        "δε" => [10 3],
        "εε" => [15 5],
        "ζε" => [23 189, 24 10, 68 4, 32 2, 50 2],
        "ιζε" => [23 9, 32 2],
        "πᾰζε" => [23 3, 24 3],
        "ῐζε" => [23 109, 24 2],
        "στῐζε" => [24 2],
        "ῳζε" => [68 4],
        "θε" => [26 3],
        "ιε" => [14 7],
        "κε" => [35 3, 36 3, 11 1],
        "λε" => [38 5, 11 4, 4 2, 37 2],
        "ελλε" => [38 5],
        "νε" => [13 11, 33 10, 52 9, 2 6, 64 4, 67 4, 53 3, 1 2, 3 2, 5 2, 6 2, 19 2, 61 2, 66 2, 69 2, 70 2],
        "ινε" => [33 10, 2 6, 1 2, 3 2, 19 2, 69 2, 70 2],
        "υνε" => [6 2],
        "ᾰνε" => [52 9, 53 3, 5 2],
        "ῑνε" => [61 2],
        "ῠνε" => [64 4, 13 1],
        "ῡνε" => [13 9, 67 4, 66 2],
        "πε" => [42 12, 12 1],
        "ρε" => [22 6, 34 6, 58 5, 20 3],
        "ερε" => [22 6],
        "ιρε" => [34 6, 20 3],
        "ῃρε" => [58 5],
        "σε" => [46 28, 45 2],
        "τε" => [44 21, 43 3, 47 3, 48 2],
        "ττε" => [48 2],
        "υε" => [13 52, 14 13],
        "αυε" => [14 5],
        "ευε" => [13 50, 14 3],
        "ουε" => [14 5, 13 2],
        "φε" => [13 5, 21 2, 12 1],
        "χε" => [13 9],
        "ῠε" => [63 4, 13 2, 14 2],
        "ῡε" => [65 13, 13 6, 14 1],
        "η" => [62 8, 28 5, 0 1],
        "θῑστη" => [28 5],
        "ι" => [16 223, 29 10, 51 8, 30 5, 71 5, 17 3, 27 3, 31 3, 18 2, 60 2],
        "ᾰγει" => [17 2, 16 1],
        "θει" => [16 6, 27 3, 60 2],
        "ρκει" => [30 2, 16 1],
        "λει" => [16 14, 51 8, 31 2, 29 1, 30 1],
        "ᾰλει" => [51 8, 16 1],
        "ρρει" => [18 2],
        "ῃρει" => [29 3],
        "υ" => [41 64, 59 3, 49 2],
        "δου" => [59 3, 41 2],
        "ᾱ" => [55 38, 0 7, 54 5, 56 4, 57 3],
        "λᾱ" => [54 3, 55 2, 57 2],
        "μᾱ" => [55 7],
        "ρᾱ" => [0 4, 54 1, 55 1, 56 1],
        "τᾱ" => [55 7],
        "ῡ" => [39 6, 9 5, 25 3, 40 3],
        "γνῡ" => [9 5, 25 3],
        "μνῡ" => [40 3],
        "ννῡ" => [39 6],
    } listed {
        4 => [
            "διεβαλλε", "ἐνεβαλλε",
        ],
        36 => [
            "ἐπεκε", "ἐπλεκε", "ἐτηκε",
        ],
        37 => [
            "ἐτῐλλε",
        ],
        59 => [
            "προυδῐδου", "ἀντᾰπεδῐδου", "ἐδῐδου",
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
    relation!(AORIST_SUBJ_ACT_1_SG, [AORIST_SUBJ_MID_1_PL], [("~ησωμεθᾰ", "~ω"), ("~μεθᾰ", "~"), ("~ωμεθᾰ", "~εσω")], rules {
        "" => [1 1383, 0 3, 2 2],
        "βησωμεθᾰ" => [0 3, 1 3],
    } listed {
        2 => [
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
    relation!(AORIST_SUBJ_ACT_2_DU, [AORIST_SUBJ_ACT_2_SG], [("~ῃς", "~ητον"), ("~ῳς", "~ωτον"), ("ῃς~", "ητον~")], rules {
        "" => [0 1558, 1 10, 2 2],
        "ῃς" => [0 1558, 2 2],
        "ῳς" => [1 10],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_2_PL, from AORIST_SUBJ_ACT_2_DU.
    relation!(AORIST_SUBJ_ACT_2_PL, [AORIST_SUBJ_ACT_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1572],
    } listed {}, true, None),
    // AORIST_SUBJ_ACT_3_SG, from AORIST_SUBJ_ACT_2_SG.
    relation!(AORIST_SUBJ_ACT_3_SG, [AORIST_SUBJ_ACT_2_SG], [("~ς", "~")], rules {
        "" => [0 1572],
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
    relation!(AORIST_SUBJ_MID_1_PL, [IND_MID_2_SG], [("~αζῃ", "~ᾰσωμεθᾰ"), ("~αινῃ", "~ηνωμεθᾰ"), ("~αινῃ", "~ησωμεθᾰ"), ("~αινῃ", "~ᾰνωμεθᾰ"), ("~αινῃ", "~ᾱνωμεθᾰ"), ("~αιρει", "~ελωμεθᾰ"), ("~αιρῃ", "~ηρωμεθᾰ"), ("~αιρῃ", "~ᾰρωμεθᾰ"), ("~αμβᾰνῃ", "~ᾰβωμεθᾰ"), ("~αυνῃ", "~ᾰσωμεθᾰ"), ("~βῃ", "~ψωμεθᾰ"), ("~γνῠσαι", "~ξωμεθᾰ"), ("~γχᾰνῃ", "~χωμεθᾰ"), ("~γῃ", "~ξωμεθᾰ"), ("~δῃ", "~σωμεθᾰ"), ("~ει", "~ησωμεθᾰ"), ("~ειπῃ", "~ῐπωμεθᾰ"), ("~ευγῃ", "~ῠγωμεθᾰ"), ("~εχῃ", "~σχωμεθᾰ"), ("~εχῃ", "~ᾰσχωμεθᾰ"), ("~εῃ", "~ησωμεθᾰ"), ("~ζῃ", "~γξωμεθᾰ"), ("~ζῃ", "~ξωμεθᾰ"), ("~ζῃ", "~σωμεθᾰ"), ("~θει", "~σωμεθᾰ"), ("~θῃ", "~σωμεθᾰ"), ("~θῐστᾰσαι", "~τᾰστησωμεθᾰ"), ("~ι", "~σωμεθᾰ"), ("~ιζῃ", "~ῐσωμεθᾰ"), ("~ινῃ", "~νωμεθᾰ"), ("~ιρῃ", "~ρωμεθᾰ"), ("~ιῃ", "~υσωμεθᾰ"), ("~κῃ", "~ξωμεθᾰ"), ("~κῃ", "~ωμεθᾰ"), ("~λλῃ", "~ιλωμεθᾰ"), ("~λῃ", "~ωμεθᾰ"), ("~λῠσαι", "~ωμεθᾰ"), ("~μβᾰνῃ", "~βωμεθᾰ"), ("~μφερῃ", "~νενεγκωμεθᾰ"), ("~μῃ", "~ιμωμεθᾰ"), ("~νει", "~ωμεθᾰ"), ("~νεπῃ", "~σπωμεθᾰ"), ("~νθᾰνῃ", "~θωμεθᾰ"), ("~ννῠσαι", "~σωμεθᾰ"), ("~νῃ", "~σωμεθᾰ"), ("~νῃ", "~ωμεθᾰ"), ("~νῠσαι", "~οσωμεθᾰ"), ("~νῠσαι", "~σωμεθᾰ"), ("~οι", "~ωσωμεθᾰ"), ("~οπει", "~εψωμεθᾰ"), ("~ορᾳ", "~ῐδωμεθᾰ"), ("~πτῃ", "~ψωμεθᾰ"), ("~πῃ", "~ψωμεθᾰ"), ("~ρχῃ", "~λθωμεθᾰ"), ("~σσῃ", "~ξωμεθᾰ"), ("~σῃ", "~ωμεθᾰ"), ("~τει", "~σωμεθᾰ"), ("~ττῃ", "~ξωμεθᾰ"), ("~τῐθεσαι", "~θηκωμεθᾰ"), ("~τῐθεσαι", "~θωμεθᾰ"), ("~υγχᾰνῃ", "~ῠχωμεθᾰ"), ("~φερῃ", "~ενεγκωμεθᾰ"), ("~φῃ", "~ψωμεθᾰ"), ("~χῃ", "~ξωμεθᾰ"), ("~ᾰλλῃ", "~ηλωμεθᾰ"), ("~ᾰνῃ", "~ωμεθᾰ"), ("~ᾰῃ", "~ησωμεθᾰ"), ("~ᾰῃ", "~ᾱσωμεθᾰ"), ("~ᾳ", "~ασωμεθᾰ"), ("~ᾳ", "~ησωμεθᾰ"), ("~ᾳ", "~ᾰσωμεθᾰ"), ("~ᾳ", "~ᾱσωμεθᾰ"), ("~ῃ", "~εσωμεθᾰ"), ("~ῃ", "~ησωμεθᾰ"), ("~ῃ", "~σωμεθᾰ"), ("~ῃ", "~υσωμεθᾰ"), ("~ῃ", "~ωμεθᾰ"), ("~ῃ", "~ᾰγωμεθᾰ"), ("~ῐγνῃ", "~ενωμεθᾰ"), ("~ῐδοσαι", "~ωμεθᾰ"), ("~ῐσκῃ", "~ωμεθᾰ"), ("~ῐστᾰσαι", "~στησωμεθᾰ"), ("~ῐστᾰσαι", "~ᾰστησωμεθᾰ"), ("~ῑβῃ", "~ιψωμεθᾰ"), ("~ῑεσαι", "~ωμεθᾰ"), ("~ῠνῃ", "~ῡνωμεθᾰ"), ("~ῠῃ", "~ῡσωμεθᾰ"), ("~ῡῃ", "~ῠσωμεθᾰ"), ("~ῳζῃ", "~ωσωμεθᾰ"), ("πῐμ~ᾰσαι", "~ησωμεθᾰ"), ("τ~φῃ", "θ~ψωμεθᾰ"), ("ἀ~σσῃ", "~ξωμεθᾰ")], rules {
        "" => [15 261, 23 218, 74 136, 48 80, 69 60, 76 52, 54 38, 51 37, 13 27, 27 21, 63 18, 73 18, 22 16, 52 16, 32 15, 4 13, 71 13, 1 12, 43 11, 62 11, 14 10, 37 10, 86 10, 11 9, 77 9, 5 8, 25 8, 55 8, 34 7, 35 7, 64 7, 29 6, 66 6, 70 6, 0 5, 58 5, 85 5, 2 4, 10 4, 20 4, 45 4, 61 4, 75 4, 78 4, 84 4, 88 4, 8 3, 16 3, 18 3, 19 3, 24 3, 26 3, 30 3, 33 3, 40 3, 42 3, 44 3, 47 3, 49 3, 57 3, 65 3, 72 3, 79 3, 80 3, 87 3, 3 2, 6 2, 7 2, 9 2, 12 2, 17 2, 21 2, 28 2, 31 2, 36 2, 38 2, 39 2, 41 2, 46 2, 50 2, 53 2, 56 2, 59 2, 60 2, 67 2, 68 2, 81 2, 82 2, 83 2, 89 2, 90 2, 91 2],
        "ι" => [15 261, 48 80, 27 21, 43 11, 11 9, 5 8, 58 5, 84 4, 24 3, 26 3, 40 3, 47 3, 49 3, 79 3, 36 2, 46 2, 56 2, 59 2, 81 2, 82 2, 89 2],
        "αι" => [43 11, 11 9, 58 5, 84 4, 26 3, 47 3, 79 3, 36 2, 46 2, 59 2, 81 2, 82 2, 89 2],
        "εσαι" => [58 5, 84 4, 59 2],
        "οσαι" => [79 3],
        "ᾰσαι" => [26 3, 81 2, 82 2, 89 2],
        "ῠσαι" => [43 11, 11 9, 47 3, 36 2, 46 2],
        "γνῠσαι" => [11 9],
        "ννῠσαι" => [43 11],
        "ει" => [15 261, 27 19, 5 8, 24 3, 40 3, 49 3, 56 2],
        "γει" => [15 35],
        "θει" => [15 12, 24 3],
        "λει" => [15 19, 27 11],
        "ᾰλει" => [27 9, 15 1],
        "κνει" => [40 3],
        "πει" => [15 7, 49 3],
        "ρει" => [15 31, 5 8],
        "ιρει" => [5 8, 15 2],
        "ᾰτει" => [15 4, 56 2],
        "οι" => [48 80, 27 2],
        "ᾳ" => [69 60, 71 13, 70 6, 50 2, 68 2],
        "λᾳ" => [70 4, 69 3, 68 1],
        "μᾳ" => [69 9],
        "νᾳ" => [69 11],
        "ρᾳ" => [71 5, 50 2, 69 2],
        "τᾳ" => [69 9],
        "ῃ" => [23 218, 74 136, 76 52, 54 38, 51 37, 13 27, 63 18, 73 18, 22 16, 52 16, 32 15, 4 13, 1 12, 62 11, 14 10, 37 10, 86 10, 77 9, 25 8, 55 8, 34 7, 35 7, 64 7, 29 6, 66 6, 0 5, 85 5, 2 4, 10 4, 20 4, 45 4, 61 4, 75 4, 78 4, 88 4, 8 3, 16 3, 18 3, 19 3, 30 3, 33 3, 42 3, 44 3, 57 3, 65 3, 72 3, 80 3, 87 3, 3 2, 6 2, 7 2, 9 2, 12 2, 17 2, 21 2, 28 2, 31 2, 38 2, 39 2, 41 2, 53 2, 60 2, 67 2, 83 2, 90 2, 91 2],
        "βῃ" => [10 4, 83 2],
        "γῃ" => [13 27, 77 9, 17 2],
        "εγῃ" => [13 10],
        "ᾰγῃ" => [77 8, 13 2],
        "δῃ" => [14 10, 73 2, 72 1],
        "εῃ" => [20 4, 76 3, 74 2, 75 2],
        "ζῃ" => [23 218, 22 16, 0 5, 88 4, 21 2, 28 2, 76 2, 73 1],
        "αζῃ" => [0 5, 23 1],
        "ιζῃ" => [23 9, 28 2],
        "πᾰζῃ" => [22 4, 23 4],
        "ῐζῃ" => [23 121, 22 6],
        "ῳζῃ" => [88 4],
        "θῃ" => [25 8],
        "ιῃ" => [74 7, 31 2],
        "κῃ" => [32 15, 33 3, 80 3, 75 2, 73 1],
        "σκῃ" => [33 3, 80 3, 73 1],
        "λῃ" => [34 7, 35 7, 64 7, 73 6],
        "ιλῃ" => [73 3],
        "ελλῃ" => [34 7, 73 1],
        "ᾰλλῃ" => [64 7, 35 3],
        "μῃ" => [39 2, 73 1],
        "νῃ" => [76 31, 4 13, 1 12, 37 10, 29 6, 85 5, 2 4, 45 4, 78 4, 8 3, 42 3, 44 3, 65 3, 3 2, 9 2, 12 2, 60 2],
        "γνῃ" => [78 4],
        "ινῃ" => [4 13, 1 12, 29 6, 76 5, 2 4, 3 2],
        "ραινῃ" => [4 7, 29 1],
        "εινῃ" => [76 4],
        "μνῃ" => [45 3],
        "υνῃ" => [9 2],
        "ᾰνῃ" => [37 10, 8 3, 42 3, 65 3, 12 2, 60 2, 44 1],
        "βᾰνῃ" => [37 10, 8 3],
        "νθᾰνῃ" => [42 3],
        "ῑνῃ" => [76 5],
        "ῠνῃ" => [85 5],
        "ῡνῃ" => [76 20, 44 1],
        "ξῃ" => [73 2, 76 1],
        "πῃ" => [52 16, 16 3, 41 2],
        "ιπῃ" => [16 3, 52 1],
        "ρῃ" => [76 15, 61 4, 30 3, 6 2, 7 2, 38 2, 73 2, 74 1],
        "ερῃ" => [61 4, 38 2, 76 2],
        "αιρῃ" => [6 2, 7 2, 30 2],
        "χρῃ" => [73 2],
        "σῃ" => [54 38, 55 8, 91 2],
        "τῃ" => [51 37, 57 3, 73 1],
        "ττῃ" => [57 3],
        "υῃ" => [74 86],
        "φῃ" => [62 11, 90 2],
        "χῃ" => [63 18, 18 3, 19 3, 53 2, 72 2],
        "εχῃ" => [18 3, 19 3, 63 1],
        "ᾰχῃ" => [72 2],
        "ᾰῃ" => [66 6, 67 2],
        "ῑῃ" => [74 4],
        "ῠῃ" => [86 10, 74 5],
        "ῡῃ" => [74 27, 87 3],
    } listed {
        17 => [
            "ὑπεκφευγῃ",
        ],
        27 => [
            "ἀροι",
        ],
        53 => [
            "δῐερχῃ", "πᾰρερχῃ",
        ],
        59 => [
            "ἐπεντῐθεσαι",
        ],
        67 => [
            "θεᾰῃ", "ἀᾰῃ",
        ],
        70 => [
            "ἀντῐᾳ",
        ],
        73 => [
            "κελῃ", "οἰῃ",
        ],
        75 => [
            "πνεῃ", "ἐκρεῃ",
        ],
        76 => [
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
    relation!(AORIST_SUBJ_MID_2_DU, [AORIST_SUBJ_MID_1_PL], [("~μεθᾰ", "~σθον"), ("~ωμεθᾰ", "~ησθον"), ("ωμε~ᾰ", "ησ~ον")], rules {
        "" => [1 1521, 0 5, 2 2],
        "δωμεθᾰ" => [1 9, 0 5],
    } listed {
        0 => [
            "δωμεθᾰ", "προδωμεθᾰ", "πᾰρᾰδωμεθᾰ", "ἀντᾰποδωμεθᾰ",
        ],
        2 => [
            "ωμεθᾰ",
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
    relation!(AORIST_SUBJ_PASS_3_SG, [IND_MID_2_SG], [("~", "~"), ("~αι", "~θῃ"), ("~αινῃ", "~ᾰθῃ"), ("~αινῃ", "~ᾰνθῃ"), ("~αινῃ", "~ᾱνθῃ"), ("~αιρῃ", "~ᾰρθῃ"), ("~αλλῃ", "~ληθῃ"), ("~αμβᾰνῃ", "~ηφθῃ"), ("~αυνῃ", "~ᾰθῃ"), ("~βῃ", "~φθῃ"), ("~γνῠσαι", "~χθῃ"), ("~γῃ", "~χθῃ"), ("~δῃ", "~σθῃ"), ("~ει", "~ηθῃ"), ("~ει", "~ησθῃ"), ("~ει", "ἐ‹~ηθῃ"), ("~εινῃ", "~ᾰθῃ"), ("~ειρῃ", "~ᾰρῃ"), ("~εφῃ", "~ᾰφῃ"), ("~εῃ", "~ηθῃ"), ("~εῃ", "~ῠθῃ"), ("~εῃ", "~ῠῃ"), ("~ζῃ", "~σθῃ"), ("~ζῃ", "~χθῃ"), ("~ηγνῠσαι", "~ᾰγῃ"), ("~θει", "~σθῃ"), ("~θῃ", "~σθῃ"), ("~θῐστᾰσαι", "~τᾰστᾰθῃ"), ("~ι", "~θῃ"), ("~ι", "~σθῃ"), ("~ιζῃ", "~ῐσθῃ"), ("~ινῃ", "~νθῃ"), ("~ιρῃ", "~ρθῃ"), ("~κῃ", "~θῃ"), ("~κῃ", "~χθῃ"), ("~λῃ", "~θῃ"), ("~λῃ", "~ῃ"), ("~μφερῃ", "~νενεχθῃ"), ("~νιστᾰσαι", "~στᾰθῃ"), ("~ννῠσαι", "~σθῃ"), ("~νῠσαι", "~οσθῃ"), ("~οι", "~ωθῃ"), ("~πτῃ", "~φθῃ"), ("~πτῃ", "~φῃ"), ("~πῃ", "~φθῃ"), ("~ρᾳ", "~φθῃ"), ("~σσῃ", "~χθῃ"), ("~σῃ", "~θῃ"), ("~ττῃ", "~χθῃ"), ("~τῃ", "~ῃ"), ("~ᾰζῃ", "~ασθῃ"), ("~ᾰλει", "~ληθῃ"), ("~ᾰμβᾰνῃ", "~ηφθῃ"), ("~ᾰνῃ", "~ηθῃ"), ("~ᾰῃ", "~ηθῃ"), ("~ᾰῃ", "~ησθῃ"), ("~ᾳ", "~ασθῃ"), ("~ᾳ", "~ηθῃ"), ("~ᾳ", "~ησθῃ"), ("~ᾳ", "~ᾰσθῃ"), ("~ᾳ", "~ᾱθῃ"), ("~ῃ", "~ηθῃ"), ("~ῃ", "~ησθῃ"), ("~ῃ", "~θῃ"), ("~ῃ", "~σθῃ"), ("~ῃ", "~υσθῃ"), ("~ῐγνῃ", "~ενηθῃ"), ("~ῐδοσαι", "~οθῃ"), ("~ῐθεσαι", "~εθῃ"), ("~ῐσκῃ", "~εθῃ"), ("~ῑνῃ", "~ῐθῃ"), ("~ῠνῃ", "~ῡνθῃ"), ("~ῠῃ", "~ῡθῃ"), ("~ῡνῃ", "~ῠθῃ"), ("~ῡνῃ", "~ῠνθῃ"), ("~ῡῃ", "~ῠθῃ"), ("~ῳζῃ", "~ωθῃ"), ("κρᾰ~ῃ", "κρα~θῃ"), ("πῐμ~ᾰσαι", "~ησθῃ"), ("ἀ~σσῃ", "~χθῃ")], rules {
        "" => [13 230, 22 203, 63 91, 41 72, 57 40, 46 31, 11 28, 64 27, 42 26, 75 16, 31 13, 23 12, 28 12, 44 12, 61 11, 3 10, 52 10, 39 8, 51 8, 60 7, 10 6, 15 6, 19 6, 32 6, 0 5, 35 5, 56 5, 5 4, 9 4, 12 4, 26 4, 29 4, 34 4, 54 4, 70 4, 71 4, 72 4, 74 4, 76 4, 14 3, 24 3, 25 3, 27 3, 33 3, 40 3, 43 3, 47 3, 49 3, 50 3, 53 3, 58 3, 59 3, 66 3, 68 3, 69 3, 1 2, 2 2, 4 2, 6 2, 7 2, 8 2, 16 2, 17 2, 18 2, 20 2, 21 2, 30 2, 36 2, 37 2, 38 2, 45 2, 48 2, 55 2, 62 2, 65 2, 67 2, 73 2, 77 2, 78 2, 79 2],
        "ι" => [13 230, 41 72, 28 12, 39 8, 51 8, 10 6, 15 6, 29 4, 14 3, 24 3, 25 3, 27 3, 40 3, 68 3, 1 2, 38 2, 67 2, 78 2],
        "αι" => [39 8, 10 6, 24 3, 27 3, 40 3, 68 3, 1 2, 38 2, 67 2, 78 2],
        "εσαι" => [68 3],
        "ᾰσαι" => [27 3, 1 2, 38 2, 78 2],
        "ῠσαι" => [39 8, 10 6, 24 3, 40 3],
        "γνῠσαι" => [10 6, 24 3],
        "ννῠσαι" => [39 8],
        "ει" => [13 230, 28 10, 51 8, 15 6, 29 4, 14 3, 25 3],
        "ᾰγει" => [14 2, 13 1],
        "θει" => [13 6, 25 3],
        "ρκει" => [29 2, 13 1],
        "λει" => [13 14, 51 8, 28 1, 29 1],
        "ᾰλει" => [51 8, 13 1],
        "ιρει" => [28 3, 13 2],
        "οι" => [41 72, 28 2],
        "ᾳ" => [57 40, 60 7, 56 5, 58 3, 59 3, 45 2],
        "λᾳ" => [56 3, 57 3, 59 2],
        "νᾳ" => [57 7],
        "ρᾳ" => [60 4, 45 2, 56 1, 57 1, 58 1],
        "τᾳ" => [57 8],
        "ῃ" => [22 203, 63 91, 46 31, 11 28, 64 27, 42 26, 75 16, 31 13, 23 12, 44 12, 61 11, 3 10, 52 10, 19 6, 32 6, 0 5, 35 5, 5 4, 9 4, 12 4, 26 4, 34 4, 54 4, 70 4, 71 4, 72 4, 74 4, 76 4, 33 3, 43 3, 47 3, 49 3, 50 3, 53 3, 66 3, 69 3, 2 2, 4 2, 6 2, 7 2, 8 2, 16 2, 17 2, 18 2, 20 2, 21 2, 30 2, 36 2, 37 2, 48 2, 55 2, 62 2, 65 2, 73 2, 77 2, 79 2],
        "βῃ" => [9 4],
        "γῃ" => [11 28, 0 2],
        "δῃ" => [12 4],
        "εῃ" => [19 6, 20 2, 21 2, 64 2, 65 2],
        "ζῃ" => [22 203, 23 12, 76 4, 50 3, 30 2, 62 1],
        "ιζῃ" => [22 10, 30 2],
        "πᾰζῃ" => [23 4, 22 3],
        "ῐζῃ" => [22 115, 23 3],
        "στῐζῃ" => [23 2],
        "ῳζῃ" => [76 4],
        "θῃ" => [26 4],
        "ιῃ" => [64 7],
        "κῃ" => [34 4, 33 3, 69 3, 61 1],
        "λῃ" => [35 5, 61 5, 6 2, 36 2],
        "ελλῃ" => [35 5],
        "νῃ" => [31 13, 63 11, 3 10, 52 10, 70 4, 71 4, 74 4, 53 3, 66 3, 2 2, 4 2, 7 2, 8 2, 16 2, 73 2, 77 1],
        "γνῃ" => [66 3],
        "ινῃ" => [31 13, 3 10, 2 2, 4 2, 16 2],
        "υνῃ" => [8 2],
        "ᾰνῃ" => [52 10, 53 3, 7 2],
        "ῑνῃ" => [70 4],
        "ῠνῃ" => [71 4, 63 1],
        "ῡνῃ" => [63 9, 74 4, 73 2, 77 1],
        "πῃ" => [44 12, 0 1],
        "ρῃ" => [32 6, 5 4, 17 2, 37 2, 63 2, 62 1],
        "αιρῃ" => [5 4],
        "ειρῃ" => [32 6, 17 2],
        "σῃ" => [46 31, 47 3, 79 2],
        "τῃ" => [42 26, 43 3, 49 3, 48 2],
        "ττῃ" => [48 2],
        "υῃ" => [63 52, 64 12, 77 1],
        "αυῃ" => [64 4],
        "ουῃ" => [64 5, 63 2],
        "φῃ" => [63 6, 18 2, 0 1],
        "χῃ" => [63 10],
        "ψῃ" => [61 2],
        "ᾰῃ" => [54 4, 55 2],
        "ῠῃ" => [72 4, 64 3, 63 2, 0 1],
        "ῡῃ" => [75 16, 63 7, 64 1],
    } listed {
        6 => [
            "διαβαλλῃ", "ἐμβαλλῃ",
        ],
        20 => [
            "δῐᾰχεῃ",
        ],
        21 => [
            "ἐκρεῃ", "ῥεῃ",
        ],
        28 => [
            "ἀροι",
        ],
        36 => [
            "τῐλλῃ",
        ],
        55 => [
            "κνᾰῃ", "τρῠγᾰῃ",
        ],
        58 => [
            "καταχρᾳ",
        ],
        62 => [
            "χρῃ",
        ],
        67 => [
            "προδῐδοσαι", "ἀντᾰποδῐδοσαι",
        ],
        78 => [
            "πῐμπλᾰσαι", "πῐμπρᾰσαι",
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
    relation!(AORIST_OPT_ACT_1_SG, [AORIST_OPT_ACT_1_PL], [("~εν", "~ῐ"), ("~μεν", "~ην")], rules {
        "" => [0 1542, 1 30],
        "αιμεν" => [0 1400, 1 10],
        "βαιμεν" => [1 5, 0 1],
        "ταιμεν" => [1 2, 0 1],
        "ειμεν" => [1 8],
        "οιμεν" => [0 142, 1 11],
        "γνοιμεν" => [1 4],
    } listed {
        1 => [
            "βῐοιμεν", "δοιμεν", "εἱμεν", "ξῠσταιμεν", "προδοιμεν", "πᾰρᾰδοιμεν", "τλαιμεν",
            "ἀμφιστησαιμεν", "ἀντᾰποδοιμεν", "ἀπᾰνᾰσταιμεν", "ἁλοιμεν",
        ],
    }, true, None),
    // AORIST_OPT_ACT_1_DU, from AORIST_OPT_ACT_1_PL. Few or no words have it: changed as AORIST_OPT_ACT_2_PL is into AORIST_OPT_ACT_2_DU.
    relation!(AORIST_OPT_ACT_1_DU, [AORIST_OPT_ACT_1_PL], [("~ε", "~ον")], rules {
        "" => [0 1574],
    } listed {}, true, Some((AORIST_OPT_ACT_2_PL, AORIST_OPT_ACT_2_DU))),
    // AORIST_OPT_ACT_1_PL, from AORIST_SUBJ_ACT_3_SG.
    relation!(AORIST_OPT_ACT_1_PL, [AORIST_SUBJ_ACT_3_SG], [("~ῃ", "~αιμεν"), ("~ῃ", "~ειμεν"), ("~ῃ", "~οιμεν"), ("~ῳ", "~οιμεν"), ("ῃ~", "αιμεν~")], rules {
        "" => [0 1405, 2 143, 3 10, 1 9, 4 2],
        "ῃ" => [0 1405, 2 143, 1 9, 4 2],
        "βῃ" => [2 13, 0 6],
        "γῃ" => [2 17],
        "δῃ" => [2 12],
        "θῃ" => [2 24, 1 4, 0 3],
        "λθῃ" => [2 15],
        "λῃ" => [0 18, 2 13],
        "ελῃ" => [2 8],
        "ηλῃ" => [0 8],
        "μῃ" => [0 4, 2 4],
        "ῠνῃ" => [1 2, 0 1],
        "ξῃ" => [0 155, 2 2],
        "πῃ" => [2 17],
        "σῃ" => [0 1018, 2 2],
        "τῃ" => [2 4, 0 3],
        "χῃ" => [2 17],
        "ψῃ" => [0 79],
        "ῳ" => [3 10],
    } listed {
        0 => [
            "ἀπελευθερωθῃ",
        ],
        1 => [
            "θῃ", "ἐκθῃ",
        ],
        2 => [
            "βλαστῃ", "δᾰκῃ", "θᾰνῃ", "τεκῃ", "τᾰφῃ", "ἐξενεγκῃ",
        ],
    }, true, None),
    // AORIST_OPT_ACT_2_SG, from AORIST_OPT_ACT_3_SG.
    relation!(AORIST_OPT_ACT_2_SG, [AORIST_OPT_ACT_3_SG], [("~", "~ς"), ("~ε", "~ᾰς")], rules {
        "" => [1 1399, 0 174],
        "ε" => [1 1399, 0 1],
        "η" => [0 31],
        "ι" => [0 142],
        "οι" => [0 142],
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
    relation!(AORIST_OPT_ACT_3_SG, [AORIST_SUBJ_ACT_3_SG], [("~ῃ", "~αιη"), ("~ῃ", "~ειε"), ("~ῃ", "~ειη"), ("~ῃ", "~οι"), ("~ῳ", "~οιη"), ("ῃ~", "ειε~")], rules {
        "" => [1 1398, 3 142, 4 10, 0 9, 2 8, 5 2],
        "ῃ" => [1 1398, 3 142, 0 9, 2 8, 5 2],
        "βῃ" => [3 13, 0 5, 1 1],
        "γῃ" => [3 17],
        "δῃ" => [3 12],
        "θῃ" => [3 24, 2 4, 1 3],
        "λθῃ" => [3 15],
        "λῃ" => [1 17, 3 13, 0 1],
        "ελῃ" => [3 8],
        "ηλῃ" => [1 8],
        "μῃ" => [1 4, 3 4],
        "νῃ" => [1 74, 3 4, 2 3],
        "ξῃ" => [1 155, 3 2],
        "πῃ" => [3 17],
        "σῃ" => [1 1018, 3 2, 0 1],
        "τῃ" => [3 4, 0 2, 1 1],
        "χῃ" => [3 16],
        "ψῃ" => [1 79],
        "ῳ" => [4 10],
    } listed {
        0 => [
            "εἰσᾰνᾰβῃ", "ξῠστῃ", "τλῃ", "ἀμφιστησῃ", "ἀπᾰνᾰστῃ",
        ],
        1 => [
            "ἀπελευθερωθῃ",
        ],
        2 => [
            "θῃ", "ξῠνῃ", "σῠνῃ", "ἀφῃ", "ἐκθῃ", "ἐπενθῃ", "ἐπᾰνῃ",
        ],
        3 => [
            "δᾰκῃ", "θᾰνῃ", "τεκῃ", "τᾰφῃ", "ἐξενεγκῃ",
        ],
    }, true, None),
    // AORIST_OPT_ACT_3_DU, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_ACT_3_DU, [AORIST_OPT_ACT_1_PL], [("~μεν", "~την")], rules {
        "" => [0 1574],
    } listed {}, true, None),
    // AORIST_OPT_ACT_3_PL, from AORIST_OPT_ACT_2_SG.
    relation!(AORIST_OPT_ACT_3_PL, [AORIST_OPT_ACT_2_SG], [("~ης", "~εν"), ("~ς", "~εν"), ("~ς", "~ν")], rules {
        "" => [2 1400, 1 142, 0 30],
        "ης" => [0 30],
        "ις" => [1 142],
        "ᾰς" => [2 1399],
    } listed {}, true, None),
    // AORIST_OPT_MID_1_SG, from AORIST_OPT_ACT_1_PL.
    relation!(AORIST_OPT_MID_1_SG, [AORIST_OPT_ACT_1_PL], [("~αιμεν", "~ησαιμην"), ("~εν", "~ην"), ("~εσαιμεν", "~οιμην")], rules {
        "" => [1 1383, 0 2, 2 2],
        "βαιμεν" => [0 2, 1 1],
    } listed {
        2 => [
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
    relation!(AORIST_IMPERATIVE_ACT_2_SG, [AORIST_OPT_ACT_3_SG], [("~αιη", "~ηθῐ"), ("~ειε", "~ον"), ("~ιη", "~ς"), ("~ιψειε", "~ῑψον"), ("~οι", "~ε"), ("~οι", "~ες"), ("~οιη", "~ωθῐ"), ("~υξειε", "~ῡξον"), ("ειε~", "ον~")], rules {
        "" => [1 1386, 4 134, 2 13, 0 9, 6 6, 5 4, 3 2, 7 2, 8 2],
        "ε" => [1 1386, 3 2, 7 2, 8 2],
        "υξειε" => [1 3, 7 2],
        "σειε" => [1 1015],
        "ιψειε" => [1 5, 3 2],
        "η" => [2 13, 0 9, 6 6],
        "αιη" => [0 9],
        "ειη" => [2 9],
        "οιη" => [6 6, 2 4],
        "ι" => [4 134, 5 4],
        "χοι" => [4 12, 5 4],
    } listed {
        2 => [
            "δοιη", "προδοιη", "πᾰρᾰδοιη", "ἀντᾰποδοιη",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_ACT_2_DU, from AORIST_SUBJ_ACT_3_SG.
    relation!(AORIST_IMPERATIVE_ACT_2_DU, [AORIST_SUBJ_ACT_3_SG], [("~ῃ", "~ετον"), ("~ῃ", "~ητον"), ("~ῃ", "~ᾰτον"), ("~ῳ", "~οτον"), ("~ῳ", "~ωτον"), ("ῃ~", "ᾰτον~")], rules {
        "" => [2 1396, 0 152, 1 9, 4 6, 3 4, 5 2],
        "ῃ" => [2 1396, 0 152, 1 9, 5 2],
        "βῃ" => [0 13, 1 5, 2 1],
        "γῃ" => [0 17],
        "δῃ" => [0 12],
        "θῃ" => [0 28, 2 3],
        "λῃ" => [2 17, 0 13, 1 1],
        "ελῃ" => [0 8],
        "ηλῃ" => [2 8],
        "μῃ" => [0 4, 2 4],
        "ᾰνῃ" => [0 4, 2 3],
        "ξῃ" => [2 155, 0 2],
        "πῃ" => [0 17],
        "σῃ" => [2 1017, 0 2, 1 1],
        "τῃ" => [0 4, 1 2, 2 1],
        "φῃ" => [0 3],
        "χῃ" => [0 17],
        "ψῃ" => [2 79],
        "ῳ" => [4 6, 3 4],
        "δῳ" => [3 4],
    } listed {
        0 => [
            "δᾰκῃ", "θᾰνῃ", "τεκῃ", "ἐξενεγκῃ", "ἐπᾰνῃ",
        ],
        1 => [
            "εἰσᾰνᾰβῃ", "ξῠστῃ", "τλῃ", "ἀμφιστησῃ", "ἀπᾰνᾰστῃ",
        ],
        2 => [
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
    relation!(AORIST_IMPERATIVE_ACT_3_PL, [AORIST_SUBJ_ACT_1_SG], [("~", "ᾰντ~ν"), ("~ω", "~εντων"), ("~ω", "~οντων"), ("~ω", "~ᾰντων")], rules {
        "" => [3 1406, 2 153, 1 9, 0 2],
        "βω" => [2 13, 3 6],
        "γω" => [2 17],
        "δω" => [2 16],
        "θω" => [2 24, 1 4, 3 3],
        "λθω" => [2 15],
        "λω" => [3 18, 2 14],
        "ελω" => [2 8],
        "ηλω" => [3 8],
        "μω" => [2 4, 3 4],
        "γνω" => [2 4],
        "ῠνω" => [1 2, 3 1],
        "ξω" => [3 155, 2 2],
        "πω" => [2 17],
        "σω" => [3 1019, 2 2],
        "τω" => [2 4, 3 3],
        "χω" => [2 17],
        "ψω" => [3 79],
    } listed {
        1 => [
            "θω", "ξῠνω", "προω", "σῠνω", "ἀφω", "ἐκθω", "ἐπενθω", "ἐπᾰνω",
        ],
        2 => [
            "βλαστω", "βῐω", "δᾰκω", "θᾰνω", "τεκω", "τᾰφω", "ἁλω", "ἐξενεγκω",
        ],
        3 => [
            "εἰσᾰνᾰβω", "ἀπελευθερωθω",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_SG, from PARTICIPLE_AOR_ACT.
    relation!(AORIST_IMPERATIVE_MID_2_SG, [PARTICIPLE_AOR_ACT], [("~εις", "~ου"), ("~εσᾱς", "~ου"), ("~ιψᾱς", "~ῑψαι"), ("~ς", "~"), ("~υξᾱς", "~ῡξαι"), ("~ων", "~ου"), ("~ᾱς", "~αι"), ("~ᾱς", "~ησαι"), ("~ᾱς", "~ω"), ("ᾱς~", "αι~")], rules {
        "" => [6 1252, 5 103, 0 8, 3 4, 7 3, 8 3, 1 2, 2 2, 4 2, 9 2],
        "ν" => [5 103],
        "ων" => [5 103],
        "ς" => [6 1252, 0 8, 3 4, 7 3, 8 3, 1 2, 2 2, 4 2, 9 2],
        "ις" => [0 8],
        "υς" => [3 4],
        "βᾱς" => [7 3, 6 1],
        "ξᾱς" => [6 132, 4 2],
        "σᾱς" => [6 912, 1 2, 8 1],
        "λεσᾱς" => [6 12, 1 2],
        "τᾱς" => [8 2, 6 1],
        "ψᾱς" => [6 70, 2 2],
        "λιψᾱς" => [2 2],
    } listed {
        1 => [
            "λεσᾱς", "ὀλεσᾱς",
        ],
        8 => [
            "ξῠστᾱς", "ἀμφιστησᾱς", "ἀπᾰνᾰστᾱς",
        ],
    }, true, None),
    // AORIST_IMPERATIVE_MID_2_DU, from PARTICIPLE_AOR_MID.
    relation!(AORIST_IMPERATIVE_MID_2_DU, [PARTICIPLE_AOR_MID], [("~μενος", "~σθον"), ("~ομενος", "~εσθον")], rules {
        "" => [0 1398, 1 131],
        "ομενος" => [1 131, 0 5],
        "ᾰμενος" => [0 1383],
    } listed {
        0 => [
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
    relation!(AORIST_IMPERATIVE_PASS_2_SG, [AORIST_SUBJ_PASS_3_SG], [("~ῃ", "~ηθῐ"), ("~ῃ", "~ητῐ"), ("~ῠφθῃ", "~υφθητῐ")], rules {
        "" => [1 1150, 0 57, 2 2],
        "βῃ" => [0 2],
        "γῃ" => [0 9],
        "θῃ" => [1 1150, 0 12, 2 2],
        "εθῃ" => [1 14, 0 5],
        "ηθῃ" => [1 334],
        "οθῃ" => [0 4, 1 3],
        "σθῃ" => [1 318],
        "ῠφθῃ" => [1 5, 2 2],
        "λῃ" => [0 6],
        "νῃ" => [0 3],
        "πῃ" => [0 5],
        "ρῃ" => [0 5],
        "σῃ" => [0 2],
        "φῃ" => [0 9],
        "ῠῃ" => [0 4],
    } listed {
        0 => [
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
    relation!(PERFECT_IND_ACT_1_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ατησο", "~ᾰτηκᾰ"), ("~αψο", "~οφᾰ"), ("~εισο", "~ηκᾰ"), ("~ειψο", "~οιπᾰ"), ("~εμψο", "~ομφᾰ"), ("~ενησο", "~ονᾰ"), ("~εξο", "~οχᾰ"), ("~εσο", "~οχᾰ"), ("~εσο", "~ᾰ"), ("~ησο", "~εκᾰ"), ("~ησο", "~ᾰφᾰ"), ("~νσο", "~γκᾰ"), ("~ξο", "~γᾰ"), ("~ξο", "~κᾰ"), ("~ξο", "~χᾰ"), ("~οσο", "~ωκᾰ"), ("~σο", "~θᾰ"), ("~σο", "~κᾰ"), ("~σο", "~χᾰ"), ("~σο", "~ᾰ"), ("~ψο", "~γκᾰ"), ("~ψο", "~πᾰ"), ("~ψο", "~φᾰ"), ("~ᾰσο", "~ηκᾰ"), ("~ᾰψο", "~οφᾰ"), ("~ῠσο", "~υφᾰ"), ("~ῠσο", "~ῡκᾰ")], rules {
        "" => [17 749, 14 35, 22 27, 5 14, 6 10, 12 5, 13 5, 11 4, 1 3, 15 3, 18 3, 0 2, 2 2, 3 2, 4 2, 7 2, 8 2, 9 2, 10 2, 16 2, 19 2, 20 2, 21 2, 23 2, 24 2, 25 2, 26 2],
        "ξο" => [14 35, 6 10, 12 5, 13 5],
        "εξο" => [6 10, 13 1, 14 1],
        "σο" => [17 749, 5 14, 11 4, 15 3, 18 3, 0 2, 2 2, 7 2, 8 2, 9 2, 10 2, 16 2, 19 2, 23 2, 25 2, 26 2],
        "εσο" => [17 7, 7 2, 8 2],
        "νησο" => [17 41, 5 14, 9 2, 18 2, 10 1],
        "ενησο" => [5 14, 17 1],
        "ονησο" => [17 18],
        "τησο" => [17 30, 0 2],
        "ισο" => [17 25, 2 2],
        "νσο" => [11 4, 19 1],
        "οσο" => [15 3, 17 3],
        "υσο" => [17 64],
        "ωσο" => [17 77],
        "βᾰσο" => [23 2, 17 1],
        "ῐσο" => [17 107],
        "ῠσο" => [17 21, 25 2, 26 2, 18 1],
        "ψο" => [22 27, 1 3, 3 2, 4 2, 20 2, 21 2, 24 2],
        "αψο" => [1 3],
        "ληψο" => [22 11],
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
            "λελησο",
        ],
        12 => [
            "ἐμπεπηξο",
        ],
        13 => [
            "πεπῐεξο", "ἐξενηνειξο", "ἡβηξο",
        ],
        15 => [
            "δεδοσο", "ἀντᾰποδεδοσο",
        ],
        16 => [
            "λελησο", "λελᾰσο",
        ],
        18 => [
            "ξῠνησο", "σῠνησο", "ὀρωρῠσο",
        ],
        19 => [
            "δῐᾰλελοιπσο", "κεκρᾰτῡνσο",
        ],
        20 => [
            "ὠξῠψο",
        ],
        25 => [
            "συγκεκρῠσο", "ἐκκεκρῠσο",
        ],
    }, true, None),
    // PERFECT_IND_ACT_1_DU, from PERFECT_IND_ACT_1_PL. Few or no words have it: changed as PERFECT_IND_ACT_3_PL is into PERFECT_IND_ACT_3_DU.
    relation!(PERFECT_IND_ACT_1_DU, [PERFECT_IND_ACT_1_PL], [("~ᾱσῐ", "~ᾰτον")], rules {
        "" => [0 1139],
    } listed {}, true, Some((PERFECT_IND_ACT_3_PL, PERFECT_IND_ACT_3_DU))),
    // PERFECT_IND_ACT_1_PL, from PERFECT_IND_ACT_2_DU.
    relation!(PERFECT_IND_ACT_1_PL, [PERFECT_IND_ACT_2_DU], [("~τον", "~μεν"), ("~ῠθᾰτον", "~υμεν")], rules {
        "" => [0 1137, 1 2],
        "ῠθᾰτον" => [0 9, 1 2],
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
    } listed {
        1 => [
            "ἐφθεγκται",
        ],
    }, true, None),
    // PERFECT_IND_MID_2_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ο", "~αι")], rules {
        "" => [0 1177],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_DU, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_2_DU, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~χθον"), ("~ο", "~θον"), ("~σο", "~θον"), ("~ψο", "~φθον")], rules {
        "" => [1 949, 0 106, 3 68, 2 55],
        "ξο" => [0 106],
        "σο" => [1 949, 2 55],
        "ησο" => [1 395],
        "λσο" => [2 11],
        "νσο" => [2 24],
        "ρσο" => [2 20],
        "υσο" => [1 83],
        "ωσο" => [1 94],
        "ᾰσο" => [1 104],
        "ῐσο" => [1 121],
        "ψο" => [3 68],
    } listed {}, true, None),
    // PERFECT_IND_MID_2_PL, from PERFECT_IND_MID_2_DU.
    relation!(PERFECT_IND_MID_2_PL, [PERFECT_IND_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 1179],
    } listed {}, true, None),
    // PERFECT_IND_MID_3_SG, from PERFECT_IMPERATIVE_MID_2_SG.
    relation!(PERFECT_IND_MID_3_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~κται"), ("~ο", "~ται"), ("~σο", "~ται"), ("~ψο", "~πται")], rules {
        "" => [2 730, 1 274, 0 106, 3 68],
        "ξο" => [0 106],
        "σο" => [2 730, 1 274],
        "ησο" => [2 389, 1 6],
        "πρησο" => [1 2],
        "λσο" => [2 11],
        "νσο" => [2 24],
        "ρσο" => [2 20],
        "υσο" => [2 72, 1 11],
        "ωσο" => [2 85, 1 9],
        "ϊσο" => [1 4],
        "ᾰσο" => [1 85, 2 19],
        "τᾰσο" => [2 10, 1 9],
        "ᾱσο" => [2 16],
        "ῐσο" => [1 116, 2 5],
        "κρῐσο" => [2 3],
        "ψο" => [3 68],
    } listed {
        1 => [
            "δεδοξασο", "δῐᾰλελοιπσο", "εὐηγγελισο", "κεκῠλῑσο", "μεμεθυσο", "πεπλησο", "πεπρησο",
            "περικεκλεισο", "τετισο", "ἐγνωσο", "ἐμπεπρησο", "ἐσχασο", "ἡρμοσο", "ᾐδεσο",
        ],
        2 => [
            "πεφᾰσο", "ἑστᾰσο",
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
    relation!(PERFECT_IND_MID_3_PL, [PERFECT_IMPERATIVE_MID_2_SG], [("~ξο", "~γᾰται"), ("~ξο", "~κᾰται"), ("~ξο", "~χᾰται"), ("~ο", "~ᾰται"), ("~σο", "~δᾰται"), ("~σο", "~ζᾰται"), ("~σο", "~θᾰται"), ("~σο", "~νται"), ("~σο", "~τᾰται"), ("~σο", "~ᾰται"), ("~ψο", "~βᾰται"), ("~ψο", "~πᾰται"), ("~ψο", "~φᾰται")], rules {
        "" => [7 675, 4 165, 3 94, 0 62, 9 54, 11 33, 2 32, 12 32, 1 12, 6 7, 5 4, 8 4, 10 3],
        "ξο" => [0 62, 2 32, 1 12],
        "λᾰξο" => [2 6, 1 1],
        "σο" => [7 675, 4 165, 3 94, 9 54, 6 7, 5 4, 8 4],
        "εσο" => [7 9, 3 8, 4 1],
        "ησο" => [7 389, 3 4, 4 1, 6 1],
        "ισο" => [7 17, 3 10, 4 3],
        "λσο" => [9 11],
        "νσο" => [9 23],
        "ρσο" => [9 20],
        "υσο" => [7 72, 3 9, 4 2],
        "ραυσο" => [3 3],
        "ωσο" => [7 85, 3 5, 6 4],
        "ᾰσο" => [4 56, 3 25, 7 19, 5 3, 6 1],
        "ρπᾰσο" => [5 3],
        "τᾰσο" => [7 10, 4 8, 3 1],
        "ῐᾰσο" => [4 11],
        "ᾱσο" => [7 16],
        "ῐσο" => [4 98, 3 17, 7 5, 5 1],
        "κρῐσο" => [7 3],
        "νῠσο" => [8 2],
        "ῡσο" => [7 19, 3 1],
        "ψο" => [11 33, 12 32, 10 3],
        "ληψο" => [12 9, 10 2],
    } listed {
        1 => [
            "δεδειξο", "δεδηξο", "πεπῐεξο", "τετεξο", "ἐξενηνειξο", "ἐσκῡλευξο", "ἡβηξο",
        ],
        2 => [
            "δεδοξο", "ἀπηυξο",
        ],
        3 => [
            "δεδοξασο", "εὐηγγελισο", "κεκρεμᾰσο", "κεκῠλῑσο", "κᾰτηνᾰγκᾰσο", "κᾰτῃκῐσο",
            "μεμεθυσο", "πεπλησο", "πεπρησο", "περικεκλεισο", "τετισο", "ἐγνωσο", "ἐστοχᾰσο",
            "ἐσχασο", "ἠρᾰσο", "ἡτοιμᾰσο", "ὑσο", "ᾐδεσο",
        ],
        4 => [
            "ἐμπεπρησο",
        ],
        5 => [
            "βᾰπτῐσο",
        ],
        6 => [
            "λελᾰσο",
        ],
        7 => [
            "πεφᾰσο",
        ],
        8 => [
            "δῐᾰλελοιπσο",
        ],
        10 => [
            "τετρῐψο",
        ],
        12 => [
            "νενῐψο", "ἀμφῐκεκᾰλῠψο", "ἀποκεκαλυψο",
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
    relation!(PERFECT_SUBJ_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ὦμεν")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ὦ", "~ᾖς")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω ἦτον")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ἦτε")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_SUBJ_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_SUBJ_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ὦ", "~ᾖ")], rules {
        "" => [0 1178],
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
    relation!(PERFECT_SUBJ_MID_3_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι ὦσῐ")], rules {
        "" => [0 1178],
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
    relation!(PERFECT_OPT_MID_1_SG, [PERFECT_SUBJ_MID_1_SG], [("~ὦ", "~εἴην")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_OPT_MID_1_DU, from PERFECT_OPT_MID_1_SG. Few or no words have it: changed as PERFECT_OPT_MID_2_SG is into PERFECT_OPT_MID_2_DU.
    relation!(PERFECT_OPT_MID_1_DU, [PERFECT_OPT_MID_1_SG], [("~ος εἴης", "~ω εἴητον")], rules {
        "" => [0 1178],
    } listed {}, true, Some((PERFECT_OPT_MID_2_SG, PERFECT_OPT_MID_2_DU))),
    // PERFECT_OPT_MID_1_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_1_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴημεν")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_SG, [PERFECT_SUBJ_MID_1_SG], [("~ὦ", "~εἴης")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἴητον")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_OPT_MID_2_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_2_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴητε")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_SG, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_SG, [PERFECT_SUBJ_MID_1_SG], [("~ὦ", "~εἴη")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_DU, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_DU, [PERFECT_SUBJ_MID_1_SG], [("~ος ὦ", "~ω εἰήτην")], rules {
        "" => [0 1178],
    } listed {}, true, None),
    // PERFECT_OPT_MID_3_PL, from PERFECT_SUBJ_MID_1_SG.
    relation!(PERFECT_OPT_MID_3_PL, [PERFECT_SUBJ_MID_1_SG], [("~ς ὦ", "~ι εἴησᾰν")], rules {
        "" => [0 1178],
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
    relation!(PERFECT_IMPERATIVE_MID_2_SG, [AORIST_IND_MID_2_SG], [("~γᾰγου", "~ξο"), ("~εβησω", "~ᾰβεβησο"), ("~εβουλευσω", "~ῐβεβουλευσο"), ("~εθηκω", "~ῐτεθεισο"), ("~ειλου", "~ῃρησο"), ("~ειρω", "~ᾰρσο"), ("~εκᾰλεσω", "~ᾰκεκλησο"), ("~ελῡσω", "~αλελῠσο"), ("~ελῡσω", "~ολελῠσο"), ("~ελῡσω", "~ᾰλελῠσο"), ("~εσω", "~ησο"), ("~εψω", "~ᾰψο"), ("~ηγειρω", "~εγηγερσο"), ("~ηκω", "~εισο"), ("~ηνεγκω", "~ενηνεξο"), ("~ηνεγκω", "~ενηνεσο"), ("~ησω", "~ᾰσο"), ("~ιλω", "~λσο"), ("~κου", "~ξο"), ("~λεξω", "~ιλεξο"), ("~λᾰβου", "~ιληψο"), ("~νεπολεμησω", "~μπεπολεμησο"), ("~ξω", "~σο"), ("~ου", "~ησο"), ("~που", "~ρησο"), ("~σω", "~ξο"), ("~ω", "~ο"), ("~ω", "~σο"), ("~ῡνω", "~ῠψο"), ("ἐ~ω", "~ο"), ("ἐ~ω", "βε~ο"), ("ἐ~ω", "γε~ο"), ("ἐ~ω", "δε~ο"), ("ἐ~ω", "κε~ο"), ("ἐ~ω", "λε~ο"), ("ἐ~ω", "με~ο"), ("ἐ~ω", "νε~ο"), ("ἐ~ω", "πε~ο"), ("ἐ~ω", "πε~σο"), ("ἐ~ω", "σε~ο"), ("ἐ~ω", "τε~ο"), ("ἐ~ᾱνω", "με~ᾰνσο"), ("ἐ~ᾱνω", "πε~ᾰνσο"), ("ἐ~ῑνω", "κε~ῐσο"), ("ἐ~ῡνω", "με~ῠνσο"), ("ἐ~ῡνω", "πε~ῠνσο"), ("ἐ~ῡσω", "κε~ῠσο"), ("ἐν~ω", "ἐμπ~ο"), ("ἠ~ω", "ἐλη~ο")], rules {
        "" => [26 355, 37 102, 33 85, 40 62, 34 51, 32 40, 35 27, 30 19, 36 12, 23 11, 27 10, 39 10, 31 8, 4 7, 20 7, 17 5, 22 5, 19 4, 29 4, 45 4, 0 3, 3 3, 6 3, 9 3, 13 3, 16 3, 18 3, 38 3, 43 3, 46 3, 1 2, 2 2, 5 2, 7 2, 8 2, 10 2, 11 2, 12 2, 14 2, 15 2, 21 2, 24 2, 25 2, 28 2, 41 2, 42 2, 44 2, 47 2, 48 2],
        "υ" => [23 11, 4 7, 20 7, 0 3, 18 3, 24 2],
        "βου" => [20 7],
        "γου" => [0 3],
        "κου" => [18 3],
        "λου" => [4 7],
        "που" => [24 2],
        "χου" => [23 7],
        "κω" => [3 3, 13 3, 14 2, 15 2],
        "λω" => [17 5, 27 2],
        "νω" => [45 4, 38 3, 43 3, 28 2, 41 2, 42 2, 44 2, 27 1],
        "ῑνω" => [43 3],
        "ῡνω" => [45 4, 28 2, 44 2],
        "ξω" => [26 32, 37 14, 32 7, 22 5, 19 4, 40 3, 35 2, 36 2, 33 1, 34 1, 39 1, 47 1, 48 1],
        "εξω" => [19 4, 26 2, 37 2, 32 1],
        "ρξω" => [26 9],
        "ρω" => [27 7, 5 2, 12 2],
        "σω" => [26 306, 37 86, 33 79, 40 56, 34 50, 32 32, 35 25, 30 16, 36 10, 39 8, 31 6, 29 4, 6 3, 9 3, 16 3, 46 3, 1 2, 2 2, 7 2, 8 2, 10 2, 21 2, 25 2, 47 1, 48 1],
        "εσω" => [26 5, 6 3, 10 2, 33 1, 40 1],
        "βησω" => [1 2, 25 1, 37 1, 39 1],
        "ῳκησω" => [26 8],
        "εμησω" => [21 2, 26 1, 37 1],
        "ἐνοησω" => [36 2],
        "στησω" => [16 3, 26 2, 37 1],
        "υλευσω" => [2 2, 30 1, 32 1],
        "τευσω" => [37 5, 35 3, 26 2, 32 1, 33 1],
        "ῡσω" => [26 5, 9 3, 46 3, 7 2, 8 2, 40 2, 32 1, 33 1, 35 1],
        "ψω" => [26 17, 33 5, 30 3, 40 3, 11 2, 31 2, 37 2, 32 1, 39 1],
    } listed {
        32 => [
            "ἐδειξω", "ἐδῠνησω",
        ],
        37 => [
            "ἐπλησω", "ἐπρησω",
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
    relation!(PLUPERFECT_ACT_1_SG, [PERFECT_IND_ACT_3_SG], [("~", "~ιν"), ("~", "ἐ‹~ιν"), ("~αλελῠκε", "~ελελῠκειν"), ("~κε", "ἐ~ειν"), ("~στηκε", "~ιστηκειν"), ("~ᾰκε", "~ηκειν"), ("~ᾰκεκληκε", "~εκεκληκειν"), ("~ᾰλελῠκε", "~ελελῠκειν"), ("δῐᾰ~", "δῐε~ιν"), ("κε~", "ἐ~ιν"), ("με~", "ἐ~ιν"), ("πε~", "ἐ~ιν"), ("τε~", "ἐ~ιν"), ("ἀπο~", "ἀπε~ιν"), ("ἐκ~", "ἐκε~ιν"), ("ἐο~", "ἐω~ιν"), ("ἐπῐ~", "ἐπε~ιν"), ("ἑπῐ~", "ἑπε~ιν")], rules {
        "" => [1 338, 0 294, 11 5, 5 4, 8 4, 9 4, 12 3, 13 3, 2 2, 3 2, 4 2, 6 2, 7 2, 10 2, 14 2, 15 2, 16 2, 17 2],
        "κληκε" => [6 2, 0 1, 1 1, 16 1],
        "στηκε" => [0 4, 1 2, 4 2],
        "υκε" => [1 28, 0 2, 3 1, 17 1],
        "ᾰκε" => [0 33, 1 22, 11 5, 5 4, 9 4, 12 3, 10 2],
        "στᾰκε" => [0 4, 5 4, 10 1],
        "ῐκε" => [0 54, 1 43],
        "λῠκε" => [1 3, 2 2, 7 2, 8 1, 13 1, 17 1],
        "ηφε" => [0 6],
    } listed {
        0 => [
            "δῐειλοχε", "δῐῃρηκε", "εἰλοχε", "εἱλκῠκε", "εὐηγγελικε", "ηὐξηκε", "κεκᾰλῠφε",
            "κᾰθεωρᾱκε", "ξῠνερρωγε", "οἰχωκε", "προσηκε", "ἀμφῐκεκᾰλῠφε", "ἀνεγηγερκε", "ἀνεῳχε",
            "ἀντεγηγερκε", "ἀπηγχονηκε", "ἐγνωκε", "ἐδηδοκε", "ἐζευχε", "ἐζωκε", "ἐληλῠθε",
            "ἐξηρτηκε", "ἐξηρτῡκε", "ἐξησθενηκε", "ἐρραγκε", "ἐρρῑγε", "ἐσβηκε", "ἐσκληκε",
            "ἐσκᾰφε", "ἐσπικε", "ἐστρωκε", "ἐστᾰλκε", "ἐφωρμηκε", "ἠθεληκε", "ἠλῐσχε", "ἠρεικε",
            "ἠριθμηκε", "ὀρωρε", "ὑπᾰκηκοε", "ὑφᾰγκε", "ὑφῃρηκε", "ὠλισθηκε", "ὠμορχε", "ὠργηκε",
            "ὡρμηκε",
        ],
        1 => [
            "βεβλαστηκε", "πεπετᾰκε", "πεπλᾰκε",
        ],
        2 => [
            "ἐξαναλελῠκε", "ἐπαναλελῠκε",
        ],
        8 => [
            "δῐᾰλελοιπε", "δῐᾰμεμηνῡκε",
        ],
        13 => [
            "ἀποκεκαλυφε", "ἀπολελῠτρωκε",
        ],
        14 => [
            "ἐκκεκρυφε", "ἐκλελῠτροκε",
        ],
        15 => [
            "ἐολπε", "ἐοργε",
        ],
        16 => [
            "ἐπῐκεκληκε", "ἐπῐλελησε",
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
    relation!(PLUPERFECT_MID_2_SG, [PLUPERFECT_ACT_1_SG], [("~γκειν", "~νσο"), ("~ειν", "~ο"), ("~ειν", "~σο"), ("~θειν", "~σο"), ("~ιν", "~σο"), ("~κειν", "~ξο"), ("~κειν", "~σο"), ("~οιπειν", "~ειψο"), ("~ονειν", "~ενησο"), ("~οφειν", "~αψο"), ("~οχειν", "~εξο"), ("~φειν", "~ψο"), ("~χειν", "~ξο"), ("~ᾰτηκειν", "~ατησο")], rules {
        "" => [6 542, 11 17, 12 17, 5 4, 10 4, 7 3, 8 3, 0 2, 1 2, 2 2, 3 2, 4 2, 9 2, 13 2],
        "θειν" => [3 2],
        "κειν" => [6 542, 5 4, 0 2, 13 2],
        "γκειν" => [0 2],
        "ᾰτηκειν" => [13 2, 6 1],
        "νειν" => [8 3, 2 1],
        "πειν" => [7 3],
        "ρειν" => [4 2],
        "σειν" => [1 2],
        "φειν" => [11 17, 9 2],
        "χειν" => [12 17, 10 4],
    } listed {
        0 => [
            "ὑφᾰγκειν",
        ],
        2 => [
            "ἐτετρᾰγῳδηειν",
        ],
        5 => [
            "ἐκεκαρκειν", "ἐπεφῠλᾰκειν", "ἐτετηκειν",
        ],
        10 => [
            "δῐειλοχειν", "εἰλοχειν",
        ],
    }, true, None),
    // PLUPERFECT_MID_2_DU, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_2_DU, [PLUPERFECT_MID_2_SG], [("~ξο", "~χθον"), ("~ο", "~θον"), ("~σο", "~θον"), ("~ψο", "~φθον")], rules {
        "" => [1 642, 0 44, 3 40, 2 22],
        "ξο" => [0 44],
        "σο" => [1 642, 2 22],
        "ησο" => [1 271],
        "λσο" => [2 4],
        "νσο" => [2 8],
        "ρσο" => [2 10],
        "ῐσο" => [1 108],
        "ψο" => [3 40],
    } listed {}, true, None),
    // PLUPERFECT_MID_2_PL, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_2_PL, [PLUPERFECT_MID_2_DU], [("~ον", "~ε")], rules {
        "" => [0 749],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_SG, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_SG, [PLUPERFECT_MID_2_SG], [("~ξο", "~κτο"), ("~ο", "~το"), ("~σο", "~το"), ("~ψο", "~πτο")], rules {
        "" => [2 456, 1 208, 0 44, 3 40],
        "ξο" => [0 44],
        "σο" => [2 456, 1 208],
        "ησο" => [2 267, 1 4],
        "λησο" => [2 26, 1 4],
        "ρσο" => [2 10],
        "ευσο" => [2 30, 1 2],
        "ωσο" => [2 60, 1 2],
        "ᾰσο" => [1 67, 2 8],
        "ῐσο" => [1 105, 2 3],
        "ψο" => [3 40],
    } listed {
        1 => [
            "εἱλκῠσο", "εὐηγγελισο", "κεκῠλῑσο", "περιεκεκλεισο", "συνετεθραυσο", "ἀπετεθραυσο",
            "ἐγνωσο", "ἐδεδοξασο", "ἐλελησο", "ἐπεπλησο", "ἐπεπῠσο", "ἐσχασο", "ἠνῠσο", "ὀμωμοσο",
            "ᾐδεσο",
        ],
        2 => [
            "ἐκεκρῐσο", "ἐρρᾰσο", "ἐσπᾰσο",
        ],
    }, true, None),
    // PLUPERFECT_MID_3_DU, from PLUPERFECT_MID_2_DU.
    relation!(PLUPERFECT_MID_3_DU, [PLUPERFECT_MID_2_DU], [("~ον", "~ην")], rules {
        "" => [0 749],
    } listed {}, true, None),
    // PLUPERFECT_MID_3_PL, from PLUPERFECT_MID_2_SG.
    relation!(PLUPERFECT_MID_3_PL, [PLUPERFECT_MID_2_SG], [("~ξο", "~γᾰτο"), ("~ξο", "~κᾰτο"), ("~ξο", "~χᾰτο"), ("~ο", "~ᾰτο"), ("~σο", "~δᾰτο"), ("~σο", "~ζᾰτο"), ("~σο", "~θᾰτο"), ("~σο", "~ντο"), ("~σο", "~τᾰτο"), ("~σο", "~ᾰτο"), ("~ψο", "~βᾰτο"), ("~ψο", "~πᾰτο"), ("~ψο", "~φᾰτο")], rules {
        "" => [7 434, 4 157, 3 45, 9 22, 0 19, 11 18, 12 18, 2 17, 1 8, 10 4, 5 2, 6 2, 8 2],
        "ξο" => [0 19, 2 17, 1 8],
        "σο" => [7 434, 4 157, 3 45, 9 22, 5 2, 6 2, 8 2],
        "εσο" => [7 5, 3 4],
        "ησο" => [7 267, 3 2, 6 2],
        "λελησο" => [6 2, 3 1],
        "ισο" => [7 7, 3 5, 4 1],
        "λσο" => [9 4],
        "νσο" => [9 8],
        "ρσο" => [9 10],
        "υσο" => [7 35, 3 6, 4 1],
        "ωσο" => [7 60, 3 2],
        "ᾰσο" => [4 55, 3 10, 7 8, 5 2],
        "ρπᾰσο" => [5 2],
        "ῐσο" => [4 96, 3 9, 7 3],
        "ῠσο" => [7 21, 3 2, 8 2, 4 1],
        "ῡσο" => [7 9],
        "ψο" => [11 18, 12 18, 10 4],
    } listed {
        1 => [
            "διεβεβληξο", "ἐδεδειξο",
        ],
        2 => [
            "ἀνεῳξο",
        ],
        3 => [
            "εἱλκῠσο", "πεπᾰσο", "περιεκεκλεισο", "συνετεθραυσο", "ἀπετεθραυσο", "ἐπεπλησο",
            "ἐπεπῠσο", "ὀμωμοσο", "ᾐδεσο",
        ],
        5 => [
            "ἡρπᾰσο",
        ],
        7 => [
            "ἐρρᾰσο", "ἐσπᾰσο",
        ],
        10 => [
            "ὑπειληψο",
        ],
        11 => [
            "ἐτετῠψο",
        ],
        12 => [
            "κεκᾰλῠψο", "προσειληψο", "ἐπειληψο", "ἐτετῠψο",
        ],
    }, false, None),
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
    relation!(FUTURE_PERFECT_IND_MID_1_SG, [PERFECT_IMPERATIVE_MID_2_SG], [("~", "~μαι"), ("~ᾰσο", "~ηξομαι"), ("~ᾰσο", "~ησομαι"), ("~ῠσο", "~υφομαι"), ("~ῠσο", "~ῡσομαι")], rules {
        "" => [0 43, 4 8, 1 5, 2 2, 3 2],
        "ησο" => [0 23],
        "ᾰσο" => [1 5, 0 3, 2 2],
        "ῠσο" => [4 8, 3 2],
    } listed {
        1 => [
            "ἑστᾰσο",
        ],
        2 => [
            "λελᾰσο", "πεφᾰσο",
        ],
        3 => [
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
    relation!(INFINITIVE_PRES_ACT, [IND_ACT_3_SG], [("~", "~ν"), ("~ει", "~ην"), ("~εισῐ", "~ῐεναι"), ("~ησῐ", "~εναι"), ("~ησῐ", "~ᾰναι"), ("~ι", "~υν"), ("~οιδε", "~ειδεναι"), ("~στι", "~ιναι"), ("~στῐ", "~ιναι"), ("~ωσῐ", "~οναι"), ("~ᾳ", "~ᾱν"), ("~ῃ", "~ην"), ("~ῡσῐ", "~ῠναι")], rules {
        "" => [0 1535, 10 118, 5 101, 12 36, 4 26, 3 19, 11 8, 2 5, 1 4, 8 4, 9 4, 7 3, 6 2],
        "ε" => [6 2],
        "ι" => [0 1535, 5 101, 1 4, 7 3],
        "ει" => [0 1535, 1 4],
        "γρει" => [1 2, 0 1],
        "οι" => [5 101],
        "τι" => [7 3],
        "ᾳ" => [10 118],
        "ῃ" => [11 8],
        "ῐ" => [12 36, 4 26, 3 19, 2 5, 8 4, 9 4],
        "σῐ" => [12 36, 4 26, 3 19, 2 5, 9 4],
        "ησῐ" => [4 26, 3 19],
        "θησῐ" => [3 9],
        "τησῐ" => [4 21],
        "ῑησῐ" => [3 7],
        "ισῐ" => [2 5],
        "ωσῐ" => [9 4],
        "ῡσῐ" => [12 36],
        "τῐ" => [8 4],
    } listed {
        1 => [
            "λᾰτρειει",
        ],
        3 => [
            "ἱησῐ",
        ],
        6 => [
            "ξῠνοιδε", "προοιδε",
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
    relation!(INFINITIVE_AOR_ACT, [AORIST_IMPERATIVE_ACT_2_SG], [("~", "~ιν"), ("~ανον", "~ᾱναι"), ("~αξον", "~ᾱξαι"), ("~αρον", "~ᾱραι"), ("~ασον", "~ᾱσαι"), ("~αψον", "~ᾱψαι"), ("~θῐ", "~ναι"), ("~ισον", "~ῑσαι"), ("~ον", "~αι"), ("~ς", "~ιν"), ("~ς", "~ιναι"), ("~ς", "~υναι"), ("~υσον", "~ῡσαι"), ("~υψον", "~ῡψαι"), ("ον~", "αι~")], rules {
        "" => [8 1359, 0 133, 6 17, 7 10, 10 10, 1 6, 4 5, 9 5, 11 4, 2 2, 3 2, 5 2, 12 2, 13 2, 14 2],
        "ε" => [0 133],
        "ν" => [8 1359, 7 10, 1 6, 4 5, 2 2, 3 2, 5 2, 12 2, 13 2, 14 2],
        "νον" => [8 68, 1 6],
        "ανον" => [1 6],
        "ξον" => [8 149, 2 2],
        "αξον" => [2 2],
        "ρον" => [8 20, 3 2],
        "σον" => [8 1001, 7 10, 4 5, 12 2],
        "ασον" => [4 5],
        "ησον" => [8 415],
        "ισον" => [8 14, 7 10],
        "κυσον" => [12 2],
        "ψον" => [8 75, 5 2, 13 2],
        "αψον" => [5 2],
        "υψον" => [13 2],
        "ς" => [10 10, 9 5, 11 4],
        "ες" => [10 10, 9 5],
        "χες" => [9 5],
        "ος" => [11 4],
        "ῐ" => [6 17],
    } listed {
        7 => [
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
    relation!(INFINITIVE_PERF_MID, [PERFECT_IND_MID_2_DU], [("~ανθον", "~ᾱνθαι"), ("~αρθον", "~ᾱρθαι"), ("~ασθον", "~ᾱσθαι"), ("~αφθον", "~ᾱφθαι"), ("~ισθον", "~ῑσθαι"), ("~ον", "~αι"), ("~υσθον", "~ῡσθαι")], rules {
        "" => [5 1097, 2 8, 4 8, 0 4, 1 3, 3 3, 6 2],
        "νθον" => [5 20, 0 4],
        "ανθον" => [0 4, 5 1],
        "ρθον" => [5 17, 1 3],
        "σθον" => [5 896, 2 8, 4 8, 6 2],
        "ασθον" => [2 8],
        "ησθον" => [5 382],
        "ισθον" => [5 21, 4 8],
        "φθον" => [5 59, 3 3],
        "αφθον" => [3 3],
    } listed {
        1 => [
            "εἱμαρθον", "κεκαρθον",
        ],
        4 => [
            "εὐηγγελισθον", "τετισθον", "ἀνακεχρισθον",
        ],
        5 => [
            "μεμιανθον",
        ],
        6 => [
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
    relation!(PARTICIPLE_PRES_ACT, [IND_ACT_1_SG], [("~", "~ν"), ("~ειμι", "~ων"), ("~ειμι", "~ῐων"), ("~ημῐ", "~εις"), ("~ημῐ", "~ᾱς"), ("~μῐ", "~ς"), ("~οιδᾰ", "~ειδως"), ("~ωμῐ", "~ους")], rules {
        "" => [0 1766, 5 36, 4 27, 3 19, 1 5, 2 4, 7 4, 6 2],
        "ι" => [1 5, 2 4],
        "ω" => [0 1766],
        "ᾰ" => [6 2],
        "ῐ" => [5 36, 4 27, 3 19, 7 4],
        "ημῐ" => [4 27, 3 19],
        "θημῐ" => [3 9],
        "τημῐ" => [4 21],
        "ῑημῐ" => [3 7],
        "ωμῐ" => [7 4],
        "ῡμῐ" => [5 36],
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
    relation!(PARTICIPLE_AOR_ACT, [AORIST_OPT_ACT_3_SG], [("~αιη", "~ᾱς"), ("~ειε", "~ᾱς"), ("~η", "~ς"), ("~ιη", "~υς"), ("~οι", "~ων"), ("ειε~", "ᾱς~")], rules {
        "" => [1 1397, 4 142, 0 10, 2 10, 3 10, 5 2],
        "ε" => [1 1397, 5 2],
        "η" => [0 10, 2 10, 3 10],
        "αιη" => [0 10],
        "ειη" => [2 9],
        "οιη" => [3 10],
        "ι" => [4 142],
        "οι" => [4 142],
    } listed {}, true, None),
    // PARTICIPLE_AOR_MID, from AORIST_IMPERATIVE_ACT_3_PL.
    relation!(PARTICIPLE_AOR_MID, [AORIST_IMPERATIVE_ACT_3_PL], [("~εσᾰντων", "~ομενος"), ("~ντων", "~μενος"), ("~ᾰντων", "~ησᾰμενος")], rules {
        "" => [1 1383, 2 3, 0 2],
        "βᾰντων" => [2 3, 1 1],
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
