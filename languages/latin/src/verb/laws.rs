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
        // ēs+s → +u: 100 words (crūdēscō, vigēscō, cānēscō, dulcēscō), 0 forms wrong.
        law0: "ēs+s" => "+u";
        // d+t → +s: 65 words (ōdī, lūdō, rādō, ēlūdō), 31 forms wrong.
        law1: "d+t" => "+s";
        // d+um → +sum: 15 words (comprēndō, prēndō, reprēndō, apprēndō), 0 forms wrong.
        law2: "d+um" => "+sum";
        // e → ē after [c|h|l|p|t|v] in alternating stems (ˇ), before +[c|x], g+.r[a|u|ā|ī|ō], g+.ri[m|n|t], g+.s., n+[e|s|ē], n+i[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].: 45 words (comprehendō, neglegō, tegō, dēpendō), 1 form wrong.
        law3: "e" => "ē¦" / "{[c|h|l|p|t|v]}" _ "+{[c|x]}{![ˇ]*}ˇ$" | "{[g]}+{![+|ˇ|¦|°|‹]}{[r]}{[a|u|ā|ī|ō]}{![ˇ]*}ˇ$" | "{[g]}+{![+|ˇ|¦|°|‹]}{[r]}{[i]}{[m|n|t]}{![ˇ]*}ˇ$" | "{[g]}+{![+|ˇ|¦|°|‹]}{[s]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[n]}+{[e|s|ē]}{![ˇ]*}ˇ$" | "{[n]}+{[i]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$";
        // d+s → +s: 62 words (lūdō, vādō, rādō, ēlūdō), 10 forms wrong.
        law4: "d+s" => "+s";
        // c+s → +x: 6 words (speciō, amplector, complector, circumplector), 0 forms wrong.
        law5: "c+s" => "+x";
        // ūc+u → ū+x: 18 words (lūceō, allūceō, collūceō, dīlūceō), 0 forms wrong.
        law6: "ūc+u" => "ū+x";
        // b+t → +pt: 30 words (prōscrībō, nūbō, scrībō, dēscrībō), 0 forms wrong.
        law7: "b+t" => "+pt";
        // g+t → +s: 21 words (mergō, dēmergō, immergō, ēmergō), 0 forms wrong.
        law8: "g+t" => "+s";
        // g+s → +s: 24 words (mergō, dēmergō, immergō, ēmergō), 0 forms wrong.
        law9: "g+s" => "+s";
        // g+x → +x: 6 words (sūgō, discingō, succingō, ningō), 0 forms wrong.
        law10: "g+x" => "+x";
        // lg+u → l+s: 17 words (fulgeō, algeō, mulgeō, affulgeō), 2 forms wrong.
        law11: "lg+u" => "l+s";
        // rr+s → rr+: 17 words (verrō, concurrō, recurrō, succurrō), 0 forms wrong.
        law12: "rr+s" => "rr+";
        // rr+t → r+s: 17 words (verrō, concurrō, recurrō, succurrō), 0 forms wrong.
        law13: "rr+t" => "r+s";
        // ec+i → ec+ after a vowel earlier in the stem: 12 words (dissecō, intersecō, resecō, persecō), 0 forms wrong.
        law14: "ec+i" => "ec+" / "{[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]*}" _ "";
        // m+s → m+ps: 14 words (prōmō, dēmō, sūmō, cōnsūmō), 0 forms wrong.
        law15: "m+s" => "m+ps";
        // m+tū → m+ptū: 14 words (prōmō, dēmō, sūmō, cōnsūmō), 0 forms wrong.
        law16: "m+tū" => "m+ptū";
        // ru+s → ru+: 14 words (ruō, congruō, prōruō, surruō), 0 forms wrong.
        law17: "ru+s" => "ru+";
        // rc+īv → r+s: 11 words (farciō, effarciō, sarciō, referciō), 0 forms wrong.
        law18: "rc+īv" => "r+s";
        // [d|x|b|t|s|n]+ēc → +āc: 5 words (adigō, redigō, prōdigō, attigō), 0 forms wrong.
        law19: "{x:[d|x|b|t|s|n]}+ēc" => "{x}+āc";
        // g+c → +c: 6 words (tāgō, sūgō, tragō, discingō), 0 forms wrong.
        law20: "g+c" => "+c";
        // ūr+s → +uss: 11 words (ūrō, combūrō, deūrō, exūrō), 0 forms wrong.
        law21: "ūr+s" => "+uss";
        // ūr+t → +ust: 11 words (ūrō, combūrō, deūrō, exūrō), 0 forms wrong.
        law22: "ūr+t" => "+ust";
        // id+u → +ēd: 10 words (resideō, assideō, īnsideō, obsideō), 4 forms wrong.
        law23: "id+u" => "+ēd";
        // b+id → b+: 8 words (bibō, lambō, adbibō, ēbibō), 0 forms wrong.
        law24: "b+id" => "b+";
        // ex+s → ex+u: 8 words (texō, attexō, intexō, retexō), 0 forms wrong.
        law25: "ex+s" => "ex+u";
        // uī+ss → uī+sīv: 8 words (requīrō, inquīrō, conquīrō, exquīrō), 0 forms wrong.
        law26: "uī+ss" => "uī+sīv";
        // uī+st → uī+sīt: 8 words (requīrō, inquīrō, conquīrō, exquīrō), 0 forms wrong.
        law27: "uī+st" => "uī+sīt";
        // ēt+it → ē+ns: 8 words (admētior, dīmētior, remētior, commētior), 3 forms wrong.
        law28: "ēt+it" => "ē+ns";
        // oc+it → oc+t after a vowel earlier in the stem: 6 words (addoceō, condoceō, dēdoceō, ēdoceō), 9 forms wrong.
        law29: "oc+it" => "oc+t" / "{[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]*}" _ "";
        // v+es → v+ī: 7 words (videō, invideō, revideō, prōvideō), 0 forms wrong.
        law30: "v+es" => "v+ī";
        // an+s → +āns: 6 words (scandō, prandeō, oppandō, superscandō), 0 forms wrong.
        law31: "an+s" => "+āns";
        // t+ēg → t+ig: 5 words (attingō, contingō, adtingō, obtingō), 0 forms wrong.
        law32: "t+ēg" => "t+ig";
        // v+ēd → v+īd: 6 words (videō, invideō, revideō, prōvideō), 0 forms wrong.
        law33: "v+ēd" => "v+īd";
        // l+āc → l+ēc: 5 words (colligō, ēligō, sēligō, dēligō), 0 forms wrong.
        law34: "l+āc" => "l+ēc";
        // ol+t → +ult: 5 words (colō, recolō, excolō, circumcolō), 0 forms wrong.
        law35: "ol+t" => "+ult";
        // ss+t → ss+īt: 5 words (arcessō, lacessō, capessō, facessō), 0 forms wrong.
        law36: "ss+t" => "ss+īt";
        // d+ēx → d+ēg: 4 words (adigō, redigō, prōdigō, trānsadigō), 0 forms wrong.
        law37: "d+ēx" => "d+ēg";
        // ns+t → ns+: 4 words (recēnseō, cēnseō, accēnseō, percēnseō), 0 forms wrong.
        law38: "ns+t" => "ns+";
        // pā+t → pā+st: 4 words (pāscō, pāscor, dēpāscō, repāscō), 0 forms wrong.
        law39: "pā+t" => "pā+st";
        // t+ūd → t+ud: 4 words (obtundō, pertundō, contundō, extundō), 0 forms wrong.
        law40: "t+ūd" => "t+ud";
        // īs+t → īs+: 4 words (revīsō, vīsō, invīsō, intervīsō), 0 forms wrong.
        law41: "īs+t" => "īs+";
    }
};
