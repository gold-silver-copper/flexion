//! Where a cell's form comes from: another cell's form of the word, changed.
//! A declension that writes `derived` in a cell takes the form this way, and so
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
pub(super) static RELATIONS: [Relation<'static>; 35] = [
    // NOM_M_PL, from NOM_F_PL.
    relation!(NOM_M_PL, [NOM_F_PL], [("~aevīs", "~īvīs"), ("eae~", "iī~"), ("~aec", "~īsce"), ("~ae~", "~ī~"), ("~ae", "~ī"), ("~", "~")], rules {
        "" => [4 30, 3 16, 5 14, 0 3, 2 3, 1 2],
        "a" => [5 4],
        "c" => [2 3],
        "e" => [4 30, 3 6, 5 3, 1 1],
        "ue" => [3 6, 5 1],
        "m" => [3 6, 1 1],
        "s" => [0 3, 5 3],
        "t" => [3 4, 5 4],
    } listed {
        0 => [
            "cuiaevīs", "utraevīs",
        ],
        5 => [
            "quaequae", "quaequaelibet",
        ],
    }, true, None),
    // NOM_F_SG, from NOM_M_SG.
    relation!(NOM_F_SG, [NOM_M_SG], [("~er~", "~ra~"), ("~is~", "~ae~"), ("~er", "~ra"), ("~ic", "~aec"), ("~is", "~a"), ("~is", "~ae"), ("~us", "~a"), ("~ī~", "~ae~"), ("~e", "~a"), ("~ī", "~a"), ("~", "~")], rules {
        "" => [10 12, 6 8, 7 7, 1 5, 4 5, 8 5, 0 4, 2 4, 3 4, 5 2, 9 2],
        "c" => [3 4],
        "e" => [8 5, 0 2, 1 2, 7 2, 10 1],
        "m" => [1 3, 7 3, 10 2],
        "r" => [2 4],
        "s" => [6 8, 4 5, 5 2, 10 2, 0 1],
        "is" => [4 5, 5 2, 10 2],
        "us" => [6 8],
        "t" => [10 4, 7 2, 0 1],
        "ī" => [9 2],
    } listed {
        1 => [
            "quisquamne", "quisque",
        ],
        7 => [
            "quīlibet",
        ],
        10 => [
            "aliquisquam", "quisquam", "quāliscumque",
        ],
    }, true, None),
    // NOM_F_PL, from NOM_N_PL.
    relation!(NOM_F_PL, [NOM_N_PL], [], none, false, None),
    // NOM_N_SG, from ACC_N_SG.
    relation!(NOM_N_SG, [ACC_N_SG], [("~", "~")], rules {
        "" => [0 64],
    } listed {}, true, None),
    // NOM_N_PL, from NOM_F_SG.
    relation!(NOM_N_PL, [NOM_F_SG], [("~idquidlibet", "~aequaelibet"), ("~idquid", "~aequae"), ("~", "~")], rules {
        "" => [2 55, 0 2, 1 2],
        "a" => [2 26],
        "d" => [1 2],
    } listed {
        0 => [
            "quidquidlibet",
        ],
        1 => [
            "quidquid",
        ],
    }, true, None),
    // GEN_M_SG, from GEN_F_SG.
    relation!(GEN_M_SG, [GEN_F_SG], [("~ae", "~ī"), ("~", "~")], rules {
        "" => [1 55, 0 8],
        "e" => [1 13, 0 8],
        "ae" => [0 8],
        "ue" => [1 8],
        "s" => [1 25],
    } listed {}, false, None),
    // GEN_M_PL, from NOM_F_PL.
    relation!(GEN_M_PL, [NOM_F_PL], [("~aequaelibet", "~ōrumquōrumlibet"), ("~aecumque", "~ōrumcumque"), ("~aelibet", "~ōrumlibet"), ("~aequae", "~ōrumquōrum"), ("~aeque", "~ōrumque"), ("~aevīs", "~ōrumvīs"), ("~aec", "~ōrunc"), ("~ae", "~ōrum"), ("~ēs", "~ium"), ("~a", "~ium")], rules {
        "" => [7 27, 9 4, 1 3, 3 3, 6 3, 8 3, 0 2, 2 2, 4 2, 5 2],
        "a" => [9 4],
        "c" => [6 3],
        "e" => [7 27, 1 3, 3 3, 4 2],
        "ae" => [7 27, 3 3],
        "equae" => [3 3],
        "ue" => [1 3, 4 2],
        "s" => [8 3, 5 2],
        "t" => [0 2, 2 2],
    } listed {}, false, None),
    // GEN_F_SG, from DAT_F_SG.
    relation!(GEN_F_SG, [DAT_F_SG], [("~cuilibet", "~uscuiuslibet"), ("~cumque", "~uscumque"), ("~ibimet", "~uīmet"), ("~libet", "~uslibet"), ("~quam", "~usquam"), ("~cui", "~uscuius"), ("~que", "~usque"), ("~vīs", "~usvīs"), ("~c", "~usce"), ("~", "~"), ("~", "~us")], rules {
        "" => [10 15, 9 9, 1 3, 5 3, 8 3, 0 2, 2 2, 3 2, 4 2, 6 2, 7 2],
        "c" => [8 3],
        "e" => [9 8, 1 3, 6 2],
        "ae" => [9 8],
        "ue" => [1 3, 6 2],
        "i" => [10 6, 5 3],
        "m" => [4 2],
        "s" => [7 2, 9 1],
        "t" => [0 2, 2 2, 3 2],
        "ī" => [10 9],
    } listed {
        5 => [
            "cuicui",
        ],
        9 => [
            "cuiaevīs",
        ],
    }, true, None),
    // GEN_F_PL, from NOM_F_PL.
    relation!(GEN_F_PL, [NOM_F_PL], [("~aequaelibet", "~ōrumquōrumlibet"), ("~aecumque", "~ārumcumque"), ("~aelibet", "~ārumlibet"), ("~aequae", "~ōrumquōrum"), ("~aeque", "~ārumque"), ("~aevīs", "~ārumvīs"), ("~aec", "~ārunc"), ("~ae", "~ārum"), ("~ēs", "~ium"), ("~a", "~ium")], rules {
        "" => [7 27, 9 4, 1 3, 6 3, 8 3, 0 2, 2 2, 3 2, 4 2, 5 2],
        "a" => [9 4],
        "c" => [6 3],
        "e" => [7 27, 1 3, 3 2, 4 2],
        "ae" => [7 27, 3 2],
        "ue" => [1 3, 4 2],
        "s" => [8 3, 5 2],
        "t" => [0 2, 2 2],
    } listed {
        3 => [
            "quaequae",
        ],
    }, true, None),
    // GEN_N_SG, from GEN_M_SG.
    relation!(GEN_N_SG, [GEN_M_SG], [], none, true, None),
    // GEN_N_PL, from GEN_M_PL.
    relation!(GEN_N_PL, [GEN_M_PL], [], none, true, None),
    // DAT_M_SG, from NOM_M_PL.
    relation!(DAT_M_SG, [NOM_M_PL], [("q~aequaelibet", "c~icuilibet"), ("q~aequae", "c~icui"), ("~quīnam", "~cuinam"), ("quī~", "cui~"), ("~quī", "~cui"), ("~sce", "~c"), ("q~ī", "c~i"), ("i~", "e~"), ("~ī", "~ō"), ("~", "~")], rules {
        "" => [9 15, 3 12, 4 8, 8 8, 5 3, 0 2, 1 2, 2 2, 6 2, 7 2],
        "e" => [3 5, 5 3, 1 2, 9 2],
        "ce" => [5 3],
        "m" => [3 4, 2 2, 7 1],
        "ī" => [9 10, 4 8, 8 8, 6 2, 7 1],
        "lī" => [9 4],
        "uī" => [4 8, 6 2, 8 2],
    } listed {
        9 => [
            "ipsīmet",
        ],
    }, false, None),
    // DAT_M_PL, from NOM_M_PL.
    relation!(DAT_M_PL, [NOM_M_PL], [("~aequaelibet", "~ibusquibuslibet"), ("~īcumque", "~ibuscumque"), ("~aequae", "~ibusquibus"), ("~smet", "~bīsmet"), ("~vīs", "~svīs"), ("~ēs", "~ibus"), ("~a", "~ibus"), ("~ī", "~ibus"), ("~", "~"), ("~", "~s")], rules {
        "" => [9 23, 7 6, 6 4, 5 3, 8 3, 0 2, 1 2, 2 2, 3 2, 4 2],
        "a" => [6 4],
        "e" => [8 3, 1 2, 2 2],
        "s" => [5 3, 4 2],
        "t" => [0 2, 3 2],
        "ī" => [9 23, 7 6],
        "uī" => [7 6, 9 4],
    } listed {
        9 => [
            "aliquī",
        ],
    }, false, None),
    // DAT_F_SG, from DAT_M_SG.
    relation!(DAT_F_SG, [DAT_M_SG], [("~ō", "~ae"), ("~", "~")], rules {
        "" => [1 61, 0 8],
        "ī" => [1 14],
        "ō" => [0 8],
    } listed {}, true, None),
    // DAT_F_PL, from DAT_M_PL.
    relation!(DAT_F_PL, [DAT_M_PL], [], none, true, None),
    // DAT_N_SG, from DAT_M_SG.
    relation!(DAT_N_SG, [DAT_M_SG], [], none, true, None),
    // DAT_N_PL, from DAT_M_PL.
    relation!(DAT_N_PL, [DAT_M_PL], [], none, true, None),
    // ACC_M_SG, from ABL_F_SG.
    relation!(ACC_M_SG, [ABL_F_SG], [("~ōquōlibet", "~idquidlibet"), ("~ōquam", "~emquam"), ("~ōquō", "~idquid"), ("~āc", "~unc"), ("~ā~", "~em~"), ("~ā~", "~en~"), ("~ā~", "~um~"), ("~ā", "~em"), ("~ā", "~um"), ("~", "~")], rules {
        "" => [8 19, 4 10, 7 10, 6 5, 3 4, 9 4, 5 3, 0 2, 1 2, 2 2],
        "c" => [3 4],
        "m" => [4 5, 1 2, 5 1],
        "t" => [9 3, 0 2, 4 2, 6 2],
        "ā" => [8 19, 7 10],
        "uā" => [7 10, 8 2],
        "ō" => [2 2],
    } listed {
        6 => [
            "cuiāvīs", "ipsāmet",
        ],
    }, false, None),
    // ACC_M_PL, from NOM_F_PL.
    relation!(ACC_M_PL, [NOM_F_PL], [("~aec", "~ōsce"), ("~ae~", "~ōs~"), ("~ae", "~ōs"), ("~ēs", "~īs"), ("~", "~")], rules {
        "" => [2 32, 1 20, 4 10, 0 3, 3 3],
        "a" => [4 4],
        "c" => [0 3],
        "e" => [2 32, 1 7, 4 2],
        "ae" => [2 32, 4 2],
        "ue" => [1 6],
        "m" => [1 6],
        "s" => [1 3, 3 3],
        "t" => [1 4, 4 4],
    } listed {
        4 => [
            "quaequae", "quaequaelibet",
        ],
    }, true, None),
    // ACC_F_SG, from NOM_F_SG.
    relation!(ACC_F_SG, [NOM_F_SG], [("~is~", "~em~"), ("~vīs", "~mvīs"), ("~ec", "~nc"), ("~e~", "~m~"), ("~e~", "~n~"), ("~e", "~m"), ("~", "~"), ("~", "~m")], rules {
        "" => [7 26, 3 5, 2 4, 6 4, 0 3, 4 3, 5 3, 1 2],
        "a" => [7 26],
        "c" => [2 4],
        "d" => [6 2],
        "e" => [5 3, 0 1, 3 1, 4 1],
        "m" => [3 4, 0 2, 4 1],
        "s" => [1 2, 4 1],
        "t" => [6 2],
    } listed {
        0 => [
            "aliquisquam", "quisquam", "quāliscumque",
        ],
        3 => [
            "quaeque",
        ],
    }, false, None),
    // ACC_F_PL, from ACC_M_PL.
    relation!(ACC_F_PL, [ACC_M_PL], [("quō~", "quā~"), ("~ōs", "~ās"), ("~ō~", "~ā~"), ("~", "~")], rules {
        "" => [1 32, 3 15, 0 12, 2 11],
        "a" => [3 4],
        "e" => [0 5, 2 5, 3 3],
        "m" => [0 4, 2 2],
        "s" => [1 32, 3 3, 2 2, 0 1],
        "īs" => [3 3, 2 2, 0 1],
        "ōs" => [1 32],
        "t" => [3 5, 0 2, 2 2],
    } listed {
        1 => [
            "quōs",
        ],
        2 => [
            "cuiōsvīs", "ipsōsmet", "utrōslibet", "utrōsvīs",
        ],
    }, true, None),
    // ACC_N_SG, from ACC_M_SG.
    relation!(ACC_N_SG, [ACC_M_SG], [("~em~", "~id~"), ("~em~", "~od~"), ("~en~", "~id~"), ("~em", "~id"), ("~em", "~od"), ("~nc", "~c"), ("~m", "~d"), ("~", "~")], rules {
        "" => [7 29, 0 6, 1 6, 3 6, 4 4, 6 4, 5 3, 2 2],
        "c" => [5 3],
        "e" => [0 3, 1 2, 7 2],
        "am" => [0 3, 1 2, 2 1],
        "em" => [3 6, 4 4, 7 1],
        "um" => [7 14, 6 4],
        "t" => [7 7, 1 2],
    } listed {
        0 => [
            "ecquemnam", "quemquamne", "quemque", "ūnumquemque",
        ],
        1 => [
            "ecquemnam",
        ],
        3 => [
            "aliquem", "quem",
        ],
        4 => [
            "aliquem", "ecquem", "quem",
        ],
        7 => [
            "nēminem",
        ],
    }, false, None),
    // ACC_N_PL, from NOM_N_PL.
    relation!(ACC_N_PL, [NOM_N_PL], [], none, true, None),
    // ABL_M_SG, from ACC_M_PL.
    relation!(ABL_M_SG, [ACC_M_PL], [("~aequaelibet", "~ōquōlibet"), ("~aequae", "~ōquō"), ("~snam", "~nam"), ("~svīs", "~vīs"), ("~sce", "~c"), ("~sc~", "~c~"), ("~sl~", "~l~"), ("~sq~", "~q~"), ("~s", "~")], rules {
        "" => [8 30, 5 5, 7 4, 2 3, 3 3, 4 3, 6 3, 0 2, 1 2],
        "e" => [5 5, 4 3, 7 3, 1 2],
        "ce" => [4 3],
        "m" => [2 3, 7 1],
        "s" => [8 30, 3 3],
        "īs" => [3 3, 8 1],
        "ōs" => [8 29],
        "t" => [6 3, 0 2],
    } listed {
        3 => [
            "cuiōsvīs",
        ],
    }, false, None),
    // ABL_M_PL, from DAT_M_PL.
    relation!(ABL_M_PL, [DAT_M_PL], [], none, true, None),
    // ABL_F_SG, from ABL_M_SG.
    relation!(ABL_F_SG, [ABL_M_SG], [("quō~", "quā~"), ("~ōc", "~āc"), ("~ō~", "~ā~"), ("~ō", "~ā"), ("~", "~")], rules {
        "" => [3 30, 0 12, 4 12, 2 8, 1 4],
        "c" => [1 4],
        "e" => [0 5, 2 2, 4 1],
        "m" => [0 4, 2 2, 4 2],
        "t" => [4 5, 0 2, 2 2],
        "ō" => [3 30, 4 2],
    } listed {
        2 => [
            "cuiōvīs", "ecquōnam", "ipsōmet", "utrōlibet", "utrōvīs",
        ],
        4 => [
            "quōquam", "quōquō", "quōquōlibet",
        ],
    }, true, None),
    // ABL_F_PL, from DAT_M_PL.
    relation!(ABL_F_PL, [DAT_M_PL], [], none, true, None),
    // ABL_N_SG, from ABL_M_SG.
    relation!(ABL_N_SG, [ABL_M_SG], [], none, true, None),
    // ABL_N_PL, from DAT_M_PL.
    relation!(ABL_N_PL, [DAT_M_PL], [], none, true, None),
    // VOC_M_SG, from NOM_M_SG.
    relation!(VOC_M_SG, [NOM_M_SG], [("~us", "~e"), ("~", "~")], rules {
        "" => [1 18, 0 7],
        "s" => [0 7, 1 3],
        "us" => [0 7],
    } listed {}, true, None),
    // VOC_M_PL, from NOM_M_PL.
    relation!(VOC_M_PL, [NOM_M_PL], [], none, true, None),
    // VOC_F_SG, from NOM_F_SG.
    relation!(VOC_F_SG, [NOM_F_SG], [], none, true, None),
    // VOC_F_PL, from NOM_F_PL.
    relation!(VOC_F_PL, [NOM_F_PL], [], none, true, None),
    // VOC_N_SG, from NOM_N_SG.
    relation!(VOC_N_SG, [NOM_N_SG], [], none, true, None),
    // VOC_N_PL, from NOM_N_PL.
    relation!(VOC_N_PL, [NOM_N_PL], [], none, true, None),
];
