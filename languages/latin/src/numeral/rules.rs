//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#millio` is the word `millio`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 11 rules and 4 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Singulus 57, Bīnus 32, Sescentī 9, Nōnusdecimus 7, Trēs 1, Duo 1, Nūlla 1, Milliō 1, Sēsquimīlle 1],
        "i" => [Sescentī 9] regular,
        "ti" => [Sescentī 9] regular,
        "s" => [Singulus 57, Bīnus 32, Nōnusdecimus 7, Trēs 1],
        "lus" => [Singulus 7] regular,
        "mus" => [Singulus 41, Nōnusdecimus 7] regular,
        "cimus" => [Nōnusdecimus 7, Singulus 2] regular,
        "sdecimus" => [Nōnusdecimus 7] regular,
        "simus" => [Singulus 38] regular,
        "nus" => [Bīnus 32, Singulus 2] regular,
        "enus" => [Bīnus 25] regular,
    }
    listed {
        Singulus => [
            "#nonus", "#unus",
        ],
        Milliō => [
            "#millio",
        ],
        Sēsquimīlle => [
            "#sesquimille",
        ],
    }
};
