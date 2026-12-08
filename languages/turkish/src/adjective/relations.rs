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
    relation!(ACC_SG, [NOM_SG], [("~If", "~fI"), ("~Ih", "~hI"), ("~Ik", "~kI"), ("~Il", "~lI"), ("~Im", "~mI"), ("~In", "~nI"), ("~Ip", "~bI"), ("~Ir", "~rI"), ("~Is", "~sI"), ("~It", "~tI"), ("~Iv", "~vI"), ("~Iz", "~zI"), ("~il", "~li"), ("~im", "~mi"), ("~ir", "~ri"), ("~is", "~si"), ("~it", "~di"), ("~iz", "~zi"), ("~g", "~ğI"), ("~k", "~gI"), ("~k", "~ğI"), ("~p", "~bI"), ("~t", "~dI"), ("~t", "~ddI"), ("~ç", "~cI"), ("~", "~I"), ("~", "~i"), ("~", "~kI"), ("~", "~nI"), ("~", "~sI"), ("~", "~u"), ("~", "~yI"), ("~", "~yi"), ("~", "~yı"), ("~", "~ü"), ("~", "~ı")], rules {
        "" => [25 4348, 31 3948, 20 1329, 22 173, 24 124, 21 123, 26 91, 7 31, 34 30, 18 17, 4 15, 5 13, 19 13, 35 11, 3 9, 0 7, 11 7, 1 5, 33 5, 6 4, 12 4, 15 4, 23 4, 2 3, 10 3, 13 3, 16 3, 27 3, 29 3, 30 3, 32 3, 8 2, 9 2, 14 2, 17 2, 28 2],
        "a" => [31 1357, 25 14, 32 2],
        "karga" => [25 2, 31 1],
        "hana" => [25 2, 31 2],
        "d" => [25 16],
        "e" => [31 982, 35 5, 25 4, 30 1],
        "f" => [25 99, 0 7, 26 2],
        "af" => [25 32],
        "ıf" => [25 4, 0 3],
        "g" => [25 22, 18 17, 26 1, 31 1],
        "ng" => [25 14],
        "og" => [18 17, 25 6, 31 1],
        "h" => [25 63, 1 5],
        "i" => [31 678, 25 6],
        "j" => [25 51],
        "k" => [20 1329, 25 83, 19 13, 26 6, 2 3, 27 3],
        "ak" => [20 198, 25 21, 26 5, 27 1],
        "ik" => [20 409, 25 10],
        "efik" => [25 2],
        "lik" => [20 292],
        "lk" => [25 2],
        "nk" => [19 13, 25 5],
        "ank" => [25 4],
        "enk" => [19 12],
        "ok" => [25 5],
        "rk" => [25 14],
        "sk" => [25 2],
        "uk" => [20 170, 25 3, 2 2],
        "kuk" => [25 2],
        "vk" => [25 3],
        "dük" => [20 3, 25 3],
        "lük" => [20 44],
        "ık" => [20 361, 2 1, 27 1],
        "şk" => [25 3],
        "l" => [25 302, 26 53, 34 29, 3 9, 12 4, 30 2, 31 2],
        "al" => [25 56, 26 50, 30 1, 31 1],
        "el" => [25 75],
        "il" => [25 75, 3 4, 12 4, 30 1, 31 1],
        "ol" => [34 20, 25 18],
        "ul" => [25 21, 34 9, 3 1],
        "âl" => [26 3],
        "ül" => [25 27, 3 1],
        "ıl" => [25 21, 3 3],
        "m" => [25 514, 4 15, 13 3, 31 1],
        "am" => [25 75],
        "em" => [25 60],
        "im" => [25 100, 4 7, 13 3],
        "um" => [25 106],
        "sım" => [4 3, 25 3],
        "n" => [25 965, 5 13, 31 4, 28 2, 35 2, 26 1, 32 1, 33 1],
        "aron" => [25 3, 31 2],
        "syon" => [25 163],
        "ün" => [25 19, 5 3],
        "o" => [31 111, 25 1, 33 1],
        "p" => [21 123, 25 30, 6 4],
        "ap" => [21 49, 25 5],
        "op" => [25 9, 21 8],
        "urp" => [25 3],
        "yıp" => [6 2],
        "r" => [25 663, 7 31, 31 4, 35 3, 14 2, 26 1, 34 1],
        "ar" => [25 151],
        "er" => [25 166, 35 3, 34 1],
        "ir" => [25 75, 7 16, 14 2, 31 2],
        "ör" => [25 97],
        "ür" => [25 32, 7 7],
        "s" => [25 230, 15 4, 29 3, 8 2, 26 1, 31 1, 33 1],
        "t" => [25 680, 22 173, 26 26, 23 4, 16 3, 31 3, 9 2],
        "at" => [25 127, 22 50, 26 25],
        "aat" => [25 6, 26 6],
        "hat" => [26 6, 22 5, 25 4],
        "et" => [25 313, 22 17, 23 4, 31 1],
        "iyet" => [25 63],
        "it" => [25 41, 22 39, 16 3, 9 1, 31 1],
        "rt" => [25 19, 22 16],
        "st" => [25 59, 22 1, 26 1, 31 1],
        "ut" => [25 19, 22 14],
        "üt" => [25 9, 22 8],
        "ğıt" => [22 4],
        "u" => [31 182, 33 2, 25 1],
        "v" => [25 29, 10 3],
        "ıv" => [10 2],
        "y" => [25 68],
        "z" => [25 240, 11 7, 31 4, 17 2],
        "ciz" => [17 2, 25 2],
        "niz" => [11 2, 25 1],
        "oz" => [25 41],
        "ız" => [25 28, 11 4],
        "â" => [31 4],
        "ç" => [24 124, 25 20],
        "nç" => [24 19],
        "ü" => [31 115],
        "ğ" => [25 26],
        "ı" => [31 493, 25 2],
        "ş" => [25 216, 31 2, 35 1],
    } listed {
        26 => [
            "belagat", "biat", "cemaat", "dikkat", "feragat", "helak", "hilkat", "hâk", "idrak",
            "imsak", "iştirak", "kanaat", "kıraat", "liyakat", "lügat", "menfaat", "podcast",
            "refakat", "saat", "sadakat", "sürat", "takat", "vals", "şefkat",
        ],
        35 => [
            "boomer", "bootloader", "challenge", "developer", "gigabyte", "kettle", "like",
            "single",
        ],
    }, true, None),
    // ACC_PL, from NOM_PL.
    relation!(ACC_PL, [NOM_PL], [("~", "~I")], rules {
        "" => [0 10216],
    } listed {}, true, None),
    // DAT_SG, from NOM_SG.
    relation!(DAT_SG, [NOM_SG], [("~If", "~fA"), ("~Ih", "~hA"), ("~Ik", "~kA"), ("~Il", "~lA"), ("~Im", "~mA"), ("~In", "~nA"), ("~Ip", "~bA"), ("~Ir", "~rA"), ("~Is", "~sA"), ("~It", "~tA"), ("~Iv", "~vA"), ("~Iz", "~zA"), ("~il", "~le"), ("~im", "~me"), ("~ir", "~re"), ("~is", "~se"), ("~it", "~de"), ("~iz", "~ze"), ("~g", "~ğA"), ("~k", "~gA"), ("~k", "~ğA"), ("~p", "~bA"), ("~t", "~dA"), ("~t", "~ddA"), ("~ç", "~cA"), ("~", "~A"), ("~", "~a"), ("~", "~e"), ("~", "~kA"), ("~", "~le"), ("~", "~nA"), ("~", "~sA"), ("~", "~yA"), ("~", "~ye")], rules {
        "" => [25 4353, 32 3952, 20 1329, 22 173, 24 124, 21 123, 27 120, 7 31, 18 17, 4 15, 5 13, 19 13, 26 10, 3 9, 0 7, 11 7, 1 5, 6 4, 12 4, 15 4, 23 4, 2 3, 10 3, 13 3, 16 3, 28 3, 31 3, 33 3, 8 2, 9 2, 14 2, 17 2, 29 2, 30 2],
        "a" => [32 1357, 25 14, 33 2],
        "karga" => [25 2, 32 1],
        "hana" => [25 2, 32 2],
        "d" => [25 16],
        "e" => [32 982, 26 6, 25 4],
        "f" => [25 99, 0 7, 27 2],
        "af" => [25 32],
        "ıf" => [25 4, 0 3],
        "g" => [25 22, 18 17, 27 1, 32 1],
        "ng" => [25 14],
        "og" => [18 17, 25 6, 32 1],
        "h" => [25 63, 1 5],
        "i" => [32 678, 25 6],
        "j" => [25 51],
        "k" => [20 1329, 25 83, 19 13, 27 6, 2 3, 28 3],
        "ak" => [20 198, 25 21, 27 5, 28 1],
        "ik" => [20 409, 25 10],
        "efik" => [25 2],
        "lik" => [20 292],
        "lk" => [25 2],
        "nk" => [19 13, 25 5],
        "ank" => [25 4],
        "enk" => [19 12],
        "ok" => [25 5],
        "rk" => [25 14],
        "sk" => [25 2],
        "uk" => [20 170, 25 3, 2 2],
        "kuk" => [25 2],
        "vk" => [25 3],
        "dük" => [20 3, 25 3],
        "lük" => [20 44],
        "ık" => [20 361, 2 1, 28 1],
        "şk" => [25 3],
        "l" => [25 303, 27 82, 3 9, 12 4, 29 2, 32 2, 26 1],
        "al" => [25 57, 27 50, 29 1, 32 1],
        "el" => [25 75],
        "il" => [25 75, 3 4, 12 4, 26 1, 32 1],
        "ol" => [27 20, 25 18],
        "âl" => [27 3],
        "ıl" => [25 21, 3 3],
        "m" => [25 514, 4 15, 13 3, 32 1],
        "am" => [25 75],
        "em" => [25 60],
        "im" => [25 100, 4 7, 13 3],
        "um" => [25 106],
        "sım" => [4 3, 25 3],
        "n" => [25 967, 5 13, 32 4, 30 2, 27 1, 33 1],
        "in" => [25 96, 5 5],
        "on" => [25 289, 32 2],
        "aron" => [25 3, 32 2],
        "ün" => [25 19, 5 3],
        "o" => [32 112, 25 1],
        "p" => [21 123, 25 30, 6 4],
        "ap" => [21 49, 25 5],
        "op" => [25 9, 21 8],
        "urp" => [25 3],
        "yıp" => [6 2],
        "r" => [25 664, 7 31, 32 4, 26 3, 14 2, 27 1],
        "ar" => [25 151],
        "er" => [25 167, 26 3],
        "ir" => [25 75, 7 16, 14 2, 32 2],
        "ör" => [25 97],
        "ür" => [25 32, 7 7],
        "s" => [25 230, 15 4, 31 3, 8 2, 32 2, 27 1],
        "t" => [25 680, 22 173, 27 26, 23 4, 16 3, 32 3, 9 2],
        "at" => [25 127, 22 50, 27 25],
        "aat" => [25 6, 27 6],
        "hat" => [27 6, 22 5, 25 4],
        "et" => [25 313, 22 17, 23 4, 32 1],
        "iyet" => [25 63],
        "it" => [25 41, 22 39, 16 3, 9 1, 32 1],
        "rt" => [25 19, 22 16],
        "st" => [25 59, 22 1, 27 1, 32 1],
        "ut" => [25 19, 22 14],
        "üt" => [25 9, 22 8],
        "ğıt" => [22 4],
        "u" => [32 184, 25 1],
        "v" => [25 29, 10 3],
        "ıv" => [10 2],
        "y" => [25 68],
        "z" => [25 240, 11 7, 32 4, 17 2],
        "ciz" => [17 2, 25 2],
        "niz" => [11 2, 25 1],
        "oz" => [25 41],
        "ız" => [25 28, 11 4],
        "â" => [32 4],
        "ç" => [24 124, 25 20],
        "nç" => [24 19],
        "ü" => [32 115],
        "ğ" => [25 26],
        "ı" => [32 493, 25 2],
        "ş" => [25 217, 32 2],
    } listed {
        26 => [
            "boomer", "bootloader", "challenge", "developer", "gigabyte", "kettle", "like",
            "single",
        ],
        27 => [
            "belagat", "biat", "cemaat", "dikkat", "feragat", "helak", "hilkat", "hâk", "idrak",
            "imsak", "iştirak", "kanaat", "kıraat", "liyakat", "lügat", "menfaat", "podcast",
            "refakat", "saat", "sadakat", "sürat", "takat", "vals", "şefkat",
        ],
    }, true, None),
    // DAT_PL, from NOM_PL.
    relation!(DAT_PL, [NOM_PL], [("~", "~A")], rules {
        "" => [0 10216],
    } listed {}, true, None),
    // LOC_SG, from NOM_SG.
    relation!(LOC_SG, [NOM_SG], [("~", "~dA"), ("~", "~da"), ("~", "~de"), ("~", "~tA"), ("~", "~te")], rules {
        "" => [0 7002, 3 3254, 2 90, 4 38, 1 11],
        "a" => [0 1371, 2 2],
        "d" => [0 16, 2 1],
        "e" => [0 986, 1 6],
        "f" => [3 108, 4 2],
        "g" => [0 40, 2 1],
        "h" => [3 70],
        "i" => [0 685],
        "j" => [0 51],
        "k" => [3 1450, 4 7],
        "ak" => [3 220, 4 5],
        "ik" => [3 426],
        "l" => [0 321, 2 83, 1 1],
        "al" => [0 58, 2 51],
        "el" => [0 75],
        "il" => [0 84, 1 1],
        "ol" => [2 20, 0 18],
        "âl" => [2 3],
        "ül" => [0 31],
        "ıl" => [0 24],
        "m" => [0 535],
        "n" => [0 986, 2 2, 1 1],
        "o" => [0 113],
        "p" => [3 158, 4 1],
        "r" => [0 703, 1 3, 2 1],
        "s" => [3 239, 0 2, 4 1],
        "t" => [3 867, 4 27, 0 3],
        "at" => [3 178, 4 26],
        "aat" => [4 7, 3 6],
        "kat" => [3 14, 4 8],
        "et" => [3 334, 0 1],
        "u" => [0 185],
        "v" => [0 32],
        "y" => [0 69],
        "z" => [0 254],
        "ç" => [3 144],
        "ü" => [0 115],
        "ğ" => [0 26],
        "ı" => [0 495],
        "ş" => [3 218, 0 2],
    } listed {}, true, None),
    // LOC_PL, from NOM_PL.
    relation!(LOC_PL, [NOM_PL], [("~", "~dA")], rules {
        "" => [0 10216],
    } listed {}, true, None),
    // ABL_SG, from LOC_SG.
    relation!(ABL_SG, [LOC_SG], [("~", "~n")], rules {
        "" => [0 10395],
    } listed {}, true, None),
    // ABL_PL, from NOM_PL.
    relation!(ABL_PL, [NOM_PL], [("~", "~dAn")], rules {
        "" => [0 10216],
    } listed {}, true, None),
    // GEN_SG, from ACC_SG.
    relation!(GEN_SG, [ACC_SG], [("~yI", "~nIn"), ("~yi", "~nin"), ("~yı", "~nın"), ("~", "~n")], rules {
        "" => [3 6442, 0 3945, 2 5, 1 3],
        "i" => [3 2548, 0 1670, 1 3],
        "bi" => [3 45],
        "ci" => [3 37],
        "di" => [3 79],
        "fi" => [3 48],
        "gi" => [3 26],
        "hi" => [3 24],
        "ii" => [3 7],
        "ki" => [3 31],
        "li" => [3 214],
        "mi" => [3 223],
        "ni" => [3 273],
        "pi" => [3 10],
        "ri" => [3 262],
        "si" => [3 85],
        "ti" => [3 450],
        "vi" => [3 17],
        "yi" => [0 1670, 3 23, 1 3],
        "ayi" => [1 2],
        "iyi" => [0 678, 3 1],
        "zi" => [3 67],
        "çi" => [3 8],
        "ği" => [3 543],
        "şi" => [3 68],
        "u" => [3 1109, 0 297],
        "bu" => [3 19],
        "cu" => [3 16],
        "du" => [3 32],
        "ku" => [3 11],
        "lu" => [3 42],
        "mu" => [3 125],
        "nu" => [3 332],
        "pu" => [3 12],
        "ru" => [3 75],
        "su" => [3 44],
        "tu" => [3 62],
        "yu" => [0 297, 3 11],
        "boyu" => [3 3, 0 2],
        "zu" => [3 70],
        "ğu" => [3 198],
        "şu" => [3 29],
        "ü" => [3 474, 0 117],
        "kü" => [3 13],
        "lü" => [3 64],
        "mü" => [3 28],
        "nü" => [3 29],
        "rü" => [3 138],
        "sü" => [3 26],
        "tü" => [3 16],
        "yü" => [0 117, 3 3],
        "zü" => [3 28],
        "ğü" => [3 71],
        "şü" => [3 18],
        "ı" => [3 2311, 0 1861, 2 5],
        "aı" => [3 14],
        "bı" => [3 63],
        "cı" => [3 67],
        "dı" => [3 77],
        "fı" => [3 42],
        "hı" => [3 38],
        "jı" => [3 45],
        "kı" => [3 40],
        "lı" => [3 83],
        "mı" => [3 158],
        "nı" => [3 349],
        "pı" => [3 7],
        "rı" => [3 228],
        "sı" => [3 85],
        "tı" => [3 183],
        "vı" => [3 13],
        "yı" => [0 1861, 3 35, 2 5],
        "ayı" => [0 1356, 3 35],
        "mayı" => [0 667, 3 2],
        "tayı" => [0 55, 3 7],
        "uyı" => [2 2],
        "ıyı" => [0 493],
        "zı" => [3 85],
        "çı" => [3 7],
        "ğı" => [3 580],
        "şı" => [3 103],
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
        "" => [0 10216],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_1SG, from NOM_SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_1SG, [NOM_SG], [("~If", "~fIm"), ("~Ih", "~hIm"), ("~Ik", "~kIm"), ("~Il", "~lIm"), ("~Im", "~mIm"), ("~In", "~nIm"), ("~Ip", "~bIm"), ("~Ir", "~rIm"), ("~Is", "~sIm"), ("~It", "~tIm"), ("~Iv", "~vIm"), ("~Iz", "~zIm"), ("~il", "~lim"), ("~im", "~mim"), ("~is", "~sim"), ("~it", "~dim"), ("~iz", "~zim"), ("~g", "~ğIm"), ("~k", "~gIm"), ("~k", "~ğIm"), ("~p", "~bIm"), ("~t", "~dIm"), ("~t", "~ddIm"), ("~ç", "~cIm"), ("~", "~Im"), ("~", "~im"), ("~", "~kIm"), ("~", "~m"), ("~", "~sIm"), ("~", "~yIm"), ("~", "~üm"), ("~", "~ım")], rules {
        "" => [27 3328, 24 3240, 19 1031, 21 140, 20 109, 23 93, 25 71, 7 25, 30 20, 17 13, 4 10, 5 10, 18 9, 3 8, 0 6, 11 6, 31 5, 1 4, 6 4, 12 4, 14 4, 2 3, 13 3, 15 3, 29 3, 8 2, 9 2, 10 2, 16 2, 22 2, 26 2, 28 2],
        "a" => [27 1203, 24 13, 29 1],
        "arga" => [24 2, 27 2],
        "hana" => [24 2, 27 2],
        "d" => [24 10],
        "e" => [27 804, 24 4, 31 2],
        "f" => [24 69, 0 6],
        "af" => [24 25],
        "g" => [24 15, 17 13, 25 1, 27 1],
        "ng" => [24 8],
        "h" => [24 55, 1 4],
        "i" => [27 521, 24 3],
        "j" => [24 27],
        "k" => [19 1031, 24 65, 18 9, 25 5, 2 3, 26 2],
        "ek" => [19 107, 24 2],
        "ik" => [19 323, 24 9],
        "fik" => [24 2, 19 1],
        "lik" => [19 235],
        "lk" => [24 2],
        "nk" => [18 9, 24 3],
        "enk" => [18 9],
        "ok" => [24 4],
        "rk" => [24 11],
        "sk" => [24 2],
        "uk" => [19 128, 2 2],
        "vk" => [24 3],
        "dük" => [24 3, 19 1],
        "ık" => [19 265, 2 1, 26 1],
        "l" => [24 235, 25 40, 30 19, 3 8, 12 4, 27 2],
        "al" => [24 44, 25 38, 27 1],
        "el" => [24 52],
        "il" => [24 58, 12 4, 3 3, 27 1],
        "ol" => [24 15, 30 15],
        "ül" => [24 21, 3 1],
        "ıl" => [24 19, 3 3],
        "m" => [24 392, 4 10, 13 3, 27 1],
        "am" => [24 62],
        "im" => [24 80, 4 5, 13 3],
        "sim" => [4 3, 24 3],
        "um" => [24 75],
        "sım" => [4 3, 24 3],
        "n" => [24 663, 5 10, 27 4, 25 1, 31 1],
        "ın" => [24 27, 5 3],
        "o" => [27 83, 24 1],
        "p" => [20 109, 24 26, 6 4],
        "ap" => [20 45, 24 5],
        "op" => [20 8, 24 7],
        "urp" => [24 3],
        "yıp" => [6 2],
        "r" => [24 472, 7 25, 27 4, 30 1, 31 1],
        "ar" => [24 115],
        "ir" => [24 52, 7 13, 27 2],
        "hir" => [7 6, 24 3],
        "ör" => [24 50],
        "ür" => [24 24, 7 6],
        "s" => [24 182, 14 4, 8 2, 27 2, 28 2, 25 1],
        "t" => [24 522, 21 140, 25 23, 15 3, 27 3, 9 2, 22 2],
        "at" => [24 103, 21 41, 25 22],
        "aat" => [24 5, 25 5],
        "et" => [24 262, 21 13, 22 2, 27 1],
        "it" => [24 32, 21 31, 15 3, 9 1, 27 1],
        "rt" => [24 13, 21 11],
        "ut" => [21 12, 24 11],
        "üt" => [21 8, 24 7],
        "ğıt" => [21 4],
        "u" => [27 162, 29 2, 24 1],
        "su" => [27 2, 29 2],
        "v" => [24 19, 10 2],
        "y" => [24 54],
        "z" => [24 191, 11 6, 27 4, 16 2],
        "ciz" => [16 2, 24 2],
        "niz" => [11 2, 24 1],
        "â" => [27 4],
        "ç" => [23 93, 24 15],
        "nç" => [23 16],
        "ü" => [27 94],
        "ğ" => [24 15],
        "ı" => [27 432, 24 2],
        "ş" => [24 186, 27 2, 31 1],
    } listed {
        25 => [
            "belagat", "biat", "cemaat", "cerahat", "dikkat", "feragat", "helak", "hilkat", "hâk",
            "idrak", "imsak", "iştirak", "kabahat", "kanaat", "kıraat", "liyakat", "lügat",
            "menfaat", "nasihat", "podcast", "refakat", "saat", "sadakat", "seyahat", "sürat",
            "sıhhat", "takat", "vals", "şefkat",
        ],
    }, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1SG], [("~m", "~n")], rules {
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_3SG, from ACC_SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_3SG, [ACC_SG], [("~yI", "~sI"), ("~yi", "~si"), ("~yı", "~sı"), ("~", "~")], rules {
        "" => [3 4876, 0 3321, 2 5, 1 2],
        "bi" => [3 40],
        "ci" => [3 28],
        "di" => [3 59],
        "fi" => [3 31],
        "gi" => [3 17],
        "hi" => [3 20],
        "ki" => [3 24],
        "li" => [3 160],
        "mi" => [3 163],
        "ni" => [3 189],
        "pi" => [3 8],
        "ri" => [3 192],
        "si" => [3 69],
        "ti" => [3 356],
        "vi" => [3 14],
        "yi" => [0 1334, 3 19, 1 2],
        "üzeyi" => [3 2],
        "iyi" => [0 521],
        "zi" => [3 52],
        "çi" => [3 7],
        "ği" => [3 437],
        "şi" => [3 64],
        "u" => [3 771, 0 246],
        "bu" => [3 17],
        "cu" => [3 14],
        "du" => [3 25],
        "lu" => [3 37],
        "mu" => [3 90],
        "nu" => [3 186],
        "pu" => [3 10],
        "ru" => [3 59],
        "su" => [3 31],
        "tu" => [3 41],
        "yu" => [0 246, 3 10],
        "zu" => [3 55],
        "ğu" => [3 148],
        "şu" => [3 20],
        "ü" => [3 327, 0 95],
        "dü" => [3 11],
        "lü" => [3 46],
        "mü" => [3 24],
        "nü" => [3 25],
        "rü" => [3 82],
        "sü" => [3 22],
        "tü" => [3 13],
        "yü" => [0 95, 3 3],
        "zü" => [3 16],
        "ğü" => [3 39],
        "şü" => [3 15],
        "ı" => [3 1818, 0 1646, 2 5],
        "aı" => [3 13],
        "bı" => [3 57],
        "cı" => [3 49],
        "dı" => [3 62],
        "fı" => [3 33],
        "hı" => [3 33],
        "jı" => [3 23],
        "kı" => [3 35],
        "lı" => [3 68],
        "mı" => [3 130],
        "nı" => [3 275],
        "pı" => [3 7],
        "rı" => [3 169],
        "sı" => [3 69],
        "tı" => [3 138],
        "vı" => [3 6],
        "yı" => [0 1646, 3 26, 2 5],
        "ayı" => [0 1202, 3 26],
        "mayı" => [0 635, 3 2],
        "uyı" => [2 2],
        "ıyı" => [0 432],
        "zı" => [3 77],
        "ğı" => [3 449],
        "şı" => [3 89],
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
        "" => [0 8201, 2 5, 1 2],
        "im" => [0 2481],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIz"), ("~m~", "~n~")], rules {
        "" => [0 8201, 1 7],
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
        "" => [0 8084],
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
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_NOM_MANY_2PL, [NOM_PL], [("~", "~InIz")], rules {
        "" => [0 8084],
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
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nI"), ("~miz", "~ni"), ("~mız", "~nı")], rules {
        "" => [0 8201, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_3SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_3SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_3SG], [("~", "~nI")], rules {
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~I")], rules {
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzI"), ("~miz", "~nizI"), ("~mız", "~nızI")], rules {
        "" => [0 8201, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_3PL, [NOM_PL], [("~", "~InI")], rules {
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_MANY_1SG, [NOM_PL], [("~", "~ImI")], rules {
        "" => [0 8084],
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
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_MANY_2PL, [NOM_PL], [("~", "~InIzI")], rules {
        "" => [0 8084],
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
        "" => [0 8205, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_2SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_2SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~mA", "~nA"), ("~me", "~ne")], rules {
        "" => [0 8205, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_3SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_3SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_3SG], [("~", "~nA")], rules {
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~A")], rules {
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzA"), ("~miz", "~nizA"), ("~mız", "~nızA")], rules {
        "" => [0 8201, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_3PL, [NOM_PL], [("~", "~InA")], rules {
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_MANY_1SG, [NOM_PL], [("~", "~ImA")], rules {
        "" => [0 8084],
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
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_MANY_2PL, [NOM_PL], [("~", "~InIzA")], rules {
        "" => [0 8084],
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
        "" => [0 4490, 1 3718],
        "a" => [0 4490],
        "e" => [1 3718],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_2SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_2SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~mA", "~ndA"), ("~me", "~nde")], rules {
        "" => [0 8205, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_3SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_3SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_3SG], [("~a", "~dA"), ("~e", "~dA")], rules {
        "" => [0 4490, 1 3718],
        "a" => [0 4490],
        "e" => [1 3718],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~dA")], rules {
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzdA"), ("~miz", "~nizdA"), ("~mız", "~nızdA")], rules {
        "" => [0 8201, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_3PL, [NOM_PL], [("~", "~IndA")], rules {
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_MANY_1SG, [NOM_PL], [("~", "~ImdA")], rules {
        "" => [0 8084],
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
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_MANY_2PL, [NOM_PL], [("~", "~InIzdA")], rules {
        "" => [0 8084],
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
        "" => [0 4490, 1 3718],
        "a" => [0 4490],
        "e" => [1 3718],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_2SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_2SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_1SG], [("~mA", "~ndAn"), ("~me", "~nden")], rules {
        "" => [0 8205, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_3SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_3SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_3SG], [("~a", "~dAn"), ("~e", "~dAn")], rules {
        "" => [0 4490, 1 3718],
        "a" => [0 4490],
        "e" => [1 3718],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~dAn")], rules {
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzdAn"), ("~miz", "~nizdAn"), ("~mız", "~nızdAn")], rules {
        "" => [0 8201, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_3PL, [NOM_PL], [("~", "~IndAn")], rules {
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_MANY_1SG, [NOM_PL], [("~", "~ImdAn")], rules {
        "" => [0 8084],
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
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_MANY_2PL, [NOM_PL], [("~", "~InIzdAn")], rules {
        "" => [0 8084],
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
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIn"), ("~m~z", "~n~n")], rules {
        "" => [0 8201, 1 7],
        "umız" => [1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_3SG, from ADJECTIVE_POSSESSIVE_ACC_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_3SG, [ADJECTIVE_POSSESSIVE_ACC_ONE_3SG], [("~", "~n")], rules {
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~In")], rules {
        "" => [0 8208],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzIn"), ("~miz", "~nizIn"), ("~mız", "~nızIn")], rules {
        "" => [0 8201, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_3PL, [NOM_PL], [("~", "~InIn")], rules {
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_MANY_1SG, [NOM_PL], [("~", "~ImIn")], rules {
        "" => [0 8084],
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
        "" => [0 8084],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_MANY_2PL, [NOM_PL], [("~", "~InIzIn")], rules {
        "" => [0 8084],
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
