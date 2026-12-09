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
    // ACC_SG, from NOM_SG.
    relation!(ACC_SG, [NOM_SG], [("~If", "~fI"), ("~Ih", "~hI"), ("~Ik", "~kI"), ("~Il", "~lI"), ("~Im", "~mI"), ("~In", "~nI"), ("~Ip", "~bI"), ("~Ir", "~rI"), ("~Is", "~sI"), ("~It", "~tI"), ("~Iv", "~vI"), ("~Iz", "~zI"), ("~il", "~li"), ("~im", "~mi"), ("~ir", "~ri"), ("~is", "~si"), ("~it", "~di"), ("~iz", "~zi"), ("~g", "~ğI"), ("~k", "~gI"), ("~k", "~ğI"), ("~p", "~bI"), ("~t", "~dI"), ("~t", "~ddI"), ("~ç", "~cI"), ("~", "~I"), ("~", "~i"), ("~", "~kI"), ("~", "~li"), ("~", "~nI"), ("~", "~sI"), ("~", "~u"), ("~", "~yI"), ("~", "~yi"), ("~", "~yı"), ("~", "~ü"), ("~", "~ı")], rules {
        "" => [25 4375, 32 3967, 20 1340, 22 174, 21 124, 24 124, 26 93, 7 31, 35 30, 18 17, 4 15, 5 13, 19 13, 36 11, 3 9, 0 7, 11 7, 1 5, 34 5, 6 4, 12 4, 15 4, 23 4, 31 4, 2 3, 10 3, 13 3, 16 3, 27 3, 30 3, 33 3, 8 2, 9 2, 14 2, 17 2, 28 2, 29 2],
        "a" => [32 1365, 25 16, 33 2],
        "ga" => [32 24, 25 3],
        "hana" => [25 2, 32 2],
        "d" => [25 16],
        "e" => [32 984, 36 5, 25 4, 31 1],
        "f" => [25 100, 0 7, 26 2],
        "af" => [25 33],
        "ıf" => [25 4, 0 3],
        "g" => [25 22, 18 17, 26 1, 32 1],
        "ng" => [25 14],
        "og" => [18 17, 25 6, 32 1],
        "h" => [25 63, 1 5],
        "i" => [32 683, 25 6],
        "j" => [25 51],
        "k" => [20 1340, 25 84, 19 13, 26 6, 2 3, 27 3],
        "ak" => [20 198, 25 21, 26 5, 27 1],
        "ik" => [20 411, 25 10],
        "efik" => [25 2],
        "lik" => [20 294],
        "lk" => [25 2],
        "nk" => [19 13, 25 5],
        "ank" => [25 4],
        "enk" => [19 12],
        "ok" => [25 5],
        "rk" => [25 14],
        "sk" => [25 2],
        "uk" => [20 172, 25 3, 2 2],
        "kuk" => [25 2],
        "vk" => [25 3],
        "dük" => [20 3, 25 3],
        "lük" => [20 45],
        "ık" => [20 367, 2 1, 27 1],
        "şk" => [25 3],
        "l" => [25 307, 26 53, 35 29, 3 9, 12 4, 28 2, 31 2, 32 2],
        "al" => [25 57, 26 50, 28 1, 31 1, 32 1],
        "el" => [25 77],
        "il" => [25 75, 3 4, 12 4, 31 1, 32 1],
        "ol" => [35 20, 25 18],
        "ul" => [25 22, 35 9, 3 1],
        "âl" => [26 3, 28 1],
        "ül" => [25 27, 3 1],
        "ıl" => [25 22, 3 3],
        "m" => [25 515, 4 15, 13 3, 31 1, 32 1],
        "am" => [25 76],
        "em" => [25 60],
        "im" => [25 100, 4 7, 13 3],
        "um" => [25 106],
        "ım" => [25 71, 4 6],
        "n" => [25 970, 5 13, 32 4, 26 2, 29 2, 36 2, 33 1, 34 1],
        "on" => [25 287, 32 2, 36 2],
        "aron" => [25 3, 32 2],
        "ün" => [25 20, 5 3],
        "o" => [32 111, 25 1, 34 1],
        "p" => [21 124, 25 30, 6 4],
        "ap" => [21 49, 25 5],
        "op" => [25 9, 21 8],
        "urp" => [25 3],
        "yıp" => [6 2],
        "r" => [25 666, 7 31, 32 4, 36 3, 14 2, 26 1, 35 1],
        "ar" => [25 154],
        "er" => [25 166, 36 3, 35 1],
        "ir" => [25 75, 7 16, 14 2, 32 2],
        "ör" => [25 97],
        "ür" => [25 32, 7 7],
        "s" => [25 231, 15 4, 30 3, 8 2, 26 1, 32 1, 34 1],
        "t" => [25 681, 22 174, 26 27, 23 4, 16 3, 32 3, 9 2],
        "at" => [25 127, 22 51, 26 26],
        "aat" => [25 6, 26 6],
        "hat" => [26 7, 22 5, 25 4],
        "yat" => [25 19, 22 3],
        "et" => [25 313, 22 17, 23 4, 32 1],
        "iyet" => [25 63],
        "it" => [25 41, 22 39, 16 3, 9 1, 32 1],
        "rt" => [25 19, 22 16],
        "st" => [25 59, 22 1, 26 1, 32 1],
        "ut" => [25 20, 22 14],
        "üt" => [25 9, 22 8],
        "ğıt" => [22 4],
        "u" => [32 182, 34 2, 25 1],
        "v" => [25 30, 10 3],
        "ıv" => [10 2],
        "y" => [25 71],
        "z" => [25 241, 11 7, 32 4, 17 2],
        "ciz" => [17 2, 25 2],
        "niz" => [11 2, 25 1],
        "oz" => [25 41],
        "ız" => [25 28, 11 4],
        "â" => [32 4],
        "ç" => [24 124, 25 20],
        "nç" => [24 19],
        "ü" => [32 114],
        "ğ" => [25 26],
        "ı" => [32 497, 25 2],
        "ş" => [25 218, 32 3, 36 1],
        "baş" => [25 6, 32 3],
    } listed {
        26 => [
            "belagat", "biat", "cemaat", "dikkat", "feragat", "hakikat", "harf", "helak", "hilkat",
            "hâk", "idrak", "imsak", "istimlak", "itaat", "iştirak", "kanaat", "kıraat", "liyakat",
            "lügat", "menfaat", "podcast", "refakat", "saat", "sadakat", "sürat", "takat", "valf",
            "vals", "şefkat",
        ],
    }, true, None),
    // ACC_PL, from NOM_PL.
    relation!(ACC_PL, [NOM_PL], [("~", "~I")], rules {
        "" => [0 10273],
    } listed {}, true, None),
    // DAT_SG, from ACC_SG.
    relation!(DAT_SG, [ACC_SG], [("~i", "~e"), ("~u", "~a"), ("~ü", "~e"), ("~ı", "~a")], rules {
        "" => [0 4238, 3 4213, 1 1411, 2 596],
        "i" => [0 4238],
        "u" => [1 1411],
        "ü" => [2 596],
        "ı" => [3 4213],
    } listed {}, true, None),
    // DAT_PL, from NOM_PL.
    relation!(DAT_PL, [NOM_PL], [("~", "~A")], rules {
        "" => [0 10273],
    } listed {}, true, None),
    // LOC_SG, from NOM_SG.
    relation!(LOC_SG, [NOM_SG], [("~", "~dA"), ("~", "~da"), ("~", "~de"), ("~", "~tA"), ("~", "~te")], rules {
        "" => [0 7042, 3 3273, 2 92, 4 39, 1 12],
        "a" => [0 1381, 2 2],
        "d" => [0 16, 2 1],
        "e" => [0 988, 1 6],
        "f" => [3 109, 4 2],
        "g" => [0 40, 2 1],
        "h" => [3 70],
        "i" => [0 690],
        "j" => [0 51],
        "k" => [3 1462, 4 7],
        "ak" => [3 220, 4 5],
        "ik" => [3 428],
        "l" => [0 326, 2 84, 1 1],
        "al" => [0 59, 2 51],
        "el" => [0 77],
        "il" => [0 84, 1 1],
        "ol" => [2 20, 0 18],
        "âl" => [2 4],
        "ül" => [0 31],
        "ıl" => [0 25],
        "m" => [0 536, 1 1],
        "n" => [0 991, 2 3, 1 1],
        "o" => [0 113],
        "p" => [3 159, 4 1],
        "r" => [0 706, 1 3, 2 1],
        "s" => [3 240, 0 2, 4 1],
        "t" => [3 869, 4 28, 0 3],
        "at" => [3 179, 4 27],
        "aat" => [4 7, 3 6],
        "hat" => [3 10, 4 7],
        "kat" => [3 14, 4 8],
        "et" => [3 334, 0 1],
        "u" => [0 185],
        "v" => [0 33],
        "y" => [0 72],
        "z" => [0 255],
        "ç" => [3 144],
        "ü" => [0 114],
        "ğ" => [0 26],
        "ı" => [0 499],
        "ş" => [3 220, 0 3],
        "baş" => [3 6, 0 3],
    } listed {}, true, None),
    // LOC_PL, from NOM_PL.
    relation!(LOC_PL, [NOM_PL], [("~", "~dA")], rules {
        "" => [0 10273],
    } listed {}, true, None),
    // ABL_SG, from LOC_SG.
    relation!(ABL_SG, [LOC_SG], [("~", "~n")], rules {
        "" => [0 10458],
    } listed {}, true, None),
    // ABL_PL, from NOM_PL.
    relation!(ABL_PL, [NOM_PL], [("~", "~dAn")], rules {
        "" => [0 10273],
    } listed {}, true, None),
    // GEN_SG, from ACC_SG.
    relation!(GEN_SG, [ACC_SG], [("~yI", "~nIn"), ("~yi", "~nin"), ("~yı", "~nın"), ("~", "~n")], rules {
        "" => [3 6486, 0 3964, 2 5, 1 3],
        "i" => [3 2558, 0 1677, 1 3],
        "bi" => [3 45],
        "ci" => [3 37],
        "di" => [3 79],
        "fi" => [3 48],
        "gi" => [3 26],
        "hi" => [3 24],
        "ii" => [3 7],
        "ki" => [3 32],
        "li" => [3 217],
        "mi" => [3 223],
        "ni" => [3 275],
        "pi" => [3 10],
        "ri" => [3 262],
        "si" => [3 86],
        "ti" => [3 451],
        "vi" => [3 17],
        "yi" => [0 1677, 3 23, 1 3],
        "ayi" => [1 2],
        "iyi" => [0 683, 3 1],
        "zi" => [3 67],
        "çi" => [3 8],
        "ği" => [3 545],
        "şi" => [3 68],
        "u" => [3 1114, 0 297],
        "bu" => [3 19],
        "cu" => [3 16],
        "du" => [3 32],
        "ku" => [3 11],
        "lu" => [3 43],
        "mu" => [3 126],
        "nu" => [3 332],
        "pu" => [3 12],
        "ru" => [3 75],
        "su" => [3 44],
        "tu" => [3 63],
        "yu" => [0 297, 3 11],
        "boyu" => [3 3, 0 2],
        "zu" => [3 70],
        "ğu" => [3 200],
        "şu" => [3 29],
        "ü" => [3 480, 0 116],
        "kü" => [3 13],
        "lü" => [3 64],
        "mü" => [3 28],
        "nü" => [3 31],
        "rü" => [3 138],
        "sü" => [3 26],
        "tü" => [3 16],
        "yü" => [0 116, 3 4],
        "öyü" => [3 3, 0 2],
        "zü" => [3 28],
        "ğü" => [3 72],
        "şü" => [3 19],
        "ı" => [3 2334, 0 1874, 2 5],
        "aı" => [3 16],
        "bı" => [3 64],
        "cı" => [3 67],
        "dı" => [3 78],
        "fı" => [3 43],
        "hı" => [3 38],
        "jı" => [3 45],
        "kı" => [3 40],
        "lı" => [3 85],
        "mı" => [3 159],
        "nı" => [3 351],
        "pı" => [3 7],
        "rı" => [3 231],
        "sı" => [3 85],
        "tı" => [3 183],
        "vı" => [3 13],
        "yı" => [0 1874, 3 37, 2 5],
        "ayı" => [0 1364, 3 37],
        "bayı" => [0 30, 3 6],
        "mayı" => [0 667, 3 2],
        "tayı" => [0 57, 3 7],
        "uyı" => [2 2],
        "ıyı" => [0 497],
        "zı" => [3 86],
        "çı" => [3 7],
        "ğı" => [3 586],
        "şı" => [3 104],
    } listed {
        1 => [
            "kolanyi",
        ],
        2 => [
            "bufaloyı", "deyyusyı", "serpantinyı",
        ],
    }, true, None),
    // GEN_PL, from NOM_PL.
    relation!(GEN_PL, [NOM_PL], [("~", "~In")], rules {
        "" => [0 10273],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_1SG, from NOM_SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_1SG, [NOM_SG], [("~If", "~fIm"), ("~Ih", "~hIm"), ("~Ik", "~kIm"), ("~Il", "~lIm"), ("~Im", "~mIm"), ("~In", "~nIm"), ("~Ip", "~bIm"), ("~Ir", "~rIm"), ("~Is", "~sIm"), ("~It", "~tIm"), ("~Iv", "~vIm"), ("~Iz", "~zIm"), ("~il", "~lim"), ("~im", "~mim"), ("~is", "~sim"), ("~it", "~dim"), ("~iz", "~zim"), ("~g", "~ğIm"), ("~k", "~gIm"), ("~k", "~ğIm"), ("~p", "~bIm"), ("~t", "~dIm"), ("~t", "~ddIm"), ("~ç", "~cIm"), ("~", "~Im"), ("~", "~im"), ("~", "~kIm"), ("~", "~lim"), ("~", "~m"), ("~", "~sIm"), ("~", "~um"), ("~", "~yIm"), ("~", "~üm"), ("~", "~ım")], rules {
        "" => [28 3350, 24 3270, 19 1047, 21 141, 20 110, 23 95, 25 73, 7 25, 32 20, 17 13, 4 10, 5 10, 18 9, 3 8, 0 6, 11 6, 33 5, 1 4, 6 4, 12 4, 14 4, 2 3, 13 3, 15 3, 31 3, 8 2, 9 2, 10 2, 16 2, 22 2, 26 2, 27 2, 29 2, 30 2],
        "a" => [28 1212, 24 15, 31 1],
        "ga" => [28 19, 24 3],
        "karga" => [24 3],
        "hana" => [24 2, 28 2],
        "d" => [24 10],
        "e" => [28 806, 24 4, 33 2],
        "f" => [24 70, 0 6],
        "af" => [24 26],
        "g" => [24 15, 17 13, 25 1, 28 1],
        "ng" => [24 8],
        "h" => [24 55, 1 4],
        "i" => [28 526, 24 3],
        "j" => [24 27],
        "k" => [19 1047, 24 66, 18 9, 25 5, 2 3, 26 2],
        "ek" => [19 107, 24 2],
        "ik" => [19 327, 24 9],
        "fik" => [24 2, 19 1],
        "lik" => [19 239],
        "lk" => [24 2],
        "nk" => [18 9, 24 3],
        "enk" => [18 9],
        "ok" => [24 4],
        "rk" => [24 11],
        "sk" => [24 2],
        "uk" => [19 131, 2 2],
        "vk" => [24 3],
        "dük" => [24 3, 19 1],
        "ık" => [19 271, 2 1, 26 1],
        "l" => [24 240, 25 40, 32 19, 3 8, 12 4, 27 2, 28 2, 30 1],
        "al" => [24 45, 25 38, 27 1, 28 1, 30 1],
        "el" => [24 54],
        "il" => [24 58, 12 4, 3 3, 28 1],
        "ol" => [24 15, 32 15],
        "ül" => [24 21, 3 1],
        "ıl" => [24 20, 3 3],
        "m" => [24 393, 4 10, 13 3, 28 1, 30 1],
        "am" => [24 63],
        "im" => [24 80, 4 5, 13 3],
        "sim" => [4 3, 24 3],
        "um" => [24 75],
        "sım" => [4 3, 24 3],
        "n" => [24 667, 5 10, 28 4, 25 2, 33 1],
        "ın" => [24 28, 5 3],
        "o" => [28 83, 24 1],
        "p" => [20 110, 24 27, 6 4],
        "ap" => [20 45, 24 5],
        "urp" => [24 3],
        "yıp" => [6 2],
        "r" => [24 475, 7 25, 28 4, 32 1, 33 1],
        "ar" => [24 117],
        "ir" => [24 52, 7 13, 28 2],
        "hir" => [7 6, 24 3],
        "ör" => [24 50],
        "ür" => [24 24, 7 6],
        "s" => [24 184, 14 4, 8 2, 28 2, 29 2, 25 1],
        "t" => [24 523, 21 141, 25 24, 15 3, 28 3, 9 2, 22 2],
        "at" => [24 103, 21 42, 25 23],
        "aat" => [24 5, 25 5],
        "hat" => [25 6, 21 4, 24 3],
        "et" => [24 262, 21 13, 22 2, 28 1],
        "it" => [24 32, 21 31, 15 3, 9 1, 28 1],
        "rt" => [24 13, 21 11],
        "ut" => [21 12, 24 12],
        "üt" => [21 8, 24 7],
        "ğıt" => [21 4],
        "u" => [28 162, 31 2, 24 1],
        "su" => [28 2, 31 2],
        "v" => [24 20, 10 2],
        "y" => [24 55],
        "z" => [24 194, 11 6, 28 4, 16 2],
        "ciz" => [16 2, 24 2],
        "niz" => [11 2, 24 1],
        "â" => [28 4],
        "ç" => [23 95, 24 15],
        "nç" => [23 16],
        "ü" => [28 94],
        "ğ" => [24 15],
        "ı" => [28 437, 24 2],
        "ş" => [24 190, 28 3, 33 1],
        "baş" => [24 6, 28 3],
    } listed {
        25 => [
            "belagat", "biat", "cemaat", "dikkat", "feragat", "helak", "hilkat", "hâk", "idrak",
            "imsak", "iştirak", "kanaat", "kıraat", "liyakat", "lügat", "menfaat", "podcast",
            "refakat", "saat", "sadakat", "sürat", "takat", "vals", "şefkat",
        ],
    }, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1SG], [("~m", "~n")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_3SG, from ACC_SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_3SG, [ACC_SG], [("~yI", "~sI"), ("~yi", "~si"), ("~yı", "~sı"), ("~", "~")], rules {
        "" => [3 4930, 0 3343, 2 5, 1 2],
        "bi" => [3 40],
        "ci" => [3 28],
        "di" => [3 59],
        "fi" => [3 31],
        "gi" => [3 17],
        "hi" => [3 20],
        "ki" => [3 25],
        "li" => [3 163],
        "mi" => [3 163],
        "ni" => [3 190],
        "pi" => [3 9],
        "ri" => [3 192],
        "si" => [3 70],
        "ti" => [3 357],
        "vi" => [3 14],
        "yi" => [0 1341, 3 19, 1 2],
        "üzeyi" => [3 2],
        "iyi" => [0 526],
        "zi" => [3 53],
        "çi" => [3 7],
        "ği" => [3 441],
        "şi" => [3 64],
        "u" => [3 778, 0 246],
        "bu" => [3 17],
        "cu" => [3 14],
        "du" => [3 25],
        "lu" => [3 38],
        "mu" => [3 91],
        "nu" => [3 186],
        "pu" => [3 10],
        "ru" => [3 59],
        "su" => [3 32],
        "tu" => [3 42],
        "yu" => [0 246, 3 10],
        "zu" => [3 55],
        "ğu" => [3 151],
        "şu" => [3 20],
        "ü" => [3 336, 0 95],
        "dü" => [3 11],
        "lü" => [3 46],
        "mü" => [3 24],
        "nü" => [3 27],
        "rü" => [3 82],
        "sü" => [3 22],
        "tü" => [3 13],
        "yü" => [0 95, 3 4],
        "öyü" => [3 3, 0 1],
        "zü" => [3 17],
        "ğü" => [3 42],
        "şü" => [3 16],
        "ı" => [3 1843, 0 1661, 2 5],
        "aı" => [3 15],
        "bı" => [3 58],
        "cı" => [3 51],
        "dı" => [3 63],
        "fı" => [3 34],
        "hı" => [3 33],
        "jı" => [3 23],
        "kı" => [3 35],
        "lı" => [3 70],
        "mı" => [3 131],
        "nı" => [3 277],
        "pı" => [3 7],
        "rı" => [3 172],
        "sı" => [3 69],
        "tı" => [3 138],
        "vı" => [3 6],
        "yı" => [0 1661, 3 26, 2 5],
        "ayı" => [0 1211, 3 26],
        "mayı" => [0 635, 3 2],
        "uyı" => [2 2],
        "ıyı" => [0 437],
        "zı" => [3 78],
        "ğı" => [3 455],
        "şı" => [3 92],
    } listed {
        1 => [
            "kolanyi", "selikayi",
        ],
        2 => [
            "bufaloyı", "deyyusyı", "serpantinyı",
        ],
    }, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1SG], [("~", "~Iz"), ("~", "~iz"), ("~", "~ız")], rules {
        "" => [0 8277, 2 5, 1 2],
        "im" => [0 2499],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIz"), ("~m~", "~n~")], rules {
        "" => [0 8277, 1 7],
        "umız" => [1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_3PL, from ACC_PL.
    relation!(
        ADJECTIVE_POSSESSIVE_NOM_ONE_3PL,
        [ACC_PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_NOM_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_NOM_MANY_1SG, [NOM_PL], [("~", "~Im")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_MANY_2SG, from GEN_PL.
    relation!(
        ADJECTIVE_POSSESSIVE_NOM_MANY_2SG,
        [GEN_PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_NOM_MANY_3SG, from ACC_PL.
    relation!(
        ADJECTIVE_POSSESSIVE_NOM_MANY_3SG,
        [ACC_PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_NOM_MANY_1PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_NOM_MANY_1PL, [NOM_PL], [("~", "~ImIz")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_NOM_MANY_2PL, [NOM_PL], [("~", "~InIz")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_MANY_3PL, from ACC_PL.
    relation!(
        ADJECTIVE_POSSESSIVE_NOM_MANY_3PL,
        [ACC_PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_1SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_1SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~z", "~")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nI"), ("~miz", "~ni"), ("~mız", "~nı")], rules {
        "" => [0 8277, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_3SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_3SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_3SG], [("~", "~nI")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~I")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzI"), ("~miz", "~nizI"), ("~mız", "~nızI")], rules {
        "" => [0 8277, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_3PL, [NOM_PL], [("~", "~InI")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_MANY_1SG, [NOM_PL], [("~", "~ImI")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_2SG, from ADJECTIVE_POSSESSIVE_ACC_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_ACC_MANY_2SG,
        [ADJECTIVE_POSSESSIVE_ACC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_3SG, from ADJECTIVE_POSSESSIVE_ACC_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_ACC_MANY_3SG,
        [ADJECTIVE_POSSESSIVE_ACC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_1PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_MANY_1PL, [NOM_PL], [("~", "~ImIzI")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_MANY_2PL, [NOM_PL], [("~", "~InIzI")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_3PL, from ADJECTIVE_POSSESSIVE_ACC_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_ACC_MANY_3PL,
        [ADJECTIVE_POSSESSIVE_ACC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_1SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_1SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1SG], [("~", "~A"), ("~", "~e")], rules {
        "" => [0 8281, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_2SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_2SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~mA", "~nA"), ("~me", "~ne")], rules {
        "" => [0 8281, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_3SG, from ADJECTIVE_POSSESSIVE_ACC_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_3SG, [ADJECTIVE_POSSESSIVE_ACC_ONE_3SG], [("~i", "~A"), ("~u", "~A"), ("~ü", "~A"), ("~ı", "~A")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "i" => [0 3316],
        "u" => [1 1024],
        "nu" => [1 1024],
        "ü" => [2 431],
        "nü" => [2 431],
        "ı" => [3 3513],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~A")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzA"), ("~miz", "~nizA"), ("~mız", "~nızA")], rules {
        "" => [0 8277, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_3PL, [NOM_PL], [("~", "~InA")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_MANY_1SG, [NOM_PL], [("~", "~ImA")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_2SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_DAT_MANY_2SG,
        [ADJECTIVE_POSSESSIVE_DAT_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_3SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_DAT_MANY_3SG,
        [ADJECTIVE_POSSESSIVE_DAT_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_1PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_MANY_1PL, [NOM_PL], [("~", "~ImIzA")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_MANY_2PL, [NOM_PL], [("~", "~InIzA")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_3PL, from ADJECTIVE_POSSESSIVE_DAT_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_DAT_MANY_3PL,
        [ADJECTIVE_POSSESSIVE_DAT_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_1SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_1SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~a", "~da"), ("~e", "~de")], rules {
        "" => [0 4537, 1 3747],
        "a" => [0 4537],
        "e" => [1 3747],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_2SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_2SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~mA", "~ndA"), ("~me", "~nde")], rules {
        "" => [0 8281, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_3SG, from ADJECTIVE_POSSESSIVE_ACC_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_3SG, [ADJECTIVE_POSSESSIVE_ACC_ONE_3SG], [("~i", "~dA"), ("~u", "~dA"), ("~ü", "~dA"), ("~ı", "~dA")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "i" => [0 3316],
        "u" => [1 1024],
        "nu" => [1 1024],
        "ü" => [2 431],
        "nü" => [2 431],
        "ı" => [3 3513],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~dA")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzdA"), ("~miz", "~nizdA"), ("~mız", "~nızdA")], rules {
        "" => [0 8277, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_3PL, [NOM_PL], [("~", "~IndA")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_MANY_1SG, [NOM_PL], [("~", "~ImdA")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_2SG, from ADJECTIVE_POSSESSIVE_LOC_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_LOC_MANY_2SG,
        [ADJECTIVE_POSSESSIVE_LOC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_3SG, from ADJECTIVE_POSSESSIVE_LOC_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_LOC_MANY_3SG,
        [ADJECTIVE_POSSESSIVE_LOC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_1PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_MANY_1PL, [NOM_PL], [("~", "~ImIzdA")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_MANY_2PL, [NOM_PL], [("~", "~InIzdA")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_3PL, from ADJECTIVE_POSSESSIVE_LOC_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_LOC_MANY_3PL,
        [ADJECTIVE_POSSESSIVE_LOC_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_1SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_1SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~a", "~dan"), ("~e", "~den")], rules {
        "" => [0 4537, 1 3747],
        "a" => [0 4537],
        "e" => [1 3747],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_2SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_2SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~mA", "~ndAn"), ("~me", "~nden")], rules {
        "" => [0 8281, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_3SG, from ADJECTIVE_POSSESSIVE_ACC_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_3SG, [ADJECTIVE_POSSESSIVE_ACC_ONE_3SG], [("~i", "~dAn"), ("~u", "~dAn"), ("~ü", "~dAn"), ("~ı", "~dAn")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "i" => [0 3316],
        "u" => [1 1024],
        "nu" => [1 1024],
        "ü" => [2 431],
        "nü" => [2 431],
        "ı" => [3 3513],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~dAn")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzdAn"), ("~miz", "~nizdAn"), ("~mız", "~nızdAn")], rules {
        "" => [0 8277, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_3PL, [NOM_PL], [("~", "~IndAn")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_MANY_1SG, [NOM_PL], [("~", "~ImdAn")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_2SG, from ADJECTIVE_POSSESSIVE_ABL_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_ABL_MANY_2SG,
        [ADJECTIVE_POSSESSIVE_ABL_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_3SG, from ADJECTIVE_POSSESSIVE_ABL_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_ABL_MANY_3SG,
        [ADJECTIVE_POSSESSIVE_ABL_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_1PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_MANY_1PL, [NOM_PL], [("~", "~ImIzdAn")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_MANY_2PL, [NOM_PL], [("~", "~InIzdAn")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_3PL, from ADJECTIVE_POSSESSIVE_ABL_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_ABL_MANY_3PL,
        [ADJECTIVE_POSSESSIVE_ABL_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_1SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_1SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~z", "~n")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIn"), ("~m~z", "~n~n")], rules {
        "" => [0 8277, 1 7],
        "umız" => [1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_3SG, from ADJECTIVE_POSSESSIVE_ACC_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_3SG, [ADJECTIVE_POSSESSIVE_ACC_ONE_3SG], [("~", "~n")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~In")], rules {
        "" => [0 8284],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzIn"), ("~miz", "~nizIn"), ("~mız", "~nızIn")], rules {
        "" => [0 8277, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_3PL, [NOM_PL], [("~", "~InIn")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_MANY_1SG, [NOM_PL], [("~", "~ImIn")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_2SG, from ADJECTIVE_POSSESSIVE_GEN_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_GEN_MANY_2SG,
        [ADJECTIVE_POSSESSIVE_GEN_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_3SG, from ADJECTIVE_POSSESSIVE_GEN_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_GEN_MANY_3SG,
        [ADJECTIVE_POSSESSIVE_GEN_ONE_3PL],
        [],
        none,
        true,
        None
    ),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_1PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_MANY_1PL, [NOM_PL], [("~", "~ImIzIn")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_MANY_2PL, [NOM_PL], [("~", "~InIzIn")], rules {
        "" => [0 8154],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_3PL, from ADJECTIVE_POSSESSIVE_GEN_ONE_3PL.
    relation!(
        ADJECTIVE_POSSESSIVE_GEN_MANY_3PL,
        [ADJECTIVE_POSSESSIVE_GEN_ONE_3PL],
        [],
        none,
        true,
        None
    ),
];
