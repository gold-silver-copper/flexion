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
pub(super) static RELATIONS: [Relation<'static>; 11] = [
    // NOM_PL, from NOM_SG.
    relation!(NOM_PL, [NOM_SG], [], none, true, None),
    // ACC_SG, from NOM_PL.
    relation!(ACC_SG, [NOM_PL], [("~lar", "~u"), ("~ler", "~i")], rules {
        "" => [0 3, 1 2],
    } listed {}, true, None),
    // ACC_PL, from NOM_PL.
    relation!(ACC_PL, [NOM_PL], [("~", "~i"), ("~", "~ı")], rules {
        "" => [1 4, 0 2],
    } listed {
        0 => [
            "beşler", "binler",
        ],
    }, true, None),
    // DAT_SG, from NOM_PL.
    relation!(DAT_SG, [NOM_PL], [("~lar", "~a"), ("~ler", "~e")], rules {
        "" => [0 4, 1 2],
    } listed {}, true, None),
    // DAT_PL, from NOM_PL.
    relation!(DAT_PL, [NOM_PL], [("~", "~a"), ("~", "~e")], rules {
        "" => [0 4, 1 2],
    } listed {
        1 => [
            "beşler", "binler",
        ],
    }, true, None),
    // LOC_SG, from NOM_SG.
    relation!(LOC_SG, [NOM_SG], [("~", "~da")], rules {
        "" => [0 3],
    } listed {}, true, None),
    // LOC_PL, from NOM_PL.
    relation!(LOC_PL, [NOM_PL], [("~", "~da"), ("~", "~de")], rules {
        "" => [0 4, 1 2],
    } listed {
        1 => [
            "beşler", "binler",
        ],
    }, true, None),
    // ABL_SG, from LOC_SG.
    relation!(ABL_SG, [LOC_SG], [("~", "~n")], rules {
        "" => [0 6],
    } listed {}, true, None),
    // ABL_PL, from NOM_PL.
    relation!(ABL_PL, [NOM_PL], [("~", "~dan"), ("~", "~den")], rules {
        "" => [0 4, 1 2],
    } listed {
        1 => [
            "beşler", "binler",
        ],
    }, true, None),
    // GEN_SG, from ACC_SG.
    relation!(GEN_SG, [ACC_SG], [("~", "~n")], rules {
        "" => [0 6],
    } listed {}, true, None),
    // GEN_PL, from NOM_PL.
    relation!(GEN_PL, [NOM_PL], [("~", "~in"), ("~", "~ın")], rules {
        "" => [1 4, 0 2],
    } listed {
        0 => [
            "beşler", "binler",
        ],
    }, true, None),
];
