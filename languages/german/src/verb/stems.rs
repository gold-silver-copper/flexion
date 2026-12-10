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
pub(super) static SLOTS: [Slot<'static>; 9] = [
    Slot {
        name: Cow::Borrowed("sg"),
        cells: Cow::Borrowed(&[PRES_1_SG, SUBORDINATE_PRES_1_SG, IMPERATIVE_SG]),
    },
    Slot {
        name: Cow::Borrowed("verb_pres_1_pl"),
        cells: Cow::Borrowed(&[PRES_1_PL, PRES_3_PL, SUBJ1_1_PL, SUBJ1_3_PL, ZU_INFINITIVE]),
    },
    Slot {
        name: Cow::Borrowed("verb_pres_3_sg"),
        cells: Cow::Borrowed(&[
            PRES_2_SG,
            PRES_3_SG,
            SUBORDINATE_PRES_2_SG,
            SUBORDINATE_PRES_3_SG,
        ]),
    },
    Slot {
        name: Cow::Borrowed("pl"),
        cells: Cow::Borrowed(&[PRES_2_PL, SUBJ1_2_PL, IMPERATIVE_PL]),
    },
    Slot {
        name: Cow::Borrowed("verb_pret_3_sg"),
        cells: Cow::Borrowed(&[
            PRET_1_SG,
            PRET_2_SG,
            PRET_3_SG,
            SUBORDINATE_PRET_1_SG,
            SUBORDINATE_PRET_1_PL,
            SUBORDINATE_PRET_2_SG,
            SUBORDINATE_PRET_2_PL,
            SUBORDINATE_PRET_3_SG,
            SUBORDINATE_PRET_3_PL,
        ]),
    },
    Slot {
        name: Cow::Borrowed("verb"),
        cells: Cow::Borrowed(&[
            PRET_1_PL, PRET_2_PL, PRET_3_PL, SUBJ2_1_PL, SUBJ2_2_SG, SUBJ2_2_PL, SUBJ2_3_PL,
        ]),
    },
    Slot {
        name: Cow::Borrowed("lemma"),
        cells: Cow::Borrowed(&[
            SUBJ1_1_SG,
            SUBJ1_2_SG,
            SUBJ1_3_SG,
            SUBORDINATE_PRES_1_PL,
            SUBORDINATE_PRES_2_PL,
            SUBORDINATE_PRES_3_PL,
            SUBORDINATE_SUBJ1_1_SG,
            SUBORDINATE_SUBJ1_1_PL,
            SUBORDINATE_SUBJ1_2_SG,
            SUBORDINATE_SUBJ1_2_PL,
            SUBORDINATE_SUBJ1_3_SG,
            SUBORDINATE_SUBJ1_3_PL,
            INFINITIVE,
            PARTICIPLE_PRES,
        ]),
    },
    Slot {
        name: Cow::Borrowed("subj2"),
        cells: Cow::Borrowed(&[
            SUBJ2_1_SG,
            SUBJ2_3_SG,
            SUBORDINATE_SUBJ2_1_SG,
            SUBORDINATE_SUBJ2_1_PL,
            SUBORDINATE_SUBJ2_2_SG,
            SUBORDINATE_SUBJ2_2_PL,
            SUBORDINATE_SUBJ2_3_SG,
            SUBORDINATE_SUBJ2_3_PL,
        ]),
    },
    Slot {
        name: Cow::Borrowed("participle_past"),
        cells: Cow::Borrowed(&[PARTICIPLE_PAST]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 28] = [
    // sg like machen: 3,249 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3249,
        slot: 0,
        table: Cow::Borrowed(concat!("~e\t", "~e\t", "~|~e\t",)),
    },
    // sg like sein: 36 words.
    EndingTable {
        name: Cow::Borrowed("sein"),
        words: 36,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t",)),
    },
    // sg like altmachen: 20 words.
    EndingTable {
        name: Cow::Borrowed("altmachen"),
        words: 20,
        slot: 0,
        table: Cow::Borrowed(concat!("mache ~\t", "~mache\t", "mach ~\t",)),
    },
    // sg like dürfen: 3 words.
    EndingTable {
        name: Cow::Borrowed("dürfen"),
        words: 3,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t", "\t",)),
    },
    // verb_pres_1_pl like machen: 3,324 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3324,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t", "zu~\t",)),
    },
    // verb_pres_1_pl like wuzeln: 349 words.
    EndingTable {
        name: Cow::Borrowed("wuzeln"),
        words: 349,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t", "\t",)),
    },
    // verb_pres_1_pl like gaberln: 10 words.
    EndingTable {
        name: Cow::Borrowed("gaberln"),
        words: 10,
        slot: 1,
        table: Cow::Borrowed(concat!("~n\t", "~n\t", "~en\t", "~en\t", "\t",)),
    },
    // verb_pres_3_sg like machen: 3,308 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3308,
        slot: 2,
        table: Cow::Borrowed(concat!("~st\t", "~t\t", "~st\t", "~t\t",)),
    },
    // verb_pres_3_sg like sehen: 36 words.
    EndingTable {
        name: Cow::Borrowed("sehen"),
        words: 36,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t",)),
    },
    // verb_pres_3_sg like halten: 15 words.
    EndingTable {
        name: Cow::Borrowed("halten"),
        words: 15,
        slot: 2,
        table: Cow::Borrowed(concat!("~st\t", "~\t", "~st\t", "~\t",)),
    },
    // pl like machen: 3,359 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3359,
        slot: 3,
        table: Cow::Borrowed(concat!("~t\t", "~et\t", "~t\t",)),
    },
    // pl like sein: 55 words.
    EndingTable {
        name: Cow::Borrowed("sein"),
        words: 55,
        slot: 3,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t",)),
    },
    // pl like altmachen: 20 words.
    EndingTable {
        name: Cow::Borrowed("altmachen"),
        words: 20,
        slot: 3,
        table: Cow::Borrowed(concat!("macht ~\t", "machet ~\t", "macht ~\t",)),
    },
    // pl like wiederherstellen: 4 words.
    EndingTable {
        name: Cow::Borrowed("wiederherstellen"),
        words: 4,
        slot: 3,
        table: Cow::Borrowed(concat!("stellt ~\t", "stellet ~\t", "stellt ~\t",)),
    },
    // verb_pret_3_sg like machen: 3,184 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3184,
        slot: 4,
        table: Cow::Borrowed(concat!(
            "~\t",
            "~st\t",
            "~\t",
            "~\t~n\t",
            "~st\t~t\t",
            "~\t~n\t",
        )),
    },
    // verb_pret_3_sg like schmelzen: 105 words.
    EndingTable {
        name: Cow::Borrowed("schmelzen"),
        words: 105,
        slot: 4,
        table: Cow::Borrowed(concat!(
            "~\t",
            "~st\t",
            "~\t",
            "~\t~en\t",
            "~st\t~t\t",
            "~\t~en\t",
        )),
    },
    // verb_pret_3_sg like schmeißen: 34 words.
    EndingTable {
        name: Cow::Borrowed("schmeißen"),
        words: 34,
        slot: 4,
        table: Cow::Borrowed(concat!(
            "~\t",
            "~est|~t\t",
            "~\t",
            "~\t~en\t",
            "~est|~t\t~t\t",
            "~\t~en\t",
        )),
    },
    // verb like machen: 4,005 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 4005,
        slot: 5,
        table: Cow::Borrowed(concat!("~n\t", "~t\t", "~n\t", "~n\t", "~st\t~t\t", "~n\t",)),
    },
    // verb like greifen: 36 words.
    EndingTable {
        name: Cow::Borrowed("greifen"),
        words: 36,
        slot: 5,
        table: Cow::Borrowed(concat!(
            "~en\t",
            "~t\t",
            "~en\t",
            "~en\t",
            "~est|~st\t~et|~t\t",
            "~en\t",
        )),
    },
    // verb like altmachen: 20 words.
    EndingTable {
        name: Cow::Borrowed("altmachen"),
        words: 20,
        slot: 5,
        table: Cow::Borrowed(concat!(
            "machten ~\t",
            "machtet ~\t",
            "machten ~\t",
            "machten ~\t",
            "machtest ~\tmachtet ~\t",
            "machten ~\t",
        )),
    },
    // verb like schmeißen: 19 words.
    EndingTable {
        name: Cow::Borrowed("schmeißen"),
        words: 19,
        slot: 5,
        table: Cow::Borrowed(concat!(
            "~en\t",
            "~t\t",
            "~en\t",
            "~en\t",
            "~est|~t\t~et|~t\t",
            "~en\t",
        )),
    },
    // verb like ziehen: 5 words.
    EndingTable {
        name: Cow::Borrowed("ziehen"),
        words: 5,
        slot: 5,
        table: Cow::Borrowed(concat!(
            "~ogen\t",
            "~ogt\t",
            "~ogen\t",
            "~ögen\t",
            "~ögest|~ögst\t~öget|~ögt\t",
            "~ögen\t",
        )),
    },
    // verb like wiederherstellen: 4 words.
    EndingTable {
        name: Cow::Borrowed("wiederherstellen"),
        words: 4,
        slot: 5,
        table: Cow::Borrowed(concat!(
            "stellten ~\t",
            "stelltet ~\t",
            "stellten ~\t",
            "stellten ~\t",
            "stelltest ~\tstelltet ~\t",
            "stellten ~\t",
        )),
    },
    // verb like kiesen: 2 words.
    EndingTable {
        name: Cow::Borrowed("kiesen"),
        words: 2,
        slot: 5,
        table: Cow::Borrowed(concat!(
            "~oren\t",
            "~ort\t",
            "~oren\t",
            "~ören\t",
            "~örest|~örst\t~öret|~ört\t",
            "~ören\t",
        )),
    },
    // lemma like gaberln: 10 words.
    EndingTable {
        name: Cow::Borrowed("gaberln"),
        words: 10,
        slot: 6,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~est\t",
            "~e\t",
            "~n\t",
            "~t\t",
            "~n\t",
            "~e\t~en\t",
            "~est\t~et\t",
            "~e\t~en\t",
            "~n\t",
            "~nd\t",
        )),
    },
    // subj2 like machen: 3,206 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3206,
        slot: 7,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t~n\t", "~st\t~t\t", "~\t~n\t",)),
    },
    // participle_past like machen: 3,218 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3218,
        slot: 8,
        table: Cow::Borrowed("ge~\t"),
    },
    // participle_past like kassieren: 1,073 words.
    EndingTable {
        name: Cow::Borrowed("kassieren"),
        words: 1073,
        slot: 8,
        table: Cow::Borrowed("~\t"),
    },
];
