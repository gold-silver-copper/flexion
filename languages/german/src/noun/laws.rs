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
        law5 = [("is", "i") => "is", ("is", "k") => "is", ("is", "r") => "is", ("is", "s") => "¦", ("is", "t") => "is", ("um", "i") => "¦", ("um", "k") => "¦", ("um", "r") => "¦", ("um", "s") => "¦", ("um", "t") => "¦"];
    }
    rules {
        // [t|g]+n → +en: 1,271 words (wissenschaft, welt, schlucht, abart), 0 forms wrong.
        law0: "{x:[t|g]}+n" => "{x}+en";
        // en+n → en+: 479 words (possessivpronomen, garten, boden, rappen), 0 forms wrong.
        law1: "en+n" => "en+";
        // [on|k|z|d|m]+n → +en: 409 words (auktion, definition, aberration, abrasion), 0 forms wrong.
        law2: "{x:[on|k|z|d|m]}+n" => "{x}+en";
        // a+n → a+s: 57 words (digitalkamera, diaspora, bosna, aba), 4 forms wrong.
        law3: "a+n" => "a+s";
        // ur+n → ur+en: 56 words (architektur, natur, spur, temperatur), 0 forms wrong.
        law4: "ur+n" => "ur+en";
        // um → ∅ after [i|k|r|s|t]; is → ∅ after s in alternating stems (ˇ), before +[a|e|i|o|u|y|ä|ö|ü]$, +[a|e|i|o|u|y|ä|ö|ü]n: 84 words (impressum, elysium, aquarium, atrium), 0 forms wrong.
        law5: "{x:[is|um]}" => "{x|law5[l]}" / "{l:[i|k|r|s|t]}" _ "+{[a|e|i|o|u|y|ä|ö|ü]}ˇ$" | "+{[a|e|i|o|u|y|ä|ö|ü]}{[n]}{![ˇ]*}ˇ$";
        // us+en → +en: 74 words (kapitalismus, analphabetismus, chiasmus, virus), 4 forms wrong.
        law6: "us+en" => "+en";
        // [hr|ll]+n → +en: 35 words (uhr, wehr, feuerwehr, nachgebühr), 0 forms wrong.
        law7: "{x:[hr|ll]}+n" => "{x}+en";
        // ss+s → ss+es: 4 words (cross, miss, beschiss, weiss), 0 forms wrong.
        law8: "ss+s" => "ss+es";
        // er+er → er+: 4 words (bruder, stiefbruder, halbbruder, blutsbruder), 0 forms wrong.
        law9: "er+er" => "er+";
        // um+a → +a: 10 words (vakuum, maximum, minimum, optimum), 0 forms wrong.
        law10: "um+a" => "+a";
        // y+en → y+s: 22 words (tommy, baby, boy, brandy), 0 forms wrong.
        law11: "y+en" => "y+s";
        // y+n → y+s: 6 words (city, lady, party, lobby), 0 forms wrong.
        law12: "y+n" => "y+s";
        // [u|x|hn]+n → +en: 37 words (putzfrau, frau, ehefrau, hausfrau), 0 forms wrong.
        law13: "{x:[u|x|hn]}+n" => "{x}+en";
        // [y|mi|ni|ti]+e → +s: 37 words (tommy, baby, boy, brandy), 0 forms wrong.
        law14: "{x:[y|mi|ni|ti]}+e" => "{x}+s";
        // ß+s → +ss: 6 words (haß, naß, abszeß, bräunungsprozeß), 0 forms wrong.
        law15: "ß+s" => "+ss";
        // u+i → +i: 11 words (anus, hippocampus, incubus, radius), 0 forms wrong.
        law16: "u+i" => "+i";
        // [ni|ti|mi|fi]+en → +s: 26 words (pakistani, bikini, juni, uni), 0 forms wrong.
        law17: "{x:[ni|ti|mi|fi]}+en" => "{x}+s";
        // ür+n → ür+en: 4 words (tür, falltür, hintertür, kür), 0 forms wrong.
        law18: "ür+n" => "ür+en";
        // [da|fi|ka|pa]+e → +s: 16 words (lambada, panda, gouda, lambda), 0 forms wrong.
        law19: "{x:[da|fi|ka|pa]}+e" => "{x}+s";
        // w+n → w+: 4 words (w, akw, vw, pkw), 0 forms wrong.
        law20: "w+n" => "w+";
    }
};
