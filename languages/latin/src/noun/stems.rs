//! The stem slots: the cells a word builds on one stem, learned from the
//! words that put different stems in different cells; and the ending tables a
//! word that lists its stem for a slot (see `irregular.rs`) builds the slot's
//! cells with: per cell of the slot, in the slot's order, a tab after each, a
//! declension's pattern with the slot's stem as its one piece (`~`), the stem being
//! what every cell's form keeps of the word and what all its endings begin
//! with. Each table is named after the commonest word built with it.

use super::cell::*;
use flexion::{EndingTable, Slot};
use std::borrow::Cow;

/// The slots, in the order of their first cells.
pub(super) static SLOTS: [Slot<'static>; 2] = [
    Slot {
        name: Cow::Borrowed("lemma"),
        cells: Cow::Borrowed(&[NOM_SG, VOC_SG]),
    },
    Slot {
        name: Cow::Borrowed("gen_sg"),
        cells: Cow::Borrowed(&[
            NOM_PL,
            GEN_SG,
            GEN_PL,
            DAT_SG,
            DAT_PL,
            ACC_SG,
            ACC_PL,
            ABL_SG,
            ABL_PL,
            VOC_PL,
            NOUN_LOCATIVE_SG,
            NOUN_LOCATIVE_PL,
        ]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 14] = [
    // lemma like lingua: 12,508 words.
    EndingTable {
        name: Cow::Borrowed("lingua"),
        words: 12508,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t",)),
    },
    // gen_sg like ratiō: 3,911 words.
    EndingTable {
        name: Cow::Borrowed("ratiō"),
        words: 3911,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ēs\t",
            "~is\t~um\t",
            "~ī\t~ibus\t",
            "~em\t~ēs\t",
            "~e\t~ibus\t",
            "~ēs\t",
            "\t\t",
        )),
    },
    // gen_sg like iugum: 2,508 words.
    EndingTable {
        name: Cow::Borrowed("iugum"),
        words: 2508,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~a\t",
            "~ī\t~ōrum\t",
            "~ō\t~īs\t",
            "~um\t~a\t",
            "~ō\t~īs\t",
            "~a\t",
            "~ī\t\t",
        )),
    },
    // gen_sg like cōs: 823 words.
    EndingTable {
        name: Cow::Borrowed("cōs"),
        words: 823,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ēsˇ\t",
            "~isˇ\t~umˇ\t",
            "~īˇ\t~ibusˇ\t",
            "~emˇ\t~ēsˇ\t",
            "~eˇ\t~ibusˇ\t",
            "~ēsˇ\t",
            "\t\t",
        )),
    },
    // gen_sg like fīnis: 213 words.
    EndingTable {
        name: Cow::Borrowed("fīnis"),
        words: 213,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ēs\t",
            "~is\t~ium\t",
            "~ī\t~ibus\t",
            "~em\t~ēs|~īs\t",
            "~e\t~ibus\t",
            "~ēs\t",
            "~ī\t~ibus\t",
        )),
    },
    // gen_sg like mōlēs: 111 words.
    EndingTable {
        name: Cow::Borrowed("mōlēs"),
        words: 111,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ēs\t",
            "~is\t~ium\t",
            "~ī\t~ibus\t",
            "~em\t~ēs|~īs\t",
            "~e\t~ibus\t",
            "~ēs\t",
            "\t\t",
        )),
    },
    // gen_sg like commūne: 106 words.
    EndingTable {
        name: Cow::Borrowed("commūne"),
        words: 106,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ia\t",
            "~is\t~ium\t",
            "~ī\t~ibus\t",
            "~e\t~ia\t",
            "~ī\t~ibus\t",
            "~ia\t",
            "\t\t",
        )),
    },
    // gen_sg like hospitālia: 42 words.
    EndingTable {
        name: Cow::Borrowed("hospitālia"),
        words: 42,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~a\t", "\t~um\t", "\t~bus\t", "\t~a\t", "\t~bus\t", "~a\t", "\t\t",
        )),
    },
    // gen_sg like trēsvirī: 40 words.
    EndingTable {
        name: Cow::Borrowed("trēsvirī"),
        words: 40,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ī\t",
            "\t~ōrum\t",
            "\t~īs\t",
            "\t~ōs\t",
            "\t~īs\t",
            "~ī\t",
            "\t\t",
        )),
    },
    // gen_sg like vās: 38 words.
    EndingTable {
        name: Cow::Borrowed("vās"),
        words: 38,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~a\t",
            "~is\t~um\t",
            "~ī\t~ibus\t",
            "~\t~a\t",
            "~e\t~ibus\t",
            "~a\t",
            "\t\t",
        )),
    },
    // gen_sg like ōs: 31 words.
    EndingTable {
        name: Cow::Borrowed("ōs"),
        words: 31,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~raˇ\t",
            "~risˇ\t~rumˇ\t",
            "~rīˇ\t~ribusˇ\t",
            "~ˇ\t~raˇ\t",
            "~reˇ\t~ribusˇ\t",
            "~raˇ\t",
            "\t\t",
        )),
    },
    // gen_sg like corpus: 22 words.
    EndingTable {
        name: Cow::Borrowed("corpus"),
        words: 22,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ora\t",
            "~oris\t~orum\t",
            "~orī\t~oribus\t",
            "~us\t~ora\t",
            "~ore\t~oribus\t",
            "~ora\t",
            "~orī\t~oribus\t",
        )),
    },
    // gen_sg like aegis: 14 words.
    EndingTable {
        name: Cow::Borrowed("aegis"),
        words: 14,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~es\t",
            "~os\t~um\t",
            "~ī\t~ibus\t",
            "~a|~em\t~as|~ēs\t",
            "~e\t~ibus\t",
            "~es\t",
            "\t\t",
        )),
    },
    // gen_sg like tetraedrum: 1 word.
    EndingTable {
        name: Cow::Borrowed("tetraedrum"),
        words: 1,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~a\t",
            "~ī\t~ōrum\t",
            "~ō\t~īs\t",
            "~um\t~a\t",
            "~ō\t~īs\t",
            "~a\t",
            "\t\t",
        )),
    },
];
