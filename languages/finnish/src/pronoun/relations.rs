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
pub(super) static RELATIONS: [Relation<'static>; 27] = [
    // NOM_PL, from ALL_SG.
    relation!(NOM_PL, [ALL_SG], [("~nVllVkin", "~tkAkin"), ("sinulle~", "te~"), ("~llekaan", "~tkAAn"), ("~AnellV", "~e"), ("~inulle", "~e"), ("~llekin", "~tkin"), ("~lle", "~t"), ("~lle", "~tkA")], rules {
        "" => [6 27, 5 4, 0 2, 1 2, 2 2, 3 2, 4 2, 7 2],
        "alle" => [6 11],
        "n" => [5 4, 0 2, 2 2],
    } listed {
        0 => [
            "kenellekin",
        ],
        1 => [
            "sinulle",
        ],
        3 => [
            "hänelle",
        ],
        4 => [
            "minulle",
        ],
        7 => [
            "jolle",
        ],
    }, true, None),
    // GEN_SG, from NOM_SG.
    relation!(GEN_SG, [NOM_SG], [("~nen", "~sen"), ("mi~", "min~"), ("~Aä", "~un"), ("~kA", "~nkA"), ("~pi", "~mAn"), ("~tA", "~dAn"), ("~s", "~An"), ("~ä", "~un"), ("~", "~en"), ("~", "~n")], rules {
        "" => [9 12, 0 7, 7 6, 1 4, 4 3, 2 2, 3 2, 5 2, 6 2, 8 2],
        "ta" => [5 2],
        "i" => [4 3, 9 3],
        "n" => [0 7, 1 3, 8 2],
        "en" => [0 7],
        "s" => [6 2],
        "ä" => [7 6, 2 2, 9 2, 3 1],
    } listed {
        7 => [
            "minä",
        ],
    }, true, None),
    // GEN_PL, from PAR_PL.
    relation!(GEN_PL, [PAR_PL], [("~tAkin", "~denkin"), ("~Ako", "~enko"), ("~iA", "~ten"), ("~tA", "~dAn"), ("~tA", "~den"), ("~a", "~en"), ("~ä", "~en")], rules {
        "" => [5 16, 4 8, 3 6, 0 5, 2 5, 6 3, 1 1],
        "a" => [5 16, 2 5, 4 4],
        "sia" => [2 5, 5 1],
        "ta" => [4 4],
        "n" => [0 5],
        "ä" => [3 6, 4 4, 6 3],
        "iä" => [6 3],
    } listed {
        4 => [
            "niitä",
        ],
        5 => [
            "monensia",
        ],
    }, true, None),
    // PAR_SG, from GEN_SG.
    relation!(PAR_SG, [GEN_SG], [("~nVnkin", "~tAkin"), ("~nkin", "~tAkin"), ("~dAn", "~tAA"), ("~mAn", "~pAA"), ("~mmV", "~Amme"), ("~nkA", "~tA"), ("~nnV", "~Anne"), ("~nsA", "~AAn"), ("~An", "~stA"), ("~en", "~tA"), ("~ni", "~Ani"), ("~si", "~Asi"), ("~n", "~A"), ("~n", "~tA")], rules {
        "" => [12 15, 9 11, 1 4, 13 4, 3 3, 7 3, 0 2, 2 2, 5 2, 8 2, 4 1, 6 1, 10 1, 11 1],
        "an" => [3 3, 12 3, 2 2, 8 1],
        "en" => [9 11, 12 1],
        "in" => [1 4, 0 2, 12 2, 13 1],
        "un" => [12 8, 13 1],
        "ä" => [7 3, 5 1],
    } listed {
        0 => [
            "kenenkin",
        ],
        2 => [
            "moniahdan", "monikahdan",
        ],
        8 => [
            "erään", "moniaan",
        ],
        13 => [
            "tän",
        ],
    }, true, None),
    // PAR_PL, from ESS_PL.
    relation!(PAR_PL, [ESS_PL], [("~nAkAAn", "~AkAAn"), ("~nAkin", "~tAkin"), ("min~", "mit~"), ("~inA", "~jA"), ("~nA", "~A"), ("~nA", "~tA")], rules {
        "" => [4 18, 5 16, 3 6, 1 5, 2 3, 0 2],
        "a" => [4 15, 3 6, 5 4],
        "oina" => [3 5, 5 2],
        "n" => [1 5, 0 2, 2 2],
        "ä" => [5 12, 4 3],
    } listed {
        4 => [
            "meikäreikinä",
        ],
        5 => [
            "joina", "muina", "noina",
        ],
    }, true, None),
    // INE_SG, from ABE_SG.
    relation!(INE_SG, [ABE_SG], [("~ttAkAAn", "~ssAkAAn"), ("~ttAkin", "~ssAkin"), ("~ttAAn", "~ssAAn"), ("~ttA", "~ssA")], rules {
        "" => [3 44, 1 4, 0 3, 2 2],
        "a" => [3 31],
        "n" => [1 4, 0 3, 2 2],
        "in" => [1 4],
        "ä" => [3 13],
    } listed {}, true, None),
    // INE_PL, from NOM_PL.
    relation!(INE_PL, [NOM_PL], [("~tkAkin", "~issAkin"), ("~tkin", "~issAkin"), ("~tkA", "~issA"), ("~At", "~issA"), ("~At", "~oissA"), ("~et", "~issA"), ("~t", "~issA"), ("~", "~issA")], rules {
        "" => [3 9, 5 7, 7 6, 4 4, 1 3, 0 2, 2 2, 6 2],
        "e" => [7 6],
        "n" => [1 3, 0 2],
        "t" => [3 9, 5 7, 4 4, 6 2],
        "at" => [3 8, 4 4],
        "et" => [5 7, 6 1],
    } listed {}, false, None),
    // ELA_SG, from INE_SG.
    relation!(ELA_SG, [INE_SG], [("~sAkAAn", "~tAkAAn"), ("~sAkin", "~tAkin"), ("~sAAn", "~tAAn"), ("~nA", "~tA"), ("~sA", "~tA")], rules {
        "" => [4 51, 1 8, 2 4, 0 3, 3 1],
        "a" => [4 34],
        "n" => [1 8, 2 4, 0 3],
        "in" => [1 8],
        "än" => [2 4, 0 1],
        "ä" => [4 17, 3 1],
    } listed {}, true, None),
    // ELA_PL, from INE_PL.
    relation!(ELA_PL, [INE_PL], [("~sAkAAn", "~tAkAAn"), ("~sAkin", "~tAkin"), ("~sA", "~tA")], rules {
        "" => [2 39, 1 7, 0 3],
        "a" => [2 25],
        "n" => [1 7, 0 3],
        "in" => [1 7],
        "ä" => [2 14],
    } listed {}, true, None),
    // ILL_SG, from GEN_SG.
    relation!(ILL_SG, [GEN_SG], [("~nkAAn", "~VnkAAn"), ("~nkin", "~Vnkin"), ("~dAn", "~tAAn"), ("~mAn", "~pAAn"), ("~mmV", "~VmmV"), ("~nkA", "~hVn"), ("~nnV", "~VnnV"), ("~nsA", "~VnsA"), ("~ni", "~Vni"), ("~si", "~Vsi"), ("m~", "mih~"), ("~n", "~Vn"), ("~n", "~hVn"), ("~n", "~seVn")], rules {
        "" => [11 25, 12 8, 3 3, 7 3, 0 2, 1 2, 2 2, 5 2, 10 2, 13 2, 4 1, 6 1, 8 1, 9 1],
        "dan" => [2 2],
        "man" => [11 4, 3 3],
        "en" => [11 12],
        "un" => [11 5, 12 5],
        "ä" => [7 3, 5 1],
    } listed {
        0 => [
            "kenenkään", "kumpaisenkaan",
        ],
        2 => [
            "moniahdan", "monikahdan",
        ],
        11 => [
            "minun", "monen", "muutaman",
        ],
        12 => [
            "mun", "sun", "tän",
        ],
        13 => [
            "erään",
        ],
    }, true, None),
    // ILL_PL, from PAR_PL.
    relation!(ILL_PL, [PAR_PL], [("~AkAAn", "~VnkAAn"), ("~tAkin", "~hVnkVn"), ("~tAAn", "~hVnkAAn"), ("~Ako", "~Vnko"), ("~jA", "~ihVn"), ("~tA", "~hVn"), ("~tA", "~sVVn"), ("~a", "~Vn"), ("~ä", "~Vn")], rules {
        "" => [7 15, 5 14, 1 6, 4 6, 8 3, 0 2, 2 2, 6 2, 3 1],
        "a" => [7 15, 4 6, 5 3, 6 1],
        "ia" => [7 15],
        "ja" => [4 6],
        "ta" => [5 3, 6 1],
        "n" => [1 6, 0 2, 2 2],
        "in" => [1 6],
        "ä" => [5 11, 8 3, 6 1],
        "iä" => [8 3],
    } listed {
        6 => [
            "eräitä",
        ],
    }, true, None),
    // ADE_SG, from INE_SG.
    relation!(ADE_SG, [INE_SG], [("~ssAkAAn", "~llAkAAn"), ("~ssAkin", "~llAkin"), ("~ssAAn", "~llAAn"), ("~VnA", "~llA"), ("~ssA", "~llA")], rules {
        "" => [4 51, 1 8, 2 4, 0 3, 3 1],
        "a" => [4 34],
        "n" => [1 8, 2 4, 0 3],
        "in" => [1 8],
        "än" => [2 4, 0 1],
        "ä" => [4 17, 3 1],
    } listed {}, true, None),
    // ADE_PL, from INE_PL.
    relation!(ADE_PL, [INE_PL], [("~ssAkAAn", "~llAkAAn"), ("~ssAkin", "~llAkin"), ("~ssA", "~llA")], rules {
        "" => [2 39, 1 7, 0 3],
        "a" => [2 25],
        "n" => [1 7, 0 3],
        "in" => [1 7],
        "ä" => [2 14],
    } listed {}, true, None),
    // ABL_SG, from ADE_SG.
    relation!(ABL_SG, [ADE_SG], [("~lAkAAn", "~tAkAAn"), ("~lAkin", "~tAkin"), ("~lAAn", "~tAAn"), ("~lA", "~tA")], rules {
        "" => [3 52, 1 8, 2 4, 0 3],
        "a" => [3 34],
        "n" => [1 8, 2 4, 0 3],
        "in" => [1 8],
        "än" => [2 4, 0 1],
        "ä" => [3 18],
    } listed {}, true, None),
    // ABL_PL, from INE_PL.
    relation!(ABL_PL, [INE_PL], [("~ssAkAAn", "~ltAkAAn"), ("~ssAkin", "~ltAkin"), ("~ssA", "~ltA")], rules {
        "" => [2 39, 1 7, 0 3],
        "a" => [2 25],
        "n" => [1 7, 0 3],
        "in" => [1 7],
        "ä" => [2 14],
    } listed {}, true, None),
    // ALL_SG, from GEN_SG.
    relation!(ALL_SG, [GEN_SG], [("~nkAAn", "~llekAAn"), ("~nkin", "~llekin"), ("~mmV", "~llVmmV"), ("~nkA", "~lle"), ("~nko", "~llVko"), ("~nnV", "~llVnnV"), ("~nsA", "~llVVn"), ("~ni", "~llVni"), ("~si", "~llVsi"), ("~n", "~lle")], rules {
        "" => [9 48, 1 7, 0 4, 3 2, 6 2, 2 1, 4 1, 5 1, 7 1, 8 1],
        "n" => [9 48, 1 7, 0 4],
        "en" => [9 16],
        "in" => [1 7, 9 3],
        "kin" => [1 7],
        "ä" => [6 2, 3 1],
    } listed {
        0 => [
            "kenenkään", "kummankaan", "kumpaisenkaan",
        ],
    }, true, None),
    // ALL_PL, from INE_PL.
    relation!(ALL_PL, [INE_PL], [("~ssAkAAn", "~llekAAn"), ("~ssAkin", "~llekin"), ("~ssA", "~lle")], rules {
        "" => [2 39, 1 7, 0 3],
        "a" => [2 25],
        "n" => [1 7, 0 3],
        "in" => [1 7],
        "ä" => [2 14],
    } listed {}, true, None),
    // ESS_SG, from ADE_SG.
    relation!(ESS_SG, [ADE_SG], [("~llAkAAn", "~nAkAAn"), ("~llAkin", "~nAkin"), ("~dAllA", "~tAnA"), ("~llAAn", "~nAAn"), ("~mAllA", "~pAnA"), ("~llA", "~nA")], rules {
        "" => [5 39, 1 7, 3 3, 4 3, 0 2, 2 2],
        "a" => [5 25, 4 3, 2 2],
        "mmalla" => [4 3],
        "n" => [1 7, 3 3, 0 2],
        "in" => [1 7],
        "ä" => [5 14],
    } listed {
        2 => [
            "moniahdalla", "monikahdalla",
        ],
    }, true, None),
    // ESS_PL, from INE_PL.
    relation!(ESS_PL, [INE_PL], [("~ssAkAAn", "~nAkAAn"), ("~doissa", "~toinA"), ("~ssAkin", "~nAkin"), ("~missA", "~pinA"), ("~ssA", "~nA")], rules {
        "" => [4 31, 2 6, 3 4, 0 2, 1 2],
        "a" => [4 17, 3 4, 1 2],
        "mmissa" => [3 4],
        "n" => [2 6, 0 2],
        "in" => [2 6],
        "ä" => [4 14],
    } listed {
        1 => [
            "moniahdoissa", "monikahdoissa",
        ],
    }, true, None),
    // TRA_SG, from ALL_SG.
    relation!(TRA_SG, [ALL_SG], [("~llVkAAn", "~ksikAAn"), ("~llekin", "~ksikVn"), ("~llVVn", "~ksVVn"), ("~lle", "~ksi")], rules {
        "" => [3 51, 1 8, 2 3, 0 2],
        "e" => [3 51],
        "n" => [1 8, 2 3, 0 2],
        "en" => [2 3],
        "in" => [1 8],
    } listed {}, true, None),
    // TRA_PL, from ALL_PL.
    relation!(TRA_PL, [ALL_PL], [("~llekaan", "~ksVkAAn"), ("~llekään", "~ksVkAAn"), ("~llekin", "~ksVkVn"), ("~lle", "~ksV")], rules {
        "" => [3 39, 2 7, 0 2, 1 2],
        "e" => [3 39],
        "n" => [2 7, 0 2, 1 2],
        "in" => [2 7],
    } listed {}, true, None),
    // ABE_SG, from ALL_SG.
    relation!(ABE_SG, [ALL_SG], [("~llVkAAn", "~ttAkAAn"), ("~llekin", "~ttAkin"), ("~llVVn", "~ttAAn"), ("~lle", "~ttA")], rules {
        "" => [3 44, 1 4, 0 2, 2 2],
        "e" => [3 44],
        "n" => [1 4, 0 2, 2 2],
        "in" => [1 4],
    } listed {}, true, None),
    // ABE_PL, from INE_PL.
    relation!(ABE_PL, [INE_PL], [("~ssAkAAn", "~ttAkAAn"), ("~ssAkin", "~ttAkin"), ("~ssA", "~ttA")], rules {
        "" => [2 35, 1 4, 0 3],
        "a" => [2 25],
        "n" => [1 4, 0 3],
        "in" => [1 4],
        "ä" => [2 10],
    } listed {}, true, None),
    // INS_SG, from ALL_SG. Few or no words have it: changed as ALL_PL is into INS_PL.
    relation!(INS_SG, [ALL_SG], [("~llekaan", "~nkAAn"), ("~llekin", "~nkVn"), ("~lle", "~n")], rules {
        "" => [2 30, 1 4, 0 2],
        "e" => [2 30],
        "n" => [1 4, 0 2],
    } listed {}, true, Some((ALL_PL, INS_PL))),
    // INS_PL, from INE_PL.
    relation!(INS_PL, [INE_PL], [("~ssAkAAn", "~nkAAn"), ("~ssAkin", "~nkVn"), ("~ssA", "~n")], rules {
        "" => [2 30, 1 4, 0 2],
        "a" => [2 25],
        "n" => [1 4, 0 2],
    } listed {}, true, None),
    // COM_SG, from ESS_SG. Few or no words have it: changed as ESS_PL is into COM_PL.
    relation!(COM_SG, [ESS_SG], [], none, true, Some((ESS_PL, COM_PL))),
    // COM_PL, from ESS_PL.
    relation!(COM_PL, [ESS_PL], [("~AkAAn", "~ekAAn"), ("~Akin", "~ekin"), ("~Ako", "~eko"), ("~a~a", "~e~e"), ("~a", "~e"), ("~ä", "~e")], rules {
        "" => [4 24, 5 4, 0 2, 1 2, 3 2, 2 1],
        "a" => [4 24, 3 2],
        "n" => [0 2, 1 2],
        "ä" => [5 4],
    } listed {
        3 => [
            "joinakuina", "jompinakumpina",
        ],
    }, true, None),
];
