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
        // i+i → i+: 1,549 words (odiare, mangiare, studiare, lasciare), 288 forms wrong.
        law0: "i+i" => "i+";
        // gi+e → g+e: 372 words (mangiare, viaggiare, contagiare, plagiare), 0 forms wrong.
        law1: "gi+e" => "g+e";
        // ci+e → c+e: 347 words (lasciare, abbracciare, lanciare, baciare), 12 forms wrong.
        law2: "ci+e" => "c+e";
        // g+in → g+hin: 39 words (rogare, interrogare, affogare, derogare), 0 forms wrong.
        law3: "g+in" => "g+hin";
        // [d|g|v|r|m|t|l|n]+gg → +: 14 words (valere, vivere, sfriggere, contravvalere), 0 forms wrong.
        law4: "{x:[d|g|v|r|m|t|l|n]}+gg" => "{x}+";
        // g+r → g+er: 14 words (tangere, convergere, contingere, mingere), 0 forms wrong.
        law5: "g+r" => "g+er";
        // g+d → +s: 7 words (convergere, mingere, fungere, defungere), 0 forms wrong.
        law6: "g+d" => "+s";
        // [eg|og|ec|ug]+i → +hi: 139 words (pregare, piegare, negare, segare), 1 form wrong.
        law7: "{x:[eg|og|ec|ug]}+i" => "{x}+hi";
        // g+s → +ss: 10 words (affiggere, crocefiggere, crocifiggere, crucifiggere), 0 forms wrong.
        law8: "g+s" => "+ss";
        // [og|ec]+e → +he: 65 words (rogare, interrogare, affogare, derogare), 26 forms wrong.
        law9: "{x:[og|ec]}+e" => "{x}+he";
        // [l|n]+ss → +s: 7 words (valere, contravvalere, disvalere, equivalere), 0 forms wrong.
        law10: "{x:[l|n]}+ss" => "{x}+s";
        // on+s → +us: 18 words (fondere, confondere, circonfondere, diffondere), 0 forms wrong.
        law11: "on+s" => "+us";
        // uo+s → +os: 9 words (muovere, percuotere, scuotere, commuovere), 0 forms wrong.
        law12: "uo+s" => "+os";
        // al+r → a+r: 6 words (valere, contravvalere, disvalere, equivalere), 0 forms wrong.
        law13: "al+r" => "a+r";
    }
};
