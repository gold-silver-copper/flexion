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
        law2 = [("k", "a") => "cz¦", ("k", "b") => "k", ("k", "c") => "k", ("k", "d") => "k", ("k", "e") => "k", ("k", "f") => "k", ("k", "g") => "k", ("k", "h") => "k", ("k", "i") => "k", ("k", "j") => "k", ("k", "k") => "k", ("k", "l") => "k", ("k", "m") => "k", ("k", "n") => "k", ("k", "o") => "k", ("k", "p") => "k", ("k", "r") => "k", ("k", "s") => "k", ("k", "t") => "k", ("k", "u") => "cz¦", ("k", "w") => "k", ("k", "y") => "k", ("k", "z") => "k", ("k", "ą") => "k", ("k", "ł") => "k", ("k", "ż") => "k", ("n", "a") => "ń¦", ("n", "b") => "n", ("n", "c") => "n", ("n", "d") => "n", ("n", "e") => "ń¦", ("n", "f") => "n", ("n", "g") => "n", ("n", "h") => "n", ("n", "i") => "ń¦", ("n", "j") => "n", ("n", "k") => "n", ("n", "l") => "n", ("n", "m") => "n", ("n", "n") => "n", ("n", "o") => "ń¦", ("n", "p") => "n", ("n", "r") => "n", ("n", "s") => "n", ("n", "t") => "ń¦", ("n", "u") => "n", ("n", "w") => "n", ("n", "y") => "ń¦", ("n", "z") => "n", ("n", "ą") => "n", ("n", "ł") => "n", ("n", "ż") => "n", ("ow", "a") => "ow", ("ow", "b") => "uj¦", ("ow", "c") => "uj¦", ("ow", "d") => "uj¦", ("ow", "e") => "ow", ("ow", "f") => "uj¦", ("ow", "g") => "uj¦", ("ow", "h") => "uj¦", ("ow", "i") => "uj¦", ("ow", "j") => "uj¦", ("ow", "k") => "uj¦", ("ow", "l") => "uj¦", ("ow", "m") => "uj¦", ("ow", "n") => "uj¦", ("ow", "o") => "ow", ("ow", "p") => "uj¦", ("ow", "r") => "uj¦", ("ow", "s") => "uj¦", ("ow", "t") => "uj¦", ("ow", "u") => "uj¦", ("ow", "w") => "uj¦", ("ow", "y") => "ow", ("ow", "z") => "uj¦", ("ow", "ą") => "ow", ("ow", "ł") => "uj¦", ("ow", "ż") => "uj¦", ("t", "a") => "t", ("t", "b") => "t", ("t", "c") => "t", ("t", "d") => "t", ("t", "e") => "t", ("t", "f") => "t", ("t", "g") => "t", ("t", "h") => "t", ("t", "i") => "t", ("t", "j") => "t", ("t", "k") => "t", ("t", "l") => "t", ("t", "m") => "t", ("t", "n") => "t", ("t", "o") => "cz¦", ("t", "p") => "cz¦", ("t", "r") => "t", ("t", "s") => "t", ("t", "t") => "t", ("t", "u") => "t", ("t", "w") => "t", ("t", "y") => "t", ("t", "z") => "t", ("t", "ą") => "cz¦", ("t", "ł") => "t", ("t", "ż") => "t", ("yw", "a") => "yw", ("yw", "b") => "uj¦", ("yw", "c") => "uj¦", ("yw", "d") => "uj¦", ("yw", "e") => "yw", ("yw", "f") => "yw", ("yw", "g") => "yw", ("yw", "h") => "yw", ("yw", "i") => "yw", ("yw", "j") => "yw", ("yw", "k") => "yw", ("yw", "l") => "yw", ("yw", "m") => "uj¦", ("yw", "n") => "uj¦", ("yw", "o") => "yw", ("yw", "p") => "uj¦", ("yw", "r") => "uj¦", ("yw", "s") => "uj¦", ("yw", "t") => "uj¦", ("yw", "u") => "yw", ("yw", "w") => "uj¦", ("yw", "y") => "yw", ("yw", "z") => "uj¦", ("yw", "ą") => "yw", ("yw", "ł") => "uj¦", ("yw", "ż") => "yw"];
    }
    rules {
        // ow+e → +uje: 2,577 words (googlować, mulczować, potrzebować, znajdować), 0 forms wrong.
        law0: "ow+e" => "+uje";
        // ow+ą → +ują: 2,598 words (googlować, mulczować, potrzebować, znajdować), 0 forms wrong.
        law1: "ow+ą" => "+ują";
        // ow → uj after [b|c|d|f|g|h|i|j|k|l|m|n|p|r|s|t|u|w|z|ł|ż]; yw → uj after [b|c|d|m|n|p|r|s|t|w|z|ł]; n → ń after [a|e|i|o|t|y]; t → cz after [o|p|ą]; k → cz after [a|u] in alternating stems (ˇ), before +$, +[c|m|ę]: 3,149 words (googlować, mulczować, potrzebować, znajdować), 0 forms wrong.
        law2: "{x:[k|n|ow|t|yw]}" => "{x|law2[l]}" / "{l:[a|b|c|d|e|f|g|h|i|j|k|l|m|n|o|p|r|s|t|u|w|y|z|ą|ł|ż]}" _ "+ˇ$" | "+{[c|m|ę]}{![ˇ]*}ˇ$";
        // [l|z|c]+io → +o: 243 words (dzielić, pierdolić, mylić, palić), 0 forms wrong.
        law3: "{x:[l|z|c]}+io" => "{x}+o";
        // [yw|iw]+z → +uj: 134 words (wycofywać, przyrównywać, powyłamywać, rozlokowywać), 0 forms wrong.
        law4: "yw|iw+z" => "+uj";
        // yw+e → +uje: 439 words (wskazywać, pokazywać, obiecywać, opisywać), 0 forms wrong.
        law5: "yw+e" => "+uje";
        // yw+ą → +ują: 439 words (wskazywać, pokazywać, obiecywać, opisywać), 0 forms wrong.
        law6: "yw+ą" => "+ują";
        // l+ię → l+ę: 243 words (dzielić, pierdolić, mylić, palić), 0 forms wrong.
        law7: "l+ię" => "l+ę";
        // l+ią → l+ą: 243 words (dzielić, pierdolić, mylić, palić), 0 forms wrong.
        law8: "l+ią" => "l+ą";
        // z → ż after [a|i|o|ą|ę] in alternating stems (ˇ), before +$, +c..$, +[e|m|o|ą|ę]: 20 words (lizać, wiązać, rozwiązać, nawiązać), 0 forms wrong.
        law9: "z" => "ż¦" / "{[a|i|o|ą|ę]}" _ "+ˇ$" | "+{[c]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}ˇ$" | "+{[e|m|o|ą|ę]}{![ˇ]*}ˇ$";
        // t+ej → +cz: 44 words (zaplątać, zadeptać, zakłopotać, zatrajkotać), 0 forms wrong.
        law10: "t+ej" => "+cz";
        // t+z → +cz: 29 words (bełkotać, mamrotać, trzepotać, burkotać), 0 forms wrong.
        law11: "t+z" => "+cz";
        // [t|k]+e → +cze: 20 words (szeptać, chłeptać, plątać, chichotać), 0 forms wrong.
        law12: "t|k+e" => "+cze";
        // [t|k]+ą → +czą: 20 words (szeptać, chłeptać, plątać, chichotać), 0 forms wrong.
        law13: "t|k+ą" => "+czą";
        // i+y → i+: 7 words (brzmieć, grzmieć, rozbrzmieć, zagrzmieć), 0 forms wrong.
        law14: "i+y" => "i+";
        // s+c → s+zc: 5 words (świstać, chłostać, chlastać, zaświstać), 0 forms wrong.
        law15: "s+c" => "s+zc";
        // in+ij → i+ń: 20 words (minąć, zginąć, zwinąć, wyginąć), 3 forms wrong.
        law16: "in+ij" => "i+ń";
        // un+ij → u+ń: 20 words (usunąć, splunąć, runąć, wsunąć), 3 forms wrong.
        law17: "un+ij" => "u+ń";
        // k+z → +cz: 10 words (opłakać, spłukać, opłukać, wypłukać), 0 forms wrong.
        law18: "k+z" => "+cz";
        // ai+j → a+j: 6 words (czaić, przyzwyczaić, sczaić, zaczaić), 0 forms wrong.
        law19: "ai+j" => "a+j";
        // ai+o → a+jo: 6 words (czaić, przyzwyczaić, sczaić, zaczaić), 0 forms wrong.
        law20: "ai+o" => "a+jo";
        // ai+ą → a+ją: 6 words (czaić, przyzwyczaić, sczaić, zaczaić), 0 forms wrong.
        law21: "ai+ą" => "a+ją";
        // zy+n → zy+t: 11 words (przyszyć, uszyć, doszyć, naszyć), 0 forms wrong.
        law22: "zy+n" => "zy+t";
        // źd+ż → +żdż: 13 words (jeździć, ujeździć, gnieździć, zagnieździć), 0 forms wrong.
        law23: "źd+ż" => "+żdż";
        // [i|z|l]+z → +ej: 9 words (piać, śmiać, lać, siać), 0 forms wrong.
        law24: "{x:[i|z|l]}+z" => "{x}+ej";
        // s+cz → s+zcz: 4 words (głaskać, klaskać, pogłaskać, wiskać), 0 forms wrong.
        law25: "s+cz" => "s+zcz";
        // fi+j → f+: 6 words (potrafić, trafić, trefić, przytrafić), 0 forms wrong.
        law26: "fi+j" => "f+";
        // or+ej → or+z after a vowel earlier in the stem: 5 words (zaorać, rozorać, przeorać, podorać), 0 forms wrong.
        law27: "or+ej" => "or+z" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // g+ń → g+nij: 4 words (pragnąć, lgnąć, stygnąć, biegnąć), 0 forms wrong.
        law28: "g+ń" => "g+nij";
        // l+y → l+i: 4 words (myśleć, pomyśleć, przemyśleć, skomleć), 0 forms wrong.
        law29: "l+y" => "l+i";
        // y+cz → y+ż: 4 words (strzyc, ostrzyc, podstrzyc, postrzyc), 0 forms wrong.
        law30: "y+cz" => "y+ż";
        // y+k → y+g: 4 words (strzyc, ostrzyc, podstrzyc, postrzyc), 0 forms wrong.
        law31: "y+k" => "y+g";
        // ni+j → +ń after [a|e|i|j|o|u|y]: 143 words (dzwonić, zadzwonić, zmienić, winić), 9 forms wrong.
        law32: "ni+j" => "+ń" / "{[a|e|i|j|o|u|y]}" _ "";
    }
};
