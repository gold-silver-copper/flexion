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
        cells: Cow::Borrowed(&[
            PRES_1_SG,
            PRES_2_SG,
            PRES_3_SG,
            PRES_3_PL,
            SUBJ_1_SG,
            SUBJ_2_SG,
            SUBJ_3_SG,
            SUBJ_3_PL,
            IMPERATIVE_TU,
            IMPERATIVE_LEI,
            IMPERATIVE_LORO,
            NEGATIVE_IMPERATIVE_LEI,
            NEGATIVE_IMPERATIVE_LORO,
        ]),
    },
    Slot {
        name: Cow::Borrowed("verb_pres_1_pl"),
        cells: Cow::Borrowed(&[
            PRES_1_PL,
            SUBJ_1_PL,
            SUBJ_2_PL,
            IMPERATIVE_NOI,
            IMPERATIVE_VOI,
            NEGATIVE_IMPERATIVE_NOI,
            NEGATIVE_IMPERATIVE_VOI,
        ]),
    },
    Slot {
        name: Cow::Borrowed("lemma"),
        cells: Cow::Borrowed(&[
            PRES_2_PL,
            FUT_1_SG,
            FUT_1_PL,
            FUT_2_SG,
            FUT_2_PL,
            FUT_3_SG,
            FUT_3_PL,
            COND_1_SG,
            COND_1_PL,
            COND_2_SG,
            COND_2_PL,
            COND_3_SG,
            COND_3_PL,
            NEGATIVE_IMPERATIVE_TU,
            INFINITIVE,
        ]),
    },
    Slot {
        name: Cow::Borrowed("verb_impf_1_sg"),
        cells: Cow::Borrowed(&[
            IMPF_1_SG,
            IMPF_1_PL,
            IMPF_2_SG,
            IMPF_2_PL,
            IMPF_3_SG,
            IMPF_3_PL,
            PAST_1_PL,
            PAST_2_SG,
            PAST_2_PL,
            SUBJ_IMPF_1_SG,
            SUBJ_IMPF_1_PL,
            SUBJ_IMPF_2_SG,
            SUBJ_IMPF_2_PL,
            SUBJ_IMPF_3_SG,
            SUBJ_IMPF_3_PL,
            GERUND,
        ]),
    },
    Slot {
        name: Cow::Borrowed("verb_past_1_sg"),
        cells: Cow::Borrowed(&[PAST_1_SG, PAST_3_SG, PAST_3_PL, PARTICIPLE_PAST]),
    },
    Slot {
        name: Cow::Borrowed("participle_pres"),
        cells: Cow::Borrowed(&[PARTICIPLE_PRES]),
    },
];

