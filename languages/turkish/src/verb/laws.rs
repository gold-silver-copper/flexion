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
        law0 = [("A", " ") => "e", ("A", "a") => "a", ("A", "e") => "e", ("A", "i") => "e", ("A", "o") => "a", ("A", "u") => "a", ("A", "ö") => "e", ("A", "ü") => "e", ("A", "ı") => "a", ("A", "") => "e", ("I", " ") => "i", ("I", "a") => "ı", ("I", "e") => "i", ("I", "i") => "i", ("I", "o") => "u", ("I", "u") => "u", ("I", "ö") => "ü", ("I", "ü") => "ü", ("I", "ı") => "ı", ("I", "") => "i"];
    }
    rules {
        // A → e after  , e, i, ö, ü, none; a after a, o, u, ı; I → i after  , e, i, none; ı after a, ı; u after o, u; ü after ö, ü (the nearest of  , a, e, i, o, u, ö, ü, ı before it, as written): 2,377 words (ekmek, oynamak, silmek, ezberlemek), 1,774 forms wrong.
        law0[iterative]: "{x:[A|I]}" => "{x|law0[t]}" / "{t:[ |a|e|i|o|u|ö|ü|ı]?}{g:![ |a|e|i|o|u|ö|ü|ı]*}" _ "";
        // [ş|t|k|p|ç|s]+d → +t: 471 words (ekmek, bitmek, vazgeçmek, yapışmak), 0 forms wrong.
        law1: "{x:[ş|t|k|p|ç|s]}+d" => "{x}+t";
        // [y|l|ğ|z|r|n|v|ı]+tı → +dı: 27 words (yazmak, kaymak, anmak, saymak), 0 forms wrong.
        law2: "{x:[y|l|ğ|z|r|n|v|ı]}+tı" => "{x}+dı";
        // [y|r|ğ|n|m|l|z|v|u]+tu → +du: 29 words (kurmak, donmak, sormak, duymak), 0 forms wrong.
        law3: "{x:[y|r|ğ|n|m|l|z|v|u]}+tu" => "{x}+du";
        // [s|ç|ğ]+ır → +ar: 18 words (basmak, asmak, kısmak, tırsmak), 0 forms wrong.
        law4: "{x:[s|ç|ğ]}+ır" => "{x}+ar";
        // [z|v]+ir → +er: 11 words (çizmek, gezmek, altını çizmek, dizmek), 0 forms wrong.
        law5: "{x:[z|v]}+ir" => "{x}+er";
    }
};
