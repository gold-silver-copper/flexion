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
pub(super) static RELATIONS: [Relation<'static>; 3] = [
    // M_PL, from F_PL.
    relation!(M_PL, [F_PL], [("~les", "~s"), ("~es", "~s"), ("~", "~")], rules {
        "" => [1 17, 2 7, 0 2],
        "ites" => [1 13],
    } listed {
        2 => [
            "ces", "des", "les", "tes",
        ],
    }, true, None),
    // F_SG, from M_SG.
    relation!(F_SG, [M_SG], [("~on", "~a"), ("~", "~e"), ("~", "~le")], rules {
        "" => [1 17, 0 4, 2 3],
        "l" => [2 3],
        "on" => [0 4],
        "un" => [1 11],
    } listed {}, true, None),
    // F_PL, from M_SG.
    relation!(F_PL, [M_SG], [("~tredit", "~sdites"), ("mon~", "mes~es"), ("son~", "ses~es"), ("ton~", "tes~es"), ("~dit", "~sdites"), ("~on", "~es"), ("~s", "~es"), ("~", "~es"), ("~", "~les"), ("~", "~s")], rules {
        "" => [6 6, 7 5, 0 4, 5 3, 1 2, 2 2, 3 2, 4 2, 8 2, 9 2],
        "e" => [9 2],
        "l" => [8 2],
        "n" => [5 3, 7 3],
        "s" => [6 6],
        "edit" => [0 4],
    } listed {
        5 => [
            "ton",
        ],
    }, true, None),
];
