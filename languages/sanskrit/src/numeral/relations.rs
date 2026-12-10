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
pub(super) static RELATIONS: [Relation<'static>; 71] = [
    // NOM_M_DU, from NOM_M_SG.
    relation!(NOM_M_DU, [NOM_M_SG], [("~ः", "~ौ")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // NOM_M_PL, from NOM_M_SG.
    relation!(NOM_M_PL, [NOM_M_SG], [("~ः", "~ाः")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // NOM_F_SG, from NOM_F_PL.
    relation!(NOM_F_SG, [NOM_F_PL], [("~यः", "~िः"), ("~ः", "~्")], rules {
        "" => [0 25, 1 18],
        "तः" => [1 18],
        "यः" => [0 25],
    } listed {}, true, None),
    // NOM_F_DU, from NOM_F_PL.
    relation!(NOM_F_DU, [NOM_F_PL], [("~यः", "~ी"), ("~ः", "~ौ")], rules {
        "" => [0 25, 1 18],
        "तः" => [1 18],
        "यः" => [0 25],
    } listed {}, true, None),
    // NOM_F_PL, from NOM_M_PL.
    relation!(NOM_F_PL, [NOM_M_PL], [("~", "~")], rules {
        "" => [0 13],
    } listed {}, true, None),
    // NOM_N_SG, from NOM_M_SG.
    relation!(NOM_N_SG, [NOM_M_SG], [("~ः", "~म्")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // NOM_N_DU, from NOM_M_SG.
    relation!(NOM_N_DU, [NOM_M_SG], [("~ः", "~े")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // NOM_N_PL, from ACC_M_PL.
    relation!(NOM_N_PL, [ACC_M_PL], [("~न्", "~णि"), ("~्", "~ि"), ("~", "~")], rules {
        "" => [2 13, 0 2, 1 2],
        "श" => [2 9],
    } listed {
        0 => [
            "त्रीन्",
        ],
    }, true, None),
    // ACC_M_SG, from NOM_N_SG.
    relation!(ACC_M_SG, [NOM_N_SG], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // ACC_M_DU, from NOM_M_DU.
    relation!(ACC_M_DU, [NOM_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // ACC_M_PL, from NOM_M_PL.
    relation!(ACC_M_PL, [NOM_M_PL], [("~ः", "~न्"), ("~", "~")], rules {
        "" => [1 13, 0 3],
        "ः" => [0 3],
        "श" => [1 9],
    } listed {}, true, None),
    // ACC_F_SG, from NOM_F_PL.
    relation!(ACC_F_SG, [NOM_F_PL], [("~यः", "~िम्"), ("~ः", "~म्")], rules {
        "" => [0 25, 1 18],
        "तः" => [1 18],
        "यः" => [0 25],
    } listed {}, true, None),
    // ACC_F_DU, from NOM_F_DU.
    relation!(ACC_F_DU, [NOM_F_DU], [], none, true, None),
    // ACC_F_PL, from NOM_F_PL.
    relation!(ACC_F_PL, [NOM_F_PL], [("~यः", "~ीः"), ("~", "~")], rules {
        "" => [1 33, 0 25],
        "तः" => [1 18],
        "यः" => [0 25],
        "श" => [1 9],
    } listed {}, true, None),
    // ACC_N_SG, from NOM_N_SG.
    relation!(ACC_N_SG, [NOM_N_SG], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // ACC_N_DU, from NOM_N_DU.
    relation!(ACC_N_DU, [NOM_N_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // ACC_N_PL, from NOM_N_PL.
    relation!(ACC_N_PL, [NOM_N_PL], [], none, true, None),
    // INS_M_SG, from NOM_M_SG.
    relation!(INS_M_SG, [NOM_M_SG], [("~ः", "~ेन")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // INS_M_DU, from NOM_M_SG.
    relation!(INS_M_DU, [NOM_M_SG], [("~ः", "~ाभ्याम्")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // INS_M_PL, from DAT_M_PL.
    relation!(INS_M_PL, [DAT_M_PL], [("~ेभ्यः", "~ैः"), ("~्यः", "~िः")], rules {
        "" => [1 15, 0 3],
    } listed {}, true, None),
    // INS_F_SG, from NOM_F_PL.
    relation!(INS_F_SG, [NOM_F_PL], [("~यः", "~्या"), ("~ः", "~ा")], rules {
        "" => [0 25, 1 18],
        "तः" => [1 18],
        "यः" => [0 25],
    } listed {}, true, None),
    // INS_F_DU, from NOM_F_PL.
    relation!(INS_F_DU, [NOM_F_PL], [("~तः", "~द्भ्याम्"), ("~यः", "~िभ्याम्")], rules {
        "" => [1 25, 0 18],
        "तः" => [0 18],
        "यः" => [1 25],
    } listed {}, true, None),
    // INS_F_PL, from NOM_F_PL.
    relation!(INS_F_PL, [NOM_F_PL], [("~्रः", "~ृभिः"), ("~तः", "~द्भिः"), ("~यः", "~िभिः"), ("~", "~भिः")], rules {
        "" => [2 25, 1 18, 3 11, 0 2],
        "ः" => [2 25, 1 18, 0 2],
        "तः" => [1 18],
        "यः" => [2 25],
        "रः" => [0 2],
        "श" => [3 9],
    } listed {}, true, None),
    // INS_N_SG, from INS_M_SG.
    relation!(INS_N_SG, [INS_M_SG], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // INS_N_DU, from INS_M_DU.
    relation!(INS_N_DU, [INS_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // INS_N_PL, from INS_M_PL.
    relation!(INS_N_PL, [INS_M_PL], [], none, true, None),
    // DAT_M_SG, from NOM_M_SG.
    relation!(DAT_M_SG, [NOM_M_SG], [("~ः", "~ाय")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // DAT_M_DU, from INS_M_DU.
    relation!(DAT_M_DU, [INS_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // DAT_M_PL, from LOC_M_PL.
    relation!(DAT_M_PL, [LOC_M_PL], [("~षु", "~भ्यः"), ("~सु", "~भ्यः")], rules {
        "" => [1 12, 0 5],
        "षु" => [0 5],
        "सु" => [1 12],
    } listed {}, false, None),
    // DAT_F_SG, from NOM_F_PL.
    relation!(DAT_F_SG, [NOM_F_PL], [("~ः", "~े")], rules {
        "" => [0 43],
    } listed {}, true, None),
    // DAT_F_DU, from INS_F_DU.
    relation!(DAT_F_DU, [INS_F_DU], [], none, true, None),
    // DAT_F_PL, from INS_F_PL.
    relation!(DAT_F_PL, [INS_F_PL], [("~िः", "~्यः")], rules {
        "" => [0 58],
    } listed {}, true, None),
    // DAT_N_SG, from DAT_M_SG.
    relation!(DAT_N_SG, [DAT_M_SG], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // DAT_N_DU, from INS_M_DU.
    relation!(DAT_N_DU, [INS_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // DAT_N_PL, from DAT_M_PL.
    relation!(DAT_N_PL, [DAT_M_PL], [], none, true, None),
    // ABL_M_SG, from NOM_M_SG.
    relation!(ABL_M_SG, [NOM_M_SG], [("~ः", "~ात्")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // ABL_M_DU, from INS_M_DU.
    relation!(ABL_M_DU, [INS_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // ABL_M_PL, from DAT_M_PL.
    relation!(ABL_M_PL, [DAT_M_PL], [], none, true, None),
    // ABL_F_SG, from NOM_F_PL.
    relation!(ABL_F_SG, [NOM_F_PL], [("~यः", "~ेः"), ("~", "~")], rules {
        "" => [0 25, 1 18],
        "तः" => [1 18],
        "यः" => [0 25],
    } listed {}, true, None),
    // ABL_F_DU, from INS_F_DU.
    relation!(ABL_F_DU, [INS_F_DU], [], none, true, None),
    // ABL_F_PL, from DAT_F_PL.
    relation!(ABL_F_PL, [DAT_F_PL], [], none, true, None),
    // ABL_N_SG, from ABL_M_SG.
    relation!(ABL_N_SG, [ABL_M_SG], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // ABL_N_DU, from INS_M_DU.
    relation!(ABL_N_DU, [INS_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // ABL_N_PL, from DAT_M_PL.
    relation!(ABL_N_PL, [DAT_M_PL], [], none, true, None),
    // GEN_M_SG, from NOM_M_SG.
    relation!(GEN_M_SG, [NOM_M_SG], [("~ः", "~स्य")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // GEN_M_DU, from NOM_M_SG.
    relation!(GEN_M_DU, [NOM_M_SG], [("~ः", "~योः")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // GEN_M_PL, from NOM_N_PL.
    relation!(GEN_M_PL, [NOM_N_PL], [("~ि", "~ाम्"), ("~", "~ानाम्")], rules {
        "" => [1 11, 0 3],
        "श" => [1 9],
        "ि" => [0 3],
    } listed {}, true, None),
    // GEN_F_SG, from ABL_F_SG.
    relation!(GEN_F_SG, [ABL_F_SG], [], none, true, None),
    // GEN_F_DU, from NOM_F_PL.
    relation!(GEN_F_DU, [NOM_F_PL], [("~यः", "~्योः"), ("~ः", "~ोः")], rules {
        "" => [0 25, 1 18],
        "तः" => [1 18],
        "यः" => [0 25],
    } listed {}, true, None),
    // GEN_F_PL, from NOM_F_PL.
    relation!(GEN_F_PL, [NOM_F_PL], [("~्रः", "~ृणाम्"), ("~यः", "~ीनाम्"), ("~ः", "~ाम्"), ("~", "~ानाम्")], rules {
        "" => [1 25, 2 18, 3 11, 0 2],
        "ः" => [1 25, 2 18, 0 2],
        "तः" => [2 18],
        "यः" => [1 25],
        "रः" => [0 2],
        "श" => [3 9],
    } listed {}, true, None),
    // GEN_N_SG, from GEN_M_SG.
    relation!(GEN_N_SG, [GEN_M_SG], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // GEN_N_DU, from GEN_M_DU.
    relation!(GEN_N_DU, [GEN_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // GEN_N_PL, from GEN_M_PL.
    relation!(GEN_N_PL, [GEN_M_PL], [], none, true, None),
    // LOC_M_SG, from NOM_N_DU.
    relation!(LOC_M_SG, [NOM_N_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // LOC_M_DU, from GEN_M_DU.
    relation!(LOC_M_DU, [GEN_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // LOC_M_PL, from NOM_M_PL.
    relation!(LOC_M_PL, [NOM_M_PL], [("~ाः", "~ेषु"), ("~", "~सु")], rules {
        "" => [1 12, 0 3],
        "ः" => [0 3],
        "श" => [1 9],
    } listed {}, true, None),
    // LOC_F_SG, from NOM_F_PL.
    relation!(LOC_F_SG, [NOM_F_PL], [("~यः", "~ौ"), ("~ः", "~ि")], rules {
        "" => [0 25, 1 18],
        "तः" => [1 18],
        "यः" => [0 25],
    } listed {}, true, None),
    // LOC_F_DU, from GEN_F_DU.
    relation!(LOC_F_DU, [GEN_F_DU], [], none, true, None),
    // LOC_F_PL, from NOM_F_PL.
    relation!(LOC_F_PL, [NOM_F_PL], [("~्रः", "~ृषु"), ("~यः", "~िषु"), ("~ः", "~्सु"), ("~", "~सु")], rules {
        "" => [1 25, 2 18, 3 12, 0 2],
        "ः" => [1 25, 2 18, 0 2],
        "तः" => [2 18],
        "यः" => [1 25],
        "रः" => [0 2],
        "श" => [3 9],
    } listed {}, true, None),
    // LOC_N_SG, from NOM_N_DU.
    relation!(LOC_N_SG, [NOM_N_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // LOC_N_DU, from GEN_M_DU.
    relation!(LOC_N_DU, [GEN_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // LOC_N_PL, from LOC_M_PL.
    relation!(LOC_N_PL, [LOC_M_PL], [], none, true, None),
    // VOC_M_SG, from NOM_M_SG.
    relation!(VOC_M_SG, [NOM_M_SG], [("~ः", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // VOC_M_DU, from NOM_M_DU.
    relation!(VOC_M_DU, [NOM_M_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // VOC_M_PL, from NOM_M_PL.
    relation!(VOC_M_PL, [NOM_M_PL], [], none, true, None),
    // VOC_F_SG, from NOM_F_SG.
    relation!(VOC_F_SG, [NOM_F_SG], [("~िः", "~े"), ("~", "~")], rules {
        "" => [0 25, 1 18],
        "ः" => [0 25],
        "्" => [1 18],
    } listed {}, true, None),
    // VOC_F_DU, from NOM_F_DU.
    relation!(VOC_F_DU, [NOM_F_DU], [], none, true, None),
    // VOC_F_PL, from NOM_F_PL.
    relation!(VOC_F_PL, [NOM_F_PL], [], none, true, None),
    // VOC_N_SG, from VOC_M_SG.
    relation!(VOC_N_SG, [VOC_M_SG], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // VOC_N_DU, from NOM_N_DU.
    relation!(VOC_N_DU, [NOM_N_DU], [("~", "~")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // VOC_N_PL, from NOM_N_PL.
    relation!(VOC_N_PL, [NOM_N_PL], [], none, true, None),
];
