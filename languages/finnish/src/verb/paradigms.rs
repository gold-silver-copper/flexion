//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~aaˇ`, `polttaa`: the stem and `aaˇ`). A stem in two pieces (`~~ta`, `leikata`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A capital (`A`, `O`, `Ä`, `U`, `V`)
//! is a class letter: a harmony law in `laws.rs` writes it, by the
//! letter before it. A `ˇ` ends
//! the patterns of a conjugation whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~aaˇ`: `polttaa`).

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem indicative_pres_aff_1sg: \"~- like voida\"`: the slot's cells are `voida`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the conjugation's it is
/// like, or, in a conjugation like no other, derived):
/// `pres_aff` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `pres_neg` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `past_aff` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `past_neg` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `perf_aff` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `perf_neg` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `plup_aff` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `plup_neg` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `conditional_pres_aff` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `conditional_pres_neg` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `conditional_perf_aff` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `conditional_perf_neg` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `imperative_aff` (2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `imperative_neg` (2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `perfect_imperative_aff` (3sg, 3pl, pass)
/// `perfect_imperative_neg` (3sg, 3pl, pass)
/// `potential_pres_aff` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `potential_pres_neg` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `potential_perf_aff` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `potential_perf_neg` (1sg, 2sg, 3sg, 1pl, 2pl, 3pl, pass)
/// `infinitive`
/// `long_infinitive` (1sg, 2sg, 1pl, 2pl, 3)
/// `second_infinitive` (act, pass)
/// `second_infinitive_possessive` (1sg, 2sg, 1pl, 2pl, 3)
/// `second_infinitive_instructive`
/// `third_infinitive` (ine, ela, ill, ade, abe, ins)
/// `third_infinitive_passive`
/// `fourth_infinitive`
/// `fifth_infinitive` (1sg, 2sg, 1pl, 2pl, 3)
/// `participle` (pres.act, pres.pass, past.act, past.pass, agent, neg)
macro_rules! conjugation {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem indicative_pres_aff_1sg: $s0:tt;)?
     $(stem indicative_past_aff_3sg: $s1:tt;)?
     $(stem participle_past_pass: $s2:tt;)?
     $(stem lemma: $s3:tt;)?
     $(pres_aff: $c0:tt, $c1:tt, $c2:tt, $c3:tt, $c4:tt, $c5:tt, $c6:tt;)?
     $(pres_neg: $c7:tt, $c8:tt, $c9:tt, $c10:tt, $c11:tt, $c12:tt, $c13:tt;)?
     $(past_aff: $c14:tt, $c15:tt, $c16:tt, $c17:tt, $c18:tt, $c19:tt, $c20:tt;)?
     $(past_neg: $c21:tt, $c22:tt, $c23:tt, $c24:tt, $c25:tt, $c26:tt, $c27:tt;)?
     $(perf_aff: $c28:tt, $c29:tt, $c30:tt, $c31:tt, $c32:tt, $c33:tt, $c34:tt;)?
     $(perf_neg: $c35:tt, $c36:tt, $c37:tt, $c38:tt, $c39:tt, $c40:tt, $c41:tt;)?
     $(plup_aff: $c42:tt, $c43:tt, $c44:tt, $c45:tt, $c46:tt, $c47:tt, $c48:tt;)?
     $(plup_neg: $c49:tt, $c50:tt, $c51:tt, $c52:tt, $c53:tt, $c54:tt, $c55:tt;)?
     $(conditional_pres_aff: $c56:tt, $c57:tt, $c58:tt, $c59:tt, $c60:tt, $c61:tt, $c62:tt;)?
     $(conditional_pres_neg: $c63:tt, $c64:tt, $c65:tt, $c66:tt, $c67:tt, $c68:tt, $c69:tt;)?
     $(conditional_perf_aff: $c70:tt, $c71:tt, $c72:tt, $c73:tt, $c74:tt, $c75:tt, $c76:tt;)?
     $(conditional_perf_neg: $c77:tt, $c78:tt, $c79:tt, $c80:tt, $c81:tt, $c82:tt, $c83:tt;)?
     $(imperative_aff: $c84:tt, $c85:tt, $c86:tt, $c87:tt, $c88:tt, $c89:tt;)?
     $(imperative_neg: $c90:tt, $c91:tt, $c92:tt, $c93:tt, $c94:tt, $c95:tt;)?
     $(perfect_imperative_aff: $c96:tt, $c97:tt, $c98:tt;)?
     $(perfect_imperative_neg: $c99:tt, $c100:tt, $c101:tt;)?
     $(potential_pres_aff: $c102:tt, $c103:tt, $c104:tt, $c105:tt, $c106:tt, $c107:tt, $c108:tt;)?
     $(potential_pres_neg: $c109:tt, $c110:tt, $c111:tt, $c112:tt, $c113:tt, $c114:tt, $c115:tt;)?
     $(potential_perf_aff: $c116:tt, $c117:tt, $c118:tt, $c119:tt, $c120:tt, $c121:tt, $c122:tt;)?
     $(potential_perf_neg: $c123:tt, $c124:tt, $c125:tt, $c126:tt, $c127:tt, $c128:tt, $c129:tt;)?
     $(infinitive: $c130:tt;)?
     $(long_infinitive: $c131:tt, $c132:tt, $c133:tt, $c134:tt, $c135:tt;)?
     $(second_infinitive: $c136:tt, $c137:tt;)?
     $(second_infinitive_possessive: $c138:tt, $c139:tt, $c140:tt, $c141:tt, $c142:tt;)?
     $(second_infinitive_instructive: $c143:tt;)?
     $(third_infinitive: $c144:tt, $c145:tt, $c146:tt, $c147:tt, $c148:tt, $c149:tt;)?
     $(third_infinitive_passive: $c150:tt;)?
     $(fourth_infinitive: $c151:tt;)?
     $(fifth_infinitive: $c152:tt, $c153:tt, $c154:tt, $c155:tt, $c156:tt;)?
     $(participle: $c157:tt, $c158:tt, $c159:tt, $c160:tt, $c161:tt, $c162:tt;)?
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
    /// Like `polttaa`: 1,660 words.
    Polttaa,
    /// Like `purkautua`: 1,215 words.
    Purkautua,
    /// Like `voida`: 894 words.
    Voida,
    /// Like `hiihtää`: 853 words.
    Hiihtää,
    /// Like `vastata`: 740 words.
    Vastata,
    /// Like `tulla`: 632 words.
    Tulla,
    /// Like `nostaa`: 536 words.
    Nostaa,
    /// Like `ajatella`: 482 words.
    Ajatella,
    /// Like `sammua`: 454 words.
    Sammua,
    /// Like `jäätyä`: 423 words.
    Jäätyä,
    /// Like `epäillä`: 268 words.
    Epäillä,
    /// Like `tiivistää`: 230 words.
    Tiivistää,
    /// Like `käsitellä`: 200 words.
    Käsitellä,
    /// Like `kipata`: 196 words.
    Kipata,
    /// Like `kypsyä`: 192 words.
    Kypsyä,
    /// Like `nousta`: 174 words.
    Nousta,
    /// Like `kuoria`: 150 words.
    Kuoria,
    /// Like `johtaa`: 142 words.
    Johtaa,
    /// Like `päästä`: 135 words.
    Päästä,
    /// Like `keksiä`: 132 words.
    Keksiä,
    /// Like `jyrätä`: 132 words.
    Jyrätä,
    /// Like `leikata`: 131 words.
    Leikata,
    /// Like `hajota`: 117 words.
    Hajota,
    /// Like `katsoa`: 89 words.
    Katsoa,
    /// Like `sinetöidä`: 77 words.
    Sinetöidä,
    /// Like `lentää`: 72 words.
    Lentää,
    /// Like `värähdellä`: 68 words.
    Värähdellä,
    /// Like `hylätä`: 64 words.
    Hylätä,
    /// Like `parata`: 53 words.
    Parata,
    /// Like `murtaa`: 48 words.
    Murtaa,
    /// Like `tuomita`: 43 words.
    Tuomita,
    /// Like `sotia`: 41 words.
    Sotia,
    /// Like `asioida`: 40 words.
    Asioida,
    /// Like `yletä`: 40 words.
    Yletä,
    /// Like `kiertää`: 38 words.
    Kiertää,
    /// Like `hävitä`: 37 words.
    Hävitä,
    /// Like `liukua`: 34 words.
    Liukua,
    /// Like `puhaltaa`: 32 words.
    Puhaltaa,
    /// Like `pelehtiä`: 32 words.
    Pelehtiä,
    /// Like `paeta`: 32 words.
    Paeta,
    /// Like `ajaa`: 29 words.
    Ajaa,
    /// Like `kieltää`: 29 words.
    Kieltää,
    /// Like `sykkiä`: 29 words.
    Sykkiä,
    /// Like `aueta`: 29 words.
    Aueta,
    /// Like `hankkia`: 23 words.
    Hankkia,
    /// Like `haikaa`: 23 words.
    Haikaa,
    /// Like `sitoa`: 22 words.
    Sitoa,
    /// Like `ojentaa`: 21 words.
    Ojentaa,
    /// Like `rikkoa`: 21 words.
    Rikkoa,
    /// Like `isännöidä`: 18 words.
    Isännöidä,
    /// Like `rundaa`: 17 words.
    Rundaa,
    /// Like `koota`: 16 words.
    Koota,
    /// Like `taittaa`: 15 words.
    Taittaa,
    /// Like `ähkää`: 14 words.
    Ähkää,
    /// Like `särkyä`: 13 words.
    Särkyä,
    /// Like `kiivetä`: 13 words.
    Kiivetä,
    /// Like `kääntää`: 12 words.
    Kääntää,
    /// Like `merkitä`: 12 words.
    Merkitä,
    /// Like `tarpoa`: 12 words.
    Tarpoa,
    /// Like `seljetä`: 11 words.
    Seljetä,
    /// Like `hiipiä`: 10 words.
    Hiipiä,
    /// Like `laskea`: 9 words.
    Laskea,
    /// Like `nyppiä`: 8 words.
    Nyppiä,
    /// Like `luoda`: 8 words.
    Luoda,
    /// Like `antaa`: 8 words.
    Antaa,
    /// Like `edespanna`: 8 words.
    Edespanna,
    /// Like `lukea`: 8 words.
    Lukea,
    /// Like `oppia`: 8 words.
    Oppia,
    /// Like `virittää`: 7 words.
    Virittää,
    /// Like `iskeä`: 7 words.
    Iskeä,
    /// Like `syödä`: 7 words.
    Syödä,
    /// Like `kaataa`: 6 words.
    Kaataa,
    /// Like `sulkea`: 6 words.
    Sulkea,
    /// Like `mänkiä`: 6 words.
    Mänkiä,
    /// Like `ruveta`: 6 words.
    Ruveta,
    /// Like `sopia`: 5 words.
    Sopia,
    /// Like `kontia`: 5 words.
    Kontia,
    /// Like `siitä`: 4 words.
    Siitä,
    /// Like `jydätä`: 4 words.
    Jydätä,
    /// Like `alkaa`: 4 words.
    Alkaa,
    /// Like `dubata`: 4 words.
    Dubata,
    /// Like `lähteä`: 4 words.
    Lähteä,
    /// Like `kömpiä`: 4 words.
    Kömpiä,
    /// Like `edeskäydä`: 4 words.
    Edeskäydä,
    /// Like `heläjää`: 4 words.
    Heläjää,
    /// Like `tonkia`: 4 words.
    Tonkia,
    /// Like `kyetä`: 3 words.
    Kyetä,
    /// Like `häipyä`: 3 words.
    Häipyä,
    /// Like `pyytää`: 3 words.
    Pyytää,
    /// Like `tehdä`: 3 words.
    Tehdä,
    /// Like `lotota`: 3 words.
    Lotota,
    /// Like `tenttiä`: 3 words.
    Tenttiä,
    /// Like `nylkeä`: 3 words.
    Nylkeä,
    /// Like `pulputa`: 3 words.
    Pulputa,
    /// Like `pinkoa`: 3 words.
    Pinkoa,
    /// Like `halajaa`: 3 words.
    Halajaa,
    /// Like `vaa'ata`: 2 words.
    Vaaata,
    /// Like `tarvii`: 1 word.
    Tarvii,
    /// Like `tarttee`: 1 word.
    Tarttee,
    /// Like `bygee`: 1 word.
    Bygee,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 100] = [
        Conjugation::Polttaa,
        Conjugation::Purkautua,
        Conjugation::Voida,
        Conjugation::Hiihtää,
        Conjugation::Vastata,
        Conjugation::Tulla,
        Conjugation::Nostaa,
        Conjugation::Ajatella,
        Conjugation::Sammua,
        Conjugation::Jäätyä,
        Conjugation::Epäillä,
        Conjugation::Tiivistää,
        Conjugation::Käsitellä,
        Conjugation::Kipata,
        Conjugation::Kypsyä,
        Conjugation::Nousta,
        Conjugation::Kuoria,
        Conjugation::Johtaa,
        Conjugation::Päästä,
        Conjugation::Keksiä,
        Conjugation::Jyrätä,
        Conjugation::Leikata,
        Conjugation::Hajota,
        Conjugation::Katsoa,
        Conjugation::Sinetöidä,
        Conjugation::Lentää,
        Conjugation::Värähdellä,
        Conjugation::Hylätä,
        Conjugation::Parata,
        Conjugation::Murtaa,
        Conjugation::Tuomita,
        Conjugation::Sotia,
        Conjugation::Asioida,
        Conjugation::Yletä,
        Conjugation::Kiertää,
        Conjugation::Hävitä,
        Conjugation::Liukua,
        Conjugation::Puhaltaa,
        Conjugation::Pelehtiä,
        Conjugation::Paeta,
        Conjugation::Ajaa,
        Conjugation::Kieltää,
        Conjugation::Sykkiä,
        Conjugation::Aueta,
        Conjugation::Hankkia,
        Conjugation::Haikaa,
        Conjugation::Sitoa,
        Conjugation::Ojentaa,
        Conjugation::Rikkoa,
        Conjugation::Isännöidä,
        Conjugation::Rundaa,
        Conjugation::Koota,
        Conjugation::Taittaa,
        Conjugation::Ähkää,
        Conjugation::Särkyä,
        Conjugation::Kiivetä,
        Conjugation::Kääntää,
        Conjugation::Merkitä,
        Conjugation::Tarpoa,
        Conjugation::Seljetä,
        Conjugation::Hiipiä,
        Conjugation::Laskea,
        Conjugation::Nyppiä,
        Conjugation::Luoda,
        Conjugation::Antaa,
        Conjugation::Edespanna,
        Conjugation::Lukea,
        Conjugation::Oppia,
        Conjugation::Virittää,
        Conjugation::Iskeä,
        Conjugation::Syödä,
        Conjugation::Kaataa,
        Conjugation::Sulkea,
        Conjugation::Mänkiä,
        Conjugation::Ruveta,
        Conjugation::Sopia,
        Conjugation::Kontia,
        Conjugation::Siitä,
        Conjugation::Jydätä,
        Conjugation::Alkaa,
        Conjugation::Dubata,
        Conjugation::Lähteä,
        Conjugation::Kömpiä,
        Conjugation::Edeskäydä,
        Conjugation::Heläjää,
        Conjugation::Tonkia,
        Conjugation::Kyetä,
        Conjugation::Häipyä,
        Conjugation::Pyytää,
        Conjugation::Tehdä,
        Conjugation::Lotota,
        Conjugation::Tenttiä,
        Conjugation::Nylkeä,
        Conjugation::Pulputa,
        Conjugation::Pinkoa,
        Conjugation::Halajaa,
        Conjugation::Vaaata,
        Conjugation::Tarvii,
        Conjugation::Tarttee,
        Conjugation::Bygee,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 100] = [
    // Polttaa: 1,660 words (kirjoittaa, ottaa, erottaa, muuttaa, soittaa, maattaa). Like Nostaa with `ˇ` after each pattern.
    conjugation!("polttaa", 1660, "~aaˇ", like Nostaa with "ˇ";
    ),
    // Purkautua: 1,215 words (purra, ampua, muuttua, tapahtua, surra, osoittautua). Like Sammua with `ˇ` after each pattern.
    conjugation!("purkautua", 1215, "~aˇ", like Sammua with "ˇ";
    ),
    // Voida: 894 words (naida, saada, kuukkeloida, vandalisoida, imuroida, soida).
    conjugation!("voida", 894, "~da";
    stem indicative_pres_aff_1sg: "~- like voida";
    stem indicative_past_aff_3sg: "~- like voida";
    stem participle_past_pass: "~- like voida";
    stem lemma: "~- like voida";
    ),
    // Hiihtää: 853 words (hiihtää, heittää, käyttää, pitää, jättää, näyttää). Like Tiivistää with `ˇ` after each pattern.
    conjugation!("hiihtää", 853, "~ääˇ", like Tiivistää with "ˇ";
    ),
    // Vastata: 740 words (seurata, vastata, sahata, pelata, testata, googlata).
    conjugation!("vastata", 740, "~ta";
    stem indicative_pres_aff_1sg: "~- like vastata";
    stem indicative_past_aff_3sg: "~- like vastata";
    stem participle_past_pass: "~t- like vastata";
    stem lemma: "~- like vastata";
    ),
    // Tulla: 632 words (tuulla, tulla, kuulla, arvella, olla, lomailla).
    conjugation!("tulla", 632, "~la";
    stem indicative_pres_aff_1sg: "~- like olla";
    stem indicative_past_aff_3sg: "~- like olla";
    stem participle_past_pass: "~- like olla";
    stem lemma: "~- like olla";
    ),
    // Nostaa: 536 words (valmistaa, ostaa, muistaa, rakastaa, nostaa, poistaa).
    conjugation!("nostaa", 536, "~aa";
    stem indicative_pres_aff_1sg: "~- like nostaa";
    stem indicative_past_aff_3sg: "~- like nostaa";
    stem participle_past_pass: "~et- like nostaa";
    stem lemma: "~- like nostaa";
    ),
    // Ajatella: 482 words (ajatella, valehdella, kuunnella, kuvitella, suudella, homotella). Like Tulla with `ˇ` after each pattern.
    conjugation!("ajatella", 482, "~laˇ", like Tulla with "ˇ";
    ),
    // Sammua: 454 words (kiehua, istua, kutsua, kuivua, puhua, lipsua). Like Voida.
    conjugation!("sammua", 454, "~a", like Voida;
    stem indicative_pres_aff_1sg: "~- like sammua";
    stem indicative_past_aff_3sg: "~- like sammua";
    stem participle_past_pass: "~t- like nostaa";
    stem lemma: "~- like sammua";
    ),
    // Jäätyä: 423 words (jäätyä, mennä, mädäntyä, käyttäytyä, syntyä, keskittyä). Like Kypsyä with `ˇ` after each pattern.
    conjugation!("jäätyä", 423, "~äˇ", like Kypsyä with "ˇ";
    ),
    // Epäillä: 268 words (kävellä, hymyillä, niellä, viljellä, hilseillä, epäillä). Like Tulla.
    conjugation!("epäillä", 268, "~lä", like Tulla;
    stem participle_past_pass: "~- like epäillä";
    stem lemma: "~- like epäillä";
    ),
    // Tiivistää: 230 words (pyydystää, estää, pistää, elää, äänestää, yhdistää). Like Nostaa, except in 1 cell: pres_aff 3sg.
    conjugation!("tiivistää", 230, "~ää", like Nostaa;
    stem lemma: "~- like tiivistää";
    pres_aff: _, _, "~ää", _, _, _, _;
    ),
    // Käsitellä: 200 words (ihmetellä, teititellä, näytellä, vältellä, vietellä, äännellä). Like Epäillä with `ˇ` after each pattern.
    conjugation!("käsitellä", 200, "~läˇ", like Epäillä with "ˇ";
    ),
    // Kipata: 196 words (maata, ladata, tavata, matata, taata, kammata). Like Vastata with `ˇ` after each pattern.
    conjugation!("kipata", 196, "~taˇ", like Vastata with "ˇ";
    ),
    // Kypsyä: 192 words (kysyä, hyväksyä, pysyä, syöksyä, väsyä, ilmestyä). Like Sammua.
    conjugation!("kypsyä", 192, "~ä", like Sammua;
    stem lemma: "~- like kypsyä";
    ),
    // Nousta: 174 words (haista, valaista, turista, nousta, lukaista, lakaista). Like Tulla, except in 69 cells: pres_neg pass, past_neg 1sg, past_neg 1pl, past_neg 3pl, perf_aff 1sg, perf_aff 2sg, ….
    conjugation!("nousta", 174, "~ta", like Tulla;
    pres_neg: _, _, _, _, _, _, "ei ~ta";
    past_neg: "en ~sUt", _, _, "emme ~seet", _, "eivät ~seet", _;
    perf_aff: "olen ~sUt", "olet ~sUt", _, _, "olette ~seet", "ovat ~seet", _;
    perf_neg: "en ole ~sUt", _, _, "emme ole ~seet", _, "eivät ole ~seet", _;
    plup_aff: _, _, _, "olimme ~seet", _, "olivat ~seet", _;
    plup_neg: "en ollut ~sUt", _, _, "emme olleet ~seet", _, "eivät olleet ~seet", _;
    conditional_pres_aff: _, _, _, _, _, _, "~taisiin";
    conditional_pres_neg: _, _, _, _, _, _, "ei ~taisi";
    conditional_perf_aff: "olisin ~sUt", "olisit ~sUt", "olisi ~sUt", "olisimme ~seet", "olisitte ~seet", "olisivat ~seet", _;
    conditional_perf_neg: _, _, _, "emme olisi ~seet", _, "eivät olisi ~seet", _;
    imperative_aff: _, _, _, _, _, "~takOOn";
    imperative_neg: _, _, _, _, _, "älköön ~takO";
    perfect_imperative_aff: "olkoon ~sUt", "olkoot ~seet", _;
    perfect_imperative_neg: "älköön olko ~sUt", "älkööt olko ~seet", _;
    potential_pres_aff: "~sen", "~set", "~see", "~semme", "~sette", "~sevAt", "~taneen";
    potential_pres_neg: "en ~se", "et ~se", "ei ~se", _, _, _, "ei ~tane";
    potential_perf_aff: "lienen ~sUt", "lienet ~sUt", "lienee ~sUt", "lienemme ~seet", "lienette ~seet", "lienevät ~seet", _;
    potential_perf_neg: "en liene ~sUt", _, _, "emme liene ~seet", _, "eivät liene ~seet", _;
    infinitive: "~ta";
    long_infinitive: "~takseni", "~taksesi", "~taksemme", "~taksenne", "~takseen|~taksensA";
    second_infinitive: "~tessA", "~taessA";
    second_infinitive_possessive: "~tessAni", "~tessAsi", "~tessAmme", "~tessAnne", "~tessAAn|~tessAnsA";
    second_infinitive_instructive: "~ten";
    third_infinitive_passive: "~tamAn";
    participle: _, "~tavA", "~sUt", _, _, _;
    ),
    // Kuoria: 150 words (potkia, tutkia, nussia, toimia, funtsia, matkia). Like Sammua.
    conjugation!("kuoria", 150, "~a", like Sammua;
    stem indicative_pres_aff_1sg: "~- like voida";
    stem indicative_past_aff_3sg: "~- like kuoria";
    ),
    // Johtaa: 142 words (huutaa, suomentaa, ruotsintaa, parantaa, oksentaa, sataa).
    conjugation!("johtaa", 142, "~taa";
    stem indicative_pres_aff_1sg: "~d- like nostaa";
    stem indicative_past_aff_3sg: "~t- like nostaa";
    stem participle_past_pass: "~det- like nostaa";
    stem lemma: "~t- like nostaa";
    ),
    // Päästä: 135 words (syöstä, piestä, läpäistä, seistä, röyhtäistä, jyristä). Like Nousta, except in 16 cells: pres_neg pass, conditional_pres_aff pass, conditional_pres_neg pass, imperative_aff pass, imperative_neg pass, potential_pres_aff pass, ….
    conjugation!("päästä", 135, "~tä", like Nousta;
    pres_neg: _, _, _, _, _, _, "ei ~tä";
    conditional_pres_aff: _, _, _, _, _, _, "~täisiin";
    conditional_pres_neg: _, _, _, _, _, _, "ei ~täisi";
    imperative_aff: _, _, _, _, _, "~täkOOn";
    imperative_neg: _, _, _, _, _, "älköön ~täkO";
    potential_pres_aff: _, _, _, _, _, _, "~täneen";
    potential_pres_neg: _, _, _, _, _, _, "ei ~täne";
    infinitive: "~tä";
    long_infinitive: "~täkseni", "~täksesi", "~täksemme", "~täksenne", "~täkseen|~täksensA";
    second_infinitive: _, "~täessA";
    third_infinitive_passive: "~tämAn";
    participle: _, "~tävA", _, _, _, _;
    ),
    // Keksiä: 132 words (etsiä, hässiä, vieriä, sääliä, kärsiä, siistiä). Like Kuoria.
    conjugation!("keksiä", 132, "~ä", like Kuoria;
    stem lemma: "~- like kypsyä";
    ),
    // Jyrätä: 132 words (kerjätä, levätä, värjätä, herätä, löyhkätä, lämmetä). Like Vastata.
    conjugation!("jyrätä", 132, "~tä", like Vastata;
    stem participle_past_pass: "~t- like jyrätä";
    stem lemma: "~- like jyrätä";
    ),
    // Leikata: 131 words (juosta, kolkata, leikata, rokata, hakata, pakata).
    conjugation!("leikata", 131, "~~ta";
    stem indicative_pres_aff_1sg: "~k~- like vastata";
    stem indicative_past_aff_3sg: "~k~- like vastata";
    stem participle_past_pass: "~~t- like vastata";
    stem lemma: "~~- like vastata";
    ),
    // Hajota: 117 words (erota, kohota, tuhota, kirota, tajuta, juoruta). Like Vastata.
    conjugation!("hajota", 117, "~ta", like Vastata;
    stem indicative_past_aff_3sg: "~- like hajota";
    ),
    // Katsoa: 89 words (anoa, sanoa, katsoa, kertoa, toivoa, seisoa). Like Sammua.
    conjugation!("katsoa", 89, "~a", like Sammua;
    stem indicative_past_aff_3sg: "~- like katsoa";
    ),
    // Sinetöidä: 77 words (jäädä, neliöidä, viedä, ympäröidä, mitätöidä, äyskäröidä). Like Voida, except in 1 cell: pres_neg pass.
    conjugation!("sinetöidä", 77, "~dä", like Voida;
    stem lemma: "~- like viedä";
    pres_neg: _, _, _, _, _, _, "ei ~dä";
    ),
    // Lentää: 72 words (lentää, lyhentää, vetää, työntää, kylmentää, ylentää). Like Johtaa, except in 1 cell: pres_aff 3sg.
    conjugation!("lentää", 72, "~tää", like Johtaa;
    stem lemma: "~t- like tiivistää";
    pres_aff: _, _, "~tää", _, _, _, _;
    ),
    // Värähdellä: 68 words (pahoinpidellä, säädellä, räjähdellä, pidellä, riidellä, vedellä).
    conjugation!("värähdellä", 68, "~d~lä";
    stem indicative_past_aff_3sg: "~t~- like värähdellä";
    stem participle_past_pass: "~d~- like epäillä";
    stem lemma: "~d~- like epäillä";
    pres_aff: "~t~Vn", _, _, "~t~Vmme", _, _, _;
    pres_neg: _, _, _, "emme ~t~V", _, "eivät ~t~V", _;
    past_aff: "~t~in", _, _, "~t~imme", _, _, _;
    ),
    // Hylätä: 64 words (pelätä, hyökätä, pyykätä, ryöpätä, töötätä, hylätä). Like Jyrätä with `ˇ` after each pattern.
    conjugation!("hylätä", 64, "~täˇ", like Jyrätä with "ˇ";
    ),
    // Parata: 53 words (parata, aleta, oheta, nuoreta, vanheta, rumeta). Like Vastata.
    conjugation!("parata", 53, "~ta", like Vastata;
    stem indicative_pres_aff_1sg: "~n- like olla";
    stem indicative_past_aff_3sg: "~n- like parata";
    ),
    // Murtaa: 48 words (ahertaa, kumartaa, murtaa, saartaa, kaivertaa, vaikertaa). Like Johtaa, except in 2 cells: past_aff 3sg, past_aff 3pl.
    conjugation!("murtaa", 48, "~taa", like Johtaa;
    stem indicative_pres_aff_1sg: "~- like murtaa";
    stem participle_past_pass: "~ret- like nostaa";
    past_aff: _, _, "~si", _, _, "~sivAt", _;
    ),
    // Tuomita: 43 words (ansaita, tarvita, valita, lukita, hallita, palkita). Like Vastata.
    conjugation!("tuomita", 43, "~ta", like Vastata;
    stem indicative_pres_aff_1sg: "~ts- like olla";
    stem indicative_past_aff_3sg: "~ts- like parata";
    ),
    // Sotia: 41 words (kutea, purjehtia, luutia, ahnehtia, oirehtia, pohtia).
    conjugation!("sotia", 41, "~t~a";
    stem indicative_pres_aff_1sg: "~d~- like voida";
    stem indicative_past_aff_3sg: "~t~- like sotia";
    stem participle_past_pass: "~d~t- like nostaa";
    stem lemma: "~t~- like sammua";
    ),
    // Asioida: 40 words (kuutioida, tupakoida, ahkeroida, kapinoida, asioida, haravoida). Like Voida, except in 20 cells: long_infinitive 1sg, long_infinitive 2sg, long_infinitive 1pl, long_infinitive 2pl, long_infinitive 3, second_infinitive act, ….
    conjugation!("asioida", 40, "~da", like Voida;
    stem indicative_pres_aff_1sg: "~- like asioida";
    stem indicative_past_aff_3sg: "~- like asioida";
    long_infinitive: "~tAvA", "~daksemme", "~dakseni", "~daksesi", "~daksenne|~dakseen";
    second_infinitive: "~tU", "~dessA";
    second_infinitive_possessive: "~mA", "~dessAni", "~tsemA", "~dessAmme", "~dessAsi|~dessAnne";
    second_infinitive_instructive: "~dessAnsA";
    third_infinitive: _, derived, _, _, derived, _;
    third_infinitive_passive: derived;
    fifth_infinitive: _, _, derived, _, _;
    participle: _, "~tsevA", "~daksensA", "~nUt", _, _;
    ),
    // Yletä: 40 words (yletä, tyhjetä, enetä, vähetä, kylmetä, syvetä). Like Parata.
    conjugation!("yletä", 40, "~tä", like Parata;
    stem participle_past_pass: "~t- like jyrätä";
    stem lemma: "~- like jyrätä";
    ),
    // Kiertää: 38 words (piirtää, siirtää, kiertää, hiertää, hämärtää, jykertää). Like Lentää, except in 2 cells: past_aff 3sg, past_aff 3pl.
    conjugation!("kiertää", 38, "~tää", like Lentää;
    stem indicative_pres_aff_1sg: "~- like murtaa";
    stem participle_past_pass: "~ret- like nostaa";
    past_aff: _, _, "~si", _, _, "~sivAt", _;
    ),
    // Hävitä: 37 words (hävitä, yrjötä, älytä, nimetä, öljytä, hirvetä). Like Jyrätä, except in 10 cells: pres_aff 3sg, conditional_pres_aff 1sg, conditional_pres_aff 3sg, conditional_pres_aff 1pl, conditional_pres_aff 3pl, conditional_pres_neg 1sg, ….
    conjugation!("hävitä", 37, "~tä", like Jyrätä;
    pres_aff: _, _, "~AA", _, _, _, _;
    conditional_pres_aff: "~Aisin", _, "~Aisi", "~Aisimme", _, "~AisivAt", _;
    conditional_pres_neg: "en ~Aisi", "et ~Aisi", "ei ~Aisi", "emme ~Aisi", _, "eivät ~Aisi", _;
    ),
    // Liukua: 34 words (liikkua, hukkua, kirkua, raakkua, kukkua, haukkua).
    conjugation!("liukua", 34, "~k~a";
    stem indicative_pres_aff_1sg: "~~- like sammua";
    stem indicative_past_aff_3sg: "~k~- like sammua";
    stem participle_past_pass: "~~t- like nostaa";
    stem lemma: "~k~- like sammua";
    ),
    // Puhaltaa: 32 words (sukeltaa, uskaltaa, suoltaa, puoltaa, kuultaa, kimaltaa). Like Murtaa.
    conjugation!("puhaltaa", 32, "~taa", like Murtaa;
    stem indicative_pres_aff_1sg: "~- like puhaltaa";
    stem participle_past_pass: "~let- like nostaa";
    ),
    // Pelehtiä: 32 words (vyyhtiä, ehtiä, mätiä, märehtiä, kyynelehtiä, ilvehtiä). Like Sotia.
    conjugation!("pelehtiä", 32, "~t~ä", like Sotia;
    stem lemma: "~t~- like kypsyä";
    ),
    // Paeta: 32 words (paeta, vaieta, saeta, taeta, valjeta, tarjeta). Like Parata with `ˇ` after each pattern.
    conjugation!("paeta", 32, "~taˇ", like Parata with "ˇ";
    ),
    // Ajaa: 29 words (ajaa, haistaa, jatkaa, jaksaa, maistaa, nauraa). Like Nostaa, except in 4 cells: past_aff 1sg, past_aff 3sg, past_aff 1pl, past_aff 3pl.
    conjugation!("ajaa", 29, "~aa", like Nostaa;
    past_aff: "~Oin", _, "~Oi", "~Oimme", _, "~OivAt", _;
    ),
    // Kieltää: 29 words (kieltää, sisältää, edeltää, yltää, viheltää, kiiltää). Like Kiertää.
    conjugation!("kieltää", 29, "~tää", like Kiertää;
    stem indicative_pres_aff_1sg: "~- like puhaltaa";
    stem participle_past_pass: "~let- like nostaa";
    ),
    // Sykkiä: 29 words (leikkiä, sykkiä, pykiä, märkiä, pyrkiä, pyyhkiä). Like Liukua, except in 12 cells: pres_aff 3sg, past_aff 3sg, past_aff 3pl, conditional_pres_aff 1sg, conditional_pres_aff 3sg, conditional_pres_aff 1pl, ….
    conjugation!("sykkiä", 29, "~k~ä", like Liukua;
    stem indicative_pres_aff_1sg: "~~- like voida";
    stem lemma: "~k~- like kypsyä";
    pres_aff: _, _, "~k~Ä", _, _, _, _;
    past_aff: _, _, "~k~", _, _, "~k~vAt", _;
    conditional_pres_aff: "~k~sin", _, "~k~sÄ", "~k~simme", _, "~k~sivAt", _;
    conditional_pres_neg: "en ~k~sÄ", "et ~k~sÄ", "ei ~k~sÄ", "emme ~k~si", _, "eivät ~k~si", _;
    ),
    // Aueta: 29 words (kimmota, aueta, haljeta, pudota, kadota, juljeta). Like Hajota with `ˇ` after each pattern.
    conjugation!("aueta", 29, "~taˇ", like Hajota with "ˇ";
    ),
    // Hankkia: 23 words (kukkia, kakkia, sukia, noukkia, ruokkia, tukkia). Like Sykkiä.
    conjugation!("hankkia", 23, "~k~a", like Sykkiä;
    stem lemma: "~k~- like sammua";
    ),
    // Haikaa: 23 words (naksaa, napsaa, niksaa, hohkaa, tuikkaa, paukkaa).
    conjugation!("haikaa", 23, "~a";
    pres_aff: _, _, "~a", _, _, "~avAt", _;
    pres_neg: _, _, "ei ~a", _, _, "eivät ~a", _;
    conditional_pres_aff: _, _, "~isi", _, _, "~isivAt", _;
    conditional_pres_neg: _, _, "ei ~isi", _, _, "eivät ~isi", _;
    infinitive: "~a";
    ),
    // Sitoa: 22 words (kutoa, sitoa, nitoa, kiehtoa, huuhtoa, huitoa). Like Sotia.
    conjugation!("sitoa", 22, "~t~a", like Sotia;
    stem indicative_pres_aff_1sg: "~d~- like sammua";
    stem indicative_past_aff_3sg: "~t~- like katsoa";
    ),
    // Ojentaa: 21 words (laiduntaa, hienontaa, huonontaa, muuntaa, isontaa, jalontaa). Like Murtaa.
    conjugation!("ojentaa", 21, "~taa", like Murtaa;
    stem indicative_pres_aff_1sg: "~- like ojentaa";
    stem participle_past_pass: "~net- like nostaa";
    ),
    // Rikkoa: 21 words (taikoa, rikkoa, takoa, aikoa, pilkkoa, oikoa). Like Liukua.
    conjugation!("rikkoa", 21, "~k~a", like Liukua;
    stem indicative_past_aff_3sg: "~k~- like katsoa";
    ),
    // Isännöidä: 18 words (käräjöidä, käpälöidä, kipinöidä, seppelöidä, ikävöidä, isännöidä). Like Asioida, except in 7 cells: pres_neg pass, infinitive, long_infinitive 2sg, long_infinitive 1pl, long_infinitive 2pl, long_infinitive 3, ….
    conjugation!("isännöidä", 18, "~dä", like Asioida;
    pres_neg: _, _, _, _, _, _, "ei ~dä";
    infinitive: "~dä";
    long_infinitive: _, "~däksemme", "~däkseni", "~däksesi", "~däksenne|~däkseen";
    participle: _, _, "~däksensA", _, _, _;
    ),
    // Rundaa: 17 words (köraa, dallaa, stikkaa, föraa, griinaa, bamlaa). Like Haikaa, except in 8 cells: pres_aff 1sg, pres_aff 1pl, pres_neg 3sg, pres_neg 1pl, pres_neg 2pl, pres_neg 3pl, ….
    conjugation!("rundaa", 17, "~a", like Haikaa;
    stem indicative_past_aff_3sg: "~- like rundaa";
    stem participle_past_pass: "~- like rundaa";
    stem lemma: "~- like rundaa";
    pres_aff: "~an", _, _, "~tAAn|~amme", _, _, _;
    pres_neg: _, _, derived, "ei ~ta|emme ~a", "ette ~a", "ei ~a", _;
    past_aff: "~sin", _, _, "~ttiin|~simme", _, _, _;
    ),
    // Koota: 16 words (virota, seota, liota, hiota, koota, laota). Like Leikata.
    conjugation!("koota", 16, "~~ta", like Leikata;
    stem indicative_past_aff_3sg: "~k~- like hajota";
    ),
    // Taittaa: 15 words (auttaa, tappaa, laittaa, saattaa, kattaa, maittaa). Like Ajaa with `ˇ` after each pattern.
    conjugation!("taittaa", 15, "~aaˇ", like Ajaa with "ˇ";
    ),
    // Ähkää: 14 words (ähkää, jyskää, räikää, helkkää, helskää, läpsää). Like Haikaa, except in 5 cells: pres_aff 3sg, pres_aff 3pl, pres_neg 3sg, pres_neg 3pl, infinitive.
    conjugation!("ähkää", 14, "~ä", like Haikaa;
    pres_aff: _, _, "~ä", _, _, "~ävAt", _;
    pres_neg: _, _, "ei ~ä", _, _, "eivät ~ä", _;
    infinitive: "~ä";
    ),
    // Särkyä: 13 words (näkyä, säikkyä, rääkyä, särkyä, välkkyä, mäikyä). Like Liukua.
    conjugation!("särkyä", 13, "~k~ä", like Liukua;
    stem lemma: "~k~- like kypsyä";
    ),
    // Kiivetä: 13 words (kiivetä, iljetä, kerjetä, ängetä, herjetä, pietä). Like Hävitä with `ˇ` after each pattern.
    conjugation!("kiivetä", 13, "~täˇ", like Hävitä with "ˇ";
    ),
    // Kääntää: 12 words (kääntää, ääntää, vääntää, venäjäntää, iirintää, filmintää). Like Kiertää.
    conjugation!("kääntää", 12, "~tää", like Kiertää;
    stem indicative_pres_aff_1sg: "~- like ojentaa";
    stem participle_past_pass: "~net- like nostaa";
    ),
    // Merkitä: 12 words (merkitä, hillitä, lääkitä, sinkitä, tilkitä, villitä). Like Tuomita, except in 35 cells: past_neg 1sg, perf_aff 1sg, perf_aff 2sg, perf_neg 1sg, plup_neg 1sg, conditional_perf_aff 1sg, ….
    conjugation!("merkitä", 12, "~tä", like Tuomita;
    stem indicative_past_aff_3sg: "~ts- like merkitä";
    stem participle_past_pass: "~t- like merkitä";
    past_neg: "en ~nnyt", _, _, _, _, _, _;
    perf_aff: "olen ~nnyt", "olet ~nnyt", _, _, _, _, _;
    perf_neg: "en ole ~nnyt", _, _, _, _, _, _;
    plup_neg: "en ollut ~nnyt", _, _, _, _, _, _;
    conditional_perf_aff: "olisin ~nnyt", "olisit ~nnyt", "olisi ~nnyt", _, _, _, _;
    imperative_aff: _, "~tköOn", "~tkäAmme", "~tkäA", _, _;
    imperative_neg: _, "älköön ~tkö", "älkäämme ~tkö", "älkää ~tkö", "älkööt ~tkö", _;
    perfect_imperative_aff: "olkoon ~nnyt", _, _;
    perfect_imperative_neg: "älköön olko ~nnyt", _, _;
    potential_pres_aff: _, _, _, _, _, "~nnevät", _;
    potential_perf_aff: "lienen ~nnyt", "lienet ~nnyt", "lienee ~nnyt", _, _, _, _;
    potential_perf_neg: "en liene ~nnyt", _, _, _, _, _, _;
    infinitive: "~tä";
    long_infinitive: "~täkseni", "~täksesi", "~täksemme", "~täksenne", "~täkseen|~täksensA";
    second_infinitive: "~tessä", _;
    second_infinitive_possessive: "~tessäni", "~tessäsi", "~tessämme", "~tessänne", "~tessäAn|~tessänsA";
    participle: _, _, "~nnyt", _, _, _;
    ),
    // Tarpoa: 12 words (leipoa, saapua, uupua, arpoa, silpoa, virpoa).
    conjugation!("tarpoa", 12, "~p~a";
    stem indicative_pres_aff_1sg: "~v~- like sammua";
    stem indicative_past_aff_3sg: "~p~- like katsoa";
    stem participle_past_pass: "~v~t- like nostaa";
    stem lemma: "~p~- like sammua";
    ),
    // Seljetä: 11 words (jyrketä, lietä, seljetä, pidetä, herketä, jäyketä). Like Yletä with `ˇ` after each pattern.
    conjugation!("seljetä", 11, "~täˇ", like Yletä with "ˇ";
    ),
    // Hiipiä: 10 words (kylpeä, hiipiä, kyrpiä, repiä, rypeä, silpiä). Like Tarpoa, except in 12 cells: pres_aff 3sg, past_aff 3sg, past_aff 3pl, conditional_pres_aff 1sg, conditional_pres_aff 3sg, conditional_pres_aff 1pl, ….
    conjugation!("hiipiä", 10, "~p~ä", like Tarpoa;
    stem indicative_pres_aff_1sg: "~v~- like voida";
    stem lemma: "~p~- like kypsyä";
    pres_aff: _, _, "~p~Ä", _, _, _, _;
    past_aff: _, _, "~p~", _, _, "~p~vAt", _;
    conditional_pres_aff: "~p~sin", _, "~p~sÄ", "~p~simme", _, "~p~sivAt", _;
    conditional_pres_neg: "en ~p~sÄ", "et ~p~sÄ", "ei ~p~sÄ", "emme ~p~si", _, "eivät ~p~si", _;
    ),
    // Laskea: 9 words (koskea, laskea, asea, sotkea, suitsea, puskea).
    conjugation!("laskea", 9, "~ea";
    stem indicative_pres_aff_1sg: "~- like olla";
    stem indicative_past_aff_3sg: "~- like olla";
    stem participle_past_pass: "~et- like nostaa";
    stem lemma: "~- like laskea";
    ),
    // Nyppiä: 8 words (nyppiä, hyppiä, hörppiä, jelppiä, tärppiä, lääppiä). Like Hiipiä.
    conjugation!("nyppiä", 8, "~p~ä", like Hiipiä;
    stem indicative_pres_aff_1sg: "~~- like voida";
    stem participle_past_pass: "~~t- like nostaa";
    ),
    // Luoda: 8 words (juoda, tuoda, luoda, suoda, ilmituoda, julkituoda).
    conjugation!("luoda", 8, "~u~da";
    stem participle_past_pass: "~u~- like luoda";
    stem lemma: "~u~- like luoda";
    pres_aff: "~u~n", _, "~u~", "~u~mme", _, "~u~vat", _;
    pres_neg: _, _, _, "emme ~u~", _, "eivät ~u~", _;
    past_aff: "~~in", _, "~~i", "~~imme", _, "~~ivAt", _;
    conditional_pres_aff: "~~isin", _, "~~isi", "~~isimme", _, "~~isivAt", _;
    conditional_pres_neg: "en ~~isi", "et ~~isi", "ei ~~isi", "emme ~~isi", _, "eivät ~~isi", _;
    third_infinitive: "~u~massa", "~u~masta", "~u~maan", "~u~malla", "~u~matta", "~u~man";
    fourth_infinitive: "~u~minen";
    fifth_infinitive: "~u~maisillani", "~u~maisillasi", "~u~maisillamme", "~u~maisillanne", "~u~maisillaan|~u~maisillansa";
    participle: "~u~va", _, _, _, "~u~ma", "~u~maton";
    ),
    // Antaa: 8 words (antaa, kantaa, ilmiantaa, ylenantaa, edesantaa, päällekantaa). Like Ojentaa, except in 4 cells: past_aff 1sg, past_aff 3sg, past_aff 1pl, past_aff 3pl.
    conjugation!("antaa", 8, "~taa", like Ojentaa;
    past_aff: "~noin", _, "~toi", "~noimme", _, "~toivat", _;
    ),
    // Edespanna: 8 words (panna, kokoonpanna, maksuunpanna, muistiinpanna, toimeenpanna, edespanna). Like Voida, except in 14 cells: pres_neg pass, infinitive, long_infinitive 1sg, long_infinitive 2sg, long_infinitive 1pl, long_infinitive 2pl, ….
    conjugation!("edespanna", 8, "~na", like Voida;
    stem indicative_pres_aff_1sg: "~- like olla";
    stem indicative_past_aff_3sg: "~- like olla";
    pres_neg: _, _, _, _, _, _, "ei ~na";
    infinitive: "~na";
    long_infinitive: "~nakseni", "~naksesi", "~naksemme", "~naksenne", "~nakseen|~naksensA";
    second_infinitive: "~nessA", _;
    second_infinitive_possessive: "~nessAni", "~nessAsi", "~nessAmme", "~nessAnne", "~nessAAn|~nessAnsA";
    second_infinitive_instructive: "~nen";
    ),
    // Lukea: 8 words (lukea, kokea, tukea, pukea, hokea, hakea).
    conjugation!("lukea", 8, "~kea";
    stem indicative_pres_aff_1sg: "~- like olla";
    stem indicative_past_aff_3sg: "~k- like parata";
    stem participle_past_pass: "~et- like nostaa";
    stem lemma: "~k- like laskea";
    ),
    // Oppia: 8 words (oppia, tuuppia, pomppia, kalppia, jurppia, raappia). Like Nyppiä.
    conjugation!("oppia", 8, "~p~a", like Nyppiä;
    stem lemma: "~p~- like sammua";
    ),
    // Virittää: 7 words (pikaviestittää, postimerkittää, hajakeskittää, kantaesittää, jatkokehittää, alleheittää). Like Lentää.
    conjugation!("virittää", 7, "~tää", like Lentää;
    stem indicative_pres_aff_1sg: "~- like nostaa";
    stem participle_past_pass: "~et- like nostaa";
    ),
    // Iskeä: 7 words (käskeä, itkeä, imeä, kätkeä, kytkeä, iskeä). Like Laskea.
    conjugation!("iskeä", 7, "~eä", like Laskea;
    stem lemma: "~- like iskeä";
    ),
    // Syödä: 7 words (syödä, myydä, laiminlyödä, myödä, loppuunmyydä, ylensyödä).
    conjugation!("syödä", 7, "~y~dä";
    stem participle_past_pass: "~y~- like syödä";
    stem lemma: "~y~- like syödä";
    pres_aff: "~y~n", _, "~y~", "~y~mme", _, "~y~vät", _;
    pres_neg: _, _, _, "emme ~y~", _, "eivät ~y~", _;
    past_aff: "~~in", _, "~~i", "~~imme", _, "~~ivAt", _;
    conditional_pres_aff: "~~isin", _, "~~isi", "~~isimme", _, "~~isivAt", _;
    conditional_pres_neg: "en ~~isi", "et ~~isi", "ei ~~isi", "emme ~~isi", _, "eivät ~~isi", _;
    third_infinitive: "~y~mässä", "~y~mästä", "~y~mään", "~y~mällä", "~y~mättä", "~y~män";
    fourth_infinitive: "~y~minen";
    fifth_infinitive: "~y~mäisilläni", "~y~mäisilläsi", "~y~mäisillämme", "~y~mäisillänne", "~y~mäisillään|~y~mäisillänsä";
    participle: "~y~vä", _, _, _, "~y~mä", "~y~mätön";
    ),
    // Kaataa: 6 words (mahtaa, ahtaa, vaihtaa, kaihtaa, paahtaa, turboahtaa). Like Johtaa, except in 4 cells: past_aff 1sg, past_aff 3sg, past_aff 1pl, past_aff 3pl.
    conjugation!("kaataa", 6, "~taa", like Johtaa;
    past_aff: "~doin", _, "~toi", "~doimme", _, "~toivat", _;
    ),
    // Sulkea: 6 words (sulkea, kulkea, polkea, oikosulkea, poissulkea, alaspolkea). Like Lukea.
    conjugation!("sulkea", 6, "~kea", like Lukea;
    stem indicative_pres_aff_1sg: "~j- like olla";
    stem participle_past_pass: "~jet- like nostaa";
    ),
    // Mänkiä: 6 words (mönkiä, tinkiä, henkiä, änkeä, hönkiä, mänkiä). Like Sykkiä.
    conjugation!("mänkiä", 6, "~k~ä", like Sykkiä;
    stem indicative_pres_aff_1sg: "~g~- like voida";
    stem participle_past_pass: "~g~t- like nostaa";
    ),
    // Ruveta: 6 words (luvata, huovata, ruveta, turvota, hervota, korveta).
    conjugation!("ruveta", 6, "~v~ta";
    stem indicative_pres_aff_1sg: "~p~- like vastata";
    stem indicative_past_aff_3sg: "~p~- like ruveta";
    stem participle_past_pass: "~v~t- like vastata";
    stem lemma: "~v~- like vastata";
    ),
    // Sopia: 5 words (sopia, raapia, kaapia, kuopia, ruopia). Like Hiipiä.
    conjugation!("sopia", 5, "~p~a", like Hiipiä;
    stem lemma: "~p~- like sammua";
    ),
    // Kontia: 5 words (tuntea, suuntia, sontia, kontia, runtoa). Like Sotia.
    conjugation!("kontia", 5, "~t~a", like Sotia;
    stem indicative_pres_aff_1sg: "~n~- like voida";
    stem participle_past_pass: "~n~t- like nostaa";
    ),
    // Siitä: 4 words (siitä, keritä, selitä, kehitä). Like Leikata, except in 10 cells: pres_aff 3sg, conditional_pres_aff 1sg, conditional_pres_aff 3sg, conditional_pres_aff 1pl, conditional_pres_aff 3pl, conditional_pres_neg 1sg, ….
    conjugation!("siitä", 4, "~~tä", like Leikata;
    stem participle_past_pass: "~~t- like jyrätä";
    stem lemma: "~~- like jyrätä";
    pres_aff: _, _, "~k~AA", _, _, _, _;
    conditional_pres_aff: "~k~Aisin", _, "~k~Aisi", "~k~Aisimme", _, "~k~AisivAt", _;
    conditional_pres_neg: "en ~k~Aisi", "et ~k~Aisi", "ei ~k~Aisi", "emme ~k~Aisi", _, "eivät ~k~Aisi", _;
    ),
    // Jydätä: 4 words (jydätä, pöydätä, myödätä, töydätä).
    conjugation!("jydätä", 4, "~d~tä";
    stem indicative_pres_aff_1sg: "~t~- like vastata";
    stem indicative_past_aff_3sg: "~t~- like vastata";
    stem participle_past_pass: "~d~t- like jyrätä";
    stem lemma: "~d~- like jyrätä";
    ),
    // Alkaa: 4 words (alkaa, jakaa, purkaa, virkkaa).
    conjugation!("alkaa", 4, "~kaa";
    stem indicative_past_aff_3sg: "~k- like purkaa";
    stem participle_past_pass: "~et- like nostaa";
    stem lemma: "~k- like purkaa";
    pres_aff: "~an", _, _, "~amme", _, _, _;
    pres_neg: _, _, _, "emme ~a", _, "eivät ~a", _;
    past_aff: "~oin", _, _, "~oimme", _, _, _;
    ),
    // Dubata: 4 words (lobata, dubata, mobata, jobata). Like Leikata.
    conjugation!("dubata", 4, "~~ta", like Leikata;
    stem indicative_pres_aff_1sg: "~b~- like dubata";
    stem indicative_past_aff_3sg: "~b~- like dubata";
    ),
    // Lähteä: 4 words (lähteä, kyteä, päteä, syteä).
    conjugation!("lähteä", 4, "~teä";
    stem indicative_pres_aff_1sg: "~d- like olla";
    stem indicative_past_aff_3sg: "~t- like parata";
    stem participle_past_pass: "~det- like nostaa";
    stem lemma: "~t- like iskeä";
    ),
    // Kömpiä: 4 words (lempiä, rämpiä, kömpiä, tympiä). Like Hiipiä.
    conjugation!("kömpiä", 4, "~p~ä", like Hiipiä;
    stem indicative_pres_aff_1sg: "~m~- like voida";
    stem participle_past_pass: "~m~t- like nostaa";
    ),
    // Edeskäydä: 4 words (läpikäydä, ylitsekäydä, edeskäydä, uloskäydä).
    conjugation!("edeskäydä", 4, "~ydä";
    stem indicative_past_aff_3sg: "~- like edeskäydä";
    stem participle_past_pass: "~- like edeskäydä";
    stem lemma: "~- like edeskäydä";
    pres_aff: "~Un", _, _, "~Umme", _, _, _;
    pres_neg: _, _, _, "emme ~U", _, "eivät ~U", _;
    past_aff: "~vin", _, _, "~vimme", _, _, _;
    ),
    // Heläjää: 4 words (heläjää, täräjää, väräjää, pöläjää). Like Vastata, except in 78 cells: pres_aff 1sg, pres_aff 3sg, pres_aff 1pl, pres_aff 3pl, pres_neg 1pl, pres_neg 3pl, ….
    conjugation!("heläjää", 4, "~jää", like Vastata;
    pres_aff: derived, _, derived, derived, _, derived, _;
    pres_neg: _, _, _, derived, _, derived, derived;
    past_aff: derived, _, derived, derived, _, derived, derived;
    past_neg: derived, _, _, derived, _, derived, derived;
    perf_aff: derived, derived, _, _, derived, derived, _;
    perf_neg: derived, _, _, derived, _, derived, derived;
    plup_aff: _, _, _, derived, _, derived, _;
    plup_neg: derived, _, _, derived, _, derived, derived;
    conditional_pres_aff: "~jAisin", _, "~jAisi", "~jAisimme", _, "~jAisivAt", "~jAttAisiin";
    conditional_pres_neg: "en ~jAisi", "et ~jAisi", "ei ~jAisi", "emme ~jAisi", _, "eivät ~jAisi", _;
    imperative_aff: "~jA", _, _, _, _, _;
    imperative_neg: "älä ~jA", _, _, _, _, _;
    potential_pres_neg: _, _, _, "emme ~nne", "ette ~nne", "eivät ~nne", _;
    infinitive: "~jää";
    long_infinitive: "~ttAvA", "~nnUt", "~tAkseen", "~ttU", "~tessA|~ttAessA";
    second_infinitive: derived, "~jAmAtOn";
    second_infinitive_possessive: derived, derived, "~jAmAstA", "~jAmAAn", "~jAmAllA";
    second_infinitive_instructive: "~jAmAttA";
    third_infinitive: "~jAmAn", "~jAminen", derived, derived, derived, derived;
    third_infinitive_passive: derived;
    fourth_infinitive: derived;
    fifth_infinitive: derived, derived, derived, derived, derived;
    participle: "~tA", "~jAvA", "~jAmA", "~ten", "~jAmAssA", derived;
    ),
    // Tonkia: 4 words (onkia, tunkea, tonkia, sonkia). Like Mänkiä.
    conjugation!("tonkia", 4, "~k~a", like Mänkiä;
    stem lemma: "~k~- like sammua";
    ),
    // Kyetä: 3 words (kyetä, käetä, märätä). Like Siitä.
    conjugation!("kyetä", 3, "~~tä", like Siitä;
    stem indicative_pres_aff_1sg: "~k~n- like olla";
    stem indicative_past_aff_3sg: "~k~n- like parata";
    ),
    // Häipyä: 3 words (syöpyä, yöpyä, elpyä). Like Tarpoa.
    conjugation!("häipyä", 3, "~p~ä", like Tarpoa;
    stem indicative_past_aff_3sg: "~p~- like sammua";
    stem lemma: "~p~- like kypsyä";
    ),
    // Pyytää: 3 words (pyytää, löytää, tietää). Like Lentää, except in 4 cells: past_aff 1sg, past_aff 3sg, past_aff 1pl, past_aff 3pl.
    conjugation!("pyytää", 3, "~tää", like Lentää;
    past_aff: "~sin", _, "~si", "~simme", _, "~sivAt", _;
    ),
    // Tehdä: 3 words (nähdä, tehdä, ulostehdä).
    conjugation!("tehdä", 3, "~hdä";
    stem indicative_pres_aff_1sg: "~- like olla";
    stem indicative_past_aff_3sg: "~k- like merkitä";
    stem participle_past_pass: "~h- like tehdä";
    stem lemma: "~h- like tehdä";
    ),
    // Lotota: 3 words (lotota, netota, peitota).
    conjugation!("lotota", 3, "~ota";
    stem indicative_pres_aff_1sg: "~to- like dubata";
    stem indicative_past_aff_3sg: "~to- like lotota";
    stem participle_past_pass: "~- like lotota";
    stem lemma: "~- like lotota";
    ),
    // Tenttiä: 3 words (miettiä, tenttiä, ettiä). Like Pelehtiä.
    conjugation!("tenttiä", 3, "~t~ä", like Pelehtiä;
    stem indicative_pres_aff_1sg: "~~- like voida";
    stem participle_past_pass: "~~t- like nostaa";
    ),
    // Nylkeä: 3 words (sylkeä, särkeä, nylkeä). Like Sulkea.
    conjugation!("nylkeä", 3, "~keä", like Sulkea;
    stem lemma: "~k- like iskeä";
    ),
    // Pulputa: 3 words (pulputa, lipota, silputa). Like Leikata.
    conjugation!("pulputa", 3, "~~ta", like Leikata;
    stem indicative_pres_aff_1sg: "~p~- like vastata";
    stem indicative_past_aff_3sg: "~p~- like pulputa";
    ),
    // Pinkoa: 3 words (penkoa, pinkoa, rankoa). Like Tonkia.
    conjugation!("pinkoa", 3, "~k~a", like Tonkia;
    stem indicative_pres_aff_1sg: "~g~- like sammua";
    stem indicative_past_aff_3sg: "~k~- like katsoa";
    ),
    // Halajaa: 3 words (kumajaa, halajaa, vipajaa). Like Heläjää, except in 1 cell: infinitive.
    conjugation!("halajaa", 3, "~jaa", like Heläjää;
    infinitive: "~jaa";
    ),
    // Vaaata: 2 words (vaa'ata, laa'ata).
    conjugation!("vaa'ata", 2, "~'~ta";
    stem indicative_pres_aff_1sg: "~k~- like vastata";
    stem indicative_past_aff_3sg: "~k~- like vastata";
    infinitive: "~'~ta";
    ),
    // Tarvii: 1 word (tarvii). Like Haikaa, except in 11 cells: pres_aff 1sg, pres_aff 1pl, pres_neg 1sg, pres_neg 2sg, pres_neg 3sg, pres_neg 1pl, ….
    conjugation!("tarvii", 1, "~i", like Haikaa;
    stem indicative_past_aff_3sg: "~- like tarvii";
    pres_aff: "~in", _, _, "~imme", _, _, _;
    pres_neg: "en ~i|~", "et ~i|~", "ei ~i|~", "emme ~i|~", "ette ~i|~", "eivät ~i|~", _;
    imperative_aff: "~i|~", _, _, _, _, _;
    imperative_neg: "älä ~i|~", _, _, _, _, _;
    infinitive: "~i";
    ),
    // Tarttee: 1 word (tarttee). Like Haikaa, except in 28 cells: pres_aff 3sg, pres_aff 3pl, pres_neg 3sg, pres_neg pass, past_aff 3sg, past_aff 3pl, ….
    conjugation!("tarttee", 1, "~ee", like Haikaa;
    stem indicative_pres_aff_1sg: "~- like olla";
    pres_aff: _, _, "~ee", _, _, "~evAt", _;
    pres_neg: _, _, derived, _, _, _, "ei ~etA";
    past_aff: _, _, "~i", _, _, "~ivAt", "~ettiin";
    past_neg: "en ~enUt", _, _, _, _, _, _;
    perf_aff: "olen ~enUt", "olet ~enUt", _, _, _, _, _;
    perf_neg: "en ole ~enUt", _, _, _, _, _, _;
    plup_neg: "en ollut ~enUt", _, _, _, _, _, _;
    conditional_pres_aff: "~isin", _, _, "~isimme", _, _, _;
    conditional_pres_neg: "en ~isi", "et ~isi", _, "emme ~isi", _, _, _;
    conditional_perf_aff: "olisin ~enUt", "olisit ~enUt", "olisi ~enUt", _, _, _, _;
    perfect_imperative_aff: "olkoon ~enUt", _, _;
    perfect_imperative_neg: "älköön olko ~enUt", _, _;
    potential_perf_aff: "lienen ~enUt", "lienet ~enUt", "lienee ~enUt", _, _, _, _;
    potential_perf_neg: "en liene ~enUt", _, _, _, _, _, _;
    infinitive: "~ee";
    long_infinitive: _, _, "~enut", _, _;
    ),
    // Bygee: 1 word (bygee). Like Haikaa, except in 16 cells: pres_aff 1sg, pres_aff 3sg, pres_aff 3pl, pres_neg 3sg, pres_neg 3pl, past_aff 1sg, ….
    conjugation!("bygee", 1, "~e", like Haikaa;
    pres_aff: "~en", _, "~e", _, _, derived, _;
    pres_neg: _, _, derived, _, _, derived, _;
    past_aff: "~sin", _, "~s", _, _, _, _;
    past_neg: "en ~nnU", _, _, _, _, _, _;
    conditional_pres_aff: "~isin", _, "~is", _, _, derived, _;
    conditional_pres_neg: "en ~is", "et ~is", "ei ~is", _, _, derived, _;
    infinitive: "~e";
    ),
];
