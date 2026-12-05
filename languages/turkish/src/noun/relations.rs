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
    // NOM_PL, from NOM_SG.
    relation!(NOM_PL, [NOM_SG], [], none, true, None),
    // ACC_SG, from POSSESSIVE_NOM_ONE_1SG.
    relation!(ACC_SG, [POSSESSIVE_NOM_ONE_1SG], [("~m", "~"), ("~m", "~yI"), ("~m", "~yi"), ("~m", "~yı")], rules {
        "" => [0 4906, 1 3322, 3 5, 2 2],
        "am" => [1 1209, 2 1],
        "em" => [1 805],
        "im" => [0 1961, 1 520],
        "obim" => [1 7],
        "cim" => [1 140, 0 28],
        "idim" => [0 31, 1 1],
        "afim" => [1 6],
        "ifim" => [0 22],
        "gim" => [0 17, 1 14],
        "lgim" => [1 6],
        "ngim" => [0 15, 1 1],
        "ahim" => [1 4],
        "jim" => [1 26, 0 3],
        "kim" => [0 24, 1 20],
        "ilim" => [0 56, 1 4],
        "olim" => [1 5],
        "mim" => [0 162, 1 21],
        "amim" => [1 4],
        "imim" => [0 80, 1 1],
        "omim" => [1 3],
        "rmim" => [1 3],
        "nim" => [0 190, 1 25],
        "anim" => [1 5, 0 2],
        "inim" => [0 70, 1 1],
        "nnim" => [1 3],
        "onim" => [1 6],
        "opim" => [1 4],
        "arim" => [1 4],
        "irim" => [0 52, 1 2],
        "orim" => [1 4],
        "asim" => [1 6],
        "isim" => [0 30],
        "tim" => [0 355, 1 36],
        "patim" => [1 3],
        "etim" => [0 261, 1 3],
        "ltim" => [1 8, 0 1],
        "ntim" => [1 14, 0 5],
        "rtim" => [1 5, 0 2],
        "eyim" => [0 18],
        "azim" => [1 6],
        "izim" => [0 33, 1 1],
        "çim" => [1 66, 0 6],
        "içim" => [0 3],
        "ğim" => [0 440, 1 1],
        "şim" => [0 64, 1 6],
        "om" => [1 80, 3 1],
        "rm" => [1 4],
        "um" => [0 776, 1 159, 3 2],
        "cum" => [1 63, 0 14],
        "kum" => [1 7, 0 6],
        "mum" => [0 90, 1 3],
        "amum" => [1 2],
        "num" => [0 186, 1 2],
        "untum" => [1 5, 3 1],
        "ozum" => [0 32],
        "çum" => [1 14, 0 2],
        "ğum" => [0 151, 1 3],
        "zm" => [1 4],
        "âm" => [1 4],
        "üm" => [0 335, 1 92],
        "cüm" => [1 23, 0 4],
        "güm" => [1 6],
        "ülüm" => [0 22],
        "ümüm" => [0 21],
        "ünüm" => [0 20],
        "rüm" => [0 82, 1 9],
        "görüm" => [1 4],
        "üsüm" => [0 17],
        "tüm" => [1 19, 0 13],
        "ntüm" => [1 10],
        "çüm" => [1 12, 0 2],
        "ğüm" => [0 42, 1 1],
        "şüm" => [0 16],
        "ım" => [0 1834, 1 430],
        "bım" => [0 57, 1 1],
        "cım" => [1 205, 0 51],
        "acım" => [1 59, 0 33],
        "rıcım" => [1 28],
        "dım" => [0 63, 1 4],
        "fım" => [0 34],
        "gım" => [1 8, 0 1],
        "hım" => [0 33],
        "jım" => [0 23],
        "mım" => [0 131],
        "nım" => [0 277, 1 4],
        "rım" => [0 172, 1 13],
        "sım" => [0 69, 1 4],
        "tım" => [0 138, 1 60],
        "atım" => [0 103, 1 3],
        "ltım" => [1 11, 0 3],
        "ntım" => [1 31, 0 4],
        "rtım" => [1 14, 0 6],
        "ıtım" => [0 12],
        "zım" => [0 78, 1 5],
        "çım" => [1 61, 0 4],
        "ğım" => [0 451, 1 11],
        "ığım" => [0 273],
        "şım" => [0 92, 1 3],
    } listed {
        0 => [
            "haccım",
        ],
    }, true, None),
    // ACC_PL, from NOM_PL.
    relation!(ACC_PL, [NOM_PL], [("~", "~I")], rules {
        "" => [0 10216],
    } listed {}, true, None),
    // DAT_SG, from ACC_SG.
    relation!(DAT_SG, [ACC_SG], [("~i", "~e"), ("~u", "~a"), ("~ü", "~e"), ("~ı", "~a")], rules {
        "" => [0 4211, 3 4192, 1 1406, 2 592],
        "i" => [0 4211],
        "u" => [1 1406],
        "ü" => [2 592],
        "ı" => [3 4192],
    } listed {}, true, None),
    // DAT_PL, from NOM_PL.
    relation!(DAT_PL, [NOM_PL], [("~", "~A")], rules {
        "" => [0 10216],
    } listed {}, true, None),
    // LOC_SG, from NOM_SG.
    relation!(LOC_SG, [NOM_SG], [("~", "~dA"), ("~", "~da"), ("~", "~de"), ("~", "~tA"), ("~", "~te")], rules {
        "" => [0 6999, 3 3260, 2 91, 4 39, 1 12],
        "a" => [0 1379, 2 2],
        "d" => [0 16, 2 1],
        "e" => [0 987, 1 6],
        "f" => [3 109, 4 2],
        "g" => [0 40, 2 1],
        "h" => [3 70],
        "i" => [0 682],
        "j" => [0 51],
        "k" => [3 1455, 4 7],
        "ak" => [3 215, 4 5],
        "ik" => [3 426],
        "l" => [0 315, 2 83, 1 1],
        "al" => [0 57, 2 50],
        "el" => [0 73],
        "il" => [0 81, 1 1],
        "ol" => [2 20, 0 18],
        "âl" => [2 4],
        "ül" => [0 31],
        "ıl" => [0 25],
        "m" => [0 533, 1 1],
        "n" => [0 988, 2 3, 1 1],
        "o" => [0 111],
        "p" => [3 157, 4 1],
        "r" => [0 706, 1 3, 2 1],
        "s" => [3 239, 0 2, 4 1],
        "t" => [3 867, 4 28, 0 3],
        "at" => [3 179, 4 27],
        "aat" => [4 7, 3 6],
        "hat" => [3 10, 4 7],
        "kat" => [3 14, 4 8],
        "et" => [3 333, 0 1],
        "u" => [0 184],
        "v" => [0 33],
        "y" => [0 71],
        "z" => [0 254],
        "ç" => [3 143],
        "ü" => [0 112],
        "ğ" => [0 25],
        "ı" => [0 492],
        "ş" => [3 220, 0 3],
        "baş" => [3 6, 0 3],
    } listed {}, true, None),
    // LOC_PL, from NOM_PL.
    relation!(LOC_PL, [NOM_PL], [("~", "~dA")], rules {
        "" => [0 10216],
    } listed {}, true, None),
    // ABL_SG, from LOC_SG.
    relation!(ABL_SG, [LOC_SG], [("~", "~n")], rules {
        "" => [0 10401],
    } listed {}, true, None),
    // ABL_PL, from NOM_PL.
    relation!(ABL_PL, [NOM_PL], [("~", "~dAn")], rules {
        "" => [0 10216],
    } listed {}, true, None),
    // GEN_SG, from POSSESSIVE_NOM_ONE_2SG.
    relation!(GEN_SG, [POSSESSIVE_NOM_ONE_2SG], [("~", "~"), ("~", "~In"), ("~", "~in"), ("~", "~ın")], rules {
        "" => [0 4906, 1 3322, 3 5, 2 2],
        "an" => [1 1209, 2 1],
        "en" => [1 805],
        "in" => [0 1961, 1 520],
        "obin" => [1 7],
        "cin" => [1 140, 0 28],
        "idin" => [0 31, 1 1],
        "afin" => [1 6],
        "ifin" => [0 22],
        "gin" => [0 17, 1 14],
        "lgin" => [1 6],
        "ngin" => [0 15, 1 1],
        "ahin" => [1 4],
        "jin" => [1 26, 0 3],
        "kin" => [0 24, 1 20],
        "ilin" => [0 56, 1 4],
        "olin" => [1 5],
        "min" => [0 162, 1 21],
        "amin" => [1 4],
        "imin" => [0 80, 1 1],
        "omin" => [1 3],
        "rmin" => [1 3],
        "nin" => [0 190, 1 25],
        "anin" => [1 5, 0 2],
        "inin" => [0 70, 1 1],
        "nnin" => [1 3],
        "onin" => [1 6],
        "opin" => [1 4],
        "arin" => [1 4],
        "irin" => [0 52, 1 2],
        "orin" => [1 4],
        "asin" => [1 6],
        "isin" => [0 30],
        "tin" => [0 355, 1 36],
        "patin" => [1 3],
        "etin" => [0 261, 1 3],
        "ltin" => [1 8, 0 1],
        "ntin" => [1 14, 0 5],
        "rtin" => [1 5, 0 2],
        "eyin" => [0 18],
        "azin" => [1 6],
        "izin" => [0 33, 1 1],
        "çin" => [1 66, 0 6],
        "için" => [0 3],
        "ğin" => [0 440, 1 1],
        "şin" => [0 64, 1 6],
        "on" => [1 80, 3 1],
        "rn" => [1 4],
        "un" => [0 776, 1 159, 3 2],
        "cun" => [1 63, 0 14],
        "kun" => [1 7, 0 6],
        "mun" => [0 90, 1 3],
        "amun" => [1 2],
        "nun" => [0 186, 1 2],
        "untun" => [1 5, 3 1],
        "ozun" => [0 32],
        "çun" => [1 14, 0 2],
        "ğun" => [0 151, 1 3],
        "zn" => [1 4],
        "ân" => [1 4],
        "ün" => [0 335, 1 92],
        "cün" => [1 23, 0 4],
        "gün" => [1 6],
        "ülün" => [0 22],
        "ümün" => [0 21],
        "ünün" => [0 20],
        "rün" => [0 82, 1 9],
        "görün" => [1 4],
        "üsün" => [0 17],
        "tün" => [1 19, 0 13],
        "ntün" => [1 10],
        "çün" => [1 12, 0 2],
        "ğün" => [0 42, 1 1],
        "şün" => [0 16],
        "ın" => [0 1834, 1 430],
        "bın" => [0 57, 1 1],
        "cın" => [1 205, 0 51],
        "acın" => [1 59, 0 33],
        "rıcın" => [1 28],
        "dın" => [0 63, 1 4],
        "fın" => [0 34],
        "gın" => [1 8, 0 1],
        "hın" => [0 33],
        "jın" => [0 23],
        "mın" => [0 131],
        "nın" => [0 277, 1 4],
        "rın" => [0 172, 1 13],
        "sın" => [0 69, 1 4],
        "tın" => [0 138, 1 60],
        "atın" => [0 103, 1 3],
        "ltın" => [1 11, 0 3],
        "ntın" => [1 31, 0 4],
        "rtın" => [1 14, 0 6],
        "ıtın" => [0 12],
        "zın" => [0 78, 1 5],
        "çın" => [1 61, 0 4],
        "ğın" => [0 451, 1 11],
        "ığın" => [0 273],
        "şın" => [0 92, 1 3],
    } listed {
        0 => [
            "haccın",
        ],
    }, true, None),
    // GEN_PL, from NOM_PL.
    relation!(GEN_PL, [NOM_PL], [("~", "~In")], rules {
        "" => [0 10216],
    } listed {}, true, None),
    // POSSESSIVE_NOM_ONE_1SG, from NOM_SG.
    relation!(POSSESSIVE_NOM_ONE_1SG, [NOM_SG], [], none, true, None),
    // POSSESSIVE_NOM_ONE_2SG, from POSSESSIVE_NOM_ONE_1SG.
    relation!(POSSESSIVE_NOM_ONE_2SG, [POSSESSIVE_NOM_ONE_1SG], [("~m", "~n")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_NOM_ONE_3SG, from ACC_SG.
    relation!(POSSESSIVE_NOM_ONE_3SG, [ACC_SG], [("~", "~"), ("~yi", "~si"), ("~yu", "~sI"), ("~yü", "~sI"), ("~yı", "~sı")], rules {
        "" => [0 4906, 4 1657, 1 1336, 2 243, 3 93],
        "i" => [0 1961, 1 1336],
        "bi" => [0 40],
        "ci" => [0 28],
        "di" => [0 59],
        "fi" => [0 31],
        "gi" => [0 17],
        "hi" => [0 20],
        "ki" => [0 24],
        "li" => [0 158],
        "mi" => [0 162],
        "ni" => [0 190],
        "pi" => [0 9],
        "ri" => [0 192],
        "si" => [0 69],
        "ti" => [0 355],
        "vi" => [0 14],
        "yi" => [1 1336, 0 19],
        "üzeyi" => [0 2],
        "iyi" => [1 520],
        "zi" => [0 53],
        "çi" => [0 6],
        "ği" => [0 440],
        "şi" => [0 64],
        "u" => [0 776, 2 243],
        "bu" => [0 17],
        "cu" => [0 14],
        "du" => [0 25],
        "lu" => [0 37],
        "mu" => [0 90],
        "nu" => [0 186],
        "pu" => [0 10],
        "ru" => [0 59],
        "su" => [0 32],
        "tu" => [0 42],
        "yu" => [2 243, 0 10],
        "zu" => [0 55],
        "ğu" => [0 151],
        "şu" => [0 20],
        "ü" => [0 335, 3 93],
        "dü" => [0 11],
        "lü" => [0 46],
        "mü" => [0 24],
        "nü" => [0 26],
        "rü" => [0 82],
        "sü" => [0 22],
        "tü" => [0 13],
        "yü" => [3 93, 0 4],
        "öyü" => [0 3, 3 1],
        "zü" => [0 17],
        "ğü" => [0 42],
        "şü" => [0 16],
        "ı" => [0 1834, 4 1657],
        "aı" => [0 15],
        "bı" => [0 57],
        "cı" => [0 51],
        "dı" => [0 63],
        "fı" => [0 34],
        "hı" => [0 33],
        "jı" => [0 23],
        "kı" => [0 35],
        "lı" => [0 67],
        "mı" => [0 131],
        "nı" => [0 277],
        "pı" => [0 6],
        "rı" => [0 172],
        "sı" => [0 69],
        "tı" => [0 138],
        "vı" => [0 6],
        "yı" => [4 1657, 0 26],
        "bayı" => [4 26, 0 4],
        "mayı" => [4 634, 0 1],
        "tayı" => [4 49, 0 5],
        "ıyı" => [4 430],
        "zı" => [0 78],
        "ğı" => [0 451],
        "şı" => [0 92],
    } listed {
        0 => [
            "aksuyu", "olmayı", "suyu",
        ],
    }, true, None),
    // POSSESSIVE_NOM_ONE_1PL, from POSSESSIVE_NOM_ONE_1SG.
    relation!(POSSESSIVE_NOM_ONE_1PL, [POSSESSIVE_NOM_ONE_1SG], [("~", "~Iz"), ("~", "~iz"), ("~", "~ız")], rules {
        "" => [0 8232, 2 5, 1 2],
        "im" => [0 2481],
    } listed {}, true, None),
    // POSSESSIVE_NOM_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_NOM_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~miz", "~niz"), ("~muz", "~nIz"), ("~müz", "~nIz"), ("~mız", "~nız")], rules {
        "" => [3 3495, 0 3297, 1 1019, 2 428],
        "iz" => [0 3297],
        "uz" => [1 1019],
        "üz" => [2 428],
        "ız" => [3 3495],
    } listed {}, true, None),
    // POSSESSIVE_NOM_ONE_3PL, from ACC_PL.
    relation!(POSSESSIVE_NOM_ONE_3PL, [ACC_PL], [], none, true, None),
    // POSSESSIVE_NOM_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_NOM_MANY_1SG, [NOM_PL], [("~", "~Im")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_NOM_MANY_2SG, from GEN_PL.
    relation!(POSSESSIVE_NOM_MANY_2SG, [GEN_PL], [], none, true, None),
    // POSSESSIVE_NOM_MANY_3SG, from ACC_PL.
    relation!(POSSESSIVE_NOM_MANY_3SG, [ACC_PL], [], none, true, None),
    // POSSESSIVE_NOM_MANY_1PL, from NOM_PL.
    relation!(POSSESSIVE_NOM_MANY_1PL, [NOM_PL], [("~", "~ImIz")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_NOM_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_NOM_MANY_2PL, [NOM_PL], [("~", "~InIz")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_NOM_MANY_3PL, from ACC_PL.
    relation!(POSSESSIVE_NOM_MANY_3PL, [ACC_PL], [], none, true, None),
    // POSSESSIVE_ACC_ONE_1SG, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ACC_ONE_1SG, [POSSESSIVE_NOM_ONE_1PL], [("~z", "~")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_2SG, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ACC_ONE_2SG, [POSSESSIVE_NOM_ONE_1PL], [("~miz", "~ni"), ("~muz", "~nI"), ("~müz", "~nI"), ("~mız", "~nı")], rules {
        "" => [3 3495, 0 3297, 1 1019, 2 428],
        "iz" => [0 3297],
        "uz" => [1 1019],
        "üz" => [2 428],
        "ız" => [3 3495],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_3SG, from POSSESSIVE_NOM_ONE_3SG.
    relation!(POSSESSIVE_ACC_ONE_3SG, [POSSESSIVE_NOM_ONE_3SG], [("~", "~nI")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ACC_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~I")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ACC_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizI"), ("~muz", "~nIzI"), ("~müz", "~nIzI"), ("~mız", "~nızI")], rules {
        "" => [3 3495, 0 3297, 1 1019, 2 428],
        "iz" => [0 3297],
        "uz" => [1 1019],
        "üz" => [2 428],
        "ız" => [3 3495],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_ACC_ONE_3PL, [NOM_PL], [("~", "~InI")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_ACC_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_ACC_MANY_1SG, [NOM_PL], [("~", "~ImI")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_ACC_MANY_2SG, from POSSESSIVE_ACC_ONE_3PL.
    relation!(
        POSSESSIVE_ACC_MANY_2SG,
        [POSSESSIVE_ACC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_ACC_MANY_3SG, from POSSESSIVE_ACC_ONE_3PL.
    relation!(
        POSSESSIVE_ACC_MANY_3SG,
        [POSSESSIVE_ACC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_ACC_MANY_1PL, from NOM_PL.
    relation!(POSSESSIVE_ACC_MANY_1PL, [NOM_PL], [("~", "~ImIzI")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_ACC_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_ACC_MANY_2PL, [NOM_PL], [("~", "~InIzI")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_ACC_MANY_3PL, from POSSESSIVE_ACC_ONE_3PL.
    relation!(
        POSSESSIVE_ACC_MANY_3PL,
        [POSSESSIVE_ACC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_DAT_ONE_1SG, from POSSESSIVE_NOM_ONE_1SG.
    relation!(POSSESSIVE_DAT_ONE_1SG, [POSSESSIVE_NOM_ONE_1SG], [("~", "~A"), ("~", "~e")], rules {
        "" => [0 8236, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_2SG, from POSSESSIVE_DAT_ONE_1SG.
    relation!(POSSESSIVE_DAT_ONE_2SG, [POSSESSIVE_DAT_ONE_1SG], [("~ma", "~na"), ("~me", "~ne")], rules {
        "" => [0 4514, 1 3725],
        "a" => [0 4514],
        "e" => [1 3725],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_3SG, from POSSESSIVE_NOM_ONE_3SG.
    relation!(POSSESSIVE_DAT_ONE_3SG, [POSSESSIVE_NOM_ONE_3SG], [("~", "~nA")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_DAT_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~A")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_DAT_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizA"), ("~muz", "~nIzA"), ("~müz", "~nIzA"), ("~mız", "~nızA")], rules {
        "" => [3 3495, 0 3297, 1 1019, 2 428],
        "iz" => [0 3297],
        "uz" => [1 1019],
        "üz" => [2 428],
        "ız" => [3 3495],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_DAT_ONE_3PL, [NOM_PL], [("~", "~InA")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_DAT_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_DAT_MANY_1SG, [NOM_PL], [("~", "~ImA")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_DAT_MANY_2SG, from POSSESSIVE_DAT_ONE_3PL.
    relation!(
        POSSESSIVE_DAT_MANY_2SG,
        [POSSESSIVE_DAT_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_DAT_MANY_3SG, from POSSESSIVE_DAT_ONE_3PL.
    relation!(
        POSSESSIVE_DAT_MANY_3SG,
        [POSSESSIVE_DAT_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_DAT_MANY_1PL, from NOM_PL.
    relation!(POSSESSIVE_DAT_MANY_1PL, [NOM_PL], [("~", "~ImIzA")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_DAT_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_DAT_MANY_2PL, [NOM_PL], [("~", "~InIzA")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_DAT_MANY_3PL, from POSSESSIVE_DAT_ONE_3PL.
    relation!(
        POSSESSIVE_DAT_MANY_3PL,
        [POSSESSIVE_DAT_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_LOC_ONE_1SG, from POSSESSIVE_DAT_ONE_1SG.
    relation!(POSSESSIVE_LOC_ONE_1SG, [POSSESSIVE_DAT_ONE_1SG], [("~a", "~da"), ("~e", "~de")], rules {
        "" => [0 4514, 1 3725],
        "a" => [0 4514],
        "e" => [1 3725],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_2SG, from POSSESSIVE_DAT_ONE_1SG.
    relation!(POSSESSIVE_LOC_ONE_2SG, [POSSESSIVE_DAT_ONE_1SG], [("~ma", "~nda"), ("~me", "~nde")], rules {
        "" => [0 4514, 1 3725],
        "a" => [0 4514],
        "e" => [1 3725],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_3SG, from POSSESSIVE_DAT_ONE_3SG.
    relation!(POSSESSIVE_LOC_ONE_3SG, [POSSESSIVE_DAT_ONE_3SG], [("~a", "~dA"), ("~e", "~dA")], rules {
        "" => [0 4514, 1 3725],
        "a" => [0 4514],
        "e" => [1 3725],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_LOC_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~dA")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_LOC_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizdA"), ("~muz", "~nIzdA"), ("~müz", "~nIzdA"), ("~mız", "~nızdA")], rules {
        "" => [3 3495, 0 3297, 1 1019, 2 428],
        "iz" => [0 3297],
        "uz" => [1 1019],
        "üz" => [2 428],
        "ız" => [3 3495],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_LOC_ONE_3PL, [NOM_PL], [("~", "~IndA")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_LOC_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_LOC_MANY_1SG, [NOM_PL], [("~", "~ImdA")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_LOC_MANY_2SG, from POSSESSIVE_LOC_ONE_3PL.
    relation!(
        POSSESSIVE_LOC_MANY_2SG,
        [POSSESSIVE_LOC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_LOC_MANY_3SG, from POSSESSIVE_LOC_ONE_3PL.
    relation!(
        POSSESSIVE_LOC_MANY_3SG,
        [POSSESSIVE_LOC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_LOC_MANY_1PL, from NOM_PL.
    relation!(POSSESSIVE_LOC_MANY_1PL, [NOM_PL], [("~", "~ImIzdA")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_LOC_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_LOC_MANY_2PL, [NOM_PL], [("~", "~InIzdA")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_LOC_MANY_3PL, from POSSESSIVE_LOC_ONE_3PL.
    relation!(
        POSSESSIVE_LOC_MANY_3PL,
        [POSSESSIVE_LOC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_ABL_ONE_1SG, from POSSESSIVE_DAT_ONE_1SG.
    relation!(POSSESSIVE_ABL_ONE_1SG, [POSSESSIVE_DAT_ONE_1SG], [("~a", "~dan"), ("~e", "~den")], rules {
        "" => [0 4514, 1 3725],
        "a" => [0 4514],
        "e" => [1 3725],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_2SG, from POSSESSIVE_DAT_ONE_1SG.
    relation!(POSSESSIVE_ABL_ONE_2SG, [POSSESSIVE_DAT_ONE_1SG], [("~ma", "~ndan"), ("~me", "~nden")], rules {
        "" => [0 4514, 1 3725],
        "a" => [0 4514],
        "e" => [1 3725],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_3SG, from POSSESSIVE_DAT_ONE_3SG.
    relation!(POSSESSIVE_ABL_ONE_3SG, [POSSESSIVE_DAT_ONE_3SG], [("~a", "~dAn"), ("~e", "~dAn")], rules {
        "" => [0 4514, 1 3725],
        "a" => [0 4514],
        "e" => [1 3725],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ABL_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~dAn")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ABL_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizdAn"), ("~muz", "~nIzdAn"), ("~müz", "~nIzdAn"), ("~mız", "~nızdAn")], rules {
        "" => [3 3495, 0 3297, 1 1019, 2 428],
        "iz" => [0 3297],
        "uz" => [1 1019],
        "üz" => [2 428],
        "ız" => [3 3495],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_ABL_ONE_3PL, [NOM_PL], [("~", "~IndAn")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_ABL_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_ABL_MANY_1SG, [NOM_PL], [("~", "~ImdAn")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_ABL_MANY_2SG, from POSSESSIVE_ABL_ONE_3PL.
    relation!(
        POSSESSIVE_ABL_MANY_2SG,
        [POSSESSIVE_ABL_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_ABL_MANY_3SG, from POSSESSIVE_ABL_ONE_3PL.
    relation!(
        POSSESSIVE_ABL_MANY_3SG,
        [POSSESSIVE_ABL_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_ABL_MANY_1PL, from NOM_PL.
    relation!(POSSESSIVE_ABL_MANY_1PL, [NOM_PL], [("~", "~ImIzdAn")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_ABL_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_ABL_MANY_2PL, [NOM_PL], [("~", "~InIzdAn")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_ABL_MANY_3PL, from POSSESSIVE_ABL_ONE_3PL.
    relation!(
        POSSESSIVE_ABL_MANY_3PL,
        [POSSESSIVE_ABL_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_GEN_ONE_1SG, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_GEN_ONE_1SG, [POSSESSIVE_NOM_ONE_1PL], [("~z", "~n")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_2SG, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_GEN_ONE_2SG, [POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nin"), ("~muz", "~nIn"), ("~müz", "~nIn"), ("~mız", "~nın")], rules {
        "" => [3 3495, 0 3297, 1 1019, 2 428],
        "iz" => [0 3297],
        "uz" => [1 1019],
        "üz" => [2 428],
        "ız" => [3 3495],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_3SG, from POSSESSIVE_ACC_ONE_3SG.
    relation!(POSSESSIVE_GEN_ONE_3SG, [POSSESSIVE_ACC_ONE_3SG], [("~", "~n")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_GEN_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~In")], rules {
        "" => [0 8239],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_GEN_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizIn"), ("~muz", "~nIzIn"), ("~müz", "~nIzIn"), ("~mız", "~nızIn")], rules {
        "" => [3 3495, 0 3297, 1 1019, 2 428],
        "iz" => [0 3297],
        "uz" => [1 1019],
        "üz" => [2 428],
        "ız" => [3 3495],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_GEN_ONE_3PL, [NOM_PL], [("~", "~InIn")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_GEN_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_GEN_MANY_1SG, [NOM_PL], [("~", "~ImIn")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_GEN_MANY_2SG, from POSSESSIVE_GEN_ONE_3PL.
    relation!(
        POSSESSIVE_GEN_MANY_2SG,
        [POSSESSIVE_GEN_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_GEN_MANY_3SG, from POSSESSIVE_GEN_ONE_3PL.
    relation!(
        POSSESSIVE_GEN_MANY_3SG,
        [POSSESSIVE_GEN_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_GEN_MANY_1PL, from NOM_PL.
    relation!(POSSESSIVE_GEN_MANY_1PL, [NOM_PL], [("~", "~ImIzIn")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_GEN_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_GEN_MANY_2PL, [NOM_PL], [("~", "~InIzIn")], rules {
        "" => [0 8109],
    } listed {}, true, None),
    // POSSESSIVE_GEN_MANY_3PL, from POSSESSIVE_GEN_ONE_3PL.
    relation!(
        POSSESSIVE_GEN_MANY_3PL,
        [POSSESSIVE_GEN_ONE_3PL],
        [],
        none,
        true,
        None
    ),
];
