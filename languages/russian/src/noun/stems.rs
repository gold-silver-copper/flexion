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
pub(super) static TABLES: [EndingTable<'static>; 36] = [
    // lemma like полнота: 23,094 words.
    EndingTable {
        name: Cow::Borrowed("полнота"),
        words: 23094,
        slot: 0,
        table: Cow::Borrowed(concat!("~а\t", "~у\t",)),
    },
    // lemma like скопление: 9,443 words.
    EndingTable {
        name: Cow::Borrowed("скопление"),
        words: 9443,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t",)),
    },
    // lemma like химия: 7,717 words.
    EndingTable {
        name: Cow::Borrowed("химия"),
        words: 7717,
        slot: 0,
        table: Cow::Borrowed(concat!("~я\t", "~ю\t",)),
    },
    // pl like приём: 38,369 words.
    EndingTable {
        name: Cow::Borrowed("приём"),
        words: 38369,
        slot: 1,
        table: Cow::Borrowed(concat!("~ы\t", "~ов\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like полнота: 13,098 words.
    EndingTable {
        name: Cow::Borrowed("полнота"),
        words: 13098,
        slot: 1,
        table: Cow::Borrowed(concat!("~ы\t", "~\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like склонность: 10,278 words.
    EndingTable {
        name: Cow::Borrowed("склонность"),
        words: 10278,
        slot: 1,
        table: Cow::Borrowed(concat!("~и\t", "~ей\t", "~ям\t", "\t", "~ями\t", "~ях\t",)),
    },
    // pl like скопление: 9,071 words.
    EndingTable {
        name: Cow::Borrowed("скопление"),
        words: 9071,
        slot: 1,
        table: Cow::Borrowed(concat!("~я\t", "~й\t", "~ям\t", "\t", "~ями\t", "~ях\t",)),
    },
    // pl like сходство: 2,951 words.
    EndingTable {
        name: Cow::Borrowed("сходство"),
        words: 2951,
        slot: 1,
        table: Cow::Borrowed(concat!("~а\t", "~\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like агнец: 2,667 words.
    EndingTable {
        name: Cow::Borrowed("агнец"),
        words: 2667,
        slot: 1,
        table: Cow::Borrowed(concat!("~ы\t", "~ев\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like накладная: 1,561 words.
    EndingTable {
        name: Cow::Borrowed("накладная"),
        words: 1561,
        slot: 1,
        table: Cow::Borrowed(concat!("~е\t", "~х\t", "~м\t", "\t", "~ми\t", "~х\t",)),
    },
    // pl like товарищ: 1,353 words.
    EndingTable {
        name: Cow::Borrowed("товарищ"),
        words: 1353,
        slot: 1,
        table: Cow::Borrowed(concat!("~и\t", "~ей\t", "~ам\t", "\t", "~ами\t", "~ах\t",)),
    },
    // pl like жнивьё: 122 words.
    EndingTable {
        name: Cow::Borrowed("жнивьё"),
        words: 122,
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
    // pl like клин: 65 words.
    EndingTable {
        name: Cow::Borrowed("клин"),
        words: 65,
        slot: 1,
        table: Cow::Borrowed(concat!("~я\t", "~ев\t", "~ям\t", "\t", "~ями\t", "~ях\t",)),
    },
    // pl like кешью: 32 words.
    EndingTable {
        name: Cow::Borrowed("кешью"),
        words: 32,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t", "~\t", "~\t",)),
    },
    // pl like член: 30 words.
    EndingTable {
        name: Cow::Borrowed("член"),
        words: 30,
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
    // pl like меринос: 18 words.
    EndingTable {
        name: Cow::Borrowed("меринос"),
        words: 18,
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
    // pl like калашников: 12 words.
    EndingTable {
        name: Cow::Borrowed("калашников"),
        words: 12,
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
    // gen_sg like приём: 39,273 words.
    EndingTable {
        name: Cow::Borrowed("приём"),
        words: 39273,
        slot: 2,
        table: Cow::Borrowed(concat!("~а\t", "~у\t", "~ом\t", "~е\t", "~у\t~у\t",)),
    },
    // gen_sg like полнота: 12,520 words.
    EndingTable {
        name: Cow::Borrowed("полнота"),
        words: 12520,
        slot: 2,
        table: Cow::Borrowed(concat!("~ы\t", "~е\t", "~ой|~ою\t", "~е\t", "\t\t",)),
    },
    // gen_sg like стрелка: 10,028 words.
    EndingTable {
        name: Cow::Borrowed("стрелка"),
        words: 10028,
        slot: 2,
        table: Cow::Borrowed(concat!("~и\t", "~е\t", "~ой|~ою\t", "~е\t", "\t\t",)),
    },
    // gen_sg like скопление: 9,060 words.
    EndingTable {
        name: Cow::Borrowed("скопление"),
        words: 9060,
        slot: 2,
        table: Cow::Borrowed(concat!("~я\t", "~ю\t", "~ем\t", "~и\t", "\t\t",)),
    },
    // gen_sg like склонность: 7,574 words.
    EndingTable {
        name: Cow::Borrowed("склонность"),
        words: 7574,
        slot: 2,
        table: Cow::Borrowed(concat!("~и\t", "~и\t", "~ью\t", "~и\t", "\t~и\t",)),
    },
    // gen_sg like агнец: 3,973 words.
    EndingTable {
        name: Cow::Borrowed("агнец"),
        words: 3973,
        slot: 2,
        table: Cow::Borrowed(concat!("~а\t", "~у\t", "~ем\t", "~е\t", "\t\t",)),
    },
    // gen_sg like сходство: 3,759 words.
    EndingTable {
        name: Cow::Borrowed("сходство"),
        words: 3759,
        slot: 2,
        table: Cow::Borrowed(concat!("~а\t", "~у\t", "~ом\t", "~е\t", "\t\t",)),
    },
    // gen_sg like какао: 3,604 words.
    EndingTable {
        name: Cow::Borrowed("какао"),
        words: 3604,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t", "\t\t",)),
    },
    // gen_sg like медведь: 2,743 words.
    EndingTable {
        name: Cow::Borrowed("медведь"),
        words: 2743,
        slot: 2,
        table: Cow::Borrowed(concat!("~я\t", "~ю\t", "~ем\t", "~е\t", "~ю\t\t",)),
    },
    // gen_sg like баня: 941 words.
    EndingTable {
        name: Cow::Borrowed("баня"),
        words: 941,
        slot: 2,
        table: Cow::Borrowed(concat!("~и\t", "~е\t", "~ей|~ею\t", "~е\t", "\t\t",)),
    },
    // gen_sg like накладная: 465 words.
    EndingTable {
        name: Cow::Borrowed("накладная"),
        words: 465,
        slot: 2,
        table: Cow::Borrowed(concat!("~й\t", "~й\t", "~й|~ю\t", "~й\t", "\t\t",)),
    },
    // gen_sg like червь: 232 words.
    EndingTable {
        name: Cow::Borrowed("червь"),
        words: 232,
        slot: 2,
        table: Cow::Borrowed(concat!("~я\t", "~ю\t", "~ём\t", "~е\t", "~ю\t\t",)),
    },
    // gen_sg like заря: 192 words.
    EndingTable {
        name: Cow::Borrowed("заря"),
        words: 192,
        slot: 2,
        table: Cow::Borrowed(concat!("~и\t", "~е\t", "~ёй|~ёю\t", "~е\t", "\t\t",)),
    },
    // gen_sg like кормчий: 121 words.
    EndingTable {
        name: Cow::Borrowed("кормчий"),
        words: 121,
        slot: 2,
        table: Cow::Borrowed(concat!("~его\t", "~ему\t", "~им\t", "~ем\t", "\t\t",)),
    },
];
