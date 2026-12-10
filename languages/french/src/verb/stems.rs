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
pub(super) static SLOTS: [Slot<'static>; 6] = [
    Slot {
        name: Cow::Borrowed("verb_pres_1_sg"),
        cells: Cow::Borrowed(&[PRES_1_SG, PRES_2_SG, PRES_3_SG, IMPERATIVE_TU]),
    },
    Slot {
        name: Cow::Borrowed("verb_pres_1_pl"),
        cells: Cow::Borrowed(&[
            PRES_1_PL,
            PRES_2_PL,
            IMPF_1_SG,
            IMPF_1_PL,
            IMPF_2_SG,
            IMPF_2_PL,
            IMPF_3_SG,
            IMPF_3_PL,
            SUBJ_1_PL,
            SUBJ_2_PL,
            IMPERATIVE_NOUS,
            IMPERATIVE_VOUS,
            PARTICIPLE_PRES,
        ]),
    },
    Slot {
        name: Cow::Borrowed("verb_"),
        cells: Cow::Borrowed(&[PRES_3_PL, SUBJ_1_SG, SUBJ_2_SG, SUBJ_3_SG, SUBJ_3_PL]),
    },
    Slot {
        name: Cow::Borrowed("verb_past_1_sg"),
        cells: Cow::Borrowed(&[
            PAST_1_SG,
            PAST_1_PL,
            PAST_2_SG,
            PAST_2_PL,
            PAST_3_SG,
            PAST_3_PL,
            SUBJ_IMPF_1_SG,
            SUBJ_IMPF_1_PL,
            SUBJ_IMPF_2_SG,
            SUBJ_IMPF_2_PL,
            SUBJ_IMPF_3_SG,
            SUBJ_IMPF_3_PL,
            PARTICIPLE_PAST,
        ]),
    },
    Slot {
        name: Cow::Borrowed("verb"),
        cells: Cow::Borrowed(&[
            FUT_1_SG, FUT_1_PL, FUT_2_SG, FUT_2_PL, FUT_3_SG, FUT_3_PL, COND_1_SG, COND_1_PL,
            COND_2_SG, COND_2_PL, COND_3_SG, COND_3_PL,
        ]),
    },
    Slot {
        name: Cow::Borrowed("infinitive"),
        cells: Cow::Borrowed(&[INFINITIVE]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 23] = [
    // verb_pres_1_sg like passer: 5,778 words.
    EndingTable {
        name: Cow::Borrowed("passer"),
        words: 5778,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~s\t", "~\t", "~\t",)),
    },
    // verb_pres_1_sg like établir: 566 words.
    EndingTable {
        name: Cow::Borrowed("établir"),
        words: 566,
        slot: 0,
        table: Cow::Borrowed(concat!("~s\t", "~s\t", "~t\t", "~s\t",)),
    },
    // verb_pres_1_sg like rendre: 111 words.
    EndingTable {
        name: Cow::Borrowed("rendre"),
        words: 111,
        slot: 0,
        table: Cow::Borrowed(concat!("~s\t", "~s\t", "~\t", "~s\t",)),
    },
    // verb_pres_1_sg like connaître: 14 words.
    EndingTable {
        name: Cow::Borrowed("connaître"),
        words: 14,
        slot: 0,
        table: Cow::Borrowed(concat!("~is\t", "~is\t", "~ît\t", "~is\t",)),
    },
    // verb_pres_1_sg like valoir: 9 words.
    EndingTable {
        name: Cow::Borrowed("valoir"),
        words: 9,
        slot: 0,
        table: Cow::Borrowed(concat!("~x\t", "~x\t", "~t\t", "~x\t",)),
    },
    // verb_pres_1_sg like asseoir: 4 words.
    EndingTable {
        name: Cow::Borrowed("asseoir"),
        words: 4,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~ois|~ieds\t",
            "~ois|~ieds\t",
            "~oit|~ied\t",
            "~ois|~ieds\t",
        )),
    },
    // verb_pres_1_pl like passer: 6,538 words.
    EndingTable {
        name: Cow::Borrowed("passer"),
        words: 6538,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ons\t",
            "~ez\t",
            "~ais\t~ions\t",
            "~ais\t\t",
            "~ait\t~aient\t",
            "~ions\t",
            "~iez\t",
            "~ons\t~ez\t",
            "~ant\t",
        )),
    },
    // verb_ like passer: 6,467 words.
    EndingTable {
        name: Cow::Borrowed("passer"),
        words: 6467,
        slot: 2,
        table: Cow::Borrowed(concat!("~nt\t", "~\t", "~s\t", "~\t~nt\t",)),
    },
    // verb_ like valoir: 9 words.
    EndingTable {
        name: Cow::Borrowed("valoir"),
        words: 9,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~lent\t",
            "~ille\t",
            "~illes\t",
            "~ille\t~illent\t",
        )),
    },
    // verb_past_1_sg like passer: 5,827 words.
    EndingTable {
        name: Cow::Borrowed("passer"),
        words: 5827,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~ai\t~âmes\t",
            "~as\t\t",
            "~a\t~èrent\t",
            "~asse\t~assions\t",
            "~asses\t~assiez\t",
            "~ât\t~assent\t",
            "~é\t",
        )),
    },
    // verb_past_1_sg like badger: 389 words.
    EndingTable {
        name: Cow::Borrowed("badger"),
        words: 389,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~aiˇ\t~âmesˇ\t",
            "~asˇ\t\t",
            "~aˇ\t~èrentˇ\t",
            "~asseˇ\t~assionsˇ\t",
            "~assesˇ\t~assiezˇ\t",
            "~âtˇ\t~assentˇ\t",
            "~éˇ\t",
        )),
    },
    // verb_past_1_sg like établir: 348 words.
    EndingTable {
        name: Cow::Borrowed("établir"),
        words: 348,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~is\t~îmes\t",
            "~is\t\t",
            "~it\t~irent\t",
            "~isse\t~issions\t",
            "~isses\t~issiez\t",
            "~ît\t~issent\t",
            "~i\t",
        )),
    },
    // verb_past_1_sg like paitre: 90 words.
    EndingTable {
        name: Cow::Borrowed("paitre"),
        words: 90,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~us\t~ûmes\t",
            "~us\t\t",
            "~ut\t~urent\t",
            "~usse\t~ussions\t",
            "~usses\t~ussiez\t",
            "~ût\t~ussent\t",
            "~u\t",
        )),
    },
    // verb_past_1_sg like rendre: 86 words.
    EndingTable {
        name: Cow::Borrowed("rendre"),
        words: 86,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~is\t~îmes\t",
            "~is\t\t",
            "~it\t~irent\t",
            "~isse\t~issions\t",
            "~isses\t~issiez\t",
            "~ît\t~issent\t",
            "~u\t",
        )),
    },
    // verb_past_1_sg like réduire: 46 words.
    EndingTable {
        name: Cow::Borrowed("réduire"),
        words: 46,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~sis\t~sîmes\t",
            "~sis\t\t",
            "~sit\t~sirent\t",
            "~sisse\t~sissions\t",
            "~sisses\t~sissiez\t",
            "~sît\t~sissent\t",
            "~t\t",
        )),
    },
    // verb_past_1_sg like remettre: 39 words.
    EndingTable {
        name: Cow::Borrowed("remettre"),
        words: 39,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~is\t~îmes\t",
            "~is\t\t",
            "~it\t~irent\t",
            "~isse\t~issions\t",
            "~isses\t~issiez\t",
            "~ît\t~issent\t",
            "~is\t",
        )),
    },
    // verb_past_1_sg like faire: 11 words.
    EndingTable {
        name: Cow::Borrowed("faire"),
        words: 11,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~is\t~îmes\t",
            "~is\t\t",
            "~it\t~irent\t",
            "~isse\t~issions\t",
            "~isses\t~issiez\t",
            "~ît\t~issent\t",
            "~ait\t",
        )),
    },
    // verb_past_1_sg like dissoudre: 7 words.
    EndingTable {
        name: Cow::Borrowed("dissoudre"),
        words: 7,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~lus\t~lûmes\t",
            "~lus\t\t",
            "~lut\t~lurent\t",
            "~lusse\t~lussions\t",
            "~lusses\t~lussiez\t",
            "~lût\t~lussent\t",
            "~us\t",
        )),
    },
    // verb_past_1_sg like inclure: 5 words.
    EndingTable {
        name: Cow::Borrowed("inclure"),
        words: 5,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~us\t~ûmes\t",
            "~us\t\t",
            "~ut\t~urent\t",
            "~usse\t~ussions\t",
            "~usses\t~ussiez\t",
            "~ût\t~ussent\t",
            "~us\t",
        )),
    },
    // verb_past_1_sg like ouïr: 5 words.
    EndingTable {
        name: Cow::Borrowed("ouïr"),
        words: 5,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~s\t~mes\t",
            "~s\t\t",
            "~t\t~rent\t",
            "~sse\t~ssions\t",
            "~sses\t~ssiez\t",
            "~t\t~ssent\t",
            "~\t",
        )),
    },
    // verb_past_1_sg like arguër: 1 word.
    EndingTable {
        name: Cow::Borrowed("arguër"),
        words: 1,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~üai\t~üâmes\t",
            "~üas\t\t",
            "~üa\t~üèrent|~uërent\t",
            "~üasse\t~üassions\t",
            "~üasses\t~üassiez\t",
            "~üât\t~üassent\t",
            "~üé\t",
        )),
    },
    // verb like passer: 6,458 words.
    EndingTable {
        name: Cow::Borrowed("passer"),
        words: 6458,
        slot: 4,
        table: Cow::Borrowed(concat!(
            "~ai\t~ons\t",
            "~as\t~ez\t",
            "~a\t~ont\t",
            "\t~ions\t",
            "~ais\t~iez\t",
            "\t\t",
        )),
    },
    // verb like badger: 389 words.
    EndingTable {
        name: Cow::Borrowed("badger"),
        words: 389,
        slot: 4,
        table: Cow::Borrowed(concat!(
            "~aiˇ\t~onsˇ\t",
            "~asˇ\t~ezˇ\t",
            "~aˇ\t~ontˇ\t",
            "\t~ionsˇ\t",
            "~aisˇ\t~iezˇ\t",
            "\t\t",
        )),
    },
];
