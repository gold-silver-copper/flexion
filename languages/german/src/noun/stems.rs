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
pub(super) static TABLES: [EndingTable<'static>; 10] = [
    // sg like platte: 63,012 words.
    EndingTable {
        name: Cow::Borrowed("platte"),
        words: 63012,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t",)),
    },
    // sg like lager: 45,124 words.
    EndingTable {
        name: Cow::Borrowed("lager"),
        words: 45124,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~s\t", "~\t", "~\t",)),
    },
    // sg like tag: 29,383 words.
    EndingTable {
        name: Cow::Borrowed("tag"),
        words: 29383,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~es|~s\t", "~|~e\t", "~\t",)),
    },
    // sg like pilot: 2,180 words.
    EndingTable {
        name: Cow::Borrowed("pilot"),
        words: 2180,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~en\t", "~en\t", "~en\t",)),
    },
    // sg like hausgenosse: 1,323 words.
    EndingTable {
        name: Cow::Borrowed("hausgenosse"),
        words: 1323,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~n\t", "~n\t", "~n\t",)),
    },
    // sg like guß: 175 words.
    EndingTable {
        name: Cow::Borrowed("guß"),
        words: 175,
        slot: 0,
        table: Cow::Borrowed(concat!("~ß\t", "~sses\t", "~ß|~sse\t", "~ß\t",)),
    },
    // sg like eis: 38 words.
    EndingTable {
        name: Cow::Borrowed("eis"),
        words: 38,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~es\t", "~|~e\t", "~\t",)),
    },
    // pl like platte: 76,231 words.
    EndingTable {
        name: Cow::Borrowed("platte"),
        words: 76231,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t",)),
    },
    // pl like lager: 67,177 words.
    EndingTable {
        name: Cow::Borrowed("lager"),
        words: 67177,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~n\t", "~\t",)),
    },
    // pl like landsmann: 23 words.
    EndingTable {
        name: Cow::Borrowed("landsmann"),
        words: 23,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~leute|~männer\t",
            "~leute|~männer\t",
            "~leuten|~männern\t",
            "~leute|~männer\t",
        )),
    },
];
