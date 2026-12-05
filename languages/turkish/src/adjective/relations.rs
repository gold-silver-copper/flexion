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
    relation!(ACC_SG, [NOM_SG], [("~", "~I"), ("~", "~i"), ("~", "~kI"), ("~", "~li"), ("~", "~nI"), ("~", "~sI"), ("~", "~u"), ("~", "~yI"), ("~", "~yi"), ("~", "~yı"), ("~", "~ü"), ("~", "~ı"), ("~g", "~ğI"), ("~if", "~fI"), ("~ih", "~hI"), ("~il", "~li"), ("~im", "~mi"), ("~in", "~nI"), ("~ir", "~ri"), ("~is", "~si"), ("~it", "~di"), ("~it", "~ti"), ("~iz", "~zi"), ("~k", "~gI"), ("~k", "~ğI"), ("~p", "~bI"), ("~t", "~dI"), ("~t", "~ddI"), ("~uk", "~kI"), ("~un", "~nI"), ("~ç", "~cI"), ("~ül", "~lü"), ("~üm", "~mü"), ("~ün", "~nI"), ("~ür", "~rI"), ("~ıf", "~fI"), ("~ıh", "~hI"), ("~ıl", "~lI"), ("~ım", "~mI"), ("~ın", "~nI"), ("~ıp", "~bI"), ("~ır", "~rI"), ("~ıv", "~vI"), ("~ız", "~zI")], rules {
        "" => [0 4375, 7 3967, 24 1340, 26 174, 25 124, 30 124, 1 93, 10 30, 18 18, 12 17, 23 13, 11 11, 16 10, 15 8, 34 7, 41 7, 38 6, 9 5, 17 5, 6 4, 19 4, 22 4, 27 4, 43 4, 2 3, 5 3, 8 3, 13 3, 14 3, 20 3, 32 3, 33 3, 35 3, 37 3, 39 3, 3 2, 4 2, 21 2, 28 2, 29 2, 31 2, 36 2, 40 2, 42 2],
        "a" => [7 1365, 0 16, 8 2],
        "ga" => [7 24, 0 3],
        "hana" => [0 2, 7 2],
        "d" => [0 16],
        "e" => [7 984, 11 5, 0 4, 6 1],
        "f" => [0 100, 13 3, 35 3, 1 2],
        "af" => [0 33],
        "if" => [0 33, 13 3],
        "ıf" => [0 4, 35 3],
        "g" => [0 22, 12 17, 1 1, 7 1],
        "ng" => [0 14],
        "og" => [12 17, 0 6, 7 1],
        "h" => [0 63, 14 3, 36 2],
        "ıh" => [0 2, 36 2],
        "i" => [7 683, 0 6],
        "j" => [0 51],
        "k" => [24 1340, 0 84, 23 13, 1 6, 2 3, 28 2],
        "ak" => [24 198, 0 21, 1 5, 2 1],
        "ik" => [24 411, 0 10],
        "efik" => [0 2],
        "lik" => [24 294],
        "lk" => [0 2],
        "nk" => [23 13, 0 5],
        "ank" => [0 4],
        "enk" => [23 12],
        "ok" => [0 5],
        "rk" => [0 14],
        "sk" => [0 2],
        "uk" => [24 172, 0 3, 28 2],
        "kuk" => [0 2],
        "vk" => [0 3],
        "dük" => [0 3, 24 3],
        "lük" => [24 45],
        "ık" => [24 367, 2 1],
        "şk" => [0 3],
        "l" => [0 307, 1 53, 10 29, 15 8, 37 3, 3 2, 6 2, 7 2, 31 2],
        "al" => [0 57, 1 50, 3 1, 6 1, 7 1],
        "el" => [0 77],
        "il" => [0 75, 15 8, 6 1, 7 1],
        "ol" => [10 20, 0 18],
        "ul" => [0 22, 10 9],
        "âl" => [1 3, 3 1],
        "ül" => [0 27, 31 2],
        "ıl" => [0 22, 37 3],
        "m" => [0 515, 16 10, 38 6, 32 3, 6 1, 7 1],
        "am" => [0 76],
        "em" => [0 60],
        "im" => [0 100, 16 10],
        "um" => [0 106],
        "üm" => [0 24, 32 3],
        "ım" => [0 71, 38 6],
        "n" => [0 970, 17 5, 7 4, 33 3, 39 3, 1 2, 4 2, 11 2, 29 2, 8 1, 9 1],
        "in" => [0 96, 17 5, 9 1],
        "aron" => [0 3, 7 2],
        "syon" => [0 163],
        "un" => [0 42, 29 2],
        "ün" => [0 20, 33 3],
        "ın" => [0 36, 39 3],
        "o" => [7 111, 0 1, 9 1],
        "p" => [25 124, 0 30, 40 2],
        "ap" => [25 49, 0 5],
        "op" => [0 9, 25 8],
        "urp" => [0 3],
        "ıp" => [25 4, 40 2, 0 1],
        "r" => [0 666, 18 18, 34 7, 41 7, 7 4, 11 3, 1 1, 10 1],
        "ar" => [0 154],
        "er" => [0 166, 11 3, 10 1],
        "ir" => [0 75, 18 18, 7 2],
        "hir" => [18 7, 0 5],
        "ur" => [0 48],
        "ör" => [0 97],
        "ür" => [0 32, 34 7],
        "ır" => [0 42, 41 7, 7 1],
        "s" => [0 231, 19 4, 5 3, 1 1, 7 1, 9 1],
        "t" => [0 681, 26 174, 1 27, 27 4, 7 3, 20 3, 21 2],
        "at" => [0 127, 26 51, 1 26],
        "aat" => [0 6, 1 6],
        "hat" => [1 7, 26 5, 0 4],
        "yat" => [0 19, 26 3],
        "et" => [0 313, 26 17, 27 4, 7 1],
        "iyet" => [0 63],
        "it" => [0 41, 26 39, 20 3, 21 2, 7 1],
        "rt" => [0 19, 26 16],
        "st" => [0 59, 1 1, 7 1, 26 1],
        "ut" => [0 20, 26 14],
        "üt" => [0 9, 26 8],
        "ğıt" => [26 4],
        "u" => [7 182, 9 2, 0 1],
        "v" => [0 30, 42 2],
        "ıv" => [42 2],
        "y" => [0 71],
        "z" => [0 241, 7 4, 22 4, 43 4],
        "iz" => [0 39, 22 4],
        "ız" => [0 28, 43 4],
        "â" => [7 4],
        "ç" => [30 124, 0 20],
        "nç" => [30 19],
        "ü" => [7 114],
        "ğ" => [0 26],
        "ı" => [7 497, 0 2],
        "ş" => [0 218, 7 3, 11 1],
        "baş" => [0 6, 7 3],
    } listed {
        1 => [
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
    relation!(GEN_SG, [ACC_SG], [("~", "~n"), ("~yi", "~nin"), ("~yu", "~nIn"), ("~yü", "~nIn"), ("~yı", "~nın")], rules {
        "" => [0 6486, 4 1879, 1 1680, 2 297, 3 116],
        "i" => [0 2558, 1 1680],
        "bi" => [0 45],
        "ci" => [0 37],
        "di" => [0 79],
        "fi" => [0 48],
        "gi" => [0 26],
        "hi" => [0 24],
        "ii" => [0 7],
        "ki" => [0 32],
        "li" => [0 217],
        "mi" => [0 223],
        "ni" => [0 275],
        "pi" => [0 10],
        "ri" => [0 262],
        "si" => [0 86],
        "ti" => [0 451],
        "vi" => [0 17],
        "yi" => [1 1680, 0 23],
        "iyi" => [1 683, 0 1],
        "zi" => [0 67],
        "çi" => [0 8],
        "ği" => [0 545],
        "şi" => [0 68],
        "u" => [0 1114, 2 297],
        "bu" => [0 19],
        "cu" => [0 16],
        "du" => [0 32],
        "ku" => [0 11],
        "lu" => [0 43],
        "mu" => [0 126],
        "nu" => [0 332],
        "pu" => [0 12],
        "ru" => [0 75],
        "su" => [0 44],
        "tu" => [0 63],
        "yu" => [2 297, 0 11],
        "boyu" => [0 3, 2 2],
        "zu" => [0 70],
        "ğu" => [0 200],
        "şu" => [0 29],
        "ü" => [0 480, 3 116],
        "kü" => [0 13],
        "lü" => [0 64],
        "mü" => [0 28],
        "nü" => [0 31],
        "rü" => [0 138],
        "sü" => [0 26],
        "tü" => [0 16],
        "yü" => [3 116, 0 4],
        "öyü" => [0 3, 3 2],
        "zü" => [0 28],
        "ğü" => [0 72],
        "şü" => [0 19],
        "ı" => [0 2334, 4 1879],
        "aı" => [0 16],
        "bı" => [0 64],
        "cı" => [0 67],
        "dı" => [0 78],
        "fı" => [0 43],
        "hı" => [0 38],
        "jı" => [0 45],
        "kı" => [0 40],
        "lı" => [0 85],
        "mı" => [0 159],
        "nı" => [0 351],
        "pı" => [0 7],
        "rı" => [0 231],
        "sı" => [0 85],
        "tı" => [0 183],
        "vı" => [0 13],
        "yı" => [4 1879, 0 37],
        "bayı" => [4 30, 0 6],
        "mayı" => [4 667, 0 2],
        "tayı" => [4 57, 0 7],
        "ıyı" => [4 497],
        "zı" => [0 86],
        "çı" => [0 7],
        "ğı" => [0 586],
        "şı" => [0 104],
    } listed {}, true, None),
    // GEN_PL, from NOM_PL.
    relation!(GEN_PL, [NOM_PL], [("~", "~In")], rules {
        "" => [0 10273],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_1SG, from NOM_SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_1SG, [NOM_SG], [("~", "~Im"), ("~", "~im"), ("~", "~kIm"), ("~", "~lim"), ("~", "~m"), ("~", "~sIm"), ("~", "~um"), ("~", "~yIm"), ("~", "~üm"), ("~", "~ım"), ("~g", "~ğIm"), ("~if", "~fIm"), ("~ih", "~hIm"), ("~il", "~lim"), ("~im", "~mim"), ("~in", "~nIm"), ("~ir", "~rim"), ("~is", "~sim"), ("~it", "~dim"), ("~it", "~tim"), ("~iz", "~zim"), ("~k", "~gIm"), ("~k", "~ğIm"), ("~p", "~bIm"), ("~t", "~dIm"), ("~t", "~ddIm"), ("~uk", "~kIm"), ("~un", "~nIm"), ("~ç", "~cIm"), ("~ül", "~lüm"), ("~üm", "~müm"), ("~ür", "~rIm"), ("~ıf", "~fIm"), ("~ıl", "~lIm"), ("~ım", "~mIm"), ("~ın", "~nIm"), ("~ıp", "~bIm"), ("~ır", "~rIm"), ("~ız", "~zIm")], rules {
        "" => [4 3350, 0 3270, 22 1047, 24 141, 23 110, 28 95, 1 73, 8 20, 16 14, 10 13, 21 9, 14 8, 13 7, 31 6, 9 5, 37 5, 15 4, 17 4, 20 4, 34 4, 7 3, 12 3, 18 3, 32 3, 33 3, 35 3, 38 3, 2 2, 3 2, 5 2, 6 2, 11 2, 19 2, 25 2, 26 2, 27 2, 29 2, 30 2, 36 2],
        "a" => [4 1212, 0 15, 7 1],
        "ga" => [4 19, 0 3],
        "karga" => [0 3],
        "hana" => [0 2, 4 2],
        "d" => [0 10],
        "e" => [4 806, 0 4, 9 2],
        "f" => [0 70, 32 3, 11 2],
        "ıf" => [0 4, 32 3],
        "g" => [0 15, 10 13, 1 1, 4 1],
        "ng" => [0 8],
        "h" => [0 55, 12 3],
        "i" => [4 526, 0 3],
        "j" => [0 27],
        "k" => [22 1047, 0 66, 21 9, 1 5, 2 2, 26 2],
        "ek" => [22 107, 0 2],
        "ik" => [22 327, 0 9],
        "fik" => [0 2, 22 1],
        "lik" => [22 239],
        "lk" => [0 2],
        "nk" => [21 9, 0 3],
        "enk" => [21 9],
        "ok" => [0 4],
        "rk" => [0 11],
        "sk" => [0 2],
        "uk" => [22 131, 26 2],
        "vk" => [0 3],
        "dük" => [0 3, 22 1],
        "ık" => [22 271, 2 1],
        "l" => [0 240, 1 40, 8 19, 13 7, 33 3, 3 2, 4 2, 29 2, 6 1],
        "al" => [0 45, 1 38, 3 1, 4 1, 6 1],
        "el" => [0 54],
        "il" => [0 58, 13 7, 4 1],
        "ol" => [0 15, 8 15],
        "ul" => [0 21, 8 4],
        "ül" => [0 21, 29 2],
        "ıl" => [0 20, 33 3],
        "m" => [0 393, 14 8, 34 4, 30 2, 4 1, 6 1],
        "am" => [0 63],
        "im" => [0 80, 14 8],
        "um" => [0 75],
        "üm" => [0 21, 30 2],
        "ım" => [0 61, 34 4],
        "sım" => [0 3, 34 3],
        "n" => [0 667, 4 4, 15 4, 35 3, 1 2, 27 2, 9 1],
        "un" => [0 35, 27 2],
        "ın" => [0 28, 35 3],
        "o" => [4 83, 0 1],
        "p" => [23 110, 0 27, 36 2],
        "urp" => [0 3],
        "ıp" => [23 2, 36 2, 0 1],
        "r" => [0 475, 16 14, 31 6, 37 5, 4 4, 8 1, 9 1],
        "ar" => [0 117],
        "ir" => [0 52, 16 14, 4 2],
        "hir" => [16 7, 0 3],
        "ur" => [0 39],
        "ör" => [0 50],
        "ür" => [0 24, 31 6],
        "ır" => [0 34, 37 5, 4 1],
        "s" => [0 184, 17 4, 4 2, 5 2, 1 1],
        "t" => [0 523, 24 141, 1 24, 4 3, 18 3, 19 2, 25 2],
        "at" => [0 103, 24 42, 1 23],
        "aat" => [0 5, 1 5],
        "hat" => [1 6, 24 4, 0 3],
        "et" => [0 262, 24 13, 25 2, 4 1],
        "it" => [0 32, 24 31, 18 3, 19 2, 4 1],
        "rt" => [0 13, 24 11],
        "ut" => [0 12, 24 12],
        "üt" => [24 8, 0 7],
        "ğıt" => [24 4],
        "u" => [4 162, 7 2, 0 1],
        "su" => [4 2, 7 2],
        "v" => [0 20],
        "y" => [0 55],
        "z" => [0 194, 4 4, 20 4, 38 3],
        "iz" => [0 33, 20 4],
        "ız" => [0 28, 38 3],
        "â" => [4 4],
        "ç" => [28 95, 0 15],
        "nç" => [28 16],
        "ü" => [4 94],
        "ğ" => [0 15],
        "ı" => [4 437, 0 2],
        "ş" => [0 190, 4 3, 9 1],
        "baş" => [0 6, 4 3],
    } listed {
        1 => [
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
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_3SG, [ACC_SG], [("~", "~"), ("~yi", "~si"), ("~yu", "~sI"), ("~yü", "~sI"), ("~yı", "~sı")], rules {
        "" => [0 4930, 4 1666, 1 1343, 2 246, 3 95],
        "i" => [0 1973, 1 1343],
        "bi" => [0 40],
        "ci" => [0 28],
        "di" => [0 59],
        "fi" => [0 31],
        "gi" => [0 17],
        "hi" => [0 20],
        "ki" => [0 25],
        "li" => [0 163],
        "mi" => [0 163],
        "ni" => [0 190],
        "pi" => [0 9],
        "ri" => [0 192],
        "si" => [0 70],
        "ti" => [0 357],
        "vi" => [0 14],
        "yi" => [1 1343, 0 19],
        "üzeyi" => [0 2],
        "iyi" => [1 526],
        "zi" => [0 53],
        "çi" => [0 7],
        "ği" => [0 441],
        "şi" => [0 64],
        "u" => [0 778, 2 246],
        "bu" => [0 17],
        "cu" => [0 14],
        "du" => [0 25],
        "lu" => [0 38],
        "mu" => [0 91],
        "nu" => [0 186],
        "pu" => [0 10],
        "ru" => [0 59],
        "su" => [0 32],
        "tu" => [0 42],
        "yu" => [2 246, 0 10],
        "zu" => [0 55],
        "ğu" => [0 151],
        "şu" => [0 20],
        "ü" => [0 336, 3 95],
        "dü" => [0 11],
        "lü" => [0 46],
        "mü" => [0 24],
        "nü" => [0 27],
        "rü" => [0 82],
        "sü" => [0 22],
        "tü" => [0 13],
        "yü" => [3 95, 0 4],
        "öyü" => [0 3, 3 1],
        "zü" => [0 17],
        "ğü" => [0 42],
        "şü" => [0 16],
        "ı" => [0 1843, 4 1666],
        "aı" => [0 15],
        "bı" => [0 58],
        "cı" => [0 51],
        "dı" => [0 63],
        "fı" => [0 34],
        "hı" => [0 33],
        "jı" => [0 23],
        "kı" => [0 35],
        "lı" => [0 70],
        "mı" => [0 131],
        "nı" => [0 277],
        "pı" => [0 7],
        "rı" => [0 172],
        "sı" => [0 69],
        "tı" => [0 138],
        "vı" => [0 6],
        "yı" => [4 1666, 0 26],
        "tayı" => [4 49, 0 5],
        "ıyı" => [4 437],
        "zı" => [0 78],
        "ğı" => [0 455],
        "şı" => [0 92],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1SG], [("~", "~Iz"), ("~", "~iz"), ("~", "~ız")], rules {
        "" => [0 8277, 2 5, 1 2],
        "im" => [0 2499],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~miz", "~niz"), ("~muz", "~nIz"), ("~müz", "~nIz"), ("~mız", "~nız")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "iz" => [0 3316],
        "uz" => [1 1024],
        "üz" => [2 431],
        "ız" => [3 3513],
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
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~miz", "~ni"), ("~muz", "~nI"), ("~müz", "~nI"), ("~mız", "~nı")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "iz" => [0 3316],
        "uz" => [1 1024],
        "üz" => [2 431],
        "ız" => [3 3513],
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
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizI"), ("~muz", "~nIzI"), ("~müz", "~nIzI"), ("~mız", "~nızI")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "iz" => [0 3316],
        "uz" => [1 1024],
        "üz" => [2 431],
        "ız" => [3 3513],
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
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_2SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~ma", "~na"), ("~me", "~ne")], rules {
        "" => [0 4537, 1 3747],
        "a" => [0 4537],
        "e" => [1 3747],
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
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizA"), ("~muz", "~nIzA"), ("~müz", "~nIzA"), ("~mız", "~nızA")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "iz" => [0 3316],
        "uz" => [1 1024],
        "üz" => [2 431],
        "ız" => [3 3513],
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
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_2SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~ma", "~nda"), ("~me", "~nde")], rules {
        "" => [0 4537, 1 3747],
        "a" => [0 4537],
        "e" => [1 3747],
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
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizdA"), ("~muz", "~nIzdA"), ("~müz", "~nIzdA"), ("~mız", "~nızdA")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "iz" => [0 3316],
        "uz" => [1 1024],
        "üz" => [2 431],
        "ız" => [3 3513],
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
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_2SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~ma", "~ndan"), ("~me", "~nden")], rules {
        "" => [0 4537, 1 3747],
        "a" => [0 4537],
        "e" => [1 3747],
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
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizdAn"), ("~muz", "~nIzdAn"), ("~müz", "~nIzdAn"), ("~mız", "~nızdAn")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "iz" => [0 3316],
        "uz" => [1 1024],
        "üz" => [2 431],
        "ız" => [3 3513],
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
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nin"), ("~muz", "~nIn"), ("~müz", "~nIn"), ("~mız", "~nın")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "iz" => [0 3316],
        "uz" => [1 1024],
        "üz" => [2 431],
        "ız" => [3 3513],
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
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~miz", "~nizIn"), ("~muz", "~nIzIn"), ("~müz", "~nIzIn"), ("~mız", "~nızIn")], rules {
        "" => [3 3513, 0 3316, 1 1024, 2 431],
        "iz" => [0 3316],
        "uz" => [1 1024],
        "üz" => [2 431],
        "ız" => [3 3513],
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