/// The ending tables, by slot, most words first.
pub(super) static TABLES: [EndingTable<'static>; 42] = [
    // verb_pres_1_sg like girare: 6,411 words.
    EndingTable {
        name: Cow::Borrowed("girare"),
        words: 6411,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~o\t",
            "~i\t",
            "~a\t~ano\t",
            "~i\t",
            "~i\t",
            "~i\t\t",
            "~a\t~i\t~ino\t",
            "~i\t~ino\t",
        )),
    },
    // verb_pres_1_sg like incattivire: 1,560 words.
    EndingTable {
        name: Cow::Borrowed("incattivire"),
        words: 1560,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~o\t",
            "~i\t",
            "~e\t~ono\t",
            "~a\t",
            "~a\t",
            "~a\t\t",
            "~i\t~a\t~ano\t",
            "~a\t~ano\t",
        )),
    },
    // verb_pres_1_sg like capirsi: 457 words.
    EndingTable {
        name: Cow::Borrowed("capirsi"),
        words: 457,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~o\t",
            "~i\t",
            "~e\t~ono\t",
            "~a\t",
            "~a\t",
            "~a\t\t",
            "~iti\t~a\t~ano\t",
            "~a\t~ano\t",
        )),
    },
    // verb_pres_1_sg like disporre: 53 words.
    EndingTable {
        name: Cow::Borrowed("disporre"),
        words: 53,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~go\t",
            "~i\t",
            "~e\t~gono\t",
            "~ga\t",
            "~ga\t",
            "~ga\t\t",
            "~i\t~ga\t~gano\t",
            "~ga\t~gano\t",
        )),
    },
    // verb_pres_1_sg like decuocere: 12 words.
    EndingTable {
        name: Cow::Borrowed("decuocere"),
        words: 12,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~io\t",
            "~i\t",
            "~e\t~iono\t",
            "~ia\t",
            "~ia\t",
            "~ia\t\t",
            "~i\t~ia\t~iano\t",
            "~ia\t~iano\t",
        )),
    },
    // verb_pres_1_sg like muovere: 11 words.
    EndingTable {
        name: Cow::Borrowed("muovere"),
        words: 11,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~oˇ\t",
            "~iˇ\t",
            "~eˇ\t~onoˇ\t",
            "~aˇ\t",
            "~aˇ\t",
            "~aˇ\t\t",
            "~iˇ\t~aˇ\t~anoˇ\t",
            "~aˇ\t~anoˇ\t",
        )),
    },
    // verb_pres_1_sg like annare: 6 words.
    EndingTable {
        name: Cow::Borrowed("annare"),
        words: 6,
        slot: 0,
        table: Cow::Borrowed(concat!(
            "~o\t",
            "~i\t",
            "~a\t~eno\t",
            "~i\t",
            "~i\t",
            "~i\t\t",
            "~a\t~i\t~ino\t",
            "~i\t~ino\t",
        )),
    },
    // verb_pres_1_pl like tapparsi: 1,453 words.
    EndingTable {
        name: Cow::Borrowed("tapparsi"),
        words: 1453,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~iamo\t",
            "~iamo\t",
            "\t",
            "~iamoci\t~atevi\t",
            "~iamoci|~iamo\t~atevi|~ate\t",
        )),
    },
    // verb_pres_1_pl like volgere: 859 words.
    EndingTable {
        name: Cow::Borrowed("volgere"),
        words: 859,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~iamo\t",
            "~iamo\t",
            "\t",
            "~iamo\t~ete\t",
            "~iamo\t~ete\t",
        )),
    },
    // verb_pres_1_pl like incattivire: 825 words.
    EndingTable {
        name: Cow::Borrowed("incattivire"),
        words: 825,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~amo\t",
            "~amo\t",
            "\t",
            "~amo\t~te\t",
            "~amo\t~te\t",
        )),
    },
    // verb_pres_1_pl like perdersi: 253 words.
    EndingTable {
        name: Cow::Borrowed("perdersi"),
        words: 253,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~iamo\t",
            "~iamo\t",
            "\t",
            "~iamoci\t~etevi\t",
            "~iamoci|~iamo\t~etevi|~ete\t",
        )),
    },
    // verb_pres_1_pl like capirsi: 239 words.
    EndingTable {
        name: Cow::Borrowed("capirsi"),
        words: 239,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~amo\t",
            "~amo\t",
            "\t",
            "~amoci\t~tevi\t",
            "~amoci|~amo\t~tevi|~te\t",
        )),
    },
    // verb_pres_1_pl like sciogliere: 16 words.
    EndingTable {
        name: Cow::Borrowed("sciogliere"),
        words: 16,
        slot: 1,
        table: Cow::Borrowed(concat!(
            "~amo\t",
            "~amo\t",
            "\t",
            "~amo\t~ete\t",
            "~amo\t~ete\t",
        )),
    },
    // verb_pres_1_pl like solere: 16 words.
    EndingTable {
        name: Cow::Borrowed("solere"),
        words: 16,
        slot: 1,
        table: Cow::Borrowed(concat!("~mo\t", "~mo\t", "\t", "~mo\t~te\t", "~mo\t~te\t",)),
    },
    // lemma like girare: 6,411 words.
    EndingTable {
        name: Cow::Borrowed("girare"),
        words: 6411,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ate\t",
            "~erò\t~eremo\t",
            "~erai\t~erete\t",
            "~erà\t~eranno\t",
            "~erei\t~eremmo\t",
            "~eresti\t~ereste\t",
            "~erebbe\t~erebbero\t",
            "~are\t",
            "~are\t",
        )),
    },
    // lemma like incattivire: 1,565 words.
    EndingTable {
        name: Cow::Borrowed("incattivire"),
        words: 1565,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~te\t",
            "~rò\t~remo\t",
            "~rai\t~rete\t",
            "~rà\t~ranno\t",
            "~rei\t~remmo\t",
            "~resti\t~reste\t",
            "~rebbe\t~rebbero\t",
            "~re\t",
            "~re\t",
        )),
    },
    // lemma like capirsi: 475 words.
    EndingTable {
        name: Cow::Borrowed("capirsi"),
        words: 475,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~te\t",
            "~rò\t~remo\t",
            "~rai\t~rete\t",
            "~rà\t~ranno\t",
            "~rei\t~remmo\t",
            "~resti\t~reste\t",
            "~rebbe\t~rebbero\t",
            "~rti|~re\t",
            "~rsi\t",
        )),
    },
    // lemma like disporre: 45 words.
    EndingTable {
        name: Cow::Borrowed("disporre"),
        words: 45,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~nete\t",
            "~rrò\t~rremo\t",
            "~rrai\t~rrete\t",
            "~rrà\t~rranno\t",
            "~rrei\t~rremmo\t",
            "~rresti\t~rreste\t",
            "~rrebbe\t~rrebbero\t",
            "~rre\t",
            "~rre\t",
        )),
    },
    // lemma like cadere: 39 words.
    EndingTable {
        name: Cow::Borrowed("cadere"),
        words: 39,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ete\t",
            "~rò\t~remo\t",
            "~rai\t~rete\t",
            "~rà\t~ranno\t",
            "~rei\t~remmo\t",
            "~resti\t~reste\t",
            "~rebbe\t~rebbero\t",
            "~ere\t",
            "~ere\t",
        )),
    },
    // lemma like convenire: 23 words.
    EndingTable {
        name: Cow::Borrowed("convenire"),
        words: 23,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~nite\t",
            "~rrò\t~rremo\t",
            "~rrai\t~rrete\t",
            "~rrà\t~rranno\t",
            "~rrei\t~rremmo\t",
            "~rresti\t~rreste\t",
            "~rrebbe\t~rrebbero\t",
            "~nire\t",
            "~nire\t",
        )),
    },
    // lemma like condurre: 21 words.
    EndingTable {
        name: Cow::Borrowed("condurre"),
        words: 21,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~cete\t",
            "~rrò\t~rremo\t",
            "~rrai\t~rrete\t",
            "~rrà\t~rranno\t",
            "~rrei\t~rremmo\t",
            "~rresti\t~rreste\t",
            "~rrebbe\t~rrebbero\t",
            "~rre\t",
            "~rre\t",
        )),
    },
    // lemma like valere: 14 words.
    EndingTable {
        name: Cow::Borrowed("valere"),
        words: 14,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~lete\t",
            "~rrò\t~rremo\t",
            "~rrai\t~rrete\t",
            "~rrà\t~rranno\t",
            "~rrei\t~rremmo\t",
            "~rresti\t~rreste\t",
            "~rrebbe\t~rrebbero\t",
            "~lere\t",
            "~lere\t",
        )),
    },
    // lemma like muovere: 11 words.
    EndingTable {
        name: Cow::Borrowed("muovere"),
        words: 11,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~teˇ\t",
            "~ròˇ\t~remoˇ\t",
            "~raiˇ\t~reteˇ\t",
            "~ràˇ\t~rannoˇ\t",
            "~reiˇ\t~remmoˇ\t",
            "~restiˇ\t~resteˇ\t",
            "~rebbeˇ\t~rebberoˇ\t",
            "~reˇ\t",
            "~reˇ\t",
        )),
    },
    // lemma like contrarre: 10 words.
    EndingTable {
        name: Cow::Borrowed("contrarre"),
        words: 10,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ete\t",
            "~rrò\t~rremo\t",
            "~rrai\t~rrete\t",
            "~rrà\t~rranno\t",
            "~rrei\t~rremmo\t",
            "~rresti\t~rreste\t",
            "~rrebbe\t~rrebbero\t",
            "~rre\t",
            "~rre\t",
        )),
    },
    // lemma like abbonare: 7 words.
    EndingTable {
        name: Cow::Borrowed("abbonare"),
        words: 7,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ateˇ\t",
            "~eròˇ\t~eremoˇ\t",
            "~eraiˇ\t~ereteˇ\t",
            "~eràˇ\t~erannoˇ\t",
            "~ereiˇ\t~eremmoˇ\t",
            "~erestiˇ\t~eresteˇ\t",
            "~erebbeˇ\t~erebberoˇ\t",
            "~areˇ\t",
            "~areˇ\t",
        )),
    },
    // lemma like annare: 6 words.
    EndingTable {
        name: Cow::Borrowed("annare"),
        words: 6,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~te\t",
            "~rò\t~remo\t",
            "~rai\t~rete\t",
            "~rà\t~ranno\t",
            "~ria\t~riamo\t",
            "~ressi\t~riavo\t",
            "~ria\t~rieno\t",
            "~re\t",
            "~re\t",
        )),
    },
    // lemma like vivere: 3 words.
    EndingTable {
        name: Cow::Borrowed("vivere"),
        words: 3,
        slot: 2,
        table: Cow::Borrowed(concat!(
            "~ete\t",
            "~rò|~erò\t~remo|~eremo\t",
            "~rai|~erai\t~rete|~erete\t",
            "~rà|~erà\t~ranno|~eranno\t",
            "~rei|~erei\t~remmo|~eremmo\t",
            "~resti|~eresti\t~reste|~ereste\t",
            "~rebbe|~erebbe\t~rebbero|~erebbero\t",
            "~ere\t",
            "~ere\t",
        )),
    },
    // verb_impf_1_sg like girare: 8,131 words.
    EndingTable {
        name: Cow::Borrowed("girare"),
        words: 8131,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~vo\t~vamo\t",
            "~vi\t~vate\t",
            "~va\t~vano\t",
            "~mmo\t",
            "~sti\t~ste\t",
            "\t~ssimo\t",
            "~ssi\t~ste\t",
            "\t~ssero\t",
            "~ndo\t",
        )),
    },
    // verb_impf_1_sg like tapparsi: 1,961 words.
    EndingTable {
        name: Cow::Borrowed("tapparsi"),
        words: 1961,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~vo\t~vamo\t",
            "~vi\t~vate\t",
            "~va\t~vano\t",
            "~mmo\t",
            "~sti\t~ste\t",
            "\t~ssimo\t",
            "~ssi\t~ste\t",
            "\t~ssero\t",
            "~ndosi\t",
        )),
    },
    // verb_impf_1_sg like incattivire: 820 words.
    EndingTable {
        name: Cow::Borrowed("incattivire"),
        words: 820,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~ivo\t~ivamo\t",
            "~ivi\t~ivate\t",
            "~iva\t~ivano\t",
            "~immo\t",
            "~isti\t~iste\t",
            "\t~issimo\t",
            "~issi\t~iste\t",
            "\t~issero\t",
            "~endo\t",
        )),
    },
    // verb_impf_1_sg like muovere: 21 words.
    EndingTable {
        name: Cow::Borrowed("muovere"),
        words: 21,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~voˇ\t~vamoˇ\t",
            "~viˇ\t~vateˇ\t",
            "~vaˇ\t~vanoˇ\t",
            "~mmoˇ\t",
            "~stiˇ\t~steˇ\t",
            "\t~ssimoˇ\t",
            "~ssiˇ\t~steˇ\t",
            "\t~sseroˇ\t",
            "~ndoˇ\t",
        )),
    },
    // verb_impf_1_sg like annare: 6 words.
    EndingTable {
        name: Cow::Borrowed("annare"),
        words: 6,
        slot: 3,
        table: Cow::Borrowed(concat!(
            "~vo\t~vimo\t",
            "~vi\t~vivo\t",
            "~va\t~veno\t",
            "~ssimo\t",
            "~ssi\t~ssivo\t",
            "\t~ssimo\t",
            "~ssi\t~ssivo\t",
            "\t~ssino\t",
            "~ndo\t",
        )),
    },
    // verb_past_1_sg like incattivire: 786 words.
    EndingTable {
        name: Cow::Borrowed("incattivire"),
        words: 786,
        slot: 4,
        table: Cow::Borrowed(concat!("~ii\t", "~ì\t~irono\t", "~ito\t",)),
    },
    // verb_past_1_sg like ardere: 237 words.
    EndingTable {
        name: Cow::Borrowed("ardere"),
        words: 237,
        slot: 4,
        table: Cow::Borrowed(concat!("~i\t", "~e\t~ero\t", "~o\t",)),
    },
    // verb_past_1_sg like volgere: 179 words.
    EndingTable {
        name: Cow::Borrowed("volgere"),
        words: 179,
        slot: 4,
        table: Cow::Borrowed(concat!("~si\t", "~se\t~sero\t", "~to\t",)),
    },
    // verb_past_1_sg like essere: 94 words.
    EndingTable {
        name: Cow::Borrowed("essere"),
        words: 94,
        slot: 4,
        table: Cow::Borrowed(concat!(
            "~etti|~ei\t",
            "~ette|~é\t~ettero|~erono\t",
            "~uto\t",
        )),
    },
    // verb_past_1_sg like scrivere: 84 words.
    EndingTable {
        name: Cow::Borrowed("scrivere"),
        words: 84,
        slot: 4,
        table: Cow::Borrowed(concat!("~ssi\t", "~sse\t~ssero\t", "~tto\t",)),
    },
    // verb_past_1_sg like perdersi: 67 words.
    EndingTable {
        name: Cow::Borrowed("perdersi"),
        words: 67,
        slot: 4,
        table: Cow::Borrowed(concat!("~i\t", "~e\t~ero\t", "~osi\t",)),
    },
    // verb_past_1_sg like disporre: 59 words.
    EndingTable {
        name: Cow::Borrowed("disporre"),
        words: 59,
        slot: 4,
        table: Cow::Borrowed(concat!("~i\t", "~e\t~ero\t", "~to\t",)),
    },
    // verb_past_1_sg like tingersi: 51 words.
    EndingTable {
        name: Cow::Borrowed("tingersi"),
        words: 51,
        slot: 4,
        table: Cow::Borrowed(concat!("~si\t", "~se\t~sero\t", "~tosi\t",)),
    },
    // verb_past_1_sg like muovere: 11 words.
    EndingTable {
        name: Cow::Borrowed("muovere"),
        words: 11,
        slot: 4,
        table: Cow::Borrowed(concat!("~iˇ\t", "~eˇ\t~eroˇ\t", "~oˇ\t",)),
    },
    // verb_past_1_sg like annare: 6 words.
    EndingTable {
        name: Cow::Borrowed("annare"),
        words: 6,
        slot: 4,
        table: Cow::Borrowed(concat!("~ai\t", "~ò\t~orno\t", "~ato\t",)),
    },
];
