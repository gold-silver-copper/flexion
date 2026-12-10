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
        name: Cow::Borrowed("sg"),
        cells: Cow::Borrowed(&[NOM_SG, GEN_SG, DAT_SG, ACC_SG]),
    },
    Slot {
        name: Cow::Borrowed("pl"),
        cells: Cow::Borrowed(&[NOM_PL, GEN_PL, DAT_PL, ACC_PL]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 9] = [
    // sg like platte: 59,857 words.
    EndingTable {
        name: Cow::Borrowed("platte"),
        words: 59857,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t",)),
    },
    // sg like lager: 43,495 words.
    EndingTable {
        name: Cow::Borrowed("lager"),
        words: 43495,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~s\t", "~\t", "~\t",)),
    },
    // sg like tag: 27,815 words.
    EndingTable {
        name: Cow::Borrowed("tag"),
        words: 27815,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~es|~s\t", "~|~e\t", "~\t",)),
    },
    // sg like pilot: 2,059 words.
    EndingTable {
        name: Cow::Borrowed("pilot"),
        words: 2059,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~en\t", "~en\t", "~en\t",)),
    },
    // sg like guß: 170 words.
    EndingTable {
        name: Cow::Borrowed("guß"),
        words: 170,
        slot: 0,
        table: Cow::Borrowed(concat!("~ß\t", "~sses\t", "~ß|~sse\t", "~ß\t",)),
    },
    // sg like eis: 37 words.
    EndingTable {
        name: Cow::Borrowed("eis"),
        words: 37,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~es\t", "~|~e\t", "~\t",)),
    },
    // pl like platte: 75,706 words.
    EndingTable {
        name: Cow::Borrowed("platte"),
        words: 75706,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t",)),
    },
    // pl like lager: 60,447 words.
    EndingTable {
        name: Cow::Borrowed("lager"),
        words: 60447,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~n\t", "~\t",)),
    },
    // pl like landsmann: 20 words.
    EndingTable {
        name: Cow::Borrowed("landsmann"),
        words: 20,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~leute|~männer\t",
            "~leute|~männer\t",
            "~leuten|~männern\t",
            "~leute|~männer\t",
        )),
    },
];
