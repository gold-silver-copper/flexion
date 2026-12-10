//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ा`, `कला`: the stem and `ा`). A stem in two pieces (`~~स्`, `ज्योतिस्`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first.

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem nom_sg: \"~- like योग\"`: the slot's cells are `योग`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom` (sg, du, pl)
/// `acc` (sg, du, pl)
/// `ins` (sg, du, pl)
/// `dat` (sg, du, pl)
/// `abl` (sg, du, pl)
/// `gen_` (sg, du, pl)
/// `loc` (sg, du, pl)
/// `voc` (sg, du, pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)?)?;
     $(stem nom_sg: $s0:tt;)?
     $(stem nom_du: $s1:tt;)?
     $(stem ins_sg: $s2:tt;)?
     $(nom: $c0:tt, $c1:tt, $c2:tt;)?
     $(acc: $c3:tt, $c4:tt, $c5:tt;)?
     $(ins: $c6:tt, $c7:tt, $c8:tt;)?
     $(dat: $c9:tt, $c10:tt, $c11:tt;)?
     $(abl: $c12:tt, $c13:tt, $c14:tt;)?
     $(gen_: $c15:tt, $c16:tt, $c17:tt;)?
     $(loc: $c18:tt, $c19:tt, $c20:tt;)?
     $(voc: $c21:tt, $c22:tt, $c23:tt;)?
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
                $(flexion::cell!($c15),)? "\t",
                $(flexion::cell!($c16),)? "\t",
                $(flexion::cell!($c17),)? "\t",
                $(flexion::cell!($c18),)? "\t",
                $(flexion::cell!($c19),)? "\t",
                $(flexion::cell!($c20),)? "\t",
                $(flexion::cell!($c21),)? "\t",
                $(flexion::cell!($c22),)? "\t",
                $(flexion::cell!($c23),)? "\t",
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
                $(flexion::cell!($s2),)? "\t",
            )),
            affix: None,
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

