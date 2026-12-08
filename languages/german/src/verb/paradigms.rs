//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~en`, `machen`: the stem and `en`). A stem in two pieces (`~e~n`, `nudeln`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `%`
//! is the first letter of the stem piece after it (reduplication: `~~e|~%~e|~%~`, of
//! `nudeln`), as the copy laws in `laws.rs` change it.

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem sg: \"~- like machen\"`: the slot's cells are `machen`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the conjugation's it is
/// like, or, in a conjugation like no other, derived):
/// `pres_1` (sg, pl)
/// `pres_2` (sg, pl)
/// `pres_3` (sg, pl)
/// `pret_1` (sg, pl)
/// `pret_2` (sg, pl)
/// `pret_3` (sg, pl)
/// `subj1_1` (sg, pl)
/// `subj1_2` (sg, pl)
/// `subj1_3` (sg, pl)
/// `subj2_1` (sg, pl)
/// `subj2_2` (sg, pl)
/// `subj2_3` (sg, pl)
/// `subordinate_pres_1` (sg, pl)
/// `subordinate_pres_2` (sg, pl)
/// `subordinate_pres_3` (sg, pl)
/// `subordinate_pret_1` (sg, pl)
/// `subordinate_pret_2` (sg, pl)
/// `subordinate_pret_3` (sg, pl)
/// `subordinate_subj1_1` (sg, pl)
/// `subordinate_subj1_2` (sg, pl)
/// `subordinate_subj1_3` (sg, pl)
/// `subordinate_subj2_1` (sg, pl)
/// `subordinate_subj2_2` (sg, pl)
/// `subordinate_subj2_3` (sg, pl)
/// `imperative` (sg, pl)
/// `infinitive`
/// `zu_infinitive`
/// `participle` (pres, past)
macro_rules! conjugation {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)?)?;
     $(stem sg: $s0:tt;)?
     $(stem verb_pres_1_pl: $s1:tt;)?
     $(stem verb_pres_3_sg: $s2:tt;)?
     $(stem pl: $s3:tt;)?
     $(stem verb_pret_3_sg: $s4:tt;)?
     $(stem verb: $s5:tt;)?
     $(stem lemma: $s6:tt;)?
     $(stem subj2: $s7:tt;)?
     $(stem participle_past: $s8:tt;)?
     $(pres_1: $c0:tt, $c1:tt;)?
     $(pres_2: $c2:tt, $c3:tt;)?
     $(pres_3: $c4:tt, $c5:tt;)?
     $(pret_1: $c6:tt, $c7:tt;)?
     $(pret_2: $c8:tt, $c9:tt;)?
     $(pret_3: $c10:tt, $c11:tt;)?
     $(subj1_1: $c12:tt, $c13:tt;)?
     $(subj1_2: $c14:tt, $c15:tt;)?
     $(subj1_3: $c16:tt, $c17:tt;)?
     $(subj2_1: $c18:tt, $c19:tt;)?
     $(subj2_2: $c20:tt, $c21:tt;)?
     $(subj2_3: $c22:tt, $c23:tt;)?
     $(subordinate_pres_1: $c24:tt, $c25:tt;)?
     $(subordinate_pres_2: $c26:tt, $c27:tt;)?
     $(subordinate_pres_3: $c28:tt, $c29:tt;)?
     $(subordinate_pret_1: $c30:tt, $c31:tt;)?
     $(subordinate_pret_2: $c32:tt, $c33:tt;)?
     $(subordinate_pret_3: $c34:tt, $c35:tt;)?
     $(subordinate_subj1_1: $c36:tt, $c37:tt;)?
     $(subordinate_subj1_2: $c38:tt, $c39:tt;)?
     $(subordinate_subj1_3: $c40:tt, $c41:tt;)?
     $(subordinate_subj2_1: $c42:tt, $c43:tt;)?
     $(subordinate_subj2_2: $c44:tt, $c45:tt;)?
     $(subordinate_subj2_3: $c46:tt, $c47:tt;)?
     $(imperative: $c48:tt, $c49:tt;)?
     $(infinitive: $c50:tt;)?
     $(zu_infinitive: $c51:tt;)?
     $(participle: $c52:tt, $c53:tt;)?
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
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
                $(flexion::cell!($s2),)? "\t",
                $(flexion::cell!($s3),)? "\t",
                $(flexion::cell!($s4),)? "\t",
                $(flexion::cell!($s5),)? "\t",
                $(flexion::cell!($s6),)? "\t",
                $(flexion::cell!($s7),)? "\t",
                $(flexion::cell!($s8),)? "\t",
            )),
            affix: None,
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

/// An inherent feature's value, as `(feature, value)` by their places.
macro_rules! feature {
    (auxiliary: $v:ident) => {
        (0, crate::Auxiliary::$v as u8)
    };
}

