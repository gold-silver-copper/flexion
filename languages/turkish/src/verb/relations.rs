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
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_3SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_3SG, [POS_PLAIN_AOR_1SG], [("~Im", "~")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_1PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_1PL, [POS_PLAIN_AOR_1SG], [("~m", "~z")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_2PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_2PL, [POS_PLAIN_AOR_1SG], [("~Im", "~sInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_3PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_3PL, [POS_PLAIN_AOR_1SG], [("~Im", "~lAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_1SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_1SG, [POS_PLAIN_AOR_1SG], [("~Im", "~mIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_2SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_2SG, [POS_PLAIN_AOR_1SG], [("~Im", "~mIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_3SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_3SG, [POS_PLAIN_AOR_1SG], [("~Im", "~mIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_1PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_1PL, [POS_PLAIN_AOR_1SG], [("~Im", "~mIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_2PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_2PL, [POS_PLAIN_AOR_1SG], [("~Im", "~mIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_EVID_3PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_EVID_3PL, [POS_PLAIN_AOR_1SG], [("~Im", "~lArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_1SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_1SG, [POS_PLAIN_AOR_1SG], [("~Im", "~dIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_2SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_2SG, [POS_PLAIN_AOR_1SG], [("~Im", "~dIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_3SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_3SG, [POS_PLAIN_AOR_1SG], [("~Im", "~dI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_1PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_1PL, [POS_PLAIN_AOR_1SG], [("~Im", "~dIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_2PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_2PL, [POS_PLAIN_AOR_1SG], [("~Im", "~dInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_PAST_3PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_PAST_3PL, [POS_PLAIN_AOR_1SG], [("~Im", "~lArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_1SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_1SG, [POS_PLAIN_AOR_1SG], [("~Im", "~sAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_2SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_2SG, [POS_PLAIN_AOR_1SG], [("~Im", "~sAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_3SG, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_3SG, [POS_PLAIN_AOR_1SG], [("~Im", "~sA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_1PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_1PL, [POS_PLAIN_AOR_1SG], [("~Im", "~sAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_2PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_2PL, [POS_PLAIN_AOR_1SG], [("~Im", "~sAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_AOR_COND_3PL, from POS_PLAIN_AOR_1SG.
    relation!(POS_PLAIN_AOR_COND_3PL, [POS_PLAIN_AOR_1SG], [("~Im", "~lArsA")], rules {
        "" => [0 2377],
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
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_3SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_3SG, [POS_PLAIN_PROG_1SG], [("~Im", "~")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_1PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_1PL, [POS_PLAIN_PROG_1SG], [("~m", "~z")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_2PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_2PL, [POS_PLAIN_PROG_1SG], [("~Im", "~sInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_3PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_3PL, [POS_PLAIN_PROG_1SG], [("~Im", "~lAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_1SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_1SG, [POS_PLAIN_PROG_1SG], [("~Im", "~mIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_2SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_2SG, [POS_PLAIN_PROG_1SG], [("~Im", "~mIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_3SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_3SG, [POS_PLAIN_PROG_1SG], [("~Im", "~mIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_1PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_1PL, [POS_PLAIN_PROG_1SG], [("~Im", "~mIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_2PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_2PL, [POS_PLAIN_PROG_1SG], [("~Im", "~mIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_EVID_3PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_EVID_3PL, [POS_PLAIN_PROG_1SG], [("~Im", "~lArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_1SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_1SG, [POS_PLAIN_PROG_1SG], [("~Im", "~dIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_2SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_2SG, [POS_PLAIN_PROG_1SG], [("~Im", "~dIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_3SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_3SG, [POS_PLAIN_PROG_1SG], [("~Im", "~dI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_1PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_1PL, [POS_PLAIN_PROG_1SG], [("~Im", "~dIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_2PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_2PL, [POS_PLAIN_PROG_1SG], [("~Im", "~dInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_PAST_3PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_PAST_3PL, [POS_PLAIN_PROG_1SG], [("~Im", "~lArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_1SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_1SG, [POS_PLAIN_PROG_1SG], [("~Im", "~sAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_2SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_2SG, [POS_PLAIN_PROG_1SG], [("~Im", "~sAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_3SG, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_3SG, [POS_PLAIN_PROG_1SG], [("~Im", "~sA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_1PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_1PL, [POS_PLAIN_PROG_1SG], [("~Im", "~sAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_2PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_2PL, [POS_PLAIN_PROG_1SG], [("~Im", "~sAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_PROG_COND_3PL, from POS_PLAIN_PROG_1SG.
    relation!(POS_PLAIN_PROG_COND_3PL, [POS_PLAIN_PROG_1SG], [("~Im", "~lArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_1SG, from IMPERATIVE_POS_PLAIN_2SG.
    relation!(POS_PLAIN_EVID_1SG, [IMPERATIVE_POS_PLAIN_2SG], [("~", "~mIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_2SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_2SG, [POS_PLAIN_EVID_1SG], [("~Im", "~sIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_3SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_3SG, [POS_PLAIN_EVID_1SG], [("~Im", "~")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_1PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_1PL, [POS_PLAIN_EVID_1SG], [("~m", "~z")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_2PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_2PL, [POS_PLAIN_EVID_1SG], [("~Im", "~sInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_3PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_3PL, [POS_PLAIN_EVID_1SG], [("~Im", "~lAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_1SG, from POS_PLAIN_EVID_2SG.
    relation!(POS_PLAIN_EVID_EVID_1SG, [POS_PLAIN_EVID_2SG], [("~sIn", "~mIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_2SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_EVID_2SG, [POS_PLAIN_EVID_1SG], [("~Im", "~mIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_3SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_EVID_3SG, [POS_PLAIN_EVID_1SG], [("~Im", "~mIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_1PL, from POS_PLAIN_EVID_2SG.
    relation!(POS_PLAIN_EVID_EVID_1PL, [POS_PLAIN_EVID_2SG], [("~sIn", "~mIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_2PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_EVID_2PL, [POS_PLAIN_EVID_1SG], [("~Im", "~mIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_EVID_3PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_EVID_3PL, [POS_PLAIN_EVID_1SG], [("~Im", "~lArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_1SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_1SG, [POS_PLAIN_EVID_1SG], [("~Im", "~tIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_2SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_2SG, [POS_PLAIN_EVID_1SG], [("~Im", "~tIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_3SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_3SG, [POS_PLAIN_EVID_1SG], [("~Im", "~tI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_1PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_1PL, [POS_PLAIN_EVID_1SG], [("~Im", "~tIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_2PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_2PL, [POS_PLAIN_EVID_1SG], [("~Im", "~tInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_PAST_3PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_PAST_3PL, [POS_PLAIN_EVID_1SG], [("~Im", "~lArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_1SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_1SG, [POS_PLAIN_EVID_1SG], [("~Im", "~sAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_2SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_2SG, [POS_PLAIN_EVID_1SG], [("~Im", "~sAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_3SG, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_3SG, [POS_PLAIN_EVID_1SG], [("~Im", "~sA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_1PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_1PL, [POS_PLAIN_EVID_1SG], [("~Im", "~sAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_2PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_2PL, [POS_PLAIN_EVID_1SG], [("~Im", "~sAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_EVID_COND_3PL, from POS_PLAIN_EVID_1SG.
    relation!(POS_PLAIN_EVID_COND_3PL, [POS_PLAIN_EVID_1SG], [("~Im", "~lArsA")], rules {
        "" => [0 2377],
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
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_3SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~k")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_1PL, [POS_PLAIN_FUT_1SG], [("~m", "~z")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_2PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~kmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ktInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~ksAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_FUT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_PLAIN_FUT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_1SG, [INFINITIVE_POS_PLAIN], [("~", "~tAyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_2SG, [INFINITIVE_POS_PLAIN], [("~", "~tAsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_3SG, [INFINITIVE_POS_PLAIN], [("~", "~tA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_1PL, [INFINITIVE_POS_PLAIN], [("~", "~tAyIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_2PL, [INFINITIVE_POS_PLAIN], [("~", "~tAsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_3PL, [INFINITIVE_POS_PLAIN], [("~", "~tAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~", "~tAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~", "~tAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~", "~tAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~", "~tAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~", "~tAymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~", "~tAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~", "~tAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~", "~tAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~", "~tAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~", "~tAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~", "~tAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~", "~tAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_1SG, [INFINITIVE_POS_PLAIN], [("~", "~tAysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_2SG, [INFINITIVE_POS_PLAIN], [("~", "~tAysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_3SG, [INFINITIVE_POS_PLAIN], [("~", "~tAysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_1PL, [INFINITIVE_POS_PLAIN], [("~", "~tAysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_2PL, [INFINITIVE_POS_PLAIN], [("~", "~tAysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_CONT_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_CONT_COND_3PL, [INFINITIVE_POS_PLAIN], [("~", "~tAlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~lI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIyIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~lIysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_PLAIN_NECESS_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(POS_PLAIN_NECESS_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~lIlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_AOR_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrIm")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrsIn")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIr")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrIz")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrsInIz")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrlAr")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrmIşIm")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrmIşsIn")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrmIş")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrmIşIz")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrmIşsInIz")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrlArmIş")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrdIm")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrdIn")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrdI")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrdIk")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrdInIz")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrlArdI")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrsAm")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrsAn")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrsA")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrsAk")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrsAnIz")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_AOR_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_AOR_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrlArsA")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // POS_ABIL_PROG_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyor")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyormIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyormIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyormIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyormIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyormIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyordIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyordIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyordI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyordIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyordInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_PROG_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_PROG_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIyorlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIştIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIştIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIştI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIştIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIştInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_EVID_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_EVID_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmIşlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAğIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAksIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAğIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAksInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAklAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAkmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAkmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAkmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAkmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bIlAcAkmIşsInIz"), ("~cağım", "~bilecekmişsiniz")], rules {
        "" => [1 1289, 0 1088],
        "im" => [0 1088],
        "ım" => [1 1289],
    } listed {}, true, None),
    // POS_ABIL_FUT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAklArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAktIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAktIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAktI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAktIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAktInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAklArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAksAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAksAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAksA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAksAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAksAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_FUT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_FUT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAklArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAyIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bIlmAktAymIşsInIz"), ("~cağım", "~bilmekteymişsiniz")], rules {
        "" => [1 1289, 0 1088],
        "im" => [0 1088],
        "ım" => [1 1289],
    } listed {}, true, None),
    // POS_ABIL_CONT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_CONT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_CONT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAktAlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIyIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bIlmAlIymIşsInIz"), ("~cağım", "~bilmeliymişsiniz")], rules {
        "" => [1 1289, 0 1088],
        "im" => [0 1088],
        "ım" => [1 1289],
    } listed {}, true, None),
    // POS_ABIL_NECESS_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // POS_ABIL_NECESS_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(POS_ABIL_NECESS_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAlIlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~m")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~zsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~z")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~zsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~zlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~zmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~zmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~zmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~zmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~zmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~zlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~zdIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~zdIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~zdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~zdIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~zdInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~zlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~zsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~zsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~zsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~zsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~zsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_AOR_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_AOR_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~zlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_1SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_1SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_2SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_2SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_3SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_3SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yor")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_1PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_1PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_2PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_2PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_3PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_3PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_1SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_1SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_2SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_2SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_3SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_3SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_1PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_1PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_2PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_2PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yormIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_EVID_3PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_EVID_3PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_1SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_1SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_2SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_2SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_3SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_3SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_1PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_1PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_2PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_2PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yordInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_PAST_3PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_PAST_3PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_1SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_1SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_2SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_2SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_3SG, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_3SG, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_1PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_1PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_2PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_2PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_PROG_COND_3PL, from POS_PLAIN_EVID_1SG.
    relation!(NEG_PLAIN_PROG_COND_3PL, [POS_PLAIN_EVID_1SG], [("~şIm", "~yorlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIştIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIştIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIştI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIştIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIştInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_EVID_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_EVID_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mIşlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAğIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAksIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAğIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAksInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAklAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAkmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAkmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAkmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAkmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAkmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAklArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAktIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAktIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAktI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAktIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAktInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAklArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAksAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAksAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAksA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAksAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAksAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_FUT_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_FUT_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAklArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAyIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_CONT_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_CONT_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAktAlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIyIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_PLAIN_NECESS_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(NEG_PLAIN_NECESS_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~mAlIlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzdIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzdIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzdIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzdInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_AOR_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_AOR_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyor")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyormIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyormIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyormIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyormIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyormIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyordIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyordIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyordI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyordIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyordInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_PROG_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_PROG_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mIyorlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIştIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIştIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIştI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIştIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIştInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_EVID_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_EVID_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmIşlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAğIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAksIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAğIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAksInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAklAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAkmIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAkmIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAkmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAkmIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAkmIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAklArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAktIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAktIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAktI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAktIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAktInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAklArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAksAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAksAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAksA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAksAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAksAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_FUT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_FUT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAklArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAyIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_CONT_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_CONT_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAktAlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIyIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // NEG_ABIL_NECESS_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(NEG_ABIL_NECESS_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAlIlArsA")], rules {
        "" => [0 2377],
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
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_3SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_3SG, [PAST_POS_PLAIN_1SG], [("~m", "~")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_1PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_1PL, [PAST_POS_PLAIN_1SG], [("~m", "~k")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_2PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_2PL, [PAST_POS_PLAIN_1SG], [("~m", "~nIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_3PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_3PL, [PAST_POS_PLAIN_1SG], [("~m", "~lAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_1SG, from PAST_POS_PLAIN_2SG.
    relation!(PAST_POS_PLAIN_PAST_1SG, [PAST_POS_PLAIN_2SG], [("~n", "~ydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_2SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_2SG, [PAST_POS_PLAIN_1SG], [("~m", "~ydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_3SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_3SG, [PAST_POS_PLAIN_1SG], [("~m", "~ydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_1PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_1PL, [PAST_POS_PLAIN_1SG], [("~m", "~ydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_2PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_2PL, [PAST_POS_PLAIN_1SG], [("~m", "~ydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_PAST_3PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_PAST_3PL, [PAST_POS_PLAIN_1SG], [("~m", "~lArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_1SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_1SG, [PAST_POS_PLAIN_1SG], [("~m", "~ysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_2SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_2SG, [PAST_POS_PLAIN_1SG], [("~m", "~ysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_3SG, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_3SG, [PAST_POS_PLAIN_1SG], [("~m", "~ysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_1PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_1PL, [PAST_POS_PLAIN_1SG], [("~m", "~ysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_2PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_2PL, [PAST_POS_PLAIN_1SG], [("~m", "~ysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_PLAIN_COND_3PL, from PAST_POS_PLAIN_1SG.
    relation!(PAST_POS_PLAIN_COND_3PL, [PAST_POS_PLAIN_1SG], [("~m", "~lArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_POS_ABIL_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_POS_ABIL_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_1SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~dI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_1PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~dInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_1SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_2SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_3SG, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_1PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_2PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_PLAIN_COND_3PL, from INFINITIVE_POS_PLAIN.
    relation!(PAST_NEG_PLAIN_COND_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_1SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIysAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_2SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIysAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_3SG, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIysA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_1PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIysAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_2PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIysAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PAST_NEG_ABIL_COND_3PL, from POS_PLAIN_FUT_1SG.
    relation!(PAST_NEG_ABIL_COND_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIlArsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_1SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~sA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_1PL, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAymIşIm")], rules {
        "" => [0 2376],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAymIşsIn")], rules {
        "" => [0 2376],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAymIş")], rules {
        "" => [0 2376],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAymIşIz")], rules {
        "" => [0 2376],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAymIşsInIz")], rules {
        "" => [0 2376],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_PLAIN_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_POS_PLAIN_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_POS_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_POS_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~sAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~sAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~sA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~sAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~sAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~sAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~sAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~sAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~sAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~sAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~sAymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~sAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~sAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~sAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~sAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~sAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~sAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_PLAIN_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(CONDITIONAL_NEG_PLAIN_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~sAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAnIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONDITIONAL_NEG_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(CONDITIONAL_NEG_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~yIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~sIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~lIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~sInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~lAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~lArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~ydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_PLAIN_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_PLAIN_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~lArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAlIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_POS_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_POS_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_1SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_1PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAlIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_1SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_2SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_3SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_1PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_2PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_EVID_3PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_EVID_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_1SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_2SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_3SG, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_1PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_2PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_PLAIN_PAST_3PL, from INFINITIVE_POS_PLAIN.
    relation!(OPTATIVE_NEG_PLAIN_PAST_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAyIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAlIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAymIşIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAymIşsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAymIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAymIşIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAymIşsInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_EVID_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_EVID_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAlArmIş")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_1SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAydIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_2SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAydIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_3SG, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAydI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_1PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAydIk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_2PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAydInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // OPTATIVE_NEG_ABIL_PAST_3PL, from POS_PLAIN_FUT_1SG.
    relation!(OPTATIVE_NEG_ABIL_PAST_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAlArdI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_POS_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~mAk", "~")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_3SG, from POS_PLAIN_EVID_1SG.
    relation!(IMPERATIVE_POS_PLAIN_3SG, [POS_PLAIN_EVID_1SG], [("~mIşIm", "~sIn")], rules {
        "" => [0 2377],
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
    relation!(IMPERATIVE_POS_PLAIN_3PL, [POS_PLAIN_EVID_1SG], [("~mIşIm", "~sInlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_2SG_FORMAL, from IMPERATIVE_POS_PLAIN_2PL.
    relation!(IMPERATIVE_POS_PLAIN_2SG_FORMAL, [IMPERATIVE_POS_PLAIN_2PL], [("~", "~Iz")], rules {
        "" => [0 2377],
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
    relation!(IMPERATIVE_POS_PLAIN_2SG_URGING, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAnA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_PLAIN_2PL_URGING, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_POS_PLAIN_2PL_URGING, [INFINITIVE_POS_PLAIN], [("~mAk", "~sAnIzA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bil")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsInlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_2SG_FORMAL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_2SG_FORMAL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilInIz")], rules {
        "" => [0 2377],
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
    relation!(IMPERATIVE_POS_ABIL_2SG_URGING, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAnA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_POS_ABIL_2PL_URGING, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_POS_ABIL_2PL_URGING, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilsAnIzA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_2SG, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_3SG, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~sIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_2PL, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_3PL, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~sInlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_2SG_FORMAL, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_2SG_FORMAL, [INFINITIVE_POS_PLAIN], [("~k", "~yInIz")], rules {
        "" => [0 2377],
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
    relation!(IMPERATIVE_NEG_PLAIN_2SG_URGING, [INFINITIVE_POS_PLAIN], [("~k", "~sAnA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_PLAIN_2PL_URGING, from INFINITIVE_POS_PLAIN.
    relation!(IMPERATIVE_NEG_PLAIN_2PL_URGING, [INFINITIVE_POS_PLAIN], [("~k", "~sAnIzA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_2SG, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_3SG, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_2PL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_3PL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsInlAr")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_2SG_FORMAL, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_2SG_FORMAL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyInIz")], rules {
        "" => [0 2377],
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
    relation!(IMPERATIVE_NEG_ABIL_2SG_URGING, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAnA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // IMPERATIVE_NEG_ABIL_2PL_URGING, from POS_PLAIN_FUT_1SG.
    relation!(IMPERATIVE_NEG_ABIL_2PL_URGING, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAsAnIzA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // INFINITIVE_POS_ABIL, from POS_PLAIN_FUT_1SG.
    relation!(INFINITIVE_POS_ABIL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // INFINITIVE_NEG_PLAIN, from INFINITIVE_POS_PLAIN.
    relation!(INFINITIVE_NEG_PLAIN, [INFINITIVE_POS_PLAIN], [("~k", "~mAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // INFINITIVE_NEG_ABIL, from POS_PLAIN_FUT_1SG.
    relation!(INFINITIVE_NEG_ABIL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmAk")], rules {
        "" => [0 2377],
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
    relation!(VERBAL_NOUN_POS_ABIL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilmA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // VERBAL_NOUN_NEG_PLAIN, from INFINITIVE_POS_PLAIN.
    relation!(VERBAL_NOUN_NEG_PLAIN, [INFINITIVE_POS_PLAIN], [("~k", "~mA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // VERBAL_NOUN_NEG_ABIL, from POS_PLAIN_FUT_1SG.
    relation!(VERBAL_NOUN_NEG_ABIL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAmA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // PARTICIPLE_POS_PLAIN_AN, from POS_PLAIN_FUT_1SG.
    relation!(PARTICIPLE_POS_PLAIN_AN, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~n")], rules {
        "" => [0 2377],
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
    relation!(PARTICIPLE_POS_ABIL_AN, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAn")], rules {
        "" => [0 2377],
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
    relation!(PARTICIPLE_NEG_PLAIN_AN, [INFINITIVE_POS_PLAIN], [("~k", "~yAn")], rules {
        "" => [0 2377],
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
    relation!(PARTICIPLE_NEG_ABIL_AN, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAn")], rules {
        "" => [0 2377],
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
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_2SG, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_2SG, [PAST_POS_PLAIN_1SG], [("~m", "~ğIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_3SG, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_3SG, [PAST_POS_PLAIN_1SG], [("~m", "~ğI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_1PL, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_1PL, [PAST_POS_PLAIN_1SG], [("~m", "~ğImIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_2PL, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_2PL, [PAST_POS_PLAIN_1SG], [("~m", "~ğInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_DIK_3PL, from PAST_POS_PLAIN_1SG.
    relation!(RELATIVE_POS_PLAIN_DIK_3PL, [PAST_POS_PLAIN_1SG], [("~m", "~klArI")], rules {
        "" => [0 2377],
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
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_ACAK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_PLAIN_ACAK_3SG, [POS_PLAIN_FUT_1SG], [("~m", "~")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_ACAK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_PLAIN_ACAK_1PL, [POS_PLAIN_FUT_1SG], [("~", "~Iz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_ACAK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_PLAIN_ACAK_2PL, [POS_PLAIN_FUT_1SG], [("~m", "~nIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_PLAIN_ACAK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_PLAIN_ACAK_3PL, [POS_PLAIN_FUT_1SG], [("~ğIm", "~klArI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_1SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIğIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_2SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIğIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIğI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIğImIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIğInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_DIK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_DIK_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIklArI")], rules {
        "" => [0 2377],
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
    relation!(RELATIVE_POS_ABIL_ACAK_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAğIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_ACAK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_ACAK_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAğI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_ACAK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_ACAK_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAğImIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_ACAK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_ACAK_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAğInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_POS_ABIL_ACAK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_POS_ABIL_ACAK_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAcAklArI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_1SG, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_1SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIğIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_2SG, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIğIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_3SG, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~dIğI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_1PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIğImIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_2PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIğInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_DIK_3PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_DIK_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~dIklArI")], rules {
        "" => [0 2377],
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
    relation!(RELATIVE_NEG_PLAIN_ACAK_2SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAğIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_ACAK_3SG, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_ACAK_3SG, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAğI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_ACAK_1PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_ACAK_1PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAğImIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_ACAK_2PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_ACAK_2PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAğInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_PLAIN_ACAK_3PL, from INFINITIVE_POS_PLAIN.
    relation!(RELATIVE_NEG_PLAIN_ACAK_3PL, [INFINITIVE_POS_PLAIN], [("~k", "~yAcAklArI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_1SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_1SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIğIm")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_2SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIğIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIğI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIğImIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIğInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_DIK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_DIK_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIklArI")], rules {
        "" => [0 2377],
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
    relation!(RELATIVE_NEG_ABIL_ACAK_2SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAğIn")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_ACAK_3SG, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_ACAK_3SG, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAğI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_ACAK_1PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_ACAK_1PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAğImIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_ACAK_2PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_ACAK_2PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAğInIz")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // RELATIVE_NEG_ABIL_ACAK_3PL, from POS_PLAIN_FUT_1SG.
    relation!(RELATIVE_NEG_ABIL_ACAK_3PL, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAcAklArI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_KEN, from POS_PLAIN_AOR_1SG.
    relation!(CONVERB_POS_PLAIN_KEN, [POS_PLAIN_AOR_1SG], [("~Im", "~ken")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_INCE, from IMPERATIVE_POS_PLAIN_2PL.
    relation!(CONVERB_POS_PLAIN_INCE, [IMPERATIVE_POS_PLAIN_2PL], [("~", "~cA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_IP, from IMPERATIVE_POS_PLAIN_2PL.
    relation!(CONVERB_POS_PLAIN_IP, [IMPERATIVE_POS_PLAIN_2PL], [("~n", "~p")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_ELI, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_PLAIN_ELI, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~lI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_ESIYE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_PLAIN_ESIYE, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~sIyA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_DIKÇE, from PAST_POS_PLAIN_1SG.
    relation!(CONVERB_POS_PLAIN_DIKÇE, [PAST_POS_PLAIN_1SG], [("~m", "~kçA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_EREK, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_PLAIN_EREK, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~rAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_DOUBLED, from OPTATIVE_POS_PLAIN_3SG.
    relation!(CONVERB_POS_PLAIN_DOUBLED, [OPTATIVE_POS_PLAIN_3SG], [("~", "~ AdA"), ("~", "~ IçA"), ("~", "~ alA"), ("~", "~ aldIrA"), ("~", "~ anlAyA"), ("~", "~ atA"), ("~", "~ açA"), ("~", "~ batA"), ("~", "~ bulA"), ("~", "~ bükA"), ("~", "~ bırAkA"), ("~", "~ dAğA"), ("~", "~ dIkA"), ("~", "~ düşA"), ("~", "~ gAlA"), ("~", "~ gArA"), ("~", "~ gAçA"), ("~", "~ gIdA"), ("~", "~ gIrA"), ("~", "~ görA"), ("~", "~ kAsIlA"), ("~", "~ kalA"), ("~", "~ kasA"), ("~", "~ kaçIrA"), ("~", "~ koyA"), ("~", "~ kılA"), ("~", "~ kırA"), ("~", "~ olA"), ("~", "~ oynAyA"), ("~", "~ sıçA"), ("~", "~ tutA"), ("~", "~ vArA"), ("~", "~ yIyA"), ("~", "~ yapA"), ("~", "~ yatA"), ("~", "~ yırtA"), ("~", "~ ~"), ("~", "~ çAkA"), ("~", "~ çAvIrA"), ("~", "~ çalA"), ("~", "~ çıkA"), ("~", "~ çıkArA")], rules {
        "" => [36 1885, 0 186, 31 33, 27 29, 37 17, 2 15, 33 15, 5 13, 14 12, 40 12, 18 10, 24 7, 41 7, 6 5, 16 4, 30 4, 32 4, 8 3, 10 3, 17 3, 21 3, 26 3, 28 3, 1 2, 3 2, 4 2, 7 2, 9 2, 11 2, 12 2, 13 2, 15 2, 19 2, 20 2, 22 2, 23 2, 25 2, 29 2, 34 2, 35 2, 38 2, 39 2],
        "a" => [36 1106, 27 29, 2 15, 33 15, 5 13, 40 12, 24 7, 41 7, 6 5, 30 4, 8 3, 10 3, 21 3, 26 3, 28 3, 3 2, 4 2, 7 2, 22 2, 23 2, 25 2, 29 2, 34 2, 35 2, 39 2],
        "ka" => [36 20, 40 12, 10 3],
        "aka" => [36 7, 10 3],
        "ıka" => [40 12, 36 6],
        " çıka" => [40 12],
        "la" => [36 117, 27 29, 2 15, 8 3, 21 3, 25 2, 39 2],
        "ala" => [36 21, 2 15, 21 3, 39 2],
        " ala" => [2 15],
        "kala" => [36 7, 21 3],
        "ola" => [27 29, 36 9],
        " ola" => [27 29],
        "ula" => [36 26, 8 3],
        "bula" => [8 3, 36 1],
        "ıla" => [36 61, 25 2],
        "na" => [36 170],
        "pa" => [33 15, 36 9],
        "yapa" => [33 15, 36 1],
        "ra" => [36 189, 41 7, 26 3, 3 2, 23 2],
        "ara" => [36 23, 41 7],
        "kara" => [41 7, 36 3],
        " aldıra" => [3 2],
        "kıra" => [26 3, 36 3],
        "tıra" => [36 59],
        "çıra" => [23 2, 36 1],
        "sa" => [36 9, 22 2],
        "ta" => [36 135, 5 13, 30 4, 7 2, 34 2, 35 2],
        " ata" => [5 13],
        "bata" => [7 2, 36 1],
        "lata" => [36 41],
        "yata" => [34 2, 36 2],
        "rta" => [36 34, 35 2],
        "uta" => [36 10, 30 4],
        "ya" => [36 294, 24 7, 28 3, 4 2],
        "laya" => [36 201, 4 2],
        " anlaya" => [4 2],
        "naya" => [36 8, 28 3],
        "oya" => [24 7, 36 5],
        "ça" => [36 7, 6 5, 29 2],
        " aça" => [6 5],
        "şa" => [36 133],
        "e" => [36 779, 0 186, 31 33, 37 17, 14 12, 18 10, 16 4, 32 4, 17 3, 1 2, 9 2, 11 2, 12 2, 13 2, 15 2, 19 2, 20 2, 38 2],
        "de" => [0 186, 36 54, 17 3],
        " ede" => [0 186],
        "dede" => [36 5],
        "fede" => [36 6],
        "lede" => [36 6],
        "mede" => [36 5],
        "rede" => [36 9],
        "ide" => [17 3, 36 2],
        "ke" => [37 17, 36 15, 9 2, 12 2],
        "eke" => [37 17, 36 4],
        "le" => [36 83, 14 12, 20 2],
        "ele" => [14 12, 36 11],
        "gele" => [14 12, 36 1],
        "ile" => [36 52, 20 2],
        "ne" => [36 119],
        "re" => [36 141, 31 33, 18 10, 15 2, 19 2, 38 2],
        "ere" => [31 33, 36 18, 15 2],
        "vere" => [31 33, 36 3],
        "ire" => [36 97, 18 10, 38 2],
        "dire" => [36 34],
        "gire" => [18 10, 36 1],
        "tire" => [36 48],
        "öre" => [36 4, 19 2],
        "üre" => [36 22],
        "te" => [36 75],
        "ye" => [36 170, 32 4],
        "eye" => [36 151],
        "iye" => [36 8, 32 4],
        "ze" => [36 12],
        "çe" => [36 8, 16 4, 1 2],
        "ğe" => [11 2, 36 2],
        "şe" => [36 82, 13 2],
        "düşe" => [13 2, 36 1],
    } listed {}, true, None),
    // CONVERB_POS_PLAIN_CESINE, from POS_PLAIN_AOR_1SG.
    relation!(CONVERB_POS_PLAIN_CESINE, [POS_PLAIN_AOR_1SG], [("~Im", "~cAsInA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_KEN, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_KEN, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrkAn")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_INCE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_INCE, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIncA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_IP, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_IP, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIp")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_ELI, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_ELI, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAlI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_ESIYE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_ESIYE, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilAsIyA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_DIKÇE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_DIKÇE, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bildIkçA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_EREK, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_EREK, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilArAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_DOUBLED, from OPTATIVE_POS_ABIL_3SG.
    relation!(CONVERB_POS_ABIL_DOUBLED, [OPTATIVE_POS_ABIL_3SG], [("~", "~ AdAbIlA"), ("~", "~ IçAbIlA"), ("~", "~ alAbilA"), ("~", "~ aldIrAbilA"), ("~", "~ anlAyAbilA"), ("~", "~ atAbilA"), ("~", "~ açAbilA"), ("~", "~ batAbilA"), ("~", "~ bulAbilA"), ("~", "~ bükAbIlA"), ("~", "~ bırAkAbilA"), ("~", "~ dAğAbIlA"), ("~", "~ dIkAbIlA"), ("~", "~ düşAbIlA"), ("~", "~ gAlAbIlA"), ("~", "~ gArAbIlA"), ("~", "~ gAçAbIlA"), ("~", "~ gIdAbIlA"), ("~", "~ gIrAbIlA"), ("~", "~ görAbIlA"), ("~", "~ kAsIlAbIlA"), ("~", "~ kalAbilA"), ("~", "~ kasAbilA"), ("~", "~ kaçIrAbilA"), ("~", "~ koyAbilA"), ("~", "~ kılAbilA"), ("~", "~ kırAbilA"), ("~", "~ olAbilA"), ("~", "~ oynAyAbilA"), ("~", "~ sıçAbilA"), ("~", "~ tutAbilA"), ("~", "~ vArAbIlA"), ("~", "~ yIyAbIlA"), ("~", "~ yapAbilA"), ("~", "~ yatAbilA"), ("~", "~ yırtAbilA"), ("~", "~ ~"), ("~", "~ çAkAbIlA"), ("~", "~ çAvIrAbIlA"), ("~", "~ çalAbilA"), ("~", "~ çıkAbilA"), ("~", "~ çıkArAbilA")], rules {
        "" => [36 1885, 0 186, 31 33, 27 29, 37 17, 2 15, 33 15, 5 13, 14 12, 40 12, 18 10, 24 7, 41 7, 6 5, 16 4, 30 4, 32 4, 8 3, 10 3, 17 3, 21 3, 26 3, 28 3, 1 2, 3 2, 4 2, 7 2, 9 2, 11 2, 12 2, 13 2, 15 2, 19 2, 20 2, 22 2, 23 2, 25 2, 29 2, 34 2, 35 2, 38 2, 39 2],
        "abile" => [36 1106, 27 29, 2 15, 33 15, 5 13, 40 12, 24 7, 41 7, 6 5, 30 4, 8 3, 10 3, 21 3, 26 3, 28 3, 3 2, 4 2, 7 2, 22 2, 23 2, 25 2, 29 2, 34 2, 35 2, 39 2],
        "kabile" => [36 20, 40 12, 10 3],
        "çıkabile" => [40 12, 36 1],
        "labile" => [36 117, 27 29, 2 15, 8 3, 21 3, 25 2, 39 2],
        "alabile" => [36 21, 2 15, 21 3, 39 2],
        " alabile" => [2 15],
        "olabile" => [27 29, 36 9],
        " olabile" => [27 29],
        "ulabile" => [36 26, 8 3],
        "ılabile" => [36 61, 25 2],
        "nabile" => [36 170],
        "pabile" => [33 15, 36 9],
        "rabile" => [36 189, 41 7, 26 3, 3 2, 23 2],
        "arabile" => [36 23, 41 7],
        "kırabile" => [26 3, 36 3],
        "sabile" => [36 9, 22 2],
        "tabile" => [36 135, 5 13, 30 4, 7 2, 34 2, 35 2],
        " atabile" => [5 13],
        "utabile" => [36 10, 30 4],
        "yabile" => [36 294, 24 7, 28 3, 4 2],
        "nayabile" => [36 8, 28 3],
        "oyabile" => [24 7, 36 5],
        "çabile" => [36 7, 6 5, 29 2],
        "şabile" => [36 133],
        "ebile" => [36 779, 0 186, 31 33, 37 17, 14 12, 18 10, 16 4, 32 4, 17 3, 1 2, 9 2, 11 2, 12 2, 13 2, 15 2, 19 2, 20 2, 38 2],
        "debile" => [0 186, 36 54, 17 3],
        " edebile" => [0 186],
        "fedebile" => [36 6],
        "ledebile" => [36 6],
        "redebile" => [36 9],
        "idebile" => [17 3, 36 2],
        "kebile" => [37 17, 36 15, 9 2, 12 2],
        "ekebile" => [37 17, 36 4],
        "lebile" => [36 83, 14 12, 20 2],
        "elebile" => [14 12, 36 11],
        "nebile" => [36 119],
        "rebile" => [36 141, 31 33, 18 10, 15 2, 19 2, 38 2],
        "erebile" => [31 33, 36 18, 15 2],
        "verebile" => [31 33, 36 3],
        "irebile" => [36 97, 18 10, 38 2],
        "girebile" => [18 10, 36 1],
        "ürebile" => [36 22],
        "tebile" => [36 75],
        "yebile" => [36 170, 32 4],
        "iyebile" => [36 8, 32 4],
        "çebile" => [36 8, 16 4, 1 2],
        "ğebile" => [11 2, 36 2],
        "şebile" => [36 82, 13 2],
    } listed {}, true, None),
    // CONVERB_POS_ABIL_CESINE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_POS_ABIL_CESINE, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~bilIrcAsInA")], rules {
        "" => [0 2296],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_KEN, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_KEN, [INFINITIVE_POS_PLAIN], [("~k", "~zken")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_INCE, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_INCE, [INFINITIVE_POS_PLAIN], [("~k", "~yIncA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_IP, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_IP, [INFINITIVE_POS_PLAIN], [("~k", "~yIp")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_ELI, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_ELI, [INFINITIVE_POS_PLAIN], [("~k", "~yAlI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_ESIYE, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_ESIYE, [INFINITIVE_POS_PLAIN], [("~k", "~yAsIyA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_DIKÇE, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_DIKÇE, [INFINITIVE_POS_PLAIN], [("~k", "~dIkçA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_PLAIN_EREK, from INFINITIVE_POS_PLAIN.
    relation!(CONVERB_NEG_PLAIN_EREK, [INFINITIVE_POS_PLAIN], [("~k", "~yArAk")], rules {
        "" => [0 2377],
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
    relation!(CONVERB_NEG_PLAIN_CESINE, [INFINITIVE_POS_PLAIN], [("~k", "~zcAsInA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_KEN, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_KEN, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzken")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_INCE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_INCE, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyIncA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_IP, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_IP, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyIp")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_ELI, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_ELI, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAlI")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_ESIYE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_ESIYE, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyAsIyA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_DIKÇE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_DIKÇE, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAdIkçA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_EREK, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_EREK, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAyArAk")], rules {
        "" => [0 2377],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_DOUBLED, from OPTATIVE_NEG_ABIL_3SG.
    relation!(CONVERB_NEG_ABIL_DOUBLED, [OPTATIVE_NEG_ABIL_3SG], [("~", "~ AdAmAyA"), ("~", "~ IçAmAyA"), ("~", "~ alAmAyA"), ("~", "~ aldIrAmAyA"), ("~", "~ anlAyAmAyA"), ("~", "~ atAmAyA"), ("~", "~ açAmAyA"), ("~", "~ batAmAyA"), ("~", "~ bulAmAyA"), ("~", "~ bükAmAyA"), ("~", "~ bırAkAmAyA"), ("~", "~ dAğAmAyA"), ("~", "~ dIkAmAyA"), ("~", "~ düşAmAyA"), ("~", "~ gAlAmAyA"), ("~", "~ gArAmAyA"), ("~", "~ gAçAmAyA"), ("~", "~ gIdAmAyA"), ("~", "~ gIrAmAyA"), ("~", "~ görAmAyA"), ("~", "~ kAsIlAmAyA"), ("~", "~ kalAmAyA"), ("~", "~ kasAmAyA"), ("~", "~ kaçIrAmAyA"), ("~", "~ koyAmAyA"), ("~", "~ kılAmAyA"), ("~", "~ kırAmAyA"), ("~", "~ olAmAyA"), ("~", "~ oynAyAmAyA"), ("~", "~ sıçAmAyA"), ("~", "~ tutAmAyA"), ("~", "~ vArAmAyA"), ("~", "~ yIyAmAyA"), ("~", "~ yapAmAyA"), ("~", "~ yatAmAyA"), ("~", "~ yırtAmAyA"), ("~", "~ ~"), ("~", "~ çAkAmAyA"), ("~", "~ çAvIrAmAyA"), ("~", "~ çalAmAyA"), ("~", "~ çıkAmAyA"), ("~", "~ çıkArAmAyA")], rules {
        "" => [36 1885, 0 186, 31 33, 27 29, 37 17, 2 15, 33 15, 5 13, 14 12, 40 12, 18 10, 24 7, 41 7, 6 5, 16 4, 30 4, 32 4, 8 3, 10 3, 17 3, 21 3, 26 3, 28 3, 1 2, 3 2, 4 2, 7 2, 9 2, 11 2, 12 2, 13 2, 15 2, 19 2, 20 2, 22 2, 23 2, 25 2, 29 2, 34 2, 35 2, 38 2, 39 2],
        "a" => [36 1106, 27 29, 2 15, 33 15, 5 13, 40 12, 24 7, 41 7, 6 5, 30 4, 8 3, 10 3, 21 3, 26 3, 28 3, 3 2, 4 2, 7 2, 22 2, 23 2, 25 2, 29 2, 34 2, 35 2, 39 2],
        "kamaya" => [36 20, 40 12, 10 3],
        "çıkamaya" => [40 12, 36 1],
        "lamaya" => [36 117, 27 29, 2 15, 8 3, 21 3, 25 2, 39 2],
        "alamaya" => [36 21, 2 15, 21 3, 39 2],
        " alamaya" => [2 15],
        "olamaya" => [27 29, 36 9],
        " olamaya" => [27 29],
        "ulamaya" => [36 26, 8 3],
        "ılamaya" => [36 61, 25 2],
        "namaya" => [36 170],
        "pamaya" => [33 15, 36 9],
        "ramaya" => [36 189, 41 7, 26 3, 3 2, 23 2],
        "aramaya" => [36 23, 41 7],
        "kıramaya" => [26 3, 36 3],
        "samaya" => [36 9, 22 2],
        "tamaya" => [36 135, 5 13, 30 4, 7 2, 34 2, 35 2],
        " atamaya" => [5 13],
        "utamaya" => [36 10, 30 4],
        "yamaya" => [36 294, 24 7, 28 3, 4 2],
        "nayamaya" => [36 8, 28 3],
        "oyamaya" => [24 7, 36 5],
        "çamaya" => [36 7, 6 5, 29 2],
        "şamaya" => [36 133],
        "e" => [36 779, 0 186, 31 33, 37 17, 14 12, 18 10, 16 4, 32 4, 17 3, 1 2, 9 2, 11 2, 12 2, 13 2, 15 2, 19 2, 20 2, 38 2],
        "demeye" => [0 186, 36 54, 17 3],
        " edemeye" => [0 186],
        "fedemeye" => [36 6],
        "ledemeye" => [36 6],
        "redemeye" => [36 9],
        "idemeye" => [17 3, 36 2],
        "kemeye" => [37 17, 36 15, 9 2, 12 2],
        "ekemeye" => [37 17, 36 4],
        "lemeye" => [36 83, 14 12, 20 2],
        "elemeye" => [14 12, 36 11],
        "nemeye" => [36 119],
        "remeye" => [36 141, 31 33, 18 10, 15 2, 19 2, 38 2],
        "eremeye" => [31 33, 36 18, 15 2],
        "veremeye" => [31 33, 36 3],
        "iremeye" => [36 97, 18 10, 38 2],
        "giremeye" => [18 10, 36 1],
        "üremeye" => [36 22],
        "temeye" => [36 75],
        "yemeye" => [36 170, 32 4],
        "iyemeye" => [36 8, 32 4],
        "çemeye" => [36 8, 16 4, 1 2],
        "ğemeye" => [11 2, 36 2],
        "şemeye" => [36 82, 13 2],
    } listed {}, true, None),
    // CONVERB_NEG_ABIL_CESINE, from POS_PLAIN_FUT_1SG.
    relation!(CONVERB_NEG_ABIL_CESINE, [POS_PLAIN_FUT_1SG], [("~cAğIm", "~mAzcAsInA")], rules {
        "" => [0 2377],
    } listed {}, true, None),
];
