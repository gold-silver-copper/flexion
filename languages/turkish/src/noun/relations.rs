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
        "" => [0 4852, 1 3300, 3 5, 2 2],
        "am" => [1 1200, 2 1],
        "em" => [1 803],
        "im" => [0 1948, 1 515],
        "obim" => [1 7],
        "cim" => [1 138, 0 28],
        "idim" => [0 31, 1 1],
        "afim" => [1 6],
        "ifim" => [0 22],
        "gim" => [0 17, 1 14],
        "lgim" => [1 6],
        "ngim" => [0 15, 1 1],
        "ahim" => [1 4],
        "jim" => [1 26, 0 3],
        "kim" => [0 23, 1 20],
        "ilim" => [0 56, 1 4],
        "olim" => [1 4],
        "mim" => [0 162, 1 21],
        "amim" => [1 4],
        "imim" => [0 80, 1 1],
        "omim" => [1 3],
        "rmim" => [1 3],
        "nim" => [0 189, 1 25],
        "anim" => [1 5, 0 1],
        "inim" => [0 70, 1 1],
        "nnim" => [1 3],
        "onim" => [1 6],
        "pim" => [1 9, 0 8],
        "irim" => [0 52, 1 2],
        "orim" => [1 4],
        "asim" => [1 6],
        "isim" => [0 30],
        "tim" => [0 354, 1 36],
        "patim" => [1 3],
        "etim" => [0 261, 1 3],
        "ltim" => [1 8, 0 1],
        "ntim" => [1 14, 0 5],
        "rtim" => [1 5, 0 2],
        "eyim" => [0 18],
        "azim" => [1 6],
        "izim" => [0 32, 1 1],
        "çim" => [1 66, 0 6],
        "içim" => [0 3],
        "ğim" => [0 436, 1 1],
        "şim" => [0 64, 1 6],
        "om" => [1 80, 3 1],
        "rm" => [1 4],
        "um" => [0 769, 1 159, 3 2],
        "cum" => [1 63, 0 14],
        "kum" => [1 7, 0 6],
        "mum" => [0 89, 1 3],
        "amum" => [1 2],
        "num" => [0 186, 1 2],
        "untum" => [1 5, 3 1],
        "ozum" => [0 32],
        "çum" => [1 14, 0 2],
        "ğum" => [0 148, 1 3],
        "zm" => [1 4],
        "âm" => [1 4],
        "üm" => [0 326, 1 92],
        "cüm" => [1 23, 0 4],
        "güm" => [1 6],
        "ülüm" => [0 22],
        "ünüm" => [0 19],
        "rüm" => [0 82, 1 9],
        "görüm" => [1 4],
        "üsüm" => [0 17],
        "tüm" => [1 19, 0 13],
        "ntüm" => [1 10],
        "çüm" => [1 11, 0 2],
        "ğüm" => [0 39, 1 1],
        "şüm" => [0 15],
        "ım" => [0 1809, 1 425],
        "bım" => [0 56, 1 1],
        "cım" => [1 204, 0 49],
        "acım" => [1 58, 0 33],
        "rıcım" => [1 28],
        "dım" => [0 62, 1 4],
        "fım" => [0 33],
        "gım" => [1 8, 0 1],
        "hım" => [0 33],
        "jım" => [0 23],
        "mım" => [0 130],
        "nım" => [0 275, 1 4],
        "rım" => [0 169, 1 13],
        "sım" => [0 69, 1 4],
        "tım" => [0 138, 1 59],
        "atım" => [0 103, 1 2],
        "ltım" => [1 11, 0 3],
        "ntım" => [1 31, 0 4],
        "rtım" => [1 14, 0 6],
        "ıtım" => [0 12],
        "zım" => [0 77, 1 4],
        "çım" => [1 60, 0 4],
        "ğım" => [0 445, 1 11],
        "ığım" => [0 267],
        "şım" => [0 89, 1 3],
    } listed {
        0 => [
            "haccım",
        ],
    }, true, None),
    // ACC_PL, from NOM_PL.
    relation!(ACC_PL, [NOM_PL], [("~", "~I")], rules {
        "" => [0 10159],
    } listed {}, true, None),
    // DAT_SG, from POSSESSIVE_NOM_ONE_1SG.
    relation!(DAT_SG, [POSSESSIVE_NOM_ONE_1SG], [("~Im", "~A"), ("~im", "~e"), ("~um", "~a"), ("~üm", "~e"), ("~ım", "~a"), ("~m", "~yA"), ("~m", "~ye")], rules {
        "" => [0 4728, 5 3304, 1 93, 3 22, 4 7, 2 2, 6 2],
        "am" => [5 1200, 6 1],
        "em" => [5 803],
        "im" => [0 1855, 5 515, 1 93],
        "obim" => [5 7],
        "cim" => [5 138, 0 28],
        "idim" => [0 31, 5 1],
        "afim" => [5 6],
        "ifim" => [0 22],
        "lgim" => [5 6],
        "ahim" => [5 4],
        "jim" => [5 26, 0 3],
        "kim" => [5 20, 0 18, 1 5],
        "akim" => [1 4],
        "lim" => [0 110, 1 45, 5 36],
        "alim" => [1 38, 5 5],
        "elim" => [0 49, 5 8],
        "ilim" => [0 56, 5 4],
        "olim" => [5 4],
        "mim" => [0 159, 5 21, 1 3],
        "amim" => [5 4],
        "imim" => [0 80, 5 1],
        "omim" => [5 3],
        "rmim" => [5 3],
        "nim" => [0 188, 5 25, 1 1],
        "anim" => [5 5, 1 1],
        "inim" => [0 70, 5 1],
        "nnim" => [5 3],
        "onim" => [5 6],
        "pim" => [5 9, 0 8],
        "rim" => [0 191, 5 31, 1 1],
        "arim" => [5 3],
        "orim" => [5 4],
        "asim" => [5 6],
        "isim" => [0 30],
        "tim" => [0 330, 5 36, 1 24],
        "atim" => [1 22, 5 3],
        "patim" => [5 3],
        "etim" => [0 261, 5 3],
        "itim" => [0 32],
        "ltim" => [5 8, 0 1],
        "ntim" => [5 14, 0 5],
        "rtim" => [5 5, 0 2],
        "eyim" => [0 18],
        "azim" => [5 6],
        "izim" => [0 32, 5 1],
        "çim" => [5 66, 0 6],
        "içim" => [0 3],
        "ğim" => [0 435, 1 1, 5 1],
        "şim" => [0 64, 5 6],
        "om" => [5 81],
        "rm" => [5 4],
        "um" => [0 767, 5 161, 2 2],
        "cum" => [5 63, 0 14],
        "kum" => [5 7, 0 6],
        "mum" => [0 89, 5 3],
        "amum" => [5 2],
        "num" => [0 186, 5 2],
        "untum" => [5 6],
        "ozum" => [0 32],
        "çum" => [5 14, 0 2],
        "ğum" => [0 148, 5 3],
        "zm" => [5 4],
        "âm" => [5 4],
        "üm" => [0 304, 5 92, 3 22],
        "cüm" => [5 23, 0 4],
        "güm" => [5 6],
        "lüm" => [0 26, 3 20, 5 5],
        "olüm" => [3 15],
        "ülüm" => [0 22],
        "ünüm" => [0 19],
        "rüm" => [0 81, 5 9, 3 1],
        "görüm" => [5 4],
        "üsüm" => [0 17],
        "tüm" => [5 19, 0 13],
        "ntüm" => [5 10],
        "çüm" => [5 11, 0 2],
        "ğüm" => [0 39, 5 1],
        "şüm" => [0 15],
        "ım" => [0 1802, 5 425, 4 7],
        "bım" => [0 56, 5 1],
        "cım" => [5 204, 0 49],
        "acım" => [5 58, 0 33],
        "rıcım" => [5 28],
        "dım" => [0 62, 5 4],
        "eım" => [4 2],
        "fım" => [0 33],
        "gım" => [5 8, 0 1],
        "hım" => [0 33],
        "jım" => [0 23],
        "mım" => [0 130],
        "nım" => [0 274, 5 4, 4 1],
        "rım" => [0 168, 5 13, 4 1],
        "sım" => [0 69, 5 4],
        "tım" => [0 138, 5 59],
        "atım" => [0 103, 5 2],
        "ltım" => [5 11, 0 3],
        "ntım" => [5 31, 0 4],
        "rtım" => [5 14, 0 6],
        "ıtım" => [0 12],
        "zım" => [0 77, 5 4],
        "çım" => [5 60, 0 4],
        "ğım" => [0 443, 5 11, 4 2],
        "iğım" => [4 2],
        "ığım" => [0 267],
        "şım" => [0 88, 5 3, 4 1],
    } listed {
        0 => [
            "haccım",
        ],
        1 => [
            "haddim", "hâkim", "podcastim", "valsim",
        ],
        2 => [
            "kavalum",
        ],
        4 => [
            "bronşım", "developerım", "enjeksiyonım",
        ],
    }, true, None),
    // DAT_PL, from NOM_PL.
    relation!(DAT_PL, [NOM_PL], [("~", "~A")], rules {
        "" => [0 10159],
    } listed {}, true, None),
    // LOC_SG, from NOM_SG.
    relation!(LOC_SG, [NOM_SG], [("~", "~dA"), ("~", "~da"), ("~", "~de"), ("~", "~tA"), ("~", "~te")], rules {
        "" => [0 6959, 3 3241, 2 89, 4 38, 1 11],
        "a" => [0 1369, 2 2],
        "d" => [0 16, 2 1],
        "e" => [0 985, 1 6],
        "f" => [3 108, 4 2],
        "g" => [0 40, 2 1],
        "h" => [3 70],
        "i" => [0 677],
        "j" => [0 51],
        "k" => [3 1443, 4 7],
        "ak" => [3 215, 4 5],
        "ik" => [3 424],
        "l" => [0 310, 2 82, 1 1],
        "al" => [0 56, 2 50],
        "el" => [0 71],
        "il" => [0 81, 1 1],
        "ol" => [2 20, 0 18],
        "âl" => [2 3],
        "ül" => [0 31],
        "ıl" => [0 24],
        "m" => [0 532],
        "n" => [0 983, 2 2, 1 1],
        "o" => [0 111],
        "p" => [3 156, 4 1],
        "r" => [0 703, 1 3, 2 1],
        "s" => [3 238, 0 2, 4 1],
        "t" => [3 865, 4 27, 0 3],
        "at" => [3 178, 4 26],
        "aat" => [4 7, 3 6],
        "kat" => [3 14, 4 8],
        "et" => [3 333, 0 1],
        "u" => [0 184],
        "v" => [0 32],
        "y" => [0 68],
        "z" => [0 253],
        "ç" => [3 143],
        "ü" => [0 113],
        "ğ" => [0 25],
        "ı" => [0 488],
        "ş" => [3 218, 0 2],
    } listed {}, true, None),
    // LOC_PL, from NOM_PL.
    relation!(LOC_PL, [NOM_PL], [("~", "~dA")], rules {
        "" => [0 10159],
    } listed {}, true, None),
    // ABL_SG, from LOC_SG.
    relation!(ABL_SG, [LOC_SG], [("~", "~n")], rules {
        "" => [0 10338],
    } listed {}, true, None),
    // ABL_PL, from NOM_PL.
    relation!(ABL_PL, [NOM_PL], [("~", "~dAn")], rules {
        "" => [0 10159],
    } listed {}, true, None),
    // GEN_SG, from POSSESSIVE_NOM_ONE_2SG.
    relation!(GEN_SG, [POSSESSIVE_NOM_ONE_2SG], [("~", "~"), ("~", "~In"), ("~", "~in"), ("~", "~ın")], rules {
        "" => [0 4852, 1 3300, 3 5, 2 2],
        "an" => [1 1200, 2 1],
        "en" => [1 803],
        "in" => [0 1948, 1 515],
        "obin" => [1 7],
        "cin" => [1 138, 0 28],
        "idin" => [0 31, 1 1],
        "afin" => [1 6],
        "ifin" => [0 22],
        "gin" => [0 17, 1 14],
        "lgin" => [1 6],
        "ngin" => [0 15, 1 1],
        "ahin" => [1 4],
        "jin" => [1 26, 0 3],
        "kin" => [0 23, 1 20],
        "ilin" => [0 56, 1 4],
        "olin" => [1 4],
        "min" => [0 162, 1 21],
        "amin" => [1 4],
        "imin" => [0 80, 1 1],
        "omin" => [1 3],
        "rmin" => [1 3],
        "nin" => [0 189, 1 25],
        "anin" => [1 5, 0 1],
        "inin" => [0 70, 1 1],
        "nnin" => [1 3],
        "onin" => [1 6],
        "pin" => [1 9, 0 8],
        "irin" => [0 52, 1 2],
        "orin" => [1 4],
        "asin" => [1 6],
        "isin" => [0 30],
        "tin" => [0 354, 1 36],
        "patin" => [1 3],
        "etin" => [0 261, 1 3],
        "ltin" => [1 8, 0 1],
        "ntin" => [1 14, 0 5],
        "rtin" => [1 5, 0 2],
        "eyin" => [0 18],
        "azin" => [1 6],
        "izin" => [0 32, 1 1],
        "çin" => [1 66, 0 6],
        "için" => [0 3],
        "ğin" => [0 436, 1 1],
        "şin" => [0 64, 1 6],
        "on" => [1 80, 3 1],
        "rn" => [1 4],
        "un" => [0 769, 1 159, 3 2],
        "cun" => [1 63, 0 14],
        "kun" => [1 7, 0 6],
        "mun" => [0 89, 1 3],
        "amun" => [1 2],
        "nun" => [0 186, 1 2],
        "untun" => [1 5, 3 1],
        "ozun" => [0 32],
        "çun" => [1 14, 0 2],
        "ğun" => [0 148, 1 3],
        "zn" => [1 4],
        "ân" => [1 4],
        "ün" => [0 326, 1 92],
        "cün" => [1 23, 0 4],
        "gün" => [1 6],
        "ülün" => [0 22],
        "ünün" => [0 19],
        "rün" => [0 82, 1 9],
        "görün" => [1 4],
        "üsün" => [0 17],
        "tün" => [1 19, 0 13],
        "ntün" => [1 10],
        "çün" => [1 11, 0 2],
        "ğün" => [0 39, 1 1],
        "şün" => [0 15],
        "ın" => [0 1809, 1 425],
        "bın" => [0 56, 1 1],
        "cın" => [1 204, 0 49],
        "acın" => [1 58, 0 33],
        "rıcın" => [1 28],
        "dın" => [0 62, 1 4],
        "fın" => [0 33],
        "gın" => [1 8, 0 1],
        "hın" => [0 33],
        "jın" => [0 23],
        "mın" => [0 130],
        "nın" => [0 275, 1 4],
        "rın" => [0 169, 1 13],
        "sın" => [0 69, 1 4],
        "tın" => [0 138, 1 59],
        "atın" => [0 103, 1 2],
        "ltın" => [1 11, 0 3],
        "ntın" => [1 31, 0 4],
        "rtın" => [1 14, 0 6],
        "ıtın" => [0 12],
        "zın" => [0 77, 1 4],
        "çın" => [1 60, 0 4],
        "ğın" => [0 445, 1 11],
        "ığın" => [0 267],
        "şın" => [0 89, 1 3],
    } listed {
        0 => [
            "haccın",
        ],
    }, true, None),
    // GEN_PL, from NOM_PL.
    relation!(GEN_PL, [NOM_PL], [("~", "~In")], rules {
        "" => [0 10159],
    } listed {}, true, None),
    // POSSESSIVE_NOM_ONE_1SG, from NOM_SG.
    relation!(POSSESSIVE_NOM_ONE_1SG, [NOM_SG], [("~If", "~fIm"), ("~Ih", "~hIm"), ("~Ik", "~kIm"), ("~Il", "~lIm"), ("~Im", "~mIm"), ("~In", "~nIm"), ("~Ip", "~bIm"), ("~Ir", "~rIm"), ("~Is", "~sIm"), ("~It", "~tIm"), ("~Iv", "~vIm"), ("~Iz", "~zIm"), ("~il", "~lim"), ("~im", "~mim"), ("~is", "~sim"), ("~it", "~dim"), ("~iz", "~zim"), ("~g", "~ğIm"), ("~k", "~gIm"), ("~k", "~ğIm"), ("~p", "~bIm"), ("~t", "~dIm"), ("~t", "~ddIm"), ("~ç", "~cIm"), ("~", "~Im"), ("~", "~im"), ("~", "~kIm"), ("~", "~m"), ("~", "~sIm"), ("~", "~yIm"), ("~", "~üm"), ("~", "~ım")], rules {
        "" => [27 3307, 24 3222, 19 1026, 21 140, 20 108, 23 93, 25 71, 7 25, 30 20, 17 13, 4 10, 5 10, 18 9, 3 8, 0 6, 11 6, 31 5, 1 4, 6 4, 12 4, 14 4, 2 3, 13 3, 15 3, 29 3, 8 2, 9 2, 10 2, 16 2, 22 2, 26 2, 28 2],
        "a" => [27 1201, 24 13, 29 1],
        "arga" => [24 2, 27 2],
        "hana" => [24 2, 27 2],
        "d" => [24 10],
        "e" => [27 803, 24 4, 31 2],
        "f" => [24 69, 0 6],
        "af" => [24 25],
        "g" => [24 15, 17 13, 25 1, 27 1],
        "ng" => [24 8],
        "h" => [24 55, 1 4],
        "i" => [27 515, 24 3],
        "j" => [24 27],
        "k" => [19 1026, 24 64, 18 9, 25 5, 2 3, 26 2],
        "ek" => [19 107, 24 2],
        "ik" => [19 322, 24 8],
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
        "l" => [24 226, 25 40, 30 19, 3 8, 12 4, 27 2],
        "al" => [24 42, 25 38, 27 1],
        "el" => [24 49],
        "il" => [24 56, 12 4, 3 3, 27 1],
        "ol" => [24 15, 30 15],
        "ül" => [24 21, 3 1],
        "ıl" => [24 19, 3 3],
        "m" => [24 390, 4 10, 13 3, 27 1],
        "am" => [24 62],
        "im" => [24 80, 4 5, 13 3],
        "sim" => [4 3, 24 3],
        "um" => [24 74],
        "sım" => [4 3, 24 3],
        "n" => [24 662, 5 10, 27 4, 25 1, 31 1],
        "ın" => [24 27, 5 3],
        "o" => [27 81, 24 1],
        "p" => [20 108, 24 25, 6 4],
        "ap" => [20 44, 24 5],
        "op" => [20 8, 24 7],
        "urp" => [24 3],
        "yıp" => [6 2],
        "r" => [24 472, 7 25, 27 4, 30 1, 31 1],
        "ar" => [24 115],
        "ir" => [24 52, 7 13, 27 2],
        "hir" => [7 6, 24 3],
        "ör" => [24 50],
        "ür" => [24 24, 7 6],
        "s" => [24 181, 14 4, 8 2, 27 2, 28 2, 25 1],
        "t" => [24 520, 21 140, 25 23, 15 3, 27 3, 9 2, 22 2],
        "at" => [24 103, 21 41, 25 22],
        "aat" => [24 5, 25 5],
        "et" => [24 261, 21 13, 22 2, 27 1],
        "it" => [24 32, 21 31, 15 3, 9 1, 27 1],
        "rt" => [24 13, 21 11],
        "ut" => [21 12, 24 11],
        "üt" => [21 8, 24 7],
        "ğıt" => [21 4],
        "u" => [27 161, 29 2, 24 1],
        "su" => [27 2, 29 2],
        "v" => [24 19, 10 2],
        "y" => [24 54],
        "z" => [24 191, 11 6, 27 4, 16 2],
        "ciz" => [16 2, 24 2],
        "niz" => [11 2, 24 1],
        "â" => [27 4],
        "ç" => [23 93, 24 14],
        "nç" => [23 16],
        "ü" => [27 92],
        "ğ" => [24 15],
        "ı" => [27 425, 24 2],
        "ş" => [24 186, 27 2, 31 1],
    } listed {
        25 => [
            "belagat", "biat", "cemaat", "cerahat", "dikkat", "feragat", "helak", "hilkat", "hâk",
            "idrak", "imsak", "iştirak", "kabahat", "kanaat", "kıraat", "liyakat", "lügat",
            "menfaat", "nasihat", "podcast", "refakat", "saat", "sadakat", "seyahat", "sürat",
            "sıhhat", "takat", "vals", "şefkat",
        ],
    }, true, None),
    // POSSESSIVE_NOM_ONE_2SG, from POSSESSIVE_NOM_ONE_1SG.
    relation!(POSSESSIVE_NOM_ONE_2SG, [POSSESSIVE_NOM_ONE_1SG], [("~m", "~n")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_NOM_ONE_3SG, from ACC_SG.
    relation!(POSSESSIVE_NOM_ONE_3SG, [ACC_SG], [("~yI", "~sI"), ("~yi", "~si"), ("~yı", "~sı"), ("~", "~")], rules {
        "" => [3 4852, 0 3300, 2 5, 1 2],
        "bi" => [3 40],
        "ci" => [3 28],
        "di" => [3 59],
        "fi" => [3 31],
        "gi" => [3 17],
        "hi" => [3 20],
        "ki" => [3 23],
        "li" => [3 155],
        "mi" => [3 162],
        "ni" => [3 189],
        "pi" => [3 8],
        "ri" => [3 192],
        "si" => [3 68],
        "ti" => [3 354],
        "vi" => [3 14],
        "yi" => [0 1327, 3 19, 1 2],
        "üzeyi" => [3 2],
        "iyi" => [0 515],
        "zi" => [3 52],
        "çi" => [3 6],
        "ği" => [3 436],
        "şi" => [3 64],
        "u" => [3 769, 0 243],
        "bu" => [3 17],
        "cu" => [3 14],
        "du" => [3 25],
        "lu" => [3 36],
        "mu" => [3 89],
        "nu" => [3 186],
        "pu" => [3 10],
        "ru" => [3 59],
        "su" => [3 31],
        "tu" => [3 41],
        "yu" => [0 243, 3 10],
        "zu" => [3 55],
        "ğu" => [3 148],
        "şu" => [3 20],
        "ü" => [3 326, 0 93],
        "dü" => [3 11],
        "lü" => [3 46],
        "mü" => [3 24],
        "nü" => [3 24],
        "rü" => [3 82],
        "sü" => [3 22],
        "tü" => [3 13],
        "yü" => [0 93, 3 3],
        "zü" => [3 16],
        "ğü" => [3 39],
        "şü" => [3 15],
        "ı" => [3 1809, 0 1637, 2 5],
        "aı" => [3 13],
        "bı" => [3 56],
        "cı" => [3 49],
        "dı" => [3 62],
        "fı" => [3 33],
        "hı" => [3 33],
        "jı" => [3 23],
        "kı" => [3 35],
        "lı" => [3 65],
        "mı" => [3 130],
        "nı" => [3 275],
        "pı" => [3 6],
        "rı" => [3 169],
        "sı" => [3 69],
        "tı" => [3 138],
        "vı" => [3 6],
        "yı" => [0 1637, 3 26, 2 5],
        "ayı" => [0 1200, 3 26],
        "mayı" => [0 634, 3 1],
        "uyı" => [2 2],
        "ıyı" => [0 425],
        "zı" => [3 77],
        "ğı" => [3 445],
        "şı" => [3 89],
    } listed {
        1 => [
            "kolanyi", "selikayi",
        ],
        2 => [
            "bufaloyı", "deyyusyı", "serpantinyı",
        ],
        3 => [
            "aksuyu", "olmayı", "suyu",
        ],
    }, true, None),
    // POSSESSIVE_NOM_ONE_1PL, from POSSESSIVE_NOM_ONE_1SG.
    relation!(POSSESSIVE_NOM_ONE_1PL, [POSSESSIVE_NOM_ONE_1SG], [("~", "~Iz"), ("~", "~iz"), ("~", "~ız")], rules {
        "" => [0 8156, 2 5, 1 2],
        "im" => [0 2463],
    } listed {}, true, None),
    // POSSESSIVE_NOM_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_NOM_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIz"), ("~m~", "~n~")], rules {
        "" => [0 8156, 1 7],
        "umız" => [1 2],
    } listed {}, true, None),
    // POSSESSIVE_NOM_ONE_3PL, from ACC_PL.
    relation!(POSSESSIVE_NOM_ONE_3PL, [ACC_PL], [], none, true, None),
    // POSSESSIVE_NOM_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_NOM_MANY_1SG, [NOM_PL], [("~", "~Im")], rules {
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_NOM_MANY_2SG, from GEN_PL.
    relation!(POSSESSIVE_NOM_MANY_2SG, [GEN_PL], [], none, true, None),
    // POSSESSIVE_NOM_MANY_3SG, from ACC_PL.
    relation!(POSSESSIVE_NOM_MANY_3SG, [ACC_PL], [], none, true, None),
    // POSSESSIVE_NOM_MANY_1PL, from NOM_PL.
    relation!(POSSESSIVE_NOM_MANY_1PL, [NOM_PL], [("~", "~ImIz")], rules {
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_NOM_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_NOM_MANY_2PL, [NOM_PL], [("~", "~InIz")], rules {
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_NOM_MANY_3PL, from ACC_PL.
    relation!(POSSESSIVE_NOM_MANY_3PL, [ACC_PL], [], none, true, None),
    // POSSESSIVE_ACC_ONE_1SG, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ACC_ONE_1SG, [POSSESSIVE_NOM_ONE_1PL], [("~z", "~")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_2SG, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ACC_ONE_2SG, [POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nI"), ("~miz", "~ni"), ("~mız", "~nı")], rules {
        "" => [0 8156, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_3SG, from POSSESSIVE_NOM_ONE_3SG.
    relation!(POSSESSIVE_ACC_ONE_3SG, [POSSESSIVE_NOM_ONE_3SG], [("~", "~nI")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ACC_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~I")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ACC_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzI"), ("~miz", "~nizI"), ("~mız", "~nızI")], rules {
        "" => [0 8156, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // POSSESSIVE_ACC_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_ACC_ONE_3PL, [NOM_PL], [("~", "~InI")], rules {
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_ACC_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_ACC_MANY_1SG, [NOM_PL], [("~", "~ImI")], rules {
        "" => [0 8039],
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
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_ACC_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_ACC_MANY_2PL, [NOM_PL], [("~", "~InIzI")], rules {
        "" => [0 8039],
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
        "" => [0 8160, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_2SG, from POSSESSIVE_DAT_ONE_1SG.
    relation!(POSSESSIVE_DAT_ONE_2SG, [POSSESSIVE_DAT_ONE_1SG], [("~mA", "~nA"), ("~me", "~ne")], rules {
        "" => [0 8160, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_3SG, from POSSESSIVE_NOM_ONE_3SG.
    relation!(POSSESSIVE_DAT_ONE_3SG, [POSSESSIVE_NOM_ONE_3SG], [("~", "~nA")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_DAT_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~A")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_DAT_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzA"), ("~miz", "~nizA"), ("~mız", "~nızA")], rules {
        "" => [0 8156, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // POSSESSIVE_DAT_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_DAT_ONE_3PL, [NOM_PL], [("~", "~InA")], rules {
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_DAT_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_DAT_MANY_1SG, [NOM_PL], [("~", "~ImA")], rules {
        "" => [0 8039],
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
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_DAT_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_DAT_MANY_2PL, [NOM_PL], [("~", "~InIzA")], rules {
        "" => [0 8039],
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
        "" => [0 4467, 1 3696],
        "a" => [0 4467],
        "e" => [1 3696],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_2SG, from POSSESSIVE_DAT_ONE_1SG.
    relation!(POSSESSIVE_LOC_ONE_2SG, [POSSESSIVE_DAT_ONE_1SG], [("~mA", "~ndA"), ("~me", "~nde")], rules {
        "" => [0 8160, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_3SG, from POSSESSIVE_DAT_ONE_3SG.
    relation!(POSSESSIVE_LOC_ONE_3SG, [POSSESSIVE_DAT_ONE_3SG], [("~a", "~dA"), ("~e", "~dA")], rules {
        "" => [0 4467, 1 3696],
        "a" => [0 4467],
        "e" => [1 3696],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_LOC_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~dA")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_LOC_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzdA"), ("~miz", "~nizdA"), ("~mız", "~nızdA")], rules {
        "" => [0 8156, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // POSSESSIVE_LOC_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_LOC_ONE_3PL, [NOM_PL], [("~", "~IndA")], rules {
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_LOC_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_LOC_MANY_1SG, [NOM_PL], [("~", "~ImdA")], rules {
        "" => [0 8039],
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
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_LOC_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_LOC_MANY_2PL, [NOM_PL], [("~", "~InIzdA")], rules {
        "" => [0 8039],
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
        "" => [0 4467, 1 3696],
        "a" => [0 4467],
        "e" => [1 3696],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_2SG, from POSSESSIVE_DAT_ONE_1SG.
    relation!(POSSESSIVE_ABL_ONE_2SG, [POSSESSIVE_DAT_ONE_1SG], [("~mA", "~ndAn"), ("~me", "~nden")], rules {
        "" => [0 8160, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_3SG, from POSSESSIVE_DAT_ONE_3SG.
    relation!(POSSESSIVE_ABL_ONE_3SG, [POSSESSIVE_DAT_ONE_3SG], [("~a", "~dAn"), ("~e", "~dAn")], rules {
        "" => [0 4467, 1 3696],
        "a" => [0 4467],
        "e" => [1 3696],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ABL_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~dAn")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_ABL_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzdAn"), ("~miz", "~nizdAn"), ("~mız", "~nızdAn")], rules {
        "" => [0 8156, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // POSSESSIVE_ABL_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_ABL_ONE_3PL, [NOM_PL], [("~", "~IndAn")], rules {
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_ABL_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_ABL_MANY_1SG, [NOM_PL], [("~", "~ImdAn")], rules {
        "" => [0 8039],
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
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_ABL_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_ABL_MANY_2PL, [NOM_PL], [("~", "~InIzdAn")], rules {
        "" => [0 8039],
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
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_2SG, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_GEN_ONE_2SG, [POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIn"), ("~m~z", "~n~n")], rules {
        "" => [0 8156, 1 7],
        "umız" => [1 2],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_3SG, from POSSESSIVE_ACC_ONE_3SG.
    relation!(POSSESSIVE_GEN_ONE_3SG, [POSSESSIVE_ACC_ONE_3SG], [("~", "~n")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_1PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_GEN_ONE_1PL, [POSSESSIVE_NOM_ONE_1PL], [("~", "~In")], rules {
        "" => [0 8163],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_2PL, from POSSESSIVE_NOM_ONE_1PL.
    relation!(POSSESSIVE_GEN_ONE_2PL, [POSSESSIVE_NOM_ONE_1PL], [("~mIz", "~nIzIn"), ("~miz", "~nizIn"), ("~mız", "~nızIn")], rules {
        "" => [0 8156, 2 5, 1 2],
        "umız" => [2 2],
    } listed {}, true, None),
    // POSSESSIVE_GEN_ONE_3PL, from NOM_PL.
    relation!(POSSESSIVE_GEN_ONE_3PL, [NOM_PL], [("~", "~InIn")], rules {
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_GEN_MANY_1SG, from NOM_PL.
    relation!(POSSESSIVE_GEN_MANY_1SG, [NOM_PL], [("~", "~ImIn")], rules {
        "" => [0 8039],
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
        "" => [0 8039],
    } listed {}, true, None),
    // POSSESSIVE_GEN_MANY_2PL, from NOM_PL.
    relation!(POSSESSIVE_GEN_MANY_2PL, [NOM_PL], [("~", "~InIzIn")], rules {
        "" => [0 8039],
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
