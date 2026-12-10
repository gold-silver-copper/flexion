//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ō`, `agitō`: the stem and `ō`). A stem in two pieces (`~i~iō`, `accipiō`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a conjugation whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~dōˇ`: `dēpendō`).

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~- like agitō\"`: the slot's cells are `agitō`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the conjugation's it is
/// like, or, in a conjugation like no other, derived):
/// `act_pres_1` (sg, pl)
/// `act_pres_2` (sg, pl)
/// `act_pres_3` (sg, pl)
/// `act_impf_1` (sg, pl)
/// `act_impf_2` (sg, pl)
/// `act_impf_3` (sg, pl)
/// `act_fut_1` (sg, pl)
/// `act_fut_2` (sg, pl)
/// `act_fut_3` (sg, pl)
/// `act_perf_1` (sg, pl)
/// `act_perf_2` (sg, pl)
/// `act_perf_3` (sg, pl)
/// `act_plup_1` (sg, pl)
/// `act_plup_2` (sg, pl)
/// `act_plup_3` (sg, pl)
/// `act_futp_1` (sg, pl)
/// `act_futp_2` (sg, pl)
/// `act_futp_3` (sg, pl)
/// `pass_pres_1` (sg, pl)
/// `pass_pres_2` (sg, pl)
/// `pass_pres_3` (sg, pl)
/// `pass_impf_1` (sg, pl)
/// `pass_impf_2` (sg, pl)
/// `pass_impf_3` (sg, pl)
/// `pass_fut_1` (sg, pl)
/// `pass_fut_2` (sg, pl)
/// `pass_fut_3` (sg, pl)
/// `pass_perf_1` (sg, pl)
/// `pass_perf_2` (sg, pl)
/// `pass_perf_3` (sg, pl)
/// `pass_plup_1` (sg, pl)
/// `pass_plup_2` (sg, pl)
/// `pass_plup_3` (sg, pl)
/// `pass_futp_1` (sg, pl)
/// `pass_futp_2` (sg, pl)
/// `pass_futp_3` (sg, pl)
/// `subjunctive_act_pres_1` (sg, pl)
/// `subjunctive_act_pres_2` (sg, pl)
/// `subjunctive_act_pres_3` (sg, pl)
/// `subjunctive_act_impf_1` (sg, pl)
/// `subjunctive_act_impf_2` (sg, pl)
/// `subjunctive_act_impf_3` (sg, pl)
/// `subjunctive_act_perf_1` (sg, pl)
/// `subjunctive_act_perf_2` (sg, pl)
/// `subjunctive_act_perf_3` (sg, pl)
/// `subjunctive_act_plup_1` (sg, pl)
/// `subjunctive_act_plup_2` (sg, pl)
/// `subjunctive_act_plup_3` (sg, pl)
/// `subjunctive_pass_pres_1` (sg, pl)
/// `subjunctive_pass_pres_2` (sg, pl)
/// `subjunctive_pass_pres_3` (sg, pl)
/// `subjunctive_pass_impf_1` (sg, pl)
/// `subjunctive_pass_impf_2` (sg, pl)
/// `subjunctive_pass_impf_3` (sg, pl)
/// `subjunctive_pass_perf_1` (sg, pl)
/// `subjunctive_pass_perf_2` (sg, pl)
/// `subjunctive_pass_perf_3` (sg, pl)
/// `subjunctive_pass_plup_1` (sg, pl)
/// `subjunctive_pass_plup_2` (sg, pl)
/// `subjunctive_pass_plup_3` (sg, pl)
/// `present_imperative_act` (sg, pl)
/// `present_imperative_pass` (sg, pl)
/// `future_imperative_act_2` (sg, pl)
/// `future_imperative_act_3` (sg, pl)
/// `future_imperative_pass_2` (sg, pl)
/// `future_imperative_pass_3` (sg, pl)
/// `infinitive_act` (pres, perf, fut)
/// `infinitive_pass` (pres, perf, fut)
/// `participle` (pres.act, perf.pass, fut.act, fut.pass)
/// `gerund` (nom, gen, dat, acc, abl, voc)
/// `supine` (nom, gen, dat, acc, abl, voc)
macro_rules! conjugation {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem indicative_act_pres_1_pl: $s1:tt;)?
     $(stem indicative_act_perf_1_sg: $s2:tt;)?
     $(stem supine_acc: $s3:tt;)?
     $(act_pres_1: $c0:tt, $c1:tt;)?
     $(act_pres_2: $c2:tt, $c3:tt;)?
     $(act_pres_3: $c4:tt, $c5:tt;)?
     $(act_impf_1: $c6:tt, $c7:tt;)?
     $(act_impf_2: $c8:tt, $c9:tt;)?
     $(act_impf_3: $c10:tt, $c11:tt;)?
     $(act_fut_1: $c12:tt, $c13:tt;)?
     $(act_fut_2: $c14:tt, $c15:tt;)?
     $(act_fut_3: $c16:tt, $c17:tt;)?
     $(act_perf_1: $c18:tt, $c19:tt;)?
     $(act_perf_2: $c20:tt, $c21:tt;)?
     $(act_perf_3: $c22:tt, $c23:tt;)?
     $(act_plup_1: $c24:tt, $c25:tt;)?
     $(act_plup_2: $c26:tt, $c27:tt;)?
     $(act_plup_3: $c28:tt, $c29:tt;)?
     $(act_futp_1: $c30:tt, $c31:tt;)?
     $(act_futp_2: $c32:tt, $c33:tt;)?
     $(act_futp_3: $c34:tt, $c35:tt;)?
     $(pass_pres_1: $c36:tt, $c37:tt;)?
     $(pass_pres_2: $c38:tt, $c39:tt;)?
     $(pass_pres_3: $c40:tt, $c41:tt;)?
     $(pass_impf_1: $c42:tt, $c43:tt;)?
     $(pass_impf_2: $c44:tt, $c45:tt;)?
     $(pass_impf_3: $c46:tt, $c47:tt;)?
     $(pass_fut_1: $c48:tt, $c49:tt;)?
     $(pass_fut_2: $c50:tt, $c51:tt;)?
     $(pass_fut_3: $c52:tt, $c53:tt;)?
     $(pass_perf_1: $c54:tt, $c55:tt;)?
     $(pass_perf_2: $c56:tt, $c57:tt;)?
     $(pass_perf_3: $c58:tt, $c59:tt;)?
     $(pass_plup_1: $c60:tt, $c61:tt;)?
     $(pass_plup_2: $c62:tt, $c63:tt;)?
     $(pass_plup_3: $c64:tt, $c65:tt;)?
     $(pass_futp_1: $c66:tt, $c67:tt;)?
     $(pass_futp_2: $c68:tt, $c69:tt;)?
     $(pass_futp_3: $c70:tt, $c71:tt;)?
     $(subjunctive_act_pres_1: $c72:tt, $c73:tt;)?
     $(subjunctive_act_pres_2: $c74:tt, $c75:tt;)?
     $(subjunctive_act_pres_3: $c76:tt, $c77:tt;)?
     $(subjunctive_act_impf_1: $c78:tt, $c79:tt;)?
     $(subjunctive_act_impf_2: $c80:tt, $c81:tt;)?
     $(subjunctive_act_impf_3: $c82:tt, $c83:tt;)?
     $(subjunctive_act_perf_1: $c84:tt, $c85:tt;)?
     $(subjunctive_act_perf_2: $c86:tt, $c87:tt;)?
     $(subjunctive_act_perf_3: $c88:tt, $c89:tt;)?
     $(subjunctive_act_plup_1: $c90:tt, $c91:tt;)?
     $(subjunctive_act_plup_2: $c92:tt, $c93:tt;)?
     $(subjunctive_act_plup_3: $c94:tt, $c95:tt;)?
     $(subjunctive_pass_pres_1: $c96:tt, $c97:tt;)?
     $(subjunctive_pass_pres_2: $c98:tt, $c99:tt;)?
     $(subjunctive_pass_pres_3: $c100:tt, $c101:tt;)?
     $(subjunctive_pass_impf_1: $c102:tt, $c103:tt;)?
     $(subjunctive_pass_impf_2: $c104:tt, $c105:tt;)?
     $(subjunctive_pass_impf_3: $c106:tt, $c107:tt;)?
     $(subjunctive_pass_perf_1: $c108:tt, $c109:tt;)?
     $(subjunctive_pass_perf_2: $c110:tt, $c111:tt;)?
     $(subjunctive_pass_perf_3: $c112:tt, $c113:tt;)?
     $(subjunctive_pass_plup_1: $c114:tt, $c115:tt;)?
     $(subjunctive_pass_plup_2: $c116:tt, $c117:tt;)?
     $(subjunctive_pass_plup_3: $c118:tt, $c119:tt;)?
     $(present_imperative_act: $c120:tt, $c121:tt;)?
     $(present_imperative_pass: $c122:tt, $c123:tt;)?
     $(future_imperative_act_2: $c124:tt, $c125:tt;)?
     $(future_imperative_act_3: $c126:tt, $c127:tt;)?
     $(future_imperative_pass_2: $c128:tt, $c129:tt;)?
     $(future_imperative_pass_3: $c130:tt, $c131:tt;)?
     $(infinitive_act: $c132:tt, $c133:tt, $c134:tt;)?
     $(infinitive_pass: $c135:tt, $c136:tt, $c137:tt;)?
     $(participle: $c138:tt, $c139:tt, $c140:tt, $c141:tt;)?
     $(gerund: $c142:tt, $c143:tt, $c144:tt, $c145:tt, $c146:tt, $c147:tt;)?
     $(supine: $c148:tt, $c149:tt, $c150:tt, $c151:tt, $c152:tt, $c153:tt;)?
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
                $(flexion::cell!($c74),)? "\t",
                $(flexion::cell!($c75),)? "\t",
                $(flexion::cell!($c76),)? "\t",
                $(flexion::cell!($c77),)? "\t",
                $(flexion::cell!($c78),)? "\t",
                $(flexion::cell!($c79),)? "\t",
                $(flexion::cell!($c80),)? "\t",
                $(flexion::cell!($c81),)? "\t",
                $(flexion::cell!($c82),)? "\t",
                $(flexion::cell!($c83),)? "\t",
                $(flexion::cell!($c84),)? "\t",
                $(flexion::cell!($c85),)? "\t",
                $(flexion::cell!($c86),)? "\t",
                $(flexion::cell!($c87),)? "\t",
                $(flexion::cell!($c88),)? "\t",
                $(flexion::cell!($c89),)? "\t",
                $(flexion::cell!($c90),)? "\t",
                $(flexion::cell!($c91),)? "\t",
                $(flexion::cell!($c92),)? "\t",
                $(flexion::cell!($c93),)? "\t",
                $(flexion::cell!($c94),)? "\t",
                $(flexion::cell!($c95),)? "\t",
                $(flexion::cell!($c96),)? "\t",
                $(flexion::cell!($c97),)? "\t",
                $(flexion::cell!($c98),)? "\t",
                $(flexion::cell!($c99),)? "\t",
                $(flexion::cell!($c100),)? "\t",
                $(flexion::cell!($c101),)? "\t",
                $(flexion::cell!($c102),)? "\t",
                $(flexion::cell!($c103),)? "\t",
                $(flexion::cell!($c104),)? "\t",
                $(flexion::cell!($c105),)? "\t",
                $(flexion::cell!($c106),)? "\t",
                $(flexion::cell!($c107),)? "\t",
                $(flexion::cell!($c108),)? "\t",
                $(flexion::cell!($c109),)? "\t",
                $(flexion::cell!($c110),)? "\t",
                $(flexion::cell!($c111),)? "\t",
                $(flexion::cell!($c112),)? "\t",
                $(flexion::cell!($c113),)? "\t",
                $(flexion::cell!($c114),)? "\t",
                $(flexion::cell!($c115),)? "\t",
                $(flexion::cell!($c116),)? "\t",
                $(flexion::cell!($c117),)? "\t",
                $(flexion::cell!($c118),)? "\t",
                $(flexion::cell!($c119),)? "\t",
                $(flexion::cell!($c120),)? "\t",
                $(flexion::cell!($c121),)? "\t",
                $(flexion::cell!($c122),)? "\t",
                $(flexion::cell!($c123),)? "\t",
                $(flexion::cell!($c124),)? "\t",
                $(flexion::cell!($c125),)? "\t",
                $(flexion::cell!($c126),)? "\t",
                $(flexion::cell!($c127),)? "\t",
                $(flexion::cell!($c128),)? "\t",
                $(flexion::cell!($c129),)? "\t",
                $(flexion::cell!($c130),)? "\t",
                $(flexion::cell!($c131),)? "\t",
                $(flexion::cell!($c132),)? "\t",
                $(flexion::cell!($c133),)? "\t",
                $(flexion::cell!($c134),)? "\t",
                $(flexion::cell!($c135),)? "\t",
                $(flexion::cell!($c136),)? "\t",
                $(flexion::cell!($c137),)? "\t",
                $(flexion::cell!($c138),)? "\t",
                $(flexion::cell!($c139),)? "\t",
                $(flexion::cell!($c140),)? "\t",
                $(flexion::cell!($c141),)? "\t",
                $(flexion::cell!($c142),)? "\t",
                $(flexion::cell!($c143),)? "\t",
                $(flexion::cell!($c144),)? "\t",
                $(flexion::cell!($c145),)? "\t",
                $(flexion::cell!($c146),)? "\t",
                $(flexion::cell!($c147),)? "\t",
                $(flexion::cell!($c148),)? "\t",
                $(flexion::cell!($c149),)? "\t",
                $(flexion::cell!($c150),)? "\t",
                $(flexion::cell!($c151),)? "\t",
                $(flexion::cell!($c152),)? "\t",
                $(flexion::cell!($c153),)? "\t",
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
                $(flexion::cell!($s2),)? "\t",
                $(flexion::cell!($s3),)? "\t",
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

/// What a conjugation adds after each pattern of the one it is like (`with "ˇ"`: `ˇ` after every pattern).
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

