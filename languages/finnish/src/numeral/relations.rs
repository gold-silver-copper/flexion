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
        "" => [4 34, 1 11, 3 11, 2 9, 0 3],
        "a" => [3 11, 0 3],
        "sta" => [3 11],
        "tta" => [0 3],
        "n" => [4 34, 1 11, 2 9],
        "an" => [4 18],
        "en" => [1 11, 2 9, 4 8],
        "enen" => [1 11, 4 1],
        "nnen" => [2 9, 4 2],
    } listed {}, true, None),
    // GEN_SG, from NOM_SG.
    relation!(GEN_SG, [NOM_SG], [], none, true, None),
    // GEN_PL, from ILL_PL.
    relation!(GEN_PL, [ILL_PL], [("~inkymmeniin", "~enkymmenien"), ("~intuhAnsiin", "~entuhAnsien"), ("~inkolmAttA", "~enkolmAttA"), ("~intoistA", "~entoistA"), ("~eihin", "~ien"), ("~in", "~en")], rules {
        "" => [5 29, 3 10, 0 8, 1 7, 4 3, 2 2],
        "a" => [3 10, 2 2],
        "n" => [5 29, 0 8, 1 7, 4 3],
        "hin" => [4 3],
        "niin" => [5 14, 0 8],
        "eniin" => [0 8, 5 1],
        "oniin" => [5 13],
        "siin" => [5 8, 1 7],
    } listed {
        1 => [
            "kahdeksiintuhansiin", "kaksiintuhansiin", "kolmiintuhansiin", "kuusiintuhansiin",
            "neljiintuhansiin", "viisiintuhansiin",
        ],
    }, true, None),
    // PAR_SG, from NOM_SG.
    relation!(PAR_SG, [NOM_SG], [], none, true, None),
    // PAR_PL, from INE_PL.
    relation!(PAR_PL, [INE_PL], [("~ssAkymmenissA", "~AkymmeniA"), ("~ssAtuhAnsissA", "~AtuhAnsiA"), ("~ssAkolmAttA", "~AkolmAttA"), ("~ssAtoistA", "~AtoistA"), ("~nissA", "~tiA"), ("~issA", "~jA"), ("~ssA", "~A")], rules {
        "" => [6 27, 3 11, 0 9, 1 7, 2 3, 5 3, 4 2],
        "sa" => [6 20, 1 7, 5 3, 4 2],
        "eissa" => [5 3],
        "onissa" => [6 13],
        "nsissa" => [1 7, 6 1],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 9, 6 7],
    } listed {
        4 => [
            "kymmenkunnissa", "tuhatkunnissa",
        ],
    }, true, None),
    // INE_SG, from GEN_SG.
    relation!(INE_SG, [GEN_SG], [("~nkolmAttA", "~ssAkolmAttA"), ("~nkymmenen", "~ssAkymmenessA"), ("~ntuhAnnen", "~ssAtuhAnnessA"), ("~ntoistA", "~ssAtoistA"), ("~n", "~ssA")], rules {
        "" => [4 34, 1 11, 3 11, 2 9, 0 3],
        "a" => [3 11, 0 3],
        "sta" => [3 11],
        "tta" => [0 3],
        "n" => [4 34, 1 11, 2 9],
        "an" => [4 18],
        "en" => [1 11, 2 9, 4 8],
        "enen" => [1 11, 4 1],
        "nnen" => [2 9, 4 2],
    } listed {}, true, None),
    // INE_PL, from ABE_PL.
    relation!(INE_PL, [ABE_PL], [("~ttAkymmenittA", "~ssAkymmenissA"), ("~ttAtuhAnsittA", "~ssAtuhAnsissA"), ("~ttAkolmAttA", "~ssAkolmAttA"), ("~ttAtoistA", "~ssAtoistA"), ("~ttA", "~ssA")], rules {
        "" => [4 33, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 25, 3 11, 1 9, 2 3],
        "sta" => [3 11],
        "tta" => [4 25, 1 9, 2 3],
        "atta" => [2 3],
        "nitta" => [4 15],
        "sitta" => [1 9, 4 4],
        "ä" => [0 11, 4 8],
    } listed {}, true, None),
    // ELA_SG, from INE_SG.
    relation!(ELA_SG, [INE_SG], [("~sAkymmenessA", "~tAkymmenestA"), ("~sAtuhAnnessA", "~tAtuhAnnestA"), ("~sAkolmAttA", "~tAkolmAttA"), ("~sAtoistA", "~tAtoistA"), ("~sA", "~tA")], rules {
        "" => [4 34, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "assa" => [4 18],
        "essa" => [1 9, 4 5],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 8],
    } listed {}, true, None),
    // ELA_PL, from INE_PL.
    relation!(ELA_PL, [INE_PL], [("~sAkymmenissA", "~tAkymmenistA"), ("~sAtuhAnsissA", "~tAtuhAnsistA"), ("~sAkolmAttA", "~tAkolmAttA"), ("~sAtoistA", "~tAtoistA"), ("~sA", "~tA")], rules {
        "" => [4 34, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "nsissa" => [1 9, 4 1],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 8],
    } listed {}, true, None),
    // ILL_SG, from PAR_SG.
    relation!(ILL_SG, [PAR_SG], [("~tAkolmAttA", "~eenkolmAttA"), ("~tAkymmentA", "~eenkymmeneen"), ("~tAtuhAttA", "~eentuhAnteen"), ("~kymmentA", "~nkymmeneen"), ("~tAtoistA", "~eentoistA"), ("~AtoistA", "~eentoistA"), ("~tuhAttA", "~ntuhAnteen"), ("~toistA", "~ntoistA"), ("~ttA", "~nteen"), ("~tA", "~een"), ("~a", "~een"), ("~a", "~in"), ("~", "~n")], rules {
        "" => [12 23, 3 5, 7 4, 1 3, 2 3, 4 3, 6 3, 9 3, 11 3, 0 2, 5 2, 8 2, 10 2],
        "aa" => [12 18],
        "ia" => [11 3],
        "ta" => [7 4, 2 3, 4 3, 6 3, 0 2, 5 2, 10 2, 8 1, 9 1],
        "sta" => [7 4, 4 3, 5 2],
        "ä" => [3 5, 12 5, 1 3, 9 2, 8 1],
        "ää" => [12 5],
    } listed {
        0 => [
            "puoltakolmatta",
        ],
        1 => [
            "kuuttakymmentä",
        ],
        4 => [
            "kuuttatoista", "puoltatoista",
        ],
        5 => [
            "kahtatoista", "yhtätoista",
        ],
        10 => [
            "kahta",
        ],
    }, true, None),
    // ILL_PL, from NOM_SG.
    relation!(ILL_PL, [NOM_SG], [], none, true, None),
    // ADE_SG, from INE_SG.
    relation!(ADE_SG, [INE_SG], [("~ssAkymmenessA", "~llAkymmenellA"), ("~ssAtuhAnnessA", "~llAtuhAnnellA"), ("~ssAkolmAttA", "~llAkolmAttA"), ("~ssAtoistA", "~llAtoistA"), ("~ssA", "~llA")], rules {
        "" => [4 34, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "assa" => [4 18],
        "essa" => [1 9, 4 5],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 8],
    } listed {}, true, None),
    // ADE_PL, from INE_PL.
    relation!(ADE_PL, [INE_PL], [("~ssAkymmenissA", "~llAkymmenillA"), ("~ssAtuhAnsissA", "~llAtuhAnsillA"), ("~ssAkolmAttA", "~llAkolmAttA"), ("~ssAtoistA", "~llAtoistA"), ("~ssA", "~llA")], rules {
        "" => [4 34, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "nsissa" => [1 9, 4 1],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 8],
    } listed {}, true, None),
    // ABL_SG, from INE_SG.
    relation!(ABL_SG, [INE_SG], [("~ssAkymmenessA", "~ltAkymmeneltA"), ("~ssAtuhAnnessA", "~ltAtuhAnneltA"), ("~ssAkolmAttA", "~ltAkolmAttA"), ("~ssAtoistA", "~ltAtoistA"), ("~ssA", "~ltA")], rules {
        "" => [4 34, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "assa" => [4 18],
        "essa" => [1 9, 4 5],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 8],
    } listed {}, true, None),
    // ABL_PL, from INE_PL.
    relation!(ABL_PL, [INE_PL], [("~ssAkymmenissA", "~ltAkymmeniltA"), ("~ssAtuhAnsissA", "~ltAtuhAnsiltA"), ("~ssAkolmAttA", "~ltAkolmAttA"), ("~ssAtoistA", "~ltAtoistA"), ("~ssA", "~ltA")], rules {
        "" => [4 34, 0 11, 3 11, 1 9, 2 3],
        "a" => [4 26, 3 11, 1 9, 2 3],
        "sa" => [4 26, 1 9],
        "nsissa" => [1 9, 4 1],
        "ta" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "ä" => [0 11, 4 8],
    } listed {}, true, None),
    // ALL_SG, from GEN_SG.
    relation!(ALL_SG, [GEN_SG], [("~nkolmAttA", "~llekolmAttA"), ("~nkymmenen", "~llekymmenelle"), ("~ntuhAnnen", "~lletuhAnnelle"), ("~ntoistA", "~lletoistA"), ("~n", "~lle")], rules {
        "" => [4 34, 1 11, 3 11, 2 9, 0 3],
        "a" => [3 11, 0 3],
        "sta" => [3 11],
        "tta" => [0 3],
        "n" => [4 34, 1 11, 2 9],
        "an" => [4 18],
        "en" => [1 11, 2 9, 4 8],
        "enen" => [1 11, 4 1],
        "nnen" => [2 9, 4 2],
    } listed {}, true, None),
    // ALL_PL, from ILL_PL.
    relation!(ALL_PL, [ILL_PL], [("~inkymmeniin", "~llekymmenille"), ("~intuhAnsiin", "~lletuhAnsille"), ("~inkolmAttA", "~llekolmAttA"), ("~intoistA", "~lletoistA"), ("~tiin", "~nille"), ("~hin", "~lle"), ("~in", "~lle")], rules {
        "" => [6 27, 3 11, 0 9, 1 7, 5 4, 2 3, 4 2],
        "a" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "n" => [6 27, 0 9, 1 7, 5 4, 4 2],
        "hin" => [5 4],
        "niin" => [6 14, 0 9],
        "eniin" => [0 9, 6 1],
        "oniin" => [6 13],
        "siin" => [6 8, 1 7],
        "tiin" => [4 2],
    } listed {
        1 => [
            "kahdeksiintuhansiin", "kaksiintuhansiin", "kolmiintuhansiin", "kuusiintuhansiin",
            "kymmeniintuhansiin", "neljiintuhansiin", "viisiintuhansiin",
        ],
    }, true, None),
    // ESS_SG, from ILL_SG.
    relation!(ESS_SG, [ILL_SG], [("~Ankymmeneen", "~nAkymmenenA"), ("~AntuhAnteen", "~nAtuhAntenA"), ("~enkymmeneen", "~nAkymmenenA"), ("~entuhAnteen", "~nAtuhAntenA"), ("~enkolmAttA", "~nAkolmAttA"), ("~AntoistA", "~nAtoistA"), ("~entoistA", "~nAtoistA"), ("~An", "~nA"), ("~en", "~nA"), ("~in", "~nA")], rules {
        "" => [7 23, 8 8, 6 6, 0 5, 2 5, 3 5, 5 5, 1 3, 4 3, 9 3],
        "a" => [6 6, 5 5, 4 3],
        "tta" => [4 3],
        "n" => [7 23, 8 8, 0 5, 2 5, 3 5, 1 3, 9 3],
        "an" => [7 18],
        "en" => [8 8, 0 5, 2 5, 3 5, 1 3],
        "neen" => [0 5, 2 5, 8 1],
        "teen" => [8 6, 3 5, 1 3],
        "in" => [9 3],
        "än" => [7 5],
    } listed {
        1 => [
            "kahdeksaantuhanteen", "neljääntuhanteen", "sataantuhanteen",
        ],
        3 => [
            "kahteentuhanteen", "kolmeentuhanteen", "kuuteentuhanteen", "kymmeneentuhanteen",
            "viiteentuhanteen",
        ],
    }, true, None),
    // ESS_PL, from PAR_PL.
    relation!(ESS_PL, [PAR_PL], [("~jAkymmeniA", "~inAkymmeninA"), ("~jAtuhAnsiA", "~inAtuhAnsinA"), ("~AkolmAttA", "~nAkolmAttA"), ("~AkymmeniA", "~nAkymmeninA"), ("~AtuhAnsiA", "~nAtuhAnsinA"), ("~AtoistA", "~nAtoistA"), ("~jA", "~inA"), ("~a", "~nA"), ("~ä", "~nA")], rules {
        "" => [7 22, 5 11, 3 9, 4 7, 8 7, 6 4, 2 3, 0 2, 1 2],
        "a" => [7 22, 5 11, 4 7, 6 4, 2 3, 1 2],
        "ia" => [7 22, 4 7, 1 2],
        "nia" => [7 13],
        "nsia" => [4 7, 1 2, 7 1],
        "ja" => [6 4],
        "ta" => [5 11, 2 3],
        "sta" => [5 11],
        "tta" => [2 3],
        "ä" => [3 9, 8 7, 0 2],
    } listed {
        1 => [
            "parejatuhansia", "satojatuhansia",
        ],
    }, true, None),
    // TRA_SG, from GEN_SG.
    relation!(TRA_SG, [GEN_SG], [("~nkolmAttA", "~ksikolmAttA"), ("~nkymmenen", "~ksikymmeneksi"), ("~ntuhAnnen", "~ksituhAnneksi"), ("~ntoistA", "~ksitoistA"), ("~n", "~ksi")], rules {
        "" => [4 34, 1 11, 3 11, 2 9, 0 3],
        "a" => [3 11, 0 3],
        "sta" => [3 11],
        "tta" => [0 3],
        "n" => [4 34, 1 11, 2 9],
        "an" => [4 18],
        "en" => [1 11, 2 9, 4 8],
        "enen" => [1 11, 4 1],
        "nnen" => [2 9, 4 2],
    } listed {}, true, None),
    // TRA_PL, from ALL_PL.
    relation!(TRA_PL, [ALL_PL], [("~llekymmenille", "~ksikymmeniksi"), ("~lletuhAnsille", "~ksituhAnsiksi"), ("~llekolmAttA", "~ksikolmAttA"), ("~lletoistA", "~ksitoistA"), ("~lle", "~ksi")], rules {
        "" => [4 34, 0 11, 3 11, 1 9, 2 3],
        "a" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "e" => [4 34, 0 11, 1 9],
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
    // ABE_SG, from GEN_SG.
    relation!(ABE_SG, [GEN_SG], [("~nkolmAttA", "~ttAkolmAttA"), ("~nkymmenen", "~ttAkymmenettA"), ("~ntuhAnnen", "~ttAtuhAnnettA"), ("~ntoistA", "~ttAtoistA"), ("~n", "~ttA")], rules {
        "" => [4 33, 1 11, 3 11, 2 9, 0 3],
        "a" => [3 11, 0 3],
        "sta" => [3 11],
        "tta" => [0 3],
        "n" => [4 33, 1 11, 2 9],
        "an" => [4 18],
        "en" => [1 11, 2 9, 4 7],
        "enen" => [1 11, 4 1],
        "nnen" => [2 9, 4 2],
    } listed {}, true, None),
    // ABE_PL, from TRA_PL.
    relation!(ABE_PL, [TRA_PL], [("~ksikymmeniksi", "~ttAkymmenittA"), ("~ksituhAnsiksi", "~ttAtuhAnsittA"), ("~ksikolmAttA", "~ttAkolmAttA"), ("~ksitoistA", "~ttAtoistA"), ("~ksi", "~ttA")], rules {
        "" => [4 33, 0 11, 3 11, 1 9, 2 3],
        "a" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "i" => [4 33, 0 11, 1 9],
        "niksi" => [4 16, 0 11],
        "eniksi" => [0 11, 4 1],
        "oniksi" => [4 13],
        "siksi" => [1 9, 4 7],
    } listed {}, true, None),
    // INS_SG, from GEN_SG.
    relation!(INS_SG, [GEN_SG], [("~", "~")], rules {
        "" => [0 2],
    } listed {}, true, None),
    // INS_PL, from ALL_PL.
    relation!(INS_PL, [ALL_PL], [("~llekymmenille", "~nkymmenin"), ("~lletuhAnsille", "~ntuhAnsin"), ("~llekolmAttA", "~nkolmAttA"), ("~lletoistA", "~ntoistA"), ("~lle", "~n")], rules {
        "" => [4 34, 0 11, 3 11, 1 9, 2 3],
        "a" => [3 11, 2 3],
        "sta" => [3 11],
        "tta" => [2 3],
        "e" => [4 34, 0 11, 1 9],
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
    relation!(COM_SG, [ILL_SG], [], none, true, Some((ILL_PL, COM_PL))),
    // COM_PL, from ILL_PL.
    relation!(COM_PL, [ILL_PL], [("~hinkymmeniin", "~nekymmenine"), ("~hintuhAnsiin", "~netuhAnsine"), ("~inkymmeniin", "~nekymmenine"), ("~intuhAnsiin", "~netuhAnsine"), ("~inkolmAttA", "~nekolmAttA"), ("~intoistA", "~netoistA"), ("~hin", "~ne"), ("~in", "~ne")], rules {
        "" => [7 27, 5 11, 2 9, 3 7, 6 4, 4 3, 0 2, 1 2],
        "a" => [5 11, 4 3],
        "sta" => [5 11],
        "tta" => [4 3],
        "n" => [7 27, 2 9, 3 7, 6 4, 0 2, 1 2],
        "hin" => [6 4],
        "niin" => [7 14, 2 9, 0 2],
        "eniin" => [2 9, 0 2, 7 1],
        "oniin" => [7 13],
        "siin" => [3 7, 7 7, 1 2],
    } listed {
        1 => [
            "pareihintuhansiin", "satoihintuhansiin",
        ],
        3 => [
            "kahdeksiintuhansiin", "kaksiintuhansiin", "kolmiintuhansiin", "kuusiintuhansiin",
            "kymmeniintuhansiin", "neljiintuhansiin", "viisiintuhansiin",
        ],
    }, true, None),
];
