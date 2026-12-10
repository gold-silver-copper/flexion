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
pub(super) static RELATIONS: [Relation<'static>; 15] = [
    // NOM_F, from NOM_N.
    relation!(NOM_F, [NOM_N], [("das~", "die~"), ("~s", "~"), ("~", "~"), ("~", "~e")], rules {
        "" => [1 13, 3 13, 2 6, 0 2],
        "e" => [2 6, 0 2],
        "n" => [3 8],
        "r" => [3 5],
        "s" => [1 13],
    } listed {}, true, None),
    // NOM_N, from NOM_M.
    relation!(NOM_N, [NOM_M], [], none, true, None),
    // NOM_PL, from NOM_F.
    relation!(NOM_PL, [NOM_F], [("~", "~"), ("~", "~n")], rules {
        "" => [0 24, 1 9],
        "ge" => [1 7],
    } listed {
        1 => [
            "dieselbe",
        ],
    }, true, None),
    // GEN_M, from NOM_N.
    relation!(GEN_M, [NOM_N], [("da~", "de~n"), ("~", "~"), ("~", "~es"), ("~", "~n")], rules {
        "" => [1 13, 2 13, 3 6, 0 2],
        "e" => [3 6, 0 2],
        "n" => [2 8],
        "r" => [2 5],
        "s" => [1 13],
    } listed {}, true, None),
    // GEN_F, from GEN_M.
    relation!(GEN_F, [GEN_M], [("des~", "der~"), ("~s", "~r"), ("~", "~")], rules {
        "" => [1 27, 2 6, 0 2],
        "n" => [2 6, 0 2],
        "s" => [1 27],
    } listed {}, true, None),
    // GEN_N, from GEN_M.
    relation!(GEN_N, [GEN_M], [], none, true, None),
    // GEN_PL, from GEN_F.
    relation!(GEN_PL, [GEN_F], [], none, true, None),
    // DAT_M, from GEN_M.
    relation!(DAT_M, [GEN_M], [("des~", "dem~"), ("~s", "~m"), ("~", "~")], rules {
        "" => [1 27, 2 6, 0 2],
        "n" => [2 6, 0 2],
        "s" => [1 27],
    } listed {}, true, None),
    // DAT_F, from GEN_F.
    relation!(DAT_F, [GEN_F], [], none, true, None),
    // DAT_N, from DAT_M.
    relation!(DAT_N, [DAT_M], [], none, true, None),
    // DAT_PL, from GEN_M.
    relation!(DAT_PL, [GEN_M], [("des~", "den~"), ("~s", "~n"), ("~", "~")], rules {
        "" => [1 25, 2 6, 0 2],
        "n" => [2 6, 0 2],
        "s" => [1 25],
    } listed {}, true, None),
    // ACC_M, from DAT_PL.
    relation!(ACC_M, [DAT_PL], [], none, true, None),
    // ACC_F, from NOM_F.
    relation!(ACC_F, [NOM_F], [], none, true, None),
    // ACC_N, from NOM_N.
    relation!(ACC_N, [NOM_N], [], none, true, None),
    // ACC_PL, from NOM_PL.
    relation!(ACC_PL, [NOM_PL], [], none, true, None),
];
