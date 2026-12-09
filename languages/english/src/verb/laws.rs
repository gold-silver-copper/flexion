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
    agreements {
        law0 = [("N", "d") => "d", ("N", "g") => "g", ("N", "m") => "m", ("N", "n") => "n", ("N", "t") => "t", ("N", "") => "n"];
        law1 = [("S", "s") => "s", ("S", "x") => "x", ("S", "z") => "z", ("S", "") => "s"];
    }
    rules {
        // N → that letter; n after none (the letter just before it, if one of d, g, m, n, t): 1,347 words (dictionary, cat, abear, abet), 0 forms wrong.
        law0[iterative]: "{x:[N]}" => "{x|law0[t]}" / "{t:[d|g|m|n|t]?}{g:[+|ˇ|¦|°|‹]*}" _ "";
        // S → that letter; s after none (the letter just before it, if one of s, x, z): 7,723 words (free, portmanteau, cat, word), 5 forms wrong.
        law1[iterative]: "{x:[S]}" => "{x|law1[t]}" / "{t:[s|x|z]?}{g:[+|ˇ|¦|°|‹]*}" _ "";
        // p+n → p+p: 210 words (swap, swop, crap, map), 0 forms wrong.
        law2: "p+n" => "p+p";
        // b+n → b+b: 100 words (ab, lob, dub, bib), 0 forms wrong.
        law3: "b+n" => "b+b";
        // t+d → t+: 36 words (forecast, cast, broadcast, burst), 0 forms wrong.
        law4: "t+d" => "t+";
        // [c|k]+n → +k: 38 words (metric, grok, music, hydraulic), 0 forms wrong.
        law5: "{x:[c|k]}+n" => "{x}+k";
        // l+n → l+l: 36 words (canal, control, appel, halal), 0 forms wrong.
        law6: "l+n" => "l+l";
        // [v|s|k]+ne → +e: 11 words (arise, drive, rise, strive), 0 forms wrong.
        law7: "{x:[v|s|k]}+ne" => "{x}+e";
        // nd+d → n+t: 14 words (send, bend, lend, spend), 0 forms wrong.
        law8: "nd+d" => "n+t";
        // f+n → f+f: 6 words (ref, chef, crossref, coif), 0 forms wrong.
        law9: "f+n" => "f+f";
        // v+p → v+v: 5 words (shiv, rev, nav, improv), 0 forms wrong.
        law10: "v+p" => "v+v";
        // ak+t → a+de: 4 words (make, remake, matchmake, unmake), 0 forms wrong.
        law11: "ak+t" => "a+de";
        // ld+d → l+t: 4 words (build, rebuild, jerrybuild, overbuild), 0 forms wrong.
        law12: "ld+d" => "l+t";
    }
};
