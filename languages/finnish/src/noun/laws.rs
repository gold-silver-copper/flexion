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
        law0 = [("A", "a") => "a", ("A", "o") => "a", ("A", "u") => "a", ("A", "y") => "ä", ("A", "ä") => "ä", ("A", "ö") => "ä", ("A", "") => "ä"];
        law1 = [("Ä", "a") => "a", ("Ä", "e") => "ä", ("Ä", "u") => "a", ("Ä", "y") => "ä", ("Ä", "ä") => "ä", ("Ä", "") => "a"];
        law2 = [("I", "e") => "a", ("I", "k") => "i", ("I", "o") => "a", ("I", "v") => "a", ("I", "ä") => "ä", ("I", "") => "i"];
        law3 = [("E", "h") => "i", ("E", "i") => "i", ("E", "o") => "i", ("E", "u") => "i", ("E", "y") => "i", ("E", "ä") => "e", ("E", "ö") => "i", ("E", "") => "e"];
        law4 = [("V", "a") => "a", ("V", "e") => "e", ("V", "i") => "i", ("V", "o") => "o", ("V", "u") => "u", ("V", "y") => "y", ("V", "ä") => "ä", ("V", "ö") => "ö", ("V", "") => "e"];
        law5 = [("k", "a") => "¦", ("k", "e") => "¦", ("k", "h") => "k", ("k", "i") => "¦", ("k", "k") => "¦", ("k", "l") => "¦", ("k", "m") => "k", ("k", "n") => "g¦", ("k", "o") => "¦", ("k", "p") => "k", ("k", "r") => "¦", ("k", "t") => "k", ("k", "u") => "¦", ("k", "y") => "k", ("k", "ä") => "¦", ("p", "a") => "v¦", ("p", "e") => "p", ("p", "h") => "p", ("p", "i") => "v¦", ("p", "k") => "p", ("p", "l") => "p", ("p", "m") => "m¦", ("p", "n") => "p", ("p", "o") => "p", ("p", "p") => "¦", ("p", "r") => "v¦", ("p", "t") => "p", ("p", "u") => "v¦", ("p", "y") => "p", ("p", "ä") => "v¦", ("t", "a") => "d¦", ("t", "e") => "d¦", ("t", "h") => "d¦", ("t", "i") => "d¦", ("t", "k") => "t", ("t", "l") => "l¦", ("t", "m") => "t", ("t", "n") => "n¦", ("t", "o") => "d¦", ("t", "p") => "t", ("t", "r") => "r¦", ("t", "t") => "¦", ("t", "u") => "d¦", ("t", "y") => "d¦", ("t", "ä") => "d¦"];
        law10 = [("g", "l") => "g", ("g", "n") => "k¦", ("g", "r") => "g", ("l", "l") => "t¦", ("l", "n") => "l", ("l", "r") => "l", ("n", "l") => "n", ("n", "n") => "t¦", ("n", "r") => "n", ("r", "l") => "r", ("r", "n") => "r", ("r", "r") => "t¦"];
    }
    rules {
        // A → a after a, o, u; ä after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written): 5,380 words (swap, avatar, koira, luu), 898 forms wrong.
        law0[iterative]: "{x:[A]}" => "{x|law0[t]}" / "{t:[a|o|u|y|ä|ö]?}{g:![a|o|u|y|ä|ö]*}" _ "";
        // Ä → a after a, u, none; ä after e, y, ä (the nearest of a, e, u, y, ä before it, as written): 640 words (pata, rata, kita, side), 0 forms wrong.
        law1[iterative]: "{x:[Ä]}" => "{x|law1[t]}" / "{t:[a|e|u|y|ä]?}{g:![a|e|u|y|ä]*}" _ "";
        // I → a after e, o, v; i after k, none; ä after ä (the nearest of e, k, o, v, ä before it, as written): 368 words (suka, body, curry, toukka), 0 forms wrong.
        law2[iterative]: "{x:[I]}" => "{x|law2[t]}" / "{t:[e|k|o|v|ä]?}{g:![e|k|o|v|ä]*}" _ "";
        // E → i after h, i, o, u, y, ö; e after ä, none (the nearest of h, i, o, u, y, ä, ö before it, as written): 1,078 words (luu, radio, lama, tortilla), 50 forms wrong.
        law3[iterative]: "{x:[E]}" => "{x|law3[t]}" / "{t:[h|i|o|u|y|ä|ö]?}{g:![h|i|o|u|y|ä|ö]*}" _ "";
        // V → that letter; e after none (the nearest of a, e, i, o, u, y, ä, ö before it, as written): 5,988 words (swap, avatar, koira, luu), 30 forms wrong.
        law4[iterative]: "{x:[V]}" => "{x|law4[t]}" / "{t:[a|e|i|o|u|y|ä|ö]?}{g:![a|e|i|o|u|y|ä|ö]*}" _ "";
        // k → ∅ after [a|e|i|k|l|o|r|u|ä]; t → ∅ after t; t → d after [a|e|h|i|o|u|y|ä]; t → n after n; p → ∅ after p; p → v after [a|i|r|u|ä]; k → g after n; t → r after r; t → l after l; p → m after m in alternating stems (ˇ), before +[a|i|ä][k|l|t], +[a|i|ä]n$, +[a|i|ä]s.., +ei.$, +ei.[^a|e|i|o|u|y|ä|ö], +e[k|l|t], +es.., +o.[d|k|l|s|t], +o.n$, +ö.[d|h|k|l|s|t], e+i.[^a|e|i|o|u|y|ä|ö], e+[k|l], e+s.., [o|u|y|ö]+i.$, [o|u|y|ö]+i.[^a|e|i|o|u|y|ä|ö], [o|u|y|ö]+[k|l|t], [o|u|y|ö]+n$, [o|u|y|ö]+s..: 1,080 words (pato, pata, itu, suka), 44 forms wrong.
        law5: "{x:[k|p|t]}" => "{x|law5[l]}" / "{l:[a|e|h|i|k|l|m|n|o|p|r|t|u|y|ä]}" _ "+{[a|i|ä]}{[k|l|t]}{![ˇ]*}ˇ$" | "+{[a|i|ä]}{[n]}ˇ$" | "+{[a|i|ä]}{[s]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "+{[e]}{[i]}{![+|ˇ|¦|°|‹]}ˇ$" | "+{[e]}{[i]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "+{[e]}{[k|l|t]}{![ˇ]*}ˇ$" | "+{[e]}{[s]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "+{[o]}{![+|ˇ|¦|°|‹]}{[d|k|l|s|t]}{![ˇ]*}ˇ$" | "+{[o]}{![+|ˇ|¦|°|‹]}{[n]}ˇ$" | "+{[ö]}{![+|ˇ|¦|°|‹]}{[d|h|k|l|s|t]}{![ˇ]*}ˇ$" | "{[e]}+{[i]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[e]}+{[k|l]}{![ˇ]*}ˇ$" | "{[e]}+{[s]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[o|u|y|ö]}+{[i]}{![+|ˇ|¦|°|‹]}ˇ$" | "{[o|u|y|ö]}+{[i]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[o|u|y|ö]}+{[k|l|t]}{![ˇ]*}ˇ$" | "{[o|u|y|ö]}+{[n]}ˇ$" | "{[o|u|y|ö]}+{[s]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$";
        // ∅ → t after t in alternating stems (ˇ), before [a|e]+[a|e|i|o|u|y|ä|ö], i+.[a|e|i|o|u|y|ä|ö]: 15 words (ratas, kiihdytin, jäähdytin, syöte), 0 forms wrong.
        law6: "" => "t¦" / "{[t]}" _ "{[a|e]}+{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[i]}+{![+|ˇ|¦|°|‹]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$";
        // n+d → n+n: 7 words (kynsi, länsi, kansi, ponsi), 0 forms wrong.
        law7: "n+d" => "n+n";
        // de+e → +tee: 35 words (side, sade, luode, lähde), 12 forms wrong.
        law8: "de+e" => "+tee";
        // de+i → +tei: 35 words (side, sade, luode, lähde), 120 forms wrong.
        law9: "de+i" => "+tei";
        // n → t after n; r → t after r; g → k after n; l → t after l in alternating stems (ˇ), before .+[a|e|i|o|u|y|ä|ö], .+[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]: 49 words (manner, tanner, kuningas, aarre), 0 forms wrong.
        law10: "{x:[g|l|n|r]}" => "{x|law10[l]}" / "{l:[l|n|r]}" _ "{![+|ˇ|¦|°|‹]}+{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹]}+{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}+{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$";
        // m+t → m+i: 4 words (helmet, nimikirjaimet, näätäeläimet, olkaimet), 0 forms wrong.
        law11: "m+t" => "m+i";
        // r+d → r+r: 5 words (varsi, pursi, orsi, parsi), 0 forms wrong.
        law12: "r+d" => "r+r";
        // ul+ej → ul+eit after a vowel earlier in the stem: 9 words (valkosipuli, sopuli, konsuli, pumpuli), 0 forms wrong.
        law13: "ul+ej" => "ul+eit" / "{[a|e|i|o|u|y|ä|ö]}{![a|e|i|o|u|y|ä|ö]*}" _ "";
        // yö+i → +öi: 9 words (vyö, työ, keskiyö, lapsityö), 0 forms wrong.
        law14: "yö+i" => "+öi";
        // yö+ö → yö+hö: 9 words (vyö, työ, keskiyö, lapsityö), 0 forms wrong.
        law15: "yö+ö" => "yö+hö";
        // i+i → i+hi: 8 words (ei, thai, pii, koi), 0 forms wrong.
        law16: "i+i" => "i+hi";
        // m+v → m+m: 5 words (sampi, kampa, kompa, lempi), 0 forms wrong.
        law17: "m+v" => "m+m";
        // y+ie → +ide: 5 words (syy, kyy, tekosyy, peltopyy), 0 forms wrong.
        law18: "y+ie" => "+ide";
        // y+ii → +ihi: 5 words (syy, kyy, tekosyy, peltopyy), 0 forms wrong.
        law19: "y+ii" => "+ihi";
        // y+iä → +itä: 5 words (syy, kyy, tekosyy, peltopyy), 0 forms wrong.
        law20: "y+iä" => "+itä";
        // y+yy → y+hy: 5 words (syy, kyy, tekosyy, peltopyy), 0 forms wrong.
        law21: "y+yy" => "y+hy";
        // yy+i → y+i: 5 words (syy, kyy, tekosyy, peltopyy), 0 forms wrong.
        law22: "yy+i" => "y+i";
        // yy+y → yy+: 5 words (syy, kyy, tekosyy, peltopyy), 0 forms wrong.
        law23: "yy+y" => "yy+";
        // [u|o]+g → +: 4 words (hauki, noki, tuki, jalkatuki), 0 forms wrong.
        law24: "{x:[u|o]}+g" => "{x}+";
        // un+te → un+ie: 4 words (uni, päiväuni, päiväunet, selkouni), 0 forms wrong.
        law25: "un+te" => "un+ie";
        // us+ea → us+ta: 4 words (kuusi, jousi, joulukuusi, vesikuusi), 0 forms wrong.
        law26: "us+ea" => "us+ta";
    }
};
