//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#affidatole` is the word `affidatole`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 6 rules and 2 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Casso 7986, Andatosene 108] regular,
        "e" => [Andatosene 14] regular,
        "ne" => [Andatosene 9] regular,
        "i" => [Andatosene 94] regular,
        "si" => [Andatosene 38] regular,
        "o" => [Casso 7986] regular,
    }
    listed {
        Casso => [
            "#vendico",
        ],
        Andatosene => [
            "#affidatole",
        ],
    }
};
