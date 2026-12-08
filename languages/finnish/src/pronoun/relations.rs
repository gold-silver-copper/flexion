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
        "" => [6 24, 5 4, 0 2, 1 2, 2 2, 3 2, 4 2, 7 2],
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
    // GEN_SG, from ALL_SG.
    relation!(GEN_SG, [ALL_SG], [("~llVkAAn", "~nkAAn"), ("~llekin", "~nkin"), ("~llVVn", "~nsA"), ("~lle", "~n"), ("~lle", "~nkA")], rules {
        "" => [3 45, 1 7, 0 2, 2 2, 4 2],
        "e" => [3 45, 4 2],
        "n" => [1 7, 0 2, 2 2],
        "in" => [1 7],
    } listed {}, false, None),
    // GEN_PL, from PAR_PL.
    relation!(GEN_PL, [PAR_PL], [("~tAkin", "~denkin"), ("~Ako", "~enko"), ("~iA", "~ten"), ("~tA", "~dAn"), ("~tA", "~den"), ("~a", "~en"), ("~ä", "~en")], rules {
        "" => [5 14, 4 7, 3 6, 0 5, 2 5, 6 3, 1 1],
        "a" => [5 14, 2 5, 4 3],
        "sia" => [2 5, 5 1],
        "ta" => [4 3],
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
    // PAR_SG, from ESS_SG.
    relation!(PAR_SG, [ESS_SG], [("~nVnAkin", "~tAkin"), ("~nAAn", "~AAn"), ("min~", "mit~"), ("~enA", "~A"), ("~enA", "~tA"), ("~nA", "~A"), ("~nA", "~tA")], rules {
        "" => [5 23, 4 10, 6 8, 2 4, 1 3, 0 2, 3 2],
        "a" => [5 18, 4 6, 6 3],
        "ena" => [4 6, 5 2],
        "n" => [1 3, 2 3, 0 2],
        "enä" => [4 4, 3 2],
    } listed {
        3 => [
            "yhtenä",
        ],
        5 => [
            "kaikkena", "minuna",
        ],
        6 => [
            "jona", "minä", "sinä", "tänä",
        ],
    }, true, None),
    // PAR_PL, from ESS_PL.
    relation!(PAR_PL, [ESS_PL], [("~nAkAAn", "~AkAAn"), ("~nAkin", "~tAkin"), ("min~", "mit~"), ("~inA", "~jA"), ("~nA", "~A"), ("~nA", "~tA")], rules {
        "" => [4 18, 5 15, 1 5, 3 4, 2 3, 0 2],
        "a" => [4 15, 3 4, 5 3],
        "n" => [1 5, 0 2, 2 2],
        "ä" => [5 12, 4 3],
    } listed {
        4 => [
            "meikäreikinä", "yksinä",
        ],
        5 => [
            "joina", "minä", "muina", "noina",
        ],
    }, true, None),
    // INE_SG, from ALL_SG.
    relation!(INE_SG, [ALL_SG], [("~llVkAAn", "~ssAkAAn"), ("~llekin", "~ssAkin"), ("~llVVn", "~ssAAn"), ("~lle", "~ssA")], rules {
        "" => [3 48, 1 8, 2 3, 0 2],
        "e" => [3 48],
        "n" => [1 8, 2 3, 0 2],
        "en" => [2 3],
        "in" => [1 8],
    } listed {}, true, None),
    // INE_PL, from ABE_PL.
    relation!(INE_PL, [ABE_PL], [("~ttAkAAn", "~ssAkAAn"), ("~ttAkin", "~ssAkin"), ("~ttA", "~ssA")], rules {
        "" => [2 32, 1 4, 0 3],
        "a" => [2 22],
        "n" => [1 4, 0 3],
        "in" => [1 4],
        "ä" => [2 10],
    } listed {}, true, None),
    // ELA_SG, from INE_SG.
    relation!(ELA_SG, [INE_SG], [("~sAkAAn", "~tAkAAn"), ("~sAkin", "~tAkin"), ("~sAAn", "~tAAn"), ("~nA", "~tA"), ("~sA", "~tA")], rules {
        "" => [4 48, 1 8, 2 4, 0 3, 3 1],
        "a" => [4 31],
        "n" => [1 8, 2 4, 0 3],
        "in" => [1 8],
        "än" => [2 4, 0 1],
        "ä" => [4 17, 3 1],
    } listed {}, true, None),
    // ELA_PL, from ABE_PL.
    relation!(ELA_PL, [ABE_PL], [("~ttAkAAn", "~stAkAAn"), ("~ttAkin", "~stAkin"), ("~ttA", "~stA")], rules {
        "" => [2 32, 1 4, 0 3],
        "a" => [2 22],
        "n" => [1 4, 0 3],
        "in" => [1 4],
        "ä" => [2 10],
    } listed {}, true, None),
    // ILL_SG, from GEN_SG.
    relation!(ILL_SG, [GEN_SG], [("~nkAAn", "~VnkAAn"), ("~nkin", "~Vnkin"), ("~mAn", "~pAAn"), ("~mmV", "~VmmV"), ("~nkA", "~hVn"), ("~nnV", "~VnnV"), ("~nsA", "~VnsA"), ("~ni", "~Vni"), ("~si", "~Vsi"), ("m~", "mih~"), ("~n", "~Vn"), ("~n", "~hVn")], rules {
        "" => [10 25, 11 8, 2 3, 6 3, 0 2, 1 2, 4 2, 9 2, 3 1, 5 1, 7 1, 8 1],
        "an" => [10 5, 2 3, 0 1],
        "en" => [10 12],
        "un" => [10 5, 11 5],
        "ä" => [6 3, 4 1],
    } listed {
        0 => [
            "kenenkään", "kumpaisenkaan",
        ],
        10 => [
            "minun", "monen", "muutaman",
        ],
        11 => [
            "mun", "sun", "tän",
        ],
    }, true, None),
    // ILL_PL, from ILL_SG.
    relation!(ILL_PL, [ILL_SG], [("~nVVnkin", "~ihVnkVn"), ("~hVnkin", "~ihVnkVn"), ("s~nuVn", "te~hVn"), ("~AneVn", "~eihVn"), ("~hteVn", "~ksiVn"), ("~inuVn", "~eihVn"), ("~AAn", "~iVn"), ("~AAn", "~oihVn"), ("~eVn", "~iVn"), ("~Vn", "~ihVn"), ("~", "~")], rules {
        "" => [6 7, 8 7, 10 5, 1 3, 0 2, 2 2, 3 2, 4 2, 5 2, 7 2, 9 2],
        "an" => [6 6, 7 2],
        "en" => [8 7, 3 2, 4 2, 9 1],
        "in" => [1 3, 10 3, 0 2],
        "un" => [2 2, 5 2],
    } listed {
        0 => [
            "keneenkin",
        ],
        1 => [
            "itsekuhunkin", "johonkin", "kuhunkin",
        ],
        3 => [
            "häneen",
        ],
        4 => [
            "yhteen",
        ],
    }, true, None),
    // ADE_SG, from INE_SG.
    relation!(ADE_SG, [INE_SG], [("~ssAkAAn", "~llAkAAn"), ("~ssAkin", "~llAkin"), ("~ssAAn", "~llAAn"), ("~VnA", "~llA"), ("~ssA", "~llA")], rules {
        "" => [4 48, 1 8, 2 4, 0 3, 3 1],
        "a" => [4 31],
        "n" => [1 8, 2 4, 0 3],
        "in" => [1 8],
        "än" => [2 4, 0 1],
        "ä" => [4 17, 3 1],
    } listed {}, true, None),
    // ADE_PL, from ABE_PL.
    relation!(ADE_PL, [ABE_PL], [("~ttAkAAn", "~llAkAAn"), ("~ttAkin", "~llAkin"), ("~ttA", "~llA")], rules {
        "" => [2 32, 1 4, 0 3],
        "a" => [2 22],
        "n" => [1 4, 0 3],
        "in" => [1 4],
        "ä" => [2 10],
    } listed {}, true, None),
    // ABL_SG, from INE_SG.
    relation!(ABL_SG, [INE_SG], [("~ssAkAAn", "~ltAkAAn"), ("~ssAkin", "~ltAkin"), ("~ssAAn", "~ltAAn"), ("~VnA", "~ltA"), ("~ssA", "~ltA")], rules {
        "" => [4 48, 1 8, 2 4, 0 3, 3 1],
        "a" => [4 31],
        "n" => [1 8, 2 4, 0 3],
        "in" => [1 8],
        "än" => [2 4, 0 1],
        "ä" => [4 17, 3 1],
    } listed {}, true, None),
    // ABL_PL, from ABE_PL.
    relation!(ABL_PL, [ABE_PL], [("~ttAkAAn", "~ltAkAAn"), ("~ttAkin", "~ltAkin"), ("~ttA", "~ltA")], rules {
        "" => [2 32, 1 4, 0 3],
        "a" => [2 22],
        "n" => [1 4, 0 3],
        "in" => [1 4],
        "ä" => [2 10],
    } listed {}, true, None),
    // ALL_SG, from NOM_SG.
    relation!(ALL_SG, [NOM_SG], [("~kin", "~llekin"), ("~nen", "~sellV"), ("~Aä", "~ulle"), ("~kA", "~lle"), ("~pi", "~mAlle"), ("~ä", "~ulle"), ("~", "~ellV"), ("~", "~llVVn"), ("~", "~lle")], rules {
        "" => [8 10, 1 7, 5 6, 0 4, 4 3, 2 2, 3 2, 6 2, 7 2],
        "e" => [7 2, 8 1],
        "i" => [4 3, 8 3],
        "n" => [1 7, 0 4, 6 2],
        "en" => [1 7],
        "in" => [0 4],
        "ä" => [5 6, 2 2, 3 1, 8 1],
    } listed {}, true, None),
    // ALL_PL, from ILL_PL.
    relation!(ALL_PL, [ILL_PL], [("~hVnkAAn", "~llekAAn"), ("~hVnkVn", "~llekin"), ("~piVn", "~mille"), ("~hVn", "~lle"), ("~Vn", "~lle")], rules {
        "" => [3 17, 4 12, 1 6, 2 4, 0 2],
        "hin" => [3 17],
        "iin" => [4 12, 2 4],
        "piin" => [2 4],
        "kin" => [1 6],
        "än" => [0 2],
    } listed {}, true, None),
    // ESS_SG, from INE_SG.
    relation!(ESS_SG, [INE_SG], [("~ssAkAAn", "~nAkAAn"), ("~ssAkin", "~nAkin"), ("~mAssA", "~pAnA"), ("~ssAAn", "~nAAn"), ("~ssA", "~nA")], rules {
        "" => [4 37, 1 7, 2 3, 3 3, 0 2],
        "a" => [4 24, 2 3],
        "n" => [1 7, 3 3, 0 2],
        "in" => [1 7],
        "ä" => [4 13],
    } listed {}, true, None),
    // ESS_PL, from INE_PL.
    relation!(ESS_PL, [INE_PL], [("~ssAkAAn", "~nAkAAn"), ("~ssAkin", "~nAkin"), ("~missA", "~pinA"), ("~ssA", "~nA")], rules {
        "" => [3 30, 1 6, 2 4, 0 2],
        "a" => [3 16, 2 4],
        "mmissa" => [2 4],
        "n" => [1 6, 0 2],
        "in" => [1 6],
        "ä" => [3 14],
    } listed {}, true, None),
    // TRA_SG, from ALL_SG.
    relation!(TRA_SG, [ALL_SG], [("~llVkAAn", "~ksikAAn"), ("~llekin", "~ksikVn"), ("~llVVn", "~ksVVn"), ("~lle", "~ksi")], rules {
        "" => [3 48, 1 8, 2 3, 0 2],
        "e" => [3 48],
        "n" => [1 8, 2 3, 0 2],
        "en" => [2 3],
        "in" => [1 8],
    } listed {}, true, None),
    // TRA_PL, from ALL_PL.
    relation!(TRA_PL, [ALL_PL], [("~llekaan", "~ksVkAAn"), ("~llekään", "~ksVkAAn"), ("~llekin", "~ksVkVn"), ("~lle", "~ksV")], rules {
        "" => [3 36, 2 7, 0 2, 1 2],
        "e" => [3 36],
        "n" => [2 7, 0 2, 1 2],
        "in" => [2 7],
    } listed {}, true, None),
    // ABE_SG, from INE_SG.
    relation!(ABE_SG, [INE_SG], [("~ssAkAAn", "~ttAkAAn"), ("~ssAkin", "~ttAkin"), ("~ssAAn", "~ttAAn"), ("~ssA", "~ttA")], rules {
        "" => [3 41, 1 4, 0 3, 2 2],
        "a" => [3 28],
        "n" => [1 4, 0 3, 2 2],
        "in" => [1 4],
        "ä" => [3 13],
    } listed {}, true, None),
    // ABE_PL, from ALL_PL.
    relation!(ABE_PL, [ALL_PL], [("~llekaan", "~ttAkAAn"), ("~llekin", "~ttAkin"), ("~lle", "~ttA")], rules {
        "" => [2 32, 1 4, 0 2],
        "e" => [2 32],
        "n" => [1 4, 0 2],
    } listed {}, true, None),
    // INS_SG, from ALL_SG. Few or no words have it: changed as ALL_PL is into INS_PL.
    relation!(INS_SG, [ALL_SG], [], none, true, Some((ALL_PL, INS_PL))),
    // INS_PL, from ALL_PL.
    relation!(INS_PL, [ALL_PL], [("~llekaan", "~nkAAn"), ("~llekin", "~nkVn"), ("~lle", "~n")], rules {
        "" => [2 27, 1 4, 0 2],
        "e" => [2 27],
        "n" => [1 4, 0 2],
    } listed {}, true, None),
    // COM_SG, from ESS_SG. Few or no words have it: changed as ESS_PL is into COM_PL.
    relation!(COM_SG, [ESS_SG], [], none, true, Some((ESS_PL, COM_PL))),
    // COM_PL, from ESS_PL.
    relation!(COM_PL, [ESS_PL], [("~AkAAn", "~ekAAn"), ("~Akin", "~ekin"), ("~Ako", "~eko"), ("~a~a", "~e~e"), ("~a", "~e"), ("~ä", "~e")], rules {
        "" => [4 21, 5 4, 0 2, 1 2, 3 2, 2 1],
        "a" => [4 21, 3 2],
        "n" => [0 2, 1 2],
        "ä" => [5 4],
    } listed {
        3 => [
            "joinakuina", "jompinakumpina",
        ],
    }, true, None),
];
