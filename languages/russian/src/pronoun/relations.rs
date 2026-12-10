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
pub(super) static RELATIONS: [Relation<'static>; 47] = [
    // NOM_M_ANIM, from NOM_M_INAN.
    relation!(NOM_M_ANIM, [NOM_M_INAN], [("~", "~")], rules {
        "" => [0 30],
    } listed {}, true, None),
    // NOM_F_ANIM, from GEN_F_ANIM.
    relation!(NOM_F_ANIM, [GEN_F_ANIM], [("~ей", "~я"), ("~ой", "~а"), ("~ой", "~ая")], rules {
        "" => [2 17, 0 7, 1 3],
        "ей" => [0 7],
        "ой" => [2 17, 1 3],
    } listed {}, true, None),
    // NOM_F_INAN, from NOM_F_ANIM.
    relation!(NOM_F_INAN, [NOM_F_ANIM], [], none, true, None),
    // NOM_N_ANIM, from PREP_M_ANIM.
    relation!(NOM_N_ANIM, [PREP_M_ANIM], [("~м", "~"), ("~м", "~е")], rules {
        "" => [1 16, 0 12],
        "ом" => [1 16, 0 3],
        "ём" => [0 5],
    } listed {
        0 => [
            "коем", "некоем", "никоем",
        ],
    }, true, None),
    // NOM_N_INAN, from NOM_N_ANIM.
    relation!(NOM_N_INAN, [NOM_N_ANIM], [], none, true, None),
    // NOM_PL_ANIM, from NOM_M_INAN.
    relation!(NOM_PL_ANIM, [NOM_M_INAN], [], none, false, None),
    // NOM_PL_INAN, from NOM_PL_ANIM.
    relation!(NOM_PL_INAN, [NOM_PL_ANIM], [], none, true, None),
    // GEN_M_ANIM, from GEN_F_ANIM.
    relation!(GEN_M_ANIM, [GEN_F_ANIM], [("~й", "~го")], rules {
        "" => [0 28],
    } listed {}, true, None),
    // GEN_M_INAN, from GEN_M_ANIM.
    relation!(GEN_M_INAN, [GEN_M_ANIM], [], none, true, None),
    // GEN_F_ANIM, from NOM_M_INAN.
    relation!(GEN_F_ANIM, [NOM_M_INAN], [], none, false, None),
    // GEN_F_INAN, from GEN_F_ANIM.
    relation!(GEN_F_INAN, [GEN_F_ANIM], [], none, true, None),
    // GEN_N_ANIM, from GEN_M_ANIM.
    relation!(GEN_N_ANIM, [GEN_M_ANIM], [], none, true, None),
    // GEN_N_INAN, from GEN_M_ANIM.
    relation!(GEN_N_INAN, [GEN_M_ANIM], [], none, true, None),
    // GEN_PL_ANIM, from NOM_PL_ANIM.
    relation!(GEN_PL_ANIM, [NOM_PL_ANIM], [], none, false, None),
    // GEN_PL_INAN, from GEN_PL_ANIM.
    relation!(GEN_PL_INAN, [GEN_PL_ANIM], [], none, true, None),
    // DAT_M_ANIM, from GEN_F_ANIM.
    relation!(DAT_M_ANIM, [GEN_F_ANIM], [("~й", "~му")], rules {
        "" => [0 28],
    } listed {}, true, None),
    // DAT_M_INAN, from DAT_M_ANIM.
    relation!(DAT_M_INAN, [DAT_M_ANIM], [], none, true, None),
    // DAT_F_ANIM, from GEN_F_ANIM.
    relation!(DAT_F_ANIM, [GEN_F_ANIM], [], none, true, None),
    // DAT_F_INAN, from GEN_F_ANIM.
    relation!(DAT_F_INAN, [GEN_F_ANIM], [], none, true, None),
    // DAT_N_ANIM, from DAT_M_ANIM.
    relation!(DAT_N_ANIM, [DAT_M_ANIM], [], none, true, None),
    // DAT_N_INAN, from DAT_M_ANIM.
    relation!(DAT_N_INAN, [DAT_M_ANIM], [], none, true, None),
    // DAT_PL_ANIM, from GEN_PL_ANIM.
    relation!(DAT_PL_ANIM, [GEN_PL_ANIM], [("~х", "~м")], rules {
        "" => [0 29],
    } listed {}, true, None),
    // DAT_PL_INAN, from DAT_PL_ANIM.
    relation!(DAT_PL_INAN, [DAT_PL_ANIM], [], none, true, None),
    // ACC_M_ANIM, from GEN_M_ANIM.
    relation!(ACC_M_ANIM, [GEN_M_ANIM], [], none, true, None),
    // ACC_M_INAN, from NOM_M_ANIM.
    relation!(ACC_M_INAN, [NOM_M_ANIM], [], none, true, None),
    // ACC_F_ANIM, from GEN_F_ANIM.
    relation!(ACC_F_ANIM, [GEN_F_ANIM], [("~ей", "~ю"), ("~ой", "~у"), ("~ой", "~ую")], rules {
        "" => [2 17, 0 7, 1 3],
        "ей" => [0 7],
        "ой" => [2 17, 1 3],
    } listed {}, true, None),
    // ACC_F_INAN, from ACC_F_ANIM.
    relation!(ACC_F_INAN, [ACC_F_ANIM], [], none, true, None),
    // ACC_N_ANIM, from NOM_N_ANIM.
    relation!(ACC_N_ANIM, [NOM_N_ANIM], [], none, true, None),
    // ACC_N_INAN, from NOM_N_ANIM.
    relation!(ACC_N_INAN, [NOM_N_ANIM], [], none, true, None),
    // ACC_PL_ANIM, from GEN_PL_ANIM.
    relation!(ACC_PL_ANIM, [GEN_PL_ANIM], [], none, true, None),
    // ACC_PL_INAN, from NOM_PL_ANIM.
    relation!(ACC_PL_INAN, [NOM_PL_ANIM], [], none, true, None),
    // INS_M_ANIM, from DAT_PL_ANIM.
    relation!(INS_M_ANIM, [DAT_PL_ANIM], [], none, true, None),
    // INS_M_INAN, from DAT_PL_ANIM.
    relation!(INS_M_INAN, [DAT_PL_ANIM], [], none, true, None),
    // INS_F_ANIM, from GEN_F_ANIM.
    relation!(INS_F_ANIM, [GEN_F_ANIM], [], none, true, None),
    // INS_F_INAN, from GEN_F_ANIM.
    relation!(INS_F_INAN, [GEN_F_ANIM], [], none, true, None),
    // INS_N_ANIM, from DAT_PL_ANIM.
    relation!(INS_N_ANIM, [DAT_PL_ANIM], [], none, true, None),
    // INS_N_INAN, from DAT_PL_ANIM.
    relation!(INS_N_INAN, [DAT_PL_ANIM], [], none, true, None),
    // INS_PL_ANIM, from GEN_PL_ANIM.
    relation!(INS_PL_ANIM, [GEN_PL_ANIM], [("~х", "~ми")], rules {
        "" => [0 29],
    } listed {}, true, None),
    // INS_PL_INAN, from INS_PL_ANIM.
    relation!(INS_PL_INAN, [INS_PL_ANIM], [], none, true, None),
    // PREP_M_ANIM, from GEN_F_ANIM.
    relation!(PREP_M_ANIM, [GEN_F_ANIM], [("~ей", "~ём"), ("~й", "~м")], rules {
        "" => [1 22, 0 6],
        "ей" => [0 6, 1 3],
        "ой" => [1 19],
    } listed {}, true, None),
    // PREP_M_INAN, from PREP_M_ANIM.
    relation!(PREP_M_INAN, [PREP_M_ANIM], [], none, true, None),
    // PREP_F_ANIM, from GEN_F_ANIM.
    relation!(PREP_F_ANIM, [GEN_F_ANIM], [], none, true, None),
    // PREP_F_INAN, from GEN_F_ANIM.
    relation!(PREP_F_INAN, [GEN_F_ANIM], [], none, true, None),
    // PREP_N_ANIM, from PREP_M_ANIM.
    relation!(PREP_N_ANIM, [PREP_M_ANIM], [], none, true, None),
    // PREP_N_INAN, from PREP_M_ANIM.
    relation!(PREP_N_INAN, [PREP_M_ANIM], [], none, true, None),
    // PREP_PL_ANIM, from GEN_PL_ANIM.
    relation!(PREP_PL_ANIM, [GEN_PL_ANIM], [], none, true, None),
    // PREP_PL_INAN, from GEN_PL_ANIM.
    relation!(PREP_PL_INAN, [GEN_PL_ANIM], [], none, true, None),
];
