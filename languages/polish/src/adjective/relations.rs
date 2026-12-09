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
        "" => [0 13245],
    } listed {}, true, None),
    // NOM_F_ANIM, from NOM_M_INAN.
    relation!(NOM_F_ANIM, [NOM_M_INAN], [], none, false, None),
    // NOM_F_INAN, from NOM_F_ANIM.
    relation!(NOM_F_INAN, [NOM_F_ANIM], [], none, true, None),
    // NOM_N_ANIM, from NOM_F_ANIM.
    relation!(NOM_N_ANIM, [NOM_F_ANIM], [("~a", "~e"), ("~a", "~ie")], rules {
        "" => [0 11252, 1 1992],
        "ca" => [0 625],
        "da" => [0 18],
        "ga" => [1 49],
        "ha" => [0 18],
        "ia" => [0 233],
        "ka" => [1 1943],
        "la" => [0 25],
        "ma" => [0 32],
        "na" => [0 5178],
        "ra" => [0 38],
        "sa" => [0 38],
        "ta" => [0 678],
        "wa" => [0 2912],
        "za" => [0 1129],
        "ła" => [0 301],
    } listed {}, true, None),
    // NOM_N_INAN, from NOM_N_ANIM.
    relation!(NOM_N_INAN, [NOM_N_ANIM], [], none, true, None),
    // NOM_VIR_ANIM, from NOM_F_ANIM.
    relation!(NOM_VIR_ANIM, [NOM_F_ANIM], [("~cha", "~si"), ("~ona", "~eni"), ("~oła", "~eli"), ("~sna", "~śni"), ("~sta", "~ści"), ("~sła", "~śli"), ("~zna", "~źni"), ("~zła", "~źli"), ("~ga", "~dzy"), ("~ja", "~i"), ("~ka", "~cy"), ("~ta", "~ci"), ("~za", "~i"), ("~ła", "~li"), ("~a", "~"), ("~a", "~i"), ("~a", "~y"), ("~a", "~zi"), ("~a", "~zy")], rules {
        "" => [15 7698, 10 1943, 16 981, 12 798, 11 460, 1 442, 13 265, 14 233, 4 218, 8 49, 3 38, 18 38, 5 26, 17 18, 0 16, 7 7, 6 6, 2 2, 9 2],
        "ca" => [16 625],
        "da" => [17 18],
        "ga" => [8 49],
        "ha" => [0 16],
        "ia" => [14 233],
        "ja" => [9 2],
        "ka" => [10 1943],
        "la" => [15 25],
        "ma" => [15 32],
        "na" => [15 4692, 1 442, 3 38, 6 6],
        "ana" => [15 633],
        "bna" => [15 76],
        "dna" => [15 174],
        "jna" => [15 531],
        "lna" => [15 671],
        "mna" => [15 61],
        "nna" => [15 231],
        "ona" => [1 442, 15 16],
        "iona" => [1 141],
        "elona" => [15 6, 1 5],
        "wona" => [15 9],
        "zona" => [1 166],
        "pna" => [15 31],
        "rna" => [15 214],
        "sna" => [3 38],
        "tna" => [15 254],
        "wna" => [15 291],
        "zna" => [15 1271, 6 6],
        "azna" => [6 4],
        "czna" => [15 1227],
        "śna" => [15 47],
        "żna" => [15 104],
        "pa" => [15 6],
        "ra" => [18 38],
        "sa" => [15 26, 16 12],
        "łosa" => [15 18, 16 1],
        "ta" => [11 460, 4 218],
        "ata" => [11 163],
        "ita" => [11 48],
        "rta" => [11 49],
        "sta" => [4 218],
        "uta" => [11 25],
        "yta" => [11 32],
        "ęta" => [11 123],
        "wa" => [15 2912],
        "za" => [12 798, 16 331],
        "cza" => [16 319],
        "rza" => [16 10],
        "sza" => [12 798],
        "ła" => [13 265, 5 26, 7 7, 2 2],
        "ała" => [13 115],
        "gła" => [13 39],
        "kła" => [13 28],
        "oła" => [2 2, 13 2],
        "sła" => [5 26],
        "zła" => [13 11, 7 7],
        "ża" => [16 13],
    } listed {}, true, None),
    // NOM_VIR_INAN, from NOM_VIR_ANIM.
    relation!(NOM_VIR_INAN, [NOM_VIR_ANIM], [], none, true, None),
    // NOM_NVIR_ANIM, from NOM_N_ANIM.
    relation!(NOM_NVIR_ANIM, [NOM_N_ANIM], [], none, false, None),
    // NOM_NVIR_INAN, from NOM_N_ANIM.
    relation!(NOM_NVIR_INAN, [NOM_N_ANIM], [], none, false, None),
    // GEN_M_ANIM, from NOM_F_ANIM.
    relation!(GEN_M_ANIM, [NOM_F_ANIM], [("~a", "~ego"), ("~a", "~iego")], rules {
        "" => [0 11252, 1 1993],
        "ca" => [0 625],
        "da" => [0 18],
        "ga" => [1 49],
        "ha" => [0 18],
        "ia" => [0 233],
        "ka" => [1 1944],
        "la" => [0 25],
        "ma" => [0 32],
        "na" => [0 5178],
        "ra" => [0 38],
        "sa" => [0 38],
        "ta" => [0 678],
        "wa" => [0 2912],
        "za" => [0 1129],
        "ła" => [0 301],
    } listed {}, true, None),
    // GEN_M_INAN, from GEN_M_ANIM.
    relation!(GEN_M_INAN, [GEN_M_ANIM], [], none, true, None),
    // GEN_F_ANIM, from NOM_F_ANIM.
    relation!(GEN_F_ANIM, [NOM_F_ANIM], [("~a", "~ej"), ("~a", "~iej")], rules {
        "" => [0 11252, 1 1993],
        "ca" => [0 625],
        "da" => [0 18],
        "ga" => [1 49],
        "ha" => [0 18],
        "ia" => [0 233],
        "ka" => [1 1944],
        "la" => [0 25],
        "ma" => [0 32],
        "na" => [0 5178],
        "ra" => [0 38],
        "sa" => [0 38],
        "ta" => [0 678],
        "wa" => [0 2912],
        "za" => [0 1129],
        "ła" => [0 301],
    } listed {}, true, None),
    // GEN_F_INAN, from GEN_F_ANIM.
    relation!(GEN_F_INAN, [GEN_F_ANIM], [], none, true, None),
    // GEN_N_ANIM, from GEN_M_ANIM.
    relation!(GEN_N_ANIM, [GEN_M_ANIM], [], none, true, None),
    // GEN_N_INAN, from GEN_M_ANIM.
    relation!(GEN_N_INAN, [GEN_M_ANIM], [], none, true, None),
    // GEN_VIR_ANIM, from NOM_M_INAN.
    relation!(GEN_VIR_ANIM, [NOM_M_INAN], [], none, true, None),
    // GEN_VIR_INAN, from GEN_VIR_ANIM.
    relation!(GEN_VIR_INAN, [GEN_VIR_ANIM], [], none, true, None),
    // GEN_NVIR_ANIM, from GEN_VIR_ANIM.
    relation!(GEN_NVIR_ANIM, [GEN_VIR_ANIM], [], none, true, None),
    // GEN_NVIR_INAN, from GEN_VIR_ANIM.
    relation!(GEN_NVIR_INAN, [GEN_VIR_ANIM], [], none, true, None),
    // DAT_M_ANIM, from NOM_F_ANIM.
    relation!(DAT_M_ANIM, [NOM_F_ANIM], [("~a", "~emu"), ("~a", "~iemu")], rules {
        "" => [0 11252, 1 1993],
        "ca" => [0 625],
        "da" => [0 18],
        "ga" => [1 49],
        "ha" => [0 18],
        "ia" => [0 233],
        "ka" => [1 1944],
        "la" => [0 25],
        "ma" => [0 32],
        "na" => [0 5178],
        "ra" => [0 38],
        "sa" => [0 38],
        "ta" => [0 678],
        "wa" => [0 2912],
        "za" => [0 1129],
        "ła" => [0 301],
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
    // DAT_VIR_ANIM, from GEN_VIR_ANIM.
    relation!(DAT_VIR_ANIM, [GEN_VIR_ANIM], [("~ch", "~m")], rules {
        "" => [0 13253],
    } listed {}, true, None),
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
        "" => [0 13245],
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
    // INS_VIR_ANIM, from GEN_VIR_ANIM.
    relation!(INS_VIR_ANIM, [GEN_VIR_ANIM], [("~ch", "~mi")], rules {
        "" => [0 13253],
    } listed {}, true, None),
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
    relation!(COMPARATIVE, [NOM_M_INAN], [("~ały", "~elszy"), ("~oki", "~szy"), ("~ony", "~eńszy"), ("~ski", "~ższy"), ("~sny", "~śniejszy"), ("~sły", "~ślejszy"), ("~zny", "~źniejszy"), ("~gi", "~ższy"), ("~ki", "~szy"), ("~ny", "~ńszy"), ("~ły", "~lejszy"), ("~ły", "~lszy"), ("~i", "~szy"), ("~y", "~iejszy"), ("~y", "~szy"), ("~y", "~zejszy"), ("~", "~ejszy")], rules {
        "" => [13 525, 14 195, 10 24, 11 15, 8 13, 4 10, 5 8, 2 6, 7 6, 9 6, 15 6, 16 6, 3 4, 6 3, 0 2, 1 2, 12 2],
        "i" => [8 13, 7 6, 16 6, 3 4, 1 2, 12 2],
        "gi" => [7 6],
        "ki" => [8 13, 3 4, 1 2, 12 1],
        "ski" => [3 4],
        "ni" => [16 6],
        "y" => [13 525, 14 195, 10 24, 11 15, 4 10, 5 8, 2 6, 9 6, 15 6, 6 3, 0 2],
        "dy" => [14 4],
        "hy" => [14 6],
        "ny" => [13 520, 4 10, 2 6, 9 6, 6 3],
        "any" => [9 5],
        "lny" => [13 65],
        "ony" => [2 6, 9 1],
        "sny" => [4 10],
        "wny" => [13 65],
        "zny" => [13 72, 6 3],
        "azny" => [6 2],
        "ry" => [15 6, 14 5],
        "ty" => [14 50],
        "wy" => [14 124, 13 5],
        "iwy" => [14 104],
        "twy" => [13 3],
        "źwy" => [13 2],
        "ły" => [10 24, 11 15, 5 8, 0 2],
        "ały" => [11 11, 0 2],
        "gły" => [10 8],
        "kły" => [10 8],
        "sły" => [5 8],
    } listed {}, true, None),
    // SUPERLATIVE, from COMPARATIVE.
    relation!(SUPERLATIVE, [COMPARATIVE], [("~", "naj~")], rules {
        "" => [0 864],
    } listed {}, true, None),
];
