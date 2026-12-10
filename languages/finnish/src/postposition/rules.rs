//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#jälkeen` is the word `jälkeen`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 9 rules and 7 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Kanssa 30, Lävitse 9, Perään 3, Mukaan 3, Vuoksi 3, Kaikkineen 1],
        "a" => [Kanssa 19] regular,
        "e" => [Lävitse 9] regular,
        "se" => [Lävitse 6] regular,
        "i" => [Vuoksi 3] regular,
        "si" => [Vuoksi 3] regular,
        "n" => [Perään 3, Mukaan 3, Kanssa 2, Kaikkineen 1],
        "an" => [Mukaan 2] regular,
        "ä" => [Kanssa 9] regular,
    }
    listed {
        Kanssa => [
            "#nähden", "#tähden",
        ],
        Perään => [
            "#jälkeen", "#perään", "#viereen",
        ],
        Mukaan => [
            "#puoleen",
        ],
        Kaikkineen => [
            "#kaikkineen",
        ],
    }
};
