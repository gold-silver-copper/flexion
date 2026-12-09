//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ˇ`, `craggy`: the stem and `ˇ`). A stem in two pieces (`~~y`, `tonguey`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A capital (`M`)
//! is a class letter: a harmony law in `laws.rs` writes it, by the
//! letter before it. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ˇ`: `craggy`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `adjective` (pos, comp, sup)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(adjective: $c0:tt, $c1:tt, $c2:tt;)?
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
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
            )),
            affix: affix!($($($affix $(, $other, $letters)?)?)?),
        }
    };
}

/// The declension a declension is like, by its name.
macro_rules! like {
    () => {
        None
    };
    ($parent:ident) => {
        Some(Declension::$parent as u16)
    };
}

/// The cells a declension reads in the one it is like, by the view's name (see
/// the views below); none: the same cells.
macro_rules! view {
    () => {
        None
    };
    ($view:ident) => {
        Some(::std::borrow::Cow::Borrowed(&$view))
    };
}

/// What a declension adds after each pattern of the one it is like (`with "ˇ"`: `ˇ` after every pattern).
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

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `open`: 58,891 words.
    Open,
    /// Like `craggy`: 1,077 words.
    Craggy,
    /// Like `heavy`: 826 words.
    Heavy,
    /// Like `soft`: 696 words.
    Soft,
    /// Like `tonguey`: 86 words.
    Tonguey,
    /// Like `slim`: 53 words.
    Slim,
    /// Like `right`: 30 words.
    Right,
    /// Like `awful`: 17 words.
    Awful,
    /// Like `first`: 7 words.
    First,
    /// Like `inner`: 6 words.
    Inner,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 10] = [
        Declension::Open,
        Declension::Craggy,
        Declension::Heavy,
        Declension::Soft,
        Declension::Tonguey,
        Declension::Slim,
        Declension::Right,
        Declension::Awful,
        Declension::First,
        Declension::Inner,
    ];

    /// Its table.
    pub fn paradigm(self) -> Option<&'static Paradigm<'static>> {
        DECLENSIONS.get(self as usize)
    }
}

impl flexion::Label for Declension {
    fn index(self) -> usize {
        self as usize
    }
    fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

pub(super) static DECLENSIONS: [Paradigm<'static>; 10] = [
    // Open: 58,891 words (nonsense, raven, polysemic, adjectival, substantive, fabaceous).
    declension!("open", 58891, "~";
    adjective: "~", "more ~", "most ~";
    ),
    // Craggy: 1,077 words (craggy, country, early, smiley, baby, cherry). Like Soft with `ˇ` after each pattern.
    declension!("craggy", 1077, "~ˇ", like Soft with "ˇ";
    ),
    // Heavy: 826 words (mumbly, dribbly, painty, skunky, beaky, gainly).
    declension!("heavy", 826, "~y";
    adjective: "~y", "~ier", "~iest";
    ),
    // Soft: 696 words (free, brown, august, minute, abject, able).
    declension!("soft", 696, "~";
    adjective: "~", "~er", "~est";
    ),
    // Tonguey: 86 words (skyey, posey, grapey, stripey, cabbagey, bitey).
    declension!("tonguey", 86, "~~y";
    adjective: "~~y", "~i~r", "~i~st";
    ),
    // Slim: 53 words (crap, big, thin, red, shit, hot).
    declension!("slim", 53, "~";
    adjective: "~", "~Mer", "~Mest";
    ),
    // Right: 30 words (left, right, gone, inset, downstairs, upstairs).
    declension!("right", 30, "~";
    adjective: "~", "further ~|farther ~", "furthest ~|farthest ~";
    ),
    // Awful: 17 words (evil, painful, awful, grateful, wonderful, plentiful).
    declension!("awful", 17, "~";
    adjective: "~", "~Mer|more ~", "~Mest|most ~";
    ),
    // First: 7 words (first, ben, middle, fore, mid, rightern). Like Slim, except in 1 cell: adjective sup.
    declension!("first", 7, "~", like Slim;
    adjective: _, _, "~most";
    ),
    // Inner: 6 words (thither, upper, outer, inner, nether, nither).
    declension!("inner", 6, "~";
    adjective: "~", "~more", "~Most";
    ),
];
