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
pub(super) static RELATIONS: [Relation<'static>; 2] = [
    // ADVERB_COMP, from ADVERB_POS.
    relation!(ADVERB_COMP, [ADVERB_POS], [], none, false, None),
    // ADVERB_SUP, from ADVERB_COMP.
    relation!(ADVERB_SUP, [ADVERB_COMP], [("~tter", "~st"), ("~re~", "~st~"), ("~r~", "~st~"), ("~e", "~t"), ("~r", "~st")], rules {
        "" => [1 10162, 4 127, 2 20, 3 3, 0 2],
        "d" => [1 119, 2 4],
        "wind" => [2 2],
        "e" => [1 156, 3 3, 2 2],
        "pe" => [1 4, 2 2],
        "rse" => [3 3, 1 2],
        "l" => [1 29, 2 2],
        "ill" => [2 2],
        "n" => [1 22, 2 4],
        "wn" => [2 3, 1 1],
        "r" => [4 127, 1 20, 0 2],
        "her" => [1 6, 4 6],
        "ier" => [4 87],
        "tter" => [0 2, 1 1, 4 1],
        "t" => [1 57, 2 5],
        "y" => [1 9577, 2 1],
    } listed {
        0 => [
            "better",
        ],
    }, true, None),
];
