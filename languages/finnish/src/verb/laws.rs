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
        law0 = [("A", "a") => "a", ("A", "o") => "a", ("A", "u") => "a", ("A", "y") => "ä", ("A", "ä") => "ä", ("A", "ö") => "ä", ("A", "") => "ä", ("O", "a") => "o", ("O", "o") => "o", ("O", "u") => "o", ("O", "y") => "ö", ("O", "ä") => "ö", ("O", "ö") => "ö", ("O", "") => "ö"];
        law1 = [("Ä", "a") => "a", ("Ä", "i") => "i", ("Ä", "o") => "a", ("Ä", "u") => "a", ("Ä", "y") => "ä", ("Ä", "ä") => "ä", ("Ä", "") => "ä"];
        law2 = [("U", " ") => "y", ("U", "a") => "u", ("U", "o") => "u", ("U", "u") => "u", ("U", "y") => "y", ("U", "ä") => "y", ("U", "ö") => "y", ("U", "") => "y"];
        law3 = [("V", "a") => "a", ("V", "e") => "e", ("V", "i") => "i", ("V", "o") => "o", ("V", "u") => "u", ("V", "y") => "y", ("V", "ä") => "ä", ("V", "ö") => "ö", ("V", "") => "u"];
        law4 = [("k", "a") => "k", ("k", "h") => "k", ("k", "i") => "k", ("k", "l") => "k", ("k", "m") => "k", ("k", "n") => "g¦", ("k", "o") => "k", ("k", "p") => "k", ("k", "r") => "k", ("k", "t") => "k", ("k", "u") => "k", ("k", "y") => "k", ("k", "ä") => "k", ("p", "a") => "p", ("p", "h") => "p", ("p", "i") => "v¦", ("p", "l") => "p", ("p", "m") => "m¦", ("p", "n") => "p", ("p", "o") => "v¦", ("p", "p") => "¦", ("p", "r") => "v¦", ("p", "t") => "p", ("p", "u") => "p", ("p", "y") => "p", ("p", "ä") => "p", ("t", "a") => "d¦", ("t", "h") => "d¦", ("t", "i") => "d¦", ("t", "l") => "l¦", ("t", "m") => "t", ("t", "n") => "n¦", ("t", "o") => "d¦", ("t", "p") => "t", ("t", "r") => "r¦", ("t", "t") => "¦", ("t", "u") => "d¦", ("t", "y") => "d¦", ("t", "ä") => "d¦"];
        law13 = [("d", "a") => "t¦", ("d", "h") => "t¦", ("d", "i") => "t¦", ("d", "l") => "d", ("d", "m") => "d", ("d", "n") => "d", ("d", "r") => "d", ("d", "u") => "t¦", ("g", "a") => "g", ("g", "h") => "g", ("g", "i") => "g", ("g", "l") => "g", ("g", "m") => "g", ("g", "n") => "k¦", ("g", "r") => "g", ("g", "u") => "g", ("j", "a") => "j", ("j", "h") => "j", ("j", "i") => "j", ("j", "l") => "k¦", ("j", "m") => "j", ("j", "n") => "j", ("j", "r") => "k¦", ("j", "u") => "j", ("l", "a") => "l", ("l", "h") => "l", ("l", "i") => "l", ("l", "l") => "t¦", ("l", "m") => "l", ("l", "n") => "l", ("l", "r") => "l", ("l", "u") => "l", ("m", "a") => "m", ("m", "h") => "m", ("m", "i") => "m", ("m", "l") => "m", ("m", "m") => "p¦", ("m", "n") => "m", ("m", "r") => "m", ("m", "u") => "m", ("n", "a") => "n", ("n", "h") => "n", ("n", "i") => "n", ("n", "l") => "n", ("n", "m") => "n", ("n", "n") => "t¦", ("n", "r") => "n", ("n", "u") => "n", ("r", "a") => "r", ("r", "h") => "r", ("r", "i") => "r", ("r", "l") => "r", ("r", "m") => "r", ("r", "n") => "r", ("r", "r") => "t¦", ("r", "u") => "r", ("v", "a") => "p¦", ("v", "h") => "v", ("v", "i") => "p¦", ("v", "l") => "p¦", ("v", "m") => "v", ("v", "n") => "v", ("v", "r") => "v", ("v", "u") => "v"];
    }
    rules {
        // A → a after a, o, u; ä after y, ä, ö, none; O → o after a, o, u; ö after y, ä, ö, none (the nearest of a, o, u, y, ä, ö before it, as written): 11,498 words (anoa, naida, tuulla, taikoa), 1,468 forms wrong.
        law0[iterative]: "{x:[A|O]}" => "{x|law0[t]}" / "{t:[a|o|u|y|ä|ö]?}{g:![a|o|u|y|ä|ö]*}" _ "";
        // Ä → a after a, o, u; i after i; ä after y, ä, none (the nearest of a, i, o, u, y, ä before it, as written): 1,423 words (naida, etsiä, jäädä, potkia), 1 form wrong.
        law1[iterative]: "{x:[Ä]}" => "{x|law1[t]}" / "{t:[a|i|o|u|y|ä]?}{g:![a|i|o|u|y|ä]*}" _ "";
        // U → y after  , y, ä, ö, none; u after a, o, u (the nearest of  , a, o, u, y, ä, ö before it, as written): 11,421 words (anoa, naida, tuulla, taikoa), 480 forms wrong.
        law2[iterative]: "{x:[U]}" => "{x|law2[t]}" / "{t:[ |a|o|u|y|ä|ö]?}{g:![ |a|o|u|y|ä|ö]*}" _ "";
        // V → that letter; u after none (the nearest of a, e, i, o, u, y, ä, ö before it, as written): 1,530 words (tuulla, kävellä, juosta, tulla), 0 forms wrong.
        law3[iterative]: "{x:[V]}" => "{x|law3[t]}" / "{t:[a|e|i|o|u|y|ä|ö]?}{g:![a|e|i|o|u|y|ä|ö]*}" _ "";
        // t → ∅ after t; t → d after [a|h|i|o|u|y|ä]; t → n after n; t → r after r; t → l after l; p → v after [i|o|r]; p → ∅ after p; k → g after n; p → m after m in alternating stems (ˇ), before +[a|ä]$, +[a|ä][^a|e|i|o|u|y|ä|ö]$, +[a|ä][^a|e|i|o|u|y|ä|ö][^a|e|i|o|u|y|ä|ö], +e, +i.$, +i..[a|e|i|o|u|y|ä|ö], +o..$, +o...[a|e|i|o|u|y|ä|ö], i+m.[a|e|i|o|u|y|ä|ö]$, i+n$, i+t, [u|y]+$, [u|y]+i.$, [u|y]+i..[a|e|i|o|u|y|ä|ö], [u|y]+m.[a|e|i|o|u|y|ä|ö]$, [u|y]+n$, [u|y]+t: 4,301 words (piirtää, hiihtää, kirjoittaa, heittää), 657 forms wrong.
        law4: "{x:[k|p|t]}" => "{x|law4[l]}" / "{l:[a|h|i|l|m|n|o|p|r|t|u|y|ä]}" _ "+{[a|ä]}ˇ$" | "+{[a|ä]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}ˇ$" | "+{[a|ä]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "+{[e]}{![ˇ]*}ˇ$" | "+{[i]}{![+|ˇ|¦|°|‹]}ˇ$" | "+{[i]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "+{[o]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}ˇ$" | "+{[o]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[i]}+{[m]}{![+|ˇ|¦|°|‹]}{[a|e|i|o|u|y|ä|ö]}ˇ$" | "{[i]}+{[n]}ˇ$" | "{[i]}+{[t]}{![ˇ]*}ˇ$" | "{[u|y]}+ˇ$" | "{[u|y]}+{[i]}{![+|ˇ|¦|°|‹]}ˇ$" | "{[u|y]}+{[i]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[u|y]}+{[m]}{![+|ˇ|¦|°|‹]}{[a|e|i|o|u|y|ä|ö]}ˇ$" | "{[u|y]}+{[n]}ˇ$" | "{[u|y]}+{[t]}{![ˇ]*}ˇ$";
        // [n|r|l|y|u|i|e]+di → +si: 204 words (lentää, lyhentää, suomentaa, ruotsintaa), 24 forms wrong.
        law5: "{x:[n|r|l|y|u|i|e]}+di" => "{x}+si";
        // n+d → n+n: 203 words (lentää, lyhentää, suomentaa, ruotsintaa), 0 forms wrong.
        law6: "n+d" => "n+n";
        // n+ti → n+si: 236 words (lentää, lyhentää, suomentaa, ruotsintaa), 10 forms wrong.
        law7: "n+ti" => "n+si";
        // [s|t]+tt → +t: 7 words (juosta, syöstä, piestä, rangaista), 0 forms wrong.
        law8: "{x:[s|t]}+tt" => "{x}+t";
        // h+a → h+da: 6 words (mahtaa, ahtaa, vaihtaa, kaihtaa), 0 forms wrong.
        law9: "h+a" => "h+da";
        // ∅ → k after [a|i|k|l|o|r|u] in alternating stems (ˇ), before e+[a|s|ä], e+n[a|e|i|o|u|y|ä|ö], ä+.$, ä+.[i|m|s|v], ä+.n$, ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]: 67 words (paeta, aueta, pelätä, hyökätä), 0 forms wrong.
        law10: "" => "k¦" / "{[a|i|k|l|o|r|u]}" _ "{[e]}+{[a|s|ä]}{![ˇ]*}ˇ$" | "{[e]}+{[n]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}{[i|m|s|v]}{![ˇ]*}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}{[n]}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}{[t]}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}{[t]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$";
        // s+nn → s+s: 7 words (juosta, syöstä, piestä, rangaista), 0 forms wrong.
        law11: "s+nn" => "s+s";
        // s+tk → s+k: 7 words (juosta, syöstä, piestä, rangaista), 0 forms wrong.
        law12: "s+tk" => "s+k";
        // d → t after [a|h|i|u]; n → t after n; r → t after r; l → t after l; j → k after [l|r]; v → p after [a|i|l]; g → k after n; m → p after m in alternating stems (ˇ), before .+[a|i|s|ä], .+n[a|e|i|o|u|y|ä|ö], ..+[a|e|i|o|u|y|ä|ö]: 317 words (valehdella, kuunnella, ladata, kimmota), 0 forms wrong.
        law13: "{x:[d|g|j|l|m|n|r|v]}" => "{x|law13[l]}" / "{l:[a|h|i|l|m|n|r|u]}" _ "{![+|ˇ|¦|°|‹]}+{[a|i|s|ä]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹]}+{[n]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}+{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$";
        // ∅ → p after p in alternating stems (ˇ), before a+[a|i|s], a+n[a|e|i|o|u|y|ä|ö], e+n[a|e|i|o|u|y|ä|ö], o+a[a|e|i|o|u|y|ä|ö], o+a[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], o+nem[a|e|i|o|u|y|ä|ö], o+ni, o+s, u+a[a|e|i|o|u|y|ä|ö], u+a[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], u+s, ä+.$, ä+.[i|m|s|v], ä+.n$, ä+.t$, ä+.t[^a|e|i|o|u|y|ä|ö]: 98 words (flopata, teipata, pumpata, larpata), 41 forms wrong.
        law14: "" => "p¦" / "{[p]}" _ "{[a]}+{[a|i|s]}{![ˇ]*}ˇ$" | "{[a]}+{[n]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[e]}+{[n]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[o]}+{[a]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[o]}+{[a]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[o]}+{[n]}{[e]}{[m]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[o]}+{[n]}{[i]}{![ˇ]*}ˇ$" | "{[o]}+{[s]}{![ˇ]*}ˇ$" | "{[u]}+{[a]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[u]}+{[a]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[u]}+{[s]}{![ˇ]*}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}{[i|m|s|v]}{![ˇ]*}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}{[n]}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}{[t]}ˇ$" | "{[ä]}+{![+|ˇ|¦|°|‹]}{[t]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$";
        // ∅ → t after t in alternating stems (ˇ), before [a|ä]+.$, [a|ä]+.[i|m|s|v], [a|ä]+.n$, [a|ä]+.t$, [a|ä]+.t[^a|e|i|o|u|y|ä|ö], e.+[a|e|i|o|u|y|ä|ö], o+a.$, o+a.[a|e|i|o|u|y|ä|ö], o+a.[^a|e|i|o|u|y|ä|ö]i, o+s, u+a[a|e|i|o|u|y|ä|ö], u+a[^a|e|i|o|u|y|ä|ö][a|e|i|o|u|y|ä|ö], u+s: 537 words (ajatella, kuvitella, homotella, huoritella), 0 forms wrong.
        law15: "" => "t¦" / "{[t]}" _ "{[a|ä]}+{![+|ˇ|¦|°|‹]}ˇ$" | "{[a|ä]}+{![+|ˇ|¦|°|‹]}{[i|m|s|v]}{![ˇ]*}ˇ$" | "{[a|ä]}+{![+|ˇ|¦|°|‹]}{[n]}ˇ$" | "{[a|ä]}+{![+|ˇ|¦|°|‹]}{[t]}ˇ$" | "{[a|ä]}+{![+|ˇ|¦|°|‹]}{[t]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[e]}{![+|ˇ|¦|°|‹]}+{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[o]}+{[a]}{![+|ˇ|¦|°|‹]}ˇ$" | "{[o]}+{[a]}{![+|ˇ|¦|°|‹]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[o]}+{[a]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{[i]}{![ˇ]*}ˇ$" | "{[o]}+{[s]}{![ˇ]*}ˇ$" | "{[u]}+{[a]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[u]}+{[a]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ä|ö]}{[a|e|i|o|u|y|ä|ö]}{![ˇ]*}ˇ$" | "{[u]}+{[s]}{![ˇ]*}ˇ$";
        // n+ä → n+nä: 12 words (kääntää, ääntää, vääntää, venäjäntää), 0 forms wrong.
        law16: "n+ä" => "n+nä";
        // [an|on]+a → +na: 25 words (antaa, kantaa, ilmiantaa, ylenantaa), 0 forms wrong.
        law17: "{x:[an|on]}+a" => "{x}+na";
        // [in|on]+i → +si: 25 words (iirintää, filmintää, siintää, tekstintää), 0 forms wrong.
        law18: "{x:[in|on]}+i" => "{x}+si";
        // it+at → it+ät: 7 words (pikaviestittää, postimerkittää, hajakeskittää, kantaesittää), 0 forms wrong.
        law19: "it+at" => "it+ät";
        // aa+a → a+kaa: 5 words (maata, taata, väkisinmaata, laata), 0 forms wrong.
        law20: "aa+a" => "a+kaa";
        // aa+i → a+kai: 5 words (maata, taata, väkisinmaata, laata), 0 forms wrong.
        law21: "aa+i" => "a+kai";
        // aa+s → a+kas: 5 words (maata, taata, väkisinmaata, laata), 0 forms wrong.
        law22: "aa+s" => "a+kas";
        // uk+it → u+it: 5 words (lukea, tukea, pukea, oikolukea), 0 forms wrong.
        law23: "uk+it" => "u+it";
        // [a|ah]+di → +doi: 8 words (sataa, kaataa, raataa, mataa), 0 forms wrong.
        law24: "{x:[a|ah]}+di" => "{x}+doi";
        // [a|ah]+ti → +toi: 8 words (sataa, kaataa, raataa, mataa), 0 forms wrong.
        law25: "{x:[a|ah]}+ti" => "{x}+toi";
        // es+ko → es+kö: 4 words (aivopestä, hiekkapestä, konepestä, kuivapestä), 0 forms wrong.
        law26: "es+ko" => "es+kö";
        // es+su → es+sy: 4 words (aivopestä, hiekkapestä, konepestä, kuivapestä), 0 forms wrong.
        law27: "es+su" => "es+sy";
        // es+tu → es+ty: 4 words (aivopestä, hiekkapestä, konepestä, kuivapestä), 0 forms wrong.
        law28: "es+tu" => "es+ty";
        // un+a → un+na: 4 words (laiduntaa, muuntaa, paksuntaa, ainuntaa), 0 forms wrong.
        law29: "un+a" => "un+na";
        // [un|än]+i → +si: 8 words (laiduntaa, muuntaa, paksuntaa, ainuntaa), 0 forms wrong.
        law30: "{x:[un|än]}+i" => "{x}+si";
        // [n|r]+si → +ti before [i|ˇ]: 14 words (panna, mennä, purra, surra), 0 forms wrong.
        law31: "{x:[n|r]}+si" => "{x}+ti" / "" _ "{[i|ˇ]}";
    }
};
