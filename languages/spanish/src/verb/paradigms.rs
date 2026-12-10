//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ar`, `pasar`: the stem and `ar`). A stem in two pieces (`~a~arse`, `incautarse`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a conjugation whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~arˇ`: `sonar`).

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem verb_pres_1_sg: \"~- like pasar\"`: the slot's cells are `pasar`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the conjugation's it is
/// like, or, in a conjugation like no other, derived):
/// `pres_1` (sg, pl)
/// `pres_2` (sg, pl)
/// `pres_3` (sg, pl)
/// `impf_1` (sg, pl)
/// `impf_2` (sg, pl)
/// `impf_3` (sg, pl)
/// `pret_1` (sg, pl)
/// `pret_2` (sg, pl)
/// `pret_3` (sg, pl)
/// `fut_1` (sg, pl)
/// `fut_2` (sg, pl)
/// `fut_3` (sg, pl)
/// `cond_1` (sg, pl)
/// `cond_2` (sg, pl)
/// `cond_3` (sg, pl)
/// `subj_1` (sg, pl)
/// `subj_2` (sg, pl)
/// `subj_3` (sg, pl)
/// `subj_impf_1` (sg, pl)
/// `subj_impf_2` (sg, pl)
/// `subj_impf_3` (sg, pl)
/// `subj_impf_se_1` (sg, pl)
/// `subj_impf_se_2` (sg, pl)
/// `subj_impf_se_3` (sg, pl)
/// `subj_fut_1` (sg, pl)
/// `subj_fut_2` (sg, pl)
/// `subj_fut_3` (sg, pl)
/// `vos` (ind, subj, imp)
/// `imperative` (tu, usted, nosotros, vosotros, ustedes)
/// `negative_imperative` (tu, usted, nosotros, vosotros, ustedes)
/// `infinitive`
/// `gerund`
/// `participle_m` (sg, pl)
/// `participle_f` (sg, pl)
macro_rules! conjugation {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem verb_pres_1_sg: $s0:tt;)?
     $(stem lemma: $s1:tt;)?
     $(stem verb_pret_1_sg: $s2:tt;)?
     $(stem verb_subj_1_pl: $s3:tt;)?
     $(stem gerund: $s4:tt;)?
     $(stem participle: $s5:tt;)?
     $(pres_1: $c0:tt, $c1:tt;)?
     $(pres_2: $c2:tt, $c3:tt;)?
     $(pres_3: $c4:tt, $c5:tt;)?
     $(impf_1: $c6:tt, $c7:tt;)?
     $(impf_2: $c8:tt, $c9:tt;)?
     $(impf_3: $c10:tt, $c11:tt;)?
     $(pret_1: $c12:tt, $c13:tt;)?
     $(pret_2: $c14:tt, $c15:tt;)?
     $(pret_3: $c16:tt, $c17:tt;)?
     $(fut_1: $c18:tt, $c19:tt;)?
     $(fut_2: $c20:tt, $c21:tt;)?
     $(fut_3: $c22:tt, $c23:tt;)?
     $(cond_1: $c24:tt, $c25:tt;)?
     $(cond_2: $c26:tt, $c27:tt;)?
     $(cond_3: $c28:tt, $c29:tt;)?
     $(subj_1: $c30:tt, $c31:tt;)?
     $(subj_2: $c32:tt, $c33:tt;)?
     $(subj_3: $c34:tt, $c35:tt;)?
     $(subj_impf_1: $c36:tt, $c37:tt;)?
     $(subj_impf_2: $c38:tt, $c39:tt;)?
     $(subj_impf_3: $c40:tt, $c41:tt;)?
     $(subj_impf_se_1: $c42:tt, $c43:tt;)?
     $(subj_impf_se_2: $c44:tt, $c45:tt;)?
     $(subj_impf_se_3: $c46:tt, $c47:tt;)?
     $(subj_fut_1: $c48:tt, $c49:tt;)?
     $(subj_fut_2: $c50:tt, $c51:tt;)?
     $(subj_fut_3: $c52:tt, $c53:tt;)?
     $(vos: $c54:tt, $c55:tt, $c56:tt;)?
     $(imperative: $c57:tt, $c58:tt, $c59:tt, $c60:tt, $c61:tt;)?
     $(negative_imperative: $c62:tt, $c63:tt, $c64:tt, $c65:tt, $c66:tt;)?
     $(infinitive: $c67:tt;)?
     $(gerund: $c68:tt;)?
     $(participle_m: $c69:tt, $c70:tt;)?
     $(participle_f: $c71:tt, $c72:tt;)?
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
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
                $(flexion::cell!($s2),)? "\t",
                $(flexion::cell!($s3),)? "\t",
                $(flexion::cell!($s4),)? "\t",
                $(flexion::cell!($s5),)? "\t",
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

