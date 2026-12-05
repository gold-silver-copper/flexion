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
    relation!(NOM_PL, [ALL_SG], [("sinulle~", "te~"), ("~inulle", "~e"), ("~lle", "~t"), ("~lle", "~tkA"), ("~llekaan", "~tkAAn"), ("~llekin", "~tkin"), ("~nellekin", "~tkAkin"), ("~änelle", "~e")], rules {
        "" => [2 27, 5 4, 0 2, 1 2, 3 2, 4 2, 6 2, 7 2],
        "alle" => [2 11],
        "n" => [5 4, 4 2, 6 2],
    } listed {
        0 => [
            "sinulle",
        ],
        1 => [
            "minulle",
        ],
        2 => [
            "mille",
        ],
        3 => [
            "jolle", "mille",
        ],
        6 => [
            "kenellekin",
        ],
        7 => [
            "hänelle",
        ],
    }, true, None),
    // GEN_SG, from NOM_SG.
    relation!(GEN_SG, [NOM_SG], [("mi~", "min~"), ("~", "~en"), ("~", "~n"), ("~nen", "~sen"), ("~pi", "~mAn"), ("~s", "~An"), ("~ta", "~dAn"), ("~ä", "~un"), ("~ää", "~un")], rules {
        "" => [2 12, 3 7, 7 6, 0 4, 4 3, 1 2, 5 2, 6 2, 8 2],
        "a" => [2 3, 6 2],
        "i" => [2 3, 4 3],
        "n" => [3 7, 0 3, 1 2],
        "en" => [3 7],
        "s" => [5 2],
        "ä" => [7 6, 2 2, 8 2],
    } listed {}, true, None),
    // GEN_PL, from PAR_PL.
    relation!(GEN_PL, [PAR_PL], [("~a", "~en"), ("~ia", "~ten"), ("~ta", "~den"), ("~takin", "~denkin"), ("~tä", "~dAn"), ("~tä", "~den"), ("~täkin", "~denkin"), ("~ä", "~en")], rules {
        "" => [0 16, 4 6, 1 5, 2 4, 5 4, 3 3, 7 3, 6 2],
        "a" => [0 16, 1 5, 2 4],
        "sia" => [1 5, 0 1],
        "ta" => [2 4],
        "n" => [3 3, 6 2],
        "ä" => [4 6, 5 4, 7 3],
        "iä" => [7 3],
        "tä" => [4 6, 5 4],
    } listed {
        0 => [
            "monensia",
        ],
        5 => [
            "niitä",
        ],
    }, true, None),
    // PAR_SG, from GEN_SG.
    relation!(PAR_SG, [GEN_SG], [("~dan", "~tAA"), ("~en", "~tA"), ("~man", "~pAA"), ("~n", "~A"), ("~n", "~a"), ("~n", "~tA"), ("~nenkin", "~tAkin"), ("~nkin", "~tAkin"), ("~nsä", "~AAn")], rules {
        "" => [3 12, 1 11, 5 4, 7 4, 2 3, 4 3, 8 3, 0 2, 6 2],
        "an" => [2 3, 0 2, 4 2, 3 1],
        "en" => [1 11, 4 1],
        "in" => [7 4, 3 2, 6 2, 5 1],
        "un" => [3 8, 5 1],
        "ä" => [8 3],
    } listed {
        0 => [
            "moniahdan", "monikahdan",
        ],
        5 => [
            "tän",
        ],
        6 => [
            "kenenkin",
        ],
    }, true, None),
    // PAR_PL, from ESS_PL.
    relation!(PAR_PL, [ESS_PL], [("min~", "mit~"), ("~ina", "~ja"), ("~na", "~a"), ("~na", "~tA"), ("~nakaan", "~AkAAn"), ("~nakin", "~tAkin"), ("~nä", "~A"), ("~nä", "~tA"), ("~näkin", "~tAkin")], rules {
        "" => [2 15, 7 12, 1 6, 3 4, 0 3, 5 3, 6 3, 4 2, 8 2],
        "a" => [2 15, 1 6, 3 4],
        "oina" => [1 5, 3 2],
        "n" => [5 3, 0 2, 4 2, 8 2],
        "ä" => [7 12, 6 3],
    } listed {
        3 => [
            "joina", "muina", "noina",
        ],
        6 => [
            "meikäreikinä", "yksinä",
        ],
    }, true, None),
    // INE_SG, from ABE_SG.
    relation!(INE_SG, [ABE_SG], [("~tta", "~ssa"), ("~ttakaan", "~ssAkAAn"), ("~ttakin", "~ssAkin"), ("~ttä", "~ssA"), ("~ttään", "~ssAAn")], rules {
        "" => [0 31, 3 13, 2 4, 1 2, 4 2],
        "a" => [0 31],
        "n" => [2 4, 1 2, 4 2],
        "in" => [2 4],
        "ä" => [3 13],
    } listed {}, true, None),
    // INE_PL, from NOM_PL.
    relation!(INE_PL, [NOM_PL], [("~", "~issA"), ("~at", "~issA"), ("~at", "~oissA"), ("~et", "~issa"), ("~t", "~issa"), ("~tkin", "~issAkin"), ("~tkäkin", "~issAkin")], rules {
        "" => [1 8, 3 7, 0 6, 2 4, 5 3, 4 2, 6 2],
        "e" => [0 6],
        "n" => [5 3, 6 2],
        "t" => [1 8, 3 7, 2 4, 4 2],
        "at" => [1 8, 2 4],
        "et" => [3 7, 4 1],
    } listed {}, false, None),
    // ELA_SG, from INE_SG.
    relation!(ELA_SG, [INE_SG], [("~sa", "~ta"), ("~sakaan", "~tAkAAn"), ("~sakin", "~tAkin"), ("~sä", "~tA"), ("~säkin", "~tAkin"), ("~sään", "~tAAn")], rules {
        "" => [0 34, 3 17, 2 4, 4 4, 5 4, 1 2],
        "a" => [0 34],
        "n" => [2 4, 4 4, 5 4, 1 2],
        "in" => [2 4, 4 4],
        "än" => [5 4],
        "ä" => [3 17],
    } listed {}, true, None),
    // ELA_PL, from INE_PL.
    relation!(ELA_PL, [INE_PL], [("~sa", "~ta"), ("~sakaan", "~tAkAAn"), ("~sakin", "~tAkin"), ("~sä", "~tA"), ("~säkin", "~tAkin")], rules {
        "" => [0 25, 3 14, 2 4, 4 3, 1 2],
        "a" => [0 25],
        "n" => [2 4, 4 3, 1 2],
        "ä" => [3 14],
    } listed {}, true, None),
    // ILL_SG, from GEN_SG.
    relation!(ILL_SG, [GEN_SG], [("m~", "mih~"), ("~dan", "~tAAn"), ("~man", "~pAAn"), ("~n", "~Vn"), ("~n", "~hVn"), ("~n", "~seVn"), ("~nkin", "~Vnkin"), ("~nsä", "~VnsA")], rules {
        "" => [3 25, 4 8, 2 3, 7 3, 0 2, 1 2, 5 2, 6 2],
        "dan" => [1 2],
        "man" => [3 4, 2 3],
        "en" => [3 12],
        "un" => [3 5, 4 5],
        "ä" => [7 3],
    } listed {
        4 => [
            "sun", "tän",
        ],
        5 => [
            "erään",
        ],
    }, true, None),
    // ILL_PL, from PAR_PL.
    relation!(ILL_PL, [PAR_PL], [("~a", "~Vn"), ("~akaan", "~VnkAAn"), ("~ja", "~ihVn"), ("~ta", "~hVn"), ("~takin", "~hVnkVn"), ("~tä", "~hVn"), ("~täkin", "~hVnkVn"), ("~tään", "~hVnkAAn"), ("~ä", "~Vn")], rules {
        "" => [0 15, 5 11, 2 6, 3 3, 4 3, 6 3, 8 3, 1 2, 7 2],
        "a" => [0 15, 2 6, 3 3],
        "ia" => [0 15],
        "ja" => [2 6],
        "ta" => [3 3],
        "n" => [4 3, 6 3, 1 2, 7 2],
        "ä" => [5 11, 8 3],
        "iä" => [8 3],
        "tä" => [5 11],
    } listed {}, true, None),
    // ADE_SG, from INE_SG.
    relation!(ADE_SG, [INE_SG], [("~ssa", "~lla"), ("~ssakaan", "~llAkAAn"), ("~ssakin", "~llAkin"), ("~ssä", "~llA"), ("~ssäkin", "~llAkin"), ("~ssään", "~llAAn")], rules {
        "" => [0 34, 3 17, 2 4, 4 4, 5 4, 1 2],
        "a" => [0 34],
        "n" => [2 4, 4 4, 5 4, 1 2],
        "in" => [2 4, 4 4],
        "än" => [5 4],
        "ä" => [3 17],
    } listed {}, true, None),
    // ADE_PL, from INE_PL.
    relation!(ADE_PL, [INE_PL], [("~ssa", "~lla"), ("~ssakaan", "~llAkAAn"), ("~ssakin", "~llAkin"), ("~ssä", "~llA"), ("~ssäkin", "~llAkin")], rules {
        "" => [0 25, 3 14, 2 4, 4 3, 1 2],
        "a" => [0 25],
        "n" => [2 4, 4 3, 1 2],
        "ä" => [3 14],
    } listed {}, true, None),
    // ABL_SG, from ADE_SG.
    relation!(ABL_SG, [ADE_SG], [("~la", "~ta"), ("~lakaan", "~tAkAAn"), ("~lakin", "~tAkin"), ("~lä", "~tA"), ("~läkin", "~tAkin"), ("~lään", "~tAAn")], rules {
        "" => [0 34, 3 18, 2 4, 4 4, 5 4, 1 2],
        "a" => [0 34],
        "n" => [2 4, 4 4, 5 4, 1 2],
        "in" => [2 4, 4 4],
        "än" => [5 4],
        "ä" => [3 18],
    } listed {}, true, None),
    // ABL_PL, from INE_PL.
    relation!(ABL_PL, [INE_PL], [("~ssa", "~lta"), ("~ssakaan", "~ltAkAAn"), ("~ssakin", "~ltAkin"), ("~ssä", "~ltA"), ("~ssäkin", "~ltAkin")], rules {
        "" => [0 25, 3 14, 2 4, 4 3, 1 2],
        "a" => [0 25],
        "n" => [2 4, 4 3, 1 2],
        "ä" => [3 14],
    } listed {}, true, None),
    // ALL_SG, from GEN_SG.
    relation!(ALL_SG, [GEN_SG], [("~n", "~lle"), ("~nkaan", "~llekAAn"), ("~nkin", "~llekin"), ("~nkään", "~llekAAn"), ("~nsä", "~llVVn")], rules {
        "" => [0 48, 2 7, 1 2, 3 2, 4 2],
        "kaan" => [1 2],
        "en" => [0 16],
        "in" => [2 7, 0 3],
        "kin" => [2 7],
        "kään" => [3 2],
        "ä" => [4 2],
    } listed {}, false, None),
    // ALL_PL, from INE_PL.
    relation!(ALL_PL, [INE_PL], [("~ssa", "~lle"), ("~ssakaan", "~llekAAn"), ("~ssakin", "~llekin"), ("~ssä", "~lle"), ("~ssäkin", "~llekin")], rules {
        "" => [0 25, 3 14, 2 4, 4 3, 1 2],
        "a" => [0 25],
        "n" => [2 4, 4 3, 1 2],
        "ä" => [3 14],
    } listed {}, true, None),
    // ESS_SG, from ADE_SG.
    relation!(ESS_SG, [ADE_SG], [("~dalla", "~tAnA"), ("~lla", "~na"), ("~llakin", "~nAkin"), ("~llä", "~nA"), ("~lläkin", "~nAkin"), ("~llään", "~nAAn"), ("~malla", "~pAnA")], rules {
        "" => [1 25, 3 14, 4 4, 2 3, 5 3, 6 3, 0 2],
        "a" => [1 25, 6 3, 0 2],
        "mmalla" => [6 3],
        "n" => [4 4, 2 3, 5 3],
        "än" => [5 3],
        "ä" => [3 14],
    } listed {
        0 => [
            "moniahdalla", "monikahdalla",
        ],
    }, true, None),
    // ESS_PL, from INE_PL.
    relation!(ESS_PL, [INE_PL], [("~doissa", "~toinA"), ("~missa", "~pinA"), ("~ssa", "~na"), ("~ssakin", "~nAkin"), ("~ssä", "~nA"), ("~ssäkin", "~nAkin")], rules {
        "" => [2 17, 4 14, 1 4, 3 3, 5 3, 0 2],
        "a" => [2 17, 1 4, 0 2],
        "mmissa" => [1 4],
        "n" => [3 3, 5 3],
        "ä" => [4 14],
    } listed {
        0 => [
            "moniahdoissa", "monikahdoissa",
        ],
    }, true, None),
    // TRA_SG, from ALL_SG.
    relation!(TRA_SG, [ALL_SG], [("~lle", "~ksi"), ("~lleen", "~ksVVn"), ("~llekaan", "~ksikAAn"), ("~llekin", "~ksikVn"), ("~llekään", "~ksikAAn")], rules {
        "" => [0 51, 3 8, 1 3, 2 2, 4 2],
        "e" => [0 51],
        "n" => [3 8, 1 3, 2 2, 4 2],
        "en" => [1 3],
        "in" => [3 8],
    } listed {}, true, None),
    // TRA_PL, from ALL_PL.
    relation!(TRA_PL, [ALL_PL], [("~lle", "~ksV"), ("~llekaan", "~ksVkAAn"), ("~llekin", "~ksVkVn"), ("~llekään", "~ksVkAAn")], rules {
        "" => [0 39, 2 7, 1 2, 3 2],
        "e" => [0 39],
        "n" => [2 7, 1 2, 3 2],
        "in" => [2 7],
    } listed {}, true, None),
    // ABE_SG, from ALL_SG.
    relation!(ABE_SG, [ALL_SG], [("~lle", "~ttA"), ("~lle", "~tta"), ("~lleen", "~ttAAn"), ("~llekaan", "~ttAkAAn"), ("~llekin", "~ttAkin")], rules {
        "" => [0 40, 1 4, 4 4, 2 2, 3 2],
        "e" => [0 40, 1 4],
        "n" => [4 4, 2 2, 3 2],
        "in" => [4 4],
    } listed {
        1 => [
            "kaikelle",
        ],
    }, true, None),
    // ABE_PL, from INE_PL.
    relation!(ABE_PL, [INE_PL], [("~ssa", "~tta"), ("~ssakaan", "~ttAkAAn"), ("~ssakin", "~ttAkin"), ("~ssä", "~ttA")], rules {
        "" => [0 25, 3 10, 2 4, 1 2],
        "a" => [0 25],
        "n" => [2 4, 1 2],
        "ä" => [3 10],
    } listed {}, true, None),
    // INS_SG, from ALL_SG. Few or no words have it: changed as ALL_PL is into INS_PL.
    relation!(INS_SG, [ALL_SG], [("~lle", "~n"), ("~llekaan", "~nkAAn"), ("~llekin", "~nkVn")], rules {
        "" => [0 30, 2 4, 1 2],
        "e" => [0 30],
        "n" => [2 4, 1 2],
    } listed {}, true, Some((ALL_PL, INS_PL))),
    // INS_PL, from INE_PL.
    relation!(INS_PL, [INE_PL], [("~ssa", "~n"), ("~ssakaan", "~nkAAn"), ("~ssakin", "~nkVn"), ("~ssä", "~n")], rules {
        "" => [0 25, 3 5, 2 4, 1 2],
        "a" => [0 25],
        "n" => [2 4, 1 2],
        "ä" => [3 5],
    } listed {}, true, None),
    // COM_SG, from ESS_SG. Few or no words have it: changed as ESS_PL is into COM_PL.
    relation!(COM_SG, [ESS_SG], [], none, true, Some((ESS_PL, COM_PL))),
    // COM_PL, from ESS_PL.
    relation!(COM_PL, [ESS_PL], [("~a", "~e"), ("~akaan", "~ekAAn"), ("~akin", "~ekin"), ("~ä", "~e")], rules {
        "" => [0 24, 3 4, 1 2, 2 2],
        "a" => [0 24],
        "n" => [1 2, 2 2],
        "ä" => [3 4],
    } listed {}, true, None),
];
