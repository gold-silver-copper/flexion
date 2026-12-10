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
pub(super) static TABLES: [EndingTable<'static>; 35] = [
    // non_past_1_sg like играть: 15,998 words.
    EndingTable {
        name: Cow::Borrowed("играть"),
        words: 15998,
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
    // non_past_1_sg like тянуть: 721 words.
    EndingTable {
        name: Cow::Borrowed("тянуть"),
        words: 721,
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
    // non_past_1_sg like перевернуть: 403 words.
    EndingTable {
        name: Cow::Borrowed("перевернуть"),
        words: 403,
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
    // non_past_1_sg like топтать: 387 words.
    EndingTable {
        name: Cow::Borrowed("топтать"),
        words: 387,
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
    // non_past_1_sg like завибрировать: 344 words.
    EndingTable {
        name: Cow::Borrowed("завибрировать"),
        words: 344,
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
    // non_past_1_sg like засосать: 251 words.
    EndingTable {
        name: Cow::Borrowed("засосать"),
        words: 251,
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
    // non_past_1_sg like подкинуть: 198 words.
    EndingTable {
        name: Cow::Borrowed("подкинуть"),
        words: 198,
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
    // non_past_1_sg like стучать: 182 words.
    EndingTable {
        name: Cow::Borrowed("стучать"),
        words: 182,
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
    // non_past_1_sg like заглохнуть: 141 words.
    EndingTable {
        name: Cow::Borrowed("заглохнуть"),
        words: 141,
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
    // non_past_1_sg like идти: 130 words.
    EndingTable {
        name: Cow::Borrowed("идти"),
        words: 130,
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
    // non_past_1_sg like клевать: 85 words.
    EndingTable {
        name: Cow::Borrowed("клевать"),
        words: 85,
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
    // non_past_1_sg like колоть: 82 words.
    EndingTable {
        name: Cow::Borrowed("колоть"),
        words: 82,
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
    // non_past_1_sg like просмотреть: 62 words.
    EndingTable {
        name: Cow::Borrowed("просмотреть"),
        words: 62,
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
    // non_past_1_sg like обтечь: 57 words.
    EndingTable {
        name: Cow::Borrowed("обтечь"),
        words: 57,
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
    // non_past_1_sg like обыскать: 40 words.
    EndingTable {
        name: Cow::Borrowed("обыскать"),
        words: 40,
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
    // non_past_1_sg like пересидеть: 36 words.
    EndingTable {
        name: Cow::Borrowed("пересидеть"),
        words: 36,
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
    // non_past_1_sg like плакать: 25 words.
    EndingTable {
        name: Cow::Borrowed("плакать"),
        words: 25,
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
    // non_past_1_sg like понять: 19 words.
    EndingTable {
        name: Cow::Borrowed("понять"),
        words: 19,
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
    // non_past_1_sg like сберечь: 14 words.
    EndingTable {
        name: Cow::Borrowed("сберечь"),
        words: 14,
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
    // non_past_1_sg like отослать: 13 words.
    EndingTable {
        name: Cow::Borrowed("отослать"),
        words: 13,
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
    // non_past_1_sg like застлать: 9 words.
    EndingTable {
        name: Cow::Borrowed("застлать"),
        words: 9,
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
    // past like играть: 15,716 words.
    EndingTable {
        name: Cow::Borrowed("играть"),
        words: 15716,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~л\t~ла\t~ло\t~ли\t",
            "~вший\t~нный\t",
            "~в|~вши\t",
        )),
    },
    // past like ударить: 2,618 words.
    EndingTable {
        name: Cow::Borrowed("ударить"),
        words: 2618,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ил\t~ила\t~ило\t~или\t",
            "~ивший\t~енный\t",
            "~ив|~ивши\t",
        )),
    },
    // past like раздуть: 2,511 words.
    EndingTable {
        name: Cow::Borrowed("раздуть"),
        words: 2511,
        slot: 2,
        table: Cow::Borrowed(concat!("~л\t~ла\t~ло\t~ли\t", "~вший\t~тый\t", "~в|~вши\t",)),
    },
    // past like распуститься: 474 words.
    EndingTable {
        name: Cow::Borrowed("распуститься"),
        words: 474,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~лся\t~лась\t~лось\t~лись\t",
            "~вшийся\t\t",
            "~вшись\t",
        )),
    },
    // past like прошипеть: 353 words.
    EndingTable {
        name: Cow::Borrowed("прошипеть"),
        words: 353,
        slot: 2,
        table: Cow::Borrowed(concat!("~л\t~ла\t~ло\t~ли\t", "~вший\t\t", "~в|~вши\t",)),
    },
    // past like залипнуть: 237 words.
    EndingTable {
        name: Cow::Borrowed("залипнуть"),
        words: 237,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t~ла\t~ло\t~ли\t", "~ший\t\t", "~ши\t",)),
    },
    // past like отвоевать: 150 words.
    EndingTable {
        name: Cow::Borrowed("отвоевать"),
        words: 150,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~евал\t~евала\t~евало\t~евали\t",
            "~евавший\t~ёванный\t",
            "~евав|~евавши\t",
        )),
    },
    // past like заглохнуть: 58 words.
    EndingTable {
        name: Cow::Borrowed("заглохнуть"),
        words: 58,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~\t~ла\t~ло\t~ли\t",
            "~ший|~нувший\t~нутый\t",
            "~нув|~ши|~нувши\t",
        )),
    },
    // past like убрать: 56 words.
    EndingTable {
        name: Cow::Borrowed("убрать"),
        words: 56,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~лˇ\t~лаˇ\t~лоˇ\t~лиˇ\t",
            "~вшийˇ\t~нныйˇ\t",
            "~вˇ|~вшиˇ\t",
        )),
    },
    // past like помыть: 55 words.
    EndingTable {
        name: Cow::Borrowed("помыть"),
        words: 55,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~лˇ\t~лаˇ\t~лоˇ\t~лиˇ\t",
            "~вшийˇ\t~тыйˇ\t",
            "~вˇ|~вшиˇ\t",
        )),
    },
    // past like грызть: 27 words.
    EndingTable {
        name: Cow::Borrowed("грызть"),
        words: 27,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t~ла\t~ло\t~ли\t", "~ший\t~енный\t", "~ши\t",)),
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
