//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#aikaisin` is the word `aikaisin`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 68 rules and 86 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Kevyesti 1095, Karkeasti 509, Kiihkeästi 279, Paksusti 76, Iisisti 56, Kovasti 53, Suoraan 33, Herkästi 29, Väärin 11, Tiiviisti 6, Edellä 4, Kaukaa 3, Etäälle 3, Lujaa 3, Pitkälle 3],
        "a" => [Suoraan 4, Väärin 4, Kaukaa 3, Lujaa 2],
        "alla" => [Väärin 2] regular,
        "ana" => [Kaukaa 2] regular,
        "ta" => [Väärin 2] regular,
        "e" => [Suoraan 4, Väärin 2, Edellä 1, Etäälle 1, Pitkälle 1],
        "alle" => [Väärin 2] regular,
        "i" => [Kevyesti 1095, Karkeasti 509, Kiihkeästi 279, Paksusti 76, Iisisti 56, Kovasti 53, Herkästi 29, Tiiviisti 6, Suoraan 1],
        "asti" => [Karkeasti 509, Kovasti 53] regular,
        "aasti" => [Karkeasti 118] regular,
        "easti" => [Karkeasti 56] regular,
        "hasti" => [Kovasti 4] regular,
        "jasti" => [Kovasti 7] regular,
        "kasti" => [Karkeasti 15, Kovasti 15] regular,
        "akasti" => [Karkeasti 14] regular,
        "nkasti" => [Kovasti 3] regular,
        "rkasti" => [Kovasti 5] regular,
        "ukasti" => [Kovasti 3] regular,
        "lasti" => [Karkeasti 10] regular,
        "imasti" => [Kovasti 3] regular,
        "mmasti" => [Kovasti 2] regular,
        "omasti" => [Karkeasti 118, Kovasti 1] regular,
        "tomasti" => [Karkeasti 118] regular,
        "rmasti" => [Kovasti 3] regular,
        "armasti" => [Kovasti 3] regular,
        "umasti" => [Kovasti 2] regular,
        "rasti" => [Karkeasti 7, Kovasti 4] regular,
        "erasti" => [Karkeasti 4] regular,
        "sasti" => [Karkeasti 31] regular,
        "avasti" => [Karkeasti 86] regular,
        "evasti" => [Karkeasti 35] regular,
        "ivasti" => [Karkeasti 8, Kovasti 4] regular,
        "uivasti" => [Kovasti 2] regular,
        "ovasti" => [Karkeasti 4, Kovasti 3] regular,
        "uvasti" => [Karkeasti 18] regular,
        "esti" => [Kevyesti 1095, Paksusti 3] regular,
        "aisesti" => [Kevyesti 212] regular,
        "eisesti" => [Kevyesti 40, Paksusti 2] regular,
        "isti" => [Iisisti 56, Tiiviisti 6] regular,
        "iisti" => [Tiiviisti 6] regular,
        "listi" => [Iisisti 20] regular,
        "tisti" => [Iisisti 12] regular,
        "osti" => [Paksusti 28] regular,
        "usti" => [Paksusti 30] regular,
        "ysti" => [Paksusti 7] regular,
        "ästi" => [Kiihkeästi 279, Herkästi 29, Paksusti 1] regular,
        "eästi" => [Kiihkeästi 62] regular,
        "hästi" => [Herkästi 4, Kiihkeästi 1] regular,
        "yhästi" => [Herkästi 4] regular,
        "jästi" => [Herkästi 2] regular,
        "kästi" => [Kiihkeästi 7, Herkästi 6] regular,
        "rkästi" => [Herkästi 3] regular,
        "äkästi" => [Kiihkeästi 7] regular,
        "llästi" => [Herkästi 2] regular,
        "mästi" => [Kiihkeästi 64, Herkästi 2] regular,
        "ömästi" => [Kiihkeästi 63] regular,
        "psästi" => [Herkästi 2, Kiihkeästi 1] regular,
        "ievästi" => [Herkästi 2, Kiihkeästi 1] regular,
        "lvästi" => [Herkästi 3, Kiihkeästi 1] regular,
        "ävästi" => [Kiihkeästi 47] regular,
        "äästi" => [Kiihkeästi 34] regular,
        "östi" => [Paksusti 7] regular,
        "n" => [Suoraan 14, Väärin 4, Lujaa 1] regular,
        "an" => [Suoraan 4] regular,
        "in" => [Väärin 4, Suoraan 3] regular,
        "s" => [Suoraan 4, Väärin 1] regular,
        "ä" => [Suoraan 6, Edellä 3, Etäälle 2, Pitkälle 2],
        "ellä" => [Edellä 2] regular,
    }
    listed {
        Kevyesti => [
            "#epädemokraattisesti", "#esikuvallisesti", "#härkäpäisesti", "#todesti",
        ],
        Karkeasti => [
            "#haparoivasti", "#hauskasti", "#ponnekkaasti", "#raa'asti", "#valikoivasti",
        ],
        Kiihkeästi => [
            "#jylhästi",
        ],
        Paksusti => [
            "#häikäisevästi", "#mieluusti", "#pysyväisluonteisesti", "#suorapuheisesti",
            "#tavoitteellisesti",
        ],
        Kovasti => [
            "#arasti", "#epäsuorasti", "#kummasti", "#somasti", "#suorasti", "#tummasti",
        ],
        Suoraan => [
            "#alas", "#ennen", "#harvoin", "#hiljaa", "#hilkulla", "#hyvin", "#kauaksi", "#kauan",
            "#kauas", "#lähes", "#mielellään", "#myöhään", "#nopee", "#nytten", "#paljon", "#pian",
            "#pitkään", "#sisälle", "#sisällä", "#sisältä", "#sisässä", "#sisästä", "#sukkelaan",
            "#suoraan", "#syvälle", "#syvällä", "#syvältä", "#taakse", "#takaa", "#ulkona",
            "#varhain", "#vähän", "#ylös",
        ],
        Herkästi => [
            "#epäkypsästi", "#epäselvästi", "#hellästi", "#höllästi", "#ilmiselvästi", "#kypsästi",
            "#käyvästi", "#lievästi", "#nöyrästi", "#selvästi", "#sievästi", "#syvästi",
            "#tekopyhästi",
        ],
        Väärin => [
            "#aikaisin", "#korkealla", "#korkealle", "#korkealta", "#matalalla", "#matalalle",
            "#matalalta", "#oikein", "#ulos", "#usein", "#väärin",
        ],
        Edellä => [
            "#edellä",
        ],
        Kaukaa => [
            "#kaukaa",
        ],
        Etäälle => [
            "#etäälle", "#etäällä", "#etäältä",
        ],
        Lujaa => [
            "#kovaa", "#lujaa", "#sisään",
        ],
    }
    cues {
        Cv 1.0 {
            "" => [Kevyesti 1095, Karkeasti 509, Kiihkeästi 279, Paksusti 76, Iisisti 56, Kovasti 53, Suoraan 33, Herkästi 29, Väärin 11, Tiiviisti 6, Edellä 4, Kaukaa 3, Etäälle 3, Lujaa 3, Pitkälle 3],
            "C" => [Suoraan 18, Väärin 5, Lujaa 1],
            "CCV" => [Kevyesti 1095, Karkeasti 509, Kiihkeästi 279, Paksusti 76, Iisisti 56, Kovasti 53, Herkästi 29, Suoraan 11, Väärin 6, Tiiviisti 6, Edellä 4, Etäälle 3, Pitkälle 3],
            "CVCCV" => [Kevyesti 1071, Karkeasti 335, Kiihkeästi 183, Paksusti 74, Iisisti 56, Kovasti 53, Herkästi 29, Suoraan 9, Edellä 4, Väärin 3, Pitkälle 3],
            "CCVCCV" => [Kovasti 29, Paksusti 24, Iisisti 21, Herkästi 20, Kiihkeästi 3, Edellä 3, Pitkälle 3, Karkeasti 2, Suoraan 1],
            "VCVCCV" => [Kevyesti 1071, Karkeasti 333, Kiihkeästi 180, Paksusti 50, Iisisti 35, Kovasti 24, Herkästi 9, Suoraan 8, Väärin 3, Edellä 1],
            "CVCVCCV" => [Kevyesti 619, Karkeasti 285, Kiihkeästi 171, Paksusti 31, Suoraan 8, Kovasti 6, Iisisti 5, Väärin 3, Herkästi 2],
            "#CVCVCCV" => [Paksusti 14, Suoraan 8, Kovasti 6, Kevyesti 1, Iisisti 1, Herkästi 1],
            "CCVCVCCV" => [Kevyesti 388, Karkeasti 215, Kiihkeästi 120, Paksusti 8, Iisisti 2],
            "VVCVCCV" => [Kevyesti 452, Karkeasti 48, Iisisti 29, Paksusti 17, Kovasti 17, Kiihkeästi 9, Herkästi 7],
            "VVCCV" => [Karkeasti 174, Kiihkeästi 96, Kevyesti 24, Tiiviisti 6, Väärin 3, Etäälle 3, Paksusti 2, Suoraan 2],
            "CCVVCCV" => [Karkeasti 113, Kiihkeästi 58, Kevyesti 3, Väärin 3, Tiiviisti 3],
            "VCVVCCV" => [Karkeasti 45, Kiihkeästi 32, Kevyesti 21, Tiiviisti 3, Etäälle 3, Paksusti 2],
            "CVCVVCCV" => [Kiihkeästi 22, Karkeasti 19, Kevyesti 17],
            "VCV" => [Kaukaa 2, Suoraan 1],
            "VV" => [Suoraan 3, Lujaa 2, Kaukaa 1],
        },
    }
};
