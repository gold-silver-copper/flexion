//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~e`, `settle`: the stem and `e`). A stem in two pieces (`~i~e`, `underwrite`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A capital (`N`, `S`)
//! is a class letter: a harmony law in `laws.rs` writes it, by the
//! letter before it.

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~e- like settle\"`: the slot's cells are `settle`'s table's patterns
/// with `~e` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the conjugation's it is
/// like, or, in a conjugation like no other, derived):
/// `verb` (inf, 3sg, past, prp, pp)
macro_rules! conjugation {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem past: $s1:tt;)?
     $(stem prp: $s2:tt;)?
     $(verb: $c0:tt, $c1:tt, $c2:tt, $c3:tt, $c4:tt;)?
    ) => {
        Paradigm {
            name: ::std::borrow::Cow::Borrowed($name),
            words: $words,
            lemma: ::std::borrow::Cow::Borrowed($lemma),
            parent: like!($($parent)?),
            reads: view!($($($view)?)?),
            inherent: ::std::borrow::Cow::Borrowed(&[]),
            table: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($c0),)? "\t",
                $(flexion::cell!($c1),)? "\t",
                $(flexion::cell!($c2),)? "\t",
                $(flexion::cell!($c3),)? "\t",
                $(flexion::cell!($c4),)? "\t",
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
                $(flexion::cell!($s2),)? "\t",
            )),
            affix: affix!($($($affix $(, $other, $letters)?)?)?),
        }
    };
}

/// The conjugation a conjugation is like, by its name.
macro_rules! like {
    () => {
        None
    };
    ($parent:ident) => {
        Some(Conjugation::$parent as u16)
    };
}

/// The cells a conjugation reads in the one it is like, by the view's name (see
/// the views below); none: the same cells.
macro_rules! view {
    () => {
        None
    };
    ($view:ident) => {
        Some(::std::borrow::Cow::Borrowed(&$view))
    };
}

/// What a conjugation adds after each pattern of the one it is like (`with "", "e" after "~"`: ``, or `e`
/// where that pattern ends in `~`).
macro_rules! affix {
    () => {
        None
    };
    ($affix:literal) => {
        affix!($affix, $affix, "")
    };
    ($affix:literal, $other:literal, $letters:literal) => {
        Some(flexion::Affix {
            pattern: ::std::borrow::Cow::Borrowed($affix),
            other: ::std::borrow::Cow::Borrowed($other),
            letters: ::std::borrow::Cow::Borrowed($letters),
        })
    };
}

/// A view: per cell (in the cells' order), the cell of the conjugation it is
/// like that it reads (`inf_as_pp`: one value read as another).
const INF_AS_PP: [u16; 5] = [4, 1, 2, 3, 4];

/// A view: per cell (in the cells' order), the cell of the conjugation it is
/// like that it reads (`pp_as_inf`: one value read as another).
const PP_AS_INF: [u16; 5] = [0, 1, 2, 3, 0];

