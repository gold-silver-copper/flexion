//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#aliqui` is the word `aliqui`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 18 rules and 63 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Ecquīnam 29, Quīdam 8, Noster 8, Ecquis 6, Istic 6, Suus 5, Iste 5, Utervīs 4, Ūllus 3, Quālis 3, Complūria 2, Quicquidlibet 1],
        "a" => [Ecquīnam 2, Complūria 2] regular,
        "ia" => [Complūria 2] regular,
        "c" => [Istic 4] regular,
        "ic" => [Istic 4] regular,
        "e" => [Iste 5, Ecquīnam 4, Quīdam 3, Utervīs 2, Istic 1],
        "le" => [Iste 2] regular,
        "se" => [Iste 2] regular,
        "i" => [Ecquīnam 5] regular,
        "m" => [Ecquīnam 7, Quīdam 2] regular,
        "r" => [Noster 5] regular,
        "er" => [Noster 5] regular,
        "s" => [Ecquis 6, Suus 5, Ecquīnam 4, Ūllus 3, Quālis 3, Quīdam 1, Utervīs 1],
        "es" => [Ecquīnam 2] regular,
        "uis" => [Ecquis 6, Quālis 2] regular,
        "us" => [Suus 5, Ūllus 3] regular,
        "lus" => [Ūllus 2] regular,
        "met" => [Ecquīnam 4, Noster 2] regular,
    }
    listed {
        Ecquīnam => [
            "#aliqui", "#aliquisquam", "#ambo", "#complura", "#complures", "#complusculi",
            "#conplura", "#conplures", "#cuiusvis", "#ecqui", "#ecquinam", "#ecquisnam", "#idem",
            "#ipsemet", "#is", "#nemo", "#nosmet", "#qualiscumque", "#qui", "#quicquid",
            "#quispiam", "#quisquam", "#quisquamne", "#quisque", "#quisquidem", "#semet", "#sui",
            "#unusquisque", "#vosmet",
        ],
        Quīdam => [
            "#quicumque", "#quicunque", "#quidam", "#quilibet", "#quilubet", "#quinam", "#quivis",
            "#quiviscumque",
        ],
        Noster => [
            "#alter", "#egomet", "#quidquidlibet", "#tutemet", "#uter",
        ],
        Ecquis => [
            "#aliquis", "#nequis", "#nescioquis", "#numquis", "#siquis",
        ],
        Istic => [
            "#hic", "#hice", "#quidquid",
        ],
        Suus => [
            "#meus",
        ],
        Iste => [
            "#ipse", "#iste", "#seipse",
        ],
        Utervīs => [
            "#utercumque", "#uterlibet", "#uterque", "#utervis",
        ],
        Ūllus => [
            "#alius",
        ],
        Quālis => [
            "#qualis", "#quis", "#quisquis",
        ],
        Quicquidlibet => [
            "#quicquidlibet",
        ],
    }
};
