//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~e`, `settle`: the stem and `e`). A stem in two pieces (`~i~e`, `write`) has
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
    /// Like `settle`: 16,918 words.
    Settle,
    /// Like `burn`: 13,671 words.
    Burn,
    /// Like `spot`: 2,052 words.
    Spot,
    /// Like `pass`: 2,045 words.
    Pass,
    /// Like `carry`: 1,477 words.
    Carry,
    /// Like `hear`: 376 words.
    Hear,
    /// Like `set`: 141 words.
    Set,
    /// Like `stir`: 130 words.
    Stir,
    /// Like `write`: 81 words.
    Write,
    /// Like `die`: 62 words.
    Die,
    /// Like `bleed`: 61 words.
    Bleed,
    /// Like `bind`: 60 words.
    Bind,
    /// Like `keep`: 56 words.
    Keep,
    /// Like `lay`: 46 words.
    Lay,
    /// Like `throw`: 46 words.
    Throw,
    /// Like `spring`: 46 words.
    Spring,
    /// Like `break`: 46 words.
    Break,
    /// Like `take`: 41 words.
    Take,
    /// Like `cast`: 40 words.
    Cast,
    /// Like `show`: 40 words.
    Show,
    /// Like `wring`: 39 words.
    Wring,
    /// Like `deal`: 28 words.
    Deal,
    /// Like `wear`: 28 words.
    Wear,
    /// Like `sit`: 28 words.
    Sit,
    /// Like `hold`: 25 words.
    Hold,
    /// Like `lose`: 25 words.
    Lose,
    /// Like `quiz`: 24 words.
    Quiz,
    /// Like `tell`: 23 words.
    Tell,
    /// Like `stand`: 23 words.
    Stand,
    /// Like `draw`: 23 words.
    Draw,
    /// Like `backbite`: 21 words.
    Backbite,
    /// Like `spin`: 21 words.
    Spin,
    /// Like `run`: 18 words.
    Run,
    /// Like `give`: 18 words.
    Give,
    /// Like `mislead`: 18 words.
    Mislead,
    /// Like `think`: 17 words.
    Think,
    /// Like `shoot`: 17 words.
    Shoot,
    /// Like `should`: 17 words.
    Should,
    /// Like `unbe`: 16 words.
    Unbe,
    /// Like `overgo`: 16 words.
    Overgo,
    /// Like `forbear`: 16 words.
    Forbear,
    /// Like `see`: 15 words.
    See,
    /// Like `become`: 15 words.
    Become,
    /// Like `fall`: 13 words.
    Fall,
    /// Like `undo`: 13 words.
    Undo,
    /// Like `slide`: 13 words.
    Slide,
    /// Like `swim`: 12 words.
    Swim,
    /// Like `weave`: 12 words.
    Weave,
    /// Like `rid`: 11 words.
    Rid,
    /// Like `rec`: 11 words.
    Rec,
    /// Like `abide`: 11 words.
    Abide,
    /// Like `buy`: 11 words.
    Buy,
    /// Like `beteach`: 11 words.
    Beteach,
    /// Like `bring`: 11 words.
    Bring,
    /// Like `catch`: 10 words.
    Catch,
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
    /// Like `leave`: 8 words.
    Leave,
    /// Like `overeat`: 8 words.
    Overeat,
    /// Like `tread`: 8 words.
    Tread,
    /// Like `drop`: 7 words.
    Drop,
    /// Like `gas`: 7 words.
    Gas,
    /// Like `light`: 7 words.
    Light,
    /// Like `larn`: 6 words.
    Larn,
    /// Like `wake`: 6 words.
    Wake,
    /// Like `fly`: 6 words.
    Fly,
    /// Like `win`: 6 words.
    Win,
    /// Like `choose`: 6 words.
    Choose,
    /// Like `dwell`: 5 words.
    Dwell,
    /// Like `flee`: 5 words.
    Flee,
    /// Like `get`: 5 words.
    Get,
    /// Like `drive`: 4 words.
    Drive,
    /// Like `might`: 4 words.
    Might,
    /// Like `braai`: 3 words.
    Braai,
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
        Conjugation::Write,
        Conjugation::Die,
        Conjugation::Bleed,
        Conjugation::Bind,
        Conjugation::Keep,
        Conjugation::Lay,
        Conjugation::Throw,
        Conjugation::Spring,
        Conjugation::Break,
        Conjugation::Take,
        Conjugation::Cast,
        Conjugation::Show,
        Conjugation::Wring,
        Conjugation::Deal,
        Conjugation::Wear,
        Conjugation::Sit,
        Conjugation::Hold,
        Conjugation::Lose,
        Conjugation::Quiz,
        Conjugation::Tell,
        Conjugation::Stand,
        Conjugation::Draw,
        Conjugation::Backbite,
        Conjugation::Spin,
        Conjugation::Run,
        Conjugation::Give,
        Conjugation::Mislead,
        Conjugation::Think,
        Conjugation::Shoot,
        Conjugation::Should,
        Conjugation::Unbe,
        Conjugation::Overgo,
        Conjugation::Forbear,
        Conjugation::See,
        Conjugation::Become,
        Conjugation::Fall,
        Conjugation::Undo,
        Conjugation::Slide,
        Conjugation::Swim,
        Conjugation::Weave,
        Conjugation::Rid,
        Conjugation::Rec,
        Conjugation::Abide,
        Conjugation::Buy,
        Conjugation::Beteach,
        Conjugation::Bring,
        Conjugation::Catch,
        Conjugation::Freeze,
        Conjugation::Lie,
        Conjugation::Strike,
        Conjugation::Hang,
        Conjugation::Seek,
        Conjugation::Forget,
        Conjugation::Leave,
        Conjugation::Overeat,
        Conjugation::Tread,
        Conjugation::Drop,
        Conjugation::Gas,
        Conjugation::Light,
        Conjugation::Larn,
        Conjugation::Wake,
        Conjugation::Fly,
        Conjugation::Win,
        Conjugation::Choose,
        Conjugation::Dwell,
        Conjugation::Flee,
        Conjugation::Get,
        Conjugation::Drive,
        Conjugation::Might,
        Conjugation::Braai,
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
    // Settle: 16,918 words (nonsense, minute, trade, adjective, substantive, patronage).
    conjugation!("settle", 16918, "~e";
    stem lemma: "~e- like settle";
    verb: _, _, "~ed", "~ing", _;
    ),
    // Burn: 13,671 words (portmanteau, word, book, pound, pond, crow). Like Settle, except in 2 cells: verb inf, verb 3sg.
    conjugation!("burn", 13671, "~", like Settle;
    verb: "~", "~S", _, _, _;
    ),
    // Spot: 2,052 words (cat, swap, swop, ab, abet, abut). Like Burn, except in 2 cells: verb past, verb prp.
    conjugation!("spot", 2052, "~", like Burn;
    verb: _, _, "~Ned", "~Ning", _;
    ),
    // Pass: 2,045 words (march, abash, abolish, abroach, abscess, absciss). Like Settle, except in 1 cell: verb inf.
    conjugation!("pass", 2045, "~", like Settle;
    verb: "~", _, _, _, _;
    ),
    // Carry: 1,477 words (dictionary, sky, vivify, nullify, treaty, policy).
    conjugation!("carry", 1477, "~y";
    verb: "~y", "~ies", "~ied", "~yiNg", _;
    ),
    // Hear: 376 words (free, pie, send, forecast, blue, cast). Like Burn, except in 1 cell: verb past.
    conjugation!("hear", 376, "~", like Burn;
    verb: _, _, "~d", _, _;
    ),
    // Set: 141 words (offset, yet, bet, cut, hit, input). Like Spot, except in 1 cell: verb past.
    conjugation!("set", 141, "~", like Spot;
    verb: _, _, "~", _, _;
    ),
    // Stir: 130 words (abhor, star, war, defer, upbar, er). Like Burn, except in 2 cells: verb past, verb prp.
    conjugation!("stir", 130, "~", like Burn;
    verb: _, _, "~red", "~ring", _;
    ),
    // Write: 81 words (write, arise, drive, override, rewrite, ride).
    conjugation!("write", 81, "~i~e";
    stem lemma: "~i~e- like settle";
    verb: _, _, "~o~e", "~i~ing", "~i~Nen";
    ),
    // Die: 62 words (die, noogie, tie, sie, auntie, vie).
    conjugation!("die", 62, "~~e";
    stem lemma: "~~e- like settle";
    verb: _, _, "~~ed", "~y~ng", _;
    ),
    // Bleed: 61 words (upbreed, bleed, breed, feed, interbreed, meet).
    conjugation!("bleed", 61, "~e~";
    stem lemma: "~e~- like settle";
    verb: _, _, "~~", "~e~ing", _;
    ),
    // Bind: 60 words (upbind, bind, fight, find, grind, rebind).
    conjugation!("bind", 60, "~i~";
    stem lemma: "~i~- like settle";
    verb: _, _, "~ou~", "~i~ing", _;
    ),
    // Keep: 56 words (creep, feel, keep, kneel, oversleep, sleep). Like Bleed, except in 1 cell: verb past.
    conjugation!("keep", 56, "~e~", like Bleed;
    verb: _, _, "~~t", _, _;
    ),
    // Lay: 46 words (say, lay, mislay, overlay, overpay, pay). Like Carry, except in 1 cell: verb past.
    conjugation!("lay", 46, "~y", like Carry;
    stem lemma: "~y- like settle";
    verb: _, _, "~id", _, _;
    ),
    // Throw: 46 words (know, upblow, blow, grow, outgrow, overthrow).
    conjugation!("throw", 46, "~o~";
    stem lemma: "~o~- like settle";
    verb: _, _, "~e~", "~o~ing", "~o~n";
    ),
    // Spring: 46 words (spring, shrink, drink, sing, stink, sink). Like Bind, except in 2 cells: verb past, verb pp.
    conjugation!("spring", 46, "~i~", like Bind;
    verb: _, _, "~a~", _, "~u~";
    ),
    // Break: 46 words (upbreak, break, speak, housebreak, misspeak, outbreak).
    conjugation!("break", 46, "~ea~";
    stem lemma: "~ea~- like settle";
    stem past: "~o~e- like break";
    verb: _, _, _, "~ea~ing", _;
    ),
    // Take: 41 words (take, forsake, mistake, overtake, partake, shake).
    conjugation!("take", 41, "~a~e";
    stem lemma: "~a~e- like settle";
    verb: _, _, "~oo~", "~a~ing", "~a~en";
    ),
    // Cast: 40 words (read, misread, proofread, spread, worth, redd). Like Burn, except in 1 cell: verb past.
    conjugation!("cast", 40, "~", like Burn;
    verb: _, _, "~", _, _;
    ),
    // Show: 40 words (shew, mow, sew, show, strew, sow). Like Burn, except in 1 cell: verb pp.
    conjugation!("show", 40, "~", like Burn;
    verb: _, _, _, _, "~N";
    ),
    // Wring: 39 words (wring, cling, fling, hamstring, sling, sting). Like Bind, except in 1 cell: verb past.
    conjugation!("wring", 39, "~i~", like Bind;
    verb: _, _, "~u~", _, _;
    ),
    // Deal: 28 words (deal, born, gar, fix, misdeal, daydream). Like Burn, except in 1 cell: verb past.
    conjugation!("deal", 28, "~", like Burn;
    verb: _, _, "~t", _, _;
    ),
    // Wear: 28 words (abear, tear, swear, wear, forswear, foreswear). Like Break.
    conjugation!("wear", 28, "~ea~", like Break;
    stem past: "~o~- like wear";
    ),
    // Sit: 28 words (shit, sit, babysit, resit, housesit, birdsit). Like Bind, except in 2 cells: verb past, verb prp.
    conjugation!("sit", 28, "~i~", like Bind;
    verb: _, _, "~a~", "~i~Ning", _;
    ),
    // Hold: 25 words (behold, hold, uphold, withhold, stranglehold, handhold). Like Throw, except in 1 cell: verb pp.
    conjugation!("hold", 25, "~o~", like Throw;
    verb: _, _, _, _, derived;
    ),
    // Lose: 25 words (lose, make, remake, matchmake, unmake, premake). Like Pass with `` after each pattern (`e` after ~), except in 1 cell: verb past.
    conjugation!("lose", 25, "~e", like Pass with "", "e" after "~";
    verb: _, _, "~t", _, _;
    ),
    // Quiz: 24 words (quiz, octopus, nonplus, dis, pus, res).
    conjugation!("quiz", 24, "~";
    verb: "~", "~Ses", "~Sed", "~Sing", _;
    ),
    // Tell: 23 words (foretell, outsell, oversell, resell, sell, tell).
    conjugation!("tell", 23, "~e~l";
    stem lemma: "~e~l- like settle";
    verb: _, _, "~o~d", "~e~ling", _;
    ),
    // Stand: 23 words (stand, misunderstand, understand, withstand, handstand, headstand).
    conjugation!("stand", 23, "~an~";
    stem lemma: "~an~- like settle";
    verb: _, _, "~oo~", "~an~ing", _;
    ),
    // Draw: 23 words (draw, overdraw, withdraw, updraw, redraw, outdraw).
    conjugation!("draw", 23, "~a~";
    stem lemma: "~a~- like settle";
    verb: _, _, "~e~", "~a~ing", "~a~n";
    ),
    // Backbite: 21 words (bite, hide, frostbite, backbite, backslide, overbite). Like Settle, except in 2 cells: verb past, verb pp.
    conjugation!("backbite", 21, "~e", like Settle;
    verb: _, _, "~", _, "~NeN";
    ),
    // Spin: 21 words (dig, spin, tailspin, backspin, topspin, overspin). Like Wring, except in 1 cell: verb prp.
    conjugation!("spin", 21, "~i~", like Wring;
    verb: _, _, _, "~i~Ning", _;
    ),
    // Run: 18 words (outrun, overrun, rerun, run, assrun, speedrun). Like Spring, except in 1 cell: verb prp.
    conjugation!("run", 18, "~u~", like Spring as INF_AS_PP;
    stem lemma: "~u~- like settle";
    verb: _, _, _, "~u~Ning", _;
    ),
    // Give: 18 words (give, forgive, upgive, foregive, misgive, regive). Like Write, except in 2 cells: verb past, verb pp.
    conjugation!("give", 18, "~i~e", like Write;
    verb: _, _, "~a~e", _, "~i~en";
    ),
    // Mislead: 18 words (mislead, uplead, colead, cheerlead, underlead, aread). Like Draw, except in 2 cells: verb past, verb pp.
    conjugation!("mislead", 18, "~a~", like Draw;
    verb: _, _, "~~", _, derived;
    ),
    // Think: 17 words (think, rethink, doublethink, outthink, crimethink, misthink).
    conjugation!("think", 17, "~ink";
    stem lemma: "~ink- like settle";
    verb: _, _, "~ought", "~inking", _;
    ),
    // Shoot: 17 words (overshoot, shoot, troubleshoot, undershoot, reshoot, sharpshoot). Like Hold, except in 1 cell: verb past.
    conjugation!("shoot", 17, "~o~", like Hold;
    verb: _, _, "~~", _, _;
    ),
    // Should: 17 words (may, can, got, will, shall, should). Like Burn, except in 1 cell: verb 3sg.
    conjugation!("should", 17, "~", like Burn;
    verb: _, "~", _, _, _;
    ),
    // Unbe: 16 words (be, beat, browbeat, eat, wright, tyek). Like Cast, except in 1 cell: verb pp.
    conjugation!("unbe", 16, "~", like Cast;
    verb: _, _, _, _, "~eN";
    ),
    // Overgo: 16 words (forego, forgo, undergo, togo, outgo, misgo).
    conjugation!("overgo", 16, "~go";
    stem lemma: "~go- like pass";
    stem past: "~- like overgo";
    verb: _, _, _, "~going", _;
    ),
    // Forbear: 16 words (upbear, forebear, forbear, overbear, rebear, underbear). Like Break, except in 1 cell: verb pp.
    conjugation!("forbear", 16, "~ea~", like Break;
    verb: _, _, _, _, "~o~Ne";
    ),
    // See: 15 words (see, foresee, oversee, forsee, sightsee, unsee).
    conjugation!("see", 15, "~ee";
    stem lemma: "~ee- like settle";
    verb: _, _, "~aw", "~eeing", "~een";
    ),
    // Become: 15 words (become, come, overcome, misbecome, oncome, undercome).
    conjugation!("become", 15, "~o~e";
    stem lemma: "~o~e- like settle";
    verb: _, _, "~a~e", "~o~ing", "~o~e";
    ),
    // Fall: 13 words (fall, befall, freefall, pratfall, downfall, infall). Like Draw, except in 1 cell: verb pp.
    conjugation!("fall", 13, "~a~", like Draw;
    verb: _, _, _, _, "~a~en";
    ),
    // Undo: 13 words (do, go, outdo, overdo, redo, undo).
    conjugation!("undo", 13, "~o";
    stem lemma: "~o- like pass";
    verb: _, _, "~id", "~oiNg", "~oNe";
    ),
    // Slide: 13 words (slide, chide, landslide, rede, betide, slite). Like Pass with `` after each pattern (`e` after ~), except in 1 cell: verb past.
    conjugation!("slide", 13, "~e", like Pass with "", "e" after "~";
    verb: _, _, "~", _, _;
    ),
    // Swim: 12 words (begin, swim, rin, nim, benim, rebegin). Like Spring, except in 1 cell: verb prp.
    conjugation!("swim", 12, "~i~", like Spring;
    verb: _, _, _, "~i~Ning", _;
    ),
    // Weave: 12 words (weave, interweave, reweave, forcleave, unweave, tocleave).
    conjugation!("weave", 12, "~~ave";
    stem lemma: "~~ave- like settle";
    stem past: "~ov~- like weave";
    verb: _, _, _, "~~aving", _;
    ),
    // Rid: 11 words (bid, rid, shid, unbid, counterbid, spred). Like Spot, except in 1 cell: verb past.
    conjugation!("rid", 11, "~", like Spot as PP_AS_INF;
    verb: _, _, "~|~ded", _, _;
    ),
    // Rec: 11 words (sic, floc, tic, vac, proc, fanfic). Like Burn, except in 2 cells: verb past, verb prp.
    conjugation!("rec", 11, "~", like Burn;
    verb: _, _, "~ced", "~cing", _;
    ),
    // Abide: 11 words (abide, shine, bestride, outshine, overstride, beshine). Like Write, except in 1 cell: verb pp.
    conjugation!("abide", 11, "~i~e", like Write;
    verb: _, _, _, _, derived;
    ),
    // Buy: 11 words (buy, rebuy, overbuy, underbuy, prebuy, forbuy).
    conjugation!("buy", 11, "~~y";
    stem lemma: "~~y- like settle";
    verb: _, _, "~o~ght", "~~ying", _;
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
    // Catch: 10 words (catch, bycatch, recatch, overcatch, becatch, outcatch).
    conjugation!("catch", 10, "~tc~";
    stem lemma: "~tc~- like pass";
    verb: _, _, "~ug~t", "~tc~ing", _;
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
    verb: _, _, "~o~", "~e~Ning", "~o~ten";
    ),
    // Leave: 8 words (leave, cleave, beleave, toreave, dreave, forleave).
    conjugation!("leave", 8, "~ave";
    stem lemma: "~ave- like settle";
    verb: _, _, "~ft", "~aving", _;
    ),
    // Overeat: 8 words (overeat, outeat, undereat, sleepeat, uneat, miseat). Like Bleed, except in 2 cells: verb past, verb pp.
    conjugation!("overeat", 8, "~e~", like Bleed;
    verb: _, _, "~~e", _, "~e~en";
    ),
    // Tread: 8 words (tread, totread, fortread, betread, untread, overtread). Like Break, except in 2 cells: verb past, verb pp.
    conjugation!("tread", 8, "~ea~", like Break;
    verb: _, _, "~o~", _, "~o~den";
    ),
    // Drop: 7 words (shiv, rev, nav, improv, chiv, overrev). Like Burn, except in 2 cells: verb past, verb prp.
    conjugation!("drop", 7, "~", like Burn;
    verb: _, _, "~ped", "~ping", _;
    ),
    // Gas: 7 words (gas, yes, teargas, outgas, degas, regas). Like Quiz, except in 1 cell: verb 3sg.
    conjugation!("gas", 7, "~", like Quiz;
    verb: _, "~es|~ses", _, _, _;
    ),
    // Light: 7 words (light, flashlight, twilight, floodlight, prelight, overlight).
    conjugation!("light", 7, "~gh~";
    stem lemma: "~gh~- like settle";
    verb: _, _, "~~|~gh~ed", "~gh~ing", _;
    ),
    // Larn: 6 words (de, dee, myek, deek, larn, stott). Like Burn, except in 1 cell: verb prp.
    conjugation!("larn", 6, "~", like Burn;
    verb: _, _, _, "~iN", _;
    ),
    // Wake: 6 words (awake, wake, reawake, forcarve, rewake, outwake). Like Take, except in 2 cells: verb past, verb pp.
    conjugation!("wake", 6, "~a~e", like Take;
    verb: _, _, "~o~e|~a~ed", _, "~o~eN|~a~ed";
    ),
    // Fly: 6 words (fly, overfly, outfly, refly, befly, upfly). Like Carry, except in 2 cells: verb past, verb pp.
    conjugation!("fly", 6, "~y", like Carry;
    verb: _, _, "~ew", _, "~owN";
    ),
    // Win: 6 words (win, overwin, rewin, outwin, bewin, electrowin). Like Sit, except in 1 cell: verb past.
    conjugation!("win", 6, "~i~", like Sit;
    verb: _, _, "~o~", _, _;
    ),
    // Choose: 6 words (choose, forechoose, rechoose, mischoose, unchoose, prechoose). Like Become.
    conjugation!("choose", 6, "~o~e", like Become;
    stem past: "~~e- like weave";
    ),
    // Dwell: 5 words (dwell, misspell, foresmell, outdwell, bedwell).
    conjugation!("dwell", 5, "~l";
    stem lemma: "~l- like settle";
    verb: _, _, "~t|~led", "~liNg", _;
    ),
    // Flee: 5 words (flee, shoe, beflee, outflee, arede). Like Settle, except in 2 cells: verb past, verb prp.
    conjugation!("flee", 5, "~e", like Settle;
    verb: _, _, "~d", "~eiNg", _;
    ),
    // Get: 5 words (get, reget, unget, overget, underget). Like Forget, except in 1 cell: verb pp.
    conjugation!("get", 5, "~e~", like Forget;
    verb: _, _, _, _, "~o~|~o~ten";
    ),
    // Drive: 4 words (rize, swike, arize, driue). Like Write, except in 1 cell: verb pp.
    conjugation!("drive", 4, "~i~e", like Write;
    verb: _, _, _, _, "~i~en";
    ),
    // Might: 4 words (might, must, gaf, wfh). Like Set, except in 2 cells: verb 3sg, verb prp.
    conjugation!("might", 4, "~", like Set;
    verb: _, "~", _, "~", _;
    ),
    // Braai: 3 words (braai, luigi, skibidi). Like Burn, except in 1 cell: verb prp.
    conjugation!("braai", 3, "~", like Burn;
    verb: _, _, _, "~Ng", _;
    ),
    // Slay: 3 words (slay, foreslay, reslay).
    conjugation!("slay", 3, "~ay";
    stem lemma: "~ay- like settle";
    verb: _, _, "~ew", "~aying", "~ain";
    ),
    // Swell: 3 words (swell, unswell, reswell). Like Bleed, except in 2 cells: verb past, verb pp.
    conjugation!("swell", 3, "~e~", like Bleed;
    verb: _, _, "~e~ed", _, "~o~en|~e~ed";
    ),
    // Downstrike: 3 words (thunderstrike, downstrike, copystrike). Like Strike, except in 1 cell: verb pp.
    conjugation!("downstrike", 3, "~i~e", like Strike;
    verb: _, _, _, _, "~ic~en";
    ),
];
