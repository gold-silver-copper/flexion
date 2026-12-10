//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#blisko` is the word `blisko`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 19 rules and 31 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Pewnie 571, Rano 66, Mdło 15, Mglisto 9, Grubo 4, Gładko 3, Suto 3, Śmiało 3] regular,
        "e" => [Pewnie 543] regular,
        "o" => [Rano 66, Pewnie 26, Mdło 15, Mglisto 9, Grubo 4, Gładko 3, Suto 3, Śmiało 3],
        "do" => [Grubo 4] regular,
        "go" => [Mdło 4] regular,
        "ho" => [Mdło 4] regular,
        "cho" => [Mdło 4] regular,
        "io" => [Rano 6] regular,
        "ko" => [Pewnie 15, Gładko 3] regular,
        "dko" => [Gładko 3, Pewnie 1] regular,
        "no" => [Rano 35, Pewnie 4] regular,
        "ono" => [Pewnie 2, Rano 1] regular,
        "sno" => [Pewnie 2] regular,
        "to" => [Mglisto 9, Suto 3] regular,
        "sto" => [Mglisto 9] regular,
        "wo" => [Rano 12] regular,
        "ło" => [Mdło 7, Pewnie 3, Śmiało 3],
        "ało" => [Śmiało 3, Pewnie 1] regular,
        "iało" => [Śmiało 3] regular,
    }
    listed {
        Pewnie => [
            "#blisko", "#cienko", "#ciężej", "#ciężko", "#daleko", "#dobrze", "#giętko", "#głęboko",
            "#harmonicznie", "#krótko", "#lekce", "#lekko", "#mało", "#miękko", "#najciężej",
            "#niebezpiecznie", "#nietolerancyjnie", "#nisko", "#obcisło", "#prędko", "#płytko",
            "#srodze", "#szybko", "#tolerancyjnie", "#wesoło", "#wysoko", "#wąsko", "#źle",
        ],
        Gładko => [
            "#brzydko", "#gładko", "#rzadko",
        ],
    }
};
