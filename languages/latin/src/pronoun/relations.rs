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
    // NOM_M_PL, from ACC_F_PL.
    relation!(NOM_M_PL, [ACC_F_PL], [("~āsvīs", "~īvīs"), ("~āsce", "~īsce"), ("eās~", "iī~"), ("~ās~", "~ī~"), ("~ās", "~ī"), ("~īs", "~ēs"), ("~", "~")], rules {
        "" => [4 29, 3 16, 6 8, 1 3, 5 3, 0 2, 2 2],
        "a" => [6 4],
        "e" => [3 7, 1 3, 6 2],
        "ce" => [1 3],
        "ue" => [3 6],
        "m" => [3 5, 2 1],
        "s" => [4 29, 5 3, 0 2, 2 1],
        "ās" => [4 29, 2 1],
        "īs" => [5 3, 0 2],
        "t" => [3 4, 6 2],
    } listed {
        0 => [
            "cuiāsvīs",
        ],
    }, true, None),
    // NOM_F_SG, from NOM_N_PL.
    relation!(NOM_F_SG, [NOM_N_PL], [("~aequae", "~idquid"), ("~", "~")], rules {
        "" => [1 52, 0 2],
    } listed {
        0 => [
            "quaequae",
        ],
    }, true, None),
    // NOM_F_PL, from ACC_F_PL.
    relation!(NOM_F_PL, [ACC_F_PL], [("~āsce", "~aec"), ("~ās~", "~ae~"), ("~ās", "~ae"), ("~īs", "~ēs"), ("~", "~")], rules {
        "" => [2 31, 1 18, 4 8, 0 3, 3 3],
        "a" => [4 4],
        "e" => [1 7, 0 3, 4 2],
        "ce" => [0 3],
        "ue" => [1 6],
        "m" => [1 5],
        "s" => [2 31, 3 3, 1 2],
        "ās" => [2 31],
        "īs" => [3 3, 1 2],
        "t" => [1 4, 4 2],
    } listed {
        1 => [
            "cuiāsvīs", "quāsvīs",
        ],
    }, true, None),
    // NOM_N_SG, from ACC_N_SG.
    relation!(NOM_N_SG, [ACC_N_SG], [("~", "~")], rules {
        "" => [0 58],
    } listed {}, true, None),
    // NOM_N_PL, from NOM_F_PL.
    relation!(NOM_N_PL, [NOM_F_PL], [], none, false, None),
    // GEN_M_SG, from GEN_F_SG.
    relation!(GEN_M_SG, [GEN_F_SG], [("~ae", "~ī"), ("~", "~")], rules {
        "" => [1 50, 0 8],
        "e" => [1 12, 0 8],
        "ae" => [0 8],
        "ue" => [1 7],
        "s" => [1 24],
    } listed {}, false, None),
    // GEN_M_PL, from ACC_F_PL.
    relation!(GEN_M_PL, [ACC_F_PL], [("~āscumque", "~ōrumcumque"), ("~āslibet", "~ōrumlibet"), ("~aequae", "~ōrumquōrum"), ("~āsque", "~ōrumque"), ("~āsce", "~ōrunc"), ("~ās", "~ōrum"), ("~īs", "~ium"), ("~a", "~ium")], rules {
        "" => [5 27, 7 4, 0 3, 4 3, 6 3, 1 2, 2 2, 3 2],
        "a" => [7 4],
        "e" => [0 3, 4 3, 2 2, 3 2],
        "ce" => [4 3],
        "s" => [5 27, 6 3],
        "ās" => [5 27],
        "īs" => [6 3],
        "t" => [1 2],
    } listed {}, false, None),
    // GEN_F_SG, from DAT_F_SG.
    relation!(GEN_F_SG, [DAT_F_SG], [("~cumque", "~uscumque"), ("~ibimet", "~uīmet"), ("~libet", "~uslibet"), ("~quam", "~usquam"), ("~cui", "~uscuius"), ("~que", "~usque"), ("~c", "~usce"), ("~", "~"), ("~", "~us")], rules {
        "" => [8 15, 7 9, 0 3, 4 3, 6 3, 1 2, 2 2, 3 2, 5 2],
        "c" => [6 3],
        "e" => [7 8, 0 3, 5 2],
        "ae" => [7 8],
        "ue" => [0 3, 5 2],
        "i" => [8 6, 4 3],
        "m" => [3 2],
        "t" => [1 2, 2 2],
        "ī" => [8 9],
    } listed {
        4 => [
            "cuicui",
        ],
        7 => [
            "cuiaevīs",
        ],
    }, true, None),
    // GEN_F_PL, from ACC_F_PL.
    relation!(GEN_F_PL, [ACC_F_PL], [("~scumque", "~rumcumque"), ("~aequae", "~ōrumquōrum"), ("~slibet", "~rumlibet"), ("~sque", "~rumque"), ("~sce", "~runc"), ("~īs", "~ium"), ("~a", "~ium"), ("~s", "~rum")], rules {
        "" => [7 27, 6 4, 0 3, 4 3, 5 3, 1 2, 2 2, 3 2],
        "a" => [6 4],
        "e" => [0 3, 4 3, 1 2, 3 2],
        "ce" => [4 3],
        "s" => [7 27, 5 3],
        "ās" => [7 27],
        "īs" => [5 3],
        "t" => [2 2],
    } listed {}, true, None),
    // GEN_N_SG, from GEN_M_SG.
    relation!(GEN_N_SG, [GEN_M_SG], [], none, true, None),
    // GEN_N_PL, from GEN_M_PL.
    relation!(GEN_N_PL, [GEN_M_PL], [], none, true, None),
    // DAT_M_SG, from ABL_M_SG.
    relation!(DAT_M_SG, [ABL_M_SG], [("~quōnam", "~cuinam"), ("q~ōquō", "c~icui"), ("quō~", "cui~"), ("~quō", "~cui"), ("q~ō", "c~i"), ("~ōc", "~īc"), ("~ō~", "~ī~"), ("~ō", "~ī"), ("~", "~")], rules {
        "" => [2 12, 7 11, 8 11, 3 7, 6 4, 1 3, 5 3, 0 2, 4 2],
        "c" => [5 3],
        "e" => [2 5, 6 2, 8 1],
        "m" => [2 4, 0 2],
        "t" => [2 2, 6 2],
        "ō" => [7 11, 8 8, 3 7, 1 3, 4 2],
        "lō" => [7 4],
        "uō" => [3 7, 1 3, 4 2, 8 2],
    } listed {
        1 => [
            "quōquō",
        ],
    }, false, None),
    // DAT_M_PL, from ACC_F_PL.
    relation!(DAT_M_PL, [ACC_F_PL], [("~āscumque", "~ibuscumque"), ("~aequae", "~ibusquibus"), ("~smet", "~bīsmet"), ("eā~", "iī~"), ("~ās", "~ibus"), ("~ās", "~īs"), ("~ā~", "~ī~"), ("~īs", "~ibus"), ("~a", "~ibus")], rules {
        "" => [5 22, 6 7, 4 5, 8 4, 7 3, 0 2, 1 2, 2 2, 3 2],
        "a" => [8 4],
        "e" => [6 5, 0 2, 1 2],
        "s" => [5 22, 4 5, 7 3, 3 1],
        "uās" => [4 5, 5 4],
        "īs" => [7 3],
        "t" => [2 2, 6 2],
    } listed {
        4 => [
            "nesciōquās", "nēquās", "sīquās",
        ],
    }, false, None),
    // DAT_F_SG, from DAT_M_SG.
    relation!(DAT_F_SG, [DAT_M_SG], [("~ō", "~ae"), ("~", "~")], rules {
        "" => [1 55, 0 8],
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
    relation!(ACC_M_SG, [ABL_F_SG], [("~ōquam", "~emquam"), ("~ōquō", "~idquid"), ("~āc", "~unc"), ("~ā~", "~em~"), ("~ā~", "~en~"), ("~ā~", "~um~"), ("~ā", "~em"), ("~ā", "~um"), ("~", "~")], rules {
        "" => [7 19, 3 10, 6 9, 2 4, 5 4, 8 4, 0 2, 1 2, 4 2],
        "c" => [2 4],
        "m" => [3 5, 0 2],
        "t" => [8 3, 3 2, 5 2],
        "ā" => [7 19, 6 9],
        "uā" => [6 9, 7 2],
        "ō" => [1 2],
    } listed {
        3 => [
            "quālibet",
        ],
        5 => [
            "cuiāvīs", "ipsāmet", "utrālibet",
        ],
    }, true, None),
    // ACC_M_PL, from ACC_F_PL.
    relation!(ACC_M_PL, [ACC_F_PL], [("quā~", "quō~"), ("~ās", "~ōs"), ("~ā~", "~ō~"), ("~", "~")], rules {
        "" => [1 31, 3 13, 0 11, 2 10],
        "a" => [3 4],
        "e" => [0 5, 2 5, 3 3],
        "m" => [0 3, 2 2],
        "s" => [1 31, 3 3, 0 1, 2 1],
        "ās" => [1 31],
        "īs" => [3 3, 0 1, 2 1],
    } listed {
        1 => [
            "quās",
        ],
        2 => [
            "cuiāsvīs", "ipsāsmet", "utrāslibet",
        ],
    }, true, None),
    // ACC_F_SG, from ABL_F_SG.
    relation!(ACC_F_SG, [ABL_F_SG], [("~ōquam", "~emquam"), ("~ōquō", "~idquid"), ("~āc", "~anc"), ("~ā~", "~am~"), ("~ā~", "~an~"), ("~ā", "~am"), ("~", "~")], rules {
        "" => [5 28, 3 15, 2 4, 6 4, 0 2, 1 2, 4 2],
        "c" => [2 4],
        "e" => [3 5, 4 1],
        "m" => [3 5, 0 2],
        "t" => [3 4, 6 3],
        "ā" => [5 28],
        "ō" => [1 2],
    } listed {}, true, None),
    // ACC_F_PL, from ABL_F_SG.
    relation!(ACC_F_PL, [ABL_F_SG], [("~ōquō", "~aequae"), ("~nam", "~snam"), ("~vīs", "~svīs"), ("~c~", "~sc~"), ("~l~", "~sl~"), ("~q~", "~sq~"), ("~c", "~sce"), ("~", "~s")], rules {
        "" => [7 29, 3 5, 5 4, 1 3, 4 3, 6 3, 0 2, 2 2],
        "c" => [6 3],
        "e" => [3 5, 5 3],
        "m" => [1 3, 5 1],
        "s" => [2 2],
        "t" => [4 3],
        "ā" => [7 28],
        "ō" => [0 2],
    } listed {
        3 => [
            "quācumque", "quācunque", "utrācumque",
        ],
    }, true, None),
    // ACC_N_SG, from ACC_M_SG.
    relation!(ACC_N_SG, [ACC_M_SG], [("~em~", "~id~"), ("~em~", "~od~"), ("~em", "~id"), ("~em", "~od"), ("~nc", "~c"), ("~m", "~d"), ("~", "~")], rules {
        "" => [6 26, 1 6, 0 5, 2 5, 3 4, 5 4, 4 3],
        "c" => [4 3],
        "am" => [0 3, 1 2],
        "em" => [2 5, 3 4, 6 1],
        "um" => [6 14, 5 4],
    } listed {
        0 => [
            "ecquemnam", "quemquamne", "quemque",
        ],
        1 => [
            "ecquemnam", "quemcumque",
        ],
        2 => [
            "aliquem", "quem",
        ],
        3 => [
            "aliquem", "ecquem", "quem",
        ],
        6 => [
            "nēminem",
        ],
    }, false, None),
    // ACC_N_PL, from NOM_N_PL.
    relation!(ACC_N_PL, [NOM_N_PL], [], none, true, None),
    // ABL_M_SG, from NOM_M_SG.
    relation!(ABL_M_SG, [NOM_M_SG], [("~idquid", "~ōquō"), ("quī~", "quō~"), ("~er~", "~rō~"), ("~is~", "~ō~"), ("~ēmō", "~ūllō"), ("~er", "~rō"), ("~ic", "~ōc"), ("~is", "~ō"), ("~us", "~ō"), ("~e", "~ō"), ("~ī", "~ō")], rules {
        "" => [8 8, 1 6, 3 6, 7 6, 9 5, 5 4, 6 4, 2 3, 10 3, 0 2, 4 1],
        "c" => [6 4],
        "d" => [0 2],
        "e" => [9 5, 1 2, 2 2, 3 2],
        "m" => [3 4, 1 1],
        "r" => [5 4],
        "s" => [8 8, 7 6, 1 1],
        "is" => [7 6],
        "us" => [8 8],
        "ī" => [10 3],
    } listed {
        3 => [
            "quisquamne", "quisque",
        ],
    }, true, None),
    // ABL_M_PL, from DAT_M_PL.
    relation!(ABL_M_PL, [DAT_M_PL], [], none, true, None),
    // ABL_F_SG, from ABL_M_SG.
    relation!(ABL_F_SG, [ABL_M_SG], [("quō~", "quā~"), ("~ōc", "~āc"), ("~ō~", "~ā~"), ("~ō", "~ā"), ("~", "~")], rules {
        "" => [3 29, 0 11, 4 10, 2 7, 1 4],
        "c" => [1 4],
        "e" => [0 5, 2 2, 4 1],
        "ō" => [3 29, 4 2],
    } listed {
        2 => [
            "cuiōvīs", "ecquōnam", "ipsōmet", "utrōlibet",
        ],
        4 => [
            "quōquam", "quōquō",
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
        "" => [1 15, 0 7],
        "s" => [0 7, 1 2],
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
