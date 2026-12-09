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
        // g+e → g+ue: 258 words (llegar, delegar, fatigar, cabalgar), 24 forms wrong.
        law0: "g+e" => "g+ue";
        // g+é → g+ué: 257 words (llegar, delegar, fatigar, cabalgar), 2 forms wrong.
        law1: "g+é" => "g+ué";
        // ic+e → i+que: 246 words (ubicar, justificar, indicar, identificar), 0 forms wrong.
        law2: "ic+e" => "i+que";
        // ic+é → i+qué: 246 words (ubicar, justificar, indicar, identificar), 0 forms wrong.
        law3: "ic+é" => "i+qué";
        // o → ue after [c|d|f|l|m|p|r|s|v] in alternating stems (ˇ), before +.a$, +.a[n|s]$, +.o, b+[a|e|i|o|u|í|ü]$, b+[a|e|i|o|u|í|ü][n|s]$, b.+[a|e|i|o|u|í|ü]$, b.+[a|e|i|o|u|í|ü][n|s]$, [d|ñ]+[a|e|i|o|u|í|ü]$, l+a$, l+a[n|s]$, l+e$, l+e[n|s], l+o, l.+e$, l.+e.$, n+[a|e|i|o|u|í|ü]$, n+[a|e|i|o|u|í|ü][n|s]$, nt+[a|e|i|o|u|í|ü]$, nt+[a|e|i|o|u|í|ü][n|s]$, r+[a|e|i|o|u|í|ü]$, r.+a$, r.+a[n|s]$, r.+e$, r.+e[n|s], r.+o, s+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü]$, st+[a|e|i|o|u|í|ü][n|s]$, v+a$, v+a.$, v+e$: 61 words (sonar, volar, llover, doler), 18 forms wrong.
        law4: "o" => "ue¦" / "{[c|d|f|l|m|p|r|s|v]}" _ "+{![+|ˇ|¦|°|‹]}{[a]}ˇ$" | "+{![+|ˇ|¦|°|‹]}{[a]}{[n|s]}ˇ$" | "+{![+|ˇ|¦|°|‹]}{[o]}{![ˇ]*}ˇ$" | "{[b]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[b]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[b]}{![+|ˇ|¦|°|‹]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[b]}{![+|ˇ|¦|°|‹]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[d|ñ]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[l]}+{[a]}ˇ$" | "{[l]}+{[a]}{[n|s]}ˇ$" | "{[l]}+{[e]}ˇ$" | "{[l]}+{[e]}{[n|s]}{![ˇ]*}ˇ$" | "{[l]}+{[o]}{![ˇ]*}ˇ$" | "{[l]}{![+|ˇ|¦|°|‹]}+{[e]}ˇ$" | "{[l]}{![+|ˇ|¦|°|‹]}+{[e]}{![+|ˇ|¦|°|‹]}ˇ$" | "{[n]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[n]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[n]}{[t]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[n]}{[t]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[r]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[r]}{![+|ˇ|¦|°|‹]}+{[a]}ˇ$" | "{[r]}{![+|ˇ|¦|°|‹]}+{[a]}{[n|s]}ˇ$" | "{[r]}{![+|ˇ|¦|°|‹]}+{[e]}ˇ$" | "{[r]}{![+|ˇ|¦|°|‹]}+{[e]}{[n|s]}{![ˇ]*}ˇ$" | "{[r]}{![+|ˇ|¦|°|‹]}+{[o]}{![ˇ]*}ˇ$" | "{[s]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[s]}{[t]}+{[a|e|i|o|u|í|ü]}ˇ$" | "{[s]}{[t]}+{[a|e|i|o|u|í|ü]}{[n|s]}ˇ$" | "{[v]}+{[a]}ˇ$" | "{[v]}+{[a]}{![+|ˇ|¦|°|‹]}ˇ$" | "{[v]}+{[e]}ˇ$";
        // [b|l|ñ]+ya → +a: 23 words (bullir, plañir, mullir, muñir), 0 forms wrong.
        law5: "{x:[b|l|ñ]}+ya" => "{x}+a";
        // [b|l|ñ]+yá → +á: 23 words (bullir, plañir, mullir, muñir), 0 forms wrong.
        law6: "{x:[b|l|ñ]}+yá" => "{x}+á";
        // nc+e → n+que: 41 words (roncar, hincar, brincar, arrancar), 0 forms wrong.
        law7: "nc+e" => "n+que";
        // nc+é → n+qué: 42 words (roncar, ahincar, hincar, brincar), 0 forms wrong.
        law8: "nc+é" => "n+qué";
        // rc+e → r+que: 29 words (embarcar, marcar, acercar, recercar), 0 forms wrong.
        law9: "rc+e" => "r+que";
        // rc+é → r+qué: 29 words (embarcar, marcar, acercar, recercar), 0 forms wrong.
        law10: "rc+é" => "r+qué";
        // zd+ → +d: 29 words (tender, perder, encender, defender), 0 forms wrong.
        law11: "zd+" => "+d";
        // [l|ñ|y|i]+yé → +é: 23 words (bullir, plañir, mullir, muñir), 0 forms wrong.
        law12: "{x:[l|ñ|y|i]}+yé" => "{x}+é";
        // gu+e → g+üe: 23 words (averiguar, atestiguar, menguar, aguar), 0 forms wrong.
        law13: "gu+e" => "g+üe";
        // gu+é → g+üé: 23 words (averiguar, atestiguar, menguar, aguar), 0 forms wrong.
        law14: "gu+é" => "g+üé";
        // uc+é → u+qué: 23 words (educar, caducar, machucar, acurrucar), 0 forms wrong.
        law15: "uc+é" => "u+qué";
        // [l|ñ]+y → +: 24 words (bullir, mullir, zabullir, çabullir), 0 forms wrong.
        law16: "{x:[l|ñ]}+y" => "{x}+";
        // lc+e → l+que: 10 words (calcar, revolcar, volcar, remolcar), 0 forms wrong.
        law17: "lc+e" => "l+que";
        // lc+é → l+qué: 10 words (calcar, revolcar, volcar, remolcar), 0 forms wrong.
        law18: "lc+é" => "l+qué";
        // zc+e → z+que: 5 words (pellizcar, pizcar, bizcar, peñizcar), 0 forms wrong.
        law19: "zc+e" => "z+que";
        // zc+é → z+qué: 5 words (pellizcar, pizcar, bizcar, peñizcar), 0 forms wrong.
        law20: "zc+é" => "z+qué";
        // c+e → +que before [p|ˇ]: 78 words (caber, buscar, rascar, atacar), 0 forms wrong.
        law21: "c+e" => "+que" / "" _ "{[p|ˇ]}";
    }
};
