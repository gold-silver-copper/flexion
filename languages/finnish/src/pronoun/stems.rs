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
        name: Cow::Borrowed("nom_pl"),
        cells: Cow::Borrowed(&[
            NOM_PL, GEN_SG, INE_SG, ELA_SG, ADE_SG, ABL_SG, ALL_SG, ALL_PL, TRA_SG, TRA_PL, ABE_SG,
            COM_PL,
        ]),
    },
    Slot {
        name: Cow::Borrowed("gen_pl"),
        cells: Cow::Borrowed(&[
            GEN_PL, PAR_SG, PAR_PL, INE_PL, ELA_PL, ILL_SG, ILL_PL, ADE_PL, ABL_PL, ESS_SG, ESS_PL,
            ABE_PL, INS_PL,
        ]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 11] = [
    // nom_sg like kuka: 78 words.
    EndingTable {
        name: Cow::Borrowed("kuka"),
        words: 78,
        slot: 0,
        table: Cow::Borrowed("~\t"),
    },
    // nom_pl like toinen: 7 words.
    EndingTable {
        name: Cow::Borrowed("toinen"),
        words: 7,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~et\t",
            "~en\t",
            "~essA\t",
            "~estA\t",
            "~ellA\t",
            "~eltA\t",
            "~ellV\t~ille\t",
            "~eksi\t~iksi\t",
            "~ettA\t",
            "~ine\t",
        )),
    },
    // nom_pl like meikä: 7 words.
    EndingTable {
        name: Cow::Borrowed("meikä"),
        words: 7,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "\t", "~n\t", "~ssA\t", "~stA\t", "~llA\t", "~ltA\t", "~lle\t\t", "~ksi\t\t", "~ttA\t",
            "\t",
        )),
    },
    // nom_pl like sama: 5 words.
    EndingTable {
        name: Cow::Borrowed("sama"),
        words: 5,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~at\t",
            "~an\t",
            "~assV\t",
            "~astV\t",
            "~allV\t",
            "~altV\t",
            "~alle\t~oille\t",
            "~aksi\t~oiksi\t",
            "~attV\t",
            "~oine\t",
        )),
    },
    // nom_pl like tuo: 5 words.
    EndingTable {
        name: Cow::Borrowed("tuo"),
        words: 5,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~t\t",
            "~n\t",
            "~ssa\t",
            "~sta\t",
            "~lla\t",
            "~lta\t",
            "~lle\t~ille\t",
            "~ksi\t~iksi\t",
            "~tta\t",
            "~ine\t",
        )),
    },
    // nom_pl like jompi: 3 words.
    EndingTable {
        name: Cow::Borrowed("jompi"),
        words: 3,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~mAt\t",
            "~mAn\t",
            "~massa\t",
            "~masta\t",
            "~malla\t",
            "~malta\t",
            "~malle\t~mille\t",
            "~maksi\t~miksi\t",
            "~matta\t",
            "~pine\t",
        )),
    },
    // gen_pl like toinen: 7 words.
    EndingTable {
        name: Cow::Borrowed("toinen"),
        words: 7,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ten|~ien\t",
            "~tA\t~ia\t",
            "~issa\t",
            "~ista\t",
            "~eVn\t~iin\t",
            "~illa\t",
            "~ilta\t",
            "~enA\t~ina\t",
            "~itta\t",
            "~in\t",
        )),
    },
    // gen_pl like he: 5 words.
    EndingTable {
        name: Cow::Borrowed("he"),
        words: 5,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~eidAn\t",
            "~äntä\t~eitA\t",
            "~eissA\t",
            "~eistA\t",
            "~Aneen\t~eihin\t",
            "~eillA\t",
            "~eiltA\t",
            "~AnenA\t~einA\t",
            "~eittA\t",
            "\t",
        )),
    },
    // gen_pl like sama: 5 words.
    EndingTable {
        name: Cow::Borrowed("sama"),
        words: 5,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ojen\t",
            "~aV\t~ojA\t",
            "~oissA\t",
            "~oistA\t",
            "~aVn\t~oihin\t",
            "~oillA\t",
            "~oiltA\t",
            "~anV\t~oinA\t",
            "~oittA\t",
            "~oin\t",
        )),
    },
    // gen_pl like tuo: 5 words.
    EndingTable {
        name: Cow::Borrowed("tuo"),
        words: 5,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~jen\t",
            "~a\t~ja\t",
            "~issa\t",
            "~ista\t",
            "~Vn\t~ihin\t",
            "~illa\t",
            "~ilta\t",
            "~na\t~ina\t",
            "~itta\t",
            "~in\t",
        )),
    },
    // gen_pl like jompi: 3 words.
    EndingTable {
        name: Cow::Borrowed("jompi"),
        words: 3,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~pien\t",
            "~pAV\t~piA\t",
            "~missa\t",
            "~mista\t",
            "~pAVn\t~piin\t",
            "~milla\t",
            "~milta\t",
            "~pAnV\t~pinA\t",
            "~mitta\t",
            "~min\t",
        )),
    },
];
