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
    relation!(ADVERB_COMP, [ADVERB_SUP], [("~st", "~r"), ("~st", "~tter"), ("~t", "~e")], rules {
        "" => [0 127, 2 3, 1 2],
        "best" => [1 2],
        "rst" => [2 3],
    } listed {
        1 => [
            "best",
        ],
    }, true, None),
    // ADVERB_SUP, from ADVERB_POS.
    relation!(ADVERB_SUP, [ADVERB_POS], [], none, false, None),
];
