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
        // [к|г|х|ш|ч|ж|щ]+ы → +и: 1,667 words (собака, зонтик, бортник, бредник), 0 forms wrong.
        law0: "{x:[к|г|х|ш|ч|ж|щ]}+ы" => "{x}+и";
        // [иц|ющ|рш]+о → +е: 276 words (былица, масленица, царица, лисица), 1 form wrong.
        law1: "{x:[иц|ющ|рш]}+о" => "{x}+е";
        // [щ|ш|ч|ж|ц|к|г]+ям → +ам: 25 words (ночь, помочь, печь, рожь), 0 forms wrong.
        law2: "{x:[щ|ш|ч|ж|ц|к|г]}+ям" => "{x}+ам";
        // [щ|ч|ж]+я → +а: 25 words (нощь, пещь, помощь, немощь), 0 forms wrong.
        law3: "{x:[щ|ч|ж]}+я" => "{x}+а";
    }
};
