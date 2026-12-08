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
    relation!(NOM_M_PL, [NOM_F_PL], [("~aedecimae", "~īdecimī"), ("~ae", "~ī"), ("~", "~")], rules {
        "" => [1 105, 0 7, 2 3],
        "cimae" => [0 7, 1 3],
        "nae" => [1 36],
        "s" => [2 2],
    } listed {}, true, None),
    // NOM_F_SG, from NOM_M_SG.
    relation!(NOM_F_SG, [NOM_M_SG], [("~usdecimus", "~adecima"), ("~us", "~a"), ("~", "~")], rules {
        "" => [1 96, 0 7, 2 4],
        "e" => [2 2],
        "s" => [1 96, 0 7],
        "cimus" => [0 7, 1 3],
    } listed {}, true, None),
    // NOM_F_PL, from NOM_F_SG.
    relation!(NOM_F_PL, [NOM_F_SG], [("~decima", "~edecimae"), ("~", "~e")], rules {
        "" => [1 97, 0 7],
        "cima" => [0 7, 1 3],
        "na" => [1 36],
    } listed {}, true, None),
    // NOM_N_SG, from NOM_M_SG.
    relation!(NOM_N_SG, [NOM_M_SG], [("~sdecimus", "~mdecimum"), ("~s", "~m"), ("~", "~")], rules {
        "" => [1 96, 0 7, 2 4],
        "e" => [2 2],
        "s" => [1 96, 0 7],
        "cimus" => [0 7, 1 3],
    } listed {}, true, None),
    // NOM_N_PL, from NOM_F_SG.
    relation!(NOM_N_PL, [NOM_F_SG], [], none, true, None),
    // GEN_M_SG, from NOM_M_PL.
    relation!(GEN_M_SG, [NOM_M_PL], [], none, true, None),
    // GEN_M_PL, from NOM_M_PL.
    relation!(GEN_M_PL, [NOM_M_PL], [("~īdecimī", "~ōrumdecimōrum"), ("~ae", "~ārum"), ("~ēs", "~ium"), ("~o", "~ōrum"), ("~ī", "~um"), ("~ī", "~ōrum")], rules {
        "" => [5 71, 4 34, 0 7, 2 2, 1 1, 3 1],
        "s" => [2 2],
        "ī" => [5 71, 4 34, 0 7],
        "lī" => [5 7],
        "mī" => [5 46, 0 7],
        "cimī" => [0 7, 5 3],
        "simī" => [5 41],
        "nī" => [4 34, 5 2],
        "tī" => [5 12],
    } listed {}, true, None),
    // GEN_F_SG, from NOM_F_PL.
    relation!(GEN_F_SG, [NOM_F_PL], [], none, true, None),
    // GEN_F_PL, from NOM_M_PL.
    relation!(GEN_F_PL, [NOM_M_PL], [("~īdecimī", "~ārumdecimārum"), ("~ae", "~ārum"), ("~ēs", "~ium"), ("~o", "~ārum"), ("~ī", "~um"), ("~ī", "~ārum")], rules {
        "" => [5 71, 4 34, 0 7, 2 2, 1 1, 3 1],
        "s" => [2 2],
        "ī" => [5 71, 4 34, 0 7],
        "lī" => [5 7],
        "mī" => [5 46, 0 7],
        "cimī" => [0 7, 5 3],
        "simī" => [5 41],
        "nī" => [4 34, 5 2],
        "tī" => [5 12],
    } listed {}, true, None),
    // GEN_N_SG, from NOM_M_PL.
    relation!(GEN_N_SG, [NOM_M_PL], [], none, true, None),
    // GEN_N_PL, from GEN_M_PL.
    relation!(GEN_N_PL, [GEN_M_PL], [], none, true, None),
    // DAT_M_SG, from NOM_M_SG.
    relation!(DAT_M_SG, [NOM_M_SG], [("~usdecimus", "~ōdecimō"), ("~us", "~ō"), ("~", "~")], rules {
        "" => [1 95, 0 7, 2 2],
        "e" => [2 2],
        "cimus" => [0 7, 1 3],
        "nus" => [1 35],
    } listed {}, true, None),
    // DAT_M_PL, from NOM_F_PL.
    relation!(DAT_M_PL, [NOM_F_PL], [("~aedecimae", "~īsdecimīs"), ("~ae", "~īs"), ("~ēs", "~ibus")], rules {
        "" => [1 106, 0 7, 2 2],
        "cimae" => [0 7, 1 3],
        "s" => [2 2],
    } listed {}, true, None),
    // DAT_F_SG, from NOM_F_PL.
    relation!(DAT_F_SG, [NOM_F_PL], [], none, true, None),
    // DAT_F_PL, from DAT_M_PL.
    relation!(DAT_F_PL, [DAT_M_PL], [], none, true, None),
    // DAT_N_SG, from DAT_M_SG.
    relation!(DAT_N_SG, [DAT_M_SG], [], none, true, None),
    // DAT_N_PL, from DAT_M_PL.
    relation!(DAT_N_PL, [DAT_M_PL], [], none, true, None),
    // ACC_M_SG, from NOM_N_SG.
    relation!(ACC_M_SG, [NOM_N_SG], [], none, true, None),
    // ACC_M_PL, from ACC_F_PL.
    relation!(ACC_M_PL, [ACC_F_PL], [("~āsdecimās", "~ōsdecimōs"), ("~ās", "~ōs"), ("~", "~")], rules {
        "" => [1 106, 0 7, 2 3],
        "cimās" => [0 7, 1 3],
        "nās" => [1 36],
        "īs" => [2 2],
    } listed {}, true, None),
    // ACC_F_SG, from NOM_F_SG.
    relation!(ACC_F_SG, [NOM_F_SG], [("~decima", "~mdecimam"), ("~", "~"), ("~", "~m")], rules {
        "" => [2 97, 0 7, 1 2],
        "cima" => [0 7, 2 3],
        "na" => [2 36],
        "e" => [1 2],
    } listed {}, true, None),
    // ACC_F_PL, from NOM_F_PL.
    relation!(ACC_F_PL, [NOM_F_PL], [("~aedecimae", "~āsdecimās"), ("~ae", "~ās"), ("~ēs", "~īs")], rules {
        "" => [1 107, 0 7, 2 2],
        "cimae" => [0 7, 1 3],
        "s" => [2 2],
    } listed {}, true, None),
    // ACC_N_SG, from NOM_N_SG.
    relation!(ACC_N_SG, [NOM_N_SG], [], none, true, None),
    // ACC_N_PL, from NOM_F_SG.
    relation!(ACC_N_PL, [NOM_F_SG], [], none, true, None),
    // ABL_M_SG, from DAT_M_SG.
    relation!(ABL_M_SG, [DAT_M_SG], [], none, false, None),
    // ABL_M_PL, from DAT_M_PL.
    relation!(ABL_M_PL, [DAT_M_PL], [], none, true, None),
    // ABL_F_SG, from NOM_F_SG.
    relation!(ABL_F_SG, [NOM_F_SG], [("~adecima", "~ādecimā"), ("~a", "~ā"), ("~", "~")], rules {
        "" => [1 97, 0 7, 2 2],
        "cima" => [0 7, 1 3],
        "na" => [1 36],
        "e" => [2 2],
    } listed {}, true, None),
    // ABL_F_PL, from DAT_M_PL.
    relation!(ABL_F_PL, [DAT_M_PL], [], none, true, None),
    // ABL_N_SG, from DAT_M_SG.
    relation!(ABL_N_SG, [DAT_M_SG], [], none, false, None),
    // ABL_N_PL, from DAT_M_PL.
    relation!(ABL_N_PL, [DAT_M_PL], [], none, true, None),
    // VOC_M_SG, from NOM_M_SG.
    relation!(VOC_M_SG, [NOM_M_SG], [("~usdecimus", "~edecime"), ("~us", "~e"), ("~", "~")], rules {
        "" => [1 96, 0 7, 2 4],
        "e" => [2 2],
        "s" => [1 96, 0 7],
        "cimus" => [0 7, 1 3],
    } listed {}, true, None),
    // VOC_M_PL, from NOM_M_PL.
    relation!(VOC_M_PL, [NOM_M_PL], [], none, true, None),
    // VOC_F_SG, from NOM_F_SG.
    relation!(VOC_F_SG, [NOM_F_SG], [], none, true, None),
    // VOC_F_PL, from NOM_F_PL.
    relation!(VOC_F_PL, [NOM_F_PL], [], none, true, None),
    // VOC_N_SG, from NOM_N_SG.
    relation!(VOC_N_SG, [NOM_N_SG], [], none, true, None),
    // VOC_N_PL, from NOM_F_SG.
    relation!(VOC_N_PL, [NOM_F_SG], [], none, true, None),
];
