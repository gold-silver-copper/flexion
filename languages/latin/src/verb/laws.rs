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
        law2 = [("er", "b") => "er", ("er", "i") => "er", ("er", "l") => "er", ("er", "n") => "er", ("er", "p") => "er", ("er", "r") => "er", ("er", "s") => "¦", ("er", "t") => "er", ("u", "b") => "ū¦", ("u", "i") => "ū¦", ("u", "l") => "ū¦", ("u", "n") => "ū¦", ("u", "p") => "ū¦", ("u", "r") => "ū¦", ("u", "s") => "ū¦", ("u", "t") => "ū¦"];
        law6 = [("n", "f") => "n", ("n", "i") => "¦", ("n", "n") => "n", ("n", "r") => "n", ("n", "s") => "n", ("n", "t") => "n", ("um", "f") => "um", ("um", "i") => "um", ("um", "n") => "um", ("um", "r") => "ū¦", ("um", "s") => "um", ("um", "t") => "um", ("un", "f") => "ū¦", ("un", "i") => "un", ("un", "n") => "un", ("un", "r") => "un", ("un", "s") => "un", ("un", "t") => "ū¦", ("ī", "f") => "ī", ("ī", "i") => "ī", ("ī", "n") => "ī", ("ī", "r") => "ī", ("ī", "s") => "ē¦", ("ī", "t") => "ī", ("ō", "f") => "ō", ("ō", "i") => "ō", ("ō", "n") => "i¦", ("ō", "r") => "ō", ("ō", "s") => "ō", ("ō", "t") => "ō"];
    }
    rules {
        // ēs+s → +u: 109 words (crūdēscō, vigēscō, cānēscō, senēscō), 0 forms wrong.
        law0: "ēs+s" => "+u";
        // d+t → +s: 73 words (ōdī, lūdō, rādō, ēlūdō), 31 forms wrong.
        law1: "d+t" => "+s";
        // u → ū after [b|i|l|n|p|r|s|t]; er → ∅ after s in alternating stems (ˇ), before +.[e|i|u|ē|ī|ū], +.tu[m|s], +.t[ī|ū], .+[c|s|x]: 41 words (nuō, minuō, innuō, annuō), 0 forms wrong.
        law2: "{x:[er|u]}" => "{x|law2[l]}" / "{l:[b|i|l|n|p|r|s|t]}" _ "+{![+|ˇ|¦|°|‹]}{[e|i|u|ē|ī|ū]}{![ˇ]*}ˇ$" | "+{![+|ˇ|¦|°|‹]}{[t]}{[u]}{[m|s]}{![ˇ]*}ˇ$" | "+{![+|ˇ|¦|°|‹]}{[t]}{[ī|ū]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹]}+{[c|s|x]}{![ˇ]*}ˇ$";
        // d+um → +sum: 15 words (comprēndō, prēndō, reprēndō, apprēndō), 0 forms wrong.
        law3: "d+um" => "+sum";
        // e → ē after [c|h|l|p|t|v] in alternating stems (ˇ), before +[c|x], g+.r[a|u|ā|ī|ō], g+.ri[m|n|t], g+.s., n+[e|s|ē], n+i[^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ].: 50 words (comprehendō, neglegō, tegō, dēpendō), 1 form wrong.
        law4: "e" => "ē¦" / "{[c|h|l|p|t|v]}" _ "+{[c|x]}{![ˇ]*}ˇ$" | "{[g]}+{![+|ˇ|¦|°|‹]}{[r]}{[a|u|ā|ī|ō]}{![ˇ]*}ˇ$" | "{[g]}+{![+|ˇ|¦|°|‹]}{[r]}{[i]}{[m|n|t]}{![ˇ]*}ˇ$" | "{[g]}+{![+|ˇ|¦|°|‹]}{[s]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{[n]}+{[e|s|ē]}{![ˇ]*}ˇ$" | "{[n]}+{[i]}{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$";
        // d+s → +s: 69 words (lūdō, vādō, rādō, ēlūdō), 10 forms wrong.
        law5: "d+s" => "+s";
        // n → ∅ after i; un → ū after [f|t]; um → ū after r; ō → i after n; ī → ē after s in alternating stems (ˇ), before +[c|t], +d.r[a|u|ā|ī|ō], +d.ri[m|n|t], +d.s., +e.[a|ā|ī], +e.i.., +i..[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.r[a|u|ā|ī|ō], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.ri[m|n|t], [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.s., [^a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]+.[u|ī|ū]: 30 words (conōscō, dēsinō, cōnfingō, effingō), 0 forms wrong.
        law6: "{x:[n|um|un|ī|ō]}" => "{x|law6[l]}" / "{l:[f|i|n|r|s|t]}" _ "+{[c|t]}{![ˇ]*}ˇ$" | "+{[d]}{![+|ˇ|¦|°|‹]}{[r]}{[a|u|ā|ī|ō]}{![ˇ]*}ˇ$" | "+{[d]}{![+|ˇ|¦|°|‹]}{[r]}{[i]}{[m|n|t]}{![ˇ]*}ˇ$" | "+{[d]}{![+|ˇ|¦|°|‹]}{[s]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "+{[e]}{![+|ˇ|¦|°|‹]}{[a|ā|ī]}{![ˇ]*}ˇ$" | "+{[e]}{![+|ˇ|¦|°|‹]}{[i]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "+{[i]}{![+|ˇ|¦|°|‹]}{![+|ˇ|¦|°|‹]}{[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}+{![+|ˇ|¦|°|‹]}{[r]}{[a|u|ā|ī|ō]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}+{![+|ˇ|¦|°|‹]}{[r]}{[i]}{[m|n|t]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}+{![+|ˇ|¦|°|‹]}{[s]}{![+|ˇ|¦|°|‹]}{![ˇ]*}ˇ$" | "{![+|ˇ|¦|°|‹|a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}+{![+|ˇ|¦|°|‹]}{[u|ī|ū]}{![ˇ]*}ˇ$";
        // sc+s → +v: 50 words (nōscō, crēscō, dēcrēscō, accrēscō), 0 forms wrong.
        law7: "sc+s" => "+v";
        // c+s → +x: 6 words (speciō, amplector, complector, circumplector), 0 forms wrong.
        law8: "c+s" => "+x";
        // ūc+u → ū+x: 20 words (lūceō, allūceō, collūceō, dīlūceō), 0 forms wrong.
        law9: "ūc+u" => "ū+x";
        // b+t → +pt: 30 words (prōscrībō, nūbō, scrībō, dēscrībō), 0 forms wrong.
        law10: "b+t" => "+pt";
        // sc+t → +t: 37 words (nōscō, crēscō, dēcrēscō, accrēscō), 0 forms wrong.
        law11: "sc+t" => "+t";
        // g+x → +x: 4 words (sūgō, discingō, succingō, exsūgō), 0 forms wrong.
        law12: "g+x" => "+x";
        // lg+u → l+s: 18 words (fulgeō, algeō, mulgeō, affulgeō), 0 forms wrong.
        law13: "lg+u" => "l+s";
        // rr+s → rr+: 17 words (verrō, concurrō, recurrō, succurrō), 0 forms wrong.
        law14: "rr+s" => "rr+";
        // rr+t → r+s: 17 words (verrō, concurrō, recurrō, succurrō), 0 forms wrong.
        law15: "rr+t" => "r+s";
        // ec+i → ec+ after a vowel earlier in the stem: 13 words (bisecō, dissecō, intersecō, resecō), 0 forms wrong.
        law16: "ec+i" => "ec+" / "{[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]*}" _ "";
        // m+s → m+ps: 14 words (prōmō, sūmō, cōmō, cōnsūmō), 0 forms wrong.
        law17: "m+s" => "m+ps";
        // m+tū → m+ptū: 14 words (prōmō, sūmō, cōmō, cōnsūmō), 0 forms wrong.
        law18: "m+tū" => "m+ptū";
        // ru+s → ru+: 14 words (ruō, congruō, gruō, prōruō), 0 forms wrong.
        law19: "ru+s" => "ru+";
        // fī+ct → fī+x after a vowel earlier in the stem: 12 words (praefīgō, īnfīgō, cōnfīgō, dēfīgō), 0 forms wrong.
        law20: "fī+ct" => "fī+x" / "{[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]*}" _ "";
        // g+c → +c: 6 words (tāgō, sūgō, tragō, discingō), 0 forms wrong.
        law21: "g+c" => "+c";
        // [d|x|b|t|s|n]+ēc → +āc: 5 words (adigō, redigō, prōdigō, attigō), 0 forms wrong.
        law22: "{x:[d|x|b|t|s|n]}+ēc" => "{x}+āc";
        // ūr+s → +uss: 11 words (ūrō, combūrō, deūrō, exūrō), 0 forms wrong.
        law23: "ūr+s" => "+uss";
        // ūr+t → +ust: 11 words (ūrō, combūrō, deūrō, exūrō), 0 forms wrong.
        law24: "ūr+t" => "+ust";
        // ex+s → ex+u: 10 words (texō, attexō, contexō, intexō), 0 forms wrong.
        law25: "ex+s" => "ex+u";
        // ūm+t → ūm+pt: 10 words (sūmō, cōnsūmō, resūmō, assūmō), 0 forms wrong.
        law26: "ūm+t" => "ūm+pt";
        // i+su → +īsu: 7 words (videō, invideō, revideō, prōvideō), 0 forms wrong.
        law27: "i+su" => "+īsu";
        // i+sī → +īsī: 7 words (videō, invideō, revideō, prōvideō), 0 forms wrong.
        law28: "i+sī" => "+īsī";
        // i+sū → +īsū: 7 words (videō, invideō, revideō, prōvideō), 0 forms wrong.
        law29: "i+sū" => "+īsū";
        // b+id → b+: 8 words (bibō, lambō, adbibō, ēbibō), 0 forms wrong.
        law30: "b+id" => "b+";
        // oc+it → oc+t after a vowel earlier in the stem: 7 words (addoceō, condoceō, dēdoceō, ēdoceō), 9 forms wrong.
        law31: "oc+it" => "oc+t" / "{[a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]}{![a|e|i|o|u|y|ā|ē|ī|ō|ū|ȳ]*}" _ "";
        // ēt+it → ē+ns: 8 words (admētior, dīmētior, remētior, commētior), 3 forms wrong.
        law32: "ēt+it" => "ē+ns";
        // īr+s → ī+sīv: 8 words (requīrō, inquīrō, conquīrō, exquīrō), 0 forms wrong.
        law33: "īr+s" => "ī+sīv";
        // īr+t → ī+sīt: 8 words (requīrō, inquīrō, conquīrō, exquīrō), 0 forms wrong.
        law34: "īr+t" => "ī+sīt";
        // qu+c → +c: 7 words (coquō, concoquō, discoquō, excoquō), 0 forms wrong.
        law35: "qu+c" => "+c";
        // qu+x → +x: 7 words (coquō, concoquō, discoquō, excoquō), 0 forms wrong.
        law36: "qu+x" => "+x";
        // an+s → +āns: 6 words (scandō, prandeō, oppandō, superscandō), 0 forms wrong.
        law37: "an+s" => "+āns";
        // t+ēg → t+ig: 5 words (attingō, contingō, adtingō, obtingō), 0 forms wrong.
        law38: "t+ēg" => "t+ig";
        // v+ēd → v+īd: 6 words (videō, invideō, revideō, prōvideō), 0 forms wrong.
        law39: "v+ēd" => "v+īd";
        // ol+t → +ult: 5 words (colō, recolō, excolō, circumcolō), 0 forms wrong.
        law40: "ol+t" => "+ult";
        // ss+t → ss+īt: 5 words (arcessō, lacessō, capessō, facessō), 0 forms wrong.
        law41: "ss+t" => "ss+īt";
        // [d|ēl]+ēx → +ēg: 8 words (adigō, redigō, prōdigō, trānsadigō), 0 forms wrong.
        law42: "{x:[d|ēl]}+ēx" => "{x}+ēg";
        // pā+t → pā+st: 4 words (pāscō, pāscor, dēpāscō, repāscō), 0 forms wrong.
        law43: "pā+t" => "pā+st";
        // t+ūd → t+ud: 4 words (obtundō, pertundō, contundō, extundō), 0 forms wrong.
        law44: "t+ūd" => "t+ud";
        // īs+t → īs+: 4 words (revīsō, vīsō, invīsō, intervīsō), 0 forms wrong.
        law45: "īs+t" => "īs+";
        // ōm+t → ōm+pt: 4 words (prōmō, cōmō, exprōmō, dēprōmō), 0 forms wrong.
        law46: "ōm+t" => "ōm+pt";
    }
};
