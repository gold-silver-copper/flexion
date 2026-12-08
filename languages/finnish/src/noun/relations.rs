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
pub(super) static RELATIONS: [Relation<'static>; 167] = [
    // NOM_PL, from NOM_SG.
    relation!(NOM_PL, [NOM_SG], [], none, false, None),
    // GEN_SG, from NOM_PL.
    relation!(GEN_SG, [NOM_PL], [("~t", "~n")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // GEN_PL, from NOM_SG.
    relation!(GEN_PL, [NOM_SG], [], none, false, None),
    // PAR_SG, from NOM_SG.
    relation!(PAR_SG, [NOM_SG], [("~nen", "~stA"), ("~nen", "~stÄ"), ("~nen", "~stä"), ("~psi", "~stA"), ("~mi", "~ntA"), ("~si", "~ttA"), ("~si", "~ttÄ"), ("~si", "~ttä"), ("~i", "~eA"), ("~i", "~eÄ"), ("~i", "~tA"), ("~i", "~tÄ"), ("~i", "~tä"), ("~s", "~ttA"), ("~", "~A"), ("~", "~a"), ("~", "~iA"), ("~", "~iä"), ("~", "~tA"), ("~", "~ta"), ("~", "~ttA"), ("~", "~ttÄ"), ("~", "~tÄ"), ("~", "~Ä"), ("~", "~ä")], rules {
        "" => [14 3512, 18 878, 0 728, 20 303, 13 193, 8 91, 11 63, 6 36, 16 36, 21 24, 22 14, 23 14, 9 11, 4 8, 10 5, 15 5, 19 4, 1 3, 3 3, 5 3, 12 3, 24 3, 2 2, 7 2, 17 2],
        "a" => [14 1186, 18 9],
        "aa" => [18 9],
        "e" => [20 303, 21 24, 14 16, 18 7, 19 4, 22 1],
        "ee" => [18 6, 19 3, 22 1],
        "kke" => [14 2],
        "le" => [20 18, 14 4],
        "re" => [20 21],
        "sse" => [14 2],
        "te" => [20 66, 21 12],
        "iste" => [21 9, 20 8],
        "ue" => [20 23],
        "g" => [16 3],
        "i" => [14 1019, 8 91, 11 63, 6 36, 23 14, 9 11, 4 8, 18 7, 10 5, 3 3, 5 3, 12 3, 24 3, 7 2, 15 2],
        "ai" => [18 3],
        "di" => [14 16],
        "gi" => [14 14],
        "ohi" => [11 3],
        "ki" => [14 111, 8 34, 23 5, 9 1],
        "kki" => [14 88, 23 5],
        "erkki" => [14 6, 23 4],
        "lki" => [8 4],
        "rki" => [8 5],
        "tki" => [8 7, 9 1],
        "äki" => [8 6],
        "li" => [14 127, 11 24, 10 2, 23 2, 24 1],
        "ali" => [14 30],
        "ieli" => [11 5],
        "peli" => [14 4, 23 2],
        "lli" => [14 27],
        "oli" => [11 14, 14 10],
        "uoli" => [11 14, 14 1],
        "uuli" => [11 4, 14 1],
        "mi" => [14 46, 4 8, 8 8, 9 1, 23 1, 24 1],
        "imi" => [4 4, 8 3, 9 1, 14 1],
        "ni" => [14 80, 11 17, 8 1, 10 1],
        "ani" => [14 22],
        "eni" => [11 8, 14 7],
        "ieni" => [11 8],
        "uoni" => [11 4],
        "oi" => [18 2],
        "pi" => [14 46, 8 13],
        "ppi" => [14 43, 8 2],
        "ri" => [14 217, 11 14, 12 3, 23 3, 15 2, 10 1],
        "eri" => [14 54, 23 2],
        "iri" => [14 6, 12 3, 10 1, 11 1],
        "uori" => [11 3, 14 2],
        "uuri" => [14 8, 11 6],
        "juuri" => [11 6],
        "yri" => [14 2, 15 2],
        "si" => [14 92, 6 36, 11 5, 3 3, 5 3, 8 3, 7 2, 23 1, 24 1],
        "esi" => [6 9, 14 2],
        "ksi" => [14 7, 8 2],
        "nsi" => [6 8, 14 1],
        "psi" => [3 3, 14 3, 8 1],
        "rsi" => [6 6, 5 2, 7 2, 14 1],
        "ssi" => [14 50, 23 1],
        "usi" => [6 7, 11 5, 14 1],
        "ti" => [14 221, 8 10, 9 4, 23 2],
        "hti" => [8 10, 14 10, 9 4],
        "ähti" => [8 8],
        "tti" => [14 124, 23 2],
        "vi" => [14 36, 8 21, 9 5],
        "iivi" => [14 11],
        "kivi" => [8 5, 9 3],
        "k" => [16 3, 17 1],
        "l" => [18 10, 16 2],
        "m" => [16 4],
        "n" => [0 728, 18 128, 16 9, 1 3, 2 2, 22 2],
        "en" => [0 728, 18 9, 1 3, 16 3, 2 2],
        "gen" => [16 2],
        "men" => [18 4],
        "nen" => [0 728, 1 3, 2 2],
        "sen" => [18 2],
        "ven" => [18 2],
        "in" => [18 114, 22 2],
        "on" => [16 5, 18 1],
        "o" => [14 507, 18 89],
        "ho" => [14 20],
        "io" => [18 84],
        "ko" => [14 116],
        "lo" => [14 59],
        "mo" => [14 23],
        "no" => [14 27],
        "ro" => [14 23],
        "so" => [14 20],
        "to" => [14 171],
        "p" => [16 3],
        "r" => [18 13, 16 6],
        "s" => [18 544, 13 193, 22 11, 16 2],
        "as" => [18 61],
        "es" => [18 16, 22 11, 16 1],
        "is" => [18 20],
        "os" => [18 41],
        "us" => [18 294, 13 137],
        "aus" => [18 76, 13 10],
        "eus" => [13 23, 18 1],
        "lus" => [18 12],
        "mus" => [18 17],
        "nus" => [18 22],
        "tus" => [18 137],
        "uus" => [13 95],
        "ys" => [18 94, 13 56],
        "eys" => [13 13],
        "nys" => [18 9],
        "tys" => [18 64],
        "yys" => [13 42],
        "äys" => [18 10],
        "äs" => [18 9],
        "ös" => [18 9],
        "t" => [18 5, 16 2],
        "u" => [14 354, 18 22],
        "ku" => [14 87],
        "lu" => [14 64],
        "pu" => [14 37],
        "su" => [14 41],
        "tu" => [14 51],
        "uu" => [18 21],
        "y" => [14 93, 18 5, 15 3],
        "yy" => [18 5],
        "ä" => [14 265, 18 11],
        "jä" => [14 60],
        "ää" => [18 11],
        "ö" => [14 72, 18 27],
        "iö" => [18 17],
        "kö" => [14 16],
        "tö" => [14 36],
        "yö" => [18 9],
    } listed {}, false, None),
    // PAR_PL, from NOM_SG.
    relation!(PAR_PL, [NOM_SG], [], none, false, None),
    // INE_SG, from NOM_PL.
    relation!(INE_SG, [NOM_PL], [("~t", "~ssA"), ("~t", "~ssa"), ("~t", "~ssÄ"), ("~t", "~ssä")], rules {
        "" => [0 5841, 2 83, 1 6, 3 5],
        "at" => [0 1254],
        "et" => [0 2075, 2 70],
        "edet" => [0 5, 2 4],
        "hdet" => [0 10, 2 4],
        "udet" => [0 144],
        "eet" => [0 316, 2 25],
        "steet" => [0 27, 2 10],
        "pisteet" => [2 9, 0 3],
        "het" => [0 11, 2 11],
        "enet" => [0 13, 2 5],
        "iret" => [2 3, 0 2],
        "set" => [0 1206, 2 5],
        "rkit" => [0 16, 2 4],
        "yrit" => [0 2, 1 2],
        "ot" => [0 594],
        "ut" => [0 374],
        "yt" => [0 98, 1 3],
        "ät" => [0 287],
    } listed {}, true, None),
    // INE_PL, from ALL_PL.
    relation!(INE_PL, [ALL_PL], [("~lle", "~ssA"), ("~lle", "~ssa"), ("~lle", "~ssÄ"), ("~lle", "~ssä")], rules {
        "" => [0 5867, 2 89, 3 16, 1 7],
        "dille" => [0 41, 2 5],
        "eille" => [0 1401, 2 43, 1 3],
        "yreille" => [0 2, 1 2],
        "steille" => [0 53, 2 10],
        "hille" => [0 18, 2 14],
        "lmille" => [0 36, 3 4],
        "nille" => [0 69, 2 6],
        "ienille" => [2 5, 0 3],
        "oille" => [0 1352],
        "irille" => [0 7, 3 3],
        "sille" => [0 1469, 2 9, 3 4],
        "esille" => [0 7, 2 6],
        "ksille" => [0 664],
        "irsille" => [0 2, 3 2],
        "uille" => [0 383],
        "iville" => [0 17, 3 3, 2 1],
        "yille" => [0 98, 1 3],
    } listed {}, true, None),
    // ELA_SG, from INE_SG.
    relation!(ELA_SG, [INE_SG], [("~sA", "~tA"), ("~sa", "~ta"), ("~sÄ", "~tÄ"), ("~sä", "~tä")], rules {
        "" => [0 5851, 2 83, 1 6, 3 5],
        "a" => [0 4472, 1 6],
        "yrissa" => [1 2],
        "yssa" => [1 3],
        "ä" => [0 1379, 2 83, 3 5],
        "essä" => [0 626, 2 70],
        "ydessä" => [0 57],
        "steessä" => [2 10, 0 8],
        "hessä" => [2 11, 0 8],
        "sessä" => [0 321, 2 5],
        "yssä" => [0 98],
        "ässä" => [0 287],
        "össä" => [0 99],
    } listed {}, true, None),
    // ELA_PL, from INE_PL.
    relation!(ELA_PL, [INE_PL], [("~sA", "~tA"), ("~sa", "~ta"), ("~sÄ", "~tÄ"), ("~sä", "~tä")], rules {
        "" => [0 5867, 2 89, 3 16, 1 7],
        "a" => [0 4493, 1 7],
        "yreissa" => [1 2],
        "yissa" => [1 3],
        "ä" => [0 1374, 2 89, 3 16],
        "ehdissä" => [2 4, 0 1],
        "eissä" => [0 389, 2 43],
        "steissä" => [0 16, 2 10],
        "hissä" => [2 14, 0 12],
        "lmissä" => [0 14, 3 4],
        "ienissä" => [2 5, 0 3],
        "irissä" => [3 3, 0 2],
        "sissä" => [0 407, 2 9, 3 4],
        "esissä" => [0 7, 2 6],
        "ksissä" => [0 173],
        "kivissä" => [0 5, 3 3],
        "yissä" => [0 98],
        "öissä" => [0 147],
    } listed {}, true, None),
    // ILL_SG, from NOM_SG.
    relation!(ILL_SG, [NOM_SG], [("~IAs", "~pAAseVn"), ("~din", "~timeVn"), ("~gas", "~kaaseen"), ("~jin", "~kimeVn"), ("~nen", "~seVn"), ("~ner", "~terVVsVVn"), ("~nin", "~timeVn"), ("~rAs", "~tAAseVn"), ("~vAs", "~pAAseVn"), ("~Ar", "~tAreVn"), ("~As", "~kAAseVn"), ("~Ie", "~peVsVVn"), ("~in", "~timeVn"), ("~je", "~keVsVVn"), ("~le", "~teVsVVn"), ("~ne", "~teVsVVn"), ("~re", "~teVsVVn"), ("~si", "~teVn"), ("~ve", "~peVsVVn"), ("~yt", "~eVsVVn"), ("~Äs", "~pÄVseVn"), ("~ön", "~tömään"), ("~e", "~keVsVVn"), ("~e", "~peVsVVn"), ("~e", "~teVsVVn"), ("~i", "~eVn"), ("~n", "~meVn"), ("~s", "~VseVn"), ("~s", "~hVVn"), ("~s", "~iseen"), ("~s", "~kseVn"), ("~s", "~teVn"), ("~t", "~eVn"), ("~", "~VVn"), ("~", "~Vn"), ("~", "~VsVVn"), ("~", "~eVsVVn"), ("~", "~hVn"), ("~", "~iIn"), ("~", "~in"), ("~", "~seVn")], rules {
        "" => [34 2599, 39 1038, 4 733, 30 465, 35 199, 31 193, 25 185, 37 72, 26 64, 22 47, 17 41, 24 41, 38 38, 12 36, 27 31, 28 17, 15 15, 10 13, 33 11, 9 8, 1 7, 2 7, 16 7, 18 7, 36 6, 6 5, 7 5, 40 5, 13 4, 29 4, 0 3, 5 3, 14 3, 20 3, 3 2, 8 2, 11 2, 19 2, 21 2, 23 2, 32 2],
        "a" => [34 1185, 37 8, 40 1],
        "aa" => [37 8, 40 1],
        "e" => [35 199, 22 47, 24 41, 34 16, 15 15, 37 11, 16 7, 18 7, 13 4, 14 3, 11 2, 23 2],
        "de" => [35 32],
        "ee" => [37 10],
        "he" => [35 13, 22 1],
        "je" => [35 6, 13 4],
        "ke" => [22 39, 34 2, 35 2],
        "kke" => [34 2],
        "le" => [35 15, 34 4, 14 3],
        "lle" => [14 3, 34 2],
        "me" => [35 8, 11 2, 34 1],
        "ne" => [35 32, 15 15, 34 2],
        "ine" => [35 20],
        "nne" => [15 15, 34 1],
        "oe" => [22 3],
        "pe" => [23 2],
        "re" => [35 14, 16 7],
        "rre" => [16 7],
        "se" => [35 10, 34 2],
        "te" => [24 41, 35 37],
        "ate" => [24 7],
        "ite" => [24 22],
        "ste" => [35 37],
        "ue" => [35 23],
        "ve" => [18 7, 35 4],
        "g" => [38 3],
        "h" => [38 2],
        "i" => [39 1038, 25 185, 17 41, 37 7],
        "ai" => [37 3],
        "di" => [39 16],
        "gi" => [39 14],
        "hi" => [25 5, 39 4],
        "ki" => [39 116, 25 35],
        "kki" => [39 93],
        "lki" => [25 4],
        "rki" => [25 5],
        "tki" => [25 8],
        "äki" => [25 6],
        "li" => [39 130, 25 26],
        "ali" => [39 30],
        "ieli" => [25 5],
        "lli" => [39 27],
        "oli" => [25 14, 39 10],
        "uoli" => [25 14, 39 1],
        "uuli" => [25 4, 39 1],
        "mi" => [39 48, 25 17],
        "imi" => [25 8, 39 1],
        "ni" => [39 80, 25 19],
        "ani" => [39 22],
        "eni" => [25 8, 39 7],
        "ieni" => [25 8],
        "uoni" => [25 4],
        "oi" => [37 2],
        "pi" => [39 46, 25 13],
        "ppi" => [39 43, 25 2],
        "ri" => [39 222, 25 19],
        "iri" => [39 6, 25 5],
        "uuri" => [39 8, 25 6],
        "juuri" => [25 6],
        "si" => [39 94, 17 41, 25 11],
        "esi" => [17 9, 39 2],
        "nsi" => [17 8, 39 1],
        "psi" => [25 4, 39 3],
        "rsi" => [17 10, 39 1],
        "ssi" => [39 51],
        "usi" => [17 7, 25 5, 39 1],
        "ti" => [39 223, 25 14],
        "hti" => [25 14, 39 10],
        "ähti" => [25 8],
        "tti" => [39 126],
        "vi" => [39 36, 25 26],
        "iivi" => [39 11],
        "kivi" => [25 8],
        "k" => [38 4],
        "l" => [36 6, 33 2, 38 2],
        "m" => [38 4],
        "n" => [4 733, 26 64, 12 36, 33 9, 38 9, 1 7, 6 5, 3 2, 21 2],
        "en" => [4 733, 33 9, 38 3],
        "gen" => [38 2],
        "men" => [33 4],
        "nen" => [4 733],
        "sen" => [33 2],
        "ven" => [33 2],
        "in" => [26 62, 12 36, 1 7, 6 5, 3 2],
        "ain" => [26 15],
        "din" => [1 7],
        "jin" => [3 2],
        "nin" => [6 5, 26 1],
        "sin" => [26 10],
        "tin" => [12 36, 26 19],
        "itin" => [12 16],
        "stin" => [26 19],
        "äin" => [26 7],
        "on" => [38 5],
        "ön" => [21 2],
        "o" => [34 594, 37 2],
        "p" => [38 3],
        "r" => [9 8, 38 6, 5 3],
        "er" => [5 3, 38 2],
        "s" => [30 465, 31 193, 27 31, 28 17, 10 13, 2 7, 7 5, 29 4, 0 3, 20 3, 8 2, 38 2],
        "as" => [27 25, 10 12, 2 7, 7 5, 0 3, 20 3, 30 3, 8 1],
        "gas" => [2 7],
        "kas" => [10 11],
        "mas" => [0 3],
        "pas" => [20 3],
        "ras" => [7 5, 27 3, 10 1],
        "sas" => [27 6],
        "es" => [28 17, 30 8, 27 1, 38 1],
        "ies" => [28 17],
        "nes" => [30 5],
        "is" => [30 15, 29 4],
        "os" => [30 41],
        "us" => [30 294, 31 137],
        "aus" => [30 76, 31 10],
        "eus" => [31 23, 30 1],
        "lus" => [30 12],
        "mus" => [30 17],
        "nus" => [30 22],
        "tus" => [30 137],
        "uus" => [31 95],
        "ys" => [30 94, 31 56],
        "eys" => [31 13],
        "nys" => [30 9],
        "tys" => [30 64],
        "yys" => [31 42],
        "äys" => [30 10],
        "äs" => [27 5, 8 1, 10 1, 30 1],
        "ös" => [30 9],
        "t" => [19 2, 32 2, 38 2],
        "u" => [34 354, 37 18, 40 4],
        "ku" => [34 87],
        "lu" => [34 64],
        "pu" => [34 37],
        "su" => [34 41],
        "tu" => [34 51],
        "uu" => [37 17, 40 4],
        "y" => [34 96, 37 5],
        "yy" => [37 5],
        "ä" => [34 265, 37 11],
        "jä" => [34 60],
        "ää" => [37 11],
        "ö" => [34 89, 37 10],
        "tö" => [34 36],
        "yö" => [37 9],
    } listed {
        32 => [
            "airut", "olut",
        ],
    }, false, None),
    // ILL_PL, from ILL_SG.
    relation!(ILL_PL, [ILL_SG], [], none, false, None),
    // ADE_SG, from INE_SG.
    relation!(ADE_SG, [INE_SG], [("~ssA", "~llA"), ("~ss~", "~ll~"), ("~ssÄ", "~llÄ")], rules {
        "" => [0 5851, 2 83, 1 11],
        "a" => [0 4472, 1 6],
        "yrissa" => [1 2],
        "yssa" => [1 3],
        "ä" => [0 1379, 2 83, 1 5],
        "essä" => [0 626, 2 70],
        "ydessä" => [0 57],
        "steessä" => [2 10, 0 8],
        "hessä" => [2 11, 0 8],
        "sessä" => [0 321, 2 5],
        "yssä" => [0 98],
        "ässä" => [0 287],
        "össä" => [0 99],
    } listed {}, true, None),
    // ADE_PL, from INE_PL.
    relation!(ADE_PL, [INE_PL], [("~ssA", "~llA"), ("~ss~", "~ll~"), ("~ssÄ", "~llÄ")], rules {
        "" => [0 5867, 2 89, 1 23],
        "a" => [0 4493, 1 7],
        "yreissa" => [1 2],
        "yissa" => [1 3],
        "ä" => [0 1374, 2 89, 1 16],
        "ehdissä" => [2 4, 0 1],
        "eissä" => [0 389, 2 43],
        "steissä" => [0 16, 2 10],
        "hissä" => [2 14, 0 12],
        "lmissä" => [0 14, 1 4],
        "ienissä" => [2 5, 0 3],
        "irissä" => [1 3, 0 2],
        "sissä" => [0 407, 2 9, 1 4],
        "esissä" => [0 7, 2 6],
        "ksissä" => [0 173],
        "kivissä" => [0 5, 1 3],
        "yissä" => [0 98],
        "öissä" => [0 147],
    } listed {}, true, None),
    // ABL_SG, from INE_SG.
    relation!(ABL_SG, [INE_SG], [("~ssA", "~ltA"), ("~ss~", "~lt~"), ("~ssÄ", "~ltÄ")], rules {
        "" => [0 5851, 2 83, 1 11],
        "a" => [0 4472, 1 6],
        "yrissa" => [1 2],
        "yssa" => [1 3],
        "ä" => [0 1379, 2 83, 1 5],
        "essä" => [0 626, 2 70],
        "ydessä" => [0 57],
        "steessä" => [2 10, 0 8],
        "hessä" => [2 11, 0 8],
        "sessä" => [0 321, 2 5],
        "yssä" => [0 98],
        "ässä" => [0 287],
        "össä" => [0 99],
    } listed {}, true, None),
    // ABL_PL, from INE_PL.
    relation!(ABL_PL, [INE_PL], [("~ssA", "~ltA"), ("~ss~", "~lt~"), ("~ssÄ", "~ltÄ")], rules {
        "" => [0 5867, 2 89, 1 23],
        "a" => [0 4493, 1 7],
        "yreissa" => [1 2],
        "yissa" => [1 3],
        "ä" => [0 1374, 2 89, 1 16],
        "ehdissä" => [2 4, 0 1],
        "eissä" => [0 389, 2 43],
        "steissä" => [0 16, 2 10],
        "hissä" => [2 14, 0 12],
        "lmissä" => [0 14, 1 4],
        "ienissä" => [2 5, 0 3],
        "irissä" => [1 3, 0 2],
        "sissä" => [0 407, 2 9, 1 4],
        "esissä" => [0 7, 2 6],
        "ksissä" => [0 173],
        "kivissä" => [0 5, 1 3],
        "yissä" => [0 98],
        "öissä" => [0 147],
    } listed {}, true, None),
    // ALL_SG, from NOM_PL.
    relation!(ALL_SG, [NOM_PL], [("~t", "~lle")], rules {
        "" => [0 5934],
    } listed {}, true, None),
    // ALL_PL, from POSSESSIVE_COM_PL_1SG.
    relation!(ALL_PL, [POSSESSIVE_COM_PL_1SG], [], none, false, None),
    // ESS_SG, from PAR_SG.
    relation!(ESS_SG, [PAR_SG], [("~IAstA", "~pAAnA"), ("~IettA", "~peVnA"), ("~dettA", "~teVnA"), ("~dettÄ", "~teVnÄ"), ("~dinta", "~timena"), ("~dintä", "~timenä"), ("~gasta", "~kaana"), ("~jettA", "~keVnA"), ("~jinta", "~kimena"), ("~lettA", "~teVnA"), ("~nertA", "~terVnA"), ("~nettA", "~teVnA"), ("~ninta", "~timena"), ("~rAstA", "~tAAnA"), ("~rettA", "~teVnA"), ("~vAstA", "~pAAnA"), ("~vettA", "~peVnA"), ("~ArtA", "~tArenA"), ("~AstA", "~kAAnA"), ("~IntA", "~tVmenA"), ("~ettA", "~keVnA"), ("~ettA", "~peVnA"), ("~ettA", "~teVnA"), ("~ettÄ", "~keVnÄ"), ("~ettÄ", "~teVnÄ"), ("~inta", "~timena"), ("~intä", "~timenä"), ("~yttA", "~eVnA"), ("~ÄstÄ", "~pÄÄnÄ"), ("~öntä", "~tömänä"), ("~ntA", "~menA"), ("~stA", "~VnA"), ("~stA", "~ina"), ("~stA", "~ksenA"), ("~stA", "~psenA"), ("~stÄ", "~hVnÄ"), ("~ttA", "~enA"), ("~ttÄ", "~VnÄ"), ("~tA", "~enA"), ("~tA", "~nA"), ("~ta", "~nA"), ("~tä", "~enÄ"), ("~a", "~na"), ("~ä", "~nä")], rules {
        "" => [42 2895, 38 1034, 43 781, 33 465, 39 178, 36 151, 30 72, 20 45, 22 39, 31 31, 2 30, 25 21, 41 21, 37 18, 35 17, 11 15, 18 13, 26 9, 17 8, 6 7, 14 7, 16 7, 19 6, 13 5, 5 4, 7 4, 12 4, 32 4, 40 4, 0 3, 4 3, 9 3, 10 3, 28 3, 34 3, 1 2, 3 2, 8 2, 15 2, 21 2, 23 2, 24 2, 27 2, 29 2],
        "a" => [42 2895, 38 738, 33 350, 39 126, 36 111, 30 53, 20 26, 31 25, 22 23, 25 21, 2 19, 18 12, 11 10, 6 7, 17 6, 13 5, 12 4, 14 4, 16 4, 32 4, 40 4, 0 3, 4 3, 28 3, 34 3, 1 2, 7 2, 8 2, 10 2, 21 2, 9 1, 15 1],
        "aa" => [42 1187],
        "ea" => [42 53],
        "ia" => [42 791],
        "oa" => [42 507],
        "ta" => [38 738, 33 350, 39 126, 36 111, 30 53, 20 26, 31 25, 22 23, 25 21, 2 19, 18 12, 11 10, 6 7, 17 6, 13 5, 12 4, 14 4, 16 4, 32 4, 40 4, 0 3, 4 3, 28 3, 34 3, 1 2, 7 2, 8 2, 10 2, 21 2, 9 1, 15 1],
        "ata" => [39 9],
        "eta" => [40 4],
        "ita" => [39 5],
        "lta" => [38 24],
        "nta" => [30 53, 25 21, 38 11, 12 4, 4 3, 8 2],
        "enta" => [38 4],
        "inta" => [30 49, 25 21, 12 4, 4 3, 8 2],
        "ainta" => [30 16],
        "dinta" => [4 3],
        "jinta" => [8 2],
        "ninta" => [12 4, 30 1],
        "tinta" => [25 21, 30 15],
        "stinta" => [30 15],
        "ota" => [39 89],
        "rta" => [38 11, 17 6, 10 2],
        "tarta" => [17 6],
        "sta" => [38 530, 33 350, 31 25, 18 12, 6 7, 13 5, 32 4, 0 3, 28 3, 34 3, 15 1],
        "asta" => [31 25, 18 12, 6 7, 38 6, 13 5, 0 3, 28 3, 33 3, 34 3, 15 1],
        "gasta" => [6 7],
        "kasta" => [18 11, 38 3],
        "lasta" => [31 6, 34 3, 33 2],
        "masta" => [0 3],
        "pasta" => [28 3],
        "rasta" => [13 5, 31 3, 18 1],
        "sasta" => [31 6],
        "ista" => [38 495, 33 10, 32 4],
        "rista" => [32 2, 33 2],
        "sista" => [33 2],
        "osta" => [33 41, 38 18],
        "usta" => [33 294, 38 11],
        "pusta" => [38 3, 33 1],
        "tusta" => [33 137],
        "uusta" => [38 4],
        "tta" => [38 159, 36 111, 20 26, 22 23, 2 19, 11 10, 14 4, 16 4, 1 2, 7 2, 21 2, 9 1],
        "etta" => [36 109, 20 26, 22 23, 2 19, 11 10, 14 4, 16 4, 1 2, 7 2, 21 2, 9 1],
        "detta" => [2 19],
        "jetta" => [36 4, 7 2],
        "ketta" => [20 21, 36 2],
        "metta" => [1 2, 36 2],
        "netta" => [36 22, 11 10],
        "nnetta" => [11 10],
        "petta" => [21 2],
        "retta" => [36 9, 14 4],
        "setta" => [36 9],
        "tetta" => [22 23, 36 19],
        "itetta" => [22 10],
        "stetta" => [36 19],
        "uetta" => [36 23],
        "vetta" => [16 4, 36 4],
        "ntta" => [38 6],
        "rtta" => [38 6],
        "utta" => [38 144, 36 2],
        "uta" => [39 22],
        "ua" => [42 354],
        "ä" => [43 781, 38 296, 33 115, 39 52, 36 40, 41 21, 20 19, 30 19, 37 18, 35 17, 22 16, 2 11, 26 9, 19 6, 31 6, 11 5, 5 4, 14 3, 16 3, 3 2, 7 2, 9 2, 17 2, 23 2, 24 2, 27 2, 29 2, 10 1, 15 1, 18 1],
        "eä" => [43 66],
        "iä" => [43 285],
        "tä" => [38 296, 33 115, 39 52, 36 40, 41 21, 20 19, 30 19, 37 18, 35 17, 22 16, 2 11, 26 9, 19 6, 31 6, 11 5, 5 4, 14 3, 16 3, 3 2, 7 2, 9 2, 17 2, 23 2, 24 2, 27 2, 29 2, 10 1, 15 1, 18 1],
        "etä" => [39 7],
        "ltä" => [38 8, 41 2],
        "ntä" => [30 19, 38 11, 26 9, 19 6, 41 5, 5 4, 29 2],
        "entä" => [38 8, 41 5, 30 1],
        "intä" => [30 17, 26 9, 19 6, 5 4, 38 1],
        "dintä" => [5 4],
        "tintä" => [26 9, 19 6, 30 4],
        "öntä" => [29 2],
        "rtä" => [38 4, 41 3, 17 2, 10 1],
        "stä" => [38 203, 33 115, 35 17, 31 6, 41 5, 15 1, 18 1],
        "estä" => [35 17, 33 6, 31 1],
        "iestä" => [35 17],
        "istä" => [38 197, 33 5, 41 5],
        "ystä" => [33 94, 38 1],
        "ästä" => [31 5, 38 3, 15 1, 18 1, 33 1],
        "östä" => [33 9, 38 2],
        "ttä" => [38 69, 36 40, 20 19, 37 18, 22 16, 2 11, 41 6, 11 5, 14 3, 16 3, 3 2, 7 2, 9 2, 23 2, 24 2, 27 2],
        "että" => [36 40, 20 19, 37 18, 22 16, 2 11, 11 5, 38 5, 41 4, 14 3, 16 3, 3 2, 7 2, 9 2, 23 2, 24 2],
        "dettä" => [2 11, 3 2],
        "jettä" => [7 2, 37 2],
        "kettä" => [20 16, 23 2],
        "lettä" => [36 7, 9 2],
        "nettä" => [36 7, 11 5, 37 3],
        "rettä" => [36 5, 14 3],
        "tettä" => [22 16, 37 10, 36 8, 24 2],
        "itettä" => [22 10, 24 2],
        "stettä" => [37 10, 36 8],
        "vettä" => [41 4, 16 3, 38 3],
        "yttä" => [38 57, 27 2],
        "ytä" => [39 5],
        "ätä" => [39 11],
        "ötä" => [39 27],
        "yä" => [43 93],
        "ää" => [43 265],
        "öä" => [43 72],
    } listed {
        30 => [
            "lientä",
        ],
        36 => [
            "airutta", "olutta",
        ],
    }, true, None),
    // ESS_PL, from INE_PL.
    relation!(ESS_PL, [INE_PL], [], none, false, None),
    // TRA_SG, from POSSESSIVE_TRA_SG_1SG.
    relation!(TRA_SG, [POSSESSIVE_TRA_SG_1SG], [("~eni", "~i")], rules {
        "" => [0 5946],
    } listed {}, true, None),
    // TRA_PL, from ALL_PL.
    relation!(TRA_PL, [ALL_PL], [("~lle", "~ksI")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // ABE_SG, from INE_SG.
    relation!(ABE_SG, [INE_SG], [("~ssA", "~ttA"), ("~ss~", "~tt~"), ("~ssÄ", "~ttÄ")], rules {
        "" => [0 5851, 2 83, 1 11],
        "a" => [0 4472, 1 6],
        "yrissa" => [1 2],
        "yssa" => [1 3],
        "ä" => [0 1379, 2 83, 1 5],
        "essä" => [0 626, 2 70],
        "ydessä" => [0 57],
        "steessä" => [2 10, 0 8],
        "hessä" => [2 11, 0 8],
        "sessä" => [0 321, 2 5],
        "yssä" => [0 98],
        "ässä" => [0 287],
        "össä" => [0 99],
    } listed {}, true, None),
    // ABE_PL, from INE_PL.
    relation!(ABE_PL, [INE_PL], [("~ssA", "~ttA"), ("~ss~", "~tt~"), ("~ssÄ", "~ttÄ")], rules {
        "" => [0 5867, 2 89, 1 23],
        "a" => [0 4493, 1 7],
        "yreissa" => [1 2],
        "yissa" => [1 3],
        "ä" => [0 1374, 2 89, 1 16],
        "ehdissä" => [2 4, 0 1],
        "eissä" => [0 389, 2 43],
        "steissä" => [0 16, 2 10],
        "hissä" => [2 14, 0 12],
        "lmissä" => [0 14, 1 4],
        "ienissä" => [2 5, 0 3],
        "irissä" => [1 3, 0 2],
        "sissä" => [0 407, 2 9, 1 4],
        "esissä" => [0 7, 2 6],
        "ksissä" => [0 173],
        "kivissä" => [0 5, 1 3],
        "yissä" => [0 98],
        "öissä" => [0 147],
    } listed {}, true, None),
    // INS_SG, from GEN_SG.
    relation!(INS_SG, [GEN_SG], [("~", "~")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // INS_PL, from ALL_PL.
    relation!(INS_PL, [ALL_PL], [("~lle", "~n")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // COM_SG, from ESS_SG. Few or no words have it: changed as POSSESSIVE_ESS_PL_3 is into POSSESSIVE_COM_PL_3.
    relation!(COM_SG, [ESS_SG], [("~AAn", "~eVn"), ("~aan", "~eVn"), ("~ÄÄn", "~eVn"), ("~ään", "~eVn")], rules {
        "" => [0 5874, 2 89, 3 16, 1 7],
        "an" => [0 4497, 1 7],
        "yreinaan" => [1 2],
        "yinaan" => [1 3],
        "än" => [0 1377, 2 89, 3 16],
        "einään" => [0 389, 2 43],
        "steinään" => [0 16, 2 10],
        "hinään" => [2 14, 0 12],
        "lminään" => [0 14, 3 4],
        "ieninään" => [2 5, 0 3],
        "irinään" => [3 3, 0 2],
        "esinään" => [0 7, 2 6],
        "ksinään" => [0 173],
        "ehtinään" => [2 4, 0 1],
        "kivinään" => [0 5, 3 3],
        "yinään" => [0 98],
        "öinään" => [0 147],
    } listed {}, true, Some((POSSESSIVE_ESS_PL_3, POSSESSIVE_COM_PL_3))),
    // COM_PL, from ESS_PL. Few or no words have it: changed as POSSESSIVE_ESS_PL_3 is into POSSESSIVE_COM_PL_3.
    relation!(COM_PL, [ESS_PL], [("~AAn", "~eVn"), ("~aan", "~eVn"), ("~ÄÄn", "~eVn"), ("~ään", "~eVn")], rules {
        "" => [0 5874, 2 89, 3 16, 1 7],
        "an" => [0 4497, 1 7],
        "yreinaan" => [1 2],
        "yinaan" => [1 3],
        "än" => [0 1377, 2 89, 3 16],
        "einään" => [0 389, 2 43],
        "steinään" => [0 16, 2 10],
        "hinään" => [2 14, 0 12],
        "lminään" => [0 14, 3 4],
        "ieninään" => [2 5, 0 3],
        "irinään" => [3 3, 0 2],
        "esinään" => [0 7, 2 6],
        "ksinään" => [0 173],
        "ehtinään" => [2 4, 0 1],
        "kivinään" => [0 5, 3 3],
        "yinään" => [0 98],
        "öinään" => [0 147],
    } listed {}, false, Some((POSSESSIVE_ESS_PL_3, POSSESSIVE_COM_PL_3))),
    // POSSESSIVE_NOM_SG_1SG, from NOM_SG.
    relation!(POSSESSIVE_NOM_SG_1SG, [NOM_SG], [("~IAs", "~pAAni"), ("~din", "~timeni"), ("~gas", "~kaani"), ("~jin", "~kimeni"), ("~nen", "~seni"), ("~ner", "~terVni"), ("~nin", "~timeni"), ("~rAs", "~tAAni"), ("~vAs", "~pAAni"), ("~Ar", "~tAreni"), ("~As", "~kAAni"), ("~Ie", "~peVni"), ("~in", "~timeni"), ("~je", "~keVni"), ("~le", "~teVni"), ("~ne", "~teVni"), ("~re", "~teVni"), ("~si", "~teni"), ("~ve", "~peVni"), ("~yt", "~eVni"), ("~Äs", "~pÄIni"), ("~ön", "~tömäni"), ("~e", "~keVni"), ("~e", "~peVni"), ("~e", "~teVni"), ("~i", "~eni"), ("~i", "~jVni"), ("~n", "~meni"), ("~s", "~Vni"), ("~s", "~hVnI"), ("~s", "~ini"), ("~s", "~kseni"), ("~s", "~teni"), ("~t", "~eni"), ("~", "~Vni"), ("~", "~eni"), ("~", "~inI"), ("~", "~ni")], rules {
        "" => [37 3717, 4 733, 31 465, 34 214, 32 193, 25 185, 27 64, 22 47, 17 42, 24 41, 12 36, 36 36, 28 31, 29 17, 15 15, 10 13, 9 8, 1 7, 2 7, 16 7, 18 7, 6 5, 7 5, 13 4, 30 4, 35 4, 0 3, 5 3, 14 3, 20 3, 3 2, 8 2, 11 2, 19 2, 21 2, 23 2, 26 2, 33 2],
        "a" => [37 1195],
        "e" => [34 199, 22 47, 24 41, 37 28, 15 15, 16 7, 18 7, 13 4, 14 3, 11 2, 23 2],
        "de" => [34 32, 37 1],
        "ee" => [37 10],
        "he" => [34 13, 22 1],
        "je" => [34 6, 13 4],
        "ke" => [22 39, 34 2, 37 2],
        "kke" => [37 2],
        "le" => [34 15, 37 4, 14 3],
        "lle" => [14 3, 37 2],
        "me" => [34 8, 11 2, 37 1],
        "ne" => [34 32, 15 15, 37 2],
        "ine" => [34 20],
        "nne" => [15 15, 37 1],
        "oe" => [22 3],
        "pe" => [23 2],
        "re" => [34 14, 16 7],
        "rre" => [16 7],
        "se" => [34 10, 37 2],
        "te" => [24 41, 34 37],
        "ate" => [24 7],
        "ite" => [24 22],
        "ste" => [34 37],
        "ue" => [34 23],
        "ve" => [18 7, 34 4],
        "g" => [36 2, 34 1],
        "i" => [37 1045, 25 185, 17 42, 26 2],
        "di" => [37 16],
        "gi" => [37 14],
        "hi" => [25 5, 37 4],
        "ki" => [37 116, 25 35],
        "kki" => [37 93],
        "lki" => [25 4],
        "rki" => [25 5],
        "tki" => [25 8],
        "äki" => [25 6],
        "li" => [37 130, 25 26, 26 2],
        "ali" => [37 30],
        "ieli" => [25 5],
        "veli" => [37 4, 26 2],
        "lli" => [37 27],
        "oli" => [25 14, 37 10],
        "uoli" => [25 14, 37 1],
        "uuli" => [25 4, 37 1],
        "mi" => [37 48, 25 17],
        "imi" => [25 8, 37 1],
        "ni" => [37 80, 25 19],
        "ani" => [37 22],
        "eni" => [25 8, 37 7],
        "ieni" => [25 8],
        "uoni" => [25 4],
        "mpi" => [25 3],
        "ri" => [37 222, 25 19],
        "iri" => [37 6, 25 5],
        "uuri" => [37 8, 25 6],
        "juuri" => [25 6],
        "si" => [37 94, 17 42, 25 11],
        "esi" => [17 9, 37 2],
        "nsi" => [17 8, 37 1],
        "psi" => [25 4, 37 3],
        "rsi" => [17 10, 37 1],
        "ssi" => [37 51],
        "usi" => [17 7, 25 5, 37 1],
        "ti" => [37 223, 25 14],
        "hti" => [25 14, 37 10],
        "ähti" => [25 8],
        "tti" => [37 126],
        "vi" => [37 36, 25 26],
        "iivi" => [37 11],
        "kivi" => [25 8],
        "k" => [36 4],
        "l" => [34 4, 35 4, 36 2],
        "al" => [35 4],
        "m" => [36 4],
        "n" => [4 733, 27 64, 12 36, 34 9, 36 9, 1 7, 6 5, 3 2, 21 2],
        "en" => [4 733, 34 9, 36 3],
        "gen" => [36 2],
        "men" => [34 4],
        "nen" => [4 733],
        "sen" => [34 2],
        "ven" => [34 2],
        "in" => [27 62, 12 36, 1 7, 6 5, 3 2],
        "ain" => [27 15],
        "din" => [1 7],
        "jin" => [3 2],
        "nin" => [6 5, 27 1],
        "sin" => [27 10],
        "tin" => [12 36, 27 19],
        "itin" => [12 16],
        "stin" => [27 19],
        "äin" => [27 7],
        "on" => [36 5],
        "ön" => [21 2],
        "o" => [37 596],
        "p" => [36 3],
        "r" => [9 8, 36 6, 5 3],
        "er" => [5 3, 36 2],
        "s" => [31 465, 32 193, 28 31, 29 17, 10 13, 2 7, 7 5, 30 4, 0 3, 20 3, 8 2, 36 2],
        "as" => [28 25, 10 12, 2 7, 7 5, 0 3, 20 3, 31 3, 8 1],
        "gas" => [2 7],
        "kas" => [10 11],
        "mas" => [0 3],
        "pas" => [20 3],
        "ras" => [7 5, 28 3, 10 1],
        "sas" => [28 6],
        "es" => [29 17, 31 8, 28 1, 36 1],
        "ies" => [29 17],
        "nes" => [31 5],
        "is" => [31 15, 30 4],
        "os" => [31 41],
        "us" => [31 294, 32 137],
        "aus" => [31 76, 32 10],
        "eus" => [32 23, 31 1],
        "lus" => [31 12],
        "mus" => [31 17],
        "nus" => [31 22],
        "tus" => [31 137],
        "uus" => [32 95],
        "ys" => [31 94, 32 56],
        "eys" => [32 13],
        "nys" => [31 9],
        "tys" => [31 64],
        "yys" => [32 42],
        "äys" => [31 10],
        "äs" => [28 5, 8 1, 10 1, 31 1],
        "ös" => [31 9],
        "t" => [19 2, 33 2, 36 2],
        "u" => [37 376],
        "y" => [37 101],
        "ä" => [37 276],
        "ö" => [37 99],
    } listed {
        33 => [
            "airut", "olut",
        ],
    }, false, None),
    // POSSESSIVE_NOM_SG_2SG, from POSSESSIVE_NOM_SG_1SG.
    relation!(POSSESSIVE_NOM_SG_2SG, [POSSESSIVE_NOM_SG_1SG], [("~ni", "~si")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_NOM_SG_1PL, from POSSESSIVE_NOM_SG_1SG.
    relation!(POSSESSIVE_NOM_SG_1PL, [POSSESSIVE_NOM_SG_1SG], [("~ni", "~mIe")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_NOM_SG_2PL, from POSSESSIVE_NOM_SG_1SG.
    relation!(POSSESSIVE_NOM_SG_2PL, [POSSESSIVE_NOM_SG_1SG], [("~i", "~ne")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_NOM_SG_3, from ESS_SG.
    relation!(POSSESSIVE_NOM_SG_3, [ESS_SG], [("~a", "~sa"), ("~ä", "~sä")], rules {
        "" => [0 4482, 1 1467],
        "a" => [0 4482],
        "ä" => [1 1467],
    } listed {}, true, None),
    // POSSESSIVE_NOM_PL_1SG, from POSSESSIVE_NOM_SG_1SG.
    relation!(
        POSSESSIVE_NOM_PL_1SG,
        [POSSESSIVE_NOM_SG_1SG],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_NOM_PL_2SG, from POSSESSIVE_NOM_SG_2SG.
    relation!(
        POSSESSIVE_NOM_PL_2SG,
        [POSSESSIVE_NOM_SG_2SG],
        [],
        none,
        false,
        None
    ),
    // POSSESSIVE_NOM_PL_1PL, from POSSESSIVE_NOM_SG_1PL.
    relation!(
        POSSESSIVE_NOM_PL_1PL,
        [POSSESSIVE_NOM_SG_1PL],
        [],
        none,
        false,
        None
    ),
    // POSSESSIVE_NOM_PL_2PL, from POSSESSIVE_NOM_SG_2PL.
    relation!(
        POSSESSIVE_NOM_PL_2PL,
        [POSSESSIVE_NOM_SG_2PL],
        [],
        none,
        false,
        None
    ),
    // POSSESSIVE_NOM_PL_3, from POSSESSIVE_NOM_SG_3.
    relation!(
        POSSESSIVE_NOM_PL_3,
        [POSSESSIVE_NOM_SG_3],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_GEN_SG_1SG, from POSSESSIVE_NOM_SG_1SG.
    relation!(
        POSSESSIVE_GEN_SG_1SG,
        [POSSESSIVE_NOM_SG_1SG],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_GEN_SG_2SG, from POSSESSIVE_NOM_SG_2SG.
    relation!(
        POSSESSIVE_GEN_SG_2SG,
        [POSSESSIVE_NOM_SG_2SG],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_GEN_SG_1PL, from POSSESSIVE_NOM_SG_1PL.
    relation!(
        POSSESSIVE_GEN_SG_1PL,
        [POSSESSIVE_NOM_SG_1PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_GEN_SG_2PL, from POSSESSIVE_NOM_SG_2PL.
    relation!(
        POSSESSIVE_GEN_SG_2PL,
        [POSSESSIVE_NOM_SG_2PL],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_GEN_SG_3, from POSSESSIVE_NOM_SG_3.
    relation!(
        POSSESSIVE_GEN_SG_3,
        [POSSESSIVE_NOM_SG_3],
        [],
        none,
        true,
        None
    ),
    // POSSESSIVE_GEN_PL_1SG, from GEN_PL.
    relation!(POSSESSIVE_GEN_PL_1SG, [GEN_PL], [("~iden", "~ni"), ("~ien", "~eVni"), ("~", "~i")], rules {
        "" => [2 5973, 1 13, 0 2],
        "leiden" => [2 16, 0 2],
        "ien" => [2 2266, 1 13],
        "lien" => [2 163, 1 8],
        "malien" => [1 4, 2 4],
        "erien" => [2 64, 1 4],
        "jen" => [2 1587],
        "ten" => [2 1274],
    } listed {}, true, None),
    // POSSESSIVE_GEN_PL_2SG, from POSSESSIVE_GEN_PL_1SG.
    relation!(POSSESSIVE_GEN_PL_2SG, [POSSESSIVE_GEN_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_GEN_PL_1PL, from POSSESSIVE_GEN_PL_1SG.
    relation!(POSSESSIVE_GEN_PL_1PL, [POSSESSIVE_GEN_PL_1SG], [("~ni", "~mIV")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_GEN_PL_2PL, from POSSESSIVE_GEN_PL_1SG.
    relation!(POSSESSIVE_GEN_PL_2PL, [POSSESSIVE_GEN_PL_1SG], [("~i", "~nV")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_GEN_PL_3, from GEN_PL.
    relation!(POSSESSIVE_GEN_PL_3, [GEN_PL], [("~", "~sA"), ("~", "~sa"), ("~", "~sÄ")], rules {
        "" => [0 5875, 2 106, 1 7],
        "eiden" => [0 329, 2 25],
        "steiden" => [0 28, 2 10],
        "oiden" => [0 304],
        "hien" => [0 16, 2 4],
        "erkkien" => [0 6, 2 4],
        "ilmien" => [0 6, 2 5],
        "iirien" => [0 6, 2 3],
        "yrien" => [0 10, 1 3],
        "esien" => [0 10, 2 6],
        "ehtien" => [2 4, 0 2],
        "kivien" => [0 5, 2 3],
        "jen" => [0 1584, 1 3],
        "yjen" => [0 93, 1 3],
        "nten" => [0 10, 2 5],
        "esten" => [0 14, 2 11],
        "usten" => [0 300],
    } listed {
        2 => [
            "isojenveljien",
        ],
    }, true, None),
    // POSSESSIVE_PAR_SG_1SG, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_1SG, [PAR_SG], [("~", "~ni")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_PAR_SG_2SG, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_2SG, [PAR_SG], [("~", "~si")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_PAR_SG_1PL, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_1PL, [PAR_SG], [("~", "~mIe")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_PAR_SG_2PL, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_2PL, [PAR_SG], [("~", "~nne")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_PAR_SG_3, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_3, [PAR_SG], [("~a", "~tAAn"), ("~ä", "~tAAn"), ("~", "~An"), ("~", "~nsA")], rules {
        "" => [2 4499, 3 1447, 0 4, 1 2],
        "a" => [2 3297, 3 1184, 0 4],
        "aa" => [3 1184, 0 4],
        "eaa" => [0 4, 3 1],
        "ea" => [2 53],
        "ia" => [2 791],
        "oa" => [2 507],
        "ta" => [2 1589],
        "ua" => [2 354],
        "ä" => [2 1202, 3 263, 1 2],
        "eä" => [2 67],
        "iä" => [2 285],
        "tä" => [2 685],
        "yä" => [2 93],
        "ää" => [3 263, 1 2],
        "eää" => [1 2],
        "öä" => [2 72],
    } listed {}, true, None),
    // POSSESSIVE_PAR_PL_1SG, from PAR_PL.
    relation!(POSSESSIVE_PAR_PL_1SG, [PAR_PL], [("~ita", "~AtAni"), ("~itä", "~AtAni"), ("~iA", "~eAni"), ("~iA", "~ettAni"), ("~", "~ni")], rules {
        "" => [4 5959, 3 13, 2 8, 0 4, 1 2],
        "ia" => [4 1672, 3 10, 2 7],
        "lia" => [4 37, 3 7],
        "alia" => [3 5, 4 2],
        "mia" => [4 159, 2 7],
        "ria" => [4 39, 3 3],
        "sia" => [4 1063],
        "ja" => [4 1964],
        "ta" => [4 848, 0 4],
        "lkeita" => [0 2, 4 2],
        "opeita" => [0 2, 4 1],
        "eriä" => [4 6, 3 2],
        "tä" => [4 272, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_PAR_PL_2SG, from POSSESSIVE_PAR_PL_1SG.
    relation!(POSSESSIVE_PAR_PL_2SG, [POSSESSIVE_PAR_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_PAR_PL_1PL, from POSSESSIVE_PAR_PL_1SG.
    relation!(POSSESSIVE_PAR_PL_1PL, [POSSESSIVE_PAR_PL_1SG], [("~ni", "~mIe")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_PAR_PL_2PL, from POSSESSIVE_PAR_PL_1SG.
    relation!(POSSESSIVE_PAR_PL_2PL, [POSSESSIVE_PAR_PL_1SG], [("~i", "~ne")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_PAR_PL_3, from PAR_PL.
    relation!(POSSESSIVE_PAR_PL_3, [PAR_PL], [("~", "~An")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_INE_SG_1SG, from INE_SG.
    relation!(POSSESSIVE_INE_SG_1SG, [INE_SG], [("~", "~ni")], rules {
        "" => [0 5948],
    } listed {}, true, None),
    // POSSESSIVE_INE_SG_2SG, from INE_SG.
    relation!(POSSESSIVE_INE_SG_2SG, [INE_SG], [("~", "~si")], rules {
        "" => [0 5948],
    } listed {}, true, None),
    // POSSESSIVE_INE_SG_1PL, from INE_SG.
    relation!(POSSESSIVE_INE_SG_1PL, [INE_SG], [("~", "~mIe")], rules {
        "" => [0 5948],
    } listed {}, true, None),
    // POSSESSIVE_INE_SG_2PL, from INE_SG.
    relation!(POSSESSIVE_INE_SG_2PL, [INE_SG], [("~", "~nne")], rules {
        "" => [0 5948],
    } listed {}, true, None),
    // POSSESSIVE_INE_SG_3, from INE_SG.
    relation!(POSSESSIVE_INE_SG_3, [INE_SG], [("~", "~An")], rules {
        "" => [0 5948],
    } listed {}, true, None),
    // POSSESSIVE_INE_PL_1SG, from INE_PL.
    relation!(POSSESSIVE_INE_PL_1SG, [INE_PL], [("~issa", "~eessani"), ("~issä", "~VVssAni"), ("~issä", "~ssAni"), ("~", "~ni")], rules {
        "" => [3 5966, 0 10, 1 3, 2 2],
        "a" => [3 4491, 0 10],
        "lissa" => [3 42, 0 7],
        "alissa" => [0 5, 3 2],
        "rissa" => [3 38, 0 3],
        "ä" => [3 1475, 1 3, 2 2],
        "peleissä" => [3 4, 2 2],
        "erissä" => [3 6, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_INE_PL_2SG, from POSSESSIVE_INE_PL_1SG.
    relation!(POSSESSIVE_INE_PL_2SG, [POSSESSIVE_INE_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_INE_PL_1PL, from POSSESSIVE_INE_PL_1SG.
    relation!(POSSESSIVE_INE_PL_1PL, [POSSESSIVE_INE_PL_1SG], [("~ni", "~mIe")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_INE_PL_2PL, from POSSESSIVE_INE_PL_1SG.
    relation!(POSSESSIVE_INE_PL_2PL, [POSSESSIVE_INE_PL_1SG], [("~i", "~ne")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_INE_PL_3, from INE_PL.
    relation!(POSSESSIVE_INE_PL_3, [INE_PL], [("~", "~An")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ELA_SG_1SG, from ELA_SG.
    relation!(POSSESSIVE_ELA_SG_1SG, [ELA_SG], [("~", "~ni")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ELA_SG_2SG, from ELA_SG.
    relation!(POSSESSIVE_ELA_SG_2SG, [ELA_SG], [("~", "~si")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ELA_SG_1PL, from ELA_SG.
    relation!(POSSESSIVE_ELA_SG_1PL, [ELA_SG], [("~", "~mIe")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ELA_SG_2PL, from ELA_SG.
    relation!(POSSESSIVE_ELA_SG_2PL, [ELA_SG], [("~", "~nne")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ELA_SG_3, from ELA_SG.
    relation!(POSSESSIVE_ELA_SG_3, [ELA_SG], [("~", "~An")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ELA_PL_1SG, from ELA_PL.
    relation!(POSSESSIVE_ELA_PL_1SG, [ELA_PL], [("~ista", "~eestani"), ("~istä", "~VVstAni"), ("~istä", "~stAni"), ("~", "~ni")], rules {
        "" => [3 5966, 0 10, 1 3, 2 2],
        "a" => [3 4491, 0 10],
        "lista" => [3 42, 0 7],
        "alista" => [0 5, 3 2],
        "rista" => [3 38, 0 3],
        "ä" => [3 1475, 1 3, 2 2],
        "peleistä" => [3 4, 2 2],
        "eristä" => [3 6, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_ELA_PL_2SG, from POSSESSIVE_ELA_PL_1SG.
    relation!(POSSESSIVE_ELA_PL_2SG, [POSSESSIVE_ELA_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ELA_PL_1PL, from POSSESSIVE_ELA_PL_1SG.
    relation!(POSSESSIVE_ELA_PL_1PL, [POSSESSIVE_ELA_PL_1SG], [("~ni", "~mIe")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ELA_PL_2PL, from POSSESSIVE_ELA_PL_1SG.
    relation!(POSSESSIVE_ELA_PL_2PL, [POSSESSIVE_ELA_PL_1SG], [("~i", "~ne")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ELA_PL_3, from ELA_PL.
    relation!(POSSESSIVE_ELA_PL_3, [ELA_PL], [("~", "~An")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ILL_SG_1SG, from ILL_SG.
    relation!(POSSESSIVE_ILL_SG_1SG, [ILL_SG], [("~", "~i")], rules {
        "" => [0 5951],
    } listed {}, true, None),
    // POSSESSIVE_ILL_SG_2SG, from ILL_SG.
    relation!(POSSESSIVE_ILL_SG_2SG, [ILL_SG], [("~n", "~si")], rules {
        "" => [0 5951],
    } listed {}, true, None),
    // POSSESSIVE_ILL_SG_1PL, from ILL_SG.
    relation!(POSSESSIVE_ILL_SG_1PL, [ILL_SG], [("~n", "~mIe")], rules {
        "" => [0 5951],
    } listed {}, true, None),
    // POSSESSIVE_ILL_SG_2PL, from ILL_SG.
    relation!(POSSESSIVE_ILL_SG_2PL, [ILL_SG], [("~", "~ne")], rules {
        "" => [0 5951],
    } listed {}, true, None),
    // POSSESSIVE_ILL_SG_3, from ILL_SG.
    relation!(POSSESSIVE_ILL_SG_3, [ILL_SG], [("~", "~sA"), ("~", "~sa"), ("~", "~sÄ"), ("~", "~sä")], rules {
        "" => [0 5856, 2 84, 1 6, 3 5],
        "an" => [0 1197],
        "en" => [0 2154, 2 71],
        "heen" => [0 11, 2 11],
        "eneen" => [0 13, 2 5],
        "ireen" => [2 3, 0 2],
        "seen" => [0 1603, 2 29],
        "eseen" => [0 320, 2 24],
        "kseen" => [0 467],
        "eteen" => [0 5, 2 4],
        "hteen" => [0 10, 2 4],
        "uteen" => [0 144],
        "veen" => [0 21, 2 5],
        "rkkiin" => [0 16, 2 4],
        "yriin" => [0 2, 1 2],
        "on" => [0 596],
        "un" => [0 372],
        "yn" => [0 98, 1 3],
        "än" => [0 278],
    } listed {
        2 => [
            "isoonveljeen",
        ],
    }, true, None),
    // POSSESSIVE_ILL_PL_1SG, from ILL_PL.
    relation!(POSSESSIVE_ILL_PL_1SG, [ILL_PL], [("~ihVn", "~VseVni"), ("~", "~I")], rules {
        "" => [1 5980, 0 8],
        "ileihin" => [1 8, 0 2],
        "iin" => [1 2899],
    } listed {
        0 => [
            "trymoihin",
        ],
    }, true, None),
    // POSSESSIVE_ILL_PL_2SG, from POSSESSIVE_ILL_PL_1SG.
    relation!(POSSESSIVE_ILL_PL_2SG, [POSSESSIVE_ILL_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_ILL_PL_1PL, from POSSESSIVE_ILL_PL_1SG.
    relation!(POSSESSIVE_ILL_PL_1PL, [POSSESSIVE_ILL_PL_1SG], [("~ni", "~mIe")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_ILL_PL_2PL, from POSSESSIVE_ILL_PL_1SG.
    relation!(POSSESSIVE_ILL_PL_2PL, [POSSESSIVE_ILL_PL_1SG], [("~i", "~ne")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_ILL_PL_3, from ILL_PL.
    relation!(POSSESSIVE_ILL_PL_3, [ILL_PL], [("~", "~sA"), ("~", "~sa"), ("~", "~sÄ"), ("~", "~sä")], rules {
        "" => [0 5875, 2 90, 3 16, 1 7],
        "hin" => [0 3064, 2 19, 1 6],
        "eihin" => [0 1083, 2 19, 1 3],
        "yreihin" => [0 2, 1 2],
        "oihin" => [0 1340],
        "yihin" => [0 98, 1 3],
        "iin" => [0 2811, 2 71, 3 16, 1 1],
        "hiin" => [0 17, 2 14],
        "lmiin" => [0 36, 3 4],
        "eniin" => [0 14, 2 5],
        "iriin" => [0 7, 3 3],
        "esiin" => [0 7, 2 6],
        "eisiin" => [0 322, 2 24],
        "misiin" => [0 606, 2 2, 3 2],
        "ksiin" => [0 664],
        "irsiin" => [0 2, 3 2],
        "ehtiin" => [2 4, 0 1],
        "iviin" => [0 14, 3 3],
    } listed {
        2 => [
            "isoihinveljiin",
        ],
    }, true, None),
    // POSSESSIVE_ADE_SG_1SG, from ADE_SG.
    relation!(POSSESSIVE_ADE_SG_1SG, [ADE_SG], [("~", "~ni")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ADE_SG_2SG, from ADE_SG.
    relation!(POSSESSIVE_ADE_SG_2SG, [ADE_SG], [("~", "~si")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ADE_SG_1PL, from ADE_SG.
    relation!(POSSESSIVE_ADE_SG_1PL, [ADE_SG], [("~", "~mIe")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ADE_SG_2PL, from ADE_SG.
    relation!(POSSESSIVE_ADE_SG_2PL, [ADE_SG], [("~", "~nne")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ADE_SG_3, from ADE_SG.
    relation!(POSSESSIVE_ADE_SG_3, [ADE_SG], [("~", "~An")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ADE_PL_1SG, from ADE_PL.
    relation!(POSSESSIVE_ADE_PL_1SG, [ADE_PL], [("~illa", "~eellani"), ("~illä", "~VVllAni"), ("~illä", "~llAni"), ("~", "~ni")], rules {
        "" => [3 5966, 0 10, 1 3, 2 2],
        "a" => [3 4491, 0 10],
        "lilla" => [3 42, 0 7],
        "alilla" => [0 5, 3 2],
        "rilla" => [3 38, 0 3],
        "ä" => [3 1475, 1 3, 2 2],
        "peleillä" => [3 4, 2 2],
        "erillä" => [3 6, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_ADE_PL_2SG, from POSSESSIVE_ADE_PL_1SG.
    relation!(POSSESSIVE_ADE_PL_2SG, [POSSESSIVE_ADE_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ADE_PL_1PL, from POSSESSIVE_ADE_PL_1SG.
    relation!(POSSESSIVE_ADE_PL_1PL, [POSSESSIVE_ADE_PL_1SG], [("~ni", "~mIe")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ADE_PL_2PL, from POSSESSIVE_ADE_PL_1SG.
    relation!(POSSESSIVE_ADE_PL_2PL, [POSSESSIVE_ADE_PL_1SG], [("~i", "~ne")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ADE_PL_3, from ADE_PL.
    relation!(POSSESSIVE_ADE_PL_3, [ADE_PL], [("~", "~An")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_1SG, from ABL_SG.
    relation!(POSSESSIVE_ABL_SG_1SG, [ABL_SG], [("~", "~ni")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_2SG, from ABL_SG.
    relation!(POSSESSIVE_ABL_SG_2SG, [ABL_SG], [("~", "~si")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_1PL, from ABL_SG.
    relation!(POSSESSIVE_ABL_SG_1PL, [ABL_SG], [("~", "~mIe")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_2PL, from ABL_SG.
    relation!(POSSESSIVE_ABL_SG_2PL, [ABL_SG], [("~", "~nne")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_3, from ABL_SG.
    relation!(POSSESSIVE_ABL_SG_3, [ABL_SG], [("~", "~An")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABL_PL_1SG, from ABL_PL.
    relation!(POSSESSIVE_ABL_PL_1SG, [ABL_PL], [("~ilta", "~eeltani"), ("~iltä", "~VVltAni"), ("~iltä", "~ltAni"), ("~", "~ni")], rules {
        "" => [3 5966, 0 10, 1 3, 2 2],
        "a" => [3 4491, 0 10],
        "lilta" => [3 42, 0 7],
        "alilta" => [0 5, 3 2],
        "rilta" => [3 38, 0 3],
        "ä" => [3 1475, 1 3, 2 2],
        "peleiltä" => [3 4, 2 2],
        "eriltä" => [3 6, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_ABL_PL_2SG, from POSSESSIVE_ABL_PL_1SG.
    relation!(POSSESSIVE_ABL_PL_2SG, [POSSESSIVE_ABL_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ABL_PL_1PL, from POSSESSIVE_ABL_PL_1SG.
    relation!(POSSESSIVE_ABL_PL_1PL, [POSSESSIVE_ABL_PL_1SG], [("~ni", "~mIe")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ABL_PL_2PL, from POSSESSIVE_ABL_PL_1SG.
    relation!(POSSESSIVE_ABL_PL_2PL, [POSSESSIVE_ABL_PL_1SG], [("~i", "~ne")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ABL_PL_3, from ABL_PL.
    relation!(POSSESSIVE_ABL_PL_3, [ABL_PL], [("~", "~An")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_1SG, from ALL_SG.
    relation!(POSSESSIVE_ALL_SG_1SG, [ALL_SG], [("~", "~ni")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_2SG, from ALL_SG.
    relation!(POSSESSIVE_ALL_SG_2SG, [ALL_SG], [("~", "~si")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_1PL, from ALL_SG.
    relation!(POSSESSIVE_ALL_SG_1PL, [ALL_SG], [("~", "~mIV")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_2PL, from ALL_SG.
    relation!(POSSESSIVE_ALL_SG_2PL, [ALL_SG], [("~", "~nnV")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_3, from ALL_SG.
    relation!(POSSESSIVE_ALL_SG_3, [ALL_SG], [("~", "~Vn")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ALL_PL_1SG, from ALL_PL.
    relation!(POSSESSIVE_ALL_PL_1SG, [ALL_PL], [("~ille", "~eVllVni"), ("~ille", "~llVni"), ("~", "~nI")], rules {
        "" => [2 5966, 0 13, 1 2],
        "eleille" => [2 40, 1 2],
        "lille" => [2 58, 0 8],
        "alille" => [0 5, 2 2],
        "rille" => [2 73, 0 5],
    } listed {}, true, None),
    // POSSESSIVE_ALL_PL_2SG, from POSSESSIVE_ALL_PL_1SG.
    relation!(POSSESSIVE_ALL_PL_2SG, [POSSESSIVE_ALL_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ALL_PL_1PL, from POSSESSIVE_ALL_PL_1SG.
    relation!(POSSESSIVE_ALL_PL_1PL, [POSSESSIVE_ALL_PL_1SG], [("~ni", "~mIV")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ALL_PL_2PL, from POSSESSIVE_ALL_PL_1SG.
    relation!(POSSESSIVE_ALL_PL_2PL, [POSSESSIVE_ALL_PL_1SG], [("~i", "~nV")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ALL_PL_3, from ALL_PL.
    relation!(POSSESSIVE_ALL_PL_3, [ALL_PL], [("~", "~Vn")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ESS_SG_1SG, from ESS_SG.
    relation!(POSSESSIVE_ESS_SG_1SG, [ESS_SG], [("~", "~ni")], rules {
        "" => [0 5951],
    } listed {}, true, None),
    // POSSESSIVE_ESS_SG_2SG, from ESS_SG.
    relation!(POSSESSIVE_ESS_SG_2SG, [ESS_SG], [("~", "~si")], rules {
        "" => [0 5951],
    } listed {}, true, None),
    // POSSESSIVE_ESS_SG_1PL, from ESS_SG.
    relation!(POSSESSIVE_ESS_SG_1PL, [ESS_SG], [("~", "~mIe")], rules {
        "" => [0 5951],
    } listed {}, true, None),
    // POSSESSIVE_ESS_SG_2PL, from ESS_SG.
    relation!(POSSESSIVE_ESS_SG_2PL, [ESS_SG], [("~", "~nne")], rules {
        "" => [0 5951],
    } listed {}, true, None),
    // POSSESSIVE_ESS_SG_3, from ESS_SG.
    relation!(POSSESSIVE_ESS_SG_3, [ESS_SG], [("~", "~An")], rules {
        "" => [0 5951],
    } listed {}, true, None),
    // POSSESSIVE_ESS_PL_1SG, from ESS_PL.
    relation!(POSSESSIVE_ESS_PL_1SG, [ESS_PL], [("~ina", "~eenani"), ("~inä", "~VVnAni"), ("~inä", "~nAni"), ("~", "~ni")], rules {
        "" => [3 5973, 0 10, 1 3, 2 2],
        "a" => [3 4495, 0 10],
        "lina" => [3 37, 0 7],
        "alina" => [0 5, 3 2],
        "rina" => [3 38, 0 3],
        "ä" => [3 1478, 1 3, 2 2],
        "eleinä" => [3 17, 2 2],
        "erinä" => [3 6, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_ESS_PL_2SG, from POSSESSIVE_ESS_PL_1SG.
    relation!(POSSESSIVE_ESS_PL_2SG, [POSSESSIVE_ESS_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_ESS_PL_1PL, from POSSESSIVE_ESS_PL_1SG.
    relation!(POSSESSIVE_ESS_PL_1PL, [POSSESSIVE_ESS_PL_1SG], [("~ni", "~mIe")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_ESS_PL_2PL, from POSSESSIVE_ESS_PL_1SG.
    relation!(POSSESSIVE_ESS_PL_2PL, [POSSESSIVE_ESS_PL_1SG], [("~i", "~ne")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_ESS_PL_3, from ESS_PL.
    relation!(POSSESSIVE_ESS_PL_3, [ESS_PL], [("~", "~An")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_TRA_SG_1SG, from NOM_PL.
    relation!(POSSESSIVE_TRA_SG_1SG, [NOM_PL], [("~t", "~kseni")], rules {
        "" => [0 5934],
    } listed {}, true, None),
    // POSSESSIVE_TRA_SG_2SG, from POSSESSIVE_TRA_SG_1SG.
    relation!(POSSESSIVE_TRA_SG_2SG, [POSSESSIVE_TRA_SG_1SG], [("~ni", "~si")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_TRA_SG_1PL, from POSSESSIVE_TRA_SG_1SG.
    relation!(POSSESSIVE_TRA_SG_1PL, [POSSESSIVE_TRA_SG_1SG], [("~ni", "~mIV")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_TRA_SG_2PL, from POSSESSIVE_TRA_SG_1SG.
    relation!(POSSESSIVE_TRA_SG_2PL, [POSSESSIVE_TRA_SG_1SG], [("~i", "~nV")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_TRA_SG_3, from POSSESSIVE_TRA_SG_1SG.
    relation!(POSSESSIVE_TRA_SG_3, [POSSESSIVE_TRA_SG_1SG], [("~ni", "~Vn")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_1SG, from POSSESSIVE_ALL_PL_1SG.
    relation!(POSSESSIVE_TRA_PL_1SG, [POSSESSIVE_ALL_PL_1SG], [("~lleni", "~kseni")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_2SG, from POSSESSIVE_TRA_PL_1SG.
    relation!(POSSESSIVE_TRA_PL_2SG, [POSSESSIVE_TRA_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_1PL, from POSSESSIVE_TRA_PL_1SG.
    relation!(POSSESSIVE_TRA_PL_1PL, [POSSESSIVE_TRA_PL_1SG], [("~ni", "~mIV")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_2PL, from POSSESSIVE_TRA_PL_1SG.
    relation!(POSSESSIVE_TRA_PL_2PL, [POSSESSIVE_TRA_PL_1SG], [("~i", "~nV")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_3, from TRA_PL.
    relation!(POSSESSIVE_TRA_PL_3, [TRA_PL], [("~i", "~eVn")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_1SG, from ABE_SG.
    relation!(POSSESSIVE_ABE_SG_1SG, [ABE_SG], [("~", "~ni")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_2SG, from ABE_SG.
    relation!(POSSESSIVE_ABE_SG_2SG, [ABE_SG], [("~", "~si")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_1PL, from ABE_SG.
    relation!(POSSESSIVE_ABE_SG_1PL, [ABE_SG], [("~", "~mIe")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_2PL, from ABE_SG.
    relation!(POSSESSIVE_ABE_SG_2PL, [ABE_SG], [("~", "~nne")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_3, from ABE_SG.
    relation!(POSSESSIVE_ABE_SG_3, [ABE_SG], [("~", "~An")], rules {
        "" => [0 5947],
    } listed {}, true, None),
    // POSSESSIVE_ABE_PL_1SG, from ABE_PL.
    relation!(POSSESSIVE_ABE_PL_1SG, [ABE_PL], [("~itta", "~eettani"), ("~ittä", "~VVttAni"), ("~ittä", "~ttAni"), ("~", "~ni")], rules {
        "" => [3 5966, 0 10, 1 3, 2 2],
        "a" => [3 4491, 0 10],
        "litta" => [3 42, 0 7],
        "alitta" => [0 5, 3 2],
        "ritta" => [3 38, 0 3],
        "ä" => [3 1475, 1 3, 2 2],
        "peleittä" => [3 4, 2 2],
        "erittä" => [3 6, 1 2],
    } listed {}, true, None),
    // POSSESSIVE_ABE_PL_2SG, from POSSESSIVE_ABE_PL_1SG.
    relation!(POSSESSIVE_ABE_PL_2SG, [POSSESSIVE_ABE_PL_1SG], [("~ni", "~si")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ABE_PL_1PL, from POSSESSIVE_ABE_PL_1SG.
    relation!(POSSESSIVE_ABE_PL_1PL, [POSSESSIVE_ABE_PL_1SG], [("~ni", "~mIe")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ABE_PL_2PL, from POSSESSIVE_ABE_PL_1SG.
    relation!(POSSESSIVE_ABE_PL_2PL, [POSSESSIVE_ABE_PL_1SG], [("~i", "~ne")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_ABE_PL_3, from ABE_PL.
    relation!(POSSESSIVE_ABE_PL_3, [ABE_PL], [("~", "~An")], rules {
        "" => [0 5981],
    } listed {}, true, None),
    // POSSESSIVE_INS_SG_1SG, from POSSESSIVE_NOM_SG_1SG.
    relation!(POSSESSIVE_INS_SG_1SG, [POSSESSIVE_NOM_SG_1SG], [("~", "~")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // POSSESSIVE_INS_SG_2SG, from POSSESSIVE_NOM_SG_2SG.
    relation!(POSSESSIVE_INS_SG_2SG, [POSSESSIVE_NOM_SG_2SG], [("~", "~")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // POSSESSIVE_INS_SG_1PL, from POSSESSIVE_NOM_SG_1PL.
    relation!(POSSESSIVE_INS_SG_1PL, [POSSESSIVE_NOM_SG_1PL], [("~", "~")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // POSSESSIVE_INS_SG_2PL, from POSSESSIVE_NOM_SG_2PL.
    relation!(POSSESSIVE_INS_SG_2PL, [POSSESSIVE_NOM_SG_2PL], [("~", "~")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // POSSESSIVE_INS_SG_3, from POSSESSIVE_NOM_SG_3.
    relation!(POSSESSIVE_INS_SG_3, [POSSESSIVE_NOM_SG_3], [("~", "~")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // POSSESSIVE_INS_PL_1SG, from POSSESSIVE_NOM_PL_1SG. Few or no words have it: changed as POSSESSIVE_NOM_SG_1SG is into POSSESSIVE_INS_SG_1SG.
    relation!(
        POSSESSIVE_INS_PL_1SG,
        [POSSESSIVE_NOM_PL_1SG],
        [],
        none,
        true,
        Some((POSSESSIVE_NOM_SG_1SG, POSSESSIVE_INS_SG_1SG))
    ),
    // POSSESSIVE_INS_PL_2SG, from POSSESSIVE_NOM_PL_2SG. Few or no words have it: changed as POSSESSIVE_NOM_SG_2SG is into POSSESSIVE_INS_SG_2SG.
    relation!(
        POSSESSIVE_INS_PL_2SG,
        [POSSESSIVE_NOM_PL_2SG],
        [],
        none,
        true,
        Some((POSSESSIVE_NOM_SG_2SG, POSSESSIVE_INS_SG_2SG))
    ),
    // POSSESSIVE_INS_PL_1PL, from POSSESSIVE_NOM_PL_1PL. Few or no words have it: changed as POSSESSIVE_NOM_SG_1PL is into POSSESSIVE_INS_SG_1PL.
    relation!(
        POSSESSIVE_INS_PL_1PL,
        [POSSESSIVE_NOM_PL_1PL],
        [],
        none,
        true,
        Some((POSSESSIVE_NOM_SG_1PL, POSSESSIVE_INS_SG_1PL))
    ),
    // POSSESSIVE_INS_PL_2PL, from POSSESSIVE_NOM_PL_2PL. Few or no words have it: changed as POSSESSIVE_NOM_SG_2PL is into POSSESSIVE_INS_SG_2PL.
    relation!(
        POSSESSIVE_INS_PL_2PL,
        [POSSESSIVE_NOM_PL_2PL],
        [],
        none,
        true,
        Some((POSSESSIVE_NOM_SG_2PL, POSSESSIVE_INS_SG_2PL))
    ),
    // POSSESSIVE_INS_PL_3, from POSSESSIVE_NOM_PL_3. Few or no words have it: changed as POSSESSIVE_NOM_SG_3 is into POSSESSIVE_INS_SG_3.
    relation!(
        POSSESSIVE_INS_PL_3,
        [POSSESSIVE_NOM_PL_3],
        [],
        none,
        true,
        Some((POSSESSIVE_NOM_SG_3, POSSESSIVE_INS_SG_3))
    ),
    // POSSESSIVE_COM_SG_1SG, from POSSESSIVE_COM_PL_1SG. Few or no words have it: changed as POSSESSIVE_NOM_PL_1SG is into POSSESSIVE_NOM_SG_1SG.
    relation!(POSSESSIVE_COM_SG_1SG, [POSSESSIVE_COM_PL_1SG], [("~Vni", "~ni"), ("~ni", "~Vni"), ("~", "~")], rules {
        "" => [2 5924, 0 13, 1 2],
        "ani" => [2 1255],
        "eeni" => [2 339, 0 13],
        "leeni" => [2 16, 0 8],
        "reeni" => [2 14, 0 5],
        "teeni" => [2 136],
        "leni" => [2 32, 1 2],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_1SG, POSSESSIVE_NOM_SG_1SG))),
    // POSSESSIVE_COM_SG_2SG, from POSSESSIVE_COM_PL_2SG. Few or no words have it: changed as POSSESSIVE_NOM_PL_2SG is into POSSESSIVE_NOM_SG_2SG.
    relation!(POSSESSIVE_COM_SG_2SG, [POSSESSIVE_COM_PL_2SG], [("~Vsi", "~si"), ("~si", "~Vsi"), ("~", "~")], rules {
        "" => [2 5924, 0 13, 1 2],
        "asi" => [2 1255],
        "eesi" => [2 339, 0 13],
        "leesi" => [2 16, 0 8],
        "reesi" => [2 14, 0 5],
        "teesi" => [2 136],
        "lesi" => [2 32, 1 2],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_2SG, POSSESSIVE_NOM_SG_2SG))),
    // POSSESSIVE_COM_SG_1PL, from POSSESSIVE_COM_PL_1PL. Few or no words have it: changed as POSSESSIVE_NOM_PL_1PL is into POSSESSIVE_NOM_SG_1PL.
    relation!(POSSESSIVE_COM_SG_1PL, [POSSESSIVE_COM_PL_1PL], [("~VmIV", "~mIV"), ("~mIV", "~VmIV"), ("~", "~")], rules {
        "" => [2 5924, 0 13, 1 2],
        "eemme" => [2 339, 0 13],
        "leemme" => [2 16, 0 8],
        "reemme" => [2 14, 0 5],
        "lemme" => [2 32, 1 2],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_1PL, POSSESSIVE_NOM_SG_1PL))),
    // POSSESSIVE_COM_SG_2PL, from POSSESSIVE_COM_PL_2PL. Few or no words have it: changed as POSSESSIVE_NOM_PL_2PL is into POSSESSIVE_NOM_SG_2PL.
    relation!(POSSESSIVE_COM_SG_2PL, [POSSESSIVE_COM_PL_2PL], [("~VnnV", "~nnV"), ("~nnV", "~VnnV"), ("~", "~")], rules {
        "" => [2 5924, 0 13, 1 2],
        "eenne" => [2 339, 0 13],
        "leenne" => [2 16, 0 8],
        "reenne" => [2 14, 0 5],
        "lenne" => [2 32, 1 2],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_2PL, POSSESSIVE_NOM_SG_2PL))),
    // POSSESSIVE_COM_SG_3, from POSSESSIVE_COM_PL_3. Few or no words have it: changed as POSSESSIVE_NOM_PL_3 is into POSSESSIVE_NOM_SG_3.
    relation!(POSSESSIVE_COM_SG_3, [POSSESSIVE_COM_PL_3], [("~", "~")], rules {
        "" => [0 5939],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_3, POSSESSIVE_NOM_SG_3))),
    // POSSESSIVE_COM_PL_1SG, from NOM_SG.
    relation!(POSSESSIVE_COM_PL_1SG, [NOM_SG], [], none, false, None),
    // POSSESSIVE_COM_PL_2SG, from POSSESSIVE_COM_PL_1SG.
    relation!(POSSESSIVE_COM_PL_2SG, [POSSESSIVE_COM_PL_1SG], [("~nI", "~sI")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_COM_PL_1PL, from POSSESSIVE_COM_PL_1SG.
    relation!(POSSESSIVE_COM_PL_1PL, [POSSESSIVE_COM_PL_1SG], [("~nI", "~mIV")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_COM_PL_2PL, from POSSESSIVE_COM_PL_1SG.
    relation!(POSSESSIVE_COM_PL_2PL, [POSSESSIVE_COM_PL_1SG], [("~i", "~nV")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_COM_PL_3, from POSSESSIVE_COM_PL_1SG.
    relation!(POSSESSIVE_COM_PL_3, [POSSESSIVE_COM_PL_1SG], [("~nI", "~Vn")], rules {
        "" => [0 5988],
    } listed {}, true, None),
];
