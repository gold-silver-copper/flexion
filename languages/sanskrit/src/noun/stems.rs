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
pub(super) static SLOTS: [Slot<'static>; 4] = [
    Slot {
        name: Cow::Borrowed("nom_sg"),
        cells: Cow::Borrowed(&[
            NOM_SG, INS_DU, INS_PL, DAT_DU, DAT_PL, ABL_DU, ABL_PL, LOC_PL, VOC_SG,
        ]),
    },
    Slot {
        name: Cow::Borrowed("nom_du"),
        cells: Cow::Borrowed(&[NOM_DU, ACC_SG, ACC_DU, VOC_DU]),
    },
    Slot {
        name: Cow::Borrowed("pl"),
        cells: Cow::Borrowed(&[NOM_PL, ACC_PL, VOC_PL]),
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
    // nom_sg like योग: 2,111 words.
    EndingTable {
        name: Cow::Borrowed("योग"),
        words: 2111,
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
    // nom_sg like साधन: 1,104 words.
    EndingTable {
        name: Cow::Borrowed("साधन"),
        words: 1104,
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
    // nom_sg like कला: 514 words.
    EndingTable {
        name: Cow::Borrowed("कला"),
        words: 514,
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
    // nom_sg like गति: 400 words.
    EndingTable {
        name: Cow::Borrowed("गति"),
        words: 400,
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
    // nom_sg like युज्: 30 words.
    EndingTable {
        name: Cow::Borrowed("य\u{941}ज\u{94d}"),
        words: 30,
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
    // nom_sg like धी: 22 words.
    EndingTable {
        name: Cow::Borrowed("धी"),
        words: 22,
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
    // nom_sg like ज्योतिस्: 17 words.
    EndingTable {
        name: Cow::Borrowed("ज\u{94d}योतिस\u{94d}"),
        words: 17,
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
    // nom_sg like त्विष्: 16 words.
    EndingTable {
        name: Cow::Borrowed("त\u{94d}विष\u{94d}"),
        words: 16,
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
    // nom_sg like स्वर्: 7 words.
    EndingTable {
        name: Cow::Borrowed("स\u{94d}वर\u{94d}"),
        words: 7,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~ः\t",
            "~र\u{94d}भ\u{94d}याम\u{94d}\t~र\u{94d}भिः\t",
            "~र\u{94d}भ\u{94d}याम\u{94d}\t~र\u{94d}भ\u{94d}यः\t",
            "~र\u{94d}भ\u{94d}याम\u{94d}\t~र\u{94d}भ\u{94d}यः\t",
            "~र\u{94d}ष\u{941}\t",
            "~ः\t",
        )),
    },
    // nom_sg like गोपा: 6 words.
    EndingTable {
        name: Cow::Borrowed("गोपा"),
        words: 6,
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
    // nom_du like योग: 2,440 words.
    EndingTable {
        name: Cow::Borrowed("योग"),
        words: 2440,
        slot: 1,
        table: Cow::Borrowed(concat!("~ौ\t", "~म\u{94d}\t~ौ\t", "~ौ\t",)),
    },
    // nom_du like साधन: 1,104 words.
    EndingTable {
        name: Cow::Borrowed("साधन"),
        words: 1104,
        slot: 1,
        table: Cow::Borrowed(concat!("~\u{947}\t", "~म\u{94d}\t~\u{947}\t", "~\u{947}\t",)),
    },
    // nom_du like गति: 400 words.
    EndingTable {
        name: Cow::Borrowed("गति"),
        words: 400,
        slot: 1,
        table: Cow::Borrowed(concat!("~ी\t", "~िम\u{94d}\t~ी\t", "~ी\t",)),
    },
    // nom_du like जतु: 26 words.
    EndingTable {
        name: Cow::Borrowed("जत\u{941}"),
        words: 26,
        slot: 1,
        table: Cow::Borrowed(concat!("~नी\t", "~\t~नी\t", "~नी\t",)),
    },
    // nom_du like अगो: 3 words.
    EndingTable {
        name: Cow::Borrowed("अगो"),
        words: 3,
        slot: 1,
        table: Cow::Borrowed(concat!("~वौ\t", "~म\u{94d}\t~वौ\t", "~वौ\t",)),
    },
    // pl like योग: 2,111 words.
    EndingTable {
        name: Cow::Borrowed("योग"),
        words: 2111,
        slot: 2,
        table: Cow::Borrowed(concat!("~ः\t", "~न\u{94d}\t", "~ः\t",)),
    },
    // pl like साधन: 2,002 words.
    EndingTable {
        name: Cow::Borrowed("साधन"),
        words: 2002,
        slot: 2,
        table: Cow::Borrowed(concat!("~\t", "~\t", "~\t",)),
    },
    // ins_sg like योग: 3,215 words.
    EndingTable {
        name: Cow::Borrowed("योग"),
        words: 3215,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~\u{947}न\t",
            "~ाय\t",
            "~ात\u{94d}\t",
            "~स\u{94d}य\t~योः\t~ानाम\u{94d}\t",
            "~\u{947}\t~योः\t",
        )),
    },
    // ins_sg like कला: 514 words.
    EndingTable {
        name: Cow::Borrowed("कला"),
        words: 514,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~या\t",
            "~ाय\u{948}\t",
            "~ायाः\t",
            "~ायाः\t~योः\t~ानाम\u{94d}\t",
            "~ायाम\u{94d}\t~योः\t",
        )),
    },
    // ins_sg like अप्सस्: 315 words.
    EndingTable {
        name: Cow::Borrowed("अप\u{94d}सस\u{94d}"),
        words: 315,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~ा\t",
            "~\u{947}\t",
            "~ः\t",
            "~ः\t~ोः\t~ाम\u{94d}\t",
            "~ि\t~ोः\t",
        )),
    },
    // ins_sg like गति: 264 words.
    EndingTable {
        name: Cow::Borrowed("गति"),
        words: 264,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~\u{94d}या\t",
            "~य\u{947}|~\u{94d}य\u{948}\t",
            "~\u{947}ः|~\u{94d}याः\t",
            "~\u{947}ः|~\u{94d}याः\t~\u{94d}योः\t~ीनाम\u{94d}\t",
            "~ौ|~\u{94d}याम\u{94d}\t~\u{94d}योः\t",
        )),
    },
];
