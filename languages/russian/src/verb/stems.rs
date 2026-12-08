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
pub(super) static SLOTS: [Slot<'static>; 3] = [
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
            IMPERATIVE_SG,
            IMPERATIVE_PL,
            PARTICIPLE_PRES_ACT,
            PARTICIPLE_PRES_PASS,
            GERUND_PRES,
        ]),
    },
    Slot {
        name: Cow::Borrowed("past"),
        cells: Cow::Borrowed(&[
            PAST_M,
            PAST_F,
            PAST_N,
            PAST_PL,
            PARTICIPLE_PAST_ACT,
            PARTICIPLE_PAST_PASS,
            GERUND_PAST,
        ]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 36] = [
    // non_past_1_sg like играть: 16,987 words.
    EndingTable {
        name: Cow::Borrowed("играть"),
        words: 16987,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ю\t~ем\t",
            "~ешь\t~ете\t",
            "~ет\t~ют\t",
            "~й\t~йте\t",
            "~ющий\t~емый\t",
            "~я\t",
        )),
    },
    // non_past_1_sg like тянуть: 752 words.
    EndingTable {
        name: Cow::Borrowed("тянуть"),
        words: 752,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~ем\t",
            "~ешь\t~ете\t",
            "~ет\t~ут\t",
            "~и\t~ите\t",
            "~ущий\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like рвануть: 693 words.
    EndingTable {
        name: Cow::Borrowed("рвануть"),
        words: 693,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~ём\t",
            "~ёшь\t~ёте\t",
            "~ёт\t~ут\t",
            "~и\t~ите\t",
            "~ущий\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like стучать: 443 words.
    EndingTable {
        name: Cow::Borrowed("стучать"),
        words: 443,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~им\t",
            "~ишь\t~ите\t",
            "~ит\t~ат\t",
            "~и\t~ите\t",
            "~ащий\t~имый\t",
            "~а\t",
        )),
    },
    // non_past_1_sg like перевернуть: 414 words.
    EndingTable {
        name: Cow::Borrowed("перевернуть"),
        words: 414,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~ём\t",
            "~ёшь\t~ёте\t",
            "~ёт\t~ут\t",
            "~и\t~ите\t",
            "\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like оказать: 411 words.
    EndingTable {
        name: Cow::Borrowed("оказать"),
        words: 411,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~ем\t",
            "~ешь\t~ете\t",
            "~ет\t~ут\t",
            "~и\t~ите\t",
            "~ущий\t\t",
            "~а\t",
        )),
    },
    // non_past_1_sg like засосать: 249 words.
    EndingTable {
        name: Cow::Borrowed("засосать"),
        words: 249,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~ём\t",
            "~ёшь\t~ёте\t",
            "~ёт\t~ут\t",
            "~и\t~ите\t",
            "~ущий\t\t",
            "~я\t",
        )),
    },
    // non_past_1_sg like завибрировать: 211 words.
    EndingTable {
        name: Cow::Borrowed("завибрировать"),
        words: 211,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~юˇ\t~емˇ\t",
            "~ешьˇ\t~етеˇ\t",
            "~етˇ\t~ютˇ\t",
            "~йˇ\t~йтеˇ\t",
            "~ющийˇ\t\t",
            "~яˇ\t",
        )),
    },
    // non_past_1_sg like пасть: 206 words.
    EndingTable {
        name: Cow::Borrowed("пасть"),
        words: 206,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~ём\t",
            "~ёшь\t~ёте\t",
            "~ёт\t~ут\t",
            "~и\t~ите\t",
            "~ущий\t~омый\t",
            "~я\t",
        )),
    },
    // non_past_1_sg like подкинуть: 204 words.
    EndingTable {
        name: Cow::Borrowed("подкинуть"),
        words: 204,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~ем\t",
            "~ешь\t~ете\t",
            "~ет\t~ут\t",
            "~ь\t~ьте\t",
            "\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like заглохнуть: 139 words.
    EndingTable {
        name: Cow::Borrowed("заглохнуть"),
        words: 139,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~ем\t",
            "~ешь\t~ете\t",
            "~ет\t~ут\t",
            "~и\t~ите\t",
            "\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like клевать: 90 words.
    EndingTable {
        name: Cow::Borrowed("клевать"),
        words: 90,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ю\t~ём\t",
            "~ёшь\t~ёте\t",
            "~ёт\t~ют\t",
            "~й\t~йте\t",
            "~ющий\t\t",
            "~я\t",
        )),
    },
    // non_past_1_sg like колоть: 86 words.
    EndingTable {
        name: Cow::Borrowed("колоть"),
        words: 86,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ю\t~ем\t",
            "~ешь\t~ете\t",
            "~ет\t~ют\t",
            "~и\t~ите\t",
            "~ющий\t\t",
            "~я\t",
        )),
    },
    // non_past_1_sg like просмотреть: 65 words.
    EndingTable {
        name: Cow::Borrowed("просмотреть"),
        words: 65,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ю\t~им\t",
            "~ишь\t~ите\t",
            "~ит\t~ят\t",
            "~и\t~ите\t",
            "\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like обтечь: 60 words.
    EndingTable {
        name: Cow::Borrowed("обтечь"),
        words: 60,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ку\t~чём\t",
            "~чёшь\t~чёте\t",
            "~чёт\t~кут\t",
            "~ки\t~ките\t",
            "~кущий\t~комый\t",
            "\t",
        )),
    },
    // non_past_1_sg like обыскать: 41 words.
    EndingTable {
        name: Cow::Borrowed("обыскать"),
        words: 41,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~щу\t~щем\t",
            "~щешь\t~щете\t",
            "~щет\t~щут\t",
            "~щи\t~щите\t",
            "~щущий\t~скаемый\t",
            "~ща\t",
        )),
    },
    // non_past_1_sg like пересидеть: 35 words.
    EndingTable {
        name: Cow::Borrowed("пересидеть"),
        words: 35,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~жу\t~дим\t",
            "~дишь\t~дите\t",
            "~дит\t~дят\t",
            "~ди\t~дите\t",
            "\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like сопрячь: 30 words.
    EndingTable {
        name: Cow::Borrowed("сопрячь"),
        words: 30,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~гу\t~жём\t",
            "~жёшь\t~жёте\t",
            "~жёт\t~гут\t",
            "~ги\t~гите\t",
            "\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like плакать: 26 words.
    EndingTable {
        name: Cow::Borrowed("плакать"),
        words: 26,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~у\t~ем\t",
            "~ешь\t~ете\t",
            "~ет\t~ут\t",
            "~ь\t~ьте\t",
            "~ущий\t\t",
            "~а\t",
        )),
    },
    // non_past_1_sg like сберечь: 16 words.
    EndingTable {
        name: Cow::Borrowed("сберечь"),
        words: 16,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~гу\t~жём\t",
            "~жёшь\t~жёте\t",
            "~жёт\t~гут\t",
            "~ги\t~гите\t",
            "~гущий\t~гомый\t",
            "\t",
        )),
    },
    // non_past_1_sg like застлать: 15 words.
    EndingTable {
        name: Cow::Borrowed("застлать"),
        words: 15,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ю\t~ем\t",
            "~ешь\t~ете\t",
            "~ет\t~ют\t",
            "~и\t~ите\t",
            "\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like отослать: 14 words.
    EndingTable {
        name: Cow::Borrowed("отослать"),
        words: 14,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ю\t~ём\t",
            "~ёшь\t~ёте\t",
            "~ёт\t~ют\t",
            "~и\t~ите\t",
            "\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like понять: 9 words.
    EndingTable {
        name: Cow::Borrowed("понять"),
        words: 9,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~уˇ\t~ёмˇ\t",
            "~ёшьˇ\t~ётеˇ\t",
            "~ётˇ\t~утˇ\t",
            "~иˇ\t~итеˇ\t",
            "~ущийˇ\t\t",
            "\t",
        )),
    },
    // non_past_1_sg like внимать: 4 words.
    EndingTable {
        name: Cow::Borrowed("внимать"),
        words: 4,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~юˇ\t~емˇ\t",
            "~ешьˇ\t~етеˇ\t",
            "~етˇ\t~ютˇ\t",
            "~иˇ\t~итеˇ\t",
            "~ющийˇ\t~емыйˇ\t",
            "~яˇ\t",
        )),
    },
    // past like играть: 16,740 words.
    EndingTable {
        name: Cow::Borrowed("играть"),
        words: 16740,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~л\t~ла\t~ло\t~ли\t",
            "~вший\t~нный\t",
            "~в|~вши\t",
        )),
    },
    // past like ударить: 2,765 words.
    EndingTable {
        name: Cow::Borrowed("ударить"),
        words: 2765,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ил\t~ила\t~ило\t~или\t",
            "~ивший\t~енный\t",
            "~ив|~ивши\t",
        )),
    },
    // past like раздуть: 2,650 words.
    EndingTable {
        name: Cow::Borrowed("раздуть"),
        words: 2650,
        slot: 2,
        table: Cow::Borrowed(concat!("~л\t~ла\t~ло\t~ли\t", "~вший\t~тый\t", "~в|~вши\t",)),
    },
    // past like распуститься: 498 words.
    EndingTable {
        name: Cow::Borrowed("распуститься"),
        words: 498,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~лся\t~лась\t~лось\t~лись\t",
            "~вшийся\t\t",
            "~вшись\t",
        )),
    },
    // past like прошипеть: 379 words.
    EndingTable {
        name: Cow::Borrowed("прошипеть"),
        words: 379,
        slot: 2,
        table: Cow::Borrowed(concat!("~л\t~ла\t~ло\t~ли\t", "~вший\t\t", "~в|~вши\t",)),
    },
    // past like залипнуть: 247 words.
    EndingTable {
        name: Cow::Borrowed("залипнуть"),
        words: 247,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t~ла\t~ло\t~ли\t", "~ший\t\t", "~ши\t",)),
    },
    // past like сычевать: 174 words.
    EndingTable {
        name: Cow::Borrowed("сычевать"),
        words: 174,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~евал\t~евала\t~евало\t~евали\t",
            "~евавший\t~ёванный\t",
            "~евав|~евавши\t",
        )),
    },
    // past like заглохнуть: 59 words.
    EndingTable {
        name: Cow::Borrowed("заглохнуть"),
        words: 59,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~\t~ла\t~ло\t~ли\t",
            "~ший|~нувший\t~нутый\t",
            "~нув|~ши|~нувши\t",
        )),
    },
    // past like грызть: 28 words.
    EndingTable {
        name: Cow::Borrowed("грызть"),
        words: 28,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t~ла\t~ло\t~ли\t", "~ший\t~енный\t", "~ши\t",)),
    },
    // past like помыть: 26 words.
    EndingTable {
        name: Cow::Borrowed("помыть"),
        words: 26,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~лˇ\t~лаˇ\t~лоˇ\t~лиˇ\t",
            "~вшийˇ\t~тыйˇ\t",
            "~вˇ|~вшиˇ\t",
        )),
    },
    // past like замереть: 6 words.
    EndingTable {
        name: Cow::Borrowed("замереть"),
        words: 6,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t~ла\t~ло\t~ли\t", "~ший\t~тый\t", "~ев\t",)),
    },
    // past like обмереть: 3 words.
    EndingTable {
        name: Cow::Borrowed("обмереть"),
        words: 3,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~\t~ла\t~ло\t~ли\t",
            "~ший|~ший\t~тый\t",
            "~ев|~ши|~ши\t",
        )),
    },
];
