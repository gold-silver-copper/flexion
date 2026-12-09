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
    // M_PL, from M_SG.
    relation!(M_PL, [M_SG], [], none, true, None),
    // F_SG, from M_SG.
    relation!(F_SG, [M_SG], [], none, true, None),
    // F_PL, from M_PL.
    relation!(F_PL, [M_PL], [("~isene", "~esene"), ("~i~", "~e~"), ("~i", "~e")], rules {
        "" => [2 7986, 1 101, 0 5],
        "e" => [1 7, 0 5],
        "ene" => [0 5],
        "i" => [2 7986, 1 94],
        "ci" => [1 8],
        "li" => [1 18, 2 5],
        "gli" => [1 18],
        "oli" => [2 5],
        "mi" => [1 23, 2 1],
        "imi" => [1 23],
        "si" => [2 370, 1 38],
        "esi" => [2 73],
        "isi" => [1 38, 2 29],
        "cisi" => [2 12],
        "risi" => [2 7],
        "tisi" => [1 35],
        "rsi" => [2 60],
        "ssi" => [2 121],
        "usi" => [2 50],
        "ti" => [2 7606, 1 5],
        "ati" => [2 6220],
        "iti" => [2 687, 1 5],
        "titi" => [2 120, 1 5],
        "atiti" => [1 4, 2 4],
        "vi" => [1 2],
    } listed {}, true, None),
];
