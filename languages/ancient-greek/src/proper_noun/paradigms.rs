//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ος`, `μαρῑνος`: the stem and `ος`). A stem in two pieces (`~ω~`, `μεντωρ`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ςˇ`: `σελληεις`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~η- like μεθωνη\"`: the slot's cells are `μεθωνη`'s table's patterns
/// with `~η` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom` (sg, du, pl)
/// `gen_` (sg, du, pl)
/// `dat` (sg, du, pl)
/// `acc` (sg, du, pl)
/// `voc` (sg, du, pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem gen_sg: $s1:tt;)?
     $(nom: $c0:tt, $c1:tt, $c2:tt;)?
     $(gen_: $c3:tt, $c4:tt, $c5:tt;)?
     $(dat: $c6:tt, $c7:tt, $c8:tt;)?
     $(acc: $c9:tt, $c10:tt, $c11:tt;)?
     $(voc: $c12:tt, $c13:tt, $c14:tt;)?
    ) => {
        Paradigm {
            name: ::std::borrow::Cow::Borrowed($name),
            words: $words,
            lemma: ::std::borrow::Cow::Borrowed($lemma),
            parent: like!($($parent)?),
            reads: view!($($($view)?)?),
            inherent: ::std::borrow::Cow::Borrowed(&[$($(feature!($f: $v)),*)?]),
            table: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($c0),)? "\t",
                $(flexion::cell!($c1),)? "\t",
                $(flexion::cell!($c2),)? "\t",
                $(flexion::cell!($c3),)? "\t",
                $(flexion::cell!($c4),)? "\t",
                $(flexion::cell!($c5),)? "\t",
                $(flexion::cell!($c6),)? "\t",
                $(flexion::cell!($c7),)? "\t",
                $(flexion::cell!($c8),)? "\t",
                $(flexion::cell!($c9),)? "\t",
                $(flexion::cell!($c10),)? "\t",
                $(flexion::cell!($c11),)? "\t",
                $(flexion::cell!($c12),)? "\t",
                $(flexion::cell!($c13),)? "\t",
                $(flexion::cell!($c14),)? "\t",
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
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

/// What a declension adds after each pattern of the one it is like (`with "", "ς" after "η"`: ``, or `ς`
/// where that pattern ends in `η`).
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

/// An inherent feature's value, as `(feature, value)` by their places.
macro_rules! feature {
    (gender: $v:ident) => {
        (0, crate::Gender::$v as u8)
    };
}

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `μαρῑνος`: 1,174 words.
    Μαρῑνος,
    /// Like `μεθωνη`: 307 words.
    Μεθωνη,
    /// Like `ἡρᾱ`: 287 words.
    Ἡρᾱ,
    /// Like `ἀρβακης`: 204 words.
    Ἀρβακης,
    /// Like `μεδῐολᾱνον`: 166 words.
    Μεδῐολᾱνον,
    /// Like `λᾰδων`: 149 words.
    Λᾰδων,
    /// Like `μᾱλᾱχιᾱς`: 104 words.
    Μᾱλᾱχιᾱς,
    /// Like `βεροιᾰ`: 101 words.
    Βεροιᾰ,
    /// Like `σῑναι`: 95 words.
    Σῑναι,
    /// Like `σουσᾰ`: 93 words.
    Σουσᾰ,
    /// Like `ἀρῐοβαρζανης`: 88 words.
    Ἀρῐοβαρζανης,
    /// Like `μεγαβατης`: 61 words.
    Μεγαβατης,
    /// Like `ἀτοσσᾰ`: 57 words.
    Ἀτοσσᾰ,
    /// Like `κᾰλλῐπολῐς`: 53 words.
    Κᾰλλῐπολῐς,
    /// Like `ζᾰγρευς`: 50 words.
    Ζᾰγρευς,
    /// Like `δωρῐς`: 46 words.
    Δωρῐς,
    /// Like `ἐφραιμ`: 41 words.
    Ἐφραιμ,
    /// Like `ψαυμῐς`: 36 words.
    Ψαυμῐς,
    /// Like `ὑπερῑων`: 36 words.
    Ὑπερῑων,
    /// Like `ἡρακλης`: 32 words.
    Ἡρακλης,
    /// Like `πῡθω`: 32 words.
    Πῡθω,
    /// Like `χᾰρῐς`: 29 words.
    Χᾰρῐς,
    /// Like `ἰουδᾱς`: 28 words.
    Ἰουδᾱς,
    /// Like `ἑλλᾰς`: 27 words.
    Ἑλλᾰς,
    /// Like `μεντωρ`: 27 words.
    Μεντωρ,
    /// Like `γλισας`: 26 words.
    Γλισας,
    /// Like `σολοι`: 26 words.
    Σολοι,
    /// Like `ἀδωνῐς`: 24 words.
    Ἀδωνῐς,
    /// Like `λᾱοκοων`: 20 words.
    Λᾱοκοων,
    /// Like `μῐμᾱς`: 19 words.
    Μῐμᾱς,
    /// Like `φᾰεθων`: 18 words.
    Φᾰεθων,
    /// Like `ἰτῠς`: 15 words.
    Ἰτῠς,
    /// Like `δωρᾰ`: 15 words.
    Δωρᾰ,
    /// Like `ἐρως`: 13 words.
    Ἐρως,
    /// Like `βῠζηρες`: 13 words.
    Βῠζηρες,
    /// Like `κᾰλῠδων`: 12 words.
    Κᾰλῠδων,
    /// Like `ζᾰρᾰξ`: 12 words.
    Ζᾰρᾰξ,
    /// Like `ἀθως`: 12 words.
    Ἀθως,
    /// Like `οὐρᾰνιωνες`: 10 words.
    Οὐρᾰνιωνες,
    /// Like `καισᾰρ`: 7 words.
    Καισᾰρ,
    /// Like `μεγαβερνης`: 6 words.
    Μεγαβερνης,
    /// Like `κῠρβεις`: 5 words.
    Κῠρβεις,
    /// Like `μαιδατᾱς`: 5 words.
    Μαιδατᾱς,
    /// Like `τῑμωνᾰξ`: 5 words.
    Τῑμωνᾰξ,
    /// Like `σᾰλᾰμῑς`: 4 words.
    Σᾰλᾰμῑς,
    /// Like `ἀργος`: 4 words.
    Ἀργος,
    /// Like `βαϊαι`: 4 words.
    Βαϊαι,
    /// Like `χεοψ`: 4 words.
    Χεοψ,
    /// Like `στῠξ`: 4 words.
    Στῠξ,
    /// Like `περιπλους`: 4 words.
    Περιπλους,
    /// Like `σελληεις`: 4 words.
    Σελληεις,
    /// Like `ὑμην`: 4 words.
    Ὑμην,
    /// Like `ζοαρᾰ`: 4 words.
    Ζοαρᾰ,
    /// Like `ἁλῡς`: 3 words.
    Ἁλῡς,
    /// Like `κλημης`: 3 words.
    Κλημης,
    /// Like `δῐονῡσοκολᾰκες`: 3 words.
    Δῐονῡσοκολᾰκες,
    /// Like `ἀβιλα`: 3 words.
    Ἀβιλα,
    /// Like `ἁρμᾰ`: 3 words.
    Ἁρμᾰ,
    /// Like `γοριλλαι`: 2 words.
    Γοριλλαι,
    /// Like `στυρᾰ`: 2 words.
    Στυρᾰ,
    /// Like `ἀπᾰτουρῐα`: 1 word.
    Ἀπᾰτουρῐα,
    /// Like `ἀρταξᾰτᾰ`: 1 word.
    Ἀρταξᾰτᾰ,
    /// Like `πανελληνες`: 1 word.
    Πανελληνες,
    /// Like `τραλλεις`: 1 word.
    Τραλλεις,
    /// Like `πλειαδες`: 1 word.
    Πλειαδες,
    /// Like `θῑνα`: 1 word.
    Θῑνα,
    /// Like `γλᾰφυραι`: 1 word.
    Γλᾰφυραι,
    /// Like `πᾰλης`: 1 word.
    Πᾰλης,
    /// Like `κῐλλυριοι`: 1 word.
    Κῐλλυριοι,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 69] = [
        Declension::Μαρῑνος,
        Declension::Μεθωνη,
        Declension::Ἡρᾱ,
        Declension::Ἀρβακης,
        Declension::Μεδῐολᾱνον,
        Declension::Λᾰδων,
        Declension::Μᾱλᾱχιᾱς,
        Declension::Βεροιᾰ,
        Declension::Σῑναι,
        Declension::Σουσᾰ,
        Declension::Ἀρῐοβαρζανης,
        Declension::Μεγαβατης,
        Declension::Ἀτοσσᾰ,
        Declension::Κᾰλλῐπολῐς,
        Declension::Ζᾰγρευς,
        Declension::Δωρῐς,
        Declension::Ἐφραιμ,
        Declension::Ψαυμῐς,
        Declension::Ὑπερῑων,
        Declension::Ἡρακλης,
        Declension::Πῡθω,
        Declension::Χᾰρῐς,
        Declension::Ἰουδᾱς,
        Declension::Ἑλλᾰς,
        Declension::Μεντωρ,
        Declension::Γλισας,
        Declension::Σολοι,
        Declension::Ἀδωνῐς,
        Declension::Λᾱοκοων,
        Declension::Μῐμᾱς,
        Declension::Φᾰεθων,
        Declension::Ἰτῠς,
        Declension::Δωρᾰ,
        Declension::Ἐρως,
        Declension::Βῠζηρες,
        Declension::Κᾰλῠδων,
        Declension::Ζᾰρᾰξ,
        Declension::Ἀθως,
        Declension::Οὐρᾰνιωνες,
        Declension::Καισᾰρ,
        Declension::Μεγαβερνης,
        Declension::Κῠρβεις,
        Declension::Μαιδατᾱς,
        Declension::Τῑμωνᾰξ,
        Declension::Σᾰλᾰμῑς,
        Declension::Ἀργος,
        Declension::Βαϊαι,
        Declension::Χεοψ,
        Declension::Στῠξ,
        Declension::Περιπλους,
        Declension::Σελληεις,
        Declension::Ὑμην,
        Declension::Ζοαρᾰ,
        Declension::Ἁλῡς,
        Declension::Κλημης,
        Declension::Δῐονῡσοκολᾰκες,
        Declension::Ἀβιλα,
        Declension::Ἁρμᾰ,
        Declension::Γοριλλαι,
        Declension::Στυρᾰ,
        Declension::Ἀπᾰτουρῐα,
        Declension::Ἀρταξᾰτᾰ,
        Declension::Πανελληνες,
        Declension::Τραλλεις,
        Declension::Πλειαδες,
        Declension::Θῑνα,
        Declension::Γλᾰφυραι,
        Declension::Πᾰλης,
        Declension::Κῐλλυριοι,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 69] = [
    // Μαρῑνος: 1,174 words (κῠπρος, λεσβος, χρῑστος, ἐφεσος, παυλος, πετρος).
    declension!("μαρῑνος", 1174, "~ος";
    nom: "~ος", "~ω", "~οι";
    gen_: "~ου", "~οιν", "~ων";
    dat: "~ῳ", _, "~οις";
    acc: "~ον", _, "~ους";
    voc: "~ε", _, _;
    ),
    // Μεθωνη: 307 words (πᾰρᾰσκευη, γη, νῑκη, κρητη, λῐβῠη, κῡρηνη).
    declension!("μεθωνη", 307, "~η", [gender: Feminine];
    stem lemma: "~η- like μεθωνη";
    nom: _, "~ᾱ", "~αι";
    gen_: "~ης", "~αιν", "~ων";
    dat: "~ῃ", _, "~αις";
    acc: "~ην", _, "~ᾱς";
    ),
    // Ἡρᾱ: 287 words (μᾰκεδονῐᾱ, μᾰρῐᾱ, γᾰλῑλαιᾱ, ἀσῐᾱ, ἰουδαιᾱ, καππαδοκῐᾱ). Like Μεθωνη, except in 3 cells: gen sg, dat sg, acc sg.
    declension!("ἡρᾱ", 287, "~ᾱ", [gender: Feminine], like Μεθωνη;
    stem lemma: "~ᾱ- like μεθωνη";
    gen_: "~ᾱς", _, _;
    dat: "~ᾳ", _, _;
    acc: "~ᾱν", _, _;
    ),
    // Ἀρβακης: 204 words (ἰωᾰννης, ᾁδης, ἡρῳδης, ἑρμης, ξερξης, ἀκεσινης). Like Μεθωνη with `` after each pattern (`ς` after η), except in 2 cells: gen sg, voc sg.
    declension!("ἀρβακης", 204, "~ης", [gender: Masculine], like Μεθωνη with "", "ς" after "η";
    gen_: "~ου", _, _;
    voc: "~η", _, _;
    ),
    // Μεδῐολᾱνον: 166 words (βῡζᾰντῐον, ἀκτιον, ἀτρᾰμυττῐον, αἰγαιον, ἀριμενον, ἀρτεμῑσιον). Like Μαρῑνος, except in 2 cells: nom pl, acc pl.
    declension!("μεδῐολᾱνον", 166, "~ον", [gender: Neuter], like Μαρῑνος;
    stem lemma: "~ον- like μεθωνη";
    nom: _, _, "~ᾰ";
    acc: _, _, "~ᾰ";
    ),
    // Λᾰδων: 149 words (ἑλλην, βᾰβῠλων, σῐμων, σῠμεων, σαμψων, σῑδων).
    declension!("λᾰδων", 149, "~ν";
    stem lemma: "~ν- like μεθωνη";
    stem gen_sg: "~- like λᾰδων";
    dat: _, derived, _;
    acc: _, derived, _;
    voc: _, derived, derived;
    ),
    // Μᾱλᾱχιᾱς: 104 words (ζαχαριᾱς, ἀνδρεᾱς, ἱερεμιᾱς, ἠσᾰϊᾱς, ἀδρῐᾱς, ἡλιᾱς). Like Ἡρᾱ with `` after each pattern (`ς` after ᾱ), except in 3 cells: nom du, gen sg, voc sg.
    declension!("μᾱλᾱχιᾱς", 104, "~ᾱς", [gender: Masculine], like Ἡρᾱ with "", "ς" after "ᾱ";
    nom: _, "~ᾱ", _;
    gen_: "~ου", _, _;
    voc: "~ᾱ", _, _;
    ),
    // Βεροιᾰ: 101 words (φῐλᾰδελφειᾰ, σᾰμᾰρειᾰ, λᾱοδῐκειᾰ, σελευκειᾰ, ἀντῐοχειᾰ, μοιρᾰ). Like Ἡρᾱ, except in 1 cell: acc sg.
    declension!("βεροιᾰ", 101, "~ᾰ", [gender: Feminine], like Ἡρᾱ;
    stem lemma: "~ᾰ- like μεθωνη";
    acc: "~ᾰν", _, _;
    ),
    // Σῑναι: 95 words (κολοσσαι, ἀθηναι, μῠκηναι, θηβαι, ἀχαρναι, ἀμῠκλαι). Like Μεθωνη, except in 7 cells: nom sg, nom du, gen sg, gen du, dat sg, acc sg, ….
    declension!("σῑναι", 95, "~αι", like Μεθωνη;
    nom: "~αι", derived, _;
    gen_: derived, derived, _;
    dat: derived, _, _;
    acc: derived, _, _;
    voc: derived, _, _;
    ),
    // Σουσᾰ: 93 words (γᾰζᾰ, σοδομᾰ, ἀβδηρᾰ, αἰγῑνᾰ, ἀναιᾰ, καρνειᾰ). Like Μεδῐολᾱνον, except in 5 cells: nom du, gen sg, gen du, dat sg, acc sg.
    declension!("σουσᾰ", 93, "~ᾰ", like Μεδῐολᾱνον;
    stem lemma: "~ᾰ- like μεθωνη";
    nom: _, derived, _;
    gen_: "~ης", derived, _;
    dat: "~ῃ", _, _;
    acc: "~ᾰν", _, _;
    ),
    // Ἀρῐοβαρζανης: 88 words (ἀχαιμενης, ἀλκᾰμενης, ἀντῐσθενης, ἀρχῐμηδης, ἀρης, ἀρῐοβαρζανης).
    declension!("ἀρῐοβαρζανης", 88, "~ης", [gender: Masculine];
    nom: "~ης", "~ει", "~εις";
    gen_: "~ους", "~οιν", "~ων";
    dat: "~ει", _, "~εσῐ";
    acc: "~η", _, "~εις";
    voc: "~ες", _, _;
    ),
    // Μεγαβατης: 61 words (εὐφρᾱτης, αἰητης, ἀλυαττης, βελλεροφοντης, ἰθωμητης, λᾱερτης). Like Μεθωνη with `` after each pattern (`ς` after η), except in 2 cells: gen sg, voc sg.
    declension!("μεγαβατης", 61, "~ης", [gender: Masculine], like Μεθωνη with "", "ς" after "η";
    gen_: "~ου", _, _;
    voc: "~ᾰ", _, _;
    ),
    // Ἀτοσσᾰ: 57 words (γεεννᾰ, μουσᾰ, προυσᾰ, ἀμφισσᾰ, ἀρεθουσᾰ, ἀτοσσᾰ). Like Βεροιᾰ, except in 2 cells: gen sg, dat sg.
    declension!("ἀτοσσᾰ", 57, "~ᾰ", [gender: Feminine], like Βεροιᾰ;
    gen_: "~ης", _, _;
    dat: "~ῃ", _, _;
    ),
    // Κᾰλλῐπολῐς: 53 words (ἱερᾱπολῐς, δεκᾰπολῐς, νῑκοπολῐς, σῠβᾰρῐς, ἁδριανουπολῐς, τραϊᾱνουπολῐς). Like Ἀρῐοβαρζανης, except in 4 cells: gen sg, gen du, gen pl, acc sg.
    declension!("κᾰλλῐπολῐς", 53, "~ῐς", like Ἀρῐοβαρζανης;
    stem lemma: "~ῐ- like ἀρβακης";
    gen_: "~εως", "~εοιν", "~εων";
    acc: "~ῐν", _, _;
    ),
    // Ζᾰγρευς: 50 words (ζευς, ἀχῐλλευς, αἰγευς, αἰγῐᾰλευς, ἀρῐστευς, ἀταρνευς). Like Κᾰλλῐπολῐς, except in 5 cells: nom du, nom pl, dat pl, acc sg, acc pl.
    declension!("ζᾰγρευς", 50, "~ευς", [gender: Masculine], like Κᾰλλῐπολῐς;
    stem lemma: "~ευ- like ἀρβακης";
    nom: _, "~η", "~ης";
    dat: _, _, "~ευσῐ";
    acc: "~εᾱ", _, "~εᾱς";
    ),
    // Δωρῐς: 46 words (ἀρτεμῐς, κολχῐς, χαλκῐς, αἰολῐς, ἀργολῐς, ἀτλᾰντῐς).
    declension!("δωρῐς", 46, "~ς", [gender: Feminine];
    stem lemma: "~- like ἀρβακης";
    nom: _, "~δε", "~δες";
    gen_: "~δος", "~δοιν", "~δων";
    dat: "~δῐ", _, "~σῐ";
    acc: "~δᾰ", _, "~δᾰς";
    ),
    // Ἐφραιμ: 41 words (νᾱζᾰρεθ, βηθλεεμ, χανααν, ἐφραιμ, φοινῐξ, γεννησαρετ).
    declension!("ἐφραιμ", 41, "~";
    stem lemma: "~- like μεθωνη";
    gen_: "~", _, _;
    dat: "~", _, _;
    acc: "~", _, _;
    ),
    // Ψαυμῐς: 36 words (βαιτῐς, κρευσῐς, ναυκρᾰτῐς, νισιβῐς, φᾱσῐς, ῥοδωπῐς). Like Ἐφραιμ, except in 3 cells: gen sg, dat sg, acc sg.
    declension!("ψαυμῐς", 36, "~ῐς", like Ἐφραιμ;
    stem lemma: "~ῐ- like ἀρβακης";
    gen_: "~ῐος", _, _;
    dat: "~ῑ", _, _;
    acc: "~ῐν", _, _;
    ),
    // Ὑπερῑων: 36 words (ἀπολλῠων, ἀγαμεμνων, προκῠων, ἀμφῑων, ἀνδραιμων, ἀρῑων).
    declension!("ὑπερῑων", 36, "~ων", [gender: Masculine];
    stem gen_sg: "~ο- like λᾰδων";
    nom: "~ων", _, _;
    dat: _, derived, _;
    acc: _, derived, _;
    voc: "~ον", derived, derived;
    ),
    // Ἡρακλης: 32 words (ἀμεινοκλης, ἀνδροκλης, χᾰρῐκλης, ἐτεοκλης, εὐρῠκλης, ἡρακλης). Like Ἐφραιμ, except in 5 cells: nom sg, gen sg, dat sg, acc sg, voc sg.
    declension!("ἡρακλης", 32, "~ης", [gender: Masculine], like Ἐφραιμ;
    nom: "~ης", _, _;
    gen_: "~εους", _, _;
    dat: "~ει", _, _;
    acc: "~εᾱ", _, _;
    voc: "~εις", _, _;
    ),
    // Πῡθω: 32 words (ἀργω, κᾰλῠψω, κλειω, κλωθω, ἠχω, ἐνῡω). Like Μαρῑνος, except in 5 cells: nom sg, gen sg, dat sg, acc sg, voc sg.
    declension!("πῡθω", 32, "~ω", [gender: Feminine], like Μαρῑνος;
    nom: "~ω", _, _;
    gen_: "~ους", _, _;
    dat: "~οι", _, _;
    acc: "~ω", _, _;
    voc: "~οι", _, _;
    ),
    // Χᾰρῐς: 29 words (λευϊς, ἀδωνῐς, ἀλκηστῐς, μαιωτῐς, εὐπολῐς, χᾰρῐς).
    declension!("χᾰρῐς", 29, "~ς";
    stem lemma: "~- like ἀρβακης";
    nom: _, "~τε", "~τες";
    gen_: "~τος", "~τοιν", "~των";
    dat: "~τῐ", _, "~σῐ|~σῐν";
    acc: "~ν", _, "~τᾰς";
    ),
    // Ἰουδᾱς: 28 words (κλεοπᾱς, θωμᾱς, ἰωνᾱς, σᾰτᾰνᾱς, βαραββᾱς, ἀγρῐππᾱς). Like Ἡρᾱ with `` after each pattern (`ς` after ᾱ), except in 3 cells: nom du, gen sg, voc sg.
    declension!("ἰουδᾱς", 28, "~ᾱς", [gender: Masculine], like Ἡρᾱ with "", "ς" after "ᾱ";
    nom: _, "~ᾱ", _;
    gen_: "~ᾱ", _, _;
    voc: "~ᾱ", _, _;
    ),
    // Ἑλλᾰς: 27 words (ἡρῳδῐᾰς, ἑλλᾰς, κῠκλᾰς, τρωᾰς, πᾰλλᾰς, ὑᾰς). Like Δωρῐς, except in 1 cell: voc sg.
    declension!("ἑλλᾰς", 27, "~ς", [gender: Feminine], like Δωρῐς;
    voc: "~ς", _, _;
    ),
    // Μεντωρ: 27 words (ἀκτωρ, ἀγηνωρ, ἀμῡντωρ, ἀντηνωρ, κᾰστωρ, κλεᾱνωρ).
    declension!("μεντωρ", 27, "~ω~", [gender: Masculine];
    stem gen_sg: "~ο~- like μεντωρ";
    nom: "~ω~", _, _;
    dat: _, derived, _;
    acc: _, derived, _;
    voc: "~ο~", derived, derived;
    ),
    // Γλισας: 26 words (ἐμμαους, τρᾰπεζους, κερᾰσους, ἀμᾰθους, ἀνθεμους, ἐλαιους). Like Ἐφραιμ, except in 2 cells: nom sg, voc sg.
    declension!("γλισας", 26, "~ς", like Ἐφραιμ;
    stem gen_sg: "~ντ- like ἀνθεμους";
    nom: "~ς", _, _;
    voc: "~ν", _, _;
    ),
    // Σολοι: 26 words (φῐλῐπποι, ἀρποι, δελφοι, λεοντῑνοι, πομπηϊοι, σολοι). Like Σῑναι, except in 4 cells: nom sg, nom pl, dat pl, acc pl.
    declension!("σολοι", 26, "~οι", [gender: Masculine], like Σῑναι;
    nom: "~οι", _, "~οι";
    dat: _, _, "~οις";
    acc: _, _, "~ους";
    ),
    // Ἀδωνῐς: 24 words (βᾰκῐς, χρῡσοθεμῐς, ἰφῐς, ἰρῐς, μεμφῐς, μοιρῐς).
    declension!("ἀδωνῐς", 24, "~ῐς";
    stem lemma: "~ῐ- like ἀρβακης";
    nom: _, "~ῐδε", "~ῐδες";
    gen_: "~ῐδος", "~ῐδοιν", "~ῐδων";
    dat: "~ῐδῐ", _, "~ῐσῐ";
    acc: "~ῐν", _, "~ῐδᾰς";
    ),
    // Λᾱοκοων: 20 words (σολομων, ἀντῐφων, χαιρεφων, κλειτοφων, κλεοφων, κτησῐφων). Like Γλισας, except in 7 cells: nom sg, nom du, nom pl, gen du, gen pl, dat pl, ….
    declension!("λᾱοκοων", 20, "~ν", [gender: Masculine], like Γλισας;
    nom: "~ν", "~ντε", "~ντες";
    gen_: _, "~ντοιν", "~ντων";
    dat: _, _, "~σῐ";
    acc: _, _, "~ντᾰς";
    ),
    // Μῐμᾱς: 19 words (τᾰρᾱς, βῡζᾱς, ἀκᾰμᾱς, ἀκρᾰγᾱς, αἰᾱς, ἀθᾰμᾱς).
    declension!("μῐμᾱς", 19, "~ᾱς", [gender: Masculine];
    nom: "~ᾱς", "~ᾰντε", "~ᾰντες";
    gen_: "~ᾰντος", "~ᾰντοιν", "~ᾰντων";
    dat: "~ᾰντῐ", _, "~ᾱσῐ";
    acc: "~ᾰντᾰ", _, "~ᾰντᾰς";
    voc: "~ᾰν", _, _;
    ),
    // Φᾰεθων: 18 words (ἀχερων, ἀνᾰκρεων, κρεων, δῐομεδων, δρᾰκων, εὐρῠμεδων).
    declension!("φᾰεθων", 18, "~ω~", [gender: Masculine];
    stem gen_sg: "~ο~τ- like ἀνθεμους";
    nom: "~ω~", _, _;
    voc: "~ο~", _, _;
    ),
    // Ἰτῠς: 15 words (κοτῠς, τηθῠς, ἰτῠς, ὀθρῠς, ῥᾰδᾰμανθῠς, νεφθῠς). Like Ἐφραιμ, except in 3 cells: gen sg, dat sg, acc sg.
    declension!("ἰτῠς", 15, "~ῠς", like Ἐφραιμ;
    stem lemma: "~ῠ- like ἀρβακης";
    gen_: "~ῠος", _, _;
    dat: "~ῠϊ|~υι", _, _;
    acc: "~ῠν", _, _;
    ),
    // Δωρᾰ: 15 words (γομορρᾰ, γᾱδειρᾰ, δῃᾰνειρᾰ, λευκτρᾰ, στατειρᾰ, σταγειρᾰ). Like Σουσᾰ, except in 2 cells: gen sg, dat sg.
    declension!("δωρᾰ", 15, "~ᾰ", like Σουσᾰ;
    gen_: "~ᾱς", _, _;
    dat: "~ᾳ", _, _;
    ),
    // Ἐρως: 13 words (χᾰρης, ἐρως, νεπως, παχης, φερης, πιγρης). Like Ἁρμᾰ with `` after each pattern (`ς` after ~), except in 1 cell: acc sg.
    declension!("ἐρως", 13, "~ς", like Ἁρμᾰ with "", "ς" after "~";
    acc: "~τᾰ", _, _;
    ),
    // Βῠζηρες: 13 words (στοιχᾰδες, βῠζηρες, σᾰπειρες, γᾰρᾰμᾰντες, ἰᾱζῠγες, ἀλμωπες). Like Σῑναι, except in 4 cells: nom sg, nom pl, dat pl, acc pl.
    declension!("βῠζηρες", 13, "~ες", like Σῑναι;
    nom: "~ες", _, "~ες";
    dat: _, _, "~σῐ|~σῐν";
    acc: _, _, "~ᾰς";
    ),
    // Κᾰλῠδων: 12 words (κᾰλῠδων, καρχηδων, χαλκηδων, ἠϊων, χθων, γηρῠων). Like Ὑπερῑων, except in 1 cell: voc sg.
    declension!("κᾰλῠδων", 12, "~ων", like Ὑπερῑων;
    voc: "~ων", _, _;
    ),
    // Ζᾰρᾰξ: 12 words (θρᾳξ, ἐρῠξ, οἰᾱξ, φαιᾱξ, οὐινδιξ, φηλῐξ).
    declension!("ζᾰρᾰξ", 12, "~ξ", [gender: Masculine];
    stem lemma: "~ξ- like μεθωνη";
    nom: _, "~κε", "~κες";
    gen_: "~κος", "~κοιν", "~κων";
    dat: "~κῐ", _, "~ξῐ";
    acc: "~κᾰ", _, "~κᾰς";
    ),
    // Ἀθως: 12 words (κως, ἀθως, ἑως, βρῐᾰρεως, κεως, ἰναρως). Like Ἁρμᾰ with `ως` after each pattern, except in 3 cells: gen sg, dat sg, acc sg.
    declension!("ἀθως", 12, "~ως", like Ἁρμᾰ with "ως";
    gen_: "~ω", _, _;
    dat: "~ῳ", _, _;
    acc: "~ω|~ων", _, _;
    ),
    // Οὐρᾰνιωνες: 10 words (σῑδονες, οὐρᾰνιωνες, νᾰσᾰμωνες, χᾱονες, καυκωνες, ἰσσηδονες). Like Βῠζηρες, except in 2 cells: nom sg, voc pl.
    declension!("οὐρᾰνιωνες", 10, "~νες", [gender: Masculine], like Βῠζηρες;
    stem gen_sg: "~- like οὐρᾰνιωνες";
    nom: "~νες", _, _;
    voc: _, _, derived;
    ),
    // Καισᾰρ: 7 words (ἀραρ, καισᾰρ, κηρ, λειγηρ, ἰβηρ, ἀμῡδων).
    declension!("καισᾰρ", 7, "~";
    stem lemma: "~- like μεθωνη";
    stem gen_sg: "~- like μεντωρ";
    dat: _, derived, _;
    acc: _, derived, _;
    voc: _, derived, derived;
    ),
    // Μεγαβερνης: 6 words (μωϋσης, τισσαφερνης, μωσης, τετραφερνης, μεγαβερνης, μεγαφερνης). Like Ἡρακλης, except in 4 cells: gen sg, dat sg, acc sg, voc sg.
    declension!("μεγαβερνης", 6, "~ης", [gender: Masculine], like Ἡρακλης;
    gen_: "~ους|~ου", _, _;
    dat: "~ει|~ῃ", _, _;
    acc: "~ην", _, _;
    voc: "~η", _, _;
    ),
    // Κῠρβεις: 5 words (ἀλπεις, σᾰρδεις, στοιχειωσεις, κῠρβεις, πᾰλεις). Like Βῠζηρες, except in 3 cells: nom sg, nom pl, acc pl.
    declension!("κῠρβεις", 5, "~ις", like Βῠζηρες;
    nom: "~ις", _, "~ις";
    acc: _, _, "~ις";
    ),
    // Μαιδατᾱς: 5 words (ἀμῡντᾱς, γαδατᾱς, ζᾰπᾰτᾱς, μαιδατᾱς, νῑκητᾱς). Like Ἐφραιμ, except in 5 cells: nom sg, gen sg, dat sg, acc sg, voc sg.
    declension!("μαιδατᾱς", 5, "~ᾱς", [gender: Masculine], like Ἐφραιμ;
    nom: "~ᾱς", _, _;
    gen_: "~ου", _, _;
    dat: "~ᾳ", _, _;
    acc: "~ᾱν", _, _;
    voc: "~ᾰ", _, _;
    ),
    // Τῑμωνᾰξ: 5 words (ἀστῠᾰνᾰξ, νῠξ, πλειστοᾰνᾰξ, τῑμωνᾰξ, ἱππωνᾰξ). Like Ἐφραιμ.
    declension!("τῑμωνᾰξ", 5, "~ξ", like Ἐφραιμ;
    stem lemma: "~ξ- like μεθωνη";
    stem gen_sg: "~κτ- like ἀνθεμους";
    ),
    // Σᾰλᾰμῑς: 4 words (σᾰλᾰμῑς, ἐλευσῑς, γορτῡς, τρᾱχῑς). Like Ἐρως.
    declension!("σᾰλᾰμῑς", 4, "~ς", [gender: Feminine], like Ἐρως;
    stem gen_sg: "~ν- like ἀνθεμους";
    ),
    // Ἀργος: 4 words (ἀργος, ἐρεβος, ἑλος, κρᾰτος). Like Ἁρμᾰ with `ος` after each pattern, except in 2 cells: gen sg, dat sg.
    declension!("ἀργος", 4, "~ος", like Ἁρμᾰ with "ος";
    gen_: "~ους", _, _;
    dat: "~ει", _, _;
    ),
    // Βαϊαι: 4 words (βαϊαι, καρραι, κλαζομεναι, γαγαι). Like Ἀβιλα with `~αι` after each pattern (`~ᾱς` after ᾰ), except in 3 cells: nom pl, gen pl, dat pl.
    declension!("βαϊαι", 4, "~α~αι", [gender: Feminine], like Ἀβιλα with "~αι", "~ᾱς" after "ᾰ";
    nom: _, _, "~ᾰ~αι";
    gen_: _, _, "~ᾰ~ων";
    dat: _, _, "~ᾰ~αις";
    ),
    // Χεοψ: 4 words (κεκροψ, μεροψ, πελοψ, χεοψ). Like Ἐφραιμ.
    declension!("χεοψ", 4, "~ψ", [gender: Masculine], like Ἐφραιμ;
    stem lemma: "~ψ- like μεθωνη";
    stem gen_sg: "~π- like ἀνθεμους";
    ),
    // Στῠξ: 4 words (ῥηξ, σφῐγξ, στῠξ, δᾰπῠξ).
    declension!("στῠξ", 4, "~ξ";
    stem lemma: "~ξ- like μεθωνη";
    nom: _, "~γε", "~γες";
    gen_: "~γος", "~γοιν", "~γων";
    dat: "~γῐ", _, "~ξῐ";
    acc: "~γᾰ", _, "~γᾰς";
    ),
    // Περιπλους: 4 words (πειρῐθους, περιπλους, πᾰνθους, ἀντῐνους). Like Μαρῑνος, except in 1 cell: acc sg.
    declension!("περιπλους", 4, "~ους", [gender: Masculine], like Μαρῑνος;
    stem lemma: "~ου- like ἀρβακης";
    acc: "~ουν", _, _;
    ),
    // Σελληεις: 4 words (σῐμοεις, σολοεις, σᾰτνῐοεις, σελληεις). Like Γλισας with `ˇ` after each pattern.
    declension!("σελληεις", 4, "~ςˇ", [gender: Masculine], like Γλισας with "ˇ";
    ),
    // Ὑμην: 4 words (ὑμην, ὠλην, φῐλοποιμην, πᾰτηρ). Like Φᾰεθων.
    declension!("ὑμην", 4, "~η~", [gender: Masculine], like Φᾰεθων;
    stem lemma: "~η~- like μεθωνη";
    stem gen_sg: "~ε~- like ἀνθεμους";
    ),
    // Ζοαρᾰ: 4 words (κουναξα, βακτρᾰ, βῠλαζωρᾰ, ζοαρᾰ). Like Ἀβιλα with `~ᾰ` after each pattern, except in 2 cells: gen pl, dat pl.
    declension!("ζοαρᾰ", 4, "~α~ᾰ", [gender: Neuter], like Ἀβιλα with "~ᾰ";
    gen_: _, _, "~ᾰ~ων";
    dat: _, _, "~ᾰ~οις";
    ),
    // Ἁλῡς: 3 words (ἐρῑνῡς, ἁλῡς, φορκῡς).
    declension!("ἁλῡς", 3, "~ῡς";
    stem lemma: "~ῡ- like ἀρβακης";
    nom: _, "~ῠε", "~ῠες";
    gen_: "~ῠος", "~ῠοιν", "~ῠων";
    dat: "~ῠϊ|~υι", _, "~ῠσῐ";
    acc: "~ῡν", _, "~ῡς";
    ),
    // Κλημης: 3 words (οὐαλης, πουδης, κλημης). Like Ἡρακλης, except in 1 cell: voc sg.
    declension!("κλημης", 3, "~ης", [gender: Masculine], like Ἡρακλης;
    stem gen_sg: "~εντ- like ἀνθεμους";
    voc: "~εν", _, _;
    ),
    // Δῐονῡσοκολᾰκες: 3 words (δῐονῡσοκολᾰκες, πηληκες, ζαυηκες). Like Σῑναι, except in 5 cells: nom sg, nom pl, gen pl, dat pl, acc pl.
    declension!("δῐονῡσοκολᾰκες", 3, "~κες", [gender: Masculine], like Σῑναι;
    nom: "~κες", _, "~κες";
    gen_: _, _, "~κων";
    dat: _, _, "~ξῐ|~ξῐν";
    acc: _, _, "~κᾰς";
    ),
    // Ἀβιλα: 3 words (σαρεπτα, ἀβιλα, αἰλανα). Like Σολοι, except in 2 cells: nom sg, voc pl.
    declension!("ἀβιλα", 3, "~α", [gender: Neuter], like Σολοι;
    stem gen_sg: "~- like ζοαρᾰ";
    nom: "~α", _, _;
    voc: _, _, derived;
    ),
    // Ἁρμᾰ: 3 words (ἁρμᾰ, ζευγμᾰ, κλῠσμᾰ). Like Ἐφραιμ, except in 2 cells: gen sg, dat sg.
    declension!("ἁρμᾰ", 3, "~", [gender: Neuter], like Ἐφραιμ;
    gen_: "~τος", _, _;
    dat: "~τῐ", _, _;
    ),
    // Γοριλλαι: 2 words (γοριλλαι, πιθηκουσαι). Like Βαϊαι, except in 2 cells: nom sg, voc pl.
    declension!("γοριλλαι", 2, "~ι~αι", like Βαϊαι;
    stem gen_sg: "~ῐ~- like σῑναι";
    nom: "~ι~αι", _, _;
    voc: _, _, derived;
    ),
    // Στυρᾰ: 2 words (στυρᾰ, κᾰρυανδᾰ). Like Βαϊαι, except in 2 cells: nom sg, voc pl.
    declension!("στυρᾰ", 2, "~υ~ᾰ", like Βαϊαι;
    stem gen_sg: "~ῠ~- like ζοαρᾰ";
    nom: "~υ~ᾰ", _, _;
    voc: _, _, derived;
    ),
    // Ἀπᾰτουρῐα: 1 word (ἀπᾰτουρῐα). Like Βαϊαι, except in 2 cells: nom sg, voc pl.
    declension!("ἀπᾰτουρῐα", 1, "~ᾰ~ῐα", like Βαϊαι;
    stem gen_sg: "~α~ι- like ζοαρᾰ";
    nom: "~ᾰ~ῐα", _, _;
    voc: _, _, derived;
    ),
    // Ἀρταξᾰτᾰ: 1 word (ἀρταξᾰτᾰ). Like Βαϊαι, except in 2 cells: nom sg, voc pl.
    declension!("ἀρταξᾰτᾰ", 1, "~ᾰ~ᾰ", like Βαϊαι;
    stem gen_sg: "~α~- like ζοαρᾰ";
    nom: "~ᾰ~ᾰ", _, _;
    voc: _, _, derived;
    ),
    // Πανελληνες: 1 word (πανελληνες). Like Ἀβιλα with `~νες` after each pattern (`~νᾰς` after ᾰ), except in 3 cells: nom pl, gen pl, dat pl.
    declension!("πανελληνες", 1, "~α~νες", like Ἀβιλα with "~νες", "~νᾰς" after "ᾰ";
    nom: _, _, "~ᾰ~νες";
    gen_: _, _, "~ᾰ~νων";
    dat: _, _, "~ᾰ~σῐ|~ᾰ~σῐν";
    ),
    // Τραλλεις: 1 word (τραλλεις). Like Ἀβιλα with `~ις` after each pattern, except in 2 cells: gen pl, dat pl.
    declension!("τραλλεις", 1, "~α~ις", like Ἀβιλα with "~ις";
    gen_: _, _, "~ᾰ~ων";
    dat: _, _, "~ᾰ~σῐ|~ᾰ~σῐν";
    ),
    // Πλειαδες: 1 word (πλειαδες). Like Ἀβιλα with `δες` after each pattern (`δᾰς` after ᾰ), except in 3 cells: nom pl, gen pl, dat pl.
    declension!("πλειαδες", 1, "~αδες", like Ἀβιλα with "δες", "δᾰς" after "ᾰ";
    nom: _, _, "~ᾰδες";
    gen_: _, _, "~ᾰδων";
    dat: _, _, "~ᾰσῐ|~ᾰσῐν";
    ),
    // Θῑνα: 1 word (θῑνα). Like Ἐφραιμ, except in 2 cells: nom sg, voc sg.
    declension!("θῑνα", 1, "~α", like Ἐφραιμ;
    stem gen_sg: "~- like ἀνθεμους";
    nom: "~α", _, _;
    voc: derived, _, _;
    ),
    // Γλᾰφυραι: 1 word (γλᾰφυραι). Like Στυρᾰ, except in 2 cells: nom sg, voc pl.
    declension!("γλᾰφυραι", 1, "~υ~αι", like Στυρᾰ;
    stem gen_sg: "~ῠ~- like σῑναι";
    nom: "~υ~αι", _, _;
    voc: _, _, derived;
    ),
    // Πᾰλης: 1 word (πᾰλης). Like Σῑναι, except in 5 cells: nom sg, nom pl, gen pl, dat pl, acc pl.
    declension!("πᾰλης", 1, "~ης", like Σῑναι;
    nom: "~ης", _, "~ης";
    gen_: _, _, "~εων";
    dat: _, _, "~ευσῐ|~ευσῐν";
    acc: _, _, "~εᾱς";
    ),
    // Κῐλλυριοι: 1 word (κῐλλυριοι). Like Σῑναι, except in 5 cells: nom sg, nom pl, gen pl, dat pl, acc pl.
    declension!("κῐλλυριοι", 1, "~ιοι", like Σῑναι;
    nom: "~ιοι", _, "~ῐοι";
    gen_: _, _, "~ῐων";
    dat: _, _, "~ῐοις";
    acc: _, _, "~ῐους";
    ),
];
