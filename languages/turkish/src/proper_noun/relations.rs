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
        "" => [0 1363],
    } listed {}, true, None),
    // ACC_SG, from DAT_SG.
    relation!(ACC_SG, [DAT_SG], [("~a", "~I"), ("~a", "~u"), ("~a", "~ı"), ("~e", "~I")], rules {
        "" => [0 890, 3 576, 1 3, 2 2],
        "a" => [0 890, 1 3, 2 2],
        "a'a" => [1 2, 0 1],
        "ya" => [0 436],
        "e" => [3 576],
    } listed {}, true, None),
    // ACC_PL, from NOM_PL.
    relation!(ACC_PL, [NOM_PL], [("~", "~I")], rules {
        "" => [0 1374],
    } listed {}, true, None),
    // DAT_SG, from NOM_SG.
    relation!(DAT_SG, [NOM_SG], [], none, true, None),
    // DAT_PL, from NOM_PL.
    relation!(DAT_PL, [NOM_PL], [("~", "~A")], rules {
        "" => [0 1374],
    } listed {}, true, None),
    // LOC_SG, from NOM_SG.
    relation!(LOC_SG, [NOM_SG], [], none, true, None),
    // LOC_PL, from NOM_PL.
    relation!(LOC_PL, [NOM_PL], [("~", "~DA")], rules {
        "" => [0 1373],
    } listed {}, true, None),
    // ABL_SG, from LOC_SG.
    relation!(ABL_SG, [LOC_SG], [("~", "~n")], rules {
        "" => [0 1472],
    } listed {}, true, None),
    // ABL_PL, from NOM_PL.
    relation!(ABL_PL, [NOM_PL], [("~", "~DAn")], rules {
        "" => [0 1374],
    } listed {}, true, None),
    // GEN_SG, from ACC_SG.
    relation!(GEN_SG, [ACC_SG], [("~yI", "~nIn"), ("~", "~n")], rules {
        "" => [1 756, 0 715],
        "'i" => [1 238],
        "yi" => [0 278],
        "u" => [1 105, 0 71],
        "'u" => [1 101],
        "yu" => [0 71],
        "ü" => [1 54, 0 2],
        "'ü" => [1 53],
        "yü" => [0 2],
        "'ı" => [1 344],
        "yı" => [0 364, 1 1],
        "ğı" => [1 5],
    } listed {}, true, None),
    // GEN_PL, from NOM_PL.
    relation!(GEN_PL, [NOM_PL], [("~", "~In")], rules {
        "" => [0 1374],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG], [("~sI", "~m"), ("~", "~m")], rules {
        "" => [1 757, 0 646],
        "i" => [0 253, 1 243],
        "'i" => [1 240],
        "si" => [0 253],
        "'u" => [1 101],
        "su" => [0 70, 1 2],
        "ü" => [1 53, 0 2],
        "'ü" => [1 52],
        "sü" => [0 2],
        "'ı" => [1 347],
        "sı" => [0 321],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~n")], rules {
        "" => [0 1404],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG, from ACC_SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG, [ACC_SG], [("~yI", "~I"), ("~yI", "~sI"), ("~", "~")], rules {
        "" => [2 751, 1 643, 0 3],
        "'i" => [2 236],
        "yi" => [1 251, 0 1],
        "'u" => [2 101],
        "yu" => [1 70],
        "ü" => [2 54, 1 2],
        "'ü" => [2 53],
        "yü" => [1 2],
        "'ı" => [2 344],
        "yı" => [1 320, 0 2],
    } listed {
        0 => [
            "hilmi'yi", "malezya'yı", "mısır'yı",
        ],
    }, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG], [("~sI", "~mIz"), ("~", "~mIz")], rules {
        "" => [1 758, 0 646],
        "i" => [0 253, 1 243],
        "'i" => [1 240],
        "si" => [0 253],
        "'u" => [1 101],
        "su" => [0 70, 1 2],
        "ü" => [1 54, 0 2],
        "'ü" => [1 53],
        "sü" => [0 2],
        "'ı" => [1 347],
        "sı" => [0 321],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1PL.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIz")], rules {
        "" => [0 1404],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG], [("~'u", "~larI"), ("~sI", "~lArI"), ("~ğI", "~klArI"), ("~u", "~lArI"), ("~ı", "~lArI"), ("~", "~")], rules {
        "" => [5 1282, 1 99, 2 8, 0 4, 4 4, 3 3],
        "i" => [5 466, 1 26, 2 2],
        "'i" => [5 239],
        "si" => [5 227, 1 26],
        "'si" => [5 227],
        "esi" => [1 4],
        "isi" => [1 22],
        "ği" => [2 2],
        "u" => [5 153, 1 13, 0 4, 3 3, 2 1],
        "'u" => [5 96, 0 4],
        "su" => [5 57, 1 13, 3 2],
        "'su" => [5 57],
        "usu" => [1 11, 3 1],
        "'ü" => [5 53],
        "sü" => [1 2],
        "ı" => [5 610, 1 58, 2 5, 4 4],
        "'ı" => [5 347],
        "nı" => [4 2],
        "sı" => [5 263, 1 58],
        "'sı" => [5 263],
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
        "" => [0 1404],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_NOM_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_NOM_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIz")], rules {
        "" => [0 1404],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nI")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_3SG], [("~", "~nI")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzI")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzI")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nI")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~I")], rules {
        "" => [0 122],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ACC_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ACC_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzI")], rules {
        "" => [0 122],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nA")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_3SG, from PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_3SG, [PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG], [("~i", "~A"), ("~u", "~A"), ("~ü", "~A"), ("~ı", "~A")], rules {
        "" => [3 67, 0 30, 1 22, 2 3],
        "i" => [0 30],
        "u" => [1 22],
        "ü" => [2 3],
        "ı" => [3 67],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzA")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzA")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nA")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~A")], rules {
        "" => [0 122],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_DAT_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_DAT_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzA")], rules {
        "" => [0 122],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nDA")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_3SG, from PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_3SG, [PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG], [("~i", "~DA"), ("~u", "~DA"), ("~ü", "~DA"), ("~ı", "~DA")], rules {
        "" => [3 67, 0 30, 1 22, 2 3],
        "i" => [0 30],
        "u" => [1 22],
        "ü" => [2 3],
        "ı" => [3 67],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzdA")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzDA")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nDA")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~DA")], rules {
        "" => [0 122],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_LOC_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_LOC_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzDA")], rules {
        "" => [0 122],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nDAn")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_3SG, from PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_3SG, [PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG], [("~i", "~DAn"), ("~u", "~DAn"), ("~ü", "~DAn"), ("~ı", "~DAn")], rules {
        "" => [3 67, 0 30, 1 22, 2 3],
        "i" => [0 30],
        "u" => [1 22],
        "ü" => [2 3],
        "ı" => [3 67],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzdAn")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzDAn")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nDAn")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~DAn")], rules {
        "" => [0 122],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_ABL_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_ABL_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzDAn")], rules {
        "" => [0 122],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_2SG, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_2SG, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIn")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_3SG, from PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_3SG, [PROPER_NOUN_POSSESSIVE_ACC_ONE_3SG], [("~", "~n")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_1PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_1PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~", "~IzIn")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_2PL, from PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_2PL, [PROPER_NOUN_POSSESSIVE_NOM_ONE_1SG], [("~m", "~nIzIn")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_ONE_3PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIn")], rules {
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_MANY_1SG, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_MANY_1SG, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~", "~In")], rules {
        "" => [0 122],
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
        "" => [0 122],
    } listed {}, true, None),
    // PROPER_NOUN_POSSESSIVE_GEN_MANY_2PL, from PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG.
    relation!(PROPER_NOUN_POSSESSIVE_GEN_MANY_2PL, [PROPER_NOUN_POSSESSIVE_NOM_MANY_1SG], [("~m", "~nIzIn")], rules {
        "" => [0 122],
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
