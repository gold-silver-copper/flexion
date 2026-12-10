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
        law0 = [("I", "a") => "u", ("I", "c") => "u", ("I", "e") => "u", ("I", "i") => "u", ("I", "l") => "u", ("I", "o") => "u", ("I", "u") => "u", ("I", "w") => "i", ("I", "y") => "u", ("I", "ó") => "u", ("I", "ą") => "u", ("I", "ę") => "u", ("I", "ń") => "i", ("I", "") => "u"];
    }
    rules {
        // I → u after a, c, e, i, l, o, u, y, ó, ą, ę, none; i after w, ń (the nearest of a, c, e, i, l, o, u, w, y, ó, ą, ę, ń before it, as written): 10,797 words (fabian, edward, bhutan, honduras), 36 forms wrong.
        law0[iterative]: "{x:[I]}" => "{x|law0[t]}" / "{t:[a|c|e|i|l|o|u|w|y|ó|ą|ę|ń]?}{g:![a|c|e|i|l|o|u|w|y|ó|ą|ę|ń]*}" _ "";
        // k+e → k+ie: 1,311 words (pik, wapiennik, malik, janik), 22 forms wrong.
        law1: "k+e" => "k+ie";
        // e → ∅ after [b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +.[a|e|i|ó], +.o., c+.$, c+.[^a|e|i|o|u|y|ó|ą|ę], cz+., [k|l|r|w|z]+.: 520 words (aleksander, melchizedek, marek, turek), 305 forms wrong.
        law2: "e" => "¦" / "{[b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż]}" _ "+{![+|ˇ|¦|°|‹]}{[a|e|i|ó]}{![ˇ]*}ˇ$" | "+{![+|ˇ|¦|°|‹]}{[o]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[c]}+{![+|ˇ|¦|°|‹]}ˇ$" | "{[c]}+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ó|ą|ę]}{![ˇ]*}ˇ$" | "{[c]}{[z]}+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[k|l|r|w|z]}+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$";
        // r+i → r+z: 244 words (abdera, canberra, laura, ankara), 0 forms wrong.
        law3: "r+i" => "r+z";
        // t+i → +ci: 228 words (malta, alberta, stuttgart, basilicata), 0 forms wrong.
        law4: "t+i" => "+ci";
        // s+u → s+ie: 462 words (achilles, zeus, adonis, sokrates), 23 forms wrong.
        law5: "s+u" => "s+ie";
        // d+i → d+zi: 285 words (edward, rwanda, uganda, svalbard), 0 forms wrong.
        law6: "d+i" => "d+zi";
        // k+y → k+i: 230 words (lusaka, polska, alaska, nebraska), 0 forms wrong.
        law7: "k+y" => "k+i";
        // k+zi → +c: 23 words (rebeka, monika, marika, amazonka), 0 forms wrong.
        law8: "k+zi" => "+c";
        // ó → o after [b|c|d|g|h|i|j|k|m|n|p|r|t|w|z|ł] in alternating stems (ˇ), before +.., d+.., [g|l|w|z]+., j+.$, j+..$, j+..[h|i], r+., rz+., t+[a|e|i|o|u|y|ó|ą|ę]: 119 words (racibórz, sokół, mróz, szczypiór), 2 forms wrong.
        law9: "ó" => "o¦" / "{[b|c|d|g|h|i|j|k|m|n|p|r|t|w|z|ł]}" _ "+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[d]}+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[g|l|w|z]}+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[j]}+{![+|ˇ|¦|°|‹]}ˇ$" | "{[j]}+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}ˇ$" | "{[j]}+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{[h|i]}{![ˇ]*}ˇ$" | "{[r]}+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[r]}{[z]}+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[t]}+{[a|e|i|o|u|y|ó|ą|ę]}{![ˇ]*}ˇ$";
        // k+z → +c: 131 words (lusaka, polska, alaska, nebraska), 0 forms wrong.
        law10: "k+z" => "+c";
        // ł+i → +l: 246 words (bogumiła, siła, czekała, musiała), 0 forms wrong.
        law11: "ł+i" => "+l";
        // [g|l]+y → +i: 296 words (kinga, praga, olga, aga), 0 forms wrong.
        law12: "{x:[g|l]}+y" => "{x}+i";
        // g+z → +dz: 51 words (kinga, olga, helga, wołga), 0 forms wrong.
        law13: "g+z" => "+dz";
        // ł+u → +le: 164 words (michał, rafał, kozioł, musiał), 4 forms wrong.
        law14: "ł+u" => "+le";
        // n+ca → +ńca: 139 words (chowaniec, marciniec, szymaniec, wawrzyniec), 0 forms wrong.
        law15: "n+ca" => "+ńca";
        // n+co → +ńco: 139 words (chowaniec, marciniec, szymaniec, wawrzyniec), 0 forms wrong.
        law16: "n+co" => "+ńco";
        // n+có → +ńcó: 139 words (chowaniec, marciniec, szymaniec, wawrzyniec), 0 forms wrong.
        law17: "n+có" => "+ńcó";
        // l+ie → l+i: 115 words (angola, kampala, uppsala, lula), 0 forms wrong.
        law18: "l+ie" => "l+i";
        // ch+i → +sz: 89 words (macha, halacha, pascha, sacha), 0 forms wrong.
        law19: "ch+i" => "+sz";
        // [i|u|e]+ie → +: 7 words (landau, lange, radtke, bethke), 0 forms wrong.
        law20: "{x:[i|u|e]}+ie" => "{x}+";
        // [b|un|p]+u → +ie: 140 words (jakub, grab, hiob, deneb), 6 forms wrong.
        law21: "{x:[b|un|p]}+u" => "{x}+ie";
        // ic+ze → ic+y: 44 words (spica, podgorica, legnica, pilica), 0 forms wrong.
        law22: "ic+ze" => "ic+y";
        // s+ci → +ści: 29 words (ernest, august, augusta, drost), 2 forms wrong.
        law23: "s+ci" => "+ści";
        // ęg+ie → ę+dze: 36 words (dołęga, wałęga, potęga, wilczęga), 2 forms wrong.
        law24: "ęg+ie" => "ę+dze";
        // ag+ie → a+dze: 33 words (praga, aga, waga, kopenhaga), 2 forms wrong.
        law25: "ag+ie" => "a+dze";
        // sz+ie → sz+u: 12 words (bangladesz, kalisz, pisz, marrakesz), 0 forms wrong.
        law26: "sz+ie" => "sz+u";
        // zn+ie → +źnie: 27 words (jaworzno, drezno, gniezno, wileńszczyzna), 1 form wrong.
        law27: "zn+ie" => "+źnie";
        // wk+ie → w+ce: 25 words (antonówka, marchewka, śliwka, kawka), 1 form wrong.
        law28: "wk+ie" => "w+ce";
        // łk+ie → ł+ce: 23 words (jaskółka, gorzałka, żyłka, nawałka), 2 forms wrong.
        law29: "łk+ie" => "ł+ce";
        // yg+ie → y+dze: 20 words (ryga, łodyga, wojdyga, uryga), 1 form wrong.
        law30: "yg+ie" => "y+dze";
        // sz+i → sz+y: 11 words (karkonosze, kulesza, olsza, malesza), 0 forms wrong.
        law31: "sz+i" => "sz+y";
        // zi+i → zi+: 14 words (madzia, rędzia, kuzia, kędzia), 0 forms wrong.
        law32: "zi+i" => "zi+";
        // ig+ie → i+dze: 15 words (jadwiga, iga, szeliga, burliga), 0 forms wrong.
        law33: "ig+ie" => "i+dze";
        // ug+ie → u+dze after a vowel earlier in the stem: 13 words (kaluga, cecuga, feruga, łazuga), 0 forms wrong.
        law34: "ug+ie" => "u+dze" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // ym+u → ym+ie after a vowel earlier in the stem: 10 words (korzym, borzym, kurzdym, nieoczym), 0 forms wrong.
        law35: "ym+u" => "ym+ie" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // jk+ie → j+ce: 11 words (jamajka, cyrenajka, majka, sojka), 1 form wrong.
        law36: "jk+ie" => "j+ce";
        // pk+ie → p+ce: 11 words (konopka, skorupka, rzepka, krupka), 0 forms wrong.
        law37: "pk+ie" => "p+ce";
        // rz+ie → rz+u: 7 words (zgierz, wieprz, sandomierz, żoliborz), 0 forms wrong.
        law38: "rz+ie" => "rz+u";
        // ód+a → +oda: 10 words (zaród, mrzygłód, pogłód, wrzód), 1 form wrong.
        law39: "ód+a" => "+oda";
        // [ż|yc]+ze → +y: 17 words (kambodża, powierża, dzieża, kałuża), 0 forms wrong.
        law40: "{x:[ż|yc]}+ze" => "{x}+y";
        // [im|uz]+u → +ie: 15 words (trochim, tuzim, radzim, rodzim), 0 forms wrong.
        law41: "{x:[im|uz]}+u" => "{x}+ie";
        // rz+i → rz+y: 7 words (zorza, powierza, kurza, burza), 0 forms wrong.
        law42: "rz+i" => "rz+y";
        // ąd+u → ąd+zie: 7 words (błąd, trąd, wielbłąd, myszogląd), 0 forms wrong.
        law43: "ąd+u" => "ąd+zie";
        // [nn|oz]+u → +ie: 11 words (wassermann, seemann, hoffmann, bachmann), 0 forms wrong.
        law44: "{x:[nn|oz]}+u" => "{x}+ie";
        // s+l → +śl: 9 words (wisła, namysło, wcisło, cisło), 0 forms wrong.
        law45: "s+l" => "+śl";
        // zd+z → +źdz: 6 words (drozd, guzda, zagozda, gorazd), 0 forms wrong.
        law46: "zd+z" => "+źdz";
        // dz+ie → dz+u: 5 words (grudziądz, sieradz, goniądz, lubowidz), 0 forms wrong.
        law47: "dz+ie" => "dz+u";
        // id+u → id+zie: 5 words (dawid, światowid, norwid, kupido), 0 forms wrong.
        law48: "id+u" => "id+zie";
        // yz+u → yz+ie: 5 words (hyz, wygryz, gryz, gmyz), 0 forms wrong.
        law49: "yz+u" => "yz+ie";
        // oj+i → o+i: 4 words (soja, troja, ostoja, nagoja), 0 forms wrong.
        law50: "oj+i" => "o+i";
        // zg+ie → z+dze: 4 words (plizga, miazga, ozga, pierzga), 0 forms wrong.
        law51: "zg+ie" => "z+dze";
    }
};
