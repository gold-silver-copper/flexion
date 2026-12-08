//! Where a cell's form comes from: another cell's form of the word, changed.
//! A conjugation that writes `derived` in a cell takes the form this way, and so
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
pub(super) static RELATIONS: [Relation<'static>; 53] = [
    // PRES_1_SG, from INFINITIVE.
    relation!(PRES_1_SG, [INFINITIVE], [("~eln", "~le"), ("~ern", "~re"), ("~n", "~"), ("~n", "~e")], rules {
        "" => [2 3441, 0 468, 1 376, 3 7],
        "en" => [2 3441],
        "ln" => [0 468, 3 5],
        "eln" => [0 468],
        "rln" => [3 5],
        "rn" => [1 376],
        "un" => [3 2],
    } listed {}, true, None),
    // PRES_1_PL, from INFINITIVE.
    relation!(PRES_1_PL, [INFINITIVE], [("~", "~")], rules {
        "" => [0 4301],
    } listed {}, true, None),
    // PRES_2_SG, from IMPERATIVE_SG.
    relation!(PRES_2_SG, [IMPERATIVE_SG], [("~ wieder auf", "~st wieder auf"), ("la~ ~", "lä~t ~"), ("fa~", "fä~st"), ("~af", "~äfst"), ("~ag", "~ägst"), ("~at", "~ätst"), ("~a~", "~ä~st"), ("~le", "~elst"), ("~re", "~erst"), ("~", "~est"), ("~", "~st"), ("~", "~t")], rules {
        "" => [10 2683, 7 468, 8 376, 11 369, 9 362, 1 5, 2 3, 4 3, 5 3, 6 3, 0 2, 3 2],
        "b" => [10 84],
        "d" => [9 105],
        "e" => [7 468, 8 376, 10 33],
        "ie" => [10 2],
        "le" => [7 468, 10 2],
        "me" => [10 2],
        "ne" => [10 25],
        "re" => [8 376],
        "f" => [10 109, 0 2, 3 2],
        "af" => [3 2, 10 1],
        " auf" => [0 2],
        "g" => [10 249, 4 3, 2 1, 6 1],
        "ag" => [10 25, 4 3],
        "ig" => [10 113],
        "h" => [10 274, 9 2],
        "th" => [9 2],
        "i" => [10 14],
        "k" => [10 176],
        "l" => [10 155, 2 1],
        "m" => [10 105],
        "n" => [10 102, 1 5],
        "en" => [1 3, 10 3],
        "p" => [10 76],
        "r" => [10 1255, 2 1],
        "s" => [11 171],
        "t" => [9 255, 10 6, 5 3, 6 2],
        "at" => [9 7, 5 3],
        "halt" => [9 4, 6 2],
        "u" => [10 32],
        "v" => [10 8],
        "x" => [11 18],
        "z" => [11 142],
        "ß" => [11 38],
    } listed {
        0 => [
            "bau wieder auf", "ersteh wieder auf",
        ],
        9 => [
            "heirath", "wüth",
        ],
        10 => [
            "tritt",
        ],
    }, true, None),
    // PRES_2_PL, from SUBJ1_1_SG.
    relation!(PRES_2_PL, [SUBJ1_1_SG], [("~e wieder auf", "~t wieder auf"), ("tue~", "tut~"), ("~ ~", "~t ~"), ("~e~", "~t~"), ("~e", "~t"), ("~", "~t")], rules {
        "" => [4 3890, 5 411, 3 28, 2 16, 1 6, 0 2],
        "d" => [3 2, 1 1, 2 1],
        "e" => [4 3890, 5 411, 3 3, 2 1],
        "be" => [4 86, 3 1],
        "de" => [5 107, 2 1],
        "fe" => [4 114],
        "ge" => [4 255],
        "he" => [4 276, 5 3],
        "the" => [5 3],
        "ke" => [4 176],
        "le" => [4 626, 5 2, 3 1],
        "me" => [4 105, 5 2],
        "fne" => [5 3],
        "gne" => [5 9, 4 1],
        "chne" => [5 5],
        "pe" => [4 76],
        "re" => [4 1633],
        "se" => [4 179],
        "te" => [5 269],
        "ue" => [4 32],
        "ze" => [4 142],
        "ße" => [4 41],
        "f" => [0 2, 2 1],
        "h" => [3 3, 1 2],
        "k" => [3 2],
        "l" => [3 3, 2 1],
        "m" => [3 3, 2 2],
        "n" => [3 2, 2 1],
        "r" => [2 6, 3 2, 1 1],
        "s" => [3 2],
        "t" => [3 4, 1 1, 2 1],
    } listed {}, false, None),
    // PRES_3_SG, from PRES_2_PL.
    relation!(PRES_3_SG, [PRES_2_PL], [], none, true, None),
    // PRES_3_PL, from PRES_1_PL.
    relation!(PRES_3_PL, [PRES_1_PL], [], none, true, None),
    // PRET_1_SG, from SUBJ2_1_SG.
    relation!(PRET_1_SG, [SUBJ2_1_SG], [("fü~e ~", "fu~ ~"), ("nä~e ~", "na~ ~"), ("~ennte", "~annte"), ("brä~", "bra~"), ("bä~e", "ba~"), ("gä~e", "ga~"), ("gö~e", "go~"), ("lö~e", "lo~"), ("mö~e", "mo~"), ("nö~e", "no~"), ("rä~e", "ra~"), ("sä~e", "sa~"), ("sö~e", "so~"), ("wä~e", "wa~"), ("wü~e", "wa~"), ("wü~e", "wu~"), ("~e ~", "~ ~"), ("~äbe", "~ab"), ("~äfe", "~af"), ("~ähe", "~ah"), ("~äme", "~am"), ("~äre", "~ar"), ("~äse", "~as"), ("~äte", "~at"), ("~ä~e", "~a~"), ("~äße", "~aß"), ("~öbe", "~ob"), ("~öge", "~og"), ("~öre", "~or"), ("~ö~e", "~o~"), ("~üge", "~ug"), ("hä~", "ha~"), ("kö~", "ko~"), ("wü~", "wu~"), ("ö~e", "o~"), ("~e", "~"), ("~", "~")], rules {
        "" => [36 4082, 35 89, 24 32, 16 25, 29 22, 27 11, 28 9, 17 6, 25 6, 1 5, 23 4, 0 3, 2 3, 4 3, 7 3, 11 3, 22 3, 26 3, 30 3, 32 3, 33 3, 34 3, 3 2, 5 2, 6 2, 8 2, 9 2, 10 2, 12 2, 13 2, 14 2, 15 2, 18 2, 19 2, 20 2, 21 2, 31 2],
        "d" => [16 2, 0 1, 1 1],
        "be" => [35 8, 17 6, 26 3, 0 1, 14 1, 34 1],
        "ebe" => [35 8],
        "äbe" => [17 6],
        "öbe" => [26 3, 34 1],
        "de" => [24 7, 35 3, 4 1, 13 1, 33 1, 36 1],
        "ede" => [35 3],
        "fe" => [35 10, 18 2, 12 1, 14 1, 29 1],
        "ge" => [27 11, 35 11, 24 9, 30 3, 4 1, 10 1, 11 1],
        "ege" => [35 4],
        "nge" => [24 9, 35 7, 10 1, 11 1],
        "inge" => [35 6],
        "öge" => [27 11],
        "üge" => [30 3],
        "he" => [35 9, 24 3, 29 3, 19 2, 7 1, 15 1],
        "äche" => [24 3],
        "öche" => [29 3],
        "ke" => [24 2, 8 1, 11 1],
        "le" => [24 3, 29 2, 35 1, 36 1],
        "me" => [24 3, 20 2, 29 2, 35 1],
        "ne" => [24 4, 5 1, 10 1, 11 1, 13 1, 16 1, 35 1],
        "re" => [28 9, 21 2],
        "öre" => [28 9],
        "se" => [35 24, 29 9, 22 3, 6 2, 7 2, 9 2, 34 2, 15 1],
        "isse" => [35 17],
        "össe" => [29 9, 6 2, 7 2, 9 2, 34 2],
        "äse" => [22 3],
        "te" => [36 4035, 35 14, 23 4, 2 3, 29 3, 3 2, 4 1, 5 1, 12 1, 24 1, 31 1, 32 1, 33 1],
        "iete" => [35 3, 36 2],
        "hte" => [36 243, 29 3, 3 2],
        "öchte" => [29 3],
        "ielte" => [36 4, 35 3],
        "nte" => [36 86, 2 3, 32 1],
        "ennte" => [2 3, 36 3],
        "rte" => [36 1623],
        "tte" => [35 8, 12 1, 31 1],
        "äte" => [23 4, 36 1],
        "ze" => [29 2, 8 1],
        "ße" => [35 7, 25 6],
        "eße" => [35 7],
        "äße" => [25 6],
        "n" => [16 10, 36 3, 31 1, 32 1],
        "r" => [36 9, 16 5, 1 1, 32 1],
        "s" => [16 2, 0 1, 36 1],
        "t" => [36 9, 16 2],
    } listed {
        16 => [
            "erhielte aufrecht", "schriebe gross", "schriebe maschine",
        ],
        35 => [
            "beklomme",
        ],
        36 => [
            "lernte kennen", "redete drein", "schleuderte trocken",
        ],
    }, true, None),
    // PRET_1_PL, from PRET_2_PL.
    relation!(PRET_1_PL, [PRET_2_PL], [("~t~", "~en~"), ("~t~", "~n~"), ("~t", "~en"), ("~t", "~n")], rules {
        "" => [3 4101, 2 202, 1 41, 0 32],
        "d" => [0 3, 1 1],
        "e" => [0 2, 1 1],
        "f" => [1 4],
        "g" => [1 3, 0 2],
        "h" => [1 3, 0 2],
        "l" => [0 4, 1 1],
        "m" => [1 4],
        "n" => [0 9, 1 3],
        "r" => [1 10, 0 3],
        "s" => [0 4, 1 1],
        "t" => [3 4101, 2 202, 1 7, 0 1],
        "bt" => [2 22],
        "et" => [3 4101],
        "ft" => [2 17],
        "gt" => [2 39],
        "ht" => [2 21, 1 2],
        "kt" => [2 5],
        "lt" => [2 6, 1 3],
        "mt" => [2 9],
        "nt" => [2 9],
        "rt" => [2 12, 1 1],
        "st" => [2 45],
        "zt" => [2 3],
        "ßt" => [2 14],
    } listed {
        0 => [
            "lagt brach", "saht rot", "spracht heilig", "zogt blank",
        ],
        1 => [
            "drehtet recht", "erhieltet aufrecht",
        ],
    }, true, None),
    // PRET_2_SG, from PRET_1_SG.
    relation!(PRET_2_SG, [PRET_1_SG], [("~", "~est"), ("~", "~st")], rules {
        "" => [1 4198, 0 105],
        "d" => [0 15],
        "e" => [1 4058],
        "s" => [0 45],
        "t" => [0 27],
        "z" => [0 3],
        "ß" => [0 14],
    } listed {}, true, None),
    // PRET_2_PL, from PRET_1_SG.
    relation!(PRET_2_PL, [PRET_1_SG], [("~ ~", "~t ~"), ("~", "~et"), ("~", "~t")], rules {
        "" => [2 4260, 0 80, 1 43],
        "d" => [1 15, 0 3],
        "e" => [2 4058, 0 5],
        "g" => [2 39, 0 5],
        "ig" => [0 3],
        "ch" => [2 15, 0 3],
        "k" => [2 5, 0 3],
        "l" => [0 6, 2 6],
        "m" => [2 9, 0 4],
        "n" => [0 17, 2 9],
        "en" => [0 11, 2 1],
        "nn" => [2 8],
        "r" => [0 12, 2 12],
        "er" => [0 10],
        "or" => [2 9, 0 1],
        "s" => [2 45, 0 6],
        "is" => [0 3],
        "t" => [1 27, 0 10],
        "u" => [0 2],
    } listed {
        0 => [
            "drehte recht", "herrschte vor", "lag brach", "lebte wiederauf", "legte flach",
            "legte lahm", "redete klug", "richtete zugrunde", "sah hell", "sah rot",
            "schaltete stumm", "schor kahl", "schrieb gross", "schrieb maschine", "setzte matt",
            "sprang seil", "startete neu", "stoppte auto", "wurde zuteil", "zog blank",
        ],
    }, true, None),
    // PRET_3_SG, from PRET_1_SG.
    relation!(PRET_3_SG, [PRET_1_SG], [], none, true, None),
    // PRET_3_PL, from PRET_1_PL.
    relation!(PRET_3_PL, [PRET_1_PL], [], none, true, None),
    // SUBJ1_1_SG, from INFINITIVE.
    relation!(SUBJ1_1_SG, [INFINITIVE], [("~n", "~"), ("~n", "~e")], rules {
        "" => [0 3451, 1 851],
        "en" => [0 3450],
        "ln" => [1 473],
        "rn" => [1 376],
    } listed {}, true, None),
    // SUBJ1_1_PL, from PRES_1_PL.
    relation!(SUBJ1_1_PL, [PRES_1_PL], [], none, false, None),
    // SUBJ1_2_SG, from SUBJ1_1_SG.
    relation!(SUBJ1_2_SG, [SUBJ1_1_SG], [("~ wieder auf", "~st wieder auf"), ("~", "~st")], rules {
        "" => [1 4302, 0 2],
        "e" => [1 4301],
        "f" => [0 2],
    } listed {
        0 => [
            "baue wieder auf", "erstehe wieder auf",
        ],
    }, true, None),
    // SUBJ1_2_PL, from SUBJ1_1_SG.
    relation!(SUBJ1_2_PL, [SUBJ1_1_SG], [("~ wieder auf", "~t wieder auf"), ("~ ~", "~t ~"), ("~", "~t")], rules {
        "" => [2 4301, 1 98, 0 2],
        "d" => [1 5],
        "e" => [2 4301, 1 5],
        "f" => [0 2, 1 2],
        "g" => [1 6],
        "h" => [1 5],
        "k" => [1 3],
        "l" => [1 6],
        "m" => [1 6],
        "n" => [1 17],
        "r" => [1 20],
        "s" => [1 6],
        "t" => [1 12],
        "u" => [1 2],
    } listed {}, true, None),
    // SUBJ1_3_SG, from SUBJ1_1_SG.
    relation!(SUBJ1_3_SG, [SUBJ1_1_SG], [], none, true, None),
    // SUBJ1_3_PL, from PRES_1_PL.
    relation!(SUBJ1_3_PL, [PRES_1_PL], [], none, false, None),
    // SUBJ2_1_SG, from SUBJ2_2_PL.
    relation!(SUBJ2_1_SG, [SUBJ2_2_PL], [("~t wieder auf", "~ wieder auf"), ("~t ~", "~ ~"), ("~t", "~")], rules {
        "" => [2 4303, 1 98, 0 2],
        "d" => [1 5],
        "e" => [1 5],
        "f" => [0 2, 1 2],
        "g" => [1 6],
        "h" => [1 5],
        "k" => [1 3],
        "l" => [1 6],
        "m" => [1 6],
        "n" => [1 17],
        "r" => [1 20],
        "s" => [1 6],
        "t" => [2 4303, 1 12],
        "et" => [2 4303],
        "ht" => [1 2],
        "lt" => [1 3],
        "ot" => [1 2],
        "tt" => [1 4],
        "u" => [1 2],
    } listed {
        0 => [
            "bautet wieder auf", "erständet wieder auf",
        ],
        1 => [
            "drehtet recht", "erhieltet aufrecht", "sähet rot",
        ],
    }, true, None),
    // SUBJ2_1_PL, from PRET_1_PL.
    relation!(SUBJ2_1_PL, [PRET_1_PL], [], none, false, None),
    // SUBJ2_2_SG, from SUBJ2_2_PL.
    relation!(SUBJ2_2_SG, [SUBJ2_2_PL], [("~t~", "~st~"), ("~t", "~st")], rules {
        "" => [1 4304, 0 87],
        "b" => [0 2],
        "d" => [0 4],
        "e" => [0 5],
        "f" => [0 4],
        "g" => [0 6],
        "h" => [0 5],
        "k" => [0 2],
        "l" => [0 5],
        "m" => [0 4],
        "n" => [0 13],
        "r" => [0 20],
        "s" => [0 5],
        "t" => [1 4304, 0 9],
        "et" => [1 4303],
        "ht" => [0 2],
        "lt" => [0 3],
        "ot" => [0 2],
        "u" => [0 2],
    } listed {
        0 => [
            "drehtet recht", "erhieltet aufrecht", "sähet rot",
        ],
    }, true, None),
    // SUBJ2_2_PL, from PRES_2_PL.
    relation!(SUBJ2_2_PL, [PRES_2_PL], [("~echtet", "~öchtet"), ("~eidet", "~ittet"), ("~eitet", "~ittet"), ("~endet", "~andtet"), ("~indet", "~ändet"), ("fa~t~", "fü~et~"), ("ne~t~", "nä~et~"), ("~asst", "~ießet"), ("~au~t", "~ö~et"), ("~efft", "~äfet"), ("~eift", "~iffet"), ("~ei~t", "~ie~et"), ("~ei~t", "~i~et"), ("~eißt", "~isset"), ("~esst", "~äßet"), ("~iebt", "~öbet"), ("~iegt", "~öget"), ("~ieht", "~öget"), ("~iert", "~öret"), ("~ie~t", "~ö~et"), ("~ießt", "~össet"), ("~immt", "~ömmet"), ("~ommt", "~ämet"), ("ie~t", "ö~et"), ("me~t", "mö~et"), ("ri~t", "rä~et"), ("si~t", "sä~et"), ("tre~", "trä~"), ("wa~t", "wü~et"), ("we~t", "wü~et"), ("~a~t", "~ie~et"), ("~a~t", "~ü~et"), ("~eht", "~ändet"), ("~ei~", "~ie~"), ("~e~t", "~ä~et"), ("~e~t", "~ö~et"), ("~ht~", "gin~t~"), ("~i~t", "~ä~et"), ("~o~t", "~ie~et"), ("~uft", "~iefet"), ("~ä~t", "~ö~et"), ("~ügt", "~öget"), ("ha~", "hie~"), ("ra~", "rie~"), ("we~", "wü~"), ("~a~", "~ie~"), ("~ut", "~ätet"), ("~t", "~et"), ("~", "~et")], rules {
        "" => [48 4043, 11 21, 34 19, 37 17, 42 9, 13 8, 20 8, 35 7, 19 6, 6 5, 10 5, 12 5, 32 5, 14 4, 17 4, 30 4, 31 4, 33 4, 36 4, 45 4, 47 4, 0 3, 1 3, 2 3, 16 3, 26 3, 38 3, 3 2, 4 2, 5 2, 7 2, 8 2, 9 2, 15 2, 18 2, 21 2, 22 2, 23 2, 24 2, 25 2, 27 2, 28 2, 29 2, 39 2, 40 2, 41 2, 43 2, 44 2, 46 2],
        "n" => [36 2],
        "r" => [42 5, 6 1, 27 1],
        "bt" => [48 63, 11 8, 34 6, 15 2, 23 1, 29 1, 31 1, 35 1],
        "gebt" => [34 6],
        "ibt" => [11 8, 48 3],
        "et" => [48 373, 45 4, 0 3, 1 3, 2 3, 3 2, 4 2, 43 2, 27 1, 33 1, 42 1, 44 1],
        "idet" => [48 7, 1 3, 33 1],
        "ndet" => [48 36, 3 2, 4 2],
        "htet" => [48 40, 0 3],
        "itet" => [48 11, 2 3],
        "ft" => [48 97, 10 5, 9 2, 30 2, 39 2, 29 1],
        "aft" => [30 2, 48 1],
        "efft" => [9 2, 48 1],
        "ift" => [48 6, 10 5],
        "pft" => [48 40],
        "ruft" => [39 2],
        "gt" => [48 219, 37 9, 11 4, 16 3, 31 3, 41 2, 8 1, 25 1, 26 1, 35 1, 40 1],
        "agt" => [48 25, 31 3],
        "egt" => [48 11, 16 3, 35 1],
        "igt" => [48 109, 11 4],
        "eigt" => [48 7, 11 4],
        "ngt" => [48 31, 37 9, 25 1, 26 1],
        "ügt" => [48 5, 41 2],
        "ht" => [48 242, 32 5, 34 5, 17 4, 11 3, 12 3, 19 2, 8 1, 28 1],
        "echt" => [48 5, 34 3, 19 2],
        "icht" => [48 30, 12 3],
        "eht" => [32 5, 17 4, 48 3, 34 2],
        "ieht" => [17 4],
        "teht" => [32 5],
        "iht" => [11 3, 48 3],
        "it" => [48 11, 33 3],
        "ckt" => [48 103],
        "lt" => [48 619, 34 3, 35 2],
        "elt" => [48 475],
        "hlt" => [48 28, 34 3],
        "ellt" => [48 12, 35 2],
        "mt" => [48 96, 21 2, 22 2, 37 2, 34 1],
        "limmt" => [21 2],
        "hwimmt" => [37 2],
        "ommt" => [22 2, 48 1],
        "nnt" => [48 21, 37 4, 25 1, 26 1],
        "pt" => [48 76],
        "rt" => [48 1623, 47 4, 18 2, 35 1, 40 1],
        "ört" => [48 7, 47 3],
        "st" => [48 145, 11 4, 14 4, 19 4, 34 3, 7 2, 12 2, 23 1, 28 1, 30 1, 38 1],
        "est" => [48 4, 34 3],
        "ist" => [48 9, 11 4],
        "lasst" => [7 2, 48 2],
        "esst" => [14 4, 19 4, 48 4, 23 1],
        "eisst" => [12 2, 48 2],
        "ut" => [48 30, 46 2],
        "zt" => [48 138, 35 2, 24 1],
        "elzt" => [35 2, 24 1],
        "ßt" => [48 16, 13 8, 20 8, 38 2, 11 1, 30 1, 34 1],
        "eßt" => [20 8, 34 1, 48 1],
        "ißt" => [13 8, 48 4, 11 1],
    } listed {
        30 => [
            "blast", "laßt", "schlaft",
        ],
    }, true, None),
    // SUBJ2_3_SG, from SUBJ2_1_SG.
    relation!(SUBJ2_3_SG, [SUBJ2_1_SG], [], none, true, None),
    // SUBJ2_3_PL, from PRET_1_PL.
    relation!(SUBJ2_3_PL, [PRET_1_PL], [], none, false, None),
    // SUBORDINATE_PRES_1_SG, from PRES_1_SG.
    relation!(SUBORDINATE_PRES_1_SG, [PRES_1_SG], [], none, false, None),
    // SUBORDINATE_PRES_1_PL, from PRES_1_PL.
    relation!(SUBORDINATE_PRES_1_PL, [PRES_1_PL], [], none, true, None),
    // SUBORDINATE_PRES_2_SG, from PRES_2_SG.
    relation!(SUBORDINATE_PRES_2_SG, [PRES_2_SG], [], none, false, None),
    // SUBORDINATE_PRES_2_PL, from PRES_2_PL.
    relation!(SUBORDINATE_PRES_2_PL, [PRES_2_PL], [], none, false, None),
    // SUBORDINATE_PRES_3_SG, from PRES_2_PL.
    relation!(SUBORDINATE_PRES_3_SG, [PRES_2_PL], [], none, false, None),
    // SUBORDINATE_PRES_3_PL, from PRES_1_PL.
    relation!(SUBORDINATE_PRES_3_PL, [PRES_1_PL], [], none, true, None),
    // SUBORDINATE_PRET_1_SG, from PRET_1_SG.
    relation!(SUBORDINATE_PRET_1_SG, [PRET_1_SG], [], none, false, None),
    // SUBORDINATE_PRET_1_PL, from PRET_1_PL.
    relation!(SUBORDINATE_PRET_1_PL, [PRET_1_PL], [], none, false, None),
    // SUBORDINATE_PRET_2_SG, from PRET_2_SG.
    relation!(SUBORDINATE_PRET_2_SG, [PRET_2_SG], [], none, false, None),
    // SUBORDINATE_PRET_2_PL, from PRET_2_PL.
    relation!(SUBORDINATE_PRET_2_PL, [PRET_2_PL], [], none, false, None),
    // SUBORDINATE_PRET_3_SG, from PRET_1_SG.
    relation!(SUBORDINATE_PRET_3_SG, [PRET_1_SG], [], none, false, None),
    // SUBORDINATE_PRET_3_PL, from PRET_1_PL.
    relation!(SUBORDINATE_PRET_3_PL, [PRET_1_PL], [], none, false, None),
    // SUBORDINATE_SUBJ1_1_SG, from SUBJ1_1_SG.
    relation!(SUBORDINATE_SUBJ1_1_SG, [SUBJ1_1_SG], [], none, false, None),
    // SUBORDINATE_SUBJ1_1_PL, from PRES_1_PL.
    relation!(SUBORDINATE_SUBJ1_1_PL, [PRES_1_PL], [], none, true, None),
    // SUBORDINATE_SUBJ1_2_SG, from SUBJ1_2_SG.
    relation!(SUBORDINATE_SUBJ1_2_SG, [SUBJ1_2_SG], [], none, false, None),
    // SUBORDINATE_SUBJ1_2_PL, from SUBJ1_2_PL.
    relation!(SUBORDINATE_SUBJ1_2_PL, [SUBJ1_2_PL], [], none, false, None),
    // SUBORDINATE_SUBJ1_3_SG, from SUBJ1_1_SG.
    relation!(SUBORDINATE_SUBJ1_3_SG, [SUBJ1_1_SG], [], none, false, None),
    // SUBORDINATE_SUBJ1_3_PL, from PRES_1_PL.
    relation!(SUBORDINATE_SUBJ1_3_PL, [PRES_1_PL], [], none, true, None),
    // SUBORDINATE_SUBJ2_1_SG, from SUBJ2_1_SG.
    relation!(SUBORDINATE_SUBJ2_1_SG, [SUBJ2_1_SG], [], none, false, None),
    // SUBORDINATE_SUBJ2_1_PL, from SUBJ2_1_SG.
    relation!(SUBORDINATE_SUBJ2_1_PL, [SUBJ2_1_SG], [("~", "~n")], rules {
        "" => [0 4303],
    } listed {}, false, None),
    // SUBORDINATE_SUBJ2_2_SG, from SUBJ2_2_SG.
    relation!(SUBORDINATE_SUBJ2_2_SG, [SUBJ2_2_SG], [], none, false, None),
    // SUBORDINATE_SUBJ2_2_PL, from SUBJ2_2_PL.
    relation!(SUBORDINATE_SUBJ2_2_PL, [SUBJ2_2_PL], [], none, false, None),
    // SUBORDINATE_SUBJ2_3_SG, from SUBJ2_1_SG.
    relation!(SUBORDINATE_SUBJ2_3_SG, [SUBJ2_1_SG], [], none, false, None),
    // SUBORDINATE_SUBJ2_3_PL, from SUBORDINATE_SUBJ2_1_PL.
    relation!(
        SUBORDINATE_SUBJ2_3_PL,
        [SUBORDINATE_SUBJ2_1_PL],
        [],
        none,
        true,
        None
    ),
    // IMPERATIVE_SG, from INFINITIVE.
    relation!(IMPERATIVE_SG, [INFINITIVE], [("~ehmen", "~imm"), ("be~en", "bi~"), ("me~en", "mi~"), ("we~en", "wi~"), ("~eben", "~ib"), ("~e~en", "~ie~"), ("~e~en", "~i~"), ("~eln", "~le"), ("~ern", "~re"), ("~tun", "tu ~"), ("~en", "~"), ("~n", "~")], rules {
        "" => [10 3360, 7 468, 8 376, 11 41, 6 18, 4 6, 9 6, 5 4, 2 3, 0 2, 1 2, 3 2],
        "en" => [10 3360, 11 33, 6 18, 4 6, 5 4, 2 3, 0 2, 1 2, 3 2],
        "ben" => [10 77, 4 6, 3 1, 6 1],
        "eben" => [10 16, 4 6],
        "geben" => [4 6],
        "effen" => [6 2, 10 1],
        "echen" => [10 8, 6 3],
        "hlen" => [10 28, 5 2],
        "hmen" => [10 8, 0 2],
        "nen" => [10 102, 11 25],
        "gnen" => [11 9, 10 1],
        "chnen" => [11 5],
        "nnen" => [10 28],
        "ren" => [10 1255],
        "essen" => [10 11, 6 3, 2 1],
        "hten" => [10 41, 6 3],
        "elzen" => [6 2, 2 1],
        "ln" => [7 468, 11 5],
        "eln" => [7 468],
        "rln" => [11 5],
        "rn" => [8 376],
        "un" => [9 6, 11 2],
    } listed {}, true, None),
    // IMPERATIVE_PL, from PRES_2_PL.
    relation!(IMPERATIVE_PL, [PRES_2_PL], [], none, true, None),
    // ZU_INFINITIVE, from INFINITIVE.
    relation!(ZU_INFINITIVE, [INFINITIVE], [("~schreiben", "~zuschreiben"), ("~bleiben", "~zubleiben"), ("~stellen", "~zustellen"), ("~stimmen", "~zustimmen"), ("~fahren", "~zufahren"), ("~fallen", "~zufallen"), ("~halten", "~zuhalten"), ("~kommen", "~zukommen"), ("~können", "~zukönnen"), ("~lassen", "~zulassen"), ("~liegen", "~zuliegen"), ("~machen", "~zumachen"), ("~nehmen", "~zunehmen"), ("~stehen", "~zustehen"), ("~gehen", "~zugehen"), ("~legen", "~zulegen"), ("~reden", "~zureden"), ("~sehen", "~zusehen"), ("~tun", "~zutun"), ("~", "zu ~"), ("~", "zu~")], rules {
        "" => [20 1061, 11 20, 19 10, 6 8, 12 6, 14 6, 18 6, 9 5, 0 3, 2 3, 4 3, 7 3, 13 3, 1 2, 3 2, 5 2, 8 2, 10 2, 15 2, 16 2, 17 2],
        "ben" => [20 32, 0 3, 1 2, 19 1],
        "den" => [20 34, 16 2, 19 2],
        "fen" => [20 55],
        "gen" => [20 78, 10 2, 15 2, 19 2],
        "hen" => [20 90, 11 20, 14 6, 13 3, 17 2, 19 1],
        "achen" => [11 20, 20 6],
        "schen" => [20 30],
        "ehen" => [20 11, 14 6, 13 3, 17 2],
        "gehen" => [14 6, 20 1],
        "ken" => [20 75],
        "len" => [20 60, 2 3, 5 2],
        "tellen" => [2 3, 20 2],
        "men" => [20 39, 12 6, 7 3, 3 2],
        "hmen" => [12 6, 20 4],
        "ommen" => [7 3, 20 2],
        "nen" => [20 49, 8 2],
        "ren" => [20 83, 4 3],
        "ahren" => [4 3, 20 3],
        "sen" => [20 56, 9 5],
        "assen" => [9 5, 20 5],
        "ten" => [20 97, 6 8, 19 3],
        "lten" => [6 8, 20 8, 19 2],
        "ln" => [20 99],
        "rn" => [20 102],
        "un" => [18 6, 20 2],
    } listed {}, true, None),
    // PARTICIPLE_PRES, from INFINITIVE.
    relation!(PARTICIPLE_PRES, [INFINITIVE], [("~n", "~end"), ("~", "~d")], rules {
        "" => [1 4424, 0 9],
        "en" => [1 3571],
        "un" => [0 8],
    } listed {}, true, None),
    // PARTICIPLE_PAST, from IMPERATIVE_SG.
    relation!(PARTICIPLE_PAST, [IMPERATIVE_SG], [], none, false, None),
];
