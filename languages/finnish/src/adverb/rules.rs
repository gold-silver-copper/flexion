//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#aikaisin` is the word `aikaisin`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 66 rules and 81 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Kevyesti 1037, Karkeasti 468, Elävästi 266, Paksusti 75, Iisisti 54, Kovasti 50, Suoraan 33, Herkästi 27, Väärin 10, Tiiviisti 6, Edellä 4, Kaukaa 3, Etäälle 3, Lujaa 3, Pitkälle 3],
        "a" => [Suoraan 4, Väärin 4, Kaukaa 3, Lujaa 2],
        "alla" => [Väärin 2] regular,
        "ana" => [Kaukaa 2] regular,
        "ta" => [Väärin 2] regular,
        "e" => [Suoraan 4, Väärin 2, Edellä 1, Etäälle 1, Pitkälle 1],
        "alle" => [Väärin 2] regular,
        "i" => [Kevyesti 1037, Karkeasti 468, Elävästi 266, Paksusti 75, Iisisti 54, Kovasti 50, Herkästi 27, Tiiviisti 6, Suoraan 1],
        "asti" => [Karkeasti 468, Kovasti 50] regular,
        "aasti" => [Karkeasti 111] regular,
        "easti" => [Karkeasti 47] regular,
        "hasti" => [Kovasti 4] regular,
        "jasti" => [Kovasti 7] regular,
        "kasti" => [Kovasti 15, Karkeasti 14] regular,
        "akasti" => [Karkeasti 13] regular,
        "nkasti" => [Kovasti 3] regular,
        "rkasti" => [Kovasti 5] regular,
        "ukasti" => [Kovasti 3] regular,
        "lasti" => [Karkeasti 10] regular,
        "imasti" => [Kovasti 3] regular,
        "omasti" => [Karkeasti 108, Kovasti 1] regular,
        "tomasti" => [Karkeasti 108] regular,
        "rmasti" => [Kovasti 3] regular,
        "armasti" => [Kovasti 3] regular,
        "rasti" => [Karkeasti 6, Kovasti 4] regular,
        "erasti" => [Karkeasti 4] regular,
        "sasti" => [Karkeasti 25] regular,
        "vasti" => [Karkeasti 144, Kovasti 9] regular,
        "avasti" => [Karkeasti 82] regular,
        "evasti" => [Karkeasti 33] regular,
        "ivasti" => [Karkeasti 7, Kovasti 4] regular,
        "uivasti" => [Kovasti 2] regular,
        "ovasti" => [Karkeasti 4, Kovasti 3] regular,
        "uvasti" => [Karkeasti 18] regular,
        "esti" => [Kevyesti 1037, Paksusti 3] regular,
        "aisesti" => [Kevyesti 202] regular,
        "eisesti" => [Kevyesti 37, Paksusti 2] regular,
        "isti" => [Iisisti 54, Tiiviisti 6] regular,
        "iisti" => [Tiiviisti 6] regular,
        "listi" => [Iisisti 19] regular,
        "tisti" => [Iisisti 12] regular,
        "osti" => [Paksusti 28] regular,
        "usti" => [Paksusti 30] regular,
        "ysti" => [Paksusti 7] regular,
        "ästi" => [Elävästi 266, Herkästi 27, Paksusti 1] regular,
        "eästi" => [Elävästi 59] regular,
        "hästi" => [Herkästi 3, Elävästi 1] regular,
        "yhästi" => [Herkästi 3] regular,
        "kästi" => [Elävästi 6, Herkästi 6] regular,
        "rkästi" => [Herkästi 3] regular,
        "äkästi" => [Elävästi 6] regular,
        "llästi" => [Herkästi 2] regular,
        "mästi" => [Elävästi 61, Herkästi 2] regular,
        "ömästi" => [Elävästi 60] regular,
        "psästi" => [Herkästi 2, Elävästi 1] regular,
        "ievästi" => [Herkästi 2, Elävästi 1] regular,
        "lvästi" => [Herkästi 3, Elävästi 1] regular,
        "ävästi" => [Elävästi 46] regular,
        "äästi" => [Elävästi 34] regular,
        "östi" => [Paksusti 6] regular,
        "n" => [Suoraan 14, Väärin 3, Lujaa 1] regular,
        "an" => [Suoraan 4] regular,
        "in" => [Suoraan 3, Väärin 3] regular,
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
        Elävästi => [
            "#jylhästi",
        ],
        Paksusti => [
            "#häikäisevästi", "#mieluusti", "#pysyväisluonteisesti", "#suorapuheisesti",
            "#tavoitteellisesti",
        ],
        Kovasti => [
            "#arasti", "#kuumasti", "#somasti",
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
        ],
        Väärin => [
            "#aikaisin", "#korkealla", "#korkealle", "#korkealta", "#matalalla", "#matalalle",
            "#matalalta", "#ulos", "#usein", "#väärin",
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
            "" => [Kevyesti 1037, Karkeasti 468, Elävästi 266, Paksusti 75, Iisisti 54, Kovasti 50, Suoraan 33, Herkästi 27, Väärin 10, Tiiviisti 6, Edellä 4, Kaukaa 3, Etäälle 3, Lujaa 3, Pitkälle 3],
            "C" => [Suoraan 18, Väärin 4, Lujaa 1],
            "CCV" => [Kevyesti 1037, Karkeasti 468, Elävästi 266, Paksusti 75, Iisisti 54, Kovasti 50, Herkästi 27, Suoraan 11, Väärin 6, Tiiviisti 6, Edellä 4, Etäälle 3, Pitkälle 3],
            "CVCCV" => [Kevyesti 1014, Karkeasti 310, Elävästi 173, Paksusti 73, Iisisti 54, Kovasti 50, Herkästi 27, Suoraan 9, Edellä 4, Väärin 3, Pitkälle 3],
            "CCVCCV" => [Kovasti 27, Paksusti 24, Iisisti 20, Herkästi 19, Elävästi 3, Edellä 3, Pitkälle 3, Karkeasti 2, Suoraan 1],
            "VCVCCV" => [Kevyesti 1014, Karkeasti 308, Elävästi 170, Paksusti 49, Iisisti 34, Kovasti 23, Suoraan 8, Herkästi 8, Väärin 3, Edellä 1],
            "CVCVCCV" => [Kevyesti 587, Karkeasti 268, Elävästi 162, Paksusti 30, Suoraan 8, Kovasti 5, Iisisti 4, Väärin 3, Herkästi 1],
            "#CVCVCCV" => [Paksusti 14, Suoraan 8, Kovasti 5, Kevyesti 1, Iisisti 1, Herkästi 1],
            "CCVCVCCV" => [Kevyesti 366, Karkeasti 203, Elävästi 114, Paksusti 8, Iisisti 1],
            "VCVCVCCV" => [Kevyesti 220, Karkeasti 65, Elävästi 48, Paksusti 8, Väärin 3, Iisisti 2],
            "VVCVCCV" => [Kevyesti 427, Karkeasti 40, Iisisti 29, Paksusti 17, Kovasti 17, Elävästi 8, Herkästi 7],
            "VVCCV" => [Karkeasti 158, Elävästi 93, Kevyesti 23, Tiiviisti 6, Väärin 3, Etäälle 3, Paksusti 2, Suoraan 2],
            "CCVVCCV" => [Karkeasti 106, Elävästi 57, Kevyesti 3, Väärin 3, Tiiviisti 3],
            "VCVVCCV" => [Karkeasti 38, Elävästi 30, Kevyesti 20, Tiiviisti 3, Etäälle 3, Paksusti 2],
            "CVCVVCCV" => [Elävästi 20, Kevyesti 17, Karkeasti 16],
            "VCV" => [Kaukaa 2, Suoraan 1],
            "VV" => [Suoraan 3, Lujaa 2, Kaukaa 1],
        },
    }
};
