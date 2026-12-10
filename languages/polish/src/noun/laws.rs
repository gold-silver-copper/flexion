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
        // [k|l|g]+y → +i: 323 words (orka, mokka, siarka, szermierka), 0 forms wrong.
        law0: "{x:[k|l|g]}+y" => "{x}+i";
        // k+z → +c: 9 words (orka, mokka, siarka, szermierka), 0 forms wrong.
        law1: "k+z" => "+c";
        // t+i → +ci: 1,167 words (abort, robot, planet, bit), 0 forms wrong.
        law2: "t+i" => "+ci";
        // [r|c]+i → +z: 602 words (spacer, war, radar, after), 10 forms wrong.
        law3: "{x:[r|c]}+i" => "{x}+z";
        // d+i → d+zi: 390 words (pseudo, standard, absurd, keyboard), 0 forms wrong.
        law4: "d+i" => "d+zi";
        // d+ze → d+zie: 21 words (nerd, steward, bastard, druid), 0 forms wrong.
        law5: "d+ze" => "d+zie";
        // s+ci → +ści: 10 words (kapusta, angst, pomsta, wiorsta), 0 forms wrong.
        law6: "s+ci" => "+ści";
        // i+y → i+: 136 words (paulownia, śródmózgowie, stulecie, próżnia), 0 forms wrong.
        law7: "i+y" => "i+";
        // ł+i → +l: 97 words (muskuł, muł, brokuł, pała), 0 forms wrong.
        law8: "ł+i" => "+l";
        // h+i → h+: 20 words (echo, parch, ucho, poncho), 0 forms wrong.
        law9: "h+i" => "h+";
        // l+ie → l+u: 45 words (industrial, benzyl, earl, amyl), 0 forms wrong.
        law10: "l+ie" => "l+u";
        // [ch|j]+ze → +u: 105 words (loch, mach, mech, brach), 0 forms wrong.
        law11: "{x:[ch|j]}+ze" => "{x}+u";
        // g+z → +dz after a vowel earlier in the stem: 81 words (podłoga, manga, omega, fuga), 0 forms wrong.
        law12: "g+z" => "+dz" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // c+s → +s: 73 words (mucha, marcha, pacha, locha), 0 forms wrong.
        law13: "c+s" => "+s";
        // j+y → j+e: 14 words (rój, gronostaj, nastrój, zdrój), 0 forms wrong.
        law14: "j+y" => "j+e";
        // ż+i → ż+y: 23 words (reportaż, witraż, makijaż, szantaż), 0 forms wrong.
        law15: "ż+i" => "ż+y";
        // ś+e → +sie: 16 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law16: "ś+e" => "+sie";
        // ś+a → +sia: 13 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law17: "ś+a" => "+sia";
        // ś+i → +si: 22 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law18: "ś+i" => "+si";
        // ś+o → +sio: 13 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law19: "ś+o" => "+sio";
        // ś+u → +siu: 13 words (łosoś, łoś, struś, karaś), 0 forms wrong.
        law20: "ś+u" => "+siu";
        // j+ie → j+u: 6 words (samuraj, wuj, jajo, gronostaj), 0 forms wrong.
        law21: "j+ie" => "j+u";
        // s+l → +śl: 9 words (zmysł, umysł, pomysł, przemysł), 0 forms wrong.
        law22: "s+l" => "+śl";
        // d+zy → d+zi: 17 words (nerd, steward, bastard, druid), 0 forms wrong.
        law23: "d+zy" => "d+zi";
        // ci+i → ci+: 6 words (ciuchcia, ciufcia, gacie, córuńcia), 0 forms wrong.
        law24: "ci+i" => "ci+";
        // e+ie → +ie: 4 words (remake, live, like, pendrive), 0 forms wrong.
        law25: "e+ie" => "+ie";
        // e+m → +ym: 11 words (dane, bykowe, wychodne, kieszonkowe), 0 forms wrong.
        law26: "e+m" => "+ym";
        // ź+e → +zie: 4 words (łabędź, niedźwiedź, śledź, buźka), 0 forms wrong.
        law27: "ź+e" => "+zie";
        // e+ch → +ych after a vowel earlier in the stem: 7 words (dane, czesne, awaryjne, okrytonasienne), 0 forms wrong.
        law28: "e+ch" => "+ych" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // ne+e → ne+: 8 words (dane, wychodne, czesne, komorne), 0 forms wrong.
        law29: "ne+e" => "ne+";
        // zy+o → z+o: 5 words (motorniczy, krojczy, łowczy, leśniczy), 0 forms wrong.
        law30: "zy+o" => "z+o";
        // yg+ie → y+dze after a vowel earlier in the stem: 5 words (ostryga, łodyga, kwadryga, intryga), 0 forms wrong.
        law31: "yg+ie" => "y+dze" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // zd+z → +źdz: 6 words (pizda, drozd, uzda, bruzda), 0 forms wrong.
        law32: "zd+z" => "+źdz";
        // ch+zi → +sz: 5 words (monarcha, oligarcha, patriarcha, hierarcha), 0 forms wrong.
        law33: "ch+zi" => "+sz";
        // pi+n → p+n: 4 words (sierpień, pień, stopień, ropień), 0 forms wrong.
        law34: "pi+n" => "p+n";
        // uj+i → u+i: 4 words (leluja, ruja, tuja, marakuja), 0 forms wrong.
        law35: "uj+i" => "u+i";
        // we+e → we+: 4 words (weka, bykowe, kieszonkowe, nagozalążkowe), 0 forms wrong.
        law36: "we+e" => "we+";
        // ia+ → i+e after [c|m|w] before [ś|ź]: 5 words (miasto, ciasto, gwiazda, rozgwiazda), 0 forms wrong.
        law37: "ia+" => "i+e" / "{[c|m|w]}" _ "{[ś|ź]}";
    }
};
