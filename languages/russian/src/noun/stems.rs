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
pub(super) static SLOTS: [Slot<'static>; 3] = [
    Slot {
        name: Cow::Borrowed("lemma"),
        cells: Cow::Borrowed(&[NOM_SG, ACC_SG]),
    },
    Slot {
        name: Cow::Borrowed("pl"),
        cells: Cow::Borrowed(&[NOM_PL, GEN_PL, DAT_PL, ACC_PL, INS_PL, PREP_PL]),
    },
    Slot {
        name: Cow::Borrowed("gen_sg"),
        cells: Cow::Borrowed(&[
            GEN_SG,
            DAT_SG,
            INS_SG,
            PREP_SG,
            NOUN_SECOND_CASE_PART,
            NOUN_SECOND_CASE_LOC,
        ]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 35] = [
    // lemma like полнота: 21,957 words.
    EndingTable {
        name: Cow::Borrowed("полнота"),
        words: 21957,
        slot: 0,
        table: Cow::Borrowed(concat!("~а\t", "~у\t",)),
    },
    // lemma like химия: 7,324 words.
    EndingTable {
        name: Cow::Borrowed("химия"),
        words: 7324,
        slot: 0,
        table: Cow::Borrowed(concat!("~я\t", "~ю\t",)),
    },
    // lemma like второе: 363 words.
    EndingTable {
        name: Cow::Borrowed("второе"),
        words: 363,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t",)),
    },
    // pl like приём: 36,621 words.
    EndingTable {
        name: Cow::Borrowed("приём"),
        words: 36621,
        slot: 1,
        table: Cow::Borrowed(concat!("~ы\t", "~ов\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like полнота: 12,444 words.
    EndingTable {
        name: Cow::Borrowed("полнота"),
        words: 12444,
        slot: 1,
        table: Cow::Borrowed(concat!("~ы\t", "~\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like склонность: 9,759 words.
    EndingTable {
        name: Cow::Borrowed("склонность"),
        words: 9759,
        slot: 1,
        table: Cow::Borrowed(concat!("~и\t", "~ей\t", "~ям\t", "\t", "~ями\t", "~ях\t",)),
    },
    // pl like скопление: 8,634 words.
    EndingTable {
        name: Cow::Borrowed("скопление"),
        words: 8634,
        slot: 1,
        table: Cow::Borrowed(concat!("~я\t", "~й\t", "~ям\t", "\t", "~ями\t", "~ях\t",)),
    },
    // pl like сходство: 2,813 words.
    EndingTable {
        name: Cow::Borrowed("сходство"),
        words: 2813,
        slot: 1,
        table: Cow::Borrowed(concat!("~а\t", "~\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like агнец: 2,534 words.
    EndingTable {
        name: Cow::Borrowed("агнец"),
        words: 2534,
        slot: 1,
        table: Cow::Borrowed(concat!("~ы\t", "~ев\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like накладная: 1,493 words.
    EndingTable {
        name: Cow::Borrowed("накладная"),
        words: 1493,
        slot: 1,
        table: Cow::Borrowed(concat!("~е\t", "~х\t", "~м\t", "\t", "~ми\t", "~х\t",)),
    },
    // pl like товарищ: 1,295 words.
    EndingTable {
        name: Cow::Borrowed("товарищ"),
        words: 1295,
        slot: 1,
        table: Cow::Borrowed(concat!("~и\t", "~ей\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like жнивьё: 115 words.
    EndingTable {
        name: Cow::Borrowed("жнивьё"),
        words: 115,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ья\t",
            "~ей\t",
            "~ьям\t",
            "\t",
            "~ьями\t",
            "~ьях\t",
        )),
    },
    // pl like устье: 61 words.
    EndingTable {
        name: Cow::Borrowed("устье"),
        words: 61,
        slot: 1,
        table: Cow::Borrowed(concat!("~я\t", "~ев\t", "~ям\t", "\t", "~ями\t", "~ях\t",)),
    },
    // pl like кешью: 31 words.
    EndingTable {
        name: Cow::Borrowed("кешью"),
        words: 31,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t", "~\t", "~\t",)),
    },
    // pl like член: 25 words.
    EndingTable {
        name: Cow::Borrowed("член"),
        words: 25,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ы\t",
            "~ов\t",
            "~ам\t",
            "~ов|~ы\t",
            "~ами\t",
            "~ах\t",
        )),
    },
    // pl like меринос: 17 words.
    EndingTable {
        name: Cow::Borrowed("меринос"),
        words: 17,
        slot: 1,
        table: Cow::Borrowed(concat!("~ы\t", "~ов\t", "~ам\t", "~ы\t", "~ами\t", "~ах\t",)),
    },
    // pl like кокцинеллида: 16 words.
    EndingTable {
        name: Cow::Borrowed("кокцинеллида"),
        words: 16,
        slot: 1,
        table: Cow::Borrowed(concat!("~ы\t", "~\t", "~ам\t", "~ы\t", "~ами\t", "~ах\t",)),
    },
    // pl like калашников: 11 words.
    EndingTable {
        name: Cow::Borrowed("калашников"),
        words: 11,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~х\t", "~м\t", "\t", "~ми\t", "~х\t",)),
    },
    // pl like остриё: 4 words.
    EndingTable {
        name: Cow::Borrowed("остриё"),
        words: 4,
        slot: 1,
        table: Cow::Borrowed(concat!("~я\t", "~ёв\t", "~ям\t", "\t", "~ями\t", "~ях\t",)),
    },
    // pl like сынуля: 4 words.
    EndingTable {
        name: Cow::Borrowed("сынуля"),
        words: 4,
        slot: 1,
        table: Cow::Borrowed(concat!("~и\t", "~ь\t", "~ям\t", "~и\t", "~ями\t", "~ях\t",)),
    },
    // pl like дрянь: 3 words.
    EndingTable {
        name: Cow::Borrowed("дрянь"),
        words: 3,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~и\t",
            "~ей\t",
            "~ям\t",
            "~ей|~и\t",
            "~ями\t",
            "~ях\t",
        )),
    },
    // pl like получеловек: 3 words.
    EndingTable {
        name: Cow::Borrowed("получеловек"),
        words: 3,
        slot: 1,
        table: Cow::Borrowed(concat!("~и\t", "~ей\t", "~ям\t", "\t", "~ьми\t", "~ях\t",)),
    },
    // gen_sg like приём: 37,370 words.
    EndingTable {
        name: Cow::Borrowed("приём"),
        words: 37370,
        slot: 2,
        table: Cow::Borrowed(concat!("~а\t", "~у\t", "~ом\t", "~е\t", "~у\t~у\t",)),
    },
    // gen_sg like полнота: 11,906 words.
    EndingTable {
        name: Cow::Borrowed("полнота"),
        words: 11906,
        slot: 2,
        table: Cow::Borrowed(concat!("~ы\t", "~е\t", "~ой|~ою\t", "~е\t", "\t\t",)),
    },
    // gen_sg like стрелка: 9,536 words.
    EndingTable {
        name: Cow::Borrowed("стрелка"),
        words: 9536,
        slot: 2,
        table: Cow::Borrowed(concat!("~и\t", "~е\t", "~ой|~ою\t", "~е\t", "\t\t",)),
    },
    // gen_sg like скопление: 8,623 words.
    EndingTable {
        name: Cow::Borrowed("скопление"),
        words: 8623,
        slot: 2,
        table: Cow::Borrowed(concat!("~я\t", "~ю\t", "~ем\t", "~и\t", "\t\t",)),
    },
    // gen_sg like склонность: 7,180 words.
    EndingTable {
        name: Cow::Borrowed("склонность"),
        words: 7180,
        slot: 2,
        table: Cow::Borrowed(concat!("~и\t", "~и\t", "~ью\t", "~и\t", "\t~и\t",)),
    },
    // gen_sg like агнец: 3,786 words.
    EndingTable {
        name: Cow::Borrowed("агнец"),
        words: 3786,
        slot: 2,
        table: Cow::Borrowed(concat!("~а\t", "~у\t", "~ем\t", "~е\t", "\t\t",)),
    },
    // gen_sg like сходство: 3,586 words.
    EndingTable {
        name: Cow::Borrowed("сходство"),
        words: 3586,
        slot: 2,
        table: Cow::Borrowed(concat!("~а\t", "~у\t", "~ом\t", "~е\t", "\t\t",)),
    },
    // gen_sg like пенни: 3,388 words.
    EndingTable {
        name: Cow::Borrowed("пенни"),
        words: 3388,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t", "\t\t",)),
    },
    // gen_sg like медведь: 2,633 words.
    EndingTable {
        name: Cow::Borrowed("медведь"),
        words: 2633,
        slot: 2,
        table: Cow::Borrowed(concat!("~я\t", "~ю\t", "~ем\t", "~е\t", "~ю\t\t",)),
    },
    // gen_sg like баня: 896 words.
    EndingTable {
        name: Cow::Borrowed("баня"),
        words: 896,
        slot: 2,
        table: Cow::Borrowed(concat!("~и\t", "~е\t", "~ей|~ею\t", "~е\t", "\t\t",)),
    },
    // gen_sg like накладная: 445 words.
    EndingTable {
        name: Cow::Borrowed("накладная"),
        words: 445,
        slot: 2,
        table: Cow::Borrowed(concat!("~й\t", "~й\t", "~й|~ю\t", "~й\t", "\t\t",)),
    },
    // gen_sg like заря: 184 words.
    EndingTable {
        name: Cow::Borrowed("заря"),
        words: 184,
        slot: 2,
        table: Cow::Borrowed(concat!("~и\t", "~е\t", "~ёй|~ёю\t", "~е\t", "\t\t",)),
    },
    // gen_sg like заведующий: 117 words.
    EndingTable {
        name: Cow::Borrowed("заведующий"),
        words: 117,
        slot: 2,
        table: Cow::Borrowed(concat!("~его\t", "~ему\t", "~им\t", "~ем\t", "\t\t",)),
    },
];
