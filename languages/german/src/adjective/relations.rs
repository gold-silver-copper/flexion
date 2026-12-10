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
        "" => [0 14111],
    } listed {}, true, None),
    // STRONG_NOM_F, from PREDICATIVE_POS.
    relation!(STRONG_NOM_F, [PREDICATIVE_POS], [], none, false, None),
    // STRONG_NOM_N, from STRONG_NOM_F.
    relation!(STRONG_NOM_N, [STRONG_NOM_F], [("~", "~s")], rules {
        "" => [0 14111],
    } listed {}, true, None),
    // STRONG_NOM_PL, from STRONG_NOM_F.
    relation!(STRONG_NOM_PL, [STRONG_NOM_F], [], none, true, None),
    // STRONG_GEN_M, from STRONG_NOM_F.
    relation!(STRONG_GEN_M, [STRONG_NOM_F], [("~", "~n")], rules {
        "" => [0 14111],
    } listed {}, true, None),
    // STRONG_GEN_F, from STRONG_NOM_M.
    relation!(STRONG_GEN_F, [STRONG_NOM_M], [], none, true, None),
    // STRONG_GEN_N, from STRONG_GEN_M.
    relation!(STRONG_GEN_N, [STRONG_GEN_M], [], none, true, None),
    // STRONG_GEN_PL, from STRONG_NOM_M.
    relation!(STRONG_GEN_PL, [STRONG_NOM_M], [], none, true, None),
    // STRONG_DAT_M, from STRONG_NOM_F.
    relation!(STRONG_DAT_M, [STRONG_NOM_F], [("~", "~m")], rules {
        "" => [0 14111],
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
    // COMPARATIVE_STRONG_NOM_M, from STRONG_NOM_M.
    relation!(COMPARATIVE_STRONG_NOM_M, [STRONG_NOM_M], [("~eler", "~lerer"), ("~erer", "~rerer"), ("gro~", "grö~er"), ("ku~", "kü~er"), ("na~", "nä~er"), ("ro~", "rö~er"), ("~a~", "~ä~er"), ("~o~", "~ö~er"), ("~u~", "~ü~er"), ("a~", "ä~er"), ("~", "~er")], rules {
        "" => [10 5346, 6 38, 0 5, 8 5, 2 3, 7 3, 9 3, 1 2, 3 2, 4 2, 5 2],
        "der" => [10 306, 8 3],
        "under" => [10 4, 8 3],
        "ger" => [10 1297, 8 2, 9 1],
        "uger" => [8 2, 10 1],
        "aher" => [6 6, 10 3, 4 2],
        "cher" => [10 1338, 6 3],
        "acher" => [10 5, 6 3],
        "oher" => [10 5, 7 2],
        "ker" => [10 33, 6 5],
        "ler" => [10 316, 0 5],
        "eler" => [0 5, 10 4],
        "mer" => [10 94, 6 19, 9 1],
        "amer" => [10 56],
        "rmer" => [6 19, 10 12, 9 1],
        "ner" => [10 242],
        "rer" => [10 262, 1 2],
        "zer" => [10 5, 6 3, 3 2],
    } listed {}, true, None),
    // COMPARATIVE_STRONG_NOM_F, from COMPARATIVE_STRONG_NOM_M.
    relation!(COMPARATIVE_STRONG_NOM_F, [COMPARATIVE_STRONG_NOM_M], [("~r", "~")], rules {
        "" => [0 5427],
    } listed {}, true, None),
    // COMPARATIVE_STRONG_NOM_N, from COMPARATIVE_STRONG_NOM_M.
    relation!(COMPARATIVE_STRONG_NOM_N, [COMPARATIVE_STRONG_NOM_M], [("~r", "~s")], rules {
        "" => [0 5427],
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
        "" => [0 5427],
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
        "" => [0 5427],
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
        "" => [13 4124, 12 1201, 5 30, 10 15, 3 8, 11 5, 1 4, 4 4, 6 4, 0 3, 8 3, 2 2, 7 2, 9 2],
        "b" => [13 15],
        "d" => [13 237, 12 47, 0 3],
        "id" => [12 12],
        "ld" => [12 3],
        "md" => [12 8],
        "nd" => [13 236, 12 14, 0 3],
        "end" => [13 214, 12 4],
        "ind" => [12 3],
        "und" => [12 4, 0 3],
        "e" => [13 41, 10 15],
        "de" => [13 22],
        "if" => [13 11],
        "g" => [13 1290, 8 3, 9 1],
        "ig" => [13 1281],
        "ug" => [8 3],
        "h" => [13 1329, 12 28, 3 8, 5 3, 6 2],
        "ah" => [3 8, 13 2],
        "ch" => [13 1311, 12 27, 5 3, 6 2],
        "ach" => [13 5, 5 3],
        "ich" => [13 592],
        "och" => [6 2],
        "sch" => [13 709, 12 27],
        "isch" => [13 709, 12 5],
        "frisch" => [12 5],
        "rsch" => [12 8],
        "tsch" => [12 5],
        "i" => [12 10],
        "k" => [13 21, 12 8, 5 7],
        "krank" => [5 4],
        "sk" => [12 7],
        "l" => [13 317],
        "m" => [13 94, 5 19, 6 1, 9 1],
        "am" => [13 56],
        "rm" => [5 19, 13 12, 9 1],
        "n" => [13 241, 1 1],
        "r" => [13 258, 6 1],
        "s" => [12 228],
        "t" => [12 809, 13 115, 1 3, 4 1],
        "bt" => [12 19],
        "et" => [13 37, 12 5],
        "ret" => [12 4],
        "tet" => [13 21],
        "ft" => [12 132],
        "gt" => [12 27, 13 16],
        "egt" => [12 9],
        "igt" => [13 16, 12 1],
        "ht" => [12 74, 1 1, 13 1],
        "kt" => [12 45],
        "lt" => [12 20, 13 20, 4 1],
        "elt" => [13 20, 12 2],
        "llt" => [12 8],
        "mt" => [12 19],
        "nt" => [12 145, 1 1],
        "rt" => [12 155, 13 40],
        "dert" => [13 7],
        "gert" => [13 4],
        "hert" => [13 6],
        "iert" => [12 84, 13 1],
        "tert" => [13 11],
        "wert" => [12 33],
        "st" => [12 67],
        "zt" => [12 21],
        "u" => [12 33],
        "v" => [13 132],
        "w" => [12 6],
        "x" => [12 9],
        "z" => [12 5, 4 3, 2 2],
        "ß" => [12 17, 11 5, 7 2],
        "äß" => [12 10],
    } listed {}, false, None),
    // SUPERLATIVE_STRONG_NOM_F, from SUPERLATIVE_STRONG_NOM_M.
    relation!(SUPERLATIVE_STRONG_NOM_F, [SUPERLATIVE_STRONG_NOM_M], [("~r", "~")], rules {
        "" => [0 5430],
    } listed {}, true, None),
    // SUPERLATIVE_STRONG_NOM_N, from SUPERLATIVE_STRONG_NOM_M.
    relation!(SUPERLATIVE_STRONG_NOM_N, [SUPERLATIVE_STRONG_NOM_M], [("~r", "~s")], rules {
        "" => [0 5430],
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
        "" => [0 5430],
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
        "" => [0 5430],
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
        "" => [0 5421] regular,
    } listed {}, true, None),
];
