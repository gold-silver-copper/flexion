//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#acriter` is the word `acriter`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 34 rules and 47 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Rēctē 279, Singulāriter 129, Continenter 75, Dītius 20, Sērō 17, Nōminātim 13, Dītissimē 13, Paene 12, Variē 10, Ūber 8, Extrā 4, Ūtile 3, Integrē 3],
        "a" => [Extrā 4] regular,
        "ra" => [Extrā 4] regular,
        "e" => [Rēctē 279, Dītissimē 13, Paene 12, Variē 10, Ūtile 3, Integrē 3] regular,
        "ice" => [Rēctē 17] regular,
        "de" => [Rēctē 30, Paene 1] regular,
        "ie" => [Variē 9, Rēctē 1] regular,
        "rie" => [Variē 4] regular,
        "le" => [Rēctē 10, Ūtile 3, Paene 1] regular,
        "ile" => [Ūtile 3] regular,
        "ule" => [Rēctē 5] regular,
        "me" => [Dītissimē 13, Rēctē 4] regular,
        "sime" => [Dītissimē 13, Rēctē 1] regular,
        "ne" => [Rēctē 26, Paene 3] regular,
        "ene" => [Rēctē 3, Paene 3] regular,
        "pe" => [Paene 3, Rēctē 1] regular,
        "re" => [Rēctē 25, Integrē 3, Paene 1] regular,
        "gre" => [Integrē 2] regular,
        "se" => [Rēctē 44] regular,
        "te" => [Rēctē 83, Paene 1, Variē 1] regular,
        "ue" => [Rēctē 13] regular,
        "ve" => [Rēctē 9] regular,
        "m" => [Nōminātim 13, Dītius 2] regular,
        "im" => [Nōminātim 13] regular,
        "um" => [Dītius 2] regular,
        "o" => [Sērō 17] regular,
        "to" => [Sērō 10] regular,
        "r" => [Singulāriter 129, Continenter 75, Ūber 4],
        "per" => [Ūber 2] regular,
        "iter" => [Singulāriter 127] regular,
        "nter" => [Continenter 74] regular,
        "enter" => [Continenter 47] regular,
        "s" => [Dītius 17, Ūber 2] regular,
        "us" => [Dītius 17, Ūber 1] regular,
    }
    listed {
        Rēctē => [
            "#aspere", "#honorifice", "#misere", "#parissume", "#parve", "#pie", "#tenuissime",
        ],
        Singulāriter => [
            "#acriter", "#alacriter", "#celeriter", "#difficiliter", "#difficulter",
            "#indifficulter", "#tenuiter",
        ],
        Continenter => [
            "#inerter",
        ],
        Dītius => [
            "#interius", "#multum", "#parum", "#secus", "#subdiu", "#superius",
        ],
        Sērō => [
            "#derecto", "#merito",
        ],
        Paene => [
            "#ante", "#bene", "#dulce", "#grande", "#lene", "#magnopere", "#male", "#paene",
            "#prae", "#prope", "#saepe", "#sepe",
        ],
        Variē => [
            "#elate",
        ],
        Ūber => [
            "#diu", "#dius", "#satis", "#subter", "#super", "#temperi", "#uber",
        ],
        Extrā => [
            "#supra",
        ],
        Integrē => [
            "#aegre", "#fabre", "#integre",
        ],
    }
};
