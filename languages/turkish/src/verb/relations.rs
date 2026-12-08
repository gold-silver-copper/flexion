//! Where a cell's form comes from: another cell's form of the word, changed.
//! A conjugation that writes `derived` in a cell takes the form this way, and so
//! does a word whose form of the other cell is listed but not this one's.
//! Each relation lists its changes, as patterns around the letters they keep
//! (`("~ī", "~istī")`, numbered in order; one writing `‹` meets the
//! form's front through the sound laws, the augment's `("~ि", "अ‹~्")`), and
//! the rules on that form's ending choosing one.

use super::cell::*;
use flexion::{Relation, relation};

// Each relation: its cell, the cells it comes from (by the word's feature,
// in order, if several), its changes, then the rules choosing one and the
// words they get wrong (`none`: the form itself), whether it tells listed
// words' forms, and the pair of cells it is by analogy with.
pub(super) static RELATIONS: [Relation<'static>; 927] = [
    // POS_PLAIN_AOR_1SG, from IMPERATIVE_POS_PLAIN_2SG.
    relation!(
        POS_PLAIN_AOR_1SG,
        [IMPERATIVE_POS_PLAIN_2SG],
        [],
        none,
        true,
        None
    ),
    // POS_PLAIN_AOR_2SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_2SG, [POS_PLAIN_AOR_1SG], [("~Im", "~sIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_3SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_3SG, [POS_PLAIN_AOR_1SG], [("~Im", "~")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_1PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_1PL, [POS_PLAIN_AOR_1SG], [("~m", "~z")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_2PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_2PL, [POS_PLAIN_AOR_1SG], [("~Im", "~sInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_3PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_3PL, [POS_PLAIN_AOR_1SG], [("~Im", "~lEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_1SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_1SG, [POS_PLAIN_AOR_1SG], [("~Im", "~mIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_2SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_2SG, [POS_PLAIN_AOR_1SG], [("~Im", "~mIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_3SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_3SG, [POS_PLAIN_AOR_1SG], [("~Im", "~mIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_1PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_1PL, [POS_PLAIN_AOR_1SG], [("~Im", "~mIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_2PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_2PL, [POS_PLAIN_AOR_1SG], [("~Im", "~mIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_3PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_3PL, [POS_PLAIN_AOR_1SG], [("~Im", "~lErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_1SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_1SG, [POS_PLAIN_AOR_1SG], [("~Im", "~dIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_2SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_2SG, [POS_PLAIN_AOR_1SG], [("~Im", "~dIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_3SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_3SG, [POS_PLAIN_AOR_1SG], [("~Im", "~dI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_1PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_1PL, [POS_PLAIN_AOR_1SG], [("~Im", "~dIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_2PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_2PL, [POS_PLAIN_AOR_1SG], [("~Im", "~dInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_3PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_3PL, [POS_PLAIN_AOR_1SG], [("~Im", "~lErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_1SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_1SG, [POS_PLAIN_AOR_1SG], [("~Im", "~sEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_2SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_2SG, [POS_PLAIN_AOR_1SG], [("~Im", "~sEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_3SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_3SG, [POS_PLAIN_AOR_1SG], [("~Im", "~sE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_1PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_1PL, [POS_PLAIN_AOR_1SG], [("~Im", "~sEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_2PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_2PL, [POS_PLAIN_AOR_1SG], [("~Im", "~sEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_3PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_3PL, [POS_PLAIN_AOR_1SG], [("~Im", "~lErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_1SG, from IMPERATIVE_POS_PLAIN_2SG.
    relation!(
        POS_PLAIN_PROG_1SG,
        [IMPERATIVE_POS_PLAIN_2SG],
        [],
        none,
        true,
        None
    ),
    // POS_PLAIN_PROG_2SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_2SG, [POS_PLAIN_PROG_1SG], [("~Im", "~sIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_3SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_3SG, [POS_PLAIN_PROG_1SG], [("~Im", "~")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_1PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_1PL, [POS_PLAIN_PROG_1SG], [("~m", "~z")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_2PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_2PL, [POS_PLAIN_PROG_1SG], [("~Im", "~sInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_3PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_3PL, [POS_PLAIN_PROG_1SG], [("~Im", "~lEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_1SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_1SG, [POS_PLAIN_PROG_1SG], [("~Im", "~mIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_2SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_2SG, [POS_PLAIN_PROG_1SG], [("~Im", "~mIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_3SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_3SG, [POS_PLAIN_PROG_1SG], [("~Im", "~mIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_1PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_1PL, [POS_PLAIN_PROG_1SG], [("~Im", "~mIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_2PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_2PL, [POS_PLAIN_PROG_1SG], [("~Im", "~mIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_3PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_3PL, [POS_PLAIN_PROG_1SG], [("~Im", "~lErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_1SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_1SG, [POS_PLAIN_PROG_1SG], [("~Im", "~dIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_2SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_2SG, [POS_PLAIN_PROG_1SG], [("~Im", "~dIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_3SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_3SG, [POS_PLAIN_PROG_1SG], [("~Im", "~dI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_1PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_1PL, [POS_PLAIN_PROG_1SG], [("~Im", "~dIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_2PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_2PL, [POS_PLAIN_PROG_1SG], [("~Im", "~dInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_3PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_3PL, [POS_PLAIN_PROG_1SG], [("~Im", "~lErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_1SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_1SG, [POS_PLAIN_PROG_1SG], [("~Im", "~sEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_2SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_2SG, [POS_PLAIN_PROG_1SG], [("~Im", "~sEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_3SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_3SG, [POS_PLAIN_PROG_1SG], [("~Im", "~sE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_1PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_1PL, [POS_PLAIN_PROG_1SG], [("~Im", "~sEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_2PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_2PL, [POS_PLAIN_PROG_1SG], [("~Im", "~sEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_3PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_3PL, [POS_PLAIN_PROG_1SG], [("~Im", "~lErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_1SG, from IMPERATIVE_POS_PLAIN_2SG.
    relation!(POS_PLAIN_EVID_1SG, [IMPERATIVE_POS_PLAIN_2SG], [("~", "~mIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_2SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_2SG, [POS_PLAIN_EVID_1SG], [("~Im", "~sIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_3SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_3SG, [POS_PLAIN_EVID_1SG], [("~Im", "~")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_1PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_1PL, [POS_PLAIN_EVID_1SG], [("~m", "~z")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_2PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_2PL, [POS_PLAIN_EVID_1SG], [("~Im", "~sInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_3PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_3PL, [POS_PLAIN_EVID_1SG], [("~Im", "~lEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_1SG, from POS_PLAIN_EVID_2SG.
    relation!(POS_PLAIN_EVID_EVID_1SG, [POS_PLAIN_EVID_2SG], [("~sIn", "~mIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_2SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_EVID_2SG, [POS_PLAIN_EVID_1SG], [("~Im", "~mIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_3SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_EVID_3SG, [POS_PLAIN_EVID_1SG], [("~Im", "~mIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_1PL, from POS_PLAIN_EVID_2SG.
    relation!(POS_PLAIN_EVID_EVID_1PL, [POS_PLAIN_EVID_2SG], [("~sIn", "~mIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_2PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_EVID_2PL, [POS_PLAIN_EVID_1SG], [("~Im", "~mIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_3PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_EVID_3PL, [POS_PLAIN_EVID_1SG], [("~Im", "~lErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_1SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_1SG, [POS_PLAIN_EVID_1SG], [("~Im", "~tIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_2SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_2SG, [POS_PLAIN_EVID_1SG], [("~Im", "~tIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_3SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_3SG, [POS_PLAIN_EVID_1SG], [("~Im", "~tI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_1PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_1PL, [POS_PLAIN_EVID_1SG], [("~Im", "~tIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_2PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_2PL, [POS_PLAIN_EVID_1SG], [("~Im", "~tInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_3PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_3PL, [POS_PLAIN_EVID_1SG], [("~Im", "~lErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_1SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_1SG, [POS_PLAIN_EVID_1SG], [("~Im", "~sEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_2SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_2SG, [POS_PLAIN_EVID_1SG], [("~Im", "~sEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_3SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_3SG, [POS_PLAIN_EVID_1SG], [("~Im", "~sE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_1PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_1PL, [POS_PLAIN_EVID_1SG], [("~Im", "~sEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_2PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_2PL, [POS_PLAIN_EVID_1SG], [("~Im", "~sEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_3PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_3PL, [POS_PLAIN_EVID_1SG], [("~Im", "~lErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_1SG, from IMPERATIVE_POS_PLAIN_2SG.
    relation!(
        POS_PLAIN_FUT_1SG,
        [IMPERATIVE_POS_PLAIN_2SG],
        [],
        none,
        true,
        None
    ),
    // POS_PLAIN_FUT_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_2SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_3SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~k")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_1PL, [POS_PLAIN_FUT_1SG], [("~m", "~z")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_2PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_1SG, [INFINITIVE_POS_PLAIN], [("~", "~tEyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_2SG, [INFINITIVE_POS_PLAIN], [("~", "~tEsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_3SG, [INFINITIVE_POS_PLAIN], [("~", "~tE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_1PL, [INFINITIVE_POS_PLAIN], [("~", "~tEyIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_2PL, [INFINITIVE_POS_PLAIN], [("~", "~tEsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_3PL, [INFINITIVE_POS_PLAIN], [("~", "~tElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~", "~tEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~", "~tEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~", "~tEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~", "~tEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~", "~tEymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~", "~tElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~", "~tEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~", "~tEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~", "~tEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~", "~tEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~", "~tEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~", "~tElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_1SG, [INFINITIVE_POS_PLAIN], [("~", "~tEysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_2SG, [INFINITIVE_POS_PLAIN], [("~", "~tEysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_3SG, [INFINITIVE_POS_PLAIN], [("~", "~tEysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_1PL, [INFINITIVE_POS_PLAIN], [("~", "~tEysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_2PL, [INFINITIVE_POS_PLAIN], [("~", "~tEysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_3PL, [INFINITIVE_POS_PLAIN], [("~", "~tElErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~lI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIyIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_AOR_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrIm")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrsIn")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIr")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrIz")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrsInIz")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrlEr")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrmIşIm")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrmIşsIn")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrmIş")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrmIşIz")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrmIşsInIz")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrlErmIş")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrdIm")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrdIn")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrdI")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrdIk")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrdInIz")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrlErdI")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrsEm")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrsEn")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrsE")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrsEk")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrsEnIz")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIrlErsE")], rules {
        "" => [0 2288],
    } listed {}, true, None),
    // POS_ABIL_PROG_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyor")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyormIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyormIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyormIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyormIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bIlIyormIşsInIz"), ("~cağım", "~biliyormuşsunuz")], rules {
        "" => [1 1283, 0 1086],
        "im" => [0 1086],
        "ım" => [1 1283],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyordIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyordIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyordI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyordIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyordInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIyorsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bIlIyorlErsE"), ("~cağım", "~biliyorlarsa")], rules {
        "" => [1 1283, 0 1086],
        "im" => [0 1086],
        "ım" => [1 1283],
    } listed {}, true, None),
    // POS_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIştIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIştIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIştI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIştIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIştInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmIşlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEğIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEksIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEğIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEksInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEklEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEkmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEkmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEkmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEkmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bIlEcEkmIşsInIz"), ("~cağım", "~bilecekmişsiniz")], rules {
        "" => [1 1283, 0 1086],
        "im" => [0 1086],
        "ım" => [1 1283],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEklErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEktIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEktIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEktI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEktIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEktInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEklErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEksEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEksEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEksE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEksEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEksEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEklErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEyIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bIlmEktEymIşsInIz"), ("~cağım", "~bilmekteymişsiniz")], rules {
        "" => [1 1283, 0 1086],
        "im" => [0 1086],
        "ım" => [1 1283],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktEysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEktElErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIyIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bIlmElIymIşsInIz"), ("~cağım", "~bilmeliymişsiniz")], rules {
        "" => [1 1283, 0 1086],
        "im" => [0 1086],
        "ım" => [1 1283],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmElIlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~m")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~zsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~z")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~zsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~zlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~zmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~zmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~zmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~zmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~zmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~zlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~zdIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~zdIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~zdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~zdIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~zdInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~zlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~zsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~zsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~zsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~zsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~zsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~zlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_1SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_1SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_2SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_2SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_3SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_3SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yor")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_1PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_1PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_2PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_2PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_3PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_3PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_1SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_1SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_2SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_2SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_3SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_3SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_1PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_1PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_2PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_2PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_3PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_3PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_1SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_1SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_2SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_2SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_3SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_3SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_1PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_1PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_2PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_2PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_3PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_3PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_1SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_1SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_2SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_2SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_3SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_3SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_1PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_1PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_2PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_2PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_3PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_3PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIştIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIştIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIştI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIştIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIştInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEğIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEksIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEğIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEksInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEklEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEkmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEkmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEkmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEkmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEkmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEklErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEktIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEktIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEktI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEktIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEktInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEklErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEksEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEksEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEksE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEksEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEksEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEklErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEyIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktEysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mEktElErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIyIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mElIysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mElIlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzdIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzdIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzdIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzdInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyor")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyormIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyormIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyormIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyormIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyormIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyordIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyordIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyordI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyordIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyordInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mIyorlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIştIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIştIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIştI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIştIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIştInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmIşlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEğIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEksIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEğIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEksInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEklEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEkmIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEkmIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEkmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEkmIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEkmIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEklErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEktIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEktIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEktI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEktIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEktInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEklErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEksEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEksEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEksE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEksEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEksEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEklErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEyIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktEysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEktElErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIyIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIlErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmElIlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_1SG, from IMPERATIVE_POS_PLAIN_2SG.
    relation!(
        PAST_POS_PLAIN_1SG,
        [IMPERATIVE_POS_PLAIN_2SG],
        [],
        none,
        true,
        None
    ),
    // PAST_POS_PLAIN_2SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_2SG, [PAST_POS_PLAIN_1SG], [("~m", "~n")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_3SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_3SG, [PAST_POS_PLAIN_1SG], [("~m", "~")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_1PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_1PL, [PAST_POS_PLAIN_1SG], [("~m", "~k")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_2PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_2PL, [PAST_POS_PLAIN_1SG], [("~m", "~nIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_3PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_3PL, [PAST_POS_PLAIN_1SG], [("~m", "~lEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_1SG, from PAST_POS_PLAIN_2SG.
    relation!(PAST_POS_PLAIN_PAST_1SG, [PAST_POS_PLAIN_2SG], [("~n", "~ydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_2SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_2SG, [PAST_POS_PLAIN_1SG], [("~m", "~ydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_3SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_3SG, [PAST_POS_PLAIN_1SG], [("~m", "~ydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_1PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_1PL, [PAST_POS_PLAIN_1SG], [("~m", "~ydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_2PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_2PL, [PAST_POS_PLAIN_1SG], [("~m", "~ydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_3PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_3PL, [PAST_POS_PLAIN_1SG], [("~m", "~lErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_1SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_1SG, [PAST_POS_PLAIN_1SG], [("~m", "~ysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_2SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_2SG, [PAST_POS_PLAIN_1SG], [("~m", "~ysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_3SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_3SG, [PAST_POS_PLAIN_1SG], [("~m", "~ysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_1PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_1PL, [PAST_POS_PLAIN_1SG], [("~m", "~ysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_2PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_2PL, [PAST_POS_PLAIN_1SG], [("~m", "~ysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_3PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_3PL, [PAST_POS_PLAIN_1SG], [("~m", "~lErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_1SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~dI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_1PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~dInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIlErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIysEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIysEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIysE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIysEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIysEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIlErsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_1SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~sE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_1PL, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~mEk", "~sElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEymIşIm")], rules {
        "" => [0 2368],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEymIşsIn")], rules {
        "" => [0 2368],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEymIş")], rules {
        "" => [0 2368],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEymIşIz")], rules {
        "" => [0 2368],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEymIşsInIz")], rules {
        "" => [0 2368],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~mEk", "~sElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~mEk", "~sElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~sEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~sEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~sE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~sEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~sEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~sElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~sEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~sEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~sEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~sEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~sEymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~sElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~sEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~sEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~sEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~sEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~sEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~sElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEnIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~yIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~sIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~lIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~sInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~lEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~lErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~ydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~lErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilElIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_1SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_1PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yElIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEyIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyElIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyElEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEymIşIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEymIşsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEymIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEymIşIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEymIşsInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyElErmIş")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEydIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEydIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEydI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEydIk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEydInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyElErdI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_POS_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~mEk", "~")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_3SG, from POS_PLAIN_EVID_1SG.
    relation!(IMPERATIVE_POS_PLAIN_3SG, [POS_PLAIN_EVID_1SG], [("~mIşIm", "~sIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_2PL, from IMPERATIVE_POS_PLAIN_2SG.
    relation!(
        IMPERATIVE_POS_PLAIN_2PL,
        [IMPERATIVE_POS_PLAIN_2SG],
        [],
        none,
        true,
        None
    ),
    // IMPERATIVE_POS_PLAIN_3PL, from POS_PLAIN_EVID_1SG.
    relation!(IMPERATIVE_POS_PLAIN_3PL, [POS_PLAIN_EVID_1SG], [("~mIşIm", "~sInlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_2SG_FORMAL, from IMPERATIVE_POS_PLAIN_2PL.
    relation!(IMPERATIVE_POS_PLAIN_2SG_FORMAL, [IMPERATIVE_POS_PLAIN_2PL], [("~", "~Iz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_2PL_FORMAL, from IMPERATIVE_POS_PLAIN_2SG_FORMAL.
    relation!(
        IMPERATIVE_POS_PLAIN_2PL_FORMAL,
        [IMPERATIVE_POS_PLAIN_2SG_FORMAL],
        [],
        none,
        true,
        None
    ),
    // IMPERATIVE_POS_PLAIN_2SG_URGING, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_POS_PLAIN_2SG_URGING, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEnE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_2PL_URGING, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_POS_PLAIN_2PL_URGING, [INFINITIVE_POS_PLAIN], [("~mEk", "~sEnIzE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bil")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsInlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_2SG_FORMAL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_2SG_FORMAL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_2PL_FORMAL, from IMPERATIVE_POS_ABIL_2SG_FORMAL.
    relation!(
        IMPERATIVE_POS_ABIL_2PL_FORMAL,
        [IMPERATIVE_POS_ABIL_2SG_FORMAL],
        [],
        none,
        true,
        None
    ),
    // IMPERATIVE_POS_ABIL_2SG_URGING, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_2SG_URGING, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEnE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_2PL_URGING, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_2PL_URGING, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilsEnIzE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~sIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~sInlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_2SG_FORMAL, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_2SG_FORMAL, [INFINITIVE_POS_PLAIN], [("~k", "~yInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_2PL_FORMAL, from IMPERATIVE_NEG_PLAIN_2SG_FORMAL.
    relation!(
        IMPERATIVE_NEG_PLAIN_2PL_FORMAL,
        [IMPERATIVE_NEG_PLAIN_2SG_FORMAL],
        [],
        none,
        true,
        None
    ),
    // IMPERATIVE_NEG_PLAIN_2SG_URGING, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_2SG_URGING, [INFINITIVE_POS_PLAIN], [("~k", "~sEnE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_2PL_URGING, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_2PL_URGING, [INFINITIVE_POS_PLAIN], [("~k", "~sEnIzE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsInlEr")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_2SG_FORMAL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_2SG_FORMAL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_2PL_FORMAL, from IMPERATIVE_NEG_ABIL_2SG_FORMAL.
    relation!(
        IMPERATIVE_NEG_ABIL_2PL_FORMAL,
        [IMPERATIVE_NEG_ABIL_2SG_FORMAL],
        [],
        none,
        true,
        None
    ),
    // IMPERATIVE_NEG_ABIL_2SG_URGING, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_2SG_URGING, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEnE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_2PL_URGING, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_2PL_URGING, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEsEnIzE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // INFINITIVE_POS_ABIL, from POS_PLAIN_FUT_1SG.
    relation!(INFINITIVE_POS_ABIL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // INFINITIVE_NEG_PLAIN, from INFINITIVE_POS_PLAIN.
    relation!(INFINITIVE_NEG_PLAIN, [INFINITIVE_POS_PLAIN], [("~k", "~mEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // INFINITIVE_NEG_ABIL, from POS_PLAIN_FUT_1SG.
    relation!(INFINITIVE_NEG_ABIL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // VERBAL_NOUN_POS_PLAIN, from IMPERATIVE_NEG_PLAIN_2SG.
    relation!(
        VERBAL_NOUN_POS_PLAIN,
        [IMPERATIVE_NEG_PLAIN_2SG],
        [],
        none,
        true,
        None
    ),
    // VERBAL_NOUN_POS_ABIL, from POS_PLAIN_FUT_1SG.
    relation!(VERBAL_NOUN_POS_ABIL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilmE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // VERBAL_NOUN_NEG_PLAIN, from INFINITIVE_POS_PLAIN.
    relation!(VERBAL_NOUN_NEG_PLAIN, [INFINITIVE_POS_PLAIN], [("~k", "~mE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // VERBAL_NOUN_NEG_ABIL, from POS_PLAIN_FUT_1SG.
    relation!(VERBAL_NOUN_NEG_ABIL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEmE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PARTICIPLE_POS_PLAIN_AN, from POS_PLAIN_FUT_1SG.
    relation!(PARTICIPLE_POS_PLAIN_AN, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~n")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PARTICIPLE_POS_PLAIN_MIŞ, from POS_PLAIN_EVID_3SG.
    relation!(
        PARTICIPLE_POS_PLAIN_MIŞ,
        [POS_PLAIN_EVID_3SG],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_POS_PLAIN_ACAK, from POS_PLAIN_FUT_3SG.
    relation!(
        PARTICIPLE_POS_PLAIN_ACAK,
        [POS_PLAIN_FUT_3SG],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_POS_ABIL_AN, from POS_PLAIN_FUT_1SG.
    relation!(PARTICIPLE_POS_ABIL_AN, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PARTICIPLE_POS_ABIL_MIŞ, from POS_ABIL_EVID_3SG.
    relation!(
        PARTICIPLE_POS_ABIL_MIŞ,
        [POS_ABIL_EVID_3SG],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_POS_ABIL_ACAK, from POS_ABIL_FUT_3SG.
    relation!(
        PARTICIPLE_POS_ABIL_ACAK,
        [POS_ABIL_FUT_3SG],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_NEG_PLAIN_AN, from INFINITIVE_POS_PLAIN.
    relation!(PARTICIPLE_NEG_PLAIN_AN, [INFINITIVE_POS_PLAIN], [("~k", "~yEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PARTICIPLE_NEG_PLAIN_MIŞ, from NEG_PLAIN_EVID_3SG.
    relation!(
        PARTICIPLE_NEG_PLAIN_MIŞ,
        [NEG_PLAIN_EVID_3SG],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_NEG_PLAIN_ACAK, from NEG_PLAIN_FUT_3SG.
    relation!(
        PARTICIPLE_NEG_PLAIN_ACAK,
        [NEG_PLAIN_FUT_3SG],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_NEG_ABIL_AN, from POS_PLAIN_FUT_1SG.
    relation!(PARTICIPLE_NEG_ABIL_AN, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // PARTICIPLE_NEG_ABIL_MIŞ, from NEG_ABIL_EVID_3SG.
    relation!(
        PARTICIPLE_NEG_ABIL_MIŞ,
        [NEG_ABIL_EVID_3SG],
        [],
        none,
        true,
        None
    ),
    // PARTICIPLE_NEG_ABIL_ACAK, from NEG_ABIL_FUT_3SG.
    relation!(
        PARTICIPLE_NEG_ABIL_ACAK,
        [NEG_ABIL_FUT_3SG],
        [],
        none,
        true,
        None
    ),
    // RELATIVE_POS_PLAIN_DIK_1SG, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_1SG, [PAST_POS_PLAIN_1SG], [("~m", "~ğIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_2SG, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_2SG, [PAST_POS_PLAIN_1SG], [("~m", "~ğIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_3SG, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_3SG, [PAST_POS_PLAIN_1SG], [("~m", "~ğI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_1PL, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_1PL, [PAST_POS_PLAIN_1SG], [("~m", "~ğImIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_2PL, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_2PL, [PAST_POS_PLAIN_1SG], [("~m", "~ğInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_3PL, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_3PL, [PAST_POS_PLAIN_1SG], [("~m", "~klErI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_ACAK_1SG, from POS_PLAIN_FUT_1SG.
    relation!(
        RELATIVE_POS_PLAIN_ACAK_1SG,
        [POS_PLAIN_FUT_1SG],
        [],
        none,
        true,
        None
    ),
    // RELATIVE_POS_PLAIN_ACAK_2SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_PLAIN_ACAK_2SG, [POS_PLAIN_FUT_1SG], [("~m", "~n")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_ACAK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_PLAIN_ACAK_3SG, [POS_PLAIN_FUT_1SG], [("~m", "~")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_ACAK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_PLAIN_ACAK_1PL, [POS_PLAIN_FUT_1SG], [("~", "~Iz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_ACAK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_PLAIN_ACAK_2PL, [POS_PLAIN_FUT_1SG], [("~m", "~nIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_ACAK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_PLAIN_ACAK_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klErI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_1SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIğIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_2SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIğIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIğI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIğImIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIğInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIklErI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_ACAK_1SG, from POS_ABIL_FUT_1SG.
    relation!(
        RELATIVE_POS_ABIL_ACAK_1SG,
        [POS_ABIL_FUT_1SG],
        [],
        none,
        true,
        None
    ),
    // RELATIVE_POS_ABIL_ACAK_2SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_ACAK_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEğIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_ACAK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_ACAK_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEğI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_ACAK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_ACAK_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEğImIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_ACAK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_ACAK_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEğInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_ACAK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_ACAK_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEcEklErI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_1SG, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIğIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_2SG, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIğIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_3SG, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIğI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_1PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIğImIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_2PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIğInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_3PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIklErI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_ACAK_1SG, from NEG_PLAIN_FUT_1SG.
    relation!(
        RELATIVE_NEG_PLAIN_ACAK_1SG,
        [NEG_PLAIN_FUT_1SG],
        [],
        none,
        true,
        None
    ),
    // RELATIVE_NEG_PLAIN_ACAK_2SG, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_ACAK_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEğIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_ACAK_3SG, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_ACAK_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEğI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_ACAK_1PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_ACAK_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEğImIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_ACAK_2PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_ACAK_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEğInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_ACAK_3PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_ACAK_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yEcEklErI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_1SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_1SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIğIm")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_2SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIğIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIğI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIğImIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIğInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIklErI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_ACAK_1SG, from NEG_ABIL_FUT_1SG.
    relation!(
        RELATIVE_NEG_ABIL_ACAK_1SG,
        [NEG_ABIL_FUT_1SG],
        [],
        none,
        true,
        None
    ),
    // RELATIVE_NEG_ABIL_ACAK_2SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_ACAK_2SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEğIn")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_ACAK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_ACAK_3SG, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEğI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_ACAK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_ACAK_1PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEğImIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_ACAK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_ACAK_2PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEğInIz")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_ACAK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_ACAK_3PL, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEcEklErI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_KEN, from POS_PLAIN_AOR_1SG.
    relation!(CONVERB_POS_PLAIN_KEN, [POS_PLAIN_AOR_1SG], [("~Im", "~ken")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_INCE, from IMPERATIVE_POS_PLAIN_2PL.
    relation!(CONVERB_POS_PLAIN_INCE, [IMPERATIVE_POS_PLAIN_2PL], [("~", "~cE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_IP, from IMPERATIVE_POS_PLAIN_2PL.
    relation!(CONVERB_POS_PLAIN_IP, [IMPERATIVE_POS_PLAIN_2PL], [("~n", "~p")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_ELI, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_PLAIN_ELI, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~lI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_ESIYE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_PLAIN_ESIYE, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~sIyE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_DIKÇE, from PAST_POS_PLAIN_1SG.
    relation!(CONVERB_POS_PLAIN_DIKÇE, [PAST_POS_PLAIN_1SG], [("~m", "~kçE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_EREK, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_PLAIN_EREK, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~rEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_DOUBLED, from OPTATIVE_POS_PLAIN_3SG.
    relation!(CONVERB_POS_PLAIN_DOUBLED, [OPTATIVE_POS_PLAIN_3SG], [("~", "~ Ala"), ("~", "~ AldırA"), ("~", "~ AnlAyA"), ("~", "~ AynayE"), ("~", "~ EdE"), ("~", "~ IçE"), ("~", "~ atE"), ("~", "~ açE"), ("~", "~ bAtA"), ("~", "~ bulA"), ("~", "~ bükE"), ("~", "~ bırAkA"), ("~", "~ dEğE"), ("~", "~ dIkE"), ("~", "~ düşE"), ("~", "~ gElE"), ("~", "~ gErE"), ("~", "~ gEçE"), ("~", "~ gIdE"), ("~", "~ gIrE"), ("~", "~ görE"), ("~", "~ kAlA"), ("~", "~ kAsA"), ("~", "~ kAya"), ("~", "~ kAçırA"), ("~", "~ kEsIlE"), ("~", "~ kılA"), ("~", "~ kırA"), ("~", "~ sıçA"), ("~", "~ tutA"), ("~", "~ vErE"), ("~", "~ yAtA"), ("~", "~ yIyE"), ("~", "~ yapE"), ("~", "~ yırtA"), ("~", "~ ~"), ("~", "~ çAlA"), ("~", "~ çEkE"), ("~", "~ çEvIrE"), ("~", "~ çıkA"), ("~", "~ çıkArA")], rules {
        "" => [35 1880, 4 186, 0 43, 30 33, 37 17, 33 15, 6 12, 15 12, 39 12, 19 10, 40 7, 23 6, 7 5, 17 4, 29 4, 32 4, 3 3, 9 3, 11 3, 18 3, 21 3, 27 3, 1 2, 2 2, 5 2, 8 2, 10 2, 12 2, 13 2, 14 2, 16 2, 20 2, 22 2, 24 2, 25 2, 26 2, 28 2, 31 2, 34 2, 36 2, 38 2],
        "a" => [35 1103, 0 43, 33 15, 6 12, 39 12, 40 7, 23 6, 7 5, 29 4, 3 3, 9 3, 11 3, 21 3, 27 3, 1 2, 2 2, 8 2, 22 2, 24 2, 26 2, 28 2, 31 2, 34 2, 36 2],
        "ka" => [35 20, 39 12, 11 3],
        "aka" => [35 7, 11 3],
        "ıka" => [39 12, 35 6],
        " çıka" => [39 12],
        "la" => [35 116, 0 43, 9 3, 21 3, 26 2, 36 2],
        " ala" => [0 14],
        "kala" => [35 7, 21 3],
        "çala" => [35 2, 36 2],
        "ola" => [0 29, 35 8],
        " ola" => [0 29],
        "ula" => [35 26, 9 3],
        "bula" => [9 3, 35 1],
        "ıla" => [35 61, 26 2],
        "na" => [35 169],
        "pa" => [33 15, 35 9],
        "yapa" => [33 15, 35 1],
        "ra" => [35 189, 40 7, 27 3, 1 2, 24 2],
        "ara" => [35 23, 40 7],
        "kara" => [40 7, 35 3],
        " aldıra" => [1 2],
        "kıra" => [27 3, 35 3],
        "tıra" => [35 59],
        "çıra" => [24 2, 35 1],
        "sa" => [35 9, 22 2],
        "ta" => [35 135, 6 12, 29 4, 8 2, 31 2, 34 2],
        " ata" => [6 12],
        "bata" => [8 2, 35 1],
        "lata" => [35 41],
        "yata" => [31 2, 35 2],
        "rta" => [35 34, 34 2],
        "uta" => [35 10, 29 4],
        "ya" => [35 293, 23 6, 3 3, 2 2],
        "laya" => [35 200, 2 2],
        " anlaya" => [2 2],
        "naya" => [35 8, 3 3],
        "oya" => [23 6, 35 5],
        "ça" => [35 7, 7 5, 28 2],
        " aça" => [7 5],
        "şa" => [35 133],
        "e" => [35 777, 4 186, 30 33, 37 17, 15 12, 19 10, 17 4, 32 4, 18 3, 5 2, 10 2, 12 2, 13 2, 14 2, 16 2, 20 2, 25 2, 38 2],
        "de" => [4 186, 35 54, 18 3],
        " ede" => [4 186],
        "dede" => [35 5],
        "fede" => [35 6],
        "lede" => [35 6],
        "mede" => [35 5],
        "rede" => [35 9],
        "ide" => [18 3, 35 2],
        "ke" => [37 17, 35 15, 10 2, 13 2],
        "eke" => [37 17, 35 4],
        "le" => [35 83, 15 12, 25 2],
        "ele" => [15 12, 35 11],
        "gele" => [15 12, 35 1],
        "ile" => [35 52, 25 2],
        "ne" => [35 119],
        "re" => [35 141, 30 33, 19 10, 16 2, 20 2, 38 2],
        "ere" => [30 33, 35 18, 16 2],
        "vere" => [30 33, 35 3],
        "ire" => [35 97, 19 10, 38 2],
        "dire" => [35 34],
        "gire" => [19 10, 35 1],
        "tire" => [35 48],
        "öre" => [35 4, 20 2],
        "üre" => [35 22],
        "te" => [35 75],
        "ye" => [35 169, 32 4],
        "eye" => [35 150],
        "iye" => [35 8, 32 4],
        "ze" => [35 12],
        "çe" => [35 8, 17 4, 5 2],
        "ğe" => [12 2, 35 2],
        "şe" => [35 81, 14 2],
        "düşe" => [14 2, 35 1],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_CESINE, from POS_PLAIN_AOR_1SG.
    relation!(CONVERB_POS_PLAIN_CESINE, [POS_PLAIN_AOR_1SG], [("~Im", "~cEsInE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_KEN, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_KEN, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilArkEn"), ("~cEğIm", "~bIlErkEn"), ("~cEğIm", "~bIlürkEn"), ("~cEğIm", "~bilIrkEn"), ("~cEğIm", "~bilurken"), ("~cEğIm", "~bilırken")], rules {
        "" => [3 2288, 4 39, 5 29, 0 7, 2 4, 1 2],
        "im" => [3 1080, 2 4, 1 2],
        "öreceğim" => [2 3, 3 3],
        "ım" => [3 1208, 4 39, 5 29, 0 7],
        "lacağım" => [3 121, 4 34, 5 19],
        "alacağım" => [3 23, 5 19],
        "olacağım" => [4 30, 3 8],
        "ılacağım" => [3 65],
        "ıracağım" => [3 139],
        "yacağım" => [3 313, 0 2],
        "şacağım" => [3 134],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_INCE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_INCE, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIncE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_IP, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_IP, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilIp")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_ELI, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_ELI, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilElI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_ESIYE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_ESIYE, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilEsIyE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_DIKÇE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_DIKÇE, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bildIkçE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_EREK, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_EREK, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~bilErEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_DOUBLED, from OPTATIVE_POS_ABIL_3SG.
    relation!(CONVERB_POS_ABIL_DOUBLED, [OPTATIVE_POS_ABIL_3SG], [("~", "~ AlabilE"), ("~", "~ AynayEbilE"), ("~", "~ EdEbIlE"), ("~", "~ IçEbIlE"), ("~", "~ aldırabile"), ("~", "~ anlayabile"), ("~", "~ atEbilE"), ("~", "~ açEbilE"), ("~", "~ bAtAbIlE"), ("~", "~ bulAbilE"), ("~", "~ bükEbIlE"), ("~", "~ bırakabile"), ("~", "~ dEğEbIlE"), ("~", "~ dIkEbIlE"), ("~", "~ düşEbIlE"), ("~", "~ gElEbIlE"), ("~", "~ gErEbIlE"), ("~", "~ gEçEbIlE"), ("~", "~ gIdEbIlE"), ("~", "~ gIrEbIlE"), ("~", "~ görEbIlE"), ("~", "~ kAlAbIlE"), ("~", "~ kAsAbIlE"), ("~", "~ kAyabilE"), ("~", "~ kEsIlEbIlE"), ("~", "~ kaçırabile"), ("~", "~ kılAbilE"), ("~", "~ kırAbilE"), ("~", "~ sıçAbilE"), ("~", "~ tutAbilE"), ("~", "~ vErEbIlE"), ("~", "~ yAtAbIlE"), ("~", "~ yIyEbIlE"), ("~", "~ yapEbilE"), ("~", "~ yırtAbilE"), ("~", "~ ~"), ("~", "~ çAlAbIlE"), ("~", "~ çEkEbIlE"), ("~", "~ çEvIrEbIlE"), ("~", "~ çıkAbilE"), ("~", "~ çıkarabile")], rules {
        "" => [35 1880, 2 186, 0 43, 30 33, 37 17, 33 15, 6 12, 15 12, 39 12, 19 10, 40 7, 23 6, 7 5, 17 4, 29 4, 32 4, 1 3, 9 3, 11 3, 18 3, 21 3, 27 3, 3 2, 4 2, 5 2, 8 2, 10 2, 12 2, 13 2, 14 2, 16 2, 20 2, 22 2, 24 2, 25 2, 26 2, 28 2, 31 2, 34 2, 36 2, 38 2],
        "abile" => [35 1103, 0 43, 33 15, 6 12, 39 12, 40 7, 23 6, 7 5, 29 4, 1 3, 9 3, 11 3, 21 3, 27 3, 4 2, 5 2, 8 2, 22 2, 25 2, 26 2, 28 2, 31 2, 34 2, 36 2],
        "kabile" => [35 20, 39 12, 11 3],
        "çıkabile" => [39 12, 35 1],
        "labile" => [35 116, 0 43, 9 3, 21 3, 26 2, 36 2],
        " alabile" => [0 14],
        "kalabile" => [35 7, 21 3],
        "olabile" => [0 29, 35 8],
        " olabile" => [0 29],
        "ulabile" => [35 26, 9 3],
        "ılabile" => [35 61, 26 2],
        "nabile" => [35 169],
        "pabile" => [33 15, 35 9],
        "rabile" => [35 189, 40 7, 27 3, 4 2, 25 2],
        "arabile" => [35 23, 40 7],
        "kırabile" => [27 3, 35 3],
        "sabile" => [35 9, 22 2],
        "tabile" => [35 135, 6 12, 29 4, 8 2, 31 2, 34 2],
        " atabile" => [6 12],
        "utabile" => [35 10, 29 4],
        "yabile" => [35 293, 23 6, 1 3, 5 2],
        "nayabile" => [35 8, 1 3],
        "oyabile" => [23 6, 35 5],
        "çabile" => [35 7, 7 5, 28 2],
        "şabile" => [35 133],
        "ebile" => [35 777, 2 186, 30 33, 37 17, 15 12, 19 10, 17 4, 32 4, 18 3, 3 2, 10 2, 12 2, 13 2, 14 2, 16 2, 20 2, 24 2, 38 2],
        "debile" => [2 186, 35 54, 18 3],
        " edebile" => [2 186],
        "fedebile" => [35 6],
        "ledebile" => [35 6],
        "redebile" => [35 9],
        "idebile" => [18 3, 35 2],
        "kebile" => [37 17, 35 15, 10 2, 13 2],
        "ekebile" => [37 17, 35 4],
        "lebile" => [35 83, 15 12, 24 2],
        "elebile" => [15 12, 35 11],
        "nebile" => [35 119],
        "rebile" => [35 141, 30 33, 19 10, 16 2, 20 2, 38 2],
        "erebile" => [30 33, 35 18, 16 2],
        "verebile" => [30 33, 35 3],
        "irebile" => [35 97, 19 10, 38 2],
        "girebile" => [19 10, 35 1],
        "ürebile" => [35 22],
        "tebile" => [35 75],
        "yebile" => [35 169, 32 4],
        "iyebile" => [35 8, 32 4],
        "çebile" => [35 8, 17 4, 3 2],
        "ğebile" => [12 2, 35 2],
        "şebile" => [35 81, 14 2],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_CESINE, from CONVERB_POS_ABIL_KEN.
    relation!(CONVERB_POS_ABIL_CESINE, [CONVERB_POS_ABIL_KEN], [("~ken", "~cEsInE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_KEN, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_KEN, [INFINITIVE_POS_PLAIN], [("~k", "~zken")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_INCE, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_INCE, [INFINITIVE_POS_PLAIN], [("~k", "~yIncE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_IP, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_IP, [INFINITIVE_POS_PLAIN], [("~k", "~yIp")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_ELI, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_ELI, [INFINITIVE_POS_PLAIN], [("~k", "~yElI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_ESIYE, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_ESIYE, [INFINITIVE_POS_PLAIN], [("~k", "~yEsIyE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_DIKÇE, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_DIKÇE, [INFINITIVE_POS_PLAIN], [("~k", "~dIkçE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_EREK, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_EREK, [INFINITIVE_POS_PLAIN], [("~k", "~yErEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_DOUBLED, from OPTATIVE_NEG_PLAIN_3SG.
    relation!(
        CONVERB_NEG_PLAIN_DOUBLED,
        [OPTATIVE_NEG_PLAIN_3SG],
        [],
        none,
        true,
        None
    ),
    // CONVERB_NEG_PLAIN_CESINE, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_CESINE, [INFINITIVE_POS_PLAIN], [("~k", "~zcEsInE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_KEN, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_KEN, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzken")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_INCE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_INCE, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyIncE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_IP, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_IP, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyIp")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_ELI, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_ELI, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyElI")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_ESIYE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_ESIYE, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyEsIyE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_DIKÇE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_DIKÇE, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEdIkçE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_EREK, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_EREK, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEyErEk")], rules {
        "" => [0 2369],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_DOUBLED, from OPTATIVE_NEG_ABIL_3SG.
    relation!(CONVERB_NEG_ABIL_DOUBLED, [OPTATIVE_NEG_ABIL_3SG], [("~", "~ AlamEyE"), ("~", "~ EdEmEyE"), ("~", "~ IçEmEyE"), ("~", "~ alamaya"), ("~", "~ aldıramaya"), ("~", "~ anlayamaya"), ("~", "~ atamaya"), ("~", "~ açamaya"), ("~", "~ batamaya"), ("~", "~ bulEmAyA"), ("~", "~ bükEmEyE"), ("~", "~ bırakamaya"), ("~", "~ dEğEmEyE"), ("~", "~ dIkEmEyE"), ("~", "~ düşEmEyE"), ("~", "~ gElEmEyE"), ("~", "~ gErEmEyE"), ("~", "~ gEçEmEyE"), ("~", "~ gIdEmEyE"), ("~", "~ gIrEmEyE"), ("~", "~ görEmEyE"), ("~", "~ kAyamEyE"), ("~", "~ kEsIlEmEyE"), ("~", "~ kalamaya"), ("~", "~ kasamaya"), ("~", "~ kaçıramaya"), ("~", "~ kılEmAyA"), ("~", "~ kırEmAyA"), ("~", "~ oynayamaya"), ("~", "~ sıçEmAyA"), ("~", "~ tutEmAyA"), ("~", "~ vErEmEyE"), ("~", "~ yIyEmEyE"), ("~", "~ yapamaya"), ("~", "~ yatamaya"), ("~", "~ yırtEmAyA"), ("~", "~ ~"), ("~", "~ çEkEmEyE"), ("~", "~ çEvIrEmEyE"), ("~", "~ çalamaya"), ("~", "~ çıkEmAyA"), ("~", "~ çıkaramaya")], rules {
        "" => [36 1880, 1 186, 31 33, 0 29, 37 17, 3 15, 33 15, 6 12, 15 12, 40 12, 19 10, 41 7, 21 6, 7 5, 17 4, 30 4, 32 4, 9 3, 11 3, 18 3, 23 3, 27 3, 28 3, 2 2, 4 2, 5 2, 8 2, 10 2, 12 2, 13 2, 14 2, 16 2, 20 2, 22 2, 24 2, 25 2, 26 2, 29 2, 34 2, 35 2, 38 2, 39 2],
        "a" => [36 1103, 0 29, 3 15, 33 15, 6 12, 40 12, 41 7, 21 6, 7 5, 30 4, 9 3, 11 3, 23 3, 27 3, 28 3, 4 2, 5 2, 8 2, 24 2, 25 2, 26 2, 29 2, 34 2, 35 2, 39 2],
        "kamaya" => [36 20, 40 12, 11 3],
        "çıkamaya" => [40 12, 36 1],
        "lamaya" => [36 116, 0 29, 3 15, 9 3, 23 3, 26 2, 39 2],
        "alamaya" => [36 21, 3 15, 23 3, 39 2],
        " alamaya" => [3 15],
        "olamaya" => [0 29, 36 8],
        " olamaya" => [0 29],
        "ulamaya" => [36 26, 9 3],
        "ılamaya" => [36 61, 26 2],
        "namaya" => [36 169],
        "pamaya" => [33 15, 36 9],
        "ramaya" => [36 189, 41 7, 27 3, 4 2, 25 2],
        "aramaya" => [36 23, 41 7],
        "kıramaya" => [27 3, 36 3],
        "samaya" => [36 9, 24 2],
        "tamaya" => [36 135, 6 12, 30 4, 8 2, 34 2, 35 2],
        " atamaya" => [6 12],
        "utamaya" => [36 10, 30 4],
        "yamaya" => [36 293, 21 6, 28 3, 5 2],
        "nayamaya" => [36 8, 28 3],
        "oyamaya" => [21 6, 36 5],
        "çamaya" => [36 7, 7 5, 29 2],
        "şamaya" => [36 133],
        "e" => [36 777, 1 186, 31 33, 37 17, 15 12, 19 10, 17 4, 32 4, 18 3, 2 2, 10 2, 12 2, 13 2, 14 2, 16 2, 20 2, 22 2, 38 2],
        "demeye" => [1 186, 36 54, 18 3],
        " edemeye" => [1 186],
        "fedemeye" => [36 6],
        "ledemeye" => [36 6],
        "redemeye" => [36 9],
        "idemeye" => [18 3, 36 2],
        "kemeye" => [37 17, 36 15, 10 2, 13 2],
        "ekemeye" => [37 17, 36 4],
        "lemeye" => [36 83, 15 12, 22 2],
        "elemeye" => [15 12, 36 11],
        "nemeye" => [36 119],
        "remeye" => [36 141, 31 33, 19 10, 16 2, 20 2, 38 2],
        "eremeye" => [31 33, 36 18, 16 2],
        "veremeye" => [31 33, 36 3],
        "iremeye" => [36 97, 19 10, 38 2],
        "giremeye" => [19 10, 36 1],
        "üremeye" => [36 22],
        "temeye" => [36 75],
        "yemeye" => [36 169, 32 4],
        "iyemeye" => [36 8, 32 4],
        "çemeye" => [36 8, 17 4, 2 2],
        "ğemeye" => [12 2, 36 2],
        "şemeye" => [36 81, 14 2],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_CESINE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_CESINE, [POS_PLAIN_FUT_1SG], [("~cEğIm", "~mEzcEsInE")], rules {
        "" => [0 2369],
    } listed {}, true, None),
];
