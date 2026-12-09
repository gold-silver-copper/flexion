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
        // I → u after a, c, e, i, l, o, u, y, ó, ą, ę, none; i after w, ń (the nearest of a, c, e, i, l, o, u, w, y, ó, ą, ę, ń before it, as written): 10,914 words (fabian, edward, bhutan, gabon), 35 forms wrong.
        law0[iterative]: "{x:[I]}" => "{x|law0[t]}" / "{t:[a|c|e|i|l|o|u|w|y|ó|ą|ę|ń]?}{g:![a|c|e|i|l|o|u|w|y|ó|ą|ę|ń]*}" _ "";
        // k+e → k+ie: 1,347 words (beck, pik, wapiennik, malik), 21 forms wrong.
        law1: "k+e" => "k+ie";
        // r+i → r+z: 239 words (abdera, canberra, laura, ankara), 0 forms wrong.
        law2: "r+i" => "r+z";
        // e → ∅ after [b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż] in alternating stems (ˇ), before +.[a|e|i], +.o., c+.$, c+.[^a|e|i|o|u|y|ó|ą|ę], [k|l|r|z]+.: 548 words (aleksander, melchizedek, marek, turek), 285 forms wrong.
        law3: "e" => "¦" / "{[b|c|d|i|j|l|m|n|p|r|s|t|w|z|ł|ż]}" _ "+{![+|ˇ|¦|°|‹]}{[a|e|i]}{![ˇ]*}ˇ$" | "+{![+|ˇ|¦|°|‹]}{[o]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[c]}+{![+|ˇ|¦|°|‹]}ˇ$" | "{[c]}+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ó|ą|ę]}{![ˇ]*}ˇ$" | "{[k|l|r|z]}+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$";
        // s+u → s+ie: 485 words (achilles, zeus, adonis, sokrates), 23 forms wrong.
        law4: "s+u" => "s+ie";
        // t+i → +ci: 222 words (malta, alberta, stuttgart, basilicata), 0 forms wrong.
        law5: "t+i" => "+ci";
        // d+i → d+zi: 293 words (edward, rwanda, uganda, svalbard), 0 forms wrong.
        law6: "d+i" => "d+zi";
        // k+y → k+i: 214 words (lusaka, polska, alaska, nebraska), 0 forms wrong.
        law7: "k+y" => "k+i";
        // k+zi → +c: 146 words (lusaka, polska, alaska, nebraska), 0 forms wrong.
        law8: "k+zi" => "+c";
        // ó → o after [b|g|h|i|j|k|m|n|p|r|t|w|z|ł] in alternating stems (ˇ), before +.., d+.., [g|j|l|w|z|ż]+., r+., rz+., t+[a|e|i|o|u|y|ó|ą|ę]: 234 words (kraków, kijów, rzeszów, tarnów), 18 forms wrong.
        law9: "ó" => "o¦" / "{[b|g|h|i|j|k|m|n|p|r|t|w|z|ł]}" _ "+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[d]}+{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[g|j|l|w|z|ż]}+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[r]}+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[r]}{[z]}+{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[t]}+{[a|e|i|o|u|y|ó|ą|ę]}{![ˇ]*}ˇ$";
        // ł+i → +l: 239 words (bogumiła, reguła, siła, domagała), 0 forms wrong.
        law10: "ł+i" => "+l";
        // [g|l]+y → +i: 305 words (kinga, malaga, praga, olga), 0 forms wrong.
        law11: "{x:[g|l]}+y" => "{x}+i";
        // g+z → +dz: 68 words (kinga, olga, helga, wołga), 0 forms wrong.
        law12: "g+z" => "+dz";
        // ł+u → +le: 177 words (michał, rafał, kozioł, musiał), 2 forms wrong.
        law13: "ł+u" => "+le";
        // n+ca → +ńca: 152 words (chowaniec, marciniec, szymaniec, wawrzyniec), 0 forms wrong.
        law14: "n+ca" => "+ńca";
        // n+co → +ńco: 152 words (chowaniec, marciniec, szymaniec, wawrzyniec), 0 forms wrong.
        law15: "n+co" => "+ńco";
        // n+có → +ńcó: 152 words (chowaniec, marciniec, szymaniec, wawrzyniec), 0 forms wrong.
        law16: "n+có" => "+ńcó";
        // l+ie → l+i: 116 words (angola, kampala, uppsala, lula), 0 forms wrong.
        law17: "l+ie" => "l+i";
        // ch+i → +sz: 84 words (macha, halacha, pascha, sacha), 0 forms wrong.
        law18: "ch+i" => "+sz";
        // [i|u|e]+ie → +: 7 words (landau, lange, radtke, bethke), 0 forms wrong.
        law19: "{x:[i|u|e]}+ie" => "{x}+";
        // [b|un|p]+u → +ie: 143 words (jakub, grab, hiob, deneb), 6 forms wrong.
        law20: "{x:[b|un|p]}+u" => "{x}+ie";
        // ic+ze → ic+y: 44 words (spica, podgorica, legnica, pilica), 0 forms wrong.
        law21: "ic+ze" => "ic+y";
        // s+ci → +ści: 28 words (ernest, august, augusta, drost), 2 forms wrong.
        law22: "s+ci" => "+ści";
        // ag+ie → a+dze: 38 words (malaga, praga, aga, waga), 2 forms wrong.
        law23: "ag+ie" => "a+dze";
        // ęg+ie → ę+dze: 38 words (dołęga, wałęga, potęga, wilczęga), 2 forms wrong.
        law24: "ęg+ie" => "ę+dze";
        // ej+i → e+i: 4 words (freja, adygeja, chaldeja, amalteja), 0 forms wrong.
        law25: "ej+i" => "e+i";
        // cz+ie → cz+u: 15 words (kopacz, wrzeszcz, chocz, pecz), 0 forms wrong.
        law26: "cz+ie" => "cz+u";
        // zn+ie → +źnie: 22 words (jaworzno, drezno, gniezno, wileńszczyzna), 1 form wrong.
        law27: "zn+ie" => "+źnie";
        // wk+ie → w+ce: 20 words (antonówka, marchewka, śliwka, kawka), 1 form wrong.
        law28: "wk+ie" => "w+ce";
        // łk+ie → ł+ce: 21 words (jaskółka, gorzałka, żyłka, nawałka), 2 forms wrong.
        law29: "łk+ie" => "ł+ce";
        // sz+ie → sz+u: 6 words (bangladesz, kalisz, pisz, marrakesz), 0 forms wrong.
        law30: "sz+ie" => "sz+u";
        // yg+ie → y+dze: 19 words (ryga, łodyga, wojdyga, fotyga), 1 form wrong.
        law31: "yg+ie" => "y+dze";
        // sz+i → sz+y: 10 words (karkonosze, kulesza, olsza, malesza), 0 forms wrong.
        law32: "sz+i" => "sz+y";
        // ug+ie → u+dze after a vowel earlier in the stem: 13 words (kaluga, cecuga, feruga, łazuga), 1 form wrong.
        law33: "ug+ie" => "u+dze" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // jk+ie → j+ce: 12 words (jamajka, cyrenajka, majka, sojka), 1 form wrong.
        law34: "jk+ie" => "j+ce";
        // ym+u → ym+ie after a vowel earlier in the stem: 9 words (korzym, borzym, kurzdym, nieoczym), 0 forms wrong.
        law35: "ym+u" => "ym+ie" / "{[a|e|i|o|u|y|ó|ą|ę]}{![a|e|i|o|u|y|ó|ą|ę]*}" _ "";
        // zi+i → zi+: 11 words (madzia, rędzia, kuzia, kędzia), 0 forms wrong.
        law36: "zi+i" => "zi+";
        // pk+ie → p+ce: 12 words (konopka, lipka, skorupka, rzepka), 0 forms wrong.
        law37: "pk+ie" => "p+ce";
        // ód+a → +oda: 11 words (zaród, mrzygłód, pogłód, wrzód), 1 form wrong.
        law38: "ód+a" => "+oda";
        // ż+ze → ż+y: 11 words (kambodża, powierża, dzieża, giża), 0 forms wrong.
        law39: "ż+ze" => "ż+y";
        // im+u → im+ie: 8 words (trochim, tuzim, radzim, szulim), 0 forms wrong.
        law40: "im+u" => "im+ie";
        // rz+ie → rz+u: 4 words (zgierz, wieprz, sandomierz, żytomierz), 0 forms wrong.
        law41: "rz+ie" => "rz+u";
        // rz+i → rz+y: 7 words (zorza, powierza, kurza, burza), 0 forms wrong.
        law42: "rz+i" => "rz+y";
        // uz+u → uz+ie: 7 words (francuz, warmuz, guz, łabuz), 0 forms wrong.
        law43: "uz+u" => "uz+ie";
        // zd+z → +źdz: 7 words (drozd, guzda, zagozda, gorazd), 0 forms wrong.
        law44: "zd+z" => "+źdz";
        // zg+ie → z+dze: 7 words (plizga, drzazga, drzyzga, miozga), 0 forms wrong.
        law45: "zg+ie" => "z+dze";
        // ąd+u → ąd+zie: 7 words (błąd, trąd, wielbłąd, myszogląd), 0 forms wrong.
        law46: "ąd+u" => "ąd+zie";
        // [nn|oz]+u → +ie: 11 words (wassermann, seemann, hoffmann, bachmann), 0 forms wrong.
        law47: "{x:[nn|oz]}+u" => "{x}+ie";
        // s+l → +śl: 9 words (wisła, namysło, wcisło, cisło), 0 forms wrong.
        law48: "s+l" => "+śl";
        // yc+ze → yc+y: 6 words (gorczyca, wawryca, łaszyca, kurzyca), 0 forms wrong.
        law49: "yc+ze" => "yc+y";
        // id+u → id+zie: 5 words (dawid, światowid, norwid, kupido), 0 forms wrong.
        law50: "id+u" => "id+zie";
        // yz+u → yz+ie: 5 words (hyz, wygryz, gryz, gmyz), 0 forms wrong.
        law51: "yz+u" => "yz+ie";
        // g+ie → +dze after [l|ł|ż]: 6 words (olga, helga, wołga, wyżga), 0 forms wrong.
        law52: "g+ie" => "+dze" / "{[l|ł|ż]}" _ "";
    }
};
