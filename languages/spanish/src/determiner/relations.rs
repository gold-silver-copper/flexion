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
    // M_PL, from F_SG.
    relation!(M_PL, [F_SG], [("~a", "~os"), ("~", "~es"), ("~", "~s")], rules {
        "" => [0 39, 1 3, 2 3],
        "l" => [1 2],
    } listed {
        0 => [
            "ella", "la",
        ],
        2 => [
            "ella", "la",
        ],
    }, true, None),
    // F_SG, from M_SG.
    relation!(F_SG, [M_SG], [("~os", "~as"), ("e~", "~a"), ("~e", "~a"), ("~o", "~a"), ("é~", "e~la"), ("~", "~"), ("~", "~la")], rules {
        "" => [3 38, 0 16, 2 6, 5 4, 1 2, 4 2, 6 2],
        "d" => [5 2],
        "e" => [2 6],
        "l" => [1 2, 4 2, 5 2, 6 2],
        "o" => [3 38],
        "s" => [0 16],
    } listed {}, false, None),
    // F_PL, from M_PL.
    relation!(F_PL, [M_PL], [("~os", "~as"), ("~", "~")], rules {
        "" => [0 39, 1 6],
        "es" => [1 3],
        "os" => [0 39],
    } listed {}, true, None),
];
