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
        // [k|l|g]+y → +i: 329 words (orka, mokka, siarka, szermierka), 0 forms wrong.
        law0: "{x:[k|l|g]}+y" => "{x}+i";
        // t+i → +ci: 1,216 words (abort, robot, planet, bit), 0 forms wrong.
        law1: "t+i" => "+ci";
        // k+z → +c: 9 words (orka, mokka, siarka, szermierka), 0 forms wrong.
        law2: "k+z" => "+c";
        // [r|c]+i → +z: 608 words (barter, zero, spacer, war), 10 forms wrong.
        law3: "{x:[r|c]}+i" => "{x}+z";
        // d+i → d+zi: 393 words (pseudo, standard, absurd, keyboard), 0 forms wrong.
        law4: "d+i" => "d+zi";
        // d+ze → d+zie: 20 words (nerd, steward, bastard, druid), 0 forms wrong.
        law5: "d+ze" => "d+zie";
        // s+ci → +ści: 14 words (kapusta, angst, tekst, pomsta), 0 forms wrong.
        law6: "s+ci" => "+ści";
        // i+y → i+: 139 words (paulownia, śródmózgowie, stulecie, próżnia), 0 forms wrong.
        law7: "i+y" => "i+";
        // ł+i → +l: 100 words (muskuł, muł, pedał, brokuł), 0 forms wrong.
        law8: "ł+i" => "+l";
        // [l|h]+ie → +u: 179 words (industrial, benzyl, earl, amyl), 0 forms wrong.
        law9: "{x:[l|h]}+ie" => "{x}+u";
        // g+z → +dz after a vowel earlier in the stem: 83 words (podłoga, manga, omega, fuga), 0 forms wrong.
        law10: "g+z" => "+dz" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // c+s → +s: 67 words (mucha, marcha, pacha, locha), 0 forms wrong.
        law11: "c+s" => "+s";
        // j+y → j+e: 14 words (rój, gronostaj, nastrój, zdrój), 0 forms wrong.
        law12: "j+y" => "j+e";
        // ś+e → +sie: 29 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law13: "ś+e" => "+sie";
        // ż+i → ż+y: 19 words (reportaż, witraż, makijaż, szantaż), 0 forms wrong.
        law14: "ż+i" => "ż+y";
        // ś+a → +sia: 26 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law15: "ś+a" => "+sia";
        // ś+i → +si: 18 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law16: "ś+i" => "+si";
        // ś+o → +sio: 26 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law17: "ś+o" => "+sio";
        // ś+u → +siu: 24 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law18: "ś+u" => "+siu";
        // j+ie → j+u: 6 words (samuraj, wuj, jajo, gronostaj), 0 forms wrong.
        law19: "j+ie" => "j+u";
        // s+l → +śl: 9 words (zmysł, umysł, pomysł, przemysł), 0 forms wrong.
        law20: "s+l" => "+śl";
        // d+zy → d+zi: 16 words (nerd, steward, bastard, druid), 0 forms wrong.
        law21: "d+zy" => "d+zi";
        // e+m → +ym: 12 words (dane, wolne, bykowe, wychodne), 0 forms wrong.
        law22: "e+m" => "+ym";
        // j+ze → j+u: 13 words (rój, nastrój, zdrój, bój), 0 forms wrong.
        law23: "j+ze" => "j+u";
        // ź+i → +zi: 11 words (łabędź, niedźwiedź, śledź, piędź), 0 forms wrong.
        law24: "ź+i" => "+zi";
        // e+ie → +ie: 4 words (remake, live, like, pendrive), 0 forms wrong.
        law25: "e+ie" => "+ie";
        // ź+e → +zie: 9 words (łabędź, niedźwiedź, śledź, piędź), 0 forms wrong.
        law26: "ź+e" => "+zie";
        // ci+i → ci+: 5 words (ciuchcia, ciufcia, gacie, córuńcia), 0 forms wrong.
        law27: "ci+i" => "ci+";
        // ź+a → +zia: 8 words (łabędź, niedźwiedź, śledź, piędź), 0 forms wrong.
        law28: "ź+a" => "+zia";
        // ź+o → +zio: 8 words (łabędź, niedźwiedź, śledź, piędź), 0 forms wrong.
        law29: "ź+o" => "+zio";
        // e+ch → +ych after a vowel earlier in the stem: 8 words (dane, wolne, czesne, awaryjne), 0 forms wrong.
        law30: "e+ch" => "+ych" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // ne+e → ne+: 8 words (dane, wolne, wychodne, czesne), 0 forms wrong.
        law31: "ne+e" => "ne+";
        // yg+ie → y+dze after a vowel earlier in the stem: 6 words (ostryga, łodyga, kwadryga, intryga), 0 forms wrong.
        law32: "yg+ie" => "y+dze" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // zy+o → z+o: 5 words (motorniczy, krojczy, łowczy, leśniczy), 0 forms wrong.
        law33: "zy+o" => "z+o";
        // zd+z → +źdz: 6 words (pizda, drozd, uzda, bruzda), 0 forms wrong.
        law34: "zd+z" => "+źdz";
        // ch+zi → +sz: 5 words (monarcha, oligarcha, patriarcha, hierarcha), 0 forms wrong.
        law35: "ch+zi" => "+sz";
        // pi+n → p+n: 5 words (sierpień, pień, stopień, ropień), 0 forms wrong.
        law36: "pi+n" => "p+n";
        // we+e → we+: 5 words (weka, bykowe, kieszonkowe, nagozalążkowe), 0 forms wrong.
        law37: "we+e" => "we+";
        // uj+i → u+i: 4 words (leluja, ruja, tuja, marakuja), 0 forms wrong.
        law38: "uj+i" => "u+i";
        // ia+ → i+e after [c|m|w] before [ś|ź]: 5 words (miasto, ciasto, gwiazda, rozgwiazda), 0 forms wrong.
        law39: "ia+" => "i+e" / "{[c|m|w]}" _ "{[ś|ź]}";
    }
};
