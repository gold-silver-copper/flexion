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
        // [к|г|х|ш|ч|ж]+ы → +и: 1,682 words (собака, зонтик, бортник, бредник), 0 forms wrong.
        law0: "{x:[к|г|х|ш|ч|ж]}+ы" => "{x}+и";
        // [иц|рш|ющ]+о → +е: 283 words (былица, масленица, царица, лисица), 4 forms wrong.
        law1: "{x:[иц|рш|ющ]}+о" => "{x}+е";
        // [щ|ш|ч|ж|ц|к|г]+ям → +ам: 26 words (ночь, помочь, печь, рожь), 0 forms wrong.
        law2: "{x:[щ|ш|ч|ж|ц|к|г]}+ям" => "{x}+ам";
        // ц+и → ц+ы: 4 words (овца, боец, пыльца, крепостца), 0 forms wrong.
        law3: "ц+и" => "ц+ы";
        // [щ|ч|ж]+я → +а: 26 words (нощь, пещь, помощь, немощь), 0 forms wrong.
        law4: "{x:[щ|ч|ж]}+я" => "{x}+а";
        // щ+ы → щ+и: 9 words (тёща, пища, гуща, роща), 0 forms wrong.
        law5: "щ+ы" => "щ+и";
    }
};
