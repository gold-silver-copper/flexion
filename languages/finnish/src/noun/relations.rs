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
        "" => [0 5936],
    } listed {}, true, None),
    // GEN_PL, from NOM_SG.
    relation!(GEN_PL, [NOM_SG], [], none, false, None),
    // PAR_SG, from NOM_SG.
    relation!(PAR_SG, [NOM_SG], [("~", "~A"), ("~", "~a"), ("~", "~iA"), ("~", "~iä"), ("~", "~tA"), ("~", "~ta"), ("~", "~ttA"), ("~", "~ttÄ"), ("~", "~tÄ"), ("~", "~Ä"), ("~", "~ä"), ("~i", "~eA"), ("~i", "~eÄ"), ("~i", "~tA"), ("~i", "~tÄ"), ("~i", "~tä"), ("~mi", "~ntA"), ("~nen", "~stA"), ("~nen", "~stÄ"), ("~nen", "~stä"), ("~psi", "~stA"), ("~s", "~ttA"), ("~si", "~ttA"), ("~si", "~ttÄ"), ("~si", "~ttä")], rules {
        "" => [0 3500, 4 884, 17 728, 6 308, 21 194, 11 90, 14 63, 2 36, 23 36, 7 24, 8 14, 9 12, 12 11, 1 9, 16 8, 13 5, 5 4, 10 3, 15 3, 18 3, 20 3, 22 3, 3 2, 19 2, 24 2],
        "a" => [0 1183, 4 9, 1 4],
        "aa" => [4 9],
        "ga" => [1 4],
        "ja" => [0 196],
        "ka" => [0 232],
        "e" => [6 308, 7 24, 0 16, 4 7, 5 4, 8 1],
        "ee" => [4 6, 5 3, 8 1],
        "kke" => [0 2],
        "le" => [6 18, 0 4],
        "re" => [6 21],
        "sse" => [0 2],
        "te" => [6 67, 7 12],
        "iste" => [7 9, 6 8],
        "ue" => [6 23],
        "g" => [2 3],
        "i" => [0 1013, 11 90, 14 63, 23 36, 9 12, 12 11, 4 8, 16 8, 13 5, 10 3, 15 3, 20 3, 22 3, 1 2, 24 2],
        "ai" => [4 3],
        "di" => [0 16],
        "gi" => [0 14],
        "ohi" => [14 3],
        "ki" => [0 111, 11 33, 9 5, 12 1],
        "kki" => [0 87, 9 5],
        "erkki" => [0 6, 9 4],
        "lki" => [11 4],
        "rki" => [11 5],
        "tki" => [11 6, 12 1],
        "äki" => [11 6],
        "li" => [0 127, 14 24, 9 2, 13 2, 10 1],
        "ali" => [0 30],
        "ieli" => [14 5],
        "peli" => [0 4, 9 2],
        "lli" => [0 27],
        "oli" => [14 14, 0 10],
        "uoli" => [14 14, 0 1],
        "uuli" => [14 4, 0 1],
        "mi" => [0 45, 11 8, 16 8, 9 1, 10 1, 12 1],
        "imi" => [16 4, 11 3, 0 1, 12 1],
        "ni" => [0 78, 14 17, 11 1, 13 1],
        "ani" => [0 22],
        "eni" => [14 8, 0 6],
        "ieni" => [14 8],
        "uoni" => [14 4],
        "oi" => [4 2],
        "pi" => [0 46, 11 13],
        "ppi" => [0 43, 11 2],
        "ri" => [0 216, 14 14, 15 3, 1 2, 9 2, 13 1],
        "iri" => [0 6, 15 3, 13 1, 14 1],
        "uori" => [14 3, 0 2],
        "uuri" => [0 8, 14 6],
        "juuri" => [14 6],
        "yri" => [0 2, 1 2],
        "si" => [0 92, 23 36, 14 5, 11 3, 20 3, 22 3, 24 2, 9 1, 10 1],
        "esi" => [23 9, 0 2],
        "ksi" => [0 7, 11 2],
        "nsi" => [23 8, 0 1],
        "psi" => [0 3, 20 3, 11 1],
        "rsi" => [23 6, 22 2, 24 2, 0 1],
        "ssi" => [0 50, 9 1],
        "usi" => [23 7, 14 5, 0 1],
        "ti" => [0 219, 11 10, 12 4, 9 1],
        "hti" => [0 10, 11 10, 12 4],
        "ähti" => [11 8],
        "tti" => [0 124, 9 1],
        "vi" => [0 36, 11 21, 12 5],
        "iivi" => [0 11],
        "kivi" => [11 5, 12 3],
        "k" => [2 3, 3 1],
        "l" => [4 10, 2 2],
        "m" => [2 4],
        "n" => [17 728, 4 128, 2 9, 18 3, 8 2, 19 2],
        "en" => [17 728, 4 9, 2 3, 18 3, 19 2],
        "gen" => [2 2],
        "men" => [4 4],
        "nen" => [17 728, 18 3, 19 2],
        "sen" => [4 2],
        "ven" => [4 2],
        "in" => [4 114, 8 2],
        "on" => [2 5, 4 1],
        "o" => [0 508, 4 88],
        "ho" => [0 20],
        "io" => [4 83],
        "ko" => [0 117],
        "lo" => [0 60],
        "mo" => [0 23],
        "no" => [0 27],
        "ro" => [0 23],
        "so" => [0 20],
        "to" => [0 170],
        "p" => [2 3],
        "r" => [4 13, 2 6],
        "s" => [4 551, 21 194, 8 11, 2 2],
        "as" => [4 61],
        "es" => [4 16, 8 11, 2 1],
        "is" => [4 20],
        "os" => [4 41],
        "us" => [4 300, 21 138],
        "aus" => [4 78, 21 10],
        "eus" => [21 23, 4 1],
        "lus" => [4 12],
        "mus" => [4 18],
        "nus" => [4 22],
        "tus" => [4 139],
        "uus" => [21 96],
        "ys" => [4 95, 21 56],
        "eys" => [21 13],
        "nys" => [4 10],
        "tys" => [4 64],
        "yys" => [21 42],
        "äys" => [4 10],
        "äs" => [4 9],
        "ös" => [4 9],
        "t" => [4 5, 2 2],
        "u" => [0 351, 4 22],
        "ku" => [0 85],
        "lu" => [0 63],
        "pu" => [0 37],
        "su" => [0 41],
        "tu" => [0 51],
        "uu" => [4 21],
        "y" => [0 94, 4 5, 1 3],
        "yy" => [4 5],
        "ä" => [0 263, 4 11],
        "jä" => [0 59],
        "ää" => [4 11],
        "ö" => [0 72, 4 26],
        "iö" => [4 16],
        "kö" => [0 16],
        "tö" => [0 37],
        "yö" => [4 9],
    } listed {}, false, None),
    // PAR_PL, from NOM_SG.
    relation!(PAR_PL, [NOM_SG], [], none, false, None),
    // INE_SG, from NOM_PL.
    relation!(INE_SG, [NOM_PL], [("~t", "~ssA"), ("~t", "~ssa"), ("~t", "~ssÄ"), ("~t", "~ssä")], rules {
        "" => [0 5831, 2 82, 1 18, 3 5],
        "at" => [0 1242, 1 13],
        "gat" => [1 13],
        "et" => [0 2087, 2 70],
        "edet" => [0 5, 2 4],
        "hdet" => [0 10, 2 4],
        "udet" => [0 145],
        "eet" => [0 321, 2 25],
        "steet" => [0 27, 2 10],
        "pisteet" => [2 9, 0 3],
        "het" => [0 11, 2 11],
        "enet" => [0 13, 2 5],
        "iret" => [2 3, 0 2],
        "set" => [0 1213, 2 5],
        "rkit" => [0 16, 2 4],
        "yrit" => [0 2, 1 2],
        "ot" => [0 594],
        "ut" => [0 371],
        "yt" => [0 99, 1 3],
        "ät" => [0 285],
    } listed {}, true, None),
    // INE_PL, from ALL_PL.
    relation!(INE_PL, [ALL_PL], [("~lle", "~ssA"), ("~lle", "~ssa"), ("~lle", "~ssÄ"), ("~lle", "~ssä")], rules {
        "" => [0 5870, 2 88, 3 15, 1 6],
        "dille" => [0 42, 2 5],
        "ehdille" => [2 4, 0 1],
        "eille" => [0 1401, 2 42, 1 2],
        "yreille" => [0 2, 1 2],
        "steille" => [0 52, 2 10],
        "hille" => [0 18, 2 14],
        "lmille" => [0 36, 3 3],
        "nille" => [0 69, 2 6],
        "ienille" => [2 5, 0 3],
        "oille" => [0 1352],
        "irille" => [0 7, 3 3],
        "esille" => [0 7, 2 6],
        "ksille" => [0 672],
        "irsille" => [0 2, 3 2],
        "uille" => [0 380],
        "ville" => [0 88, 3 4, 2 2],
        "yille" => [0 99, 1 3],
    } listed {}, true, None),
    // ELA_SG, from INE_SG.
    relation!(ELA_SG, [INE_SG], [("~sa", "~ta"), ("~sä", "~tä")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // ELA_PL, from INE_PL.
    relation!(ELA_PL, [INE_PL], [("~sa", "~ta"), ("~sä", "~tä")], rules {
        "" => [0 4501, 1 1478],
        "a" => [0 4501],
        "ä" => [1 1478],
    } listed {}, true, None),
    // ILL_SG, from POSSESSIVE_ILL_SG_2SG.
    relation!(ILL_SG, [POSSESSIVE_ILL_SG_2SG], [("~si", "~n")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // ILL_PL, from NOM_SG.
    relation!(ILL_PL, [NOM_SG], [], none, false, None),
    // ADE_SG, from INE_SG.
    relation!(ADE_SG, [INE_SG], [("~ssa", "~lla"), ("~ssä", "~llä")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // ADE_PL, from INE_PL.
    relation!(ADE_PL, [INE_PL], [("~ssa", "~lla"), ("~ssä", "~llä")], rules {
        "" => [0 4501, 1 1478],
        "a" => [0 4501],
        "ä" => [1 1478],
    } listed {}, true, None),
    // ABL_SG, from INE_SG.
    relation!(ABL_SG, [INE_SG], [("~ssa", "~lta"), ("~ssä", "~ltä")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // ABL_PL, from INE_PL.
    relation!(ABL_PL, [INE_PL], [("~ssa", "~lta"), ("~ssä", "~ltä")], rules {
        "" => [0 4501, 1 1478],
        "a" => [0 4501],
        "ä" => [1 1478],
    } listed {}, true, None),
    // ALL_SG, from NOM_PL.
    relation!(ALL_SG, [NOM_PL], [("~t", "~lle")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // ALL_PL, from POSSESSIVE_COM_PL_1SG.
    relation!(ALL_PL, [POSSESSIVE_COM_PL_1SG], [], none, false, None),
    // ESS_SG, from PAR_SG.
    relation!(ESS_SG, [PAR_SG], [("~a", "~na"), ("~arta", "~tArenA"), ("~asta", "~kAAnA"), ("~asta", "~paana"), ("~detta", "~teVnA"), ("~dettä", "~teVnÄ"), ("~dinta", "~timena"), ("~dintä", "~timenä"), ("~etta", "~keVnA"), ("~etta", "~peVnA"), ("~etta", "~teVnA"), ("~että", "~keVnÄ"), ("~että", "~teVnÄ"), ("~gasta", "~kaana"), ("~inta", "~timena"), ("~intä", "~timenä"), ("~jetta", "~keVnA"), ("~jettä", "~keVnA"), ("~jinta", "~kimena"), ("~lettä", "~teVnA"), ("~masta", "~pAAnA"), ("~metta", "~peVnA"), ("~nerta", "~terVnA"), ("~netta", "~teVnA"), ("~nettä", "~teVnA"), ("~ninta", "~timena"), ("~nta", "~menA"), ("~ntä", "~menA"), ("~rasta", "~tAAnA"), ("~retta", "~teVnA"), ("~rettä", "~teVnA"), ("~sta", "~AnA"), ("~sta", "~ina"), ("~sta", "~ksenA"), ("~sta", "~psenA"), ("~stä", "~VnA"), ("~stä", "~hVnÄ"), ("~stä", "~ksenA"), ("~ta", "~enA"), ("~ta", "~nA"), ("~tta", "~enA"), ("~ttä", "~VnÄ"), ("~tä", "~enÄ"), ("~tä", "~nä"), ("~vetta", "~peVnA"), ("~vettä", "~pVVnA"), ("~yttä", "~eVnA"), ("~ä", "~nä"), ("~ärtä", "~tArenA"), ("~öntä", "~tömänä")], rules {
        "" => [0 2887, 47 778, 38 740, 33 356, 42 317, 39 129, 37 116, 40 113, 41 59, 26 53, 43 53, 8 26, 31 25, 10 23, 11 22, 4 21, 14 21, 12 19, 27 19, 36 17, 15 15, 2 12, 5 12, 23 10, 13 7, 1 6, 35 6, 24 5, 28 5, 7 4, 25 4, 29 4, 32 4, 44 4, 3 3, 6 3, 20 3, 30 3, 34 3, 45 3, 9 2, 16 2, 17 2, 18 2, 19 2, 21 2, 22 2, 46 2, 48 2, 49 2],
        "a" => [0 2887, 38 740, 33 356, 39 129, 40 113, 26 53, 8 26, 31 25, 10 23, 4 21, 14 21, 2 12, 23 10, 13 7, 1 6, 28 5, 25 4, 29 4, 32 4, 44 4, 3 3, 6 3, 20 3, 34 3, 9 2, 16 2, 18 2, 21 2, 22 2],
        "aa" => [0 1188],
        "ea" => [0 52],
        "ia" => [0 785],
        "oa" => [0 508],
        "ta" => [38 740, 33 356, 39 129, 40 113, 26 53, 8 26, 31 25, 10 23, 4 21, 14 21, 2 12, 23 10, 13 7, 1 6, 28 5, 25 4, 29 4, 32 4, 44 4, 3 3, 6 3, 20 3, 34 3, 9 2, 16 2, 18 2, 21 2, 22 2],
        "ata" => [39 9],
        "eta" => [39 4],
        "ita" => [39 5],
        "lta" => [38 24],
        "nta" => [26 53, 14 21, 38 11, 25 4, 6 3, 18 2],
        "enta" => [38 4],
        "inta" => [26 49, 14 21, 25 4, 6 3, 18 2],
        "ainta" => [26 16],
        "dinta" => [6 3],
        "jinta" => [18 2],
        "ninta" => [25 4, 26 1],
        "tinta" => [14 21, 26 15],
        "stinta" => [26 15],
        "ota" => [39 88],
        "rta" => [38 12, 1 6, 22 2],
        "tarta" => [1 6],
        "sta" => [38 530, 33 356, 31 25, 2 12, 13 7, 28 5, 32 4, 3 3, 20 3, 34 3],
        "asta" => [31 25, 2 12, 13 7, 38 6, 28 5, 3 3, 20 3, 33 3, 34 3],
        "gasta" => [13 7],
        "kasta" => [2 11, 38 3],
        "lasta" => [31 6, 34 3, 33 2],
        "masta" => [20 3],
        "pasta" => [3 3],
        "rasta" => [28 5, 31 3, 2 1],
        "sasta" => [31 6],
        "ista" => [38 496, 33 10, 32 4],
        "rista" => [32 2, 33 2],
        "sista" => [33 2],
        "osta" => [33 41, 38 18],
        "usta" => [33 300, 38 10],
        "tusta" => [33 139],
        "uusta" => [38 4],
        "tta" => [38 160, 40 113, 8 26, 10 23, 4 21, 23 10, 29 4, 44 4, 9 2, 16 2, 21 2],
        "etta" => [40 111, 8 26, 10 23, 4 21, 23 10, 29 4, 44 4, 9 2, 16 2, 21 2],
        "detta" => [4 21],
        "jetta" => [40 4, 16 2],
        "ketta" => [8 21, 40 1],
        "metta" => [40 4, 21 2],
        "netta" => [40 23, 23 10],
        "nnetta" => [23 10],
        "petta" => [9 2],
        "retta" => [40 9, 29 4],
        "setta" => [40 9],
        "tetta" => [10 23, 40 19],
        "itetta" => [10 10],
        "stetta" => [40 19],
        "uetta" => [40 23],
        "vetta" => [40 4, 44 4],
        "ntta" => [38 6],
        "rtta" => [38 6],
        "utta" => [38 145, 40 2],
        "uta" => [39 22],
        "ua" => [0 351],
        "ä" => [47 778, 42 317, 37 116, 41 59, 43 53, 11 22, 12 19, 27 19, 36 17, 15 15, 5 12, 35 6, 24 5, 7 4, 30 3, 45 3, 17 2, 19 2, 46 2, 48 2, 49 2],
        "eä" => [47 66],
        "iä" => [47 283],
        "tä" => [42 317, 37 116, 41 59, 43 53, 11 22, 12 19, 27 19, 36 17, 15 15, 5 12, 35 6, 24 5, 7 4, 30 3, 45 3, 17 2, 19 2, 46 2, 48 2, 49 2],
        "etä" => [43 8],
        "itä" => [43 3],
        "ltä" => [42 10],
        "ntä" => [27 19, 42 16, 15 15, 7 4, 49 2],
        "entä" => [42 13, 27 1],
        "intä" => [27 17, 15 15, 7 4, 42 1],
        "dintä" => [7 4],
        "tintä" => [15 15, 27 4],
        "äintä" => [27 7],
        "öntä" => [49 2],
        "rtä" => [42 7, 48 2],
        "stä" => [42 208, 37 116, 36 17, 35 6],
        "estä" => [36 17, 37 6, 35 1],
        "iestä" => [36 17],
        "istä" => [42 202, 37 5],
        "mistä" => [42 175],
        "ystä" => [37 95, 42 1],
        "ästä" => [35 5, 42 3, 37 1],
        "östä" => [37 9, 42 2],
        "ttä" => [42 75, 41 59, 11 22, 12 19, 5 12, 24 5, 30 3, 45 3, 17 2, 19 2, 46 2],
        "että" => [41 58, 11 22, 12 19, 5 12, 42 9, 24 5, 30 3, 45 3, 17 2, 19 2],
        "dettä" => [5 12],
        "kettä" => [11 19],
        "lettä" => [41 7, 19 2],
        "nettä" => [41 10, 24 5],
        "rettä" => [41 5, 30 3],
        "tettä" => [12 19, 41 18],
        "itettä" => [12 12],
        "stettä" => [41 18],
        "vettä" => [42 7, 45 3],
        "yttä" => [42 57, 46 2],
        "ytä" => [43 5],
        "ätä" => [43 11],
        "ötä" => [43 26],
        "yä" => [47 94],
        "ää" => [47 263],
        "öä" => [47 72],
    } listed {
        27 => [
            "lientä",
        ],
        40 => [
            "airutta", "olutta",
        ],
        41 => [
            "venättä",
        ],
    }, true, None),
    // ESS_PL, from INE_PL.
    relation!(ESS_PL, [INE_PL], [], none, false, None),
    // TRA_SG, from NOM_PL.
    relation!(TRA_SG, [NOM_PL], [("~t", "~ksi")], rules {
        "" => [0 5934],
    } listed {}, true, None),
    // TRA_PL, from ALL_PL.
    relation!(TRA_PL, [ALL_PL], [("~lle", "~ksI")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // ABE_SG, from INE_SG.
    relation!(ABE_SG, [INE_SG], [("~ssa", "~tta"), ("~ssä", "~ttä")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // ABE_PL, from INE_PL.
    relation!(ABE_PL, [INE_PL], [("~ssa", "~tta"), ("~ssä", "~ttä")], rules {
        "" => [0 4501, 1 1478],
        "a" => [0 4501],
        "ä" => [1 1478],
    } listed {}, true, None),
    // INS_SG, from GEN_SG.
    relation!(INS_SG, [GEN_SG], [("~", "~")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // INS_PL, from ALL_PL.
    relation!(INS_PL, [ALL_PL], [("~lle", "~n")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // COM_SG, from NOM_SG. Few or no words have it: as it is.
    relation!(COM_SG, [NOM_SG], [], none, true, Some((NOM_SG, NOM_SG))),
    // COM_PL, from ESS_PL. Few or no words have it: changed as POSSESSIVE_ESS_PL_3 is into POSSESSIVE_COM_PL_3.
    relation!(COM_PL, [ESS_PL], [("~aan", "~eVn"), ("~ään", "~eVn")], rules {
        "" => [0 4505, 1 1481],
        "an" => [0 4505],
        "än" => [1 1481],
    } listed {}, false, Some((POSSESSIVE_ESS_PL_3, POSSESSIVE_COM_PL_3))),
    // POSSESSIVE_NOM_SG_1SG, from NOM_SG.
    relation!(POSSESSIVE_NOM_SG_1SG, [NOM_SG], [("~", "~Vni"), ("~", "~eni"), ("~", "~inI"), ("~", "~ni"), ("~ar", "~tAreni"), ("~as", "~kAAni"), ("~as", "~paani"), ("~din", "~timeni"), ("~e", "~keVni"), ("~e", "~peVni"), ("~e", "~teVni"), ("~gas", "~kaani"), ("~i", "~eni"), ("~i", "~jVni"), ("~in", "~timeni"), ("~je", "~keVni"), ("~jin", "~kimeni"), ("~le", "~teVni"), ("~mas", "~pAAni"), ("~me", "~peVni"), ("~n", "~meni"), ("~ne", "~teVni"), ("~nen", "~seni"), ("~ner", "~terVni"), ("~nin", "~timeni"), ("~ras", "~tAAni"), ("~re", "~teVni"), ("~s", "~Vni"), ("~s", "~hVnI"), ("~s", "~ini"), ("~s", "~kseni"), ("~s", "~teni"), ("~si", "~teni"), ("~t", "~eni"), ("~ve", "~peVni"), ("~yt", "~eVni"), ("~är", "~tAreni"), ("~ön", "~tömäni")], rules {
        "" => [3 3706, 22 733, 30 472, 0 217, 31 194, 12 184, 20 64, 8 48, 10 42, 32 42, 2 36, 14 36, 27 31, 28 17, 21 15, 5 12, 7 7, 11 7, 26 7, 34 7, 4 6, 24 5, 25 5, 1 4, 15 4, 29 4, 6 3, 17 3, 18 3, 23 3, 9 2, 13 2, 16 2, 19 2, 33 2, 35 2, 36 2, 37 2],
        "a" => [3 1196],
        "e" => [0 202, 8 48, 10 42, 3 28, 21 15, 26 7, 34 7, 15 4, 17 3, 9 2, 19 2],
        "de" => [0 33, 3 1],
        "ee" => [3 10],
        "he" => [0 13, 8 1],
        "je" => [0 6, 15 4],
        "ke" => [8 40, 3 2, 0 1],
        "kke" => [3 2],
        "le" => [0 15, 3 4, 17 3],
        "lle" => [17 3, 3 2],
        "me" => [0 10, 19 2, 3 1],
        "ne" => [0 33, 21 15, 3 2],
        "ine" => [0 20],
        "nne" => [21 15, 3 1],
        "oe" => [8 3],
        "pe" => [9 2],
        "re" => [0 14, 26 7],
        "rre" => [26 7],
        "se" => [0 10, 3 2],
        "te" => [10 42, 0 37],
        "ate" => [10 7],
        "ite" => [10 22],
        "ste" => [0 37],
        "ue" => [0 23],
        "ve" => [34 7, 0 4],
        "g" => [2 2, 0 1],
        "i" => [3 1038, 12 184, 32 42, 13 2],
        "di" => [3 16],
        "gi" => [3 14],
        "hi" => [12 5, 3 4],
        "ki" => [3 116, 12 34],
        "kki" => [3 92],
        "lki" => [12 4],
        "rki" => [12 5],
        "tki" => [12 7],
        "äki" => [12 6],
        "li" => [3 130, 12 26, 13 2],
        "ali" => [3 30],
        "ieli" => [12 5],
        "veli" => [3 4, 13 2],
        "lli" => [3 27],
        "oli" => [12 14, 3 10],
        "uoli" => [12 14, 3 1],
        "uuli" => [12 4, 3 1],
        "mi" => [3 47, 12 17],
        "imi" => [12 8, 3 1],
        "ni" => [3 78, 12 19],
        "ani" => [3 22],
        "eni" => [12 8, 3 6],
        "ieni" => [12 8],
        "uoni" => [12 4],
        "mpi" => [12 3],
        "ri" => [3 220, 12 19],
        "iri" => [3 6, 12 5],
        "uuri" => [3 8, 12 6],
        "juuri" => [12 6],
        "si" => [3 94, 32 42, 12 11],
        "esi" => [32 9, 3 2],
        "nsi" => [32 8, 3 1],
        "psi" => [12 4, 3 3],
        "rsi" => [32 10, 3 1],
        "ssi" => [3 51],
        "usi" => [32 7, 12 5, 3 1],
        "ti" => [3 220, 12 14],
        "hti" => [12 14, 3 10],
        "ähti" => [12 8],
        "tti" => [3 125],
        "vi" => [3 36, 12 26],
        "iivi" => [3 11],
        "kivi" => [12 8],
        "k" => [2 4],
        "l" => [0 4, 1 4, 2 2],
        "al" => [1 4],
        "m" => [2 4],
        "n" => [22 733, 20 64, 14 36, 0 9, 2 9, 7 7, 24 5, 16 2, 37 2],
        "en" => [22 733, 0 9, 2 3],
        "gen" => [2 2],
        "men" => [0 4],
        "nen" => [22 733],
        "sen" => [0 2],
        "ven" => [0 2],
        "in" => [20 62, 14 36, 7 7, 24 5, 16 2],
        "ain" => [20 15],
        "din" => [7 7],
        "jin" => [16 2],
        "nin" => [24 5, 20 1],
        "sin" => [20 10],
        "tin" => [14 36, 20 19],
        "itin" => [14 16],
        "stin" => [20 19],
        "äin" => [20 7],
        "on" => [2 5],
        "ön" => [37 2],
        "o" => [3 596],
        "p" => [2 3],
        "r" => [2 6, 4 6, 23 3, 36 2],
        "ar" => [4 6, 2 2],
        "er" => [23 3, 2 2],
        "är" => [36 2],
        "s" => [30 472, 31 194, 27 31, 28 17, 5 12, 11 7, 25 5, 29 4, 6 3, 18 3, 2 2],
        "as" => [27 25, 5 12, 11 7, 25 5, 6 3, 18 3, 30 3],
        "gas" => [11 7],
        "kas" => [5 11],
        "mas" => [18 3],
        "pas" => [6 3],
        "ras" => [25 5, 27 3, 5 1],
        "sas" => [27 6],
        "es" => [28 17, 30 8, 2 1, 27 1],
        "ies" => [28 17],
        "nes" => [30 5],
        "is" => [30 15, 29 4],
        "os" => [30 41],
        "us" => [30 300, 31 138],
        "aus" => [30 78, 31 10],
        "eus" => [31 23, 30 1],
        "lus" => [30 12],
        "mus" => [30 18],
        "nus" => [30 22],
        "tus" => [30 139],
        "uus" => [31 96],
        "ys" => [30 95, 31 56],
        "eys" => [31 13],
        "nys" => [30 10],
        "tys" => [30 64],
        "yys" => [31 42],
        "äys" => [30 10],
        "äs" => [27 5, 30 1],
        "ös" => [30 9],
        "t" => [2 2, 33 2, 35 2],
        "u" => [3 373],
        "y" => [3 102],
        "ä" => [3 274],
        "ö" => [3 98],
    } listed {
        33 => [
            "airut", "olut",
        ],
    }, false, None),
    // POSSESSIVE_NOM_SG_2SG, from POSSESSIVE_NOM_SG_1SG.
    relation!(POSSESSIVE_NOM_SG_2SG, [POSSESSIVE_NOM_SG_1SG], [("~ni", "~si")], rules {
        "" => [0 5953],
    } listed {}, true, None),
    // POSSESSIVE_NOM_SG_1PL, from POSSESSIVE_NOM_SG_1SG.
    relation!(POSSESSIVE_NOM_SG_1PL, [POSSESSIVE_NOM_SG_1SG], [("~ni", "~mme")], rules {
        "" => [0 5953],
    } listed {}, true, None),
    // POSSESSIVE_NOM_SG_2PL, from POSSESSIVE_NOM_SG_1SG.
    relation!(POSSESSIVE_NOM_SG_2PL, [POSSESSIVE_NOM_SG_1SG], [("~i", "~ne")], rules {
        "" => [0 5953],
    } listed {}, true, None),
    // POSSESSIVE_NOM_SG_3, from ESS_SG.
    relation!(POSSESSIVE_NOM_SG_3, [ESS_SG], [("~a", "~sa"), ("~ä", "~sä")], rules {
        "" => [0 4484, 1 1466],
        "a" => [0 4484],
        "ä" => [1 1466],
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
    relation!(POSSESSIVE_GEN_PL_1SG, [GEN_PL], [("~", "~i"), ("~iden", "~ni"), ("~ien", "~eVni")], rules {
        "" => [0 5973, 2 13, 1 2],
        "leiden" => [0 16, 1 2],
        "ien" => [0 2257, 2 13],
        "lien" => [0 163, 2 8],
        "malien" => [0 4, 2 4],
        "erien" => [0 63, 2 4],
        "jen" => [0 1588],
        "ten" => [0 1281],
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
        "" => [0 5878, 2 104, 1 6],
        "den" => [0 824, 2 25],
        "eiden" => [0 335, 2 25],
        "steiden" => [0 28, 2 10],
        "oiden" => [0 301],
        "hien" => [0 16, 2 4],
        "erkkien" => [0 6, 2 4],
        "ilmien" => [0 6, 2 4],
        "iirien" => [0 6, 2 3],
        "yrien" => [0 10, 1 3],
        "esien" => [0 10, 2 6],
        "ehtien" => [2 4, 0 2],
        "kivien" => [0 5, 2 3],
        "jen" => [0 1585, 1 3],
        "yjen" => [0 94, 1 3],
        "nten" => [0 10, 2 5],
        "esten" => [0 14, 2 11],
        "usten" => [0 305],
    } listed {
        2 => [
            "isojenveljien",
        ],
    }, true, None),
    // POSSESSIVE_PAR_SG_1SG, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_1SG, [PAR_SG], [("~", "~ni")], rules {
        "" => [0 5953],
    } listed {}, true, None),
    // POSSESSIVE_PAR_SG_2SG, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_2SG, [PAR_SG], [("~", "~si")], rules {
        "" => [0 5953],
    } listed {}, true, None),
    // POSSESSIVE_PAR_SG_1PL, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_1PL, [PAR_SG], [("~", "~mIe")], rules {
        "" => [0 5953],
    } listed {}, true, None),
    // POSSESSIVE_PAR_SG_2PL, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_2PL, [PAR_SG], [("~", "~nne")], rules {
        "" => [0 5953],
    } listed {}, true, None),
    // POSSESSIVE_PAR_SG_3, from PAR_SG.
    relation!(POSSESSIVE_PAR_SG_3, [PAR_SG], [("~", "~An"), ("~", "~nsA"), ("~a", "~tAAn"), ("~ä", "~tAAn")], rules {
        "" => [0 4501, 1 1446, 2 4, 3 2],
        "a" => [0 3298, 1 1185, 2 4],
        "aa" => [1 1185, 2 4],
        "eaa" => [2 4, 1 1],
        "ea" => [0 52],
        "ia" => [0 785],
        "oa" => [0 508],
        "ta" => [0 1599],
        "ua" => [0 351],
        "ä" => [0 1203, 1 261, 3 2],
        "eä" => [0 67],
        "iä" => [0 283],
        "tä" => [0 687],
        "yä" => [0 94],
        "ää" => [1 261, 3 2],
        "eää" => [3 2],
        "öä" => [0 72],
    } listed {}, true, None),
    // POSSESSIVE_PAR_PL_1SG, from PAR_PL.
    relation!(POSSESSIVE_PAR_PL_1SG, [PAR_PL], [("~", "~ni"), ("~ia", "~eAni"), ("~ia", "~ettAni"), ("~ita", "~AtAni"), ("~itä", "~AtAni"), ("~iä", "~VttAni")], rules {
        "" => [0 5959, 2 10, 1 7, 3 4, 5 3, 4 2],
        "ia" => [0 1678, 2 10, 1 7],
        "lia" => [0 37, 2 7],
        "alia" => [2 5, 0 2],
        "mia" => [0 159, 1 7],
        "ria" => [0 40, 2 3],
        "sia" => [0 1070],
        "ja" => [0 1958],
        "ta" => [0 849, 3 4],
        "lkeita" => [0 2, 3 2],
        "opeita" => [3 2, 0 1],
        "ä" => [0 1474, 5 3, 4 2],
        "riä" => [0 35, 5 2],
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
        "" => [0 5949],
    } listed {}, true, None),
    // POSSESSIVE_INE_SG_2SG, from INE_SG.
    relation!(POSSESSIVE_INE_SG_2SG, [INE_SG], [("~", "~si")], rules {
        "" => [0 5949],
    } listed {}, true, None),
    // POSSESSIVE_INE_SG_1PL, from INE_SG.
    relation!(POSSESSIVE_INE_SG_1PL, [INE_SG], [("~", "~mIe")], rules {
        "" => [0 5949],
    } listed {}, true, None),
    // POSSESSIVE_INE_SG_2PL, from INE_SG.
    relation!(POSSESSIVE_INE_SG_2PL, [INE_SG], [("~", "~nne")], rules {
        "" => [0 5949],
    } listed {}, true, None),
    // POSSESSIVE_INE_SG_3, from INE_SG.
    relation!(POSSESSIVE_INE_SG_3, [INE_SG], [("~", "~An")], rules {
        "" => [0 5949],
    } listed {}, true, None),
    // POSSESSIVE_INE_PL_1SG, from INE_PL.
    relation!(POSSESSIVE_INE_PL_1SG, [INE_PL], [("~", "~ni"), ("~issa", "~eessani"), ("~issä", "~VVssAni"), ("~issä", "~ssAni")], rules {
        "" => [0 5966, 1 10, 2 3, 3 2],
        "a" => [0 4492, 1 10],
        "lissa" => [0 42, 1 7],
        "alissa" => [1 5, 0 2],
        "rissa" => [0 39, 1 3],
        "ä" => [0 1474, 2 3, 3 2],
        "peleissä" => [0 4, 3 2],
        "erissä" => [0 6, 2 2],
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
    // POSSESSIVE_ELA_SG_1SG, from INE_SG.
    relation!(POSSESSIVE_ELA_SG_1SG, [INE_SG], [("~sa", "~tani"), ("~sä", "~täni")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ELA_SG_2SG, from INE_SG.
    relation!(POSSESSIVE_ELA_SG_2SG, [INE_SG], [("~sa", "~tasi"), ("~sä", "~täsi")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ELA_SG_1PL, from INE_SG.
    relation!(POSSESSIVE_ELA_SG_1PL, [INE_SG], [("~sa", "~tamme"), ("~sä", "~tämme")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ELA_SG_2PL, from INE_SG.
    relation!(POSSESSIVE_ELA_SG_2PL, [INE_SG], [("~sa", "~tanne"), ("~sä", "~tänne")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ELA_SG_3, from INE_SG.
    relation!(POSSESSIVE_ELA_SG_3, [INE_SG], [("~sa", "~taAn"), ("~sä", "~täAn")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ELA_PL_1SG, from INE_PL.
    relation!(POSSESSIVE_ELA_PL_1SG, [INE_PL], [("~issa", "~eestani"), ("~issä", "~VVstAni"), ("~issä", "~stAni"), ("~sa", "~tani"), ("~sä", "~täni")], rules {
        "" => [3 4491, 4 1473, 0 10, 1 3, 2 2],
        "a" => [3 4491, 0 10],
        "lissa" => [3 42, 0 7],
        "alissa" => [0 5, 3 2],
        "rissa" => [3 39, 0 3],
        "ä" => [4 1473, 1 3, 2 2],
        "peleissä" => [4 4, 2 2],
        "erissä" => [4 6, 1 2],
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
    // POSSESSIVE_ELA_PL_3, from INE_PL.
    relation!(POSSESSIVE_ELA_PL_3, [INE_PL], [("~sa", "~taAn"), ("~sä", "~täAn")], rules {
        "" => [0 4501, 1 1478],
        "a" => [0 4501],
        "ä" => [1 1478],
    } listed {}, true, None),
    // POSSESSIVE_ILL_SG_1SG, from POSSESSIVE_ILL_SG_2SG.
    relation!(POSSESSIVE_ILL_SG_1SG, [POSSESSIVE_ILL_SG_2SG], [("~si", "~ni")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_ILL_SG_2SG, from NOM_SG.
    relation!(POSSESSIVE_ILL_SG_2SG, [NOM_SG], [("~", "~VVsi"), ("~", "~VsVVsi"), ("~", "~Vsi"), ("~", "~asi"), ("~", "~eVsVVsi"), ("~", "~hVsi"), ("~", "~iIsI"), ("~", "~isi"), ("~", "~seVsi"), ("~ar", "~tAreVsi"), ("~as", "~kAAseVsi"), ("~as", "~paaseesi"), ("~din", "~timeesi"), ("~e", "~keVsVVsi"), ("~e", "~peVsVVsi"), ("~e", "~teVsVVsi"), ("~gas", "~kaaseesi"), ("~i", "~eVsi"), ("~in", "~timeesi"), ("~je", "~keVsVVsi"), ("~jin", "~kimeesi"), ("~le", "~teVsVVsi"), ("~mas", "~pAAseVsi"), ("~me", "~peVsVVsi"), ("~n", "~meVsi"), ("~ne", "~teVsVVsi"), ("~nen", "~seVsi"), ("~ner", "~tereeseesi"), ("~nin", "~timeesi"), ("~ras", "~tAAseVsi"), ("~re", "~teVsVVsi"), ("~s", "~AseVsi"), ("~s", "~hVVsI"), ("~s", "~iseesi"), ("~s", "~kseVsi"), ("~s", "~teVsi"), ("~si", "~teVsi"), ("~t", "~eVsi"), ("~ve", "~peVsVVsi"), ("~yt", "~eVsVVsi"), ("~är", "~tAreVsi"), ("~ön", "~tömääsi")], rules {
        "" => [2 2591, 7 1030, 26 733, 34 472, 1 202, 35 194, 17 184, 5 73, 24 64, 13 48, 15 42, 36 40, 6 38, 18 36, 31 30, 32 17, 25 15, 10 12, 0 11, 12 7, 16 7, 30 7, 38 7, 4 6, 9 6, 8 5, 28 5, 29 5, 3 4, 19 4, 33 4, 11 3, 21 3, 22 3, 27 3, 14 2, 20 2, 23 2, 37 2, 39 2, 40 2, 41 2],
        "a" => [2 1182, 5 8, 3 4, 8 1],
        "aa" => [5 8, 8 1],
        "ga" => [3 4],
        "ja" => [2 196],
        "ka" => [2 232],
        "e" => [1 202, 13 48, 15 42, 2 16, 25 15, 5 11, 30 7, 38 7, 19 4, 21 3, 14 2, 23 2],
        "de" => [1 33],
        "ee" => [5 10],
        "he" => [1 13, 13 1],
        "je" => [1 6, 19 4],
        "ke" => [13 40, 2 2, 1 1],
        "kke" => [2 2],
        "le" => [1 15, 2 4, 21 3],
        "lle" => [21 3, 2 2],
        "me" => [1 10, 23 2, 2 1],
        "ne" => [1 33, 25 15, 2 2],
        "ine" => [1 20],
        "nne" => [25 15, 2 1],
        "oe" => [13 3],
        "pe" => [14 2],
        "re" => [1 14, 30 7],
        "rre" => [30 7],
        "se" => [1 10, 2 2],
        "te" => [15 42, 1 37],
        "ate" => [15 7],
        "ite" => [15 22],
        "ste" => [1 37],
        "ue" => [1 23],
        "ve" => [38 7, 1 4],
        "g" => [6 3],
        "h" => [6 2],
        "i" => [7 1030, 17 184, 36 40, 5 8],
        "ai" => [5 3],
        "di" => [7 16],
        "gi" => [7 14],
        "hi" => [17 5, 7 4],
        "ki" => [7 116, 17 34],
        "kki" => [7 92],
        "lki" => [17 4],
        "rki" => [17 5],
        "tki" => [17 7],
        "äki" => [17 6],
        "li" => [7 130, 17 26],
        "ali" => [7 30],
        "ieli" => [17 5],
        "lli" => [7 27],
        "oli" => [17 14, 7 10],
        "uoli" => [17 14, 7 1],
        "uuli" => [17 4, 7 1],
        "mi" => [7 47, 17 17],
        "imi" => [17 8, 7 1],
        "ni" => [7 78, 17 19],
        "ani" => [7 22],
        "eni" => [17 8, 7 6],
        "ieni" => [17 8],
        "uoni" => [17 4],
        "oi" => [5 2],
        "pi" => [7 46, 17 13],
        "ppi" => [7 43, 17 2],
        "ri" => [7 220, 17 19],
        "iri" => [7 6, 17 5],
        "uuri" => [7 8, 17 6],
        "juuri" => [17 6],
        "si" => [7 94, 36 40, 17 11],
        "esi" => [36 8, 7 2],
        "nsi" => [36 8, 7 1],
        "psi" => [17 4, 7 3],
        "rsi" => [36 10, 7 1],
        "ssi" => [7 51],
        "usi" => [36 7, 17 5, 7 1],
        "ti" => [7 220, 17 14],
        "hti" => [17 14, 7 10],
        "ähti" => [17 8],
        "tti" => [7 125],
        "vi" => [7 36, 17 26],
        "iivi" => [7 11],
        "kivi" => [17 8],
        "k" => [6 4],
        "l" => [4 6, 0 2, 6 2],
        "m" => [6 4],
        "n" => [26 733, 24 64, 18 36, 0 9, 6 9, 12 7, 28 5, 20 2, 41 2],
        "en" => [26 733, 0 9, 6 3],
        "gen" => [6 2],
        "men" => [0 4],
        "nen" => [26 733],
        "sen" => [0 2],
        "ven" => [0 2],
        "in" => [24 62, 18 36, 12 7, 28 5, 20 2],
        "ain" => [24 15],
        "din" => [12 7],
        "jin" => [20 2],
        "nin" => [28 5, 24 1],
        "sin" => [24 10],
        "tin" => [18 36, 24 19],
        "itin" => [18 16],
        "stin" => [24 19],
        "äin" => [24 7],
        "on" => [6 5],
        "ön" => [41 2],
        "o" => [2 594, 5 2],
        "p" => [6 3],
        "r" => [6 6, 9 6, 27 3, 40 2],
        "ar" => [9 6, 6 2],
        "er" => [27 3, 6 2],
        "är" => [40 2],
        "s" => [34 472, 35 194, 31 30, 32 17, 10 12, 16 7, 29 5, 33 4, 11 3, 22 3, 6 2],
        "as" => [31 25, 10 12, 16 7, 29 5, 11 3, 22 3, 34 3],
        "gas" => [16 7],
        "kas" => [10 11],
        "mas" => [22 3],
        "pas" => [11 3],
        "ras" => [29 5, 31 3, 10 1],
        "sas" => [31 6],
        "es" => [32 17, 34 8, 6 1],
        "ies" => [32 17],
        "nes" => [34 5],
        "is" => [34 15, 33 4],
        "os" => [34 41],
        "us" => [34 300, 35 138],
        "aus" => [34 78, 35 10],
        "eus" => [35 23, 34 1],
        "lus" => [34 12],
        "mus" => [34 18],
        "nus" => [34 22],
        "tus" => [34 139],
        "uus" => [35 96],
        "ys" => [34 95, 35 56],
        "eys" => [35 13],
        "nys" => [34 10],
        "tys" => [34 64],
        "yys" => [35 42],
        "äys" => [34 10],
        "äs" => [31 5, 34 1],
        "ös" => [34 9],
        "t" => [6 2, 37 2, 39 2],
        "u" => [2 351, 5 18, 8 4],
        "ku" => [2 85],
        "lu" => [2 63],
        "pu" => [2 37],
        "su" => [2 41],
        "tu" => [2 51],
        "uu" => [5 17, 8 4],
        "y" => [2 97, 5 5],
        "yy" => [5 5],
        "ä" => [2 263, 5 11],
        "jä" => [2 59],
        "ää" => [5 11],
        "ö" => [2 88, 5 10],
        "tö" => [2 37],
        "yö" => [5 9],
    } listed {
        37 => [
            "airut", "olut",
        ],
    }, false, None),
    // POSSESSIVE_ILL_SG_1PL, from POSSESSIVE_ILL_SG_2SG.
    relation!(POSSESSIVE_ILL_SG_1PL, [POSSESSIVE_ILL_SG_2SG], [("~si", "~mIe")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_ILL_SG_2PL, from POSSESSIVE_ILL_SG_2SG.
    relation!(POSSESSIVE_ILL_SG_2PL, [POSSESSIVE_ILL_SG_2SG], [("~si", "~nne")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_ILL_SG_3, from ILL_SG.
    relation!(POSSESSIVE_ILL_SG_3, [ILL_SG], [("~", "~sA"), ("~", "~sa"), ("~", "~sÄ"), ("~", "~sä")], rules {
        "" => [0 5859, 2 83, 1 5, 3 5],
        "an" => [0 1198],
        "en" => [0 2166, 2 71],
        "heen" => [0 11, 2 11],
        "eneen" => [0 13, 2 5],
        "ireen" => [2 3, 0 2],
        "seen" => [0 1615, 2 29],
        "eseen" => [0 325, 2 24],
        "kseen" => [0 474],
        "eteen" => [0 5, 2 4],
        "hteen" => [0 10, 2 4],
        "uteen" => [0 145],
        "veen" => [0 21, 2 5],
        "rkkiin" => [0 16, 2 4],
        "yriin" => [0 2, 1 2],
        "on" => [0 596],
        "un" => [0 369],
        "yn" => [0 99, 1 3],
        "än" => [0 276],
    } listed {
        2 => [
            "isoonveljeen",
        ],
    }, true, None),
    // POSSESSIVE_ILL_PL_1SG, from ILL_PL.
    relation!(POSSESSIVE_ILL_PL_1SG, [ILL_PL], [("~", "~I"), ("~ihin", "~VseVni")], rules {
        "" => [0 5980, 1 8],
        "ileihin" => [0 8, 1 2],
        "iin" => [0 2910],
    } listed {}, true, None),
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
        "" => [0 5878, 2 89, 3 15, 1 6],
        "hin" => [0 3055, 2 18, 1 5],
        "keihin" => [0 116, 2 6],
        "yreihin" => [0 2, 1 2],
        "oihin" => [0 1340],
        "yihin" => [0 99, 1 3],
        "iin" => [0 2823, 2 71, 3 15, 1 1],
        "hiin" => [0 17, 2 14],
        "lmiin" => [0 36, 3 3],
        "eniin" => [0 14, 2 5],
        "iriin" => [0 7, 3 3],
        "esiin" => [0 7, 2 6],
        "eisiin" => [0 327, 2 24],
        "misiin" => [0 608, 2 2, 3 2],
        "ksiin" => [0 672],
        "irsiin" => [0 2, 3 2],
        "ehtiin" => [2 4, 0 1],
        "iviin" => [0 14, 3 3],
    } listed {
        2 => [
            "isoihinveljiin",
        ],
    }, true, None),
    // POSSESSIVE_ADE_SG_1SG, from INE_SG.
    relation!(POSSESSIVE_ADE_SG_1SG, [INE_SG], [("~ssa", "~llani"), ("~ssä", "~lläni")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ADE_SG_2SG, from INE_SG.
    relation!(POSSESSIVE_ADE_SG_2SG, [INE_SG], [("~ssa", "~llasi"), ("~ssä", "~lläsi")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ADE_SG_1PL, from INE_SG.
    relation!(POSSESSIVE_ADE_SG_1PL, [INE_SG], [("~ssa", "~llamme"), ("~ssä", "~llämme")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ADE_SG_2PL, from INE_SG.
    relation!(POSSESSIVE_ADE_SG_2PL, [INE_SG], [("~ssa", "~llanne"), ("~ssä", "~llänne")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ADE_SG_3, from INE_SG.
    relation!(POSSESSIVE_ADE_SG_3, [INE_SG], [("~ssa", "~llaan"), ("~ssä", "~lläAn")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ADE_PL_1SG, from INE_PL.
    relation!(POSSESSIVE_ADE_PL_1SG, [INE_PL], [("~issa", "~eellani"), ("~issä", "~VVllAni"), ("~issä", "~llAni"), ("~ssa", "~llani"), ("~ssä", "~lläni")], rules {
        "" => [3 4491, 4 1473, 0 10, 1 3, 2 2],
        "a" => [3 4491, 0 10],
        "lissa" => [3 42, 0 7],
        "alissa" => [0 5, 3 2],
        "rissa" => [3 39, 0 3],
        "ä" => [4 1473, 1 3, 2 2],
        "peleissä" => [4 4, 2 2],
        "erissä" => [4 6, 1 2],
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
    // POSSESSIVE_ADE_PL_3, from INE_PL.
    relation!(POSSESSIVE_ADE_PL_3, [INE_PL], [("~ssa", "~llaAn"), ("~ssä", "~lläAn")], rules {
        "" => [0 4501, 1 1478],
        "a" => [0 4501],
        "ä" => [1 1478],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_1SG, from INE_SG.
    relation!(POSSESSIVE_ABL_SG_1SG, [INE_SG], [("~ssa", "~ltani"), ("~ssä", "~ltäni")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_2SG, from INE_SG.
    relation!(POSSESSIVE_ABL_SG_2SG, [INE_SG], [("~ssa", "~ltasi"), ("~ssä", "~ltäsi")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_1PL, from INE_SG.
    relation!(POSSESSIVE_ABL_SG_1PL, [INE_SG], [("~ssa", "~ltamme"), ("~ssä", "~ltämme")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_2PL, from INE_SG.
    relation!(POSSESSIVE_ABL_SG_2PL, [INE_SG], [("~ssa", "~ltanne"), ("~ssä", "~ltänne")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABL_SG_3, from INE_SG.
    relation!(POSSESSIVE_ABL_SG_3, [INE_SG], [("~ssa", "~ltaan"), ("~ssä", "~ltäAn")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABL_PL_1SG, from INE_PL.
    relation!(POSSESSIVE_ABL_PL_1SG, [INE_PL], [("~issa", "~eeltani"), ("~issä", "~VVltAni"), ("~issä", "~ltAni"), ("~ssa", "~ltani"), ("~ssä", "~ltäni")], rules {
        "" => [3 4491, 4 1473, 0 10, 1 3, 2 2],
        "a" => [3 4491, 0 10],
        "lissa" => [3 42, 0 7],
        "alissa" => [0 5, 3 2],
        "rissa" => [3 39, 0 3],
        "ä" => [4 1473, 1 3, 2 2],
        "peleissä" => [4 4, 2 2],
        "erissä" => [4 6, 1 2],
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
    // POSSESSIVE_ABL_PL_3, from INE_PL.
    relation!(POSSESSIVE_ABL_PL_3, [INE_PL], [("~ssa", "~ltaAn"), ("~ssä", "~ltäAn")], rules {
        "" => [0 4501, 1 1478],
        "a" => [0 4501],
        "ä" => [1 1478],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_1SG, from NOM_PL.
    relation!(POSSESSIVE_ALL_SG_1SG, [NOM_PL], [("~t", "~lleni")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_2SG, from NOM_PL.
    relation!(POSSESSIVE_ALL_SG_2SG, [NOM_PL], [("~t", "~llesi")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_1PL, from NOM_PL.
    relation!(POSSESSIVE_ALL_SG_1PL, [NOM_PL], [("~t", "~llemme")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_2PL, from NOM_PL.
    relation!(POSSESSIVE_ALL_SG_2PL, [NOM_PL], [("~t", "~llenne")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_ALL_SG_3, from NOM_PL.
    relation!(POSSESSIVE_ALL_SG_3, [NOM_PL], [("~t", "~lleen")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_ALL_PL_1SG, from ALL_PL.
    relation!(POSSESSIVE_ALL_PL_1SG, [ALL_PL], [("~", "~nI"), ("~ille", "~eVllVni"), ("~ille", "~llVni")], rules {
        "" => [0 5966, 1 13, 2 2],
        "eleille" => [0 40, 2 2],
        "lille" => [0 58, 1 8],
        "alille" => [1 5, 0 2],
        "rille" => [0 74, 1 5],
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
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_ESS_SG_2SG, from ESS_SG.
    relation!(POSSESSIVE_ESS_SG_2SG, [ESS_SG], [("~", "~si")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_ESS_SG_1PL, from ESS_SG.
    relation!(POSSESSIVE_ESS_SG_1PL, [ESS_SG], [("~", "~mIe")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_ESS_SG_2PL, from ESS_SG.
    relation!(POSSESSIVE_ESS_SG_2PL, [ESS_SG], [("~", "~nne")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_ESS_SG_3, from ESS_SG.
    relation!(POSSESSIVE_ESS_SG_3, [ESS_SG], [("~", "~An")], rules {
        "" => [0 5952],
    } listed {}, true, None),
    // POSSESSIVE_ESS_PL_1SG, from ESS_PL.
    relation!(POSSESSIVE_ESS_PL_1SG, [ESS_PL], [("~", "~ni"), ("~ina", "~eenani"), ("~inä", "~VVnAni"), ("~inä", "~nAni")], rules {
        "" => [0 5973, 1 10, 2 3, 3 2],
        "a" => [0 4496, 1 10],
        "lina" => [0 37, 1 7],
        "alina" => [1 5, 0 2],
        "rina" => [0 39, 1 3],
        "ä" => [0 1477, 2 3, 3 2],
        "eleinä" => [0 17, 3 2],
        "erinä" => [0 6, 2 2],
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
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_TRA_SG_2SG, from NOM_PL.
    relation!(POSSESSIVE_TRA_SG_2SG, [NOM_PL], [("~t", "~ksesi")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_TRA_SG_1PL, from NOM_PL.
    relation!(POSSESSIVE_TRA_SG_1PL, [NOM_PL], [("~t", "~ksemme")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_TRA_SG_2PL, from NOM_PL.
    relation!(POSSESSIVE_TRA_SG_2PL, [NOM_PL], [("~t", "~ksenne")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_TRA_SG_3, from NOM_PL.
    relation!(POSSESSIVE_TRA_SG_3, [NOM_PL], [("~t", "~kseen")], rules {
        "" => [0 5935],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_1SG, from POSSESSIVE_ALL_PL_1SG.
    relation!(POSSESSIVE_TRA_PL_1SG, [POSSESSIVE_ALL_PL_1SG], [("~lleni", "~kseni")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_2SG, from POSSESSIVE_ALL_PL_1SG.
    relation!(POSSESSIVE_TRA_PL_2SG, [POSSESSIVE_ALL_PL_1SG], [("~lleni", "~ksesi")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_1PL, from POSSESSIVE_ALL_PL_1SG.
    relation!(POSSESSIVE_TRA_PL_1PL, [POSSESSIVE_ALL_PL_1SG], [("~lleni", "~ksemIV")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_2PL, from POSSESSIVE_ALL_PL_1SG.
    relation!(POSSESSIVE_TRA_PL_2PL, [POSSESSIVE_ALL_PL_1SG], [("~lleni", "~ksennV")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // POSSESSIVE_TRA_PL_3, from ALL_PL.
    relation!(POSSESSIVE_TRA_PL_3, [ALL_PL], [("~lle", "~kseVn")], rules {
        "" => [0 5979],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_1SG, from INE_SG.
    relation!(POSSESSIVE_ABE_SG_1SG, [INE_SG], [("~ssa", "~ttani"), ("~ssä", "~ttäni")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_2SG, from INE_SG.
    relation!(POSSESSIVE_ABE_SG_2SG, [INE_SG], [("~ssa", "~ttasi"), ("~ssä", "~ttäsi")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_1PL, from INE_SG.
    relation!(POSSESSIVE_ABE_SG_1PL, [INE_SG], [("~ssa", "~ttamme"), ("~ssä", "~ttämme")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_2PL, from INE_SG.
    relation!(POSSESSIVE_ABE_SG_2PL, [INE_SG], [("~ssa", "~ttanne"), ("~ssä", "~ttänne")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABE_SG_3, from INE_SG.
    relation!(POSSESSIVE_ABE_SG_3, [INE_SG], [("~ssa", "~ttaan"), ("~ssä", "~ttäAn")], rules {
        "" => [0 4480, 1 1466],
        "a" => [0 4480],
        "ä" => [1 1466],
    } listed {}, true, None),
    // POSSESSIVE_ABE_PL_1SG, from INE_PL.
    relation!(POSSESSIVE_ABE_PL_1SG, [INE_PL], [("~issa", "~eettani"), ("~issä", "~VVttAni"), ("~issä", "~ttAni"), ("~ssa", "~ttani"), ("~ssä", "~ttäni")], rules {
        "" => [3 4491, 4 1473, 0 10, 1 3, 2 2],
        "a" => [3 4491, 0 10],
        "lissa" => [3 42, 0 7],
        "alissa" => [0 5, 3 2],
        "rissa" => [3 39, 0 3],
        "ä" => [4 1473, 1 3, 2 2],
        "peleissä" => [4 4, 2 2],
        "erissä" => [4 6, 1 2],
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
    // POSSESSIVE_ABE_PL_3, from INE_PL.
    relation!(POSSESSIVE_ABE_PL_3, [INE_PL], [("~ssa", "~ttaAn"), ("~ssä", "~ttäAn")], rules {
        "" => [0 4501, 1 1478],
        "a" => [0 4501],
        "ä" => [1 1478],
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
    relation!(POSSESSIVE_COM_SG_1SG, [POSSESSIVE_COM_PL_1SG], [("~", "~"), ("~eni", "~ni"), ("~ni", "~Vni")], rules {
        "" => [0 5925, 1 13, 2 2],
        "ani" => [0 1256],
        "eeni" => [0 344, 1 13],
        "leeni" => [0 16, 1 8],
        "reeni" => [0 14, 1 5],
        "teeni" => [0 138],
        "leni" => [0 32, 2 2],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_1SG, POSSESSIVE_NOM_SG_1SG))),
    // POSSESSIVE_COM_SG_2SG, from POSSESSIVE_COM_PL_2SG. Few or no words have it: changed as POSSESSIVE_NOM_PL_2SG is into POSSESSIVE_NOM_SG_2SG.
    relation!(POSSESSIVE_COM_SG_2SG, [POSSESSIVE_COM_PL_2SG], [("~", "~"), ("~esi", "~si"), ("~si", "~Vsi")], rules {
        "" => [0 5925, 1 13, 2 2],
        "asi" => [0 1256],
        "eesi" => [0 344, 1 13],
        "leesi" => [0 16, 1 8],
        "reesi" => [0 14, 1 5],
        "teesi" => [0 138],
        "lesi" => [0 32, 2 2],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_2SG, POSSESSIVE_NOM_SG_2SG))),
    // POSSESSIVE_COM_SG_1PL, from POSSESSIVE_COM_PL_1PL. Few or no words have it: changed as POSSESSIVE_NOM_PL_1PL is into POSSESSIVE_NOM_SG_1PL.
    relation!(POSSESSIVE_COM_SG_1PL, [POSSESSIVE_COM_PL_1PL], [("~", "~"), ("~emme", "~mIV"), ("~mme", "~VmIV")], rules {
        "" => [0 5925, 1 13, 2 2],
        "eemme" => [0 344, 1 13],
        "leemme" => [0 16, 1 8],
        "reemme" => [0 14, 1 5],
        "lemme" => [0 32, 2 2],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_1PL, POSSESSIVE_NOM_SG_1PL))),
    // POSSESSIVE_COM_SG_2PL, from POSSESSIVE_COM_PL_2PL. Few or no words have it: changed as POSSESSIVE_NOM_PL_2PL is into POSSESSIVE_NOM_SG_2PL.
    relation!(POSSESSIVE_COM_SG_2PL, [POSSESSIVE_COM_PL_2PL], [("~", "~"), ("~enne", "~nnV"), ("~nne", "~VnnV")], rules {
        "" => [0 5925, 1 13, 2 2],
        "eenne" => [0 344, 1 13],
        "leenne" => [0 16, 1 8],
        "reenne" => [0 14, 1 5],
        "lenne" => [0 32, 2 2],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_2PL, POSSESSIVE_NOM_SG_2PL))),
    // POSSESSIVE_COM_SG_3, from POSSESSIVE_COM_PL_3. Few or no words have it: changed as POSSESSIVE_NOM_PL_3 is into POSSESSIVE_NOM_SG_3.
    relation!(POSSESSIVE_COM_SG_3, [POSSESSIVE_COM_PL_3], [("~", "~")], rules {
        "" => [0 5940],
    } listed {}, true, Some((POSSESSIVE_NOM_PL_3, POSSESSIVE_NOM_SG_3))),
    // POSSESSIVE_COM_PL_1SG, from NOM_SG.
    relation!(POSSESSIVE_COM_PL_1SG, [NOM_SG], [], none, false, None),
    // POSSESSIVE_COM_PL_2SG, from POSSESSIVE_COM_PL_1SG.
    relation!(POSSESSIVE_COM_PL_2SG, [POSSESSIVE_COM_PL_1SG], [("~ni", "~sI")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_COM_PL_1PL, from POSSESSIVE_COM_PL_1SG.
    relation!(POSSESSIVE_COM_PL_1PL, [POSSESSIVE_COM_PL_1SG], [("~ni", "~mIV")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_COM_PL_2PL, from POSSESSIVE_COM_PL_1SG.
    relation!(POSSESSIVE_COM_PL_2PL, [POSSESSIVE_COM_PL_1SG], [("~i", "~nV")], rules {
        "" => [0 5988],
    } listed {}, true, None),
    // POSSESSIVE_COM_PL_3, from POSSESSIVE_COM_PL_1SG.
    relation!(POSSESSIVE_COM_PL_3, [POSSESSIVE_COM_PL_1SG], [("~ni", "~Vn")], rules {
        "" => [0 5988],
    } listed {}, true, None),
];
