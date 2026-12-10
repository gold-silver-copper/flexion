//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~a`, `makedonia`: the stem and `a`). A stem in two pieces (`~~`, `johannes`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A capital (`A`, `I`, `V`, `E`)
//! is a class letter: a harmony law in `laws.rs` writes it, by the
//! letter before it. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ˇ`: `tokelau`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem gen_sg: \"~a- like makedonia\"`: the slot's cells are `makedonia`'s table's patterns
/// with `~a` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom` (sg, pl)
/// `gen_` (sg, pl)
/// `par` (sg, pl)
/// `ine` (sg, pl)
/// `ela` (sg, pl)
/// `ill` (sg, pl)
/// `ade` (sg, pl)
/// `abl` (sg, pl)
/// `all` (sg, pl)
/// `ess` (sg, pl)
/// `tra` (sg, pl)
/// `abe` (sg, pl)
/// `ins` (sg, pl)
/// `com` (sg, pl)
/// `proper_noun_possessive_nom_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_nom_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_gen_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_gen_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_par_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_par_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ine_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ine_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ela_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ela_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ill_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ill_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ade_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ade_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_abl_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_abl_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_all_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_all_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ess_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ess_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_tra_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_tra_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_abe_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_abe_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ins_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_ins_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_com_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `proper_noun_possessive_com_pl` (1sg, 2sg, 1pl, 2pl, 3)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem gen_sg: $s1:tt;)?
     $(stem par_pl: $s2:tt;)?
     $(stem par_sg: $s3:tt;)?
     $(stem ine_sg: $s4:tt;)?
     $(stem pl: $s5:tt;)?
     $(stem ill_sg: $s6:tt;)?
     $(stem ade_sg: $s7:tt;)?
     $(stem abl_sg: $s8:tt;)?
     $(stem all_sg: $s9:tt;)?
     $(stem ess_sg: $s10:tt;)?
     $(stem tra_sg: $s11:tt;)?
     $(stem possessive_gen_sg: $s12:tt;)?
     $(nom: $c0:tt, $c1:tt;)?
     $(gen_: $c2:tt, $c3:tt;)?
     $(par: $c4:tt, $c5:tt;)?
     $(ine: $c6:tt, $c7:tt;)?
     $(ela: $c8:tt, $c9:tt;)?
     $(ill: $c10:tt, $c11:tt;)?
     $(ade: $c12:tt, $c13:tt;)?
     $(abl: $c14:tt, $c15:tt;)?
     $(all: $c16:tt, $c17:tt;)?
     $(ess: $c18:tt, $c19:tt;)?
     $(tra: $c20:tt, $c21:tt;)?
     $(abe: $c22:tt, $c23:tt;)?
     $(ins: $c24:tt, $c25:tt;)?
     $(com: $c26:tt, $c27:tt;)?
     $(proper_noun_possessive_nom_sg: $c28:tt, $c29:tt, $c30:tt, $c31:tt, $c32:tt;)?
     $(proper_noun_possessive_nom_pl: $c33:tt, $c34:tt, $c35:tt, $c36:tt, $c37:tt;)?
     $(proper_noun_possessive_gen_sg: $c38:tt, $c39:tt, $c40:tt, $c41:tt, $c42:tt;)?
     $(proper_noun_possessive_gen_pl: $c43:tt, $c44:tt, $c45:tt, $c46:tt, $c47:tt;)?
     $(proper_noun_possessive_par_sg: $c48:tt, $c49:tt, $c50:tt, $c51:tt, $c52:tt;)?
     $(proper_noun_possessive_par_pl: $c53:tt, $c54:tt, $c55:tt, $c56:tt, $c57:tt;)?
     $(proper_noun_possessive_ine_sg: $c58:tt, $c59:tt, $c60:tt, $c61:tt, $c62:tt;)?
     $(proper_noun_possessive_ine_pl: $c63:tt, $c64:tt, $c65:tt, $c66:tt, $c67:tt;)?
     $(proper_noun_possessive_ela_sg: $c68:tt, $c69:tt, $c70:tt, $c71:tt, $c72:tt;)?
     $(proper_noun_possessive_ela_pl: $c73:tt, $c74:tt, $c75:tt, $c76:tt, $c77:tt;)?
     $(proper_noun_possessive_ill_sg: $c78:tt, $c79:tt, $c80:tt, $c81:tt, $c82:tt;)?
     $(proper_noun_possessive_ill_pl: $c83:tt, $c84:tt, $c85:tt, $c86:tt, $c87:tt;)?
     $(proper_noun_possessive_ade_sg: $c88:tt, $c89:tt, $c90:tt, $c91:tt, $c92:tt;)?
     $(proper_noun_possessive_ade_pl: $c93:tt, $c94:tt, $c95:tt, $c96:tt, $c97:tt;)?
     $(proper_noun_possessive_abl_sg: $c98:tt, $c99:tt, $c100:tt, $c101:tt, $c102:tt;)?
     $(proper_noun_possessive_abl_pl: $c103:tt, $c104:tt, $c105:tt, $c106:tt, $c107:tt;)?
     $(proper_noun_possessive_all_sg: $c108:tt, $c109:tt, $c110:tt, $c111:tt, $c112:tt;)?
     $(proper_noun_possessive_all_pl: $c113:tt, $c114:tt, $c115:tt, $c116:tt, $c117:tt;)?
     $(proper_noun_possessive_ess_sg: $c118:tt, $c119:tt, $c120:tt, $c121:tt, $c122:tt;)?
     $(proper_noun_possessive_ess_pl: $c123:tt, $c124:tt, $c125:tt, $c126:tt, $c127:tt;)?
     $(proper_noun_possessive_tra_sg: $c128:tt, $c129:tt, $c130:tt, $c131:tt, $c132:tt;)?
     $(proper_noun_possessive_tra_pl: $c133:tt, $c134:tt, $c135:tt, $c136:tt, $c137:tt;)?
     $(proper_noun_possessive_abe_sg: $c138:tt, $c139:tt, $c140:tt, $c141:tt, $c142:tt;)?
     $(proper_noun_possessive_abe_pl: $c143:tt, $c144:tt, $c145:tt, $c146:tt, $c147:tt;)?
     $(proper_noun_possessive_ins_sg: $c148:tt, $c149:tt, $c150:tt, $c151:tt, $c152:tt;)?
     $(proper_noun_possessive_ins_pl: $c153:tt, $c154:tt, $c155:tt, $c156:tt, $c157:tt;)?
     $(proper_noun_possessive_com_sg: $c158:tt, $c159:tt, $c160:tt, $c161:tt, $c162:tt;)?
     $(proper_noun_possessive_com_pl: $c163:tt, $c164:tt, $c165:tt, $c166:tt, $c167:tt;)?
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
                $(flexion::cell!($c154),)? "\t",
                $(flexion::cell!($c155),)? "\t",
                $(flexion::cell!($c156),)? "\t",
                $(flexion::cell!($c157),)? "\t",
                $(flexion::cell!($c158),)? "\t",
                $(flexion::cell!($c159),)? "\t",
                $(flexion::cell!($c160),)? "\t",
                $(flexion::cell!($c161),)? "\t",
                $(flexion::cell!($c162),)? "\t",
                $(flexion::cell!($c163),)? "\t",
                $(flexion::cell!($c164),)? "\t",
                $(flexion::cell!($c165),)? "\t",
                $(flexion::cell!($c166),)? "\t",
                $(flexion::cell!($c167),)? "\t",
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
                $(flexion::cell!($s9),)? "\t",
                $(flexion::cell!($s10),)? "\t",
                $(flexion::cell!($s11),)? "\t",
                $(flexion::cell!($s12),)? "\t",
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
    /// Like `makedonia`: 1,145 words.
    Makedonia,
    /// Like `ilmarinen`: 1,144 words.
    Ilmarinen,
    /// Like `salo`: 883 words.
    Salo,
    /// Like `hydra`: 477 words.
    Hydra,
    /// Like `soini`: 466 words.
    Soini,
    /// Like `luxemburg`: 339 words.
    Luxemburg,
    /// Like `tokelau`: 309 words.
    Tokelau,
    /// Like `kärpänen`: 302 words.
    Kärpänen,
    /// Like `olhava`: 267 words.
    Olhava,
    /// Like `leivonmäki`: 251 words.
    Leivonmäki,
    /// Like `sammatti`: 238 words.
    Sammatti,
    /// Like `iivari`: 225 words.
    Iivari,
    /// Like `johannes`: 216 words.
    Johannes,
    /// Like `kestilä`: 206 words.
    Kestilä,
    /// Like `rita`: 194 words.
    Rita,
    /// Like `pyhäjärvi`: 164 words.
    Pyhäjärvi,
    /// Like `lahti`: 158 words.
    Lahti,
    /// Like `tulimaa`: 152 words.
    Tulimaa,
    /// Like `iniö`: 146 words.
    Iniö,
    /// Like `hietaniemi`: 145 words.
    Hietaniemi,
    /// Like `salmi`: 131 words.
    Salmi,
    /// Like `härmä`: 111 words.
    Härmä,
    /// Like `saari`: 108 words.
    Saari,
    /// Like `luukas`: 78 words.
    Luukas,
    /// Like `nutikka`: 71 words.
    Nutikka,
    /// Like `aaron`: 62 words.
    Aaron,
    /// Like `lotta`: 61 words.
    Lotta,
    /// Like `järvenpää`: 46 words.
    Järvenpää,
    /// Like `jäämeri`: 42 words.
    Jäämeri,
    /// Like `roine`: 34 words.
    Roine,
    /// Like `kärppä`: 30 words.
    Kärppä,
    /// Like `kaksoset`: 27 words.
    Kaksoset,
    /// Like `kakskerta`: 26 words.
    Kakskerta,
    /// Like `oinas`: 25 words.
    Oinas,
    /// Like `häme`: 23 words.
    Häme,
    /// Like `plejadit`: 18 words.
    Plejadit,
    /// Like `orivesi`: 17 words.
    Orivesi,
    /// Like `ahava`: 17 words.
    Ahava,
    /// Like `lanne`: 16 words.
    Lanne,
    /// Like `vesimies`: 14 words.
    Vesimies,
    /// Like `vehmaa`: 14 words.
    Vehmaa,
    /// Like `joensuu`: 13 words.
    Joensuu,
    /// Like `altai`: 12 words.
    Altai,
    /// Like `delfoi`: 11 words.
    Delfoi,
    /// Like `seem`: 9 words.
    Seem,
    /// Like `heinisuo`: 9 words.
    Heinisuo,
    /// Like `herkules`: 9 words.
    Herkules,
    /// Like `okko`: 9 words.
    Okko,
    /// Like `pohjantähti`: 7 words.
    Pohjantähti,
    /// Like `komorit`: 7 words.
    Komorit,
    /// Like `korppoo`: 7 words.
    Korppoo,
    /// Like `ilkka`: 6 words.
    Ilkka,
    /// Like `kaukomieli`: 6 words.
    Kaukomieli,
    /// Like `kristillisdemokraatit`: 6 words.
    Kristillisdemokraatit,
    /// Like `hölttä`: 6 words.
    Hölttä,
    /// Like `kainuu`: 6 words.
    Kainuu,
    /// Like `räty`: 6 words.
    Räty,
    /// Like `leijonat`: 6 words.
    Leijonat,
    /// Like `korkee`: 6 words.
    Korkee,
    /// Like `kalat`: 5 words.
    Kalat,
    /// Like `ahde`: 5 words.
    Ahde,
    /// Like `kauris`: 5 words.
    Kauris,
    /// Like `lehto`: 5 words.
    Lehto,
    /// Like `paasi`: 5 words.
    Paasi,
    /// Like `viisut`: 5 words.
    Viisut,
    /// Like `hermes`: 4 words.
    Hermes,
    /// Like `lepo`: 4 words.
    Lepo,
    /// Like `marjatta`: 4 words.
    Marjatta,
    /// Like `yrjänä`: 4 words.
    Yrjänä,
    /// Like `ilmatar`: 4 words.
    Ilmatar,
    /// Like `föglö`: 4 words.
    Föglö,
    /// Like `luopa`: 4 words.
    Luopa,
    /// Like `lohi`: 4 words.
    Lohi,
    /// Like `haukipudas`: 4 words.
    Haukipudas,
    /// Like `salokannel`: 4 words.
    Salokannel,
    /// Like `hyväkkä`: 4 words.
    Hyväkkä,
    /// Like `tehtaankatu`: 3 words.
    Tehtaankatu,
    /// Like `alavus`: 3 words.
    Alavus,
    /// Like `äikäs`: 3 words.
    Äikäs,
    /// Like `pyy`: 3 words.
    Pyy,
    /// Like `lähi-itä`: 3 words.
    Lähiitä,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 81] = [
        Declension::Makedonia,
        Declension::Ilmarinen,
        Declension::Salo,
        Declension::Hydra,
        Declension::Soini,
        Declension::Luxemburg,
        Declension::Tokelau,
        Declension::Kärpänen,
        Declension::Olhava,
        Declension::Leivonmäki,
        Declension::Sammatti,
        Declension::Iivari,
        Declension::Johannes,
        Declension::Kestilä,
        Declension::Rita,
        Declension::Pyhäjärvi,
        Declension::Lahti,
        Declension::Tulimaa,
        Declension::Iniö,
        Declension::Hietaniemi,
        Declension::Salmi,
        Declension::Härmä,
        Declension::Saari,
        Declension::Luukas,
        Declension::Nutikka,
        Declension::Aaron,
        Declension::Lotta,
        Declension::Järvenpää,
        Declension::Jäämeri,
        Declension::Roine,
        Declension::Kärppä,
        Declension::Kaksoset,
        Declension::Kakskerta,
        Declension::Oinas,
        Declension::Häme,
        Declension::Plejadit,
        Declension::Orivesi,
        Declension::Ahava,
        Declension::Lanne,
        Declension::Vesimies,
        Declension::Vehmaa,
        Declension::Joensuu,
        Declension::Altai,
        Declension::Delfoi,
        Declension::Seem,
        Declension::Heinisuo,
        Declension::Herkules,
        Declension::Okko,
        Declension::Pohjantähti,
        Declension::Komorit,
        Declension::Korppoo,
        Declension::Ilkka,
        Declension::Kaukomieli,
        Declension::Kristillisdemokraatit,
        Declension::Hölttä,
        Declension::Kainuu,
        Declension::Räty,
        Declension::Leijonat,
        Declension::Korkee,
        Declension::Kalat,
        Declension::Ahde,
        Declension::Kauris,
        Declension::Lehto,
        Declension::Paasi,
        Declension::Viisut,
        Declension::Hermes,
        Declension::Lepo,
        Declension::Marjatta,
        Declension::Yrjänä,
        Declension::Ilmatar,
        Declension::Föglö,
        Declension::Luopa,
        Declension::Lohi,
        Declension::Haukipudas,
        Declension::Salokannel,
        Declension::Hyväkkä,
        Declension::Tehtaankatu,
        Declension::Alavus,
        Declension::Äikäs,
        Declension::Pyy,
        Declension::Lähiitä,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 81] = [
    // Makedonia: 1,145 words (latvia, algeria, tunisia, libya, andorra, albania).
    declension!("makedonia", 1145, "~a";
    stem gen_sg: "~a- like makedonia";
    stem par_pl: "~- like makedonia";
    stem par_sg: "~aV- like makedonia";
    stem ine_sg: "~assV- like makedonia";
    stem pl: "~oi- like makedonia";
    stem ill_sg: "~aVn- like makedonia";
    stem ade_sg: "~allV- like makedonia";
    stem abl_sg: "~altV- like makedonia";
    stem all_sg: "~alle- like makedonia";
    stem ess_sg: "~anV- like makedonia";
    stem tra_sg: "~aks- like makedonia";
    nom: "~a", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~asi", "~amme", "~anne", _;
    ),
    // Ilmarinen: 1,144 words (ääninen, yksisarvinen, peukaloinen, virtanen, mäkinen, koskinen).
    declension!("ilmarinen", 1144, "~nen";
    stem gen_sg: "~se- like ilmarinen";
    stem par_pl: "~s- like ilmarinen";
    stem par_sg: "~stA- like ilmarinen";
    stem ine_sg: "~sessA- like makedonia";
    stem pl: "~si- like makedonia";
    stem ill_sg: "~seen- like ilmarinen";
    stem ade_sg: "~sellA- like makedonia";
    stem abl_sg: "~seltA- like makedonia";
    stem all_sg: "~selle- like makedonia";
    stem ess_sg: "~senA- like makedonia";
    stem tra_sg: "~seks- like makedonia";
    nom: "~nen", _;
    com: _, "~sineen";
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~sesi", "~semme", "~senne", _;
    ),
    // Salo: 883 words (belize, chile, monaco, nepal, nauru, peru).
    declension!("salo", 883, "~";
    stem gen_sg: "~- like ilmarinen";
    stem par_pl: "~- like salo";
    stem par_sg: "~A- like ilmarinen";
    stem ine_sg: "~ssA- like makedonia";
    stem pl: "~i- like makedonia";
    stem ill_sg: "~Vn- like ilmarinen";
    stem ade_sg: "~llA- like makedonia";
    stem abl_sg: "~ltA- like makedonia";
    stem all_sg: "~lle- like makedonia";
    stem ess_sg: "~nA- like makedonia";
    stem tra_sg: "~ks- like makedonia";
    nom: "~", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~si", "~mme", "~nne", _;
    ),
    // Hydra: 477 words (uganda, burma, laura, florida, louisiana, enna). Like Makedonia, except in 9 cells: gen pl, par pl, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, proper_noun_possessive_gen_pl 1pl, proper_noun_possessive_gen_pl 2pl, ….
    declension!("hydra", 477, "~a", like Makedonia;
    gen_: _, "~ojen";
    par: _, "~ojA";
    proper_noun_possessive_gen_pl: "~ojeni", "~ojesi", "~ojemme", "~ojenne", "~ojensA";
    proper_noun_possessive_par_pl: "~ojAni", _, _, _, "~ojAVn|~ojAnsV";
    ),
    // Soini: 466 words (burundi, djibouti, kiribati, malawi, pori, napoli).
    declension!("soini", 466, "~i";
    stem gen_sg: "~i- like ilmarinen";
    stem par_pl: "~- like soini";
    stem par_sg: "~iA- like ilmarinen";
    stem ine_sg: "~issA- like makedonia";
    stem pl: "~ei- like makedonia";
    stem ill_sg: "~iVn- like ilmarinen";
    stem ade_sg: "~illA- like makedonia";
    stem abl_sg: "~iltA- like makedonia";
    stem all_sg: "~ille- like makedonia";
    stem ess_sg: "~inA- like makedonia";
    stem tra_sg: "~iks- like makedonia";
    nom: "~i", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~isi", "~imme", "~inne", _;
    ),
    // Luxemburg: 339 words (israel, bangladesh, bahrain, bhutan, ecuador, gabon). Like Soini, except in 24 cells: nom sg, gen pl, ill pl, proper_noun_possessive_nom_sg 1sg, proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 2sg, ….
    declension!("luxemburg", 339, "~", like Soini;
    stem gen_sg: "~I- like ilmarinen";
    stem par_sg: "~IA- like ilmarinen";
    stem ine_sg: "~IssA- like makedonia";
    stem pl: "~ei- like luxemburg";
    stem ill_sg: "~Iin- like ilmarinen";
    stem ade_sg: "~IllA- like makedonia";
    stem abl_sg: "~IltA- like makedonia";
    stem all_sg: "~Ille- like makedonia";
    stem ess_sg: "~InA- like makedonia";
    stem tra_sg: "~Iks- like makedonia";
    nom: "~", _;
    gen_: _, "~Ien";
    ill: _, "~eIhin";
    proper_noun_possessive_nom_sg: "~Ini", _, _, _, "~InsA";
    proper_noun_possessive_nom_pl: _, "~Isi", "~Imme", "~Inne", _;
    proper_noun_possessive_gen_sg: _, "~Isi", "~Imme", "~Inne", _;
    proper_noun_possessive_gen_pl: "~Ieni", "~Iesi", "~Iemme", "~Ienne", "~IensA";
    proper_noun_possessive_par_pl: _, _, _, _, derived;
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_ill_pl: "~eIhini", _, _, _, "~eIhinsA";
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    proper_noun_possessive_com_pl: _, _, _, _, "~eineen";
    ),
    // Tokelau: 309 words (tokelau, palau, guinea-bissau, chisinau, raamattu, ahto). Like Salo with `ˇ` after each pattern.
    declension!("tokelau", 309, "~ˇ", like Salo with "ˇ";
    ),
    // Kärpänen: 302 words (kyyhkynen, väinämöinen, kärpänen, nieminen, hämäläinen, järvinen). Like Ilmarinen, except in 1 cell: com pl.
    declension!("kärpänen", 302, "~nen", like Ilmarinen;
    com: _, derived;
    ),
    // Olhava: 267 words (panama, tonga, moldova, minnesota, genova, oklahoma). Like Makedonia, except in 2 cells: proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3.
    declension!("olhava", 267, "~a", like Makedonia;
    stem par_pl: "~- like olhava";
    stem pl: "~i- like makedonia";
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    ),
    // Leivonmäki: 251 words (keltainenjoki, kilpi, tyynimeri, öljymäki, kaukoputki, mäki). Like Pyhäjärvi with `ˇ` after each pattern.
    declension!("leivonmäki", 251, "~iˇ", like Pyhäjärvi with "ˇ";
    ),
    // Sammatti: 238 words (helsinki, ahti, mississippi, tšekki, englanti, islanti). Like Soini with `ˇ` after each pattern.
    declension!("sammatti", 238, "~iˇ", like Soini with "ˇ";
    ),
    // Iivari: 225 words (mali, bali, japani, unkari, pietari, alttari). Like Aaron with `` after each pattern (`i` after ~), except in 24 cells: gen pl, par pl, ill sg, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, proper_noun_possessive_gen_pl 1pl, ….
    declension!("iivari", 225, "~i", like Aaron with "", "i" after "~";
    gen_: _, "~ien|~eiden|~eitten";
    par: _, "~eitA|~ejA";
    ill: "~iVn", _;
    proper_noun_possessive_gen_pl: "~ieni|~eideni|~eitteni", "~iesi|~eidesi|~eittesi", "~iemme|~eidemme|~eittemme", "~ienne|~eidenne|~eittenne", "~iensA|~eidensA|~eittensA";
    proper_noun_possessive_par_pl: "~eitAni|~ejAni", "~eitAsi|~ejAsi", "~eitAmme|~ejAmme", "~eitAnne|~ejAnne", "~eitAVn|~ejAVn|~eitAnsV|~ejansa";
    proper_noun_possessive_ine_pl: _, _, _, _, "~eissAVn|~eissAnsV";
    proper_noun_possessive_ela_pl: _, _, _, _, "~eistAVn|~eistAnsV";
    proper_noun_possessive_ill_sg: _, _, _, _, "~iVnsA";
    proper_noun_possessive_ill_pl: "~eihVni", _, _, _, _;
    proper_noun_possessive_ade_pl: _, _, _, _, "~eillAVn|~eillAnsV";
    proper_noun_possessive_abl_pl: _, _, _, _, "~eiltAVn|~eiltAnsV";
    proper_noun_possessive_all_pl: _, _, _, _, "~eilleen|~eillensA";
    proper_noun_possessive_ess_pl: _, _, _, _, "~einAVn|~einAnsV";
    proper_noun_possessive_tra_pl: _, _, _, _, "~eikseen|~eiksensA";
    proper_noun_possessive_abe_pl: _, _, _, _, "~eittAVn|~eittAnsV";
    proper_noun_possessive_com_pl: _, _, _, _, "~eineen|~einensA";
    ),
    // Johannes: 216 words (mauritius, barbados, nikolas, venus, uranus, andreas).
    declension!("johannes", 216, "~~";
    stem gen_sg: "~k~e- like ilmarinen";
    stem par_sg: "~~tA- like ilmarinen";
    stem ine_sg: "~k~essA- like makedonia";
    stem pl: "~k~i- like makedonia";
    stem ill_sg: "~k~een- like ilmarinen";
    stem ade_sg: "~k~ellA- like makedonia";
    stem abl_sg: "~k~eltA- like makedonia";
    stem all_sg: "~k~elle- like makedonia";
    stem ess_sg: "~k~enA- like makedonia";
    stem tra_sg: "~k~eks- like makedonia";
    nom: "~~", _;
    gen_: _, "~~ten|~k~ien";
    par: _, "~k~iA";
    ill: _, "~k~iin";
    ess: _, "~k~inA";
    proper_noun_possessive_nom_sg: "~k~eni", _, _, _, "~k~ensA";
    proper_noun_possessive_nom_pl: _, "~k~esi", "~k~emme", "~k~enne", _;
    proper_noun_possessive_gen_sg: _, "~k~esi", "~k~emme", "~k~enne", _;
    proper_noun_possessive_gen_pl: "~~teni|~k~ieni", "~~tesi|~k~iesi", "~~temme|~k~iemme", "~~tenne|~k~ienne", "~~tensA|~k~iensA";
    proper_noun_possessive_par_pl: "~k~iAni", _, _, _, "~k~iAVn|~k~iAnsV";
    proper_noun_possessive_ill_pl: "~k~iini", _, _, _, "~k~iinsA";
    proper_noun_possessive_ess_pl: "~k~inAni", "~k~inAsi", "~k~inAmme", "~k~inAnne", "~k~inAVn|~k~inAnsV";
    proper_noun_possessive_com_pl: "~k~ineni", _, _, _, "~k~ineen|~k~inensA";
    ),
    // Kestilä: 206 words (jenkkilä, helinä, luoteisväylä, rysälä, mäkelä, heikkilä).
    declension!("kestilä", 206, "~ä";
    stem gen_sg: "~ä- like makedonia";
    stem par_pl: "~- like kestilä";
    stem par_sg: "~äV- like makedonia";
    stem ine_sg: "~ässV- like makedonia";
    stem pl: "~öi- like makedonia";
    stem ill_sg: "~äVn- like makedonia";
    stem ade_sg: "~ällV- like makedonia";
    stem abl_sg: "~ältV- like makedonia";
    stem all_sg: "~älle- like makedonia";
    stem ess_sg: "~änV- like makedonia";
    stem tra_sg: "~äks- like makedonia";
    nom: "~ä", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~äsi", "~ämme", "~änne", _;
    ),
    // Rita: 194 words (itävalta, rita, veistotaltta, pirkka, lappeenranta, pekka). Like Hydra with `ˇ` after each pattern.
    declension!("rita", 194, "~aˇ", like Hydra with "ˇ";
    ),
    // Pyhäjärvi: 164 words (ilmajärvi, yläjärvi, ancylusjärvi, araljärvi, pohjois-suomi, etelä-suomi).
    declension!("pyhäjärvi", 164, "~i";
    stem gen_sg: "~e- like ilmarinen";
    stem par_pl: "~- like pyhäjärvi";
    stem par_sg: "~eA- like ilmarinen";
    stem ine_sg: "~essA- like makedonia";
    stem pl: "~i- like pyhäjärvi";
    stem ill_sg: "~eVn- like ilmarinen";
    stem ade_sg: "~ellA- like makedonia";
    stem abl_sg: "~eltA- like makedonia";
    stem all_sg: "~elle- like makedonia";
    stem ess_sg: "~enA- like makedonia";
    stem tra_sg: "~eks- like makedonia";
    nom: "~i", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, _;
    proper_noun_possessive_gen_sg: _, "~esi", "~emme", "~enne", _;
    ),
    // Lahti: 158 words (lahti, kurki, suomenlahti, pohjanlahti, persianlahti, meksikonlahti). Like Salmi with `ˇ` after each pattern.
    declension!("lahti", 158, "~iˇ", like Salmi with "ˇ";
    ),
    // Tulimaa: 152 words (ahvenanmaa, maa, thaimaa, swazimaa, tulimaa, hiidenmaa). Like Olhava, except in 12 cells: gen pl, par pl, ill pl, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, proper_noun_possessive_gen_pl 1pl, ….
    declension!("tulimaa", 152, "~a", like Olhava;
    stem par_sg: "~atV- like ilmarinen";
    stem ill_sg: "~ahVn- like makedonia";
    gen_: _, "~iden|~itten";
    par: _, "~itA";
    ill: _, "~ihin";
    proper_noun_possessive_gen_pl: "~ideni|~itteni", "~idesi|~ittesi", "~idemme|~ittemme", "~idenne|~ittenne", "~idensA|~ittensA";
    proper_noun_possessive_par_pl: "~itAni", _, _, _, "~itAVn|~itAnsV";
    proper_noun_possessive_ill_pl: "~ihini", _, _, _, "~ihinsA";
    ),
    // Iniö: 146 words (ontario, ohio, tokio, borneo, kuopio, kolmio). Like Salo, except in 2 cells: proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3.
    declension!("iniö", 146, "~", like Salo;
    stem par_pl: "~- like tapio";
    stem par_sg: "~tA- like ilmarinen";
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    ),
    // Hietaniemi: 145 words (hyväntoivonniemi, kirkkoniemi, koivuniemi, kangasniemi, myllyniemi, aittoniemi).
    declension!("hietaniemi", 145, "~mi";
    stem gen_sg: "~mV- like hietaniemi";
    stem par_pl: "~- like hietaniemi";
    stem ine_sg: "~mVssä- like makedonia";
    stem pl: "~mi- like hietaniemi";
    stem ill_sg: "~meVn- like hietaniemi";
    stem ade_sg: "~mVllä- like makedonia";
    stem abl_sg: "~mVltä- like makedonia";
    stem all_sg: "~mVlle- like hietaniemi";
    stem ess_sg: "~m- like hietaniemi";
    stem tra_sg: "~mVks- like hietaniemi";
    nom: "~mi", _;
    par: "~ntä|~meä", _;
    proper_noun_possessive_gen_sg: _, "~mesi", "~memme", "~menne", _;
    proper_noun_possessive_par_sg: _, _, _, _, "~ntäVn|~meäVn|~ntänsä|~meänsä";
    ),
    // Salmi: 131 words (suomi, salmi, vuoksi, talvi, luzoninsalmi, nurmi). Like Pyhäjärvi, except in 12 cells: par pl, ess pl, proper_noun_possessive_nom_pl 3, proper_noun_possessive_gen_pl 3, proper_noun_possessive_par_pl 1sg, proper_noun_possessive_par_pl 3, ….
    declension!("salmi", 131, "~i", like Pyhäjärvi;
    stem pl: "~i- like makedonia";
    par: _, "~iA";
    ess: _, "~inA";
    proper_noun_possessive_nom_pl: _, _, _, _, derived;
    proper_noun_possessive_gen_pl: _, _, _, _, "~iensA";
    proper_noun_possessive_par_pl: "~iAni", _, _, _, "~iAVn|~iAnsV";
    proper_noun_possessive_ill_pl: _, _, _, _, "~iinsA";
    proper_noun_possessive_ess_pl: "~inAni", "~inAsi", "~inAmme", "~inAnne", "~inAVn|~inAnsV";
    ),
    // Härmä: 111 words (venäjä, isä, valko-venäjä, jyväskylä, kuvanveistäjä, ryssä). Like Kestilä, except in 2 cells: proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3.
    declension!("härmä", 111, "~ä", like Kestilä;
    stem par_pl: "~- like härmä";
    stem pl: "~i- like hietaniemi";
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    ),
    // Saari: 108 words (mansaari, eteläsaari, pohjoissaari, nuoli, vesisaari, pöytävuori). Like Salmi, except in 2 cells: proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3.
    declension!("saari", 108, "~i", like Salmi;
    stem par_pl: "~- like ilmarinen";
    stem par_sg: "~tA- like ilmarinen";
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    ),
    // Luukas: 78 words (barnabas, luukas, opas, kangas, saarikangas, ahokas). Like Oinas with `ˇ` after each pattern.
    declension!("luukas", 78, "~sˇ", like Oinas with "ˇ";
    ),
    // Nutikka: 71 words (amerikka, riika, laatokka, rebekka, annukka, marjukka). Like Makedonia, except in 6 cells: nom sg, proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3, proper_noun_possessive_gen_sg 2sg, proper_noun_possessive_gen_sg 1pl, proper_noun_possessive_gen_sg 2pl.
    declension!("nutikka", 71, "~ka", like Makedonia;
    stem par_pl: "~- like nutikka";
    stem par_sg: "~kaV- like makedonia";
    stem ill_sg: "~kaVn- like makedonia";
    stem ess_sg: "~kanV- like makedonia";
    nom: "~ka", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~kasi", "~kamme", "~kanne", _;
    ),
    // Aaron: 62 words (jupiter, amsterdam, daniel, aaron, oregon, washington). Like Soini, except in 10 cells: nom sg, par pl, proper_noun_possessive_par_pl 1sg, proper_noun_possessive_par_pl 3, proper_noun_possessive_ine_pl 3, proper_noun_possessive_ill_pl 1sg, ….
    declension!("aaron", 62, "~", like Soini;
    stem pl: "~ei- like luxemburg";
    stem ill_sg: "~iin- like ilmarinen";
    nom: "~", _;
    par: _, "~eitA";
    proper_noun_possessive_par_pl: "~eitAni", _, _, _, derived;
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_ill_pl: "~eihini", _, _, _, _;
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    proper_noun_possessive_com_pl: _, _, _, _, "~eineen";
    ),
    // Lotta: 61 words (jukka, lotta, jutta, kalkutta, kolkka, jokimukka). Like Olhava with `ˇ` after each pattern.
    declension!("lotta", 61, "~aˇ", like Olhava with "ˇ";
    ),
    // Järvenpää: 46 words (mäenpää, järvenpää, tähkäpää, sillanpää, kankaanpää, pyhtää). Like Tulimaa, except in 9 cells: nom sg, proper_noun_possessive_nom_sg 1sg, proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 2sg, proper_noun_possessive_nom_pl 1pl, proper_noun_possessive_nom_pl 2pl, ….
    declension!("järvenpää", 46, "~ä", like Tulimaa;
    stem gen_sg: "~ä- like makedonia";
    stem par_sg: "~ätV- like ilmarinen";
    stem ine_sg: "~ässV- like makedonia";
    stem ill_sg: "~ähVn- like makedonia";
    stem ade_sg: "~ällV- like makedonia";
    stem abl_sg: "~ältV- like makedonia";
    stem all_sg: "~älle- like makedonia";
    stem ess_sg: "~änV- like makedonia";
    stem tra_sg: "~äks- like makedonia";
    nom: "~ä", _;
    proper_noun_possessive_nom_sg: "~äni", _, _, _, "~änsV";
    proper_noun_possessive_nom_pl: _, "~äsi", "~ämme", "~änne", _;
    proper_noun_possessive_gen_sg: _, "~äsi", "~ämme", "~änne", _;
    ),
    // Jäämeri: 42 words (kaspianmeri, mustameri, punainenmeri, vienanmeri, itämeri, pohjanmeri). Like Salmi, except in 15 cells: proper_noun_possessive_nom_sg 1sg, proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 2sg, proper_noun_possessive_nom_pl 1pl, proper_noun_possessive_nom_pl 2pl, proper_noun_possessive_nom_pl 3, ….
    declension!("jäämeri", 42, "~i", like Salmi;
    stem gen_sg: "~V- like hietaniemi";
    stem par_sg: "~ta- like ilmarinen";
    stem ine_sg: "~Vssä- like makedonia";
    stem pl: "~i- like luxemburg";
    stem ill_sg: "~VVn- like hietaniemi";
    stem ade_sg: "~Vllä- like makedonia";
    stem abl_sg: "~Vltä- like makedonia";
    stem all_sg: "~Vlle- like hietaniemi";
    stem ess_sg: "~Vnä- like makedonia";
    stem tra_sg: "~Vks- like hietaniemi";
    proper_noun_possessive_nom_sg: "~Vni", _, _, _, "~Vnsä";
    proper_noun_possessive_nom_pl: _, "~Vsi", "~Vmme", "~Vnne", "~VnsA";
    proper_noun_possessive_gen_sg: _, "~Vsi", "~Vmme", "~Vnne", _;
    proper_noun_possessive_par_pl: _, _, _, _, derived;
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    proper_noun_possessive_com_pl: _, _, _, _, "~ineen";
    ),
    // Roine: 34 words (tampere, joutsen, laine, purje, helle, halme). Like Tulimaa, except in 6 cells: nom sg, proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3, proper_noun_possessive_gen_sg 2sg, proper_noun_possessive_gen_sg 1pl, proper_noun_possessive_gen_sg 2pl.
    declension!("roine", 34, "~", like Tulimaa;
    stem gen_sg: "~V- like ilmarinen";
    stem par_pl: "~- like roine";
    stem par_sg: "~ttA- like ilmarinen";
    stem ine_sg: "~VssA- like makedonia";
    stem ill_sg: "~eseen- like ilmarinen";
    stem ade_sg: "~VllA- like makedonia";
    stem abl_sg: "~VltA- like makedonia";
    stem all_sg: "~Vlle- like makedonia";
    stem ess_sg: "~VnA- like makedonia";
    stem tra_sg: "~Vks- like makedonia";
    nom: "~", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~Vsi", "~Vmme", "~Vnne", _;
    ),
    // Kärppä: 30 words (kärppä, pyhäselkä, maanselkä, suomenselkä, pyhäntä, salpausselkä). Like Härmä with `ˇ` after each pattern.
    declension!("kärppä", 30, "~äˇ", like Härmä with "ˇ";
    ),
    // Kaksoset: 27 words (färsaaret, kalliovuoret, huippuvuoret, kaksoset, seulaset, atlasvuoret). Like Saari, except in 56 cells: nom sg, par sg, par pl, ine sg, ela sg, ill sg, ….
    declension!("kaksoset", 27, "~et", like Saari;
    nom: "~et", _;
    par: derived, "~ia";
    ine: derived, _;
    ela: derived, _;
    ill: derived, _;
    ade: derived, _;
    abl: derived, _;
    all: derived, _;
    ess: derived, _;
    tra: derived, _;
    abe: derived, _;
    proper_noun_possessive_nom_sg: derived, _, _, _, derived;
    proper_noun_possessive_nom_pl: "~eni", _, _, _, "~ensA";
    proper_noun_possessive_gen_sg: _, derived, derived, derived, _;
    proper_noun_possessive_par_sg: _, _, _, _, derived;
    proper_noun_possessive_par_pl: "~iani", _, _, _, "~iaan|~iAnsV";
    proper_noun_possessive_ine_sg: _, _, _, _, derived;
    proper_noun_possessive_ela_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_ill_sg: _, _, _, _, derived;
    proper_noun_possessive_ill_pl: _, _, _, _, "~iinsa";
    proper_noun_possessive_ade_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_abl_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_all_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_ess_sg: _, _, _, _, derived;
    proper_noun_possessive_tra_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_abe_sg: derived, derived, derived, derived, derived;
    ),
    // Kakskerta: 26 words (eurooppa, kreikka, etelä-afrikka, pohjois-amerikka, etelä-amerikka, afrikka). Like Makedonia with `ˇ` after each pattern.
    declension!("kakskerta", 26, "~aˇ", like Makedonia with "ˇ";
    ),
    // Oinas: 25 words (valas, oinas, pythagoras, tursas, jeremias, armas). Like Jäämeri, except in 14 cells: nom sg, gen pl, par pl, ill pl, proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 3, ….
    declension!("oinas", 25, "~s", like Jäämeri;
    stem gen_sg: "~V- like makedonia";
    stem par_sg: "~stV- like ilmarinen";
    stem ine_sg: "~VssV- like makedonia";
    stem ill_sg: "~VseVn- like ilmarinen";
    stem ade_sg: "~VllV- like makedonia";
    stem abl_sg: "~VltV- like makedonia";
    stem all_sg: "~Vlle- like makedonia";
    stem ess_sg: "~VnV- like makedonia";
    stem tra_sg: "~Vks- like makedonia";
    nom: "~s", _;
    gen_: _, "~iden";
    par: _, "~itA";
    ill: _, "~isVin";
    proper_noun_possessive_nom_sg: _, _, _, _, "~VnsV";
    proper_noun_possessive_nom_pl: _, _, _, _, derived;
    proper_noun_possessive_gen_pl: "~ideni", "~idesi", "~idemme", "~idenne", "~idensA";
    proper_noun_possessive_par_pl: "~itAni", _, _, _, _;
    proper_noun_possessive_ill_pl: "~isVVni", _, _, _, "~isVinsA";
    ),
    // Häme: 23 words (käärme, pere, lohikäärme, vesikäärme, häme, filippiläiskirje). Like Jäämeri, except in 18 cells: nom sg, gen pl, par pl, ill pl, ess pl, proper_noun_possessive_nom_pl 3, ….
    declension!("häme", 23, "~", like Jäämeri;
    stem par_sg: "~ttä- like ilmarinen";
    stem pl: "~i- like häme";
    stem ill_sg: "~eseen- like hietaniemi";
    nom: "~", _;
    gen_: _, "~iden";
    par: _, "~itä";
    ill: _, "~isVin";
    ess: _, "~inä";
    proper_noun_possessive_nom_pl: _, _, _, _, derived;
    proper_noun_possessive_gen_pl: "~ideni", "~idesi", "~idemme", "~idenne", "~idensä";
    proper_noun_possessive_par_pl: "~itäni", _, _, _, _;
    proper_noun_possessive_ill_pl: "~isVini", _, _, _, "~isVinsä";
    proper_noun_possessive_ess_pl: "~inäni", "~inäsi", "~inämme", "~inänne", _;
    ),
    // Plejadit: 18 words (andit, alpit, molukit, plejadit, seychellit, baleaarit). Like Soini, except in 50 cells: nom sg, par sg, ine sg, ela sg, ill sg, ade sg, ….
    declension!("plejadit", 18, "~it", like Soini;
    stem par_pl: "~- like plejadit";
    nom: "~it", _;
    par: derived, _;
    ine: derived, _;
    ela: derived, _;
    ill: derived, _;
    ade: derived, _;
    abl: derived, _;
    all: derived, _;
    ess: derived, _;
    tra: derived, _;
    abe: derived, _;
    proper_noun_possessive_nom_sg: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, derived, derived, derived, _;
    proper_noun_possessive_par_sg: _, _, _, _, derived;
    proper_noun_possessive_ine_sg: _, _, _, _, derived;
    proper_noun_possessive_ela_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_ill_sg: _, _, _, _, derived;
    proper_noun_possessive_ade_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_abl_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_all_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_ess_sg: _, _, _, _, derived;
    proper_noun_possessive_tra_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_abe_sg: derived, derived, derived, derived, derived;
    ),
    // Orivesi: 17 words (haapavesi, kuorevesi, orivesi, ruovesi, kiuruvesi, heinävesi).
    declension!("orivesi", 17, "~si";
    stem gen_sg: "~d- like orivesi";
    stem par_sg: "~ttä- like ilmarinen";
    stem pl: "~si- like häme";
    stem ill_sg: "~teVn- like hietaniemi";
    stem ade_sg: "~d- like orivesi";
    stem abl_sg: "~d- like orivesi";
    stem all_sg: "~d- like orivesi";
    stem ess_sg: "~tenä- like makedonia";
    stem tra_sg: "~d- like orivesi";
    nom: "~si", _;
    gen_: _, "~sien";
    par: _, "~siä";
    ine: "~dVssä", _;
    ill: _, "~siin";
    ess: _, "~sinä";
    proper_noun_possessive_nom_sg: "~teni", _, _, _, "~tensä";
    proper_noun_possessive_nom_pl: _, "~tesi", "~temme", "~tenne", _;
    proper_noun_possessive_gen_sg: _, "~tesi", "~temme", "~tenne", _;
    proper_noun_possessive_gen_pl: "~sieni", "~siesi", "~siemme", "~sienne", "~siensä";
    proper_noun_possessive_par_pl: "~siäni", _, _, _, _;
    proper_noun_possessive_ine_sg: _, _, _, _, "~dVssäVn|~dessänsV";
    proper_noun_possessive_ill_pl: "~siini", _, _, _, "~siinsä";
    proper_noun_possessive_ess_pl: "~sinäni", "~sinäsi", "~sinämme", "~sinänne", _;
    proper_noun_possessive_com_pl: "~sineni", _, _, _, "~sineen";
    ),
    // Ahava: 17 words (ghana, formosa, joanna, juhana, ilona, mimosa). Like Makedonia, except in 29 cells: gen pl, par pl, ill pl, ess pl, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, ….
    declension!("ahava", 17, "~a", like Makedonia;
    stem pl: "~- like ahava";
    gen_: _, "~ien|~oiden|~oitten";
    par: _, "~iA|~oitA";
    ill: _, "~iin|~oihin";
    ess: _, "~oinA|~inA";
    proper_noun_possessive_gen_pl: "~ieni|~oideni|~oitteni", "~iesi|~oidesi|~oittesi", "~iemme|~oidemme|~oittemme", "~ienne|~oidenne|~oittenne", "~iensA|~oidensA|~oittensA";
    proper_noun_possessive_par_pl: "~iAni|~oitAni", "~iAsi|~oitAsi", "~iAmme|~oitAmme", "~iAnne|~oitAnne", "~iAVn|~oitAVn|~iAnsV|~oitAnsV";
    proper_noun_possessive_ill_pl: "~iini|~oihini", "~iisi|~oihisi", "~iimme|~oihimme", "~iinne|~oihinne", "~iinsA|~oihinsA";
    proper_noun_possessive_ess_pl: "~oinAni|~inAni", "~oinAsi|~inAsi", "~oinAmme|~inAmme", "~oinAnne|~inAnne", "~oinAVn|~inAVn|~oinAnsV|~inansa";
    proper_noun_possessive_com_pl: "~oineni|~ineni", "~oinesi|~inesi", "~oinemme|~inemme", "~oinenne|~inenne", "~oineen|~ineen|~oinensA|~inensa";
    ),
    // Lanne: 16 words (rinne, päijänne, selänne, alanne, ylänne, kaarre). Like Roine with `ˇ` after each pattern.
    declension!("lanne", 16, "~ˇ", like Roine with "ˇ";
    ),
    // Vesimies: 14 words (mies, teräsmies, vesimies, ajomies, jousimies, häkämies).
    declension!("vesimies", 14, "~s";
    stem gen_sg: "~he- like hietaniemi";
    stem par_sg: "~stä- like ilmarinen";
    stem ine_sg: "~hessä- like makedonia";
    stem pl: "~hi- like hietaniemi";
    stem ill_sg: "~hVVn- like hietaniemi";
    stem ade_sg: "~hellä- like makedonia";
    stem abl_sg: "~heltä- like makedonia";
    stem all_sg: "~helle- like hietaniemi";
    stem ess_sg: "~henä- like makedonia";
    stem tra_sg: "~heks- like hietaniemi";
    nom: "~s", _;
    gen_: _, "~sten|~hien";
    par: _, "~hIä";
    ill: _, "~hIin";
    ess: _, "~hinä";
    proper_noun_possessive_nom_sg: "~heni", _, _, _, "~hensä";
    proper_noun_possessive_nom_pl: _, "~hesi", "~hemme", "~henne", _;
    proper_noun_possessive_gen_sg: _, "~hesi", "~hemme", "~henne", _;
    proper_noun_possessive_gen_pl: "~steni|~hieni", "~stesi|~hiesi", "~stemme|~hiemme", "~stenne|~hienne", "~stensä|~hiensä";
    proper_noun_possessive_par_pl: "~hIäni", _, _, _, "~hIäVn|~hIänsV";
    proper_noun_possessive_ill_pl: "~hIini", _, _, _, "~hIinsä";
    proper_noun_possessive_ess_pl: "~hinäni", "~hinäsi", "~hinämme", "~hinänne", "~hinäVn|~hinänsV";
    proper_noun_possessive_com_pl: "~hineni", _, _, _, "~hineen|~hinensä";
    ),
    // Vehmaa: 14 words (saimaa, vantaa, loimaa, karjaa, akaa, vehmaa). Like Tulimaa, except in 19 cells: gen pl, ill pl, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, proper_noun_possessive_gen_pl 1pl, proper_noun_possessive_gen_pl 2pl, ….
    declension!("vehmaa", 14, "~a", like Tulimaa;
    stem par_sg: "~atV- like vehmaa";
    stem pl: "~i- like luxemburg";
    stem ill_sg: "~aseVn- like ilmarinen";
    stem ade_sg: "~allV- like vehmaa";
    stem abl_sg: "~altV- like vehmaa";
    stem all_sg: "~alle- like vehmaa";
    stem tra_sg: "~aks- like vehmaa";
    gen_: _, "~iden";
    ill: _, "~isVin";
    proper_noun_possessive_gen_pl: "~ideni", "~idesi", "~idemme", "~idenne", "~idensA";
    proper_noun_possessive_par_pl: _, _, _, _, derived;
    proper_noun_possessive_ine_sg: _, _, _, _, derived;
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_ela_sg: _, _, _, _, "~astVVn";
    proper_noun_possessive_ill_pl: "~isVVni", _, _, _, "~isVinsA";
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_sg: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    proper_noun_possessive_abe_sg: _, _, _, _, "~attVVn";
    proper_noun_possessive_com_pl: _, _, _, _, "~ineen";
    ),
    // Joensuu: 13 words (kuu, joensuu, chișinău, pielisensuu, ojansuu, kujansuu). Like Vehmaa, except in 14 cells: nom sg, ine sg, ill pl, ess sg, proper_noun_possessive_nom_sg 1sg, proper_noun_possessive_nom_sg 3, ….
    declension!("joensuu", 13, "~u", like Vehmaa;
    stem gen_sg: "~u- like joensuu";
    stem par_sg: "~utA- like vehmaa";
    stem ill_sg: "~uhVn- like ilmarinen";
    stem ade_sg: "~ullA- like vehmaa";
    stem abl_sg: "~ultA- like vehmaa";
    stem all_sg: "~ulle- like vehmaa";
    stem tra_sg: "~uks- like vehmaa";
    nom: "~u", _;
    ine: "~ussA", _;
    ill: _, "~ihin";
    ess: "~unA", _;
    proper_noun_possessive_nom_sg: "~uni", _, _, _, "~unsA";
    proper_noun_possessive_nom_pl: _, "~usi", "~umme", "~unne", _;
    proper_noun_possessive_gen_sg: _, "~usi", "~umme", "~unne", _;
    proper_noun_possessive_ill_pl: "~ihini", _, _, _, "~ihinsA";
    ),
    // Altai: 12 words (paraguay, uruguay, brunei, mumbai, kai, aleksei).
    declension!("altai", 12, "~";
    stem gen_sg: "~- like altai";
    stem par_pl: "~- like altai";
    stem par_sg: "~ta- like ilmarinen";
    stem ine_sg: "~ssa- like makedonia";
    stem pl: "~- like luxemburg";
    stem ill_sg: "~hin- like altai";
    stem ade_sg: "~lla- like makedonia";
    stem abl_sg: "~lta- like makedonia";
    stem all_sg: "~lle- like altai";
    stem ess_sg: "~na- like makedonia";
    stem tra_sg: "~ks- like altai";
    nom: "~", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, _;
    proper_noun_possessive_gen_sg: _, "~si", "~mme", "~nne", _;
    ),
    // Delfoi: 11 words (niili, delfoi, jenisei, filippoi, máni, petroskoi). Like Altai, except in 3 cells: proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 3, proper_noun_possessive_ill_pl 1sg.
    declension!("delfoi", 11, "~", like Altai;
    stem gen_sg: "~- like ilmarinen";
    stem par_sg: "~tA- like ilmarinen";
    stem ine_sg: "~ssA- like makedonia";
    stem ill_sg: "~hin- like ilmarinen";
    stem ade_sg: "~llA- like makedonia";
    stem abl_sg: "~ltA- like makedonia";
    stem all_sg: "~lle- like makedonia";
    stem ess_sg: "~nA- like makedonia";
    stem tra_sg: "~ks- like makedonia";
    proper_noun_possessive_nom_sg: _, _, _, _, "~nsA";
    proper_noun_possessive_nom_pl: _, _, _, _, derived;
    proper_noun_possessive_ill_pl: "~seVni", _, _, _, _;
    ),
    // Seem: 9 words (perth, antwerpen, pohjois-jemen, tšeljabinsk, mannerheim, korsnäs).
    declension!("seem", 9, "~";
    stem gen_sg: "~- like seem";
    stem par_pl: "~- like seem";
    stem par_sg: "~iä- like ilmarinen";
    stem ine_sg: "~issä- like makedonia";
    stem pl: "~ei- like häme";
    stem ill_sg: "~iin- like hietaniemi";
    stem ade_sg: "~illä- like makedonia";
    stem abl_sg: "~iltä- like makedonia";
    stem all_sg: "~ille- like hietaniemi";
    stem ess_sg: "~inä- like makedonia";
    stem tra_sg: "~iks- like hietaniemi";
    nom: "~", _;
    proper_noun_possessive_gen_sg: _, "~isi", "~imme", "~inne", _;
    ),
    // Heinisuo: 9 words (kallasvuo, salmensuo, heinisuo, lahdensuo, ruskeasuo, honkasuo).
    declension!("heinisuo", 9, "~u~";
    stem gen_sg: "~u~- like heinisuo";
    stem pl: "~~i- like luxemburg";
    stem ill_sg: "~u~hon- like altai";
    stem ade_sg: "~u~lla- like heinisuo";
    stem abl_sg: "~u~lta- like heinisuo";
    stem all_sg: "~u~lle- like vehmaa";
    stem tra_sg: "~u~ks- like vehmaa";
    nom: "~u~", _;
    gen_: _, "~~iden";
    par: "~u~ta", "~~itA";
    ine: "~u~ssa", _;
    ill: _, "~~ihin";
    ess: "~u~na", "~~inA";
    proper_noun_possessive_nom_sg: "~u~ni", _, _, _, "~u~nsa";
    proper_noun_possessive_nom_pl: _, "~u~si", "~u~mme", "~u~nne", _;
    proper_noun_possessive_gen_sg: _, "~u~si", "~u~mme", "~u~nne", _;
    proper_noun_possessive_gen_pl: "~~ideni", "~~idesi", "~~idemme", "~~idenne", "~~idensA";
    proper_noun_possessive_par_sg: _, _, _, _, "~u~taan";
    proper_noun_possessive_par_pl: "~~itAni", _, _, _, _;
    proper_noun_possessive_ill_pl: "~~ihini", _, _, _, "~~ihinsA";
    proper_noun_possessive_ess_pl: "~~inAni", "~~inAsi", "~~inAmme", "~~inAnne", _;
    proper_noun_possessive_com_pl: "~~ineni", _, _, _, "~~ineen";
    ),
    // Herkules: 9 words (sokrates, aristoteles, herakles, hippokrates, kserkses, herkules). Like Roine with `` after each pattern (`s` after ~), except in 28 cells: gen pl, par sg, par pl, ill sg, ill pl, proper_noun_possessive_gen_pl 1sg, ….
    declension!("herkules", 9, "~s", like Roine with "", "s" after "~";
    gen_: _, "~Iden";
    par: "~stA", "~ItA";
    ill: "~VsVVn", "~IsVin";
    proper_noun_possessive_gen_pl: "~Ideni", "~Idesi", "~Idemme", "~Idenne", "~IdensA";
    proper_noun_possessive_par_sg: _, _, _, _, "~stAVn|~stAnsV";
    proper_noun_possessive_par_pl: "~ItAni", _, _, _, derived;
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_ela_pl: _, _, _, _, "~istAVn";
    proper_noun_possessive_ill_sg: _, _, _, _, "~VsVVnsA";
    proper_noun_possessive_ill_pl: "~IsVVni", derived, derived, derived, "~IsVinsA";
    proper_noun_possessive_ade_pl: _, _, _, _, "~illAVn";
    proper_noun_possessive_abl_pl: _, _, _, _, "~iltAVn";
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    proper_noun_possessive_abe_pl: _, _, _, _, "~ittAVn";
    proper_noun_possessive_com_pl: _, _, _, _, "~ineen";
    ),
    // Okko: 9 words (turku, kouki, kurko, haiko, pitko, louko). Like Heinisuo, except in 6 cells: nom sg, proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3, proper_noun_possessive_gen_sg 2sg, proper_noun_possessive_gen_sg 1pl, proper_noun_possessive_gen_sg 2pl.
    declension!("okko", 9, "~k~", like Heinisuo;
    stem gen_sg: "~~- like ilmarinen";
    stem par_pl: "~k~- like okko";
    stem par_sg: "~k~A- like ilmarinen";
    stem ine_sg: "~~ssA- like makedonia";
    stem pl: "~~i- like makedonia";
    stem ill_sg: "~k~Vn- like ilmarinen";
    stem ade_sg: "~~llA- like makedonia";
    stem abl_sg: "~~ltA- like makedonia";
    stem all_sg: "~~lle- like makedonia";
    stem ess_sg: "~k~nA- like makedonia";
    stem tra_sg: "~~ks- like makedonia";
    nom: "~k~", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~k~si", "~k~mme", "~k~nne", _;
    ),
    // Pohjantähti: 7 words (pohjantähti, seitsentähti, aamulehti, lehti, joulutähti, tähti).
    declension!("pohjantähti", 7, "~ti";
    stem gen_sg: "~de- like hietaniemi";
    stem par_pl: "~t- like pohjantähti";
    stem par_sg: "~teä- like ilmarinen";
    stem ine_sg: "~dessä- like makedonia";
    stem pl: "~di- like hietaniemi";
    stem ill_sg: "~teVn- like hietaniemi";
    stem ade_sg: "~dellä- like makedonia";
    stem abl_sg: "~deltä- like makedonia";
    stem all_sg: "~delle- like hietaniemi";
    stem ess_sg: "~tenä- like makedonia";
    stem tra_sg: "~deks- like hietaniemi";
    nom: "~ti", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~tesi", "~temme", "~tenne", _;
    ),
    // Komorit: 7 words (komorit, antillit, azorit, kuriilit, helmarit, lattarit). Like Plejadit, except in 20 cells: gen pl, par pl, ill pl, proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 2sg, proper_noun_possessive_nom_pl 1pl, ….
    declension!("komorit", 7, "~it", like Plejadit;
    gen_: _, "~Ien|~eIden|~eitten";
    par: _, "~eItA|~eja";
    ill: _, "~eIhin";
    proper_noun_possessive_nom_pl: "~Ini", "~Isi", "~Imme", "~Inne", "~InsA";
    proper_noun_possessive_gen_pl: "~Ieni|~eIdeni|~eitteni", "~Iesi|~eIdesi|~eittesi", "~Iemme|~eIdemme|~eittemme", "~Ienne|~eIdenne|~eittenne", "~IensA|~eIdensA|~eittensa";
    proper_noun_possessive_par_pl: "~eItAni|~ejani", "~eItAsi|~ejasi", "~eItAmme|~ejamme", "~eItAnne|~ejanne", "~eItAVn|~ejAVn|~eitAnsV|~ejansa";
    proper_noun_possessive_ill_pl: "~eIhini", _, _, _, "~eIhinsA";
    ),
    // Korppoo: 7 words (espoo, lontoo, porvoo, suur-lontoo, inkoo, sipoo). Like Vehmaa, except in 12 cells: nom sg, ine sg, ess sg, proper_noun_possessive_nom_sg 1sg, proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 2sg, ….
    declension!("korppoo", 7, "~o", like Vehmaa;
    stem gen_sg: "~o- like joensuu";
    stem par_sg: "~otA- like vehmaa";
    stem ill_sg: "~oseVn- like ilmarinen";
    stem ade_sg: "~ollA- like vehmaa";
    stem abl_sg: "~oltA- like vehmaa";
    stem all_sg: "~olle- like vehmaa";
    stem tra_sg: "~oks- like vehmaa";
    nom: "~o", _;
    ine: "~ossA", _;
    ess: "~onA", _;
    proper_noun_possessive_nom_sg: "~oni", _, _, _, "~onsA";
    proper_noun_possessive_nom_pl: _, "~osi", "~omme", "~onne", "~onsE";
    proper_noun_possessive_gen_sg: _, "~osi", "~omme", "~onne", _;
    ),
    // Ilkka: 6 words (vaaka, haka, vatka, kruununhaka, kivihaka, koivuhaka). Like Nutikka, except in 18 cells: gen pl, par pl, ill pl, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, proper_noun_possessive_gen_pl 1pl, ….
    declension!("ilkka", 6, "~ka", like Nutikka;
    gen_: _, "~kojen";
    par: _, "~kojA";
    ill: _, "~koihin";
    proper_noun_possessive_gen_pl: "~kojeni", "~kojesi", "~kojemme", "~kojenne", "~kojensA";
    proper_noun_possessive_par_pl: "~kojAni", derived, derived, derived, "~kojAVn|~kojAnsV";
    proper_noun_possessive_ill_pl: "~koihini", derived, derived, derived, "~koihinsA";
    ),
    // Kaukomieli: 6 words (kaukomieli, vieri, kallivieri, kangasvieri, tienvieri, suonvieri). Like Pyhäjärvi, except in 11 cells: gen pl, proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 3, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, proper_noun_possessive_gen_pl 1pl, ….
    declension!("kaukomieli", 6, "~i", like Pyhäjärvi;
    stem gen_sg: "~e- like hietaniemi";
    stem par_sg: "~tä- like ilmarinen";
    stem ine_sg: "~essä- like makedonia";
    stem pl: "~i- like hietaniemi";
    stem ill_sg: "~eVn- like hietaniemi";
    stem ade_sg: "~ellä- like makedonia";
    stem abl_sg: "~eltä- like makedonia";
    stem all_sg: "~elle- like hietaniemi";
    stem ess_sg: "~enä- like makedonia";
    stem tra_sg: "~eks- like hietaniemi";
    gen_: _, "~ten|~ien";
    proper_noun_possessive_nom_sg: _, _, _, _, "~ensä";
    proper_noun_possessive_nom_pl: _, _, _, _, derived;
    proper_noun_possessive_gen_pl: "~teni|~ieni", "~tesi|~iesi", "~temme|~iemme", "~tenne|~ienne", "~tensä|~iensä";
    proper_noun_possessive_par_pl: _, _, _, _, "~iäVn|~iänsV";
    proper_noun_possessive_ess_pl: _, _, _, _, "~inäVn|~inänsV";
    proper_noun_possessive_com_pl: _, _, _, _, "~ineen|~inensä";
    ),
    // Kristillisdemokraatit: 6 words (kristillisdemokraatit, aleutit, karpaatit, lofootit, emiraatit, arabiemiraatit). Like Plejadit.
    declension!("kristillisdemokraatit", 6, "~it", like Plejadit;
    stem par_pl: "~t- like plejadit";
    ),
    // Hölttä: 6 words (mänttä, kenttä, hölttä, skyttä, röyttä, mäntykenttä). Like Salo, except in 6 cells: nom sg, proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3, proper_noun_possessive_gen_sg 2sg, proper_noun_possessive_gen_sg 1pl, proper_noun_possessive_gen_sg 2pl.
    declension!("hölttä", 6, "~tä", like Salo;
    stem gen_sg: "~A- like makedonia";
    stem par_pl: "~t- like hölttä";
    stem par_sg: "~täV- like makedonia";
    stem ine_sg: "~AssV- like makedonia";
    stem ill_sg: "~täVn- like makedonia";
    stem ade_sg: "~AllV- like makedonia";
    stem abl_sg: "~AltV- like makedonia";
    stem all_sg: "~Alle- like makedonia";
    stem ess_sg: "~tänV- like makedonia";
    stem tra_sg: "~Aks- like makedonia";
    nom: "~tä", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~täsi", "~tämme", "~tänne", _;
    ),
    // Kainuu: 6 words (kainuu, hyvinkää, ylikainuu, keuruu, lappee, vuolee). Like Delfoi, except in 60 cells: nom pl, gen pl, par pl, ine pl, ela pl, ill pl, ….
    declension!("kainuu", 6, "~", like Delfoi;
    stem gen_sg: "~- like kainuu";
    stem ill_sg: "~seen- like ilmarinen";
    nom: _, derived;
    gen_: _, derived;
    par: _, derived;
    ine: _, derived;
    ela: _, derived;
    ill: _, derived;
    ade: _, derived;
    abl: _, derived;
    all: _, derived;
    ess: _, derived;
    abe: _, derived;
    proper_noun_possessive_nom_pl: _, derived, derived, derived, _;
    proper_noun_possessive_gen_pl: derived, derived, derived, derived, derived;
    proper_noun_possessive_par_pl: derived, _, _, _, _;
    proper_noun_possessive_ine_pl: derived, derived, derived, derived, _;
    proper_noun_possessive_ela_pl: derived, derived, derived, derived, derived;
    proper_noun_possessive_ill_pl: derived, _, _, _, derived;
    proper_noun_possessive_ade_pl: derived, derived, derived, derived, derived;
    proper_noun_possessive_abl_pl: derived, derived, derived, derived, derived;
    proper_noun_possessive_all_pl: derived, derived, derived, derived, _;
    proper_noun_possessive_ess_pl: derived, derived, derived, derived, _;
    proper_noun_possessive_tra_pl: derived, derived, derived, derived, _;
    proper_noun_possessive_abe_pl: derived, derived, derived, derived, derived;
    proper_noun_possessive_com_pl: derived, _, _, _, derived;
    ),
    // Räty: 6 words (pöytä, räty, ruutu, vihti, kytö, käyhty).
    declension!("räty", 6, "~t~";
    stem gen_sg: "~d~- like hietaniemi";
    stem par_pl: "~t~- like kytö";
    stem par_sg: "~t~ä- like ilmarinen";
    stem ine_sg: "~d~ssä- like makedonia";
    stem pl: "~d~i- like hietaniemi";
    stem ade_sg: "~d~llä- like makedonia";
    stem abl_sg: "~d~ltä- like makedonia";
    stem all_sg: "~d~lle- like hietaniemi";
    stem ess_sg: "~t~nä- like makedonia";
    stem tra_sg: "~d~ks- like hietaniemi";
    nom: "~t~", _;
    ill: "~t~Vn", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~t~si", "~t~mme", "~t~nne", _;
    proper_noun_possessive_ill_sg: _, _, _, _, "~t~VnsE";
    ),
    // Leijonat: 6 words (alankomaat, pohjoismaat, ajokoirat, huuhkajat, leijonat, pikkuhuuhkajat). Like Kaksoset, except in 14 cells: nom sg, nom pl, gen pl, proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 2sg, proper_noun_possessive_nom_pl 1pl, ….
    declension!("leijonat", 6, "~at", like Kaksoset;
    nom: "~at", "~at";
    gen_: _, "~Ien";
    proper_noun_possessive_nom_pl: "~Ani", "~Asi", "~Amme", "~Anne", "~AnsV";
    proper_noun_possessive_gen_pl: "~Ieni", "~Iesi", "~Iemme", "~Ienne", "~IensA";
    proper_noun_possessive_par_pl: _, _, _, _, "~iaan|~IAnsV";
    ),
    // Korkee: 6 words (tennessee, korkee, selkee, suvitie, talvitie, suontee). Like Salmi, except in 20 cells: nom sg, gen pl, par pl, ill pl, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, ….
    declension!("korkee", 6, "~e", like Salmi;
    stem gen_sg: "~e- like joensuu";
    stem par_sg: "~etA- like vehmaa";
    stem pl: "~i- like luxemburg";
    stem ill_sg: "~ehVn- like ilmarinen";
    stem ade_sg: "~ellA- like vehmaa";
    stem abl_sg: "~eltA- like vehmaa";
    stem all_sg: "~elle- like vehmaa";
    stem tra_sg: "~eks- like vehmaa";
    nom: "~e", _;
    gen_: _, "~Iden";
    par: _, "~ItA";
    ill: _, "~Ihin";
    proper_noun_possessive_gen_pl: "~Ideni", "~Idesi", "~Idemme", "~Idenne", "~IdensA";
    proper_noun_possessive_par_pl: "~ItAni", _, _, _, derived;
    proper_noun_possessive_ine_sg: _, _, _, _, derived;
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_ill_pl: "~esVVni", _, _, _, "~IhinsA";
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_sg: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    proper_noun_possessive_com_pl: _, _, _, _, "~ineen";
    ),
    // Kalat: 5 words (yhdysvallat, kalat, virrat, aikakirjat, linjat). Like Hydra, except in 55 cells: nom sg, par sg, ine sg, ela sg, ill sg, ill pl, ….
    declension!("kalat", 5, "~at", like Hydra;
    nom: "~at", _;
    par: derived, _;
    ine: derived, _;
    ela: derived, _;
    ill: derived, "~oIhin";
    ade: derived, _;
    abl: derived, _;
    all: derived, _;
    ess: derived, _;
    tra: derived, _;
    abe: derived, _;
    proper_noun_possessive_nom_sg: derived, _, _, _, derived;
    proper_noun_possessive_nom_pl: "~ani", _, _, _, "~ansV";
    proper_noun_possessive_gen_sg: _, derived, derived, derived, _;
    proper_noun_possessive_par_sg: _, _, _, _, derived;
    proper_noun_possessive_ine_sg: _, _, _, _, derived;
    proper_noun_possessive_ela_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_ill_sg: _, _, _, _, derived;
    proper_noun_possessive_ill_pl: "~oIhini", _, _, _, "~oIhinsA";
    proper_noun_possessive_ade_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_abl_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_all_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_ess_sg: _, _, _, _, derived;
    proper_noun_possessive_tra_sg: derived, derived, derived, derived, derived;
    proper_noun_possessive_abe_sg: derived, derived, derived, derived, derived;
    ),
    // Ahde: 5 words (säde, ahde, kiviahde, luode, lähde).
    declension!("ahde", 5, "~d~";
    stem gen_sg: "~t~e- like ilmarinen";
    stem par_pl: "~t~- like ahde";
    stem par_sg: "~d~ttA- like ilmarinen";
    stem ine_sg: "~t~essA- like makedonia";
    stem pl: "~t~i- like makedonia";
    stem ill_sg: "~t~eseen- like ilmarinen";
    stem ade_sg: "~t~ellA- like makedonia";
    stem abl_sg: "~t~eltA- like makedonia";
    stem all_sg: "~t~ell- like ahde";
    stem ess_sg: "~t~enA- like makedonia";
    stem tra_sg: "~t~eks- like ahde";
    nom: "~d~", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~t~esi", "~t~emme", "~t~enne", _;
    ),
    // Kauris: 5 words (tigris, artemis, kauris, akropolis, khalkis). Like Roine with `` after each pattern (`s` after ~), except in 36 cells: gen pl, par sg, par pl, ill sg, ill pl, proper_noun_possessive_gen_pl 1sg, ….
    declension!("kauris", 5, "~s", like Roine with "", "s" after "~";
    gen_: _, "~Vden";
    par: "~stA", "~VtA";
    ill: "~VseVn", "~VsVin";
    proper_noun_possessive_gen_pl: "~Vdeni", "~Vdesi", "~Vdemme", "~Vdenne", "~VdensA";
    proper_noun_possessive_par_sg: _, _, _, _, "~stAVn|~stAnsV";
    proper_noun_possessive_par_pl: "~VtAni", _, _, _, derived;
    proper_noun_possessive_ine_sg: _, _, _, _, derived;
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_ela_sg: _, _, _, _, "~VstAVn";
    proper_noun_possessive_ela_pl: _, _, _, _, "~istAVn";
    proper_noun_possessive_ill_sg: _, _, _, _, "~VseVnsA";
    proper_noun_possessive_ill_pl: "~VsVVni", derived, derived, derived, "~VsVinsA";
    proper_noun_possessive_ade_sg: _, _, _, _, "~VllAVn";
    proper_noun_possessive_ade_pl: _, _, _, _, "~illAVn";
    proper_noun_possessive_abl_sg: _, _, _, _, "~VltAVn";
    proper_noun_possessive_abl_pl: _, _, _, _, "~iltAVn";
    proper_noun_possessive_all_sg: _, _, _, _, "~Vlleen";
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_sg: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_sg: _, _, _, _, "~Vkseen";
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    proper_noun_possessive_abe_sg: _, _, _, _, "~VttAVn";
    proper_noun_possessive_abe_pl: _, _, _, _, "~ittAVn";
    proper_noun_possessive_com_pl: _, _, _, _, "~ineen";
    ),
    // Lehto: 5 words (linnunrata, peto, keto, ollanketo, hieta). Like Räty, except in 2 cells: proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3.
    declension!("lehto", 5, "~t~", like Räty;
    stem gen_sg: "~d~- like ilmarinen";
    stem par_pl: "~t~- like okko";
    stem par_sg: "~t~A- like ilmarinen";
    stem ine_sg: "~d~ssA- like makedonia";
    stem pl: "~d~i- like makedonia";
    stem ill_sg: "~t~Vn- like ilmarinen";
    stem ade_sg: "~d~llA- like makedonia";
    stem abl_sg: "~d~ltA- like makedonia";
    stem all_sg: "~d~lle- like makedonia";
    stem ess_sg: "~t~nA- like makedonia";
    stem tra_sg: "~d~ks- like makedonia";
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    ),
    // Paasi: 5 words (susi, paasi, sengoku-kausi, käsivarsi, jokivarsi). Like Kärpänen, except in 21 cells: nom sg, gen pl, proper_noun_possessive_nom_sg 1sg, proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 2sg, proper_noun_possessive_nom_pl 1pl, ….
    declension!("paasi", 5, "~si", like Kärpänen;
    stem gen_sg: "~de- like ilmarinen";
    stem par_sg: "~ttE- like ilmarinen";
    stem ine_sg: "~dessA- like makedonia";
    stem pl: "~si- like luxemburg";
    stem ill_sg: "~teVn- like ilmarinen";
    stem ade_sg: "~dellA- like makedonia";
    stem abl_sg: "~deltA- like makedonia";
    stem all_sg: "~delle- like makedonia";
    stem ess_sg: "~tenA- like makedonia";
    stem tra_sg: "~deks- like makedonia";
    nom: "~si", _;
    gen_: _, "~sien";
    proper_noun_possessive_nom_sg: "~teni", _, _, _, "~tensA";
    proper_noun_possessive_nom_pl: _, "~tesi", "~temme", "~tenne", _;
    proper_noun_possessive_gen_sg: _, "~tesi", "~temme", "~tenne", _;
    proper_noun_possessive_gen_pl: "~sieni", "~siesi", "~siemme", "~sienne", "~siensA";
    proper_noun_possessive_par_pl: _, _, _, _, derived;
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    proper_noun_possessive_com_pl: _, _, _, _, "~sineen";
    ),
    // Viisut: 5 words (vihreät, euroviisut, luoteisterritoriot, viisut, kostet). Like Kaksoset, except in 19 cells: nom sg, nom pl, gen pl, par pl, ill pl, proper_noun_possessive_nom_pl 1sg, ….
    declension!("viisut", 5, "~t", like Kaksoset;
    nom: "~t", "~t";
    gen_: _, "~jen";
    par: _, "~jA";
    ill: _, "~Ehin";
    proper_noun_possessive_nom_pl: "~ni", "~si", "~mme", "~nne", "~nsa";
    proper_noun_possessive_gen_pl: "~jeni", "~jesi", "~jemme", "~jenne", "~jensA";
    proper_noun_possessive_par_pl: "~jAni", _, _, _, "~jAVn|~jAnsV";
    proper_noun_possessive_ill_pl: "~Ehini", _, _, _, "~EhinsA";
    ),
    // Hermes: 4 words (hermes, arkhimedes, prokrustes, kirves). Like Jäämeri, except in 12 cells: nom sg, gen pl, par pl, ill pl, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, ….
    declension!("hermes", 4, "~s", like Jäämeri;
    stem par_sg: "~stä- like ilmarinen";
    stem ill_sg: "~VsVVn- like hietaniemi";
    nom: "~s", _;
    gen_: _, "~Iden";
    par: _, "~ItA";
    ill: _, "~IsVin";
    proper_noun_possessive_gen_pl: "~Ideni", "~Idesi", "~Idemme", "~Idenne", "~IdensA";
    proper_noun_possessive_par_pl: "~ItAni", _, _, _, _;
    proper_noun_possessive_ill_pl: "~IsVVni", _, _, _, "~IsVinsA";
    ),
    // Lepo: 4 words (repo, siipo, lepo, ropo).
    declension!("lepo", 4, "~p~";
    stem gen_sg: "~v~- like lepo";
    stem par_pl: "~p~- like okko";
    stem par_sg: "~p~A- like ilmarinen";
    stem ine_sg: "~v~ssa- like lepo";
    stem pl: "~v~i- like lepo";
    stem ill_sg: "~p~Vn- like ilmarinen";
    stem ade_sg: "~v~lla- like lepo";
    stem abl_sg: "~v~lta- like lepo";
    stem all_sg: "~v~lle- like altai";
    stem ess_sg: "~p~nA- like makedonia";
    stem tra_sg: "~v~ks- like altai";
    nom: "~p~", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~p~si", "~p~mme", "~p~nne", _;
    ),
    // Marjatta: 4 words (maritta, marjatta, marketta, piritta). Like Makedonia, except in 6 cells: nom sg, proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3, proper_noun_possessive_gen_sg 2sg, proper_noun_possessive_gen_sg 1pl, proper_noun_possessive_gen_sg 2pl.
    declension!("marjatta", 4, "~ta", like Makedonia;
    stem par_pl: "~- like marjatta";
    stem par_sg: "~taV- like makedonia";
    stem ill_sg: "~taVn- like makedonia";
    stem ess_sg: "~tanV- like makedonia";
    nom: "~ta", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~tasi", "~tamme", "~tanne", _;
    ),
    // Yrjänä: 4 words (yrjänä, kähärä, kälkäjä, kärsämä). Like Kestilä, except in 29 cells: gen pl, par pl, ill pl, ess pl, proper_noun_possessive_gen_pl 1sg, proper_noun_possessive_gen_pl 2sg, ….
    declension!("yrjänä", 4, "~ä", like Kestilä;
    stem pl: "~- like yrjänä";
    gen_: _, "~ien|~öIden|~öitten";
    par: _, "~iA|~öItA";
    ill: _, "~iin|~öIhin";
    ess: _, "~öinA|~inA";
    proper_noun_possessive_gen_pl: "~ieni|~öIdeni|~öitteni", "~iesi|~öIdesi|~öittesi", "~iemme|~öIdemme|~öittemme", "~ienne|~öIdenne|~öittenne", "~iensA|~öIdensA|~öittensA";
    proper_noun_possessive_par_pl: "~iAni|~öItAni", "~iAsi|~öItAsi", "~iAmme|~öItAmme", "~iAnne|~öItAnne", "~iAVn|~öItAVn|~iAnsV|~öItAnsV";
    proper_noun_possessive_ill_pl: "~iini|~öIhini", "~iisi|~öIhisi", "~iimme|~öIhimme", "~iinne|~öIhinne", "~iinsA|~öIhinsA";
    proper_noun_possessive_ess_pl: "~öinAni|~inAni", "~öinAsi|~inAsi", "~öinAmme|~inAmme", "~öinAnne|~inAnne", "~öinAVn|~inAVn|~öInAnsV|~inänsä";
    proper_noun_possessive_com_pl: "~öineni|~ineni", "~öinesi|~inesi", "~öinemme|~inemme", "~öinenne|~inenne", "~öineen|~ineen|~öInensA|~inensä";
    ),
    // Ilmatar: 4 words (aallotar, ilmatar, korte, ilpotar). Like Ahde, except in 29 cells: nom sg, gen pl, par sg, par pl, ill pl, proper_noun_possessive_nom_sg 3, ….
    declension!("ilmatar", 4, "~~", like Ahde;
    stem gen_sg: "~t~e- like lepo";
    stem ine_sg: "~t~essa- like lepo";
    stem ill_sg: "~t~een- like altai";
    stem ade_sg: "~t~ella- like lepo";
    stem abl_sg: "~t~elta- like lepo";
    stem all_sg: "~t~elle- like altai";
    stem ess_sg: "~t~ena- like ilmatar";
    stem tra_sg: "~t~eks- like altai";
    nom: "~~", _;
    gen_: _, "~t~ien|~~ten";
    par: "~~tV", "~t~ia";
    ill: _, "~t~iin";
    proper_noun_possessive_nom_sg: _, _, _, _, "~t~ensa";
    proper_noun_possessive_nom_pl: _, _, _, _, "~t~ensA";
    proper_noun_possessive_gen_pl: "~t~ieni|~~teni", "~t~iesi|~~tesi", "~t~iemme|~~temme", "~t~ienne|~~tenne", "~t~iensa|~~tensa";
    proper_noun_possessive_par_sg: _, _, _, _, "~~tVVn|~~tAnsV";
    proper_noun_possessive_par_pl: "~t~iani", _, _, _, "~t~iaan|~t~iansa";
    proper_noun_possessive_ine_pl: _, _, _, _, "~t~issaan|~t~issansa";
    proper_noun_possessive_ela_pl: _, _, _, _, "~t~istaan|~t~istansa";
    proper_noun_possessive_ill_pl: "~t~iini", derived, derived, derived, "~t~iinsa";
    proper_noun_possessive_ade_pl: _, _, _, _, "~t~illaan|~t~illansa";
    proper_noun_possessive_abl_pl: _, _, _, _, "~t~iltaan|~t~iltansa";
    proper_noun_possessive_all_pl: _, _, _, _, "~t~illeen|~t~illensa";
    proper_noun_possessive_ess_pl: _, _, _, _, "~t~inaan|~t~inansa";
    proper_noun_possessive_tra_pl: _, _, _, _, "~t~ikseen|~t~iksensa";
    proper_noun_possessive_abe_pl: _, _, _, _, "~t~ittaan|~t~ittansa";
    proper_noun_possessive_com_pl: _, _, _, _, "~t~ineen|~t~inensa";
    ),
    // Föglö: 4 words (nönnönnöö, brändö, föglö, vårdö). Like Korkee, except in 12 cells: nom sg, ine sg, ess sg, proper_noun_possessive_nom_sg 1sg, proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 2sg, ….
    declension!("föglö", 4, "~ö", like Korkee;
    stem gen_sg: "~ö- like joensuu";
    stem par_sg: "~ötA- like vehmaa";
    stem ill_sg: "~öhVn- like ilmarinen";
    stem ade_sg: "~öllA- like vehmaa";
    stem abl_sg: "~öltA- like vehmaa";
    stem all_sg: "~ölle- like vehmaa";
    stem tra_sg: "~öks- like vehmaa";
    nom: "~ö", _;
    ine: "~össA", _;
    ess: "~önA", _;
    proper_noun_possessive_nom_sg: "~öni", _, _, _, "~önsA";
    proper_noun_possessive_nom_pl: _, "~ösi", "~ömme", "~önne", _;
    proper_noun_possessive_gen_sg: _, "~ösi", "~ömme", "~önne", _;
    proper_noun_possessive_ill_pl: "~öseVni", _, _, _, _;
    ),
    // Luopa: 4 words (isotupa, uusitupa, luopa, alitupa).
    declension!("luopa", 4, "~pa";
    stem gen_sg: "~vA- like makedonia";
    stem par_pl: "~p- like olhava";
    stem par_sg: "~paV- like makedonia";
    stem ine_sg: "~vAssV- like makedonia";
    stem pl: "~vi- like makedonia";
    stem ill_sg: "~paVn- like makedonia";
    stem ade_sg: "~vAllV- like makedonia";
    stem abl_sg: "~vAltV- like makedonia";
    stem all_sg: "~vAlle- like makedonia";
    stem ess_sg: "~panV- like makedonia";
    stem tra_sg: "~vAks- like makedonia";
    nom: "~pa", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~pasi", "~pamme", "~panne", _;
    ),
    // Lohi: 4 words (vuohi, kuusi, lohi, jousi). Like Salmi.
    declension!("lohi", 4, "~i", like Salmi;
    stem par_sg: "~tE- like ilmarinen";
    ),
    // Haukipudas: 4 words (pihtipudas, haukipudas, poropudas, pudas). Like Ahde, except in 35 cells: nom sg, gen pl, par sg, ine sg, ill pl, proper_noun_possessive_nom_sg 1sg, ….
    declension!("haukipudas", 4, "~d~s", like Ahde;
    stem gen_sg: "~t~a- like haukipudas";
    stem ill_sg: "~t~aseen- like ilmarinen";
    stem ade_sg: "~t~all- like haukipudas";
    stem abl_sg: "~t~alt- like haukipudas";
    stem all_sg: "~t~alle- like altai";
    stem ess_sg: "~t~ana- like ilmatar";
    stem tra_sg: "~t~aks- like altai";
    nom: "~d~s", _;
    gen_: _, "~t~iden";
    par: "~d~sta", _;
    ine: "~t~assA", _;
    ill: _, "~t~isiin";
    proper_noun_possessive_nom_sg: "~t~ani", _, _, _, "~t~ansA";
    proper_noun_possessive_nom_pl: _, "~t~asi", "~t~amme", "~t~anne", _;
    proper_noun_possessive_gen_sg: _, "~t~asi", "~t~amme", "~t~anne", _;
    proper_noun_possessive_gen_pl: "~t~ideni", "~t~idesi", "~t~idemme", "~t~idenne", "~t~idensA";
    proper_noun_possessive_par_sg: _, _, _, _, "~d~staan|~d~stansa";
    proper_noun_possessive_par_pl: _, _, _, _, derived;
    proper_noun_possessive_ine_sg: _, _, _, _, "~t~assaan|~t~assansa";
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_ela_pl: _, _, _, _, "~t~istaan";
    proper_noun_possessive_ill_pl: "~t~isiini", derived, derived, derived, "~t~isiinsA";
    proper_noun_possessive_ade_pl: _, _, _, _, "~t~illaan";
    proper_noun_possessive_abl_pl: _, _, _, _, "~t~iltaan";
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    proper_noun_possessive_abe_pl: _, _, _, _, "~t~ittaan";
    proper_noun_possessive_com_pl: _, _, _, _, "~t~ineen";
    ),
    // Salokannel: 4 words (etelänapamanner, gondwanamanner, ahvenanmanner, salokannel). Like Ahde, except in 15 cells: nom sg, par sg, ade sg, abl sg, proper_noun_possessive_par_sg 3, proper_noun_possessive_par_pl 3, ….
    declension!("salokannel", 4, "~n~", like Ahde;
    stem gen_sg: "~t~e- like salokannel";
    stem par_pl: "~t~- like salokannel";
    stem ine_sg: "~t~e- like salokannel";
    stem pl: "~t~- like salokannel";
    stem ill_sg: "~t~eeseen- like ilmarinen";
    stem all_sg: "~t~e- like salokannel";
    stem ess_sg: "~t~e- like salokannel";
    stem tra_sg: "~t~e- like salokannel";
    nom: "~n~|~t~e", _;
    par: "~n~ta|~t~etta", _;
    ade: "~t~ellA|~t~eella", _;
    abl: "~t~eltA|~t~eelta", _;
    proper_noun_possessive_par_sg: _, _, _, _, "~n~taan|~t~ettaan|~n~tansa|~t~ettansa";
    proper_noun_possessive_par_pl: _, _, _, _, derived;
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_ill_pl: _, derived, derived, derived, _;
    proper_noun_possessive_ade_sg: _, _, _, _, "~t~ellAVn|~t~eVllAVn|~t~ellansa|~t~eellansa";
    proper_noun_possessive_abl_sg: _, _, _, _, "~t~eltAVn|~t~eVltAVn|~t~eltansa|~t~eeltansa";
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_ess_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    ),
    // Hyväkkä: 4 words (härkä, hyväkkä, hälikkä, lyytikkä). Like Kestilä, except in 6 cells: nom sg, proper_noun_possessive_nom_pl 1sg, proper_noun_possessive_nom_pl 3, proper_noun_possessive_gen_sg 2sg, proper_noun_possessive_gen_sg 1pl, proper_noun_possessive_gen_sg 2pl.
    declension!("hyväkkä", 4, "~kä", like Kestilä;
    stem gen_sg: "~A- like makedonia";
    stem par_pl: "~- like hyväkkä";
    stem par_sg: "~käV- like makedonia";
    stem ine_sg: "~AssV- like makedonia";
    stem ill_sg: "~käVn- like makedonia";
    stem ade_sg: "~AllV- like makedonia";
    stem abl_sg: "~AltV- like makedonia";
    stem all_sg: "~Alle- like makedonia";
    stem ess_sg: "~känV- like makedonia";
    stem tra_sg: "~Aks- like makedonia";
    nom: "~kä", _;
    proper_noun_possessive_nom_pl: derived, _, _, _, derived;
    proper_noun_possessive_gen_sg: _, "~käsi", "~kämme", "~känne", _;
    ),
    // Tehtaankatu: 3 words (satu, tehtaankatu, laatu). Like Lehto, except in 3 cells: proper_noun_possessive_ine_pl 3, proper_noun_possessive_all_pl 3, proper_noun_possessive_tra_pl 3.
    declension!("tehtaankatu", 3, "~t~", like Lehto;
    stem pl: "~d~i- like luxemburg";
    proper_noun_possessive_ine_pl: _, _, _, _, derived;
    proper_noun_possessive_all_pl: _, _, _, _, derived;
    proper_noun_possessive_tra_pl: _, _, _, _, derived;
    ),
    // Alavus: 3 words (varkaus, alavus, warkaus). Like Kainuu, except in 6 cells: nom sg, proper_noun_possessive_nom_sg 1sg, proper_noun_possessive_nom_sg 3, proper_noun_possessive_gen_sg 2sg, proper_noun_possessive_gen_sg 1pl, proper_noun_possessive_gen_sg 2pl.
    declension!("alavus", 3, "~s", like Kainuu;
    stem gen_sg: "~de- like kainuu";
    stem par_sg: "~ttE- like ilmarinen";
    stem ine_sg: "~dessA- like makedonia";
    stem ill_sg: "~teVn- like ilmarinen";
    stem ade_sg: "~dellA- like makedonia";
    stem abl_sg: "~deltA- like makedonia";
    stem all_sg: "~delle- like makedonia";
    stem ess_sg: "~tenA- like makedonia";
    stem tra_sg: "~deks- like makedonia";
    nom: "~s", _;
    proper_noun_possessive_nom_sg: "~teni", _, _, _, "~tensA";
    proper_noun_possessive_gen_sg: _, "~tesi", "~temme", "~tenne", _;
    ),
    // Äikäs: 3 words (äikäs, hyrkäs, pylkäs).
    declension!("äikäs", 3, "~~s";
    stem par_sg: "~~stV- like ilmarinen";
    nom: "~~s", "~k~Vt|~~kset";
    gen_: "~k~Vn|~~ksen", "~k~iden|~k~itten|~~sten|~~ksien";
    par: _, "~k~itA|~~ksiä";
    ine: "~k~VssV|~~ksessä", "~k~issA|~~ksissä";
    ela: "~k~VstV|~~ksestä", "~k~istA|~~ksistä";
    ill: "~k~Vseen|~~kseen", "~k~isiin|~~ksiin";
    ade: "~k~VllV|~~ksellä", "~k~illA|~~ksillä";
    abl: "~k~VltV|~~kseltä", "~k~iltA|~~ksiltä";
    all: "~k~Vlle|~~kselle", "~k~ille|~~ksille";
    ess: "~k~VnV|~~ksenä", "~k~inA|~~ksinä";
    tra: "~k~Vksi|~~kseksi", "~k~iksi|~~ksiksi";
    abe: "~k~VttV|~~ksettä", "~k~ittA|~~ksittä";
    ins: _, "~k~in|~~ksin";
    proper_noun_possessive_nom_sg: "~k~Vni|~~kseni", "~k~Vsi|~~ksesi", "~k~Vmme|~~ksemme", "~k~Vnne|~~ksenne", "~k~VnsV|~~ksensä";
    proper_noun_possessive_gen_pl: "~k~ideni|~k~itteni|~~steni|~~ksieni", "~k~idesi|~k~ittesi|~~stesi|~~ksiesi", "~k~idemme|~k~ittemme|~~stemme|~~ksiemme", "~k~idenne|~k~ittenne|~~stenne|~~ksienne", "~k~idensA|~k~ittensA|~~stensä|~~ksiensä";
    proper_noun_possessive_par_pl: "~k~itAni|~~ksiäni", "~k~itAsi|~~ksiäsi", "~k~itAmme|~~ksiämme", "~k~itAnne|~~ksiänne", "~k~itAVn|~k~itAnsV|~~ksiään|~~ksiänsä";
    proper_noun_possessive_ine_sg: "~k~VssVni|~~ksessäni", "~k~VssVsi|~~ksessäsi", "~k~VssVmme|~~ksessämme", "~k~VssVnne|~~ksessänne", "~k~VssVVn|~k~VssVnsV|~~ksessään|~~ksessänsä";
    proper_noun_possessive_ine_pl: "~k~issAni|~~ksissäni", "~k~issAsi|~~ksissäsi", "~k~issAmme|~~ksissämme", "~k~issAnne|~~ksissänne", "~k~issAVn|~k~issAnsV|~~ksissään|~~ksissänsä";
    proper_noun_possessive_ela_sg: "~k~VstVni|~~ksestäni", "~k~VstVsi|~~ksestäsi", "~k~VstVmme|~~ksestämme", "~k~VstVnne|~~ksestänne", "~k~VstVVn|~k~VstVnsV|~~ksestään|~~ksestänsä";
    proper_noun_possessive_ela_pl: "~k~istAni|~~ksistäni", "~k~istAsi|~~ksistäsi", "~k~istAmme|~~ksistämme", "~k~istAnne|~~ksistänne", "~k~istAVn|~k~istAnsV|~~ksistään|~~ksistänsä";
    proper_noun_possessive_ill_sg: "~k~Vseeni|~~kseeni", "~k~Vseesi|~~kseesi", "~k~Vseemme|~~kseemme", "~k~Vseenne|~~kseenne", "~k~VseensA|~~kseensä";
    proper_noun_possessive_ill_pl: "~k~isiini|~~ksiini", "~k~isiisi|~~ksiisi", "~k~isiimme|~~ksiimme", "~k~isiinne|~~ksiinne", "~k~isiinsA|~~ksiinsä";
    proper_noun_possessive_ade_sg: "~k~VllVni|~~kselläni", "~k~VllVsi|~~kselläsi", "~k~VllVmme|~~ksellämme", "~k~VllVnne|~~ksellänne", "~k~VllVVn|~k~VllVnsV|~~ksellään|~~ksellänsä";
    proper_noun_possessive_ade_pl: "~k~illAni|~~ksilläni", "~k~illAsi|~~ksilläsi", "~k~illAmme|~~ksillämme", "~k~illAnne|~~ksillänne", "~k~illAVn|~k~illAnsV|~~ksillään|~~ksillänsä";
    proper_noun_possessive_abl_sg: "~k~VltVni|~~kseltäni", "~k~VltVsi|~~kseltäsi", "~k~VltVmme|~~kseltämme", "~k~VltVnne|~~kseltänne", "~k~VltVVn|~k~VltVnsV|~~kseltään|~~kseltänsä";
    proper_noun_possessive_abl_pl: "~k~iltAni|~~ksiltäni", "~k~iltAsi|~~ksiltäsi", "~k~iltAmme|~~ksiltämme", "~k~iltAnne|~~ksiltänne", "~k~iltAVn|~k~iltAnsV|~~ksiltään|~~ksiltänsä";
    proper_noun_possessive_all_sg: "~k~Vlleni|~~kselleni", "~k~Vllesi|~~ksellesi", "~k~Vllemme|~~ksellemme", "~k~Vllenne|~~ksellenne", "~k~Vlleen|~k~VllensA|~~kselleen|~~ksellensä";
    proper_noun_possessive_all_pl: "~k~illeni|~~ksilleni", "~k~illesi|~~ksillesi", "~k~illemme|~~ksillemme", "~k~illenne|~~ksillenne", "~k~illeen|~k~illensA|~~ksilleen|~~ksillensä";
    proper_noun_possessive_ess_sg: "~k~VnVni|~~ksenäni", "~k~VnVsi|~~ksenäsi", "~k~VnVmme|~~ksenämme", "~k~VnVnne|~~ksenänne", "~k~VnVVn|~k~VnVnsV|~~ksenään|~~ksenänsä";
    proper_noun_possessive_ess_pl: "~k~inAni|~~ksinäni", "~k~inAsi|~~ksinäsi", "~k~inAmme|~~ksinämme", "~k~inAnne|~~ksinänne", "~k~inAVn|~k~inAnsV|~~ksinään|~~ksinänsä";
    proper_noun_possessive_tra_sg: "~k~Vkseni|~~ksekseni", "~k~Vksesi|~~kseksesi", "~k~Vksemme|~~kseksemme", "~k~Vksenne|~~kseksenne", "~k~Vkseen|~k~VksensA|~~ksekseen|~~kseksensä";
    proper_noun_possessive_tra_pl: "~k~ikseni|~~ksikseni", "~k~iksesi|~~ksiksesi", "~k~iksemme|~~ksiksemme", "~k~iksenne|~~ksiksenne", "~k~ikseen|~k~iksensA|~~ksikseen|~~ksiksensä";
    proper_noun_possessive_abe_sg: "~k~VttVni|~~ksettäni", "~k~VttVsi|~~ksettäsi", "~k~VttVmme|~~ksettämme", "~k~VttVnne|~~ksettänne", "~k~VttVVn|~k~VttVnsV|~~ksettään|~~ksettänsä";
    proper_noun_possessive_abe_pl: "~k~ittAni|~~ksittäni", "~k~ittAsi|~~ksittäsi", "~k~ittAmme|~~ksittämme", "~k~ittAnne|~~ksittänne", "~k~ittAVn|~k~ittAnsV|~~ksittään|~~ksittänsä";
    proper_noun_possessive_com_pl: "~k~ineni|~~ksineni", "~k~inesi|~~ksinesi", "~k~inemme|~~ksinemme", "~k~inenne|~~ksinenne", "~k~ineen|~k~inensA|~~ksineen|~~ksinensä";
    ),
    // Pyy: 3 words (kruunupyy, siipyy, pyy). Like Korkee, except in 12 cells: nom sg, ine sg, ess sg, proper_noun_possessive_nom_sg 1sg, proper_noun_possessive_nom_sg 3, proper_noun_possessive_nom_pl 2sg, ….
    declension!("pyy", 3, "~y", like Korkee;
    stem gen_sg: "~y- like joensuu";
    stem par_sg: "~ytA- like vehmaa";
    stem ill_sg: "~yhVn- like ilmarinen";
    stem ade_sg: "~yllA- like vehmaa";
    stem abl_sg: "~yltA- like vehmaa";
    stem all_sg: "~ylle- like vehmaa";
    stem tra_sg: "~yks- like vehmaa";
    nom: "~y", _;
    ine: "~yssA", _;
    ess: "~ynA", _;
    proper_noun_possessive_nom_sg: "~yni", _, _, _, "~ynsA";
    proper_noun_possessive_nom_pl: _, "~ysi", "~ymme", "~ynne", _;
    proper_noun_possessive_gen_sg: _, "~ysi", "~ymme", "~ynne", _;
    proper_noun_possessive_ill_pl: "~Ihini", _, _, _, _;
    ),
    // Lähiitä: 3 words (lähi-itä, kaukoitä, keski-itä). Like Kestilä with `ˇ` after each pattern, except in 12 cells: gen sg, tra pl, ins pl, proper_noun_possessive_par_pl 2sg, proper_noun_possessive_par_pl 1pl, proper_noun_possessive_par_pl 2pl, ….
    declension!("lähi-itä", 3, "~äˇ", like Kestilä with "ˇ";
    gen_: "~änˇ", _;
    tra: _, "~öiksiˇ";
    ins: _, "~öinˇ";
    proper_noun_possessive_par_pl: _, "~öitAsiˇ", "~öitAmmeˇ", "~öitAnneˇ", _;
    proper_noun_possessive_ill_pl: _, "~öIhVsiˇ", "~öIhVmmeˇ", "~öIhVnneˇ", _;
    proper_noun_possessive_com_pl: _, "~öinesiˇ", "~öinemmeˇ", "~öinenneˇ", _;
    ),
];
