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
pub(super) static RELATIONS: [Relation<'static>; 83] = [
    // NOM_PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(NOM_PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~Im", "~")], rules {
        "" => [0 1292],
    } listed {}, true, None),
    // ACC_SG, from DAT_SG.
    relation!(ACC_SG, [DAT_SG], [("~a", "~I"), ("~a", "~u"), ("~a", "~ı"), ("~e", "~I")], rules {
        "" => [0 846, 3 543, 1 3, 2 2],
        "a" => [0 846, 1 3, 2 2],
        "a'a" => [1 2, 0 1],
        "ya" => [0 418],
        "e" => [3 543],
    } listed {}, true, None),
    // ACC_PL, from NOM_PL.
    relation!(ACC_PL, [NOM_PL], [("~", "~I")], rules {
        "" => [0 1303],
    } listed {}, true, None),
    // DAT_SG, from NOM_SG.
    relation!(DAT_SG, [NOM_SG], [], none, true, None),
    // DAT_PL, from GEN_PL.
    relation!(DAT_PL, [GEN_PL], [("~In", "~A")], rules {
        "" => [0 1304],
    } listed {}, true, None),
    // LOC_SG, from DAT_SG.
    relation!(LOC_SG, [DAT_SG], [("~'A", "~DA"), ("~yA", "~dA"), ("~ğA", "~kDA"), ("~a", "~DA"), ("~a", "~dA"), ("~a", "~tA"), ("~e", "~De"), ("~e", "~de"), ("~e", "~tA")], rules {
        "" => [1 685, 3 401, 6 262, 4 12, 5 10, 2 8, 8 6, 0 4, 7 4],
        "a" => [1 417, 3 401, 4 12, 5 10, 2 6, 0 3],
        "'a" => [3 393, 4 12, 5 10, 0 3],
        "h'a" => [5 2],
        "n'a" => [3 123, 5 1],
        "t'a" => [3 35, 4 5],
        "kut'a" => [4 3],
        "ya" => [1 417, 3 1],
        "ğa" => [2 6],
        "e" => [1 268, 6 262, 8 6, 7 4, 2 2, 0 1],
        "'e" => [6 260, 8 5, 7 4, 0 1],
        "ye" => [1 268],
        "ğe" => [2 2],
    } listed {
        0 => [
            "aşil'e",
        ],
    }, true, None),
    // LOC_PL, from ABL_PL.
    relation!(LOC_PL, [ABL_PL], [("~n", "~")], rules {
        "" => [0 1303],
    } listed {}, true, None),
    // ABL_SG, from LOC_SG.
    relation!(ABL_SG, [LOC_SG], [("~", "~n")], rules {
        "" => [0 1395],
    } listed {}, true, None),
    // ABL_PL, from GEN_PL.
    relation!(ABL_PL, [GEN_PL], [("~In", "~DAn")], rules {
        "" => [0 1304],
    } listed {}, true, None),
    // GEN_SG, from ACC_SG.
    relation!(GEN_SG, [ACC_SG], [("~yI", "~nIn"), ("~", "~n")], rules {
        "" => [1 709, 0 685],
        "i" => [0 266, 1 226],
        "'i" => [1 221],
        "yi" => [0 266],
        "u" => [1 103, 0 66],
        "'u" => [1 99],
        "yu" => [0 66],
        "ü" => [1 50, 0 2],
        "'ü" => [1 49],
        "yü" => [0 2],
        "'ı" => [1 320],
        "yı" => [0 351, 1 1],
        "ğı" => [1 5],
    } listed {}, true, None),
    // GEN_PL, from ACC_PL.
    relation!(GEN_PL, [ACC_PL], [("~", "~n")], rules {
        "" => [0 1304],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG], [("~sI", "~m"), ("~", "~m")], rules {
        "" => [1 710, 0 621],
        "i" => [0 245, 1 226],
        "'i" => [1 223],
        "si" => [0 245],
        "'u" => [1 99],
        "su" => [0 65, 1 2],
        "ü" => [1 49, 0 2],
        "'ü" => [1 48],
        "sü" => [0 2],
        "'ı" => [1 323],
        "sı" => [0 309],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~n")], rules {
        "" => [0 1332],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG, from ACC_SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG, [ACC_SG], [("~yI", "~I"), ("~yI", "~sI"), ("~", "~")], rules {
        "" => [2 704, 1 618, 0 3],
        "'i" => [2 219],
        "yi" => [1 243, 0 1],
        "u" => [2 103, 1 65],
        "'u" => [2 99],
        "yu" => [1 65],
        "ü" => [2 50, 1 2],
        "'ü" => [2 49],
        "yü" => [1 2],
        "'ı" => [2 320],
        "yı" => [1 308, 0 2],
    } listed {
        0 => [
            "hilmi'yi", "malezya'yı", "mısır'yı",
        ],
    }, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG], [("~sI", "~mIz"), ("~", "~mIz")], rules {
        "" => [1 711, 0 621],
        "i" => [0 245, 1 226],
        "'i" => [1 223],
        "si" => [0 245],
        "'u" => [1 99],
        "su" => [0 65, 1 2],
        "ü" => [1 50, 0 2],
        "'ü" => [1 49],
        "sü" => [0 2],
        "'ı" => [1 323],
        "sı" => [0 309],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1PL.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIz")], rules {
        "" => [0 1332],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG], [("~'u", "~larI"), ("~sI", "~lArI"), ("~ğI", "~klArI"), ("~u", "~lArI"), ("~ı", "~lArI"), ("~", "~")], rules {
        "" => [5 1211, 1 98, 2 8, 0 4, 4 4, 3 3],
        "i" => [5 442, 1 25, 2 2],
        "'i" => [5 222],
        "si" => [5 220, 1 25],
        "'si" => [5 220],
        "esi" => [1 4],
        "isi" => [1 21],
        "ği" => [2 2],
        "u" => [5 146, 1 13, 0 4, 3 3, 2 1],
        "'u" => [5 94, 0 4],
        "su" => [5 52, 1 13, 3 2],
        "'su" => [5 52],
        "usu" => [1 11, 3 1],
        "'ü" => [5 49],
        "sü" => [1 2],
        "ı" => [5 574, 1 58, 2 5, 4 4],
        "'ı" => [5 323],
        "nı" => [4 2],
        "sı" => [5 251, 1 58],
        "'sı" => [5 251],
        "ası" => [1 4],
        "ısı" => [1 54],
        "ğı" => [2 5],
    } listed {
        2 => [
            "kavmiyetçiliği", "laikliği",
        ],
    }, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG, from NOM_SG.
    relation!(
        PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG,
        [NOM_SG],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_NOM_MANY_2SG, from GEN_PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_NOM_MANY_2SG,
        [GEN_PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_NOM_MANY_3SG, from ACC_PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_NOM_MANY_3SG,
        [ACC_PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_NOM_MANY_1PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_MANY_1PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~Iz")], rules {
        "" => [0 1332],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIz")], rules {
        "" => [0 1332],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_MANY_3PL, from ACC_PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_NOM_MANY_3PL,
        [ACC_PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_1SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_1SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~I")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nI")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG], [("~", "~nI")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzI")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzI")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nI")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~I")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_MANY_2SG, from PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_ACC_MANY_2SG,
        [PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_ACC_MANY_3SG, from PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_ACC_MANY_3SG,
        [PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_ACC_MANY_1PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_MANY_1PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~IzI")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzI")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_MANY_3PL, from PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_ACC_MANY_3PL,
        [PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_1SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_1SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~A")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_3SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_3SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG], [("~", "~nA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~A")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_MANY_2SG, from PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_DAT_MANY_2SG,
        [PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_DAT_MANY_3SG, from PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_DAT_MANY_3SG,
        [PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_DAT_MANY_1PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_MANY_1PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~IzA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_MANY_3PL, from PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_DAT_MANY_3PL,
        [PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_1SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_1SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~dA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nDA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_3SG, from PROPER_NOUN_POSSESSIVE_DAT_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_3SG, [PROPER_NOUN_POSSESSIVE_DAT_ONE_3SG], [("~a", "~DA"), ("~e", "~DA")], rules {
        "" => [0 89, 1 32],
        "a" => [0 89],
        "e" => [1 32],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzdA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzDA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nDA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~DA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_MANY_2SG, from PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_LOC_MANY_2SG,
        [PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_LOC_MANY_3SG, from PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_LOC_MANY_3SG,
        [PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_LOC_MANY_1PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_MANY_1PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~IzDA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzDA")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_MANY_3PL, from PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_LOC_MANY_3PL,
        [PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_1SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_1SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~dAn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nDAn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_3SG, from PROPER_NOUN_POSSESSIVE_DAT_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_3SG, [PROPER_NOUN_POSSESSIVE_DAT_ONE_3SG], [("~a", "~DAn"), ("~e", "~DAn")], rules {
        "" => [0 89, 1 32],
        "a" => [0 89],
        "e" => [1 32],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzdAn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzDAn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nDAn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~DAn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_MANY_2SG, from PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_ABL_MANY_2SG,
        [PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_ABL_MANY_3SG, from PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_ABL_MANY_3SG,
        [PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_ABL_MANY_1PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_MANY_1PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~IzDAn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzDAn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_MANY_3PL, from PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_ABL_MANY_3PL,
        [PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_1SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_1SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~In")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_3SG, from PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_3SG, [PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG], [("~", "~n")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzIn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzIn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~In")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_MANY_2SG, from PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_GEN_MANY_2SG,
        [PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_GEN_MANY_3SG, from PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_GEN_MANY_3SG,
        [PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // PROPER_NOUN_POSSESSIVE_GEN_MANY_1PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_MANY_1PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~IzIn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzIn")], rules {
        "" => [0 121],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_MANY_3PL, from PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL.
    relation!(
        PROPER_NOUN_POSSESSIVE_GEN_MANY_3PL,
        [PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL],
        [],
        none,
        true,
        None
    ),
];
