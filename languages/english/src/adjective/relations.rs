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
    // ADJECTIVE_COMP, from ADJECTIVE_POS.
    relation!(ADJECTIVE_COMP, [ADJECTIVE_POS], [], none, false, None),
    // ADJECTIVE_SUP, from ADJECTIVE_COMP.
    relation!(ADJECTIVE_SUP, [ADJECTIVE_COMP], [("~tMer", "~st"), ("~re~", "~st~"), ("~re", "~st"), ("~r~", "~st~"), ("~r", "~st")], rules {
        "" => [1 38643, 4 2745, 3 12, 0 2, 2 2],
        "a" => [1 75],
        "c" => [1 3699],
        "d" => [1 4820, 3 3],
        "ed" => [1 3976],
        "ld" => [1 34, 3 2],
        "e" => [1 9898, 3 3, 2 2],
        "pe" => [1 19, 3 2],
        "re" => [1 92, 2 2],
        "more" => [2 2],
        "f" => [1 241],
        "g" => [1 1557],
        "h" => [1 1289],
        "i" => [1 111],
        "k" => [1 273],
        "l" => [1 3814],
        "m" => [1 66],
        "n" => [1 3833, 3 2],
        "wn" => [1 33, 3 2],
        "o" => [1 137],
        "p" => [1 59],
        "r" => [4 2745, 1 433, 0 2],
        "ar" => [1 269],
        "er" => [4 2745, 1 124, 0 2],
        "der" => [4 90, 1 17],
        "ider" => [4 24],
        "nder" => [1 17, 4 11],
        "ender" => [1 12],
        "eer" => [1 12, 4 5],
        "ger" => [4 29, 1 9],
        "her" => [4 51, 1 12],
        "ier" => [4 2022, 1 6],
        "alier" => [4 9, 1 2],
        "ker" => [4 51, 1 10],
        "ter" => [4 110, 1 14, 0 2],
        "water" => [1 3],
        "better" => [0 2],
        "ver" => [1 17, 4 7],
        "zer" => [1 3],
        "ir" => [1 7],
        "or" => [1 25],
        "ur" => [1 7],
        "s" => [1 2904],
        "t" => [1 2304, 3 4],
        "ft" => [1 17, 3 2],
        "u" => [1 24],
        "w" => [1 29],
        "x" => [1 32],
        "y" => [1 3010],
    } listed {
        0 => [
            "better",
        ],
    }, true, None),
];
