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
        cells: Cow::Borrowed(&[NOM_PL, VOC_PL]),
    },
    Slot {
        name: Cow::Borrowed("gen_sg"),
        cells: Cow::Borrowed(&[
            GEN_SG, GEN_PL, DAT_SG, DAT_PL, ACC_PL, INS_SG, INS_PL, LOC_SG, LOC_PL, VOC_SG,
        ]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 25] = [
    // lemma like zachariasz: 7,425 words.
    EndingTable {
        name: Cow::Borrowed("zachariasz"),
        words: 7425,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~a\t",)),
    },
    // lemma like dąbrowa: 2,561 words.
    EndingTable {
        name: Cow::Borrowed("dąbrowa"),
        words: 2561,
        slot: 0,
        table: Cow::Borrowed(concat!("~a\t", "~ę\t",)),
    },
    // lemma like birmingham: 1,013 words.
    EndingTable {
        name: Cow::Borrowed("birmingham"),
        words: 1013,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t",)),
    },
    // lemma like lipowiec: 184 words.
    EndingTable {
        name: Cow::Borrowed("lipowiec"),
        words: 184,
        slot: 0,
        table: Cow::Borrowed(concat!("~iec\t", "~ca\t",)),
    },
    // lemma like szczerbo: 65 words.
    EndingTable {
        name: Cow::Borrowed("szczerbo"),
        words: 65,
        slot: 0,
        table: Cow::Borrowed(concat!("~o\t", "~ę\t",)),
    },
    // lemma like noe: 10 words.
    EndingTable {
        name: Cow::Borrowed("noe"),
        words: 10,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~go\t",)),
    },
    // pl like zachariasz: 14,631 words.
    EndingTable {
        name: Cow::Borrowed("zachariasz"),
        words: 14631,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t",)),
    },
    // gen_sg like zachariasz: 6,260 words.
    EndingTable {
        name: Cow::Borrowed("zachariasz"),
        words: 6260,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owI\t~om\t",
            "~ów\t",
            "~em\t~ami\t",
            "~I\t~ach\t",
            "~I\t",
        )),
    },
    // gen_sg like zełenski: 1,168 words.
    EndingTable {
        name: Cow::Borrowed("zełenski"),
        words: 1168,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ego\t~ch\t",
            "~emI\t~m\t",
            "~ch\t",
            "~m\t~mi\t",
            "~m\t~ch\t",
            "~\t",
        )),
    },
    // gen_sg like goń: 897 words.
    EndingTable {
        name: Cow::Borrowed("goń"),
        words: 897,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~ów\t",
            "~em\t~ami\t",
            "~I\t~ach\t",
            "~I\t",
        )),
    },
    // gen_sg like birmingham: 280 words.
    EndingTable {
        name: Cow::Borrowed("birmingham"),
        words: 280,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~I\t~ów\t",
            "~owI\t~om\t",
            "~y\t",
            "~em\t~ami\t",
            "~ie\t~ach\t",
            "~ie\t",
        )),
    },
    // gen_sg like lipowiec: 184 words.
    EndingTable {
        name: Cow::Borrowed("lipowiec"),
        words: 184,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owI\t~om\t",
            "~ów\t",
            "~em\t~ami\t",
            "~I\t~ach\t",
            "~ze\t",
        )),
    },
    // gen_sg like boniec: 154 words.
    EndingTable {
        name: Cow::Borrowed("boniec"),
        words: 154,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~ów\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~ze\t",
        )),
    },
    // gen_sg like aleksandrów: 113 words.
    EndingTable {
        name: Cow::Borrowed("aleksandrów"),
        words: 113,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~y\t",
            "~em\t~ami\t",
            "~Ie\t~ach\t",
            "~Ie\t",
        )),
    },
    // gen_sg like horacy: 83 words.
    EndingTable {
        name: Cow::Borrowed("horacy"),
        words: 83,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ego\t~ych\t",
            "~emI\t~ym\t",
            "~ych\t",
            "~ym\t~ymi\t",
            "~ym\t~ych\t",
            "~y\t",
        )),
    },
    // gen_sg like buk: 50 words.
    EndingTable {
        name: Cow::Borrowed("buk"),
        words: 50,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~u\t\t", "~owI\t\t", "\t", "~iem\t\t", "~u\t\t", "~u\t",
        )),
    },
    // gen_sg like głów: 38 words.
    EndingTable {
        name: Cow::Borrowed("głów"),
        words: 38,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~ów\t",
            "~em\t~ami\t",
            "~ie\t~ach\t",
            "~ie\t",
        )),
    },
    // gen_sg like świętokrzyskie: 17 words.
    EndingTable {
        name: Cow::Borrowed("świętokrzyskie"),
        words: 17,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~go\t\t", "~mu\t\t", "\t", "~m\t\t", "~m\t\t", "~\t",
        )),
    },
    // gen_sg like wesoła: 14 words.
    EndingTable {
        name: Cow::Borrowed("wesoła"),
        words: 14,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ej\t~ych\t",
            "~ej\t~ym\t",
            "~e\t",
            "~ą\t~ymi\t",
            "~ej\t~ych\t",
            "~a\t",
        )),
    },
    // gen_sg like stasiek: 11 words.
    EndingTable {
        name: Cow::Borrowed("stasiek"),
        words: 11,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~ów\t",
            "~iem\t~ami\t",
            "~u\t~ach\t",
            "~u\t",
        )),
    },
    // gen_sg like szerlok: 10 words.
    EndingTable {
        name: Cow::Borrowed("szerlok"),
        words: 10,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~ów\t",
            "~iem\t~ami\t",
            "~I\t~ach\t",
            "~I\t",
        )),
    },
    // gen_sg like bydgoszcz: 6 words.
    EndingTable {
        name: Cow::Borrowed("bydgoszcz"),
        words: 6,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~y\t\t", "~y\t\t", "\t", "~ą\t\t", "~y\t\t", "~y\t",
        )),
    },
    // gen_sg like cpn: 5 words.
    EndingTable {
        name: Cow::Borrowed("cpn"),
        words: 5,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~u\t~ów\t",
            "~owi\t~om\t",
            "~y\t",
            "~em\t~ami\t",
            "~ie\t~ach\t",
            "~ie\t",
        )),
    },
    // gen_sg like wsół: 4 words.
    EndingTable {
        name: Cow::Borrowed("wsół"),
        words: 4,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ła\t~łów\t",
            "~łowI\t~łom\t",
            "~łów\t",
            "~łem\t~łami\t",
            "~le\t~łach\t",
            "~le\t",
        )),
    },
    // gen_sg like prypeć: 4 words.
    EndingTable {
        name: Cow::Borrowed("prypeć"),
        words: 4,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t\t", "~\t\t", "\t", "~ą\t\t", "~\t\t", "~\t",)),
    },
];
