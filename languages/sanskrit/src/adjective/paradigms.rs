//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ु`, `ययु`: the stem and `ु`). A stem in two pieces (`~~`, `घटक`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A capital (`A`)
//! is a class letter: a harmony law in `laws.rs` writes it, by the
//! letter before it.

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem adjective: \"~- like धृत\"`: the slot's cells are `धृत`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom_m` (sg, du, pl)
/// `nom_f` (sg, du, pl)
/// `nom_n` (sg, du, pl)
/// `acc_m` (sg, du, pl)
/// `acc_f` (sg, du, pl)
/// `acc_n` (sg, du, pl)
/// `ins_m` (sg, du, pl)
/// `ins_f` (sg, du, pl)
/// `ins_n` (sg, du, pl)
/// `dat_m` (sg, du, pl)
/// `dat_f` (sg, du, pl)
/// `dat_n` (sg, du, pl)
/// `abl_m` (sg, du, pl)
/// `abl_f` (sg, du, pl)
/// `abl_n` (sg, du, pl)
/// `gen_m` (sg, du, pl)
/// `gen_f` (sg, du, pl)
/// `gen_n` (sg, du, pl)
/// `loc_m` (sg, du, pl)
/// `loc_f` (sg, du, pl)
/// `loc_n` (sg, du, pl)
/// `voc_m` (sg, du, pl)
/// `voc_f` (sg, du, pl)
/// `voc_n` (sg, du, pl)
/// `comparative`
/// `superlative`
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)?)?;
     $(stem adjective: $s0:tt;)?
     $(stem adjective_nom_m_du: $s1:tt;)?
     $(stem adjective_f: $s2:tt;)?
     $(nom_m: $c0:tt, $c1:tt, $c2:tt;)?
     $(nom_f: $c3:tt, $c4:tt, $c5:tt;)?
     $(nom_n: $c6:tt, $c7:tt, $c8:tt;)?
     $(acc_m: $c9:tt, $c10:tt, $c11:tt;)?
     $(acc_f: $c12:tt, $c13:tt, $c14:tt;)?
     $(acc_n: $c15:tt, $c16:tt, $c17:tt;)?
     $(ins_m: $c18:tt, $c19:tt, $c20:tt;)?
     $(ins_f: $c21:tt, $c22:tt, $c23:tt;)?
     $(ins_n: $c24:tt, $c25:tt, $c26:tt;)?
     $(dat_m: $c27:tt, $c28:tt, $c29:tt;)?
     $(dat_f: $c30:tt, $c31:tt, $c32:tt;)?
     $(dat_n: $c33:tt, $c34:tt, $c35:tt;)?
     $(abl_m: $c36:tt, $c37:tt, $c38:tt;)?
     $(abl_f: $c39:tt, $c40:tt, $c41:tt;)?
     $(abl_n: $c42:tt, $c43:tt, $c44:tt;)?
     $(gen_m: $c45:tt, $c46:tt, $c47:tt;)?
     $(gen_f: $c48:tt, $c49:tt, $c50:tt;)?
     $(gen_n: $c51:tt, $c52:tt, $c53:tt;)?
     $(loc_m: $c54:tt, $c55:tt, $c56:tt;)?
     $(loc_f: $c57:tt, $c58:tt, $c59:tt;)?
     $(loc_n: $c60:tt, $c61:tt, $c62:tt;)?
     $(voc_m: $c63:tt, $c64:tt, $c65:tt;)?
     $(voc_f: $c66:tt, $c67:tt, $c68:tt;)?
     $(voc_n: $c69:tt, $c70:tt, $c71:tt;)?
     $(comparative: $c72:tt;)?
     $(superlative: $c73:tt;)?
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
                $(flexion::cell!($c24),)? "\t",
                $(flexion::cell!($c25),)? "\t",
                $(flexion::cell!($c26),)? "\t",
                $(flexion::cell!($c27),)? "\t",
                $(flexion::cell!($c28),)? "\t",
                $(flexion::cell!($c29),)? "\t",
                $(flexion::cell!($c30),)? "\t",
                $(flexion::cell!($c31),)? "\t",
                $(flexion::cell!($c32),)? "\t",
                $(flexion::cell!($c33),)? "\t",
                $(flexion::cell!($c34),)? "\t",
                $(flexion::cell!($c35),)? "\t",
                $(flexion::cell!($c36),)? "\t",
                $(flexion::cell!($c37),)? "\t",
                $(flexion::cell!($c38),)? "\t",
                $(flexion::cell!($c39),)? "\t",
                $(flexion::cell!($c40),)? "\t",
                $(flexion::cell!($c41),)? "\t",
                $(flexion::cell!($c42),)? "\t",
                $(flexion::cell!($c43),)? "\t",
                $(flexion::cell!($c44),)? "\t",
                $(flexion::cell!($c45),)? "\t",
                $(flexion::cell!($c46),)? "\t",
                $(flexion::cell!($c47),)? "\t",
                $(flexion::cell!($c48),)? "\t",
                $(flexion::cell!($c49),)? "\t",
                $(flexion::cell!($c50),)? "\t",
                $(flexion::cell!($c51),)? "\t",
                $(flexion::cell!($c52),)? "\t",
                $(flexion::cell!($c53),)? "\t",
                $(flexion::cell!($c54),)? "\t",
                $(flexion::cell!($c55),)? "\t",
                $(flexion::cell!($c56),)? "\t",
                $(flexion::cell!($c57),)? "\t",
                $(flexion::cell!($c58),)? "\t",
                $(flexion::cell!($c59),)? "\t",
                $(flexion::cell!($c60),)? "\t",
                $(flexion::cell!($c61),)? "\t",
                $(flexion::cell!($c62),)? "\t",
                $(flexion::cell!($c63),)? "\t",
                $(flexion::cell!($c64),)? "\t",
                $(flexion::cell!($c65),)? "\t",
                $(flexion::cell!($c66),)? "\t",
                $(flexion::cell!($c67),)? "\t",
                $(flexion::cell!($c68),)? "\t",
                $(flexion::cell!($c69),)? "\t",
                $(flexion::cell!($c70),)? "\t",
                $(flexion::cell!($c71),)? "\t",
                $(flexion::cell!($c72),)? "\t",
                $(flexion::cell!($c73),)? "\t",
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

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `धृत`: 1,146 words.
    धृत,
    /// Like `मूढ`: 185 words.
    मूढ,
    /// Like `वामन`: 107 words.
    वामन,
    /// Like `हार`: 60 words.
    हार,
    /// Like `भाविन्`: 60 words.
    भाविन,
    /// Like `ययु`: 31 words.
    ययु,
    /// Like `घटक`: 30 words.
    घटक,
    /// Like `रसवत्`: 29 words.
    रसवत,
    /// Like `शुचि`: 26 words.
    शुचि,
    /// Like `हितकर`: 21 words.
    हितकर,
    /// Like `धायस्`: 19 words.
    धायस,
    /// Like `ज्यायस्`: 17 words.
    जयायस,
    /// Like `भारिन्`: 15 words.
    भारिन,
    /// Like `ऋतावन्`: 15 words.
    ऋतावन,
    /// Like `धृषु`: 14 words.
    धृषु,
    /// Like `इषिर`: 13 words.
    इषिर,
    /// Like `लीन`: 12 words.
    लीन,
    /// Like `छिद्`: 12 words.
    छिद,
    /// Like `बहुव्रीहि`: 12 words.
    बहुवरीहि,
    /// Like `लघु`: 11 words.
    लघु,
    /// Like `तरुतृ`: 8 words.
    तरुतृ,
    /// Like `पूर`: 7 words.
    पूर,
    /// Like `सर्वजित्`: 7 words.
    सरवजित,
    /// Like `असत्`: 6 words.
    असत,
    /// Like `उशिज्`: 6 words.
    उशिज,
    /// Like `पा`: 6 words.
    पा,
    /// Like `महात्मन्`: 6 words.
    महातमन,
    /// Like `जू`: 5 words.
    जू,
    /// Like `वी`: 5 words.
    वी,
    /// Like `अमनस्`: 4 words.
    अमनस,
    /// Like `स्पृश्`: 4 words.
    सपृश,
    /// Like `प्राञ्च्`: 4 words.
    पराञच,
    /// Like `एकैक`: 3 words.
    एकैक,
    /// Like `रघु`: 3 words.
    रघु,
    /// Like `लिह्`: 3 words.
    लिह,
    /// Like `रथी`: 3 words.
    रथी,
    /// Like `कृश`: 3 words.
    कृश,
    /// Like `मुच्`: 2 words.
    मुच,
    /// Like `प्रबुध्`: 1 word.
    परबुध,
    /// Like `एवंगत`: 1 word.
    एवंगत,
    /// Like `द्विष्`: 1 word.
    दविष,
    /// Like `निर्ऋति`: 1 word.
    निरऋति,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 42] = [
        Declension::धृत,
        Declension::मूढ,
        Declension::वामन,
        Declension::हार,
        Declension::भाविन,
        Declension::ययु,
        Declension::घटक,
        Declension::रसवत,
        Declension::शुचि,
        Declension::हितकर,
        Declension::धायस,
        Declension::जयायस,
        Declension::भारिन,
        Declension::ऋतावन,
        Declension::धृषु,
        Declension::इषिर,
        Declension::लीन,
        Declension::छिद,
        Declension::बहुवरीहि,
        Declension::लघु,
        Declension::तरुतृ,
        Declension::पूर,
        Declension::सरवजित,
        Declension::असत,
        Declension::उशिज,
        Declension::पा,
        Declension::महातमन,
        Declension::जू,
        Declension::वी,
        Declension::अमनस,
        Declension::सपृश,
        Declension::पराञच,
        Declension::एकैक,
        Declension::रघु,
        Declension::लिह,
        Declension::रथी,
        Declension::कृश,
        Declension::मुच,
        Declension::परबुध,
        Declension::एवंगत,
        Declension::दविष,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 42] = [
    // धृत: 1,146 words (ज, द, कमल, बुद्ध, सह, मधुर).
    declension!("धृत", 1146, "~";
    stem adjective: "~- like धृत";
    stem adjective_f: "~- like धृत";
    nom_m: _, "~ौ", "~ाः";
    nom_n: _, "~े", _;
    acc_m: "~म्", _, "~ान्";
    acc_f: _, derived, _;
    acc_n: derived, _, derived;
    ins_m: "~ेA", _, _;
    ins_n: _, derived, derived;
    dat_m: "~ाय", derived, _;
    dat_f: _, derived, _;
    dat_n: "~ाय", derived, derived;
    abl_m: "~ात्", derived, derived;
    abl_f: _, derived, _;
    abl_n: "~ात्", derived, derived;
    gen_m: "~स्य", "~योः", "~ाAाम्";
    gen_f: derived, _, _;
    gen_n: "~स्य", "~योः", _;
    loc_m: "~े", _, _;
    loc_n: "~े", _, derived;
    voc_f: _, derived, derived;
    voc_n: _, _, derived;
    comparative: "~तर";
    superlative: "~तम";
    ),
    // मूढ: 185 words (भारत, देव, गणित, विशेषण, वैज्ञानिक, लेखन). Like धृत, except in 7 cells: acc_f du, dat_f du, abl_f du, gen_f sg, voc_f du, voc_f pl, ….
    declension!("मूढ", 185, "~", like धृत;
    stem adjective_f: "~- like मूढ";
    acc_f: _, derived, _;
    dat_f: _, derived, _;
    abl_f: _, derived, _;
    gen_f: derived, _, _;
    voc_f: _, derived, derived;
    comparative: derived;
    ),
    // वामन: 107 words (जन, दूरदर्शन, दिन, कठिन, बुध्न, अर्जुन). Like धृत, except in 2 cells: comparative, superlative.
    declension!("वामन", 107, "~", like धृत;
    comparative: "~ीयस्";
    superlative: "~िष्ठ";
    ),
    // हार: 60 words (सर्प, कार, क्षौर, गौर, अक्ष, ऋक्ष). Like मूढ, except in 1 cell: superlative.
    declension!("हार", 60, "~", like मूढ;
    superlative: derived;
    ),
    // भाविन: 60 words (हस्तिन्, केशिन्, एकाकिन्, ज्ञानिन्, घातिन्, ऋणिन्).
    declension!("भाविन्", 60, "~िन्";
    nom_m: "~ी", "~िAौ", "~िAः";
    nom_f: "~िAी", "~िन्यौ", "~िन्यः";
    nom_n: "~ि", "~िAी", "~ीAि";
    acc_m: "~िAम्", _, "~िAः";
    acc_f: "~िAीम्", _, "~िAीः";
    ins_m: "~िAा", "~िभ्याम्", "~िभिः";
    ins_f: "~िन्या", "~िAीभ्याम्", _;
    dat_m: "~िAे", _, "~िभ्यः";
    dat_f: "~िन्यै", _, _;
    dat_n: "~िAे", _, _;
    abl_m: "~िAः", _, _;
    abl_f: "~िन्याः", _, "~िAीभ्यः";
    abl_n: "~िAः", _, _;
    gen_m: "~िAः", "~िAोः", "~िAाम्";
    gen_f: _, _, "~िAीनाम्";
    gen_n: "~िAः", "~िAोः", _;
    loc_m: "~िAि", _, "~िषु";
    loc_f: "~िन्याम्", "~िन्योः", "~िAीषु";
    loc_n: "~िAि", _, _;
    voc_m: "~िन्", _, _;
    voc_f: "~िAि", _, _;
    voc_n: "~ि|~िन्", _, _;
    comparative: "~ीयस्";
    superlative: "~िष्ठ";
    ),
    // ययु: 31 words (वायु, पृदाकुसानु, स्थाणु, पाण्डु, सेतु, शम्भु).
    declension!("ययु", 31, "~ु";
    nom_m: "~ुः", "~ू", "~वः";
    nom_f: "~ुः", "~ू", "~वः";
    nom_n: "~ु", "~ुAी", "~ूAि";
    acc_m: "~ुम्", _, "~ूA्";
    acc_f: "~ुम्", _, "~ूः";
    ins_m: "~ुAा", "~ुभ्याम्", "~ुभिः";
    ins_f: "~्वा", "~ुभ्याम्", _;
    dat_m: "~वे", _, "~ुभ्यः";
    dat_f: "~वे|~्वै", _, _;
    dat_n: "~ुAे|~वे", _, _;
    abl_m: "~ोः", _, _;
    abl_f: "~ोः|~्वाः", _, "~ुभ्यः";
    abl_n: "~ुAः|~ोः", _, _;
    gen_m: "~ोः", "~्वोः", "~ूAाम्";
    gen_f: _, _, "~ूAाम्";
    gen_n: "~ुAः|~ोः", "~ुAोः|~्वोः", _;
    loc_m: "~ौ", _, "~ुषु";
    loc_f: "~ौ|~्वाम्", "~्वोः", "~ुषु";
    loc_n: "~ुAि|~ौ", _, _;
    voc_m: "~ो", _, _;
    voc_f: "~ो", _, _;
    voc_n: "~ु|~ो", _, _;
    ),
    // घटक: 30 words (आवश्यक, अंशक, विदूषक, जनक, नन्दक, खानक).
    declension!("घटक", 30, "~~";
    stem adjective: "~~- like धृत";
    stem adjective_f: "~ि~- like धृत";
    nom_m: _, "~~ौ", "~~ाः";
    nom_n: _, "~~े", _;
    acc_m: "~~म्", _, "~~ान्";
    acc_f: _, derived, _;
    acc_n: derived, _, derived;
    ins_m: "~~ेA", _, _;
    ins_n: _, derived, derived;
    dat_m: "~~ाय", derived, _;
    dat_f: _, derived, _;
    dat_n: "~~ाय", derived, derived;
    abl_m: "~~ात्", derived, derived;
    abl_f: _, derived, _;
    abl_n: "~~ात्", derived, derived;
    gen_m: "~~स्य", "~~योः", "~~ाAाम्";
    gen_f: derived, _, _;
    gen_n: "~~स्य", "~~योः", _;
    loc_m: "~~े", _, _;
    loc_n: "~~े", _, derived;
    voc_f: _, derived, derived;
    voc_n: _, _, derived;
    ),
    // रसवत: 29 words (जगत्, अंशुमत्, हिमवत्, भगवत्, अन्तवत्, अनन्तवत्).
    declension!("रसवत्", 29, "~त्";
    stem adjective_f: "~त- like मूढ";
    nom_m: "~ान्", "~न्तौ", "~न्तः";
    nom_n: "~त्", "~ती", "~न्ति";
    acc_m: "~न्तम्", _, "~तः";
    acc_f: _, derived, _;
    ins_m: "~ता", "~द्भ्याम्", "~द्भिः";
    dat_m: "~ते", _, "~द्भ्यः";
    dat_f: _, derived, _;
    dat_n: "~ते", _, _;
    abl_m: "~तः", _, _;
    abl_f: _, derived, _;
    abl_n: "~तः", _, _;
    gen_m: "~तः", "~तोः", "~ताम्";
    gen_f: derived, _, _;
    gen_n: "~तः", "~तोः", _;
    loc_m: "~ति", _, "~त्सु";
    loc_n: "~ति", _, _;
    voc_m: "~न्", _, _;
    voc_f: _, derived, derived;
    voc_n: "~त्", _, _;
    comparative: "~त्तर";
    superlative: "~त्तम";
    ),
    // शुचि: 26 words (संधि, अभि, गभस्ति, पुलस्ति, वसति, रुचि). Like भाविन, except in 35 cells: nom_m sg, nom_m du, nom_m pl, nom_f sg, nom_f du, nom_f pl, ….
    declension!("शुचि", 26, "~ि", like भाविन;
    nom_m: "~िः", "~ी", "~यः";
    nom_f: "~िः", "~ी", "~यः";
    acc_m: "~िम्", _, "~ीA्";
    acc_f: "~िम्", _, "~ीः";
    ins_f: "~्या", "~िभ्याम्", _;
    dat_m: "~ये", _, _;
    dat_f: "~ये|~्यै", _, _;
    dat_n: "~िAे|~ये", _, _;
    abl_m: "~ेः", _, _;
    abl_f: "~ेः|~्याः", _, "~िभ्यः";
    abl_n: "~िAः|~ेः", _, _;
    gen_m: "~ेः", "~्योः", "~ीAाम्";
    gen_f: _, _, "~ीAाम्";
    gen_n: "~िAः|~ेः", "~िAोः|~्योः", _;
    loc_m: "~ौ", _, _;
    loc_f: "~ौ|~्याम्", "~्योः", "~िषु";
    loc_n: "~िAि|~ौ", _, _;
    voc_m: "~े", _, _;
    voc_f: "~े", _, _;
    voc_n: "~ि|~े", _, _;
    comparative: derived;
    superlative: derived;
    ),
    // हितकर: 21 words (अरित्र, अग्निहोत्र, चित्र, सिंहदंष्ट्र, दरिद्र, विचित्र).
    declension!("हितकर", 21, "~ि~~र";
    stem adjective_f: "~ि~~र- like हितकर";
    nom_m: "~ि~~रः", "~ि~~रौ", "~ि~~राः";
    nom_n: "~ि~~रम्", "~ि~~रे", "~ि~~राणि";
    acc_m: "~ि~~रम्", _, "~ि~~रान्";
    acc_f: _, derived, _;
    ins_m: "~ि~~रेण", "~ि~~राभ्याम्", "~ि~~रैः";
    dat_m: "~ि~~राय", _, "~ि~~रेभ्यः";
    dat_f: _, derived, _;
    dat_n: "~ि~~राय", _, _;
    abl_m: "~ि~~रात्", _, _;
    abl_f: _, derived, _;
    abl_n: "~ि~~रात्", _, _;
    gen_m: "~ि~~रस्य", "~ि~~रयोः", "~ि~~राणाम्";
    gen_f: derived, _, _;
    gen_n: "~ि~~रस्य", "~ि~~रयोः", _;
    loc_m: "~ि~~रे", _, "~ि~~रेषु";
    loc_n: "~ि~~रे", _, _;
    voc_m: "~ि~~र", _, _;
    voc_f: _, derived, derived;
    voc_n: "~ि~~र", _, _;
    comparative: "~े~ीयस~";
    superlative: "~े~िष~ठ";
    ),
    // धायस: 19 words (स्वपस्, सुश्रवस्, वीतिराधस्, वपुस्, तवस्, दुर्मनस्).
    declension!("धायस्", 19, "~स्";
    nom_m: "~ाः", "~सौ", "~सः";
    nom_f: "~ाः", "~सौ", "~सः";
    nom_n: "~ः", "~सी", "~ांसि";
    acc_m: "~सम्", _, "~सः";
    acc_f: "~सम्", _, "~सः";
    ins_m: "~सा", "~ोभ्याम्", "~ोभिः";
    ins_f: "~सा", "~ोभ्याम्", _;
    dat_m: "~से", _, "~ोभ्यः";
    dat_f: "~से", _, _;
    dat_n: "~से", _, _;
    abl_m: "~सः", _, _;
    abl_f: "~सः", _, "~ोभ्यः";
    abl_n: "~सः", _, _;
    gen_m: "~सः", "~सोः", "~साम्";
    gen_f: _, _, "~साम्";
    gen_n: "~सः", "~सोः", _;
    loc_m: "~सि", _, "~ःसु|~स्सु";
    loc_f: "~सि", "~सोः", "~ःसु|~स्सु";
    loc_n: "~सि", _, _;
    voc_m: "~ः", _, _;
    voc_f: "~ः", _, _;
    voc_n: "~ः", _, _;
    comparative: "~ीयस्";
    superlative: "~स्तम";
    ),
    // जयायस: 17 words (श्रेयस्, वस्यस्, नेदीयस्, मलीयस्, ज्यायस्, ओजीयस्). Like धायस, except in 13 cells: nom_m sg, nom_m du, nom_m pl, acc_m sg, acc_f du, dat_f du, ….
    declension!("ज्यायस्", 17, "~स्", like धायस;
    stem adjective_f: "~स- like मूढ";
    nom_m: "~ान्", "~ांसौ", "~ांसः";
    acc_m: "~ांसम्", _, _;
    acc_f: _, derived, _;
    dat_f: _, derived, _;
    abl_f: _, derived, _;
    gen_f: derived, _, _;
    voc_m: "~न्", _, _;
    voc_f: _, derived, derived;
    comparative: derived;
    superlative: derived;
    ),
    // भारिन: 15 words (मन्त्रिन्, अवत्रापिन्, अहंकारिन्, रङ्गिन्, फिरङ्गिन्, करिन्). Like भाविन, except in 9 cells: nom_f du, nom_f pl, ins_f sg, dat_f sg, abl_f sg, loc_f sg, ….
    declension!("भारिन्", 15, "~िन्", like भाविन;
    nom_f: _, "~िण्यौ", "~िण्यः";
    ins_f: "~िण्या", _, _;
    dat_f: "~िण्यै", _, _;
    abl_f: "~िण्याः", _, _;
    loc_f: "~िण्याम्", "~िण्योः", _;
    comparative: derived;
    superlative: derived;
    ),
    // ऋतावन: 15 words (वृत्रहन्, ऋतावन्, रक्षोहन्, हन्, यावन्, यातयामन्).
    declension!("ऋतावन्", 15, "~न्";
    stem adjective_f: "~र- like मूढ";
    nom_m: "~ा", "~ाAौ", "~ाAः";
    nom_n: "~", "~्नी|~नी", "~ाAि";
    acc_m: "~ाAम्", _, "~्नः";
    acc_f: _, derived, _;
    ins_m: "~्ना", "~भ्याम्", "~भिः";
    dat_m: "~्Aे", _, "~भ्यः";
    dat_f: _, derived, _;
    dat_n: "~्ने", _, _;
    abl_m: "~्Aः", _, _;
    abl_f: _, derived, _;
    abl_n: "~्नः", _, _;
    gen_m: "~्Aः", "~्नोः", "~्नाम्";
    gen_f: derived, _, _;
    gen_n: "~्नः", "~्नोः", _;
    loc_m: "~्नि|~नि", _, "~सु";
    loc_n: "~्नि|~नि", _, _;
    voc_m: "~न्", _, _;
    voc_f: _, derived, derived;
    voc_n: "~न्|~", _, _;
    ),
    // धृषु: 14 words (दारु, तरु, पुरु, दीर्घायु, धृषु, रिपु). Like ययु, except in 1 cell: acc_m pl.
    declension!("धृषु", 14, "~ु", like ययु;
    acc_m: _, _, "~ून्";
    ),
    // इषिर: 13 words (शिशिर, अजिर, रुधिर, स्थिर, बधिर, मेधिर).
    declension!("इषिर", 13, "~िर";
    stem adjective: "~िर- like धृत";
    stem adjective_f: "~िर- like धृत";
    nom_m: _, "~िरौ", "~िराः";
    nom_n: _, "~िरे", _;
    acc_m: "~िरम्", _, "~िरान्";
    acc_f: _, derived, _;
    acc_n: derived, _, derived;
    ins_m: "~िरेA", _, _;
    ins_n: _, derived, derived;
    dat_m: "~िराय", derived, _;
    dat_f: _, derived, _;
    dat_n: "~िराय", derived, derived;
    abl_m: "~िरात्", derived, derived;
    abl_f: _, derived, _;
    abl_n: "~िरात्", derived, derived;
    gen_m: "~िरस्य", "~िरयोः", "~िराAाम्";
    gen_f: derived, _, _;
    gen_n: "~िरस्य", "~िरयोः", _;
    loc_m: "~िरे", _, _;
    loc_n: "~िरे", _, derived;
    voc_f: _, derived, derived;
    voc_n: _, _, derived;
    comparative: "~ेयस्";
    superlative: "~ेष्ठ";
    ),
    // लीन: 12 words (दीन, कनीन, प्राचीन, नवीन, हीन, कालीन).
    declension!("लीन", 12, "~ीन";
    stem adjective: "~ीन- like धृत";
    stem adjective_f: "~ीन- like धृत";
    nom_m: _, "~ीनौ", "~ीनाः";
    nom_n: _, "~ीने", _;
    acc_m: "~ीनम्", _, "~ीनान्";
    acc_f: _, derived, _;
    acc_n: derived, _, derived;
    ins_m: "~ीनेA", _, _;
    ins_n: _, derived, derived;
    dat_m: "~ीनाय", derived, _;
    dat_f: _, derived, _;
    dat_n: "~ीनाय", derived, derived;
    abl_m: "~ीनात्", derived, derived;
    abl_f: _, derived, _;
    abl_n: "~ीनात्", derived, derived;
    gen_m: "~ीनस्य", "~ीनयोः", "~ीनाAाम्";
    gen_f: derived, _, _;
    gen_n: "~ीनस्य", "~ीनयोः", _;
    loc_m: "~ीने", _, _;
    loc_n: "~ीने", _, derived;
    voc_f: _, derived, derived;
    voc_n: _, _, derived;
    comparative: "~ीयस्";
    superlative: "~िष्ठ";
    ),
    // छिद: 12 words (उपस्थसद्, पुरुषाद्, यातुविद्, सद्, विद्, छिद्). Like रसवत, except in 35 cells: nom_m sg, nom_m du, nom_m pl, nom_f sg, nom_f du, nom_f pl, ….
    declension!("छिद्", 12, "~द्", like रसवत;
    nom_m: "~त्", "~दौ", "~दः";
    nom_f: "~त्", "~दौ", "~दः";
    nom_n: _, "~दी", "~न्दि";
    acc_m: "~दम्", _, "~दः";
    acc_f: "~दम्", _, "~दः";
    ins_m: "~दा", _, _;
    ins_f: "~दा", "~द्भ्याम्", _;
    dat_m: "~दे", _, _;
    dat_f: "~दे", _, _;
    dat_n: "~दे", _, _;
    abl_m: "~दः", _, _;
    abl_f: "~दः", _, "~द्भ्यः";
    abl_n: "~दः", _, _;
    gen_m: "~दः", "~दोः", "~दाम्";
    gen_f: _, _, "~दाम्";
    gen_n: "~दः", "~दोः", _;
    loc_m: "~दि", _, _;
    loc_f: "~दि", "~दोः", "~त्सु";
    loc_n: "~दि", _, _;
    voc_m: "~त्", _, _;
    voc_f: "~त्", _, _;
    ),
    // बहुवरीहि: 12 words (ब्राह्मि, कवि, हरि, बहुव्रीहि, अरि, वष्टि). Like शुचि, except in 1 cell: acc_m pl.
    declension!("बहुव्रीहि", 12, "~ि", like शुचि;
    acc_m: _, _, "~ीन्";
    ),
    // लघु: 11 words (अणु, बहु, लघु, अंहु, आशु, वसु). Like ययु, except in 8 cells: acc_f du, dat_f du, abl_f du, gen_f sg, voc_f du, voc_f pl, ….
    declension!("लघु", 11, "~ु", like ययु;
    stem adjective_f: "~्व- like मूढ";
    acc_f: _, derived, _;
    dat_f: _, derived, _;
    abl_f: _, derived, _;
    gen_f: derived, _, _;
    voc_f: _, derived, derived;
    comparative: "~ीयस्";
    superlative: "~िष्ठ";
    ),
    // तरुतृ: 8 words (यातृ, नेतृ, तरुतृ, गन्तृ, यन्तृ, पक्तृ).
    declension!("तरुतृ", 8, "~ृ";
    stem adjective_f: "~्र- like मूढ";
    nom_m: "~ा", "~ारौ", "~ारः";
    nom_n: "~ृ", "~ृAी", "~ॄAि";
    acc_m: "~ारम्", _, "~ॄन्";
    acc_f: _, derived, _;
    ins_m: "~्रा", "~ृभ्याम्", "~ृभिः";
    ins_n: "~ृAा|~्रा", _, _;
    dat_m: "~्रे", _, "~ृभ्यः";
    dat_f: _, derived, _;
    dat_n: "~ृAे|~्रे", _, _;
    abl_m: "~ुः", _, _;
    abl_f: _, derived, _;
    abl_n: "~ृAः|~ुः", _, _;
    gen_m: "~ुः", "~्रोः", "~ॄAाम्";
    gen_f: derived, _, _;
    gen_n: "~ृAः|~ुः", "~ृAोः|~्रोः", _;
    loc_m: "~रि", _, "~ृषु";
    loc_n: "~ृAि|~रि", _, _;
    voc_m: "~ः", _, _;
    voc_f: _, derived, derived;
    voc_n: "~ृ|~ः", _, _;
    ),
    // पूर: 7 words (दूर, अक्रूर, पूर, क्रूर, मूर, शूर).
    declension!("पूर", 7, "~ूर";
    stem adjective: "~ूर- like धृत";
    stem adjective_f: "~ूर- like धृत";
    nom_m: _, "~ूरौ", "~ूराः";
    nom_n: _, "~ूरे", _;
    acc_m: "~ूरम्", _, "~ूरान्";
    acc_f: _, derived, _;
    acc_n: derived, _, derived;
    ins_m: "~ूरेA", _, _;
    ins_n: _, derived, derived;
    dat_m: "~ूराय", derived, _;
    dat_f: _, derived, _;
    dat_n: "~ूराय", derived, derived;
    abl_m: "~ूरात्", derived, derived;
    abl_f: _, derived, _;
    abl_n: "~ूरात्", derived, derived;
    gen_m: "~ूरस्य", "~ूरयोः", "~ूराAाम्";
    gen_f: derived, _, _;
    gen_n: "~ूरस्य", "~ूरयोः", _;
    loc_m: "~ूरे", _, _;
    loc_n: "~ूरे", _, derived;
    voc_f: _, derived, derived;
    voc_n: _, _, derived;
    comparative: "~वीयस्";
    superlative: "~विष्ठ";
    ),
    // सरवजित: 7 words (विद्युत्, दशत्, हरित्, सर्वजित्, च्युत्, श्चुत्). Like रसवत, except in 28 cells: nom_m sg, nom_f sg, nom_f du, nom_f pl, acc_m du, acc_f sg, ….
    declension!("सर्वजित्", 7, "~त्", like रसवत;
    stem adjective_nom_m_du: "~त- like भारिन्";
    nom_m: "~त्", _, _;
    nom_f: "~त्", "~तौ", "~तः";
    acc_m: _, derived, _;
    acc_f: "~तम्", _, "~तः";
    acc_n: _, derived, _;
    ins_f: "~ता", "~द्भ्याम्", _;
    ins_n: derived, _, _;
    dat_f: "~ते", _, _;
    abl_f: "~तः", _, "~द्भ्यः";
    gen_f: _, _, "~ताम्";
    gen_n: _, _, derived;
    loc_m: _, derived, _;
    loc_f: "~ति", "~तोः", "~त्सु";
    loc_n: _, derived, _;
    voc_m: "~त्", derived, derived;
    voc_f: "~त्", _, _;
    voc_n: _, derived, _;
    comparative: derived;
    superlative: derived;
    ),
    // असत: 6 words (बृहत्, पृषत्, अर्हत्, असत्, ऋहत्, अजानत्). Like रसवत, except in 3 cells: nom_m sg, comparative, superlative.
    declension!("असत्", 6, "~त्", like रसवत;
    nom_m: "~न्", _, _;
    comparative: derived;
    superlative: derived;
    ),
    // उशिज: 6 words (विराज्, भुज्, उशिज्, त्यज्, रुज्, सयुज्).
    declension!("उशिज्", 6, "~ज्";
    stem adjective_nom_m_du: "~ज- like भारिन्";
    nom_m: "~क्", _, _;
    nom_f: "~क्", "~जौ", "~जः";
    nom_n: "~क्", _, "~ञ्जि";
    acc_m: _, derived, _;
    acc_f: "~जम्", _, "~जः";
    acc_n: _, derived, _;
    ins_m: _, "~ग्भ्याम्", "~ग्भिः";
    ins_f: "~जा", "~ग्भ्याम्", _;
    ins_n: derived, _, _;
    dat_m: _, _, "~ग्भ्यः";
    dat_f: "~जे", _, _;
    abl_f: "~जः", _, "~ग्भ्यः";
    gen_f: _, _, "~जाम्";
    gen_n: _, _, derived;
    loc_m: _, derived, "~क्षु";
    loc_f: "~जि", "~जोः", "~क्षु";
    loc_n: _, derived, _;
    voc_m: "~क्", derived, derived;
    voc_f: "~क्", _, _;
    voc_n: "~क्", derived, _;
    ),
    // पा: 6 words (सा, वर्चोदा, वर्चोधा, पा, रथेष्ठा, विश्वपा). Like धृत, except in 20 cells: nom_m sg, acc_m sg, acc_m pl, ins_m sg, ins_m pl, ins_n sg, ….
    declension!("पा", 6, "~ा", like धृत;
    nom_m: "~ाः", _, _;
    acc_m: "~ाम्", _, "~ः";
    ins_m: "~ा", _, "~ाभिः";
    ins_n: "~ेA", _, "~ैः";
    dat_m: "~े", _, "~ाभ्यः";
    dat_n: _, _, "~ेभ्यः";
    abl_m: "~ः", _, _;
    abl_n: _, _, "~ेभ्यः";
    gen_m: "~ः", "~ोः", _;
    loc_m: "~ि", _, "~ासु";
    loc_n: _, _, "~ेषु";
    voc_m: "~ाः", _, _;
    comparative: derived;
    superlative: derived;
    ),
    // महातमन: 6 words (प्रज्ञात्मन्, शर्मन्, महात्मन्, भस्मन्, युग्मन्, अकृतात्मन्). Like ऋतावन, except in 29 cells: nom_f sg, nom_f du, nom_f pl, nom_n du, acc_m pl, acc_f sg, ….
    declension!("महात्मन्", 6, "~न्", like ऋतावन;
    nom_f: "~ा", "~ाAौ", "~ाAः";
    nom_n: _, "~Aी", _;
    acc_m: _, _, "~Aः";
    acc_f: "~ाAम्", _, "~Aः";
    ins_m: "~Aा", _, _;
    ins_f: "~Aा", "~भ्याम्", _;
    dat_m: "~Aे", _, _;
    dat_f: "~Aे", _, _;
    dat_n: "~Aे", _, _;
    abl_m: "~Aः", _, _;
    abl_f: "~Aः", _, "~भ्यः";
    abl_n: "~Aः", _, _;
    gen_m: "~Aः", "~Aोः", "~Aाम्";
    gen_f: _, _, "~Aाम्";
    gen_n: "~Aः", "~Aोः", _;
    loc_m: "~Aि", _, _;
    loc_f: "~Aि", "~Aोः", "~सु";
    loc_n: "~Aि", _, _;
    voc_f: "~न्", _, _;
    ),
    // जू: 5 words (असितभ्रू, सू, जू, प्रभू, सर्वतनू).
    declension!("जू", 5, "~ू";
    nom_m: "~ूः", "~ुवौ", "~ुवः";
    nom_f: "~ूः", "~ुवौ", "~ुवः";
    nom_n: "~ु", "~ुAी", "~ूAि";
    acc_m: "~ुवम्", _, "~ुवः";
    acc_f: "~ुवम्", _, "~ुवः";
    ins_m: "~ुवा", "~ूभ्याम्", "~ूभिः";
    ins_f: "~ुवा", "~ूभ्याम्", _;
    ins_n: "~ुAा", "~ुभ्याम्", "~ुभिः";
    dat_m: "~ुवे", _, "~ूभ्यः";
    dat_f: "~ुवे", _, _;
    dat_n: "~ुAे|~वे", "~ुभ्याम्", "~ुभ्यः";
    abl_m: "~ुवः", _, _;
    abl_f: "~ुवः", _, "~ूभ्यः";
    abl_n: "~ुAः|~ोः", "~ुभ्याम्", "~ुभ्यः";
    gen_m: "~ुवः", "~ुवोः", "~ुवाम्|~ूनाम्";
    gen_f: _, _, "~ुवाम्|~ूनाम्";
    gen_n: "~ुAः|~ोः", "~ुAोः|~्वोः", "~ूAाम्";
    loc_m: "~ुवि", _, "~ूषु";
    loc_f: "~ुवि", "~ुवोः", "~ूषु";
    loc_n: "~ुAि|~ौ", _, "~ुषु";
    voc_m: "~ूः", _, _;
    voc_f: "~ूः", _, _;
    voc_n: "~ु|~ो", _, _;
    ),
    // वी: 5 words (श्री, प्री, वी, शी, दुर्धी).
    declension!("वी", 5, "~ी";
    nom_m: "~ीः", "~ियौ", "~ियः";
    nom_f: "~ीः", "~ियौ", "~ियः";
    nom_n: "~ि", "~िAी", "~ीAि";
    acc_m: "~ियम्", _, "~ियः";
    acc_f: "~ियम्", _, "~ियः";
    ins_m: "~िया", "~ीभ्याम्", "~ीभिः";
    ins_f: "~िया", "~ीभ्याम्", _;
    ins_n: "~िAा", "~िभ्याम्", "~िभिः";
    dat_m: "~िये", _, "~ीभ्यः";
    dat_f: "~िये", _, _;
    dat_n: "~िAे|~ये", "~िभ्याम्", "~िभ्यः";
    abl_m: "~ियः", _, _;
    abl_f: "~ियः", _, "~ीभ्यः";
    abl_n: "~िAः|~ेः", "~िभ्याम्", "~िभ्यः";
    gen_m: "~ियः", "~ियोः", "~ियाम्|~ीनाम्";
    gen_f: _, _, "~ियाम्|~ीनाम्";
    gen_n: "~िAः|~ेः", "~िAोः|~्योः", "~ीAाम्";
    loc_m: "~ियि", _, "~ीषु";
    loc_f: "~ियि", "~ियोः", "~ीषु";
    loc_n: "~िAि|~ौ", _, "~िषु";
    voc_m: "~ीः", _, _;
    voc_f: "~ीः", _, _;
    voc_n: "~ि|~े", _, _;
    ),
    // अमनस: 4 words (अमनस्, क्लान्तमनस्, रंहस्, तरस्). Like जयायस, except in 11 cells: nom_m sg, acc_m du, acc_n du, ins_n sg, gen_n pl, loc_m du, ….
    declension!("अमनस्", 4, "~स्", like जयायस;
    stem adjective_nom_m_du: "~स- like भारिन्";
    nom_m: "~ाः", _, _;
    acc_m: _, derived, _;
    acc_n: _, derived, _;
    ins_n: derived, _, _;
    gen_n: _, _, derived;
    loc_m: _, derived, _;
    loc_n: _, derived, _;
    voc_m: "~ः", derived, derived;
    voc_n: _, derived, _;
    ),
    // सपृश: 4 words (सदृश्, स्पृश्, हृदिस्पृश्, ईदृश्). Like उशिज, except in 20 cells: nom_f du, nom_f pl, nom_n pl, acc_m du, acc_f sg, acc_f pl, ….
    declension!("स्पृश्", 4, "~श्", like उशिज;
    stem adjective_nom_m_du: "~श- like भारिन्";
    nom_f: _, "~शौ", "~शः";
    nom_n: _, _, "~ंशि";
    acc_m: _, derived, _;
    acc_f: "~शम्", _, "~शः";
    acc_n: _, derived, _;
    ins_f: "~शा", _, _;
    ins_n: derived, _, _;
    dat_f: "~शे", _, _;
    abl_f: "~शः", _, _;
    gen_f: _, _, "~शाम्";
    gen_n: _, _, derived;
    loc_m: _, derived, _;
    loc_f: "~शि", "~शोः", _;
    loc_n: _, derived, _;
    voc_m: _, derived, derived;
    voc_n: _, derived, _;
    ),
    // पराञच: 4 words (प्राञ्च्, अवाञ्च्, न्यञ्च्, उदञ्च्). Like उशिज, except in 35 cells: nom_m sg, nom_m du, nom_m pl, nom_f sg, nom_f du, nom_f pl, ….
    declension!("प्राञ्च्", 4, "~ञ्च्", like उशिज;
    nom_m: "~ङ्", "~ञ्चौ", "~ञ्चः";
    nom_f: "~ची", "~च्यौ", "~च्यः";
    nom_n: _, "~ची", "~ञ्चि";
    acc_m: "~ञ्चम्", _, "~चः";
    acc_f: "~चीम्", _, "~चीः";
    ins_m: "~चा", _, _;
    ins_f: "~च्या", "~चीभ्याम्", _;
    dat_m: "~चे", _, _;
    dat_f: "~च्यै", _, _;
    dat_n: "~चे", _, _;
    abl_m: "~चः", _, _;
    abl_f: "~च्याः", _, "~चीभ्यः";
    abl_n: "~चः", _, _;
    gen_m: "~चः", "~चोः", "~चाम्";
    gen_f: _, _, "~चीनाम्";
    gen_n: "~चः", "~चोः", _;
    loc_m: "~चि", _, _;
    loc_f: "~च्याम्", "~च्योः", "~चीषु";
    loc_n: "~चि", _, _;
    voc_m: "~ङ्", _, _;
    voc_f: "~चि", _, _;
    ),
    // एकैक: 3 words (विश्व, इतर, एकैक). Like धृत, except in 14 cells: nom_m pl, dat_m sg, dat_f sg, dat_n sg, abl_m sg, abl_f sg, ….
    declension!("एकैक", 3, "~", like धृत;
    nom_m: _, _, "~े";
    dat_m: "~स्मै", _, _;
    dat_f: "~स्यै", _, _;
    dat_n: "~स्मै", _, _;
    abl_m: "~स्मात्", _, _;
    abl_f: "~स्याः", _, _;
    abl_n: "~स्मात्", _, _;
    gen_m: _, _, "~ेषाम्";
    gen_f: _, _, "~ासाम्";
    loc_m: "~स्मिन्", _, _;
    loc_f: "~स्याम्", _, _;
    loc_n: "~स्मिन्", _, _;
    comparative: derived;
    superlative: derived;
    ),
    // रघु: 3 words (अगुरु, प्रभु, रघु). Like लघु, except in 1 cell: acc_m pl.
    declension!("रघु", 3, "~ु", like लघु;
    acc_m: _, _, "~ून्";
    ),
    // लिह: 3 words (स्निह्, दुह्, लिह्).
    declension!("लिह्", 3, "~ह्";
    stem adjective_nom_m_du: "~ह- like भारिन्";
    nom_m: "~ट्", _, _;
    nom_f: "~ट्", "~हौ", "~हः";
    nom_n: "~ट्", _, "~ंहि";
    acc_m: _, derived, _;
    acc_f: "~हम्", _, "~हः";
    acc_n: _, derived, _;
    ins_m: _, "~ड्भ्याम्", "~ड्भिः";
    ins_f: "~हा", "~ड्भ्याम्", _;
    ins_n: derived, _, _;
    dat_m: _, _, "~ड्भ्यः";
    dat_f: "~हे", _, _;
    abl_f: "~हः", _, "~ड्भ्यः";
    gen_f: _, _, "~हाम्";
    gen_n: _, _, derived;
    loc_m: _, derived, "~ट्षु";
    loc_f: "~हि", "~होः", "~ट्षु";
    loc_n: _, derived, _;
    voc_m: "~ट्", derived, derived;
    voc_f: "~ट्", _, _;
    voc_n: "~ट्", derived, _;
    ),
    // रथी: 3 words (वीतभी, रथी, अकृशलक्ष्मी). Like वी, except in 20 cells: nom_m sg, nom_m du, nom_m pl, acc_m sg, acc_m pl, acc_f du, ….
    declension!("रथी", 3, "~ी", like वी;
    stem adjective_f: "~- like मूढ";
    nom_m: "~ी", "~्यौ", "~्यः";
    acc_m: "~ीम्", _, "~ीः";
    acc_f: _, derived, _;
    ins_m: "~्या", _, _;
    dat_m: "~्यै", _, _;
    dat_f: _, derived, _;
    abl_m: "~्याः", _, _;
    abl_f: _, derived, _;
    gen_m: "~्याः", "~्योः", "~ीAाम्";
    gen_f: derived, _, _;
    gen_n: _, _, derived;
    loc_m: "~्याम्", _, _;
    voc_m: "~ि", _, _;
    voc_f: _, derived, derived;
    ),
    // कृश: 3 words (कृश, भृश, वृक्षकेश).
    declension!("कृश", 3, "~ृ~";
    stem adjective: "~ृ~- like कृश";
    stem adjective_f: "~ृ~- like कृश";
    nom_m: _, "~ृ~ौ", "~ृ~ाः";
    nom_n: _, "~ृ~े", _;
    acc_m: "~ृ~म्", _, "~ृ~ान्";
    acc_f: _, derived, _;
    acc_n: derived, _, derived;
    ins_m: "~ृ~ेन", _, _;
    ins_n: _, derived, derived;
    dat_m: "~ृ~ाय", derived, _;
    dat_f: _, derived, _;
    dat_n: "~ृ~ाय", derived, derived;
    abl_m: "~ृ~ात्", derived, derived;
    abl_f: _, derived, _;
    abl_n: "~ृ~ात्", derived, derived;
    gen_m: "~ृ~स्य", "~ृ~योः", "~ृ~ानाम्";
    gen_f: derived, _, _;
    gen_n: "~ृ~स्य", "~ृ~योः", _;
    loc_m: "~ृ~े", _, _;
    loc_n: "~ृ~े", _, derived;
    voc_f: _, derived, derived;
    voc_n: _, _, derived;
    comparative: "~्र~ीयस्";
    superlative: "~्र~िष्ठ";
    ),
    // मुच: 2 words (अर्च्, मुच्). Like पराञच, except in 26 cells: nom_m sg, nom_f sg, nom_f du, nom_f pl, acc_m du, acc_f sg, ….
    declension!("मुच्", 2, "~च्", like पराञच;
    stem adjective_nom_m_du: "~च- like भारिन्";
    nom_m: "~क्", _, _;
    nom_f: "~क्", "~चौ", "~चः";
    acc_m: _, derived, _;
    acc_f: "~चम्", _, "~चः";
    acc_n: _, derived, _;
    ins_f: "~चा", "~ग्भ्याम्", _;
    ins_n: derived, _, _;
    dat_f: "~चे", _, _;
    abl_f: "~चः", _, "~ग्भ्यः";
    gen_f: _, _, "~चाम्";
    gen_n: _, _, derived;
    loc_m: _, derived, _;
    loc_f: "~चि", "~चोः", "~क्षु";
    loc_n: _, derived, _;
    voc_m: "~क्", derived, derived;
    voc_f: "~क्", _, _;
    voc_n: _, derived, _;
    ),
    // परबुध: 1 word (प्रबुध्).
    declension!("प्रबुध्", 1, "~ब~ध्";
    stem adjective_nom_m_du: "~ब~ध- like भारिन्";
    nom_m: "~भ~त्", _, _;
    nom_f: "~भ~त्", "~ब~धौ", "~ब~धः";
    nom_n: "~भ~त्", _, "~ब~न्धि";
    acc_m: _, derived, _;
    acc_f: "~ब~धम्", _, "~ब~धः";
    acc_n: _, derived, _;
    ins_m: _, "~भ~द्भ्याम्", "~भ~द्भिः";
    ins_f: "~ब~धा", "~भ~द्भ्याम्", _;
    ins_n: derived, _, _;
    dat_m: _, _, "~भ~द्भ्यः";
    dat_f: "~ब~धे", _, _;
    abl_f: "~ब~धः", _, "~भ~द्भ्यः";
    gen_f: _, _, "~ब~धाम्";
    gen_n: _, _, derived;
    loc_m: _, derived, "~भ~त्सु";
    loc_f: "~ब~धि", "~ब~धोः", "~भ~त्सु";
    loc_n: _, derived, _;
    voc_m: "~भ~त्", derived, derived;
    voc_f: "~भ~त्", _, _;
    voc_n: "~भ~त्", derived, _;
    ),
    // एवंगत: 1 word (एवंगत).
    declension!("एवंगत", 1, "~ं~";
    stem adjective: "~ङ्~- like कृश";
    stem adjective_nom_m_du: "~ङ्~- like एवंगत";
    stem adjective_f: "~ङ्~- like कृश";
    acc_m: _, derived, _;
    acc_f: _, derived, _;
    acc_n: derived, derived, derived;
    ins_n: derived, derived, derived;
    dat_m: _, derived, _;
    dat_f: _, derived, _;
    dat_n: _, derived, derived;
    abl_m: _, derived, derived;
    abl_f: _, derived, _;
    abl_n: _, derived, derived;
    gen_f: derived, _, _;
    gen_n: _, _, derived;
    loc_m: _, derived, _;
    loc_n: _, derived, derived;
    voc_m: _, derived, derived;
    voc_f: _, derived, derived;
    voc_n: _, derived, derived;
    ),
    // दविष: 1 word (द्विष्). Like लिह, except in 20 cells: nom_f du, nom_f pl, nom_n pl, acc_m du, acc_f sg, acc_f pl, ….
    declension!("द्विष्", 1, "~ष्", like लिह;
    stem adjective_nom_m_du: "~ष- like भारिन्";
    nom_f: _, "~षौ", "~षः";
    nom_n: _, _, "~ंषि";
    acc_m: _, derived, _;
    acc_f: "~षम्", _, "~षः";
    acc_n: _, derived, _;
    ins_f: "~षा", _, _;
    ins_n: derived, _, _;
    dat_f: "~षे", _, _;
    abl_f: "~षः", _, _;
    gen_f: _, _, "~षाम्";
    gen_n: _, _, derived;
    loc_m: _, derived, _;
    loc_f: "~षि", "~षोः", _;
    loc_n: _, derived, _;
    voc_m: _, derived, derived;
    voc_n: _, derived, _;
    ),
    // निरऋति: 1 word (निर्ऋति).
    declension!("निर्ऋति", 1, "~्ऋ~ि";
    nom_m: "~ृ~िः", "~ृ~ी", "~ृ~यः";
    nom_f: "~ृ~िः", "~ृ~ी", "~ृ~यः";
    nom_n: "~ृ~ि", "~ृ~िनी", "~ृ~ीनि";
    acc_m: "~ृ~िम्", _, "~ृ~ीन्";
    acc_f: "~ृ~िम्", _, "~ृ~ीः";
    ins_m: "~ृ~िना", "~ृ~िभ्याम्", "~ृ~िभिः";
    ins_f: "~ृ~्या", "~ृ~िभ्याम्", _;
    dat_m: "~ृ~ये", _, "~ृ~िभ्यः";
    dat_f: "~ृ~ये|~ृ~्यै", _, _;
    dat_n: "~ृ~िने|~ृ~ये", _, _;
    abl_m: "~ृ~ेः", _, _;
    abl_f: "~ृ~ेः|~ृ~्याः", _, "~ृ~िभ्यः";
    abl_n: "~ृ~िनः|~ृ~ेः", _, _;
    gen_m: "~ृ~ेः", "~ृ~्योः", "~ृ~ीनाम्";
    gen_f: _, _, "~ृ~ीनाम्";
    gen_n: "~ृ~िनः|~ृ~ेः", "~ृ~िनोः|~ृ~्योः", _;
    loc_m: "~ृ~ौ", _, "~ृ~िषु";
    loc_f: "~ृ~ौ|~ृ~्याम्", "~ृ~्योः", "~ृ~िषु";
    loc_n: "~ृ~िनि|~ृ~ौ", _, _;
    voc_m: "~ृ~े", _, _;
    voc_f: "~ृ~े", _, _;
    voc_n: "~ृ~ि|~ृ~े", _, _;
    ),
];
