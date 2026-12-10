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
    agreements {
        law0 = [("M", "b") => "b", ("M", "d") => "d", ("M", "g") => "g", ("M", "k") => "k", ("M", "l") => "l", ("M", "m") => "m", ("M", "n") => "n", ("M", "p") => "p", ("M", "t") => "t", ("M", "") => "m"];
    }
    rules {
        // M → that letter; m after none (the letter just before it, if one of b, d, g, k, l, m, n, p, t): 61 words (crap, big, thin, red), 0 forms wrong.
        law0[iterative]: "{x:[M]}" => "{x|law0[t]}" / "{t:[b|d|g|k|l|m|n|p|t]?}{g:[+|ˇ|¦|°|‹]*}" _ "";
        // y+e → +ie: 1,005 words (craggy, country, early, baby), 24 forms wrong.
        law1: "y+e" => "+ie";
        // e+e → e+: 189 words (free, minute, able, abstruse), 0 forms wrong.
        law2: "e+e" => "e+";
        // e+i → +i: 33 words (smiley, horsey, dykey, limey), 2 forms wrong.
        law3: "e+i" => "+i";
    }
};
