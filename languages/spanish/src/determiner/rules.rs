//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#cuál` is the word `cuál`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 9 rules and 11 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Aquél 38, Docientos 14, Ése 6, Nosotros 6, Tal 5, Nosotres 2],
        "e" => [Ése 6] regular,
        "l" => [Aquél 2, Tal 2] regular,
        "o" => [Aquél 36] regular,
        "s" => [Docientos 14, Nosotros 6, Nosotres 2],
        "es" => [Nosotres 2] regular,
        "os" => [Docientos 13, Nosotros 6] regular,
        "bos" => [Nosotros 3] regular,
        "tos" => [Docientos 12] regular,
    }
    listed {
        Docientos => [
            "#nosotras",
        ],
        Nosotros => [
            "#nosotros", "#sendos", "#varios",
        ],
        Tal => [
            "#cuál", "#mvd", "#tal", "#un", "#unx",
        ],
        Nosotres => [
            "#nosotres", "#vosotres",
        ],
    }
};
