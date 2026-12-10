//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#aliqui` is the word `aliqui`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 18 rules and 56 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Ecquīnam 29, Noster 7, Quīvīs 6, Istic 6, Suus 5, Ecquis 5, Iste 5, Ūllus 3, Utercumque 3, Quālis 3, Complūria 2],
        "a" => [Ecquīnam 2, Complūria 2] regular,
        "ia" => [Complūria 2] regular,
        "c" => [Istic 4] regular,
        "ic" => [Istic 4] regular,
        "e" => [Iste 5, Ecquīnam 4, Quīvīs 2, Utercumque 2, Istic 1],
        "i" => [Ecquīnam 5] regular,
        "m" => [Ecquīnam 7, Quīvīs 1] regular,
        "r" => [Noster 5] regular,
        "er" => [Noster 5] regular,
        "s" => [Suus 5, Ecquis 5, Ecquīnam 4, Ūllus 3, Quālis 3, Quīvīs 1],
        "es" => [Ecquīnam 2] regular,
        "is" => [Ecquis 5, Quālis 3, Ecquīnam 2, Quīvīs 1],
        "uis" => [Ecquis 5, Quālis 2] regular,
        "us" => [Suus 5, Ūllus 3] regular,
        "lus" => [Ūllus 2] regular,
        "bet" => [Quīvīs 2, Utercumque 1] regular,
        "met" => [Ecquīnam 4, Noster 2] regular,
    }
    listed {
        Ecquīnam => [
            "#aliqui", "#aliquisquam", "#ambo", "#complura", "#complures", "#complusculi",
            "#conplura", "#conplures", "#cuiusvis", "#ecqui", "#ecquinam", "#ecquisnam", "#idem",
            "#ipsemet", "#is", "#nemo", "#nosmet", "#qualiscumque", "#qui", "#quicquid",
            "#quispiam", "#quisquam", "#quisquamne", "#quisque", "#quisquidem", "#quiviscumque",
            "#semet", "#sui", "#vosmet",
        ],
        Noster => [
            "#alter", "#egomet", "#tutemet", "#uter",
        ],
        Quīvīs => [
            "#quicumque", "#quicunque", "#quilibet", "#quilubet", "#quinam", "#quivis",
        ],
        Istic => [
            "#hic", "#hice", "#quidquid",
        ],
        Suus => [
            "#meus",
        ],
        Ecquis => [
            "#aliquis", "#nequis", "#nescioquis", "#siquis",
        ],
        Iste => [
            "#ipse", "#olle", "#seipse",
        ],
        Ūllus => [
            "#alius",
        ],
        Utercumque => [
            "#utercumque", "#uterlibet", "#uterque",
        ],
        Quālis => [
            "#quis", "#quisquis",
        ],
    }
    cues {
        Start 0.75 {
            "" => [Ecquīnam 29, Noster 7, Quīvīs 6, Istic 6, Suus 5, Ecquis 5, Iste 5, Ūllus 3, Utercumque 3, Quālis 3, Complūria 2],
            "c" => [Ecquīnam 6, Complūria 2, Suus 1],
            "h" => [Istic 2],
            "i" => [Ecquīnam 3, Istic 3, Iste 3, Suus 1],
            "q" => [Ecquīnam 9, Quīvīs 6, Quālis 3, Istic 1],
            "u" => [Utercumque 3, Noster 1, Ūllus 1],
        },
    }
};
