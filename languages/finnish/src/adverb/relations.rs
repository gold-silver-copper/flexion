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
    relation!(ADVERB_SUP, [ADVERB_COMP], [("~ammalla", "~immalla"), ("~ammalle", "~immalle"), ("~ammalta", "~immalta"), ("~iimmin", "~eimmin"), ("~ammin", "~immin"), ("~emmin", "~immin"), ("~emmän", "~iten"), ("~immin", "~eimmin"), ("~ummin", "~iten"), ("~ämmin", "~immin"), ("~mmin", "~immin"), ("tae~", "tai~"), ("~de~", "~si~"), ("~e~", "~i~")], rules {
        "" => [5 1184, 4 509, 9 279, 10 73, 7 55, 13 20, 3 6, 12 5, 0 2, 1 2, 2 2, 6 2, 8 2, 11 2],
        "a" => [13 5, 0 2, 2 2, 11 1],
        "aa" => [13 4],
        "e" => [13 3, 1 2, 12 1],
        "i" => [13 2, 11 1],
        "n" => [5 1184, 4 509, 9 279, 10 73, 7 55, 3 6, 6 2, 8 2, 12 2, 13 1],
        "ammin" => [4 509],
        "emmin" => [5 1184, 10 1, 12 1],
        "immin" => [7 55, 3 6],
        "iimmin" => [3 6],
        "ommin" => [10 28],
        "ummin" => [10 29, 8 2],
        "ymmin" => [10 7],
        "ämmin" => [9 279, 10 1],
        "ömmin" => [10 7],
        "än" => [6 2, 12 1, 13 1],
        "ä" => [13 8, 12 2],
    } listed {
        0 => [
            "korkeammalla",
        ],
        1 => [
            "korkeammalle",
        ],
        2 => [
            "korkeammalta",
        ],
        8 => [
            "mieluummin",
        ],
    }, true, None),
];
