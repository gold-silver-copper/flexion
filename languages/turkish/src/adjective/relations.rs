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
    relation!(ACC_SG, [NOM_SG], [("~If", "~fI"), ("~Ih", "~hI"), ("~Ik", "~kI"), ("~Il", "~lI"), ("~Im", "~mI"), ("~In", "~nI"), ("~Ip", "~bI"), ("~Ir", "~rI"), ("~Is", "~sI"), ("~It", "~tI"), ("~Iv", "~vI"), ("~Iz", "~zI"), ("~il", "~li"), ("~im", "~mi"), ("~is", "~si"), ("~it", "~di"), ("~iz", "~zi"), ("~g", "~ğI"), ("~k", "~gI"), ("~k", "~ğI"), ("~p", "~bI"), ("~t", "~dI"), ("~t", "~ddI"), ("~ç", "~cI"), ("~", "~I"), ("~", "~i"), ("~", "~kI"), ("~", "~li"), ("~", "~nI"), ("~", "~sI"), ("~", "~u"), ("~", "~yI"), ("~", "~yi"), ("~", "~yı"), ("~", "~ü"), ("~", "~ı")], rules {
        "" => [24 4146, 31 3789, 19 1271, 21 165, 20 119, 23 119, 25 92, 7 29, 34 28, 17 17, 4 15, 18 13, 5 12, 35 10, 3 8, 0 7, 11 7, 1 5, 6 4, 12 4, 14 4, 22 4, 30 4, 33 4, 2 3, 10 3, 13 3, 15 3, 26 3, 29 3, 32 3, 8 2, 9 2, 16 2, 27 2, 28 2],
        "a" => [31 1313, 24 15, 32 2],
        "karga" => [24 2, 31 1],
        "hana" => [24 2, 31 2],
        "d" => [24 16],
        "e" => [31 943, 35 5, 24 4, 30 1],
        "f" => [24 96, 0 7, 25 2],
        "af" => [24 33],
        "ıf" => [24 4, 0 3],
        "g" => [24 18, 17 17, 25 1, 31 1],
        "ng" => [24 12],
        "og" => [17 17, 24 5, 31 1],
        "h" => [24 60, 1 5],
        "ah" => [24 24],
        "i" => [31 649, 24 6],
        "j" => [24 48],
        "k" => [19 1271, 24 77, 18 13, 25 6, 2 3, 26 3],
        "ak" => [19 185, 24 19, 25 5, 26 1],
        "ik" => [19 394, 24 9],
        "fik" => [24 2, 19 1],
        "lik" => [19 283],
        "nk" => [18 13, 24 5],
        "ank" => [24 4],
        "enk" => [18 12],
        "ok" => [24 4],
        "rk" => [24 13],
        "sk" => [24 2],
        "uk" => [19 161, 24 3, 2 2],
        "kuk" => [24 2],
        "vk" => [24 3],
        "dük" => [19 3, 24 3],
        "lük" => [19 41],
        "ık" => [19 348, 2 1, 26 1],
        "şk" => [24 3],
        "l" => [24 290, 25 52, 34 27, 3 8, 12 4, 27 2, 30 2, 31 2],
        "al" => [24 52, 25 49, 27 1, 30 1, 31 1],
        "el" => [24 75],
        "il" => [24 71, 3 4, 12 4, 30 1, 31 1],
        "ol" => [34 18, 24 16],
        "ul" => [24 20, 34 9, 3 1],
        "âl" => [25 3, 27 1],
        "ül" => [24 25, 3 1],
        "ıl" => [24 22, 3 2],
        "m" => [24 484, 4 15, 13 3, 30 1, 31 1],
        "am" => [24 68],
        "em" => [24 57],
        "im" => [24 95, 4 7, 13 3],
        "um" => [24 101],
        "ım" => [24 65, 4 6],
        "n" => [24 917, 5 12, 31 3, 25 2, 28 2, 35 2, 32 1, 33 1],
        "aron" => [24 3, 31 2],
        "syon" => [24 151],
        "ın" => [24 33, 5 3],
        "o" => [31 106, 24 1, 33 1],
        "p" => [20 119, 24 29, 6 4],
        "ap" => [20 48, 24 5],
        "op" => [24 9, 20 7],
        "urp" => [24 3],
        "yıp" => [6 2],
        "r" => [24 632, 7 29, 31 3, 35 2, 25 1, 34 1],
        "ar" => [24 143],
        "er" => [24 161, 35 2, 34 1],
        "ir" => [24 72, 7 15, 31 1],
        "hir" => [7 6, 24 5],
        "ör" => [24 92],
        "ür" => [24 30, 7 6],
        "s" => [24 218, 14 4, 29 3, 8 2, 25 1, 31 1, 33 1],
        "t" => [24 653, 21 165, 25 27, 22 4, 15 3, 31 3, 9 2],
        "at" => [24 123, 21 49, 25 26],
        "aat" => [24 6, 25 6],
        "hat" => [25 7, 21 5, 24 4],
        "yat" => [24 19, 21 3],
        "et" => [24 298, 21 15, 22 4, 31 1],
        "iyet" => [24 61],
        "it" => [24 41, 21 39, 15 3, 9 1, 31 1],
        "nt" => [24 20, 21 11],
        "rt" => [24 18, 21 12],
        "st" => [24 55, 21 1, 25 1, 31 1],
        "ut" => [24 20, 21 13],
        "üt" => [24 9, 21 8],
        "ğıt" => [21 4],
        "u" => [31 175, 24 1, 33 1],
        "v" => [24 30, 10 3],
        "ıv" => [10 2],
        "y" => [24 67],
        "z" => [24 225, 11 7, 31 4, 16 2],
        "ciz" => [16 2, 24 2],
        "niz" => [11 2, 24 1],
        "ız" => [24 27, 11 4],
        "â" => [31 4],
        "ç" => [23 119, 24 20],
        "iç" => [23 5, 24 5],
        "nç" => [23 19],
        "ü" => [31 110],
        "ğ" => [24 26],
        "ı" => [31 464, 24 2],
        "ş" => [24 208, 31 3, 35 1],
        "baş" => [24 6, 31 3],
    } listed {
        35 => [
            "boomer", "challenge", "developer", "gigabyte", "kettle", "like", "single",
        ],
    }, true, None),
    // ACC_PL, from NOM_PL.
    relation!(ACC_PL, [NOM_PL], [("~", "~I")], rules {
        "" => [0 9771],
    } listed {}, true, None),
    // DAT_SG, from NOM_SG.
    relation!(DAT_SG, [NOM_SG], [("~If", "~fA"), ("~Ih", "~hA"), ("~Ik", "~kA"), ("~Il", "~lA"), ("~Im", "~mA"), ("~In", "~nA"), ("~Ip", "~bA"), ("~Ir", "~rA"), ("~Is", "~sA"), ("~It", "~tA"), ("~Iv", "~vA"), ("~Iz", "~zA"), ("~il", "~le"), ("~im", "~me"), ("~is", "~se"), ("~it", "~de"), ("~iz", "~ze"), ("~g", "~ğA"), ("~k", "~gA"), ("~k", "~ğA"), ("~p", "~bA"), ("~t", "~dA"), ("~t", "~ddA"), ("~ç", "~cA"), ("~", "~A"), ("~", "~a"), ("~", "~e"), ("~", "~kA"), ("~", "~le"), ("~", "~nA"), ("~", "~sA"), ("~", "~yA"), ("~", "~ye")], rules {
        "" => [24 4151, 31 3792, 19 1271, 21 165, 20 119, 23 119, 26 119, 7 29, 17 17, 4 15, 18 13, 5 12, 25 10, 3 8, 0 7, 11 7, 1 5, 6 4, 12 4, 14 4, 22 4, 2 3, 10 3, 13 3, 15 3, 27 3, 28 3, 30 3, 32 3, 8 2, 9 2, 16 2, 29 2],
        "a" => [31 1313, 24 15, 32 2],
        "karga" => [24 2, 31 1],
        "hana" => [24 2, 31 2],
        "d" => [24 16],
        "e" => [31 943, 25 6, 24 4],
        "f" => [24 96, 0 7, 26 2],
        "af" => [24 33],
        "ıf" => [24 4, 0 3],
        "g" => [24 18, 17 17, 26 1, 31 1],
        "ng" => [24 12],
        "og" => [17 17, 24 5, 31 1],
        "h" => [24 60, 1 5],
        "ah" => [24 24],
        "i" => [31 649, 24 6],
        "j" => [24 48],
        "k" => [19 1271, 24 77, 18 13, 26 6, 2 3, 27 3],
        "ak" => [19 185, 24 19, 26 5, 27 1],
        "ik" => [19 394, 24 9],
        "fik" => [24 2, 19 1],
        "lik" => [19 283],
        "nk" => [18 13, 24 5],
        "ank" => [24 4],
        "enk" => [18 12],
        "ok" => [24 4],
        "rk" => [24 13],
        "sk" => [24 2],
        "uk" => [19 161, 24 3, 2 2],
        "kuk" => [24 2],
        "vk" => [24 3],
        "dük" => [19 3, 24 3],
        "lük" => [19 41],
        "ık" => [19 348, 2 1, 27 1],
        "şk" => [24 3],
        "l" => [24 291, 26 79, 3 8, 12 4, 28 3, 31 2, 25 1],
        "al" => [24 53, 26 49, 28 1, 31 1],
        "el" => [24 75],
        "il" => [24 71, 3 4, 12 4, 25 1, 31 1],
        "ol" => [26 18, 24 16],
        "ıl" => [24 22, 3 2],
        "m" => [24 484, 4 15, 13 3, 25 1, 31 1],
        "am" => [24 68],
        "em" => [24 57],
        "im" => [24 95, 4 7, 13 3],
        "um" => [24 101],
        "ım" => [24 65, 4 6],
        "n" => [24 919, 5 12, 31 3, 26 2, 29 2, 32 1],
        "in" => [24 87, 5 5],
        "on" => [24 275, 31 2],
        "aron" => [24 3, 31 2],
        "o" => [31 107, 24 1],
        "p" => [20 119, 24 29, 6 4],
        "ap" => [20 48, 24 5],
        "op" => [24 9, 20 7],
        "urp" => [24 3],
        "yıp" => [6 2],
        "r" => [24 633, 7 29, 31 3, 25 2, 26 1],
        "ar" => [24 143],
        "er" => [24 162, 25 2],
        "ir" => [24 72, 7 15, 31 1],
        "hir" => [7 6, 24 5],
        "ör" => [24 92],
        "ür" => [24 30, 7 6],
        "s" => [24 218, 14 4, 30 3, 8 2, 31 2, 26 1],
        "t" => [24 653, 21 165, 26 27, 22 4, 15 3, 31 3, 9 2],
        "at" => [24 123, 21 49, 26 26],
        "aat" => [24 6, 26 6],
        "hat" => [26 7, 21 5, 24 4],
        "yat" => [24 19, 21 3],
        "et" => [24 298, 21 15, 22 4, 31 1],
        "iyet" => [24 61],
        "it" => [24 41, 21 39, 15 3, 9 1, 31 1],
        "nt" => [24 20, 21 11],
        "rt" => [24 18, 21 12],
        "st" => [24 55, 21 1, 26 1, 31 1],
        "ut" => [24 20, 21 13],
        "üt" => [24 9, 21 8],
        "ğıt" => [21 4],
        "u" => [31 176, 24 1],
        "v" => [24 30, 10 3],
        "ıv" => [10 2],
        "y" => [24 67],
        "z" => [24 225, 11 7, 31 4, 16 2],
        "ciz" => [16 2, 24 2],
        "niz" => [11 2, 24 1],
        "ız" => [24 27, 11 4],
        "â" => [31 4],
        "ç" => [23 119, 24 20],
        "iç" => [23 5, 24 5],
        "nç" => [23 19],
        "ü" => [31 110],
        "ğ" => [24 26],
        "ı" => [31 464, 24 2],
        "ş" => [24 209, 31 3],
        "baş" => [24 6, 31 3],
    } listed {
        25 => [
            "boomer", "challenge", "developer", "gigabyte", "kettle", "like", "single",
        ],
    }, true, None),
    // DAT_PL, from NOM_PL.
    relation!(DAT_PL, [NOM_PL], [("~", "~A")], rules {
        "" => [0 9771],
    } listed {}, true, None),
    // LOC_SG, from NOM_SG.
    relation!(LOC_SG, [NOM_SG], [("~", "~dA"), ("~", "~da"), ("~", "~de"), ("~", "~tA"), ("~", "~te")], rules {
        "" => [0 6695, 3 3117, 2 89, 4 38, 1 11],
        "a" => [0 1328, 2 2],
        "d" => [0 16, 2 1],
        "e" => [0 947, 1 6],
        "f" => [3 105, 4 2],
        "g" => [0 36, 2 1],
        "h" => [3 67],
        "i" => [0 656],
        "j" => [0 48],
        "k" => [3 1385, 4 6],
        "ak" => [3 205, 4 5],
        "ik" => [3 410],
        "l" => [0 308, 2 81, 1 1],
        "al" => [0 54, 2 50],
        "el" => [0 75],
        "il" => [0 80, 1 1],
        "ol" => [2 18, 0 16],
        "âl" => [2 4],
        "ül" => [0 29],
        "ıl" => [0 24],
        "m" => [0 505, 1 1],
        "n" => [0 936, 2 3, 1 1],
        "o" => [0 108],
        "p" => [3 153, 4 1],
        "r" => [0 668, 1 2, 2 1],
        "s" => [3 227, 0 2, 4 1],
        "t" => [3 831, 4 28, 0 3],
        "at" => [3 173, 4 27],
        "aat" => [4 7, 3 6],
        "hat" => [3 10, 4 7],
        "kat" => [3 13, 4 8],
        "yat" => [3 22],
        "et" => [3 317, 0 1],
        "u" => [0 177],
        "v" => [0 33],
        "y" => [0 68],
        "z" => [0 239],
        "ç" => [3 139],
        "ü" => [0 110],
        "ğ" => [0 26],
        "ı" => [0 466],
        "ş" => [3 210, 0 3],
        "baş" => [3 6, 0 3],
    } listed {}, true, None),
    // LOC_PL, from NOM_PL.
    relation!(LOC_PL, [NOM_PL], [("~", "~dA")], rules {
        "" => [0 9771],
    } listed {}, true, None),
    // ABL_SG, from LOC_SG.
    relation!(ABL_SG, [LOC_SG], [("~", "~n")], rules {
        "" => [0 9950],
    } listed {}, true, None),
    // ABL_PL, from NOM_PL.
    relation!(ABL_PL, [NOM_PL], [("~", "~dAn")], rules {
        "" => [0 9771],
    } listed {}, true, None),
    // GEN_SG, from ACC_SG.
    relation!(GEN_SG, [ACC_SG], [("~yI", "~nIn"), ("~yi", "~nin"), ("~yı", "~nın"), ("~", "~n")], rules {
        "" => [3 6157, 0 3786, 2 4, 1 3],
        "i" => [3 2447, 0 1601, 1 3],
        "bi" => [3 44],
        "ci" => [3 36],
        "di" => [3 76],
        "fi" => [3 45],
        "gi" => [3 24],
        "hi" => [3 23],
        "ii" => [3 7],
        "ki" => [3 31],
        "li" => [3 210],
        "mi" => [3 212],
        "ni" => [3 259],
        "pi" => [3 9],
        "ri" => [3 252],
        "si" => [3 82],
        "ti" => [3 431],
        "vi" => [3 17],
        "yi" => [0 1601, 3 21, 1 3],
        "ayi" => [1 2],
        "iyi" => [0 649, 3 1],
        "zi" => [3 64],
        "çi" => [3 8],
        "ği" => [3 522],
        "şi" => [3 66],
        "u" => [3 1048, 0 285],
        "bu" => [3 16],
        "cu" => [3 15],
        "du" => [3 28],
        "lu" => [3 39],
        "mu" => [3 121],
        "nu" => [3 316],
        "pu" => [3 12],
        "ru" => [3 70],
        "su" => [3 41],
        "tu" => [3 61],
        "yu" => [0 285, 3 11],
        "boyu" => [3 3, 0 2],
        "zu" => [3 65],
        "ğu" => [3 189],
        "şu" => [3 25],
        "ü" => [3 456, 0 112],
        "lü" => [3 60],
        "mü" => [3 27],
        "nü" => [3 29],
        "rü" => [3 130],
        "sü" => [3 25],
        "tü" => [3 16],
        "yü" => [0 112, 3 4],
        "öyü" => [3 3, 0 2],
        "zü" => [3 27],
        "ğü" => [3 68],
        "şü" => [3 19],
        "ı" => [3 2206, 0 1788, 2 4],
        "aı" => [3 15],
        "bı" => [3 63],
        "cı" => [3 64],
        "dı" => [3 76],
        "fı" => [3 43],
        "hı" => [3 36],
        "jı" => [3 42],
        "kı" => [3 37],
        "lı" => [3 79],
        "mı" => [3 145],
        "nı" => [3 331],
        "pı" => [3 7],
        "rı" => [3 216],
        "sı" => [3 80],
        "tı" => [3 176],
        "vı" => [3 13],
        "yı" => [0 1788, 3 35, 2 4],
        "bayı" => [0 30, 3 6],
        "mayı" => [0 640, 3 2],
        "tayı" => [0 53, 3 6],
        "ıyı" => [0 464],
        "zı" => [3 79],
        "çı" => [3 7],
        "ğı" => [3 554],
        "şı" => [3 100],
    } listed {
        1 => [
            "kolanyi",
        ],
        2 => [
            "bozuntuyı", "bufaloyı", "deyyusyı", "serpantinyı",
        ],
    }, true, None),
    // GEN_PL, from NOM_PL.
    relation!(GEN_PL, [NOM_PL], [("~", "~In")], rules {
        "" => [0 9771],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_1SG, from NOM_SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_1SG, [NOM_SG], [("~If", "~fIm"), ("~Ih", "~hIm"), ("~Ik", "~kIm"), ("~Il", "~lIm"), ("~Im", "~mIm"), ("~In", "~nIm"), ("~Ip", "~bIm"), ("~Ir", "~rIm"), ("~Is", "~sIm"), ("~It", "~tIm"), ("~Iv", "~vIm"), ("~Iz", "~zIm"), ("~il", "~lim"), ("~im", "~mim"), ("~is", "~sim"), ("~it", "~dim"), ("~iz", "~zim"), ("~g", "~ğIm"), ("~k", "~gIm"), ("~k", "~ğIm"), ("~p", "~bIm"), ("~t", "~dIm"), ("~t", "~ddIm"), ("~ç", "~cIm"), ("~", "~Im"), ("~", "~im"), ("~", "~kIm"), ("~", "~lim"), ("~", "~m"), ("~", "~sIm"), ("~", "~um"), ("~", "~yIm"), ("~", "~üm"), ("~", "~ım")], rules {
        "" => [28 3201, 24 3107, 19 995, 21 136, 20 105, 23 91, 25 73, 7 25, 32 18, 17 13, 4 10, 5 10, 18 9, 3 7, 0 6, 11 6, 33 5, 1 4, 6 4, 12 4, 14 4, 2 3, 13 3, 15 3, 31 3, 8 2, 9 2, 10 2, 16 2, 22 2, 26 2, 27 2, 29 2, 30 2],
        "a" => [28 1164, 24 14, 31 1],
        "arga" => [24 2, 28 2],
        "hana" => [24 2, 28 2],
        "d" => [24 10],
        "e" => [28 774, 24 4, 33 2],
        "f" => [24 68, 0 6],
        "af" => [24 26],
        "g" => [17 13, 24 12, 25 1, 28 1],
        "ng" => [24 6],
        "h" => [24 52, 1 4],
        "ah" => [24 24],
        "i" => [28 504, 24 3],
        "j" => [24 25],
        "k" => [19 995, 24 59, 18 9, 25 5, 2 3, 26 2],
        "ik" => [19 315, 24 8],
        "fik" => [24 2, 19 1],
        "lik" => [19 232],
        "nk" => [18 9, 24 3],
        "enk" => [18 9],
        "ok" => [24 3],
        "rk" => [24 10],
        "sk" => [24 2],
        "uk" => [19 123, 2 2],
        "vk" => [24 3],
        "dük" => [24 3, 19 1],
        "ık" => [19 256, 2 1, 26 1],
        "l" => [24 225, 25 40, 32 17, 3 7, 12 4, 27 2, 28 2, 30 1],
        "al" => [24 41, 25 38, 27 1, 28 1, 30 1],
        "el" => [24 52],
        "il" => [24 55, 12 4, 3 3, 28 1],
        "ol" => [24 13, 32 13],
        "ıl" => [24 20, 3 2],
        "m" => [24 367, 4 10, 13 3, 28 1, 30 1],
        "am" => [24 56],
        "im" => [24 75, 4 5, 13 3],
        "sim" => [4 3, 24 3],
        "um" => [24 72],
        "sım" => [4 3, 24 3],
        "n" => [24 636, 5 10, 28 3, 25 2, 33 1],
        "ın" => [24 26, 5 3],
        "o" => [28 79, 24 1],
        "p" => [20 105, 24 26, 6 4],
        "ap" => [20 44, 24 5],
        "op" => [20 7, 24 7],
        "urp" => [24 3],
        "yıp" => [6 2],
        "r" => [24 451, 7 25, 28 3, 32 1, 33 1],
        "ar" => [24 107],
        "ir" => [24 50, 7 13, 28 1],
        "hir" => [7 6, 24 3],
        "ör" => [24 47],
        "ür" => [24 23, 7 6],
        "s" => [24 177, 14 4, 8 2, 28 2, 29 2, 25 1],
        "t" => [24 502, 21 136, 25 24, 15 3, 28 3, 9 2, 22 2],
        "at" => [24 101, 21 40, 25 23],
        "aat" => [24 5, 25 5],
        "hat" => [25 6, 21 4, 24 3],
        "et" => [24 250, 21 13, 22 2, 28 1],
        "it" => [24 32, 21 31, 15 3, 9 1, 28 1],
        "ut" => [21 12, 24 12],
        "üt" => [21 8, 24 7],
        "ğıt" => [21 4],
        "u" => [28 154, 31 2, 24 1],
        "su" => [28 2, 31 2],
        "v" => [24 20, 10 2],
        "y" => [24 54],
        "z" => [24 182, 11 6, 28 4, 16 2],
        "ciz" => [16 2, 24 2],
        "niz" => [11 2, 24 1],
        "â" => [28 4],
        "ç" => [23 91, 24 15],
        "iç" => [24 4, 23 3],
        "nç" => [23 16],
        "ü" => [28 91],
        "ğ" => [24 15],
        "ı" => [28 407, 24 2],
        "ş" => [24 183, 28 3, 33 1],
        "baş" => [24 6, 28 3],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1SG], [("~m", "~n")], rules {
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_3SG, from ACC_SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_3SG, [ACC_SG], [("~yI", "~sI"), ("~yi", "~si"), ("~yı", "~sı"), ("~", "~")], rules {
        "" => [3 4695, 0 3195, 2 4, 1 2],
        "bi" => [3 39],
        "ci" => [3 27],
        "di" => [3 58],
        "fi" => [3 29],
        "gi" => [3 16],
        "hi" => [3 19],
        "ki" => [3 24],
        "li" => [3 158],
        "mi" => [3 153],
        "ni" => [3 180],
        "pi" => [3 8],
        "ri" => [3 186],
        "si" => [3 68],
        "ti" => [3 341],
        "vi" => [3 14],
        "yi" => [0 1286, 3 18, 1 2],
        "üzeyi" => [3 2],
        "iyi" => [0 504],
        "zi" => [3 52],
        "çi" => [3 7],
        "ği" => [3 423],
        "şi" => [3 62],
        "u" => [3 735, 0 235],
        "bu" => [3 14],
        "cu" => [3 13],
        "du" => [3 23],
        "lu" => [3 34],
        "mu" => [3 88],
        "nu" => [3 181],
        "pu" => [3 10],
        "ru" => [3 56],
        "su" => [3 30],
        "tu" => [3 41],
        "yu" => [0 235, 3 10],
        "zu" => [3 50],
        "ğu" => [3 143],
        "şu" => [3 17],
        "ü" => [3 321, 0 92],
        "dü" => [3 11],
        "lü" => [3 42],
        "mü" => [3 23],
        "nü" => [3 26],
        "rü" => [3 78],
        "sü" => [3 22],
        "tü" => [3 13],
        "yü" => [0 92, 3 4],
        "öyü" => [3 3, 0 1],
        "zü" => [3 16],
        "ğü" => [3 40],
        "şü" => [3 16],
        "ı" => [3 1746, 0 1582, 2 4],
        "aı" => [3 14],
        "bı" => [3 57],
        "cı" => [3 49],
        "dı" => [3 61],
        "fı" => [3 34],
        "hı" => [3 31],
        "jı" => [3 21],
        "kı" => [3 32],
        "lı" => [3 65],
        "mı" => [3 119],
        "nı" => [3 262],
        "pı" => [3 7],
        "rı" => [3 160],
        "sı" => [3 66],
        "tı" => [3 134],
        "vı" => [3 6],
        "yı" => [0 1582, 3 26, 2 4],
        "mayı" => [0 609, 3 2],
        "tayı" => [0 45, 3 5],
        "ıyı" => [0 407],
        "zı" => [3 73],
        "ğı" => [3 430],
        "şı" => [3 90],
    } listed {
        1 => [
            "kolanyi", "selikayi",
        ],
        2 => [
            "bozuntuyı", "bufaloyı", "deyyusyı", "serpantinyı",
        ],
    }, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1SG.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1SG], [("~", "~Iz"), ("~", "~iz"), ("~", "~ız")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_NOM_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIz"), ("~m~", "~n~")], rules {
        "" => [0 7894, 1 6],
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
        "" => [0 7774],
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
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_NOM_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_NOM_MANY_2PL, [NOM_PL], [("~", "~InIz")], rules {
        "" => [0 7774],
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
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nI"), ("~miz", "~ni"), ("~mız", "~nı")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_3SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_3SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_3SG], [("~", "~nI")], rules {
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~I")], rules {
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzI"), ("~miz", "~nizI"), ("~mız", "~nızI")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_ONE_3PL, [NOM_PL], [("~", "~InI")], rules {
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_MANY_1SG, [NOM_PL], [("~", "~ImI")], rules {
        "" => [0 7774],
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
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ACC_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ACC_MANY_2PL, [NOM_PL], [("~", "~InIzI")], rules {
        "" => [0 7774],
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
    // ADJECTIVE_POSSESSIVE_DAT_ONE_1SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_1SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~Iz", "~A"), ("~iz", "~e"), ("~ız", "~a")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nA"), ("~miz", "~ne"), ("~mız", "~na")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_3SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_3SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_3SG], [("~", "~nA")], rules {
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~A")], rules {
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzA"), ("~miz", "~nizA"), ("~mız", "~nızA")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_ONE_3PL, [NOM_PL], [("~", "~InA")], rules {
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_MANY_1SG, [NOM_PL], [("~", "~ImA")], rules {
        "" => [0 7774],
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
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_DAT_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_DAT_MANY_2PL, [NOM_PL], [("~", "~InIzA")], rules {
        "" => [0 7774],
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
    // ADJECTIVE_POSSESSIVE_LOC_ONE_1SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_1SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~Iz", "~dA"), ("~iz", "~de"), ("~ız", "~da")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~ndA"), ("~miz", "~nde"), ("~mız", "~nda")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_3SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_3SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_3SG], [("~a", "~dA"), ("~e", "~dA")], rules {
        "" => [0 4306, 1 3594],
        "a" => [0 4306],
        "e" => [1 3594],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~dA")], rules {
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzdA"), ("~miz", "~nizdA"), ("~mız", "~nızdA")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_ONE_3PL, [NOM_PL], [("~", "~IndA")], rules {
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_MANY_1SG, [NOM_PL], [("~", "~ImdA")], rules {
        "" => [0 7774],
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
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_LOC_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_LOC_MANY_2PL, [NOM_PL], [("~", "~InIzdA")], rules {
        "" => [0 7774],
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
    // ADJECTIVE_POSSESSIVE_ABL_ONE_1SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_1SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~Iz", "~dAn"), ("~iz", "~den"), ("~ız", "~dan")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~ndAn"), ("~miz", "~nden"), ("~mız", "~ndan")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_3SG, from ADJECTIVE_POSSESSIVE_DAT_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_3SG, [ADJECTIVE_POSSESSIVE_DAT_ONE_3SG], [("~a", "~dAn"), ("~e", "~dAn")], rules {
        "" => [0 4306, 1 3594],
        "a" => [0 4306],
        "e" => [1 3594],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~dAn")], rules {
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzdAn"), ("~miz", "~nizdAn"), ("~mız", "~nızdAn")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_ONE_3PL, [NOM_PL], [("~", "~IndAn")], rules {
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_MANY_1SG, [NOM_PL], [("~", "~ImdAn")], rules {
        "" => [0 7774],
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
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_ABL_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_ABL_MANY_2PL, [NOM_PL], [("~", "~InIzdAn")], rules {
        "" => [0 7774],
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
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_2SG, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_2SG, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIn"), ("~m~z", "~n~n")], rules {
        "" => [0 7894, 1 6],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_3SG, from ADJECTIVE_POSSESSIVE_ACC_ONE_3SG.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_3SG, [ADJECTIVE_POSSESSIVE_ACC_ONE_3SG], [("~", "~n")], rules {
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_1PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_1PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~", "~In")], rules {
        "" => [0 7900],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_2PL, from ADJECTIVE_POSSESSIVE_NOM_ONE_1PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_2PL, [ADJECTIVE_POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzIn"), ("~miz", "~nizIn"), ("~mız", "~nızIn")], rules {
        "" => [0 7894, 2 4, 1 2],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_ONE_3PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_ONE_3PL, [NOM_PL], [("~", "~InIn")], rules {
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_1SG, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_MANY_1SG, [NOM_PL], [("~", "~ImIn")], rules {
        "" => [0 7774],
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
        "" => [0 7774],
    } listed {}, true, None),
    // ADJECTIVE_POSSESSIVE_GEN_MANY_2PL, from NOM_PL.
    relation!(ADJECTIVE_POSSESSIVE_GEN_MANY_2PL, [NOM_PL], [("~", "~InIzIn")], rules {
        "" => [0 7774],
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