/// An inherent feature's value, as `(feature, value)` by their places.
macro_rules! feature {
    (gender: $v:ident) => {
        (0, crate::Gender::$v as u8)
    };
}

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `योग`: 2,004 words.
    योग,
    /// Like `साधन`: 1,056 words.
    साधन,
    /// Like `कला`: 483 words.
    कला,
    /// Like `गति`: 244 words.
    गति,
    /// Like `नाडी`: 222 words.
    नाडी,
    /// Like `संधि`: 133 words.
    संधि,
    /// Like `केतु`: 122 words.
    केतु,
    /// Like `अप्सस्`: 99 words.
    अपसस,
    /// Like `दातृ`: 55 words.
    दातृ,
    /// Like `मूर्धन्`: 50 words.
    मूरधन,
    /// Like `स्वामिन्`: 47 words.
    सवामिन,
    /// Like `धामन्`: 34 words.
    धामन,
    /// Like `मरुत्`: 18 words.
    मरुत,
    /// Like `चमू`: 18 words.
    चमू,
    /// Like `तनु`: 16 words.
    तनु,
    /// Like `जतु`: 16 words.
    जतु,
    /// Like `सम्पद्`: 15 words.
    समपद,
    /// Like `युज्`: 15 words.
    युज,
    /// Like `पर्वन्`: 14 words.
    परवन,
    /// Like `वनौकस्`: 12 words.
    वनौकस,
    /// Like `ज्योतिस्`: 11 words.
    जयोतिस,
    /// Like `मिह्`: 11 words.
    मिह,
    /// Like `धी`: 10 words.
    धी,
    /// Like `त्वच्`: 9 words.
    तवच,
    /// Like `स्पृध्`: 8 words.
    सपृध,
    /// Like `पितृभू`: 7 words.
    पितृभू,
    /// Like `सेवि`: 7 words.
    सेवि,
    /// Like `आत्मन्`: 6 words.
    आतमन,
    /// Like `त्विष्`: 6 words.
    तविष,
    /// Like `तृ`: 6 words.
    तृ,
    /// Like `पितृ`: 6 words.
    पितृ,
    /// Like `गोपा`: 6 words.
    गोपा,
    /// Like `चक्षुस्`: 6 words.
    चकषुस,
    /// Like `अर्हत्`: 5 words.
    अरहत,
    /// Like `मातृ`: 4 words.
    मातृ,
    /// Like `सुनौ`: 4 words.
    सुनौ,
    /// Like `रिप्`: 4 words.
    रिप,
    /// Like `इरावत्`: 4 words.
    इरावत,
    /// Like `स्पश्`: 4 words.
    सपश,
    /// Like `गृभ्`: 4 words.
    गृभ,
    /// Like `जगत्`: 3 words.
    जगत,
    /// Like `अगो`: 3 words.
    अगो,
    /// Like `अहर्`: 3 words.
    अहर,
    /// Like `लक्ष्मी`: 3 words.
    लकषमी,
    /// Like `जनुस्`: 3 words.
    जनुस,
    /// Like `आक्रमण`: 1 word.
    आकरमण,
    /// Like `आस्थान`: 1 word.
    आसथान,
    /// Like `कण्ठ्य`: 1 word.
    कणठय,
    /// Like `प्रबन्ध`: 1 word.
    परबनध,
    /// Like `असंख्येय`: 1 word.
    असंखयेय,
    /// Like `तृतीया`: 1 word.
    तृतीया,
    /// Like `प्राचीनावीत`: 1 word.
    पराचीनावीत,
    /// Like `निर्ऋति`: 1 word.
    निरऋति,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 53] = [
        Declension::योग,
        Declension::साधन,
        Declension::कला,
        Declension::गति,
        Declension::नाडी,
        Declension::संधि,
        Declension::केतु,
        Declension::अपसस,
        Declension::दातृ,
        Declension::मूरधन,
        Declension::सवामिन,
        Declension::धामन,
        Declension::मरुत,
        Declension::चमू,
        Declension::तनु,
        Declension::जतु,
        Declension::समपद,
        Declension::युज,
        Declension::परवन,
        Declension::वनौकस,
        Declension::जयोतिस,
        Declension::मिह,
        Declension::धी,
        Declension::तवच,
        Declension::सपृध,
        Declension::पितृभू,
        Declension::सेवि,
        Declension::आतमन,
        Declension::तविष,
        Declension::तृ,
        Declension::पितृ,
        Declension::गोपा,
        Declension::चकषुस,
        Declension::अरहत,
        Declension::मातृ,
        Declension::सुनौ,
        Declension::रिप,
        Declension::इरावत,
        Declension::सपश,
        Declension::गृभ,
        Declension::जगत,
        Declension::अगो,
        Declension::अहर,
        Declension::लकषमी,
        Declension::जनुस,
        Declension::आकरमण,
        Declension::आसथान,
        Declension::कणठय,
        Declension::परबनध,
        Declension::असंखयेय,
        Declension::तृतीया,
        Declension::पराचीनावीत,
        Declension::निरऋति,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 53] = [
    // योग: 2,004 words (क, ङ, ज, ट, ण, थ).
    declension!("योग", 2004, "~", [gender: Masculine];
    stem nom_sg: "~- like योग";
    stem nom_du: "~- like योग";
    stem ins_sg: "~- like योग";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // साधन: 1,056 words (विश्व, ख, साम्य, तृण, तीर, वन). Like योग, except in 6 cells: acc du, dat du, abl du, abl pl, voc du, voc pl.
    declension!("साधन", 1056, "~", [gender: Neuter], like योग;
    stem nom_sg: "~- like साधन";
    stem nom_du: "~- like साधन";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    voc: _, derived, derived;
    ),
    // कला: 483 words (देवता, काला, घृणा, भाषा, जरा, दया).
    declension!("कला", 483, "~ा", [gender: Feminine];
    stem nom_sg: "~- like कला";
    stem nom_du: "~- like कला";
    stem ins_sg: "~- like कला";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // गति: 244 words (मुक्ति, संस्कृति, बुद्धि, नाभि, कृषि, गति).
    declension!("गति", 244, "~ि", [gender: Feminine];
    stem nom_sg: "~- like गति";
    stem nom_du: "~- like गति";
    stem ins_sg: "~- like गति";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // नाडी: 222 words (वली, ताली, पत्नी, रोटी, नदी, पृथ्वी).
    declension!("नाडी", 222, "~ी", [gender: Feminine];
    nom: "~ी", "~्यौ", "~्यः";
    acc: "~ीम्", _, "~ीः";
    ins: "~्या", "~ीभ्याम्", "~ीभिः";
    dat: "~्यै", _, "~ीभ्यः";
    abl: "~्याः", _, _;
    gen_: "~्याः", "~्योः", "~ीनाम्";
    loc: "~्याम्", _, "~ीषु";
    voc: "~ि", _, _;
    ),
    // संधि: 133 words (संधि, अग्नि, रयि, गणपति, आदि, समाधि). Like गति, except in 6 cells: acc pl, ins sg, dat sg, abl sg, gen sg, loc sg.
    declension!("संधि", 133, "~ि", [gender: Masculine], like गति;
    acc: _, _, "~ीन्";
    ins: "~िना", _, _;
    dat: "~ये", _, _;
    abl: "~ेः", _, _;
    gen_: "~ेः", _, _;
    loc: "~ौ", _, _;
    ),
    // केतु: 122 words (सूनु, पशु, परमाणु, गुरु, अणु, ऋतु).
    declension!("केतु", 122, "~ु", [gender: Masculine];
    nom: "~ुः", "~ू", "~वः";
    acc: "~ुम्", _, "~ून्";
    ins: "~ुना", "~ुभ्याम्", "~ुभिः";
    dat: "~वे", _, "~ुभ्यः";
    abl: "~ोः", _, _;
    gen_: "~ोः", "~्वोः", "~ूनाम्";
    loc: "~ौ", _, "~ुषु";
    voc: "~ो", _, _;
    ),
    // अपसस: 99 words (मनस्, शिरस्, अयस्, पसस्, नभस्, पयस्).
    declension!("अप्सस्", 99, "~स्", [gender: Neuter];
    stem ins_sg: "~स- like अप्सस्";
    nom: "~ः", "~सी", "~ांसि";
    acc: "~ः", _, "~ांसि";
    ins: _, "~ोभ्याम्", "~ोभिः";
    dat: _, _, "~ोभ्यः";
    loc: _, derived, "~ःसु|~स्सु";
    voc: "~ः", _, _;
    ),
    // दातृ: 55 words (दातृ, सवितृ, नप्तृ, होतृ, उद्गातृ, धातृ).
    declension!("दातृ", 55, "~ृ", [gender: Masculine];
    nom: "~ा", "~ारौ", "~ारः";
    acc: "~ारम्", _, "~ॄन्";
    ins: "~्रा", "~ृभ्याम्", "~ृभिः";
    dat: "~्रे", _, "~ृभ्यः";
    abl: "~ुः", _, _;
    gen_: "~ुः", "~्रोः", "~ॄणाम्";
    loc: "~रि", _, "~ृषु";
    voc: "~ः", _, _;
    ),
    // मूरधन: 50 words (अश्मन्, राजन्, ग्रावन्, श्वन्, क्लोमन्, युवन्).
    declension!("मूर्धन्", 50, "~न्", [gender: Masculine];
    nom: "~ा", "~ानौ", "~ानः";
    acc: "~ानम्", _, "~्नः";
    ins: "~्ना", "~भ्याम्", "~भिः";
    dat: "~्ने", _, "~भ्यः";
    abl: "~्नः", _, _;
    gen_: "~्नः", "~्नोः", "~्नाम्";
    loc: "~्नि|~नि", _, "~सु";
    voc: "~न्", _, _;
    ),
    // सवामिन: 47 words (हस्तिन्, मन्त्रिन्, फणिन्, केशिन्, रुधिरोद्गारिन्, ज्ञानिन्). Like संधि, except in 6 cells: nom sg, acc du, loc du, voc sg, voc du, voc pl.
    declension!("स्वामिन्", 47, "~िन्", [gender: Masculine], like संधि;
    stem nom_du: "~िन- like स्वामिन्";
    stem ins_sg: "~िन- like अप्सस्";
    nom: "~ी", _, _;
    acc: _, derived, _;
    loc: _, derived, _;
    voc: "~िन्", derived, derived;
    ),
    // धामन: 34 words (नामन्, उदन्, अकर्मन्, सामन्, भूमन्, जनिमन्). Like मूरधन, except in 6 cells: nom sg, nom du, nom pl, acc sg, acc pl, voc sg.
    declension!("धामन्", 34, "~न्", [gender: Neuter], like मूरधन;
    nom: "~", "~्नी|~नी", "~ानि";
    acc: "~", _, "~ानि";
    voc: "~न्|~", _, _;
    ),
    // मरुत: 18 words (मरुत्, नपात्, विद्युत्, दशत्, कृत्, हरित्).
    declension!("मरुत्", 18, "~त्";
    stem nom_sg: "~- like मरुत्";
    stem nom_du: "~त- like स्वामिन्";
    stem ins_sg: "~त- like अप्सस्";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // चमू: 18 words (वधू, तनू, श्वश्रू, जुहू, निम्बू, जनू).
    declension!("चमू", 18, "~ू";
    nom: "~ूः", "~्वौ", "~्वः";
    acc: "~ूम्", _, "~ूः";
    ins: "~्वा", "~ूभ्याम्", "~ूभिः";
    dat: "~्वै", _, "~ूभ्यः";
    abl: "~्वाः", _, _;
    gen_: "~्वाः", "~्वोः", "~ूनाम्";
    loc: "~्वाम्", _, "~ूषु";
    voc: "~ु", _, _;
    ),
    // तनु: 16 words (आलु, हनु, लघु, धेनु, तनु, कु). Like केतु, except in 6 cells: acc pl, ins sg, dat sg, abl sg, gen sg, loc sg.
    declension!("तनु", 16, "~ु", like केतु;
    acc: _, _, "~ूः";
    ins: "~्वा", _, _;
    dat: "~वे|~्वै", _, _;
    abl: "~ोः|~्वाः", _, _;
    gen_: "~ोः|~्वाः", _, _;
    loc: "~ौ|~्वाम्", _, _;
    ),
    // जतु: 16 words (वस्तु, आयु, अश्रु, दारु, जानु, अंहु). Like केतु, except in 11 cells: nom sg, nom du, nom pl, acc sg, acc pl, dat sg, ….
    declension!("जतु", 16, "~ु", like केतु;
    nom: "~ु", "~ुनी", "~ूनि";
    acc: "~ु", _, "~ूनि";
    dat: "~ुने", _, _;
    abl: "~ुनः", _, _;
    gen_: "~ुनः", "~ुनोः", _;
    loc: "~ुनि", _, _;
    voc: "~ु|~ो", _, _;
    ),
    // समपद: 15 words (हृद्, पद्, विद्, शरद्, मृद्, परिषद्). Like मरुत, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("सम्पद्", 15, "~द्", like मरुत;
    stem nom_du: "~द- like स्वामिन्";
    stem ins_sg: "~द- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // युज: 15 words (असृज्, बणिज्, वणिज्, विराज्, भुज्, राज्).
    declension!("युज्", 15, "~ज्";
    stem nom_sg: "~- like युज्";
    stem nom_du: "~ज- like स्वामिन्";
    stem ins_sg: "~ज- like अप्सस्";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // परवन: 14 words (चर्मन्, ब्रह्मन्, कर्मन्, मर्मन्, शर्मन्, वर्मन्). Like धामन, except in 4 cells: nom du, nom pl, acc pl, loc du.
    declension!("पर्वन्", 14, "~न्", [gender: Neuter], like धामन;
    stem ins_sg: "~ण- like अप्सस्";
    nom: _, "~णी", "~ाणि";
    acc: _, _, "~ाणि";
    loc: _, derived, _;
    ),
    // वनौकस: 12 words (ऊधस्, उषस्, श्रेयस्, मास्, अप्सरस्, पुंस्). Like अपसस, except in 4 cells: nom sg, acc du, voc du, voc pl.
    declension!("वनौकस्", 12, "~स्", like अपसस;
    stem nom_du: "~स- like स्वामिन्";
    nom: "~ाः", _, _;
    acc: _, derived, _;
    voc: _, derived, derived;
    ),
    // जयोतिस: 11 words (दोस्, क्रविस्, सर्पिस्, बर्हिस्, हविस्, रोचिस्).
    declension!("ज्योतिस्", 11, "~~स्";
    stem nom_sg: "~~- like ज्योतिस्";
    stem ins_sg: "~~ष- like अप्सस्";
    nom: _, "~~षी", "~ींष~";
    acc: "~~ः", _, "~ींष~";
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    ),
    // मिह: 11 words (स्निह्, मधुलिह्, द्रुह्, मिह्, गुह्, संदिह्). Like युज, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("मिह्", 11, "~ह्", like युज;
    stem nom_du: "~ह- like स्वामिन्";
    stem ins_sg: "~ह- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // धी: 10 words (ह्री, स्त्री, धी, श्री, भी, ली).
    declension!("धी", 10, "~ी";
    stem nom_sg: "~ी- like धी";
    stem nom_du: "~िय- like स्वामिन्";
    acc: _, derived, _;
    ins: "~िया", _, _;
    dat: "~िये", derived, _;
    abl: "~ियः", derived, derived;
    gen_: "~ियः", "~ियोः", "~ियाम्|~ीनाम्";
    loc: "~ियि", _, _;
    voc: _, derived, derived;
    ),
    // तवच: 9 words (त्वच्, ऋच्, रुच्, शुच्, मुच्, स्फिच्). Like युज, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("त्वच्", 9, "~च्", like युज;
    stem nom_du: "~च- like स्वामिन्";
    stem ins_sg: "~च- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // सपृध: 8 words (प्रबुध्, स्पृध्, क्षुध्, युध्, वीरुध्, श्वाविध्). Like मरुत, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("स्पृध्", 8, "~ध्", like मरुत;
    stem nom_du: "~ध- like स्वामिन्";
    stem ins_sg: "~ध- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // पितृभू: 7 words (भ्रू, भू, स्वपू, सू, जू, मू). Like चमू, except in 13 cells: acc du, ins sg, dat sg, dat du, abl sg, abl du, ….
    declension!("पितृभू", 7, "~ू", like चमू;
    stem nom_sg: "~ू- like धी";
    stem nom_du: "~ुव- like स्वामिन्";
    acc: _, derived, _;
    ins: "~ुवा", _, _;
    dat: "~ुवे", derived, _;
    abl: "~ुवः", derived, derived;
    gen_: "~ुवः", "~ुवोः", "~ुवाम्|~ूनाम्";
    loc: "~ुवि", _, _;
    voc: _, derived, derived;
    ),
    // सेवि: 7 words (वारि, अस्थि, अक्षि, इदानि, सेवि, दधि). Like सवामिन, except in 7 cells: nom sg, nom du, nom pl, acc sg, acc pl, gen pl, ….
    declension!("सेवि", 7, "~ि", [gender: Neuter], like सवामिन;
    nom: "~ि", "~िनी", "~ीनि";
    acc: "~ि", _, "~ीनि";
    gen_: _, _, "~ीनाम्";
    voc: "~ि|~े", _, _;
    ),
    // आतमन: 6 words (अथर्वन्, धर्मन्, दर्मन्, भार्मन्, द्राघ्मन्, श्लेष्मन्). Like मूरधन, except in 2 cells: acc pl, loc du.
    declension!("आत्मन्", 6, "~न्", [gender: Masculine], like मूरधन;
    stem ins_sg: "~न- like अप्सस्";
    acc: _, _, "~नः";
    loc: _, derived, _;
    ),
    // तविष: 6 words (त्विष्, विष्, प्रेष्, प्रावृष्, द्विष्, रुष्).
    declension!("त्विष्", 6, "~ष्", [gender: Feminine];
    stem nom_sg: "~- like त्विष्";
    stem nom_du: "~ष- like स्वामिन्";
    stem ins_sg: "~ष- like अप्सस्";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // तृ: 6 words (स्वसृ, स्तृ, उसृ, तृ, पितृष्वसृ, पितुःष्वसृ). Like दातृ, except in 1 cell: acc pl.
    declension!("तृ", 6, "~ृ", [gender: Feminine], like दातृ;
    acc: _, _, "~ॄः";
    ),
    // पितृ: 6 words (भ्रातृ, पितृ, देवृ, नृ, जामातृ, मातापितृ). Like दातृ, except in 3 cells: nom du, nom pl, acc sg.
    declension!("पितृ", 6, "~ृ", [gender: Masculine], like दातृ;
    nom: _, "~रौ", "~रः";
    acc: "~रम्", _, _;
    ),
    // गोपा: 6 words (जा, प्रतिमा, दा, गोपा, रथेष्ठा, विश्वपा). Like कला, except in 11 cells: nom du, acc pl, ins sg, dat sg, dat du, abl sg, ….
    declension!("गोपा", 6, "~ा", [gender: Masculine], like कला;
    stem nom_sg: "~ा- like गोपा";
    nom: _, "~ौ", _;
    acc: _, _, "~ः";
    ins: "~ा", _, _;
    dat: "~े", derived, _;
    abl: "~ः", derived, derived;
    gen_: "~ः", "~ोः", _;
    loc: "~ि", _, _;
    ),
    // चकषुस: 6 words (यजुस्, आयुस्, वपुस्, तरुस्, चक्षुस्, धनुस्).
    declension!("चक्षुस्", 6, "~ुस्";
    stem nom_sg: "~ु- like ज्योतिस्";
    stem ins_sg: "~ुष- like अप्सस्";
    nom: _, "~ुषी", "~ूंषि";
    acc: "~ुः", _, "~ूंषि";
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    ),
    // अरहत: 5 words (सत्, पृषत्, अर्हत्, सरत्, अर्वत्). Like मरुत, except in 5 cells: nom sg, nom du, nom pl, acc sg, voc sg.
    declension!("अर्हत्", 5, "~त्", [gender: Masculine], like मरुत;
    nom: "~न्", "~न्तौ", "~न्तः";
    acc: "~न्तम्", _, _;
    voc: "~न्", _, _;
    ),
    // मातृ: 4 words (मातृ, यातृ, ननान्दृ, विमातृ). Like पितृ, except in 1 cell: acc pl.
    declension!("मातृ", 4, "~ृ", [gender: Feminine], like पितृ;
    acc: _, _, "~ॄः";
    ),
    // सुनौ: 4 words (नौ, ज्यौ, ग्लौ, सुनौ).
    declension!("सुनौ", 4, "~ौ";
    stem nom_sg: "~ौ- like धी";
    stem nom_du: "~ाव- like स्वामिन्";
    stem ins_sg: "~ाव- like अप्सस्";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // रिप: 4 words (अप्, क्षप्, कृप्, रिप्).
    declension!("रिप्", 4, "~प्", [gender: Feminine];
    stem nom_du: "~प- like स्वामिन्";
    stem ins_sg: "~प- like अप्सस्";
    nom: "~प्", _, _;
    acc: _, derived, _;
    ins: _, "~ब्भ्याम्", "~ब्भिः";
    dat: _, _, "~ब्भ्यः";
    loc: _, derived, "~प्सु";
    voc: "~प्", derived, derived;
    ),
    // इरावत: 4 words (हिमवत्, परस्वत्, श्रीमत्, इरावत्). Like अरहत, except in 1 cell: nom sg.
    declension!("इरावत्", 4, "~त्", [gender: Masculine], like अरहत;
    nom: "~ान्", _, _;
    ),
    // सपश: 4 words (विश्, स्पश्, दिश्, व्रिश्). Like तविष, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("स्पश्", 4, "~श्", like तविष;
    stem nom_du: "~श- like स्वामिन्";
    stem ins_sg: "~श- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // गृभ: 4 words (गृभ्, क्षुभ्, शुभ्, अनुष्टुभ्). Like रिप, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("गृभ्", 4, "~भ्", [gender: Feminine], like रिप;
    stem nom_du: "~भ- like स्वामिन्";
    stem ins_sg: "~भ- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // जगत: 3 words (जगत्, बृहत्, असत्). Like मरुत, except in 4 cells: nom du, nom pl, acc sg, acc pl.
    declension!("जगत्", 3, "~त्", [gender: Neuter], like मरुत;
    nom: _, "~ती", "~न्ति";
    acc: "~त्", _, "~न्ति";
    ),
    // अगो: 3 words (गो, अगो, कुगो).
    declension!("अगो", 3, "~ो";
    stem nom_du: "~ा- like अगो";
    nom: "~ौः", _, _;
    acc: _, derived, _;
    ins: "~वा", "~ोभ्याम्", "~ोभिः";
    dat: "~वे", _, "~ोभ्यः";
    abl: "~ोः", _, _;
    gen_: "~ोः", "~वोः", "~वाम्";
    loc: "~वि", _, "~ोषु";
    voc: "~ौः", derived, derived;
    ),
    // अहर: 3 words (अहर्, द्वार्, स्वर्). Like मूरधन, except in 8 cells: nom du, nom pl, acc sg, acc pl, dat du, abl du, ….
    declension!("अहर्", 3, "~र्", like मूरधन;
    stem nom_sg: "~- like गोपा";
    nom: _, "~नी", "~ा";
    acc: "~ः", _, "~ा";
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: "~न्", _, _;
    ),
    // लकषमी: 3 words (लक्ष्मी, तन्त्री, तन्द्री). Like नाडी, except in 2 cells: nom sg, gen pl.
    declension!("लक्ष्मी", 3, "~ी", [gender: Feminine], like नाडी;
    nom: "~ीः|~ी", _, _;
    gen_: _, _, "~ीणाम्";
    ),
    // जनुस: 3 words (मनुस्, जनुस्, इन्द्रधनुस्). Like तविष, except in 3 cells: dat du, abl du, abl pl.
    declension!("जनुस्", 3, "~स्", [gender: Masculine], like तविष;
    stem nom_sg: "~- like ज्योतिस्";
    dat: _, derived, _;
    abl: _, derived, derived;
    ),
    // आकरमण: 1 word (आक्रमण).
    declension!("आक्रमण", 1, "आ~";
    nom: "अति~म्", "अति~े", "अति~ानि";
    acc: "अति~म्", _, "अति~ानि";
    ins: "अति~ेन", "अति~ाभ्याम्", "अति~ैः";
    dat: "अति~ाय", _, "अति~ेभ्यः";
    abl: "अति~ात्", _, _;
    gen_: "अति~स्य", "अति~योः", "अति~ानाम्";
    loc: "अति~े", _, "अति~ेषु";
    voc: "अति~", _, _;
    ),
    // आसथान: 1 word (आस्थान).
    declension!("आस्थान", 1, "आ~";
    nom: "अ~म्", "अ~े", "अ~ानि";
    acc: "अ~म्", _, "अ~ानि";
    ins: "अ~ेन", "अ~ाभ्याम्", "अ~ैः";
    dat: "अ~ाय", _, "अ~ेभ्यः";
    abl: "अ~ात्", _, _;
    gen_: "अ~स्य", "अ~योः", "अ~ानाम्";
    loc: "अ~े", _, "अ~ेषु";
    voc: "अ~", _, _;
    ),
    // कणठय: 1 word (कण्ठ्य). Like वनौकस, except in 6 cells: acc du, dat du, abl du, abl pl, voc du, voc pl.
    declension!("कण्ठ्य", 1, "~", like वनौकस;
    stem nom_sg: "~- like कण्ठ्य";
    stem nom_du: "~- like कण्ठ्य";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    voc: _, derived, derived;
    ),
    // परबनध: 1 word (प्रबन्ध). Like योग.
    declension!("प्रबन्ध", 1, "प्र~", like योग;
    ),
    // असंखयेय: 1 word (असंख्येय).
    declension!("असंख्येय", 1, "~ं~";
    stem nom_sg: "~ङ्~- like साधन";
    stem nom_du: "~ङ्~- like साधन";
    stem ins_sg: "~ङ्~- like योग";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // तृतीया: 1 word (तृतीया).
    declension!("तृतीया", 1, "~ृ~ा";
    stem nom_sg: "~्रि~- like कला";
    stem nom_du: "~्रि~- like कला";
    stem ins_sg: "~्रि~- like कला";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // पराचीनावीत: 1 word (प्राचीनावीत).
    declension!("प्राचीनावीत", 1, "~ी~";
    stem nom_sg: "~ि~- like साधन";
    stem nom_du: "~ि~- like साधन";
    stem ins_sg: "~ि~- like योग";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // निरऋति: 1 word (निर्ऋति).
    declension!("निर्ऋति", 1, "~्ऋ~ि";
    stem nom_sg: "~ृ~- like गति";
    stem nom_du: "~ृ~- like गति";
    stem ins_sg: "~ृ~- like गति";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
];
