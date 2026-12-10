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
pub(super) static RELATIONS: [Relation<'static>; 4] = [
    // M_PL, from M_SG.
    relation!(M_PL, [M_SG], [], none, true, None),
    // F_SG, from M_SG.
    relation!(F_SG, [M_SG], [("~sore", "~ditrice"), ("~ore", "~rice"), ("~e", "~a"), ("~o", "~a"), ("~", "~")], rules {
        "" => [3 16242, 4 7893, 1 371, 2 24, 0 2],
        "a" => [4 167],
        "c" => [4 5],
        "d" => [4 4],
        "e" => [4 7291, 1 371, 2 24, 0 2],
        "ce" => [4 79],
        "de" => [4 146],
        "le" => [4 4050],
        "me" => [4 116],
        "ne" => [4 208, 2 22],
        "nne" => [4 81],
        "one" => [4 81, 2 22],
        "zione" => [4 22],
        "re" => [4 602, 1 371, 0 2, 2 2],
        "are" => [4 478],
        "bre" => [4 10],
        "ere" => [4 18, 2 1],
        "ore" => [1 371, 4 65, 0 2, 2 1],
        "iore" => [4 23],
        "lore" => [4 12],
        "more" => [4 4],
        "sore" => [4 10, 0 2],
        "tore" => [1 370, 4 10],
        "otore" => [1 13, 4 5],
        "tre" => [4 22],
        "se" => [4 558],
        "te" => [4 1467],
        "g" => [4 6],
        "h" => [4 4],
        "i" => [4 79],
        "l" => [4 4],
        "n" => [4 9],
        "o" => [3 16242, 4 214],
        "urbo" => [4 2, 3 1],
        "co" => [3 5357, 4 17],
        "aco" => [3 63, 4 3],
        "cco" => [3 37, 4 5],
        "ico" => [3 4950, 4 3],
        "oco" => [3 9, 4 3],
        "do" => [3 255, 4 10],
        "ngo" => [3 18, 4 3],
        "io" => [3 1028, 4 37],
        "dio" => [3 15, 4 7],
        "gio" => [3 27, 4 8],
        "lio" => [3 17, 4 6],
        "rio" => [3 628, 4 3],
        "lo" => [3 405, 4 14],
        "ilo" => [3 90],
        "imo" => [3 623],
        "smo" => [4 4, 3 3],
        "umo" => [4 2, 3 1],
        "itigno" => [4 2],
        "po" => [3 42, 4 8],
        "mpo" => [4 3],
        "ro" => [3 541, 4 22],
        "fero" => [3 105],
        "peso" => [3 3, 4 3],
        "oso" => [3 905],
        "sso" => [3 101, 4 9],
        "ato" => [3 2307, 4 4],
        "ddito" => [4 2, 3 1],
        "nto" => [3 99, 4 13],
        "mento" => [4 7, 3 2],
        "sto" => [3 93, 4 8],
        "iposto" => [4 4, 3 2],
        "petto" => [3 3, 4 3],
        "utto" => [3 7, 4 3],
        "vo" => [3 857],
        "r" => [4 8],
        "s" => [4 10],
        "t" => [4 10],
        "u" => [4 12],
        "x" => [4 9],
        "y" => [4 5],
        "à" => [4 8],
        "è" => [4 4],
        "é" => [4 19],
        "ì" => [4 3],
        "ò" => [4 5],
        "ù" => [4 7],
    } listed {}, true, None),
    // F_PL, from M_SG.
    relation!(F_PL, [M_SG], [], none, true, None),
    // SUPERLATIVE, from M_PL.
    relation!(SUPERLATIVE, [M_PL], [("~ri", "~errimo"), ("~", "~ssimo")], rules {
        "" => [1 436, 0 4],
        "ri" => [1 28, 0 4],
    } listed {}, false, None),
];
