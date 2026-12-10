//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#eräs` is the word `eräs`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 15 rules and 61 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Mi 36, Toinen 7, Mikään 7, Sama 6, He 5, Itseni 5, Mä 4, Jompi 3, Molemmat 1],
        "a" => [Sama 6, Mi 1, Mikään 1] regular,
        "e" => [He 5, Mi 4, Itseni 2, Mikään 1],
        "i" => [Mi 5, Jompi 3, Itseni 2],
        "pi" => [Jompi 3, Mi 1] regular,
        "n" => [Mi 10, Toinen 7, Mikään 4],
        "an" => [Mi 5] regular,
        "en" => [Toinen 7] regular,
        "nen" => [Toinen 7] regular,
        "in" => [Mi 4, Mikään 3] regular,
        "o" => [Mi 3] regular,
        "s" => [Mi 4] regular,
        "ä" => [Mi 6, Mä 4, Mikään 1, Itseni 1],
        "nä" => [Mä 2] regular,
        "ää" => [Mi 3] regular,
    }
    listed {
        Mi => [
            "#eräs", "#hän", "#ite", "#itte", "#joku", "#jompikumpi", "#kaikki", "#kenkin", "#kuka",
            "#kukaan", "#kukakin", "#kumpainenkaan", "#kumpikaan", "#kumpikin", "#meikä",
            "#meikäreikä", "#meikätyttö", "#meikäukko", "#mie", "#mikäkin", "#mones", "#monesko",
            "#moni", "#monias", "#muu", "#muuan", "#muudan", "#mää", "#se", "#sää", "#tuo", "#tämä",
            "#tää", "#yks", "#yksi",
        ],
        Mikään => [
            "#joka", "#jokin", "#kukin", "#mikin", "#mikä", "#mikälie", "#mikään",
        ],
        Sama => [
            "#meikäpoika", "#moniahta", "#monikahta", "#muutama",
        ],
        He => [
            "#he", "#me", "#te", "#toisemme", "#toisenne",
        ],
        Itseni => [
            "#itsemme", "#itseni", "#itsenne", "#itsensä", "#itsesi",
        ],
        Mä => [
            "#minä", "#mä", "#sinä", "#sä",
        ],
        Molemmat => [
            "#molemmat",
        ],
    }
};