/// Every conjugation learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Conjugation {
    /// Like `settle`: 16,199 words.
    Settle,
    /// Like `burn`: 13,011 words.
    Burn,
    /// Like `spot`: 1,949 words.
    Spot,
    /// Like `pass`: 1,933 words.
    Pass,
    /// Like `carry`: 1,397 words.
    Carry,
    /// Like `hear`: 362 words.
    Hear,
    /// Like `set`: 130 words.
    Set,
    /// Like `stir`: 117 words.
    Stir,
    /// Like `underwrite`: 72 words.
    Underwrite,
    /// Like `meet`: 59 words.
    Meet,
    /// Like `bind`: 57 words.
    Bind,
    /// Like `keep`: 56 words.
    Keep,
    /// Like `tie`: 55 words.
    Tie,
    /// Like `lay`: 46 words.
    Lay,
    /// Like `spring`: 45 words.
    Spring,
    /// Like `throw`: 42 words.
    Throw,
    /// Like `steal`: 41 words.
    Steal,
    /// Like `show`: 38 words.
    Show,
    /// Like `wring`: 37 words.
    Wring,
    /// Like `take`: 37 words.
    Take,
    /// Like `read`: 36 words.
    Read,
    /// Like `wear`: 27 words.
    Wear,
    /// Like `deal`: 25 words.
    Deal,
    /// Like `sit`: 25 words.
    Sit,
    /// Like `hold`: 24 words.
    Hold,
    /// Like `octopus`: 23 words.
    Octopus,
    /// Like `stand`: 21 words.
    Stand,
    /// Like `sell`: 21 words.
    Sell,
    /// Like `draw`: 21 words.
    Draw,
    /// Like `make`: 21 words.
    Make,
    /// Like `backbite`: 20 words.
    Backbite,
    /// Like `think`: 17 words.
    Think,
    /// Like `run`: 17 words.
    Run,
    /// Like `shoot`: 17 words.
    Shoot,
    /// Like `give`: 17 words.
    Give,
    /// Like `spin`: 17 words.
    Spin,
    /// Like `unbe`: 16 words.
    Unbe,
    /// Like `overgo`: 16 words.
    Overgo,
    /// Like `mislead`: 16 words.
    Mislead,
    /// Like `should`: 16 words.
    Should,
    /// Like `see`: 15 words.
    See,
    /// Like `rid`: 14 words.
    Rid,
    /// Like `become`: 14 words.
    Become,
    /// Like `forbear`: 14 words.
    Forbear,
    /// Like `undo`: 12 words.
    Undo,
    /// Like `slide`: 12 words.
    Slide,
    /// Like `swim`: 12 words.
    Swim,
    /// Like `rec`: 11 words.
    Rec,
    /// Like `fall`: 11 words.
    Fall,
    /// Like `abide`: 11 words.
    Abide,
    /// Like `buy`: 11 words.
    Buy,
    /// Like `weave`: 11 words.
    Weave,
    /// Like `beteach`: 11 words.
    Beteach,
    /// Like `bring`: 11 words.
    Bring,
    /// Like `freeze`: 10 words.
    Freeze,
    /// Like `lie`: 9 words.
    Lie,
    /// Like `strike`: 9 words.
    Strike,
    /// Like `hang`: 9 words.
    Hang,
    /// Like `seek`: 9 words.
    Seek,
    /// Like `forget`: 8 words.
    Forget,
    /// Like `overeat`: 8 words.
    Overeat,
    /// Like `tread`: 8 words.
    Tread,
    /// Like `becatch`: 8 words.
    Becatch,
    /// Like `leave`: 7 words.
    Leave,
    /// Like `larn`: 6 words.
    Larn,
    /// Like `light`: 6 words.
    Light,
    /// Like `wake`: 6 words.
    Wake,
    /// Like `fly`: 6 words.
    Fly,
    /// Like `gas`: 5 words.
    Gas,
    /// Like `dwell`: 5 words.
    Dwell,
    /// Like `flee`: 5 words.
    Flee,
    /// Like `win`: 5 words.
    Win,
    /// Like `choose`: 5 words.
    Choose,
    /// Like `get`: 5 words.
    Get,
    /// Like `drive`: 4 words.
    Drive,
    /// Like `nav`: 4 words.
    Nav,
    /// Like `might`: 4 words.
    Might,
    /// Like `lose`: 4 words.
    Lose,
    /// Like `slay`: 3 words.
    Slay,
    /// Like `swell`: 3 words.
    Swell,
    /// Like `downstrike`: 3 words.
    Downstrike,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 81] = [
        Conjugation::Settle,
        Conjugation::Burn,
        Conjugation::Spot,
        Conjugation::Pass,
        Conjugation::Carry,
        Conjugation::Hear,
        Conjugation::Set,
        Conjugation::Stir,
        Conjugation::Underwrite,
        Conjugation::Meet,
        Conjugation::Bind,
        Conjugation::Keep,
        Conjugation::Tie,
        Conjugation::Lay,
        Conjugation::Spring,
        Conjugation::Throw,
        Conjugation::Steal,
        Conjugation::Show,
        Conjugation::Wring,
        Conjugation::Take,
        Conjugation::Read,
        Conjugation::Wear,
        Conjugation::Deal,
        Conjugation::Sit,
        Conjugation::Hold,
        Conjugation::Octopus,
        Conjugation::Stand,
        Conjugation::Sell,
        Conjugation::Draw,
        Conjugation::Make,
        Conjugation::Backbite,
        Conjugation::Think,
        Conjugation::Run,
        Conjugation::Shoot,
        Conjugation::Give,
        Conjugation::Spin,
        Conjugation::Unbe,
        Conjugation::Overgo,
        Conjugation::Mislead,
        Conjugation::Should,
        Conjugation::See,
        Conjugation::Rid,
        Conjugation::Become,
        Conjugation::Forbear,
        Conjugation::Undo,
        Conjugation::Slide,
        Conjugation::Swim,
        Conjugation::Rec,
        Conjugation::Fall,
        Conjugation::Abide,
        Conjugation::Buy,
        Conjugation::Weave,
        Conjugation::Beteach,
        Conjugation::Bring,
        Conjugation::Freeze,
        Conjugation::Lie,
        Conjugation::Strike,
        Conjugation::Hang,
        Conjugation::Seek,
        Conjugation::Forget,
        Conjugation::Overeat,
        Conjugation::Tread,
        Conjugation::Becatch,
        Conjugation::Leave,
        Conjugation::Larn,
        Conjugation::Light,
        Conjugation::Wake,
        Conjugation::Fly,
        Conjugation::Gas,
        Conjugation::Dwell,
        Conjugation::Flee,
        Conjugation::Win,
        Conjugation::Choose,
        Conjugation::Get,
        Conjugation::Drive,
        Conjugation::Nav,
        Conjugation::Might,
        Conjugation::Lose,
        Conjugation::Slay,
        Conjugation::Swell,
        Conjugation::Downstrike,
    ];

    /// Its table.
    pub fn paradigm(self) -> Option<&'static Paradigm<'static>> {
        CONJUGATIONS.get(self as usize)
    }
}

