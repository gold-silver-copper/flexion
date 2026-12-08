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
        law5 = [("ex", "l") => "ic¦", ("ex", "p") => "ex", ("ex", "r") => "ex", ("ex", "ā") => "ex", ("ex", "ī") => "ex", ("s", "l") => "s", ("s", "p") => "s", ("s", "r") => "d¦", ("s", "ā") => "s", ("s", "ī") => "s", ("x", "l") => "x", ("x", "p") => "x", ("x", "r") => "x", ("x", "ā") => "c¦", ("x", "ī") => "c¦", ("ēs", "l") => "ēs", ("ēs", "p") => "ed¦", ("ēs", "r") => "ēs", ("ēs", "ā") => "ēs", ("ēs", "ī") => "ēs"];
    }
    rules {
        // ē → e after [c|d|i|l|p|r|t|u] in alternating stems (ˇ), before +.., .+..: 132 words (quadrupēs, volucripēs, recēns, battēns), 2 forms wrong.
        law0: "ē" => "e¦" / "{[c|d|i|l|p|r|t|u]}" _ "+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹]}+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$";
        // ēn+t → +ent: 14 words (ēns, clēmēns, libēns, lubēns), 0 forms wrong.
        law1: "ēn+t" => "+ent";
        // x+i → +ci: 53 words (phoenīx, īnfēlīx, fēlīx, mendāx), 6 forms wrong.
        law2: "x+i" => "+ci";
        // x+ē → +cē: 53 words (phoenīx, īnfēlīx, fēlīx, mendāx), 0 forms wrong.
        law3: "x+ē" => "+cē";
        // x+em → +cem: 53 words (phoenīx, īnfēlīx, fēlīx, mendāx), 0 forms wrong.
        law4: "x+em" => "+cem";
        // x → c after [ā|ī]; ēs → ed after p; ex → ic after l; s → d after r in alternating stems (ˇ), before +.: 70 words (phoenīx, complex, simplex, duplex), 0 forms wrong.
        law5: "{x:[ex|s|x|ēs]}" => "{x|law5[l]}" / "{l:[l|p|r|ā|ī]}" _ "+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$";
        // ān+t → +ant: 29 words (īnfāns, ignicomāns, ēlegāns, auricomāns), 0 forms wrong.
        law6: "ān+t" => "+ant";
        // ōn+t → +ont: 13 words (sōns, īnsōns, latifrōns, nigrifrōns), 0 forms wrong.
        law7: "ōn+t" => "+ont";
        // ā → a after [p|r] in alternating stems (ˇ), before .+[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], .+[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].: 6 words (pār, impār, dispār, compār), 0 forms wrong.
        law8: "ā" => "a¦" / "{[p|r]}" _ "{![+|ˇ|¦|°|‹]}+{[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹]}+{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$";
        // p+t → p+: 5 words (inops, cōps, mīcrōps, macrōps), 0 forms wrong.
        law9: "p+t" => "p+";
    }
};