/// What a conjugation adds after each pattern of the one it is like (`with "", "se" after "enr"`: ``, or `se`
/// where that pattern ends in `e`, `n`, `r`).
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
    /// Like `pasar`: 9,266 words.
    Pasar,
    /// Like `realizar`: 1,137 words.
    Realizar,
    /// Like `incautarse`: 691 words.
    Incautarse,
    /// Like `acomodarse`: 553 words.
    Acomodarse,
    /// Like `quejarse`: 543 words.
    Quejarse,
    /// Like `rilarse`: 526 words.
    Rilarse,
    /// Like `atipujarse`: 377 words.
    Atipujarse,
    /// Like `regodearse`: 342 words.
    Regodearse,
    /// Like `conocer`: 316 words.
    Conocer,
    /// Like `curtir`: 314 words.
    Curtir,
    /// Like `sacar`: 235 words.
    Sacar,
    /// Like `fosilizarse`: 235 words.
    Fosilizarse,
    /// Like `autoabastecerse`: 167 words.
    Autoabastecerse,
    /// Like `meter`: 141 words.
    Meter,
    /// Like `osificarse`: 129 words.
    Osificarse,
    /// Like `recalentar`: 124 words.
    Recalentar,
    /// Like `agacharse`: 109 words.
    Agacharse,
    /// Like `desviar`: 101 words.
    Desviar,
    /// Like `instruir`: 93 words.
    Instruir,
    /// Like `sonar`: 64 words.
    Sonar,
    /// Like `atravesarse`: 63 words.
    Atravesarse,
    /// Like `injerir`: 55 words.
    Injerir,
    /// Like `situar`: 55 words.
    Situar,
    /// Like `musirse`: 54 words.
    Musirse,
    /// Like `desencontrarse`: 49 words.
    Desencontrarse,
    /// Like `volar`: 47 words.
    Volar,
    /// Like `dirigir`: 45 words.
    Dirigir,
    /// Like `resfriarse`: 38 words.
    Resfriarse,
    /// Like `suponer`: 31 words.
    Suponer,
    /// Like `rendir`: 31 words.
    Rendir,
    /// Like `desvivirse`: 30 words.
    Desvivirse,
    /// Like `descocarse`: 29 words.
    Descocarse,
    /// Like `embazarse`: 26 words.
    Embazarse,
    /// Like `destoserse`: 26 words.
    Destoserse,
    /// Like `situarse`: 25 words.
    Situarse,
    /// Like `desosegar`: 24 words.
    Desosegar,
    /// Like `reducir`: 22 words.
    Reducir,
    /// Like `recoger`: 22 words.
    Recoger,
    /// Like `adscribir`: 22 words.
    Adscribir,
    /// Like `entremeterse`: 21 words.
    Entremeterse,
    /// Like `convenir`: 21 words.
    Convenir,
    /// Like `meliar`: 21 words.
    Meliar,
    /// Like `enderezarse`: 21 words.
    Enderezarse,
    /// Like `sacarse`: 20 words.
    Sacarse,
    /// Like `aunar`: 19 words.
    Aunar,
    /// Like `descomponerse`: 19 words.
    Descomponerse,
    /// Like `inmiscuirse`: 19 words.
    Inmiscuirse,
    /// Like `abatirse`: 19 words.
    Abatirse,
    /// Like `calzarse`: 18 words.
    Calzarse,
    /// Like `resentirse`: 18 words.
    Resentirse,
    /// Like `fruncir`: 17 words.
    Fruncir,
    /// Like `desentenderse`: 17 words.
    Desentenderse,
    /// Like `chuzarse`: 17 words.
    Chuzarse,
    /// Like `ahijar`: 17 words.
    Ahijar,
    /// Like `creer`: 15 words.
    Creer,
    /// Like `entecarse`: 15 words.
    Entecarse,
    /// Like `traer`: 14 words.
    Traer,
    /// Like `aborrascarse`: 13 words.
    Aborrascarse,
    /// Like `revolver`: 13 words.
    Revolver,
    /// Like `vencer`: 13 words.
    Vencer,
    /// Like `ceñir`: 13 words.
    Ceñir,
    /// Like `rozarse`: 13 words.
    Rozarse,
    /// Like `mantener`: 12 words.
    Mantener,
    /// Like `enraizar`: 12 words.
    Enraizar,
    /// Like `ahilarse`: 12 words.
    Ahilarse,
    /// Like `armarse`: 12 words.
    Armarse,
    /// Like `moler`: 11 words.
    Moler,
    /// Like `apanucarse`: 11 words.
    Apanucarse,
    /// Like `hacer`: 11 words.
    Hacer,
    /// Like `descabullirse`: 10 words.
    Descabullirse,
    /// Like `lucir`: 10 words.
    Lucir,
    /// Like `enfoscarse`: 9 words.
    Enfoscarse,
    /// Like `suscribirse`: 9 words.
    Suscribirse,
    /// Like `refreír`: 9 words.
    Refreír,
    /// Like `enamoriscarse`: 8 words.
    Enamoriscarse,
    /// Like `apuñuscarse`: 8 words.
    Apuñuscarse,
    /// Like `abrir`: 8 words.
    Abrir,
    /// Like `reducirse`: 8 words.
    Reducirse,
    /// Like `desmedirse`: 8 words.
    Desmedirse,
    /// Like `volverse`: 8 words.
    Volverse,
    /// Like `detenerse`: 8 words.
    Detenerse,
    /// Like `retraerse`: 8 words.
    Retraerse,
    /// Like `creerse`: 8 words.
    Creerse,
    /// Like `deshacerse`: 8 words.
    Deshacerse,
    /// Like `guiar`: 7 words.
    Guiar,
    /// Like `regir`: 7 words.
    Regir,
    /// Like `trocar`: 7 words.
    Trocar,
    /// Like `prever`: 7 words.
    Prever,
    /// Like `tañer`: 7 words.
    Tañer,
    /// Like `ahumarse`: 7 words.
    Ahumarse,
    /// Like `aterirse`: 7 words.
    Aterirse,
    /// Like `mover`: 7 words.
    Mover,
    /// Like `seguir`: 6 words.
    Seguir,
    /// Like `agorar`: 6 words.
    Agorar,
    /// Like `venirse`: 6 words.
    Venirse,
    /// Like `recogerse`: 6 words.
    Recogerse,
    /// Like `relamerse`: 6 words.
    Relamerse,
    /// Like `oír`: 6 words.
    Oír,
    /// Like `desdecir`: 6 words.
    Desdecir,
    /// Like `tender`: 5 words.
    Tender,
    /// Like `empezar`: 5 words.
    Empezar,
    /// Like `caer`: 5 words.
    Caer,
    /// Like `querer`: 5 words.
    Querer,
    /// Like `huir`: 5 words.
    Huir,
    /// Like `cocer`: 5 words.
    Cocer,
    /// Like `delinquir`: 5 words.
    Delinquir,
    /// Like `afligirse`: 5 words.
    Afligirse,
    /// Like `reconocerse`: 5 words.
    Reconocerse,
    /// Like `cernir`: 5 words.
    Cernir,
    /// Like `teñirse`: 5 words.
    Teñirse,
    /// Like `revestirse`: 5 words.
    Revestirse,
    /// Like `friquiarse`: 5 words.
    Friquiarse,
    /// Like `desleírse`: 5 words.
    Desleírse,
    /// Like `dormir`: 5 words.
    Dormir,
    /// Like `interdecir`: 5 words.
    Interdecir,
    /// Like `entredormirse`: 5 words.
    Entredormirse,
    /// Like `forzar`: 4 words.
    Forzar,
    /// Like `cohibir`: 4 words.
    Cohibir,
    /// Like `distinguir`: 4 words.
    Distinguir,
    /// Like `torcer`: 4 words.
    Torcer,
    /// Like `desforzarse`: 4 words.
    Desforzarse,
    /// Like `regirse`: 4 words.
    Regirse,
    /// Like `moverse`: 4 words.
    Moverse,
    /// Like `reverse`: 4 words.
    Reverse,
    /// Like `criarse`: 4 words.
    Criarse,
    /// Like `punzarse`: 4 words.
    Punzarse,
    /// Like `traslucirse`: 4 words.
    Traslucirse,
    /// Like `trocarse`: 4 words.
    Trocarse,
    /// Like `torcerse`: 4 words.
    Torcerse,
    /// Like `henchirse`: 4 words.
    Henchirse,
    /// Like `comenzar`: 4 words.
    Comenzar,
    /// Like `vencerse`: 4 words.
    Vencerse,
    /// Like `saber`: 3 words.
    Saber,
    /// Like `adyacer`: 3 words.
    Adyacer,
    /// Like `adquirir`: 3 words.
    Adquirir,
    /// Like `argüir`: 3 words.
    Argüir,
    /// Like `jugar`: 3 words.
    Jugar,
    /// Like `premorir`: 3 words.
    Premorir,
    /// Like `enraizarse`: 3 words.
    Enraizarse,
    /// Like `escocerse`: 3 words.
    Escocerse,
    /// Like `seguirse`: 3 words.
    Seguirse,
    /// Like `azoarse`: 3 words.
    Azoarse,
    /// Like `nacerse`: 3 words.
    Nacerse,
    /// Like `trenzarse`: 3 words.
    Trenzarse,
    /// Like `derretirse`: 3 words.
    Derretirse,
    /// Like `fingirse`: 3 words.
    Fingirse,
    /// Like `azonzarse`: 3 words.
    Azonzarse,
    /// Like `asirse`: 2 words.
    Asirse,
    /// Like `reírse`: 1 word.
    Reírse,
    /// Like `ir`: 1 word.
    Ir,
    /// Like `ingrirse`: 1 word.
    Ingrirse,
    /// Like `irse`: 1 word.
    Irse,
    /// Like `unirse`: 1 word.
    Unirse,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 153] = [
        Conjugation::Pasar,
        Conjugation::Realizar,
        Conjugation::Incautarse,
        Conjugation::Acomodarse,
        Conjugation::Quejarse,
        Conjugation::Rilarse,
        Conjugation::Atipujarse,
        Conjugation::Regodearse,
        Conjugation::Conocer,
        Conjugation::Curtir,
        Conjugation::Sacar,
        Conjugation::Fosilizarse,
        Conjugation::Autoabastecerse,
        Conjugation::Meter,
        Conjugation::Osificarse,
        Conjugation::Recalentar,
        Conjugation::Agacharse,
        Conjugation::Desviar,
        Conjugation::Instruir,
        Conjugation::Sonar,
        Conjugation::Atravesarse,
        Conjugation::Injerir,
        Conjugation::Situar,
        Conjugation::Musirse,
        Conjugation::Desencontrarse,
        Conjugation::Volar,
        Conjugation::Dirigir,
        Conjugation::Resfriarse,
        Conjugation::Suponer,
        Conjugation::Rendir,
        Conjugation::Desvivirse,
        Conjugation::Descocarse,
        Conjugation::Embazarse,
        Conjugation::Destoserse,
        Conjugation::Situarse,
        Conjugation::Desosegar,
        Conjugation::Reducir,
        Conjugation::Recoger,
        Conjugation::Adscribir,
        Conjugation::Entremeterse,
        Conjugation::Convenir,
        Conjugation::Meliar,
        Conjugation::Enderezarse,
        Conjugation::Sacarse,
        Conjugation::Aunar,
        Conjugation::Descomponerse,
        Conjugation::Inmiscuirse,
        Conjugation::Abatirse,
        Conjugation::Calzarse,
        Conjugation::Resentirse,
        Conjugation::Fruncir,
        Conjugation::Desentenderse,
        Conjugation::Chuzarse,
        Conjugation::Ahijar,
        Conjugation::Creer,
        Conjugation::Entecarse,
        Conjugation::Traer,
        Conjugation::Aborrascarse,
        Conjugation::Revolver,
        Conjugation::Vencer,
        Conjugation::Ceñir,
        Conjugation::Rozarse,
        Conjugation::Mantener,
        Conjugation::Enraizar,
        Conjugation::Ahilarse,
        Conjugation::Armarse,
        Conjugation::Moler,
        Conjugation::Apanucarse,
        Conjugation::Hacer,
        Conjugation::Descabullirse,
        Conjugation::Lucir,
        Conjugation::Enfoscarse,
        Conjugation::Suscribirse,
        Conjugation::Refreír,
        Conjugation::Enamoriscarse,
        Conjugation::Apuñuscarse,
        Conjugation::Abrir,
        Conjugation::Reducirse,
        Conjugation::Desmedirse,
        Conjugation::Volverse,
        Conjugation::Detenerse,
        Conjugation::Retraerse,
        Conjugation::Creerse,
        Conjugation::Deshacerse,
        Conjugation::Guiar,
        Conjugation::Regir,
        Conjugation::Trocar,
        Conjugation::Prever,
        Conjugation::Tañer,
        Conjugation::Ahumarse,
        Conjugation::Aterirse,
        Conjugation::Mover,
        Conjugation::Seguir,
        Conjugation::Agorar,
        Conjugation::Venirse,
        Conjugation::Recogerse,
        Conjugation::Relamerse,
        Conjugation::Oír,
        Conjugation::Desdecir,
        Conjugation::Tender,
        Conjugation::Empezar,
        Conjugation::Caer,
        Conjugation::Querer,
        Conjugation::Huir,
        Conjugation::Cocer,
        Conjugation::Delinquir,
        Conjugation::Afligirse,
        Conjugation::Reconocerse,
        Conjugation::Cernir,
        Conjugation::Teñirse,
        Conjugation::Revestirse,
        Conjugation::Friquiarse,
        Conjugation::Desleírse,
        Conjugation::Dormir,
        Conjugation::Interdecir,
        Conjugation::Entredormirse,
        Conjugation::Forzar,
        Conjugation::Cohibir,
        Conjugation::Distinguir,
        Conjugation::Torcer,
        Conjugation::Desforzarse,
        Conjugation::Regirse,
        Conjugation::Moverse,
        Conjugation::Reverse,
        Conjugation::Criarse,
        Conjugation::Punzarse,
        Conjugation::Traslucirse,
        Conjugation::Trocarse,
        Conjugation::Torcerse,
        Conjugation::Henchirse,
        Conjugation::Comenzar,
        Conjugation::Vencerse,
        Conjugation::Saber,
        Conjugation::Adyacer,
        Conjugation::Adquirir,
        Conjugation::Argüir,
        Conjugation::Jugar,
        Conjugation::Premorir,
        Conjugation::Enraizarse,
        Conjugation::Escocerse,
        Conjugation::Seguirse,
        Conjugation::Azoarse,
        Conjugation::Nacerse,
        Conjugation::Trenzarse,
        Conjugation::Derretirse,
        Conjugation::Fingirse,
        Conjugation::Azonzarse,
        Conjugation::Asirse,
        Conjugation::Reírse,
        Conjugation::Ir,
        Conjugation::Ingrirse,
        Conjugation::Irse,
        Conjugation::Unirse,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 153] = [
    // Pasar: 9,266 words (estar, amar, crear, dar, abandonar, regular).
    conjugation!("pasar", 9266, "~ar";
    stem verb_pres_1_sg: "~- like pasar";
    stem lemma: "~- like pasar";
    stem verb_pret_1_sg: "~- like pasar";
    stem verb_subj_1_pl: "~- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~ando";
    participle_m: "~ado", _;
    ),
    // Realizar: 1,137 words (profundizar, utilizar, realzar, avergonzar, lanzar, alcanzar). Like Pasar, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("realizar", 1137, "~zar", like Pasar;
    stem verb_pres_1_sg: "~- like realizar";
    stem lemma: "~z- like pasar";
    stem verb_pret_1_sg: "~- like realizar";
    stem verb_subj_1_pl: "~c- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~zando";
    participle_m: "~zado", _;
    ),
    // Incautarse: 691 words (llamarse, jambarse, amoratarse, infartarse, autoengañarse, ahorcajarse).
    conjugation!("incautarse", 691, "~a~arse";
    stem lemma: "~a~- like incautarse";
    stem verb_pret_1_sg: "~a~- like pasar";
    stem verb_subj_1_pl: "~a~- like incautarse";
    pres_1: "~a~o", _;
    pres_2: "~a~as", _;
    impf_3: derived, _;
    subj_1: "~a~e", _;
    subj_2: "~a~es", _;
    subj_3: _, "~a~en";
    imperative: "~á~ate", "~á~ese", _, _, "~á~ense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~a~ándose";
    participle_m: "~a~ado", _;
    ),
    // Acomodarse: 553 words (acodarse, acomodarse, endrogarse, personarse, autocontrolarse, amonarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("acomodarse", 553, "~o~arse", like Incautarse;
    stem lemma: "~o~- like incautarse";
    stem verb_pret_1_sg: "~o~- like pasar";
    stem verb_subj_1_pl: "~o~- like incautarse";
    pres_1: "~o~o", _;
    pres_2: "~o~as", _;
    impf_3: derived, _;
    subj_1: "~o~e", _;
    subj_2: "~o~es", _;
    subj_3: _, "~o~en";
    imperative: "~ó~ate", "~ó~ese", _, _, "~ó~ense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~o~ándose";
    participle_m: "~o~ado", _;
    ),
    // Quejarse: 543 words (quejarse, querellarse, despertarse, pegarse, autocremarse, afiebrarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("quejarse", 543, "~e~arse", like Incautarse;
    stem lemma: "~e~- like incautarse";
    stem verb_pret_1_sg: "~e~- like pasar";
    stem verb_subj_1_pl: "~e~- like incautarse";
    pres_1: "~e~o", _;
    pres_2: "~e~as", _;
    impf_3: derived, _;
    subj_1: "~e~e", _;
    subj_2: "~e~es", _;
    subj_3: _, "~e~en";
    imperative: "~é~ate", "~é~ese", _, _, "~é~ense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~e~ándose";
    participle_m: "~e~ado", _;
    ),
    // Rilarse: 526 words (fijarse, chisparse, ababillarse, agüitarse, refanfinflarse, encapricharse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("rilarse", 526, "~i~arse", like Incautarse;
    stem lemma: "~i~- like incautarse";
    stem verb_pret_1_sg: "~i~- like pasar";
    stem verb_subj_1_pl: "~i~- like incautarse";
    pres_1: "~i~o", _;
    pres_2: "~i~as", _;
    impf_3: derived, _;
    subj_1: "~i~e", _;
    subj_2: "~i~es", _;
    subj_3: _, "~i~en";
    imperative: "~í~ate", "~í~ese", _, _, "~í~ense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~i~ándose";
    participle_m: "~i~ado", _;
    ),
    // Atipujarse: 377 words (acalenturarse, confabularse, autoinculparse, enfurruñarse, despreocuparse, autoregularse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("atipujarse", 377, "~u~arse", like Incautarse;
    stem lemma: "~u~- like incautarse";
    stem verb_pret_1_sg: "~u~- like pasar";
    stem verb_subj_1_pl: "~u~- like incautarse";
    pres_1: "~u~o", _;
    pres_2: "~u~as", _;
    impf_3: derived, _;
    subj_1: "~u~e", _;
    subj_2: "~u~es", _;
    subj_3: _, "~u~en";
    imperative: "~ú~ate", "~ú~ese", _, _, "~ú~ense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~u~ándose";
    participle_m: "~u~ado", _;
    ),
    // Regodearse: 342 words (carcajearse, petatearse, autobombearse, regodearse, mamonearse, cachiporrearse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("regodearse", 342, "~~arse", like Incautarse;
    stem lemma: "~~- like incautarse";
    stem verb_pret_1_sg: "~~- like pasar";
    stem verb_subj_1_pl: "~~- like incautarse";
    pres_1: "~~o", _;
    pres_2: "~~as", _;
    impf_3: derived, _;
    subj_1: "~~e", _;
    subj_2: "~~es", _;
    subj_3: _, "~~en";
    imperative: "~éat~", "~é~se", _, _, "~é~nse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~~ándose";
    participle_m: "~~ado", _;
    ),
    // Conocer: 316 words (conocer, tender, placer, perder, encender, nacer). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("conocer", 316, "~~er", like Incautarse;
    stem lemma: "~~- like conocer";
    stem verb_pret_1_sg: "~~- like conocer";
    stem verb_subj_1_pl: "~z~- like conocer";
    pres_1: "~z~o", _;
    pres_2: "~~es", _;
    impf_3: derived, _;
    subj_1: "~z~a", _;
    subj_2: "~z~as", _;
    subj_3: _, "~z~an";
    imperative: "~~e", "~z~a", _, _, "~z~an";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~~iendo";
    participle_m: "~~ido", _;
    ),
    // Curtir: 314 words (partir, polir, abolir, cumplir, finir, vivir). Like Pasar, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("curtir", 314, "~ir", like Pasar;
    stem verb_pres_1_sg: "~- like curtir";
    stem lemma: "~- like curtir";
    stem verb_pret_1_sg: "~- like conocer";
    stem verb_subj_1_pl: "~- like conocer";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~iendo";
    participle_m: "~ido", _;
    ),
    // Sacar: 235 words (buscar, sacar, pecar, tocar, atacar, provocar). Like Pasar, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("sacar", 235, "~car", like Pasar;
    stem verb_pres_1_sg: "~- like sacar";
    stem lemma: "~c- like pasar";
    stem verb_pret_1_sg: "~- like sacar";
    stem verb_subj_1_pl: "~qu- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~cando";
    participle_m: "~cado", _;
    ),
    // Fosilizarse: 235 words (fosilizarse, autorrealizarse, autobautizarse, autoanalizarse, autopolinizarse, autoorganizarse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("fosilizarse", 235, "~izarse", like Pasar;
    stem lemma: "~iz- like incautarse";
    stem verb_pret_1_sg: "~i- like realizar";
    stem verb_subj_1_pl: "~ic- like incautarse";
    pres_1: "~izo", _;
    pres_2: "~izas", _;
    impf_3: derived, _;
    subj_1: "~ice", _;
    subj_2: "~ices", _;
    subj_3: _, "~icen";
    imperative: "~ízate", "~ícese", _, _, "~ícense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~izándose";
    participle_m: "~izado", _;
    ),
    // Autoabastecerse: 167 words (autoabastecerse, entrometerse, entremeterse, autoprotegerse, entigrecerse, ensilvecerse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("autoabastecerse", 167, "~e~erse", like Incautarse;
    stem lemma: "~e~- like autoabastecerse";
    stem verb_pret_1_sg: "~e~- like conocer";
    stem verb_subj_1_pl: "~ez~- like autoabastecerse";
    pres_1: "~ez~o", _;
    pres_2: "~e~es", _;
    impf_3: derived, _;
    subj_1: "~ez~a", _;
    subj_2: "~ez~as", _;
    subj_3: _, "~ez~an";
    imperative: "~é~ete", "~éz~ase", _, _, "~éz~anse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~e~iéndose";
    participle_m: "~e~ido", _;
    ),
    // Meter: 141 words (absconder, absorber, her, meter, acceder, beber). Like Curtir, except in 1 cell: impf_3 sg.
    conjugation!("meter", 141, "~er", like Curtir;
    stem lemma: "~- like conocer";
    impf_3: derived, _;
    ),
    // Osificarse: 129 words (gelificarse, automedicarse, autocalificarse, autoaplicarse, osificarse, intercomunicarse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("osificarse", 129, "~icarse", like Pasar;
    stem lemma: "~ic- like incautarse";
    stem verb_pret_1_sg: "~i- like sacar";
    stem verb_subj_1_pl: "~iqu- like incautarse";
    pres_1: "~ico", _;
    pres_2: "~icas", _;
    impf_3: derived, _;
    subj_1: "~ique", _;
    subj_2: "~iques", _;
    subj_3: _, "~iquen";
    imperative: "~ícate", "~íquese", _, _, "~íquense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~icándose";
    participle_m: "~icado", _;
    ),
    // Recalentar: 124 words (pensar, quebrar, helar, gobernar, atestar, atravesar). Like Regodearse, except in 8 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("recalentar", 124, "~~ar", like Regodearse;
    stem verb_pres_1_sg: "~i~- like pasar";
    stem lemma: "~~- like pasar";
    stem verb_subj_1_pl: "~~- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~~ando";
    ),
    // Agacharse: 109 words (acovacharse, abicharse, abrocharse, arreguincharse, reguincharse, emborracharse). Like Pasar with `` after each pattern (`se` after e, n, r), except in 10 cells: pret_3 pl, subj_1 sg, subj_3 pl, subj_impf_se_3 sg, subj_fut_3 sg, vos imp, ….
    conjugation!("agacharse", 109, "~arse", like Pasar with "", "se" after "enr";
    pret_3: _, "~aron";
    subj_1: "~e", _;
    subj_3: _, "~en";
    subj_impf_se_3: "~ase", _;
    subj_fut_3: "~are", _;
    vos: _, _, "~áte";
    imperative: "~ate", _, "~émonos", "~aos", _;
    gerund: "~ándose";
    ),
    // Desviar: 101 words (enviar, enfriar, ampliar, aviar, confiar, vidriar). Like Curtir, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("desviar", 101, "~iar", like Curtir;
    stem verb_pres_1_sg: "~í- like pasar";
    stem lemma: "~i- like pasar";
    stem verb_pret_1_sg: "~i- like pasar";
    stem verb_subj_1_pl: "~i- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~iando";
    participle_m: "~iado", _;
    ),
    // Instruir: 93 words (construir, destruir, bullir, incluir, constituir, distribuir). Like Curtir, except in 7 cells: subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, negative_imperative ustedes, ….
    conjugation!("instruir", 93, "~ir", like Curtir;
    stem verb_pres_1_sg: "~y- like curtir";
    stem verb_pret_1_sg: "~- like instruir";
    stem verb_subj_1_pl: "~y- like conocer";
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~yendo";
    ),
    // Sonar: 64 words (sonar, volar, solar, acostar, acordar, probar). Like Pasar with `ˇ` after each pattern.
    conjugation!("sonar", 64, "~arˇ", like Pasar with "ˇ";
    ),
    // Atravesarse: 63 words (autogobernarse, quebrarse, regarse, atravesarse, sosegarse, gobernarse). Like Quejarse, except in 8 cells: pres_1 sg, pres_2 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative tu, ….
    conjugation!("atravesarse", 63, "~e~arse", like Quejarse;
    pres_1: "~ie~o", _;
    pres_2: "~ie~as", _;
    subj_1: "~ie~e", _;
    subj_2: "~ie~es", _;
    subj_3: _, "~ie~en";
    imperative: "~ié~ate", "~ié~ese", _, _, "~ié~ense";
    ),
    // Injerir: 55 words (mentir, zaherir, herir, advertir, sugerir, hervir). Like Autoabastecerse, except in 14 cells: impf_3 sg, pret_3 sg, pret_3 pl, subj_3 sg, subj_impf_1 pl, subj_impf_3 sg, ….
    conjugation!("injerir", 55, "~e~ir", like Autoabastecerse;
    stem verb_pres_1_sg: "~ie~- like curtir";
    stem lemma: "~e~- like curtir";
    stem verb_subj_1_pl: "~i~- like conocer";
    impf_3: derived, _;
    pret_3: "~i~ió", "~i~ieron";
    subj_3: derived, _;
    subj_impf_1: _, "~i~iéramos";
    subj_impf_3: "~i~iera", _;
    subj_impf_se_3: "~i~iese", _;
    subj_fut_3: "~i~iere", _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~i~iendo";
    ),
    // Situar: 55 words (puntuar, continuar, efectuar, actuar, situar, menstruar). Like Pasar, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("situar", 55, "~uar", like Pasar;
    stem verb_pres_1_sg: "~ú- like pasar";
    stem lemma: "~u- like pasar";
    stem verb_pret_1_sg: "~u- like pasar";
    stem verb_subj_1_pl: "~u- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~uando";
    participle_m: "~uado", _;
    ),
    // Musirse: 54 words (desnutrirse, musirse, entumirse, ocurrirse, consumirse, eludirse). Like Atipujarse, except in 12 cells: pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative tu, ….
    conjugation!("musirse", 54, "~u~irse", like Atipujarse;
    stem lemma: "~u~- like musirse";
    stem verb_pret_1_sg: "~u~- like conocer";
    stem verb_subj_1_pl: "~u~- like autoabastecerse";
    pres_2: "~u~es", _;
    impf_3: derived, _;
    subj_1: "~u~a", _;
    subj_2: "~u~as", _;
    subj_3: _, "~u~an";
    imperative: "~ú~ete", "~ú~ase", _, _, "~ú~anse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~u~iéndose";
    participle_m: "~u~ido", _;
    ),
    // Desencontrarse: 49 words (desencontrarse, colarse, encontrarse, encordarse, acostarse, acordarse). Like Acomodarse, except in 8 cells: pres_1 sg, pres_2 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative tu, ….
    conjugation!("desencontrarse", 49, "~o~arse", like Acomodarse;
    pres_1: "~ue~o", _;
    pres_2: "~ue~as", _;
    subj_1: "~ue~e", _;
    subj_2: "~ue~es", _;
    subj_3: _, "~ue~en";
    imperative: "~ué~ate", "~ué~ese", _, _, "~ué~ense";
    ),
    // Volar: 47 words (soltar, encontrar, demostrar, soñar, mostrar, soldar). Like Desencontrarse, except in 8 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("volar", 47, "~o~ar", like Desencontrarse;
    stem verb_pres_1_sg: "~ue~- like pasar";
    stem lemma: "~o~- like pasar";
    stem verb_subj_1_pl: "~o~- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~o~ando";
    ),
    // Dirigir: 45 words (urgir, mugir, exigir, fingir, agir, dirigir). Like Pasar, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("dirigir", 45, "~gir", like Pasar;
    stem verb_pres_1_sg: "~- like dirigir";
    stem lemma: "~g- like curtir";
    stem verb_pret_1_sg: "~g- like conocer";
    stem verb_subj_1_pl: "~j- like conocer";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~giendo";
    participle_m: "~gido", _;
    ),
    // Resfriarse: 38 words (resfriarse, guiarse, confiarse, demasiarse, enfriarse, aliarse). Like Desviar with `` after each pattern (`se` after e, n, r), except in 10 cells: pret_3 pl, subj_1 sg, subj_3 pl, subj_impf_se_3 sg, subj_fut_3 sg, vos imp, ….
    conjugation!("resfriarse", 38, "~iarse", like Desviar with "", "se" after "enr";
    pret_3: _, "~iaron";
    subj_1: "~íe", _;
    subj_3: _, "~íen";
    subj_impf_se_3: "~iase", _;
    subj_fut_3: "~iare", _;
    vos: _, _, "~iate";
    imperative: "~íate", _, "~iémonos", "~iaos", _;
    gerund: "~iándose";
    ),
    // Suponer: 31 words (poner, yuxtaponer, imponer, suponer, exponer, componer). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("suponer", 31, "~oner", like Pasar;
    stem lemma: "~on- like poner";
    stem verb_pret_1_sg: "~us- like poner";
    stem verb_subj_1_pl: "~ong- like conocer";
    pres_1: "~ongo", _;
    pres_2: "~ones", _;
    impf_3: derived, _;
    subj_1: "~onga", _;
    subj_2: "~ongas", _;
    subj_3: _, "~ongan";
    imperative: "~ón", "~onga", _, _, "~ongan";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~oniendo";
    participle_m: "~uesto", _;
    ),
    // Rendir: 31 words (pedir, servir, despedir, vestir, investir, medir). Like Injerir, except in 4 cells: subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative ustedes.
    conjugation!("rendir", 31, "~e~ir", like Injerir;
    stem verb_pres_1_sg: "~i~- like curtir";
    subj_3: derived, _;
    negative_imperative: derived, derived, _, _, derived;
    ),
    // Desvivirse: 30 words (desvivirse, autodefinirse, autopercibirse, inhibirse, extinguirse, distinguirse). Like Rendir, except in 8 cells: impf_3 sg, imperative tu, imperative usted, imperative ustedes, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("desvivirse", 30, "~i~irse", like Rendir;
    stem lemma: "~i~- like musirse";
    stem verb_pret_1_sg: "~i~- like conocer";
    stem verb_subj_1_pl: "~i~- like autoabastecerse";
    impf_3: derived, _;
    imperative: "~í~ete", "~í~ase", _, _, "~í~anse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~i~iéndose";
    participle_m: "~i~ido", _;
    ),
    // Descocarse: 29 words (autoconvocarse, descocarse, abocarse, apocarse, equivocarse, enfocarse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("descocarse", 29, "~ocarse", like Pasar;
    stem lemma: "~oc- like incautarse";
    stem verb_pret_1_sg: "~o- like sacar";
    stem verb_subj_1_pl: "~oqu- like incautarse";
    pres_1: "~oco", _;
    pres_2: "~ocas", _;
    impf_3: derived, _;
    subj_1: "~oque", _;
    subj_2: "~oques", _;
    subj_3: _, "~oquen";
    imperative: "~ócate", "~óquese", _, _, "~óquense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~ocándose";
    participle_m: "~ocado", _;
    ),
    // Embazarse: 26 words (embazarse, abrazarse, amostazarse, desplazarse, tarazarse, aquebrazarse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("embazarse", 26, "~azarse", like Pasar;
    stem lemma: "~az- like incautarse";
    stem verb_pret_1_sg: "~a- like realizar";
    stem verb_subj_1_pl: "~ac- like incautarse";
    pres_1: "~azo", _;
    pres_2: "~azas", _;
    impf_3: derived, _;
    subj_1: "~ace", _;
    subj_2: "~aces", _;
    subj_3: _, "~acen";
    imperative: "~ázate", "~ácese", _, _, "~ácense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~azándose";
    participle_m: "~azado", _;
    ),
    // Destoserse: 26 words (destoserse, correrse, coserse, corresponderse, dolerse, carcomerse). Like Acomodarse, except in 12 cells: pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative tu, ….
    conjugation!("destoserse", 26, "~o~erse", like Acomodarse;
    stem lemma: "~o~- like autoabastecerse";
    stem verb_pret_1_sg: "~o~- like conocer";
    stem verb_subj_1_pl: "~o~- like autoabastecerse";
    pres_2: "~o~es", _;
    impf_3: derived, _;
    subj_1: "~o~a", _;
    subj_2: "~o~as", _;
    subj_3: _, "~o~an";
    imperative: "~ó~ete", "~ó~ase", _, _, "~ó~anse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~o~iéndose";
    participle_m: "~o~ido", _;
    ),
    // Situarse: 25 words (autoevaluarse, adecuarse, atenuarse, extenuarse, situarse, insinuarse). Like Situar with `` after each pattern (`se` after e, n, r), except in 10 cells: pret_3 pl, subj_1 sg, subj_3 pl, subj_impf_se_3 sg, subj_fut_3 sg, vos imp, ….
    conjugation!("situarse", 25, "~uarse", like Situar with "", "se" after "enr";
    pret_3: _, "~uaron";
    subj_1: "~úe", _;
    subj_3: _, "~úen";
    subj_impf_se_3: "~uase", _;
    subj_fut_3: "~uare", _;
    vos: _, _, "~uate";
    imperative: "~úate", _, "~uémonos", "~uaos", _;
    gerund: "~uándose";
    ),
    // Desosegar: 24 words (negar, renegar, fregar, regar, segar, sosegar). Like Pasar with `ˇ` after each pattern, except in 10 cells: pret_1 sg, subj_1 sg, subj_1 pl, subj_2 sg, subj_2 pl, subj_3 pl, ….
    conjugation!("desosegar", 24, "~arˇ", like Pasar with "ˇ";
    pret_1: "~uéˇ", _;
    subj_1: "~ueˇ", "~uemosˇ";
    subj_2: "~uesˇ", "~uéisˇ";
    subj_3: _, "~uenˇ";
    vos: _, "~uésˇ", _;
    imperative: _, "~ueˇ", "~uemosˇ", _, "~uenˇ";
    ),
    // Reducir: 22 words (producir, reducir, conducir, introducir, inducir, seducir). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("reducir", 22, "~cir", like Pasar;
    stem lemma: "~c- like curtir";
    stem verb_pret_1_sg: "~j- like reducir";
    stem verb_subj_1_pl: "~zc- like conocer";
    pres_1: "~zco", _;
    pres_2: "~ces", _;
    impf_3: derived, _;
    subj_1: "~zca", _;
    subj_2: "~zcas", _;
    subj_3: _, "~zcan";
    imperative: "~ce", "~zca", _, _, "~zcan";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~ciendo";
    participle_m: "~cido", _;
    ),
    // Recoger: 22 words (proteger, coger, recoger, escoger, acoger, emerger). Like Dirigir, except in 1 cell: impf_3 sg.
    conjugation!("recoger", 22, "~ger", like Dirigir;
    stem lemma: "~g- like conocer";
    impf_3: derived, _;
    ),
    // Adscribir: 22 words (describir, inscribir, transcribir, prescribir, proscribir, subscribir). Like Pasar, except in 8 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("adscribir", 22, "~bir", like Pasar;
    stem verb_pres_1_sg: "~b- like curtir";
    stem lemma: "~b- like curtir";
    stem verb_pret_1_sg: "~b- like conocer";
    stem verb_subj_1_pl: "~b- like conocer";
    stem participle: "~- like adscribir";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~biendo";
    ),
    // Entremeterse: 21 words (prenderse, comprenderse, tejerse, sorprenderse, emperescerse, venderse). Like Autoabastecerse, except in 8 cells: pres_1 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative usted, imperative ustedes, ….
    conjugation!("entremeterse", 21, "~e~erse", like Autoabastecerse;
    stem verb_subj_1_pl: "~e~- like autoabastecerse";
    pres_1: "~e~o", _;
    subj_1: "~e~a", _;
    subj_2: "~e~as", _;
    subj_3: _, "~e~an";
    imperative: _, "~é~ase", _, _, "~é~anse";
    negative_imperative: _, _, derived, derived, _;
    ),
    // Convenir: 21 words (devenir, venir, intervenir, revenir, convenir, prevenir). Like Injerir, except in 11 cells: pres_1 sg, fut_1 sg, cond_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("convenir", 21, "~e~ir", like Injerir;
    stem verb_pret_1_sg: "~i~- like poner";
    stem verb_subj_1_pl: "~e~g- like conocer";
    pres_1: "~e~go", _;
    fut_1: "~e~dré", _;
    cond_3: "~e~dría", _;
    subj_1: "~e~ga", _;
    subj_2: "~e~gas", _;
    subj_3: _, "~e~gan";
    imperative: "~é~", "~e~ga", _, _, "~e~gan";
    negative_imperative: _, _, derived, derived, _;
    ),
    // Meliar: 21 words (gilidiar, chalequiar, meliar, cangrejiar, jariniar, jonjoliar). Like Desviar, except in 4 cells: subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative ustedes.
    conjugation!("meliar", 21, "~iar", like Desviar;
    stem verb_pres_1_sg: "~e- like pasar";
    subj_3: derived, _;
    negative_imperative: derived, derived, _, _, derived;
    ),
    // Enderezarse: 21 words (emperezarse, esperezarse, alzarse, vezarse, avezarse, avergonzarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("enderezarse", 21, "~~zarse", like Incautarse;
    stem lemma: "~~z- like incautarse";
    stem verb_pret_1_sg: "~~- like realizar";
    stem verb_subj_1_pl: "~~c- like incautarse";
    pres_1: "~~zo", _;
    pres_2: "~~zas", _;
    impf_3: derived, _;
    subj_1: "~~ce", _;
    subj_2: "~~ces", _;
    subj_3: _, "~~cen";
    imperative: "~ézat~", "~éc~se", _, _, "~éc~nse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~~zándose";
    participle_m: "~~zado", _;
    ),
    // Sacarse: 20 words (abarracarse, abellacarse, desajacarse, enflacarse, sacarse, estacarse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("sacarse", 20, "~acarse", like Pasar;
    stem lemma: "~ac- like incautarse";
    stem verb_pret_1_sg: "~a- like sacar";
    stem verb_subj_1_pl: "~aqu- like incautarse";
    pres_1: "~aco", _;
    pres_2: "~acas", _;
    impf_3: derived, _;
    subj_1: "~aque", _;
    subj_2: "~aques", _;
    subj_3: _, "~aquen";
    imperative: "~ácate", "~áquese", _, _, "~áquense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~acándose";
    participle_m: "~acado", _;
    ),
    // Aunar: 19 words (aunar, rehusar, ahumar, maullar, aupar, aullar). Like Atipujarse, except in 8 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("aunar", 19, "~u~ar", like Atipujarse;
    stem verb_pres_1_sg: "~ú~- like pasar";
    stem lemma: "~u~- like pasar";
    stem verb_subj_1_pl: "~u~- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~u~ando";
    ),
    // Descomponerse: 19 words (autoimponerse, ponerse, imponerse, exponerse, reponerse, yuxtaponerse). Like Suponer with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("descomponerse", 19, "~onerse", like Suponer with "", "se" after "r";
    vos: _, _, "~onete";
    imperative: "~onte", "~óngase", "~ongámonos", "~oneos", "~ónganse";
    gerund: "~oniéndose";
    ),
    // Inmiscuirse: 19 words (autodestruirse, inmiscuirse, autoexcluirse, autoconstruirse, rehuirse, atribuirse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("inmiscuirse", 19, "~uirse", like Pasar;
    stem lemma: "~u- like musirse";
    stem verb_pret_1_sg: "~u- like instruir";
    stem verb_subj_1_pl: "~uy- like autoabastecerse";
    pres_1: "~uyo", _;
    pres_2: "~uyes", _;
    impf_3: derived, _;
    subj_1: "~uya", _;
    subj_2: "~uyas", _;
    subj_3: _, "~uyan";
    imperative: "~úyete", "~úyase", _, _, "~úyanse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~uyéndose";
    participle_m: "~uido", _;
    ),
    // Abatirse: 19 words (batirse, partirse, persuadirse, abatirse, debatirse, expandirse). Like Incautarse, except in 12 cells: pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative tu, ….
    conjugation!("abatirse", 19, "~a~irse", like Incautarse;
    stem lemma: "~a~- like musirse";
    stem verb_pret_1_sg: "~a~- like conocer";
    stem verb_subj_1_pl: "~a~- like autoabastecerse";
    pres_2: "~a~es", _;
    impf_3: derived, _;
    subj_1: "~a~a", _;
    subj_2: "~a~as", _;
    subj_3: _, "~a~an";
    imperative: "~á~ete", "~á~ase", _, _, "~á~anse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~a~iéndose";
    participle_m: "~a~ido", _;
    ),
    // Calzarse: 18 words (abalanzarse, ensalzarse, esperanzarse, alianzarse, alcanzarse, desalzarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("calzarse", 18, "~a~zarse", like Incautarse;
    stem lemma: "~a~z- like incautarse";
    stem verb_pret_1_sg: "~a~- like realizar";
    stem verb_subj_1_pl: "~a~c- like incautarse";
    pres_1: "~a~zo", _;
    pres_2: "~a~zas", _;
    impf_3: derived, _;
    subj_1: "~a~ce", _;
    subj_2: "~a~ces", _;
    subj_3: _, "~a~cen";
    imperative: "~á~zate", "~á~cese", _, _, "~á~cense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~a~zándose";
    participle_m: "~a~zado", _;
    ),
    // Resentirse: 18 words (resentirse, arrepentirse, repentirse, divertirse, referirse, consentirse). Like Injerir with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("resentirse", 18, "~e~irse", like Injerir with "", "se" after "r";
    vos: _, _, "~e~ite";
    imperative: "~ié~ete", "~ié~ase", "~i~ámonos", "~e~íos", "~ié~anse";
    gerund: "~i~iéndose";
    ),
    // Fruncir: 17 words (zurcir, uncir, surcir, esparcir, resarcir, fruncir). Like Reducir, except in 6 cells: subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, negative_imperative ustedes.
    conjugation!("fruncir", 17, "~cir", like Reducir;
    stem verb_pres_1_sg: "~- like fruncir";
    stem verb_pret_1_sg: "~c- like conocer";
    stem verb_subj_1_pl: "~z- like conocer";
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    ),
    // Desentenderse: 17 words (desentenderse, autodefenderse, perderse, defenderse, extenderse, sobrentenderse). Like Entremeterse, except in 8 cells: pres_1 sg, pres_2 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative tu, ….
    conjugation!("desentenderse", 17, "~e~erse", like Entremeterse;
    pres_1: "~ie~o", _;
    pres_2: "~ie~es", _;
    subj_1: "~ie~a", _;
    subj_2: "~ie~as", _;
    subj_3: _, "~ie~an";
    imperative: "~ié~ete", "~ié~ase", _, _, "~ié~anse";
    ),
    // Chuzarse: 17 words (chapuzarse, abruzarse, abuzarse, escagarruzarse, atapuzarse, debruzarse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("chuzarse", 17, "~uzarse", like Pasar;
    stem lemma: "~uz- like incautarse";
    stem verb_pret_1_sg: "~u- like realizar";
    stem verb_subj_1_pl: "~uc- like incautarse";
    pres_1: "~uzo", _;
    pres_2: "~uzas", _;
    impf_3: derived, _;
    subj_1: "~uce", _;
    subj_2: "~uces", _;
    subj_3: _, "~ucen";
    imperative: "~úzate", "~úcese", _, _, "~úcense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~uzándose";
    participle_m: "~uzado", _;
    ),
    // Ahijar: 17 words (aislar, ahincar, amohinar, cabrahigar, ahijar, airar). Like Rilarse, except in 8 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("ahijar", 17, "~i~ar", like Rilarse;
    stem verb_pres_1_sg: "~í~- like pasar";
    stem lemma: "~i~- like pasar";
    stem verb_subj_1_pl: "~i~- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~i~ando";
    ),
    // Creer: 15 words (peer, creer, leer, veer, seer, poseer). Like Meter, except in 2 cells: gerund, participle_m sg.
    conjugation!("creer", 15, "~er", like Meter;
    stem verb_pret_1_sg: "~- like proveer";
    gerund: "~yendo";
    participle_m: "~ído", _;
    ),
    // Entecarse: 15 words (entecarse, enchuecarse, obcecarse, intersecarse, ahuecarse, deprecarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("entecarse", 15, "~~carse", like Incautarse;
    stem lemma: "~~c- like incautarse";
    stem verb_pret_1_sg: "~~- like sacar";
    stem verb_subj_1_pl: "~~qu- like incautarse";
    pres_1: "~~co", _;
    pres_2: "~~cas", _;
    impf_3: derived, _;
    subj_1: "~~que", _;
    subj_2: "~~ques", _;
    subj_3: _, "~~quen";
    imperative: "~écat~", "~équ~se", _, _, "~équ~nse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~~cándose";
    participle_m: "~~cado", _;
    ),
    // Traer: 14 words (traer, atraer, extraer, substraer, abstraer, distraer). Like Creer, except in 8 cells: pres_1 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative usted, imperative ustedes, ….
    conjugation!("traer", 14, "~er", like Creer;
    stem verb_pret_1_sg: "~j- like reducir";
    stem verb_subj_1_pl: "~ig- like conocer";
    pres_1: "~igo", _;
    subj_1: "~iga", _;
    subj_2: "~igas", _;
    subj_3: _, "~igan";
    imperative: _, "~iga", _, _, "~igan";
    negative_imperative: _, _, derived, derived, _;
    ),
    // Aborrascarse: 13 words (aborrascarse, atascarse, achubascarse, enfrascarse, emborrascarse, envarbascarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("aborrascarse", 13, "~a~carse", like Incautarse;
    stem lemma: "~a~c- like incautarse";
    stem verb_pret_1_sg: "~a~- like sacar";
    stem verb_subj_1_pl: "~a~qu- like incautarse";
    pres_1: "~a~co", _;
    pres_2: "~a~cas", _;
    impf_3: derived, _;
    subj_1: "~a~que", _;
    subj_2: "~a~ques", _;
    subj_3: _, "~a~quen";
    imperative: "~á~cate", "~á~quese", _, _, "~á~quense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~a~cándose";
    participle_m: "~a~cado", _;
    ),
    // Revolver: 13 words (absolver, revolver, disolver, volver, solver, envolver). Like Incautarse, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("revolver", 13, "~o~ver", like Incautarse;
    stem verb_pres_1_sg: "~ue~v- like curtir";
    stem lemma: "~o~v- like conocer";
    stem verb_pret_1_sg: "~o~v- like conocer";
    stem verb_subj_1_pl: "~o~v- like conocer";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~o~viendo";
    participle_m: "~ue~to", _;
    ),
    // Vencer: 13 words (coercer, vencer, ejercer, convencer, mecer, mulcer). Like Fruncir, except in 1 cell: impf_3 sg.
    conjugation!("vencer", 13, "~cer", like Fruncir;
    stem lemma: "~c- like conocer";
    impf_3: derived, _;
    ),
    // Ceñir: 13 words (teñir, reñir, ceñir, desteñir, estreñir, astreñir). Like Pasar, except in 17 cells: impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, pret_3 pl, subj_3 sg, ….
    conjugation!("ceñir", 13, "~eñir", like Pasar;
    stem verb_pres_1_sg: "~iñ- like curtir";
    stem lemma: "~eñ- like curtir";
    stem verb_subj_1_pl: "~iñ- like conocer";
    impf_3: derived, _;
    pret_1: "~eñí", "~eñimos";
    pret_3: "~iñó", "~iñeron";
    subj_3: derived, _;
    subj_impf_1: _, "~iñéramos";
    subj_impf_3: "~iñera", _;
    subj_impf_se_3: "~iñese", _;
    subj_fut_3: "~iñere", _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~iñendo";
    participle_m: "~eñido", _;
    ),
    // Rozarse: 13 words (apozarse, escozarse, arrebozarse, empozarse, desarrebozarse, desembozarse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("rozarse", 13, "~ozarse", like Pasar;
    stem lemma: "~oz- like incautarse";
    stem verb_pret_1_sg: "~o- like realizar";
    stem verb_subj_1_pl: "~oc- like incautarse";
    pres_1: "~ozo", _;
    pres_2: "~ozas", _;
    impf_3: derived, _;
    subj_1: "~oce", _;
    subj_2: "~oces", _;
    subj_3: _, "~ocen";
    imperative: "~ózate", "~ócese", _, _, "~ócense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~ozándose";
    participle_m: "~ozado", _;
    ),
    // Mantener: 12 words (tener, sostener, obtener, detener, mantener, retener). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("mantener", 12, "~ener", like Pasar;
    stem lemma: "~en- like poner";
    stem verb_pret_1_sg: "~uv- like poner";
    stem verb_subj_1_pl: "~eng- like conocer";
    pres_1: "~engo", _;
    pres_2: "~ienes", _;
    impf_3: derived, _;
    subj_1: "~enga", _;
    subj_2: "~engas", _;
    subj_3: _, "~engan";
    imperative: "~én", "~enga", _, _, "~engan";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~eniendo";
    participle_m: "~enido", _;
    ),
    // Enraizar: 12 words (enraizar, europeizar, arcaizar, descorreizar, judaizar, raizar). Like Fosilizarse, except in 8 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("enraizar", 12, "~izar", like Fosilizarse;
    stem verb_pres_1_sg: "~í- like realizar";
    stem lemma: "~iz- like pasar";
    stem verb_subj_1_pl: "~ic- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~izando";
    ),
    // Ahilarse: 12 words (autoaislarse, aislarse, ahitarse, ahilarse, airarse, desaislarse). Like Ahijar with `` after each pattern (`se` after e, n, r), except in 10 cells: pret_3 pl, subj_1 sg, subj_3 pl, subj_impf_se_3 sg, subj_fut_3 sg, vos imp, ….
    conjugation!("ahilarse", 12, "~i~arse", like Ahijar with "", "se" after "enr";
    pret_3: _, "~i~aron";
    subj_1: "~í~e", _;
    subj_3: _, "~í~en";
    subj_impf_se_3: "~i~ase", _;
    subj_fut_3: "~i~are", _;
    vos: _, _, "~i~ate";
    imperative: "~í~ate", _, "~i~émonos", "~i~aos", _;
    gerund: "~i~ándose";
    ),
    // Armarse: 12 words (abarse, armarse, asmarse, alarse, andarse, asparse). Like Pasar, except in 32 cells: pres_1 sg, pres_1 pl, pres_2 sg, pres_2 pl, impf_1 sg, impf_1 pl, ….
    conjugation!("armarse", 12, "a~arse", like Pasar;
    pres_1: "a~o", "a~amos";
    pres_2: "a~as", "a~áis";
    impf_1: "a~aba", "a~ábamos";
    pret_1: "a~é", "a~amos";
    pret_3: "a~ó", "a~aron";
    fut_1: "a~aré", _;
    cond_3: "a~aría", _;
    subj_1: "a~e", "a~emos";
    subj_2: "a~es", "a~éis";
    subj_3: _, "a~en";
    subj_impf_1: _, "a~áramos";
    subj_impf_3: "a~ara", _;
    subj_impf_se_3: "a~ase", _;
    subj_fut_3: "a~are", _;
    vos: "a~ás", "a~és", "a~ate";
    imperative: "á~ate", "á~ese", "a~émonos", "a~aos", "á~ense";
    infinitive: "a~arse";
    gerund: "a~ándose";
    participle_m: "a~ado", _;
    ),
    // Moler: 11 words (doler, poder, morder, soler, moler, demoler). Like Meter with `ˇ` after each pattern.
    conjugation!("moler", 11, "~erˇ", like Meter with "ˇ";
    ),
    // Apanucarse: 11 words (acurrucarse, acorrucarse, embejucarse, apitucarse, emborucarse, desnucarse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("apanucarse", 11, "~ucarse", like Pasar;
    stem lemma: "~uc- like incautarse";
    stem verb_pret_1_sg: "~u- like sacar";
    stem verb_subj_1_pl: "~uqu- like incautarse";
    pres_1: "~uco", _;
    pres_2: "~ucas", _;
    impf_3: derived, _;
    subj_1: "~uque", _;
    subj_2: "~uques", _;
    subj_3: _, "~uquen";
    imperative: "~úcate", "~úquese", _, _, "~úquense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~ucándose";
    participle_m: "~ucado", _;
    ),
    // Hacer: 11 words (hacer, satisfacer, facer, deshacer, rehacer, contrahacer). Like Pasar, except in 28 cells: pres_1 sg, pres_1 pl, pres_2 sg, pres_2 pl, impf_1 sg, impf_1 pl, ….
    conjugation!("hacer", 11, "~acer", like Pasar;
    stem verb_subj_1_pl: "~ag- like conocer";
    pres_1: "~ago", "~acemos";
    pres_2: "~aces", "~acéis";
    impf_1: "~acía", "~acíamos";
    pret_1: "~ice", "~icimos";
    pret_3: "~izo", "~icieron";
    subj_1: "~aga", _;
    subj_2: "~agas", _;
    subj_3: _, "~agan";
    subj_impf_1: _, "~iciéramos";
    subj_impf_3: "~iciera", _;
    subj_impf_se_3: "~iciese", _;
    subj_fut_3: "~iciere", _;
    vos: "~acés", _, "~acé";
    imperative: "~az", "~aga", _, "~aced", "~agan";
    negative_imperative: _, _, derived, derived, _;
    infinitive: "~acer";
    gerund: "~aciendo";
    participle_m: "~echo", _;
    ),
    // Descabullirse: 10 words (zambullirse, rebullirse, tullirse, escullirse, descabullirse, bullirse). Like Musirse, except in 1 cell: gerund.
    conjugation!("descabullirse", 10, "~u~irse", like Musirse;
    stem verb_pret_1_sg: "~u~- like descabullirse";
    gerund: "~u~éndose";
    ),
    // Lucir: 10 words (lucir, relucir, balbucir, deslucir, enlucir, traslucir). Like Conocer, except in 1 cell: impf_3 sg.
    conjugation!("lucir", 10, "~~ir", like Conocer;
    stem lemma: "~~- like curtir";
    impf_3: derived, _;
    ),
    // Enfoscarse: 9 words (enfoscarse, afoscarse, coscarse, desemboscarse, trasroscarse, amoscarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("enfoscarse", 9, "~o~carse", like Incautarse;
    stem lemma: "~o~c- like incautarse";
    stem verb_pret_1_sg: "~o~- like sacar";
    stem verb_subj_1_pl: "~o~qu- like incautarse";
    pres_1: "~o~co", _;
    pres_2: "~o~cas", _;
    impf_3: derived, _;
    subj_1: "~o~que", _;
    subj_2: "~o~ques", _;
    subj_3: _, "~o~quen";
    imperative: "~ó~cate", "~ó~quese", _, _, "~ó~quense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~o~cándose";
    participle_m: "~o~cado", _;
    ),
    // Suscribirse: 9 words (autodescribirse, adscribirse, inscribirse, subscribirse, suscribirse, circunscribirse). Like Pasar, except in 12 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("suscribirse", 9, "~ibirse", like Pasar;
    stem lemma: "~ib- like musirse";
    stem verb_pret_1_sg: "~ib- like conocer";
    stem verb_subj_1_pl: "~ib- like autoabastecerse";
    stem participle: "~i- like adscribir";
    pres_1: "~ibo", _;
    pres_2: "~ibes", _;
    impf_3: derived, _;
    subj_1: "~iba", _;
    subj_2: "~ibas", _;
    subj_3: _, "~iban";
    imperative: "~íbete", "~íbase", _, _, "~íbanse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~ibiéndose";
    ),
    // Refreír: 9 words (reír, freír, sonreír, engreír, desleír, esleír). Like Curtir, except in 10 cells: impf_3 sg, pret_1 sg, pret_1 pl, subj_3 sg, negative_imperative tu, negative_imperative usted, ….
    conjugation!("refreír", 9, "~eír", like Curtir;
    stem verb_pres_1_sg: "~í- like curtir";
    stem lemma: "~e- like refreír";
    stem verb_subj_1_pl: "~i- like conocer";
    impf_3: derived, _;
    pret_1: "~eí", "~eímos";
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    participle_m: "~eído", _;
    ),
    // Enamoriscarse: 8 words (enamoriscarse, ciscarse, enriscarse, apriscarse, arriscarse, derriscarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("enamoriscarse", 8, "~i~carse", like Incautarse;
    stem lemma: "~i~c- like incautarse";
    stem verb_pret_1_sg: "~i~- like sacar";
    stem verb_subj_1_pl: "~i~qu- like incautarse";
    pres_1: "~i~co", _;
    pres_2: "~i~cas", _;
    impf_3: derived, _;
    subj_1: "~i~que", _;
    subj_2: "~i~ques", _;
    subj_3: _, "~i~quen";
    imperative: "~í~cate", "~í~quese", _, _, "~í~quense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~i~cándose";
    participle_m: "~i~cado", _;
    ),
    // Apuñuscarse: 8 words (apuñuscarse, buscarse, rebuscarse, enfurruscarse, apeñuscarse, chamuscarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("apuñuscarse", 8, "~u~carse", like Incautarse;
    stem lemma: "~u~c- like incautarse";
    stem verb_pret_1_sg: "~u~- like sacar";
    stem verb_subj_1_pl: "~u~qu- like incautarse";
    pres_1: "~u~co", _;
    pres_2: "~u~cas", _;
    impf_3: derived, _;
    subj_1: "~u~que", _;
    subj_2: "~u~ques", _;
    subj_3: _, "~u~quen";
    imperative: "~ú~cate", "~ú~quese", _, _, "~ú~quense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~u~cándose";
    participle_m: "~u~cado", _;
    ),
    // Abrir: 8 words (cubrir, abrir, reabrir, descubrir, entreabrir, recubrir). Like Lucir, except in 7 cells: subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, negative_imperative ustedes, ….
    conjugation!("abrir", 8, "~~ir", like Lucir;
    stem verb_pres_1_sg: "~~- like curtir";
    stem verb_subj_1_pl: "~~- like conocer";
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    participle_m: "~ie~to", _;
    ),
    // Reducirse: 8 words (autorreproducirse, autoconducirse, autoproducirse, reducirse, reproducirse, introducirse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("reducirse", 8, "~ucirse", like Pasar;
    stem lemma: "~uc- like musirse";
    stem verb_pret_1_sg: "~uj- like reducir";
    stem verb_subj_1_pl: "~uzc- like autoabastecerse";
    pres_1: "~uzco", _;
    pres_2: "~uces", _;
    impf_3: derived, _;
    subj_1: "~uzca", _;
    subj_2: "~uzcas", _;
    subj_3: _, "~uzcan";
    imperative: "~úcete", "~úzcase", _, _, "~úzcanse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~uciéndose";
    participle_m: "~ucido", _;
    ),
    // Desmedirse: 8 words (descomedirse, desmedirse, despedirse, acomedirse, medirse, expedirse). Like Pasar, except in 21 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, ….
    conjugation!("desmedirse", 8, "~edirse", like Pasar;
    stem lemma: "~ed- like musirse";
    stem verb_subj_1_pl: "~id- like autoabastecerse";
    pres_1: "~ido", _;
    pres_2: "~ides", _;
    impf_3: derived, _;
    pret_1: "~edí", "~edimos";
    pret_3: "~idió", "~idieron";
    subj_1: "~ida", _;
    subj_2: "~idas", _;
    subj_3: _, "~idan";
    subj_impf_1: _, "~idiéramos";
    subj_impf_3: "~idiera", _;
    subj_impf_se_3: "~idiese", _;
    subj_fut_3: "~idiere", _;
    imperative: "~ídete", "~ídase", _, _, "~ídanse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~idiéndose";
    participle_m: "~edido", _;
    ),
    // Volverse: 8 words (autodisolverse, volverse, devolverse, revolverse, desenvolverse, desvolverse). Like Revolver with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("volverse", 8, "~o~verse", like Revolver with "", "se" after "r";
    vos: _, _, "~o~vete";
    imperative: "~ué~vete", "~ué~vase", "~o~vámonos", "~o~veos", "~ué~vanse";
    gerund: "~o~viéndose";
    ),
    // Detenerse: 8 words (abstenerse, contenerse, sostenerse, mantenerse, detenerse, entretenerse). Like Mantener with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("detenerse", 8, "~enerse", like Mantener with "", "se" after "r";
    vos: _, _, "~enete";
    imperative: "~ente", "~éngase", "~engámonos", "~eneos", "~énganse";
    gerund: "~eniéndose";
    ),
    // Retraerse: 8 words (traerse, atraerse, sustraerse, retrotraerse, retraerse, distraerse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("retraerse", 8, "~aerse", like Pasar;
    stem lemma: "~a- like autoabastecerse";
    stem verb_pret_1_sg: "~aj- like reducir";
    stem verb_subj_1_pl: "~aig- like autoabastecerse";
    pres_1: "~aigo", _;
    pres_2: "~aes", _;
    impf_3: derived, _;
    subj_1: "~aiga", _;
    subj_2: "~aigas", _;
    subj_3: _, "~aigan";
    imperative: "~áete", "~áigase", _, _, "~áiganse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~ayéndose";
    participle_m: "~aído", _;
    ),
    // Creerse: 8 words (caerse, creerse, peerse, proveerse, corroerse, desposeerse). Like Abrir, except in 8 cells: impf_3 sg, imperative tu, imperative usted, imperative ustedes, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("creerse", 8, "~~erse", like Abrir;
    stem lemma: "~~- like autoabastecerse";
    stem verb_pret_1_sg: "~~- like proveer";
    stem verb_subj_1_pl: "~~- like autoabastecerse";
    impf_3: derived, _;
    imperative: "~é~te", "~éas~", _, _, "~éans~";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~~yéndose";
    participle_m: "~~ído", _;
    ),
    // Deshacerse: 8 words (autosatisfacerse, hacerse, rehacerse, desfacerse, deshacerse, contrahacerse). Like Hacer with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("deshacerse", 8, "~acerse", like Hacer with "", "se" after "r";
    vos: _, _, "~acete";
    imperative: "~azte", "~ágase", "~agámonos", "~aceos", "~áganse";
    gerund: "~aciéndose";
    ),
    // Guiar: 7 words (liar, fiar, criar, guiar, ciar, piar). Like Desviar, except in 7 cells: pres_2 pl, pret_1 sg, pret_3 sg, subj_2 pl, vos ind, vos subj, ….
    conjugation!("guiar", 7, "~iar", like Desviar;
    pres_2: _, "~iais";
    pret_1: "~ie", _;
    pret_3: "~io", _;
    subj_2: _, "~ieis";
    vos: "~ias", "~ies", "~ia";
    ),
    // Regir: 7 words (elegir, corregir, colegir, reelegir, regir, recolegir). Like Pasar, except in 17 cells: impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, pret_3 pl, subj_3 sg, ….
    conjugation!("regir", 7, "~egir", like Pasar;
    stem verb_pres_1_sg: "~i- like dirigir";
    stem lemma: "~eg- like curtir";
    stem verb_subj_1_pl: "~ij- like conocer";
    impf_3: derived, _;
    pret_1: "~egí", "~egimos";
    pret_3: "~igió", "~igieron";
    subj_3: derived, _;
    subj_impf_1: _, "~igiéramos";
    subj_impf_3: "~igiera", _;
    subj_impf_se_3: "~igiese", _;
    subj_fut_3: "~igiere", _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~igiendo";
    participle_m: "~egido", _;
    ),
    // Trocar: 7 words (trocar, trastrocar, clocar, retrocar, destrocar, aclocar). Like Descocarse, except in 8 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("trocar", 7, "~ocar", like Descocarse;
    stem verb_pres_1_sg: "~ue- like sacar";
    stem lemma: "~oc- like pasar";
    stem verb_subj_1_pl: "~oqu- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~ocando";
    ),
    // Prever: 7 words (ver, ser, prever, entrever, antever, rever). Like Meter, except in 15 cells: pres_1 sg, pres_2 sg, impf_1 sg, impf_1 pl, subj_1 sg, subj_2 sg, ….
    conjugation!("prever", 7, "~er", like Meter;
    stem verb_subj_1_pl: "~e- like conocer";
    pres_1: "~eo", _;
    pres_2: "~és", _;
    impf_1: "~eía", "~eíamos";
    subj_1: "~ea", _;
    subj_2: "~eas", _;
    subj_3: _, "~ean";
    vos: derived, _, derived;
    imperative: "~é", "~ea", _, _, "~ean";
    negative_imperative: _, _, derived, derived, _;
    participle_m: "~isto", _;
    ),
    // Tañer: 7 words (jier, atañer, tañer, empeller, toller, creyer). Like Meter, except in 1 cell: gerund.
    conjugation!("tañer", 7, "~er", like Meter;
    stem verb_pret_1_sg: "~- like descabullirse";
    gerund: "~endo";
    ),
    // Ahumarse: 7 words (ahusarse, ahumarse, aunarse, rehusarse, rehurtarse, sahumarse). Like Aunar with `` after each pattern (`se` after e, n, r), except in 10 cells: pret_3 pl, subj_1 sg, subj_3 pl, subj_impf_se_3 sg, subj_fut_3 sg, vos imp, ….
    conjugation!("ahumarse", 7, "~u~arse", like Aunar with "", "se" after "enr";
    pret_3: _, "~u~aron";
    subj_1: "~ú~e", _;
    subj_3: _, "~ú~en";
    subj_impf_se_3: "~u~ase", _;
    subj_fut_3: "~u~are", _;
    vos: _, _, "~u~ate";
    imperative: "~ú~ate", _, "~u~émonos", "~u~aos", _;
    gerund: "~u~ándose";
    ),
    // Aterirse: 7 words (aterirse, empedernirse, arrecirse, hespirse, denegrirse, sumergirse). Like Cernir with `` after each pattern (`se` after r), except in 12 cells: pres_1 sg, pres_2 sg, subj_1 sg, subj_2 sg, subj_3 pl, vos imp, ….
    conjugation!("aterirse", 7, "~e~irse", like Cernir with "", "se" after "r";
    pres_1: "~e~o", _;
    pres_2: "~e~es", _;
    subj_1: "~e~a", _;
    subj_2: "~e~as", _;
    subj_3: _, "~e~an";
    vos: _, _, "~e~ite";
    imperative: "~é~ete", "~é~ase", "~e~ámonos", "~e~íos", "~é~anse";
    gerund: "~e~iéndose";
    ),
    // Mover: 7 words (llover, promover, mover, remover, conmover, amover). Like Pasar, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("mover", 7, "~over", like Pasar;
    stem verb_pres_1_sg: "~uev- like curtir";
    stem lemma: "~ov- like conocer";
    stem verb_pret_1_sg: "~ov- like conocer";
    stem verb_subj_1_pl: "~ov- like conocer";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~oviendo";
    participle_m: "~ovido", _;
    ),
    // Seguir: 6 words (proseguir, perseguir, seguir, conseguir, subseguir, reseguir). Like Traer, except in 13 cells: pres_2 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, pret_3 pl, ….
    conjugation!("seguir", 6, "~eguir", like Traer;
    stem lemma: "~egu- like curtir";
    pres_2: "~igues", _;
    impf_3: derived, _;
    pret_1: "~eguí", "~eguimos";
    pret_3: "~iguió", "~iguieron";
    subj_impf_1: _, "~iguiéramos";
    subj_impf_3: "~iguiera", _;
    subj_impf_se_3: "~iguiese", _;
    subj_fut_3: "~iguiere", _;
    imperative: "~igue", _, _, _, _;
    gerund: "~iguiendo";
    participle_m: "~eguido", _;
    ),
    // Agorar: 6 words (degollar, agorar, regoldar, engorar, cogolmar, gorar). Like Volar, except in 4 cells: subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative ustedes.
    conjugation!("agorar", 6, "~o~ar", like Volar;
    stem verb_pres_1_sg: "~üe~- like pasar";
    subj_3: derived, _;
    negative_imperative: derived, derived, _, _, derived;
    ),
    // Venirse: 6 words (venirse, desconvenirse, desavenirse, convenirse, prevenirse, revenirse). Like Convenir with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("venirse", 6, "~e~irse", like Convenir with "", "se" after "r";
    vos: _, _, "~e~ite";
    imperative: "~e~te", "~é~gase", "~e~gámonos", "~e~íos", "~é~ganse";
    gerund: "~i~iéndose";
    ),
    // Recogerse: 6 words (encogerse, desencogerse, sobrecogerse, recogerse, cogerse, acogerse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("recogerse", 6, "~ogerse", like Pasar;
    stem lemma: "~og- like autoabastecerse";
    stem verb_pret_1_sg: "~og- like conocer";
    stem verb_subj_1_pl: "~oj- like autoabastecerse";
    pres_1: "~ojo", _;
    pres_2: "~oges", _;
    impf_3: derived, _;
    subj_1: "~oja", _;
    subj_2: "~ojas", _;
    subj_3: _, "~ojan";
    imperative: "~ógete", "~ójase", _, _, "~ójanse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~ogiéndose";
    participle_m: "~ogido", _;
    ),
    // Relamerse: 6 words (prevalerse, relamerse, lamerse, precaverse, barrerse, haberse). Like Abatirse, except in 1 cell: impf_3 sg.
    conjugation!("relamerse", 6, "~a~erse", like Abatirse;
    stem lemma: "~a~- like autoabastecerse";
    impf_3: derived, _;
    ),
    // Oír: 6 words (oír, embaír, desvaír, desoír, trasoír, entreoír). Like Instruir, except in 10 cells: pres_1 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative usted, ….
    conjugation!("oír", 6, "~ír", like Instruir;
    stem lemma: "~- like refreír";
    stem verb_pret_1_sg: "~- like proveer";
    stem verb_subj_1_pl: "~ig- like conocer";
    pres_1: "~igo", _;
    impf_3: derived, _;
    subj_1: "~iga", _;
    subj_2: "~igas", _;
    subj_3: _, "~igan";
    imperative: _, "~iga", _, _, "~igan";
    negative_imperative: _, _, derived, derived, _;
    participle_m: "~ído", _;
    ),
    // Desdecir: 6 words (bendecir, maldecir, contradecir, desdecir, predecir, condecir). Like Traer, except in 24 cells: pres_1 pl, pres_2 sg, pres_2 pl, impf_1 sg, impf_1 pl, fut_1 sg, ….
    conjugation!("desdecir", 6, "~ecir", like Traer;
    stem verb_pret_1_sg: "~ij- like reducir";
    pres_1: _, "~ecimos";
    pres_2: "~ices", "~ecís";
    impf_1: "~ecía", "~ecíamos";
    fut_1: "~eciré|~iré", "~eciremos|~iremos";
    fut_2: "~ecirás|~irás", "~eciréis|~iréis";
    fut_3: "~ecirá|~irá", "~ecirán|~irán";
    cond_1: "~eciría|~iría", "~eciríamos|~iríamos";
    cond_2: "~ecirías|~irías", "~eciríais|~iríais";
    cond_3: derived, "~ecirían|~irían";
    vos: "~ecís", _, "~ecí";
    imperative: "~ice", _, _, "~ecid", _;
    infinitive: "~ecir";
    gerund: "~iciendo";
    participle_m: "~icho", _;
    ),
    // Tender: 5 words (discerner, cerner, jerver, herver, jerber). Like Conocer, except in 6 cells: subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, negative_imperative ustedes.
    conjugation!("tender", 5, "~~er", like Conocer;
    stem verb_pres_1_sg: "~i~- like curtir";
    stem verb_subj_1_pl: "~~- like conocer";
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    ),
    // Empezar: 5 words (empezar, despezar, trompezar, desentropezar, estropezar). Like Enderezarse, except in 8 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("empezar", 5, "~~zar", like Enderezarse;
    stem verb_pres_1_sg: "~i~- like realizar";
    stem lemma: "~~z- like pasar";
    stem verb_subj_1_pl: "~~c- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~~zando";
    ),
    // Caer: 5 words (caer, raer, recaer, decaer, descaer). Like Traer.
    conjugation!("caer", 5, "~er", like Traer;
    stem verb_pret_1_sg: "~- like proveer";
    ),
    // Querer: 5 words (querer, malquerer, bienquerer, desquerer, requerer). Like Pasar, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("querer", 5, "~erer", like Pasar;
    stem verb_pres_1_sg: "~ier- like curtir";
    stem lemma: "~er- like querer";
    stem verb_pret_1_sg: "~is- like poner";
    stem verb_subj_1_pl: "~er- like conocer";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~eriendo";
    participle_m: "~erido", _;
    ),
    // Huir: 5 words (fuir, huir, fluir, fruir, luir). Like Instruir, except in 4 cells: pres_2 pl, pret_1 sg, vos ind, vos imp.
    conjugation!("huir", 5, "~ir", like Instruir;
    pres_2: _, "~is";
    pret_1: "~i", _;
    vos: "~is", _, "~i";
    ),
    // Cocer: 5 words (cocer, escocer, recocer, descocer, precocer). Like Pasar, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("cocer", 5, "~ocer", like Pasar;
    stem verb_pres_1_sg: "~ue- like fruncir";
    stem lemma: "~oc- like conocer";
    stem verb_pret_1_sg: "~oc- like conocer";
    stem verb_subj_1_pl: "~oz- like conocer";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~ociendo";
    participle_m: "~ocido", _;
    ),
    // Delinquir: 5 words (delinquir, derelinquir, jaquir, derrelinquir, relinquir). Like Sacar, except in 12 cells: pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative tu, ….
    conjugation!("delinquir", 5, "~quir", like Sacar;
    stem lemma: "~qu- like curtir";
    stem verb_pret_1_sg: "~qu- like conocer";
    stem verb_subj_1_pl: "~c- like conocer";
    pres_2: "~ques", _;
    impf_3: derived, _;
    subj_1: "~ca", _;
    subj_2: "~cas", _;
    subj_3: _, "~can";
    imperative: "~que", "~ca", _, _, "~can";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~quiendo";
    participle_m: "~quido", _;
    ),
    // Afligirse: 5 words (autoexigirse, afligirse, arrigirse, dirigirse, erigirse). Like Regir, except in 8 cells: impf_3 sg, imperative tu, imperative usted, imperative ustedes, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("afligirse", 5, "~igirse", like Regir;
    stem lemma: "~ig- like musirse";
    stem verb_pret_1_sg: "~ig- like conocer";
    stem verb_subj_1_pl: "~ij- like autoabastecerse";
    impf_3: derived, _;
    imperative: "~ígete", "~íjase", _, _, "~íjanse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~igiéndose";
    participle_m: "~igido", _;
    ),
    // Reconocerse: 5 words (autoreconocerse, autorreconocerse, conocerse, desconocerse, reconocerse). Like Destoserse, except in 8 cells: pres_1 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative usted, imperative ustedes, ….
    conjugation!("reconocerse", 5, "~o~erse", like Destoserse;
    stem verb_subj_1_pl: "~oz~- like autoabastecerse";
    pres_1: "~oz~o", _;
    subj_1: "~oz~a", _;
    subj_2: "~oz~as", _;
    subj_3: _, "~oz~an";
    imperative: _, "~óz~ase", _, _, "~óz~anse";
    negative_imperative: _, _, derived, derived, _;
    ),
    // Cernir: 5 words (concernir, discernir, cernir, hendir, interserir). Like Injerir, except in 3 cells: negative_imperative nosotros, negative_imperative vosotros, gerund.
    conjugation!("cernir", 5, "~e~ir", like Injerir;
    stem verb_pret_1_sg: "~e~- like conocer";
    stem verb_subj_1_pl: "~e~- like conocer";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~e~iendo";
    ),
    // Teñirse: 5 words (teñirse, ceñirse, desceñirse, desteñirse, estreñirse). Like Ceñir with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("teñirse", 5, "~eñirse", like Ceñir with "", "se" after "r";
    vos: _, _, "~eñite";
    imperative: "~íñete", "~íñase", "~iñámonos", "~eñíos", "~íñanse";
    gerund: "~iñéndose";
    ),
    // Revestirse: 5 words (desvestirse, revestirse, sobrevestirse, travestirse, vestirse). Like Incautarse, except in 21 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, ….
    conjugation!("revestirse", 5, "~e~tirse", like Incautarse;
    stem lemma: "~e~t- like musirse";
    stem verb_subj_1_pl: "~i~t- like autoabastecerse";
    pres_1: "~i~to", _;
    pres_2: "~i~tes", _;
    impf_3: derived, _;
    pret_1: "~e~tí", "~e~timos";
    pret_3: "~i~tió", "~i~tieron";
    subj_1: "~i~ta", _;
    subj_2: "~i~tas", _;
    subj_3: _, "~i~tan";
    subj_impf_1: _, "~i~tiéramos";
    subj_impf_3: "~i~tiera", _;
    subj_impf_se_3: "~i~tiese", _;
    subj_fut_3: "~i~tiere", _;
    imperative: "~í~tete", "~í~tase", _, _, "~í~tanse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~i~tiéndose";
    participle_m: "~e~tido", _;
    ),
    // Friquiarse: 5 words (mamoniarse, patrasiarse, friquiarse, paniquiarse, penquiarse). Like Meliar with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("friquiarse", 5, "~iarse", like Meliar with "", "se" after "r";
    vos: _, _, "~iate";
    imperative: "~éate", "~éese", "~iémonos", "~iaos", "~éense";
    gerund: "~iándose";
    ),
    // Desleírse: 5 words (reírse, desleírse, engreírse, sonreírse, freírse). Like Refreír with `` after each pattern (`se` after a, n, r), except in 11 cells: impf_1 sg, pret_3 pl, cond_3 sg, subj_1 sg, subj_3 pl, subj_impf_3 sg, ….
    conjugation!("desleírse", 5, "~eírse", like Refreír with "", "se" after "anr";
    impf_1: "~eía", _;
    pret_3: _, "~ieron";
    cond_3: "~eiría", _;
    subj_1: "~ía", _;
    subj_3: _, "~ían";
    subj_impf_3: "~iera", _;
    vos: _, _, "~eíte";
    imperative: "~íete", _, "~iámonos", "~eíos", _;
    gerund: "~iéndose";
    ),
    // Dormir: 5 words (dormir, adormir, maldormir, podrir, repodrir). Like Musirse, except in 11 cells: impf_3 sg, pret_1 sg, pret_1 pl, subj_3 sg, negative_imperative tu, negative_imperative usted, ….
    conjugation!("dormir", 5, "~o~ir", like Musirse;
    stem verb_pres_1_sg: "~ue~- like curtir";
    stem lemma: "~o~- like curtir";
    stem verb_subj_1_pl: "~u~- like conocer";
    impf_3: derived, _;
    pret_1: "~o~í", "~o~imos";
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~u~iendo";
    participle_m: "~o~ido", _;
    ),
    // Interdecir: 5 words (decir, antedecir, redecir, interdecir, entredecir). Like Desdecir, except in 12 cells: fut_1 sg, fut_1 pl, fut_2 sg, fut_2 pl, fut_3 sg, fut_3 pl, ….
    conjugation!("interdecir", 5, "~ecir", like Desdecir;
    fut_1: "~iré", derived;
    fut_2: derived, derived;
    fut_3: derived, derived;
    cond_1: derived, derived;
    cond_2: derived, derived;
    cond_3: "~iría", derived;
    ),
    // Entredormirse: 5 words (entredormirse, podrirse, adormirse, dormirse, repodrirse). Like Dormir with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("entredormirse", 5, "~o~irse", like Dormir with "", "se" after "r";
    vos: _, _, "~o~ite";
    imperative: "~ué~ete", "~ué~ase", "~u~ámonos", "~o~íos", "~ué~anse";
    gerund: "~u~iéndose";
    ),
    // Forzar: 4 words (almorzar, forzar, esforzar, reforzar). Like Incautarse, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("forzar", 4, "~o~zar", like Incautarse;
    stem verb_pres_1_sg: "~ue~- like realizar";
    stem lemma: "~o~z- like pasar";
    stem verb_pret_1_sg: "~o~- like realizar";
    stem verb_subj_1_pl: "~o~c- like pasar";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~o~zando";
    participle_m: "~o~zado", _;
    ),
    // Cohibir: 4 words (prohibir, cohibir, rehinchir, desprohibir). Like Desvivirse, except in 8 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("cohibir", 4, "~i~ir", like Desvivirse;
    stem verb_pres_1_sg: "~í~- like curtir";
    stem lemma: "~i~- like curtir";
    stem verb_subj_1_pl: "~i~- like conocer";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~i~iendo";
    ),
    // Distinguir: 4 words (distinguir, extinguir, subdistinguir, desextinguir). Like Curtir, except in 5 cells: pres_2 sg, impf_3 sg, imperative tu, gerund, participle_m sg.
    conjugation!("distinguir", 4, "~uir", like Curtir;
    stem lemma: "~u- like curtir";
    stem verb_pret_1_sg: "~u- like conocer";
    pres_2: "~ues", _;
    impf_3: derived, _;
    imperative: "~ue", _, _, _, _;
    gerund: "~uiendo";
    participle_m: "~uido", _;
    ),
    // Torcer: 4 words (torcer, retorcer, destorcer, contorcer). Like Forzar, except in 9 cells: impf_3 sg, subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("torcer", 4, "~o~cer", like Forzar;
    stem verb_pres_1_sg: "~ue~- like fruncir";
    stem lemma: "~o~c- like conocer";
    stem verb_pret_1_sg: "~o~c- like conocer";
    stem verb_subj_1_pl: "~o~z- like conocer";
    impf_3: derived, _;
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~o~ciendo";
    participle_m: "~o~cido", _;
    ),
    // Desforzarse: 4 words (desforzarse, forzarse, esforzarse, reforzarse). Like Forzar with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("desforzarse", 4, "~o~zarse", like Forzar with "", "se" after "r";
    vos: _, _, "~o~zate";
    imperative: "~ué~zate", "~ué~cese", "~o~cémonos", "~o~zaos", "~ué~cense";
    gerund: "~o~zándose";
    ),
    // Regirse: 4 words (autocorregirse, autoelegirse, corregirse, regirse). Like Regir with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("regirse", 4, "~egirse", like Regir with "", "se" after "r";
    vos: _, _, "~egite";
    imperative: "~ígete", "~íjase", "~ijámonos", "~egíos", "~íjanse";
    gerund: "~igiéndose";
    ),
    // Moverse: 4 words (lloverse, conmoverse, removerse, moverse). Like Mover with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("moverse", 4, "~overse", like Mover with "", "se" after "r";
    vos: _, _, "~ovete";
    imperative: "~uévete", "~uévase", "~ovámonos", "~oveos", "~uévanse";
    gerund: "~oviéndose";
    ),
    // Reverse: 4 words (reverse, verse, arderse, entreverse). Like Prever with `` after each pattern (`se` after r), except in 8 cells: vos ind, vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, ….
    conjugation!("reverse", 4, "~erse", like Prever with "", "se" after "r";
    vos: "~és", _, "~ete";
    imperative: "~ete", "~éase", "~eámonos", "~eos", "~éanse";
    gerund: "~iéndose";
    ),
    // Criarse: 4 words (criarse, liarse, triarse, fiarse). Like Guiar with `` after each pattern (`se` after e, n, r), except in 11 cells: pret_1 sg, pret_3 pl, subj_1 sg, subj_3 pl, subj_impf_se_3 sg, subj_fut_3 sg, ….
    conjugation!("criarse", 4, "~iarse", like Guiar with "", "se" after "enr";
    pret_1: "~ie", _;
    pret_3: _, "~iaron";
    subj_1: "~íe", _;
    subj_3: _, "~íen";
    subj_impf_se_3: "~iase", _;
    subj_fut_3: "~iare", _;
    vos: _, _, "~iate";
    imperative: "~íate", _, "~iémonos", "~iaos", _;
    gerund: "~iándose";
    ),
    // Punzarse: 4 words (anarquizarse, barroquizarse, endulzarse, punzarse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("punzarse", 4, "~u~zarse", like Incautarse;
    stem lemma: "~u~z- like incautarse";
    stem verb_pret_1_sg: "~u~- like realizar";
    stem verb_subj_1_pl: "~u~c- like incautarse";
    pres_1: "~u~zo", _;
    pres_2: "~u~zas", _;
    impf_3: derived, _;
    subj_1: "~u~ce", _;
    subj_2: "~u~ces", _;
    subj_3: _, "~u~cen";
    imperative: "~ú~zate", "~ú~cese", _, _, "~ú~cense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~u~zándose";
    participle_m: "~u~zado", _;
    ),
    // Traslucirse: 4 words (traslucirse, translucirse, deslucirse, lucirse). Like Musirse, except in 8 cells: pres_1 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative usted, imperative ustedes, ….
    conjugation!("traslucirse", 4, "~u~irse", like Musirse;
    stem verb_subj_1_pl: "~uz~- like autoabastecerse";
    pres_1: "~uz~o", _;
    subj_1: "~uz~a", _;
    subj_2: "~uz~as", _;
    subj_3: _, "~uz~an";
    imperative: _, "~úz~ase", _, _, "~úz~anse";
    negative_imperative: _, _, derived, derived, _;
    ),
    // Trocarse: 4 words (aclocarse, trocarse, enllocarse, trastrocarse). Like Trocar with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("trocarse", 4, "~ocarse", like Trocar with "", "se" after "r";
    vos: _, _, "~ocate";
    imperative: "~uécate", "~uéquese", "~oquémonos", "~ocaos", "~uéquense";
    gerund: "~ocándose";
    ),
    // Torcerse: 4 words (contorcerse, retorcerse, torcerse, destorcerse). Like Torcer with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("torcerse", 4, "~o~cerse", like Torcer with "", "se" after "r";
    vos: _, _, "~o~cete";
    imperative: "~ué~cete", "~ué~zase", "~o~zámonos", "~o~ceos", "~ué~zanse";
    gerund: "~o~ciéndose";
    ),
    // Henchirse: 4 words (rendirse, rehenchirse, henchirse, servirse). Like Rendir with `` after each pattern (`se` after a, n, r), except in 11 cells: impf_1 sg, pret_3 pl, cond_3 sg, subj_1 sg, subj_3 pl, subj_impf_3 sg, ….
    conjugation!("henchirse", 4, "~e~irse", like Rendir with "", "se" after "anr";
    impf_1: "~e~ía", _;
    pret_3: _, "~i~ieron";
    cond_3: "~e~iría", _;
    subj_1: "~i~a", _;
    subj_3: _, "~i~an";
    subj_impf_3: "~i~iera", _;
    vos: _, _, "~e~íte";
    imperative: "~i~ete", _, "~i~ámonos", "~e~íos", _;
    gerund: "~i~iéndose";
    ),
    // Comenzar: 4 words (comenzar, enlenzar, recomenzar, encomenzar). Like Realizar with `ˇ` after each pattern.
    conjugation!("comenzar", 4, "~zarˇ", like Realizar with "ˇ";
    ),
    // Vencerse: 4 words (remecerse, convencerse, vencerse, desconvencerse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("vencerse", 4, "~e~cerse", like Incautarse;
    stem lemma: "~e~c- like autoabastecerse";
    stem verb_pret_1_sg: "~e~c- like conocer";
    stem verb_subj_1_pl: "~e~z- like autoabastecerse";
    pres_1: "~e~zo", _;
    pres_2: "~e~ces", _;
    impf_3: derived, _;
    subj_1: "~e~za", _;
    subj_2: "~e~zas", _;
    subj_3: _, "~e~zan";
    imperative: "~é~cete", "~é~zase", _, _, "~é~zanse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~e~ciéndose";
    participle_m: "~e~cido", _;
    ),
    // Saber: 3 words (saber, haber, resaber). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("saber", 3, "~aber", like Pasar;
    stem lemma: "~ab- like querer";
    stem verb_pret_1_sg: "~up- like poner";
    stem verb_subj_1_pl: "~ep- like conocer";
    pres_1: "~é", _;
    pres_2: "~abes", _;
    impf_3: derived, _;
    subj_1: "~epa", _;
    subj_2: "~epas", _;
    subj_3: _, "~epan";
    imperative: "~abe", "~epa", _, _, "~epan";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~abiendo";
    participle_m: "~abido", _;
    ),
    // Adyacer: 3 words (yacer, subyacer, adyacer). Like Vencer, except in 12 cells: pres_1 sg, subj_1 sg, subj_1 pl, subj_2 sg, subj_2 pl, subj_3 pl, ….
    conjugation!("adyacer", 3, "~cer", like Vencer;
    pres_1: "~zco|~zgo|~go", _;
    subj_1: "~zca|~zga|~ga", "~zcamos|~zgamos|~gamos";
    subj_2: "~zcas|~zgas|~gas|~zcás|~zgás", "~zcáis|~zgáis|~gáis";
    subj_3: _, "~zcan|~zgan|~gan";
    vos: _, "~gás", _;
    imperative: "~ce|~z", "~zca|~zga|~ga", "~zcamos|~zgamos|~gamos", _, "~zcan|~zgan|~gan";
    negative_imperative: "~zcas|~zgas|~gas", _, _, _, _;
    ),
    // Adquirir: 3 words (adquirir, inquirir, perquirir). Like Abrir, except in 5 cells: subj_3 sg, negative_imperative tu, negative_imperative usted, negative_imperative ustedes, participle_m sg.
    conjugation!("adquirir", 3, "~~ir", like Abrir;
    stem verb_pres_1_sg: "~e~- like curtir";
    subj_3: derived, _;
    negative_imperative: derived, derived, _, _, derived;
    participle_m: "~~ido", _;
    ),
    // Argüir: 3 words (argüir, reargüir, redargüir). Like Inmiscuirse, except in 11 cells: impf_3 sg, pret_1 sg, pret_1 pl, subj_3 sg, negative_imperative tu, negative_imperative usted, ….
    conjugation!("argüir", 3, "~üir", like Inmiscuirse;
    stem verb_pres_1_sg: "~uy- like curtir";
    stem lemma: "~ü- like curtir";
    stem verb_subj_1_pl: "~uy- like conocer";
    impf_3: derived, _;
    pret_1: "~üí", "~üimos";
    subj_3: derived, _;
    negative_imperative: derived, derived, derived, derived, derived;
    gerund: "~uyendo";
    participle_m: "~üido", _;
    ),
    // Jugar: 3 words (jugar, rejugar, sobrejugar). Like Recalentar, except in 11 cells: pres_1 sg, pres_2 sg, pret_1 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("jugar", 3, "~~ar", like Recalentar;
    stem verb_subj_1_pl: "~~u- like pasar";
    pres_1: "~e~o", _;
    pres_2: "~e~as", _;
    pret_1: "~~ué", _;
    subj_1: "~e~ue", _;
    subj_2: "~e~ues", _;
    subj_3: _, "~e~uen";
    imperative: "~e~a", "~e~ue", _, _, "~e~uen";
    negative_imperative: _, _, derived, derived, _;
    ),
    // Premorir: 3 words (premorir, desmorir, entremorir). Like Dormir, except in 1 cell: participle_m sg.
    conjugation!("premorir", 3, "~o~ir", like Dormir;
    participle_m: "~ue~to", _;
    ),
    // Enraizarse: 3 words (enraizarse, europeizarse, corporeizarse). Like Enraizar with `` after each pattern (`se` after e, n, r), except in 10 cells: pret_3 pl, subj_1 sg, subj_3 pl, subj_impf_se_3 sg, subj_fut_3 sg, vos imp, ….
    conjugation!("enraizarse", 3, "~izarse", like Enraizar with "", "se" after "enr";
    pret_3: _, "~izaron";
    subj_1: "~íce", _;
    subj_3: _, "~ícen";
    subj_impf_se_3: "~izase", _;
    subj_fut_3: "~izare", _;
    vos: _, _, "~izate";
    imperative: "~ízate", _, "~icémonos", "~izaos", _;
    gerund: "~izándose";
    ),
    // Escocerse: 3 words (escocerse, recocerse, cocerse). Like Cocer with `` after each pattern (`se` after r), except in 11 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("escocerse", 3, "~ocerse", like Cocer with "", "se" after "r";
    vos: _, _, "~ocete";
    imperative: "~uécete", "~uézase", "~ozámonos", "~oceos", "~uézanse";
    gerund: "~ociéndose";
    participle_m: "~ocido|~ocho", "~ocidos|~ochos";
    participle_f: "~ocida|~ocha", "~ocidas|~ochas";
    ),
    // Seguirse: 3 words (conseguirse, subseguirse, seguirse). Like Seguir with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("seguirse", 3, "~eguirse", like Seguir with "", "se" after "r";
    vos: _, _, "~eguite";
    imperative: "~íguete", "~ígase", "~igámonos", "~eguíos", "~íganse";
    gerund: "~iguiéndose";
    ),
    // Azoarse: 3 words (abarloarse, azoarse, barloarse). Like Pasar, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("azoarse", 3, "~oarse", like Pasar;
    stem lemma: "~o- like incautarse";
    stem verb_pret_1_sg: "~o- like pasar";
    stem verb_subj_1_pl: "~o- like incautarse";
    pres_1: "~oo", _;
    pres_2: "~oas", _;
    impf_3: derived, _;
    subj_1: "~oe", _;
    subj_2: "~oes", _;
    subj_3: _, "~oen";
    imperative: "~óate", "~óese", _, _, "~óense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~oándose";
    participle_m: "~oado", _;
    ),
    // Nacerse: 3 words (complacerse, aplacerse, nacerse). Like Deshacerse, except in 19 cells: pres_1 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, pret_3 pl, ….
    conjugation!("nacerse", 3, "~acerse", like Deshacerse;
    stem lemma: "~ac- like autoabastecerse";
    stem verb_subj_1_pl: "~azc- like autoabastecerse";
    pres_1: "~azco", _;
    impf_3: derived, _;
    pret_1: "~ací", "~acimos";
    pret_3: "~ació|~ugo", "~acieron|~uguieron";
    subj_1: "~azca", _;
    subj_2: "~azcas", _;
    subj_3: _, "~azcan";
    subj_impf_1: _, "~aciéramos";
    subj_impf_3: "~aciera|~uguiera", _;
    subj_impf_se_3: "~aciese|~uguiese", _;
    subj_fut_3: "~aciere|~uguiere", _;
    imperative: "~ácete", "~ázcase", _, _, "~ázcanse";
    negative_imperative: _, _, derived, derived, _;
    participle_m: "~acido", _;
    ),
    // Trenzarse: 3 words (trenzarse, destrenzarse, homogeneizarse). Like Vencerse, except in 12 cells: pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, imperative tu, ….
    conjugation!("trenzarse", 3, "~e~zarse", like Vencerse;
    stem lemma: "~e~z- like incautarse";
    stem verb_pret_1_sg: "~e~- like realizar";
    stem verb_subj_1_pl: "~e~c- like incautarse";
    pres_2: "~e~zas", _;
    impf_3: derived, _;
    subj_1: "~e~ce", _;
    subj_2: "~e~ces", _;
    subj_3: _, "~e~cen";
    imperative: "~é~zate", "~é~cese", _, _, "~é~cense";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~e~zándose";
    participle_m: "~e~zado", _;
    ),
    // Derretirse: 3 words (derretirse, competirse, repetirse). Like Pasar, except in 21 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, ….
    conjugation!("derretirse", 3, "~etirse", like Pasar;
    stem lemma: "~et- like musirse";
    stem verb_subj_1_pl: "~it- like autoabastecerse";
    pres_1: "~ito", _;
    pres_2: "~ites", _;
    impf_3: derived, _;
    pret_1: "~etí", "~etimos";
    pret_3: "~itió", "~itieron";
    subj_1: "~ita", _;
    subj_2: "~itas", _;
    subj_3: _, "~itan";
    subj_impf_1: _, "~itiéramos";
    subj_impf_3: "~itiera", _;
    subj_impf_se_3: "~itiese", _;
    subj_fut_3: "~itiere", _;
    imperative: "~ítete", "~ítase", _, _, "~ítanse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~itiéndose";
    participle_m: "~etido", _;
    ),
    // Fingirse: 3 words (refringirse, fingirse, atingirse). Like Incautarse, except in 13 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, subj_2 sg, subj_3 pl, ….
    conjugation!("fingirse", 3, "~i~girse", like Incautarse;
    stem lemma: "~i~g- like musirse";
    stem verb_pret_1_sg: "~i~g- like conocer";
    stem verb_subj_1_pl: "~i~j- like autoabastecerse";
    pres_1: "~i~jo", _;
    pres_2: "~i~ges", _;
    impf_3: derived, _;
    subj_1: "~i~ja", _;
    subj_2: "~i~jas", _;
    subj_3: _, "~i~jan";
    imperative: "~í~gete", "~í~jase", _, _, "~í~janse";
    negative_imperative: _, _, derived, derived, _;
    gerund: "~i~giéndose";
    participle_m: "~i~gido", _;
    ),
    // Azonzarse: 3 words (azonzarse, desgonzarse, tronzarse). Like Forzar with `` after each pattern (`se` after r), except in 12 cells: pres_1 sg, pres_2 sg, subj_1 sg, subj_2 sg, subj_3 pl, vos imp, ….
    conjugation!("azonzarse", 3, "~o~zarse", like Forzar with "", "se" after "r";
    pres_1: "~o~zo", _;
    pres_2: "~o~zas", _;
    subj_1: "~o~ce", _;
    subj_2: "~o~ces", _;
    subj_3: _, "~o~cen";
    vos: _, _, "~o~zate";
    imperative: "~ó~zate", "~ó~cese", "~o~cémonos", "~o~zaos", "~ó~cense";
    gerund: "~o~zándose";
    ),
    // Asirse: 2 words (abrirse, asirse). Like Pasar, except in 32 cells: pres_1 sg, pres_1 pl, pres_2 sg, pres_2 pl, impf_1 sg, impf_1 pl, ….
    conjugation!("asirse", 2, "a~irse", like Pasar;
    pres_1: "a~go", "a~imos";
    pres_2: "a~es", "a~ís";
    impf_1: "a~ía", "a~íamos";
    pret_1: "a~í", "a~imos";
    pret_3: "a~ió", "a~ieron";
    fut_1: "a~iré", _;
    cond_3: "a~iría", _;
    subj_1: "a~ga", "a~gamos";
    subj_2: "a~gas", "a~gáis";
    subj_3: _, "a~gan";
    subj_impf_1: _, "a~iéramos";
    subj_impf_3: "a~iera", _;
    subj_impf_se_3: "a~iese", _;
    subj_fut_3: "a~iere", _;
    vos: "a~ís", "a~gás", "a~ite";
    imperative: "á~ete", "á~gase", "a~gámonos", "a~íos", "á~ganse";
    infinitive: "a~irse";
    gerund: "a~iéndose";
    participle_m: "a~ido", _;
    ),
    // Reírse: 1 word (embaírse). Like Creerse, except in 27 cells: pres_1 pl, pres_2 pl, pres_3 sg, pres_3 pl, fut_1 sg, cond_3 sg, ….
    conjugation!("reírse", 1, "~~írse", like Creerse;
    pres_1: _, "~~ímos";
    pres_2: _, "~~ís";
    pres_3: "~~e", "~~en";
    fut_1: "~~iré", _;
    cond_3: "~~iría", _;
    subj_impf_1: "~~yera", _;
    subj_impf_2: "~~yeras", "~~yerais";
    subj_impf_3: derived, "~~yeran";
    subj_impf_se_1: "~~yese", "~~yésemos";
    subj_impf_se_2: "~~yeses", "~~yeseis";
    subj_impf_se_3: derived, "~~yesen";
    subj_fut_1: "~~yere", "~~yéremos";
    subj_fut_2: "~~yeres", "~~yereis";
    subj_fut_3: derived, "~~yeren";
    vos: "~~ís", _, "~~íte";
    imperative: _, _, _, "~~íos", _;
    infinitive: "~~írse";
    ),
    // Ir: 1 word (ir).
    conjugation!("ir", 1, "ir";
    pres_1: "voy", "vamos";
    pres_2: "vas", "vais";
    impf_1: "iba", "íbamos";
    pret_1: "fui", "fuimos";
    pret_3: "fue", "fueron";
    fut_1: "iré", _;
    cond_3: "iría", _;
    subj_1: "vaya", "vayamos";
    subj_2: "vayas", "vayáis";
    subj_3: _, "vayan";
    subj_impf_1: _, "fuéramos";
    subj_impf_3: "fuera", _;
    subj_impf_se_3: "fuese", _;
    subj_fut_3: "fuere", _;
    vos: _, "vayás", "andá";
    imperative: "ve", "vaya", "vamos|vayamos", "id", "vayan";
    infinitive: "ir";
    gerund: "yendo";
    participle_m: "ido", _;
    ),
    // Ingrirse: 1 word (ingrirse). Like Pasar, except in 32 cells: pres_1 sg, pres_1 pl, pres_2 sg, pres_2 pl, impf_1 sg, impf_1 pl, ….
    conjugation!("ingrirse", 1, "i~irse", like Pasar;
    pres_1: "i~o", "i~imos";
    pres_2: "i~es", "i~ís";
    impf_1: "i~ía", "i~íamos";
    pret_1: "i~í", "i~imos";
    pret_3: "i~ió", "i~ieron";
    fut_1: "i~iré", _;
    cond_3: "i~iría", _;
    subj_1: "i~a", "i~amos";
    subj_2: "i~as", "i~áis";
    subj_3: _, "i~an";
    subj_impf_1: _, "i~iéramos";
    subj_impf_3: "i~iera", _;
    subj_impf_se_3: "i~iese", _;
    subj_fut_3: "i~iere", _;
    vos: "i~ís", "i~ás", "i~ite";
    imperative: "í~ete", "í~ase", "i~ámonos", "i~íos", "í~anse";
    infinitive: "i~irse";
    gerund: "i~iéndose";
    participle_m: "i~ido", _;
    ),
    // Irse: 1 word (irse). Like Ir, except in 9 cells: vos ind, vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, ….
    conjugation!("irse", 1, "irse", like Ir;
    vos: "vas", _, "andate";
    imperative: "vete|ándate", "váyase", "vayámonos|vámonos", "idos", "váyanse";
    infinitive: "irse";
    gerund: "yéndose";
    ),
    // Unirse: 1 word (unirse). Like Pasar, except in 32 cells: pres_1 sg, pres_1 pl, pres_2 sg, pres_2 pl, impf_1 sg, impf_1 pl, ….
    conjugation!("unirse", 1, "u~irse", like Pasar;
    pres_1: "u~o", "u~imos";
    pres_2: "u~es", "u~ís";
    impf_1: "u~ía", "u~íamos";
    pret_1: "u~í", "u~imos";
    pret_3: "u~ió", "u~ieron";
    fut_1: "u~iré", _;
    cond_3: "u~iría", _;
    subj_1: "u~a", "u~amos";
    subj_2: "u~as", "u~áis";
    subj_3: _, "u~an";
    subj_impf_1: _, "u~iéramos";
    subj_impf_3: "u~iera", _;
    subj_impf_se_3: "u~iese", _;
    subj_fut_3: "u~iere", _;
    vos: "u~ís", "u~ás", "u~ite";
    imperative: "ú~ete", "ú~ase", "u~ámonos", "u~íos", "ú~anse";
    infinitive: "u~irse";
    gerund: "u~iéndose";
    participle_m: "u~ido", _;
    ),
];
