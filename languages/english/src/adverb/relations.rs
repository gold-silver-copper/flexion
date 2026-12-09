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
    // ADVERB_COMP, from ADVERB_SUP.
    relation!(ADVERB_COMP, [ADVERB_SUP], [("~st~", "~re~"), ("~st~", "~r~"), ("~st", "~r"), ("~st", "~tter"), ("~t", "~e")], rules {
        "" => [0 10173, 2 127, 1 20, 4 3, 3 2],
        "d" => [0 119, 1 4],
        "wind" => [1 2],
        "e" => [0 156, 1 2],
        "pe" => [0 4, 1 2],
        "l" => [0 30, 1 2],
        "ill" => [1 2],
        "n" => [0 22, 1 4],
        "wn" => [1 3, 0 1],
        "t" => [2 127, 0 57, 1 5, 4 3, 3 2],
        "at" => [0 5],
        "et" => [0 4],
        "ft" => [0 7, 1 1],
        "ht" => [0 6],
        "nt" => [0 10],
        "rt" => [0 6],
        "st" => [2 127, 0 10, 1 4, 4 3, 3 2],
        "ast" => [0 4, 1 2],
        "best" => [3 2],
        "iest" => [2 87],
        "rst" => [4 3, 0 1],
        "y" => [0 9586, 1 1],
    } listed {
        3 => [
            "best",
        ],
        4 => [
            "worst",
        ],
    }, true, None),
    // ADVERB_SUP, from ADVERB_POS.
    relation!(ADVERB_SUP, [ADVERB_POS], [], none, false, None),
];
