//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~nen`, `purkaminen`: the stem and `nen`). A stem in two pieces (`~~`, `tunnus`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A capital (`A`, `Ä`, `I`, `E`, `V`)
//! is a class letter: a harmony law in `laws.rs` writes it, by the
//! letter before it. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ˇ`: `pato`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem noun_gen_sg: \"~s- like purkaminen\"`: the slot's cells are `purkaminen`'s table's patterns
/// with `~s` for their `~`) (see `stems.rs`), then a row of patterns per line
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
/// `possessive_nom_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_nom_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_gen_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_gen_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_par_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_par_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ine_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ine_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ela_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ela_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ill_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ill_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ade_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ade_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_abl_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_abl_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_all_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_all_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ess_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ess_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_tra_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_tra_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_abe_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_abe_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ins_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_ins_pl` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_com_sg` (1sg, 2sg, 1pl, 2pl, 3)
/// `possessive_com_pl` (1sg, 2sg, 1pl, 2pl, 3)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem noun_gen_sg: $s1:tt;)?
     $(stem noun_par_pl: $s2:tt;)?
     $(stem noun_ill_sg: $s3:tt;)?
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
     $(possessive_nom_sg: $c28:tt, $c29:tt, $c30:tt, $c31:tt, $c32:tt;)?
     $(possessive_nom_pl: $c33:tt, $c34:tt, $c35:tt, $c36:tt, $c37:tt;)?
     $(possessive_gen_sg: $c38:tt, $c39:tt, $c40:tt, $c41:tt, $c42:tt;)?
     $(possessive_gen_pl: $c43:tt, $c44:tt, $c45:tt, $c46:tt, $c47:tt;)?
     $(possessive_par_sg: $c48:tt, $c49:tt, $c50:tt, $c51:tt, $c52:tt;)?
     $(possessive_par_pl: $c53:tt, $c54:tt, $c55:tt, $c56:tt, $c57:tt;)?
     $(possessive_ine_sg: $c58:tt, $c59:tt, $c60:tt, $c61:tt, $c62:tt;)?
     $(possessive_ine_pl: $c63:tt, $c64:tt, $c65:tt, $c66:tt, $c67:tt;)?
     $(possessive_ela_sg: $c68:tt, $c69:tt, $c70:tt, $c71:tt, $c72:tt;)?
     $(possessive_ela_pl: $c73:tt, $c74:tt, $c75:tt, $c76:tt, $c77:tt;)?
     $(possessive_ill_sg: $c78:tt, $c79:tt, $c80:tt, $c81:tt, $c82:tt;)?
     $(possessive_ill_pl: $c83:tt, $c84:tt, $c85:tt, $c86:tt, $c87:tt;)?
     $(possessive_ade_sg: $c88:tt, $c89:tt, $c90:tt, $c91:tt, $c92:tt;)?
     $(possessive_ade_pl: $c93:tt, $c94:tt, $c95:tt, $c96:tt, $c97:tt;)?
     $(possessive_abl_sg: $c98:tt, $c99:tt, $c100:tt, $c101:tt, $c102:tt;)?
     $(possessive_abl_pl: $c103:tt, $c104:tt, $c105:tt, $c106:tt, $c107:tt;)?
     $(possessive_all_sg: $c108:tt, $c109:tt, $c110:tt, $c111:tt, $c112:tt;)?
     $(possessive_all_pl: $c113:tt, $c114:tt, $c115:tt, $c116:tt, $c117:tt;)?
     $(possessive_ess_sg: $c118:tt, $c119:tt, $c120:tt, $c121:tt, $c122:tt;)?
     $(possessive_ess_pl: $c123:tt, $c124:tt, $c125:tt, $c126:tt, $c127:tt;)?
     $(possessive_tra_sg: $c128:tt, $c129:tt, $c130:tt, $c131:tt, $c132:tt;)?
     $(possessive_tra_pl: $c133:tt, $c134:tt, $c135:tt, $c136:tt, $c137:tt;)?
     $(possessive_abe_sg: $c138:tt, $c139:tt, $c140:tt, $c141:tt, $c142:tt;)?
     $(possessive_abe_pl: $c143:tt, $c144:tt, $c145:tt, $c146:tt, $c147:tt;)?
     $(possessive_ins_sg: $c148:tt, $c149:tt, $c150:tt, $c151:tt, $c152:tt;)?
     $(possessive_ins_pl: $c153:tt, $c154:tt, $c155:tt, $c156:tt, $c157:tt;)?
     $(possessive_com_sg: $c158:tt, $c159:tt, $c160:tt, $c161:tt, $c162:tt;)?
     $(possessive_com_pl: $c163:tt, $c164:tt, $c165:tt, $c166:tt, $c167:tt;)?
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
    /// Like `purkaminen`: 715 words.
    Purkaminen,
    /// Like `taso`: 618 words.
    Taso,
    /// Like `tunnus`: 474 words.
    Tunnus,
    /// Like `pato`: 407 words.
    Pato,
    /// Like `pari`: 337 words.
    Pari,
    /// Like `osa`: 321 words.
    Osa,
    /// Like `kaappi`: 320 words.
    Kaappi,
    /// Like `sarja`: 315 words.
    Sarja,
    /// Like `ankkuri`: 260 words.
    Ankkuri,
    /// Like `avaruus`: 195 words.
    Avaruus,
    /// Like `pata`: 194 words.
    Pata,
    /// Like `erä`: 169 words.
    Erä,
    /// Like `nappula`: 162 words.
    Nappula,
    /// Like `keri`: 127 words.
    Keri,
    /// Like `aste`: 113 words.
    Aste,
    /// Like `luokka`: 110 words.
    Luokka,
    /// Like `konversio`: 102 words.
    Konversio,
    /// Like `piste`: 60 words.
    Piste,
    /// Like `silmukka`: 52 words.
    Silmukka,
    /// Like `suhde`: 50 words.
    Suhde,
    /// Like `kuori`: 46 words.
    Kuori,
    /// Like `selkä`: 46 words.
    Selkä,
    /// Like `avain`: 44 words.
    Avain,
    /// Like `tekijä`: 33 words.
    Tekijä,
    /// Like `koe`: 28 words.
    Koe,
    /// Like `parvi`: 27 words.
    Parvi,
    /// Like `kivi`: 26 words.
    Kivi,
    /// Like `kate`: 26 words.
    Kate,
    /// Like `osoitin`: 25 words.
    Osoitin,
    /// Like `tarvas`: 24 words.
    Tarvas,
    /// Like `kausi`: 24 words.
    Kausi,
    /// Like `liike`: 19 words.
    Liike,
    /// Like `äänenvaimennin`: 18 words.
    Äänenvaimennin,
    /// Like `luku`: 18 words.
    Luku,
    /// Like `peite`: 17 words.
    Peite,
    /// Like `puu`: 17 words.
    Puu,
    /// Like `hmong`: 17 words.
    Hmong,
    /// Like `kytkin`: 17 words.
    Kytkin,
    /// Like `siemen`: 17 words.
    Siemen,
    /// Like `etumies`: 16 words.
    Etumies,
    /// Like `kissanristiäiset`: 15 words.
    Kissanristiäiset,
    /// Like `lehti`: 14 words.
    Lehti,
    /// Like `rengas`: 14 words.
    Rengas,
    /// Like `istukas`: 14 words.
    Istukas,
    /// Like `aika`: 13 words.
    Aika,
    /// Like `lähde`: 13 words.
    Lähde,
    /// Like `pää`: 12 words.
    Pää,
    /// Like `käsi`: 12 words.
    Käsi,
    /// Like `siipi`: 12 words.
    Siipi,
    /// Like `koi`: 12 words.
    Koi,
    /// Like `hattara`: 11 words.
    Hattara,
    /// Like `aivot`: 11 words.
    Aivot,
    /// Like `perintä`: 10 words.
    Perintä,
    /// Like `kaanon`: 10 words.
    Kaanon,
    /// Like `maa`: 9 words.
    Maa,
    /// Like `kärki`: 9 words.
    Kärki,
    /// Like `onki`: 9 words.
    Onki,
    /// Like `työ`: 9 words.
    Työ,
    /// Like `kieli`: 8 words.
    Kieli,
    /// Like `hiili`: 8 words.
    Hiili,
    /// Like `toimi`: 7 words.
    Toimi,
    /// Like `kuve`: 7 words.
    Kuve,
    /// Like `paikka`: 7 words.
    Paikka,
    /// Like `kiertotatar`: 6 words.
    Kiertotatar,
    /// Like `väki`: 6 words.
    Väki,
    /// Like `filee`: 6 words.
    Filee,
    /// Like `maamerkki`: 6 words.
    Maamerkki,
    /// Like `värit`: 6 words.
    Värit,
    /// Like `jousi`: 5 words.
    Jousi,
    /// Like `khmer`: 5 words.
    Khmer,
    /// Like `pylväs`: 5 words.
    Pylväs,
    /// Like `alkeet`: 5 words.
    Alkeet,
    /// Like `askel`: 5 words.
    Askel,
    /// Like `piennar`: 5 words.
    Piennar,
    /// Like `lupa`: 4 words.
    Lupa,
    /// Like `tee`: 4 words.
    Tee,
    /// Like `ydin`: 4 words.
    Ydin,
    /// Like `metsäkauris`: 4 words.
    Metsäkauris,
    /// Like `rättänä`: 4 words.
    Rättänä,
    /// Like `hirsi`: 4 words.
    Hirsi,
    /// Like `takuu`: 4 words.
    Takuu,
    /// Like `opas`: 4 words.
    Opas,
    /// Like `käräjät`: 4 words.
    Käräjät,
    /// Like `vehje`: 4 words.
    Vehje,
    /// Like `verkko`: 3 words.
    Verkko,
    /// Like `kupu`: 3 words.
    Kupu,
    /// Like `lapa`: 3 words.
    Lapa,
    /// Like `leipä`: 3 words.
    Leipä,
    /// Like `sakset`: 3 words.
    Sakset,
    /// Like `body`: 3 words.
    Body,
    /// Like `hopea`: 3 words.
    Hopea,
    /// Like `hammas`: 3 words.
    Hammas,
    /// Like `komme`: 3 words.
    Komme,
    /// Like `sappi`: 3 words.
    Sappi,
    /// Like `bokserit`: 3 words.
    Bokserit,
    /// Like `lapsi`: 3 words.
    Lapsi,
    /// Like `markkinat`: 3 words.
    Markkinat,
    /// Like `ahdin`: 3 words.
    Ahdin,
    /// Like `rattopoika`: 3 words.
    Rattopoika,
    /// Like `hässäkkä`: 3 words.
    Hässäkkä,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 100] = [
        Declension::Purkaminen,
        Declension::Taso,
        Declension::Tunnus,
        Declension::Pato,
        Declension::Pari,
        Declension::Osa,
        Declension::Kaappi,
        Declension::Sarja,
        Declension::Ankkuri,
        Declension::Avaruus,
        Declension::Pata,
        Declension::Erä,
        Declension::Nappula,
        Declension::Keri,
        Declension::Aste,
        Declension::Luokka,
        Declension::Konversio,
        Declension::Piste,
        Declension::Silmukka,
        Declension::Suhde,
        Declension::Kuori,
        Declension::Selkä,
        Declension::Avain,
        Declension::Tekijä,
        Declension::Koe,
        Declension::Parvi,
        Declension::Kivi,
        Declension::Kate,
        Declension::Osoitin,
        Declension::Tarvas,
        Declension::Kausi,
        Declension::Liike,
        Declension::Äänenvaimennin,
        Declension::Luku,
        Declension::Peite,
        Declension::Puu,
        Declension::Hmong,
        Declension::Kytkin,
        Declension::Siemen,
        Declension::Etumies,
        Declension::Kissanristiäiset,
        Declension::Lehti,
        Declension::Rengas,
        Declension::Istukas,
        Declension::Aika,
        Declension::Lähde,
        Declension::Pää,
        Declension::Käsi,
        Declension::Siipi,
        Declension::Koi,
        Declension::Hattara,
        Declension::Aivot,
        Declension::Perintä,
        Declension::Kaanon,
        Declension::Maa,
        Declension::Kärki,
        Declension::Onki,
        Declension::Työ,
        Declension::Kieli,
        Declension::Hiili,
        Declension::Toimi,
        Declension::Kuve,
        Declension::Paikka,
        Declension::Kiertotatar,
        Declension::Väki,
        Declension::Filee,
        Declension::Maamerkki,
        Declension::Värit,
        Declension::Jousi,
        Declension::Khmer,
        Declension::Pylväs,
        Declension::Alkeet,
        Declension::Askel,
        Declension::Piennar,
        Declension::Lupa,
        Declension::Tee,
        Declension::Ydin,
        Declension::Metsäkauris,
        Declension::Rättänä,
        Declension::Hirsi,
        Declension::Takuu,
        Declension::Opas,
        Declension::Käräjät,
        Declension::Vehje,
        Declension::Verkko,
        Declension::Kupu,
        Declension::Lapa,
        Declension::Leipä,
        Declension::Sakset,
        Declension::Body,
        Declension::Hopea,
        Declension::Hammas,
        Declension::Komme,
        Declension::Sappi,
        Declension::Bokserit,
        Declension::Lapsi,
        Declension::Markkinat,
        Declension::Ahdin,
        Declension::Rattopoika,
        Declension::Hässäkkä,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 100] = [
    // Purkaminen: 715 words (nainen, suomalainen, valkoinen, punainen, lautanen, perhonen).
    declension!("purkaminen", 715, "~nen";
    stem noun_gen_sg: "~s- like purkaminen";
    stem noun_par_pl: "~s- like purkaminen";
    stem noun_ill_sg: "~se- like purkaminen";
    nom: "~nen", _;
    par: "~stA", _;
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_par_sg: _, _, _, _, "~stAVn|~stAnsV";
    ),
    // Taso: 618 words (baby, tempo, indigo, sombrero, ajo, dodo). Like Purkaminen, except in 7 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3, possessive_gen_pl 2sg, possessive_gen_pl 1pl, ….
    declension!("taso", 618, "~", like Purkaminen;
    stem lemma: "~- like taso";
    stem noun_gen_sg: "~- like taso";
    stem noun_par_pl: "~- like taso";
    stem noun_ill_sg: "~- like taso";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: _, derived, derived, derived, _;
    ),
    // Tunnus: 474 words (genus, atlas, opus, kehys, tytär, kertomus).
    declension!("tunnus", 474, "~~";
    stem lemma: "~~- like tunnus";
    stem noun_gen_sg: "~k~- like purkaminen";
    stem noun_ill_sg: "~k~e- like purkaminen";
    gen_: _, "~~ten|~k~ien";
    par: _, "~k~iA";
    ill: _, "~k~iin";
    ess: _, "~k~inA";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: "~~teni|~k~ieni", "~~tesi|~k~iesi", "~~temme|~k~iemme", "~~tenne|~k~ienne", "~~tensA|~k~iensA";
    possessive_par_pl: "~k~iAni", _, _, _, "~k~iAVn|~k~iAnsV";
    possessive_ill_pl: "~k~iini", _, _, _, "~k~iinsA";
    possessive_ess_pl: "~k~inAni", _, _, _, "~k~inAVn|~k~inAnsV";
    possessive_com_pl: "~k~ineni", _, _, _, "~k~ineen|~k~inensA";
    ),
    // Pato: 407 words (pato, itu, satu, postiennakko, otto, veto). Like Taso with `ˇ` after each pattern.
    declension!("pato", 407, "~ˇ", like Taso with "ˇ";
    ),
    // Pari: 337 words (khaki, wasabi, kaali, tali, uuni, muuri). Like Taso, except in 18 cells: gen pl, par pl, ill pl, ess pl, possessive_nom_pl 1sg, possessive_nom_pl 3, ….
    declension!("pari", 337, "~i", like Taso;
    stem lemma: "~i- like taso";
    stem noun_gen_sg: "~- like pari";
    stem noun_ill_sg: "~i- like taso";
    gen_: _, "~ien";
    par: _, "~ejA";
    ill: _, "~eihin";
    ess: _, "~einA";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: "~ieni", _, _, _, "~iensA";
    possessive_par_pl: "~ejAni", _, _, _, "~ejAVn|~ejAnsV";
    possessive_ill_pl: "~eihVni", _, _, _, "~eihinsA";
    possessive_ess_pl: "~einAni", _, _, _, "~einAVn|~einAnsV";
    possessive_com_pl: "~eineni", _, _, _, "~eineen|~einensA";
    ),
    // Osa: 321 words (koira, pula, musta, korva, kuula, kura). Like Taso, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("osa", 321, "~a", like Taso;
    stem lemma: "~a- like osa";
    stem noun_gen_sg: "~- like osa";
    stem noun_par_pl: "~i- like osa";
    stem noun_ill_sg: "~a- like osa";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Kaappi: 320 words (kaappi, äiti, sekunti, kaupunki, turkki, laki). Like Pari with `ˇ` after each pattern.
    declension!("kaappi", 320, "~iˇ", like Pari with "ˇ";
    ),
    // Sarja: 315 words (lama, salsa, matka, kara, sana, gamma). Like Osa.
    declension!("sarja", 315, "~a", like Osa;
    stem noun_gen_sg: "~- like sarja";
    stem noun_par_pl: "~o- like sarja";
    ),
    // Ankkuri: 260 words (ämpäri, banaani, mittari, versaali, paperi, moottori). Like Hmong with `` after each pattern (`i` after ~), except in 18 cells: gen pl, par pl, com pl, possessive_gen_pl 1sg, possessive_gen_pl 2sg, possessive_gen_pl 1pl, ….
    declension!("ankkuri", 260, "~i", like Hmong with "", "i" after "~";
    gen_: _, "~ien|~eiden|~eitten";
    par: _, "~eitA|~ejA";
    com: _, derived;
    possessive_gen_pl: "~ieni|~eideni|~eitteni", "~iesi|~eidesi|~eittesi", "~iemme|~eidemme|~eittemme", "~ienne|~eidenne|~eittenne", "~iensA|~eidensA|~eittensA";
    possessive_par_pl: "~eitAni|~ejAni", "~eitAsi|~ejAsi", "~eitAmme|~ejAmme", "~eitAnne|~ejAnne", "~eitAVn|~ejAVn|~eitAnsV|~ejansa";
    possessive_ill_sg: derived, derived, derived, derived, _;
    possessive_ill_pl: "~eihVni", _, _, _, _;
    ),
    // Avaruus: 195 words (nopeus, tilavuus, pituus, hiljaisuus, vinous, avaruus). Like Taso, except in 7 cells: nom sg, par sg, possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3, ….
    declension!("avaruus", 195, "~s", like Taso;
    stem noun_gen_sg: "~- like avaruus";
    stem noun_par_pl: "~ks- like avaruus";
    stem noun_ill_sg: "~te- like taso";
    nom: "~s", _;
    par: "~ttA", _;
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_par_sg: _, _, _, _, "~ttAVn|~ttAnsV";
    ),
    // Pata: 194 words (pata, rata, kita, markka, virta, rauta). Like Sarja with `ˇ` after each pattern.
    declension!("pata", 194, "~aˇ", like Sarja with "ˇ";
    ),
    // Erä: 169 words (päivä, pitkä, isä, kynä, vihreä, kesä). Like Osa, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("erä", 169, "~ä", like Osa;
    stem lemma: "~ä- like osa";
    stem noun_gen_sg: "~- like erä";
    stem noun_par_pl: "~i- like erä";
    stem noun_ill_sg: "~ä- like osa";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Nappula: 162 words (tortilla, harmonia, porkkana, ikkuna, gemena, vasara). Like Sarja.
    declension!("nappula", 162, "~a", like Sarja;
    stem noun_par_pl: "~o- like nappula";
    ),
    // Keri: 127 words (keksi, peili, väri, seksi, peli, viini). Like Pari, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("keri", 127, "~i", like Pari;
    stem lemma: "~i- like keri";
    stem noun_gen_sg: "~- like keri";
    stem noun_par_pl: "~- like keri";
    stem noun_ill_sg: "~i- like keri";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Aste: 113 words (ape, kale, tietokone, purse, sane, huone). Like Osa, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("aste", 113, "~", like Osa;
    stem lemma: "~- like aste";
    stem noun_gen_sg: "~- like aste";
    stem noun_par_pl: "~i- like aste";
    stem noun_ill_sg: "~- like aste";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Luokka: 110 words (suka, lupa, toukka, kulta, kukka, sukka). Like Osa with `ˇ` after each pattern.
    declension!("luokka", 110, "~aˇ", like Osa with "ˇ";
    ),
    // Konversio: 102 words (radio, valtio, video, olio, televisio, amfibio). Like Taso, except in 9 cells: gen pl, par pl, possessive_gen_pl 1sg, possessive_gen_pl 2sg, possessive_gen_pl 1pl, possessive_gen_pl 2pl, ….
    declension!("konversio", 102, "~", like Taso;
    stem lemma: "~- like tunnus";
    gen_: _, "~iden|~Etten";
    par: _, "~EtA";
    possessive_gen_pl: "~ideni|~Etteni", "~idesi|~Ettesi", "~idemme|~Ettemme", "~idenne|~Ettenne", "~idensA|~EttensA";
    possessive_par_pl: "~EtAni", _, _, _, "~EtAVn|~EtAnsV";
    ),
    // Piste: 60 words (sine, piste, herne, hie, este, neste). Like Aste, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("piste", 60, "~", like Aste;
    stem lemma: "~- like piste";
    stem noun_gen_sg: "~- like piste";
    stem noun_par_pl: "~i- like piste";
    stem noun_ill_sg: "~- like piste";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Silmukka: 52 words (lusikka, haarukka, harakka, mustikka, mansikka, tupakka). Like Sarja, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("silmukka", 52, "~ka", like Sarja;
    stem lemma: "~ka- like osa";
    stem noun_par_pl: "~- like silmukka";
    stem noun_ill_sg: "~ka- like osa";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Suhde: 50 words (sade, aarre, anne, luode, vanne, pinne). Like Aste with `ˇ` after each pattern.
    declension!("suhde", 50, "~ˇ", like Aste with "ˇ";
    ),
    // Kuori: 46 words (tuuli, nuori, vuori, kieli, uni, ääni). Like Osa, except in 12 cells: nom sg, par sg, ins sg, possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, ….
    declension!("kuori", 46, "~i", like Osa;
    stem noun_gen_sg: "~- like purkaminen";
    stem noun_par_pl: "~- like purkaminen";
    stem noun_ill_sg: "~e- like taso";
    nom: "~i", _;
    par: "~tA", _;
    ins: "~en", _;
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_par_sg: _, _, _, _, "~tAVn|~tAnsV";
    possessive_ins_sg: _, "~esi", "~emme", "~enne", "~ensa";
    ),
    // Selkä: 46 words (leipä, setä, ikä, itä, kenttä, näätä). Like Erä with `ˇ` after each pattern.
    declension!("selkä", 46, "~äˇ", like Erä with "ˇ";
    ),
    // Avain: 44 words (kasvain, valaisin, morsian, avain, vahvistin, viivain). Like Purkaminen, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("avain", 44, "~n", like Purkaminen;
    stem lemma: "~n- like tunnus";
    stem noun_gen_sg: "~m- like purkaminen";
    stem noun_par_pl: "~- like avain";
    stem noun_ill_sg: "~me- like taso";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Tekijä: 33 words (päärynä, ympyrä, pähkinä, tekijä, kylpylä, näsiä). Like Erä.
    declension!("tekijä", 33, "~ä", like Erä;
    stem noun_gen_sg: "~- like tekijä";
    stem noun_par_pl: "~ö- like nappula";
    ),
    // Koe: 28 words (koe, rae, ohdake, uloke, tarvike, vahvike). Like Tunnus, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("koe", 28, "~~", like Tunnus;
    stem lemma: "~~- like aste";
    stem noun_par_pl: "~k~i- like koe";
    stem noun_ill_sg: "~k~e- like koe";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Parvi: 27 words (kuusi, takatalvi, suvi, sormi, povi, tammi). Like Kuori, except in 8 cells: ins sg, possessive_gen_pl 2sg, possessive_gen_pl 1pl, possessive_gen_pl 2pl, possessive_ins_sg 2sg, possessive_ins_sg 1pl, ….
    declension!("parvi", 27, "~i", like Kuori;
    stem lemma: "~- like parvi";
    stem noun_par_pl: "~i- like osa";
    ins: derived, _;
    possessive_gen_pl: _, derived, derived, derived, _;
    possessive_ins_sg: _, derived, derived, derived, derived;
    ),
    // Kivi: 26 words (pilvi, hirvi, kivi, tyvi, helmi, hetki). Like Erä, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("kivi", 26, "~i", like Erä;
    stem lemma: "~- like kivi";
    stem noun_gen_sg: "~- like kivi";
    stem noun_ill_sg: "~e- like kivi";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Kate: 26 words (ote, kate, aate, vaate, uute, laite). Like Koe, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("kate", 26, "~~", like Koe;
    stem noun_gen_sg: "~t~- like purkaminen";
    stem noun_par_pl: "~t~i- like koe";
    stem noun_ill_sg: "~t~e- like koe";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Osoitin: 25 words (ääretön, nimetön, tuntematon, viivoitin, osoitin, soitin). Like Tunnus, except in 21 cells: gen pl, par pl, ill pl, ess pl, possessive_nom_pl 1sg, possessive_nom_pl 3, ….
    declension!("osoitin", 25, "~~n", like Tunnus;
    stem lemma: "~~n- like tunnus";
    stem noun_gen_sg: "~t~m- like purkaminen";
    stem noun_ill_sg: "~t~me- like taso";
    gen_: _, "~t~mVen|~~nten";
    par: _, "~t~mVA";
    ill: _, "~t~miin";
    ess: _, "~t~minA";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: "~t~mVeni|~~nteni", "~t~mVesi|~~ntesi", "~t~mVemme|~~ntemme", "~t~mVenne|~~ntenne", "~t~mVensA|~~ntensA";
    possessive_par_pl: "~t~mVAni", _, _, _, "~t~mVAVn|~t~mVAnsV";
    possessive_ill_pl: "~t~miini", _, _, _, "~t~miinsA";
    possessive_ess_pl: "~t~minAni", _, _, _, "~t~minAVn|~t~minAnsV";
    possessive_com_pl: "~t~mineni", _, _, _, "~t~mineen|~t~minensA";
    ),
    // Tarvas: 24 words (taivas, porsas, oinas, lounas, patsas, vieras). Like Aste with `` after each pattern (`s` after ~), except in 41 cells: par sg, ine sg, ela sg, ill sg, ill pl, ade sg, ….
    declension!("tarvas", 24, "~s", like Aste with "", "s" after "~";
    par: "~stV", _;
    ine: "~VssV", _;
    ela: "~VstV", _;
    ill: "~VseVn", "~isVin";
    ade: "~VllV", _;
    abl: "~VltV", _;
    ess: "~VnV", _;
    abe: "~VttV", _;
    possessive_nom_sg: _, _, _, _, "~VnsV";
    possessive_par_sg: _, _, _, _, "~stVVn|~stVnsV";
    possessive_ine_sg: _, _, _, _, "~VssVVn|~VssVnsV";
    possessive_ela_sg: "~VstVni", "~VstVsi", "~VstVmme", "~VstVnne", "~VstVVn|~VstVnsV";
    possessive_ill_sg: _, _, _, _, "~VseVnsA";
    possessive_ill_pl: "~isVVni", derived, derived, derived, "~isVinsA";
    possessive_ade_sg: "~VllVni", "~VllVsi", "~VllVmme", "~VllVnne", "~VllVVn|~VllVnsV";
    possessive_abl_sg: "~VltVni", "~VltVsi", "~VltVmme", "~VltVnne", "~VltVVn|~VltVnsV";
    possessive_all_sg: _, _, _, _, "~Vlleen|~VllensA";
    possessive_ess_sg: _, _, _, _, "~VnVVn|~VnVnsV";
    possessive_tra_sg: _, _, _, _, "~Vkseen|~VksensA";
    possessive_abe_sg: "~VttVni", "~VttVsi", "~VttVmme", "~VttVnne", "~VttVVn|~VttVnsV";
    ),
    // Kausi: 24 words (kynsi, susi, länsi, kausi, vuorokausi, varsi). Like Avaruus with `` after each pattern (`i` after s), except in 33 cells: gen pl, par pl, ine pl, ela pl, ill pl, ade pl, ….
    declension!("kausi", 24, "~si", like Avaruus with "", "i" after "s";
    gen_: _, "~sien";
    par: _, "~siA";
    ine: _, "~sissA";
    ela: _, "~sistA";
    ill: _, "~siin";
    ade: _, "~sillA";
    abl: _, "~siltA";
    ess: _, "~sinA";
    abe: _, "~sittA";
    ins: _, "~sin";
    possessive_gen_pl: "~sieni", _, _, _, "~siensA";
    possessive_par_pl: "~siAni", _, _, _, "~siAVn|~siAnsV";
    possessive_ine_pl: "~sissAni", _, _, _, "~sissAVn|~sissAnsV";
    possessive_ela_pl: "~sistAni", _, _, _, "~sistAVn|~sistAnsV";
    possessive_ill_pl: "~siini", _, _, _, "~siinsA";
    possessive_ade_pl: "~sillAni", _, _, _, "~sillAVn|~sillAnsV";
    possessive_abl_pl: "~siltAni", _, _, _, "~siltAVn|~siltAnsV";
    possessive_all_pl: "~silleni", _, _, _, "~silleen|~sillensA";
    possessive_ess_pl: "~sinAni", _, _, _, "~sinAVn|~sinAnsV";
    possessive_tra_pl: _, _, _, _, "~sikseen|~siksensA";
    possessive_abe_pl: "~sittAni", _, _, _, "~sittAVn|~sittAnsV";
    possessive_com_pl: "~sineni", _, _, _, "~sineen|~sinensA";
    ),
    // Liike: 19 words (rike, säie, liike, ärsyke, levyke, kieleke). Like Koe, except in 4 cells: ess sg, possessive_nom_sg 3, possessive_ill_sg 3, possessive_ess_sg 3.
    declension!("liike", 19, "~~", like Koe;
    stem lemma: "~~- like piste";
    stem noun_gen_sg: "~k~- like liike";
    stem noun_par_pl: "~k~i- like liike";
    ess: "~k~enÄ", _;
    possessive_nom_sg: _, _, _, _, "~k~ensÄ";
    possessive_ill_sg: _, _, _, _, "~k~eseensÄ";
    possessive_ess_sg: _, _, _, _, "~k~enÄVn|~k~enÄnsV";
    ),
    // Äänenvaimennin: 18 words (äänenvaimennin, kiihdytin, jäähdytin, puhallin, linnunpelätin, heitin). Like Avain with `ˇ` after each pattern.
    declension!("äänenvaimennin", 18, "~nˇ", like Avain with "ˇ";
    ),
    // Luku: 18 words (suku, puku, luku, alkuluku, kyky, oikoluku). Like Tunnus, except in 7 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3, possessive_gen_pl 2sg, possessive_gen_pl 1pl, ….
    declension!("luku", 18, "~k~", like Tunnus;
    stem lemma: "~k~- like taso";
    stem noun_gen_sg: "~v~- like luku";
    stem noun_par_pl: "~k~- like taso";
    stem noun_ill_sg: "~k~- like taso";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: _, derived, derived, derived, _;
    ),
    // Peite: 17 words (jännite, heikkojännite, viite, liite, väite, liete). Like Kate, except in 4 cells: ess sg, possessive_nom_sg 3, possessive_ill_sg 3, possessive_ess_sg 3.
    declension!("peite", 17, "~~", like Kate;
    stem lemma: "~~- like piste";
    stem noun_gen_sg: "~t~- like liike";
    stem noun_par_pl: "~t~i- like liike";
    ess: "~t~enÄ", _;
    possessive_nom_sg: _, _, _, _, "~t~ensÄ";
    possessive_ill_sg: _, _, _, _, "~t~eseensÄ";
    possessive_ess_sg: _, _, _, _, "~t~enÄVn|~t~enÄnsV";
    ),
    // Puu: 17 words (luu, kuu, suu, puu, puolikuu, havupuu). Like Osa, except in 45 cells: nom pl, gen pl, par pl, ine sg, ela sg, ill pl, ….
    declension!("puu", 17, "~u", like Osa;
    stem lemma: "~u- like tunnus";
    stem noun_ill_sg: "~u- like puu";
    nom: _, "~ut";
    gen_: _, "~Eden|~Etten";
    par: _, "~EtA";
    ine: "~ussA", _;
    ela: "~ustA", _;
    ill: _, "~Ehin";
    ade: "~ullA", _;
    abl: "~ultA", _;
    abe: "~uttA", _;
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: "~Edeni|~Etteni", "~Edesi|~Ettesi", "~Edemme|~Ettemme", "~Edenne|~Ettenne", "~EdensA|~EttensA";
    possessive_par_pl: "~EtAni", _, _, _, "~EtAVn|~EtAnsV";
    possessive_ine_sg: _, _, _, _, "~ussAVn|~ussAnsV";
    possessive_ela_sg: "~ustAni", "~ustAsi", "~ustAmme", "~ustAnne", "~ustAVn|~ustAnsV";
    possessive_ill_pl: "~Ehini", _, _, _, "~EhinsA";
    possessive_ade_sg: "~ullAni", "~ullAsi", "~ullAmme", "~ullAnne", "~ullAVn|~ullAnsV";
    possessive_abl_sg: "~ultAni", "~ultAsi", "~ultAmme", "~ultAnne", "~ultAVn|~ultAnsV";
    possessive_all_sg: _, _, _, _, "~ulleen|~ullensA";
    possessive_tra_sg: _, _, _, _, "~ukseen|~uksensA";
    possessive_abe_sg: "~uttAni", "~uttAsi", "~uttAmme", "~uttAnne", "~uttAVn|~uttAnsV";
    ),
    // Hmong: 17 words (swap, avatar, wok, trap, blues, pantheon). Like Pari, except in 7 cells: nom sg, com pl, possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3, ….
    declension!("hmong", 17, "~", like Pari;
    stem noun_ill_sg: "~i- like hmong";
    nom: "~", _;
    com: _, "~peineen";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_ill_pl: "~eihini", _, _, _, _;
    ),
    // Kytkin: 17 words (sydän, elin, eläin, kavioeläin, pistin, koiraeläin). Like Avain, except in 12 cells: gen pl, par pl, ill pl, possessive_gen_pl 1sg, possessive_gen_pl 2sg, possessive_gen_pl 1pl, ….
    declension!("kytkin", 17, "~n", like Avain;
    gen_: _, "~mien|~nten";
    par: _, "~miA";
    ill: _, "~miin";
    possessive_gen_pl: "~mieni|~nteni", "~miesi|~ntesi", "~miemme|~ntemme", "~mienne|~ntenne", "~miensA|~ntensA";
    possessive_par_pl: "~miAni", _, _, _, "~miAVn|~miAnsV";
    possessive_ill_pl: "~miini", _, _, _, "~miinsA";
    ),
    // Siemen: 17 words (siemen, syy, kyy, ahven, nivel, paimen). Like Aste, except in 7 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3, possessive_ill_pl 2sg, possessive_ill_pl 1pl, ….
    declension!("siemen", 17, "~", like Aste;
    stem lemma: "~- like tunnus";
    stem noun_par_pl: "~- like siemen";
    stem noun_ill_sg: "~V- like taso";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_ill_pl: _, derived, derived, derived, _;
    ),
    // Etumies: 16 words (mies, jousimies, sotamies, pursimies, perämies, postimies). Like Avaruus, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("etumies", 16, "~s", like Avaruus;
    stem lemma: "~s- like etumies";
    stem noun_gen_sg: "~h- like liike";
    stem noun_par_pl: "~- like etumies";
    stem noun_ill_sg: "~h- like etumies";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Kissanristiäiset: 15 words (helmet, nimikirjaimet, näätäeläimet, päättäjäiset, metsäpäästäiset, karhunpeijaiset). Like Kuori, except in 46 cells: nom sg, par sg, ine sg, ela sg, ill sg, ade sg, ….
    declension!("kissanristiäiset", 15, "~et", like Kuori;
    stem noun_ill_sg: "~e- like kissanristiäiset";
    nom: "~et", _;
    par: derived, _;
    ine: derived, _;
    ela: derived, _;
    ill: derived, _;
    ade: derived, _;
    abl: derived, _;
    ess: derived, _;
    abe: derived, _;
    ins: derived, _;
    possessive_nom_sg: derived, _, _, _, derived;
    possessive_gen_sg: _, derived, derived, derived, _;
    possessive_par_sg: _, _, _, _, derived;
    possessive_par_pl: _, _, _, _, "~iAVn|~VAnsV";
    possessive_ine_sg: _, _, _, _, derived;
    possessive_ela_sg: derived, derived, derived, derived, derived;
    possessive_ill_sg: _, _, _, _, derived;
    possessive_ade_sg: derived, derived, derived, derived, derived;
    possessive_abl_sg: derived, derived, derived, derived, derived;
    possessive_all_sg: _, _, _, _, derived;
    possessive_ess_sg: _, _, _, _, derived;
    possessive_tra_sg: _, _, _, _, derived;
    possessive_abe_sg: derived, derived, derived, derived, derived;
    possessive_ins_sg: _, derived, derived, derived, derived;
    ),
    // Lehti: 14 words (tähti, aamutähti, käärmetähti, lehti, vyyhti, iltatähti). Like Avaruus, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("lehti", 14, "~ti", like Avaruus;
    stem lemma: "~t- like kivi";
    stem noun_gen_sg: "~d- like liike";
    stem noun_par_pl: "~ti- like lehti";
    stem noun_ill_sg: "~te- like kivi";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Rengas: 14 words (kuningas, allas, parras, kangas, rengas, marras). Like Pylväs with `ˇ` after each pattern, except in 12 cells: par sg, ill sg, possessive_par_sg 3, possessive_ine_sg 3, possessive_ela_sg 3, possessive_ill_sg 3, ….
    declension!("rengas", 14, "~sˇ", like Pylväs with "ˇ";
    par: "~stVˇ", _;
    ill: "~VseVnˇ", _;
    possessive_par_sg: _, _, _, _, "~stVVnˇ|~stVnsVˇ";
    possessive_ine_sg: _, _, _, _, "~VssVVnˇ|~VssVnsVˇ";
    possessive_ela_sg: _, _, _, _, "~VstVVnˇ|~VstVnsVˇ";
    possessive_ill_sg: _, _, _, _, "~VseVnsAˇ";
    possessive_ade_sg: _, _, _, _, "~VllVVnˇ|~VllVnsVˇ";
    possessive_abl_sg: _, _, _, _, "~VltVVnˇ|~VltVnsVˇ";
    possessive_all_sg: _, _, _, _, "~Vlleenˇ|~VllensAˇ";
    possessive_ess_sg: _, _, _, _, "~VnVVnˇ|~VnVnsVˇ";
    possessive_tra_sg: _, _, _, _, "~Vkseenˇ|~VksensAˇ";
    possessive_abe_sg: _, _, _, _, "~VttVVnˇ|~VttVnsVˇ";
    ),
    // Istukas: 14 words (ies, asiakas, osterivinokas, ehdokas, sokerijuurikas, kanta-asiakas). Like Koe, except in 22 cells: ill sg, ill pl, ess sg, possessive_nom_sg 1sg, possessive_nom_sg 3, possessive_nom_pl 2sg, ….
    declension!("istukas", 14, "~~s", like Koe;
    stem lemma: "~~s- like tarvas";
    stem noun_gen_sg: "~k~- like istukas";
    ill: "~k~Vseen", "~k~isiin";
    ess: "~k~VnV", _;
    possessive_nom_sg: "~k~Vni", _, _, _, "~k~VnsV";
    possessive_nom_pl: _, "~k~Vsi", "~k~Vmme", "~k~Vnne", _;
    possessive_gen_sg: _, "~k~Vsi", "~k~Vmme", "~k~Vnne", _;
    possessive_gen_pl: _, _, _, _, "~k~idensA|~k~ittensa";
    possessive_par_pl: _, _, _, _, "~k~itAVn|~k~itansa";
    possessive_ill_sg: _, _, _, _, "~k~VseensA";
    possessive_ill_pl: "~k~isiini", derived, derived, derived, "~k~isiinsA";
    possessive_ess_sg: _, _, _, _, "~k~VnVVn|~k~anansa";
    possessive_ess_pl: _, _, _, _, "~k~inAVn|~k~inansa";
    possessive_com_pl: _, _, _, _, "~k~ineen|~k~inensa";
    ),
    // Aika: 13 words (aika, vuodenaika, kesäaika, talviaika, keskiaika, kiertoaika). Like Taso, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("aika", 13, "~ika", like Taso;
    stem lemma: "~ika- like aika";
    stem noun_gen_sg: "~j- like aika";
    stem noun_par_pl: "~iko- like aika";
    stem noun_ill_sg: "~ika- like aika";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Lähde: 13 words (side, lähde, toimenpide, räjähde, säde, päivänsäde). Like Piste with `ˇ` after each pattern.
    declension!("lähde", 13, "~ˇ", like Piste with "ˇ";
    ),
    // Pää: 12 words (jää, pää, kyynärpää, luupää, akilleenkantapää, peräpää). Like Erä, except in 2 cells: ill sg, possessive_ill_sg 3.
    declension!("pää", 12, "~ä", like Erä;
    stem lemma: "~ä- like tarvas";
    stem noun_gen_sg: "~- like pää";
    stem noun_par_pl: "~i- like pää";
    ill: "~ähVn", _;
    possessive_ill_sg: _, _, _, _, "~ähVnsV";
    ),
    // Käsi: 12 words (vesi, käsi, mesi, reisi, sysi, lapsivesi). Like Lehti, except in 22 cells: nom sg, par sg, ine pl, ela pl, ade pl, abl pl, ….
    declension!("käsi", 12, "~si", like Lehti;
    stem noun_par_pl: "~si- like lehti";
    nom: "~si", _;
    par: "~ttÄ", _;
    ine: _, "~sissÄ";
    ela: _, "~sistÄ";
    ade: _, "~sillÄ";
    abl: _, "~siltÄ";
    abe: _, "~sittÄ";
    ins: _, "~sin";
    possessive_par_sg: _, _, _, _, "~ttÄVn|~ttÄnsV";
    possessive_ine_pl: "~sissÄni", _, _, _, "~sissÄVn|~sissÄnsV";
    possessive_ela_pl: "~sistÄni", _, _, _, "~sistÄVn|~sistÄnsV";
    possessive_ade_pl: "~sillÄni", _, _, _, "~sillÄVn|~sillÄnsV";
    possessive_abl_pl: "~siltÄni", _, _, _, "~siltÄVn|~siltÄnsV";
    possessive_all_pl: "~silleni", _, _, _, "~silleen|~sillensÄ";
    possessive_tra_pl: _, _, _, _, "~sikseen|~siksensÄ";
    possessive_abe_pl: "~sittÄni", _, _, _, "~sittÄVn|~sittÄnsV";
    ),
    // Siipi: 12 words (sampi, siipi, korpi, kilpi, rupi, läpi). Like Taso, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("siipi", 12, "~pi", like Taso;
    stem lemma: "~p- like parvi";
    stem noun_gen_sg: "~v- like purkaminen";
    stem noun_par_pl: "~pi- like osa";
    stem noun_ill_sg: "~pe- like taso";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Koi: 12 words (ei, tie, thai, pii, vuo, koi). Like Konversio, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("koi", 12, "~", like Konversio;
    stem noun_gen_sg: "~- like koi";
    stem noun_par_pl: "~- like pää";
    stem noun_ill_sg: "~- like puu";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Hattara: 11 words (granaattiomena, maruna, ohrana, harava, korona, hattara). Like Osa, except in 43 cells: ine pl, ela pl, ade pl, abl pl, all pl, tra pl, ….
    declension!("hattara", 11, "~a", like Osa;
    stem noun_par_pl: "~- like hattara";
    ine: _, "~oissA|~issA";
    ela: _, "~oistA|~istA";
    ade: _, "~oillA|~illA";
    abl: _, "~oiltA|~iltA";
    all: _, "~oille|~ille";
    tra: _, "~oiksi|~iksi";
    abe: _, "~oittA|~ittA";
    ins: _, "~oin|~in";
    possessive_ine_pl: "~oissAni|~issAni", "~oissAsi|~issAsi", "~oissAmme|~issAmme", "~oissAnne|~issAnne", "~oissAVn|~issAVn|~oissAnsV|~issansa";
    possessive_ela_pl: "~oistAni|~istAni", "~oistAsi|~istAsi", "~oistAmme|~istAmme", "~oistAnne|~istAnne", "~oistAVn|~istAVn|~oistAnsV|~istansa";
    possessive_ade_pl: "~oillAni|~illAni", "~oillAsi|~illAsi", "~oillAmme|~illAmme", "~oillAnne|~illAnne", "~oillAVn|~illAVn|~oillAnsV|~illansa";
    possessive_abl_pl: "~oiltAni|~iltAni", "~oiltAsi|~iltAsi", "~oiltAmme|~iltAmme", "~oiltAnne|~iltAnne", "~oiltAVn|~iltAVn|~oiltAnsV|~iltansa";
    possessive_all_pl: "~oilleni|~illeni", "~oillesi|~illesi", "~oillemme|~illemme", "~oillenne|~illenne", "~oilleen|~illeen|~oillensA|~illensa";
    possessive_tra_pl: "~oikseni|~ikseni", "~oiksesi|~iksesi", "~oiksemme|~iksemme", "~oiksenne|~iksenne", "~oikseen|~ikseen|~oiksensA|~iksensa";
    possessive_abe_pl: "~oittAni|~ittAni", "~oittAsi|~ittAsi", "~oittAmme|~ittAmme", "~oittAnne|~ittAnne", "~oittAVn|~ittAVn|~oittAnsV|~ittansa";
    ),
    // Aivot: 11 words (aivot, olut, airut, pikkuaivot, palvelut, farkut). Like Kissanristiäiset, except in 5 cells: nom sg, nom pl, possessive_gen_pl 2sg, possessive_gen_pl 1pl, possessive_gen_pl 2pl.
    declension!("aivot", 11, "~t", like Kissanristiäiset;
    stem noun_par_pl: "~- like aivot";
    stem noun_ill_sg: "~- like kissanristiäiset";
    nom: "~t", "~t";
    possessive_gen_pl: _, derived, derived, derived, _;
    ),
    // Perintä: 10 words (yhdyntä, kysyntä, itsehillintä, hyväksyntä, häirintä, liitäntä). Like Taso, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("perintä", 10, "~tä", like Taso;
    stem lemma: "~tä- like osa";
    stem noun_gen_sg: "~n- like perintä";
    stem noun_par_pl: "~tö- like aivot";
    stem noun_ill_sg: "~tä- like osa";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Kaanon: 10 words (tandem, denier, hangul, röntgen, stadion, approbatur). Like Ankkuri, except in 2 cells: nom sg, possessive_ill_pl 1sg.
    declension!("kaanon", 10, "~", like Ankkuri;
    nom: "~", _;
    possessive_ill_pl: "~eihini", _, _, _, _;
    ),
    // Maa: 9 words (harmaa, maa, autiomaa, erämaa, isänmaa, takamaa). Like Osa, except in 2 cells: ill sg, possessive_ill_sg 3.
    declension!("maa", 9, "~a", like Osa;
    stem lemma: "~a- like tarvas";
    stem noun_par_pl: "~i- like pää";
    ill: "~ahVn", _;
    possessive_ill_sg: _, _, _, _, "~ahVnsV";
    ),
    // Kärki: 9 words (kurki, jälki, olki, järki, arki, kylki). Like Taso, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("kärki", 9, "~ki", like Taso;
    stem lemma: "~k- like parvi";
    stem noun_gen_sg: "~j- like purkaminen";
    stem noun_par_pl: "~ki- like osa";
    stem noun_ill_sg: "~ke- like taso";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Onki: 9 words (hauki, noki, henki, onki, tuki, kanki). Like Kärki.
    declension!("onki", 9, "~ki", like Kärki;
    stem noun_gen_sg: "~g- like purkaminen";
    ),
    // Työ: 9 words (vyö, työ, keskiyö, lapsityö, käsityö, päivätyö). Like Konversio with `ˇ` after each pattern.
    declension!("työ", 9, "~ˇ", like Konversio with "ˇ";
    ),
    // Kieli: 8 words (veri, herkkusieni, korvasieni, puhekieli, huhtasieni, satakieli). Like Kivi.
    declension!("kieli", 8, "~i", like Kivi;
    stem lemma: "~- like kieli";
    stem noun_par_pl: "~- like kieli";
    ),
    // Hiili: 8 words (hiiri, hiili, kotihiiri, metsähiiri, vaivaishiiri, koivuhiiri). Like Kieli.
    declension!("hiili", 8, "~i", like Kieli;
    stem noun_par_pl: "~- like hiili";
    ),
    // Toimi: 7 words (lumi, luomi, tuomi, toimi, taimi, vastatoimi). Like Kytkin, except in 7 cells: nom sg, par sg, possessive_par_sg 3, possessive_par_pl 1sg, possessive_par_pl 2sg, possessive_par_pl 1pl, ….
    declension!("toimi", 7, "~mi", like Kytkin;
    nom: "~mi", _;
    par: "~ntA|~meA", _;
    possessive_par_sg: _, _, _, _, "~ntAVn|~meAVn|~ntansa|~meansa";
    possessive_par_pl: "~meAni|~miAni", "~meAsi|~miAsi", "~meAmme|~miAmme", "~meAnne|~miAnne", _;
    ),
    // Kuve: 7 words (rove, leve, helve, taive, lieve, kuve). Like Tunnus, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("kuve", 7, "~v~", like Tunnus;
    stem lemma: "~v~- like aste";
    stem noun_gen_sg: "~p~- like purkaminen";
    stem noun_par_pl: "~p~i- like koe";
    stem noun_ill_sg: "~p~e- like koe";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Paikka: 7 words (jalka, taka, nahka, velka, puujalka, oravannahka). Like Silmukka, except in 14 cells: ins sg, possessive_gen_pl 2sg, possessive_gen_pl 1pl, possessive_gen_pl 2pl, possessive_par_pl 2sg, possessive_par_pl 1pl, ….
    declension!("paikka", 7, "~ka", like Silmukka;
    stem noun_par_pl: "~ko- like aivot";
    ins: "~an", _;
    possessive_gen_pl: _, derived, derived, derived, _;
    possessive_par_pl: _, derived, derived, derived, _;
    possessive_ill_pl: _, derived, derived, derived, _;
    possessive_ins_sg: _, "~kasi", "~kamme", "~kanne", "~kansa";
    ),
    // Kiertotatar: 6 words (kuningatar, ruhtinatar, haltijatar, onnetar, taiteilijatar, kiertotatar). Like Kate, except in 22 cells: gen pl, par pl, ill pl, ess pl, possessive_nom_pl 1sg, possessive_nom_pl 3, ….
    declension!("kiertotatar", 6, "~~", like Kate;
    stem lemma: "~~- like tarvas";
    stem noun_gen_sg: "~t~- like kuningatar";
    stem noun_ill_sg: "~t~e- like kuningatar";
    gen_: _, "~t~ien|~~ten";
    par: _, "~t~ia";
    ill: _, "~t~iin";
    ess: _, "~t~ina";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: "~t~ieni|~~teni", "~t~iesi|~~tesi", "~t~iemme|~~temme", "~t~ienne|~~tenne", "~t~iensa|~~tensA";
    possessive_par_pl: "~t~iani", _, _, _, "~t~iaan|~t~iAnsV";
    possessive_ill_pl: "~t~iini", derived, derived, derived, "~t~iinsa";
    possessive_ess_pl: "~t~inani", _, _, _, "~t~inaan|~t~inAnsV";
    ),
    // Väki: 6 words (mäki, käki, väki, jalkaväki, ylämäki, alamäki). Like Osa, except in 36 cells: nom sg, nom pl, par sg, ine sg, ela sg, ade sg, ….
    declension!("väki", 6, "~ki", like Osa;
    stem noun_par_pl: "~ki- like osa";
    stem noun_ill_sg: "~kE- like taso";
    nom: "~ki", "~Et";
    par: "~kEA", _;
    ine: "~EssA", _;
    ela: "~EstA", _;
    ade: "~EllA", _;
    abl: "~EltA", _;
    abe: "~EttA", _;
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_par_sg: _, _, _, _, "~kEAVn|~kEAnsV";
    possessive_ine_sg: _, _, _, _, "~EssAVn|~EssAnsV";
    possessive_ela_sg: "~EstAni", "~EstAsi", "~EstAmme", "~EstAnne", "~EstAVn|~EstAnsV";
    possessive_ade_sg: "~EllAni", "~EllAsi", "~EllAmme", "~EllAnne", "~EllAVn|~EllAnsV";
    possessive_abl_sg: "~EltAni", "~EltAsi", "~EltAmme", "~EltAnne", "~EltAVn|~EltAnsV";
    possessive_all_sg: _, _, _, _, "~Elleen|~EllensA";
    possessive_tra_sg: _, _, _, _, "~Ekseen|~EksensA";
    possessive_abe_sg: "~EttAni", "~EttAsi", "~EttAmme", "~EttAnne", "~EttAVn|~EttAnsV";
    ),
    // Filee: 6 words (glasee, filee, sisäfilee, essee, kanapee, shawnee). Like Parvi, except in 17 cells: gen pl, par pl, ill sg, ill pl, possessive_gen_pl 1sg, possessive_gen_pl 2sg, ….
    declension!("filee", 6, "~e", like Parvi;
    stem lemma: "~e- like tunnus";
    gen_: _, "~iden|~itten";
    par: _, "~itA";
    ill: "~ehVn|~eseen", "~ihin|~isVin";
    possessive_gen_pl: "~ideni|~itteni", "~idesi|~ittesi", "~idemme|~ittemme", "~idenne|~ittenne", "~idensA|~ittensA";
    possessive_par_pl: "~itAni", _, _, _, "~itAVn|~itAnsV";
    possessive_ill_sg: _, _, _, _, "~ehVnsA|~eseensA";
    possessive_ill_pl: "~esVVni|~ihini|~isVVni", "~esVVsi|~ihisi|~isVVsi", "~esVVmme|~ihimme|~isVVmme", "~esVVnne|~ihinne|~isVVnne", "~ihinsA|~isVinsA";
    ),
    // Maamerkki: 6 words (maamerkki, takapenkki, polttomerkki, jumbojetti, puumerkki, loppumerkki). Like Keri with `ˇ` after each pattern.
    declension!("maamerkki", 6, "~iˇ", like Keri with "ˇ";
    ),
    // Värit: 6 words (lasit, rillit, tanssit, värit, näpit, pihdit). Like Aivot, except in 15 cells: nom sg, gen pl, par pl, ill pl, ess pl, possessive_gen_pl 1sg, ….
    declension!("värit", 6, "~it", like Aivot;
    stem noun_gen_sg: "~- like värit";
    stem noun_ill_sg: "~i- like kissanristiäiset";
    nom: "~it", _;
    gen_: _, "~ien";
    par: _, "~ejA";
    ill: _, "~eihin";
    ess: _, "~einA";
    possessive_gen_pl: "~ieni", _, _, _, "~iensA";
    possessive_par_pl: "~ejAni", _, _, _, derived;
    possessive_ill_pl: "~eihini", _, _, _, "~eihinsA";
    possessive_ess_pl: "~einAni", _, _, _, derived;
    possessive_com_pl: "~eineni", _, _, _, derived;
    ),
    // Jousi: 5 words (lohi, tuli, vuohi, huuli, ruuhi). Like Siemen with `` after each pattern (`i` after ~), except in 41 cells: nom pl, ine sg, ela sg, ill sg, ade sg, abl sg, ….
    declension!("jousi", 5, "~i", like Siemen with "", "i" after "~";
    nom: _, "~et";
    ine: "~essA", _;
    ela: "~estA", _;
    ill: "~eVn", _;
    ade: "~ellA", _;
    abl: "~eltA", _;
    ess: "~enA", _;
    abe: "~ettA", _;
    possessive_nom_sg: "~eni", _, _, _, "~ensA";
    possessive_nom_pl: _, "~esi", "~emme", "~enne", _;
    possessive_gen_sg: _, "~esi", "~emme", "~enne", _;
    possessive_ine_sg: _, _, _, _, "~essAVn|~essAnsV";
    possessive_ela_sg: "~estAni", "~estAsi", "~estAmme", "~estAnne", "~estAVn|~estAnsV";
    possessive_ill_sg: _, _, _, _, "~eVnsA";
    possessive_ade_sg: "~ellAni", "~ellAsi", "~ellAmme", "~ellAnne", "~ellAVn|~ellAnsV";
    possessive_abl_sg: "~eltAni", "~eltAsi", "~eltAmme", "~eltAnne", "~eltAVn|~eltAnsV";
    possessive_all_sg: _, _, _, _, "~elleen|~ellensA";
    possessive_ess_sg: _, _, _, _, "~enAVn|~enAnsV";
    possessive_tra_sg: _, _, _, _, "~ekseen|~eksensA";
    possessive_abe_sg: "~ettAni", "~ettAsi", "~ettAmme", "~ettAnne", "~ettAVn|~ettAnsV";
    ),
    // Khmer: 5 words (sandwich, blackjack, khmer, hi-tech, preesens). Like Keri, except in 2 cells: nom sg, possessive_ill_pl 1sg.
    declension!("khmer", 5, "~", like Keri;
    nom: "~", _;
    possessive_ill_pl: "~eihini", _, _, _, _;
    ),
    // Pylväs: 5 words (kirves, pylväs, räystäs, eväs, lähettiläs). Like Aste with `` after each pattern (`s` after ~), except in 41 cells: par sg, ine sg, ela sg, ill sg, ill pl, ade sg, ….
    declension!("pylväs", 5, "~s", like Aste with "", "s" after "~";
    par: "~stA", _;
    ine: "~VssV", _;
    ela: "~VstV", _;
    ill: "~VsEVn", "~isVin";
    ade: "~VllV", _;
    abl: "~VltV", _;
    ess: "~VnV", _;
    abe: "~VttV", _;
    possessive_nom_sg: _, _, _, _, "~VnsV";
    possessive_par_sg: _, _, _, _, "~stAVn|~stAnsV";
    possessive_ine_sg: _, _, _, _, "~VssVVn|~AssVnsV";
    possessive_ela_sg: "~VstVni", "~VstVsi", "~VstVmme", "~VstVnne", "~VstVVn|~AstVnsV";
    possessive_ill_sg: _, _, _, _, "~VsEVnsA";
    possessive_ill_pl: "~isVVni", derived, derived, derived, "~isVinsA";
    possessive_ade_sg: "~VllVni", "~VllVsi", "~VllVmme", "~VllVnne", "~VllVVn|~AllVnsV";
    possessive_abl_sg: "~VltVni", "~VltVsi", "~VltVmme", "~VltVnne", "~VltVVn|~AltVnsV";
    possessive_all_sg: _, _, _, _, "~Vlleen|~AllensA";
    possessive_ess_sg: _, _, _, _, "~VnVVn|~AnVnsV";
    possessive_tra_sg: _, _, _, _, "~Vkseen|~AksensA";
    possessive_abe_sg: "~VttVni", "~VttVsi", "~VttVmme", "~VttVnne", "~VttVVn|~AttVnsV";
    ),
    // Alkeet: 5 words (alkeet, lauteet, työvaatteet, kalusteet, puitteet). Like Kissanristiäiset, except in 15 cells: gen pl, par pl, ill pl, possessive_gen_pl 1sg, possessive_gen_pl 2sg, possessive_gen_pl 1pl, ….
    declension!("alkeet", 5, "~et", like Kissanristiäiset;
    stem noun_ill_sg: "~V- like kissanristiäiset";
    gen_: _, "~iden|~itten";
    par: _, "~itA";
    ill: _, "~isVin|~ihin";
    possessive_gen_pl: "~ideni|~itteni", "~idesi|~ittesi", "~idemme|~ittemme", "~idenne|~ittenne", "~idensA|~ittensa";
    possessive_par_pl: "~itAni", _, _, _, "~itAVn|~itAnsV";
    possessive_ill_pl: "~isVini|~ihini", "~isVisi|~ihisi", "~isVimme|~ihimme", "~isVinne|~ihinne", "~isVinsA|~ihinsa";
    ),
    // Askel: 5 words (askel, lehtisammal, huhmar, kivisammal, harmosammal).
    declension!("askel", 5, "~";
    stem noun_gen_sg: "~- like askel";
    stem noun_par_pl: "~- like askel";
    stem noun_ill_sg: "~e- like askel";
    nom: "~|~e", _;
    par: "~tA|~etta", _;
    possessive_nom_pl: _, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_par_sg: _, _, _, _, "~tAVn|~ettAVn|~tansa|~ettansa";
    ),
    // Piennar: 5 words (manner, tanner, kinner, penger, piennar). Like Askel with `ˇ` after each pattern.
    declension!("piennar", 5, "~ˇ", like Askel with "ˇ";
    ),
    // Lupa: 4 words (kompa, sopa, soopa, huopa). Like Siipi, except in 10 cells: gen pl, par pl, possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3, ….
    declension!("lupa", 4, "~pa", like Siipi;
    stem lemma: "~pa- like osa";
    stem noun_gen_sg: "~v- like lupa";
    stem noun_ill_sg: "~pa- like osa";
    gen_: _, "~pEen";
    par: _, "~pEA";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: "~pEeni", _, _, _, "~pEensA";
    possessive_par_pl: "~pEAni", _, _, _, "~pEAVn|~pEAnsV";
    ),
    // Tee: 4 words (tee, gee, lee, kaksoisvee). Like Kivi, except in 17 cells: ine pl, ela pl, ill sg, ade pl, abl pl, abe pl, ….
    declension!("tee", 4, "~e", like Kivi;
    stem lemma: "~e- like etumies";
    stem noun_par_pl: "~i- like tee";
    ine: _, "~issÄ";
    ela: _, "~istÄ";
    ill: "~ehVn", _;
    ade: _, "~illÄ";
    abl: _, "~iltÄ";
    abe: _, "~ittÄ";
    possessive_ine_pl: "~issÄni", _, _, _, "~issÄVn|~issänsV";
    possessive_ela_pl: "~istÄni", _, _, _, "~istÄVn|~istänsV";
    possessive_ill_sg: _, _, _, _, "~ehVnsÄ";
    possessive_ade_pl: "~illÄni", _, _, _, "~illÄVn|~illänsV";
    possessive_abl_pl: "~iltÄni", _, _, _, "~iltÄVn|~iltänsV";
    possessive_abe_pl: "~ittÄni", _, _, _, "~ittÄVn|~ittänsV";
    ),
    // Ydin: 4 words (ydin, säädin, vedin, ulosvedin). Like Osoitin, except in 19 cells: gen pl, par pl, ill sg, ess sg, ess pl, possessive_nom_sg 3, ….
    declension!("ydin", 4, "~d~n", like Osoitin;
    stem lemma: "~d~n- like etumies";
    stem noun_gen_sg: "~t~m- like liike";
    gen_: _, "~t~mVen|~d~nten";
    par: _, "~t~mVÄ";
    ill: "~t~meen", _;
    ess: "~t~menÄ", "~t~minÄ";
    possessive_nom_sg: _, _, _, _, "~t~mensÄ";
    possessive_gen_pl: "~t~mVeni|~d~nteni", "~t~mVesi|~d~ntesi", "~t~mVemme|~d~ntemme", "~t~mVenne|~d~ntenne", "~t~mVensÄ|~d~ntensÄ";
    possessive_par_pl: "~t~mVÄni", _, _, _, "~t~mVÄVn|~t~mVÄnsV";
    possessive_ill_sg: _, _, _, _, "~t~meensÄ";
    possessive_ill_pl: _, _, _, _, "~t~miinsÄ";
    possessive_ess_sg: _, _, _, _, "~t~menÄVn|~t~menÄnsV";
    possessive_ess_pl: "~t~minÄni", _, _, _, "~t~minÄVn|~t~minÄnsV";
    possessive_com_pl: _, _, _, _, "~t~mineen|~t~minensÄ";
    ),
    // Metsäkauris: 4 words (kauris, saalis, ruumis, metsäkauris). Like Siemen with `` after each pattern (`s` after ~), except in 18 cells: gen pl, par sg, par pl, ill sg, ill pl, possessive_gen_pl 1sg, ….
    declension!("metsäkauris", 4, "~s", like Siemen with "", "s" after "~";
    gen_: _, "~Vden|~Vtten";
    par: "~stA", "~VtA";
    ill: "~VseVn", "~VsVin";
    possessive_gen_pl: "~Vdeni|~Vtteni", "~Vdesi|~Vttesi", "~Vdemme|~Vttemme", "~Vdenne|~Vttenne", "~VdensA|~VttensA";
    possessive_par_sg: _, _, _, _, "~stAVn|~stAnsV";
    possessive_par_pl: "~VtAni", _, _, _, "~VtAVn|~VtAnsV";
    possessive_ill_sg: _, _, _, _, "~VseVnsA";
    possessive_ill_pl: "~VsVVni", _, _, _, "~VsVinsA";
    possessive_all_sg: _, _, _, _, "~Vlleen|~VllensA";
    possessive_tra_sg: _, _, _, _, "~Vkseen|~VksensA";
    ),
    // Rättänä: 4 words (äpärä, käpälä, kissankäpälä, rättänä). Like Erä, except in 43 cells: ine pl, ela pl, ade pl, abl pl, all pl, tra pl, ….
    declension!("rättänä", 4, "~ä", like Erä;
    stem noun_par_pl: "~- like rättänä";
    ine: _, "~öissA|~issA";
    ela: _, "~öistA|~istA";
    ade: _, "~öillA|~illA";
    abl: _, "~öiltA|~iltA";
    all: _, "~öille|~ille";
    tra: _, "~öiksi|~iksi";
    abe: _, "~öittA|~ittA";
    ins: _, "~öin|~in";
    possessive_ine_pl: "~öissAni|~issAni", "~öissAsi|~issAsi", "~öissAmme|~issAmme", "~öissAnne|~issAnne", "~öissAVn|~issAVn|~öissAnsV|~issänsä";
    possessive_ela_pl: "~öistAni|~istAni", "~öistAsi|~istAsi", "~öistAmme|~istAmme", "~öistAnne|~istAnne", "~öistAVn|~istAVn|~öistAnsV|~istänsä";
    possessive_ade_pl: "~öillAni|~illAni", "~öillAsi|~illAsi", "~öillAmme|~illAmme", "~öillAnne|~illAnne", "~öillAVn|~illAVn|~öillAnsV|~illänsä";
    possessive_abl_pl: "~öiltAni|~iltAni", "~öiltAsi|~iltAsi", "~öiltAmme|~iltAmme", "~öiltAnne|~iltAnne", "~öiltAVn|~iltAVn|~öiltAnsV|~iltänsä";
    possessive_all_pl: "~öilleni|~illeni", "~öillesi|~illesi", "~öillemme|~illemme", "~öillenne|~illenne", "~öilleen|~illeen|~öillensA|~illensä";
    possessive_tra_pl: "~öikseni|~ikseni", "~öiksesi|~iksesi", "~öiksemme|~iksemme", "~öiksenne|~iksenne", "~öikseen|~ikseen|~öiksensA|~iksensä";
    possessive_abe_pl: "~öittAni|~ittAni", "~öittAsi|~ittAsi", "~öittAmme|~ittAmme", "~öittAnne|~ittAnne", "~öittAVn|~ittAVn|~öittAnsV|~ittänsä";
    ),
    // Hirsi: 4 words (hirsi, valitusvirsi, virsi, itkuvirsi). Like Käsi, except in 46 cells: nom pl, par sg, ine sg, ine pl, ela sg, ela pl, ….
    declension!("hirsi", 4, "~si", like Käsi;
    stem noun_par_pl: "~si- like erä";
    nom: _, "~ret";
    par: "~ttä", _;
    ine: "~ressÄ", "~sissä";
    ela: "~restÄ", "~sistä";
    ade: "~rellÄ", "~sillä";
    abl: "~reltÄ", "~siltä";
    abe: "~rettÄ", "~sittä";
    possessive_par_sg: _, _, _, _, "~ttäVn|~ttänsV";
    possessive_ine_sg: _, _, _, _, "~ressÄVn|~ressÄnsV";
    possessive_ine_pl: "~sissäni", _, _, _, "~sissäVn|~sissänsV";
    possessive_ela_sg: "~restÄni", "~restÄsi", "~restÄmme", "~restÄnne", "~restÄVn|~restÄnsV";
    possessive_ela_pl: "~sistäni", _, _, _, "~sistäVn|~sistänsV";
    possessive_ade_sg: "~rellÄni", "~rellÄsi", "~rellÄmme", "~rellÄnne", "~rellÄVn|~rellÄnsV";
    possessive_ade_pl: "~silläni", _, _, _, "~silläVn|~sillänsV";
    possessive_abl_sg: "~reltÄni", "~reltÄsi", "~reltÄmme", "~reltÄnne", "~reltÄVn|~reltÄnsV";
    possessive_abl_pl: "~siltäni", _, _, _, "~siltäVn|~siltänsV";
    possessive_all_sg: _, _, _, _, "~relleen|~rellensÄ";
    possessive_tra_sg: _, _, _, _, "~rekseen|~reksensÄ";
    possessive_abe_sg: "~rettÄni", "~rettÄsi", "~rettÄmme", "~rettÄnne", "~rettÄVn|~rettÄnsV";
    possessive_abe_pl: "~sittäni", _, _, _, "~sittäVn|~sittänsV";
    ),
    // Takuu: 4 words (takuu, paluu, vastuu, makuu). Like Puu, except in 5 cells: ill sg, ill pl, possessive_ill_sg 3, possessive_ill_pl 1sg, possessive_ill_pl 3.
    declension!("takuu", 4, "~u", like Puu;
    ill: "~useVn", "~EsVin";
    possessive_ill_sg: _, _, _, _, "~useVnsA";
    possessive_ill_pl: "~EsVVni", _, _, _, "~EsVinsA";
    ),
    // Opas: 4 words (opas, lipas, matkaopas, hunajaopas). Like Kuve, except in 7 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3, possessive_ill_pl 2sg, possessive_ill_pl 1pl, ….
    declension!("opas", 4, "~~s", like Kuve;
    stem lemma: "~~s- like tarvas";
    stem noun_gen_sg: "~p~- like opas";
    stem noun_par_pl: "~p~- like opas";
    stem noun_ill_sg: "~p~a- like opas";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_ill_pl: _, derived, derived, derived, _;
    ),
    // Käräjät: 4 words (myyrät, nisäkkäät, valtiopäivät, käräjät). Like Kissanristiäiset, except in 10 cells: nom sg, nom pl, possessive_nom_pl 1sg, possessive_nom_pl 2sg, possessive_nom_pl 1pl, possessive_nom_pl 2pl, ….
    declension!("käräjät", 4, "~ät", like Kissanristiäiset;
    stem noun_par_pl: "~i- like osa";
    nom: "~ät", "~ät";
    possessive_nom_pl: "~Ani", "~Asi", "~Amme", "~Anne", "~AnsV";
    possessive_gen_pl: _, derived, derived, derived, _;
    ),
    // Vehje: 4 words (hylje, vehje, sulje, rahje). Like Koe, except in 24 cells: possessive_gen_pl 2sg, possessive_gen_pl 1pl, possessive_gen_pl 2pl, possessive_par_pl 3, possessive_ine_sg 3, possessive_ine_pl 3, ….
    declension!("vehje", 4, "~j~", like Koe;
    stem lemma: "~j~- like aste";
    stem noun_par_pl: "~k~i- like vehje";
    possessive_gen_pl: _, derived, derived, derived, _;
    possessive_par_pl: _, _, _, _, derived;
    possessive_ine_sg: _, _, _, _, derived;
    possessive_ine_pl: _, _, _, _, derived;
    possessive_ela_sg: _, _, _, _, "~k~estAVn";
    possessive_ela_pl: _, _, _, _, "~k~istAVn";
    possessive_ill_pl: _, derived, derived, derived, _;
    possessive_ade_sg: _, _, _, _, "~k~ellAVn";
    possessive_ade_pl: _, _, _, _, "~k~illAVn";
    possessive_abl_sg: _, _, _, _, "~k~eltAVn";
    possessive_abl_pl: _, _, _, _, "~k~iltAVn";
    possessive_all_sg: _, _, _, _, derived;
    possessive_all_pl: _, _, _, _, derived;
    possessive_ess_sg: _, _, _, _, derived;
    possessive_ess_pl: _, _, _, _, derived;
    possessive_tra_sg: _, _, _, _, derived;
    possessive_tra_pl: _, _, _, _, derived;
    possessive_abe_sg: _, _, _, _, "~k~ettAVn";
    possessive_abe_pl: _, _, _, _, "~k~ittAVn";
    possessive_com_pl: _, _, _, _, derived;
    ),
    // Verkko: 3 words (nukke, olkinukke, vihko). Like Luku.
    declension!("verkko", 3, "~k~", like Luku;
    stem noun_gen_sg: "~~- like luku";
    ),
    // Kupu: 3 words (riepu, virtahepo, ropo). Like Luku, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("kupu", 3, "~p~", like Luku;
    stem lemma: "~p~- like taso";
    stem noun_par_pl: "~p~- like kupu";
    stem noun_ill_sg: "~p~- like taso";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Lapa: 3 words (kampa, salpa, kalpa). Like Lupa.
    declension!("lapa", 3, "~pa", like Lupa;
    stem noun_gen_sg: "~v- like lapa";
    stem noun_par_pl: "~po- like aivot";
    ),
    // Leipä: 3 words (syöpä, verisyöpä, sepä). Like Siipi, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("leipä", 3, "~pä", like Siipi;
    stem lemma: "~pä- like osa";
    stem noun_gen_sg: "~v- like leipä";
    stem noun_par_pl: "~pi- like lehti";
    stem noun_ill_sg: "~pä- like osa";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Sakset: 3 words (sakset, revontulet, viikset). Like Kissanristiäiset, except in 3 cells: possessive_gen_pl 2sg, possessive_gen_pl 1pl, possessive_gen_pl 2pl.
    declension!("sakset", 3, "~et", like Kissanristiäiset;
    stem noun_par_pl: "~i- like osa";
    possessive_gen_pl: _, derived, derived, derived, _;
    ),
    // Body: 3 words (body, curry, copy). Like Taso, except in 4 cells: ess sg, possessive_nom_sg 3, possessive_ill_sg 3, possessive_ess_sg 3.
    declension!("body", 3, "~", like Taso;
    stem lemma: "~- like body";
    stem noun_gen_sg: "~- like body";
    stem noun_par_pl: "~- like body";
    ess: "~na", _;
    possessive_nom_sg: _, _, _, _, "~nsa";
    possessive_ill_sg: _, _, _, _, "~Vnsa";
    possessive_ess_sg: _, _, _, _, "~naVn|~nansV";
    ),
    // Hopea: 3 words (valkea, elohopea, hopea). Like Maa, except in 14 cells: ill pl, possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3, possessive_par_pl 1sg, ….
    declension!("hopea", 3, "~a", like Maa;
    stem lemma: "~a- like hopea";
    stem noun_ill_sg: "~a- like osa";
    ill: _, "~isVin|~ihin";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_par_pl: "~atVni|~itVni", "~atVsi|~itVsi", "~atVmme|~itVmme", "~atVnne|~itVnne", _;
    possessive_ill_pl: "~isVVni|~ihini", "~isVVsi|~ihisi", "~isVVmme|~ihimme", "~isVVnne|~ihinne", "~isVinsA|~ihinsA";
    ),
    // Hammas: 3 words (lammas, hammas, kulmahammas). Like Kuve, except in 19 cells: gen pl, par pl, ill pl, possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, ….
    declension!("hammas", 3, "~m~s", like Kuve;
    stem lemma: "~m~s- like hammas";
    stem noun_gen_sg: "~p~- like tarvas";
    stem noun_ill_sg: "~p~V- like hammas";
    gen_: _, "~p~Iden|~p~itten";
    par: _, "~p~ItA";
    ill: _, "~p~isiin";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: "~p~Ideni|~p~itteni", "~p~Idesi|~p~ittesi", "~p~Idemme|~p~ittemme", "~p~Idenne|~p~ittenne", "~p~IdensA|~p~ittensA";
    possessive_par_pl: "~p~ItAni", _, _, _, "~p~ItAVn|~p~ItAnsV";
    possessive_ill_pl: "~p~isiini", derived, derived, derived, "~p~isiinsA";
    ),
    // Komme: 3 words (komme, lumme, ommel). Like Kuve, except in 24 cells: possessive_gen_pl 2sg, possessive_gen_pl 1pl, possessive_gen_pl 2pl, possessive_par_pl 3, possessive_ine_sg 3, possessive_ine_pl 3, ….
    declension!("komme", 3, "~m~", like Kuve;
    stem lemma: "~m~- like komme";
    stem noun_par_pl: "~p~i- like vehje";
    possessive_gen_pl: _, derived, derived, derived, _;
    possessive_par_pl: _, _, _, _, derived;
    possessive_ine_sg: _, _, _, _, derived;
    possessive_ine_pl: _, _, _, _, derived;
    possessive_ela_sg: _, _, _, _, "~p~estAVn";
    possessive_ela_pl: _, _, _, _, "~p~istAVn";
    possessive_ill_pl: _, derived, derived, derived, _;
    possessive_ade_sg: _, _, _, _, "~p~ellAVn";
    possessive_ade_pl: _, _, _, _, "~p~illAVn";
    possessive_abl_sg: _, _, _, _, "~p~eltAVn";
    possessive_abl_pl: _, _, _, _, "~p~iltAVn";
    possessive_all_sg: _, _, _, _, derived;
    possessive_all_pl: _, _, _, _, derived;
    possessive_ess_sg: _, _, _, _, derived;
    possessive_ess_pl: _, _, _, _, derived;
    possessive_tra_sg: _, _, _, _, derived;
    possessive_tra_pl: _, _, _, _, derived;
    possessive_abe_sg: _, _, _, _, "~p~ettAVn";
    possessive_abe_pl: _, _, _, _, "~p~ittAVn";
    possessive_com_pl: _, _, _, _, derived;
    ),
    // Sappi: 3 words (sappi, tuppi, soppi). Like Parvi, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("sappi", 3, "~pi", like Parvi;
    stem lemma: "~p- like parvi";
    stem noun_par_pl: "~pi- like osa";
    stem noun_ill_sg: "~pe- like taso";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Bokserit: 3 words (polttarit, kroaatit, bokserit). Like Värit, except in 17 cells: gen pl, par pl, ill pl, possessive_gen_pl 1sg, possessive_gen_pl 2sg, possessive_gen_pl 1pl, ….
    declension!("bokserit", 3, "~it", like Värit;
    stem noun_ill_sg: "~E- like kissanristiäiset";
    gen_: _, "~Een|~eEden|~eitten";
    par: _, "~eEtA|~eja";
    ill: _, "~eEhin";
    possessive_gen_pl: "~Eeni|~eEdeni|~eitteni", "~Eesi|~eEdesi|~eittesi", "~Eemme|~eEdemme|~eittemme", "~Eenne|~eEdenne|~eittenne", "~EensA|~eEdensa|~eittensa";
    possessive_par_pl: "~eEtAni|~ejani", "~eEtAsi|~ejasi", "~eEtAmme|~ejamme", "~eEtAnne|~ejanne", "~eEtAVn|~ejAVn|~eitAnsV|~ejansa";
    possessive_ill_pl: "~eEhini", _, _, _, "~eEhinsA";
    possessive_ess_pl: _, _, _, _, "~einAVn|~einAnsV";
    possessive_com_pl: _, _, _, _, "~eineen|~einensA";
    ),
    // Lapsi: 3 words (lapsi, opetuslapsi, sotalapsi). Like Kuve, except in 22 cells: nom sg, gen pl, par sg, par pl, ill pl, possessive_nom_pl 1sg, ….
    declension!("lapsi", 3, "~p~i", like Kuve;
    stem noun_ill_sg: "~p~e- like purkaminen";
    nom: "~p~i", _;
    gen_: _, "~p~ien|~~ten";
    par: "~~tA", "~p~ia";
    ill: _, "~p~iin";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: "~p~ieni|~~teni", "~p~iesi|~~tesi", "~p~iemme|~~temme", "~p~ienne|~~tenne", "~p~iensA|~~tensa";
    possessive_par_sg: _, _, _, _, "~~taan|~~tansa";
    possessive_par_pl: "~p~iani", _, _, _, "~p~iaan|~p~iansa";
    possessive_ill_pl: "~p~iini", derived, derived, derived, "~p~iinsA";
    ),
    // Markkinat: 3 words (kakkulat, talvikisat, markkinat). Like Käräjät, except in 1 cell: nom sg.
    declension!("markkinat", 3, "~at", like Käräjät;
    stem noun_gen_sg: "~- like markkinat";
    stem noun_par_pl: "~o- like markkinat";
    nom: "~at", _;
    ),
    // Ahdin: 3 words (kudin, johdin, ahdin). Like Osoitin, except in 10 cells: gen pl, possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3, possessive_gen_pl 1sg, ….
    declension!("ahdin", 3, "~d~n", like Osoitin;
    stem lemma: "~d~n- like tunnus";
    stem noun_ill_sg: "~t~me- like purkaminen";
    gen_: _, "~t~mVen|~d~nten";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    possessive_gen_pl: "~t~mVeni|~d~nteni", "~t~mVesi|~d~ntesi", "~t~mVemme|~d~ntemme", "~t~mVenne|~d~ntenne", "~t~mVensA|~d~ntensA";
    ),
    // Rattopoika: 3 words (talonpoika, rattopoika, sulhaspoika). Like Kärki, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("rattopoika", 3, "~ika", like Kärki;
    stem lemma: "~ika- like aika";
    stem noun_gen_sg: "~j- like lupa";
    stem noun_par_pl: "~Ek- like rattopoika";
    stem noun_ill_sg: "~ika- like aika";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
    // Hässäkkä: 3 words (lehdykkä, hässäkkä, räpäkkä). Like Tekijä, except in 4 cells: possessive_nom_pl 1sg, possessive_nom_pl 3, possessive_gen_sg 1sg, possessive_gen_sg 3.
    declension!("hässäkkä", 3, "~kä", like Tekijä;
    stem lemma: "~kä- like osa";
    stem noun_gen_sg: "~- like perintä";
    stem noun_par_pl: "~- like hässäkkä";
    stem noun_ill_sg: "~kä- like osa";
    possessive_nom_pl: derived, _, _, _, derived;
    possessive_gen_sg: derived, _, _, _, derived;
    ),
];
