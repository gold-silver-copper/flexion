//! Sound laws where a stem meets its ending (`+`), where a form's first
//! literal meets the stem (`‹`), on a letter a `%` copies (`°`), on a class
//! letter an ending writes (harmony, by the nearest letter of a tier before
//! it as written), or inside a stem that alternates (`ˇ`, by what follows
//! it): every form a conjugation builds goes through them, in order, so one conjugation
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
        // copy of l → e: 467 words (nebeln, helfen, pinkeln, tafeln), 0 forms wrong.
        law0: "°l" => "e";
        // copy of r → e: 382 words (modern, klettern, steuern, scheren), 0 forms wrong.
        law1: "°r" => "e";
        // [s|z|ß|x]+s → +: 329 words (pflanzen, aasen, scheissen, pissen), 0 forms wrong.
        law2: "{x:[s|z|ß|x]}+s" => "{x}+";
        // t+t → t+et: 263 words (listen, bitten, rotten, arbeiten), 128 forms wrong.
        law3: "t+t" => "t+et";
        // [t|d]+s → +es: 360 words (listen, bitten, rotten, arbeiten), 27 forms wrong.
        law4: "{x:[t|d]}+s" => "{x}+es";
        // d+t → d+et: 99 words (landen, baden, laden, reden), 52 forms wrong.
        law5: "d+t" => "d+et";
        // copy of i → e: 56 words (scheissen, schreien, heißen, leiden), 0 forms wrong.
        law6: "°i" => "e";
        // copy of n → a: 39 words (rennen, fangen, trinken, nennen), 0 forms wrong.
        law7: "°n" => "a";
        // [s|h|i]+fe → +e: 11 words (scheissen, reissen, weichen, schleichen), 0 forms wrong.
        law8: "{x:[s|h|i]}+fe" => "{x}+e";
        // copy of b → e: 7 words (geben, heben, ergeben, vergeben), 0 forms wrong.
        law9: "°b" => "e";
        // [s|h]+ft → +t: 11 words (scheissen, reissen, weichen, schleichen), 0 forms wrong.
        law10: "{x:[s|h]}+ft" => "{x}+t";
        // [s|i]+fs → +es: 6 words (scheissen, reissen, beissen, schmeissen), 0 forms wrong.
        law11: "{x:[s|i]}+fs" => "{x}+es";
        // copy of m → o: 7 words (klimmen, kommen, glimmen, beklimmen), 0 forms wrong.
        law12: "°m" => "o";
        // [ss|ch]+f → +: 11 words (scheissen, reissen, beissen, schmeissen), 0 forms wrong.
        law13: "{x:[ss|ch]}+f" => "{x}+";
        // it+f → it+t: 4 words (gleiten, reiten, streiten, schreiten), 0 forms wrong.
        law14: "it+f" => "it+t";
    }
};
