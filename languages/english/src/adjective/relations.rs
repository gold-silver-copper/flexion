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
    // ADJECTIVE_COMP, from ADJECTIVE_SUP.
    relation!(ADJECTIVE_COMP, [ADJECTIVE_SUP], [("~st~", "~re~"), ("~st~", "~r~"), ("~st", "~r"), ("~st", "~re"), ("~st", "~tMer")], rules {
        "" => [0 33488, 2 2610, 1 13, 3 2, 4 2],
        "a" => [0 73],
        "c" => [0 3178],
        "d" => [0 4116, 1 4],
        "ld" => [0 30, 1 2],
        "e" => [0 8360, 1 3],
        "pe" => [0 19, 1 2],
        "f" => [0 226],
        "g" => [0 1339],
        "h" => [0 1199],
        "i" => [0 107],
        "k" => [0 247],
        "l" => [0 3269],
        "n" => [0 3293, 1 2],
        "wn" => [0 29, 1 2],
        "o" => [0 124],
        "p" => [0 53],
        "r" => [0 382],
        "s" => [0 2669],
        "t" => [2 2610, 0 1976, 1 4, 3 2, 4 2],
        "at" => [0 29],
        "ct" => [0 32],
        "et" => [0 50, 1 1],
        "ft" => [0 17, 1 2],
        "ht" => [0 85],
        "it" => [0 46],
        "kt" => [0 6],
        "lt" => [0 34],
        "nt" => [0 1017],
        "ot" => [0 38],
        "pt" => [0 37],
        "rt" => [0 45],
        "st" => [2 2610, 0 512, 3 2, 4 2, 1 1],
        "ast" => [0 35, 1 1],
        "est" => [2 2610, 0 21, 4 2],
        "best" => [2 12, 4 2],
        "iest" => [2 1920, 0 1],
        "nest" => [2 46, 0 7],
        "west" => [2 15, 0 3],
        "ist" => [0 434],
        "ost" => [3 2, 0 1],
        "rst" => [0 3],
        "ust" => [0 17],
        "ut" => [0 19],
        "xt" => [0 5],
        "u" => [0 26],
        "w" => [0 27],
        "x" => [0 29],
        "y" => [0 2751],
    } listed {
        1 => [
            "longestlived",
        ],
        3 => [
            "most",
        ],
        4 => [
            "best",
        ],
    }, true, None),
    // ADJECTIVE_SUP, from ADJECTIVE_POS.
    relation!(ADJECTIVE_SUP, [ADJECTIVE_POS], [], none, false, None),
];
