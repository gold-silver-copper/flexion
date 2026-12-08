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
pub(super) static SLOTS: [Slot<'static>; 9] = [
    Slot {
        name: Cow::Borrowed("lemma"),
        cells: Cow::Borrowed(&[NOM_M_SG, VOC_M_SG]),
    },
    Slot {
        name: Cow::Borrowed("nom_m_pl"),
        cells: Cow::Borrowed(&[NOM_M_PL, DAT_M_SG, DAT_F_SG, DAT_N_SG, VOC_M_PL]),
    },
    Slot {
        name: Cow::Borrowed("f_sg"),
        cells: Cow::Borrowed(&[NOM_F_SG, ACC_F_SG, VOC_F_SG]),
    },
    Slot {
        name: Cow::Borrowed("pl"),
        cells: Cow::Borrowed(&[
            NOM_F_PL, NOM_N_PL, ACC_M_PL, ACC_F_PL, ACC_N_PL, VOC_F_PL, VOC_N_PL,
        ]),
    },
    Slot {
        name: Cow::Borrowed("sg"),
        cells: Cow::Borrowed(&[NOM_N_SG, ACC_M_SG, ACC_N_SG, VOC_N_SG]),
    },
    Slot {
        name: Cow::Borrowed("gen_sg"),
        cells: Cow::Borrowed(&[GEN_M_SG, GEN_F_SG, GEN_N_SG]),
    },
    Slot {
        name: Cow::Borrowed("gen_pl"),
        cells: Cow::Borrowed(&[GEN_M_PL, GEN_F_PL, GEN_N_PL]),
    },
    Slot {
        name: Cow::Borrowed("pl_"),
        cells: Cow::Borrowed(&[DAT_M_PL, DAT_F_PL, DAT_N_PL, ABL_M_PL, ABL_F_PL, ABL_N_PL]),
    },
    Slot {
        name: Cow::Borrowed("abl_sg"),
        cells: Cow::Borrowed(&[ABL_M_SG, ABL_F_SG, ABL_N_SG]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 16] = [
    // lemma like uter: 15 words.
    EndingTable {
        name: Cow::Borrowed("uter"),
        words: 15,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t",)),
    },
    // nom_m_pl like utervīs: 7 words.
    EndingTable {
        name: Cow::Borrowed("utervīs"),
        words: 7,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t", "~\t",)),
    },
    // nom_m_pl like quis: 3 words.
    EndingTable {
        name: Cow::Borrowed("quis"),
        words: 3,
        slot: 1,
        table: Cow::Borrowed(concat!("~ēs\t", "~ī\t", "~ī\t", "~ī\t", "~ēs\t",)),
    },
    // f_sg like uter: 16 words.
    EndingTable {
        name: Cow::Borrowed("uter"),
        words: 16,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t", "~m\t", "~\t",)),
    },
    // pl like uter: 16 words.
    EndingTable {
        name: Cow::Borrowed("uter"),
        words: 16,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~ae\t", "~a\t", "~ōs\t", "~ās\t", "~a\t", "~ae\t", "~a\t",
        )),
    },
    // pl like quicquidlibet: 1 word.
    EndingTable {
        name: Cow::Borrowed("quicquidlibet"),
        words: 1,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "q~\t", "q~\t", "q~\t", "q~\t", "q~\t", "q~\t", "q~\t",
        )),
    },
    // sg like uter: 20 words.
    EndingTable {
        name: Cow::Borrowed("uter"),
        words: 20,
        slot: 4,
        table: Cow::Borrowed(concat!("\t", "~\t", "~\t", "~\t",)),
    },
    // sg like ecquis: 6 words.
    EndingTable {
        name: Cow::Borrowed("ecquis"),
        words: 6,
        slot: 4,
        table: Cow::Borrowed(concat!("~id\t", "~em\t", "~od\t", "\t",)),
    },
    // sg like iste: 5 words.
    EndingTable {
        name: Cow::Borrowed("iste"),
        words: 5,
        slot: 4,
        table: Cow::Borrowed(concat!("\t", "~m\t", "~d\t", "\t",)),
    },
    // gen_sg like quidquid: 24 words.
    EndingTable {
        name: Cow::Borrowed("quidquid"),
        words: 24,
        slot: 5,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t",)),
    },
    // gen_sg like quīvīs: 9 words.
    EndingTable {
        name: Cow::Borrowed("quīvīs"),
        words: 9,
        slot: 5,
        table: Cow::Borrowed(concat!("c~\t", "c~\t", "c~\t",)),
    },
    // gen_sg like alius: 3 words.
    EndingTable {
        name: Cow::Borrowed("alius"),
        words: 3,
        slot: 5,
        table: Cow::Borrowed(concat!("~us|~\t", "~us\t", "~us|~\t",)),
    },
    // gen_pl like uter: 21 words.
    EndingTable {
        name: Cow::Borrowed("uter"),
        words: 21,
        slot: 6,
        table: Cow::Borrowed(concat!("~ōrum\t", "~ārum\t", "~ōrum\t",)),
    },
    // pl_ like ecquīnam: 65 words.
    EndingTable {
        name: Cow::Borrowed("ecquīnam"),
        words: 65,
        slot: 7,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t", "~\t", "~\t",)),
    },
    // abl_sg like uter: 27 words.
    EndingTable {
        name: Cow::Borrowed("uter"),
        words: 27,
        slot: 8,
        table: Cow::Borrowed(concat!("~ō\t", "~ā\t", "~ō\t",)),
    },
    // abl_sg like quis: 3 words.
    EndingTable {
        name: Cow::Borrowed("quis"),
        words: 3,
        slot: 8,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t",)),
    },
];
