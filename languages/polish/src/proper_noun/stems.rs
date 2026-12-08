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
        name: Cow::Borrowed("nom_sg"),
        cells: Cow::Borrowed(&[NOM_SG]),
    },
    Slot {
        name: Cow::Borrowed("pl"),
        cells: Cow::Borrowed(&[NOM_PL, VOC_PL]),
    },
    Slot {
        name: Cow::Borrowed("gen_sg"),
        cells: Cow::Borrowed(&[
            GEN_SG, GEN_PL, DAT_SG, DAT_PL, ACC_SG, ACC_PL, INS_SG, INS_PL, LOC_SG, LOC_PL, VOC_SG,
        ]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 17] = [
    // nom_sg like zachariasz: 15,840 words.
    EndingTable {
        name: Cow::Borrowed("zachariasz"),
        words: 15840,
        slot: 0,
        table: Cow::Borrowed("~\t"),
    },
    // pl like zachariasz: 15,472 words.
    EndingTable {
        name: Cow::Borrowed("zachariasz"),
        words: 15472,
        slot: 1,
        table: Cow::Borrowed(concat!("~\t", "~\t",)),
    },
    // gen_sg like zachariasz: 6,613 words.
    EndingTable {
        name: Cow::Borrowed("zachariasz"),
        words: 6613,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owI\t~om\t",
            "~a\t~ów\t",
            "~em\t~ami\t",
            "~I\t~ach\t",
            "~I\t",
        )),
    },
    // gen_sg like dąbrowa: 1,613 words.
    EndingTable {
        name: Cow::Borrowed("dąbrowa"),
        words: 1613,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~y\t~ów\t",
            "~ie\t~om\t",
            "~ę\t~ów\t",
            "~ą\t~ami\t",
            "~ie\t~ach\t",
            "~o\t",
        )),
    },
    // gen_sg like zełenski: 1,223 words.
    EndingTable {
        name: Cow::Borrowed("zełenski"),
        words: 1223,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ego\t~ch\t",
            "~emI\t~m\t",
            "~ego\t~ch\t",
            "~m\t~mi\t",
            "~m\t~ch\t",
            "~\t",
        )),
    },
    // gen_sg like goń: 910 words.
    EndingTable {
        name: Cow::Borrowed("goń"),
        words: 910,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~a\t~ów\t",
            "~em\t~ami\t",
            "~I\t~ach\t",
            "~I\t",
        )),
    },
    // gen_sg like lipowiec: 203 words.
    EndingTable {
        name: Cow::Borrowed("lipowiec"),
        words: 203,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owI\t~om\t",
            "~a\t~ów\t",
            "~em\t~ami\t",
            "~I\t~ach\t",
            "~ze\t",
        )),
    },
    // gen_sg like boniec: 163 words.
    EndingTable {
        name: Cow::Borrowed("boniec"),
        words: 163,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~a\t~ów\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~ze\t",
        )),
    },
    // gen_sg like horacy: 87 words.
    EndingTable {
        name: Cow::Borrowed("horacy"),
        words: 87,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ego\t~ych\t",
            "~emI\t~ym\t",
            "~ego\t~ych\t",
            "~ym\t~ymi\t",
            "~ym\t~ych\t",
            "~y\t",
        )),
    },
    // gen_sg like świętokrzyskie: 18 words.
    EndingTable {
        name: Cow::Borrowed("świętokrzyskie"),
        words: 18,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~go\t\t", "~mu\t\t", "~\t\t", "~m\t\t", "~m\t\t", "~\t",
        )),
    },
    // gen_sg like malec: 17 words.
    EndingTable {
        name: Cow::Borrowed("malec"),
        words: 17,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~a\t~ów\t",
            "~em\t~ami\t",
            "~I\t~ach\t",
            "~ze\t",
        )),
    },
    // gen_sg like stasiek: 12 words.
    EndingTable {
        name: Cow::Borrowed("stasiek"),
        words: 12,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~a\t~ów\t",
            "~iem\t~ami\t",
            "~u\t~ach\t",
            "~u\t",
        )),
    },
    // gen_sg like wsół: 11 words.
    EndingTable {
        name: Cow::Borrowed("wsół"),
        words: 11,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ła\t~łów\t",
            "~łowI\t~łom\t",
            "~ła\t~łów\t",
            "~łem\t~łami\t",
            "~le\t~łach\t",
            "~le\t",
        )),
    },
    // gen_sg like głów: 10 words.
    EndingTable {
        name: Cow::Borrowed("głów"),
        words: 10,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~a\t~ów\t",
            "~em\t~ami\t",
            "~ie\t~ach\t",
            "~ie\t",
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
            "~a\t~ów\t",
            "~iem\t~ami\t",
            "~I\t~ach\t",
            "~I\t",
        )),
    },
    // gen_sg like ania: 9 words.
    EndingTable {
        name: Cow::Borrowed("ania"),
        words: 9,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ni\t~ń\t",
            "~ni\t~niom\t",
            "~nię\t~nie\t",
            "~nią\t~niami\t",
            "~ni\t~niach\t",
            "~niI\t",
        )),
    },
    // gen_sg like bydgoszcz: 6 words.
    EndingTable {
        name: Cow::Borrowed("bydgoszcz"),
        words: 6,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~y\t\t", "~y\t\t", "~\t\t", "~ą\t\t", "~y\t\t", "~y\t",
        )),
    },
];