/// Every conjugation learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Conjugation {
    /// Like `machen`: 2,244 words.
    Machen,
    /// Like `kassieren`: 979 words.
    Kassieren,
    /// Like `nudeln`: 491 words.
    Nudeln,
    /// Like `kübeln`: 332 words.
    Kübeln,
    /// Like `öffnen`: 33 words.
    Öffnen,
    /// Like `schwingen`: 28 words.
    Schwingen,
    /// Like `steigen`: 22 words.
    Steigen,
    /// Like `melken`: 22 words.
    Melken,
    /// Like `altmachen`: 20 words.
    Altmachen,
    /// Like `greifen`: 20 words.
    Greifen,
    /// Like `fahren`: 18 words.
    Fahren,
    /// Like `geben`: 16 words.
    Geben,
    /// Like `fliegen`: 12 words.
    Fliegen,
    /// Like `sehen`: 11 words.
    Sehen,
    /// Like `begeistern`: 10 words.
    Begeistern,
    /// Like `gaberln`: 10 words.
    Gaberln,
    /// Like `schießen`: 8 words.
    Schießen,
    /// Like `klamüsern`: 8 words.
    Klamüsern,
    /// Like `warmhalten`: 8 words.
    Warmhalten,
    /// Like `schmeißen`: 8 words.
    Schmeißen,
    /// Like `rathen`: 8 words.
    Rathen,
    /// Like `bieten`: 7 words.
    Bieten,
    /// Like `werfen`: 7 words.
    Werfen,
    /// Like `vonstattengehen`: 6 words.
    Vonstattengehen,
    /// Like `wehtun`: 6 words.
    Wehtun,
    /// Like `wahrnehmen`: 6 words.
    Wahrnehmen,
    /// Like `spinnen`: 6 words.
    Spinnen,
    /// Like `bestehen`: 6 words.
    Bestehen,
    /// Like `weisen`: 5 words.
    Weisen,
    /// Like `seinlassen`: 5 words.
    Seinlassen,
    /// Like `beziehen`: 5 words.
    Beziehen,
    /// Like `vierteilen`: 5 words.
    Vierteilen,
    /// Like `brennen`: 4 words.
    Brennen,
    /// Like `ergeben`: 4 words.
    Ergeben,
    /// Like `stoßlüften`: 4 words.
    Stoßlüften,
    /// Like `behalten`: 4 words.
    Behalten,
    /// Like `gären`: 3 words.
    Gären,
    /// Like `glimmen`: 3 words.
    Glimmen,
    /// Like `speien`: 3 words.
    Speien,
    /// Like `schneiden`: 3 words.
    Schneiden,
    /// Like `stossen`: 3 words.
    Stossen,
    /// Like `dürfen`: 3 words.
    Dürfen,
    /// Like `schwören`: 3 words.
    Schwören,
    /// Like `salzen`: 3 words.
    Salzen,
    /// Like `einstellen`: 3 words.
    Einstellen,
    /// Like `bevorstehen`: 3 words.
    Bevorstehen,
    /// Like `maßschneidern`: 3 words.
    Maßschneidern,
    /// Like `herüberkommen`: 3 words.
    Herüberkommen,
    /// Like `radfahren`: 3 words.
    Radfahren,
    /// Like `bekennen`: 3 words.
    Bekennen,
    /// Like `begegnen`: 3 words.
    Begegnen,
    /// Like `kiesen`: 2 words.
    Kiesen,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 52] = [
        Conjugation::Machen,
        Conjugation::Kassieren,
        Conjugation::Nudeln,
        Conjugation::Kübeln,
        Conjugation::Öffnen,
        Conjugation::Schwingen,
        Conjugation::Steigen,
        Conjugation::Melken,
        Conjugation::Altmachen,
        Conjugation::Greifen,
        Conjugation::Fahren,
        Conjugation::Geben,
        Conjugation::Fliegen,
        Conjugation::Sehen,
        Conjugation::Begeistern,
        Conjugation::Gaberln,
        Conjugation::Schießen,
        Conjugation::Klamüsern,
        Conjugation::Warmhalten,
        Conjugation::Schmeißen,
        Conjugation::Rathen,
        Conjugation::Bieten,
        Conjugation::Werfen,
        Conjugation::Vonstattengehen,
        Conjugation::Wehtun,
        Conjugation::Wahrnehmen,
        Conjugation::Spinnen,
        Conjugation::Bestehen,
        Conjugation::Weisen,
        Conjugation::Seinlassen,
        Conjugation::Beziehen,
        Conjugation::Vierteilen,
        Conjugation::Brennen,
        Conjugation::Ergeben,
        Conjugation::Stoßlüften,
        Conjugation::Behalten,
        Conjugation::Gären,
        Conjugation::Glimmen,
        Conjugation::Speien,
        Conjugation::Schneiden,
        Conjugation::Stossen,
        Conjugation::Dürfen,
        Conjugation::Schwören,
        Conjugation::Salzen,
        Conjugation::Einstellen,
        Conjugation::Bevorstehen,
        Conjugation::Maßschneidern,
        Conjugation::Herüberkommen,
        Conjugation::Radfahren,
        Conjugation::Bekennen,
        Conjugation::Begegnen,
        Conjugation::Kiesen,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 52] = [
    // Machen: 2,244 words (raven, listen, bitten, stricken, rotten, landen).
    conjugation!("machen", 2244, "~en", [auxiliary: Haben];
    stem sg: "~- like machen";
    stem pl: "~- like machen";
    stem verb: "~te- like machen";
    stem participle_past: "~t- like machen";
    pres_2: "~st", _;
    pret_1: "~te", _;
    pret_2: "~test", _;
    pret_3: _, derived;
    subj1_1: "~e", _;
    subj1_2: "~est", _;
    subj2_1: "~te", derived;
    subj2_3: _, derived;
    subordinate_pres_1: derived, _;
    subordinate_subj2_1: _, "~ten";
    imperative: _, derived;
    infinitive: "~en";
    zu_infinitive: "zu~en";
    participle: "~end", _;
    ),
    // Kassieren: 979 words (protegieren, faschieren, urinieren, mikturieren, miauen, gratulieren). Like Machen, except in 3 cells: subordinate_subj2_1 pl, subordinate_subj2_3 pl, participle past.
    conjugation!("kassieren", 979, "~en", [auxiliary: Haben], like Machen;
    subordinate_subj2_1: _, derived;
    subordinate_subj2_3: _, "~ten";
    participle: _, "~t";
    ),
    // Nudeln: 491 words (modern, klettern, pinkeln, steuern, stochern, ärgern).
    conjugation!("nudeln", 491, "~e~n", [auxiliary: Haben];
    stem verb: "~e~te- like machen";
    stem participle_past: "~%~t- like machen";
    pres_1: "~~e|~e~e|~e~", "~e~n";
    pres_2: "~e~st", "~e~t";
    pret_1: "~e~te", _;
    pret_2: "~e~test", _;
    pret_3: _, derived;
    subj1_1: "~e~e|~~e", _;
    subj1_2: "~e~est|~~est", "~e~et|~~et";
    subj2_1: "~e~te", derived;
    subj2_3: _, derived;
    subordinate_pres_1: "~~e|~%~e|~%~", "~%~n";
    subordinate_pres_2: "~%~st", "~%~t";
    subordinate_pres_3: "~%~t", "~%~n";
    subordinate_pret_1: "~%~te", "~%~ten";
    subordinate_pret_2: "~%~test", "~%~tet";
    subordinate_pret_3: "~%~te", "~%~ten";
    subordinate_subj1_1: "~%~e|~~e", "~%~n";
    subordinate_subj1_2: "~%~est|~~est", "~%~et|~~et";
    subordinate_subj1_3: "~%~e|~~e", "~%~n";
    subordinate_subj2_1: "~%~te", _;
    subordinate_subj2_2: "~%~test", "~%~tet";
    subordinate_subj2_3: "~%~te", "~%~ten";
    imperative: "~~e|~e~|~e~e", _;
    infinitive: "~%~n";
    zu_infinitive: "zu~%~n";
    participle: "~%~nd", _;
    ),
    // Kübeln: 332 words (nebeln, tafeln, fladern, schwänzeln, kräuseln, zittern). Like Nudeln, except in 3 cells: subordinate_subj2_1 pl, subordinate_subj2_3 pl, zu_infinitive.
    conjugation!("kübeln", 332, "~e~n", like Nudeln;
    subordinate_subj2_1: _, "~%~ten";
    subordinate_subj2_3: _, derived;
    zu_infinitive: derived;
    ),
    // Öffnen: 33 words (regnen, sein, öffnen, atmen, rechnen, leugnen). Like Kassieren, except in 7 cells: subj1_1 sg, subj1_2 sg, subj1_2 pl, subordinate_pres_1 sg, infinitive, zu_infinitive, ….
    conjugation!("öffnen", 33, "~n", like Kassieren;
    stem sg: "~- like sein";
    stem participle_past: "~t- like machen";
    subj1_1: "~", _;
    subj1_2: "~st", "~t";
    subordinate_pres_1: derived, _;
    infinitive: "~n";
    zu_infinitive: "zu~n";
    participle: "~nd", _;
    ),
    // Schwingen: 28 words (trinken, finden, springen, singen, binden, wringen).
    conjugation!("schwingen", 28, "~i~en";
    stem sg: "~i~- like machen";
    stem pl: "~i~- like machen";
    stem participle_past: "~u~en- like machen";
    pres_2: "~i~st", _;
    pret_1: "~a~", "~a~en";
    pret_2: "~a~st", "~a~t";
    subj1_1: "~i~e", _;
    subj1_2: "~i~est", _;
    subj2_1: "~ä~e", "~ä~en";
    subj2_2: "~ä~est|~ä~st", "~ä~et|~ä~t";
    subj2_3: _, "~ä~en";
    subordinate_pres_1: derived, _;
    subordinate_pret_1: "~%~", "~%~en";
    subordinate_pret_2: "~%~st", "~%~t";
    subordinate_pret_3: "~%~", "~%~en";
    subordinate_subj2_3: _, "~ä~en";
    imperative: _, derived;
    infinitive: "~i~en";
    zu_infinitive: "zu~i~en";
    participle: "~i~end", _;
    ),
    // Steigen: 22 words (schreiben, scheinen, meiden, bleiben, scheiden, treiben).
    conjugation!("steigen", 22, "~e~~en";
    stem pl: "~e~~- like machen";
    stem verb: "~~e~- like steigen";
    stem subj2: "~~e~e- like machen";
    stem participle_past: "~~e~en- like machen";
    pres_1: "~e~~e", "~e~~en";
    pres_2: "~e~~st", _;
    pret_1: "~~e~", _;
    pret_2: "~~e~st", _;
    pret_3: _, derived;
    subj1_1: "~e~~e", _;
    subj1_2: "~e~~est", _;
    subj2_1: _, derived;
    subj2_3: derived, derived;
    subordinate_pres_1: "~%~~e", "~%~~en";
    subordinate_pres_2: "~%~~st", "~%~~t";
    subordinate_pres_3: "~%~~t", "~%~~en";
    subordinate_subj1_1: "~%~~e", "~%~~en";
    subordinate_subj1_2: "~%~~est", "~%~~et";
    subordinate_subj1_3: "~%~~e", "~%~~en";
    subordinate_subj2_1: derived, _;
    subordinate_subj2_3: derived, derived;
    imperative: "~e~~|~e~~e", derived;
    infinitive: "~%~~en";
    zu_infinitive: "zu~%~~en";
    participle: "~%~~end", _;
    ),
    // Melken: 22 words (scheren, heben, fressen, messen, vergessen, schmelzen).
    conjugation!("melken", 22, "~e~en";
    stem verb_pres_3_sg: "~i~- like machen";
    stem pl: "~e~- like machen";
    stem participle_past: "~o~en- like machen";
    pres_1: "~e~e", _;
    pret_1: "~o~", "~o~en";
    pret_2: "~o~st", "~o~t";
    subj1_1: "~e~e", _;
    subj1_2: "~e~est", _;
    subj2_1: "~ö~e", "~ö~en";
    subj2_2: "~ö~est|~ö~st", "~ö~et|~ö~t";
    subj2_3: _, "~ö~en";
    subordinate_pres_2: derived, _;
    subordinate_subj2_3: _, "~ö~en";
    imperative: "~i~", derived;
    infinitive: "~e~en";
    zu_infinitive: "zu~e~en";
    participle: "~e~end", _;
    ),
    // Altmachen: 20 words (wiedergutmachen, saubermachen, wettmachen, kaltmachen, mobilmachen, weismachen).
    conjugation!("altmachen", 20, "~machen", [auxiliary: Haben];
    stem sg: "~- like altmachen";
    stem pl: "~- like altmachen";
    stem verb: "~- like altmachen";
    pres_1: _, "machen ~";
    pres_2: "machst ~", _;
    pret_1: "machte ~", _;
    pret_2: "machtest ~", _;
    pret_3: _, derived;
    subj1_1: "mache ~", _;
    subj1_2: "machest ~", _;
    subj2_1: "machte ~", derived;
    subj2_3: _, derived;
    subordinate_pres_1: _, "~machen";
    subordinate_pres_2: "~machst", "~macht";
    subordinate_pres_3: "~macht", "~machen";
    subordinate_pret_1: "~machte", "~machten";
    subordinate_pret_2: "~machtest", "~machtet";
    subordinate_pret_3: "~machte", "~machten";
    subordinate_subj1_1: "~mache", "~machen";
    subordinate_subj1_2: "~machest", "~machet";
    subordinate_subj1_3: "~mache", "~machen";
    subordinate_subj2_1: "~machte", "~machten";
    subordinate_subj2_2: "~machtest", "~machtet";
    subordinate_subj2_3: "~machte", _;
    imperative: _, derived;
    infinitive: "~machen";
    zu_infinitive: "~zumachen";
    participle: "~machend", "~gemacht";
    ),
    // Greifen: 20 words (scheissen, pfeifen, gleiten, reissen, reiten, greifen).
    conjugation!("greifen", 20, "~e~en";
    stem pl: "~e~- like machen";
    stem verb: "~~f- like steigen";
    stem participle_past: "~~fen- like machen";
    pres_1: "~e~e", "~e~en";
    pres_2: "~e~st", _;
    pret_1: "~~f", _;
    pret_2: "~~fst", _;
    pret_3: _, derived;
    subj1_1: "~e~e", _;
    subj1_2: "~e~est", _;
    subj2_1: "~~fe", derived;
    subj2_3: _, derived;
    subordinate_pres_1: "~%~e", "~%~en";
    subordinate_pres_2: "~%~st", "~%~t";
    subordinate_pres_3: "~%~t", "~%~en";
    subordinate_subj1_1: "~%~e", "~%~en";
    subordinate_subj1_2: "~%~est", "~%~et";
    subordinate_subj1_3: "~%~e", "~%~en";
    subordinate_subj2_3: _, "~~fen";
    imperative: "~e~|~e~e", derived;
    infinitive: "~%~en";
    zu_infinitive: "zu~%~en";
    participle: "~%~end", _;
    ),
    // Fahren: 18 words (fallen, fangen, laden, fahren, laufen, lassen). Like Melken, except in 18 cells: pret_1 sg, pret_1 pl, pret_2 sg, pret_2 pl, subj1_1 sg, subj1_2 sg, ….
    conjugation!("fahren", 18, "~a~en", like Melken;
    stem sg: "~a~- like machen";
    stem verb_pres_3_sg: "~ä~- like machen";
    stem pl: "~a~- like machen";
    stem participle_past: "~a~en- like machen";
    pret_1: "~u~", "~u~en";
    pret_2: "~u~st", "~u~t";
    subj1_1: "~a~e", _;
    subj1_2: "~a~est", _;
    subj2_1: "~ü~e", "~ü~en";
    subj2_2: "~ü~est", "~ü~et|~ü~t";
    subj2_3: _, "~ü~en";
    subordinate_pres_1: derived, _;
    subordinate_pres_2: derived, _;
    subordinate_subj2_3: _, "~ü~en";
    imperative: _, derived;
    infinitive: "~a~en";
    zu_infinitive: "zu~a~en";
    participle: "~a~end", _;
    ),
    // Geben: 16 words (geben, bergen, nehmen, sprechen, brechen, bersten). Like Melken, except in 11 cells: pret_1 sg, pret_1 pl, pret_2 sg, pret_2 pl, subj2_1 sg, subj2_1 pl, ….
    conjugation!("geben", 16, "~e~en", like Melken;
    stem participle_past: "~%~en- like machen";
    pret_1: "~a~", "~a~en";
    pret_2: "~a~st", "~a~t";
    subj2_1: "~ä~e", "~ä~en";
    subj2_2: "~ä~est|~ä~st", "~ä~et|~ä~t";
    subj2_3: _, "~ä~en";
    subordinate_subj2_1: _, "~ä~en";
    subordinate_subj2_3: _, derived;
    ),
    // Fliegen: 12 words (biegen, wiegen, fliehen, fliegen, bieten, riechen). Like Melken, except in 10 cells: pres_2 sg, pres_3 sg, subj1_1 sg, subj1_2 sg, subordinate_pres_1 sg, subordinate_pres_3 sg, ….
    conjugation!("fliegen", 12, "~ie~en", like Melken;
    stem sg: "~ie~- like machen";
    stem pl: "~ie~- like machen";
    pres_2: "~ie~st", _;
    pres_3: derived, _;
    subj1_1: "~ie~e", _;
    subj1_2: "~ie~est", _;
    subordinate_pres_1: derived, _;
    subordinate_pres_3: derived, _;
    imperative: _, derived;
    infinitive: "~ie~en";
    zu_infinitive: "zu~ie~en";
    participle: "~ie~end", _;
    ),
    // Sehen: 11 words (sehen, lesen, stehlen, treten, hellsehen, befehlen). Like Geben, except in 4 cells: subj2_2 sg, subj2_2 pl, subordinate_pres_2 sg, imperative sg.
    conjugation!("sehen", 11, "~e~en", like Geben;
    stem verb_pres_3_sg: "~ie~- like machen";
    stem participle_past: "~e~en- like machen";
    subj2_2: "~ä~est", "~ä~et";
    subordinate_pres_2: derived, _;
    imperative: "~ie~", _;
    ),
    // Begeistern: 10 words (begeistern, kalfatern, containern, vergewissern, misgendern, menetekeln). Like Nudeln, except in 2 cells: zu_infinitive, participle past.
    conjugation!("begeistern", 10, "~e~n", [auxiliary: Haben], like Nudeln;
    zu_infinitive: derived;
    participle: _, "~%~t";
    ),
    // Gaberln: 10 words (tun, fensterln, thun, äußerln, stierln, amtshandeln). Like Kassieren, except in 7 cells: subj1_1 pl, subj1_3 pl, subordinate_subj1_1 pl, subordinate_subj1_3 pl, infinitive, zu_infinitive, ….
    conjugation!("gaberln", 10, "~n", like Kassieren;
    stem participle_past: "~t- like machen";
    subj1_1: _, "~en";
    subj1_3: _, "~en";
    subordinate_subj1_1: _, "~en";
    subordinate_subj1_3: _, "~en";
    infinitive: "~n";
    zu_infinitive: derived;
    participle: "~nd", _;
    ),
    // Schießen: 8 words (fließen, gießen, schließen, schießen, sprießen, nießen). Like Kassieren, except in 18 cells: pres_2 sg, pret_1 sg, pret_1 pl, pret_2 sg, pret_2 pl, subj1_1 sg, ….
    conjugation!("schießen", 8, "~ießen", like Kassieren;
    stem sg: "~ieß- like machen";
    stem pl: "~ieß- like machen";
    stem participle_past: "~ossen- like machen";
    pres_2: "~ießt", _;
    pret_1: "~oss", "~ossen";
    pret_2: "~ossest|~osst", "~osst";
    subj1_1: "~ieße", _;
    subj1_2: "~ießest", _;
    subj2_1: "~össe", "~össen";
    subj2_2: "~össest|~össt", "~össet|~össt";
    subj2_3: _, "~össen";
    subordinate_pres_1: derived, _;
    subordinate_subj2_3: _, "~össen";
    imperative: _, derived;
    infinitive: "~ießen";
    zu_infinitive: "zu~ießen";
    participle: "~ießend", _;
    ),
    // Klamüsern: 8 words (klamüsern, befördern, behandeln, verhandeln, entwickeln, erobern). Like Nudeln, except in 1 cell: participle past.
    conjugation!("klamüsern", 8, "~e~n", [auxiliary: Haben], like Nudeln;
    participle: _, "~%~t";
    ),
    // Warmhalten: 8 words (standhalten, warmhalten, beieinanderhalten, daraufhalten, darunterhalten, davorhalten).
    conjugation!("warmhalten", 8, "~halten", [auxiliary: Haben];
    pres_1: "halte ~", "halten ~";
    pres_2: "hältst ~", "haltet ~";
    pres_3: "hält ~", _;
    pret_1: "hielt ~", "hielten ~";
    pret_2: "hieltest ~|hieltst ~", "hieltet ~";
    subj1_1: "halte ~", _;
    subj1_2: "haltest ~", "haltet ~";
    subj2_1: "hielte ~", _;
    subj2_2: "hieltest ~", "hieltet ~";
    subordinate_pres_1: "~halte", "~halten";
    subordinate_pres_2: "~hältst", "~haltet";
    subordinate_pres_3: "~hält", "~halten";
    subordinate_pret_1: "~hielt", "~hielten";
    subordinate_pret_2: "~hieltest|~hieltst", "~hieltet";
    subordinate_pret_3: "~hielt", "~hielten";
    subordinate_subj1_1: "~halte", "~halten";
    subordinate_subj1_2: "~haltest", "~haltet";
    subordinate_subj1_3: "~halte", "~halten";
    subordinate_subj2_1: "~hielte", "~hielten";
    subordinate_subj2_2: "~hieltest", "~hieltet";
    subordinate_subj2_3: "~hielte", _;
    imperative: "halt ~|halte ~", _;
    infinitive: "~halten";
    zu_infinitive: "~zuhalten";
    participle: "~haltend", "~gehalten";
    ),
    // Schmeißen: 8 words (scheißen, beißen, schleißen, reißen, schmeißen, spleißen).
    conjugation!("schmeißen", 8, "~e~ßen", [auxiliary: Haben];
    stem pl: "~e~ß- like machen";
    stem verb: "~~ss- like schmeißen";
    stem participle_past: "~~ssen- like machen";
    pres_1: "~e~ße", "~e~ßen";
    pres_2: "~e~ßt", _;
    pret_1: "~~ss", _;
    pret_2: "~~ssest|~~sst", _;
    pret_3: _, derived;
    subj1_1: "~e~ße", _;
    subj1_2: "~e~ßest", _;
    subj2_1: "~~sse", derived;
    subj2_3: _, derived;
    subordinate_pres_1: "~%~ße", "~%~ßen";
    subordinate_pres_2: "~%~ßt", "~%~ßt";
    subordinate_pres_3: "~%~ßt", "~%~ßen";
    subordinate_subj1_1: "~%~ße", "~%~ßen";
    subordinate_subj1_2: "~%~ßest", "~%~ßet";
    subordinate_subj1_3: "~%~ße", "~%~ßen";
    subordinate_subj2_3: _, "~~ssen";
    imperative: "~e~ß|~e~ße", derived;
    infinitive: "~%~ßen";
    zu_infinitive: "zu~%~ßen";
    participle: "~%~ßend", _;
    ),
    // Rathen: 8 words (braten, halten, blasen, schlafen, raten, rathen). Like Fahren, except in 9 cells: pres_2 pl, pret_1 sg, pret_2 sg, pret_3 pl, subj2_1 sg, subj2_1 pl, ….
    conjugation!("rathen", 8, "~a~en", [auxiliary: Haben], like Fahren;
    stem verb_pres_3_sg: "~ä~- like halten";
    stem verb: "~ie~e- like machen";
    pres_2: _, "~a~et";
    pret_1: "~ie~", _;
    pret_2: "~ie~est|~ie~st", _;
    pret_3: _, derived;
    subj2_1: "~ie~e", derived;
    subj2_3: _, derived;
    subordinate_pres_2: derived, _;
    subordinate_subj2_3: _, "~ie~en";
    ),
    // Bieten: 7 words (schliessen, giessen, fliessen, schiessen, niessen, liessen). Like Fliegen, except in 3 cells: pres_2 sg, pret_2 sg, subj2_2 sg.
    conjugation!("bieten", 7, "~ie~en", like Fliegen;
    pres_2: "~ie~t", _;
    pret_2: "~o~est|~o~t", _;
    subj2_2: "~ö~est|~ö~t", _;
    ),
    // Werfen: 7 words (helfen, werden, werfen, sterben, werben, zuteilwerden). Like Greifen, except in 13 cells: pret_1 sg, pret_1 pl, pret_2 sg, pret_2 pl, subj2_1 sg, subj2_1 pl, ….
    conjugation!("werfen", 7, "~e~en", like Greifen;
    stem verb_pres_3_sg: "~i~- like machen";
    stem participle_past: "~o~en- like machen";
    pret_1: "~a~", "~a~en";
    pret_2: "~a~st", "~a~t";
    subj2_1: "~ü~e", "~ü~en";
    subj2_2: "~ü~est|~ü~st", "~ü~et|~ü~t";
    subj2_3: _, "~ü~en";
    subordinate_pres_2: derived, _;
    subordinate_subj2_1: _, "~ü~en";
    subordinate_subj2_3: _, derived;
    imperative: "~i~", _;
    ),
    // Vonstattengehen: 6 words (spazierengehen, verlorengehen, vonstattengehen, rundgehen, hindurchgehen, bankrottgehen).
    conjugation!("vonstattengehen", 6, "~gehen", [auxiliary: Sein];
    pres_1: "gehe ~", "gehen ~";
    pres_2: "gehst ~", "geht ~";
    pret_1: "ging ~", "gingen ~";
    pret_2: "gingst ~", "gingt ~";
    subj1_1: "gehe ~", _;
    subj1_2: "gehest ~", "gehet ~";
    subj2_1: "ginge ~", _;
    subj2_2: "gingest ~|gingst ~", "ginget ~|gingt ~";
    subordinate_pres_1: "~gehe", "~gehen";
    subordinate_pres_2: "~gehst", "~geht";
    subordinate_pres_3: "~geht", "~gehen";
    subordinate_pret_1: "~ging", "~gingen";
    subordinate_pret_2: "~gingst", "~gingt";
    subordinate_pret_3: "~ging", "~gingen";
    subordinate_subj1_1: "~gehe", "~gehen";
    subordinate_subj1_2: "~gehest", "~gehet";
    subordinate_subj1_3: "~gehe", "~gehen";
    subordinate_subj2_1: "~ginge", "~gingen";
    subordinate_subj2_2: "~gingest|~gingst", "~ginget|~gingt";
    subordinate_subj2_3: "~ginge", _;
    imperative: "geh ~|gehe ~", _;
    infinitive: "~gehen";
    zu_infinitive: "~zugehen";
    participle: "~gehend", "~gegangen";
    ),
    // Wehtun: 6 words (wehtun, leidtun, heimlichtun, schwertun, nottun, genugtun).
    conjugation!("wehtun", 6, "~tun", [auxiliary: Haben];
    pres_1: "tue ~", "tun ~";
    pres_2: "tust ~", "tut ~";
    pret_1: "tat ~", "taten ~";
    pret_2: "tatest ~|tatst ~", "tatet ~";
    subj1_1: "tue ~", "tuen ~";
    subj1_2: "tuest ~", "tuet ~";
    subj1_3: _, "tuen ~";
    subj2_1: "täte ~", "täten ~";
    subj2_2: "tätest ~", "tätet ~";
    subj2_3: _, "täten ~";
    subordinate_pres_1: "~tue", "~tun";
    subordinate_pres_2: "~tust", "~tut";
    subordinate_pres_3: "~tut", "~tun";
    subordinate_pret_1: "~tat", "~taten";
    subordinate_pret_2: "~tatest|~tatst", "~tatet";
    subordinate_pret_3: "~tat", "~taten";
    subordinate_subj1_1: "~tue", "~tuen";
    subordinate_subj1_2: "~tuest", "~tuet";
    subordinate_subj1_3: "~tue", "~tuen";
    subordinate_subj2_1: "~täte", "~täten";
    subordinate_subj2_2: "~tätest", "~tätet";
    subordinate_subj2_3: "~täte", _;
    imperative: "tu ~|tue ~", _;
    infinitive: "~tun";
    zu_infinitive: "~zutun";
    participle: "~tuend", "~getan";
    ),
    // Wahrnehmen: 6 words (wahrnehmen, vorwegnehmen, vorliebnehmen, wundernehmen, überhandnehmen, malnehmen).
    conjugation!("wahrnehmen", 6, "~nehmen", [auxiliary: Haben];
    pres_1: "nehme ~", "nehmen ~";
    pres_2: "nimmst ~", "nehmt ~";
    pres_3: "nimmt ~", _;
    pret_1: "nahm ~", "nahmen ~";
    pret_2: "nahmst ~", "nahmt ~";
    subj1_1: "nehme ~", _;
    subj1_2: "nehmest ~", "nehmet ~";
    subj2_1: "nähme ~", "nähmen ~";
    subj2_2: "nähmest ~", "nähmet ~";
    subj2_3: _, "nähmen ~";
    subordinate_pres_1: "~nehme", "~nehmen";
    subordinate_pres_2: "~nimmst", "~nehmt";
    subordinate_pres_3: "~nimmt", "~nehmen";
    subordinate_pret_1: "~nahm", "~nahmen";
    subordinate_pret_2: "~nahmst", "~nahmt";
    subordinate_pret_3: "~nahm", "~nahmen";
    subordinate_subj1_1: "~nehme", "~nehmen";
    subordinate_subj1_2: "~nehmest", "~nehmet";
    subordinate_subj1_3: "~nehme", "~nehmen";
    subordinate_subj2_1: "~nähme", "~nähmen";
    subordinate_subj2_2: "~nähmest", "~nähmet";
    subordinate_subj2_3: "~nähme", _;
    imperative: "nimm ~", _;
    infinitive: "~nehmen";
    zu_infinitive: "~zunehmen";
    participle: "~nehmend", "~genommen";
    ),
    // Spinnen: 6 words (schwimmen, spinnen, sinnen, rinnen, brinnen, winnen). Like Schwingen, except in 7 cells: subj2_1 sg, subj2_1 pl, subj2_2 sg, subj2_2 pl, subj2_3 pl, subordinate_subj2_1 pl, ….
    conjugation!("spinnen", 6, "~i~en", like Schwingen;
    stem participle_past: "~o~en- like machen";
    subj2_1: "~ä~e|~ö~e", "~ä~en|~ö~en";
    subj2_2: "~ä~est|~ä~st|~ö~est|~ö~st", "~ä~et|~ä~t|~ö~et|~ö~t";
    subj2_3: _, "~ä~en|~ö~en";
    subordinate_subj2_1: _, "~ä~en|~ö~en";
    subordinate_subj2_3: _, derived;
    ),
    // Bestehen: 6 words (stehen, wiederauferstehen, verstehen, erstehen, gestehen, bestehen). Like Machen, except in 25 cells: pres_1 sg, pres_2 sg, pret_1 sg, pret_1 pl, pret_2 sg, pret_2 pl, ….
    conjugation!("bestehen", 6, "~ehen", like Machen;
    stem pl: "~eh- like machen";
    pres_1: "~ehe", _;
    pres_2: "~ehst", _;
    pret_1: "~and", "~anden";
    pret_2: "~andest", "~andet";
    subj1_1: "~ehe", _;
    subj1_2: "~ehest", _;
    subj2_1: "~ände", "~änden";
    subj2_2: "~ändest", "~ändet";
    subj2_3: _, "~änden";
    subordinate_pret_2: "~andest|~andst", _;
    subordinate_subj2_1: "~ände|~ünde", "~änden|~ünden";
    subordinate_subj2_2: "~ändest|~ündest", "~ändet|~ündet";
    subordinate_subj2_3: "~ände|~ünde", _;
    imperative: "~eh", derived;
    infinitive: "~ehen";
    zu_infinitive: "zu~ehen";
    participle: "~ehend", "~anden";
    ),
    // Weisen: 5 words (heißen, weisen, preisen, zwangseinweisen, überweisen). Like Steigen, except in 10 cells: pres_2 sg, pret_2 sg, pret_3 pl, subj2_1 pl, subj2_3 pl, subordinate_pres_2 sg, ….
    conjugation!("weisen", 5, "~e~~en", [auxiliary: Haben], like Steigen;
    stem verb: "~~e~- like schmeißen";
    pres_2: "~e~~t", _;
    pret_2: "~~e~est|~~e~t", _;
    pret_3: _, derived;
    subj2_1: _, derived;
    subj2_3: _, derived;
    subordinate_pres_2: "~%~~t", _;
    subordinate_subj2_1: _, derived;
    subordinate_subj2_2: derived, derived;
    subordinate_subj2_3: _, "~~e~en";
    ),
    // Seinlassen: 5 words (alleinlassen, fallenlassen, seinlassen, bleibenlassen, hängenlassen).
    conjugation!("seinlassen", 5, "~lassen", [auxiliary: Haben];
    pres_1: "lasse ~", "lassen ~";
    pres_2: "lässt ~", "lasst ~";
    pres_3: "lässt ~", _;
    pret_1: "ließ ~", "ließen ~";
    pret_2: "ließest ~", "ließt ~";
    subj1_1: "lasse ~", _;
    subj1_2: "lassest ~", "lasset ~";
    subj2_1: "ließe ~", _;
    subj2_2: "ließest ~", "ließet ~";
    subordinate_pres_1: "~lasse", "~lassen";
    subordinate_pres_2: "~lässt", "~lasst";
    subordinate_pres_3: "~lässt", "~lassen";
    subordinate_pret_1: "~ließ", "~ließen";
    subordinate_pret_2: "~ließest", "~ließt";
    subordinate_pret_3: "~ließ", "~ließen";
    subordinate_subj1_1: "~lasse", "~lassen";
    subordinate_subj1_2: "~lassest", "~lasset";
    subordinate_subj1_3: "~lasse", "~lassen";
    subordinate_subj2_1: "~ließe", "~ließen";
    subordinate_subj2_2: "~ließest", "~ließet";
    subordinate_subj2_3: "~ließe", _;
    imperative: "lass ~", _;
    infinitive: "~lassen";
    zu_infinitive: "~zulassen";
    participle: "~lassend", "~lassen";
    ),
    // Beziehen: 5 words (ziehen, blankziehen, erziehen, vollziehen, beziehen). Like Machen, except in 14 cells: pres_2 sg, pret_1 sg, pret_2 sg, pret_3 pl, subj1_1 sg, subj1_2 sg, ….
    conjugation!("beziehen", 5, "~iehen", [auxiliary: Haben], like Machen;
    stem sg: "~ieh- like machen";
    stem pl: "~ieh- like machen";
    stem verb: "~- like ziehen";
    pres_2: "~iehst", _;
    pret_1: "~og", _;
    pret_2: "~ogst", _;
    pret_3: _, derived;
    subj1_1: "~iehe", _;
    subj1_2: "~iehest", _;
    subj2_1: "~öge", _;
    subordinate_pres_1: derived, _;
    subordinate_subj2_1: _, "~ögen";
    imperative: _, derived;
    infinitive: "~iehen";
    zu_infinitive: "zu~iehen";
    participle: "~iehend", "~ogen";
    ),
    // Vierteilen: 5 words (wechselwirken, lobsagen, vierteilen, machinieren, mausrutschen). Like Fliegen, except in 17 cells: pres_2 sg, pret_1 sg, pret_2 sg, pret_3 pl, subj1_1 sg, subj1_2 sg, ….
    conjugation!("vierteilen", 5, "~~en", like Fliegen;
    stem sg: "~~- like machen";
    stem pl: "~~- like machen";
    stem verb: "~~te- like machen";
    pres_2: "~~st", _;
    pret_1: "~~te", _;
    pret_2: "~~test", _;
    pret_3: _, derived;
    subj1_1: "~~e", _;
    subj1_2: "~~est", _;
    subj2_1: "~~te", derived;
    subj2_3: _, derived;
    subordinate_pres_1: derived, _;
    subordinate_subj2_1: _, "~~ten";
    subordinate_subj2_3: _, derived;
    imperative: _, derived;
    infinitive: "~~en";
    zu_infinitive: derived;
    participle: "~~end", "~ge~t";
    ),
    // Brennen: 4 words (rennen, nennen, kennen, brennen). Like Melken, except in 20 cells: pres_2 sg, pres_3 sg, pret_1 sg, pret_1 pl, pret_2 sg, pret_2 pl, ….
    conjugation!("brennen", 4, "~e~en", [auxiliary: Haben], like Melken;
    stem sg: "~e~- like machen";
    stem participle_past: "~%~t- like machen";
    pres_2: "~e~st", _;
    pres_3: derived, _;
    pret_1: "~a~te", "~a~ten";
    pret_2: "~a~test", "~a~tet";
    subj2_1: "~e~te", "~e~ten";
    subj2_2: "~e~test", "~e~tet";
    subj2_3: _, "~e~ten";
    subordinate_pres_1: derived, _;
    subordinate_pres_3: derived, _;
    subordinate_pret_1: "~%~te", "~%~ten";
    subordinate_pret_2: "~%~test", "~%~tet";
    subordinate_pret_3: "~%~te", "~%~ten";
    subordinate_subj2_3: _, "~e~ten";
    ),
    // Ergeben: 4 words (ergeben, vergeben, umgeben, übergeben). Like Werfen, except in 9 cells: subj2_1 sg, subj2_1 pl, subj2_2 sg, subj2_2 pl, subj2_3 pl, subordinate_subj2_1 pl, ….
    conjugation!("ergeben", 4, "~e~en", [auxiliary: Haben], like Werfen;
    subj2_1: "~ä~e", "~ä~en";
    subj2_2: "~ä~est|~ä~st", "~ä~et|~ä~t";
    subj2_3: _, "~ä~en";
    subordinate_subj2_1: _, derived;
    subordinate_subj2_3: _, "~ä~en";
    zu_infinitive: derived;
    participle: _, "~%~en";
    ),
    // Stoßlüften: 4 words (notlanden, bauchreden, stoßlüften, stosslüften). Like Vierteilen, except in 11 cells: pres_2 sg, pres_2 pl, pret_1 sg, pret_2 sg, pret_3 pl, subj2_1 sg, ….
    conjugation!("stoßlüften", 4, "~~en", [auxiliary: Haben], like Vierteilen;
    stem verb: "~~ete- like machen";
    pres_2: "~~est", "~~et";
    pret_1: "~~ete", _;
    pret_2: "~~etest", _;
    pret_3: _, derived;
    subj2_1: "~~ete", derived;
    subj2_3: _, derived;
    subordinate_subj2_1: _, derived;
    subordinate_subj2_3: _, "~~eten";
    participle: _, "~ge~et";
    ),
    // Behalten: 4 words (aufrechterhalten, geraten, behalten, enthalten). Like Rathen, except in 3 cells: subordinate_subj2_1 pl, subordinate_subj2_3 pl, participle past.
    conjugation!("behalten", 4, "~a~en", like Rathen;
    subordinate_subj2_1: _, "~ie~en";
    subordinate_subj2_3: _, derived;
    participle: _, "~a~en";
    ),
    // Gären: 3 words (wägen, gären, bären). Like Fliegen, except in 10 cells: pres_2 sg, subj1_1 sg, subj1_2 sg, subj2_2 sg, subj2_2 pl, subordinate_pres_1 sg, ….
    conjugation!("gären", 3, "~ä~en", [auxiliary: Haben], like Fliegen;
    stem sg: "~ä~- like machen";
    stem pl: "~ä~- like machen";
    pres_2: "~ä~st", _;
    subj1_1: "~ä~e", _;
    subj1_2: "~ä~est", _;
    subj2_2: "~ö~est", "~ö~et";
    subordinate_pres_1: derived, _;
    imperative: _, derived;
    infinitive: "~ä~en";
    zu_infinitive: "zu~ä~en";
    participle: "~ä~end", _;
    ),
    // Glimmen: 3 words (klimmen, glimmen, beklimmen). Like Schwingen, except in 11 cells: pret_1 sg, pret_1 pl, pret_2 sg, pret_2 pl, subj2_1 sg, subj2_1 pl, ….
    conjugation!("glimmen", 3, "~i~en", like Schwingen;
    stem participle_past: "~%~en- like machen";
    pret_1: "~o~", "~o~en";
    pret_2: "~o~st", "~o~t";
    subj2_1: "~ö~e", "~ö~en";
    subj2_2: "~ö~est", "~ö~et";
    subj2_3: _, "~ö~en";
    subordinate_subj2_3: _, "~ö~en";
    zu_infinitive: derived;
    ),
    // Speien: 3 words (schreien, speien, reien). Like Greifen, except in 7 cells: pret_1 sg, pret_2 sg, pret_3 pl, subj2_1 sg, subj2_1 pl, subj2_3 pl, ….
    conjugation!("speien", 3, "~e~en", [auxiliary: Haben], like Greifen;
    stem verb: "~~e- like machen";
    stem participle_past: "~~en- like machen";
    pret_1: "~~e", _;
    pret_2: "~~est", _;
    pret_3: _, derived;
    subj2_1: "~~e", derived;
    subj2_3: _, derived;
    subordinate_subj2_3: _, "~~en";
    ),
    // Schneiden: 3 words (leiden, schneiden, verschneiden).
    conjugation!("schneiden", 3, "~e~den", [auxiliary: Haben];
    stem pl: "~e~det- like sein";
    stem verb: "~~tte- like machen";
    stem participle_past: "~~tten- like machen";
    pres_1: "~e~de", "~e~den";
    pres_2: "~e~dest", _;
    pret_1: "~~tt", _;
    pret_2: "~~ttest|~~ttst", _;
    pret_3: _, derived;
    subj1_1: "~e~de", _;
    subj1_2: "~e~dest", _;
    subj2_1: "~~tte", derived;
    subj2_3: _, derived;
    subordinate_pres_1: "~%~de", "~%~den";
    subordinate_pres_2: "~%~dest", "~%~det";
    subordinate_pres_3: "~%~det", "~%~den";
    subordinate_subj1_1: "~%~de", "~%~den";
    subordinate_subj1_2: "~%~dest", "~%~det";
    subordinate_subj1_3: "~%~de", "~%~den";
    subordinate_subj2_3: _, "~~tten";
    imperative: "~e~d|~e~de", derived;
    infinitive: "~%~den";
    zu_infinitive: "zu~%~den";
    participle: "~%~dend", _;
    ),
    // Stossen: 3 words (stoßen, verstoßen, stossen). Like Rathen, except in 14 cells: pres_2 sg, pres_3 sg, pret_2 sg, pret_3 pl, subj1_1 sg, subj1_2 sg, ….
    conjugation!("stossen", 3, "~o~en", [auxiliary: Haben], like Rathen;
    stem sg: "~o~- like machen";
    stem pl: "~o~- like machen";
    stem verb: "~ie~- like schmeißen";
    stem participle_past: "~o~en- like machen";
    pres_2: "~ö~t", _;
    pres_3: "~ö~t", _;
    pret_2: "~ie~est|~ie~t", _;
    pret_3: _, derived;
    subj1_1: "~o~e", _;
    subj1_2: "~o~est", _;
    subj2_1: _, derived;
    subj2_3: _, derived;
    subordinate_pres_1: derived, _;
    subordinate_pres_3: "~ö~t", _;
    imperative: _, derived;
    infinitive: "~o~en";
    zu_infinitive: "zu~o~en";
    participle: "~o~end", _;
    ),
    // Dürfen: 3 words (müssen, dürfen, thüren). Like Melken, except in 19 cells: pres_1 sg, pret_1 sg, pret_1 pl, pret_2 sg, pret_2 pl, subj1_1 sg, ….
    conjugation!("dürfen", 3, "~ü~en", [auxiliary: Haben], like Melken;
    stem verb_pres_3_sg: "~a~- like halten";
    stem pl: "~ü~- like machen";
    stem participle_past: "~u~t- like machen";
    pres_1: "~a~", _;
    pret_1: "~u~te", "~u~ten";
    pret_2: "~u~test", "~u~tet";
    subj1_1: "~ü~e", _;
    subj1_2: "~ü~est", _;
    subj2_1: "~ü~te", "~ü~ten";
    subj2_2: "~ü~test", "~ü~tet";
    subj2_3: _, "~ü~ten";
    subordinate_pres_2: derived, _;
    subordinate_subj2_3: _, "~ü~ten";
    imperative: derived, derived;
    infinitive: "~ü~en";
    zu_infinitive: "zu~ü~en";
    participle: "~ü~end", _;
    ),
    // Schwören: 3 words (schwören, wören, beschwören). Like Fliegen, except in 15 cells: pres_2 sg, subj1_1 sg, subj1_2 sg, subj2_1 sg, subj2_1 pl, subj2_2 sg, ….
    conjugation!("schwören", 3, "~ö~en", [auxiliary: Haben], like Fliegen;
    stem sg: "~ö~- like machen";
    stem pl: "~ö~- like machen";
    pres_2: "~ö~st", _;
    subj1_1: "~ö~e", _;
    subj1_2: "~ö~est", _;
    subj2_1: "~ö~e|~ü~e", "~ö~en|~ü~en";
    subj2_2: "~ö~est|~ö~st|~ü~est|~ü~st", "~ö~et|~ö~t|~ü~et|~ü~t";
    subj2_3: _, "~ö~en|~ü~en";
    subordinate_pres_1: derived, _;
    subordinate_subj2_1: _, "~ö~en|~ü~en";
    subordinate_subj2_3: _, derived;
    imperative: _, derived;
    infinitive: "~ö~en";
    zu_infinitive: "zu~ö~en";
    participle: "~ö~end", _;
    ),
    // Salzen: 3 words (heissen, salzen, heyßen). Like Kassieren, except in 2 cells: pres_2 sg, imperative sg.
    conjugation!("salzen", 3, "~en", [auxiliary: Haben], like Kassieren;
    stem participle_past: "~en- like machen";
    pres_2: "~t", _;
    imperative: "~", _;
    ),
    // Einstellen: 3 words (wiederherstellen, besserstellen, einstellen).
    conjugation!("einstellen", 3, "~~stellen", [auxiliary: Haben];
    stem pl: "~ ~- like wiederherstellen";
    stem verb: "~ ~- like wiederherstellen";
    pres_1: "stelle ~ ~", "stellen ~ ~";
    pres_2: "stellst ~ ~", _;
    pret_1: "stellte ~ ~", _;
    pret_2: "stelltest ~ ~", _;
    pret_3: _, derived;
    subj1_1: "stelle ~ ~", _;
    subj1_2: "stellest ~ ~", _;
    subj2_1: "stellte ~ ~", derived;
    subj2_3: _, derived;
    subordinate_pres_1: "~~stelle", "~~stellen";
    subordinate_pres_2: "~~stellst", "~~stellt";
    subordinate_pres_3: "~~stellt", "~~stellen";
    subordinate_pret_1: "~~stellte", "~~stellten";
    subordinate_pret_2: "~~stelltest", "~~stelltet";
    subordinate_pret_3: "~~stellte", "~~stellten";
    subordinate_subj1_1: "~~stelle", "~~stellen";
    subordinate_subj1_2: "~~stellest", "~~stellet";
    subordinate_subj1_3: "~~stelle", "~~stellen";
    subordinate_subj2_1: "~~stellte", "~~stellten";
    subordinate_subj2_2: "~~stelltest", "~~stelltet";
    subordinate_subj2_3: "~~stellte", _;
    imperative: "stell ~ ~", derived;
    infinitive: "~~stellen";
    zu_infinitive: "~~zustellen";
    participle: "~~stellend", "~~gestellt";
    ),
    // Bevorstehen: 3 words (strammstehen, bevorstehen, umeinanderstehen).
    conjugation!("bevorstehen", 3, "~stehen", [auxiliary: Haben];
    pres_1: "stehe ~", "stehen ~";
    pres_2: "stehst ~", "steht ~";
    pret_1: "stand ~", "standen ~";
    pret_2: "standest ~|standst ~", "standet ~";
    subj1_1: "stehe ~", _;
    subj1_2: "stehest ~", "stehet ~";
    subj2_1: "stände ~|stünde ~", "ständen ~|stünden ~";
    subj2_2: "ständest ~|stündest ~", "ständet ~|stündet ~";
    subj2_3: _, "ständen ~|stünden ~";
    subordinate_pres_1: "~stehe", "~stehen";
    subordinate_pres_2: "~stehst", "~steht";
    subordinate_pres_3: "~steht", "~stehen";
    subordinate_pret_1: "~stand", "~standen";
    subordinate_pret_2: "~standest|~standst", "~standet";
    subordinate_pret_3: "~stand", "~standen";
    subordinate_subj1_1: "~stehe", "~stehen";
    subordinate_subj1_2: "~stehest", "~stehet";
    subordinate_subj1_3: "~stehe", "~stehen";
    subordinate_subj2_1: "~stände|~stünde", "~ständen|~stünden";
    subordinate_subj2_2: "~ständest|~stündest", "~ständet|~stündet";
    subordinate_subj2_3: "~stände|~stünde", _;
    imperative: "steh ~|stehe ~", _;
    infinitive: "~stehen";
    zu_infinitive: "~zustehen";
    participle: "~stehend", "~gestanden";
    ),
    // Maßschneidern: 3 words (endlagern, maßschneidern, massschneidern).
    conjugation!("maßschneidern", 3, "~~e~n", [auxiliary: Haben];
    stem verb: "~~e~te- like machen";
    pres_1: "~~~e|~~e~e|~~e~", "~~e~n";
    pres_2: "~~e~st", "~~e~t";
    pret_1: "~~e~te", _;
    pret_2: "~~e~test", _;
    pret_3: _, derived;
    subj1_1: "~~e~e|~~~e", _;
    subj1_2: "~~e~est|~~~est", "~~e~et|~~~et";
    subj2_1: "~~e~te", derived;
    subj2_3: _, derived;
    subordinate_pres_1: "~~~e|~~%~e|~~%~", "~~%~n";
    subordinate_pres_2: "~~%~st", "~~%~t";
    subordinate_pres_3: "~~%~t", "~~%~n";
    subordinate_pret_1: "~~%~te", "~~%~ten";
    subordinate_pret_2: "~~%~test", "~~%~tet";
    subordinate_pret_3: "~~%~te", "~~%~ten";
    subordinate_subj1_1: "~~%~e|~~~e", "~~%~n";
    subordinate_subj1_2: "~~%~est|~~~est", "~~%~et|~~~et";
    subordinate_subj1_3: "~~%~e|~~~e", "~~%~n";
    subordinate_subj2_1: "~~%~te", _;
    subordinate_subj2_2: "~~%~test", "~~%~tet";
    subordinate_subj2_3: "~~%~te", "~~%~ten";
    imperative: "~~~e|~~e~|~~e~e", _;
    infinitive: "~~%~n";
    participle: "~~%~nd", "~ge~%~t";
    ),
    // Herüberkommen: 3 words (zupasskommen, abhandenkommen, herüberkommen).
    conjugation!("herüberkommen", 3, "~kommen", [auxiliary: Sein];
    pres_1: "komme ~", "kommen ~";
    pres_2: "kommst ~", "kommt ~";
    pret_1: "kam ~", "kamen ~";
    pret_2: "kamst ~", "kamt ~";
    subj1_1: "komme ~", _;
    subj1_2: "kommest ~", "kommet ~";
    subj2_1: "käme ~", "kämen ~";
    subj2_2: "kämest ~|kämst ~", "kämet ~|kämt ~";
    subj2_3: _, "kämen ~";
    subordinate_pres_1: "~komme", "~kommen";
    subordinate_pres_2: "~kommst", "~kommt";
    subordinate_pres_3: "~kommt", "~kommen";
    subordinate_pret_1: "~kam", "~kamen";
    subordinate_pret_2: "~kamst", "~kamt";
    subordinate_pret_3: "~kam", "~kamen";
    subordinate_subj1_1: "~komme", "~kommen";
    subordinate_subj1_2: "~kommest", "~kommet";
    subordinate_subj1_3: "~komme", "~kommen";
    subordinate_subj2_1: "~käme", "~kämen";
    subordinate_subj2_2: "~kämest|~kämst", "~kämet|~kämt";
    subordinate_subj2_3: "~käme", _;
    imperative: "komm ~|komme ~", _;
    infinitive: "~kommen";
    zu_infinitive: "~zukommen";
    participle: "~kommend", "~gekommen";
    ),
    // Radfahren: 3 words (radfahren, rückwärtsfahren, probefahren).
    conjugation!("radfahren", 3, "~fahren";
    pres_1: "fahre ~", "fahren ~";
    pres_2: "fährst ~", "fahrt ~";
    pres_3: "fährt ~", _;
    pret_1: "fuhr ~", "fuhren ~";
    pret_2: "fuhrst ~", "fuhrt ~";
    subj1_1: "fahre ~", _;
    subj1_2: "fahrest ~", "fahret ~";
    subj2_1: "führe ~", "führen ~";
    subj2_2: "führest ~", "führet ~";
    subj2_3: _, "führen ~";
    subordinate_pres_1: "~fahre", "~fahren";
    subordinate_pres_2: "~fährst", "~fahrt";
    subordinate_pres_3: "~fährt", "~fahren";
    subordinate_pret_1: "~fuhr", "~fuhren";
    subordinate_pret_2: "~fuhrst", "~fuhrt";
    subordinate_pret_3: "~fuhr", "~fuhren";
    subordinate_subj1_1: "~fahre", "~fahren";
    subordinate_subj1_2: "~fahrest", "~fahret";
    subordinate_subj1_3: "~fahre", "~fahren";
    subordinate_subj2_1: "~führe", "~führen";
    subordinate_subj2_2: "~führest", "~führet";
    subordinate_subj2_3: "~führe", _;
    imperative: "fahr ~", _;
    infinitive: "~fahren";
    zu_infinitive: "~zufahren";
    participle: "~fahrend", "~gefahren";
    ),
    // Bekennen: 3 words (erkennen, benennen, bekennen). Like Brennen, except in 1 cell: participle past.
    conjugation!("bekennen", 3, "~e~en", [auxiliary: Haben], like Brennen;
    participle: _, "~%~t";
    ),
    // Begegnen: 3 words (begegnen, entgegnen, unterzeichnen). Like Öffnen, except in 2 cells: zu_infinitive, participle past.
    conjugation!("begegnen", 3, "~n", like Öffnen;
    zu_infinitive: "z%~n";
    participle: _, "~t";
    ),
    // Kiesen: 2 words (erkiesen, kiesen). Like Kassieren, except in 20 cells: pres_1 sg, pres_2 sg, pres_2 pl, pret_1 sg, pret_1 pl, pret_2 sg, ….
    conjugation!("kiesen", 2, "~iesen", like Kassieren;
    stem participle_past: "~oren- like machen";
    pres_1: derived, _;
    pres_2: derived, derived;
    pret_1: "~or", "~oren";
    pret_2: "~orst", "~ort";
    subj1_1: derived, _;
    subj1_2: derived, derived;
    subj2_1: "~öre", "~ören";
    subj2_2: "~örest|~örst", "~öret|~ört";
    subj2_3: _, "~ören";
    subordinate_subj2_3: _, "~ören";
    imperative: derived, _;
    infinitive: "~iesen";
    zu_infinitive: derived;
    participle: derived, _;
    ),
];
