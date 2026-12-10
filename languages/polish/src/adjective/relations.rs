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
pub(super) static RELATIONS: [Relation<'static>; 61] = [
    // NOM_M_ANIM, from NOM_M_INAN.
    relation!(NOM_M_ANIM, [NOM_M_INAN], [("~", "~")], rules {
        "" => [0 12557],
    } listed {}, true, None),
    // NOM_F_ANIM, from NOM_M_INAN.
    relation!(NOM_F_ANIM, [NOM_M_INAN], [], none, false, None),
    // NOM_F_INAN, from NOM_F_ANIM.
    relation!(NOM_F_INAN, [NOM_F_ANIM], [], none, true, None),
    // NOM_N_ANIM, from NOM_F_ANIM.
    relation!(NOM_N_ANIM, [NOM_F_ANIM], [("~a", "~e"), ("~a", "~ie")], rules {
        "" => [0 10667, 1 1889],
        "ca" => [0 594],
        "da" => [0 16],
        "ga" => [1 46],
        "ha" => [0 18],
        "ia" => [0 224],
        "ka" => [1 1843],
        "la" => [0 23],
        "ma" => [0 31],
        "na" => [0 4906],
        "ra" => [0 38],
        "sa" => [0 36],
        "ta" => [0 644],
        "wa" => [0 2769],
        "za" => [0 1056],
        "ła" => [0 286],
    } listed {}, true, None),
    // NOM_N_INAN, from NOM_N_ANIM.
    relation!(NOM_N_INAN, [NOM_N_ANIM], [], none, true, None),
    // NOM_VIR_ANIM, from NOM_F_ANIM.
    relation!(NOM_VIR_ANIM, [NOM_F_ANIM], [("~cha", "~si"), ("~ona", "~eni"), ("~oła", "~eli"), ("~sna", "~śni"), ("~sta", "~ści"), ("~sła", "~śli"), ("~zna", "~źni"), ("~zła", "~źli"), ("~ga", "~dzy"), ("~ja", "~i"), ("~ka", "~cy"), ("~ta", "~ci"), ("~za", "~i"), ("~ła", "~li"), ("~a", "~"), ("~a", "~i"), ("~a", "~y"), ("~a", "~zi"), ("~a", "~zy")], rules {
        "" => [15 7304, 10 1843, 16 932, 12 742, 11 437, 1 420, 13 252, 14 224, 4 207, 8 46, 18 38, 3 36, 5 24, 0 16, 17 16, 7 7, 6 4, 2 2, 9 2],
        "ca" => [16 594],
        "da" => [17 16],
        "ga" => [8 46],
        "ha" => [0 16],
        "ia" => [14 224],
        "ja" => [9 2],
        "ka" => [10 1843],
        "la" => [15 23],
        "ma" => [15 31],
        "na" => [15 4446, 1 420, 3 36, 6 4],
        "ana" => [15 608],
        "bna" => [15 70],
        "dna" => [15 167],
        "jna" => [15 502],
        "lna" => [15 637],
        "mna" => [15 54],
        "nna" => [15 220],
        "ona" => [1 420, 15 15],
        "iona" => [1 133],
        "elona" => [15 6, 1 4],
        "wona" => [15 8],
        "zona" => [1 159],
        "rna" => [15 199],
        "sna" => [3 36],
        "tna" => [15 238],
        "wna" => [15 275],
        "zna" => [15 1208, 6 4],
        "azna" => [6 3],
        "czna" => [15 1168],
        "śna" => [15 44],
        "żna" => [15 99],
        "pa" => [15 6],
        "ra" => [18 38],
        "sa" => [15 24, 16 12],
        "łosa" => [15 17, 16 1],
        "ta" => [11 437, 4 207],
        "ata" => [11 157],
        "ita" => [11 46],
        "rta" => [11 48],
        "sta" => [4 207],
        "uta" => [11 23],
        "yta" => [11 29],
        "ęta" => [11 117],
        "wa" => [15 2769],
        "za" => [12 742, 16 314],
        "cza" => [16 302],
        "rza" => [16 10],
        "sza" => [12 742],
        "ła" => [13 252, 5 24, 7 7, 2 2],
        "ała" => [13 108],
        "gła" => [13 37],
        "kła" => [13 27],
        "oła" => [2 2, 13 2],
        "sła" => [5 24],
        "zła" => [13 10, 7 7],
        "ża" => [16 12],
    } listed {}, true, None),
    // NOM_VIR_INAN, from NOM_VIR_ANIM.
    relation!(NOM_VIR_INAN, [NOM_VIR_ANIM], [], none, true, None),
    // NOM_NVIR_ANIM, from NOM_N_ANIM.
    relation!(NOM_NVIR_ANIM, [NOM_N_ANIM], [], none, false, None),
    // NOM_NVIR_INAN, from NOM_N_ANIM.
    relation!(NOM_NVIR_INAN, [NOM_N_ANIM], [], none, false, None),
    // GEN_M_ANIM, from NOM_F_ANIM.
    relation!(GEN_M_ANIM, [NOM_F_ANIM], [("~a", "~ego"), ("~a", "~iego")], rules {
        "" => [0 10667, 1 1890],
        "ca" => [0 594],
        "da" => [0 16],
        "ga" => [1 46],
        "ha" => [0 18],
        "ia" => [0 224],
        "ka" => [1 1844],
        "la" => [0 23],
        "ma" => [0 31],
        "na" => [0 4906],
        "ra" => [0 38],
        "sa" => [0 36],
        "ta" => [0 644],
        "wa" => [0 2769],
        "za" => [0 1056],
        "ła" => [0 286],
    } listed {}, true, None),
    // GEN_M_INAN, from GEN_M_ANIM.
    relation!(GEN_M_INAN, [GEN_M_ANIM], [], none, true, None),
    // GEN_F_ANIM, from NOM_F_ANIM.
    relation!(GEN_F_ANIM, [NOM_F_ANIM], [("~a", "~ej"), ("~a", "~iej")], rules {
        "" => [0 10667, 1 1890],
        "ca" => [0 594],
        "da" => [0 16],
        "ga" => [1 46],
        "ha" => [0 18],
        "ia" => [0 224],
        "ka" => [1 1844],
        "la" => [0 23],
        "ma" => [0 31],
        "na" => [0 4906],
        "ra" => [0 38],
        "sa" => [0 36],
        "ta" => [0 644],
        "wa" => [0 2769],
        "za" => [0 1056],
        "ła" => [0 286],
    } listed {}, true, None),
    // GEN_F_INAN, from GEN_F_ANIM.
    relation!(GEN_F_INAN, [GEN_F_ANIM], [], none, true, None),
    // GEN_N_ANIM, from GEN_M_ANIM.
    relation!(GEN_N_ANIM, [GEN_M_ANIM], [], none, true, None),
    // GEN_N_INAN, from GEN_M_ANIM.
    relation!(GEN_N_INAN, [GEN_M_ANIM], [], none, true, None),
    // GEN_VIR_ANIM, from NOM_F_ANIM.
    relation!(GEN_VIR_ANIM, [NOM_F_ANIM], [("~ja", "~ich"), ("~a", "~ch"), ("~a", "~ich"), ("~a", "~ych")], rules {
        "" => [3 10418, 2 1913, 1 224, 0 2],
        "ca" => [3 594],
        "da" => [3 16],
        "ga" => [2 46],
        "ha" => [3 18],
        "ia" => [1 224],
        "ja" => [0 2],
        "ka" => [2 1844],
        "la" => [2 23],
        "ma" => [3 31],
        "na" => [3 4906],
        "ra" => [3 38],
        "sa" => [3 36],
        "ta" => [3 644],
        "wa" => [3 2769],
        "za" => [3 1056],
        "ła" => [3 286],
    } listed {
        0 => [
            "nieswoja", "żmija",
        ],
    }, true, None),
    // GEN_VIR_INAN, from GEN_VIR_ANIM.
    relation!(GEN_VIR_INAN, [GEN_VIR_ANIM], [], none, true, None),
    // GEN_NVIR_ANIM, from GEN_VIR_ANIM.
    relation!(GEN_NVIR_ANIM, [GEN_VIR_ANIM], [], none, true, None),
    // GEN_NVIR_INAN, from GEN_VIR_ANIM.
    relation!(GEN_NVIR_INAN, [GEN_VIR_ANIM], [], none, true, None),
    // DAT_M_ANIM, from NOM_F_ANIM.
    relation!(DAT_M_ANIM, [NOM_F_ANIM], [("~a", "~emu"), ("~a", "~iemu")], rules {
        "" => [0 10667, 1 1890],
        "ca" => [0 594],
        "da" => [0 16],
        "ga" => [1 46],
        "ha" => [0 18],
        "ia" => [0 224],
        "ka" => [1 1844],
        "la" => [0 23],
        "ma" => [0 31],
        "na" => [0 4906],
        "ra" => [0 38],
        "sa" => [0 36],
        "ta" => [0 644],
        "wa" => [0 2769],
        "za" => [0 1056],
        "ła" => [0 286],
    } listed {}, true, None),
    // DAT_M_INAN, from DAT_M_ANIM.
    relation!(DAT_M_INAN, [DAT_M_ANIM], [], none, true, None),
    // DAT_F_ANIM, from GEN_F_ANIM.
    relation!(DAT_F_ANIM, [GEN_F_ANIM], [], none, true, None),
    // DAT_F_INAN, from GEN_F_ANIM.
    relation!(DAT_F_INAN, [GEN_F_ANIM], [], none, true, None),
    // DAT_N_ANIM, from DAT_M_ANIM.
    relation!(DAT_N_ANIM, [DAT_M_ANIM], [], none, true, None),
    // DAT_N_INAN, from DAT_M_ANIM.
    relation!(DAT_N_INAN, [DAT_M_ANIM], [], none, true, None),
    // DAT_VIR_ANIM, from NOM_F_ANIM.
    relation!(DAT_VIR_ANIM, [NOM_F_ANIM], [("~ja", "~im"), ("~a", "~im"), ("~a", "~m"), ("~a", "~ym")], rules {
        "" => [3 10418, 1 1913, 2 224, 0 2],
        "ca" => [3 594],
        "da" => [3 16],
        "ga" => [1 46],
        "ha" => [3 18],
        "ia" => [2 224],
        "ja" => [0 2],
        "ka" => [1 1844],
        "la" => [1 23],
        "ma" => [3 31],
        "na" => [3 4906],
        "ra" => [3 38],
        "sa" => [3 36],
        "ta" => [3 644],
        "wa" => [3 2769],
        "za" => [3 1056],
        "ła" => [3 286],
    } listed {
        0 => [
            "nieswoja", "żmija",
        ],
    }, true, None),
    // DAT_VIR_INAN, from DAT_VIR_ANIM.
    relation!(DAT_VIR_INAN, [DAT_VIR_ANIM], [], none, true, None),
    // DAT_NVIR_ANIM, from DAT_VIR_ANIM.
    relation!(DAT_NVIR_ANIM, [DAT_VIR_ANIM], [], none, true, None),
    // DAT_NVIR_INAN, from DAT_VIR_ANIM.
    relation!(DAT_NVIR_INAN, [DAT_VIR_ANIM], [], none, true, None),
    // ACC_M_ANIM, from GEN_M_ANIM.
    relation!(ACC_M_ANIM, [GEN_M_ANIM], [], none, true, None),
    // ACC_M_INAN, from NOM_M_ANIM.
    relation!(ACC_M_INAN, [NOM_M_ANIM], [], none, true, None),
    // ACC_F_ANIM, from NOM_F_ANIM.
    relation!(ACC_F_ANIM, [NOM_F_ANIM], [("~a", "~ą")], rules {
        "" => [0 12557],
    } listed {}, true, None),
    // ACC_F_INAN, from ACC_F_ANIM.
    relation!(ACC_F_INAN, [ACC_F_ANIM], [], none, true, None),
    // ACC_N_ANIM, from NOM_N_ANIM.
    relation!(ACC_N_ANIM, [NOM_N_ANIM], [], none, true, None),
    // ACC_N_INAN, from NOM_N_ANIM.
    relation!(ACC_N_INAN, [NOM_N_ANIM], [], none, true, None),
    // ACC_VIR_ANIM, from GEN_VIR_ANIM.
    relation!(ACC_VIR_ANIM, [GEN_VIR_ANIM], [], none, true, None),
    // ACC_VIR_INAN, from GEN_VIR_ANIM.
    relation!(ACC_VIR_INAN, [GEN_VIR_ANIM], [], none, true, None),
    // ACC_NVIR_ANIM, from NOM_N_ANIM.
    relation!(ACC_NVIR_ANIM, [NOM_N_ANIM], [], none, false, None),
    // ACC_NVIR_INAN, from NOM_N_ANIM.
    relation!(ACC_NVIR_INAN, [NOM_N_ANIM], [], none, false, None),
    // INS_M_ANIM, from DAT_VIR_ANIM.
    relation!(INS_M_ANIM, [DAT_VIR_ANIM], [], none, true, None),
    // INS_M_INAN, from DAT_VIR_ANIM.
    relation!(INS_M_INAN, [DAT_VIR_ANIM], [], none, true, None),
    // INS_F_ANIM, from ACC_F_ANIM.
    relation!(INS_F_ANIM, [ACC_F_ANIM], [], none, true, None),
    // INS_F_INAN, from ACC_F_ANIM.
    relation!(INS_F_INAN, [ACC_F_ANIM], [], none, true, None),
    // INS_N_ANIM, from DAT_VIR_ANIM.
    relation!(INS_N_ANIM, [DAT_VIR_ANIM], [], none, true, None),
    // INS_N_INAN, from DAT_VIR_ANIM.
    relation!(INS_N_INAN, [DAT_VIR_ANIM], [], none, true, None),
    // INS_VIR_ANIM, from NOM_F_ANIM.
    relation!(INS_VIR_ANIM, [NOM_F_ANIM], [("~ja", "~imi"), ("~a", "~imi"), ("~a", "~mi"), ("~a", "~ymi")], rules {
        "" => [3 10418, 1 1913, 2 224, 0 2],
        "ca" => [3 594],
        "da" => [3 16],
        "ga" => [1 46],
        "ha" => [3 18],
        "ia" => [2 224],
        "ja" => [0 2],
        "ka" => [1 1844],
        "la" => [1 23],
        "ma" => [3 31],
        "na" => [3 4906],
        "ra" => [3 38],
        "sa" => [3 36],
        "ta" => [3 644],
        "wa" => [3 2769],
        "za" => [3 1056],
        "ła" => [3 286],
    } listed {
        0 => [
            "nieswoja", "żmija",
        ],
    }, true, None),
    // INS_VIR_INAN, from INS_VIR_ANIM.
    relation!(INS_VIR_INAN, [INS_VIR_ANIM], [], none, true, None),
    // INS_NVIR_ANIM, from INS_VIR_ANIM.
    relation!(INS_NVIR_ANIM, [INS_VIR_ANIM], [], none, true, None),
    // INS_NVIR_INAN, from INS_VIR_ANIM.
    relation!(INS_NVIR_INAN, [INS_VIR_ANIM], [], none, true, None),
    // LOC_M_ANIM, from DAT_VIR_ANIM.
    relation!(LOC_M_ANIM, [DAT_VIR_ANIM], [], none, true, None),
    // LOC_M_INAN, from DAT_VIR_ANIM.
    relation!(LOC_M_INAN, [DAT_VIR_ANIM], [], none, true, None),
    // LOC_F_ANIM, from GEN_F_ANIM.
    relation!(LOC_F_ANIM, [GEN_F_ANIM], [], none, true, None),
    // LOC_F_INAN, from GEN_F_ANIM.
    relation!(LOC_F_INAN, [GEN_F_ANIM], [], none, true, None),
    // LOC_N_ANIM, from DAT_VIR_ANIM.
    relation!(LOC_N_ANIM, [DAT_VIR_ANIM], [], none, true, None),
    // LOC_N_INAN, from DAT_VIR_ANIM.
    relation!(LOC_N_INAN, [DAT_VIR_ANIM], [], none, true, None),
    // LOC_VIR_ANIM, from GEN_VIR_ANIM.
    relation!(LOC_VIR_ANIM, [GEN_VIR_ANIM], [], none, true, None),
    // LOC_VIR_INAN, from GEN_VIR_ANIM.
    relation!(LOC_VIR_INAN, [GEN_VIR_ANIM], [], none, true, None),
    // LOC_NVIR_ANIM, from GEN_VIR_ANIM.
    relation!(LOC_NVIR_ANIM, [GEN_VIR_ANIM], [], none, true, None),
    // LOC_NVIR_INAN, from GEN_VIR_ANIM.
    relation!(LOC_NVIR_INAN, [GEN_VIR_ANIM], [], none, true, None),
    // COMPARATIVE, from NOM_M_INAN.
    relation!(COMPARATIVE, [NOM_M_INAN], [("~ały", "~elszy"), ("~oki", "~szy"), ("~ony", "~eńszy"), ("~ski", "~ższy"), ("~sny", "~śniejszy"), ("~sły", "~ślejszy"), ("~gi", "~ższy"), ("~ki", "~szy"), ("~ny", "~ńszy"), ("~ły", "~lejszy"), ("~ły", "~lszy"), ("~i", "~szy"), ("~y", "~iejszy"), ("~y", "~szy"), ("~y", "~zejszy"), ("~", "~ejszy")], rules {
        "" => [12 495, 13 183, 9 24, 10 14, 7 12, 4 10, 5 8, 2 6, 14 6, 15 6, 6 5, 8 5, 3 4, 0 2, 1 2, 11 2],
        "i" => [7 12, 15 6, 6 5, 3 4, 1 2, 11 2],
        "gi" => [6 5],
        "ki" => [7 12, 3 4, 1 2, 11 1],
        "ski" => [3 4],
        "ni" => [15 6],
        "y" => [12 495, 13 183, 9 24, 10 14, 4 10, 5 8, 2 6, 14 6, 8 5, 0 2],
        "dy" => [13 3],
        "hy" => [13 6],
        "ny" => [12 492, 4 10, 2 6, 8 5],
        "any" => [8 4],
        "ony" => [2 6, 8 1],
        "sny" => [4 10],
        "zny" => [12 72],
        "ry" => [14 6, 13 5],
        "ty" => [13 46],
        "wy" => [13 117, 12 3],
        "iwy" => [13 98],
        "twy" => [12 2],
        "ły" => [9 24, 10 14, 5 8, 0 2],
        "ały" => [10 10, 0 2],
        "gły" => [9 8],
        "kły" => [9 8],
        "sły" => [5 8],
    } listed {}, true, None),
    // SUPERLATIVE, from COMPARATIVE.
    relation!(SUPERLATIVE, [COMPARATIVE], [("~", "naj~")], rules {
        "" => [0 815],
    } listed {}, true, None),
];