impl flexion::Label for Conjugation {
    fn index(self) -> usize {
        self as usize
    }
    fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

pub(super) static CONJUGATIONS: [Paradigm<'static>; 81] = [
    // Settle: 16,199 words (nonsense, minute, trade, adjective, substantive, patronage).
    conjugation!("settle", 16199, "~e";
    stem lemma: "~e- like settle";
    verb: _, _, "~ed", "~ing", _;
    ),
    // Burn: 13,011 words (portmanteau, word, book, pound, pond, crow). Like Settle, except in 2 cells: verb inf, verb 3sg.
    conjugation!("burn", 13011, "~", like Settle;
    verb: "~", "~S", _, _, _;
    ),
    // Spot: 1,949 words (cat, swap, swop, ab, abut, van). Like Burn, except in 2 cells: verb past, verb prp.
    conjugation!("spot", 1949, "~", like Burn;
    verb: _, _, "~Ned", "~Ning", _;
    ),
    // Pass: 1,933 words (march, abash, abolish, abscess, absciss, english). Like Settle, except in 1 cell: verb inf.
    conjugation!("pass", 1933, "~", like Settle;
    verb: "~", _, _, _, _;
    ),
    // Carry: 1,397 words (dictionary, sky, vivify, nullify, treaty, policy).
    conjugation!("carry", 1397, "~y";
    verb: "~y", "~ies", "~ied", "~ying", _;
    ),
    // Hear: 362 words (free, pie, send, forecast, blue, thee). Like Burn, except in 1 cell: verb past.
    conjugation!("hear", 362, "~", like Burn;
    verb: _, _, "~d", _, _;
    ),
    // Set: 130 words (offset, yet, bet, cut, hit, input). Like Spot, except in 1 cell: verb past.
    conjugation!("set", 130, "~", like Spot;
    verb: _, _, "~", _, _;
    ),
    // Stir: 117 words (abhor, star, war, defer, upbar, er). Like Burn, except in 2 cells: verb past, verb prp.
    conjugation!("stir", 117, "~", like Burn;
    verb: _, _, "~red", "~ring", _;
    ),
    // Underwrite: 72 words (arise, drive, override, rewrite, ride, rise).
    conjugation!("underwrite", 72, "~i~e";
    stem lemma: "~i~e- like settle";
    verb: _, _, "~o~e", "~i~ing", "~i~Nen";
    ),
    // Meet: 59 words (upbreed, bleed, breed, feed, interbreed, meet).
    conjugation!("meet", 59, "~e~";
    stem lemma: "~e~- like settle";
    verb: _, _, "~~", "~e~ing", _;
    ),
    // Bind: 57 words (upbind, bind, fight, find, grind, rebind).
    conjugation!("bind", 57, "~i~";
    stem lemma: "~i~- like settle";
    verb: _, _, "~ou~", "~i~ing", _;
    ),
    // Keep: 56 words (creep, feel, keep, kneel, oversleep, sleep). Like Meet, except in 1 cell: verb past.
    conjugation!("keep", 56, "~e~", like Meet;
    verb: _, _, "~~t", _, _;
    ),
    // Tie: 55 words (noogie, tie, sie, auntie, vie, hie).
    conjugation!("tie", 55, "~~e";
    stem lemma: "~~e- like settle";
    verb: _, _, "~~ed", "~y~ng", _;
    ),
    // Lay: 46 words (say, lay, mislay, overlay, overpay, pay). Like Carry, except in 1 cell: verb past.
    conjugation!("lay", 46, "~y", like Carry;
    stem lemma: "~y- like settle";
    verb: _, _, "~id", _, _;
    ),
    // Spring: 45 words (spring, shrink, drink, sing, stink, sink). Like Bind, except in 2 cells: verb past, verb pp.
    conjugation!("spring", 45, "~i~", like Bind;
    verb: _, _, "~a~", _, "~u~";
    ),
    // Throw: 42 words (know, upblow, blow, grow, outgrow, overthrow).
    conjugation!("throw", 42, "~o~";
    stem lemma: "~o~- like settle";
    verb: _, _, "~e~", "~o~ing", "~o~n";
    ),
    // Steal: 41 words (upbreak, housebreak, misspeak, outbreak, bespeak, steal).
    conjugation!("steal", 41, "~ea~";
    stem lemma: "~ea~- like settle";
    stem past: "~o~e- like steal";
    verb: _, _, _, "~ea~ing", _;
    ),
    // Show: 38 words (shew, mow, sew, show, strew, sow). Like Burn, except in 1 cell: verb pp.
    conjugation!("show", 38, "~", like Burn;
    verb: _, _, _, _, "~N";
    ),
    // Wring: 37 words (wring, cling, fling, hamstring, sling, string). Like Bind, except in 1 cell: verb past.
    conjugation!("wring", 37, "~i~", like Bind;
    verb: _, _, "~u~", _, _;
    ),
    // Take: 37 words (take, forsake, mistake, overtake, partake, shake).
    conjugation!("take", 37, "~a~e";
    stem lemma: "~a~e- like settle";
    verb: _, _, "~oo~", "~a~ing", "~a~en";
    ),
    // Read: 36 words (read, proofread, spread, worth, redd, lipread). Like Burn, except in 1 cell: verb past.
    conjugation!("read", 36, "~", like Burn;
    verb: _, _, "~", _, _;
    ),
    // Wear: 27 words (abear, tear, swear, wear, forswear, foreswear). Like Steal.
    conjugation!("wear", 27, "~ea~", like Steal;
    stem past: "~o~- like wear";
    ),
    // Deal: 25 words (deal, born, fix, misdeal, uplean, wis). Like Burn, except in 1 cell: verb past.
    conjugation!("deal", 25, "~", like Burn;
    verb: _, _, "~t", _, _;
    ),
    // Sit: 25 words (sit, babysit, resit, housesit, birdsit, dogsit). Like Bind, except in 2 cells: verb past, verb prp.
    conjugation!("sit", 25, "~i~", like Bind;
    verb: _, _, "~a~", "~i~Ning", _;
    ),
    // Hold: 24 words (behold, hold, withhold, stranglehold, handhold, beholde). Like Throw, except in 1 cell: verb pp.
    conjugation!("hold", 24, "~o~", like Throw;
    verb: _, _, _, _, derived;
    ),
    // Octopus: 23 words (octopus, nonplus, dis, pus, res, spaz).
    conjugation!("octopus", 23, "~";
    verb: "~", "~Ses", "~Sed", "~Sing", _;
    ),
    // Stand: 21 words (stand, misunderstand, understand, withstand, handstand, headstand).
    conjugation!("stand", 21, "~an~";
    stem lemma: "~an~- like settle";
    verb: _, _, "~oo~", "~an~ing", _;
    ),
    // Sell: 21 words (foretell, outsell, oversell, resell, sell, retell).
    conjugation!("sell", 21, "~e~l";
    stem lemma: "~e~l- like settle";
    verb: _, _, "~o~d", "~e~ling", _;
    ),
    // Draw: 21 words (draw, overdraw, withdraw, updraw, outdraw, counterdraw).
    conjugation!("draw", 21, "~a~";
    stem lemma: "~a~- like settle";
    verb: _, _, "~e~", "~a~ing", "~a~n";
    ),
    // Make: 21 words (make, remake, matchmake, unmake, premake, merrymake).
    conjugation!("make", 21, "~ke";
    stem lemma: "~ke- like settle";
    verb: _, _, "~de", "~king", _;
    ),
    // Backbite: 20 words (bite, hide, backbite, backslide, overbite, abite). Like Settle, except in 2 cells: verb past, verb pp.
    conjugation!("backbite", 20, "~e", like Settle;
    verb: _, _, "~", _, "~NeN";
    ),
    // Think: 17 words (think, rethink, doublethink, outthink, crimethink, misthink).
    conjugation!("think", 17, "~ink";
    stem lemma: "~ink- like settle";
    verb: _, _, "~ought", "~inking", _;
    ),
    // Run: 17 words (outrun, rerun, run, assrun, speedrun, forerun). Like Spring, except in 1 cell: verb prp.
    conjugation!("run", 17, "~u~", like Spring as INF_AS_PP;
    stem lemma: "~u~- like settle";
    verb: _, _, _, "~u~Ning", _;
    ),
    // Shoot: 17 words (overshoot, shoot, troubleshoot, undershoot, reshoot, sharpshoot). Like Hold, except in 1 cell: verb past.
    conjugation!("shoot", 17, "~o~", like Hold;
    verb: _, _, "~~", _, _;
    ),
    // Give: 17 words (give, forgive, upgive, misgive, regive, overgive). Like Underwrite, except in 2 cells: verb past, verb pp.
    conjugation!("give", 17, "~i~e", like Underwrite;
    verb: _, _, "~a~e", _, "~i~en";
    ),
    // Spin: 17 words (dig, spin, tailspin, backspin, overspin, wheelspin). Like Wring, except in 1 cell: verb prp.
    conjugation!("spin", 17, "~i~", like Wring;
    verb: _, _, _, "~i~Ning", _;
    ),
    // Unbe: 16 words (be, beat, browbeat, eat, wright, tyek). Like Read, except in 1 cell: verb pp.
    conjugation!("unbe", 16, "~", like Read;
    verb: _, _, _, _, "~eN";
    ),
    // Overgo: 16 words (forego, forgo, undergo, togo, outgo, misgo).
    conjugation!("overgo", 16, "~go";
    stem lemma: "~go- like pass";
    stem past: "~- like overgo";
    verb: _, _, _, "~going", _;
    ),
    // Mislead: 16 words (mislead, colead, cheerlead, underlead, aread, inlead). Like Draw, except in 2 cells: verb past, verb pp.
    conjugation!("mislead", 16, "~a~", like Draw;
    verb: _, _, "~~", _, derived;
    ),
    // Should: 16 words (may, can, got, will, shall, should). Like Burn, except in 1 cell: verb 3sg.
    conjugation!("should", 16, "~", like Burn;
    verb: _, "~", _, _, _;
    ),
    // See: 15 words (see, foresee, oversee, forsee, sightsee, unsee).
    conjugation!("see", 15, "~ee";
    stem lemma: "~ee- like settle";
    verb: _, _, "~aw", "~eeing", "~een";
    ),
    // Rid: 14 words (bid, outbid, rid, rebid, overbid, underbid). Like Spot, except in 1 cell: verb past.
    conjugation!("rid", 14, "~", like Spot as PP_AS_INF;
    verb: _, _, "~|~ded", _, _;
    ),
    // Become: 14 words (become, come, overcome, misbecome, oncome, undercome).
    conjugation!("become", 14, "~o~e";
    stem lemma: "~o~e- like settle";
    verb: _, _, "~a~e", "~o~ing", "~o~e";
    ),
    // Forbear: 14 words (upbear, forebear, forbear, rebear, underbear, forthbear). Like Steal, except in 1 cell: verb pp.
    conjugation!("forbear", 14, "~ea~", like Steal;
    verb: _, _, _, _, "~o~Ne";
    ),
    // Undo: 12 words (do, go, overdo, redo, undo, bedo).
    conjugation!("undo", 12, "~o";
    stem lemma: "~o- like pass";
    verb: _, _, "~id", "~oing", "~oNe";
    ),
    // Slide: 12 words (slide, chide, landslide, rede, betide, slite). Like Pass with `` after each pattern (`e` after ~), except in 1 cell: verb past.
    conjugation!("slide", 12, "~e", like Pass with "", "e" after "~";
    verb: _, _, "~", _, _;
    ),
    // Swim: 12 words (begin, swim, rin, nim, benim, rebegin). Like Spring, except in 1 cell: verb prp.
    conjugation!("swim", 12, "~i~", like Spring;
    verb: _, _, _, "~i~Ning", _;
    ),
    // Rec: 11 words (sic, floc, tic, vac, proc, fanfic). Like Burn, except in 2 cells: verb past, verb prp.
    conjugation!("rec", 11, "~", like Burn;
    verb: _, _, "~ced", "~cing", _;
    ),
    // Fall: 11 words (fall, befall, freefall, pratfall, downfall, infall). Like Draw, except in 1 cell: verb pp.
    conjugation!("fall", 11, "~a~", like Draw;
    verb: _, _, _, _, "~a~en";
    ),
    // Abide: 11 words (abide, shine, bestride, outshine, overstride, beshine). Like Underwrite, except in 1 cell: verb pp.
    conjugation!("abide", 11, "~i~e", like Underwrite;
    verb: _, _, _, _, derived;
    ),
    // Buy: 11 words (buy, rebuy, overbuy, underbuy, prebuy, forbuy).
    conjugation!("buy", 11, "~~y";
    stem lemma: "~~y- like settle";
    verb: _, _, "~o~ght", "~~ying", _;
    ),
    // Weave: 11 words (weave, interweave, forcleave, unweave, tocleave, overheave).
    conjugation!("weave", 11, "~~ave";
    stem lemma: "~~ave- like settle";
    stem past: "~ov~- like weave";
    verb: _, _, _, "~~aving", _;
    ),
    // Beteach: 11 words (teach, reteach, overteach, misteach, beteach, unteach).
    conjugation!("beteach", 11, "~e~c~";
    stem lemma: "~e~c~- like pass";
    verb: _, _, "~~ug~t", "~e~c~ing", _;
    ),
    // Bring: 11 words (bring, upbring, underbring, forthbring, inbring, imbring).
    conjugation!("bring", 11, "~in~";
    stem lemma: "~in~- like settle";
    verb: _, _, "~ou~ht", "~in~ing", _;
    ),
    // Freeze: 10 words (freeze, unfreeze, refreeze, enfreeze, befreeze, prefreeze).
    conjugation!("freeze", 10, "~~eze";
    stem lemma: "~~eze- like settle";
    stem past: "~oz~- like weave";
    verb: _, _, _, "~~ezing", _;
    ),
    // Lie: 9 words (lie, overlie, underlie, belie, superlie, forelie).
    conjugation!("lie", 9, "~ie";
    stem lemma: "~ie- like settle";
    stem past: "~a- like lie";
    verb: _, _, _, "~ying", _;
    ),
    // Strike: 9 words (strike, airstrike, restrike, counterstrike, overstrike, outstrike). Like Abide, except in 1 cell: verb past.
    conjugation!("strike", 9, "~i~e", like Abide;
    verb: _, _, "~uc~", _, _;
    ),
    // Hang: 9 words (hang, overhang, uphang, cliffhang, behang, unhang). Like Mislead, except in 1 cell: verb past.
    conjugation!("hang", 9, "~a~", like Mislead;
    verb: _, _, "~u~", _, _;
    ),
    // Seek: 9 words (seek, upseek, beseek, outseek, reseek, misseek).
    conjugation!("seek", 9, "~eek";
    stem lemma: "~eek- like settle";
    verb: _, _, "~ought", "~eeking", _;
    ),
    // Forget: 8 words (forget, beget, unbeget, misget, unforget, rebeget).
    conjugation!("forget", 8, "~e~";
    stem lemma: "~e~- like settle";
    verb: _, _, "~o~", "~e~ting", "~o~ten";
    ),
    // Overeat: 8 words (overeat, outeat, undereat, sleepeat, uneat, miseat). Like Meet, except in 2 cells: verb past, verb pp.
    conjugation!("overeat", 8, "~e~", like Meet;
    verb: _, _, "~~e", _, "~e~en";
    ),
    // Tread: 8 words (tread, totread, fortread, betread, untread, overtread). Like Steal, except in 2 cells: verb past, verb pp.
    conjugation!("tread", 8, "~ea~", like Steal;
    verb: _, _, "~o~", _, "~o~den";
    ),
    // Becatch: 8 words (recatch, overcatch, becatch, outcatch, uncatch, flycatch).
    conjugation!("becatch", 8, "~tc~";
    stem lemma: "~tc~- like pass";
    verb: _, _, "~ug~t", "~tc~ing", _;
    ),
    // Leave: 7 words (leave, cleave, beleave, toreave, dreave, overleave).
    conjugation!("leave", 7, "~ave";
    stem lemma: "~ave- like settle";
    verb: _, _, "~ft", "~aving", _;
    ),
    // Larn: 6 words (de, dee, myek, deek, larn, stott). Like Burn, except in 1 cell: verb prp.
    conjugation!("larn", 6, "~", like Burn;
    verb: _, _, _, "~iN", _;
    ),
    // Light: 6 words (light, twilight, floodlight, prelight, overlight, redlight).
    conjugation!("light", 6, "~gh~";
    stem lemma: "~gh~- like settle";
    verb: _, _, "~~|~gh~ed", "~gh~ing", _;
    ),
    // Wake: 6 words (awake, wake, reawake, forcarve, rewake, outwake). Like Take, except in 2 cells: verb past, verb pp.
    conjugation!("wake", 6, "~a~e", like Take;
    verb: _, _, "~o~e|~a~ed", _, "~o~eN|~a~ed";
    ),
    // Fly: 6 words (fly, overfly, outfly, refly, befly, upfly). Like Carry, except in 2 cells: verb past, verb pp.
    conjugation!("fly", 6, "~y", like Carry;
    verb: _, _, "~ew", _, "~owN";
    ),
    // Gas: 5 words (gas, yes, teargas, regas, offgas). Like Octopus, except in 1 cell: verb 3sg.
    conjugation!("gas", 5, "~", like Octopus;
    verb: _, "~es|~ses", _, _, _;
    ),
    // Dwell: 5 words (dwell, misspell, foresmell, outdwell, bedwell).
    conjugation!("dwell", 5, "~l";
    stem lemma: "~l- like settle";
    verb: _, _, "~t|~led", "~ling", _;
    ),
    // Flee: 5 words (flee, shoe, beflee, outflee, arede). Like Settle, except in 2 cells: verb past, verb prp.
    conjugation!("flee", 5, "~e", like Settle;
    verb: _, _, "~d", "~eing", _;
    ),
    // Win: 5 words (win, overwin, rewin, outwin, bewin). Like Sit, except in 1 cell: verb past.
    conjugation!("win", 5, "~i~", like Sit;
    verb: _, _, "~o~", _, _;
    ),
    // Choose: 5 words (choose, forechoose, rechoose, unchoose, prechoose). Like Become.
    conjugation!("choose", 5, "~o~e", like Become;
    stem past: "~~e- like weave";
    ),
    // Get: 5 words (get, reget, unget, overget, underget). Like Forget, except in 1 cell: verb pp.
    conjugation!("get", 5, "~e~", like Forget;
    verb: _, _, _, _, "~o~|~o~ten";
    ),
    // Drive: 4 words (rize, swike, arize, driue). Like Underwrite, except in 1 cell: verb pp.
    conjugation!("drive", 4, "~i~e", like Underwrite;
    verb: _, _, _, _, "~i~en";
    ),
    // Nav: 4 words (rev, nav, improv, scav). Like Burn, except in 2 cells: verb past, verb prp.
    conjugation!("nav", 4, "~", like Burn;
    verb: _, _, "~ved", "~ving", _;
    ),
    // Might: 4 words (might, must, gaf, wfh). Like Set, except in 2 cells: verb 3sg, verb prp.
    conjugation!("might", 4, "~", like Set;
    verb: _, "~", _, "~", _;
    ),
    // Lose: 4 words (lose, kape, beclepe, unlose). Like Pass with `` after each pattern (`e` after ~), except in 1 cell: verb past.
    conjugation!("lose", 4, "~e", like Pass with "", "e" after "~";
    verb: _, _, "~t", _, _;
    ),
    // Slay: 3 words (slay, foreslay, reslay).
    conjugation!("slay", 3, "~ay";
    stem lemma: "~ay- like settle";
    verb: _, _, "~ew", "~aying", "~ain";
    ),
    // Swell: 3 words (swell, unswell, reswell). Like Meet, except in 2 cells: verb past, verb pp.
    conjugation!("swell", 3, "~e~", like Meet;
    verb: _, _, "~e~ed", _, "~o~en|~e~ed";
    ),
    // Downstrike: 3 words (thunderstrike, downstrike, copystrike). Like Strike, except in 1 cell: verb pp.
    conjugation!("downstrike", 3, "~i~e", like Strike;
    verb: _, _, _, _, "~ic~en";
    ),
];
