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
    relation!(ADVERB_SUP, [ADVERB_COMP], [("tae~", "tai~"), ("~ammalla", "~immalla"), ("~ammalle", "~immalle"), ("~ammalta", "~immalta"), ("~ammin", "~immin"), ("~emmin", "~immin"), ("~emmälle", "~immälle"), ("~emmällä", "~immällä"), ("~emmältä", "~immältä"), ("~emmän", "~iten"), ("~empaa", "~impaa"), ("~iimmin", "~eimmin"), ("~immin", "~eimmin"), ("~mmin", "~immin"), ("~ummin", "~iten"), ("~ämmin", "~immin")], rules {
        "" => [5 1184, 4 509, 15 279, 13 73, 12 55, 11 6, 10 4, 6 3, 7 3, 8 3, 0 2, 1 2, 2 2, 3 2, 9 2, 14 2],
        "a" => [10 4, 1 2, 3 2, 0 1],
        "aa" => [10 4],
        "e" => [6 3, 2 2],
        "n" => [5 1184, 4 509, 15 279, 13 73, 12 55, 11 6, 9 2, 14 2],
        "ammin" => [4 509],
        "emmin" => [5 1184, 13 1],
        "immin" => [12 55, 11 6],
        "iimmin" => [11 6],
        "ommin" => [13 28],
        "ummin" => [13 29, 14 2],
        "ymmin" => [13 7],
        "ämmin" => [15 279, 13 1],
        "ömmin" => [13 7],
        "än" => [9 2],
        "ä" => [7 3, 8 3],
    } listed {
        14 => [
            "mieluummin",
        ],
    }, true, None),
];
