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
    relation!(COMPARATIVE_STRONG_NOM_M, [STRONG_NOM_F], [("~ele", "~lerer"), ("~ere", "~rerer"), ("ku~", "kü~rer"), ("na~", "nä~rer"), ("ro~", "rö~rer"), ("~a~", "~ä~rer"), ("~o~", "~ö~rer"), ("~u~", "~ü~rer"), ("a~", "ä~rer"), ("~", "~rer")], rules {
        "" => [9 5633, 5 38, 7 7, 0 5, 6 5, 1 3, 8 3, 2 2, 3 2, 4 2],
        "de" => [9 319, 7 3],
        "unde" => [9 4, 7 3],
        "ge" => [9 1360, 7 4, 8 1],
        "ige" => [9 1344],
        "uge" => [7 4, 9 1],
        "ahe" => [5 6, 9 3, 3 2],
        "che" => [9 1413, 5 3],
        "ache" => [9 5, 5 3],
        "ohe" => [9 5, 6 2],
        "ke" => [9 38, 5 5],
        "le" => [9 338, 0 5],
        "ele" => [0 5, 9 4],
        "me" => [9 101, 5 19, 8 1],
        "ame" => [9 60],
        "rme" => [5 19, 9 15, 8 1],
        "ne" => [9 254],
        "re" => [9 282, 1 3],
        "se" => [9 254],
        "ze" => [9 5, 5 3, 2 2],
        "ße" => [9 18, 6 2],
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
    relation!(SUPERLATIVE_STRONG_NOM_M, [PREDICATIVE_POS], [("~und", "~ündester"), ("gu~", "bes~er"), ("ku~", "kü~ester"), ("~ah", "~ächster"), ("~a~", "~ä~ester"), ("~a~", "~ä~ster"), ("~o~", "~ö~ster"), ("~oß", "~ößter"), ("~ug", "~ügster"), ("a~", "ä~ster"), ("~e", "~ster"), ("~ß", "~ssester"), ("~", "~ester"), ("~", "~ster")], rules {
        "" => [13 4352, 12 1260, 5 30, 10 16, 3 8, 11 5, 1 4, 4 4, 6 4, 8 4, 0 3, 2 2, 7 2, 9 2],
        "b" => [13 15],
        "d" => [13 248, 12 48, 0 3],
        "id" => [12 12],
        "ld" => [12 4],
        "md" => [12 8],
        "nd" => [13 247, 12 14, 0 3],
        "end" => [13 225, 12 4],
        "ind" => [12 3],
        "und" => [12 4, 0 3],
        "e" => [13 42, 10 16],
        "de" => [13 23],
        "if" => [13 12],
        "g" => [13 1353, 8 4, 9 1],
        "ig" => [13 1344],
        "ug" => [8 4],
        "h" => [13 1403, 12 29, 3 8, 5 3, 6 2],
        "ah" => [3 8, 13 2],
        "ch" => [13 1385, 12 28, 5 3, 6 2],
        "ach" => [13 5, 5 3],
        "ich" => [13 630],
        "och" => [6 2],
        "sch" => [13 745, 12 28],
        "isch" => [13 744, 12 5],
        "frisch" => [12 5],
        "rsch" => [12 8],
        "tsch" => [12 5],
        "i" => [12 11],
        "k" => [13 24, 12 9, 5 7],
        "ck" => [13 8],
        "rank" => [5 4, 13 1],
        "sk" => [12 8],
        "l" => [13 339],
        "m" => [13 101, 5 19, 6 1, 9 1],
        "am" => [13 60],
        "rm" => [5 19, 13 15, 9 1],
        "n" => [13 253, 1 1],
        "r" => [13 279, 6 1],
        "s" => [12 241],
        "t" => [12 847, 13 124, 1 3, 4 1],
        "bt" => [12 19],
        "et" => [13 42, 12 5],
        "ret" => [12 4],
        "tet" => [13 23],
        "ft" => [12 137],
        "gt" => [12 28, 13 18],
        "agt" => [12 8],
        "egt" => [12 9],
        "igt" => [13 18, 12 1],
        "ht" => [12 75, 1 1, 13 1],
        "kt" => [12 47],
        "lt" => [12 21, 13 20, 4 1],
        "elt" => [13 20, 12 2],
        "llt" => [12 8],
        "mt" => [12 20],
        "nt" => [12 152, 1 1],
        "rt" => [12 164, 13 42],
        "dert" => [13 7],
        "gert" => [13 4],
        "hert" => [13 6],
        "iert" => [12 93, 13 1],
        "tert" => [13 12],
        "wert" => [12 33],
        "st" => [12 71],
        "zt" => [12 22],
        "u" => [12 36],
        "v" => [13 134],
        "w" => [12 6],
        "x" => [12 9],
        "z" => [12 5, 4 3, 2 2],
        "ß" => [12 18, 11 5, 7 2],
        "äß" => [12 11],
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
    // PREDICATIVE_SUP, from SUPERLATIVE_STRONG_GEN_M.
    relation!(PREDICATIVE_SUP, [SUPERLATIVE_STRONG_GEN_M], [("~", "am ~")], rules {
        "" => [0 5710] regular,
    } listed {}, true, None),
];
