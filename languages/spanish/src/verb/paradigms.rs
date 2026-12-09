//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ar`, `echar`: the stem and `ar`). A stem in two pieces (`~~er`, `conocer`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a conjugation whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~arˇ`: `sonar`).

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem verb_pres_1_sg: \"~- like echar\"`: the slot's cells are `echar`'s table's patterns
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
     $(stem verb_pret_3_sg: $s3:tt;)?
     $(stem participle: $s4:tt;)?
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
    /// Like `echar`: 5,933 words.
    Echar,
    /// Like `realizar`: 912 words.
    Realizar,
    /// Like `curtir`: 252 words.
    Curtir,
    /// Like `conocer`: 201 words.
    Conocer,
    /// Like `sacar`: 164 words.
    Sacar,
    /// Like `meter`: 115 words.
    Meter,
    /// Like `recalentar`: 94 words.
    Recalentar,
    /// Like `desviar`: 79 words.
    Desviar,
    /// Like `instruir`: 70 words.
    Instruir,
    /// Like `sonar`: 52 words.
    Sonar,
    /// Like `situar`: 47 words.
    Situar,
    /// Like `rilarse`: 46 words.
    Rilarse,
    /// Like `incautarse`: 45 words.
    Incautarse,
    /// Like `sentir`: 44 words.
    Sentir,
    /// Like `dirigir`: 40 words.
    Dirigir,
    /// Like `acomodarse`: 37 words.
    Acomodarse,
    /// Like `suponer`: 36 words.
    Suponer,
    /// Like `volar`: 32 words.
    Volar,
    /// Like `rendir`: 30 words.
    Rendir,
    /// Like `quejarse`: 24 words.
    Quejarse,
    /// Like `atipujarse`: 23 words.
    Atipujarse,
    /// Like `escribir`: 22 words.
    Escribir,
    /// Like `reducir`: 22 words.
    Reducir,
    /// Like `convenir`: 21 words.
    Convenir,
    /// Like `recoger`: 18 words.
    Recoger,
    /// Like `trasegar`: 18 words.
    Trasegar,
    /// Like `regodearse`: 17 words.
    Regodearse,
    /// Like `creer`: 17 words.
    Creer,
    /// Like `osificarse`: 14 words.
    Osificarse,
    /// Like `traer`: 13 words.
    Traer,
    /// Like `ahijar`: 13 words.
    Ahijar,
    /// Like `mantener`: 12 words.
    Mantener,
    /// Like `aunar`: 11 words.
    Aunar,
    /// Like `fruncir`: 10 words.
    Fruncir,
    /// Like `revolver`: 10 words.
    Revolver,
    /// Like `mulcer`: 10 words.
    Mulcer,
    /// Like `ceñir`: 10 words.
    Ceñir,
    /// Like `hacer`: 10 words.
    Hacer,
    /// Like `abrir`: 9 words.
    Abrir,
    /// Like `entremeterse`: 9 words.
    Entremeterse,
    /// Like `moler`: 8 words.
    Moler,
    /// Like `trocar`: 8 words.
    Trocar,
    /// Like `refreír`: 8 words.
    Refreír,
    /// Like `resentirse`: 8 words.
    Resentirse,
    /// Like `lucir`: 8 words.
    Lucir,
    /// Like `prever`: 7 words.
    Prever,
    /// Like `mover`: 7 words.
    Mover,
    /// Like `tender`: 6 words.
    Tender,
    /// Like `guiar`: 6 words.
    Guiar,
    /// Like `regir`: 6 words.
    Regir,
    /// Like `seguir`: 6 words.
    Seguir,
    /// Like `tañer`: 6 words.
    Tañer,
    /// Like `enraizar`: 6 words.
    Enraizar,
    /// Like `fosilizarse`: 6 words.
    Fosilizarse,
    /// Like `entecarse`: 6 words.
    Entecarse,
    /// Like `oír`: 6 words.
    Oír,
    /// Like `desdecir`: 6 words.
    Desdecir,
    /// Like `empezar`: 5 words.
    Empezar,
    /// Like `huir`: 5 words.
    Huir,
    /// Like `cocer`: 5 words.
    Cocer,
    /// Like `desvivirse`: 5 words.
    Desvivirse,
    /// Like `cernir`: 5 words.
    Cernir,
    /// Like `salir`: 5 words.
    Salir,
    /// Like `antedecir`: 5 words.
    Antedecir,
    /// Like `saber`: 4 words.
    Saber,
    /// Like `caer`: 4 words.
    Caer,
    /// Like `querer`: 4 words.
    Querer,
    /// Like `forzar`: 4 words.
    Forzar,
    /// Like `adquirir`: 4 words.
    Adquirir,
    /// Like `morir`: 4 words.
    Morir,
    /// Like `inmiscuirse`: 4 words.
    Inmiscuirse,
    /// Like `delinquir`: 4 words.
    Delinquir,
    /// Like `comenzar`: 4 words.
    Comenzar,
    /// Like `dormir`: 3 words.
    Dormir,
    /// Like `andar`: 3 words.
    Andar,
    /// Like `adyacer`: 3 words.
    Adyacer,
    /// Like `argüir`: 3 words.
    Argüir,
    /// Like `jugar`: 3 words.
    Jugar,
    /// Like `valer`: 3 words.
    Valer,
    /// Like `torcer`: 3 words.
    Torcer,
    /// Like `agorar`: 3 words.
    Agorar,
    /// Like `musirse`: 3 words.
    Musirse,
    /// Like `autoconducirse`: 3 words.
    Autoconducirse,
    /// Like `destoserse`: 1 word.
    Destoserse,
    /// Like `ir`: 1 word.
    Ir,
    /// Like `reírse`: 1 word.
    Reírse,
    /// Like `autoimponerse`: 1 word.
    Autoimponerse,
    /// Like `autosatisfacerse`: 1 word.
    Autosatisfacerse,
    /// Like `ingrirse`: 1 word.
    Ingrirse,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 89] = [
        Conjugation::Echar,
        Conjugation::Realizar,
        Conjugation::Curtir,
        Conjugation::Conocer,
        Conjugation::Sacar,
        Conjugation::Meter,
        Conjugation::Recalentar,
        Conjugation::Desviar,
        Conjugation::Instruir,
        Conjugation::Sonar,
        Conjugation::Situar,
        Conjugation::Rilarse,
        Conjugation::Incautarse,
        Conjugation::Sentir,
        Conjugation::Dirigir,
        Conjugation::Acomodarse,
        Conjugation::Suponer,
        Conjugation::Volar,
        Conjugation::Rendir,
        Conjugation::Quejarse,
        Conjugation::Atipujarse,
        Conjugation::Escribir,
        Conjugation::Reducir,
        Conjugation::Convenir,
        Conjugation::Recoger,
        Conjugation::Trasegar,
        Conjugation::Regodearse,
        Conjugation::Creer,
        Conjugation::Osificarse,
        Conjugation::Traer,
        Conjugation::Ahijar,
        Conjugation::Mantener,
        Conjugation::Aunar,
        Conjugation::Fruncir,
        Conjugation::Revolver,
        Conjugation::Mulcer,
        Conjugation::Ceñir,
        Conjugation::Hacer,
        Conjugation::Abrir,
        Conjugation::Entremeterse,
        Conjugation::Moler,
        Conjugation::Trocar,
        Conjugation::Refreír,
        Conjugation::Resentirse,
        Conjugation::Lucir,
        Conjugation::Prever,
        Conjugation::Mover,
        Conjugation::Tender,
        Conjugation::Guiar,
        Conjugation::Regir,
        Conjugation::Seguir,
        Conjugation::Tañer,
        Conjugation::Enraizar,
        Conjugation::Fosilizarse,
        Conjugation::Entecarse,
        Conjugation::Oír,
        Conjugation::Desdecir,
        Conjugation::Empezar,
        Conjugation::Huir,
        Conjugation::Cocer,
        Conjugation::Desvivirse,
        Conjugation::Cernir,
        Conjugation::Salir,
        Conjugation::Antedecir,
        Conjugation::Saber,
        Conjugation::Caer,
        Conjugation::Querer,
        Conjugation::Forzar,
        Conjugation::Adquirir,
        Conjugation::Morir,
        Conjugation::Inmiscuirse,
        Conjugation::Delinquir,
        Conjugation::Comenzar,
        Conjugation::Dormir,
        Conjugation::Andar,
        Conjugation::Adyacer,
        Conjugation::Argüir,
        Conjugation::Jugar,
        Conjugation::Valer,
        Conjugation::Torcer,
        Conjugation::Agorar,
        Conjugation::Musirse,
        Conjugation::Autoconducirse,
        Conjugation::Destoserse,
        Conjugation::Ir,
        Conjugation::Reírse,
        Conjugation::Autoimponerse,
        Conjugation::Autosatisfacerse,
        Conjugation::Ingrirse,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 89] = [
    // Echar: 5,933 words (amar, generar, crear, dar, abandonar, regular).
    conjugation!("echar", 5933, "~ar";
    stem verb_pres_1_sg: "~- like echar";
    stem lemma: "~- like echar";
    stem verb_pret_1_sg: "~- like echar";
    stem verb_pret_3_sg: "~- like echar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~ado", _;
    ),
    // Realizar: 912 words (profundizar, utilizar, realzar, avergonzar, lanzar, alcanzar). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("realizar", 912, "~zar", like Echar;
    stem verb_pres_1_sg: "~- like realizar";
    stem lemma: "~z- like echar";
    stem verb_pret_1_sg: "~- like realizar";
    stem verb_pret_3_sg: "~- like realizar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~zado", _;
    ),
    // Curtir: 252 words (partir, polir, abolir, cumplir, finir, vivir). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("curtir", 252, "~ir", like Echar;
    stem verb_pres_1_sg: "~- like curtir";
    stem lemma: "~- like curtir";
    stem verb_pret_1_sg: "~- like curtir";
    stem verb_pret_3_sg: "~- like curtir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~ido", _;
    ),
    // Conocer: 201 words (conocer, tender, placer, perder, encender, nacer).
    conjugation!("conocer", 201, "~~er";
    stem lemma: "~~- like conocer";
    stem verb_pret_1_sg: "~~- like conocer";
    pres_1: "~z~o", _;
    pres_2: "~~es", _;
    impf_3: derived, _;
    pret_3: "~~ió", "~~ieron";
    subj_1: "~z~a", "~z~amos";
    subj_2: _, "~z~áis";
    subj_impf_1: _, "~~iéramos";
    subj_impf_3: "~~iera", _;
    subj_impf_se_3: "~~iese", _;
    subj_fut_3: "~~iere", _;
    vos: _, "~z~ás", _;
    imperative: "~~e", _, _, _, "~z~an";
    negative_imperative: "~z~as", _, _, _, "~z~an";
    gerund: "~~iendo";
    participle_m: "~~ido", _;
    ),
    // Sacar: 164 words (buscar, sacar, rascar, pecar, tocar, atacar). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("sacar", 164, "~car", like Echar;
    stem verb_pres_1_sg: "~- like sacar";
    stem lemma: "~c- like echar";
    stem verb_pret_1_sg: "~- like sacar";
    stem verb_pret_3_sg: "~- like sacar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~cado", _;
    ),
    // Meter: 115 words (absconder, absorber, her, meter, acceder, beber). Like Curtir, except in 1 cell: impf_3 sg.
    conjugation!("meter", 115, "~er", like Curtir;
    stem lemma: "~- like conocer";
    stem verb_pret_1_sg: "~- like conocer";
    impf_3: derived, _;
    ),
    // Recalentar: 94 words (pensar, quebrar, helar, gobernar, confesar, atestar). Like Conocer, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("recalentar", 94, "~~ar", like Conocer;
    stem verb_pres_1_sg: "~i~- like echar";
    stem lemma: "~~- like echar";
    stem verb_pret_1_sg: "~~- like echar";
    stem verb_pret_3_sg: "~~- like echar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~~ado", _;
    ),
    // Desviar: 79 words (enviar, enfriar, ampliar, aviar, confiar, agriar). Like Curtir, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("desviar", 79, "~iar", like Curtir;
    stem verb_pres_1_sg: "~í- like echar";
    stem lemma: "~i- like echar";
    stem verb_pret_1_sg: "~i- like echar";
    stem verb_pret_3_sg: "~i- like echar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~iado", _;
    ),
    // Instruir: 70 words (construir, destruir, bullir, incluir, excluir, sustituir). Like Curtir, except in 6 cells: subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros.
    conjugation!("instruir", 70, "~ir", like Curtir;
    stem verb_pres_1_sg: "~y- like curtir";
    stem verb_pret_3_sg: "~y- like instruir";
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    ),
    // Sonar: 52 words (sonar, volar, solar, acostar, acordar, probar). Like Echar with `ˇ` after each pattern.
    conjugation!("sonar", 52, "~arˇ", like Echar with "ˇ";
    ),
    // Situar: 47 words (puntuar, continuar, efectuar, actuar, situar, menstruar). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("situar", 47, "~uar", like Echar;
    stem verb_pres_1_sg: "~ú- like echar";
    stem lemma: "~u- like echar";
    stem verb_pret_1_sg: "~u- like echar";
    stem verb_pret_3_sg: "~u- like echar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~uado", _;
    ),
    // Rilarse: 46 words (fijarse, chisparse, ababillarse, agüitarse, refanfinflarse, encapricharse). Like Recalentar, except in 7 cells: impf_3 sg, imperative tu, imperative usted, imperative ustedes, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("rilarse", 46, "~i~arse", like Recalentar;
    stem lemma: "~i~- like rilarse";
    stem verb_pret_1_sg: "~i~- like echar";
    stem verb_pret_3_sg: "~i~- like rilarse";
    impf_3: derived, _;
    imperative: "~í~ate", "~í~ese", _, _, "~í~ense";
    negative_imperative: _, _, derived, derived, _;
    participle_m: "~i~ado", _;
    ),
    // Incautarse: 45 words (llamarse, jambarse, amoratarse, infartarse, autoengañarse, ahorcajarse). Like Conocer, except in 12 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, imperative tu, imperative usted, ….
    conjugation!("incautarse", 45, "~a~arse", like Conocer;
    stem lemma: "~a~- like rilarse";
    stem verb_pret_1_sg: "~a~- like echar";
    stem verb_pret_3_sg: "~a~- like rilarse";
    pres_1: "~a~o", _;
    pres_2: "~a~as", _;
    impf_3: derived, _;
    subj_1: "~a~e", _;
    imperative: "~á~ate", "~á~ese", _, _, "~á~ense";
    negative_imperative: "~a~es", _, derived, derived, "~a~en";
    participle_m: "~a~ado", _;
    ),
    // Sentir: 44 words (mentir, sentir, zaherir, herir, advertir, sugerir). Like Conocer, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("sentir", 44, "~e~ir", like Conocer;
    stem verb_pres_1_sg: "~ie~- like curtir";
    stem lemma: "~e~- like curtir";
    stem verb_pret_1_sg: "~e~- like curtir";
    stem verb_pret_3_sg: "~i~- like curtir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~e~ido", _;
    ),
    // Dirigir: 40 words (urgir, mugir, exigir, fingir, agir, dirigir). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("dirigir", 40, "~gir", like Echar;
    stem verb_pres_1_sg: "~- like dirigir";
    stem lemma: "~g- like curtir";
    stem verb_pret_1_sg: "~g- like curtir";
    stem verb_pret_3_sg: "~- like dirigir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~gido", _;
    ),
    // Acomodarse: 37 words (acodarse, acomodarse, endrogarse, desforzarse, personarse, autocontrolarse). Like Conocer, except in 12 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, imperative tu, imperative usted, ….
    conjugation!("acomodarse", 37, "~o~arse", like Conocer;
    stem lemma: "~o~- like rilarse";
    stem verb_pret_1_sg: "~o~- like echar";
    stem verb_pret_3_sg: "~o~- like rilarse";
    pres_1: "~o~o", _;
    pres_2: "~o~as", _;
    impf_3: derived, _;
    subj_1: "~o~e", _;
    imperative: "~ó~ate", "~ó~ese", _, _, "~ó~ense";
    negative_imperative: "~o~es", _, derived, derived, "~o~en";
    participle_m: "~o~ado", _;
    ),
    // Suponer: 36 words (poner, yuxtaponer, imponer, suponer, exponer, posponer). Like Echar, except in 23 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, ….
    conjugation!("suponer", 36, "~oner", like Echar;
    stem lemma: "~on- like conocer";
    pres_1: "~ongo", _;
    pres_2: "~ones", _;
    impf_3: derived, _;
    pret_1: "~use", "~usimos";
    pret_3: "~uso", "~usieron";
    fut_1: "~ondré", _;
    cond_3: "~ondría", _;
    subj_1: "~onga", "~ongamos";
    subj_2: _, "~ongáis";
    subj_impf_1: _, "~usiéramos";
    subj_impf_3: "~usiera", _;
    subj_impf_se_3: "~usiese", _;
    subj_fut_3: "~usiere", _;
    vos: _, "~ongás", _;
    imperative: "~ón", _, _, _, "~ongan";
    negative_imperative: "~ongas", _, _, _, "~ongan";
    gerund: "~oniendo";
    participle_m: "~uesto", _;
    ),
    // Volar: 32 words (soltar, encontrar, demostrar, soñar, mostrar, soldar). Like Acomodarse, except in 7 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("volar", 32, "~o~ar", like Acomodarse;
    stem verb_pres_1_sg: "~ue~- like echar";
    stem lemma: "~o~- like echar";
    stem verb_pret_3_sg: "~o~- like echar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    ),
    // Rendir: 30 words (pedir, servir, despedir, vestir, investir, medir). Like Sentir, except in 3 cells: subj_3 sg, imperative usted, negative_imperative usted.
    conjugation!("rendir", 30, "~e~ir", like Sentir;
    stem verb_pres_1_sg: "~i~- like curtir";
    subj_3: derived, _;
    imperative: _, derived, _, _, _;
    negative_imperative: _, derived, _, _, _;
    ),
    // Quejarse: 24 words (quejarse, querellarse, despertarse, pegarse, autocremarse, afiebrarse). Like Conocer, except in 12 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, imperative tu, imperative usted, ….
    conjugation!("quejarse", 24, "~e~arse", like Conocer;
    stem lemma: "~e~- like rilarse";
    stem verb_pret_1_sg: "~e~- like echar";
    stem verb_pret_3_sg: "~e~- like rilarse";
    pres_1: "~e~o", _;
    pres_2: "~e~as", _;
    impf_3: derived, _;
    subj_1: "~e~e", _;
    imperative: "~é~ate", "~é~ese", _, _, "~é~ense";
    negative_imperative: "~e~es", _, derived, derived, "~e~en";
    participle_m: "~e~ado", _;
    ),
    // Atipujarse: 23 words (acalenturarse, emputarse, confabularse, autoinculparse, enfurruñarse, despreocuparse). Like Conocer, except in 12 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, imperative tu, imperative usted, ….
    conjugation!("atipujarse", 23, "~u~arse", like Conocer;
    stem lemma: "~u~- like rilarse";
    stem verb_pret_1_sg: "~u~- like echar";
    stem verb_pret_3_sg: "~u~- like rilarse";
    pres_1: "~u~o", _;
    pres_2: "~u~as", _;
    impf_3: derived, _;
    subj_1: "~u~e", _;
    imperative: "~ú~ate", "~ú~ese", _, _, "~ú~ense";
    negative_imperative: "~u~es", _, derived, derived, "~u~en";
    participle_m: "~u~ado", _;
    ),
    // Escribir: 22 words (escribir, describir, inscribir, transcribir, prescribir, proscribir). Like Echar, except in 11 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("escribir", 22, "~bir", like Echar;
    stem verb_pres_1_sg: "~b- like curtir";
    stem lemma: "~b- like curtir";
    stem verb_pret_1_sg: "~b- like curtir";
    stem verb_pret_3_sg: "~b- like curtir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~to|~pto", "~tos|~ptos";
    participle_f: "~ta|~pta", "~tas|~ptas";
    ),
    // Reducir: 22 words (traducir, producir, reducir, conducir, introducir, inducir). Like Echar, except in 19 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_3 sg, pret_3 pl, subj_1 sg, ….
    conjugation!("reducir", 22, "~cir", like Echar;
    stem lemma: "~c- like curtir";
    stem verb_pret_1_sg: "~- like reducir";
    pres_1: "~zco", _;
    pres_2: "~ces", _;
    impf_3: derived, _;
    pret_3: "~jo", "~jeron";
    subj_1: "~zca", "~zcamos";
    subj_2: _, "~zcáis";
    subj_impf_1: _, "~jéramos";
    subj_impf_3: "~jera", _;
    subj_impf_se_3: "~jese", _;
    subj_fut_3: "~jere", _;
    vos: _, "~zcás", _;
    imperative: "~ce", _, _, _, "~zcan";
    negative_imperative: "~zcas", _, _, _, "~zcan";
    gerund: "~ciendo";
    participle_m: "~cido", _;
    ),
    // Convenir: 21 words (devenir, venir, intervenir, avenir, revenir, convenir). Like Sentir, except in 14 cells: pres_1 sg, pret_1 sg, pret_1 pl, pret_3 sg, fut_1 sg, cond_3 sg, ….
    conjugation!("convenir", 21, "~e~ir", like Sentir;
    pres_1: "~e~go", _;
    pret_1: "~i~e", "~i~imos";
    pret_3: "~i~o", _;
    fut_1: "~e~dré", _;
    cond_3: "~e~dría", _;
    subj_1: "~e~ga", "~e~gamos";
    subj_2: _, "~e~gáis";
    vos: _, "~e~gás", _;
    imperative: "~é~", _, _, _, "~e~gan";
    negative_imperative: "~e~gas", _, _, _, "~e~gan";
    ),
    // Recoger: 18 words (proteger, coger, recoger, escoger, acoger, emerger). Like Dirigir, except in 1 cell: impf_3 sg.
    conjugation!("recoger", 18, "~ger", like Dirigir;
    stem lemma: "~g- like conocer";
    stem verb_pret_1_sg: "~g- like conocer";
    impf_3: derived, _;
    ),
    // Trasegar: 18 words (negar, renegar, fregar, regar, segar, sosegar). Like Echar with `ˇ` after each pattern, except in 8 cells: pret_1 sg, subj_1 sg, subj_1 pl, subj_2 pl, vos subj, imperative ustedes, ….
    conjugation!("trasegar", 18, "~arˇ", like Echar with "ˇ";
    pret_1: "~uéˇ", _;
    subj_1: "~ueˇ", "~uemosˇ";
    subj_2: _, "~uéisˇ";
    vos: _, "~uésˇ", _;
    imperative: _, _, _, _, "~uenˇ";
    negative_imperative: "~uesˇ", _, _, _, "~uenˇ";
    ),
    // Regodearse: 17 words (carcajearse, petatearse, autobombearse, regodearse, mamonearse, cachiporrearse). Like Recalentar with `` after each pattern (`se` after r), except in 12 cells: pres_1 sg, pres_2 sg, subj_1 sg, vos imp, imperative tu, imperative usted, ….
    conjugation!("regodearse", 17, "~~arse", like Recalentar with "", "se" after "r";
    pres_1: "~~o", _;
    pres_2: "~~as", _;
    subj_1: "~~e", _;
    vos: _, _, "~~ate";
    imperative: "~éat~", "~é~se", "~~émonos", "~~aos", "~é~nse";
    negative_imperative: "~~es", _, _, _, "~~en";
    gerund: "~~ándose";
    ),
    // Creer: 17 words (peer, creer, leer, veer, seer, roer). Like Meter, except in 9 cells: pret_1 pl, pret_3 sg, pret_3 pl, subj_impf_1 pl, subj_impf_3 sg, subj_impf_se_3 sg, ….
    conjugation!("creer", 17, "~er", like Meter;
    pret_1: _, "~ímos";
    pret_3: "~yó", "~yeron";
    subj_impf_1: _, "~yéramos";
    subj_impf_3: "~yera", _;
    subj_impf_se_3: "~yese", _;
    subj_fut_3: "~yere", _;
    gerund: "~yendo";
    participle_m: "~ído", _;
    ),
    // Osificarse: 14 words (gelificarse, automedicarse, autocalificarse, autoaplicarse, osificarse, autoidentificarse). Like Echar, except in 12 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, imperative tu, imperative usted, ….
    conjugation!("osificarse", 14, "~icarse", like Echar;
    stem lemma: "~ic- like rilarse";
    stem verb_pret_1_sg: "~i- like sacar";
    stem verb_pret_3_sg: "~i- like osificarse";
    pres_1: "~ico", _;
    pres_2: "~icas", _;
    impf_3: derived, _;
    subj_1: "~ique", _;
    imperative: "~ícate", "~íquese", _, _, "~íquense";
    negative_imperative: "~iques", _, derived, derived, "~iquen";
    participle_m: "~icado", _;
    ),
    // Traer: 13 words (traer, contraer, atraer, extraer, substraer, abstraer). Like Creer, except in 14 cells: pret_1 sg, pret_1 pl, pret_3 sg, pret_3 pl, subj_1 pl, subj_2 pl, ….
    conjugation!("traer", 13, "~er", like Creer;
    stem verb_pres_1_sg: "~- like traer";
    pret_1: "~je", "~jimos";
    pret_3: "~jo", "~jeron";
    subj_1: _, "~igamos";
    subj_2: _, "~igáis";
    subj_3: derived, _;
    subj_impf_1: _, "~jéramos";
    subj_impf_3: "~jera", _;
    subj_impf_se_3: "~jese", _;
    subj_fut_3: "~jere", _;
    vos: _, "~igás", _;
    imperative: _, derived, _, _, _;
    negative_imperative: _, derived, _, _, _;
    ),
    // Ahijar: 13 words (prohijar, descafeinar, aislar, amohinar, ahijar, airar). Like Rilarse, except in 7 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("ahijar", 13, "~i~ar", like Rilarse;
    stem verb_pres_1_sg: "~í~- like echar";
    stem lemma: "~i~- like echar";
    stem verb_pret_3_sg: "~i~- like echar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    ),
    // Mantener: 12 words (tener, sostener, obtener, detener, mantener, retener). Like Echar, except in 23 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, ….
    conjugation!("mantener", 12, "~ener", like Echar;
    stem lemma: "~en- like conocer";
    pres_1: "~engo", _;
    pres_2: "~ienes", _;
    impf_3: derived, _;
    pret_1: "~uve", "~uvimos";
    pret_3: "~uvo", "~uvieron";
    fut_1: "~endré", _;
    cond_3: "~endría", _;
    subj_1: "~enga", "~engamos";
    subj_2: _, "~engáis";
    subj_impf_1: _, "~uviéramos";
    subj_impf_3: "~uviera", _;
    subj_impf_se_3: "~uviese", _;
    subj_fut_3: "~uviere", _;
    vos: _, "~engás", _;
    imperative: "~én", _, _, _, "~engan";
    negative_imperative: "~engas", _, _, _, "~engan";
    gerund: "~eniendo";
    participle_m: "~enido", _;
    ),
    // Aunar: 11 words (aunar, rehusar, ahumar, maullar, aupar, aullar). Like Atipujarse, except in 7 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("aunar", 11, "~u~ar", like Atipujarse;
    stem verb_pres_1_sg: "~ú~- like echar";
    stem lemma: "~u~- like echar";
    stem verb_pret_3_sg: "~u~- like echar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    ),
    // Fruncir: 10 words (zurcir, uncir, surcir, esparcir, resarcir, fruncir). Like Reducir, except in 6 cells: subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros.
    conjugation!("fruncir", 10, "~cir", like Reducir;
    stem verb_pres_1_sg: "~- like mulcer";
    stem verb_pret_1_sg: "~c- like curtir";
    stem verb_pret_3_sg: "~- like mulcer";
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    ),
    // Revolver: 10 words (absolver, revolver, resolver, disolver, volver, solver). Like Conocer, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("revolver", 10, "~o~ver", like Conocer;
    stem verb_pres_1_sg: "~ue~v- like curtir";
    stem lemma: "~o~v- like conocer";
    stem verb_pret_1_sg: "~o~v- like conocer";
    stem verb_pret_3_sg: "~o~v- like curtir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~ue~to", _;
    ),
    // Mulcer: 10 words (coercer, vencer, ejercer, convencer, mecer, mulcer). Like Fruncir, except in 1 cell: impf_3 sg.
    conjugation!("mulcer", 10, "~cer", like Fruncir;
    stem lemma: "~c- like conocer";
    stem verb_pret_1_sg: "~c- like conocer";
    impf_3: derived, _;
    ),
    // Ceñir: 10 words (teñir, reñir, ceñir, desteñir, estreñir, astreñir). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("ceñir", 10, "~eñir", like Echar;
    stem verb_pres_1_sg: "~iñ- like curtir";
    stem lemma: "~eñ- like curtir";
    stem verb_pret_1_sg: "~eñ- like curtir";
    stem verb_pret_3_sg: "~iñ- like instruir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~eñido", _;
    ),
    // Hacer: 10 words (hacer, satisfacer, facer, deshacer, rehacer, contrahacer). Like Echar, except in 21 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, ….
    conjugation!("hacer", 10, "~acer", like Echar;
    stem lemma: "~ac- like conocer";
    pres_1: "~ago", _;
    pres_2: "~aces", _;
    impf_3: derived, _;
    pret_1: "~ice", "~icimos";
    pret_3: "~izo", "~icieron";
    subj_1: "~aga", "~agamos";
    subj_2: _, "~agáis";
    subj_impf_1: _, "~iciéramos";
    subj_impf_3: "~iciera", _;
    subj_impf_se_3: "~iciese", _;
    subj_fut_3: "~iciere", _;
    vos: _, "~agás", _;
    imperative: "~az", _, _, _, "~agan";
    negative_imperative: "~agas", _, _, _, "~agan";
    gerund: "~aciendo";
    participle_m: "~echo", _;
    ),
    // Abrir: 9 words (cubrir, abrir, reabrir, descubrir, encubrir, entreabrir). Like Conocer, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("abrir", 9, "~~ir", like Conocer;
    stem verb_pres_1_sg: "~~- like curtir";
    stem lemma: "~~- like curtir";
    stem verb_pret_1_sg: "~~- like curtir";
    stem verb_pret_3_sg: "~~- like curtir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~ie~to", _;
    ),
    // Entremeterse: 9 words (desentenderse, autoabastecerse, entrometerse, entremeterse, autodefenderse, autoreconocerse). Like Sentir, except in 11 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, imperative tu, imperative usted, ….
    conjugation!("entremeterse", 9, "~e~erse", like Sentir;
    stem lemma: "~e~- like entremeterse";
    stem verb_pret_1_sg: "~e~- like conocer";
    stem verb_pret_3_sg: "~e~- like entremeterse";
    pres_1: "~e~o", _;
    pres_2: "~e~es", _;
    impf_3: derived, _;
    subj_1: "~e~a", _;
    imperative: "~é~ete", "~é~ase", _, _, "~é~anse";
    negative_imperative: "~e~as", _, derived, derived, "~e~an";
    ),
    // Moler: 8 words (doler, morder, soler, moler, demoler, remorder). Like Meter with `ˇ` after each pattern.
    conjugation!("moler", 8, "~erˇ", like Meter with "ˇ";
    ),
    // Trocar: 8 words (trocar, trastrocar, clocar, retrocar, destrocar, aclocar). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("trocar", 8, "~ocar", like Echar;
    stem verb_pres_1_sg: "~ue- like sacar";
    stem lemma: "~oc- like echar";
    stem verb_pret_1_sg: "~o- like sacar";
    stem verb_pret_3_sg: "~o- like sacar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~ocado", _;
    ),
    // Refreír: 8 words (reír, freír, sonreír, engreír, desleír, esleír). Like Curtir, except in 12 cells: impf_3 sg, pret_1 sg, pret_1 pl, fut_1 sg, cond_3 sg, subj_3 sg, ….
    conjugation!("refreír", 8, "~eír", like Curtir;
    stem verb_pres_1_sg: "~í- like curtir";
    stem lemma: "~eí- like refreír";
    stem verb_pret_3_sg: "~i- like instruir";
    impf_3: derived, _;
    pret_1: "~eí", "~eímos";
    fut_1: "~eiré", _;
    cond_3: "~eiría", _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~eído", _;
    ),
    // Resentirse: 8 words (resentirse, arrepentirse, descomedirse, autocorregirse, desmedirse, autoelegirse). Like Sentir with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("resentirse", 8, "~e~irse", like Sentir with "", "se" after "r";
    vos: _, _, "~e~ite";
    imperative: "~ié~ete", "~ié~ase", "~i~ámonos", "~e~íos", "~ié~anse";
    gerund: "~i~iéndose";
    ),
    // Lucir: 8 words (lucir, relucir, balbucir, deslucir, enlucir, traslucir). Like Conocer, except in 1 cell: impf_3 sg.
    conjugation!("lucir", 8, "~~ir", like Conocer;
    stem lemma: "~~- like curtir";
    stem verb_pret_1_sg: "~~- like curtir";
    impf_3: derived, _;
    ),
    // Prever: 7 words (ver, ser, prever, entrever, antever, rever). Like Meter, except in 15 cells: pres_1 sg, pres_2 sg, impf_1 sg, impf_1 pl, subj_1 sg, subj_1 pl, ….
    conjugation!("prever", 7, "~er", like Meter;
    pres_1: "~eo", _;
    pres_2: "~és", _;
    impf_1: "~eía", "~eíamos";
    subj_1: "~ea", "~eamos";
    subj_2: _, "~eáis";
    vos: derived, "~eás", derived;
    imperative: "~é", _, _, _, "~ean";
    negative_imperative: "~eas", _, _, _, "~ean";
    participle_m: "~isto", _;
    ),
    // Mover: 7 words (llover, promover, mover, remover, conmover, amover). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("mover", 7, "~over", like Echar;
    stem verb_pres_1_sg: "~uev- like curtir";
    stem lemma: "~ov- like conocer";
    stem verb_pret_1_sg: "~ov- like conocer";
    stem verb_pret_3_sg: "~ov- like curtir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~ovido", _;
    ),
    // Tender: 6 words (discerner, cerner, verter, jerver, herver, jerber). Like Conocer, except in 6 cells: subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, negative_imperative vosotros.
    conjugation!("tender", 6, "~~er", like Conocer;
    stem verb_pres_1_sg: "~i~- like curtir";
    stem verb_pret_3_sg: "~~- like curtir";
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    ),
    // Guiar: 6 words (liar, fiar, criar, guiar, ciar, piar). Like Desviar, except in 7 cells: pres_2 pl, pret_1 sg, pret_3 sg, subj_2 pl, vos ind, vos subj, ….
    conjugation!("guiar", 6, "~iar", like Desviar;
    pres_2: _, "~iais";
    pret_1: "~ie", _;
    pret_3: "~io", _;
    subj_2: _, "~ieis";
    vos: "~ias", "~ies", "~ia";
    ),
    // Regir: 6 words (elegir, corregir, colegir, reelegir, regir, recolegir). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("regir", 6, "~egir", like Echar;
    stem verb_pres_1_sg: "~i- like dirigir";
    stem lemma: "~eg- like curtir";
    stem verb_pret_1_sg: "~eg- like curtir";
    stem verb_pret_3_sg: "~i- like dirigir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~egido", _;
    ),
    // Seguir: 6 words (proseguir, perseguir, seguir, conseguir, subseguir, reseguir). Like Traer, except in 11 cells: pres_2 sg, impf_3 sg, pret_3 sg, pret_3 pl, subj_impf_1 pl, subj_impf_3 sg, ….
    conjugation!("seguir", 6, "~eguir", like Traer;
    stem lemma: "~egu- like curtir";
    stem verb_pret_1_sg: "~egu- like curtir";
    pres_2: "~igues", _;
    impf_3: derived, _;
    pret_3: "~iguió", "~iguieron";
    subj_impf_1: _, "~iguiéramos";
    subj_impf_3: "~iguiera", _;
    subj_impf_se_3: "~iguiese", _;
    subj_fut_3: "~iguiere", _;
    imperative: "~igue", _, _, _, _;
    gerund: "~iguiendo";
    participle_m: "~eguido", _;
    ),
    // Tañer: 6 words (jier, atañer, tañer, empeller, toller, creyer). Like Meter, except in 3 cells: imperative nosotros, negative_imperative nosotros, negative_imperative vosotros.
    conjugation!("tañer", 6, "~er", like Meter;
    stem verb_pret_3_sg: "~- like instruir";
    imperative: _, _, derived, _, _;
    negative_imperative: _, _, derived, derived, _;
    ),
    // Enraizar: 6 words (enraizar, europeizar, arcaizar, descorreizar, judaizar, raizar). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("enraizar", 6, "~izar", like Echar;
    stem verb_pres_1_sg: "~í- like realizar";
    stem lemma: "~iz- like echar";
    stem verb_pret_1_sg: "~i- like realizar";
    stem verb_pret_3_sg: "~i- like realizar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~izado", _;
    ),
    // Fosilizarse: 6 words (fosilizarse, autorrealizarse, autobautizarse, autoanalizarse, autopolinizarse, autoorganizarse). Like Enraizar with `` after each pattern (`se` after n, r), except in 12 cells: pres_1 sg, pres_2 sg, pret_3 pl, subj_1 sg, vos imp, imperative tu, ….
    conjugation!("fosilizarse", 6, "~izarse", like Enraizar with "", "se" after "nr";
    pres_1: "~izo", _;
    pres_2: "~izas", _;
    pret_3: _, "~izaron";
    subj_1: "~ice", _;
    vos: _, _, "~izate";
    imperative: "~ízate", "~ícese", "~icémonos", "~izaos", _;
    negative_imperative: "~ices", _, _, _, "~icen";
    gerund: "~izándose";
    ),
    // Entecarse: 6 words (entecarse, enamoriscarse, autoconvocarse, aborrascarse, descocarse, apuñuscarse). Like Conocer, except in 12 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, imperative tu, imperative usted, ….
    conjugation!("entecarse", 6, "~~carse", like Conocer;
    stem lemma: "~~c- like rilarse";
    stem verb_pret_1_sg: "~~- like sacar";
    stem verb_pret_3_sg: "~~- like osificarse";
    pres_1: "~~co", _;
    pres_2: "~~cas", _;
    impf_3: derived, _;
    subj_1: "~~que", _;
    imperative: "~écat~", "~équ~se", _, _, "~équ~nse";
    negative_imperative: "~~ques", _, derived, derived, "~~quen";
    participle_m: "~~cado", _;
    ),
    // Oír: 6 words (oír, embaír, desvaír, desoír, trasoír, entreoír). Like Instruir, except in 11 cells: pres_1 sg, impf_3 sg, pret_1 pl, subj_1 sg, subj_1 pl, subj_2 pl, ….
    conjugation!("oír", 6, "~ír", like Instruir;
    stem lemma: "~í- like refreír";
    pres_1: "~igo", _;
    impf_3: derived, _;
    pret_1: _, "~ímos";
    subj_1: "~iga", "~igamos";
    subj_2: _, "~igáis";
    vos: _, "~igás", _;
    imperative: _, _, _, _, "~igan";
    negative_imperative: "~igas", _, _, _, "~igan";
    participle_m: "~ído", _;
    ),
    // Desdecir: 6 words (bendecir, maldecir, contradecir, desdecir, predecir, condecir). Like Traer, except in 25 cells: pres_2 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, pret_3 pl, ….
    conjugation!("desdecir", 6, "~ecir", like Traer;
    stem lemma: "~ec- like curtir";
    pres_2: "~ices", _;
    impf_3: derived, _;
    pret_1: "~ije", "~ijimos";
    pret_3: "~ijo", "~ijeron";
    fut_1: "~eciré|~iré", "~eciremos|~iremos";
    fut_2: "~ecirás|~irás", "~eciréis|~iréis";
    fut_3: "~ecirá|~irá", "~ecirán|~irán";
    cond_1: "~eciría|~iría", "~eciríamos|~iríamos";
    cond_2: "~ecirías|~irías", "~eciríais|~iríais";
    cond_3: derived, "~ecirían|~irían";
    subj_impf_1: _, "~ijéramos";
    subj_impf_3: "~ijera", _;
    subj_impf_se_3: "~ijese", _;
    subj_fut_3: "~ijere", _;
    imperative: "~ice", _, _, _, _;
    gerund: "~iciendo";
    participle_m: "~icho", _;
    ),
    // Empezar: 5 words (empezar, tropezar, despezar, entropezar, trompezar). Like Conocer, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("empezar", 5, "~~zar", like Conocer;
    stem verb_pres_1_sg: "~i~- like realizar";
    stem lemma: "~~z- like echar";
    stem verb_pret_1_sg: "~~- like realizar";
    stem verb_pret_3_sg: "~~- like realizar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~~zado", _;
    ),
    // Huir: 5 words (fuir, huir, fluir, fruir, luir). Like Instruir, except in 4 cells: pres_2 pl, pret_1 sg, vos ind, vos imp.
    conjugation!("huir", 5, "~ir", like Instruir;
    pres_2: _, "~is";
    pret_1: "~i", _;
    vos: "~is", _, "~i";
    ),
    // Cocer: 5 words (cocer, escocer, recocer, descocer, precocer). Like Echar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("cocer", 5, "~ocer", like Echar;
    stem verb_pres_1_sg: "~ue- like mulcer";
    stem lemma: "~oc- like conocer";
    stem verb_pret_1_sg: "~oc- like conocer";
    stem verb_pret_3_sg: "~o- like mulcer";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~ocido", _;
    ),
    // Desvivirse: 5 words (desvivirse, autodefinirse, autodescribirse, autoexigirse, autopercibirse). Like Rendir, except in 7 cells: impf_3 sg, imperative tu, imperative usted, imperative ustedes, negative_imperative nosotros, negative_imperative vosotros, ….
    conjugation!("desvivirse", 5, "~i~irse", like Rendir;
    stem lemma: "~i~- like resentirse";
    stem verb_pret_1_sg: "~i~- like curtir";
    stem verb_pret_3_sg: "~i~- like entremeterse";
    impf_3: derived, _;
    imperative: "~í~ete", "~í~ase", _, _, "~í~anse";
    negative_imperative: _, _, derived, derived, _;
    participle_m: "~i~ido", _;
    ),
    // Cernir: 5 words (concernir, discernir, cernir, hendir, interserir). Like Sentir, except in 3 cells: imperative nosotros, negative_imperative nosotros, negative_imperative vosotros.
    conjugation!("cernir", 5, "~e~ir", like Sentir;
    stem verb_pret_3_sg: "~e~- like curtir";
    imperative: _, _, derived, _, _;
    negative_imperative: _, _, derived, derived, _;
    ),
    // Salir: 5 words (salir, asir, desasir, sobresalir, resalir). Like Curtir, except in 11 cells: pres_1 sg, fut_1 sg, cond_3 sg, subj_1 sg, subj_1 pl, subj_2 pl, ….
    conjugation!("salir", 5, "~ir", like Curtir;
    pres_1: "~go", _;
    fut_1: "~dré", _;
    cond_3: "~dría", _;
    subj_1: "~ga", "~gamos";
    subj_2: _, "~gáis";
    vos: _, "~gás", _;
    imperative: "~", _, _, _, "~gan";
    negative_imperative: "~gas", _, _, _, "~gan";
    ),
    // Antedecir: 5 words (decir, antedecir, redecir, interdecir, entredecir). Like Desdecir, except in 12 cells: fut_1 sg, fut_1 pl, fut_2 sg, fut_2 pl, fut_3 sg, fut_3 pl, ….
    conjugation!("antedecir", 5, "~ecir", like Desdecir;
    fut_1: "~iré", derived;
    fut_2: derived, derived;
    fut_3: derived, derived;
    cond_1: derived, derived;
    cond_2: derived, derived;
    cond_3: "~iría", derived;
    ),
    // Saber: 4 words (saber, caber, haber, resaber). Like Echar, except in 23 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, ….
    conjugation!("saber", 4, "~aber", like Echar;
    stem lemma: "~ab- like conocer";
    pres_1: "~é", _;
    pres_2: "~abes", _;
    impf_3: derived, _;
    pret_1: "~upe", "~upimos";
    pret_3: "~upo", "~upieron";
    fut_1: "~abré", _;
    cond_3: "~abría", _;
    subj_1: "~epa", "~epamos";
    subj_2: _, "~epáis";
    subj_impf_1: _, "~upiéramos";
    subj_impf_3: "~upiera", _;
    subj_impf_se_3: "~upiese", _;
    subj_fut_3: "~upiere", _;
    vos: _, "~epás", _;
    imperative: "~abe", _, _, _, "~epan";
    negative_imperative: "~epas", _, _, _, "~epan";
    gerund: "~abiendo";
    participle_m: "~abido", _;
    ),
    // Caer: 4 words (caer, raer, recaer, decaer). Like Creer, except in 6 cells: subj_1 pl, subj_2 pl, subj_3 sg, vos subj, imperative usted, negative_imperative usted.
    conjugation!("caer", 4, "~er", like Creer;
    stem verb_pres_1_sg: "~- like traer";
    subj_1: _, "~igamos";
    subj_2: _, "~igáis";
    subj_3: derived, _;
    vos: _, "~igás", _;
    imperative: _, derived, _, _, _;
    negative_imperative: _, derived, _, _, _;
    ),
    // Querer: 4 words (querer, malquerer, bienquerer, desquerer). Like Echar, except in 19 cells: impf_3 sg, pret_1 sg, pret_1 pl, pret_3 sg, pret_3 pl, fut_1 sg, ….
    conjugation!("querer", 4, "~erer", like Echar;
    stem verb_pres_1_sg: "~ier- like curtir";
    stem lemma: "~er- like conocer";
    impf_3: derived, _;
    pret_1: "~ise", "~isimos";
    pret_3: "~iso", "~isieron";
    fut_1: "~erré", _;
    cond_3: "~erría", _;
    subj_1: _, "~eramos";
    subj_2: _, "~eráis";
    subj_3: derived, _;
    subj_impf_1: _, "~isiéramos";
    subj_impf_3: "~isiera", _;
    subj_impf_se_3: "~isiese", _;
    subj_fut_3: "~isiere", _;
    vos: _, "~erás", _;
    imperative: _, derived, _, _, _;
    negative_imperative: _, derived, _, _, _;
    gerund: "~eriendo";
    participle_m: "~erido", _;
    ),
    // Forzar: 4 words (almorzar, forzar, esforzar, reforzar). Like Conocer, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("forzar", 4, "~o~zar", like Conocer;
    stem verb_pres_1_sg: "~ue~- like realizar";
    stem lemma: "~o~z- like echar";
    stem verb_pret_1_sg: "~o~- like realizar";
    stem verb_pret_3_sg: "~o~- like realizar";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~o~zado", _;
    ),
    // Adquirir: 4 words (adquirir, inquirir, perquirir, readquirir). Like Abrir, except in 4 cells: subj_3 sg, imperative usted, negative_imperative usted, participle_m sg.
    conjugation!("adquirir", 4, "~~ir", like Abrir;
    stem verb_pres_1_sg: "~e~- like curtir";
    subj_3: derived, _;
    imperative: _, derived, _, _, _;
    negative_imperative: _, derived, _, _, _;
    participle_m: "~~ido", _;
    ),
    // Morir: 4 words (morir, premorir, desmorir, entremorir). Like Volar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("morir", 4, "~o~ir", like Volar;
    stem verb_pres_1_sg: "~ue~- like curtir";
    stem lemma: "~o~- like curtir";
    stem verb_pret_1_sg: "~o~- like curtir";
    stem verb_pret_3_sg: "~u~- like curtir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~ue~to", _;
    ),
    // Inmiscuirse: 4 words (autodestruirse, inmiscuirse, autoexcluirse, autoconstruirse). Like Echar, except in 21 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_3 sg, pret_3 pl, subj_1 sg, ….
    conjugation!("inmiscuirse", 4, "~uirse", like Echar;
    stem lemma: "~u- like resentirse";
    stem verb_pret_1_sg: "~u- like curtir";
    pres_1: "~uyo", _;
    pres_2: "~uyes", _;
    impf_3: derived, _;
    pret_3: "~uyó", "~uyeron";
    subj_1: "~uya", "~uyamos";
    subj_2: _, "~uyáis";
    subj_impf_1: _, "~uyéramos";
    subj_impf_3: "~uyera", _;
    subj_impf_se_3: "~uyese", _;
    subj_fut_3: "~uyere", _;
    vos: _, "~uyás", _;
    imperative: "~úyete", "~úyase", "~uyámonos", _, "~úyanse";
    negative_imperative: "~uyas", _, _, _, "~uyan";
    gerund: "~uyéndose";
    participle_m: "~uido", _;
    ),
    // Delinquir: 4 words (delinquir, derelinquir, jaquir, derrelinquir). Like Sacar, except in 18 cells: pres_2 sg, impf_3 sg, pret_3 sg, pret_3 pl, subj_1 sg, subj_1 pl, ….
    conjugation!("delinquir", 4, "~quir", like Sacar;
    stem lemma: "~qu- like curtir";
    stem verb_pret_1_sg: "~qu- like curtir";
    pres_2: "~ques", _;
    impf_3: derived, _;
    pret_3: "~quió", "~quieron";
    subj_1: "~ca", "~camos";
    subj_2: _, "~cáis";
    subj_impf_1: _, "~quiéramos";
    subj_impf_3: "~quiera", _;
    subj_impf_se_3: "~quiese", _;
    subj_fut_3: "~quiere", _;
    vos: _, "~cás", _;
    imperative: "~que", _, _, _, "~can";
    negative_imperative: "~cas", _, _, _, "~can";
    gerund: "~quiendo";
    participle_m: "~quido", _;
    ),
    // Comenzar: 4 words (comenzar, enlenzar, recomenzar, encomenzar). Like Realizar with `ˇ` after each pattern.
    conjugation!("comenzar", 4, "~zarˇ", like Realizar with "ˇ";
    ),
    // Dormir: 3 words (dormir, adormir, maldormir). Like Morir, except in 1 cell: participle_m sg.
    conjugation!("dormir", 3, "~o~ir", like Morir;
    participle_m: "~o~ido", _;
    ),
    // Andar: 3 words (estar, andar, desandar). Like Echar, except in 8 cells: pret_1 sg, pret_1 pl, pret_3 sg, pret_3 pl, subj_impf_1 pl, subj_impf_3 sg, ….
    conjugation!("andar", 3, "~ar", like Echar;
    pret_1: "~uve", "~uvimos";
    pret_3: "~uvo", "~uvieron";
    subj_impf_1: _, "~uviéramos";
    subj_impf_3: "~uviera", _;
    subj_impf_se_3: "~uviese", _;
    subj_fut_3: "~uviere", _;
    ),
    // Adyacer: 3 words (yacer, subyacer, adyacer). Like Mulcer, except in 11 cells: pres_1 sg, subj_1 sg, subj_1 pl, subj_2 sg, subj_2 pl, subj_3 pl, ….
    conjugation!("adyacer", 3, "~cer", like Mulcer;
    pres_1: "~zco|~zgo|~go", _;
    subj_1: "~zca|~zga|~ga", "~zcamos|~zgamos|~gamos";
    subj_2: "~zcas|~zgas|~gas|~zcás|~zgás", "~zcáis|~zgáis|~gáis";
    subj_3: _, "~zcan|~zgan|~gan";
    vos: _, "~gás", _;
    imperative: "~ce|~z", _, _, _, derived;
    negative_imperative: "~zcas|~zgas|~gas", _, _, _, derived;
    ),
    // Argüir: 3 words (argüir, reargüir, redargüir). Like Inmiscuirse, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("argüir", 3, "~üir", like Inmiscuirse;
    stem verb_pres_1_sg: "~uy- like curtir";
    stem lemma: "~ü- like curtir";
    stem verb_pret_1_sg: "~ü- like curtir";
    stem verb_pret_3_sg: "~uy- like instruir";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~üido", _;
    ),
    // Jugar: 3 words (jugar, rejugar, sobrejugar). Like Recalentar, except in 11 cells: pres_1 sg, pres_2 sg, pret_1 sg, subj_1 sg, subj_1 pl, subj_2 pl, ….
    conjugation!("jugar", 3, "~~ar", like Recalentar;
    pres_1: "~e~o", _;
    pres_2: "~e~as", _;
    pret_1: "~~ué", _;
    subj_1: "~e~ue", "~~uemos";
    subj_2: _, "~~uéis";
    vos: _, "~~ués", _;
    imperative: "~e~a", _, _, _, "~e~uen";
    negative_imperative: "~e~ues", _, _, _, "~e~uen";
    ),
    // Valer: 3 words (valer, equivaler, prevaler). Like Salir, except in 2 cells: impf_3 sg, imperative tu.
    conjugation!("valer", 3, "~er", like Salir;
    stem lemma: "~- like conocer";
    impf_3: derived, _;
    imperative: "~e", _, _, _, _;
    ),
    // Torcer: 3 words (torcer, retorcer, destorcer). Like Forzar, except in 8 cells: impf_3 sg, subj_3 sg, imperative usted, imperative nosotros, negative_imperative usted, negative_imperative nosotros, ….
    conjugation!("torcer", 3, "~o~cer", like Forzar;
    stem verb_pres_1_sg: "~ue~- like mulcer";
    stem lemma: "~o~c- like conocer";
    stem verb_pret_1_sg: "~o~c- like conocer";
    stem verb_pret_3_sg: "~o~- like mulcer";
    impf_3: derived, _;
    subj_3: derived, _;
    imperative: _, derived, derived, _, _;
    negative_imperative: _, derived, derived, derived, _;
    participle_m: "~o~cido", _;
    ),
    // Agorar: 3 words (degollar, agorar, regoldar). Like Volar, except in 3 cells: subj_3 sg, imperative usted, negative_imperative usted.
    conjugation!("agorar", 3, "~o~ar", like Volar;
    stem verb_pres_1_sg: "~üe~- like echar";
    subj_3: derived, _;
    imperative: _, derived, _, _, _;
    negative_imperative: _, derived, _, _, _;
    ),
    // Musirse: 3 words (escabullirse, desnutrirse, musirse). Like Morir, except in 12 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, imperative tu, imperative usted, ….
    conjugation!("musirse", 3, "~u~irse", like Morir;
    stem lemma: "~u~- like resentirse";
    stem verb_pret_1_sg: "~u~- like curtir";
    stem verb_pret_3_sg: "~u~- like entremeterse";
    pres_1: "~u~o", _;
    pres_2: "~u~es", _;
    impf_3: derived, _;
    subj_1: "~u~a", _;
    imperative: "~ú~ete", "~ú~ase", _, _, "~ú~anse";
    negative_imperative: "~u~as", _, derived, derived, "~u~an";
    participle_m: "~u~ido", _;
    ),
    // Autoconducirse: 3 words (autorreproducirse, autoconducirse, autoproducirse). Like Echar, except in 21 cells: pres_1 sg, pres_2 sg, impf_3 sg, pret_3 sg, pret_3 pl, subj_1 sg, ….
    conjugation!("autoconducirse", 3, "~ucirse", like Echar;
    stem lemma: "~uc- like resentirse";
    stem verb_pret_1_sg: "~u- like reducir";
    pres_1: "~uzco", _;
    pres_2: "~uces", _;
    impf_3: derived, _;
    pret_3: "~ujo", "~ujeron";
    subj_1: "~uzca", "~uzcamos";
    subj_2: _, "~uzcáis";
    subj_impf_1: _, "~ujéramos";
    subj_impf_3: "~ujera", _;
    subj_impf_se_3: "~ujese", _;
    subj_fut_3: "~ujere", _;
    vos: _, "~uzcás", _;
    imperative: "~úcete", "~úzcase", "~uzcámonos", _, "~úzcanse";
    negative_imperative: "~uzcas", _, _, _, "~uzcan";
    gerund: "~uciéndose";
    participle_m: "~ucido", _;
    ),
    // Destoserse: 1 word (autodisolverse). Like Dormir, except in 11 cells: pres_1 sg, pres_2 sg, impf_3 sg, subj_1 sg, imperative tu, imperative usted, ….
    conjugation!("destoserse", 1, "~o~erse", like Dormir;
    stem lemma: "~o~- like entremeterse";
    stem verb_pret_1_sg: "~o~- like conocer";
    stem verb_pret_3_sg: "~o~- like entremeterse";
    pres_1: "~o~o", _;
    pres_2: "~o~es", _;
    impf_3: derived, _;
    subj_1: "~o~a", _;
    imperative: "~ó~ete", "~ó~ase", _, _, "~ó~anse";
    negative_imperative: "~o~as", _, derived, derived, "~o~an";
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
    subj_2: _, "vayáis";
    subj_impf_1: _, "fuéramos";
    subj_impf_3: "fuera", _;
    subj_impf_se_3: "fuese", _;
    subj_fut_3: "fuere", _;
    vos: _, "vayás", "andá";
    imperative: "ve", _, "vamos|vayamos", "id", "vayan";
    negative_imperative: "vayas", _, _, _, "vayan";
    infinitive: "ir";
    gerund: "yendo";
    participle_m: "ido", _;
    ),
    // Reírse: 1 word (reírse). Like Abrir, except in 17 cells: pres_1 pl, pret_1 pl, pret_3 sg, pret_3 pl, subj_impf_1 pl, subj_impf_3 sg, ….
    conjugation!("reírse", 1, "~~írse", like Abrir;
    pres_1: _, "~~ímos";
    pret_1: _, "~~ímos";
    pret_3: "~~yó", "~~yeron";
    subj_impf_1: _, "~~yéramos";
    subj_impf_3: "~~yera", _;
    subj_impf_se_3: "~~yese", _;
    subj_fut_3: "~~yere", _;
    vos: _, _, "~~íte";
    imperative: "~é~te", "~éas~", "~~ámonos", "~~íos", "~éans~";
    infinitive: "~~írse";
    gerund: "~~yéndose";
    participle_m: "~~ído", _;
    ),
    // Autoimponerse: 1 word (autoimponerse). Like Suponer with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("autoimponerse", 1, "~onerse", like Suponer with "", "se" after "r";
    vos: _, _, "~onete";
    imperative: "~onte", "~óngase", "~ongámonos", "~oneos", "~ónganse";
    gerund: "~oniéndose";
    ),
    // Autosatisfacerse: 1 word (autosatisfacerse). Like Hacer with `` after each pattern (`se` after r), except in 7 cells: vos imp, imperative tu, imperative usted, imperative nosotros, imperative vosotros, imperative ustedes, ….
    conjugation!("autosatisfacerse", 1, "~acerse", like Hacer with "", "se" after "r";
    vos: _, _, "~acete";
    imperative: "~ácete|~azte", "~ágase", "~agámonos", "~aceos", "~áganse";
    gerund: "~aciéndose";
    ),
    // Ingrirse: 1 word (ingrirse). Like Echar, except in 32 cells: pres_1 sg, pres_1 pl, pres_2 sg, pres_2 pl, impf_1 sg, impf_1 pl, ….
    conjugation!("ingrirse", 1, "i~irse", like Echar;
    pres_1: "i~o", "i~imos";
    pres_2: "i~es", "i~ís";
    impf_1: "i~ía", "i~íamos";
    pret_1: "i~í", "i~imos";
    pret_3: "i~ió", "i~ieron";
    fut_1: "i~iré", _;
    cond_3: "i~iría", _;
    subj_1: "i~a", "i~amos";
    subj_2: _, "i~áis";
    subj_impf_1: _, "i~iéramos";
    subj_impf_3: "i~iera", _;
    subj_impf_se_3: "i~iese", _;
    subj_fut_3: "i~iere", _;
    vos: "i~ís", "i~ás", "i~ite";
    imperative: "í~ete", "í~ase", "i~ámonos", "i~íos", "í~anse";
    negative_imperative: "i~as", _, _, _, "i~an";
    infinitive: "i~irse";
    gerund: "i~iéndose";
    participle_m: "i~ido", _;
    ),
];
