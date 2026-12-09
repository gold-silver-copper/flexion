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
    relation!(ADVERB_COMP, [ADVERB_POS], [("~ssimē", "~us"), ("~uLter", "~iLius"), ("~ter", "~us"), ("~er", "~ius"), ("~rā", "~erius"), ("~e", "~ius"), ("~m", "~us"), ("~ē", "~ius"), ("~ē", "~us"), ("~ō", "~ius"), ("~", "~ius"), ("~", "~tius")], rules {
        "" => [7 294, 2 132, 3 78, 9 15, 0 14, 6 13, 8 10, 5 9, 4 4, 10 4, 1 2, 11 2],
        "e" => [5 9],
        "m" => [6 13],
        "r" => [2 132, 3 78, 10 4, 1 2],
        "per" => [10 2],
        "iter" => [2 132],
        "lter" => [1 2],
        "nter" => [3 77],
        "ā" => [4 4],
        "ē" => [7 294, 0 14, 8 10],
        "dē" => [7 30],
        "iē" => [8 9],
        "mē" => [0 14, 7 2],
        "rē" => [7 29],
        "sē" => [7 47],
        "tē" => [7 91, 8 1],
        "ō" => [9 15],
        "ū" => [11 2],
    } listed {}, true, None),
    // ADVERB_SUP, from ADVERB_COMP.
    relation!(ADVERB_SUP, [ADVERB_COMP], [("~perius", "~mmē"), ("~rius", "~erLimē"), ("~gis", "~ximē"), ("~ius", "~Limē"), ("~us", "~imē"), ("~us", "~ssimē")], rules {
        "" => [5 539, 3 11, 1 5, 0 2, 4 2, 2 1],
        "lius" => [5 71, 3 6],
        "cilius" => [3 5, 5 2],
        "rius" => [5 44, 1 5, 3 5, 0 2],
        "erius" => [3 5, 5 5, 0 2],
        "tius" => [5 192],
        "nus" => [4 2],
    } listed {}, false, None),
];
