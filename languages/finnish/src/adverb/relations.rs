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
    relation!(ADVERB_COMP, [ADVERB_POS], [], none, true, None),
    // ADVERB_SUP, from ADVERB_COMP.
    relation!(ADVERB_SUP, [ADVERB_COMP], [("~iimmin", "~eimmin"), ("~ammin", "~immin"), ("~emmin", "~immin"), ("~emmän", "~iten"), ("~immin", "~eimmin"), ("~ummin", "~iten"), ("~ämmin", "~immin"), ("~mmin", "~immin"), ("tae~", "tai~"), ("~de~", "~si~"), ("~e~", "~i~")], rules {
        "" => [2 1183, 1 509, 6 279, 7 73, 4 55, 10 17, 0 6, 9 4, 3 2, 5 2, 8 2],
        "a" => [10 5, 8 1],
        "e" => [10 2, 9 1],
        "i" => [10 2, 8 1],
        "in" => [2 1183, 1 509, 6 279, 7 73, 4 55, 0 6, 5 2, 9 1],
        "ammin" => [1 509],
        "emmin" => [2 1183, 7 1, 9 1],
        "immin" => [4 55, 0 6],
        "iimmin" => [0 6],
        "ommin" => [7 28],
        "ummin" => [7 29, 5 2],
        "ymmin" => [7 7],
        "ämmin" => [6 279, 7 1],
        "ömmin" => [7 7],
        "än" => [3 2, 9 1, 10 1],
        "ä" => [10 6, 9 1],
    } listed {
        5 => [
            "mieluummin",
        ],
        9 => [
            "pidemmälle", "pidemmällä", "pidempään",
        ],
    }, true, None),
];
