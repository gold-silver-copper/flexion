//! Sound laws where a stem meets its ending (`+`), where a form's first
//! literal meets the stem (`‹`), on a letter a `%` copies (`°`), on a class
//! letter an ending writes (harmony, by the nearest letter of a tier before
//! it as written), or inside a stem that alternates (`ˇ`, by what follows
//! it): every form a declension builds goes through them, in order, so one declension
//! serves words whose stems change its endings. Each with the words whose
//! forms it gives, and how many of the dictionary's forms it gets wrong
//! (those are listed in `irregular.rs`). Written in `sound-law`'s notation
//! (`"target" => "replacement" / "before" _ "after"`; `{x|law3}`, a
//! captured letter through that law's map) and compiled when this crate is
//! built.

use flexion::sound_law::Program;

/// The laws, in order.
pub(super) const LAWS: Program<'static> = flexion::laws! {
    classes {}
    rules {
        // [e|a]+e → +: 3,052 words (abominable, abrogable, acceptable, libre), 4 forms wrong.
        law0: "{x:[e|a]}+e" => "{x}+";
        // ón+e → +one: 140 words (chingón, juguetón, cabrón, llorón), 0 forms wrong.
        law1: "ón+e" => "+one";
        // ón+a → +ona: 137 words (chingón, juguetón, cabrón, llorón), 0 forms wrong.
        law2: "ón+a" => "+ona";
        // és+e → +ese: 127 words (japonés, luxemburgués, inglés, francés), 0 forms wrong.
        law3: "és+e" => "+ese";
        // és+a → +esa: 125 words (japonés, luxemburgués, inglés, francés), 0 forms wrong.
        law4: "és+a" => "+esa";
        // i+e → i+: 60 words (yanqui, nazi, mini, yuki), 0 forms wrong.
        law5: "i+e" => "i+";
        // z+e → +ce: 37 words (rapaz, fugaz, andaluz, feliz), 0 forms wrong.
        law6: "z+e" => "+ce";
        // ín+e → +ine: 9 words (bailarín, mandarín, saltarín, afín), 0 forms wrong.
        law7: "ín+e" => "+ine";
        // án+e → +ane: 17 words (catalán, musulmán, alemán, charlatán), 0 forms wrong.
        law8: "án+e" => "+ane";
        // án+a → +ana: 16 words (catalán, musulmán, alemán, charlatán), 0 forms wrong.
        law9: "án+a" => "+ana";
        // [d|h]+s → +: 13 words (acid, god, hard, mod), 0 forms wrong.
        law10: "{x:[d|h]}+s" => "{x}+";
        // ún+e → +une: 7 words (común, pastún, euscaldún, euskaldún), 0 forms wrong.
        law11: "ún+e" => "+une";
        // ún+a → +una: 5 words (pastún, euscaldún, euskaldún, pashtún), 0 forms wrong.
        law12: "ún+a" => "+una";
        // ng+es → ng+: 4 words (fucking, antidumping, antifracking, hmong), 0 forms wrong.
        law13: "ng+es" => "ng+";
    }
};
