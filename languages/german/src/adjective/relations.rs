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
pub(super) static RELATIONS: [Relation<'static>; 146] = [
    // STRONG_NOM_M, from STRONG_NOM_F.
    relation!(STRONG_NOM_M, [STRONG_NOM_F], [("~", "~r")], rules {
        "" => [0 14863],
    } listed {}, true, None),
    // STRONG_NOM_F, from PREDICATIVE_POS.
    relation!(STRONG_NOM_F, [PREDICATIVE_POS], [], none, false, None),
    // STRONG_NOM_N, from STRONG_NOM_F.
    relation!(STRONG_NOM_N, [STRONG_NOM_F], [("~", "~s")], rules {
        "" => [0 14863],
    } listed {}, true, None),
    // STRONG_NOM_PL, from STRONG_NOM_F.
    relation!(STRONG_NOM_PL, [STRONG_NOM_F], [], none, true, None),
    // STRONG_GEN_M, from STRONG_NOM_F.
    relation!(STRONG_GEN_M, [STRONG_NOM_F], [("~", "~n")], rules {
        "" => [0 14863],
    } listed {}, true, None),
    // STRONG_GEN_F, from STRONG_NOM_M.
    relation!(STRONG_GEN_F, [STRONG_NOM_M], [], none, true, None),
    // STRONG_GEN_N, from STRONG_GEN_M.
    relation!(STRONG_GEN_N, [STRONG_GEN_M], [], none, true, None),
    // STRONG_GEN_PL, from STRONG_NOM_M.
    relation!(STRONG_GEN_PL, [STRONG_NOM_M], [], none, true, None),
    // STRONG_DAT_M, from STRONG_NOM_F.
    relation!(STRONG_DAT_M, [STRONG_NOM_F], [("~", "~m")], rules {
        "" => [0 14863],
    } listed {}, true, None),
    // STRONG_DAT_F, from STRONG_NOM_M.
    relation!(STRONG_DAT_F, [STRONG_NOM_M], [], none, true, None),
    // STRONG_DAT_N, from STRONG_DAT_M.
    relation!(STRONG_DAT_N, [STRONG_DAT_M], [], none, true, None),
    // STRONG_DAT_PL, from STRONG_GEN_M.
    relation!(STRONG_DAT_PL, [STRONG_GEN_M], [], none, true, None),
    // STRONG_ACC_M, from STRONG_GEN_M.
    relation!(STRONG_ACC_M, [STRONG_GEN_M], [], none, true, None),
    // STRONG_ACC_F, from STRONG_NOM_F.
    relation!(STRONG_ACC_F, [STRONG_NOM_F], [], none, true, None),
    // STRONG_ACC_N, from STRONG_NOM_N.
    relation!(STRONG_ACC_N, [STRONG_NOM_N], [], none, true, None),
    // STRONG_ACC_PL, from STRONG_NOM_F.
    relation!(STRONG_ACC_PL, [STRONG_NOM_F], [], none, true, None),
    // WEAK_NOM_M, from STRONG_NOM_F.
    relation!(WEAK_NOM_M, [STRONG_NOM_F], [], none, true, None),
    // WEAK_NOM_F, from STRONG_NOM_F.
    relation!(WEAK_NOM_F, [STRONG_NOM_F], [], none, true, None),
    // WEAK_NOM_N, from STRONG_NOM_F.
    relation!(WEAK_NOM_N, [STRONG_NOM_F], [], none, true, None),
    // WEAK_NOM_PL, from STRONG_GEN_M.
    relation!(WEAK_NOM_PL, [STRONG_GEN_M], [], none, true, None),
    // WEAK_GEN_M, from STRONG_GEN_M.
    relation!(WEAK_GEN_M, [STRONG_GEN_M], [], none, true, None),
    // WEAK_GEN_F, from STRONG_GEN_M.
    relation!(WEAK_GEN_F, [STRONG_GEN_M], [], none, true, None),
    // WEAK_GEN_N, from STRONG_GEN_M.
    relation!(WEAK_GEN_N, [STRONG_GEN_M], [], none, true, None),
    // WEAK_GEN_PL, from STRONG_GEN_M.
    relation!(WEAK_GEN_PL, [STRONG_GEN_M], [], none, true, None),
    // WEAK_DAT_M, from STRONG_GEN_M.
    relation!(WEAK_DAT_M, [STRONG_GEN_M], [], none, true, None),
    // WEAK_DAT_F, from STRONG_GEN_M.
    relation!(WEAK_DAT_F, [STRONG_GEN_M], [], none, true, None),
    // WEAK_DAT_N, from STRONG_GEN_M.
    relation!(WEAK_DAT_N, [STRONG_GEN_M], [], none, true, None),
    // WEAK_DAT_PL, from STRONG_GEN_M.
    relation!(WEAK_DAT_PL, [STRONG_GEN_M], [], none, true, None),
    // WEAK_ACC_M, from STRONG_GEN_M.
    relation!(WEAK_ACC_M, [STRONG_GEN_M], [], none, true, None),
    // WEAK_ACC_F, from STRONG_NOM_F.
    relation!(WEAK_ACC_F, [STRONG_NOM_F], [], none, true, None),
    // WEAK_ACC_N, from STRONG_NOM_F.
    relation!(WEAK_ACC_N, [STRONG_NOM_F], [], none, true, None),
    // WEAK_ACC_PL, from STRONG_GEN_M.
    relation!(WEAK_ACC_PL, [STRONG_GEN_M], [], none, true, None),
    // MIXED_NOM_M, from STRONG_NOM_M.
    relation!(MIXED_NOM_M, [STRONG_NOM_M], [], none, true, None),
    // MIXED_NOM_F, from STRONG_NOM_F.
    relation!(MIXED_NOM_F, [STRONG_NOM_F], [], none, true, None),
    // MIXED_NOM_N, from STRONG_NOM_N.
    relation!(MIXED_NOM_N, [STRONG_NOM_N], [], none, true, None),
    // MIXED_NOM_PL, from STRONG_GEN_M.
    relation!(MIXED_NOM_PL, [STRONG_GEN_M], [], none, true, None),
    // MIXED_GEN_M, from STRONG_GEN_M.
    relation!(MIXED_GEN_M, [STRONG_GEN_M], [], none, true, None),
    // MIXED_GEN_F, from STRONG_GEN_M.
    relation!(MIXED_GEN_F, [STRONG_GEN_M], [], none, true, None),
    // MIXED_GEN_N, from STRONG_GEN_M.
    relation!(MIXED_GEN_N, [STRONG_GEN_M], [], none, true, None),
    // MIXED_GEN_PL, from STRONG_GEN_M.
    relation!(MIXED_GEN_PL, [STRONG_GEN_M], [], none, true, None),
    // MIXED_DAT_M, from STRONG_GEN_M.
    relation!(MIXED_DAT_M, [STRONG_GEN_M], [], none, true, None),
    // MIXED_DAT_F, from STRONG_GEN_M.
    relation!(MIXED_DAT_F, [STRONG_GEN_M], [], none, true, None),
    // MIXED_DAT_N, from STRONG_GEN_M.
    relation!(MIXED_DAT_N, [STRONG_GEN_M], [], none, true, None),
    // MIXED_DAT_PL, from STRONG_GEN_M.
    relation!(MIXED_DAT_PL, [STRONG_GEN_M], [], none, true, None),
    // MIXED_ACC_M, from STRONG_GEN_M.
    relation!(MIXED_ACC_M, [STRONG_GEN_M], [], none, true, None),
    // MIXED_ACC_F, from STRONG_NOM_F.
    relation!(MIXED_ACC_F, [STRONG_NOM_F], [], none, true, None),
    // MIXED_ACC_N, from STRONG_NOM_N.
    relation!(MIXED_ACC_N, [STRONG_NOM_N], [], none, true, None),
    // MIXED_ACC_PL, from STRONG_GEN_M.
    relation!(MIXED_ACC_PL, [STRONG_GEN_M], [], none, true, None),
    // COMPARATIVE_STRONG_NOM_M, from STRONG_NOM_F.
    relation!(COMPARATIVE_STRONG_NOM_M, [STRONG_NOM_F], [("a~", "ä~rer"), ("ku~", "kü~rer"), ("na~", "nä~rer"), ("ro~", "rö~rer"), ("~", "~rer"), ("~ache", "~ächerer"), ("~ahe", "~äherer"), ("~anke", "~änkerer"), ("~arke", "~ärkerer"), ("~arme", "~ärmerer"), ("~arze", "~ärzerer"), ("~ele", "~lerer"), ("~ere", "~rerer"), ("~ohe", "~öherer"), ("~oße", "~ößerer"), ("~uge", "~ügerer"), ("~unde", "~ünderer")], rules {
        "" => [4 5633, 9 19, 6 6, 11 5, 15 4, 0 3, 5 3, 7 3, 10 3, 12 3, 16 3, 1 2, 2 2, 3 2, 8 2, 13 2, 14 2],
        "de" => [4 319, 16 3],
        "unde" => [4 4, 16 3],
        "ge" => [4 1360, 15 4, 0 1],
        "ige" => [4 1344],
        "uge" => [15 4, 4 1],
        "he" => [4 1435, 6 6, 5 3, 2 2, 13 2, 3 1],
        "ahe" => [6 6, 4 3, 2 2],
        "che" => [4 1413, 5 3],
        "ache" => [4 5, 5 3],
        "ohe" => [4 5, 13 2],
        "ke" => [4 38, 7 3, 8 2],
        "ranke" => [7 3, 4 1],
        "le" => [4 338, 11 5],
        "ele" => [11 5, 4 4],
        "me" => [4 101, 9 19, 0 1],
        "ame" => [4 60],
        "rme" => [9 19, 4 15, 0 1],
        "ne" => [4 254],
        "re" => [4 282, 12 3],
        "se" => [4 254],
        "ze" => [4 5, 10 3, 1 2],
        "ße" => [4 18, 14 2],
    } listed {}, true, None),
    // COMPARATIVE_STRONG_NOM_F, from COMPARATIVE_STRONG_NOM_M.
    relation!(COMPARATIVE_STRONG_NOM_F, [COMPARATIVE_STRONG_NOM_M], [("~r", "~")], rules {
        "" => [0 5716],
    } listed {}, true, None),
    // COMPARATIVE_STRONG_NOM_N, from COMPARATIVE_STRONG_NOM_M.
    relation!(COMPARATIVE_STRONG_NOM_N, [COMPARATIVE_STRONG_NOM_M], [("~r", "~s")], rules {
        "" => [0 5716],
    } listed {}, true, None),
    // COMPARATIVE_STRONG_NOM_PL, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_STRONG_NOM_PL,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_GEN_M, from COMPARATIVE_STRONG_NOM_M.
    relation!(COMPARATIVE_STRONG_GEN_M, [COMPARATIVE_STRONG_NOM_M], [("~r", "~n")], rules {
        "" => [0 5716],
    } listed {}, true, None),
    // COMPARATIVE_STRONG_GEN_F, from COMPARATIVE_STRONG_NOM_M.
    relation!(
        COMPARATIVE_STRONG_GEN_F,
        [COMPARATIVE_STRONG_NOM_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_GEN_N, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_STRONG_GEN_N,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_GEN_PL, from COMPARATIVE_STRONG_NOM_M.
    relation!(
        COMPARATIVE_STRONG_GEN_PL,
        [COMPARATIVE_STRONG_NOM_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_DAT_M, from COMPARATIVE_STRONG_NOM_M.
    relation!(COMPARATIVE_STRONG_DAT_M, [COMPARATIVE_STRONG_NOM_M], [("~r", "~m")], rules {
        "" => [0 5716],
    } listed {}, true, None),
    // COMPARATIVE_STRONG_DAT_F, from COMPARATIVE_STRONG_NOM_M.
    relation!(
        COMPARATIVE_STRONG_DAT_F,
        [COMPARATIVE_STRONG_NOM_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_DAT_N, from COMPARATIVE_STRONG_DAT_M.
    relation!(
        COMPARATIVE_STRONG_DAT_N,
        [COMPARATIVE_STRONG_DAT_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_DAT_PL, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_STRONG_DAT_PL,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_ACC_M, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_STRONG_ACC_M,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_ACC_F, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_STRONG_ACC_F,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_ACC_N, from COMPARATIVE_STRONG_NOM_N.
    relation!(
        COMPARATIVE_STRONG_ACC_N,
        [COMPARATIVE_STRONG_NOM_N],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_STRONG_ACC_PL, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_STRONG_ACC_PL,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_NOM_M, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_WEAK_NOM_M,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_NOM_F, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_WEAK_NOM_F,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_NOM_N, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_WEAK_NOM_N,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_NOM_PL, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_NOM_PL,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_GEN_M, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_GEN_M,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_GEN_F, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_GEN_F,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_GEN_N, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_GEN_N,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_GEN_PL, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_GEN_PL,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_DAT_M, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_DAT_M,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_DAT_F, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_DAT_F,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_DAT_N, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_DAT_N,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_DAT_PL, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_DAT_PL,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_ACC_M, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_ACC_M,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_ACC_F, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_WEAK_ACC_F,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_ACC_N, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_WEAK_ACC_N,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_WEAK_ACC_PL, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_WEAK_ACC_PL,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_NOM_M, from COMPARATIVE_STRONG_NOM_M.
    relation!(
        COMPARATIVE_MIXED_NOM_M,
        [COMPARATIVE_STRONG_NOM_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_NOM_F, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_MIXED_NOM_F,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_NOM_N, from COMPARATIVE_STRONG_NOM_N.
    relation!(
        COMPARATIVE_MIXED_NOM_N,
        [COMPARATIVE_STRONG_NOM_N],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_NOM_PL, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_NOM_PL,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_GEN_M, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_GEN_M,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_GEN_F, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_GEN_F,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_GEN_N, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_GEN_N,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_GEN_PL, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_GEN_PL,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_DAT_M, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_DAT_M,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_DAT_F, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_DAT_F,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_DAT_N, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_DAT_N,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_DAT_PL, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_DAT_PL,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_ACC_M, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_ACC_M,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_ACC_F, from COMPARATIVE_STRONG_NOM_F.
    relation!(
        COMPARATIVE_MIXED_ACC_F,
        [COMPARATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_ACC_N, from COMPARATIVE_STRONG_NOM_N.
    relation!(
        COMPARATIVE_MIXED_ACC_N,
        [COMPARATIVE_STRONG_NOM_N],
        [],
        none,
        true,
        None
    ),
    // COMPARATIVE_MIXED_ACC_PL, from COMPARATIVE_STRONG_GEN_M.
    relation!(
        COMPARATIVE_MIXED_ACC_PL,
        [COMPARATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_NOM_M, from PREDICATIVE_POS.
    relation!(SUPERLATIVE_STRONG_NOM_M, [PREDICATIVE_POS], [("a~", "ä~ster"), ("gu~", "bes~er"), ("ku~", "kü~ester"), ("~", "~ester"), ("~", "~ster"), ("~ach", "~ächster"), ("~ah", "~ächster"), ("~ank", "~änkster"), ("~ark", "~ärkster"), ("~arm", "~ärmster"), ("~arz", "~ärzester"), ("~e", "~ster"), ("~och", "~öchster"), ("~oß", "~ößter"), ("~ug", "~ügster"), ("~und", "~ündester"), ("~ß", "~ssester")], rules {
        "" => [4 4352, 3 1260, 9 19, 11 16, 6 8, 16 5, 1 4, 7 4, 14 4, 5 3, 8 3, 10 3, 15 3, 0 2, 2 2, 12 2, 13 2],
        "b" => [4 15],
        "d" => [4 248, 3 48, 15 3],
        "id" => [3 12],
        "ld" => [3 4],
        "md" => [3 8],
        "nd" => [4 247, 3 14, 15 3],
        "end" => [4 225, 3 4],
        "ind" => [3 3],
        "und" => [3 4, 15 3],
        "e" => [4 42, 11 16],
        "de" => [4 23],
        "f" => [4 29, 3 1],
        "g" => [4 1353, 14 4, 0 1],
        "ig" => [4 1344],
        "ug" => [14 4],
        "h" => [4 1403, 3 29, 6 8, 5 3, 12 2],
        "ah" => [6 8, 4 2],
        "ch" => [4 1385, 3 28, 5 3, 12 2],
        "ach" => [4 5, 5 3],
        "ich" => [4 630],
        "och" => [12 2],
        "sch" => [4 745, 3 28],
        "isch" => [4 744, 3 5],
        "frisch" => [3 5],
        "rsch" => [3 8],
        "tsch" => [3 5],
        "i" => [3 11],
        "k" => [4 24, 3 9, 7 4, 8 3],
        "ck" => [4 8],
        "ank" => [4 5, 7 4],
        "rk" => [4 4, 8 3],
        "sk" => [3 8],
        "l" => [4 339],
        "m" => [4 101, 9 19, 0 1],
        "am" => [4 60],
        "rm" => [9 19, 4 15, 0 1],
        "n" => [4 253, 1 1],
        "r" => [4 279],
        "s" => [3 241],
        "t" => [3 847, 4 124, 1 3],
        "bt" => [3 19],
        "et" => [4 42, 3 5],
        "ret" => [3 4],
        "tet" => [4 23],
        "ft" => [3 137],
        "gt" => [3 28, 4 18],
        "agt" => [3 8],
        "egt" => [3 9],
        "igt" => [4 18, 3 1],
        "ht" => [3 75, 1 1, 4 1],
        "kt" => [3 47],
        "lt" => [3 21, 4 20],
        "elt" => [4 20, 3 2],
        "llt" => [3 8],
        "mt" => [3 20],
        "nt" => [3 152, 1 1],
        "rt" => [3 164, 4 42],
        "dert" => [4 7],
        "gert" => [4 4],
        "hert" => [4 6],
        "iert" => [3 93, 4 1],
        "tert" => [4 12],
        "wert" => [3 33],
        "st" => [3 71],
        "zt" => [3 22],
        "u" => [3 36],
        "v" => [4 134],
        "w" => [3 6],
        "x" => [3 9],
        "z" => [3 5, 10 3, 2 2],
        "ß" => [3 18, 16 5, 13 2],
        "äß" => [3 11],
    } listed {}, false, None),
    // SUPERLATIVE_STRONG_NOM_F, from SUPERLATIVE_STRONG_NOM_M.
    relation!(SUPERLATIVE_STRONG_NOM_F, [SUPERLATIVE_STRONG_NOM_M], [("~r", "~")], rules {
        "" => [0 5719],
    } listed {}, true, None),
    // SUPERLATIVE_STRONG_NOM_N, from SUPERLATIVE_STRONG_NOM_M.
    relation!(SUPERLATIVE_STRONG_NOM_N, [SUPERLATIVE_STRONG_NOM_M], [("~r", "~s")], rules {
        "" => [0 5719],
    } listed {}, true, None),
    // SUPERLATIVE_STRONG_NOM_PL, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_STRONG_NOM_PL,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_GEN_M, from SUPERLATIVE_STRONG_NOM_M.
    relation!(SUPERLATIVE_STRONG_GEN_M, [SUPERLATIVE_STRONG_NOM_M], [("~r", "~n")], rules {
        "" => [0 5719],
    } listed {}, true, None),
    // SUPERLATIVE_STRONG_GEN_F, from SUPERLATIVE_STRONG_NOM_M.
    relation!(
        SUPERLATIVE_STRONG_GEN_F,
        [SUPERLATIVE_STRONG_NOM_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_GEN_N, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_STRONG_GEN_N,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_GEN_PL, from SUPERLATIVE_STRONG_NOM_M.
    relation!(
        SUPERLATIVE_STRONG_GEN_PL,
        [SUPERLATIVE_STRONG_NOM_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_DAT_M, from SUPERLATIVE_STRONG_NOM_M.
    relation!(SUPERLATIVE_STRONG_DAT_M, [SUPERLATIVE_STRONG_NOM_M], [("~r", "~m")], rules {
        "" => [0 5719],
    } listed {}, true, None),
    // SUPERLATIVE_STRONG_DAT_F, from SUPERLATIVE_STRONG_NOM_M.
    relation!(
        SUPERLATIVE_STRONG_DAT_F,
        [SUPERLATIVE_STRONG_NOM_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_DAT_N, from SUPERLATIVE_STRONG_DAT_M.
    relation!(
        SUPERLATIVE_STRONG_DAT_N,
        [SUPERLATIVE_STRONG_DAT_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_DAT_PL, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_STRONG_DAT_PL,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_ACC_M, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_STRONG_ACC_M,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_ACC_F, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_STRONG_ACC_F,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_ACC_N, from SUPERLATIVE_STRONG_NOM_N.
    relation!(
        SUPERLATIVE_STRONG_ACC_N,
        [SUPERLATIVE_STRONG_NOM_N],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_STRONG_ACC_PL, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_STRONG_ACC_PL,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_NOM_M, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_WEAK_NOM_M,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_NOM_F, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_WEAK_NOM_F,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_NOM_N, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_WEAK_NOM_N,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_NOM_PL, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_NOM_PL,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_GEN_M, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_GEN_M,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_GEN_F, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_GEN_F,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_GEN_N, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_GEN_N,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_GEN_PL, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_GEN_PL,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_DAT_M, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_DAT_M,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_DAT_F, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_DAT_F,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_DAT_N, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_DAT_N,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_DAT_PL, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_DAT_PL,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_ACC_M, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_ACC_M,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_ACC_F, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_WEAK_ACC_F,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_ACC_N, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_WEAK_ACC_N,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_WEAK_ACC_PL, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_WEAK_ACC_PL,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_NOM_M, from SUPERLATIVE_STRONG_NOM_M.
    relation!(
        SUPERLATIVE_MIXED_NOM_M,
        [SUPERLATIVE_STRONG_NOM_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_NOM_F, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_MIXED_NOM_F,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_NOM_N, from SUPERLATIVE_STRONG_NOM_N.
    relation!(
        SUPERLATIVE_MIXED_NOM_N,
        [SUPERLATIVE_STRONG_NOM_N],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_NOM_PL, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_NOM_PL,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_GEN_M, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_GEN_M,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_GEN_F, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_GEN_F,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_GEN_N, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_GEN_N,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_GEN_PL, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_GEN_PL,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_DAT_M, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_DAT_M,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_DAT_F, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_DAT_F,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_DAT_N, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_DAT_N,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_DAT_PL, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_DAT_PL,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_ACC_M, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_ACC_M,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_ACC_F, from SUPERLATIVE_STRONG_NOM_F.
    relation!(
        SUPERLATIVE_MIXED_ACC_F,
        [SUPERLATIVE_STRONG_NOM_F],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_ACC_N, from SUPERLATIVE_STRONG_NOM_N.
    relation!(
        SUPERLATIVE_MIXED_ACC_N,
        [SUPERLATIVE_STRONG_NOM_N],
        [],
        none,
        true,
        None
    ),
    // SUPERLATIVE_MIXED_ACC_PL, from SUPERLATIVE_STRONG_GEN_M.
    relation!(
        SUPERLATIVE_MIXED_ACC_PL,
        [SUPERLATIVE_STRONG_GEN_M],
        [],
        none,
        true,
        None
    ),
    // PREDICATIVE_COMP, from STRONG_NOM_M.
    relation!(PREDICATIVE_COMP, [STRONG_NOM_M], [], none, true, None),
    // PREDICATIVE_SUP, from SUPERLATIVE_STRONG_NOM_M.
    relation!(PREDICATIVE_SUP, [SUPERLATIVE_STRONG_NOM_M], [("~r", "am ~n")], rules {
        "" => [0 5710],
    } listed {}, true, None),
];