/// Every conjugation learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Conjugation {
    /// Like `agitō`: 2,489 words.
    Agitō,
    /// Like `modulor`: 332 words.
    Modulor,
    /// Like `habeō`: 228 words.
    Habeō,
    /// Like `ēvādō`: 222 words.
    Ēvādō,
    /// Like `mūniō`: 200 words.
    Mūniō,
    /// Like `compercō`: 150 words.
    Compercō,
    /// Like `quiēscō`: 127 words.
    Quiēscō,
    /// Like `minuō`: 73 words.
    Minuō,
    /// Like `olfaciō`: 51 words.
    Olfaciō,
    /// Like `dēpendō`: 45 words.
    Dēpendō,
    /// Like `teneō`: 40 words.
    Teneō,
    /// Like `compescō`: 39 words.
    Compescō,
    /// Like `cubō`: 38 words.
    Cubō,
    /// Like `accipiō`: 37 words.
    Accipiō,
    /// Like `prōdō`: 34 words.
    Prōdō,
    /// Like `circumscrībō`: 31 words.
    Circumscrībō,
    /// Like `petō`: 28 words.
    Petō,
    /// Like `vertō`: 28 words.
    Vertō,
    /// Like `labōrō`: 28 words.
    Labōrō,
    /// Like `perstringō`: 27 words.
    Perstringō,
    /// Like `obeō`: 27 words.
    Obeō,
    /// Like `mittō`: 26 words.
    Mittō,
    /// Like `excidō`: 25 words.
    Excidō,
    /// Like `dēdūcō`: 25 words.
    Dēdūcō,
    /// Like `moveō`: 25 words.
    Moveō,
    /// Like `repōnō`: 25 words.
    Repōnō,
    /// Like `coniungō`: 25 words.
    Coniungō,
    /// Like `gerō`: 25 words.
    Gerō,
    /// Like `tueor`: 23 words.
    Tueor,
    /// Like `effundō`: 22 words.
    Effundō,
    /// Like `madeō`: 22 words.
    Madeō,
    /// Like `impleō`: 21 words.
    Impleō,
    /// Like `mōlior`: 21 words.
    Mōlior,
    /// Like `dēpellō`: 20 words.
    Dēpellō,
    /// Like `exsarciō`: 20 words.
    Exsarciō,
    /// Like `solvō`: 20 words.
    Solvō,
    /// Like `ērigō`: 20 words.
    Ērigō,
    /// Like `pāscor`: 19 words.
    Pāscor,
    /// Like `ēgredior`: 19 words.
    Ēgredior,
    /// Like `cēdō`: 18 words.
    Cēdō,
    /// Like `ārdeō`: 18 words.
    Ārdeō,
    /// Like `prōferō`: 17 words.
    Prōferō,
    /// Like `dispiciō`: 17 words.
    Dispiciō,
    /// Like `trahō`: 17 words.
    Trahō,
    /// Like `corripiō`: 17 words.
    Corripiō,
    /// Like `compingō`: 17 words.
    Compingō,
    /// Like `sublinō`: 16 words.
    Sublinō,
    /// Like `accumbō`: 15 words.
    Accumbō,
    /// Like `coniciō`: 15 words.
    Coniciō,
    /// Like `micō`: 15 words.
    Micō,
    /// Like `nectō`: 14 words.
    Nectō,
    /// Like `tingō`: 14 words.
    Tingō,
    /// Like `sūmō`: 14 words.
    Sūmō,
    /// Like `intersaepiō`: 14 words.
    Intersaepiō,
    /// Like `autumnāscit`: 14 words.
    Autumnāscit,
    /// Like `feriō`: 14 words.
    Feriō,
    /// Like `dīcō`: 13 words.
    Dīcō,
    /// Like `ēvehō`: 13 words.
    Ēvehō,
    /// Like `cōnsequor`: 13 words.
    Cōnsequor,
    /// Like `īnsistō`: 13 words.
    Īnsistō,
    /// Like `contorqueō`: 13 words.
    Contorqueō,
    /// Like `illābor`: 12 words.
    Illābor,
    /// Like `obloquor`: 12 words.
    Obloquor,
    /// Like `exigō`: 12 words.
    Exigō,
    /// Like `scindō`: 12 words.
    Scindō,
    /// Like `intersum`: 12 words.
    Intersum,
    /// Like `dēpudet`: 12 words.
    Dēpudet,
    /// Like `contineō`: 12 words.
    Contineō,
    /// Like `tergeō`: 12 words.
    Tergeō,
    /// Like `prōruō`: 11 words.
    Prōruō,
    /// Like `cōnsulō`: 11 words.
    Cōnsulō,
    /// Like `fodiō`: 11 words.
    Fodiō,
    /// Like `dēfīgō`: 11 words.
    Dēfīgō,
    /// Like `ūtor`: 11 words.
    Ūtor,
    /// Like `extruō`: 11 words.
    Extruō,
    /// Like `abblandior`: 11 words.
    Abblandior,
    /// Like `neglegō`: 11 words.
    Neglegō,
    /// Like `attondeō`: 11 words.
    Attondeō,
    /// Like `calvor`: 11 words.
    Calvor,
    /// Like `cōnstruō`: 11 words.
    Cōnstruō,
    /// Like `inveniō`: 11 words.
    Inveniō,
    /// Like `operiō`: 11 words.
    Operiō,
    /// Like `dēpendeō`: 11 words.
    Dēpendeō,
    /// Like `serviō`: 11 words.
    Serviō,
    /// Like `ēveniō`: 10 words.
    Ēveniō,
    /// Like `fugiō`: 10 words.
    Fugiō,
    /// Like `terō`: 10 words.
    Terō,
    /// Like `irrumpō`: 10 words.
    Irrumpō,
    /// Like `cernō`: 10 words.
    Cernō,
    /// Like `percutiō`: 10 words.
    Percutiō,
    /// Like `legō`: 10 words.
    Legō,
    /// Like `fluō`: 10 words.
    Fluō,
    /// Like `contendō`: 9 words.
    Contendō,
    /// Like `sternō`: 9 words.
    Sternō,
    /// Like `opprimō`: 9 words.
    Opprimō,
    /// Like `dēmorior`: 9 words.
    Dēmorior,
    /// Like `obsideō`: 9 words.
    Obsideō,
    /// Like `īnsīdō`: 9 words.
    Īnsīdō,
    /// Like `clārēscō`: 9 words.
    Clārēscō,
    /// Like `excellō`: 8 words.
    Excellō,
    /// Like `pervincō`: 8 words.
    Pervincō,
    /// Like `coorior`: 8 words.
    Coorior,
    /// Like `dissiliō`: 8 words.
    Dissiliō,
    /// Like `immisceō`: 8 words.
    Immisceō,
    /// Like `interstinguō`: 8 words.
    Interstinguō,
    /// Like `cohaereō`: 8 words.
    Cohaereō,
    /// Like `pergō`: 8 words.
    Pergō,
    /// Like `dēfluō`: 8 words.
    Dēfluō,
    /// Like `cōnfugiō`: 8 words.
    Cōnfugiō,
    /// Like `concoquō`: 7 words.
    Concoquō,
    /// Like `cōnflīgō`: 7 words.
    Cōnflīgō,
    /// Like `videō`: 7 words.
    Videō,
    /// Like `comedō`: 7 words.
    Comedō,
    /// Like `capiō`: 7 words.
    Capiō,
    /// Like `augeō`: 7 words.
    Augeō,
    /// Like `ferveō`: 7 words.
    Ferveō,
    /// Like `peragō`: 7 words.
    Peragō,
    /// Like `īnserō`: 7 words.
    Īnserō,
    /// Like `cōnstō`: 7 words.
    Cōnstō,
    /// Like `innectō`: 7 words.
    Innectō,
    /// Like `exsorbeō`: 7 words.
    Exsorbeō,
    /// Like `ēdiscō`: 7 words.
    Ēdiscō,
    /// Like `abnuō`: 7 words.
    Abnuō,
    /// Like `ambigō`: 7 words.
    Ambigō,
    /// Like `colō`: 7 words.
    Colō,
    /// Like `adhērēscō`: 7 words.
    Adhērēscō,
    /// Like `fatīscō`: 6 words.
    Fatīscō,
    /// Like `advīvō`: 6 words.
    Advīvō,
    /// Like `gaudeō`: 6 words.
    Gaudeō,
    /// Like `cognōscō`: 6 words.
    Cognōscō,
    /// Like `eximō`: 6 words.
    Eximō,
    /// Like `sentiō`: 6 words.
    Sentiō,
    /// Like `deicō`: 6 words.
    Deicō,
    /// Like `adipīscor`: 6 words.
    Adipīscor,
    /// Like `maneō`: 6 words.
    Maneō,
    /// Like `occinō`: 6 words.
    Occinō,
    /// Like `contremīscō`: 6 words.
    Contremīscō,
    /// Like `incidō`: 6 words.
    Incidō,
    /// Like `astō`: 5 words.
    Astō,
    /// Like `vinciō`: 5 words.
    Vinciō,
    /// Like `pacīscor`: 5 words.
    Pacīscor,
    /// Like `clangō`: 5 words.
    Clangō,
    /// Like `caveō`: 5 words.
    Caveō,
    /// Like `relinquō`: 5 words.
    Relinquō,
    /// Like `sapiō`: 5 words.
    Sapiō,
    /// Like `hauriō`: 5 words.
    Hauriō,
    /// Like `effervēscō`: 5 words.
    Effervēscō,
    /// Like `comprehendō`: 4 words.
    Comprehendō,
    /// Like `patior`: 4 words.
    Patior,
    /// Like `fīō`: 4 words.
    Fīō,
    /// Like `abeō`: 4 words.
    Abeō,
    /// Like `ēvellō`: 4 words.
    Ēvellō,
    /// Like `currō`: 4 words.
    Currō,
    /// Like `nītor`: 4 words.
    Nītor,
    /// Like `circumsedeō`: 4 words.
    Circumsedeō,
    /// Like `comperiō`: 4 words.
    Comperiō,
    /// Like `adnītor`: 4 words.
    Adnītor,
    /// Like `frangō`: 4 words.
    Frangō,
    /// Like `fricō`: 4 words.
    Fricō,
    /// Like `mulceō`: 4 words.
    Mulceō,
    /// Like `sum`: 4 words.
    Sum,
    /// Like `cieō`: 4 words.
    Cieō,
    /// Like `stō`: 4 words.
    Stō,
    /// Like `dētorreō`: 4 words.
    Dētorreō,
    /// Like `clueō`: 3 words.
    Clueō,
    /// Like `vēnumdō`: 3 words.
    Vēnumdō,
    /// Like `adliciō`: 3 words.
    Adliciō,
    /// Like `dīluō`: 3 words.
    Dīluō,
    /// Like `misceō`: 3 words.
    Misceō,
    /// Like `iubeō`: 3 words.
    Iubeō,
    /// Like `fundō`: 3 words.
    Fundō,
    /// Like `scatō`: 3 words.
    Scatō,
    /// Like `explicō`: 3 words.
    Explicō,
    /// Like `dēfungor`: 3 words.
    Dēfungor,
    /// Like `fīdō`: 3 words.
    Fīdō,
    /// Like `libet`: 3 words.
    Libet,
    /// Like `coepī`: 3 words.
    Coepī,
    /// Like `dētergeō`: 3 words.
    Dētergeō,
    /// Like `sufferō`: 3 words.
    Sufferō,
    /// Like `antecapiō`: 3 words.
    Antecapiō,
    /// Like `commeminī`: 3 words.
    Commeminī,
    /// Like `superstō`: 3 words.
    Superstō,
    /// Like `gignō`: 3 words.
    Gignō,
    /// Like `assiliō`: 3 words.
    Assiliō,
    /// Like `tuor`: 3 words.
    Tuor,
    /// Like `iūxtāpōnō`: 3 words.
    Iūxtāpōnō,
    /// Like `praevehor`: 3 words.
    Praevehor,
    /// Like `adlavō`: 3 words.
    Adlavō,
    /// Like `ēvādō`: 2 words.
    Ēvādō2,
    /// Like `quaerō`: 2 words.
    Quaerō,
    /// Like `dīlūculat`: 2 words.
    Dīlūculat,
    /// Like `mergō`: 1 word.
    Mergō,
    /// Like `occurrō`: 1 word.
    Occurrō,
    /// Like `coerceo`: 1 word.
    Coerceo,
    /// Like `rēfert`: 1 word.
    Rēfert,
    /// Like `coemo`: 1 word.
    Coemo,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 196] = [
        Conjugation::Agitō,
        Conjugation::Modulor,
        Conjugation::Habeō,
        Conjugation::Ēvādō,
        Conjugation::Mūniō,
        Conjugation::Compercō,
        Conjugation::Quiēscō,
        Conjugation::Minuō,
        Conjugation::Olfaciō,
        Conjugation::Dēpendō,
        Conjugation::Teneō,
        Conjugation::Compescō,
        Conjugation::Cubō,
        Conjugation::Accipiō,
        Conjugation::Prōdō,
        Conjugation::Circumscrībō,
        Conjugation::Petō,
        Conjugation::Vertō,
        Conjugation::Labōrō,
        Conjugation::Perstringō,
        Conjugation::Obeō,
        Conjugation::Mittō,
        Conjugation::Excidō,
        Conjugation::Dēdūcō,
        Conjugation::Moveō,
        Conjugation::Repōnō,
        Conjugation::Coniungō,
        Conjugation::Gerō,
        Conjugation::Tueor,
        Conjugation::Effundō,
        Conjugation::Madeō,
        Conjugation::Impleō,
        Conjugation::Mōlior,
        Conjugation::Dēpellō,
        Conjugation::Exsarciō,
        Conjugation::Solvō,
        Conjugation::Ērigō,
        Conjugation::Pāscor,
        Conjugation::Ēgredior,
        Conjugation::Cēdō,
        Conjugation::Ārdeō,
        Conjugation::Prōferō,
        Conjugation::Dispiciō,
        Conjugation::Trahō,
        Conjugation::Corripiō,
        Conjugation::Compingō,
        Conjugation::Sublinō,
        Conjugation::Accumbō,
        Conjugation::Coniciō,
        Conjugation::Micō,
        Conjugation::Nectō,
        Conjugation::Tingō,
        Conjugation::Sūmō,
        Conjugation::Intersaepiō,
        Conjugation::Autumnāscit,
        Conjugation::Feriō,
        Conjugation::Dīcō,
        Conjugation::Ēvehō,
        Conjugation::Cōnsequor,
        Conjugation::Īnsistō,
        Conjugation::Contorqueō,
        Conjugation::Illābor,
        Conjugation::Obloquor,
        Conjugation::Exigō,
        Conjugation::Scindō,
        Conjugation::Intersum,
        Conjugation::Dēpudet,
        Conjugation::Contineō,
        Conjugation::Tergeō,
        Conjugation::Prōruō,
        Conjugation::Cōnsulō,
        Conjugation::Fodiō,
        Conjugation::Dēfīgō,
        Conjugation::Ūtor,
        Conjugation::Extruō,
        Conjugation::Abblandior,
        Conjugation::Neglegō,
        Conjugation::Attondeō,
        Conjugation::Calvor,
        Conjugation::Cōnstruō,
        Conjugation::Inveniō,
        Conjugation::Operiō,
        Conjugation::Dēpendeō,
        Conjugation::Serviō,
        Conjugation::Ēveniō,
        Conjugation::Fugiō,
        Conjugation::Terō,
        Conjugation::Irrumpō,
        Conjugation::Cernō,
        Conjugation::Percutiō,
        Conjugation::Legō,
        Conjugation::Fluō,
        Conjugation::Contendō,
        Conjugation::Sternō,
        Conjugation::Opprimō,
        Conjugation::Dēmorior,
        Conjugation::Obsideō,
        Conjugation::Īnsīdō,
        Conjugation::Clārēscō,
        Conjugation::Excellō,
        Conjugation::Pervincō,
        Conjugation::Coorior,
        Conjugation::Dissiliō,
        Conjugation::Immisceō,
        Conjugation::Interstinguō,
        Conjugation::Cohaereō,
        Conjugation::Pergō,
        Conjugation::Dēfluō,
        Conjugation::Cōnfugiō,
        Conjugation::Concoquō,
        Conjugation::Cōnflīgō,
        Conjugation::Videō,
        Conjugation::Comedō,
        Conjugation::Capiō,
        Conjugation::Augeō,
        Conjugation::Ferveō,
        Conjugation::Peragō,
        Conjugation::Īnserō,
        Conjugation::Cōnstō,
        Conjugation::Innectō,
        Conjugation::Exsorbeō,
        Conjugation::Ēdiscō,
        Conjugation::Abnuō,
        Conjugation::Ambigō,
        Conjugation::Colō,
        Conjugation::Adhērēscō,
        Conjugation::Fatīscō,
        Conjugation::Advīvō,
        Conjugation::Gaudeō,
        Conjugation::Cognōscō,
        Conjugation::Eximō,
        Conjugation::Sentiō,
        Conjugation::Deicō,
        Conjugation::Adipīscor,
        Conjugation::Maneō,
        Conjugation::Occinō,
        Conjugation::Contremīscō,
        Conjugation::Incidō,
        Conjugation::Astō,
        Conjugation::Vinciō,
        Conjugation::Pacīscor,
        Conjugation::Clangō,
        Conjugation::Caveō,
        Conjugation::Relinquō,
        Conjugation::Sapiō,
        Conjugation::Hauriō,
        Conjugation::Effervēscō,
        Conjugation::Comprehendō,
        Conjugation::Patior,
        Conjugation::Fīō,
        Conjugation::Abeō,
        Conjugation::Ēvellō,
        Conjugation::Currō,
        Conjugation::Nītor,
        Conjugation::Circumsedeō,
        Conjugation::Comperiō,
        Conjugation::Adnītor,
        Conjugation::Frangō,
        Conjugation::Fricō,
        Conjugation::Mulceō,
        Conjugation::Sum,
        Conjugation::Cieō,
        Conjugation::Stō,
        Conjugation::Dētorreō,
        Conjugation::Clueō,
        Conjugation::Vēnumdō,
        Conjugation::Adliciō,
        Conjugation::Dīluō,
        Conjugation::Misceō,
        Conjugation::Iubeō,
        Conjugation::Fundō,
        Conjugation::Scatō,
        Conjugation::Explicō,
        Conjugation::Dēfungor,
        Conjugation::Fīdō,
        Conjugation::Libet,
        Conjugation::Coepī,
        Conjugation::Dētergeō,
        Conjugation::Sufferō,
        Conjugation::Antecapiō,
        Conjugation::Commeminī,
        Conjugation::Superstō,
        Conjugation::Gignō,
        Conjugation::Assiliō,
        Conjugation::Tuor,
        Conjugation::Iūxtāpōnō,
        Conjugation::Praevehor,
        Conjugation::Adlavō,
        Conjugation::Ēvādō2,
        Conjugation::Quaerō,
        Conjugation::Dīlūculat,
        Conjugation::Mergō,
        Conjugation::Occurrō,
        Conjugation::Coerceo,
        Conjugation::Rēfert,
        Conjugation::Coemo,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 196] = [
    // Agitō: 2,489 words (līberō, radiō, digitō, mundō, abaliēnō, picō).
    conjugation!("agitō", 2489, "~ō";
    stem lemma: "~- like agitō";
    stem indicative_act_pres_1_pl: "~- like agitō";
    stem indicative_act_perf_1_sg: "~āv- like agitō";
    stem supine_acc: "~āt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Modulor: 332 words (for, cōnor, minor, māchinor, vōciferor, lupor).
    conjugation!("modulor", 332, "~or";
    stem lemma: "~- like modulor";
    stem indicative_act_perf_1_sg: "~āt- like modulor";
    stem supine_acc: "~āt- like modulor";
    act_pres_1: _, "~āmur";
    act_impf_1: "~ābar", "~ābāmur";
    act_impf_2: "~ābāris|~ābāre", "~ābāminī";
    act_impf_3: "~ābātur", "~ābantur";
    act_fut_1: "~ābor", "~ābimur";
    act_fut_2: "~āberis|~ābere", "~ābiminī";
    act_fut_3: "~ābitur", _;
    subjunctive_act_pres_3: "~ētur", _;
    future_imperative_act_2: "~ātor", _;
    participle: "~āns", _, _, "~andus";
    gerund: _, "~andī", "~andō", "~andum", _, _;
    ),
    // Habeō: 228 words (abarceō, abhorreō, moneō, aveō, oleō, praebeō).
    conjugation!("habeō", 228, "~eō";
    stem lemma: "~- like habeō";
    stem indicative_act_pres_1_pl: "~- like habeō";
    stem indicative_act_perf_1_sg: "~u- like agitō";
    stem supine_acc: "~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ēvādō: 222 words (ferō, eō, edō, agō, frīgēscō, emō).
    conjugation!("ēvādō", 222, "~ō";
    stem lemma: "~- like agō";
    stem indicative_act_pres_1_pl: "~- like agō";
    stem indicative_act_perf_1_sg: "~s- like agitō";
    stem supine_acc: "~t- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Mūniō: 200 words (fīniō, hirriō, poliō, audiō, odiō, liniō).
    conjugation!("mūniō", 200, "~iō";
    stem lemma: "~- like mūniō";
    stem indicative_act_pres_1_pl: "~- like mūniō";
    stem indicative_act_perf_1_sg: "~īv- like mūniō";
    stem supine_acc: "~īt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Compercō: 150 words (albēscō, grandēscō, mānēscō, cornēscō, crūdēscō, vigēscō). Like Ēvādō, except in 9 cells: pass_perf_1 sg, present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, infinitive_act fut, ….
    conjugation!("compercō", 150, "~cō", like Ēvādō;
    stem lemma: "~c- like compercō";
    stem indicative_act_pres_1_pl: "~c- like compercō";
    pass_perf_1: derived, _;
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, derived;
    infinitive_pass: _, derived, _;
    participle: _, derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Quiēscō: 127 words (crēscō, dēcrēscō, accrēscō, concrēscō, incrēscō, acquiēscō).
    conjugation!("quiēscō", 127, "~scō";
    stem lemma: "~sc- like agō";
    stem indicative_act_pres_1_pl: "~sc- like agō";
    stem indicative_act_perf_1_sg: "~v- like mūniō";
    stem supine_acc: "~t- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Minuō: 73 words (minuō, futuō, innuō, spuō, annuō, cōnfutuō). Like Habeō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("minuō", 73, "~uō", like Habeō;
    stem lemma: "~u- like compercō";
    stem indicative_act_pres_1_pl: "~u- like minuō";
    stem supine_acc: "~ūt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Olfaciō: 51 words (faciō, satisfaciō, candefaciō, abolēfaciō, labefaciō, tumefaciō).
    conjugation!("olfaciō", 51, "~aciō";
    stem lemma: "~- like faciō";
    stem indicative_act_pres_1_pl: "~- like faciō";
    stem indicative_act_perf_1_sg: "~ēc- like agitō";
    stem supine_acc: "~act- like agitō";
    future_imperative_act_3: derived, _;
    future_imperative_pass_2: _, "~ītōte";
    future_imperative_pass_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Dēpendō: 45 words (comprehendō, dēpendō, expandō, pendō, suspendō, accendō). Like Excidō with `ˇ` after each pattern.
    conjugation!("dēpendō", 45, "~dōˇ", like Excidō with "ˇ";
    ),
    // Teneō: 40 words (doceō, recēnseō, cēnseō, sorbeō, teneō, taedeō). Like Habeō.
    conjugation!("teneō", 40, "~eō", like Habeō;
    stem supine_acc: "~t- like agitō";
    ),
    // Compescō: 39 words (alō, volō, mālō, molō, parcō, tremō). Like Ēvādō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("compescō", 39, "~ō", like Ēvādō;
    stem lemma: "~- like compercō";
    stem indicative_act_pres_1_pl: "~- like compercō";
    stem indicative_act_perf_1_sg: "~u- like agitō";
    stem supine_acc: "~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cubō: 38 words (vetō, domō, incubō, tonō, votō, cubō). Like Agitō, except in 5 cells: pass_pres_2 sg, pass_impf_2 sg, pass_fut_2 sg, subjunctive_pass_pres_2 sg, subjunctive_pass_impf_2 sg.
    conjugation!("cubō", 38, "~ō", like Agitō;
    stem indicative_act_perf_1_sg: "~u- like agitō";
    stem supine_acc: "~it- like agitō";
    pass_pres_2: "~āris", _;
    pass_impf_2: "~ābāris", _;
    pass_fut_2: "~āberis", _;
    subjunctive_pass_pres_2: "~ēris", _;
    subjunctive_pass_impf_2: "~ārēris", _;
    ),
    // Accipiō: 37 words (praeficiō, accipiō, recipiō, suscipiō, prōficiō, interficiō).
    conjugation!("accipiō", 37, "~i~iō";
    stem lemma: "~i~- like accipiō";
    stem indicative_act_pres_1_pl: "~i~i- like accipiō";
    stem indicative_act_perf_1_sg: "~ē~- like agitō";
    stem supine_acc: "~e~t- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Prōdō: 34 words (abdō, vēndō, dēdō, bibō, dīdō, condō). Like Compescō.
    conjugation!("prōdō", 34, "~ō", like Compescō;
    stem indicative_act_perf_1_sg: "~id- like agitō";
    ),
    // Circumscrībō: 31 words (prōscrībō, bubō, nūbō, scrībō, dēscrībō, trānscrībō).
    conjugation!("circumscrībō", 31, "~bō";
    stem lemma: "~b- like compercō";
    stem indicative_act_pres_1_pl: "~b- like compercō";
    stem indicative_act_perf_1_sg: "~ps- like agitō";
    stem supine_acc: "~pt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Petō: 28 words (petō, impetō, competō, rūdō, ābaetō, appetō). Like Compescō.
    conjugation!("petō", 28, "~ō", like Compescō;
    stem indicative_act_perf_1_sg: "~īv- like mūniō";
    stem supine_acc: "~īt- like agitō";
    ),
    // Vertō: 28 words (vortō, vertō, ābītō, bētō, invertō, convertō).
    conjugation!("vertō", 28, "~tō";
    stem lemma: "~t- like compercō";
    stem indicative_act_pres_1_pl: "~t- like compercō";
    stem indicative_act_perf_1_sg: "~t- like agitō";
    stem supine_acc: "~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Labōrō: 28 words (abambulō, labōrō, abortō, cursō, abequitō, lāpsō). Like Agitō, except in 26 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("labōrō", 28, "~ō", like Agitō;
    stem supine_acc: "~āt- like labōrō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~ātor", _;
    infinitive_act: "~āre", _, _;
    participle: _, _, _, "~andum";
    ),
    // Perstringō: 27 words (cōnfingō, dēpingō, effingō, fingō, pingō, stringō).
    conjugation!("perstringō", 27, "~ingō";
    stem lemma: "~ing- like compercō";
    stem indicative_act_pres_1_pl: "~ing- like compercō";
    stem indicative_act_perf_1_sg: "~īnx- like agitō";
    stem supine_acc: "~ict- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Obeō: 27 words (adeō, dispereō, exeō, queō, ineō, intereō).
    conjugation!("obeō", 27, "~eō";
    stem lemma: "~- like obeō";
    stem indicative_act_pres_1_pl: "~- like obeō";
    stem indicative_act_perf_1_sg: "~- like obeō";
    stem supine_acc: "~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Mittō: 26 words (mittō, prōmittō, āmittō, committō, admittō, remittō).
    conjugation!("mittō", 26, "~ittō";
    stem lemma: "~itt- like compercō";
    stem indicative_act_pres_1_pl: "~itt- like compercō";
    stem indicative_act_perf_1_sg: "~īs- like agitō";
    stem supine_acc: "~iss- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Excidō: 25 words (sīdō, dēcidō, comprēndō, prēndō, reprēndō, intercidō).
    conjugation!("excidō", 25, "~dō";
    stem lemma: "~d- like compercō";
    stem indicative_act_pres_1_pl: "~d- like compercō";
    stem indicative_act_perf_1_sg: "~d- like agitō";
    stem supine_acc: "~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Dēdūcō: 25 words (abdūcō, trādūcō, prōdūcō, condūcō, ēdūcō, dēdūcō).
    conjugation!("dēdūcō", 25, "~ūcō";
    stem lemma: "~ūc- like dēdūcō";
    stem indicative_act_pres_1_pl: "~ūc- like compercō";
    stem indicative_act_perf_1_sg: "~ūx- like agitō";
    stem supine_acc: "~uct- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Moveō: 25 words (foveō, moveō, voveō, removeō, admoveō, āmoveō).
    conjugation!("moveō", 25, "~oveō";
    stem lemma: "~ov- like moveō";
    stem indicative_act_pres_1_pl: "~ov- like moveō";
    stem indicative_act_perf_1_sg: "~ōv- like agitō";
    stem supine_acc: "~ōt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Repōnō: 25 words (pōnō, expōnō, oppōnō, antepōnō, prōpōnō, dēpōnō).
    conjugation!("repōnō", 25, "~ōnō";
    stem lemma: "~ōn- like compercō";
    stem indicative_act_pres_1_pl: "~ōn- like compercō";
    stem indicative_act_perf_1_sg: "~os- like repōnō";
    pass_perf_1: "~ostus sum", _;
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, "~ositūrum esse|~ostūrum esse";
    infinitive_pass: _, "~ositum esse|~ostum esse", "~ositum īrī|~ostum īrī";
    participle: _, "~ositus|~ostus", "~ositūrus|~ostūrus", _;
    gerund: _, _, _, _, derived, _;
    supine: _, _, _, "~ositum|~ostum", "~ositū|~ostū", _;
    ),
    // Coniungō: 25 words (ēmungō, pungō, compungō, interpungō, iungō, adiungō).
    conjugation!("coniungō", 25, "~u~gō";
    stem lemma: "~u~g- like compercō";
    stem indicative_act_pres_1_pl: "~u~g- like compercō";
    stem indicative_act_perf_1_sg: "~ū~x- like agitō";
    stem supine_acc: "~ū~ct- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Gerō: 25 words (gerō, requīrō, inquīrō, ēgerō, conquīrō, aggerō).
    conjugation!("gerō", 25, "~rō";
    stem lemma: "~r- like compercō";
    stem indicative_act_pres_1_pl: "~r- like compercō";
    stem indicative_act_perf_1_sg: "~ss- like agitō";
    stem supine_acc: "~st- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Tueor: 23 words (polliceor, fateor, cōnfiteor, vereor, reor, intueor). Like Modulor, except in 19 cells: act_pres_1 pl, act_impf_1 sg, act_impf_1 pl, act_impf_2 sg, act_impf_2 pl, act_impf_3 sg, ….
    conjugation!("tueor", 23, "~eor", like Modulor;
    stem lemma: "~- like tueor";
    stem indicative_act_perf_1_sg: "~it- like modulor";
    stem supine_acc: "~it- like modulor";
    act_pres_1: _, "~ēmur";
    act_impf_1: "~ēbar", "~ēbāmur";
    act_impf_2: "~ēbāris|~ēbāre", "~ēbāminī";
    act_impf_3: "~ēbātur", "~ēbantur";
    act_fut_1: "~ēbor", "~ēbimur";
    act_fut_2: "~ēberis|~ēbere", "~ēbiminī";
    act_fut_3: "~ēbitur", _;
    subjunctive_act_pres_3: "~eātur", _;
    future_imperative_act_2: "~ētor", _;
    participle: "~ēns", _, _, "~endus";
    gerund: _, "~endī", "~endō", "~endum", _, _;
    ),
    // Effundō: 22 words (profundō, cōnfundō, īnfundō, tundō, obtundō, effundō).
    conjugation!("effundō", 22, "~undō";
    stem lemma: "~und- like compercō";
    stem indicative_act_pres_1_pl: "~und- like compercō";
    stem indicative_act_perf_1_sg: "~ūd- like agitō";
    stem supine_acc: "~ūs- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Madeō: 22 words (studeō, egeō, pāreō, horreō, doleō, vegeō). Like Habeō, except in 27 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("madeō", 22, "~eō", like Habeō;
    stem indicative_act_pres_1_pl: "~- like madeō";
    stem supine_acc: "~it- like labōrō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_act_3: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~ētor", _;
    infinitive_act: "~ēre", _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Impleō: 21 words (dēleō, expleō, neō, fleō, adimpleō, compleō). Like Habeō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("impleō", 21, "~eō", like Habeō;
    stem lemma: "~- like moveō";
    stem indicative_act_pres_1_pl: "~- like moveō";
    stem indicative_act_perf_1_sg: "~ēv- like mūniō";
    stem supine_acc: "~ēt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Mōlior: 21 words (dēmōlior, mōlior, mentior, partior, ōrdior, blandior). Like Modulor, except in 19 cells: act_pres_1 pl, act_impf_1 sg, act_impf_1 pl, act_impf_2 sg, act_impf_2 pl, act_impf_3 sg, ….
    conjugation!("mōlior", 21, "~ior", like Modulor;
    stem lemma: "~- like mōlior";
    stem indicative_act_perf_1_sg: "~īt- like modulor";
    stem supine_acc: "~īt- like modulor";
    act_pres_1: _, "~īmur";
    act_impf_1: "~iēbar", "~iēbāmur";
    act_impf_2: "~iēbāris|~iēbāre", "~iēbāminī";
    act_impf_3: "~iēbātur", "~iēbantur";
    act_fut_1: "~iar", "~iēmur";
    act_fut_2: "~iēris|~iēre", "~iēminī";
    act_fut_3: "~iētur", _;
    subjunctive_act_pres_3: "~iātur", _;
    future_imperative_act_2: "~ītor", _;
    participle: "~iēns", _, _, "~iendus|~iundus";
    gerund: _, "~iendī", "~iendō", "~iendum", _, _;
    ),
    // Dēpellō: 20 words (pellō, vellō, appellō, dēpellō, prōpellō, repellō).
    conjugation!("dēpellō", 20, "~e~lō";
    stem lemma: "~e~l- like compercō";
    stem indicative_act_pres_1_pl: "~e~l- like compercō";
    stem indicative_act_perf_1_sg: "~u~- like agitō";
    stem supine_acc: "~u~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Exsarciō: 20 words (crociō, saciō, farciō, effarciō, sarciō, suffulciō). Like Ēvādō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("exsarciō", 20, "~ciō", like Ēvādō;
    stem lemma: "~c- like mūniō";
    stem indicative_act_pres_1_pl: "~c- like mūniō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Solvō: 20 words (volvō, solvō, ēvolvō, convolvō, dissolvō, resolvō).
    conjugation!("solvō", 20, "~vō";
    stem lemma: "~v- like compercō";
    stem indicative_act_pres_1_pl: "~v- like minuō";
    stem indicative_act_perf_1_sg: "~v- like agitō";
    stem supine_acc: "~ūt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ērigō: 20 words (adigō, dīrigō, ērigō, dīligō, redigō, intelligō).
    conjugation!("ērigō", 20, "~igō";
    stem lemma: "~ig- like compercō";
    stem indicative_act_pres_1_pl: "~ig- like compercō";
    stem indicative_act_perf_1_sg: "~ēx- like agitō";
    stem supine_acc: "~ēct- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Pāscor: 19 words (ulcīscor, īrāscor, nāscor, vēscor, aborīscor, oblīvīscor). Like Modulor, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("pāscor", 19, "~scor", like Modulor;
    stem lemma: "~sc- like nāscor";
    stem indicative_act_pres_1_pl: "~sc- like nāscor";
    stem indicative_act_perf_1_sg: "~t- like modulor";
    stem supine_acc: "~t- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ēgredior: 19 words (ēgredior, gradior, aggredior, trānsgredior, antegredior, congredior). Like Modulor, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("ēgredior", 19, "~dior", like Modulor;
    stem lemma: "~d- like ēgredior";
    stem indicative_act_pres_1_pl: "~di- like ēgredior";
    stem indicative_act_perf_1_sg: "~ss- like modulor";
    stem supine_acc: "~ss- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cēdō: 18 words (cēdō, discēdō, concēdō, excēdō, prōcēdō, retrōcēdō).
    conjugation!("cēdō", 18, "~ēdō";
    stem lemma: "~ēd- like compercō";
    stem indicative_act_pres_1_pl: "~ēd- like compercō";
    stem indicative_act_perf_1_sg: "~ess- like agitō";
    stem supine_acc: "~ess- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ārdeō: 18 words (audeō, ārdeō, rīdeō, persuādeō, subrīdeō, suādeō). Like Ēvādō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("ārdeō", 18, "~deō", like Ēvādō;
    stem lemma: "~d- like moveō";
    stem indicative_act_pres_1_pl: "~d- like moveō";
    stem supine_acc: "~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Prōferō: 17 words (praeferō, īnferō, adferō, auferō, cōnferō, afferō).
    conjugation!("prōferō", 17, "~ferō";
    stem lemma: "~fer- like referō";
    stem indicative_act_pres_1_pl: "~fer- like referō";
    stem indicative_act_perf_1_sg: "~tul- like agitō";
    stem supine_acc: "~lāt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Dispiciō: 17 words (perspiciō, retrōspiciō, aspiciō, respiciō, cōnspiciō, suspiciō).
    conjugation!("dispiciō", 17, "~iciō";
    stem lemma: "~ic- like accipiō";
    stem indicative_act_pres_1_pl: "~ici- like accipiō";
    stem indicative_act_perf_1_sg: "~ex- like agitō";
    stem supine_acc: "~ect- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Trahō: 17 words (extrahō, trahō, abstrahō, subtrahō, attrahō, circumtrahō).
    conjugation!("trahō", 17, "~ahō";
    stem lemma: "~ah- like compercō";
    stem indicative_act_pres_1_pl: "~ah- like compercō";
    stem indicative_act_perf_1_sg: "~āx- like agitō";
    stem supine_acc: "~act- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Corripiō: 17 words (ēripiō, abripiō, dēripiō, alliciō, arripiō, dīripiō). Like Accipiō.
    conjugation!("corripiō", 17, "~i~iō", like Accipiō;
    stem indicative_act_perf_1_sg: "~i~u- like agitō";
    ),
    // Compingō: 17 words (attingō, contingō, impingō, adtingō, compingō, cōnfringō). Like Perstringō.
    conjugation!("compingō", 17, "~ingō", like Perstringō;
    stem indicative_act_perf_1_sg: "~ēg- like agitō";
    stem supine_acc: "~āct- like agitō";
    ),
    // Sublinō: 16 words (sinō, linō, dēsinō, oblinō, collinō, perlinō).
    conjugation!("sublinō", 16, "~inō";
    stem lemma: "~in- like compercō";
    stem indicative_act_pres_1_pl: "~in- like compercō";
    stem indicative_act_perf_1_sg: "~ēv- like agitō";
    stem supine_acc: "~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Accumbō: 15 words (recumbō, dēlambō, accumbō, adcumbō, succumbō, prōcumbō).
    conjugation!("accumbō", 15, "~m~ō";
    stem lemma: "~m~- like compercō";
    stem indicative_act_pres_1_pl: "~m~- like compercō";
    stem indicative_act_perf_1_sg: "~~u- like agitō";
    stem supine_acc: "~~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Coniciō: 15 words (iniciō, subiciō, adiciō, dēiciō, intericiō, trāiciō). Like Accipiō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("coniciō", 15, "~~iō", like Accipiō;
    stem lemma: "~~- like accipiō";
    stem indicative_act_pres_1_pl: "~~i- like accipiō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Micō: 15 words (sonō, personō, micō, plicō, intonō, increpō). Like Cubō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("micō", 15, "~ō", like Cubō;
    stem lemma: "~- like agitō";
    stem indicative_act_pres_1_pl: "~- like agitō";
    stem supine_acc: "~āt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Nectō: 14 words (flectō, reflectō, pectō, plectō, nectō, afflectō).
    conjugation!("nectō", 14, "~ctō";
    stem lemma: "~ct- like compercō";
    stem indicative_act_pres_1_pl: "~ct- like compercō";
    stem indicative_act_perf_1_sg: "~x- like agitō";
    stem supine_acc: "~x- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Tingō: 14 words (lingō, cingō, accingō, circumcingō, incingō, recingō).
    conjugation!("tingō", 14, "~i~gō";
    stem lemma: "~i~g- like compercō";
    stem indicative_act_pres_1_pl: "~i~g- like compercō";
    stem indicative_act_perf_1_sg: "~ī~x- like agitō";
    stem supine_acc: "~ī~ct- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Sūmō: 14 words (prōmō, dēmō, sūmō, cōnsūmō, resūmō, assūmō). Like Compescō.
    conjugation!("sūmō", 14, "~ō", like Compescō;
    stem indicative_act_perf_1_sg: "~ps- like agitō";
    stem supine_acc: "~pt- like agitō";
    ),
    // Intersaepiō: 14 words (saepiō, speciō, sēpiō, reperiō, praesaepiō, cōnsaepiō). Like Mūniō.
    conjugation!("intersaepiō", 14, "~iō", like Mūniō;
    stem indicative_act_perf_1_sg: "~s- like agitō";
    stem supine_acc: "~t- like agitō";
    ),
    // Autumnāscit: 14 words (vesperāscit, cōnfit, pluit, advesperāscit, ningit, compluit).
    conjugation!("autumnāscit", 14, "~it";
    act_pres_1: "~it", _;
    act_pres_3: "~it", _;
    act_impf_3: "~ēbat", _;
    act_fut_3: "~et", _;
    pass_pres_3: "~itur", _;
    pass_impf_3: "~ēbātur", _;
    pass_fut_3: "~ētur", _;
    subjunctive_act_pres_3: "~at", _;
    subjunctive_act_impf_3: "~eret", _;
    subjunctive_pass_pres_3: "~ātur", _;
    subjunctive_pass_impf_3: "~erētur", _;
    future_imperative_act_3: "~itō", _;
    future_imperative_pass_3: "~itor", _;
    infinitive_act: "~ere", _, _;
    infinitive_pass: "~ī", _, _;
    participle: "~ēns", _, _, "~endum";
    gerund: _, "~endī", "~endō", "~endum", _, _;
    ),
    // Feriō: 14 words (bombiō, ūniō, feriō, absiliō, ambiō, salliō). Like Mūniō.
    conjugation!("feriō", 14, "~iō", like Mūniō;
    stem indicative_act_perf_1_sg: "~i- like agitō";
    ),
    // Dīcō: 13 words (abdīcō, dīcō, addīcō, interdīcō, maledīcō, benedīcō).
    conjugation!("dīcō", 13, "~īcō";
    stem lemma: "~īc- like dēdūcō";
    stem indicative_act_pres_1_pl: "~īc- like compercō";
    stem indicative_act_perf_1_sg: "~īx- like agitō";
    stem supine_acc: "~ict- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ēvehō: 13 words (vehō, advehō, āvehō, convehō, dēvehō, prōvehō). Like Ērigō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("ēvehō", 13, "~ehō", like Ērigō;
    stem lemma: "~eh- like compercō";
    stem indicative_act_pres_1_pl: "~eh- like compercō";
    stem supine_acc: "~ect- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cōnsequor: 13 words (sequor, līquor, prōsequor, persequor, adsequor, assequor). Like Modulor, except in 6 cells: future_imperative_act_3 sg, infinitive_act fut, participle fut.act, gerund abl, supine acc, supine abl.
    conjugation!("cōnsequor", 13, "~quor", like Modulor;
    stem lemma: "~qu- like cōnsequor";
    stem indicative_act_pres_1_pl: "~qu- like cōnsequor";
    stem indicative_act_perf_1_sg: "~- like cōnsequor";
    future_imperative_act_3: derived, _;
    infinitive_act: _, _, "~cūtūrum esse|~quūtūrum esse";
    participle: _, _, "~cūtūrus|~quūtūrus", _;
    gerund: _, _, _, _, derived, _;
    supine: _, _, _, "~cūtum|~quūtum", "~cūtū|~quūtū", _;
    ),
    // Īnsistō: 13 words (cōnsistō, dēsistō, existō, persistō, resistō, subsistō).
    conjugation!("īnsistō", 13, "~~s~ō";
    stem lemma: "~~s~- like īnsistō";
    stem indicative_act_pres_1_pl: "~~s~- like īnsistō";
    stem indicative_act_perf_1_sg: "~t~~- like agitō";
    future_imperative_act_3: derived, _;
    infinitive_act: _, _, "~t~~ūrum esse";
    infinitive_pass: _, "~t~~um esse", _;
    participle: _, "~t~~um", _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Contorqueō: 13 words (torqueō, extorqueō, attorqueō, circumtorqueō, dētorqueō, contorqueō). Like Ēvādō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("contorqueō", 13, "~queō", like Ēvādō;
    stem lemma: "~qu- like moveō";
    stem indicative_act_pres_1_pl: "~qu- like moveō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Illābor: 12 words (lābor, collābor, dēlābor, conlābor, dīlābor, ēlābor). Like Modulor, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("illābor", 12, "~bor", like Modulor;
    stem lemma: "~b- like cōnsequor";
    stem indicative_act_pres_1_pl: "~b- like illābor";
    stem indicative_act_perf_1_sg: "~ps- like modulor";
    stem supine_acc: "~ps- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Obloquor: 12 words (loquor, alloquor, circumloquor, colloquor, ēloquor, interloquor). Like Cōnsequor, except in 1 cell: participle fut.act.
    conjugation!("obloquor", 12, "~quor", like Cōnsequor;
    stem indicative_act_perf_1_sg: "~cūt- like modulor";
    stem supine_acc: "~cūt- like modulor";
    participle: _, _, derived, _;
    ),
    // Exigō: 12 words (abigō, trānsigō, colligō, ēligō, exigō, sēligō). Like Ērigō.
    conjugation!("exigō", 12, "~igō", like Ērigō;
    stem indicative_act_perf_1_sg: "~ēg- like agitō";
    stem supine_acc: "~āct- like agitō";
    ),
    // Scindō: 12 words (rescindō, scindō, abscindō, pandō, interscindō, findō). Like Excidō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("scindō", 12, "~ndō", like Excidō;
    stem lemma: "~nd- like compercō";
    stem indicative_act_pres_1_pl: "~nd- like compercō";
    stem supine_acc: "~ss- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Intersum: 12 words (possum, absum, adsum, īnsum, dēsum, obsum). Like Modulor, except in 23 cells: act_pres_1 pl, act_impf_1 sg, act_impf_1 pl, act_impf_2 sg, act_impf_2 pl, act_impf_3 sg, ….
    conjugation!("intersum", 12, "~sum", like Modulor;
    stem lemma: "~- like adsum";
    stem indicative_act_perf_1_sg: "~fu- like agitō";
    act_pres_1: _, "~sumus";
    act_impf_1: "~eram", "~erāmus";
    act_impf_2: "~erās", "~erātis";
    act_impf_3: "~erat", "~erant";
    act_fut_1: "~erō", "~erimus";
    act_fut_2: "~eris|~ere", "~eritis";
    act_fut_3: "~erit", _;
    subjunctive_act_pres_3: "~sit|~siet|~fuat", _;
    present_imperative_act: _, derived;
    future_imperative_act_2: "~estō", _;
    infinitive_act: _, _, "~futūrum esse|~fore";
    participle: "~sēns", _, _, derived;
    gerund: _, derived, derived, derived, _, _;
    supine: _, _, _, derived, derived, _;
    ),
    // Dēpudet: 12 words (licet, decet, addecet, miseret, oportet, dēdecet). Like Autumnāscit, except in 30 cells: act_pres_1 sg, act_pres_3 sg, act_pres_3 pl, act_impf_3 pl, act_fut_3 sg, act_fut_3 pl, ….
    conjugation!("dēpudet", 12, "~et", like Autumnāscit;
    stem supine_acc: "~it- like dēpudet";
    act_pres_1: "~et", _;
    act_pres_3: "~et", "~ent";
    act_impf_3: _, "~ēbant";
    act_fut_3: "~ēbit", "~ēbunt";
    act_perf_3: "~uit", "~uērunt|~uēre";
    act_plup_3: "~uerat", "~uerant";
    act_futp_3: "~uerit", "~uerint";
    pass_pres_3: "~ētur", _;
    pass_fut_3: "~ēbitur", _;
    subjunctive_act_pres_3: "~eat", "~eant";
    subjunctive_act_impf_3: "~ēret", "~ērent";
    subjunctive_act_perf_3: "~uerit", "~uerint";
    subjunctive_act_plup_3: "~uisset", "~uissent";
    subjunctive_pass_pres_3: "~eātur", _;
    subjunctive_pass_impf_3: "~ērētur", _;
    future_imperative_act_3: "~ētō", "~entō";
    future_imperative_pass_3: "~ētor", _;
    infinitive_act: "~ēre", "~uisse", _;
    infinitive_pass: "~ērī", _, _;
    ),
    // Contineō: 12 words (contineō, abstineō, dētineō, attineō, distineō, obtineō). Like Corripiō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("contineō", 12, "~i~eō", like Corripiō;
    stem lemma: "~i~- like moveō";
    stem indicative_act_pres_1_pl: "~i~- like moveō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Tergeō: 12 words (abstergeō, urgeō, adurgeō, exurgeō, inurgeō, perurgeō). Like Ārdeō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("tergeō", 12, "~geō", like Ārdeō;
    stem lemma: "~g- like habeō";
    stem indicative_act_pres_1_pl: "~g- like habeō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Prōruō: 11 words (ajō, revīsō, vīsō, īcō, invīsō, revellō). Like Ēvādō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("prōruō", 11, "~ō", like Ēvādō;
    stem lemma: "~- like compercō";
    stem indicative_act_pres_1_pl: "~- like minuō";
    stem indicative_act_perf_1_sg: "~- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cōnsulō: 11 words (cōnsulō, incumbō, furō, occulō, dēserō, exserō). Like Compescō.
    conjugation!("cōnsulō", 11, "~ō", like Compescō;
    stem supine_acc: "~t- like agitō";
    ),
    // Fodiō: 11 words (fodiō, cōnfodiō, affodiō, effodiō, īnfodiō, interfodiō).
    conjugation!("fodiō", 11, "~odiō";
    stem lemma: "~od- like accipiō";
    stem indicative_act_pres_1_pl: "~odi- like accipiō";
    stem indicative_act_perf_1_sg: "~ōd- like agitō";
    stem supine_acc: "~oss- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Dēfīgō: 11 words (frīgō, praefīgō, dēfīgō, trānsfīgō, crucifīgō, affīgō). Like Nectō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("dēfīgō", 11, "~gō", like Nectō;
    stem lemma: "~g- like compercō";
    stem indicative_act_pres_1_pl: "~g- like compercō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ūtor: 11 words (revertor, deūtor, ūtor, abūtor, amplector, complector). Like Modulor, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("ūtor", 11, "~tor", like Modulor;
    stem lemma: "~t- like cōnsequor";
    stem indicative_act_pres_1_pl: "~t- like illābor";
    stem indicative_act_perf_1_sg: "~s- like modulor";
    stem supine_acc: "~s- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Extruō: 11 words (tāgō, sūgō, tragō, discingō, succingō, extruō). Like Prōruō.
    conjugation!("extruō", 11, "~ō", like Prōruō;
    stem indicative_act_perf_1_sg: "~x- like agitō";
    stem supine_acc: "~ct- like agitō";
    ),
    // Abblandior: 11 words (admētior, dīmētior, remētior, commētior, conmētior, ēmētior). Like Mōlior.
    conjugation!("abblandior", 11, "~ior", like Mōlior;
    stem indicative_act_perf_1_sg: "~it- like modulor";
    stem supine_acc: "~it- like modulor";
    ),
    // Neglegō: 11 words (neglegō, tegō, dētegō, intellegō, prōtegō, integō). Like Cōnflīgō with `ˇ` after each pattern.
    conjugation!("neglegō", 11, "~gōˇ", like Cōnflīgō with "ˇ";
    ),
    // Attondeō: 11 words (tondeō, respondeō, dēspondeō, spondeō, attondeō, dētondeō).
    conjugation!("attondeō", 11, "~o~deō";
    stem lemma: "~o~d- like moveō";
    stem indicative_act_pres_1_pl: "~o~d- like moveō";
    stem indicative_act_perf_1_sg: "~o~d- like agitō";
    stem supine_acc: "~ō~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Calvor: 11 words (queror, fruor, conqueror, locor, calvor, perdor). Like Tueor, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("calvor", 11, "~or", like Tueor;
    stem lemma: "~- like cōnsequor";
    stem indicative_act_pres_1_pl: "~- like cōnsequor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cōnstruō: 11 words (dēstruō, cōnstruō, īnstruō, exstruō, obstruō, astruō). Like Minuō.
    conjugation!("cōnstruō", 11, "~uō", like Minuō;
    stem indicative_act_perf_1_sg: "~ūx- like agitō";
    stem supine_acc: "~ūct- like agitō";
    ),
    // Inveniō: 11 words (inveniō, conveniō, circumveniō, contrāveniō, dēveniō, praeveniō). Like Accipiō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("inveniō", 11, "~e~iō", like Accipiō;
    stem lemma: "~e~- like mūniō";
    stem indicative_act_pres_1_pl: "~e~- like mūniō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Operiō: 11 words (rapiō, operiō, saliō, adaperiō, cooperiō, discooperiō). Like Intersaepiō.
    conjugation!("operiō", 11, "~iō", like Intersaepiō;
    stem indicative_act_perf_1_sg: "~u- like agitō";
    ),
    // Dēpendeō: 11 words (strīdeō, commordeō, dēmordeō, obmordeō, remordeō, ammordeō). Like Ārdeō.
    conjugation!("dēpendeō", 11, "~deō", like Ārdeō;
    stem indicative_act_perf_1_sg: "~d- like agitō";
    ),
    // Serviō: 11 words (serviō, dormiō, hymniō, saeviō, vēsāniō, īnsāniō). Like Mūniō, except in 33 cells: act_perf_1 sg, pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_pres_3 pl, ….
    conjugation!("serviō", 11, "~iō", like Mūniō;
    stem supine_acc: "~īt- like dēpudet";
    act_perf_1: "~īvī|~iī", _;
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_pres_3: _, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_impf_3: _, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_fut_3: _, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_pres_3: _, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    subjunctive_pass_impf_3: _, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~ītor", derived;
    infinitive_act: "~īre", _, _;
    participle: _, _, _, "~iendum|~iundum";
    ),
    // Ēveniō: 10 words (veniō, reveniō, interveniō, perveniō, adveniō, ēveniō). Like Inveniō, except in 27 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("ēveniō", 10, "~e~iō", like Inveniō;
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~e~ītor", _;
    infinitive_act: "~e~īre", _, _;
    participle: _, "~e~tum", _, "~e~iendum|~e~iundum";
    ),
    // Fugiō: 10 words (fugiō, subterfugiō, effugiō, trānsfugiō, dēfugiō, supterfugiō).
    conjugation!("fugiō", 10, "~u~iō";
    stem lemma: "~u~- like fugiō";
    stem indicative_act_pres_1_pl: "~u~i- like fugiō";
    stem indicative_act_perf_1_sg: "~ū~- like agitō";
    stem supine_acc: "~u~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Terō: 10 words (terō, interō, dēterō, atterō, exterō, prōterō).
    conjugation!("terō", 10, "~e~ō";
    stem lemma: "~e~- like compercō";
    stem indicative_act_pres_1_pl: "~e~- like compercō";
    stem indicative_act_perf_1_sg: "~~īv- like agitō";
    stem supine_acc: "~~īt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Irrumpō: 10 words (irrumpō, interrumpō, ērumpō, inrumpō, intrōrumpō, perrumpō). Like Fugiō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("irrumpō", 10, "~um~ō", like Fugiō;
    stem lemma: "~um~- like compercō";
    stem indicative_act_pres_1_pl: "~um~- like compercō";
    stem supine_acc: "~u~t- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cernō: 10 words (cernō, concernō, sēcernō, discernō, dēcernō, condēcernō).
    conjugation!("cernō", 10, "~e~nō";
    stem lemma: "~e~n- like compercō";
    stem indicative_act_pres_1_pl: "~e~n- like compercō";
    stem indicative_act_perf_1_sg: "~~ēv- like agitō";
    stem supine_acc: "~~ēt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Percutiō: 10 words (patiō, recutiō, excutiō, quatiō, discutiō, percutiō). Like Gerō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("percutiō", 10, "~tiō", like Gerō;
    stem lemma: "~t- like accipiō";
    stem indicative_act_pres_1_pl: "~ti- like accipiō";
    stem supine_acc: "~ss- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Legō: 10 words (regō, legō, allegō, relegō, perlegō, praelegō). Like Compingō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("legō", 10, "~egō", like Compingō;
    stem lemma: "~eg- like compercō";
    stem indicative_act_pres_1_pl: "~eg- like compercō";
    stem supine_acc: "~ēct- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Fluō: 10 words (fluō, superfluō, circumfluō, interfluō, praefluō, praeterfluō). Like Cōnstruō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("fluō", 10, "~uō", like Cōnstruō;
    stem lemma: "~u- like agō";
    stem indicative_act_pres_1_pl: "~u- like agō";
    stem supine_acc: "~ūx- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Contendō: 9 words (ostendō, contendō, attendō, intendō, portendō, distendō). Like Excidō.
    conjugation!("contendō", 9, "~dō", like Excidō;
    stem supine_acc: "~t- like agitō";
    ),
    // Sternō: 9 words (sternō, cōnsternō, asternō, prōsternō, substernō, dēsternō). Like Cernō.
    conjugation!("sternō", 9, "~e~nō", like Cernō;
    stem indicative_act_perf_1_sg: "~~āv- like agitō";
    stem supine_acc: "~~āt- like agitō";
    ),
    // Opprimō: 9 words (dēprimō, exprimō, reprimō, comprimō, imprimō, opprimō). Like Cēdō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("opprimō", 9, "~imō", like Cēdō;
    stem lemma: "~im- like compercō";
    stem indicative_act_pres_1_pl: "~im- like compercō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Dēmorior: 9 words (morior, ēmorior, commorior, conmorior, intermorior, dēmorior). Like Abblandior, except in 4 cells: future_imperative_act_3 sg, gerund abl, supine acc, supine abl.
    conjugation!("dēmorior", 9, "~ior", like Abblandior;
    stem lemma: "~- like ēgredior";
    stem indicative_act_pres_1_pl: "~i- like ēgredior";
    stem indicative_act_perf_1_sg: "~tu- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    supine: _, _, _, "~tuum", "~tuū", _;
    ),
    // Obsideō: 9 words (resideō, assideō, īnsideō, obsideō, adsideō, dēsideō).
    conjugation!("obsideō", 9, "~ideō";
    stem lemma: "~id- like habeō";
    stem indicative_act_pres_1_pl: "~id- like habeō";
    stem indicative_act_perf_1_sg: "~ēd- like agitō";
    stem supine_acc: "~ess- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Īnsīdō: 9 words (resīdō, assīdō, subsīdō, cōnsīdō, īnsīdō, circumsīdō). Like Obsideō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("īnsīdō", 9, "~īdō", like Obsideō;
    stem lemma: "~īd- like agō";
    stem indicative_act_pres_1_pl: "~īd- like agō";
    stem indicative_act_perf_1_sg: "~ēd- like mūniō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Clārēscō: 9 words (lūcēscō, invalēscō, convalēscō, dīlūcēscō, coalēscō, ēlūcēscō).
    conjugation!("clārēscō", 9, "~ēscō";
    stem lemma: "~ēsc- like agō";
    stem indicative_act_pres_1_pl: "~ēsc- like agō";
    stem indicative_act_perf_1_sg: "~u- like agitō";
    stem supine_acc: "~it- like modulor";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Excellō: 8 words (fallō, excellō, praecellō, extollō, sustollō, sallō).
    conjugation!("excellō", 8, "~lō";
    stem lemma: "~l- like agō";
    stem indicative_act_pres_1_pl: "~l- like agō";
    stem indicative_act_perf_1_sg: "~lu- like mūniō";
    stem supine_acc: "~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Pervincō: 8 words (vincō, convincō, ēvincō, dēvincō, prōvincō, revincō).
    conjugation!("pervincō", 8, "~in~ō";
    stem lemma: "~in~- like compercō";
    stem indicative_act_pres_1_pl: "~in~- like compercō";
    stem indicative_act_perf_1_sg: "~ī~- like agitō";
    stem supine_acc: "~i~t- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Coorior: 8 words (aborior, orior, experior, adorior, coorior, exorior). Like Mōlior.
    conjugation!("coorior", 8, "~ior", like Mōlior;
    stem indicative_act_perf_1_sg: "~t- like modulor";
    stem supine_acc: "~t- like modulor";
    ),
    // Dissiliō: 8 words (exiliō, trānsiliō, dēsiliō, exsiliō, subsiliō, circumsiliō). Like Corripiō, except in 29 cells: act_pres_1 pl, act_pres_2 sg, act_pres_2 pl, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, ….
    conjugation!("dissiliō", 8, "~i~iō", like Corripiō;
    stem indicative_act_perf_1_sg: "~i~u- like mūniō";
    stem supine_acc: "~u~t- like agitō";
    act_pres_1: _, "~i~īmus";
    act_pres_2: "~i~īs", "~i~ītis";
    pass_pres_1: _, "~i~īmur";
    pass_pres_2: "~i~īris", "~i~īminī";
    pass_pres_3: "~i~ītur", _;
    pass_impf_2: "~i~iēbāris", _;
    pass_fut_2: "~i~iēris", _;
    subjunctive_act_impf_1: "~i~īrem", "~i~īrēmus";
    subjunctive_act_impf_2: "~i~īrēs", "~i~īrētis";
    subjunctive_act_impf_3: "~i~īret", "~i~īrent";
    subjunctive_pass_pres_2: "~i~iāris", _;
    subjunctive_pass_impf_1: "~i~īrer", "~i~īrēmur";
    subjunctive_pass_impf_2: "~i~īrēris", "~i~īrēminī";
    subjunctive_pass_impf_3: "~i~īrētur", "~i~īrentur";
    present_imperative_act: "~i~ī", _;
    present_imperative_pass: "~i~īre", _;
    future_imperative_act_2: "~i~ītō", "~i~ītōte";
    future_imperative_pass_2: "~i~ītor", _;
    infinitive_pass: "~i~īrī", _, _;
    participle: _, _, _, "~i~iendus";
    ),
    // Immisceō: 8 words (admisceō, commisceō, immisceō, intermisceō, ammisceō, ēmisceō).
    conjugation!("immisceō", 8, "~sceō";
    stem lemma: "~sc- like moveō";
    stem indicative_act_pres_1_pl: "~sc- like moveō";
    stem indicative_act_perf_1_sg: "~scu- like agitō";
    stem supine_acc: "~xt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Interstinguō: 8 words (distinguō, stinguō, extinguō, restinguō, intinguō, tinguō). Like Tingō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("interstinguō", 8, "~i~guō", like Tingō;
    stem lemma: "~i~gu- like compercō";
    stem indicative_act_pres_1_pl: "~i~gu- like minuō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cohaereō: 8 words (adhaereō, haereō, adhēreō, cohaereō, inhaereō, cohēreō). Like Ārdeō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("cohaereō", 8, "~reō", like Ārdeō;
    stem lemma: "~r- like habeō";
    stem indicative_act_pres_1_pl: "~r- like habeō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Pergō: 8 words (surgō, resurgō, pergō, exsurgō, corresurgō, conresurgō). Like Dēfīgō.
    conjugation!("pergō", 8, "~gō", like Dēfīgō;
    stem indicative_act_perf_1_sg: "~rēx- like agitō";
    stem supine_acc: "~rēct- like agitō";
    ),
    // Dēfluō: 8 words (affluō, adfluō, īnfluō, cōnfluō, dēfluō, diffluō). Like Fluō, except in 26 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("dēfluō", 8, "~uō", like Fluō;
    stem supine_acc: "~ūx- like labōrō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~uitor", _;
    infinitive_act: "~uere", _, _;
    participle: _, _, _, "~uendum";
    ),
    // Cōnfugiō: 8 words (refugiō, aufugiō, perfugiō, cōnfugiō, diffugiō, profugiō). Like Fugiō, except in 32 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_pres_3 pl, pass_impf_1 sg, ….
    conjugation!("cōnfugiō", 8, "~u~iō", like Fugiō;
    stem supine_acc: "~u~it- like dēpudet";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_pres_3: _, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_impf_3: _, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_fut_3: _, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_pres_3: _, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    subjunctive_pass_impf_3: _, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~u~itor", derived;
    infinitive_act: "~u~ere", _, _;
    participle: _, _, _, "~u~iendum|~u~iundum";
    ),
    // Concoquō: 7 words (coquō, concoquō, discoquō, excoquō, dēcoquō, recoquō). Like Extruō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("concoquō", 7, "~quō", like Extruō;
    stem lemma: "~qu- like compercō";
    stem indicative_act_pres_1_pl: "~qu- like minuō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cōnflīgō: 7 words (fīgō, flīgō, cōnflīgō, īnflīgō, efflīgō, appangō). Like Dēfīgō.
    conjugation!("cōnflīgō", 7, "~gō", like Dēfīgō;
    stem supine_acc: "~ct- like agitō";
    ),
    // Videō: 7 words (videō, invideō, revideō, prōvideō, subinvideō, pervideō). Like Obsideō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("videō", 7, "~ideō", like Obsideō;
    stem lemma: "~id- like moveō";
    stem indicative_act_pres_1_pl: "~id- like moveō";
    stem indicative_act_perf_1_sg: "~īd- like agitō";
    stem supine_acc: "~īs- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Comedō: 7 words (comedō, ambedō, adedō, exedō, peredō, subedō).
    conjugation!("comedō", 7, "~edō";
    stem lemma: "~- like comedō";
    stem indicative_act_pres_1_pl: "~- like comedō";
    stem indicative_act_perf_1_sg: "~ēd- like agitō";
    stem supine_acc: "~ēs- like comedō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Capiō: 7 words (ūsūcapiō, iaciō, laciō, pariō, capiō, cōnsuēfaciō). Like Accipiō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("capiō", 7, "~a~iō", like Accipiō;
    stem lemma: "~a~- like accipiō";
    stem indicative_act_pres_1_pl: "~a~i- like accipiō";
    stem supine_acc: "~a~t- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Augeō: 7 words (augeō, lūgeō, adaugeō, ēlūgeō, frīgeō, exaugeō). Like Tergeō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("augeō", 7, "~geō", like Tergeō;
    stem lemma: "~g- like moveō";
    stem indicative_act_pres_1_pl: "~g- like moveō";
    stem indicative_act_perf_1_sg: "~x- like agitō";
    stem supine_acc: "~ct- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ferveō: 7 words (ferveō, cōnferveō, dēferveō, īnferveō, perferveō, referveō).
    conjugation!("ferveō", 7, "~veō";
    stem lemma: "~v- like ferveō";
    stem indicative_act_pres_1_pl: "~v- like ferveō";
    stem indicative_act_perf_1_sg: "~bu- like agitō";
    stem supine_acc: "~vit- like dēpudet";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Peragō: 7 words (peragō, satagō, reagō, circumagō, abagō, vervagō). Like Compingō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("peragō", 7, "~agō", like Compingō;
    stem lemma: "~ag- like agō";
    stem indicative_act_pres_1_pl: "~ag- like agō";
    stem indicative_act_perf_1_sg: "~ēg- like mūniō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Īnserō: 7 words (disserō, serō, asserō, īnserō, cōnserō, adserō). Like Sublinō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("īnserō", 7, "~erō", like Sublinō;
    stem lemma: "~er- like compercō";
    stem indicative_act_pres_1_pl: "~er- like compercō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cōnstō: 7 words (praestō, cōnstō, distō, īnstō, prōstō, antestō). Like Cubō, except in 3 cells: infinitive_act fut, infinitive_pass perf, participle perf.pass.
    conjugation!("cōnstō", 7, "~ō", like Cubō;
    stem indicative_act_perf_1_sg: "~it- like agitō";
    infinitive_act: _, _, "~ātūrum esse";
    infinitive_pass: _, "~ātum esse", _;
    participle: _, "~ātus", _, _;
    ),
    // Innectō: 7 words (cōnectō, connectō, subnectō, innectō, annectō, adnectō). Like Nectō.
    conjugation!("innectō", 7, "~ctō", like Nectō;
    stem indicative_act_perf_1_sg: "~xu- like agitō";
    ),
    // Exsorbeō: 7 words (dēsorbeō, exsorbeō, exorbeō, obsorbeō, persorbeō, resorbeō).
    conjugation!("exsorbeō", 7, "~beō";
    stem lemma: "~b- like moveō";
    stem indicative_act_pres_1_pl: "~b- like moveō";
    stem indicative_act_perf_1_sg: "~bu- like agitō";
    stem supine_acc: "~pt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ēdiscō: 7 words (discō, condiscō, addiscō, ēdiscō, dēdiscō, sentiscō).
    conjugation!("ēdiscō", 7, "~s~ō";
    stem lemma: "~s~- like agō";
    stem indicative_act_pres_1_pl: "~s~- like agō";
    stem indicative_act_perf_1_sg: "~di~- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Abnuō: 7 words (fervō, abscondō, abnuō, expergō, dēgō, effervō). Like Prōruō, except in 3 cells: present_imperative_pass pl, future_imperative_act_3 sg, gerund abl.
    conjugation!("abnuō", 7, "~ō", like Prōruō;
    stem indicative_act_pres_1_pl: "~- like compercō";
    stem supine_acc: "~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ambigō: 7 words (convergō, assurgō, ambigō, cōnsurgō, īnsurgō, adsurgō). Like Pergō, except in 27 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("ambigō", 7, "~gō", like Pergō;
    stem indicative_act_pres_1_pl: "~g- like ambigō";
    stem supine_acc: "~rēct- like labōrō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_act_3: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~gitor", _;
    infinitive_act: "~gere", _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Colō: 7 words (colō, olō, incolō, recolō, excolō, circumcolō). Like Cōnsulō with `ˇ` after each pattern.
    conjugation!("colō", 7, "~ōˇ", like Cōnsulō with "ˇ";
    ),
    // Adhērēscō: 7 words (veterēscō, adhērēscō, adhaerēscō, cinerēscō, cohaerēscō, mācerēscō).
    conjugation!("adhērēscō", 7, "~rē~cō";
    stem lemma: "~rē~c- like adhērēscō";
    stem indicative_act_pres_1_pl: "~rē~c- like adhērēscō";
    stem indicative_act_perf_1_sg: "~~- like agitō";
    stem supine_acc: "~~- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Fatīscō: 6 words (incessō, praevertō, fatīscō, laetīscō, fluēscō, favillēscō). Like Abnuō.
    conjugation!("fatīscō", 6, "~ō", like Abnuō;
    stem supine_acc: "~- like agitō";
    ),
    // Advīvō: 6 words (vīvō, convīvō, revīvō, advīvō, supervīvō, fīvō). Like Solvō, except in 33 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_pres_3 pl, pass_impf_1 sg, ….
    conjugation!("advīvō", 6, "~vō", like Solvō;
    stem lemma: "~v- like īnsistō";
    stem indicative_act_perf_1_sg: "~x- like agitō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_pres_3: _, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_impf_3: _, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_fut_3: _, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_pres_3: _, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    subjunctive_pass_impf_3: _, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: _, derived;
    infinitive_act: _, _, "~ctūrum esse";
    infinitive_pass: _, "~ctum esse", _;
    participle: _, "~ctum", _, "~vendum";
    ),
    // Gaudeō: 6 words (gaudeō, aggaudeō, adgaudeō, pergaudeō, praegaudeō, supergaudeō). Like Intersum, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("gaudeō", 6, "~audeō", like Intersum;
    stem lemma: "~aud- like gaudeō";
    stem indicative_act_pres_1_pl: "~aud- like gaudeō";
    stem indicative_act_perf_1_sg: "~āvīs- like modulor";
    stem supine_acc: "~āvīs- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Cognōscō: 6 words (conōscō, cognōscō, recognōscō, agnōscō, adgnōscō, accognōscō).
    conjugation!("cognōscō", 6, "~ōscō";
    stem lemma: "~ōsc- like compercō";
    stem indicative_act_pres_1_pl: "~ōsc- like compercō";
    stem indicative_act_perf_1_sg: "~ō- like cognōscō";
    stem supine_acc: "~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Eximō: 6 words (dirimō, eximō, redimō, adimō, interimō, perimō). Like Accipiō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("eximō", 6, "~i~ō", like Accipiō;
    stem lemma: "~i~- like compercō";
    stem indicative_act_pres_1_pl: "~i~- like compercō";
    stem supine_acc: "~ē~pt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Sentiō: 6 words (sentiō, cōnsentiō, dissentiō, praesentiō, prōsentiō, subsentiō).
    conjugation!("sentiō", 6, "~e~tiō";
    stem lemma: "~e~t- like mūniō";
    stem indicative_act_pres_1_pl: "~e~t- like mūniō";
    stem indicative_act_perf_1_sg: "~ē~s- like agitō";
    stem supine_acc: "~ē~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Deicō: 6 words (deicō, indeicō, addeicō, prodeicō, contrādeicō, interdeicō).
    conjugation!("deicō", 6, "~e~cō";
    stem lemma: "~e~c- like compercō";
    stem indicative_act_pres_1_pl: "~e~c- like compercō";
    stem indicative_act_perf_1_sg: "~e~x- like agitō";
    stem supine_acc: "~~ct- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Adipīscor: 6 words (proficīscor, adipīscor, comminīscor, reminīscor, indipīscor, minīscor). Like Adhērēscō, except in 3 cells: future_imperative_act_2 pl, future_imperative_act_3 sg, gerund abl.
    conjugation!("adipīscor", 6, "~i~īscor", like Adhērēscō;
    stem lemma: "~i~īsc- like cōnsequor";
    stem indicative_act_pres_1_pl: "~i~īsc- like illābor";
    stem indicative_act_perf_1_sg: "~e~t- like modulor";
    stem supine_acc: "~e~t- like modulor";
    future_imperative_act_2: _, derived;
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Maneō: 6 words (remaneō, maneō, permaneō, commaneō, ēmaneō, intermaneō).
    conjugation!("maneō", 6, "~a~eō";
    stem lemma: "~a~- like habeō";
    stem indicative_act_pres_1_pl: "~a~- like habeō";
    stem indicative_act_perf_1_sg: "~ā~s- like agitō";
    stem supine_acc: "~ā~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Occinō: 6 words (concinō, accinō, praecinō, incinō, occinō, recinō). Like Eximō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("occinō", 6, "~i~ō", like Eximō;
    stem lemma: "~i~- like agō";
    stem indicative_act_pres_1_pl: "~i~- like agō";
    stem indicative_act_perf_1_sg: "~i~u- like mūniō";
    stem supine_acc: "~e~t- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Contremīscō: 6 words (resipīscō, ingemīscō, dēlitīscō, conticīscō, contremīscō, tremīscō). Like Clārēscō, except in 8 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, infinitive_act fut, gerund abl, ….
    conjugation!("contremīscō", 6, "~īscō", like Clārēscō;
    stem lemma: "~īsc- like compercō";
    stem indicative_act_pres_1_pl: "~īsc- like compercō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, derived;
    gerund: _, _, _, _, derived, _;
    supine: _, _, _, derived, derived, _;
    ),
    // Incidō: 6 words (accidō, incidō, occidō, recidō, succidō, concidō). Like Intersum, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("incidō", 6, "~idō", like Intersum;
    stem lemma: "~id- like adhērēscō";
    stem indicative_act_pres_1_pl: "~id- like adhērēscō";
    stem indicative_act_perf_1_sg: "~id- like agitō";
    stem supine_acc: "~ās- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Astō: 5 words (restō, obstō, astō, perstō, adstō). Like Cōnstō, except in 34 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_pres_3 pl, pass_impf_1 sg, ….
    conjugation!("astō", 5, "~ō", like Cōnstō;
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_pres_3: _, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_impf_3: _, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_fut_3: _, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_pres_3: _, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    subjunctive_pass_impf_3: _, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~ātor", derived;
    infinitive_act: "~āre", _, _;
    infinitive_pass: _, derived, _;
    participle: _, derived, _, "~andum";
    ),
    // Vinciō: 5 words (vinciō, revinciō, dēvinciō, ēvinciō, praevinciō). Like Tingō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("vinciō", 5, "~i~ciō", like Tingō;
    stem lemma: "~i~c- like mūniō";
    stem indicative_act_pres_1_pl: "~i~c- like mūniō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Pacīscor: 5 words (dēpecīscor, pacīscor, compacīscor, compecīscor, dēpacīscor). Like Pāscor, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("pacīscor", 5, "~īscor", like Pāscor;
    stem lemma: "~īsc- like cōnsequor";
    stem indicative_act_pres_1_pl: "~īsc- like illābor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Clangō: 5 words (cadō, stertō, clangō, accanō, obtexō). Like Compescō, except in 30 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("clangō", 5, "~ō", like Compescō;
    stem indicative_act_pres_1_pl: "~- like ambigō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_act_3: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~itor", _;
    infinitive_act: "~ere", _, derived;
    infinitive_pass: _, derived, _;
    participle: _, derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Caveō: 5 words (caveō, faveō, paveō, expaveō, praecaveō).
    conjugation!("caveō", 5, "~aveō";
    stem lemma: "~av- like moveō";
    stem indicative_act_pres_1_pl: "~av- like moveō";
    stem indicative_act_perf_1_sg: "~ā- like cognōscō";
    stem supine_acc: "~aut- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Relinquō: 5 words (dēlinquō, relinquō, linquō, dērelinquō, coinquō).
    conjugation!("relinquō", 5, "~inquō";
    stem lemma: "~inqu- like compercō";
    stem indicative_act_pres_1_pl: "~inqu- like minuō";
    stem indicative_act_perf_1_sg: "~īqu- like agitō";
    stem supine_acc: "~ict- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Sapiō: 5 words (cupiō, sapiō, concupiō, discupiō, supersapiō). Like Mūniō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("sapiō", 5, "~iō", like Mūniō;
    stem lemma: "~- like fugiō";
    stem indicative_act_pres_1_pl: "~i- like fugiō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Hauriō: 5 words (exhauriō, hauriō, dehauriō, perhauriō, cauriō). Like Ēvādō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("hauriō", 5, "~riō", like Ēvādō;
    stem lemma: "~r- like mūniō";
    stem indicative_act_pres_1_pl: "~r- like mūniō";
    stem supine_acc: "~st- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Effervēscō: 5 words (effervēscō, fervēscō, dēfervēscō, cōnfervēscō, īnfervēscō).
    conjugation!("effervēscō", 5, "~vēscō";
    stem lemma: "~vēsc- like agō";
    stem indicative_act_pres_1_pl: "~vēsc- like agō";
    stem indicative_act_perf_1_sg: "~- like effervēscō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Comprehendō: 4 words (dēfendō, retendō, suboffendō, fendō).
    conjugation!("comprehendō", 4, "~e~dō";
    stem lemma: "~e~d- like compercō";
    stem indicative_act_pres_1_pl: "~e~d- like compercō";
    stem indicative_act_perf_1_sg: "~e~d- like agitō";
    stem supine_acc: "~ē~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Patior: 4 words (patior, compatior, perpetior, conpatior). Like Ēgredior, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("patior", 4, "~tior", like Ēgredior;
    stem lemma: "~t- like ēgredior";
    stem indicative_act_pres_1_pl: "~ti- like ēgredior";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Fīō: 4 words (fīō, obsolefīō, dēfīō, vacēfīō). Like Intersum, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("fīō", 4, "~īō", like Intersum;
    stem lemma: "~- like fīō";
    stem indicative_act_pres_1_pl: "~ī- like fīō";
    stem indicative_act_perf_1_sg: "~act- like modulor";
    stem supine_acc: "~act- like fīō";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Abeō: 4 words (abeō, prōdeō, pereō, redeō). Like Obeō, except in 32 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_pres_3 pl, pass_impf_1 sg, ….
    conjugation!("abeō", 4, "~eō", like Obeō;
    stem supine_acc: "~it- like dēpudet";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_pres_3: _, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_impf_3: _, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_fut_3: _, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_pres_3: _, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    subjunctive_pass_impf_3: _, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~ītor", derived;
    infinitive_act: "~īre", _, _;
    participle: _, _, _, "~eundum";
    ),
    // Ēvellō: 4 words (dīvellō, convellō, ēvellō, refellō). Like Dēpellō.
    conjugation!("ēvellō", 4, "~e~lō", like Dēpellō;
    stem indicative_act_perf_1_sg: "~e~l- like agitō";
    ),
    // Currō: 4 words (currō, percurrō, prōcurrō, superexcurrō).
    conjugation!("currō", 4, "~~rō";
    stem lemma: "~~r- like compercō";
    stem indicative_act_pres_1_pl: "~~r- like compercō";
    stem indicative_act_perf_1_sg: "~cu~r- like mūniō";
    stem supine_acc: "~~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Nītor: 4 words (nītor, ēnītor, cōnītor, connītor). Like Ūtor.
    conjugation!("nītor", 4, "~tor", like Ūtor;
    stem indicative_act_perf_1_sg: "~- like nītor";
    stem supine_acc: "~- like nītor";
    ),
    // Circumsedeō: 4 words (sedeō, circumsedeō, persedeō, suprāsedeō). Like Comedō, except in 10 cells: present_imperative_act pl, present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, infinitive_pass fut, ….
    conjugation!("circumsedeō", 4, "~edeō", like Comedō;
    stem lemma: "~ed- like habeō";
    stem indicative_act_pres_1_pl: "~ed- like habeō";
    stem supine_acc: "~ess- like agitō";
    present_imperative_act: _, derived;
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    infinitive_pass: _, _, derived;
    participle: _, _, derived, _;
    gerund: _, _, _, _, derived, _;
    supine: _, _, _, derived, derived, _;
    ),
    // Comperiō: 4 words (comperiō, īciō, repperiō, conperiō). Like Intersaepiō.
    conjugation!("comperiō", 4, "~iō", like Intersaepiō;
    stem indicative_act_perf_1_sg: "~- like agitō";
    ),
    // Adnītor: 4 words (innītor, obnītor, adnītor, annītor). Like Ūtor, except in 5 cells: infinitive_act perf, infinitive_act fut, participle fut.act, supine acc, supine abl.
    conjugation!("adnītor", 4, "~tor", like Ūtor;
    infinitive_act: _, "~xum esse|~sum esse", "~xūrum esse|~sūrum esse";
    participle: _, _, "~xūrus|~sūrus", _;
    supine: _, _, _, "~xum|~sum", "~xū|~sū", _;
    ),
    // Frangō: 4 words (frangō, tangō, pangō, dēpangō). Like Peragō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("frangō", 4, "~angō", like Peragō;
    stem lemma: "~ang- like compercō";
    stem indicative_act_pres_1_pl: "~ang- like compercō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Fricō: 4 words (secō, fricō, dēfricō, praesecō). Like Micō.
    conjugation!("fricō", 4, "~ō", like Micō;
    stem supine_acc: "~- like fricō";
    ),
    // Mulceō: 4 words (mulceō, commulceō, permulceō, remulceō). Like Compercō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("mulceō", 4, "~ceō", like Compercō;
    stem lemma: "~c- like moveō";
    stem indicative_act_pres_1_pl: "~c- like moveō";
    stem supine_acc: "~s- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Sum: 4 words (sum, inquam, apage, coest). Like Adhērēscō, except in 73 cells: act_pres_1 sg, act_pres_1 pl, act_pres_2 sg, act_pres_2 pl, act_pres_3 sg, act_pres_3 pl, ….
    conjugation!("sum", 4, "~~", like Adhērēscō;
    act_pres_1: "~~", derived;
    act_pres_2: derived, derived;
    act_pres_3: derived, derived;
    act_impf_1: derived, derived;
    act_impf_2: derived, derived;
    act_impf_3: derived, derived;
    act_fut_1: derived, derived;
    act_fut_2: derived, derived;
    act_fut_3: derived, derived;
    act_perf_1: derived, derived;
    act_perf_2: derived, derived;
    act_perf_3: derived, derived;
    act_plup_1: derived, derived;
    act_plup_2: derived, derived;
    act_plup_3: derived, derived;
    act_futp_1: derived, derived;
    act_futp_2: derived, derived;
    act_futp_3: derived, derived;
    subjunctive_act_pres_1: derived, derived;
    subjunctive_act_pres_2: derived, derived;
    subjunctive_act_pres_3: derived, derived;
    subjunctive_act_impf_1: derived, derived;
    subjunctive_act_impf_2: derived, derived;
    subjunctive_act_impf_3: derived, derived;
    subjunctive_act_perf_1: derived, derived;
    subjunctive_act_perf_2: derived, derived;
    subjunctive_act_perf_3: derived, derived;
    subjunctive_act_plup_1: derived, derived;
    subjunctive_act_plup_2: derived, derived;
    subjunctive_act_plup_3: derived, derived;
    present_imperative_act: "~~", _;
    future_imperative_act_2: derived, derived;
    future_imperative_act_3: _, derived;
    infinitive_act: derived, derived, derived;
    participle: derived, _, _, _;
    gerund: _, derived, derived, derived, _, _;
    supine: _, _, _, derived, derived, _;
    ),
    // Cieō: 4 words (cieō, excieō, accieō, concieō). Like Mūniō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("cieō", 4, "~ieō", like Mūniō;
    stem lemma: "~i- like moveō";
    stem indicative_act_pres_1_pl: "~i- like moveō";
    stem supine_acc: "~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Stō: 4 words (stō, abstō, interstō, substō). Like Astō, except in 7 cells: pass_perf_3 sg, pass_plup_3 sg, pass_futp_3 sg, subjunctive_pass_perf_3 sg, subjunctive_pass_plup_3 sg, infinitive_pass perf, ….
    conjugation!("stō", 4, "~ō", like Astō;
    stem indicative_act_perf_1_sg: "~et- like mūniō";
    pass_perf_3: "~atum est", _;
    pass_plup_3: "~atum erat", _;
    pass_futp_3: "~atum erit", _;
    subjunctive_pass_perf_3: "~atum sit", _;
    subjunctive_pass_plup_3: "~atum esset", _;
    infinitive_pass: _, "~atum esse", _;
    participle: _, "~atum", _, _;
    ),
    // Dētorreō: 4 words (attorreō, contorreō, dētorreō, extorreō).
    conjugation!("dētorreō", 4, "~orreō";
    stem lemma: "~orr- like moveō";
    stem indicative_act_pres_1_pl: "~orr- like moveō";
    stem indicative_act_perf_1_sg: "~orru- like agitō";
    stem supine_acc: "~ōst- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Clueō: 3 words (abnueō, cēveō, connīveō). Like Habeō.
    conjugation!("clueō", 3, "~eō", like Habeō;
    stem indicative_act_perf_1_sg: "~- like mūniō";
    ),
    // Vēnumdō: 3 words (dō, vēnundō, vēnumdō).
    conjugation!("vēnumdō", 3, "~ō";
    stem lemma: "~- like vēnumdō";
    stem indicative_act_pres_1_pl: "~- like vēnumdō";
    stem indicative_act_perf_1_sg: "~ed- like agitō";
    stem supine_acc: "~at- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Adliciō: 3 words (illiciō, inliciō, adliciō). Like Dispiciō.
    conjugation!("adliciō", 3, "~iciō", like Dispiciō;
    stem indicative_act_perf_1_sg: "~ēx- like agitō";
    ),
    // Dīluō: 3 words (suō, tribuō, dīluō). Like Minuō, except in 26 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("dīluō", 3, "~uō", like Minuō;
    stem supine_acc: "~ūt- like labōrō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~uitor", _;
    infinitive_act: "~uere", _, _;
    participle: _, _, _, "~uendum";
    ),
    // Misceō: 3 words (misceō, permisceō, remisceō). Like Immisceō, except in 8 cells: pass_perf_1 sg, infinitive_act fut, infinitive_pass perf, infinitive_pass fut, participle perf.pass, participle fut.act, ….
    conjugation!("misceō", 3, "~sceō", like Immisceō;
    pass_perf_1: "~stus sum", _;
    infinitive_act: _, _, "~xtūrum esse|~stūrum esse";
    infinitive_pass: _, "~xtum esse|~stum esse", "~xtum īrī|~stum īrī";
    participle: _, "~xtus|~stus", "~xtūrus|~stūrus", _;
    supine: _, _, _, "~xtum|~stum", "~xtū|~stū", _;
    ),
    // Iubeō: 3 words (iubeō, fidēiubeō, ioubeō). Like Exsorbeō.
    conjugation!("iubeō", 3, "~beō", like Exsorbeō;
    stem indicative_act_perf_1_sg: "~ss- like agitō";
    stem supine_acc: "~ss- like agitō";
    ),
    // Fundō: 3 words (fundō, refundō, praefundō). Like Effundō, except in 27 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("fundō", 3, "~undō", like Effundō;
    stem indicative_act_pres_1_pl: "~und- like ambigō";
    stem supine_acc: "~ūs- like labōrō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_act_3: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~unditor", _;
    infinitive_act: "~undere", _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Scatō: 3 words (scatō, battō, abbattō). Like Compescō.
    conjugation!("scatō", 3, "~ō", like Compescō;
    stem supine_acc: "~ūt- like agitō";
    ),
    // Explicō: 3 words (explicō, applicō, adplicō). Like Agitō, except in 8 cells: pass_perf_1 sg, infinitive_act fut, infinitive_pass perf, infinitive_pass fut, participle perf.pass, participle fut.act, ….
    conjugation!("explicō", 3, "~ō", like Agitō;
    stem indicative_act_perf_1_sg: "~- like explicō";
    pass_perf_1: "~itus sum", _;
    infinitive_act: _, _, "~ātūrum esse|~itūrum esse";
    infinitive_pass: _, "~ātum esse|~itum esse", "~ātum īrī|~itum īrī";
    participle: _, "~ātus|~itus", "~ātūrus|~itūrus", _;
    supine: _, _, _, "~ātum|~itum", "~ātū|~itū", _;
    ),
    // Dēfungor: 3 words (fungor, dēfungor, perfungor). Like Adipīscor, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("dēfungor", 3, "~u~gor", like Adipīscor;
    stem lemma: "~u~g- like cōnsequor";
    stem indicative_act_pres_1_pl: "~u~g- like illābor";
    stem indicative_act_perf_1_sg: "~ū~ct- like modulor";
    stem supine_acc: "~ū~ct- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Fīdō: 3 words (fīdō, cōnfīdō, diffīdō). Like Ūtor, except in 3 cells: present_imperative_act pl, future_imperative_act_3 sg, gerund abl.
    conjugation!("fīdō", 3, "~dō", like Ūtor;
    stem lemma: "~d- like adhērēscō";
    stem indicative_act_pres_1_pl: "~d- like fīdō";
    present_imperative_act: _, derived;
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Libet: 3 words (libet, lubet, perlibet). Like Autumnāscit, except in 27 cells: act_pres_1 sg, act_pres_3 sg, act_fut_3 sg, act_perf_3 sg, act_plup_3 sg, act_futp_3 sg, ….
    conjugation!("libet", 3, "~et", like Autumnāscit;
    act_pres_1: "~et", _;
    act_pres_3: "~et", _;
    act_fut_3: "~ēbit", _;
    act_perf_3: "~uit|~itus est", _;
    act_plup_3: "~uerat|~itus erat", _;
    act_futp_3: "~uerit|~itus erit", _;
    pass_pres_3: derived, _;
    pass_impf_3: derived, _;
    pass_fut_3: derived, _;
    subjunctive_act_pres_3: "~eat", _;
    subjunctive_act_impf_3: "~ēret", _;
    subjunctive_act_perf_3: "~uerit|~itus sit", _;
    subjunctive_act_plup_3: "~uisset|~itus esset", _;
    subjunctive_pass_pres_3: derived, _;
    subjunctive_pass_impf_3: derived, _;
    future_imperative_act_3: "~ētō", _;
    future_imperative_pass_3: derived, _;
    infinitive_act: "~ēre", "~uisse|~itum esse", "~itum īre";
    infinitive_pass: derived, _, _;
    participle: _, _, _, derived;
    gerund: _, derived, derived, derived, _, _;
    supine: _, _, _, "~itum", "~itū", _;
    ),
    // Coepī: 3 words (ōdī, coepī, recoepī). Like Libet, except in 11 cells: act_pres_1 sg, act_pres_3 sg, act_impf_3 sg, act_fut_3 sg, subjunctive_act_pres_3 sg, subjunctive_act_impf_3 sg, ….
    conjugation!("coepī", 3, "~ī", like Libet;
    stem indicative_act_perf_1_sg: "~- like agitō";
    stem supine_acc: "~t- like agitō";
    act_pres_1: "~ī", _;
    act_pres_3: derived, _;
    act_impf_3: derived, _;
    act_fut_3: derived, _;
    subjunctive_act_pres_3: derived, _;
    subjunctive_act_impf_3: derived, _;
    future_imperative_act_3: derived, _;
    infinitive_act: derived, _, _;
    participle: derived, _, _, _;
    supine: _, _, _, derived, derived, _;
    ),
    // Dētergeō: 3 words (dētergeō, immulgeō, inmulgeō). Like Tergeō, except in 27 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("dētergeō", 3, "~geō", like Tergeō;
    stem indicative_act_pres_1_pl: "~g- like madeō";
    stem supine_acc: "~s- like labōrō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_act_3: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~gētor", _;
    infinitive_act: "~gēre", _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Sufferō: 3 words (offerō, differō, sufferō).
    conjugation!("sufferō", 3, "~fferō";
    stem lemma: "~ffer- like referō";
    stem indicative_act_pres_1_pl: "~ffer- like referō";
    stem indicative_act_perf_1_sg: "~stul- like mūniō";
    stem supine_acc: "~blāt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Antecapiō: 3 words (superiaciō, interiaciō, antecapiō). Like Capiō.
    conjugation!("antecapiō", 3, "~a~iō", like Capiō;
    stem supine_acc: "~e~t- like agitō";
    ),
    // Commeminī: 3 words (meminī, commeminī, rememinī). Like Sum, except in 35 cells: act_pres_1 sg, act_pres_1 pl, act_pres_2 sg, act_pres_2 pl, act_pres_3 sg, act_pres_3 pl, ….
    conjugation!("commeminī", 3, "~i~ī", like Sum;
    act_pres_1: "~i~ī", "~i~imus";
    act_pres_2: "~i~istī", "~i~istis";
    act_pres_3: "~i~it", "~i~ērunt|~i~ēre";
    act_impf_1: "~i~eram", "~i~erāmus";
    act_impf_2: "~i~erās", "~i~erātis";
    act_impf_3: "~i~erat", "~i~erant";
    act_fut_1: "~i~erō", "~i~erimus";
    act_fut_2: "~i~eris", "~i~eritis";
    act_fut_3: "~i~erit", "~i~erint";
    subjunctive_act_pres_1: "~i~erim", "~i~erīmus";
    subjunctive_act_pres_2: "~i~erīs", "~i~erītis";
    subjunctive_act_pres_3: "~i~erit", "~i~erint";
    subjunctive_act_impf_1: "~i~issem", "~i~issēmus";
    subjunctive_act_impf_2: "~i~issēs", "~i~issētis";
    subjunctive_act_impf_3: "~i~isset", "~i~issent";
    present_imperative_act: derived, _;
    future_imperative_act_2: "~e~tō", "~e~tōte";
    infinitive_act: "~i~isse", _, _;
    participle: "~i~ēns", _, _, _;
    ),
    // Superstō: 3 words (superstō, circumstō, antistō). Like Cubō, except in 4 cells: pass_perf_1 sg, infinitive_act fut, infinitive_pass perf, participle perf.pass.
    conjugation!("superstō", 3, "~ō", like Cubō;
    stem indicative_act_perf_1_sg: "~et- like agitō";
    pass_perf_1: derived, _;
    infinitive_act: _, _, derived;
    infinitive_pass: _, derived, _;
    participle: _, derived, _, _;
    ),
    // Gignō: 3 words (gignō, ingignō, prōgignō).
    conjugation!("gignō", 3, "~ig~ō";
    stem lemma: "~ig~- like compercō";
    stem indicative_act_pres_1_pl: "~ig~- like compercō";
    stem indicative_act_perf_1_sg: "~e~u- like agitō";
    stem supine_acc: "~e~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Assiliō: 3 words (assiliō, prōsiliō, resiliō). Like Dissiliō, except in 26 cells: pass_pres_1 sg, pass_pres_1 pl, pass_pres_2 sg, pass_pres_2 pl, pass_impf_1 sg, pass_impf_1 pl, ….
    conjugation!("assiliō", 3, "~i~iō", like Dissiliō;
    stem supine_acc: "~u~t- like labōrō";
    pass_pres_1: derived, derived;
    pass_pres_2: derived, derived;
    pass_impf_1: derived, derived;
    pass_impf_2: derived, derived;
    pass_fut_1: derived, derived;
    pass_fut_2: derived, derived;
    pass_perf_1: derived, _;
    subjunctive_pass_pres_1: derived, derived;
    subjunctive_pass_pres_2: derived, derived;
    subjunctive_pass_impf_1: derived, derived;
    subjunctive_pass_impf_2: derived, derived;
    present_imperative_pass: derived, _;
    future_imperative_pass_2: derived, _;
    future_imperative_pass_3: "~i~ītor", _;
    infinitive_act: "~i~īre", _, _;
    participle: _, _, _, "~i~iendum|~i~iundum";
    ),
    // Tuor: 3 words (compluor, conpluor, tuor). Like Modulor, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("tuor", 3, "~uor", like Modulor;
    stem lemma: "~u- like cōnsequor";
    stem indicative_act_pres_1_pl: "~u- like cōnsequor";
    stem indicative_act_perf_1_sg: "~ūt- like modulor";
    stem supine_acc: "~ūt- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Iūxtāpōnō: 3 words (praedispōnō, praesuppōnō, iūxtāpōnō). Like Repōnō, except in 4 cells: infinitive_pass fut, participle fut.act, supine acc, supine abl.
    conjugation!("iūxtāpōnō", 3, "~ōnō", like Repōnō;
    stem indicative_act_perf_1_sg: "~osu- like agitō";
    stem supine_acc: "~osit- like agitō";
    infinitive_pass: _, _, derived;
    participle: _, _, derived, _;
    supine: _, _, _, derived, derived, _;
    ),
    // Praevehor: 3 words (praetervehor, praevehor, supervehor). Like Modulor, except in 2 cells: future_imperative_act_3 sg, gerund abl.
    conjugation!("praevehor", 3, "~hor", like Modulor;
    stem lemma: "~h- like cōnsequor";
    stem indicative_act_pres_1_pl: "~h- like illābor";
    stem indicative_act_perf_1_sg: "~ct- like modulor";
    stem supine_acc: "~ct- like modulor";
    future_imperative_act_3: derived, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Adlavō: 3 words (lavō, perlavō, adlavō).
    conjugation!("adlavō", 3, "~a~ō";
    stem lemma: "~a~- like agitō";
    stem indicative_act_pres_1_pl: "~a~- like agitō";
    stem indicative_act_perf_1_sg: "~ā~- like agitō";
    stem supine_acc: "~a~āt- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Ēvādō2: 2 words (dīvidō, vilipendō). Like Excidō.
    conjugation!("ēvādō", 2, "~dō", like Excidō;
    stem indicative_act_perf_1_sg: "~s- like agitō";
    ),
    // Quaerō: 2 words (quaerō, conquaerō). Like Gerō.
    conjugation!("quaerō", 2, "~rō", like Gerō;
    stem indicative_act_perf_1_sg: "~sīv- like agitō";
    stem supine_acc: "~sīt- like agitō";
    ),
    // Dīlūculat: 2 words (grandinat, dīlūculat). Like Libet, except in 15 cells: act_pres_1 sg, act_pres_3 sg, act_impf_3 sg, act_fut_3 sg, subjunctive_act_pres_3 sg, subjunctive_act_impf_3 sg, ….
    conjugation!("dīlūculat", 2, "~at", like Libet;
    stem indicative_act_perf_1_sg: "~āv- like dīlūculat";
    act_pres_1: "~at", _;
    act_pres_3: "~at", _;
    act_impf_3: "~ābat", _;
    act_fut_3: "~ābit", _;
    subjunctive_act_pres_3: "~et", _;
    subjunctive_act_impf_3: "~āret", _;
    future_imperative_act_3: "~ātō", _;
    infinitive_act: "~āre", _, derived;
    participle: "~āns", _, _, _;
    gerund: _, "~andī", "~andō", "~andum", _, _;
    supine: _, _, _, derived, derived, _;
    ),
    // Mergō: 1 word (fulgō). Like Dēfīgō.
    conjugation!("mergō", 1, "~gō", like Dēfīgō;
    stem indicative_act_perf_1_sg: "~s- like agitō";
    stem supine_acc: "~s- like occurrō";
    ),
    // Occurrō: 1 word (carrō). Like Gerō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("occurrō", 1, "~rō", like Gerō;
    stem lemma: "~r- like agō";
    stem indicative_act_pres_1_pl: "~r- like agō";
    stem indicative_act_perf_1_sg: "~r- like mūniō";
    stem supine_acc: "~s- like occurrō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Coerceo: 1 word (coerceo).
    conjugation!("coerceo", 1, "~e~eo";
    stem lemma: "~ë~- like moveō";
    stem indicative_act_pres_1_pl: "~ë~- like moveō";
    stem indicative_act_perf_1_sg: "~ë~u- like agitō";
    stem supine_acc: "~ë~it- like agitō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
    // Rēfert: 1 word (rēfert). Like Dīlūculat, except in 12 cells: act_pres_1 sg, act_pres_3 sg, act_impf_3 sg, act_fut_3 sg, subjunctive_act_pres_3 sg, subjunctive_act_impf_3 sg, ….
    conjugation!("rēfert", 1, "~fert", like Dīlūculat;
    stem indicative_act_perf_1_sg: "~tul- like dīlūculat";
    act_pres_1: "~fert", _;
    act_pres_3: "~fert", _;
    act_impf_3: "~ferēbat", _;
    act_fut_3: "~feret", _;
    subjunctive_act_pres_3: "~ferat", _;
    subjunctive_act_impf_3: "~ferret", _;
    future_imperative_act_3: "~fertō", _;
    infinitive_act: "~ferre", _, _;
    participle: "~ferēns", _, _, _;
    gerund: _, "~ferendī", "~ferendō", "~ferendum", _, _;
    ),
    // Coemo: 1 word (coemo). Like Eximō, except in 5 cells: present_imperative_pass pl, future_imperative_act_3 sg, future_imperative_pass_3 sg, infinitive_act pres, gerund abl.
    conjugation!("coemo", 1, "~e~o", like Eximō;
    stem lemma: "~ë~- like compercō";
    stem indicative_act_pres_1_pl: "~ë~- like compercō";
    present_imperative_pass: _, derived;
    future_imperative_act_3: derived, _;
    future_imperative_pass_3: derived, _;
    infinitive_act: derived, _, _;
    gerund: _, _, _, _, derived, _;
    ),
];
