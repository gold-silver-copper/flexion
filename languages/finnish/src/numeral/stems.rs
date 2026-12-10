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
pub(super) static SLOTS: [Slot<'static>; 5] = [
    Slot {
        name: Cow::Borrowed("lemma"),
        cells: Cow::Borrowed(&[NOM_SG, INS_SG]),
    },
    Slot {
        name: Cow::Borrowed("nom_pl"),
        cells: Cow::Borrowed(&[
            NOM_PL, GEN_SG, PAR_SG, ILL_SG, ADE_SG, ABL_SG, ALL_SG, ESS_SG, ESS_PL, TRA_SG, INS_PL,
            COM_PL,
        ]),
    },
    Slot {
        name: Cow::Borrowed("pl"),
        cells: Cow::Borrowed(&[GEN_PL, PAR_PL]),
    },
    Slot {
        name: Cow::Borrowed("ine_sg"),
        cells: Cow::Borrowed(&[
            INE_SG, INE_PL, ELA_SG, ELA_PL, ADE_PL, ABL_PL, ALL_PL, TRA_PL, ABE_SG, ABE_PL,
        ]),
    },
    Slot {
        name: Cow::Borrowed("ill_pl"),
        cells: Cow::Borrowed(&[ILL_PL]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 7] = [
    // nom_pl like sentiljoona: 35 words.
    EndingTable {
        name: Cow::Borrowed("sentiljoona"),
        words: 35,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~at\t",
            "~an\t",
            "~aA\t",
            "~aAn\t",
            "~allA\t",
            "~altA\t",
            "~alle\t",
            "~anA\t~inA\t",
            "~aksi\t",
            "~in\t",
            "~ine\t",
        )),
    },
    // nom_pl like kaksi: 3 words.
    EndingTable {
        name: Cow::Borrowed("kaksi"),
        words: 3,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~det\t",
            "~den\t",
            "~ttA\t",
            "~teen\t",
            "~dellA\t",
            "~deltA\t",
            "~delle\t",
            "~tenA\t~sinA\t",
            "~deksi\t",
            "~sin\t",
            "~sine\t",
        )),
    },
    // nom_pl like miljardi: 3 words.
    EndingTable {
        name: Cow::Borrowed("miljardi"),
        words: 3,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~it\t",
            "~in\t",
            "~iA\t",
            "~iin\t",
            "~illA\t",
            "~iltA\t",
            "~ille\t",
            "~inA\t~einA\t",
            "~iksi\t",
            "~ein\t",
            "~eine\t",
        )),
    },
    // nom_pl like yhdes: 2 words.
    EndingTable {
        name: Cow::Borrowed("yhdes"),
        words: 2,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~nnet\t",
            "~nnen\t",
            "~ttA\t",
            "~nteen\t",
            "~nnellA\t",
            "~nneltA\t",
            "~nnelle\t",
            "~ntenA\t~nsinA\t",
            "~nneksi\t",
            "~nsin\t",
            "~nsine\t",
        )),
    },
    // nom_pl like tyhjykkä: 1 word.
    EndingTable {
        name: Cow::Borrowed("tyhjykkä"),
        words: 1,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~At\t",
            "~än\t",
            "~käA\t",
            "~käAn\t",
            "~AllA\t",
            "~AltA\t",
            "~Alle\t",
            "~känA\t~köinA\t",
            "~Aksi\t",
            "~öin\t",
            "~köine\t",
        )),
    },
    // pl like sentiljoona: 47 words.
    EndingTable {
        name: Cow::Borrowed("sentiljoona"),
        words: 47,
        slot: 2,
        table: Cow::Borrowed(concat!("~en\t", "~A\t",)),
    },
    // ine_sg like yhdes: 2 words.
    EndingTable {
        name: Cow::Borrowed("yhdes"),
        words: 2,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~nessA\t~sissA\t",
            "~nestA\t~sistA\t",
            "~sillA\t",
            "~siltA\t",
            "~sille\t",
            "~siksi\t",
            "~nettA\t~sittA\t",
        )),
    },
];
