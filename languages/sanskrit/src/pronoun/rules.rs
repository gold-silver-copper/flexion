//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#इदम्` is the word `इदम्`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 3 rules and 8 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [कतम 9, कतर 3, यद 2] regular,
        "र" => [कतर 2] regular,
        "द्" => [यद 2] regular,
    }
    listed {
        कतम => [
            "#इदम्", "#किम्", "#तक", "#त्व", "#स्व",
        ],
        कतर => [
            "#सर्व",
        ],
        यद => [
            "#तद्", "#यद्",
        ],
    }
};
