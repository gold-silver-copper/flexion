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
    // NOM_PL, from GEN_SG.
    relation!(NOM_PL, [GEN_SG], [("~nkolmAttA", "~tkolmAttA"), ("~nkymmenen", "~tkymmenet"), ("~ntuhAnnen", "~ttuhAnnet"), ("~ntoistA", "~ttoistA"), ("~n", "~t")], rules {
        "" => [4 36, 1 11, 3 11, 2 9, 0 3],
        "a" => [3 11, 0 3],
        "sta" => [3 11],
        "tta" => [0 3],
        "n" => [4 36, 1 11, 2 9],
        "an" => [4 18],
        "en" => [1 11, 2 9, 4 8],
        "enen" => [1 11, 4 1],
        "nnen" => [2 9, 4 2],
        "än" => [4 7],
    } listed {}, true, None),
    // GEN_SG, from NOM_SG.
    relation!(GEN_SG, [NOM_SG], [], none, true, None),
    // GEN_PL, from COM_PL.
    relation!(GEN_PL, [COM_PL], [("~nekymmenine", "~enkymmenien"), ("~netuhAnsine", "~entuhAnsien"), ("~nekolmAttA", "~enkolmAttA"), ("~netoistA", "~entoistA"), ("~eine", "~ien"), ("~ne", "~en")], rules {
        "" => [5 29, 3 10, 0 8, 1 7, 4 3, 2 2],
        "a" => [3 10, 2 2],
        "e" => [5 29, 0 8, 1 7, 4 3],
        "eine" => [4 3],
        "nine" => [5 14, 0 8],
        "enine" => [0 8, 5 1],
        "onine" => [5 13],
        "sine" => [1 7, 5 7],
    } listed {
        1 => [
            "kahdeksinetuhansine", "kaksinetuhansine", "kolminetuhansine", "kuusinetuhansine",
            "neljinetuhansine", "viisinetuhansine",
        ],
    }, true, None),
    // PAR_SG, from ILL_SG.
    relation!(PAR_SG, [ILL_SG], [("~eenkymmeneen", "~tAkymmentA"), ("~eentuhAnteen", "~tAtuhAttA"), ("~eenkolmAttA", "~tAkolmAttA"), ("~nkymmeneen", "~kymmentA"), ("~ntuhAnteen", "~tuhAttA"), ("~eentoistA", "~AtoistA"), ("~eentoistA", "~tAtoistA"), ("~ntoistA", "~toistA"), ("~nteen", "~ttA"), ("~een", "~A"), ("~een", "~tA"), ("~in", "~A"), ("~n", "~")], rules {
        "" => [12 24, 3 5, 7 4, 0 3, 1 3, 4 3, 6 3, 10 3, 11 3, 2 2, 5 2, 8 2, 9 2],
        "a" => [7 4, 6 3, 2 2, 5 2],
        "an" => [12 18],
        "en" => [3 5, 0 3, 1 3, 4 3, 10 3, 8 2, 9 2],
        "neen" => [3 5, 0 3, 10 1],
        "in" => [11 3],
        "än" => [12 6],
    } listed {
        0 => [
            "kuuteenkymmeneen", "viiteenkymmeneen",
        ],
        5 => [
            "kahteentoista", "yhteentoista",
        ],
        6 => [
            "kuuteentoista", "puoleentoista",
        ],
        9 => [
            "kahteen",
        ],
    }, true, None),
    // PAR_PL, from INE_PL.
    relation!(PAR_PL, [INE_PL], [("~ssAkymmenissA", "~AkymmeniA"), ("~ssAtuhAnsissA", "~AtuhAnsiA"), ("~ssAkolmAttA", "~AkolmAttA"), ("~ssAtoistA", "~AtoistA"), ("~nissA", "~tiA"), ("~issA", "~jA"), ("~ssA", "~A")], rules {
        "" => [6 29, 3 11, 0 9, 1 7, 2 3, 5 3, 4 2],
        "sa" => [6 20, 1 7, 5 3, 4 2],
        "eissa" => [5 3],
        "onissa" => [6 13],
        "nsissa" => [1 7, 6 1],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 9, 6 9],
    } listed {
        0 => [
            "kaksissakymmenissä", "kolmissakymmenissä", "kuusissakymmenissä", "viisissäkymmenissä",
        ],
        4 => [
            "kymmenkunnissa", "tuhatkunnissa",
        ],
    }, true, None),
    // INE_SG, from GEN_SG.
    relation!(INE_SG, [GEN_SG], [("~nkolmAttA", "~ssAkolmAttA"), ("~nkymmenen", "~ssAkymmenessA"), ("~ntuhAnnen", "~ssAtuhAnnessA"), ("~ntoistA", "~ssAtoistA"), ("~n", "~ssA")], rules {
        "" => [4 36, 1 11, 3 11, 2 9, 0 3],
        "a" => [3 11, 0 3],
        "sta" => [3 11],
        "tta" => [0 3],
        "n" => [4 36, 1 11, 2 9],
        "an" => [4 18],
        "en" => [1 11, 2 9, 4 8],
        "enen" => [1 11, 4 1],
        "nnen" => [2 9, 4 2],
        "än" => [4 7],
    } listed {}, true, None),
    // INE_PL, from GEN_SG.
    relation!(INE_PL, [GEN_SG], [("~denkymmenen", "~sissAkymmenissA"), ("~dentuhAnnen", "~sissAtuhAnsissA"), ("~Ankymmenen", "~issAkymmenissA"), ("~AntuhAnnen", "~issAtuhAnsissA"), ("~enkymmenen", "~issAkymmenissA"), ("~entuhAnnen", "~issAtuhAnsissA"), ("~hdentoistA", "~ksissAtoistA"), ("~dentoistA", "~sissAtoistA"), ("~AntoistA", "~issAtoistA"), ("~entoistA", "~issAtoistA"), ("~den", "~sissA"), ("~nen", "~sissA"), ("~An", "~issA"), ("~en", "~issA"), ("~in", "~eissA")], rules {
        "" => [12 23, 8 5, 2 4, 14 3, 0 2, 1 2, 3 2, 4 2, 5 2, 6 2, 7 2, 9 2, 10 2, 11 2, 13 2],
        "a" => [8 5, 6 2, 7 2, 9 2],
        "an" => [12 17],
        "en" => [2 4, 0 2, 1 2, 3 2, 4 2, 5 2, 10 2, 11 2, 13 2],
        "in" => [14 3],
        "än" => [12 6],
    } listed {}, true, None),
    // ELA_SG, from INE_SG.
    relation!(ELA_SG, [INE_SG], [("~sAkymmenessA", "~tAkymmenestA"), ("~sAtuhAnnessA", "~tAtuhAnnestA"), ("~sAkolmAttA", "~tAkolmAttA"), ("~sAtoistA", "~tAtoistA"), ("~sA", "~tA")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "assa" => [4 18],
        "essa" => [1 9, 4 5],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 10],
        "ässä" => [4 7],
    } listed {
        0 => [
            "kahdessakymmenessä", "kolmessakymmenessä", "kuudessakymmenessä", "viidessäkymmenessä",
        ],
    }, true, None),
    // ELA_PL, from INE_PL.
    relation!(ELA_PL, [INE_PL], [("~sAkymmenissA", "~tAkymmenistA"), ("~sAtuhAnsissA", "~tAtuhAnsistA"), ("~sAkolmAttA", "~tAkolmAttA"), ("~sAtoistA", "~tAtoistA"), ("~sA", "~tA")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "nsissa" => [1 9, 4 1],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 10],
        "nissä" => [0 11, 4 1],
    } listed {}, true, None),
    // ILL_SG, from PAR_PL.
    relation!(ILL_SG, [PAR_PL], [("~siAkymmeniA", "~teenkymmeneen"), ("~siAtuhAnsiA", "~teentuhAnteen"), ("~iAkymmeniA", "~AAnkymmeneen"), ("~iAkymmeniA", "~eenkymmeneen"), ("~iAtuhAnsiA", "~AAntuhAnteen"), ("~iAtuhAnsiA", "~eentuhAnteen"), ("~ksiAtoistA", "~hteentoistA"), ("~siAtoistA", "~teentoistA"), ("~iAtoistA", "~AAntoistA"), ("~iAtoistA", "~eentoistA"), ("~ksiA", "~hteen"), ("~ejA", "~iin"), ("~ojA", "~AAn"), ("~siA", "~teen"), ("~iA", "~AAn"), ("~iA", "~een")], rules {
        "" => [14 23, 8 5, 2 4, 13 4, 11 3, 0 2, 1 2, 3 2, 4 2, 5 2, 6 2, 7 2, 9 2, 10 2, 15 2, 12 1],
        "nia" => [14 13],
        "sia" => [1 2, 4 2, 5 2, 10 2, 13 2, 14 1],
        "ja" => [11 3, 12 1],
        "ta" => [8 5, 6 2, 7 2, 9 2],
        "niä" => [2 4, 0 2, 3 2, 15 1],
    } listed {
        0 => [
            "kuusiakymmeniä", "viisiäkymmeniä",
        ],
        1 => [
            "kuusiatuhansia", "viisiätuhansia",
        ],
        3 => [
            "kolmiakymmeniä",
        ],
        4 => [
            "kahdeksiatuhansia", "neljiätuhansia",
        ],
        5 => [
            "kolmiatuhansia", "kymmeniätuhansia",
        ],
        6 => [
            "kaksiatoista", "yksiätoista",
        ],
        7 => [
            "kuusiatoista",
        ],
        9 => [
            "kolmiatoista", "puoliatoista",
        ],
    }, true, None),
    // ILL_PL, from GEN_PL.
    relation!(ILL_PL, [GEN_PL], [], none, false, None),
    // ADE_SG, from INE_SG.
    relation!(ADE_SG, [INE_SG], [("~ssAkymmenessA", "~llAkymmenellA"), ("~ssAtuhAnnessA", "~llAtuhAnnellA"), ("~ssAkolmAttA", "~llAkolmAttA"), ("~ssAtoistA", "~llAtoistA"), ("~ssA", "~llA")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "assa" => [4 18],
        "essa" => [1 9, 4 5],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 10],
        "ässä" => [4 7],
    } listed {
        0 => [
            "kahdessakymmenessä", "kolmessakymmenessä", "kuudessakymmenessä", "viidessäkymmenessä",
        ],
    }, true, None),
    // ADE_PL, from INE_PL.
    relation!(ADE_PL, [INE_PL], [("~ssAkymmenissA", "~llAkymmenillA"), ("~ssAtuhAnsissA", "~llAtuhAnsillA"), ("~ssAkolmAttA", "~llAkolmAttA"), ("~ssAtoistA", "~llAtoistA"), ("~ssA", "~llA")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "nsissa" => [1 9, 4 1],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 10],
        "nissä" => [0 11, 4 1],
    } listed {}, true, None),
    // ABL_SG, from INE_SG.
    relation!(ABL_SG, [INE_SG], [("~ssAkymmenessA", "~ltAkymmeneltA"), ("~ssAtuhAnnessA", "~ltAtuhAnneltA"), ("~ssAkolmAttA", "~ltAkolmAttA"), ("~ssAtoistA", "~ltAtoistA"), ("~ssA", "~ltA")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "assa" => [4 18],
        "essa" => [1 9, 4 5],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 10],
        "ässä" => [4 7],
    } listed {
        0 => [
            "kahdessakymmenessä", "kolmessakymmenessä", "kuudessakymmenessä", "viidessäkymmenessä",
        ],
    }, true, None),
    // ABL_PL, from INE_PL.
    relation!(ABL_PL, [INE_PL], [("~ssAkymmenissA", "~ltAkymmeniltA"), ("~ssAtuhAnsissA", "~ltAtuhAnsiltA"), ("~ssAkolmAttA", "~ltAkolmAttA"), ("~ssAtoistA", "~ltAtoistA"), ("~ssA", "~ltA")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "nsissa" => [1 9, 4 1],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 10],
        "nissä" => [0 11, 4 1],
    } listed {}, true, None),
    // ALL_SG, from GEN_SG.
    relation!(ALL_SG, [GEN_SG], [("~nkolmAttA", "~llekolmAttA"), ("~nkymmenen", "~llekymmenelle"), ("~ntuhAnnen", "~lletuhAnnelle"), ("~ntoistA", "~lletoistA"), ("~n", "~lle")], rules {
        "" => [4 36, 1 11, 3 11, 2 9, 0 3],
        "a" => [3 11, 0 3],
        "sta" => [3 11],
        "tta" => [0 3],
        "n" => [4 36, 1 11, 2 9],
        "an" => [4 18],
        "en" => [1 11, 2 9, 4 8],
        "enen" => [1 11, 4 1],
        "nnen" => [2 9, 4 2],
        "än" => [4 7],
    } listed {}, true, None),
    // ALL_PL, from INE_PL.
    relation!(ALL_PL, [INE_PL], [("~ssAkymmenissA", "~llekymmenille"), ("~ssAtuhAnsissA", "~lletuhAnsille"), ("~ssAkolmAttA", "~llekolmAttA"), ("~ssAtoistA", "~lletoistA"), ("~ssA", "~lle")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "nsissa" => [1 9, 4 1],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 10],
        "nissä" => [0 11, 4 1],
    } listed {}, true, None),
    // ESS_SG, from INE_SG.
    relation!(ESS_SG, [INE_SG], [("~dessAkymmenessA", "~tenAkymmenenA"), ("~dessAtuhAnnessA", "~tenAtuhAntenA"), ("~dessAkolmAttA", "~tenAkolmAttA"), ("~ssAkymmenessA", "~nAkymmenenA"), ("~ssAtuhAnnessA", "~nAtuhAntenA"), ("~dessAtoistA", "~tenAtoistA"), ("~ssAtoistA", "~nAtoistA"), ("~dessA", "~tenA"), ("~nAssA", "~tAnA"), ("~nessA", "~tenA"), ("~ssA", "~nA")], rules {
        "" => [10 26, 3 7, 6 7, 4 5, 5 4, 0 3, 1 3, 7 3, 2 2, 8 2, 9 2],
        "sa" => [10 19, 4 5, 1 3, 7 2, 8 2, 9 1],
        "assa" => [10 15, 8 2],
        "essa" => [4 5, 1 3, 7 2, 9 1, 10 1],
        "ta" => [6 7, 5 4, 2 2],
        "ä" => [3 7, 10 7, 0 3, 7 1, 9 1],
        "ässä" => [10 6],
    } listed {
        0 => [
            "kahdessakymmenessä", "kuudessakymmenessä", "viidessäkymmenessä",
        ],
        1 => [
            "kahdessatuhannessa", "kuudessatuhannessa", "viidessätuhannessa",
        ],
        3 => [
            "kolmessakymmenessä",
        ],
        5 => [
            "kahdessatoista", "kuudessatoista", "yhdessätoista",
        ],
        7 => [
            "kahdessa",
        ],
        8 => [
            "kymmenkunnassa", "tuhatkunnassa",
        ],
    }, true, None),
    // ESS_PL, from PAR_PL.
    relation!(ESS_PL, [PAR_PL], [("~jAkymmeniA", "~inAkymmeninA"), ("~jAtuhAnsiA", "~inAtuhAnsinA"), ("~AkolmAttA", "~nAkolmAttA"), ("~AkymmeniA", "~nAkymmeninA"), ("~AtuhAnsiA", "~nAtuhAnsinA"), ("~AtoistA", "~nAtoistA"), ("~jA", "~inA"), ("~a", "~nA"), ("~ä", "~nA")], rules {
        "" => [7 22, 5 11, 3 9, 8 9, 4 7, 6 4, 2 3, 0 2, 1 2],
        "a" => [7 22, 5 11, 4 7, 6 4, 2 3, 1 2],
        "ia" => [7 22, 4 7, 1 2],
        "nia" => [7 13],
        "nsia" => [4 7, 1 2, 7 1],
        "ja" => [6 4],
        "ta" => [5 11, 2 3],
        "sta" => [5 11],
        "tta" => [2 3],
        "ä" => [3 9, 8 9, 0 2],
        "niä" => [3 9, 0 2, 8 1],
    } listed {
        1 => [
            "parejatuhansia", "satojatuhansia",
        ],
    }, true, None),
    // TRA_SG, from ALL_SG.
    relation!(TRA_SG, [ALL_SG], [("~llekymmenelle", "~ksikymmeneksi"), ("~lletuhAnnelle", "~ksituhAnneksi"), ("~llekolmAttA", "~ksikolmAttA"), ("~lletoistA", "~ksitoistA"), ("~lle", "~ksi")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "e" => [4 36, 0 11, 1 9],
        "alle" => [4 18],
        "elle" => [0 11, 1 9, 4 8],
        "enelle" => [0 11, 4 1],
        "nnelle" => [1 9, 4 2],
    } listed {}, true, None),
    // TRA_PL, from ALL_PL.
    relation!(TRA_PL, [ALL_PL], [("~llekymmenille", "~ksikymmeniksi"), ("~lletuhAnsille", "~ksituhAnsiksi"), ("~llekolmAttA", "~ksikolmAttA"), ("~lletoistA", "~ksitoistA"), ("~lle", "~ksi")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "e" => [4 36, 0 11, 1 9],
        "nille" => [4 16, 0 11],
        "enille" => [0 11, 4 1],
        "onille" => [4 13],
        "sille" => [1 9, 4 8],
    } listed {
        1 => [
            "kahdeksilletuhansille", "kaksilletuhansille", "kolmilletuhansille",
            "kuusilletuhansille", "kymmenilletuhansille", "neljilletuhansille",
            "pareilletuhansille", "sadoilletuhansille", "viisilletuhansille",
        ],
    }, true, None),
    // ABE_SG, from INE_SG.
    relation!(ABE_SG, [INE_SG], [("~ssAkymmenessA", "~ttAkymmenettA"), ("~ssAtuhAnnessA", "~ttAtuhAnnettA"), ("~ssAkolmAttA", "~ttAkolmAttA"), ("~ssAtoistA", "~ttAtoistA"), ("~ssA", "~ttA")], rules {
        "" => [4 35, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 25, 3 11, 1 9, 2 3],
        "sa" => [4 25, 1 9],
        "assa" => [4 18],
        "essa" => [1 9, 4 4],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 10],
        "ässä" => [4 7],
    } listed {
        0 => [
            "kahdessakymmenessä", "kolmessakymmenessä", "kuudessakymmenessä", "viidessäkymmenessä",
        ],
    }, true, None),
    // ABE_PL, from INE_PL.
    relation!(ABE_PL, [INE_PL], [("~ssAkymmenissA", "~ttAkymmenittA"), ("~ssAtuhAnsissA", "~ttAtuhAnsittA"), ("~ssAkolmAttA", "~ttAkolmAttA"), ("~ssAtoistA", "~ttAtoistA"), ("~ssA", "~ttA")], rules {
        "" => [4 35, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 25, 3 11, 1 9, 2 3],
        "sa" => [4 25, 1 9],
        "nissa" => [4 15],
        "sissa" => [1 9, 4 4],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 10],
        "nissä" => [0 11, 4 1],
    } listed {}, true, None),
    // INS_SG, from GEN_SG.
    relation!(INS_SG, [GEN_SG], [("~", "~")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // INS_PL, from ALL_PL.
    relation!(INS_PL, [ALL_PL], [("~llekymmenille", "~nkymmenin"), ("~lletuhAnsille", "~ntuhAnsin"), ("~llekolmAttA", "~nkolmAttA"), ("~lletoistA", "~ntoistA"), ("~lle", "~n")], rules {
        "" => [4 36, 0 11, 3 11, 1 9, 2 3],
        "a" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "e" => [4 36, 0 11, 1 9],
        "nille" => [4 16, 0 11],
        "enille" => [0 11, 4 1],
        "onille" => [4 13],
        "sille" => [1 9, 4 8],
    } listed {
        1 => [
            "kahdeksilletuhansille", "kaksilletuhansille", "kolmilletuhansille",
            "kuusilletuhansille", "kymmenilletuhansille", "neljilletuhansille",
            "pareilletuhansille", "sadoilletuhansille", "viisilletuhansille",
        ],
    }, true, None),
    // COM_SG, from ILL_SG. Few or no words have it: changed as ILL_PL is into COM_PL.
    relation!(COM_SG, [ILL_SG], [("~hinkymmeniin", "~nekymmenine"), ("~hintuhAnsiin", "~netuhAnsine"), ("~inkymmeniin", "~nekymmenine"), ("~intuhAnsiin", "~netuhAnsine"), ("~inkolmAttA", "~nekolmAttA"), ("~intoistA", "~netoistA"), ("~hin", "~ne"), ("~in", "~ne")], rules {
        "" => [7 29, 5 11, 2 9, 3 7, 6 4, 4 3, 0 2, 1 2],
        "a" => [5 11, 4 3],
        "sta" => [5 11],
        "tta" => [4 3],
        "n" => [7 29, 2 9, 3 7, 6 4, 0 2, 1 2],
        "hin" => [6 4],
        "niin" => [7 14, 2 9, 0 2],
        "eniin" => [2 9, 0 2, 7 1],
        "oniin" => [7 13],
        "siin" => [3 7, 7 7, 1 2],
    } listed {}, true, Some((ILL_PL, COM_PL))),
    // COM_PL, from ALL_PL.
    relation!(COM_PL, [ALL_PL], [("~llekymmenille", "~nekymmenine"), ("~lletuhAnsille", "~netuhAnsine"), ("~llekolmAttA", "~nekolmAttA"), ("~lletoistA", "~netoistA"), ("~nille", "~tine"), ("~lle", "~ne")], rules {
        "" => [5 30, 3 11, 0 10, 1 8, 2 3, 4 2],
        "a" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "e" => [5 30, 0 10, 1 8, 4 2],
        "enille" => [0 10, 5 1],
        "onille" => [5 13],
        "sille" => [1 8, 5 7],
    } listed {
        1 => [
            "kahdeksilletuhansille", "kaksilletuhansille", "kolmilletuhansille",
            "kuusilletuhansille", "kymmenilletuhansille", "neljilletuhansille",
            "pareilletuhansille", "viisilletuhansille",
        ],
        4 => [
            "kymmenkunnille", "tuhatkunnille",
        ],
    }, true, None),
];
