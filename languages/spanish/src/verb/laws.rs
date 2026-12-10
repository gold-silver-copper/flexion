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
        // ic+e → i+que: 315 words (ubicar, justificar, indicar, modificar), 0 forms wrong.
        law0: "ic+e" => "i+que";
        // ic+é → i+qué: 315 words (ubicar, justificar, indicar, modificar), 0 forms wrong.
        law1: "ic+é" => "i+qué";
        // g+e → g+ue: 344 words (llegar, delegar, fatigar, cabalgar), 4 forms wrong.
        law2: "g+e" => "g+ue";
        // g+é → g+ué: 344 words (llegar, delegar, fatigar, cabalgar), 0 forms wrong.
        law3: "g+é" => "g+ué";
        // o → ue after [c|d|f|l|m|p|r|s|t|v] in alternating stems (ˇ), before +.a$, +.a[n|s]$, +.o, b+[a|e|i|o|u|í|ü]$, b+[a|e|i|o|u|í|ü][n|s]$, b.+[a|e|i|o|u|í|ü]$, b.+[a|e|i|o|u|í|ü][n|s]$, [d|ñ]+[a|e|i|o|u|í|ü]$, l+a$, l+a[n|s]$, l+e$, l+e[n|s], l+o, l.+e$, l.+e.$, n+[a|e|i|o|u|í|ü]$, n+[a|e|i|o|u|í|ü][n|s]$, nt+[a|e|i|o|u|í|ü]$, nt+[a|e|i|o|u|í|ü][n|s]$, r+e.$, r+z[a|e|i|o|u|í|ü]$, r+z[a|e|i|o|u|í|ü][n|s]$, rd+a$, rd+a[n|s]$, rd+e$, rd+e[n|s], rd+o, rm+[a|e], rn+[a|e|i|o|u|í|ü]$, rn+[a|e|i|o|u|í|ü][n|s]$, s+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü][n|s]$, v+a$, v+a.$, v+e$: 65 words (sonar, volar, llover, doler), 2 forms wrong.
        law4: "o" => "ue¦" / "{[c|d|f|l|m|p|r|s|t|v]}" _ "+{![+|ˇ|¦|°|‹]}{[a]}ˇ$" | "+{![+|ˇ|¦|°|‹]}{[a]}{[n|s]}ˇ$" | "+{![+|ˇ|¦|°|‹]}{[o]}{![ˇ]*}ˇ$" | "{[b]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[b]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[b]}{![+|ˇ|¦|°|‹]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[b]}{![+|ˇ|¦|°|‹]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[d|ñ]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[l]}+{[a]}ˇ$" | "{[l]}+{[a]}{[n|s]}ˇ$" | "{[l]}+{[e]}ˇ$" | "{[l]}+{[e]}{[n|s]}{![ˇ]*}ˇ$" | "{[l]}+{[o]}{![ˇ]*}ˇ$" | "{[l]}{![+|ˇ|¦|°|‹]}+{[e]}ˇ$" | "{[l]}{![+|ˇ|¦|°|‹]}+{[e]}{![+|ˇ|¦|°|‹]}ˇ$" | "{[n]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[n]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[n]}{[t]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[n]}{[t]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[r]}+{[e]}{![+|ˇ|¦|°|‹]}ˇ$" | "{[r]}+{[z]}{[a|e|i|o|u|í|ü]}ˇ$" | "{[r]}+{[z]}{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[r]}{[d]}+{[a]}ˇ$" | "{[r]}{[d]}+{[a]}{[n|s]}ˇ$" | "{[r]}{[d]}+{[e]}ˇ$" | "{[r]}{[d]}+{[e]}{[n|s]}{![ˇ]*}ˇ$" | "{[r]}{[d]}+{[o]}{![ˇ]*}ˇ$" | "{[r]}{[m]}+{[a|e]}{![ˇ]*}ˇ$" | "{[r]}{[n]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[r]}{[n]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[s]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[s]}{[t]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[s]}{[t]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[v]}+{[a]}ˇ$" | "{[v]}+{[a]}{![+|ˇ|¦|°|‹]}ˇ$" | "{[v]}+{[e]}ˇ$";
        // nc+e → n+que: 82 words (roncar, ahincar, hincar, brincar), 4 forms wrong.
        law5: "nc+e" => "n+que";
        // nc+é → n+qué: 82 words (roncar, ahincar, hincar, brincar), 0 forms wrong.
        law6: "nc+é" => "n+qué";
        // [b|ñ|l]+ya → +a: 37 words (bullir, plañir, mullir, muñir), 0 forms wrong.
        law7: "{x:[b|ñ|l]}+ya" => "{x}+a";
        // [b|ñ|l]+yá → +á: 37 words (bullir, plañir, mullir, muñir), 0 forms wrong.
        law8: "{x:[b|ñ|l]}+yá" => "{x}+á";
        // rc+e → r+que: 54 words (embarcar, marcar, acercar, recercar), 0 forms wrong.
        law9: "rc+e" => "r+que";
        // rc+é → r+qué: 54 words (embarcar, marcar, acercar, recercar), 0 forms wrong.
        law10: "rc+é" => "r+qué";
        // [ñ|l|y|i]+yé → +é: 37 words (bullir, plañir, mullir, muñir), 0 forms wrong.
        law11: "{x:[ñ|l|y|i]}+yé" => "{x}+é";
        // uc+é → u+qué: 36 words (educar, caducar, machucar, acurrucar), 0 forms wrong.
        law12: "uc+é" => "u+qué";
        // gu+e → g+üe: 33 words (averiguar, menguar, aguar, apaciguar), 4 forms wrong.
        law13: "gu+e" => "g+üe";
        // gu+é → g+üé: 33 words (averiguar, menguar, aguar, apaciguar), 0 forms wrong.
        law14: "gu+é" => "g+üé";
        // zd+ → +d: 31 words (tender, perder, encender, defender), 0 forms wrong.
        law15: "zd+" => "+d";
        // [ñ|l]+y → +: 38 words (atañer, plañir, muñir, fuñir), 0 forms wrong.
        law16: "{x:[ñ|l]}+y" => "{x}+";
        // lc+e → l+que: 21 words (calcar, revolcar, volcar, remolcar), 0 forms wrong.
        law17: "lc+e" => "l+que";
        // lc+é → l+qué: 21 words (calcar, revolcar, volcar, remolcar), 0 forms wrong.
        law18: "lc+é" => "l+qué";
        // zc+e → z+que: 7 words (pellizcar, pizcar, bizcar, peñizcar), 0 forms wrong.
        law19: "zc+e" => "z+que";
        // zc+é → z+qué: 7 words (pellizcar, pizcar, bizcar, peñizcar), 0 forms wrong.
        law20: "zc+é" => "z+qué";
        // zt+ → +t: 6 words (verter, entrometerse, entremeterse, cometerse), 0 forms wrong.
        law21: "zt+" => "+t";
        // eg+ue → +iegue before ˇ: 21 words (negar, renegar, fregar, regar), 0 forms wrong.
        law22: "eg+ue" => "+iegue" / "" _ "{[ˇ]}";
    }
};
