//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#cztery` is the word `cztery`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 12 rules and 16 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Jedenaście 9, Pięćdziesiąt 5, Szereg 5, Pięć 3, Pięćset 3, Dwa 2, Tyle 2, Obydwa 2, Trzydzieści 2, Dwanaście 1, Cztery 1, Siedem 1, Dwadzieścia 1, Siedemset 1, Osiemset 1, Pińcet 1],
        "a" => [Dwa 2, Obydwa 2, Dwadzieścia 1] regular,
        "e" => [Jedenaście 9, Tyle 2, Dwanaście 1] regular,
        "ie" => [Jedenaście 9, Dwanaście 1] regular,
        "le" => [Tyle 2] regular,
        "i" => [Trzydzieści 2] regular,
        "t" => [Pięćdziesiąt 5, Pięćset 3, Siedemset 1, Osiemset 1, Pińcet 1],
        "ćset" => [Pięćset 3] regular,
        "ąt" => [Pięćdziesiąt 5] regular,
        "iąt" => [Pięćdziesiąt 5] regular,
        "ć" => [Pięć 3] regular,
        "ęć" => [Pięć 3] regular,
    }
    listed {
        Jedenaście => [
            "#dwieście",
        ],
        Szereg => [
            "#jeden", "#osiem", "#sto", "#wtóry",
        ],
        Dwa => [
            "#dwa", "#oba",
        ],
        Obydwa => [
            "#obydwa", "#trzysta",
        ],
        Dwanaście => [
            "#dwanaście",
        ],
        Cztery => [
            "#cztery",
        ],
        Siedem => [
            "#siedem",
        ],
        Dwadzieścia => [
            "#dwadzieścia",
        ],
        Siedemset => [
            "#siedemset",
        ],
        Osiemset => [
            "#osiemset",
        ],
        Pińcet => [
            "#pińcet",
        ],
    }
};
