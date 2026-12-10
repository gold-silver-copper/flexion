//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~a`, `lingua`: the stem and `a`). A stem in two pieces (`~o~`, `amor`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ˇ`: `cōs`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~a- like lingua\"`: the slot's cells are `lingua`'s table's patterns
/// with `~a` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom` (sg, pl)
/// `gen_` (sg, pl)
/// `dat` (sg, pl)
/// `acc` (sg, pl)
/// `abl` (sg, pl)
/// `voc` (sg, pl)
/// `noun_locative` (sg, pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem gen_sg: $s1:tt;)?
     $(nom: $c0:tt, $c1:tt;)?
     $(gen_: $c2:tt, $c3:tt;)?
     $(dat: $c4:tt, $c5:tt;)?
     $(acc: $c6:tt, $c7:tt;)?
     $(abl: $c8:tt, $c9:tt;)?
     $(voc: $c10:tt, $c11:tt;)?
     $(noun_locative: $c12:tt, $c13:tt;)?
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
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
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

/// An inherent feature's value, as `(feature, value)` by their places.
macro_rules! feature {
    (gender: $v:ident) => {
        (0, crate::Gender::$v as u8)
    };
}

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `lingua`: 3,252 words.
    Lingua,
    /// Like `iugum`: 2,508 words.
    Iugum,
    /// Like `ratiō`: 2,205 words.
    Ratiō,
    /// Like `bannus`: 2,124 words.
    Bannus,
    /// Like `amor`: 855 words.
    Amor,
    /// Like `cōs`: 592 words.
    Cōs,
    /// Like `manus`: 491 words.
    Manus,
    /// Like `lūx`: 326 words.
    Lūx,
    /// Like `fīnis`: 213 words.
    Fīnis,
    /// Like `servitūdō`: 211 words.
    Servitūdō,
    /// Like `lapis`: 193 words.
    Lapis,
    /// Like `metōpion`: 169 words.
    Metōpion,
    /// Like `carmen`: 156 words.
    Carmen,
    /// Like `lēmma`: 141 words.
    Lēmma,
    /// Like `logos`: 140 words.
    Logos,
    /// Like `arma`: 106 words.
    Arma,
    /// Like `commūne`: 106 words.
    Commūne,
    /// Like `arrhenocoetēs`: 101 words.
    Arrhenocoetēs,
    /// Like `aloē`: 84 words.
    Aloē,
    /// Like `dēliciae`: 83 words.
    Dēliciae,
    /// Like `aciēs`: 77 words.
    Aciēs,
    /// Like `prāxis`: 70 words.
    Prāxis,
    /// Like `puer`: 69 words.
    Puer,
    /// Like `apex`: 67 words.
    Apex,
    /// Like `mōlēs`: 59 words.
    Mōlēs,
    /// Like `ambāgēs`: 43 words.
    Ambāgēs,
    /// Like `ager`: 43 words.
    Ager,
    /// Like `hospitālia`: 42 words.
    Hospitālia,
    /// Like `trēsvirī`: 39 words.
    Trēsvirī,
    /// Like `marmor`: 38 words.
    Marmor,
    /// Like `tribūnal`: 33 words.
    Tribūnal,
    /// Like `ōs`: 31 words.
    Ōs,
    /// Like `līmes`: 30 words.
    Līmes,
    /// Like `boreās`: 25 words.
    Boreās,
    /// Like `pars`: 23 words.
    Pars,
    /// Like `corpus`: 22 words.
    Corpus,
    /// Like `lēx`: 21 words.
    Lēx,
    /// Like `lēns`: 21 words.
    Lēns,
    /// Like `elephāns`: 20 words.
    Elephāns,
    /// Like `auctōritās`: 19 words.
    Auctōritās,
    /// Like `canōn`: 19 words.
    Canōn,
    /// Like `genius`: 18 words.
    Genius,
    /// Like `pecten`: 16 words.
    Pecten,
    /// Like `ops`: 16 words.
    Ops,
    /// Like `familiāris`: 15 words.
    Familiāris,
    /// Like `māter`: 15 words.
    Māter,
    /// Like `aegis`: 14 words.
    Aegis,
    /// Like `tripūs`: 13 words.
    Tripūs,
    /// Like `pēs`: 12 words.
    Pēs,
    /// Like `arx`: 11 words.
    Arx,
    /// Like `mōs`: 8 words.
    Mōs,
    /// Like `cornū`: 8 words.
    Cornū,
    /// Like `manna`: 8 words.
    Manna,
    /// Like `tenōn`: 8 words.
    Tenōn,
    /// Like `eusebes`: 7 words.
    Eusebes,
    /// Like `onyx`: 7 words.
    Onyx,
    /// Like `imāgō`: 6 words.
    Imāgō,
    /// Like `frōns`: 6 words.
    Frōns,
    /// Like `specus`: 6 words.
    Specus,
    /// Like `prīnceps`: 6 words.
    Prīnceps,
    /// Like `vulgus`: 6 words.
    Vulgus,
    /// Like `basis`: 5 words.
    Basis,
    /// Like `sāl`: 5 words.
    Sāl,
    /// Like `ellīpsis`: 5 words.
    Ellīpsis,
    /// Like `adamās`: 5 words.
    Adamās,
    /// Like `venter`: 5 words.
    Venter,
    /// Like `plērumque`: 5 words.
    Plērumque,
    /// Like `līchēn`: 5 words.
    Līchēn,
    /// Like `cachrys`: 5 words.
    Cachrys,
    /// Like `aes`: 5 words.
    Aes,
    /// Like `fāta`: 4 words.
    Fāta,
    /// Like `cucumis`: 4 words.
    Cucumis,
    /// Like `caput`: 4 words.
    Caput,
    /// Like `sȳringes`: 4 words.
    Sȳringes,
    /// Like `bes`: 3 words.
    Bes,
    /// Like `magnēs`: 3 words.
    Magnēs,
    /// Like `glīs`: 3 words.
    Glīs,
    /// Like `cherūb`: 3 words.
    Cherūb,
    /// Like `acoetis`: 3 words.
    Acoetis,
    /// Like `canis`: 3 words.
    Canis,
    /// Like `ariēs`: 3 words.
    Ariēs,
    /// Like `aethēr`: 3 words.
    Aethēr,
    /// Like `rēte`: 3 words.
    Rēte,
    /// Like `pepō`: 3 words.
    Pepō,
    /// Like `epulum`: 3 words.
    Epulum,
    /// Like `coitio`: 1 word.
    Coitio,
    /// Like `coefficiens`: 1 word.
    Coefficiens,
    /// Like `coercitio`: 1 word.
    Coercitio,
    /// Like `tetraedrum`: 1 word.
    Tetraedrum,
    /// Like `coniurati`: 1 word.
    Coniurati,
    /// Like `iambicus`: 1 word.
    Iambicus,
    /// Like `ianthis`: 1 word.
    Ianthis,
    /// Like `proneptis`: 1 word.
    Proneptis,
    /// Like `deipara`: 1 word.
    Deipara,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 94] = [
        Declension::Lingua,
        Declension::Iugum,
        Declension::Ratiō,
        Declension::Bannus,
        Declension::Amor,
        Declension::Cōs,
        Declension::Manus,
        Declension::Lūx,
        Declension::Fīnis,
        Declension::Servitūdō,
        Declension::Lapis,
        Declension::Metōpion,
        Declension::Carmen,
        Declension::Lēmma,
        Declension::Logos,
        Declension::Arma,
        Declension::Commūne,
        Declension::Arrhenocoetēs,
        Declension::Aloē,
        Declension::Dēliciae,
        Declension::Aciēs,
        Declension::Prāxis,
        Declension::Puer,
        Declension::Apex,
        Declension::Mōlēs,
        Declension::Ambāgēs,
        Declension::Ager,
        Declension::Hospitālia,
        Declension::Trēsvirī,
        Declension::Marmor,
        Declension::Tribūnal,
        Declension::Ōs,
        Declension::Līmes,
        Declension::Boreās,
        Declension::Pars,
        Declension::Corpus,
        Declension::Lēx,
        Declension::Lēns,
        Declension::Elephāns,
        Declension::Auctōritās,
        Declension::Canōn,
        Declension::Genius,
        Declension::Pecten,
        Declension::Ops,
        Declension::Familiāris,
        Declension::Māter,
        Declension::Aegis,
        Declension::Tripūs,
        Declension::Pēs,
        Declension::Arx,
        Declension::Mōs,
        Declension::Cornū,
        Declension::Manna,
        Declension::Tenōn,
        Declension::Eusebes,
        Declension::Onyx,
        Declension::Imāgō,
        Declension::Frōns,
        Declension::Specus,
        Declension::Prīnceps,
        Declension::Vulgus,
        Declension::Basis,
        Declension::Sāl,
        Declension::Ellīpsis,
        Declension::Adamās,
        Declension::Venter,
        Declension::Plērumque,
        Declension::Līchēn,
        Declension::Cachrys,
        Declension::Aes,
        Declension::Fāta,
        Declension::Cucumis,
        Declension::Caput,
        Declension::Sȳringes,
        Declension::Bes,
        Declension::Magnēs,
        Declension::Glīs,
        Declension::Cherūb,
        Declension::Acoetis,
        Declension::Canis,
        Declension::Ariēs,
        Declension::Aethēr,
        Declension::Rēte,
        Declension::Pepō,
        Declension::Epulum,
        Declension::Coitio,
        Declension::Coefficiens,
        Declension::Coercitio,
        Declension::Tetraedrum,
        Declension::Coniurati,
        Declension::Iambicus,
        Declension::Ianthis,
        Declension::Proneptis,
        Declension::Deipara,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 94] = [
    // Lingua: 3,252 words (encyclopaedīa, aquila, fābella, abscissa, acicula, guerra).
    declension!("lingua", 3252, "~a";
    stem lemma: "~a- like lingua";
    nom: _, "~ae";
    gen_: "~ae", "~ārum";
    dat: "~ae", "~īs";
    acc: "~am", "~ās";
    abl: "~ā", _;
    noun_locative: "~ae", _;
    ),
    // Iugum: 2,508 words (abomāsum, mīllennium, absinthium, crēdendum, darmstadtium, asȳlum).
    declension!("iugum", 2508, "~um", [gender: Neuter];
    stem lemma: "~um- like lingua";
    stem gen_sg: "~- like iugum";
    abl: _, derived;
    voc: _, derived;
    ),
    // Ratiō: 2,205 words (eurō, sōl, martyr, abaliēnātiō, abdicātiō, ēr).
    declension!("ratiō", 2205, "~";
    stem lemma: "~- like lingua";
    stem gen_sg: "~n- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Bannus: 2,124 words (thēsaurus, abaculus, abacus, acanthus, stylus, citrus). Like Iugum, except in 4 cells: nom sg, nom pl, acc pl, voc sg.
    declension!("bannus", 2124, "~us", [gender: Masculine], like Iugum;
    nom: "~us", "~ī";
    acc: _, "~ōs";
    voc: "~e", _;
    ),
    // Amor: 855 words (abāctor, abbreviātor, abductor, abnegātor, raptor, acceptor).
    declension!("amor", 855, "~o~", [gender: Masculine];
    stem lemma: "~o~- like lingua";
    stem gen_sg: "~ō~- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Cōs: 592 words (cōs, abbās, servitūs, kadamitās, dōs, acerbitās).
    declension!("cōs", 592, "~ˇ";
    stem lemma: "~ˇ- like lingua";
    stem gen_sg: "~t- like cōs";
    abl: _, derived;
    voc: _, derived;
    ),
    // Manus: 491 words (cōnsēnsus, apparātus, senātus, foetus, nexus, afflātus).
    declension!("manus", 491, "~us", [gender: Masculine];
    stem lemma: "~us- like lingua";
    nom: _, "~ūs";
    gen_: "~ūs", "~uum";
    dat: "~uī", "~ibus";
    acc: "~um", "~ūs";
    abl: "~ū", _;
    noun_locative: "~ī", _;
    ),
    // Lūx: 326 words (lynx, hallux, generātrīx, mātrīx, lūx, appendix).
    declension!("lūx", 326, "~x";
    stem lemma: "~x- like lingua";
    stem gen_sg: "~c- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Fīnis: 213 words (pēnis, apotheōsis, avis, thesis, nāvis, vermis).
    declension!("fīnis", 213, "~is";
    stem lemma: "~is- like lingua";
    stem gen_sg: "~- like fīnis";
    abl: _, derived;
    voc: _, derived;
    noun_locative: _, derived;
    ),
    // Servitūdō: 211 words (servitūdō, virgō, libīdō, cupīdō, hirūdō, virāgō). Like Ratiō with `ˇ` after each pattern.
    declension!("servitūdō", 211, "~ˇ", [gender: Feminine], like Ratiō with "ˇ";
    ),
    // Lapis: 193 words (pȳramis, laus, clītoris, syphilis, achaemenis, palūs).
    declension!("lapis", 193, "~s";
    stem lemma: "~s- like lingua";
    stem gen_sg: "~d- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Metōpion: 169 words (colon, neon, ārgon, xenon, radon, lexicon). Like Puer with `` after each pattern (`on` after ~), except in 3 cells: nom pl, acc sg, acc pl.
    declension!("metōpion", 169, "~on", [gender: Neuter], like Puer with "", "on" after "~";
    nom: _, "~a";
    acc: "~on", "~a";
    ),
    // Carmen: 156 words (abdōmen, lūmen, stāmen, femur, acūmen, ōmen).
    declension!("carmen", 156, "~e~", [gender: Neuter];
    stem lemma: "~e~- like lingua";
    nom: _, "~i~a";
    gen_: "~i~is", "~i~um";
    dat: "~i~ī", "~i~ibus";
    acc: "~e~", "~i~a";
    abl: "~i~e", _;
    ),
    // Lēmma: 141 words (comma, pancreas, cor, smēgma, drāma, anaphysema).
    declension!("lēmma", 141, "~", [gender: Neuter];
    stem lemma: "~- like lingua";
    nom: _, "~ta";
    gen_: "~tis", "~tum";
    dat: "~tī", "~tibus";
    acc: "~", "~ta";
    abl: "~te", _;
    ),
    // Logos: 140 words (chaos, chrȳsos, psōleos, hippodromos, mȳthos, dialectos). Like Bannus, except in 4 cells: nom sg, nom pl, acc sg, noun_locative sg.
    declension!("logos", 140, "~os", like Bannus;
    nom: "~os", "~ī|~oe";
    acc: "~on", _;
    noun_locative: derived, _;
    ),
    // Arma: 106 words (arma, sata, cētera, anaesthēsia, futūra, biblia). Like Lingua, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("arma", 106, "~a", [gender: Neuter], like Lingua;
    nom: _, "~a";
    gen_: _, "~ōrum";
    acc: _, "~a";
    ),
    // Commūne: 106 words (mare, textile, rēptile, conclāve, missile, ināne). Like Fīnis, except in 3 cells: abl pl, voc pl, noun_locative sg.
    declension!("commūne", 106, "~e", [gender: Neuter], like Fīnis;
    stem lemma: "~e- like lingua";
    stem gen_sg: "~- like commūne";
    abl: _, derived;
    voc: _, derived;
    noun_locative: derived, _;
    ),
    // Arrhenocoetēs: 101 words (peltastēs, dynastēs, sophistēs, diabētēs, pyrītēs, hermēs). Like Lingua, except in 5 cells: nom sg, acc sg, abl sg, voc sg, noun_locative sg.
    declension!("arrhenocoetēs", 101, "~ēs", [gender: Masculine], like Lingua;
    nom: "~ēs", _;
    acc: "~ēn", _;
    abl: "~ē", _;
    voc: "~ē", _;
    noun_locative: derived, _;
    ),
    // Aloē: 84 words (apostrophē, hyperbolē, palē, actē, alcē, argyranchē). Like Arrhenocoetēs, except in 2 cells: nom sg, gen sg.
    declension!("aloē", 84, "~ē", [gender: Feminine], like Arrhenocoetēs;
    nom: "~ē", _;
    gen_: "~ēs", _;
    ),
    // Dēliciae: 83 words (hippotoxotae, epulae, exuviae, tenebrae, quadrīgae, dīvitiae). Like Arrhenocoetēs, except in 6 cells: nom sg, gen sg, dat sg, acc sg, abl sg, voc sg.
    declension!("dēliciae", 83, "~ae", like Arrhenocoetēs;
    nom: "~ae", _;
    gen_: derived, _;
    dat: derived, _;
    acc: derived, _;
    abl: derived, _;
    voc: derived, _;
    ),
    // Aciēs: 77 words (diēs, speciēs, seriēs, merīdiēs, rēs, subspeciēs).
    declension!("aciēs", 77, "~ēs", [gender: Feminine];
    stem lemma: "~ēs- like lingua";
    nom: _, "~ēs";
    gen_: "~ēī", "~ērum";
    dat: "~ēī", "~ēbus";
    acc: "~em", "~ēs";
    abl: "~ē", _;
    noun_locative: "~ē", _;
    ),
    // Prāxis: 70 words (analysis, crisis, tūberculōsis, paralysis, hypothesis, synopsis). Like Fīnis, except in 6 cells: nom pl, gen sg, acc sg, abl sg, voc sg, noun_locative sg.
    declension!("prāxis", 70, "~is", [gender: Feminine], like Fīnis;
    nom: _, "~ēs|~eis";
    gen_: "~is|~eōs|~ios", _;
    acc: "~im|~in|~em", _;
    abl: "~ī|~e", _;
    voc: "~is|~i", _;
    noun_locative: derived, _;
    ),
    // Puer: 69 words (puer, vir, līber, tridentiger, armiger, triumvir). Like Bannus, except in 1 cell: noun_locative sg.
    declension!("puer", 69, "~", [gender: Masculine], like Bannus;
    stem lemma: "~- like lingua";
    noun_locative: derived, _;
    ),
    // Apex: 67 words (index, complex, apex, ībex, pollex, iūdex).
    declension!("apex", 67, "~ex";
    stem lemma: "~ex- like lingua";
    stem gen_sg: "~ic- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Mōlēs: 59 words (verrēs, vulpēs, volantēs, acīnacēs, antēs, martēs). Like Fīnis, except in 1 cell: noun_locative sg.
    declension!("mōlēs", 59, "~ēs", like Fīnis;
    stem lemma: "~ēs- like lingua";
    noun_locative: derived, _;
    ),
    // Ambāgēs: 43 words (veterēs, euphrātēs, cinyphēs, ambāgēs, canēs, aborīginēs). Like Mōlēs, except in 2 cells: abl pl, voc pl.
    declension!("ambāgēs", 43, "~ēs", like Mōlēs;
    stem gen_sg: "~- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Ager: 43 words (aper, ager, beber, cancer, onager, diameter).
    declension!("ager", 43, "~e~", [gender: Masculine];
    stem lemma: "~e~- like lingua";
    nom: _, "~~ī";
    gen_: "~~ī", "~~ōrum";
    dat: "~~ō", "~~īs";
    acc: "~~um", "~~ōs";
    abl: "~~ō", _;
    ),
    // Hospitālia: 42 words (vetera, rēgālia, mīlitāria, moenia, penetrālia, tormina). Like Dēliciae, except in 3 cells: nom sg, abl pl, voc pl.
    declension!("hospitālia", 42, "~a", [gender: Neuter], like Dēliciae;
    stem gen_sg: "~- like hospitālia";
    nom: "~a", _;
    abl: _, derived;
    voc: _, derived;
    ),
    // Trēsvirī: 39 words (geminī, līberī, canachēnī, morbillī, hastātī, beātī). Like Dēliciae, except in 3 cells: nom sg, abl pl, voc pl.
    declension!("trēsvirī", 39, "~ī", like Dēliciae;
    stem gen_sg: "~- like trēsvirī";
    nom: "~ī", _;
    abl: _, derived;
    voc: _, derived;
    ),
    // Marmor: 38 words (gas, vēr, lāser, sulfur, sulphur, cadāver). Like Ambāgēs, except in 2 cells: abl pl, voc pl.
    declension!("marmor", 38, "~", [gender: Neuter], like Ambāgēs;
    stem lemma: "~- like lingua";
    stem gen_sg: "~- like vās";
    abl: _, derived;
    voc: _, derived;
    ),
    // Tribūnal: 33 words (mammal, animal, capital, altar, marsūpial, bidental).
    declension!("tribūnal", 33, "~a~", [gender: Neuter];
    stem lemma: "~a~- like lingua";
    nom: _, "~ā~ia";
    gen_: "~ā~is", "~ā~ium";
    dat: "~ā~ī", "~ā~ibus";
    acc: "~a~", "~ā~ia";
    abl: "~ā~ī", _;
    ),
    // Ōs: 31 words (ōs, far, genus, onus, vulnus, opus).
    declension!("ōs", 31, "~ˇ", [gender: Neuter];
    stem lemma: "~ˇ- like lingua";
    stem gen_sg: "~- like ōs";
    abl: _, derived;
    voc: _, derived;
    ),
    // Līmes: 30 words (eques, mīles, stīpes, dīves, āles, hospes).
    declension!("līmes", 30, "~es", [gender: Masculine];
    stem lemma: "~es- like lingua";
    stem gen_sg: "~it- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Boreās: 25 words (mandragorās, catōblepās, palmatiās, galaxiās, aparctiās, amās). Like Lingua, except in 4 cells: nom sg, acc sg, voc sg, noun_locative sg.
    declension!("boreās", 25, "~ās", [gender: Masculine], like Lingua;
    nom: "~ās", _;
    acc: "~ān", _;
    voc: "~ā", _;
    noun_locative: derived, _;
    ),
    // Pars: 23 words (ars, urbs, grȳps, līs, mors, pars). Like Lēmma, except in 2 cells: abl pl, voc pl.
    declension!("pars", 23, "~s", like Lēmma;
    stem lemma: "~s- like lingua";
    stem gen_sg: "~t- like mōlēs";
    abl: _, derived;
    voc: _, derived;
    ),
    // Corpus: 22 words (corpus, lepus, tempus, pectus, decus, nemus).
    declension!("corpus", 22, "~us", [gender: Neuter];
    stem lemma: "~us- like lingua";
    stem gen_sg: "~- like corpus";
    abl: _, derived;
    voc: _, derived;
    noun_locative: _, derived;
    ),
    // Lēx: 21 words (phalanx, oryx, rēx, lēx, larynx, pharynx).
    declension!("lēx", 21, "~x";
    stem lemma: "~x- like lingua";
    stem gen_sg: "~g- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Lēns: 21 words (lēns, accūsāns, dēns, mēns, gēns, octāns). Like Pars with `ˇ` after each pattern.
    declension!("lēns", 21, "~sˇ", like Pars with "ˇ";
    ),
    // Elephāns: 20 words (elephāns, quadrāns, parēns, continēns, benevolēns, ōrāns). Like Auctōritās with `ˇ` after each pattern.
    declension!("elephāns", 20, "~sˇ", like Auctōritās with "ˇ";
    ),
    // Auctōritās: 19 words (cyclōps, thrīps, aetās, ops, arabs, daps). Like Lēmma with `` after each pattern (`s` after ~), except in 3 cells: nom pl, acc sg, acc pl.
    declension!("auctōritās", 19, "~s", like Lēmma with "", "s" after "~";
    nom: _, "~tēs";
    acc: "~tem", "~tēs";
    ),
    // Canōn: 19 words (īcōn, canōn, gnōmōn, amāzōn, halcyōn, artemōn).
    declension!("canōn", 19, "~ō~";
    stem lemma: "~ō~- like lingua";
    stem gen_sg: "~o~- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Genius: 18 words (mercurius, genius, lanius, lūcius, obituārius, corinthius).
    declension!("genius", 18, "~ius", [gender: Masculine];
    nom: "~ius", "~iī";
    gen_: "~iī|~ī", "~iōrum";
    dat: "~iō", "~iīs";
    acc: "~ium", "~iōs";
    abl: "~iō", _;
    voc: "~ī", _;
    ),
    // Pecten: 16 words (hymēn, flāmen, pecten, cornicen, tībīcen, prōflāmen). Like Carmen, except in 2 cells: abl pl, voc pl.
    declension!("pecten", 16, "~e~", [gender: Masculine], like Carmen;
    stem gen_sg: "~i~- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Ops: 16 words (axis, hiems, hērōs, orexis, syntaxis, rīxis). Like Marmor with `` after each pattern (`s` after ~), except in 3 cells: nom pl, acc sg, acc pl.
    declension!("ops", 16, "~s", like Marmor with "", "s" after "~";
    nom: _, "~ēs";
    acc: "~em", "~ēs";
    ),
    // Familiāris: 15 words (ignis, aedīlis, bīlis, gentīlis, familiāris, cōnsulāris). Like Fīnis, except in 2 cells: abl sg, noun_locative sg.
    declension!("familiāris", 15, "~is", like Fīnis;
    abl: "~ī", _;
    noun_locative: derived, _;
    ),
    // Māter: 15 words (accipiter, pater, māter, frāter, dēmētēr, sequester).
    declension!("māter", 15, "~e~";
    stem lemma: "~e~- like lingua";
    stem gen_sg: "~~- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Aegis: 14 words (aegis, chlamys, āclys, persis, bāris, hērōis). Like Lapis, except in 3 cells: abl pl, voc sg, voc pl.
    declension!("aegis", 14, "~s", like Lapis;
    stem gen_sg: "~d- like aegis";
    abl: _, derived;
    voc: "~s|~", derived;
    ),
    // Tripūs: 13 words (octōpūs, apūs, dasypūs, tripūs, cytropūs, lagōpūs).
    declension!("tripūs", 13, "~ūs";
    stem lemma: "~ūs- like lingua";
    stem gen_sg: "~od- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Pēs: 12 words (cornipēs, quadrupēs, pēs, stapēs, tripēs, centipēs).
    declension!("pēs", 12, "~ēs";
    stem lemma: "~ēs- like lingua";
    stem gen_sg: "~ed- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Arx: 11 words (phoenīx, fōx, arx, calx, faux, falx). Like Lūx, except in 2 cells: abl pl, voc pl.
    declension!("arx", 11, "~x", like Lūx;
    stem gen_sg: "~c- like mōlēs";
    abl: _, derived;
    voc: _, derived;
    ),
    // Mōs: 8 words (flōs, rōs, mōs, tellūs, colōs, lepōs).
    declension!("mōs", 8, "~s";
    stem lemma: "~s- like lingua";
    stem gen_sg: "~r- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Cornū: 8 words (cornū, genū, gelū, astū, verū, pecū).
    declension!("cornū", 8, "~ū", [gender: Neuter];
    stem lemma: "~ū- like lingua";
    nom: _, "~ua";
    gen_: "~ūs|~ū", "~uum";
    dat: "~ū|~uī", "~ibus";
    acc: "~ū", "~ua";
    abl: "~ū", _;
    ),
    // Manna: 8 words (ēchō, manna, īdūs, plērīque, plēraque, abanēth). Like Lēmma, except in 7 cells: nom pl, gen sg, gen pl, dat sg, dat pl, acc pl, ….
    declension!("manna", 8, "~", like Lēmma;
    nom: _, "~";
    gen_: "~", "~";
    dat: "~", "~";
    acc: _, "~";
    abl: "~", _;
    ),
    // Tenōn: 8 words (tenōn, horizōn, archōn, scazōn, pteranodōn, poppyzōn).
    declension!("tenōn", 8, "~ō~", [gender: Masculine];
    stem lemma: "~ō~- like lingua";
    stem gen_sg: "~o~t- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Eusebes: 7 words (cynoīdes, erysithales, neuroīdes, eusebes, androsaces, hippomanes). Like Marmor with `` after each pattern (`es` after ~).
    declension!("eusebes", 7, "~es", [gender: Neuter], like Marmor with "", "es" after "~";
    ),
    // Onyx: 7 words (onyx, sardonyx, sardonix, iasponyx, sētonix, callithrix).
    declension!("onyx", 7, "~x";
    stem lemma: "~x- like lingua";
    stem gen_sg: "~ch- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Imāgō: 6 words (homō, sēmihomō, turbō, nōnnēmō, dēsuētūdō, superhomō).
    declension!("imāgō", 6, "~ō";
    stem lemma: "~ō- like lingua";
    stem gen_sg: "~in- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Frōns: 6 words (pōns, sōns, fōns, frōns, mōns, spōns). Like Tenōn with `` after each pattern (`s` after ~), except in 2 cells: gen pl, acc pl.
    declension!("frōns", 6, "~ō~s", like Tenōn with "", "s" after "~";
    gen_: _, "~o~tium";
    acc: _, "~o~tēs|~o~tīs";
    ),
    // Specus: 6 words (lacus, quercus, arcus, tribus, artus, specus). Like Manus, except in 2 cells: dat pl, noun_locative sg.
    declension!("specus", 6, "~us", like Manus;
    dat: _, "~ubus";
    noun_locative: derived, _;
    ),
    // Prīnceps: 6 words (adeps, prīnceps, mūniceps, particeps, manceps, mūriceps). Like Pecten with `` after each pattern (`s` after ~).
    declension!("prīnceps", 6, "~e~s", [gender: Masculine], like Pecten with "", "s" after "~";
    ),
    // Vulgus: 6 words (vīrus, pelagus, vulgus, volgus, waldus, archipelagus). Like Puer with `` after each pattern (`us` after ~), except in 3 cells: nom pl, acc sg, acc pl.
    declension!("vulgus", 6, "~us", like Puer with "", "us" after "~";
    nom: _, "~ē";
    acc: "~us|~um", "~ē";
    ),
    // Basis: 5 words (basis, cannabis, sināpis, fūtis, senāpis). Like Familiāris, except in 2 cells: acc sg, abl sg.
    declension!("basis", 5, "~is", [gender: Feminine], like Familiāris;
    acc: "~im", _;
    abl: "~e|~ī", _;
    ),
    // Sāl: 5 words (sāl, pār, lār, compār, conpār).
    declension!("sāl", 5, "~ā~", [gender: Masculine];
    stem lemma: "~ā~- like lingua";
    stem gen_sg: "~a~- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Ellīpsis: 5 words (ellīpsis, tmēsis, elephantiasis, curis, acroāsis). Like Familiāris, except in 1 cell: acc sg.
    declension!("ellīpsis", 5, "~is", [gender: Feminine], like Familiāris;
    acc: "~in|~im", _;
    ),
    // Adamās: 5 words (elephās, gigās, adamās, androdamās, corybās).
    declension!("adamās", 5, "~ās", [gender: Masculine];
    stem lemma: "~ās- like lingua";
    stem gen_sg: "~ant- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Venter: 5 words (linter, uter, imber, venter, ymber). Like Māter, except in 2 cells: abl pl, voc pl.
    declension!("venter", 5, "~e~", [gender: Masculine], like Māter;
    stem gen_sg: "~~- like mōlēs";
    abl: _, derived;
    voc: _, derived;
    ),
    // Plērumque: 5 words (quantumvīs, plērumque, quantumque, quantulumlibet, quantulumcumque). Like Iugum with `~` after each pattern, except in 1 cell: noun_locative sg.
    declension!("plērumque", 5, "~um~", [gender: Neuter], like Iugum with "~";
    noun_locative: derived, _;
    ),
    // Līchēn: 5 words (līchēn, trītōn, daphnōn, delphīn, ēlacatēn). Like Marmor, except in 4 cells: nom pl, gen sg, acc sg, acc pl.
    declension!("līchēn", 5, "~", [gender: Masculine], like Marmor;
    nom: _, "~es|~ēs";
    gen_: "~os|~is", _;
    acc: "~a|~em", "~as|~ēs";
    ),
    // Cachrys: 5 words (halōs, cachrys, chelys, tribrachys, chrȳsophrys). Like Ops, except in 6 cells: nom pl, gen sg, acc sg, acc pl, abl sg, voc sg.
    declension!("cachrys", 5, "~s", like Ops;
    nom: _, "~es";
    gen_: "~os", _;
    acc: "~m", "~as";
    abl: "~", _;
    voc: "~s|~", _;
    ),
    // Aes: 5 words (jūs, fās, rūs, epos, nefās). Like Mōs, except in 4 cells: nom pl, acc sg, acc pl, noun_locative sg.
    declension!("aes", 5, "~s", [gender: Neuter], like Mōs;
    nom: _, "~ra";
    acc: "~s", "~ra";
    noun_locative: "~rī", _;
    ),
    // Fāta: 4 words (dea, fāta, asina, silvāna). Like Lingua, except in 2 cells: dat pl, noun_locative sg.
    declension!("fāta", 4, "~a", [gender: Feminine], like Lingua;
    dat: _, "~ābus";
    noun_locative: derived, _;
    ),
    // Cucumis: 4 words (cinis, vōmis, pulvis, cucumis).
    declension!("cucumis", 4, "~is", [gender: Masculine];
    stem lemma: "~is- like lingua";
    stem gen_sg: "~er- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Caput: 4 words (caput, occiput, sinciput, capud). Like Carmen, except in 1 cell: acc sg.
    declension!("caput", 4, "~u~", [gender: Neuter], like Carmen;
    stem lemma: "~u~- like lingua";
    acc: "~u~", _;
    ),
    // Sȳringes: 4 words (sȳringes, cēphēnes, carōtides, homēromastīges). Like Hospitālia, except in 4 cells: nom sg, nom pl, dat pl, acc pl.
    declension!("sȳringes", 4, "~es", like Hospitālia;
    nom: "~es", "~es";
    dat: _, "~ibus";
    acc: _, "~as";
    ),
    // Bes: 3 words (as, bes, sēmis).
    declension!("bes", 3, "~", [gender: Masculine];
    stem lemma: "~- like lingua";
    stem gen_sg: "~s- like mōlēs";
    abl: _, derived;
    voc: _, derived;
    ),
    // Magnēs: 3 words (rhīnocerōs, lītotēs, magnēs). Like Lēmma with `` after each pattern (`s` after ~), except in 3 cells: nom pl, acc sg, acc pl.
    declension!("magnēs", 3, "~s", like Lēmma with "", "s" after "~";
    nom: _, "~tēs";
    acc: "~ta|~tem", "~tas|~tēs";
    ),
    // Glīs: 3 words (mūs, vīs, glīs). Like Mōs, except in 2 cells: abl pl, voc pl.
    declension!("glīs", 3, "~s", like Mōs;
    stem gen_sg: "~r- like mōlēs";
    abl: _, derived;
    voc: _, derived;
    ),
    // Cherūb: 3 words (cherūb, seraph, harmagedōn). Like Manna, except in 4 cells: nom pl, gen pl, dat pl, acc pl.
    declension!("cherūb", 3, "~", like Manna;
    nom: _, "~īm";
    gen_: _, "~īm";
    dat: _, "~īm";
    acc: _, "~īm";
    ),
    // Acoetis: 3 words (propolis, phrenēsis, acoetis). Like Fīnis, except in 2 cells: acc sg, noun_locative sg.
    declension!("acoetis", 3, "~is", like Fīnis;
    acc: "~in", _;
    noun_locative: derived, _;
    ),
    // Canis: 3 words (canis, iuvenis, chanis). Like Marmor with `` after each pattern (`is` after ~), except in 3 cells: nom pl, acc sg, acc pl.
    declension!("canis", 3, "~is", [gender: Masculine], like Marmor with "", "is" after "~";
    nom: _, "~ēs";
    acc: "~em", "~ēs";
    ),
    // Ariēs: 3 words (ariēs, pariēs, abiēs).
    declension!("ariēs", 3, "~ēs";
    stem lemma: "~ēs- like lingua";
    stem gen_sg: "~et- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Aethēr: 3 words (āēr, astēr, aethēr).
    declension!("aethēr", 3, "~ē~", [gender: Masculine];
    stem lemma: "~ē~- like lingua";
    nom: _, "~e~ēs";
    gen_: "~e~is", "~e~um";
    dat: "~e~ī", "~e~ibus";
    acc: "~e~a|~e~em", "~e~ēs";
    abl: "~e~e", _;
    ),
    // Rēte: 3 words (rēte, interrēte, lacte). Like Commūne, except in 1 cell: abl sg.
    declension!("rēte", 3, "~e", [gender: Neuter], like Commūne;
    abl: "~e|~ī", _;
    ),
    // Pepō: 3 words (pepō, taxō, mēlopepō).
    declension!("pepō", 3, "~ō", [gender: Masculine];
    stem lemma: "~ō- like lingua";
    stem gen_sg: "~on- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Epulum: 3 words (balneum, epulum, balneolum). Like Puer with `` after each pattern (`um` after ~), except in 3 cells: nom pl, gen pl, acc pl.
    declension!("epulum", 3, "~um", [gender: Neuter], like Puer with "", "um" after "~";
    nom: _, "~ae";
    gen_: _, "~ārum";
    acc: _, "~ās";
    ),
    // Coitio: 1 word (coitio).
    declension!("coitio", 1, "~i~o";
    stem lemma: "~ï~ō- like lingua";
    stem gen_sg: "~ï~ōn- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Coefficiens: 1 word (coefficiens).
    declension!("coefficiens", 1, "~e~e~s";
    stem lemma: "~ë~ē~s- like lingua";
    stem gen_sg: "~ë~e~t- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Coercitio: 1 word (coercitio).
    declension!("coercitio", 1, "~e~o";
    stem lemma: "~ë~ō- like lingua";
    stem gen_sg: "~ë~ōn- like ratiō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Tetraedrum: 1 word (tetraedrum).
    declension!("tetraedrum", 1, "~e~um";
    stem lemma: "~ë~um- like lingua";
    stem gen_sg: "~ë~- like tetraedrum";
    abl: _, derived;
    voc: _, derived;
    ),
    // Coniurati: 1 word (coniurati).
    declension!("coniurati", 1, "~u~a~i";
    stem gen_sg: "~ū~ā~- like trēsvirī";
    nom: "~u~a~i", _;
    abl: _, derived;
    voc: _, derived;
    ),
    // Iambicus: 1 word (iambicus).
    declension!("iambicus", 1, "i~us";
    nom: "ï~us", "ï~ī";
    gen_: "ï~ī", "ï~ōrum";
    dat: "ï~ō", "ï~īs";
    acc: "ï~um", "ï~ōs";
    abl: "ï~ō", _;
    voc: "ï~e", _;
    ),
    // Ianthis: 1 word (ianthis).
    declension!("ianthis", 1, "i~s";
    nom: "ï~s", "ï~dēs";
    gen_: "ï~dis", "ï~dum";
    dat: "ï~dī", "ï~dibus";
    acc: "ï~dem", "ï~dēs";
    abl: "ï~de", _;
    voc: "ï~s", _;
    ),
    // Proneptis: 1 word (proneptis).
    declension!("proneptis", 1, "~o~is";
    stem lemma: "~ŏ~is- like lingua";
    stem gen_sg: "~ŏ~- like mōlēs";
    abl: _, derived;
    voc: _, derived;
    ),
    // Deipara: 1 word (deipara).
    declension!("deipara", 1, "~i~a";
    stem lemma: "~ï~a- like lingua";
    gen_: "~ï~ae", _;
    dat: "~ï~ae", _;
    acc: "~ï~am", _;
    abl: "~ï~ā", _;
    ),
];
