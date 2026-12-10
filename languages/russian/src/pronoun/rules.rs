//! Which declension a word takes. The rule with the longest ending the word has
//! decides (`#` is the word's start: `#другой` is the word `другой`), giving each
//! declension with how many of the dictionary's words with that ending follow it; the words no rule gets right are listed. A rule is
//! kept only when it pays for itself: it must describe the words it covers
//! in fewer bits than the broader rule does, by more than the rule costs.

use super::paradigms::Declension::{self, *};
use flexion::Choice;

/// 9 rules and 14 listed words.
pub(super) const DECLENSION: Choice<'static, Declension> = flexion::choice! {
    rules {
        "" => [Свой 8, Оный 7, Всякий 4, Другой 3, Каковой 3, Тот 2, Наш 1, Сам 1, Иже 1],
        "ей" => [Свой 3] regular,
        "ий" => [Всякий 4] regular,
        "кий" => [Всякий 4] regular,
        "ой" => [Свой 5, Другой 3, Каковой 3],
        "овой" => [Каковой 2] regular,
        "акой" => [Другой 2] regular,
        "ый" => [Оный 7] regular,
        "т" => [Тот 2] regular,
    }
    listed {
        Свой => [
            "#кой", "#мой", "#никой", "#ничей", "#свой", "#сей", "#твой", "#чей",
        ],
        Всякий => [
            "#некий",
        ],
        Другой => [
            "#другой",
        ],
        Каковой => [
            "#любой",
        ],
        Тот => [
            "#этот",
        ],
        Сам => [
            "#сам",
        ],
        Иже => [
            "#иже",
        ],
    }
};
