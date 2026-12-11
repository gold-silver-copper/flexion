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
pub(super) static SLOTS: [Slot<'static>; 10] = [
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
        name: Cow::Borrowed("verb_pret"),
        cells: Cow::Borrowed(&[PRET_1_PL, PRET_2_SG, PRET_2_PL, PRET_3_PL]),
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
        name: Cow::Borrowed("verb_subj2"),
        cells: Cow::Borrowed(&[SUBJ2_1_PL, SUBJ2_2_SG, SUBJ2_2_PL, SUBJ2_3_PL]),
    },
    Slot {
        name: Cow::Borrowed("participle_past"),
        cells: Cow::Borrowed(&[PARTICIPLE_PAST]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 34] = [
    // sg like machen: 3,220 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3220,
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
    // verb_pres_1_pl like machen: 3,278 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3278,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t", "~\t", "zu~\t",)),
    },
    // verb_pres_1_pl like wuzeln: 347 words.
    EndingTable {
        name: Cow::Borrowed("wuzeln"),
        words: 347,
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
    // verb_pres_3_sg like machen: 3,286 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3286,
        slot: 2,
        table: Cow::Borrowed(concat!("~st\t", "~t\t", "~st\t", "~t\t",)),
    },
    // verb_pres_3_sg like schießen: 26 words.
    EndingTable {
        name: Cow::Borrowed("schießen"),
        words: 26,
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
    // pl like machen: 3,325 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3325,
        slot: 3,
        table: Cow::Borrowed(concat!("~t\t", "~et\t", "~t\t",)),
    },
    // pl like sein: 52 words.
    EndingTable {
        name: Cow::Borrowed("sein"),
        words: 52,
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
    // verb_pret_3_sg like machen: 3,165 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3165,
        slot: 4,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t~n\t", "~st\t~t\t", "~\t~n\t",)),
    },
    // verb_pret_3_sg like heißen: 127 words.
    EndingTable {
        name: Cow::Borrowed("heißen"),
        words: 127,
        slot: 4,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t~en\t", "~st\t~t\t", "~\t~en\t",)),
    },
    // verb_pret_3_sg like schmeißen: 27 words.
    EndingTable {
        name: Cow::Borrowed("schmeißen"),
        words: 27,
        slot: 4,
        table: Cow::Borrowed(concat!(
            "~\t",
            "~\t",
            "~\t~en\t",
            "~est|~t\t~t\t",
            "~\t~en\t",
        )),
    },
    // verb_pret like machen: 3,982 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3982,
        slot: 5,
        table: Cow::Borrowed(concat!("~n\t", "~st\t~t\t", "~n\t",)),
    },
    // verb_pret like trinken: 160 words.
    EndingTable {
        name: Cow::Borrowed("trinken"),
        words: 160,
        slot: 5,
        table: Cow::Borrowed(concat!("~en\t", "~st\t~t\t", "~en\t",)),
    },
    // verb_pret like schmeißen: 27 words.
    EndingTable {
        name: Cow::Borrowed("schmeißen"),
        words: 27,
        slot: 5,
        table: Cow::Borrowed(concat!("~en\t", "~est|~t\t~t\t", "~en\t",)),
    },
    // verb_pret like altmachen: 20 words.
    EndingTable {
        name: Cow::Borrowed("altmachen"),
        words: 20,
        slot: 5,
        table: Cow::Borrowed(concat!(
            "machten ~\t",
            "machtest ~\tmachtet ~\t",
            "machten ~\t",
        )),
    },
    // verb_pret like halten: 12 words.
    EndingTable {
        name: Cow::Borrowed("halten"),
        words: 12,
        slot: 5,
        table: Cow::Borrowed(concat!("~en\t", "~est|~st\t~et\t", "~en\t",)),
    },
    // verb_pret like wiederherstellen: 4 words.
    EndingTable {
        name: Cow::Borrowed("wiederherstellen"),
        words: 4,
        slot: 5,
        table: Cow::Borrowed(concat!(
            "stellten ~\t",
            "stelltest ~\tstelltet ~\t",
            "stellten ~\t",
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
    // subj2 like machen: 3,207 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3207,
        slot: 7,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t~n\t", "~st\t~t\t", "~\t~n\t",)),
    },
    // subj2 like trinken: 104 words.
    EndingTable {
        name: Cow::Borrowed("trinken"),
        words: 104,
        slot: 7,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~e\t",
            "~e\t~en\t",
            "~est|~st\t~et|~t\t",
            "~e\t~en\t",
        )),
    },
    // verb_subj2 like machen: 3,994 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3994,
        slot: 8,
        table: Cow::Borrowed(concat!("~n\t", "~st\t~t\t", "~n\t",)),
    },
    // verb_subj2 like trinken: 104 words.
    EndingTable {
        name: Cow::Borrowed("trinken"),
        words: 104,
        slot: 8,
        table: Cow::Borrowed(concat!("~en\t", "~est|~st\t~et|~t\t", "~en\t",)),
    },
    // verb_subj2 like heißen: 52 words.
    EndingTable {
        name: Cow::Borrowed("heißen"),
        words: 52,
        slot: 8,
        table: Cow::Borrowed(concat!("~en\t", "~est\t~et|~t\t", "~en\t",)),
    },
    // verb_subj2 like schmeißen: 27 words.
    EndingTable {
        name: Cow::Borrowed("schmeißen"),
        words: 27,
        slot: 8,
        table: Cow::Borrowed(concat!("~en\t", "~est|~t\t~et|~t\t", "~en\t",)),
    },
    // verb_subj2 like altmachen: 20 words.
    EndingTable {
        name: Cow::Borrowed("altmachen"),
        words: 20,
        slot: 8,
        table: Cow::Borrowed(concat!(
            "machten ~\t",
            "machtest ~\tmachtet ~\t",
            "machten ~\t",
        )),
    },
    // verb_subj2 like wiederherstellen: 4 words.
    EndingTable {
        name: Cow::Borrowed("wiederherstellen"),
        words: 4,
        slot: 8,
        table: Cow::Borrowed(concat!(
            "stellten ~\t",
            "stelltest ~\tstelltet ~\t",
            "stellten ~\t",
        )),
    },
    // participle_past like machen: 3,173 words.
    EndingTable {
        name: Cow::Borrowed("machen"),
        words: 3173,
        slot: 9,
        table: Cow::Borrowed("ge~\t"),
    },
    // participle_past like kassieren: 1,074 words.
    EndingTable {
        name: Cow::Borrowed("kassieren"),
        words: 1074,
        slot: 9,
        table: Cow::Borrowed("~\t"),
    },
];
