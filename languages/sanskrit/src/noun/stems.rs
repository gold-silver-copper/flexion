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
        cells: Cow::Borrowed(&[
            NOM_SG, INS_DU, INS_PL, DAT_DU, DAT_PL, ABL_DU, ABL_PL, LOC_PL, VOC_SG,
        ]),
    },
    Slot {
        name: Cow::Borrowed("nom_du"),
        cells: Cow::Borrowed(&[NOM_DU, NOM_PL, ACC_SG, ACC_DU, ACC_PL, VOC_DU, VOC_PL]),
    },
    Slot {
        name: Cow::Borrowed("ins_sg"),
        cells: Cow::Borrowed(&[
            INS_SG, DAT_SG, ABL_SG, GEN_SG, GEN_DU, GEN_PL, LOC_SG, LOC_DU,
        ]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 22] = [
    // nom_sg like योग: 2,005 words.
    EndingTable {
        name: Cow::Borrowed("योग"),
        words: 2005,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~ः\t",
            "~ाभ\u{94d}याम\u{94d}\t~\u{948}ः\t",
            "~ाभ\u{94d}याम\u{94d}\t~\u{947}भ\u{94d}यः\t",
            "~ाभ\u{94d}याम\u{94d}\t~\u{947}भ\u{94d}यः\t",
            "~\u{947}ष\u{941}\t",
            "~\t",
        )),
    },
    // nom_sg like साधन: 1,058 words.
    EndingTable {
        name: Cow::Borrowed("साधन"),
        words: 1058,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~म\u{94d}\t",
            "~ाभ\u{94d}याम\u{94d}\t~\u{948}ः\t",
            "~ाभ\u{94d}याम\u{94d}\t~\u{947}भ\u{94d}यः\t",
            "~ाभ\u{94d}याम\u{94d}\t~\u{947}भ\u{94d}यः\t",
            "~\u{947}ष\u{941}\t",
            "~\t",
        )),
    },
    // nom_sg like कला: 484 words.
    EndingTable {
        name: Cow::Borrowed("कला"),
        words: 484,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~ा\t",
            "~ाभ\u{94d}याम\u{94d}\t~ाभिः\t",
            "~ाभ\u{94d}याम\u{94d}\t~ाभ\u{94d}यः\t",
            "~ाभ\u{94d}याम\u{94d}\t~ाभ\u{94d}यः\t",
            "~ास\u{941}\t",
            "~\u{947}\t",
        )),
    },
    // nom_sg like गति: 378 words.
    EndingTable {
        name: Cow::Borrowed("गति"),
        words: 378,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~िः\t",
            "~िभ\u{94d}याम\u{94d}\t~िभिः\t",
            "~िभ\u{94d}याम\u{94d}\t~िभ\u{94d}यः\t",
            "~िभ\u{94d}याम\u{94d}\t~िभ\u{94d}यः\t",
            "~िष\u{941}\t",
            "~\u{947}\t",
        )),
    },
    // nom_sg like मरुत्: 44 words.
    EndingTable {
        name: Cow::Borrowed("मर\u{941}त\u{94d}"),
        words: 44,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~त\u{94d}\t",
            "~द\u{94d}भ\u{94d}याम\u{94d}\t~द\u{94d}भिः\t",
            "~द\u{94d}भ\u{94d}याम\u{94d}\t~द\u{94d}भ\u{94d}यः\t",
            "~द\u{94d}भ\u{94d}याम\u{94d}\t~द\u{94d}भ\u{94d}यः\t",
            "~त\u{94d}स\u{941}\t",
            "~त\u{94d}\t",
        )),
    },
    // nom_sg like युज्: 35 words.
    EndingTable {
        name: Cow::Borrowed("य\u{941}ज\u{94d}"),
        words: 35,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~क\u{94d}\t",
            "~ग\u{94d}भ\u{94d}याम\u{94d}\t~ग\u{94d}भिः\t",
            "~ग\u{94d}भ\u{94d}याम\u{94d}\t~ग\u{94d}भ\u{94d}यः\t",
            "~ग\u{94d}भ\u{94d}याम\u{94d}\t~ग\u{94d}भ\u{94d}यः\t",
            "~क\u{94d}ष\u{941}\t",
            "~क\u{94d}\t",
        )),
    },
    // nom_sg like धी: 21 words.
    EndingTable {
        name: Cow::Borrowed("धी"),
        words: 21,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~ः\t",
            "~भ\u{94d}याम\u{94d}\t~भिः\t",
            "~भ\u{94d}याम\u{94d}\t~भ\u{94d}यः\t",
            "~भ\u{94d}याम\u{94d}\t~भ\u{94d}यः\t",
            "~ष\u{941}\t",
            "~ः\t",
        )),
    },
    // nom_sg like ज्योतिस्: 20 words.
    EndingTable {
        name: Cow::Borrowed("ज\u{94d}योतिस\u{94d}"),
        words: 20,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~ः\t",
            "~र\u{94d}भ\u{94d}याम\u{94d}\t~र\u{94d}भिः\t",
            "~र\u{94d}भ\u{94d}याम\u{94d}\t~र\u{94d}भ\u{94d}यः\t",
            "~र\u{94d}भ\u{94d}याम\u{94d}\t~र\u{94d}भ\u{94d}यः\t",
            "~ःष\u{941}|~ष\u{94d}ष\u{941}\t",
            "~ः\t",
        )),
    },
    // nom_sg like त्विष्: 10 words.
    EndingTable {
        name: Cow::Borrowed("त\u{94d}विष\u{94d}"),
        words: 10,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~ट\u{94d}\t",
            "~ड\u{94d}भ\u{94d}याम\u{94d}\t~ड\u{94d}भिः\t",
            "~ड\u{94d}भ\u{94d}याम\u{94d}\t~ड\u{94d}भ\u{94d}यः\t",
            "~ड\u{94d}भ\u{94d}याम\u{94d}\t~ड\u{94d}भ\u{94d}यः\t",
            "~ट\u{94d}ष\u{941}\t",
            "~ट\u{94d}\t",
        )),
    },
    // nom_sg like गोपा: 9 words.
    EndingTable {
        name: Cow::Borrowed("गोपा"),
        words: 9,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~ः\t",
            "~भ\u{94d}याम\u{94d}\t~भिः\t",
            "~भ\u{94d}याम\u{94d}\t~भ\u{94d}यः\t",
            "~भ\u{94d}याम\u{94d}\t~भ\u{94d}यः\t",
            "~स\u{941}\t",
            "~ः\t",
        )),
    },
    // nom_sg like कण्ठ्य: 1 word.
    EndingTable {
        name: Cow::Borrowed("कण\u{94d}ठ\u{94d}य"),
        words: 1,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~ान\u{94d}\t",
            "~ोभ\u{94d}याम\u{94d}\t~ोभिः\t",
            "~ोभ\u{94d}याम\u{94d}\t~ोभ\u{94d}यः\t",
            "~ोभ\u{94d}याम\u{94d}\t~ोभ\u{94d}यः\t",
            "~ःस\u{941}|~स\u{94d}स\u{941}\t",
            "~न\u{94d}\t",
        )),
    },
    // nom_du like योग: 2,005 words.
    EndingTable {
        name: Cow::Borrowed("योग"),
        words: 2005,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ौ\t~ाः\t",
            "~म\u{94d}\t~ौ\t~ान\u{94d}\t",
            "~ौ\t~ाः\t",
        )),
    },
    // nom_du like साधन: 1,058 words.
    EndingTable {
        name: Cow::Borrowed("साधन"),
        words: 1058,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~\u{947}\t~ानि\t",
            "~म\u{94d}\t~\u{947}\t~ानि\t",
            "~\u{947}\t~ानि\t",
        )),
    },
    // nom_du like कला: 484 words.
    EndingTable {
        name: Cow::Borrowed("कला"),
        words: 484,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~\u{947}\t~ाः\t",
            "~ाम\u{94d}\t~\u{947}\t~ाः\t",
            "~\u{947}\t~ाः\t",
        )),
    },
    // nom_du like गति: 245 words.
    EndingTable {
        name: Cow::Borrowed("गति"),
        words: 245,
        slot: 1,
        table: Cow::Borrowed(concat!("~ी\t~यः\t", "~िम\u{94d}\t~ी\t~ीः\t", "~ी\t~यः\t",)),
    },
    // nom_du like स्वामिन्: 177 words.
    EndingTable {
        name: Cow::Borrowed("स\u{94d}वामिन\u{94d}"),
        words: 177,
        slot: 1,
        table: Cow::Borrowed(concat!("~ौ\t~ः\t", "~म\u{94d}\t~ौ\t~ः\t", "~ौ\t~ः\t",)),
    },
    // nom_du like अगो: 3 words.
    EndingTable {
        name: Cow::Borrowed("अगो"),
        words: 3,
        slot: 1,
        table: Cow::Borrowed(concat!("~वौ\t~वः\t", "~म\u{94d}\t~वौ\t~ः\t", "~वौ\t~वः\t",)),
    },
    // nom_du like कण्ठ्य: 1 word.
    EndingTable {
        name: Cow::Borrowed("कण\u{94d}ठ\u{94d}य"),
        words: 1,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ा\u{902}सौ\t~ा\u{902}सः\t",
            "~ा\u{902}सम\u{94d}\t~ा\u{902}सौ\t~सः\t",
            "~ा\u{902}सौ\t~ा\u{902}सः\t",
        )),
    },
    // ins_sg like योग: 3,063 words.
    EndingTable {
        name: Cow::Borrowed("योग"),
        words: 3063,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~\u{947}न\t",
            "~ाय\t",
            "~ात\u{94d}\t",
            "~स\u{94d}य\t~योः\t~ानाम\u{94d}\t",
            "~\u{947}\t~योः\t",
        )),
    },
    // ins_sg like कला: 484 words.
    EndingTable {
        name: Cow::Borrowed("कला"),
        words: 484,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~या\t",
            "~ाय\u{948}\t",
            "~ायाः\t",
            "~ायाः\t~योः\t~ानाम\u{94d}\t",
            "~ायाम\u{94d}\t~योः\t",
        )),
    },
    // ins_sg like अप्सस्: 309 words.
    EndingTable {
        name: Cow::Borrowed("अप\u{94d}सस\u{94d}"),
        words: 309,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ा\t",
            "~\u{947}\t",
            "~ः\t",
            "~ः\t~ोः\t~ाम\u{94d}\t",
            "~ि\t~ोः\t",
        )),
    },
    // ins_sg like गति: 245 words.
    EndingTable {
        name: Cow::Borrowed("गति"),
        words: 245,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~\u{94d}या\t",
            "~य\u{947}|~\u{94d}य\u{948}\t",
            "~\u{947}ः|~\u{94d}याः\t",
            "~\u{947}ः|~\u{94d}याः\t~\u{94d}योः\t~ीनाम\u{94d}\t",
            "~ौ|~\u{94d}याम\u{94d}\t~\u{94d}योः\t",
        )),
    },
];
