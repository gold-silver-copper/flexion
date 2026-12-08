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
        law6 = [("is", "i") => "is", ("is", "k") => "is", ("is", "r") => "is", ("is", "s") => "¦", ("is", "t") => "is", ("um", "i") => "¦", ("um", "k") => "¦", ("um", "r") => "¦", ("um", "s") => "¦", ("um", "t") => "¦"];
    }
    rules {
        // [t|g]+n → +en: 1,253 words (wissenschaft, welt, schlucht, abart), 0 forms wrong.
        law0: "{x:[t|g]}+n" => "{x}+en";
        // en+n → en+: 471 words (possessivpronomen, garten, boden, rappen), 0 forms wrong.
        law1: "en+n" => "en+";
        // [on|k|z|m|d]+n → +en: 421 words (auktion, definition, aberration, abrasion), 0 forms wrong.
        law2: "{x:[on|k|z|m|d]}+n" => "{x}+en";
        // a+n → a+s: 58 words (digitalkamera, diaspora, bosna, aba), 4 forms wrong.
        law3: "a+n" => "a+s";
        // ur+n → ur+en: 56 words (architektur, natur, spur, temperatur), 0 forms wrong.
        law4: "ur+n" => "ur+en";
        // i+n → i+s: 12 words (safari, salami, spaghetti, uni), 0 forms wrong.
        law5: "i+n" => "i+s";
        // um → ∅ after [i|k|r|s|t]; is → ∅ after s in alternating stems (ˇ), before +[a|e|i|o|u|y|ä|ö|ü]$, +[a|e|i|o|u|y|ä|ö|ü]n: 85 words (impressum, elysium, aquarium, atrium), 0 forms wrong.
        law6: "{x:[is|um]}" => "{x|law6[l]}" / "{l:[i|k|r|s|t]}" _ "+{[a|e|i|o|u|y|ä|ö|ü]}ˇ$" | "+{[a|e|i|o|u|y|ä|ö|ü]}{[n]}{![ˇ]*}ˇ$";
        // us+en → +en: 74 words (kapitalismus, analphabetismus, chiasmus, virus), 4 forms wrong.
        law7: "us+en" => "+en";
        // hr+n → hr+en: 29 words (uhr, wehr, gefahr, feuerwehr), 0 forms wrong.
        law8: "hr+n" => "hr+en";
        // ss+s → ss+es: 5 words (cross, miss, dünnschiss, beschiss), 0 forms wrong.
        law9: "ss+s" => "ss+es";
        // er+er → er+: 4 words (bruder, stiefbruder, halbbruder, blutsbruder), 0 forms wrong.
        law10: "er+er" => "er+";
        // y+en → y+s: 23 words (tommy, baby, boy, brandy), 0 forms wrong.
        law11: "y+en" => "y+s";
        // [y|u]+n → +s: 11 words (city, lady, party, lobby), 0 forms wrong.
        law12: "{x:[y|u]}+n" => "{x}+s";
        // um+a → +a: 10 words (vakuum, maximum, minimum, optimum), 0 forms wrong.
        law13: "um+a" => "+a";
        // [x|hn]+n → +en: 22 words (box, phalanx, sandbox, kühlbox), 0 forms wrong.
        law14: "{x:[x|hn]}+n" => "{x}+en";
        // [y|ma|mi|ni|ti]+e → +s: 50 words (tommy, baby, boy, brandy), 0 forms wrong.
        law15: "{x:[y|ma|mi|ni|ti]}+e" => "{x}+s";
        // ß+s → +ss: 5 words (haß, naß, abszeß, bräunungsprozeß), 0 forms wrong.
        law16: "ß+s" => "+ss";
        // us+i → +i: 12 words (anus, hippocampus, incubus, phallus), 0 forms wrong.
        law17: "us+i" => "+i";
        // [ni|mi|ti]+en → +s: 16 words (pakistani, bikini, juni, zucchini), 0 forms wrong.
        law18: "{x:[ni|mi|ti]}+en" => "{x}+s";
        // w+n → w+: 5 words (w, akw, vw, lkw), 0 forms wrong.
        law19: "w+n" => "w+";
        // ür+n → ür+en: 4 words (tür, falltür, hintertür, kür), 0 forms wrong.
        law20: "ür+n" => "ür+en";
        // [da|fi|ka|pa]+e → +s: 16 words (lambada, panda, gouda, lambda), 0 forms wrong.
        law21: "{x:[da|fi|ka|pa]}+e" => "{x}+s";
        // um+er → um+e: 4 words (erdbeerbaum, zaum, strafraum, siedlungsraum), 0 forms wrong.
        law22: "um+er" => "um+e";
    }
};
