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
pub(super) static RELATIONS: [Relation<'static>; 47] = [
    // PRES_1_SG, from PRES_2_SG.
    relation!(PRES_1_SG, [PRES_2_SG], [("e~", "~uis"), ("~s", "~"), ("~s", "~i"), ("~", "~")], rules {
        "" => [1 6225, 3 701, 2 3, 0 2],
        "as" => [2 3],
        "ds" => [3 65],
        "es" => [1 6224, 0 2],
        "is" => [3 471],
        "ns" => [3 63],
        "os" => [3 5],
        "ps" => [3 3],
        "rs" => [3 27],
        "ts" => [3 30],
        "us" => [3 18],
        "îs" => [3 3],
        "ïs" => [3 4],
        "x" => [3 10],
    } listed {}, true, None),
    // PRES_1_PL, from PARTICIPLE_PAST.
    relation!(PRES_1_PL, [PARTICIPLE_PAST], [], none, false, None),
    // PRES_2_SG, from FUT_1_SG.
    relation!(PRES_2_SG, [FUT_1_SG], [("~illirai", "~s"), ("~cevrai", "~çois"), ("~oudrai", "~eux"), ("~ouvrai", "~eus"), ("~errai", "~iers"), ("~errai", "~ois"), ("~evrai", "~ois"), ("~mirai", "~s"), ("~tirai", "~s"), ("~virai", "~s"), ("~é~rai", "~è~s"), ("~îtrai", "~is"), ("~drai", "~s"), ("~drai", "~x"), ("~erai", "~ais"), ("~irai", "~es"), ("~irai", "~s"), ("~trai", "~s"), ("~urai", "~is"), ("~urai", "~s"), ("~vrai", "~s"), ("~érai", "~eds"), ("~rai", "~s"), ("~roi", "~s")], rules {
        "" => [22 6682, 12 62, 17 45, 11 18, 15 15, 10 13, 8 12, 14 10, 23 7, 1 6, 4 6, 13 5, 20 5, 2 4, 7 4, 16 4, 0 3, 3 3, 5 3, 6 3, 9 3, 19 3, 18 2, 21 2],
        "drai" => [22 63, 12 62, 13 5, 2 4],
        "ndrai" => [12 56, 22 46],
        "iendrai" => [12 27],
        "rendrai" => [22 13],
        "tendrai" => [22 10],
        "indrai" => [12 29],
        "ondrai" => [22 10],
        "rdrai" => [22 11],
        "udrai" => [12 6, 22 6, 13 5, 2 4],
        "audrai" => [13 5],
        "erai" => [22 6189, 10 13, 14 10],
        "ferai" => [22 50, 14 10],
        "fferai" => [22 35],
        "éferai" => [14 4],
        "gerai" => [22 173, 10 12],
        "égerai" => [10 12],
        "irai" => [22 402, 15 15, 8 12, 7 4, 16 4, 0 3, 9 3],
        "lirai" => [22 36, 15 5, 0 3],
        "mirai" => [22 7, 7 4],
        "rirai" => [22 53, 15 10],
        "vrirai" => [15 8, 22 1],
        "tirai" => [22 56, 8 12, 16 4],
        "entirai" => [8 7, 22 3],
        "êtirai" => [16 4, 22 1],
        "uirai" => [22 51],
        "virai" => [22 6, 9 3],
        "rrai" => [22 7, 4 6, 5 3],
        "errai" => [4 6, 5 3],
        "trai" => [17 45, 11 18, 22 1],
        "itrai" => [17 17],
        "ttrai" => [17 25],
        "îtrai" => [11 18, 17 2],
        "urai" => [22 5, 19 3, 18 2],
        "vrai" => [1 6, 20 5, 3 3, 6 3],
        "evrai" => [1 6, 6 3],
        "ivrai" => [20 5],
        "érai" => [21 2],
        "oi" => [23 7],
    } listed {
        21 => [
            "siérai",
        ],
    }, true, None),
    // PRES_2_PL, from IMPF_1_PL.
    relation!(PRES_2_PL, [IMPF_1_PL], [("~sions", "~tes"), ("~ions", "~ez")], rules {
        "" => [1 6908, 0 13],
        "sions" => [1 1531, 0 13],
        "aisions" => [1 19, 0 11],
        "faisions" => [0 11],
    } listed {}, true, None),
    // PRES_3_SG, from PRES_2_SG.
    relation!(PRES_3_SG, [PRES_2_SG], [("~is", "~ît"), ("~os", "~ôt"), ("~s", "~"), ("~s", "~t"), ("~x", "~t"), ("~", "~t")], rules {
        "" => [2 6326, 3 570, 0 19, 4 10, 1 5, 5 3],
        "s" => [2 6326, 3 570, 0 19, 1 5, 5 3],
        "ds" => [2 65],
        "es" => [2 6224, 5 3],
        "is" => [3 452, 0 19],
        "ais" => [3 38, 0 17],
        "ns" => [3 63],
        "os" => [1 5],
        "ps" => [3 3],
        "rs" => [3 27],
        "ts" => [2 30],
        "us" => [3 18],
        "îs" => [3 3],
        "ïs" => [3 4],
        "x" => [4 10],
    } listed {
        5 => [
            "es", "rees",
        ],
    }, true, None),
    // PRES_3_PL, from SUBJ_1_SG.
    relation!(PRES_3_PL, [SUBJ_1_SG], [("~asse", "~ont"), ("~ille", "~lent"), ("~aie", "~ont"), ("~che", "~vent"), ("~is", "~nt"), ("~", "~nt")], rules {
        "" => [5 6903, 0 11, 1 7, 4 3, 2 2, 3 2],
        "he" => [5 210, 3 2],
        "sache" => [3 2, 5 1],
        "ie" => [5 423, 2 2],
        "aie" => [5 9, 2 2],
        "le" => [5 771, 1 7],
        "vaille" => [1 3, 5 2],
        "euille" => [5 6, 1 4],
        "ne" => [5 756],
        "se" => [5 1538, 0 11],
        "ise" => [5 818],
        "sse" => [5 535, 0 11],
        "asse" => [5 63, 0 11],
        "fasse" => [0 11],
        "isse" => [5 394],
        "te" => [5 923],
        "s" => [4 3],
    } listed {}, true, None),
    // IMPF_1_SG, from PRES_1_PL.
    relation!(IMPF_1_SG, [PRES_1_PL], [("~ons", "~ais"), ("~ns", "~is")], rules {
        "" => [0 6915, 1 7],
    } listed {}, false, None),
    // IMPF_1_PL, from PARTICIPLE_PAST.
    relation!(IMPF_1_PL, [PARTICIPLE_PAST], [("~ert", "~rions"), ("~écu", "~ivions"), ("~cu", "~quions"), ("~eu", "~avions"), ("~is", "~enions"), ("~is", "~ettions"), ("~is", "~eyions"), ("~is", "~oyions"), ("~is", "~érions"), ("~it", "~yions"), ("~nt", "~gnions"), ("~rt", "~urions"), ("~us", "~lvions"), ("~çu", "~cevions"), ("~i", "~yions"), ("~s", "~ions"), ("~t", "~sions"), ("~t", "~vions"), ("~u", "~aisions"), ("~u", "~aissions"), ("~u", "~avions"), ("~u", "~evions"), ("~u", "~ions"), ("~u", "~isions"), ("~u", "~oissions"), ("~u", "~ouvions"), ("~u", "~oyions"), ("~é", "~aissions"), ("~é", "~ions"), ("~û", "~oissions"), ("~", "~ions"), ("~", "~ons"), ("~", "~sions"), ("~", "~ssions"), ("~", "~vions")], rules {
        "" => [28 6213, 33 310, 22 110, 16 51, 31 31, 10 29, 19 24, 5 17, 17 13, 4 12, 0 10, 9 9, 26 9, 24 7, 8 6, 13 6, 30 6, 32 6, 12 5, 18 4, 23 4, 27 4, 1 3, 7 3, 14 3, 15 3, 25 3, 29 3, 34 3, 2 2, 3 2, 6 2, 11 2, 20 2, 21 2],
        "i" => [33 305, 31 31, 32 6, 14 3, 30 2],
        "di" => [33 41],
        "li" => [33 32, 31 9],
        "lli" => [31 9, 33 8],
        "mi" => [33 7, 31 4],
        "ni" => [33 34],
        "ri" => [33 37, 30 2],
        "ti" => [33 56, 31 12],
        "enti" => [31 7, 33 3],
        "ui" => [33 12, 32 5, 14 3],
        "fui" => [14 3],
        "vi" => [31 6, 33 5],
        "s" => [5 17, 4 12, 8 6, 12 5, 7 3, 15 3, 6 2, 30 2],
        "is" => [5 17, 4 12, 8 6, 7 3, 6 2, 30 2],
        "cis" => [30 2],
        "mis" => [5 17],
        "ris" => [4 12],
        "sis" => [7 3, 6 2],
        "uis" => [8 6],
        "us" => [12 5, 15 3],
        "t" => [16 51, 10 29, 17 13, 0 10, 9 9, 11 2],
        "it" => [16 51, 17 13, 9 9],
        "ait" => [16 11, 9 9],
        "fait" => [16 11],
        "rait" => [9 9],
        "rit" => [17 13],
        "uit" => [16 31],
        "nt" => [10 29],
        "rt" => [0 10, 11 2],
        "ert" => [0 10],
        "u" => [22 110, 19 24, 26 9, 24 7, 13 6, 18 4, 23 4, 1 3, 25 3, 34 3, 2 2, 3 2, 20 2, 21 2, 30 2],
        "bu" => [34 3],
        "cu" => [1 3, 2 2],
        "du" => [22 45, 21 1],
        "eu" => [3 2],
        "lu" => [22 12, 23 4, 18 3, 30 2],
        "plu" => [18 3],
        "ulu" => [22 8],
        "mu" => [25 2],
        "nu" => [22 27, 19 6, 24 2],
        "enu" => [22 27],
        "nnu" => [19 6, 24 2],
        "ru" => [19 16, 22 7, 24 5, 26 3],
        "aru" => [19 16],
        "cru" => [24 5, 26 3],
        "uru" => [22 7],
        "su" => [20 2, 22 2],
        "ttu" => [22 8],
        "vu" => [26 6],
        "çu" => [13 6],
        "é" => [28 6213, 27 4],
        "né" => [28 688, 27 4],
        "rené" => [28 4, 27 2],
        "ï" => [33 5],
        "û" => [29 3],
    } listed {}, false, None),
    // IMPF_2_SG, from IMPF_1_SG.
    relation!(IMPF_2_SG, [IMPF_1_SG], [], none, true, None),
    // IMPF_2_PL, from IMPF_1_PL.
    relation!(IMPF_2_PL, [IMPF_1_PL], [("~ons", "~ez")], rules {
        "" => [0 6925],
    } listed {}, true, None),
    // IMPF_3_SG, from PRES_1_PL.
    relation!(IMPF_3_SG, [PRES_1_PL], [("~ons", "~ait"), ("~ns", "~it")], rules {
        "" => [0 6916, 1 7],
    } listed {}, false, None),
    // IMPF_3_PL, from PRES_1_PL.
    relation!(IMPF_3_PL, [PRES_1_PL], [("~ons", "~aient"), ("~ns", "~ient")], rules {
        "" => [0 6916, 1 7],
    } listed {}, false, None),
    // PAST_1_SG, from PARTICIPLE_PAST.
    relation!(PAST_1_SG, [PARTICIPLE_PAST], [("~ait", "~is"), ("~enu", "~ins"), ("~ert", "~ris"), ("~cu", "~quis"), ("~cé", "~çai"), ("~it", "~yai"), ("~nt", "~gnis"), ("~rt", "~urus"), ("~us", "~lus"), ("~t", "~s"), ("~t", "~sis"), ("~t", "~vis"), ("~u", "~is"), ("~é", "~ai"), ("~é", "~aquis"), ("~é", "~eai"), ("~é", "~oi"), ("~û", "~us"), ("~", "~"), ("~", "~s"), ("~", "~sis")], rules {
        "" => [13 5904, 19 441, 15 182, 4 119, 12 69, 18 45, 10 31, 6 29, 1 27, 11 13, 0 11, 2 10, 5 9, 9 9, 16 6, 8 5, 14 4, 3 2, 7 2, 17 2, 20 2],
        "i" => [19 345, 20 2],
        "ui" => [19 18, 20 2],
        "s" => [18 45, 8 5],
        "is" => [18 42],
        "us" => [8 5, 18 3],
        "t" => [10 31, 6 29, 11 13, 0 11, 2 10, 5 9, 9 9, 7 2],
        "it" => [10 31, 11 13, 0 11, 5 9, 9 9],
        "ait" => [0 11, 5 9],
        "fait" => [0 11],
        "rait" => [5 9],
        "dit" => [9 7],
        "rit" => [11 13],
        "uit" => [10 31],
        "nt" => [6 29],
        "rt" => [2 10, 7 2],
        "ert" => [2 10],
        "u" => [19 88, 12 69, 1 27, 3 2],
        "cu" => [19 3, 3 2],
        "du" => [12 45, 19 1],
        "lu" => [19 22],
        "nu" => [1 27, 19 8],
        "enu" => [1 27],
        "nnu" => [19 8],
        "ru" => [19 31],
        "tu" => [12 14, 19 2],
        "çu" => [19 6],
        "é" => [13 5904, 15 182, 4 119, 16 6, 14 4],
        "bé" => [13 56],
        "cé" => [4 119],
        "dé" => [13 258],
        "fé" => [13 50],
        "gé" => [15 182, 13 3],
        "ggé" => [13 3],
        "hé" => [13 209, 16 1],
        "ié" => [13 343],
        "lé" => [13 756, 16 2],
        "mé" => [13 186],
        "né" => [13 687, 14 4, 16 1],
        "rené" => [13 4, 14 2],
        "pé" => [13 143],
        "ré" => [13 546],
        "sé" => [13 1125, 16 1],
        "té" => [13 880],
        "ué" => [13 385],
        "yé" => [13 87],
        "ï" => [19 5],
        "û" => [19 3, 17 2],
    } listed {}, false, None),
    // PAST_1_PL, from PAST_1_SG.
    relation!(PAST_1_PL, [PAST_1_SG], [("~ins", "~înmes"), ("~ai", "~âmes"), ("~is", "~îmes"), ("~oi", "~asmes"), ("~us", "~ûmes"), ("~s", "~mes")], rules {
        "" => [1 6214, 2 568, 4 102, 0 27, 5 9, 3 6],
        "i" => [1 6214, 3 6],
        "ai" => [1 6214],
        "oi" => [3 6],
        "s" => [2 568, 4 102, 0 27, 5 9],
        "is" => [2 568],
        "ns" => [0 27],
        "us" => [4 102, 5 1],
        "ïs" => [5 5],
        "ûs" => [5 3],
    } listed {
        4 => [
            "fus",
        ],
        5 => [
            "fus",
        ],
    }, true, None),
    // PAST_2_SG, from PAST_1_SG.
    relation!(PAST_2_SG, [PAST_1_SG], [("~oi", "~as"), ("~i", "~s"), ("~", "~")], rules {
        "" => [1 6214, 2 705, 0 6],
        "i" => [1 6214, 0 6],
        "ai" => [1 6214],
        "oi" => [0 6],
        "s" => [2 705],
    } listed {}, true, None),
    // PAST_2_PL, from PAST_1_PL.
    relation!(PAST_2_PL, [PAST_1_PL], [("~mes", "~tes")], rules {
        "" => [0 6925],
    } listed {}, true, None),
    // PAST_3_SG, from PAST_1_SG.
    relation!(PAST_3_SG, [PAST_1_SG], [("~oi", "~a"), ("~i", "~"), ("~s", "~t")], rules {
        "" => [1 6214, 2 706, 0 6],
        "i" => [1 6214, 0 6],
        "ai" => [1 6214],
        "oi" => [0 6],
        "s" => [2 706],
    } listed {}, true, None),
    // PAST_3_PL, from PAST_3_SG.
    relation!(PAST_3_PL, [PAST_3_SG], [("~ea", "~èrent"), ("~ça", "~cèrent"), ("~a", "~èrent"), ("~t", "~rent")], rules {
        "" => [2 5919, 3 712, 0 182, 1 119],
        "a" => [2 5919, 0 182, 1 119],
        "ba" => [2 56],
        "da" => [2 258],
        "ea" => [0 182],
        "fa" => [2 50],
        "ha" => [2 210],
        "ia" => [2 343],
        "la" => [2 758],
        "ma" => [2 186],
        "na" => [2 688],
        "pa" => [2 143],
        "ra" => [2 546],
        "sa" => [2 1126],
        "ta" => [2 880],
        "ua" => [2 385],
        "va" => [2 103],
        "ya" => [2 96],
        "ça" => [1 119],
        "t" => [3 712],
    } listed {}, true, None),
    // FUT_1_SG, from INFINITIVE.
    relation!(FUT_1_SG, [INFINITIVE], [], none, true, None),
    // FUT_1_PL, from FUT_1_SG.
    relation!(FUT_1_PL, [FUT_1_SG], [("~ai", "~ons"), ("~i", "~ns")], rules {
        "" => [0 6926, 1 8],
        "ai" => [0 6926],
        "oi" => [1 8],
    } listed {}, true, None),
    // FUT_2_SG, from FUT_1_SG.
    relation!(FUT_2_SG, [FUT_1_SG], [("~oi", "~as"), ("~i", "~s")], rules {
        "" => [1 6926, 0 8],
        "ai" => [1 6926],
        "oi" => [0 8],
    } listed {}, true, None),
    // FUT_2_PL, from FUT_1_SG.
    relation!(FUT_2_PL, [FUT_1_SG], [("~ai", "~ez"), ("~oi", "~ez")], rules {
        "" => [0 6926, 1 8],
        "ai" => [0 6926],
        "oi" => [1 8],
    } listed {}, true, None),
    // FUT_3_SG, from FUT_1_SG.
    relation!(FUT_3_SG, [FUT_1_SG], [("~oi", "~a"), ("~i", "~")], rules {
        "" => [1 6926, 0 8],
        "ai" => [1 6926],
        "oi" => [0 8],
    } listed {}, true, None),
    // FUT_3_PL, from FUT_1_SG.
    relation!(FUT_3_PL, [FUT_1_SG], [("~ai", "~ont"), ("~i", "~nt")], rules {
        "" => [0 6926, 1 8],
        "ai" => [0 6926],
        "oi" => [1 8],
    } listed {}, true, None),
    // COND_1_SG, from FUT_1_SG.
    relation!(COND_1_SG, [FUT_1_SG], [("~", "~s")], rules {
        "" => [0 6934],
    } listed {}, true, None),
    // COND_1_PL, from FUT_1_SG.
    relation!(COND_1_PL, [FUT_1_SG], [("~ai", "~ions"), ("~oi", "~ions")], rules {
        "" => [0 6925, 1 8],
        "ai" => [0 6925],
        "oi" => [1 8],
    } listed {}, true, None),
    // COND_2_SG, from COND_1_SG.
    relation!(COND_2_SG, [COND_1_SG], [], none, true, None),
    // COND_2_PL, from FUT_1_SG.
    relation!(COND_2_PL, [FUT_1_SG], [("~ai", "~iez"), ("~oi", "~iez")], rules {
        "" => [0 6925, 1 8],
        "ai" => [0 6925],
        "oi" => [1 8],
    } listed {}, true, None),
    // COND_3_SG, from FUT_1_SG.
    relation!(COND_3_SG, [FUT_1_SG], [("~", "~t")], rules {
        "" => [0 6934],
    } listed {}, true, None),
    // COND_3_PL, from FUT_1_SG.
    relation!(COND_3_PL, [FUT_1_SG], [("~", "~ent")], rules {
        "" => [0 6934],
    } listed {}, true, None),
    // SUBJ_1_SG, from PRES_3_SG.
    relation!(SUBJ_1_SG, [PRES_3_SG], [("~ert", "~ère"), ("e~t", "~ois"), ("~ed", "~ée"), ("~it", "~che"), ("~it", "~sse"), ("~nt", "~gne"), ("~ut", "~ille"), ("~ut", "~lve"), ("~ît", "~ise"), ("~ît", "~isse"), ("~ôt", "~ose"), ("~c", "~que"), ("~d", "~le"), ("~d", "~ne"), ("~d", "~se"), ("~t", "~e"), ("~t", "~ille"), ("~t", "~me"), ("~t", "~ne"), ("~t", "~se"), ("~t", "~sse"), ("~t", "~ve"), ("~", "~"), ("~", "~e"), ("~", "~ie"), ("~", "~te")], rules {
        "" => [22 6225, 20 328, 23 63, 19 54, 15 44, 21 36, 5 29, 18 27, 25 25, 9 19, 13 12, 4 11, 16 7, 0 6, 7 6, 10 5, 6 4, 12 4, 17 4, 8 3, 24 3, 1 2, 2 2, 3 2, 11 2, 14 2],
        "a" => [24 3],
        "c" => [11 2],
        "d" => [23 45, 13 12, 12 4, 2 2, 14 2],
        "ed" => [2 2],
        "nd" => [23 34, 13 12],
        "rend" => [13 12, 23 1],
        "rd" => [23 11],
        "ud" => [12 4, 14 2],
        "e" => [22 6224],
        "t" => [20 328, 19 54, 15 44, 21 36, 5 29, 18 27, 25 25, 9 19, 23 18, 4 11, 16 7, 0 6, 7 6, 10 5, 6 4, 17 4, 8 3, 1 2, 3 2],
        "at" => [25 8, 23 1],
        "et" => [25 17],
        "it" => [20 324, 19 54, 21 30, 15 27, 4 11, 3 2],
        "ait" => [20 14, 4 11, 15 9, 3 2, 19 1],
        "fait" => [4 11],
        "rait" => [15 9, 20 8],
        "arait" => [20 8],
        "trait" => [15 8],
        "dit" => [20 41, 19 7],
        "hit" => [20 17],
        "lit" => [20 32, 19 4],
        "nit" => [20 34],
        "oit" => [15 13, 21 12, 20 5],
        "voit" => [15 6],
        "çoit" => [21 6],
        "rit" => [20 37, 21 13, 15 2],
        "crit" => [21 13],
        "sit" => [20 16],
        "tit" => [20 56],
        "uit" => [19 36, 20 12, 15 3, 21 2],
        "duit" => [19 21],
        "fuit" => [15 3],
        "ouit" => [20 8],
        "suit" => [21 2],
        "nt" => [5 29, 18 27, 23 7],
        "ent" => [18 27, 23 7],
        "ient" => [18 27],
        "sent" => [23 4],
        "int" => [5 29],
        "pt" => [15 3],
        "rt" => [15 9, 0 6, 23 5, 17 4, 21 3],
        "art" => [23 3],
        "ert" => [0 6, 21 3],
        "ort" => [17 4, 23 2],
        "urt" => [15 9],
        "st" => [1 2],
        "ut" => [16 7, 7 6, 15 5, 6 4, 21 3, 23 1],
        "aut" => [6 4],
        "eut" => [16 4, 21 3],
        "lut" => [15 5],
        "out" => [7 6, 16 3, 23 1],
        "êt" => [23 4],
        "ît" => [9 19, 8 3],
        "laît" => [8 3],
        "ôt" => [10 5],
    } listed {
        2 => [
            "sied",
        ],
        19 => [
            "tait",
        ],
        23 => [
            "fout",
        ],
    }, true, None),
    // SUBJ_1_PL, from IMPF_1_PL.
    relation!(SUBJ_1_PL, [IMPF_1_PL], [], none, true, None),
    // SUBJ_2_SG, from SUBJ_1_SG.
    relation!(SUBJ_2_SG, [SUBJ_1_SG], [("~", "~"), ("~", "~s")], rules {
        "" => [1 6928, 0 3],
        "e" => [1 6927],
        "s" => [0 3],
    } listed {}, true, None),
    // SUBJ_2_PL, from IMPF_2_PL.
    relation!(SUBJ_2_PL, [IMPF_2_PL], [], none, true, None),
    // SUBJ_3_SG, from SUBJ_1_SG.
    relation!(SUBJ_3_SG, [SUBJ_1_SG], [], none, true, None),
    // SUBJ_3_PL, from PRES_3_PL.
    relation!(SUBJ_3_PL, [PRES_3_PL], [], none, false, None),
    // SUBJ_IMPF_1_SG, from PAST_2_SG.
    relation!(SUBJ_IMPF_1_SG, [PAST_2_SG], [("~", "~isse"), ("~", "~se")], rules {
        "" => [1 6918, 0 3],
        "as" => [1 6220],
        "is" => [1 561, 0 3],
        "uis" => [1 27, 0 3],
        "luis" => [0 3],
    } listed {}, true, None),
    // SUBJ_IMPF_1_PL, from PAST_2_SG.
    relation!(SUBJ_IMPF_1_PL, [PAST_2_SG], [("~", "~issions"), ("~", "~sions")], rules {
        "" => [1 6918, 0 3],
        "as" => [1 6220],
        "is" => [1 561, 0 3],
        "uis" => [1 27, 0 3],
        "luis" => [0 3],
    } listed {}, true, None),
    // SUBJ_IMPF_2_SG, from PAST_2_SG.
    relation!(SUBJ_IMPF_2_SG, [PAST_2_SG], [("~", "~isses"), ("~", "~ses")], rules {
        "" => [1 6918, 0 3],
        "as" => [1 6220],
        "is" => [1 561, 0 3],
        "uis" => [1 27, 0 3],
        "luis" => [0 3],
    } listed {}, true, None),
    // SUBJ_IMPF_2_PL, from PAST_2_SG.
    relation!(SUBJ_IMPF_2_PL, [PAST_2_SG], [("~", "~issiez"), ("~", "~siez")], rules {
        "" => [1 6918, 0 3],
        "as" => [1 6220],
        "is" => [1 561, 0 3],
        "uis" => [1 27, 0 3],
        "luis" => [0 3],
    } listed {}, true, None),
    // SUBJ_IMPF_3_SG, from PAST_1_PL.
    relation!(SUBJ_IMPF_3_SG, [PAST_1_PL], [("~îmes", "~isît"), ("~mes", "~t")], rules {
        "" => [1 6918, 0 3],
        "uîmes" => [1 27, 0 3],
        "luîmes" => [0 3],
    } listed {}, true, None),
    // SUBJ_IMPF_3_PL, from PAST_2_SG.
    relation!(SUBJ_IMPF_3_PL, [PAST_2_SG], [("~", "~issent"), ("~", "~sent")], rules {
        "" => [1 6918, 0 3],
        "as" => [1 6220],
        "is" => [1 561, 0 3],
        "uis" => [1 27, 0 3],
        "luis" => [0 3],
    } listed {}, true, None),
    // IMPERATIVE_TU, from PRES_1_SG.
    relation!(IMPERATIVE_TU, [PRES_1_SG], [], none, false, None),
    // IMPERATIVE_NOUS, from PRES_1_PL.
    relation!(IMPERATIVE_NOUS, [PRES_1_PL], [], none, true, None),
    // IMPERATIVE_VOUS, from PRES_2_PL.
    relation!(IMPERATIVE_VOUS, [PRES_2_PL], [], none, true, None),
    // PARTICIPLE_PRES, from PRES_1_PL.
    relation!(PARTICIPLE_PRES, [PRES_1_PL], [], none, false, None),
    // PARTICIPLE_PAST, from INFINITIVE.
    relation!(PARTICIPLE_PAST, [INFINITIVE], [], none, true, None),
];
