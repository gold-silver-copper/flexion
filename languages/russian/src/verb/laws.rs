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
        // [ч|ж|ш|щ]+я → +а: 486 words (учить, кончить, увеличить, закончить), 0 forms wrong.
        law0: "{x:[ч|ж|ш|щ]}+я" => "{x}+а";
        // ов+у → +у: 380 words (завибрировать, фехтовать, действовать, путешествовать), 35 forms wrong.
        law1: "ов+у" => "+у";
        // [ч|ж]+ю → +у: 361 words (учить, кончить, увеличить, закончить), 0 forms wrong.
        law2: "{x:[ч|ж]}+ю" => "{x}+у";
        // с+щ → +щ: 64 words (допустить, пропустить, крестить, чистить), 0 forms wrong.
        law3: "с+щ" => "+щ";
        // [о|е|а]+ь → +й: 46 words (беспокоить, строить, стоить, клеить), 0 forms wrong.
        law4: "{x:[о|е|а]}+ь" => "{x}+й";
        // ы+е → +ое: 39 words (открыть, изныть, помыть, закрыть), 0 forms wrong.
        law5: "ы+е" => "+ое";
        // ы+й → +ой after a vowel earlier in the stem: 32 words (открыть, изныть, помыть, закрыть), 0 forms wrong.
        law6: "ы+й" => "+ой" / "{[а|е|и|о|у|ы|э|ю|я|ё]}{![а|е|и|о|у|ы|э|ю|я|ё]*}" _ "";
        // ы+ю → +ою: 39 words (открыть, изныть, помыть, закрыть), 0 forms wrong.
        law7: "ы+ю" => "+ою";
        // [сн|сл|зн]+ь → +и: 31 words (выяснить, вытеснить, блеснить, вытиснить), 0 forms wrong.
        law8: "{x:[сн|сл|зн]}+ь" => "{x}+и";
        // о+у → о+ю: 7 words (воевать, завоевать, отвоевать, повоевать), 0 forms wrong.
        law9: "о+у" => "о+ю";
        // ян+ё → ян+е: 23 words (взглянуть, тянуть, притянуть, упомянуть), 2 forms wrong.
        law10: "ян+ё" => "ян+е";
        // [ус|ис]+ть → +ти: 27 words (допустить, пропустить, пустить, упустить), 0 forms wrong.
        law11: "{x:[ус|ис]}+ть" => "{x}+ти";
        // ре+жи → ре+жь: 18 words (резать, отрезать, урезать, нарезать), 1 form wrong.
        law12: "ре+жи" => "ре+жь";
        // [бр|тр|др]+ь → +и: 28 words (одобрить, зубрить, удобрить, тибрить), 0 forms wrong.
        law13: "{x:[бр|тр|др]}+ь" => "{x}+и";
        // ск+е → +ще: 8 words (отыскать, разыскать, обыскать, взыскать), 0 forms wrong.
        law14: "ск+е" => "+ще";
        // ск+и → +щи after a vowel earlier in the stem: 8 words (отыскать, разыскать, обыскать, взыскать), 0 forms wrong.
        law15: "ск+и" => "+щи" / "{[а|е|и|о|у|ы|э|ю|я|ё]}{![а|е|и|о|у|ы|э|ю|я|ё]*}" _ "";
        // яз+и → я+жи: 16 words (связать, привязать, обязать, завязать), 0 forms wrong.
        law16: "яз+и" => "я+жи";
        // ып+ли → ып+ь: 12 words (засыпать, насыпать, посыпать, рассыпать), 0 forms wrong.
        law17: "ып+ли" => "ып+ь";
        // ев+у → +у after a vowel earlier in the stem: 13 words (кочевать, ночевать, бушевать, переночевать), 2 forms wrong.
        law18: "ев+у" => "+у" / "{[а|е|и|о|у|ы|э|ю|я|ё]}{![а|е|и|о|у|ы|э|ю|я|ё]*}" _ "";
        // ма+жи → ма+жь: 12 words (промазать, смазать, мазать, помазать), 1 form wrong.
        law19: "ма+жи" => "ма+жь";
        // [лн|мн|гл|гр|зл|рл|дл]+ь → +и: 45 words (выполнить, заполнить, исполнить, дополнить), 0 forms wrong.
        law20: "{x:[лн|мн|гл|гр|зл|рл|дл]}+ь" => "{x}+и";
        // пт+и → п+чи: 7 words (растоптать, затоптать, потоптать, стоптать), 0 forms wrong.
        law21: "пт+и" => "п+чи";
        // мо+чё → мо+же: 8 words (мочь, смочь, помочь, изнемочь), 0 forms wrong.
        law22: "мо+чё" => "мо+же";
        // н+й → +й: 8 words (понять, занять, нанять, унять), 0 forms wrong.
        law23: "н+й" => "+й";
        // ж+еж → ж+ж: 7 words (жечь, зажечь, пожечь, прижечь), 0 forms wrong.
        law24: "ж+еж" => "ж+ж";
        // ъе+ше → ъе+де: 7 words (въехать, объехать, подъехать, съехать), 0 forms wrong.
        law25: "ъе+ше" => "ъе+де";
        // ъе+шу → ъе+ду: 7 words (въехать, объехать, подъехать, съехать), 0 forms wrong.
        law26: "ъе+шу" => "ъе+ду";
        // ак+е → а+че: 6 words (отскакать, заскакать, поскакать, прискакать), 0 forms wrong.
        law27: "ак+е" => "а+че";
        // ак+и → а+чи: 6 words (отскакать, заскакать, поскакать, прискакать), 0 forms wrong.
        law28: "ак+и" => "а+чи";
        // ни+ву → ни+ю: 4 words (прогнить, загнить, догнить, изгнить), 0 forms wrong.
        law29: "ни+ву" => "ни+ю";
        // ъе+ши → ъе+зжай: 6 words (въехать, объехать, подъехать, съехать), 0 forms wrong.
        law30: "ъе+ши" => "ъе+зжай";
        // ря+чи → ря+чь: 5 words (прятать, спрятать, упрятать, запрятать), 0 forms wrong.
        law31: "ря+чи" => "ря+чь";
        // цв+ёт → цв+ет: 5 words (цвести, расцвести, зацвести, отцвести), 0 forms wrong.
        law32: "цв+ёт" => "цв+ет";
        // бл+ь → бл+и: 4 words (скоблить, выскоблить, доскоблить, заскоблить), 0 forms wrong.
        law33: "бл+ь" => "бл+и";
        // им+л → +емл: 4 words (внимать, приимать, восприимать, предприимать), 0 forms wrong.
        law34: "им+л" => "+емл";
        // з+ь → з+и after [р|у|ы|ь]: 10 words (перегрузить, выгрузить, нагрузить, загрузить), 0 forms wrong.
        law35: "з+ь" => "з+и" / "{[р|у|ы|ь]}" _ "";
        // он+ё → он+е after т: 7 words (стонать, тонуть, утонуть, застонать), 0 forms wrong.
        law36: "он+ё" => "он+е" / "{[т]}" _ "";
    }
};
