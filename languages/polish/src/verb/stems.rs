//! The stem slots: the cells a word builds on one stem, learned from the
//! words that put different stems in different cells; and the ending tables a
//! word that lists its stem for a slot (see `irregular.rs`) builds the slot's
//! cells with: per cell of the slot, in the slot's order, a tab after each, a
//! conjugation's pattern with the slot's stem as its one piece (`~`), the stem being
//! what every cell's form keeps of the word and what all its endings begin
//! with. Each table is named after the commonest word built with it.

use super::cell::*;
use flexion::{EndingTable, Slot};
use std::borrow::Cow;

/// The slots, in the order of their first cells.
pub(super) static SLOTS: [Slot<'static>; 6] = [
    Slot {
        name: Cow::Borrowed("infinitive"),
        cells: Cow::Borrowed(&[INFINITIVE]),
    },
    Slot {
        name: Cow::Borrowed("non_past_1_sg"),
        cells: Cow::Borrowed(&[
            NON_PAST_1_SG,
            NON_PAST_1_PL,
            NON_PAST_2_SG,
            NON_PAST_2_PL,
            NON_PAST_3_SG,
            NON_PAST_3_PL,
            IMPERATIVE_1_PL,
            IMPERATIVE_2_SG,
            IMPERATIVE_2_PL,
            PARTICIPLE_ACT,
            ADVERBIAL_PARTICIPLE_CONTEMP,
        ]),
    },
    Slot {
        name: Cow::Borrowed("past_1_m"),
        cells: Cow::Borrowed(&[
            PAST_1_M,
            PAST_2_M,
            PAST_3_M,
            CONDITIONAL_1_M,
            CONDITIONAL_2_M,
            CONDITIONAL_3_M,
            ADVERBIAL_PARTICIPLE_ANT,
        ]),
    },
    Slot {
        name: Cow::Borrowed("past_1_f"),
        cells: Cow::Borrowed(&[
            PAST_1_F,
            PAST_1_N,
            PAST_1_NVIR,
            PAST_2_F,
            PAST_2_N,
            PAST_2_NVIR,
            PAST_3_F,
            PAST_3_N,
            PAST_3_NVIR,
            CONDITIONAL_1_F,
            CONDITIONAL_1_N,
            CONDITIONAL_1_NVIR,
            CONDITIONAL_2_F,
            CONDITIONAL_2_N,
            CONDITIONAL_2_NVIR,
            CONDITIONAL_3_F,
            CONDITIONAL_3_N,
            CONDITIONAL_3_NVIR,
        ]),
    },
    Slot {
        name: Cow::Borrowed("vir"),
        cells: Cow::Borrowed(&[
            PAST_1_VIR,
            PAST_2_VIR,
            PAST_3_VIR,
            CONDITIONAL_1_VIR,
            CONDITIONAL_2_VIR,
            CONDITIONAL_3_VIR,
        ]),
    },
    Slot {
        name: Cow::Borrowed("impersonal"),
        cells: Cow::Borrowed(&[IMPERSONAL, PARTICIPLE_PASS, VERBAL_NOUN]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 27] = [
    // non_past_1_sg like googlować: 3,274 words.
    EndingTable {
        name: Cow::Borrowed("googlować"),
        words: 3274,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ęˇ\t~emyˇ\t",
            "\t\t",
            "\t~ąˇ\t",
            "~myˇ\t",
            "\t\t",
            "\t",
            "\t",
        )),
    },
    // non_past_1_sg like trzymać: 3,248 words.
    EndingTable {
        name: Cow::Borrowed("trzymać"),
        words: 3248,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~m\t~my\t",
            "\t\t",
            "\t~ją\t",
            "~jmy\t",
            "\t\t",
            "\t",
            "\t",
        )),
    },
    // non_past_1_sg like czesać: 1,003 words.
    EndingTable {
        name: Cow::Borrowed("czesać"),
        words: 1003,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ę\t~emy\t",
            "\t\t",
            "\t~ą\t",
            "~my\t",
            "\t\t",
            "\t",
            "\t",
        )),
    },
    // non_past_1_sg like baczyć: 847 words.
    EndingTable {
        name: Cow::Borrowed("baczyć"),
        words: 847,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ę\t~ymy\t",
            "\t\t",
            "\t~ą\t",
            "~my\t",
            "\t\t",
            "\t",
            "\t",
        )),
    },
    // non_past_1_sg like ogarnąć: 680 words.
    EndingTable {
        name: Cow::Borrowed("ogarnąć"),
        words: 680,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ę\t~iemy\t",
            "\t\t",
            "\t~ą\t",
            "~ijmy\t",
            "\t\t",
            "\t",
            "\t",
        )),
    },
    // non_past_1_sg like przetrzeć: 62 words.
    EndingTable {
        name: Cow::Borrowed("przetrzeć"),
        words: 62,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ę\t~zemy\t",
            "\t\t",
            "\t~ą\t",
            "~zyjmy\t",
            "\t\t",
            "\t",
            "\t",
        )),
    },
    // non_past_1_sg like broić: 55 words.
    EndingTable {
        name: Cow::Borrowed("broić"),
        words: 55,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~oję\t~oimy\t",
            "\t\t",
            "\t~oją\t",
            "~ójmy\t",
            "\t\t",
            "\t",
            "\t",
        )),
    },
    // non_past_1_sg like siąść: 42 words.
    EndingTable {
        name: Cow::Borrowed("siąść"),
        words: 42,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ę\t~ziemy\t",
            "\t\t",
            "\t~ą\t",
            "~źmy\t",
            "\t\t",
            "\t",
            "\t",
        )),
    },
    // non_past_1_sg like wyrosnąć: 25 words.
    EndingTable {
        name: Cow::Borrowed("wyrosnąć"),
        words: 25,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~snę\t~śniemy\t",
            "\t\t",
            "\t~sną\t",
            "~śnijmy\t",
            "\t\t",
            "\t",
            "\t",
        )),
    },
    // non_past_1_sg like druzgotać: 3 words.
    EndingTable {
        name: Cow::Borrowed("druzgotać"),
        words: 3,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ę|~zę\t~emy|~zemy\t",
            "~esz|~zesz\t~ecie|~zecie\t",
            "~e|~ze\t~ą|~zą\t",
            "~zmy\t",
            "\t\t",
            "~ący|~zący\t",
            "~ąc|~ząc\t",
        )),
    },
    // past_1_m like trzymać: 7,937 words.
    EndingTable {
        name: Cow::Borrowed("trzymać"),
        words: 7937,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~łem\t", "~łeś\t", "~ł\t", "\t", "\t", "\t", "~wszy\t",
        )),
    },
    // past_1_m like googlować: 3,292 words.
    EndingTable {
        name: Cow::Borrowed("googlować"),
        words: 3292,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~łemˇ\t",
            "~łeśˇ\t",
            "~łˇ\t",
            "\t",
            "\t",
            "\t",
            "~wszyˇ\t",
        )),
    },
    // past_1_m like zakwitnąć: 388 words.
    EndingTable {
        name: Cow::Borrowed("zakwitnąć"),
        words: 388,
        slot: 2,
        table: Cow::Borrowed(concat!("~em\t", "~eś\t", "~\t", "\t", "\t", "\t", "~szy\t",)),
    },
    // past_1_m like delikatnieć: 280 words.
    EndingTable {
        name: Cow::Borrowed("delikatnieć"),
        words: 280,
        slot: 2,
        table: Cow::Borrowed(concat!("~em\t", "~eś\t", "~\t", "\t", "\t", "\t", "\t",)),
    },
    // past_1_f like mdlić: 14 words.
    EndingTable {
        name: Cow::Borrowed("mdlić"),
        words: 14,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "\t\t\t",
            "\t\t\t",
            "\t\t\t",
            "~\t~\t~\t",
            "\t\t\t",
            "\t\t\t",
        )),
    },
    // past_1_f like przywlec: 12 words.
    EndingTable {
        name: Cow::Borrowed("przywlec"),
        words: 12,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~okłam|~ekłam\t~okłom|~ekłom\t~okłyśmy|~ekłyśmy\t",
            "~okłaś|~ekłaś\t~okłoś|~ekłoś\t~okłyście|~ekłyście\t",
            "~okła|~ekła\t~okło|~ekło\t~okły|~ekły\t",
            "~okłabym|~ekłabym\t~okłobym|~ekłobym\t~okłybyśmy|~ekłybyśmy\t",
            "~okłabyś|~ekłabyś\t~okłobyś|~ekłobyś\t~okłybyście|~ekłybyście\t",
            "~okłaby|~ekłaby\t~okłoby|~ekłoby\t~okłyby|~ekłyby\t",
        )),
    },
    // past_1_f like przyschnąć: 3 words.
    EndingTable {
        name: Cow::Borrowed("przyschnąć"),
        words: 3,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~łam|~nęłam\t~łom|~nęłom\t~łyśmy|~nęłyśmy\t",
            "~łaś|~nęłaś\t~łoś|~nęłoś\t~łyście|~nęłyście\t",
            "~ła|~nęła\t~ło|~nęło\t~ły|~nęły\t",
            "~łabym|~nęłabym\t~łobym|~nęłobym\t~łybyśmy|~nęłybyśmy\t",
            "~łabyś|~nęłabyś\t~łobyś|~nęłobyś\t~łybyście|~nęłybyście\t",
            "~łaby|~nęłaby\t~łoby|~nęłoby\t~łyby|~nęłyby\t",
        )),
    },
    // vir like blednąć: 7 words.
    EndingTable {
        name: Cow::Borrowed("blednąć"),
        words: 7,
        slot: 4,
        table: Cow::Borrowed(concat!(
            "~liśmy|~nęliśmy\t",
            "~liście|~nęliście\t",
            "~li|~nęli\t",
            "~libyśmy|~nęlibyśmy\t",
            "~libyście|~nęlibyście\t",
            "~liby|~nęliby\t",
        )),
    },
    // impersonal like trzymać: 4,012 words.
    EndingTable {
        name: Cow::Borrowed("trzymać"),
        words: 4012,
        slot: 5,
        table: Cow::Borrowed(concat!("~o\t", "~y\t", "~ie\t",)),
    },
    // impersonal like baczyć: 2,935 words.
    EndingTable {
        name: Cow::Borrowed("baczyć"),
        words: 2935,
        slot: 5,
        table: Cow::Borrowed(concat!("~ono\t", "~ony\t", "~enie\t",)),
    },
    // impersonal like ogarnąć: 1,048 words.
    EndingTable {
        name: Cow::Borrowed("ogarnąć"),
        words: 1048,
        slot: 5,
        table: Cow::Borrowed(concat!("~to\t", "~ty\t", "~cie\t",)),
    },
    // impersonal like pleść: 62 words.
    EndingTable {
        name: Cow::Borrowed("pleść"),
        words: 62,
        slot: 5,
        table: Cow::Borrowed(concat!("~iono\t", "~iony\t", "~enie\t",)),
    },
    // impersonal like lecieć: 51 words.
    EndingTable {
        name: Cow::Borrowed("lecieć"),
        words: 51,
        slot: 5,
        table: Cow::Borrowed(concat!("~iano\t", "~iany\t", "~enie\t",)),
    },
    // impersonal like zleźć: 18 words.
    EndingTable {
        name: Cow::Borrowed("zleźć"),
        words: 18,
        slot: 5,
        table: Cow::Borrowed(concat!("~ono\t", "\t", "~enie\t",)),
    },
    // impersonal like przygwoździć: 18 words.
    EndingTable {
        name: Cow::Borrowed("przygwoździć"),
        words: 18,
        slot: 5,
        table: Cow::Borrowed(concat!("~onoˇ\t", "~onyˇ\t", "~enieˇ\t",)),
    },
    // impersonal like wygasnąć: 14 words.
    EndingTable {
        name: Cow::Borrowed("wygasnąć"),
        words: 14,
        slot: 5,
        table: Cow::Borrowed(concat!("~to\t", "\t", "~cie\t",)),
    },
    // impersonal like osłonić: 5 words.
    EndingTable {
        name: Cow::Borrowed("osłonić"),
        words: 5,
        slot: 5,
        table: Cow::Borrowed(concat!("~ęto|~ono\t", "~ęty|~ony\t", "~ęcie|~enie\t",)),
    },
];
