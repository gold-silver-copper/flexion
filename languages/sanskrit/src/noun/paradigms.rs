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
     $(stem pl: $s2:tt;)?
     $(stem ins_sg: $s3:tt;)?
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
                $(flexion::cell!($s3),)? "\t",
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
    /// Like `योग`: 2,109 words.
    योग,
    /// Like `साधन`: 1,102 words.
    साधन,
    /// Like `कला`: 513 words.
    कला,
    /// Like `गति`: 263 words.
    गति,
    /// Like `नाडी`: 236 words.
    नाडी,
    /// Like `संधि`: 136 words.
    संधि,
    /// Like `केतु`: 129 words.
    केतु,
    /// Like `अप्सस्`: 104 words.
    अपसस,
    /// Like `दातृ`: 56 words.
    दातृ,
    /// Like `मूर्धन्`: 51 words.
    मूरधन,
    /// Like `स्वामिन्`: 49 words.
    सवामिन,
    /// Like `धामन्`: 45 words.
    धामन,
    /// Like `चमू`: 19 words.
    चमू,
    /// Like `जतु`: 19 words.
    जतु,
    /// Like `मरुत्`: 18 words.
    मरुत,
    /// Like `तनु`: 17 words.
    तनु,
    /// Like `सम्पद्`: 15 words.
    समपद,
    /// Like `युज्`: 13 words.
    युज,
    /// Like `वनौकस्`: 12 words.
    वनौकस,
    /// Like `ज्योतिस्`: 11 words.
    जयोतिस,
    /// Like `धी`: 10 words.
    धी,
    /// Like `त्वच्`: 9 words.
    तवच,
    /// Like `स्पृध्`: 8 words.
    सपृध,
    /// Like `मिह्`: 8 words.
    मिह,
    /// Like `पितृभू`: 7 words.
    पितृभू,
    /// Like `सेवि`: 7 words.
    सेवि,
    /// Like `आत्मन्`: 7 words.
    आतमन,
    /// Like `वार्`: 7 words.
    वार,
    /// Like `त्विष्`: 6 words.
    तविष,
    /// Like `मातृ`: 6 words.
    मातृ,
    /// Like `पितृ`: 6 words.
    पितृ,
    /// Like `गोपा`: 6 words.
    गोपा,
    /// Like `अर्हत्`: 6 words.
    अरहत,
    /// Like `चक्षुस्`: 6 words.
    चकषुस,
    /// Like `सुनौ`: 5 words.
    सुनौ,
    /// Like `तृ`: 5 words.
    तृ,
    /// Like `इरावत्`: 5 words.
    इरावत,
    /// Like `राड्राजन्`: 4 words.
    राडराजन,
    /// Like `रिप्`: 4 words.
    रिप,
    /// Like `स्पश्`: 4 words.
    सपश,
    /// Like `जनुस्`: 4 words.
    जनुस,
    /// Like `गृभ्`: 4 words.
    गृभ,
    /// Like `जगत्`: 3 words.
    जगत,
    /// Like `अगो`: 3 words.
    अगो,
    /// Like `मधुलिह्`: 3 words.
    मधुलिह,
    /// Like `लक्ष्मी`: 3 words.
    लकषमी,
    /// Like `विराज्`: 3 words.
    विराज,
    /// Like `आक्रमण`: 1 words.
    आकरमण,
    /// Like `आस्थान`: 1 words.
    आसथान,
    /// Like `कण्ठ्य`: 1 words.
    कणठय,
    /// Like `प्रबन्ध`: 1 words.
    परबनध,
    /// Like `असंख्येय`: 1 words.
    असंखयेय,
    /// Like `तृतीया`: 1 words.
    तृतीया,
    /// Like `प्राचीनावीत`: 1 words.
    पराचीनावीत,
    /// Like `निर्ऋति`: 1 words.
    निरऋति,
    /// Like `नैर्ऋत`: 1 words.
    नैरऋत,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 56] = [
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
        Declension::चमू,
        Declension::जतु,
        Declension::मरुत,
        Declension::तनु,
        Declension::समपद,
        Declension::युज,
        Declension::वनौकस,
        Declension::जयोतिस,
        Declension::धी,
        Declension::तवच,
        Declension::सपृध,
        Declension::मिह,
        Declension::पितृभू,
        Declension::सेवि,
        Declension::आतमन,
        Declension::वार,
        Declension::तविष,
        Declension::मातृ,
        Declension::पितृ,
        Declension::गोपा,
        Declension::अरहत,
        Declension::चकषुस,
        Declension::सुनौ,
        Declension::तृ,
        Declension::इरावत,
        Declension::राडराजन,
        Declension::रिप,
        Declension::सपश,
        Declension::जनुस,
        Declension::गृभ,
        Declension::जगत,
        Declension::अगो,
        Declension::मधुलिह,
        Declension::लकषमी,
        Declension::विराज,
        Declension::आकरमण,
        Declension::आसथान,
        Declension::कणठय,
        Declension::परबनध,
        Declension::असंखयेय,
        Declension::तृतीया,
        Declension::पराचीनावीत,
        Declension::निरऋति,
        Declension::नैरऋत,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 56] = [
    // योग: 2,109 words (क, ङ, ज, ञ, ट, ण).
    declension!("योग", 2109, "~", [gender: Masculine];
    stem nom_sg: "~- like योग";
    stem nom_du: "~- like योग";
    stem pl: "~ा- like योग";
    stem ins_sg: "~- like योग";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // साधन: 1,102 words (विश्व, ख, साम्य, तृण, आसन, तीर). Like योग, except in 6 cells: acc du, dat du, abl du, abl pl, voc du, voc pl.
    declension!("साधन", 1102, "~", [gender: Neuter], like योग;
    stem nom_sg: "~- like साधन";
    stem nom_du: "~- like साधन";
    stem pl: "~ानि- like साधन";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    voc: _, derived, derived;
    ),
    // कला: 513 words (देवता, काला, घृणा, भाषा, जरा, अहिंसा).
    declension!("कला", 513, "~ा", [gender: Feminine];
    stem nom_sg: "~- like कला";
    stem pl: "~ाः- like साधन";
    stem ins_sg: "~- like कला";
    nom: _, "~े", _;
    acc: "~ाम्", _, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, _, derived;
    ),
    // गति: 263 words (मुक्ति, संस्कृति, बुद्धि, नाभि, राजनीति, कृषि).
    declension!("गति", 263, "~ि", [gender: Feminine];
    stem nom_sg: "~- like गति";
    stem nom_du: "~- like गति";
    stem ins_sg: "~- like गति";
    nom: _, _, "~यः";
    acc: _, derived, "~ीः";
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, _;
    ),
    // नाडी: 236 words (वली, ताली, पत्नी, रोटी, नदी, पृथ्वी).
    declension!("नाडी", 236, "~ी", [gender: Feminine];
    nom: "~ी", "~्यौ", "~्यः";
    acc: "~ीम्", _, "~ीः";
    ins: "~्या", "~ीभ्याम्", "~ीभिः";
    dat: "~्यै", _, "~ीभ्यः";
    abl: "~्याः", _, _;
    gen_: "~्याः", "~्योः", "~ीनाम्";
    loc: "~्याम्", _, "~ीषु";
    voc: "~ि", _, _;
    ),
    // संधि: 136 words (संधि, अग्नि, रयि, गणपति, आदि, समाधि). Like गति, except in 6 cells: acc pl, ins sg, dat sg, abl sg, gen_ sg, loc sg.
    declension!("संधि", 136, "~ि", [gender: Masculine], like गति;
    acc: _, _, "~ीन्";
    ins: "~िना", _, _;
    dat: "~ये", _, _;
    abl: "~ेः", _, _;
    gen_: "~ेः", _, _;
    loc: "~ौ", _, _;
    ),
    // केतु: 129 words (सूनु, पशु, परमाणु, गुरु, अणु, ऋतु).
    declension!("केतु", 129, "~ु", [gender: Masculine];
    nom: "~ुः", "~ू", "~वः";
    acc: "~ुम्", _, "~ून्";
    ins: "~ुना", "~ुभ्याम्", "~ुभिः";
    dat: "~वे", _, "~ुभ्यः";
    abl: "~ोः", _, _;
    gen_: "~ोः", "~्वोः", "~ूनाम्";
    loc: "~ौ", _, "~ुषु";
    voc: "~ो", _, _;
    ),
    // अपसस: 104 words (मनस्, शिरस्, अयस्, पसस्, नभस्, पयस्).
    declension!("अप्सस्", 104, "~स्", [gender: Neuter];
    stem pl: "~ांसि- like साधन";
    stem ins_sg: "~स- like अप्सस्";
    nom: "~ः", "~सी", _;
    acc: "~ः", _, _;
    ins: _, "~ोभ्याम्", "~ोभिः";
    dat: _, _, "~ोभ्यः";
    loc: _, derived, "~ःसु|~स्सु";
    voc: "~ः", _, derived;
    ),
    // दातृ: 56 words (दातृ, सवितृ, नप्तृ, होतृ, उद्गातृ, धातृ).
    declension!("दातृ", 56, "~ृ", [gender: Masculine];
    stem nom_du: "~ार- like योग";
    nom: "~ा", _, "~ारः";
    acc: _, derived, "~ॄन्";
    ins: "~्रा", "~ृभ्याम्", "~ृभिः";
    dat: "~्रे", _, "~ृभ्यः";
    abl: "~ुः", _, _;
    gen_: "~ुः", "~्रोः", "~ॄणाम्";
    loc: "~रि", _, "~ृषु";
    voc: "~ः", derived, _;
    ),
    // मूरधन: 51 words (अश्मन्, ग्रावन्, श्वन्, क्लोमन्, युवन्, रक्षोहन्).
    declension!("मूर्धन्", 51, "~न्", [gender: Masculine];
    stem nom_du: "~ान- like योग";
    nom: "~ा", _, "~ानः";
    acc: _, derived, "~्नः";
    ins: "~्ना", "~भ्याम्", "~भिः";
    dat: "~्ने", _, "~भ्यः";
    abl: "~्नः", _, _;
    gen_: "~्नः", "~्नोः", "~्नाम्";
    loc: "~्नि|~नि", _, "~सु";
    voc: "~न्", derived, _;
    ),
    // सवामिन: 49 words (हस्तिन्, मन्त्रिन्, फणिन्, अन्तर्यामिन्, केशिन्, रुधिरोद्गारिन्). Like संधि, except in 6 cells: nom sg, acc du, loc du, voc sg, voc du, voc pl.
    declension!("स्वामिन्", 49, "~िन्", [gender: Masculine], like संधि;
    stem nom_du: "~िन- like योग";
    stem pl: "~िनः- like साधन";
    stem ins_sg: "~िन- like अप्सस्";
    nom: "~ी", _, _;
    acc: _, derived, _;
    loc: _, derived, _;
    voc: "~िन्", derived, derived;
    ),
    // धामन: 45 words (चर्मन्, नामन्, उदन्, अकर्मन्, ब्रह्मन्, कर्मन्). Like मूरधन, except in 5 cells: nom sg, nom du, acc sg, voc sg, voc pl.
    declension!("धामन्", 45, "~न्", [gender: Neuter], like मूरधन;
    stem pl: "~ानि- like साधन";
    nom: "~", "~्नी|~नी", _;
    acc: "~", _, _;
    voc: "~न्|~", _, derived;
    ),
    // चमू: 19 words (वधू, तनू, श्वश्रू, जुहू, निम्बू, जनू).
    declension!("चमू", 19, "~ू";
    nom: "~ूः", "~्वौ", "~्वः";
    acc: "~ूम्", _, "~ूः";
    ins: "~्वा", "~ूभ्याम्", "~ूभिः";
    dat: "~्वै", _, "~ूभ्यः";
    abl: "~्वाः", _, _;
    gen_: "~्वाः", "~्वोः", "~ूनाम्";
    loc: "~्वाम्", _, "~ूषु";
    voc: "~ु", _, _;
    ),
    // जतु: 19 words (वस्तु, आयु, मधु, अश्रु, दारु, जानु). Like केतु, except in 10 cells: nom sg, acc du, dat sg, abl sg, gen_ sg, gen_ du, ….
    declension!("जतु", 19, "~ु", like केतु;
    stem nom_du: "~ु- like जतु";
    stem pl: "~ूनि- like साधन";
    nom: "~ु", _, _;
    acc: _, derived, _;
    dat: "~ुने", _, _;
    abl: "~ुनः", _, _;
    gen_: "~ुनः", "~ुनोः", _;
    loc: "~ुनि", _, _;
    voc: "~ु|~ो", derived, derived;
    ),
    // मरुत: 18 words (मरुत्, नपात्, विद्युत्, दशत्, कृत्, हरित्).
    declension!("मरुत्", 18, "~त्";
    stem nom_sg: "~- like मरुत्";
    stem nom_du: "~त- like योग";
    stem pl: "~तः- like साधन";
    stem ins_sg: "~त- like अप्सस्";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // तनु: 17 words (आलु, हनु, लघु, धेनु, तनु, कु). Like केतु, except in 6 cells: acc pl, ins sg, dat sg, abl sg, gen_ sg, loc sg.
    declension!("तनु", 17, "~ु", like केतु;
    acc: _, _, "~ूः";
    ins: "~्वा", _, _;
    dat: "~वे|~्वै", _, _;
    abl: "~ोः|~्वाः", _, _;
    gen_: "~ोः|~्वाः", _, _;
    loc: "~ौ|~्वाम्", _, _;
    ),
    // समपद: 15 words (हृद्, पद्, विद्, शरद्, मृद्, परिषद्). Like मरुत, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("सम्पद्", 15, "~द्", like मरुत;
    stem nom_du: "~द- like योग";
    stem pl: "~दः- like साधन";
    stem ins_sg: "~द- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // युज: 13 words (असृज्, बणिज्, वणिज्, भुज्, भिषज्, उशिज्).
    declension!("युज्", 13, "~ज्";
    stem nom_sg: "~- like युज्";
    stem nom_du: "~ज- like योग";
    stem pl: "~जः- like साधन";
    stem ins_sg: "~ज- like अप्सस्";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // वनौकस: 12 words (ऊधस्, उषस्, श्रेयस्, मास्, अप्सरस्, पुंस्). Like अपसस, except in 4 cells: nom sg, acc du, voc du, voc pl.
    declension!("वनौकस्", 12, "~स्", like अपसस;
    stem nom_du: "~स- like योग";
    stem pl: "~सः- like साधन";
    nom: "~ाः", _, _;
    acc: _, derived, _;
    voc: _, derived, derived;
    ),
    // जयोतिस: 11 words (दोस्, क्रविस्, सर्पिस्, बर्हिस्, हविस्, रोचिस्).
    declension!("ज्योतिस्", 11, "~~स्";
    stem nom_sg: "~~- like ज्योतिस्";
    stem pl: "~ींष~- like साधन";
    stem ins_sg: "~~ष- like अप्सस्";
    nom: _, "~~षी", _;
    acc: "~~ः", _, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, _, derived;
    ),
    // धी: 10 words (ह्री, स्त्री, धी, श्री, भी, ली).
    declension!("धी", 10, "~ी";
    stem nom_sg: "~ी- like धी";
    stem nom_du: "~िय- like योग";
    stem pl: "~ियः- like साधन";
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
    stem nom_du: "~च- like योग";
    stem pl: "~चः- like साधन";
    stem ins_sg: "~च- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // सपृध: 8 words (प्रबुध्, स्पृध्, क्षुध्, युध्, वीरुध्, श्वाविध्). Like मरुत, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("स्पृध्", 8, "~ध्", like मरुत;
    stem nom_du: "~ध- like योग";
    stem pl: "~धः- like साधन";
    stem ins_sg: "~ध- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // मिह: 8 words (स्निह्, द्रुह्, मिह्, गुह्, संदिह्, उपानह्). Like युज, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("मिह्", 8, "~ह्", like युज;
    stem nom_du: "~ह- like योग";
    stem pl: "~हः- like साधन";
    stem ins_sg: "~ह- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // पितृभू: 7 words (भ्रू, भू, स्वपू, सू, जू, मू). Like चमू, except in 13 cells: acc du, ins sg, dat sg, dat du, abl sg, abl du, ….
    declension!("पितृभू", 7, "~ू", like चमू;
    stem nom_sg: "~ू- like धी";
    stem nom_du: "~ुव- like योग";
    stem pl: "~ुवः- like साधन";
    acc: _, derived, _;
    ins: "~ुवा", _, _;
    dat: "~ुवे", derived, _;
    abl: "~ुवः", derived, derived;
    gen_: "~ुवः", "~ुवोः", "~ुवाम्|~ूनाम्";
    loc: "~ुवि", _, _;
    voc: _, derived, derived;
    ),
    // सेवि: 7 words (वारि, अस्थि, अक्षि, इदानि, सेवि, दधि). Like सवामिन, except in 6 cells: nom sg, acc du, gen_ pl, voc sg, voc du, voc pl.
    declension!("सेवि", 7, "~ि", [gender: Neuter], like सवामिन;
    stem nom_du: "~ि- like जतु";
    stem pl: "~ीनि- like साधन";
    nom: "~ि", _, _;
    acc: _, derived, _;
    gen_: _, _, "~ीनाम्";
    voc: "~ि|~े", derived, derived;
    ),
    // आतमन: 7 words (अथर्वन्, पर्वन्, धन्वन्, अध्वन्, भुर्वन्, यज्वन्). Like मूरधन, except in 2 cells: acc pl, loc du.
    declension!("आत्मन्", 7, "~न्", like मूरधन;
    stem ins_sg: "~न- like अप्सस्";
    acc: _, _, "~नः";
    loc: _, derived, _;
    ),
    // वार: 7 words (अहर्, द्वार्, पुर्, स्वर्, वार्, गिर्).
    declension!("वार्", 7, "~र्";
    stem nom_sg: "~- like स्वर्";
    stem pl: "~रि- like साधन";
    stem ins_sg: "~र- like अप्सस्";
    nom: _, "~री", _;
    acc: "~ः", _, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, _, derived;
    ),
    // तविष: 6 words (त्विष्, विष्, प्रेष्, प्रावृष्, द्विष्, रुष्).
    declension!("त्विष्", 6, "~ष्", [gender: Feminine];
    stem nom_sg: "~- like त्विष्";
    stem nom_du: "~ष- like योग";
    stem pl: "~षः- like साधन";
    stem ins_sg: "~ष- like अप्सस्";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // मातृ: 6 words (मातृ, दुहितृ, यातृ, ननान्दृ, उसृ, विमातृ). Like दातृ, except in 4 cells: nom pl, acc du, acc pl, voc du.
    declension!("मातृ", 6, "~ृ", [gender: Feminine], like दातृ;
    stem nom_du: "~र- like योग";
    nom: _, _, "~रः";
    acc: _, derived, "~ॄः";
    voc: _, derived, _;
    ),
    // पितृ: 6 words (भ्रातृ, पितृ, देवृ, नृ, जामातृ, मातापितृ). Like मातृ, except in 1 cell: acc pl.
    declension!("पितृ", 6, "~ृ", [gender: Masculine], like मातृ;
    acc: _, _, "~ॄन्";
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
    // अरहत: 6 words (दत्, सत्, पृषत्, अर्हत्, सरत्, अर्वत्). Like मरुत, except in 5 cells: nom sg, nom pl, acc du, voc sg, voc du.
    declension!("अर्हत्", 6, "~त्", [gender: Masculine], like मरुत;
    stem nom_du: "~न्त- like योग";
    nom: "~न्", _, "~न्तः";
    acc: _, derived, _;
    voc: "~न्", derived, _;
    ),
    // चकषुस: 6 words (यजुस्, आयुस्, वपुस्, तरुस्, चक्षुस्, धनुस्).
    declension!("चक्षुस्", 6, "~ुस्";
    stem nom_sg: "~ु- like ज्योतिस्";
    stem pl: "~ूंषि- like साधन";
    stem ins_sg: "~ुष- like अप्सस्";
    nom: _, "~ुषी", _;
    acc: "~ुः", _, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, _, derived;
    ),
    // सुनौ: 5 words (नौ, ज्यौ, ग्लौ, नामनौ, सुनौ).
    declension!("सुनौ", 5, "~ौ";
    stem nom_sg: "~ौ- like धी";
    stem nom_du: "~ाव- like योग";
    stem pl: "~ावः- like साधन";
    stem ins_sg: "~ाव- like अप्सस्";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // तृ: 5 words (स्वसृ, स्तृ, तृ, पितृष्वसृ, पितुःष्वसृ). Like दातृ, except in 1 cell: acc pl.
    declension!("तृ", 5, "~ृ", [gender: Feminine], like दातृ;
    acc: _, _, "~ॄः";
    ),
    // इरावत: 5 words (हिमवत्, महत्, परस्वत्, श्रीमत्, इरावत्). Like अरहत, except in 1 cell: nom sg.
    declension!("इरावत्", 5, "~त्", [gender: Masculine], like अरहत;
    nom: "~ान्", _, _;
    ),
    // राडराजन: 4 words (राजन्, मज्जन्, महाराजन्, राड्राजन्). Like मूरधन, except in 8 cells: acc pl, ins sg, dat sg, abl sg, gen_ sg, gen_ du, ….
    declension!("राड्राजन्", 4, "~न्", [gender: Masculine], like मूरधन;
    acc: _, _, "~्ञः";
    ins: "~्ञा", _, _;
    dat: "~्ञे", _, _;
    abl: "~्ञः", _, _;
    gen_: "~्ञः", "~्ञोः", "~्ञाम्";
    loc: "~्ञि|~नि", _, _;
    ),
    // रिप: 4 words (अप्, क्षप्, कृप्, रिप्).
    declension!("रिप्", 4, "~प्", [gender: Feminine];
    stem nom_du: "~प- like योग";
    stem pl: "~पः- like साधन";
    stem ins_sg: "~प- like अप्सस्";
    nom: "~प्", _, _;
    acc: _, derived, _;
    ins: _, "~ब्भ्याम्", "~ब्भिः";
    dat: _, _, "~ब्भ्यः";
    loc: _, derived, "~प्सु";
    voc: "~प्", derived, derived;
    ),
    // सपश: 4 words (विश्, स्पश्, दिश्, व्रिश्). Like तविष, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("स्पश्", 4, "~श्", like तविष;
    stem nom_du: "~श- like योग";
    stem pl: "~शः- like साधन";
    stem ins_sg: "~श- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // जनुस: 4 words (मनुस्, जनुस्, आशिस्, इन्द्रधनुस्). Like तविष, except in 6 cells: nom sg, ins du, ins pl, dat pl, loc pl, voc sg.
    declension!("जनुस्", 4, "~स्", like तविष;
    nom: "~ः", _, _;
    ins: _, "~र्भ्याम्", "~र्भिः";
    dat: _, _, "~र्भ्यः";
    loc: _, _, "~ःषु";
    voc: "~ः", _, _;
    ),
    // गृभ: 4 words (गृभ्, क्षुभ्, शुभ्, अनुष्टुभ्). Like रिप, except in 4 cells: acc du, loc du, voc du, voc pl.
    declension!("गृभ्", 4, "~भ्", [gender: Feminine], like रिप;
    stem nom_du: "~भ- like योग";
    stem pl: "~भः- like साधन";
    stem ins_sg: "~भ- like अप्सस्";
    acc: _, derived, _;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // जगत: 3 words (जगत्, बृहत्, असत्). Like मरुत, except in 3 cells: nom du, acc sg, voc pl.
    declension!("जगत्", 3, "~त्", [gender: Neuter], like मरुत;
    stem pl: "~न्ति- like साधन";
    nom: _, "~ती", _;
    acc: "~त्", _, _;
    voc: _, _, derived;
    ),
    // अगो: 3 words (गो, अगो, कुगो).
    declension!("अगो", 3, "~ो";
    stem nom_du: "~ा- like अगो";
    nom: "~ौः", _, "~ावः";
    acc: _, derived, "~ाः";
    ins: "~वा", "~ोभ्याम्", "~ोभिः";
    dat: "~वे", _, "~ोभ्यः";
    abl: "~ोः", _, _;
    gen_: "~ोः", "~वोः", "~वाम्";
    loc: "~वि", _, "~ोषु";
    voc: "~ौः", derived, _;
    ),
    // मधुलिह: 3 words (मधुलिह्, आरुह्, प्रष्ठवाह्). Like मिह, except in 3 cells: dat du, abl du, abl pl.
    declension!("मधुलिह्", 3, "~ह्", like मिह;
    stem nom_sg: "~- like त्विष्";
    dat: _, derived, _;
    abl: _, derived, derived;
    ),
    // लकषमी: 3 words (लक्ष्मी, तन्त्री, तन्द्री). Like नाडी, except in 2 cells: nom sg, gen_ pl.
    declension!("लक्ष्मी", 3, "~ी", [gender: Feminine], like नाडी;
    nom: "~ीः|~ी", _, _;
    gen_: _, _, "~ीणाम्";
    ),
    // विराज: 3 words (विराज्, राज्, सम्राज्). Like युज, except in 3 cells: dat du, abl du, abl pl.
    declension!("विराज्", 3, "~ज्", like युज;
    stem nom_sg: "~- like त्विष्";
    dat: _, derived, _;
    abl: _, derived, derived;
    ),
    // आकरमण: 1 words (आक्रमण).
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
    // आसथान: 1 words (आस्थान).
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
    // कणठय: 1 words (कण्ठ्य). Like वनौकस, except in 5 cells: nom sg, nom pl, acc du, voc sg, voc du.
    declension!("कण्ठ्य", 1, "~", like वनौकस;
    stem nom_du: "~ांस- like योग";
    nom: "~ान्", _, "~ांसः";
    acc: _, derived, _;
    voc: "~न्", derived, _;
    ),
    // परबनध: 1 words (प्रबन्ध). Like योग.
    declension!("प्रबन्ध", 1, "प्र~", like योग;
    ),
    // असंखयेय: 1 words (असंख्येय).
    declension!("असंख्येय", 1, "~ं~";
    stem nom_sg: "~ङ्~- like साधन";
    stem nom_du: "~ङ्~- like साधन";
    stem pl: "~ङ्~ानि- like साधन";
    stem ins_sg: "~ङ्~- like योग";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // तृतीया: 1 words (तृतीया).
    declension!("तृतीया", 1, "~ृ~ा";
    stem nom_sg: "~्रि~- like कला";
    stem pl: "~्रि~ाः- like साधन";
    stem ins_sg: "~्रि~- like कला";
    nom: _, "~्रि~े", _;
    acc: "~्रि~ाम्", _, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, _, derived;
    ),
    // पराचीनावीत: 1 words (प्राचीनावीत).
    declension!("प्राचीनावीत", 1, "~ी~";
    stem nom_sg: "~ि~- like साधन";
    stem nom_du: "~ि~- like साधन";
    stem pl: "~ि~ानि- like साधन";
    stem ins_sg: "~ि~- like योग";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
    // निरऋति: 1 words (निर्ऋति).
    declension!("निर्ऋति", 1, "~्ऋ~ि";
    stem nom_sg: "~ृ~- like गति";
    stem nom_du: "~ृ~- like गति";
    stem ins_sg: "~ृ~- like गति";
    nom: _, _, "~ृ~यः";
    acc: _, derived, "~ृ~ीः";
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, _;
    ),
    // नैरऋत: 1 words (नैर्ऋत).
    declension!("नैर्ऋत", 1, "~्ऋ~";
    stem nom_sg: "~ृ~- like योग";
    stem nom_du: "~ृ~- like योग";
    stem pl: "~ृ~ा- like योग";
    stem ins_sg: "~ृ~- like योग";
    acc: _, derived, _;
    dat: _, derived, _;
    abl: _, derived, derived;
    loc: _, derived, _;
    voc: _, derived, derived;
    ),
];
