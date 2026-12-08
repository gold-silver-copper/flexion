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
            NOM_PL, GEN_SG, PAR_SG, INE_SG, INE_PL, ELA_SG, ELA_PL, ILL_SG, ADE_SG, ADE_PL, ABL_SG,
            ABL_PL, ALL_SG, ALL_PL, ESS_SG, TRA_SG, TRA_PL, ABE_SG, ABE_PL, INS_PL,
        ]),
    },
    Slot {
        name: Cow::Borrowed("pl"),
        cells: Cow::Borrowed(&[GEN_PL, PAR_PL]),
    },
    Slot {
        name: Cow::Borrowed("ill_pl"),
        cells: Cow::Borrowed(&[ILL_PL]),
    },
    Slot {
        name: Cow::Borrowed("pl_"),
        cells: Cow::Borrowed(&[ESS_PL, COM_PL]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 9] = [
    // nom_pl like sentiljoona: 35 words.
    EndingTable {
        name: Cow::Borrowed("sentiljoona"),
        words: 35,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~at\t",
            "~an\t",
            "~aA\t",
            "~assA\t~issA\t",
            "~astA\t~istA\t",
            "~aAn\t",
            "~allA\t~illA\t",
            "~altA\t~iltA\t",
            "~alle\t~ille\t",
            "~anA\t",
            "~aksi\t~iksi\t",
            "~attA\t~ittA\t",
            "~in\t",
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
            "~dessA\t~sissA\t",
            "~destA\t~sistA\t",
            "~teen\t",
            "~dellA\t~sillA\t",
            "~deltA\t~siltA\t",
            "~delle\t~sille\t",
            "~tenA\t",
            "~deksi\t~siksi\t",
            "~dettA\t~sittA\t",
            "~sin\t",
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
            "~issA\t~eissA\t",
            "~istA\t~eistA\t",
            "~iin\t",
            "~illA\t~eillA\t",
            "~iltA\t~eiltA\t",
            "~ille\t~eille\t",
            "~inA\t",
            "~iksi\t~eiksi\t",
            "~ittA\t~eittA\t",
            "~ein\t",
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
            "~nnessA\t~nsissA\t",
            "~nnestA\t~nsistA\t",
            "~nteen\t",
            "~nnellA\t~nsillA\t",
            "~nneltA\t~nsiltA\t",
            "~nnelle\t~nsille\t",
            "~ntenA\t",
            "~nneksi\t~nsiksi\t",
            "~nnettA\t~nsittA\t",
            "~nsin\t",
        )),
    },
    // nom_pl like kaks: 1 word.
    EndingTable {
        name: Cow::Borrowed("kaks"),
        words: 1,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~het\t",
            "~hen|~he\t",
            "~htA|~ht\t",
            "~hessA|~hes\t~ksissa|~ksis\t",
            "~hestA|~hest\t~ksista|~ksist\t",
            "~hteen|~htee\t",
            "~hellA|~hel\t~ksilla|~ksil\t",
            "~heltA|~helt\t~ksilta|~ksilt\t",
            "~helle\t~ksille\t",
            "~htenA\t",
            "~heksi|~heks\t~ksiksi|~ksiks\t",
            "\t\t",
            "~ksin\t",
        )),
    },
    // nom_pl like seitsen: 1 word.
    EndingTable {
        name: Cow::Borrowed("seitsen"),
        words: 1,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~mät\t",
            "~män\t",
            "~ntA\t",
            "~mässA\t~missA\t",
            "~mästA\t~mistA\t",
            "~mään\t",
            "~mällA\t~millA\t",
            "~mältA\t~miltA\t",
            "~mälle\t~mille\t",
            "~mänA\t",
            "~mäksi\t~miksi\t",
            "~mättA\t~mittA\t",
            "~min\t",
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
            "~AssA\t~öissA\t",
            "~AstA\t~öistA\t",
            "~käAn\t",
            "~AllA\t~öillA\t",
            "~AltA\t~öiltA\t",
            "~Alle\t~öille\t",
            "~känA\t",
            "~Aksi\t~öiksi\t",
            "~AttA\t~öittA\t",
            "~öin\t",
        )),
    },
    // pl like sentiljoona: 48 words.
    EndingTable {
        name: Cow::Borrowed("sentiljoona"),
        words: 48,
        slot: 2,
        table: Cow::Borrowed(concat!("~en\t", "~A\t",)),
    },
    // pl_ like sentiljoona: 53 words.
    EndingTable {
        name: Cow::Borrowed("sentiljoona"),
        words: 53,
        slot: 4,
        table: Cow::Borrowed(concat!("~A\t", "~e\t",)),
    },
];
