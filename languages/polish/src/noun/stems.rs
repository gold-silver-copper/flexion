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
pub(super) static SLOTS: [Slot<'static>; 2] = [
    Slot {
        name: Cow::Borrowed("lemma"),
        cells: Cow::Borrowed(&[NOM_SG, ACC_SG]),
    },
    Slot {
        name: Cow::Borrowed("gen_sg"),
        cells: Cow::Borrowed(&[
            NOM_PL, GEN_SG, GEN_PL, DAT_SG, DAT_PL, ACC_PL, INS_SG, INS_PL, LOC_SG, LOC_PL, VOC_SG,
            VOC_PL,
        ]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 33] = [
    // lemma like obraz: 17,256 words.
    EndingTable {
        name: Cow::Borrowed("obraz"),
        words: 17256,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~\t",)),
    },
    // lemma like babka: 11,589 words.
    EndingTable {
        name: Cow::Borrowed("babka"),
        words: 11589,
        slot: 0,
        table: Cow::Borrowed(concat!("~a\t", "~ę\t",)),
    },
    // lemma like gospodarz: 3,966 words.
    EndingTable {
        name: Cow::Borrowed("gospodarz"),
        words: 3966,
        slot: 0,
        table: Cow::Borrowed(concat!("~\t", "~a\t",)),
    },
    // lemma like radny: 226 words.
    EndingTable {
        name: Cow::Borrowed("radny"),
        words: 226,
        slot: 0,
        table: Cow::Borrowed(concat!("~y\t", "~ego\t",)),
    },
    // lemma like uczeń: 3 words.
    EndingTable {
        name: Cow::Borrowed("uczeń"),
        words: 3,
        slot: 0,
        table: Cow::Borrowed(concat!("~eń\t", "~nia\t",)),
    },
    // gen_sg like obraz: 4,308 words.
    EndingTable {
        name: Cow::Borrowed("obraz"),
        words: 4308,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~y\t",
            "~u\t~ów\t",
            "~owi\t~om\t",
            "\t",
            "~em\t~ami\t",
            "~ie\t~ach\t",
            "~ie\t~y\t",
        )),
    },
    // gen_sg like język: 2,156 words.
    EndingTable {
        name: Cow::Borrowed("język"),
        words: 2156,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~i\t",
            "~a\t~ów\t",
            "~owi\t~om\t",
            "\t",
            "~iem\t~ami\t",
            "~u\t~ach\t",
            "~u\t~i\t",
        )),
    },
    // gen_sg like sieć: 1,449 words.
    EndingTable {
        name: Cow::Borrowed("sieć"),
        words: 1449,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~\t",
            "~\t~\t",
            "~\t~om\t",
            "\t",
            "~ą\t~ami\t",
            "~\t~ach\t",
            "~\t~\t",
        )),
    },
    // gen_sg like gospodarz: 1,053 words.
    EndingTable {
        name: Cow::Borrowed("gospodarz"),
        words: 1053,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~a\t~y\t",
            "~owi\t~om\t",
            "\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~u\t~e\t",
        )),
    },
    // gen_sg like garniec: 540 words.
    EndingTable {
        name: Cow::Borrowed("garniec"),
        words: 540,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~a\t~ów\t",
            "~owi\t~om\t",
            "\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~u\t~e\t",
        )),
    },
    // gen_sg like wybór: 210 words.
    EndingTable {
        name: Cow::Borrowed("wybór"),
        words: 210,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~y\t",
            "~u\t~ów\t",
            "~owi\t~om\t",
            "\t",
            "~em\t~ami\t",
            "~ze\t~ach\t",
            "~ze\t~y\t",
        )),
    },
    // gen_sg like chłopiec: 197 words.
    EndingTable {
        name: Cow::Borrowed("chłopiec"),
        words: 197,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~y\t",
            "~a\t~ów\t",
            "~owi\t~om\t",
            "\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~ze\t~y\t",
        )),
    },
    // gen_sg like grzebień: 170 words.
    EndingTable {
        name: Cow::Borrowed("grzebień"),
        words: 170,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~a\t~\t",
            "~owi\t~om\t",
            "\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~u\t~e\t",
        )),
    },
    // gen_sg like radny: 150 words.
    EndingTable {
        name: Cow::Borrowed("radny"),
        words: 150,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~i\t",
            "~ego\t~ych\t",
            "~emu\t~ym\t",
            "\t",
            "~ym\t~ymi\t",
            "~ym\t~ych\t",
            "~y\t~i\t",
        )),
    },
    // gen_sg like patron: 146 words.
    EndingTable {
        name: Cow::Borrowed("patron"),
        words: 146,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~owie\t",
            "~a\t~ów\t",
            "~owi\t~om\t",
            "\t",
            "~em\t~ami\t",
            "~ie\t~ach\t",
            "~ie\t~owie\t",
        )),
    },
    // gen_sg like stara: 136 words.
    EndingTable {
        name: Cow::Borrowed("stara"),
        words: 136,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~ej\t~ych\t",
            "~ej\t~ym\t",
            "\t",
            "~ą\t~ymi\t",
            "~ej\t~ych\t",
            "~a\t~e\t",
        )),
    },
    // gen_sg like przestrzeń: 135 words.
    EndingTable {
        name: Cow::Borrowed("przestrzeń"),
        words: 135,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~\t~\t",
            "~\t~om\t",
            "\t",
            "~ą\t~ami\t",
            "~\t~ach\t",
            "~\t~e\t",
        )),
    },
    // gen_sg like braha: 126 words.
    EndingTable {
        name: Cow::Borrowed("braha"),
        words: 126,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~hy\t",
            "~hy\t~h\t",
            "~sze\t~hom\t",
            "\t",
            "~hą\t~hami\t",
            "~sze\t~hach\t",
            "~ho\t~hy\t",
        )),
    },
    // gen_sg like bykowiec: 123 words.
    EndingTable {
        name: Cow::Borrowed("bykowiec"),
        words: 123,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~e\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~u\t~e\t",
        )),
    },
    // gen_sg like moc: 93 words.
    EndingTable {
        name: Cow::Borrowed("moc"),
        words: 93,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~y\t~y\t",
            "~y\t~om\t",
            "\t",
            "~ą\t~ami\t",
            "~y\t~ach\t",
            "~y\t~e\t",
        )),
    },
    // gen_sg like król: 62 words.
    EndingTable {
        name: Cow::Borrowed("król"),
        words: 62,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~owie\t",
            "~a\t~ów\t",
            "~owi\t~om\t",
            "\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~u\t~owie\t",
        )),
    },
    // gen_sg like robak: 62 words.
    EndingTable {
        name: Cow::Borrowed("robak"),
        words: 62,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~i\t",
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~i\t",
            "~iem\t~ami\t",
            "~u\t~ach\t",
            "~u\t~i\t",
        )),
    },
    // gen_sg like dudy: 55 words.
    EndingTable {
        name: Cow::Borrowed("dudy"),
        words: 55,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~y\t", "\t~\t", "\t~om\t", "~y\t", "\t~ami\t", "\t~ach\t", "\t~y\t",
        )),
    },
    // gen_sg like preliminaria: 45 words.
    EndingTable {
        name: Cow::Borrowed("preliminaria"),
        words: 45,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~a\t", "\t~ów\t", "\t~om\t", "~a\t", "\t~ami\t", "\t~ach\t", "\t~a\t",
        )),
    },
    // gen_sg like pokój: 37 words.
    EndingTable {
        name: Cow::Borrowed("pokój"),
        words: 37,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~je\t",
            "~ju\t~jów|~i\t",
            "~jowi\t~jom\t",
            "\t",
            "~jem\t~jami\t",
            "~ju\t~jach\t",
            "~ju\t~je\t",
        )),
    },
    // gen_sg like lis: 31 words.
    EndingTable {
        name: Cow::Borrowed("lis"),
        words: 31,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~y\t",
            "~a\t~ów\t",
            "~owi\t~om\t",
            "~y\t",
            "~em\t~ami\t",
            "~ie\t~ach\t",
            "~ie\t~y\t",
        )),
    },
    // gen_sg like dół: 21 words.
    EndingTable {
        name: Cow::Borrowed("dół"),
        words: 21,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ły\t",
            "~łu\t~łów\t",
            "~łowi\t~łom\t",
            "\t",
            "~łem\t~łami\t",
            "~le\t~łach\t",
            "~le\t~ły\t",
        )),
    },
    // gen_sg like hardcore: 9 words.
    EndingTable {
        name: Cow::Borrowed("hardcore"),
        words: 9,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "\t", "\t\t", "\t\t", "\t", "\t\t", "~\t\t", "~\t\t",
        )),
    },
    // gen_sg like obrót: 9 words.
    EndingTable {
        name: Cow::Borrowed("obrót"),
        words: 9,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~ty\t",
            "~tu\t~tów\t",
            "~towi\t~tom\t",
            "\t",
            "~tem\t~tami\t",
            "~cie\t~tach\t",
            "~cie\t~ty\t",
        )),
    },
    // gen_sg like miś: 9 words.
    EndingTable {
        name: Cow::Borrowed("miś"),
        words: 9,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~eˇ\t",
            "~aˇ\t~ówˇ\t",
            "~owiˇ\t~omˇ\t",
            "\t",
            "~emˇ\t~amiˇ\t",
            "~uˇ\t~achˇ\t",
            "~uˇ\t~eˇ\t",
        )),
    },
    // gen_sg like kleszcz: 8 words.
    EndingTable {
        name: Cow::Borrowed("kleszcz"),
        words: 8,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~a\t~y\t",
            "~owi\t~om\t",
            "~e\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~u\t~e\t",
        )),
    },
    // gen_sg like ołów: 4 words.
    EndingTable {
        name: Cow::Borrowed("ołów"),
        words: 4,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~e\t",
            "~u\t~\t",
            "~owi\t~om\t",
            "\t",
            "~em\t~ami\t",
            "~u\t~ach\t",
            "~u\t~e\t",
        )),
    },
    // gen_sg like sierpień: 4 words.
    EndingTable {
        name: Cow::Borrowed("sierpień"),
        words: 4,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~eˇ\t",
            "~aˇ\t~ˇ\t",
            "~owiˇ\t~omˇ\t",
            "\t",
            "~emˇ\t~amiˇ\t",
            "~uˇ\t~achˇ\t",
            "~uˇ\t~eˇ\t",
        )),
    },
];
