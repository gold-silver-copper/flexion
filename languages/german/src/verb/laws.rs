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
        // copy of l → e: 446 words (nebeln, pinkeln, tafeln, handeln), 0 forms wrong.
        law0: "°l" => "e";
        // copy of r → e: 368 words (modern, steuern, scheren, stochern), 0 forms wrong.
        law1: "°r" => "e";
        // [s|z|ß|x]+s → +: 318 words (pflanzen, aasen, scheissen, pissen), 0 forms wrong.
        law2: "{x:[s|z|ß|x]}+s" => "{x}+";
        // t+t → t+et: 257 words (listen, bitten, rotten, arbeiten), 136 forms wrong.
        law3: "t+t" => "t+et";
        // [t|d]+s → +es: 347 words (listen, bitten, rotten, arbeiten), 23 forms wrong.
        law4: "{x:[t|d]}+s" => "{x}+es";
        // d+t → d+et: 96 words (landen, baden, laden, reden), 52 forms wrong.
        law5: "d+t" => "d+et";
        // copy of i → e: 55 words (scheissen, heißen, leiden, schneiden), 0 forms wrong.
        law6: "°i" => "e";
        // copy of n → a: 38 words (rennen, fangen, trinken, nennen), 0 forms wrong.
        law7: "°n" => "a";
        // copy of b → e: 15 words (geben, schreiben, heben, bleiben), 0 forms wrong.
        law8: "°b" => "e";
        // [s|h|i]+fe → +e: 11 words (scheissen, reissen, weichen, schleichen), 0 forms wrong.
        law9: "{x:[s|h|i]}+fe" => "{x}+e";
        // [s|h]+ft → +t: 11 words (scheissen, reissen, weichen, schleichen), 0 forms wrong.
        law10: "{x:[s|h]}+ft" => "{x}+t";
        // [s|i]+fs → +es: 6 words (scheissen, reissen, beissen, schmeissen), 0 forms wrong.
        law11: "{x:[s|i]}+fs" => "{x}+es";
        // ss+f → ss+: 6 words (scheissen, reissen, beissen, schmeissen), 0 forms wrong.
        law12: "ss+f" => "ss+";
        // copy of m → o: 6 words (kommen, glimmen, verschwimmen, klimmen), 0 forms wrong.
        law13: "°m" => "o";
        // ch+f → ch+: 5 words (weichen, schleichen, streichen, gleichen), 0 forms wrong.
        law14: "ch+f" => "ch+";
        // copy of g → e: 5 words (gehen, steigen, schweigen, weigen), 0 forms wrong.
        law15: "°g" => "e";
        // it+f → it+t: 4 words (gleiten, reiten, streiten, schreiten), 0 forms wrong.
        law16: "it+f" => "it+t";
    }
};
