//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~er`, `passer`: the stem and `er`). A stem in two pieces (`~e~er`, `relever`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a conjugation whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~erˇ`: `badger`).

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem verb_pres_1_sg: \"~e- like passer\"`: the slot's cells are `passer`'s table's patterns
/// with `~e` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the conjugation's it is
/// like, or, in a conjugation like no other, derived):
/// `pres_1` (sg, pl)
/// `pres_2` (sg, pl)
/// `pres_3` (sg, pl)
/// `impf_1` (sg, pl)
/// `impf_2` (sg, pl)
/// `impf_3` (sg, pl)
/// `past_1` (sg, pl)
/// `past_2` (sg, pl)
/// `past_3` (sg, pl)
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
/// `imperative` (tu, nous, vous)
/// `infinitive`
/// `participle` (pres, past)
macro_rules! conjugation {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem verb_pres_1_sg: $s0:tt;)?
     $(stem verb_pres_1_pl: $s1:tt;)?
     $(stem verb_: $s2:tt;)?
     $(stem verb_past_1_sg: $s3:tt;)?
     $(stem verb: $s4:tt;)?
     $(stem infinitive: $s5:tt;)?
     $(pres_1: $c0:tt, $c1:tt;)?
     $(pres_2: $c2:tt, $c3:tt;)?
     $(pres_3: $c4:tt, $c5:tt;)?
     $(impf_1: $c6:tt, $c7:tt;)?
     $(impf_2: $c8:tt, $c9:tt;)?
     $(impf_3: $c10:tt, $c11:tt;)?
     $(past_1: $c12:tt, $c13:tt;)?
     $(past_2: $c14:tt, $c15:tt;)?
     $(past_3: $c16:tt, $c17:tt;)?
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
     $(imperative: $c42:tt, $c43:tt, $c44:tt;)?
     $(infinitive: $c45:tt;)?
     $(participle: $c46:tt, $c47:tt;)?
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
    /// Like `passer`: 5,600 words.
    Passer,
    /// Like `badger`: 389 words.
    Badger,
    /// Like `établir`: 314 words.
    Établir,
    /// Like `relever`: 84 words.
    Relever,
    /// Like `rendre`: 57 words.
    Rendre,
    /// Like `appuyer`: 54 words.
    Appuyer,
    /// Like `réduire`: 46 words.
    Réduire,
    /// Like `appeler`: 41 words.
    Appeler,
    /// Like `jeter`: 33 words.
    Jeter,
    /// Like `tenir`: 29 words.
    Tenir,
    /// Like `poindre`: 29 words.
    Poindre,
    /// Like `remettre`: 17 words.
    Remettre,
    /// Like `récupérer`: 15 words.
    Récupérer,
    /// Like `connaître`: 14 words.
    Connaître,
    /// Like `paitre`: 14 words.
    Paitre,
    /// Like `prendre`: 12 words.
    Prendre,
    /// Like `confire`: 12 words.
    Confire,
    /// Like `faire`: 11 words.
    Faire,
    /// Like `rabattre`: 11 words.
    Rabattre,
    /// Like `soustraire`: 10 words.
    Soustraire,
    /// Like `ouvrir`: 10 words.
    Ouvrir,
    /// Like `revêtir`: 10 words.
    Revêtir,
    /// Like `courir`: 10 words.
    Courir,
    /// Like `concevoir`: 9 words.
    Concevoir,
    /// Like `recueillir`: 8 words.
    Recueillir,
    /// Like `sentir`: 7 words.
    Sentir,
    /// Like `dissoudre`: 7 words.
    Dissoudre,
    /// Like `requérir`: 6 words.
    Requérir,
    /// Like `resver`: 6 words.
    Resver,
    /// Like `voir`: 5 words.
    Voir,
    /// Like `valoir`: 5 words.
    Valoir,
    /// Like `enclore`: 5 words.
    Enclore,
    /// Like `pourvoir`: 5 words.
    Pourvoir,
    /// Like `inclure`: 5 words.
    Inclure,
    /// Like `endormir`: 4 words.
    Endormir,
    /// Like `lire`: 4 words.
    Lire,
    /// Like `plaire`: 4 words.
    Plaire,
    /// Like `vouloir`: 4 words.
    Vouloir,
    /// Like `moudre`: 4 words.
    Moudre,
    /// Like `ouïr`: 4 words.
    Ouïr,
    /// Like `accroitre`: 4 words.
    Accroitre,
    /// Like `promouvoir`: 4 words.
    Promouvoir,
    /// Like `asseoir`: 4 words.
    Asseoir,
    /// Like `emboire`: 3 words.
    Emboire,
    /// Like `survivre`: 3 words.
    Survivre,
    /// Like `servir`: 3 words.
    Servir,
    /// Like `fuir`: 3 words.
    Fuir,
    /// Like `rire`: 3 words.
    Rire,
    /// Like `poursuivre`: 3 words.
    Poursuivre,
    /// Like `croire`: 3 words.
    Croire,
    /// Like `rompre`: 3 words.
    Rompre,
    /// Like `bouillir`: 3 words.
    Bouillir,
    /// Like `luire`: 3 words.
    Luire,
    /// Like `haïr`: 1 word.
    Haïr,
    /// Like `arguër`: 1 word.
    Arguër,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 55] = [
        Conjugation::Passer,
        Conjugation::Badger,
        Conjugation::Établir,
        Conjugation::Relever,
        Conjugation::Rendre,
        Conjugation::Appuyer,
        Conjugation::Réduire,
        Conjugation::Appeler,
        Conjugation::Jeter,
        Conjugation::Tenir,
        Conjugation::Poindre,
        Conjugation::Remettre,
        Conjugation::Récupérer,
        Conjugation::Connaître,
        Conjugation::Paitre,
        Conjugation::Prendre,
        Conjugation::Confire,
        Conjugation::Faire,
        Conjugation::Rabattre,
        Conjugation::Soustraire,
        Conjugation::Ouvrir,
        Conjugation::Revêtir,
        Conjugation::Courir,
        Conjugation::Concevoir,
        Conjugation::Recueillir,
        Conjugation::Sentir,
        Conjugation::Dissoudre,
        Conjugation::Requérir,
        Conjugation::Resver,
        Conjugation::Voir,
        Conjugation::Valoir,
        Conjugation::Enclore,
        Conjugation::Pourvoir,
        Conjugation::Inclure,
        Conjugation::Endormir,
        Conjugation::Lire,
        Conjugation::Plaire,
        Conjugation::Vouloir,
        Conjugation::Moudre,
        Conjugation::Ouïr,
        Conjugation::Accroitre,
        Conjugation::Promouvoir,
        Conjugation::Asseoir,
        Conjugation::Emboire,
        Conjugation::Survivre,
        Conjugation::Servir,
        Conjugation::Fuir,
        Conjugation::Rire,
        Conjugation::Poursuivre,
        Conjugation::Croire,
        Conjugation::Rompre,
        Conjugation::Bouillir,
        Conjugation::Luire,
        Conjugation::Haïr,
        Conjugation::Arguër,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 55] = [
    // Passer: 5,600 words (abhorrer, abjurer, absconder, absenter, absorber, abuser).
    conjugation!("passer", 5600, "~er";
    stem verb_pres_1_sg: "~e- like passer";
    stem verb_pres_1_pl: "~- like passer";
    stem verb_: "~e- like passer";
    stem verb_past_1_sg: "~- like passer";
    stem verb: "~er- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~er";
    ),
    // Badger: 389 words (badger, voyager, pécher, accélérer, manager, singer). Like Passer with `ˇ` after each pattern.
    conjugation!("badger", 389, "~erˇ", like Passer with "ˇ";
    ),
    // Établir: 314 words (pleuvoir, avoir, polir, abolir, tapir, approfondir).
    conjugation!("établir", 314, "~ir";
    stem verb_pres_1_sg: "~i- like établir";
    stem verb_pres_1_pl: "~iss- like passer";
    stem verb_: "~isse- like passer";
    stem verb_past_1_sg: "~- like établir";
    stem verb: "~ir- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~ir";
    ),
    // Relever: 84 words (lever, élever, peser, acheter, déchiqueter, celer).
    conjugation!("relever", 84, "~e~er";
    stem verb_pres_1_sg: "~è~e- like passer";
    stem verb_pres_1_pl: "~e~- like passer";
    stem verb_: "~è~e- like passer";
    stem verb_past_1_sg: "~e~- like passer";
    stem verb: "~è~er- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~e~er";
    ),
    // Rendre: 57 words (être, vendre, mordre, descendre, entendre, vaincre).
    conjugation!("rendre", 57, "~re";
    stem verb_pres_1_sg: "~- like rendre";
    stem verb_pres_1_pl: "~- like passer";
    stem verb_: "~e- like passer";
    stem verb_past_1_sg: "~- like rendre";
    stem verb: "~r- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~re";
    ),
    // Appuyer: 54 words (tutoyer, vouvoyer, flyer, nettoyer, employer, appuyer).
    conjugation!("appuyer", 54, "~yer";
    stem verb_pres_1_sg: "~ie- like passer";
    stem verb_pres_1_pl: "~y- like passer";
    stem verb_: "~ie- like passer";
    stem verb_past_1_sg: "~y- like passer";
    stem verb: "~ier- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~yer";
    ),
    // Réduire: 46 words (construire, cuire, traduire, produire, détruire, conduire). Like Rendre, except in 7 cells: impf_2 sg, subj_1 pl, subj_3 sg, subj_3 pl, imperative tu, imperative nous, ….
    conjugation!("réduire", 46, "~re", like Rendre;
    stem verb_pres_1_sg: "~- like établir";
    stem verb_pres_1_pl: "~s- like passer";
    stem verb_: "~se- like passer";
    stem verb_past_1_sg: "~- like réduire";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    ),
    // Appeler: 41 words (épeler, appeler, modeler, rappeler, renouveler, ficeler).
    conjugation!("appeler", 41, "~~ler";
    stem verb_pres_1_pl: "~~l- like passer";
    stem verb_past_1_sg: "~~l- like passer";
    pres_1: "~~lle|~èl~", _;
    pres_2: "~~lles|~èl~s", _;
    pres_3: "~~lle|~èl~", "~~llent|~èl~nt";
    impf_2: derived, _;
    fut_1: "~~llerai|~èl~rai", "~~llerons|~èl~rons";
    fut_2: "~~lleras|~èl~ras", "~~llerez|~èl~rez";
    fut_3: "~~llera|~èl~ra", "~~lleront|~èl~ront";
    cond_1: "~~llerais|~èl~rais", "~~llerions|~èl~rions";
    cond_2: _, "~~lleriez|~èl~riez";
    cond_3: "~~llerait|~èl~rait", "~~lleraient|~èl~raient";
    subj_1: "~~lle|~èl~", derived;
    subj_2: "~~lles|~èl~s", _;
    imperative: _, derived, derived;
    infinitive: "~~ler";
    ),
    // Jeter: 33 words (jeter, banqueter, décolleter, riveter, feuilleter, projeter).
    conjugation!("jeter", 33, "~~ter";
    stem verb_pres_1_pl: "~~t- like passer";
    stem verb_past_1_sg: "~~t- like passer";
    pres_1: "~~tte|~èt~", _;
    pres_2: "~~ttes|~èt~s", _;
    pres_3: "~~tte|~èt~", "~~ttent|~èt~nt";
    impf_2: derived, _;
    fut_1: "~~tterai|~èt~rai", "~~tterons|~èt~rons";
    fut_2: "~~tteras|~èt~ras", "~~tterez|~èt~rez";
    fut_3: "~~ttera|~èt~ra", "~~tteront|~èt~ront";
    cond_1: "~~tterais|~èt~rais", "~~tterions|~èt~rions";
    cond_2: _, "~~tteriez|~èt~riez";
    cond_3: "~~tterait|~èt~rait", "~~tteraient|~èt~raient";
    subj_1: "~~tte|~èt~", derived;
    subj_2: "~~ttes|~èt~s", _;
    imperative: _, derived, derived;
    infinitive: "~~ter";
    ),
    // Tenir: 29 words (souvenir, devenir, venir, obtenir, tenir, soutenir).
    conjugation!("tenir", 29, "~e~ir";
    stem verb_pres_1_sg: "~ie~- like établir";
    stem verb_pres_1_pl: "~e~- like passer";
    stem verb_: "~ie~ne- like passer";
    stem verb: "~ie~dr- like passer";
    impf_2: derived, _;
    past_1: "~i~s", "~î~mes";
    past_2: "~i~s", _;
    past_3: "~i~t", "~i~rent";
    subj_1: _, derived;
    subj_3: derived, derived;
    subj_impf_1: "~i~sse", "~i~ssions";
    subj_impf_2: "~i~sses", "~i~ssiez";
    subj_impf_3: "~î~t", "~i~ssent";
    imperative: derived, derived, derived;
    infinitive: "~e~ir";
    participle: _, "~e~u";
    ),
    // Poindre: 29 words (plaindre, éteindre, joindre, craindre, peindre, atteindre).
    conjugation!("poindre", 29, "~~dre";
    stem verb_pres_1_sg: "~~- like établir";
    stem verb_pres_1_pl: "~g~- like passer";
    stem verb_: "~g~e- like passer";
    stem verb: "~~dr- like passer";
    impf_2: derived, _;
    past_1: "~g~is", "~g~îmes";
    past_2: "~g~is", _;
    past_3: "~g~it", "~g~irent";
    subj_1: _, derived;
    subj_3: derived, derived;
    subj_impf_1: "~g~isse", "~g~issions";
    subj_impf_2: "~g~isses", "~g~issiez";
    subj_impf_3: "~g~ît", "~g~issent";
    imperative: derived, derived, derived;
    infinitive: "~~dre";
    participle: _, "~~t";
    ),
    // Remettre: 17 words (remettre, mettre, émettre, promettre, permettre, commettre).
    conjugation!("remettre", 17, "~ettre";
    stem verb_pres_1_sg: "~et- like rendre";
    stem verb_pres_1_pl: "~ett- like passer";
    stem verb_: "~ette- like passer";
    stem verb_past_1_sg: "~- like remettre";
    stem verb: "~ettr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~ettre";
    ),
    // Récupérer: 15 words (persévérer, célébrer, aérer, zébrer, révéler, blasphémer).
    conjugation!("récupérer", 15, "~é~er";
    stem verb_pres_1_sg: "~è~e- like passer";
    stem verb_pres_1_pl: "~é~- like passer";
    stem verb_: "~è~e- like passer";
    stem verb_past_1_sg: "~é~- like passer";
    impf_2: derived, _;
    fut_1: "~è~erai|~é~erai", "~è~erons|~é~erons";
    fut_2: "~è~eras|~é~eras", "~è~erez|~é~erez";
    fut_3: "~è~era|~é~era", "~è~eront|~é~eront";
    cond_1: "~è~erais|~é~erais", "~è~erions|~é~erions";
    cond_2: _, "~è~eriez|~é~eriez";
    cond_3: "~è~erait|~é~erait", "~è~eraient|~é~eraient";
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~é~er";
    ),
    // Connaître: 14 words (naître, renaître, connaître, reconnaître, paraître, disparaître).
    conjugation!("connaître", 14, "~aître";
    stem verb_pres_1_sg: "~a- like connaître";
    stem verb_pres_1_pl: "~aiss- like passer";
    stem verb_: "~aisse- like passer";
    stem verb_past_1_sg: "~- like paitre";
    stem verb: "~aîtr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~aître";
    ),
    // Paitre: 14 words (naitre, reconnaitre, paraitre, disparaitre, connaitre, paitre). Like Connaître, except in 2 cells: imperative tu, infinitive.
    conjugation!("paitre", 14, "~aitre", like Connaître;
    stem verb_pres_1_sg: "~ai- like établir";
    stem verb: "~aitr- like passer";
    imperative: derived, _, _;
    infinitive: "~aitre";
    ),
    // Prendre: 12 words (prendre, comprendre, apprendre, surprendre, reprendre, entreprendre). Like Remettre, except in 8 cells: impf_2 sg, subj_1 pl, subj_3 sg, subj_3 pl, imperative tu, imperative nous, ….
    conjugation!("prendre", 12, "~endre", like Remettre;
    stem verb_pres_1_sg: "~end- like rendre";
    stem verb_pres_1_pl: "~en- like passer";
    stem verb_: "~enne- like passer";
    stem verb: "~endr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~endre";
    ),
    // Confire: 12 words (dire, contredire, redire, suffire, interdire, circoncire). Like Établir with `` after each pattern (`e` after r), except in 12 cells: pres_1 pl, pres_2 pl, pres_3 pl, impf_1 sg, impf_1 pl, impf_3 sg, ….
    conjugation!("confire", 12, "~ire", like Établir with "", "e" after "r";
    pres_1: _, "~isons";
    pres_2: _, "~isez";
    pres_3: _, "~isent";
    impf_1: "~isais", "~isions";
    impf_3: "~isait", "~isaient";
    subj_1: "~ise", _;
    subj_2: "~ises", "~isiez";
    participle: "~isant", "~it";
    ),
    // Faire: 11 words (faire, refaire, contrefaire, défaire, satisfaire, parfaire).
    conjugation!("faire", 11, "~aire";
    stem verb_pres_1_sg: "~ai- like établir";
    stem verb_past_1_sg: "~- like faire";
    stem verb: "~er- like passer";
    pres_1: _, "~aisons";
    pres_2: _, "~aites";
    pres_3: _, "~ont";
    impf_1: "~aisais", "~aisions";
    impf_3: "~aisait", "~aisaient";
    subj_1: "~asse", "~assions";
    subj_2: "~asses", "~assiez";
    subj_3: _, "~assent";
    imperative: derived, _, _;
    infinitive: "~aire";
    participle: "~aisant", _;
    ),
    // Rabattre: 11 words (foutre, battre, croître, abattre, combattre, rabattre).
    conjugation!("rabattre", 11, "~tre";
    stem verb_pres_1_sg: "~- like rendre";
    stem verb_pres_1_pl: "~t- like passer";
    stem verb_: "~te- like passer";
    stem verb_past_1_sg: "~t- like rendre";
    stem verb: "~tr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~tre";
    ),
    // Soustraire: 10 words (traire, distraire, soustraire, extraire, frire, braire). Like Fuir with `` after each pattern (`e` after r), except in 12 cells: past_1 sg, past_1 pl, past_2 sg, past_3 sg, past_3 pl, subj_impf_1 sg, ….
    conjugation!("soustraire", 10, "~ire", like Fuir with "", "e" after "r";
    past_1: "~yai", "~yâmes";
    past_2: "~yas", _;
    past_3: "~ya", "~yèrent";
    subj_impf_1: "~yasse", "~yassions";
    subj_impf_2: "~yasses", "~yassiez";
    subj_impf_3: "~yât", "~yassent";
    participle: _, "~it";
    ),
    // Ouvrir: 10 words (découvrir, ouvrir, offrir, souffrir, couvrir, rouvrir).
    conjugation!("ouvrir", 10, "~~ir";
    stem verb_pres_1_sg: "~~e- like passer";
    stem verb_pres_1_pl: "~~- like passer";
    stem verb_: "~~e- like passer";
    stem verb: "~~ir- like passer";
    impf_2: derived, _;
    past_1: "~~is", "~~îmes";
    past_2: "~~is", _;
    past_3: "~~it", "~~irent";
    subj_1: _, derived;
    subj_3: derived, derived;
    subj_impf_1: "~~isse", "~~issions";
    subj_impf_2: "~~isses", "~~issiez";
    subj_impf_3: "~~ît", "~~issent";
    imperative: derived, derived, derived;
    infinitive: "~~ir";
    participle: _, "~e~t";
    ),
    // Revêtir: 10 words (partir, sortir, repartir, issir, vêtir, ressortir). Like Rendre, except in 1 cell: infinitive.
    conjugation!("revêtir", 10, "~ir", like Rendre;
    stem verb: "~ir- like passer";
    infinitive: "~ir";
    ),
    // Courir: 10 words (mourir, courir, secourir, accourir, encourir, férir). Like Rendre, except in 2 cells: imperative tu, infinitive.
    conjugation!("courir", 10, "~ir", like Rendre;
    stem verb_pres_1_sg: "~- like établir";
    stem verb_past_1_sg: "~- like paitre";
    imperative: derived, _, _;
    infinitive: "~ir";
    ),
    // Concevoir: 9 words (devoir, recevoir, apercevoir, décevoir, concevoir, redevoir). Like Connaître, except in 8 cells: impf_2 sg, subj_1 pl, subj_3 sg, subj_3 pl, imperative tu, imperative nous, ….
    conjugation!("concevoir", 9, "~evoir", like Connaître;
    stem verb_pres_1_sg: "~oi- like établir";
    stem verb_pres_1_pl: "~ev- like passer";
    stem verb_: "~oive- like passer";
    stem verb: "~evr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~evoir";
    ),
    // Recueillir: 8 words (accueillir, faillir, cueillir, recueillir, tressaillir, assaillir). Like Revêtir, except in 13 cells: fut_1 sg, fut_1 pl, fut_2 sg, fut_2 pl, fut_3 sg, fut_3 pl, ….
    conjugation!("recueillir", 8, "~ir", like Revêtir;
    stem verb_pres_1_sg: "~e- like passer";
    stem verb_past_1_sg: "~- like établir";
    fut_1: "~irai|~erai", "~irons|~erons";
    fut_2: "~iras|~eras", "~irez|~erez";
    fut_3: "~ira|~era", "~iront|~eront";
    cond_1: "~irais|~erais", "~irions|~erions";
    cond_2: derived, "~iriez|~eriez";
    cond_3: "~irait|~erait", "~iraient|~eraient";
    imperative: derived, _, _;
    ),
    // Sentir: 7 words (mentir, sentir, repentir, consentir, démentir, pressentir). Like Rabattre, except in 2 cells: imperative tu, infinitive.
    conjugation!("sentir", 7, "~tir", like Rabattre;
    stem verb_pres_1_sg: "~- like établir";
    stem verb_past_1_sg: "~t- like établir";
    stem verb: "~tir- like passer";
    imperative: derived, _, _;
    infinitive: "~tir";
    ),
    // Dissoudre: 7 words (résoudre, absoudre, dissoudre, autodissoudre, soudre, resoudre).
    conjugation!("dissoudre", 7, "~udre";
    stem verb_pres_1_sg: "~u- like établir";
    stem verb_pres_1_pl: "~lv- like passer";
    stem verb_: "~lve- like passer";
    stem verb_past_1_sg: "~- like dissoudre";
    stem verb: "~udr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~udre";
    ),
    // Requérir: 6 words (requérir, acquérir, conquérir, enquérir, reconquérir, quérir). Like Remettre, except in 8 cells: impf_2 sg, subj_1 pl, subj_3 sg, subj_3 pl, imperative tu, imperative nous, ….
    conjugation!("requérir", 6, "~érir", like Remettre;
    stem verb_pres_1_sg: "~ier- like établir";
    stem verb_pres_1_pl: "~ér- like passer";
    stem verb_: "~ière- like passer";
    stem verb: "~err- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~érir";
    ),
    // Resver: 6 words (resver, esloigner, brusler, esposer, gascher, ruisseller). Like Passer, except in 8 cells: impf_1 sg, impf_3 sg, impf_3 pl, past_1 sg, past_1 pl, fut_1 sg, ….
    conjugation!("resver", 6, "~er", like Passer;
    impf_1: "~ois", _;
    impf_3: "~oit", "~oient";
    past_1: "~oi", "~asmes";
    fut_1: "~eroi", _;
    cond_2: "~erois", _;
    subj_impf_3: "~ast", _;
    ),
    // Voir: 5 words (voir, soir, revoir, prévoir, entrevoir). Like Requérir, except in 8 cells: impf_2 sg, subj_1 pl, subj_3 sg, subj_3 pl, imperative tu, imperative nous, ….
    conjugation!("voir", 5, "~oir", like Requérir;
    stem verb_pres_1_sg: "~oi- like établir";
    stem verb_pres_1_pl: "~oy- like passer";
    stem verb_: "~oie- like passer";
    stem verb_past_1_sg: "~- like rendre";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~oir";
    ),
    // Valoir: 5 words (valoir, falloir, prévaloir, équivaloir, revaloir). Like Dissoudre, except in 7 cells: impf_2 sg, subj_1 pl, subj_3 sg, imperative tu, imperative nous, imperative vous, ….
    conjugation!("valoir", 5, "~loir", like Dissoudre;
    stem verb_pres_1_sg: "~u- like valoir";
    stem verb_pres_1_pl: "~l- like passer";
    stem verb_: "~- like valoir";
    stem verb_past_1_sg: "~l- like paitre";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, _;
    imperative: derived, derived, derived;
    infinitive: "~loir";
    ),
    // Enclore: 5 words (clore, déclore, enclore, forclore, reclore).
    conjugation!("enclore", 5, "~ore";
    stem verb_: "~ose- like passer";
    stem verb: "~or- like passer";
    pres_1: "~os", "~osons";
    pres_2: "~os", "~osez";
    pres_3: "~ôt", _;
    subj_1: _, "~osions";
    subj_2: _, "~osiez";
    subj_3: derived, derived;
    infinitive: "~ore";
    participle: "~osant", "~os";
    ),
    // Pourvoir: 5 words (choir, pourvoir, déchoir, dépourvoir, échoir). Like Voir.
    conjugation!("pourvoir", 5, "~oir", like Voir;
    stem verb_past_1_sg: "~- like paitre";
    stem verb: "~oir- like passer";
    ),
    // Inclure: 5 words (inclure, conclure, exclure, transclure, occlure).
    conjugation!("inclure", 5, "~ure";
    stem verb_pres_1_sg: "~u- like établir";
    stem verb_pres_1_pl: "~u- like passer";
    stem verb_: "~ue- like passer";
    stem verb_past_1_sg: "~- like inclure";
    stem verb: "~ur- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~ure";
    ),
    // Endormir: 4 words (dormir, endormir, rendormir, redormir).
    conjugation!("endormir", 4, "~mir";
    stem verb_pres_1_sg: "~- like établir";
    stem verb_pres_1_pl: "~m- like passer";
    stem verb_: "~me- like passer";
    stem verb_past_1_sg: "~m- like établir";
    stem verb: "~mir- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~mir";
    ),
    // Lire: 4 words (lire, relire, élire, réélire). Like Confire.
    conjugation!("lire", 4, "~ire", like Confire;
    stem verb_past_1_sg: "~- like paitre";
    ),
    // Plaire: 4 words (plaire, taire, déplaire, complaire). Like Connaître, except in 8 cells: pres_3 sg, impf_2 sg, subj_1 pl, subj_3 sg, subj_3 pl, imperative nous, ….
    conjugation!("plaire", 4, "~aire", like Connaître;
    stem verb_pres_1_pl: "~ais- like passer";
    stem verb_: "~aise- like passer";
    stem verb: "~air- like passer";
    pres_3: "~aît|~ait", _;
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: _, derived, derived;
    infinitive: "~aire";
    ),
    // Vouloir: 4 words (vouloir, revouloir, douloir, souloir).
    conjugation!("vouloir", 4, "~o~loir";
    stem verb_pres_1_sg: "~e~- like valoir";
    stem verb_pres_1_pl: "~o~l- like passer";
    stem verb_: "~e~- like valoir";
    stem verb_past_1_sg: "~o~l- like paitre";
    stem verb: "~o~dr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, _;
    imperative: derived, derived, derived;
    infinitive: "~o~loir";
    ),
    // Moudre: 4 words (moudre, remoudre, émoudre, vermoudre). Like Valoir, except in 4 cells: subj_3 sg, subj_3 pl, imperative tu, infinitive.
    conjugation!("moudre", 4, "~dre", like Valoir;
    stem verb_pres_1_sg: "~d- like rendre";
    stem verb_: "~le- like passer";
    stem verb: "~dr- like passer";
    subj_3: derived, derived;
    imperative: derived, _, _;
    infinitive: "~dre";
    ),
    // Ouïr: 4 words (ouïr, amuïr, réouïr, inouïr).
    conjugation!("ouïr", 4, "~uïr";
    stem verb_past_1_sg: "~uï- like ouïr";
    pres_1: "~uïs|~is", "~uïssons|~yons";
    pres_2: "~uïs|~is", "~uïssez|~yez";
    pres_3: "~uït|~it", "~uïssent|~ient";
    impf_1: "~uïssais|~yais", "~uïssions|~yions";
    impf_2: _, "~uïssiez|~yiez";
    impf_3: "~uïssait|~yait", "~uïssaient|~yaient";
    fut_1: "~uïrai|~irai|~rrai", "~uïrons|~irons|~rrons";
    fut_2: "~uïras|~iras|~rras", "~uïrez|~irez|~rrez";
    fut_3: "~uïra|~ira|~rra", "~uïront|~iront|~rront";
    cond_1: "~uïrais|~irais|~rrais", "~uïrions|~irions|~rrions";
    cond_2: _, "~uïriez|~iriez|~rriez";
    cond_3: "~uïrait|~irait|~rrait", "~uïraient|~iraient|~rraient";
    subj_1: "~uïsse|~ie", _;
    subj_2: "~uïsses|~ies", _;
    infinitive: "~uïr";
    participle: "~uïssant|~yant", _;
    ),
    // Accroitre: 4 words (croitre, décroitre, accroitre, recroitre). Like Concevoir, except in 7 cells: impf_2 sg, subj_1 pl, subj_3 sg, subj_3 pl, imperative nous, imperative vous, ….
    conjugation!("accroitre", 4, "~oitre", like Concevoir;
    stem verb_pres_1_pl: "~oiss- like passer";
    stem verb_: "~oisse- like passer";
    stem verb: "~oitr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: _, derived, derived;
    infinitive: "~oitre";
    ),
    // Promouvoir: 4 words (pouvoir, mouvoir, promouvoir, remouvoir). Like Connaître, except in 8 cells: impf_2 sg, subj_1 pl, subj_3 sg, subj_3 pl, imperative tu, imperative nous, ….
    conjugation!("promouvoir", 4, "~ouvoir", like Connaître;
    stem verb_pres_1_sg: "~eu- like établir";
    stem verb_pres_1_pl: "~ouv- like passer";
    stem verb_: "~euve- like passer";
    stem verb: "~ouvr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~ouvoir";
    ),
    // Asseoir: 4 words (seoir, asseoir, rasseoir, surseoir).
    conjugation!("asseoir", 4, "~eoir";
    stem verb_pres_1_sg: "~- like asseoir";
    stem verb_past_1_sg: "~- like remettre";
    pres_1: _, "~oyons|~eyons";
    pres_2: _, "~oyez|~eyez";
    pres_3: _, "~oient|~eyent";
    impf_1: "~oyais|~eyais", "~oyions|~eyions";
    impf_2: _, "~oyiez|~eyiez";
    impf_3: "~oyait|~eyait", "~oyaient|~eyaient";
    fut_1: "~oirai|~iérai", "~oirons|~iérons";
    fut_2: "~oiras|~iéras", "~oirez|~iérez";
    fut_3: "~oira|~iéra", "~oiront|~iéront";
    cond_1: "~oirais|~iérais", "~oirions|~iérions";
    cond_2: _, "~oiriez|~iériez";
    cond_3: "~oirait|~iérait", "~oiraient|~iéraient";
    subj_1: "~oie|~eye", _;
    subj_2: "~oies|~eyes", _;
    imperative: derived, _, _;
    infinitive: "~eoir";
    participle: "~oyant|~eyant", _;
    ),
    // Emboire: 3 words (boire, reboire, emboire). Like Pourvoir with `` after each pattern (`e` after r), except in 11 cells: pres_1 pl, pres_2 pl, pres_3 pl, impf_1 sg, impf_1 pl, impf_3 sg, ….
    conjugation!("emboire", 3, "~oire", like Pourvoir with "", "e" after "r";
    pres_1: _, "~uvons";
    pres_2: _, "~uvez";
    pres_3: _, "~oivent";
    impf_1: "~uvais", "~uvions";
    impf_3: "~uvait", "~uvaient";
    subj_1: "~oive", _;
    subj_2: "~oives", "~uviez";
    participle: "~uvant", _;
    ),
    // Survivre: 3 words (vivre, survivre, revivre).
    conjugation!("survivre", 3, "~ivre";
    stem verb_pres_1_sg: "~i- like établir";
    stem verb_pres_1_pl: "~iv- like passer";
    stem verb_: "~ive- like passer";
    stem verb_past_1_sg: "~éc- like paitre";
    stem verb: "~ivr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~ivre";
    ),
    // Servir: 3 words (servir, resservir, desservir).
    conjugation!("servir", 3, "~vir";
    stem verb_pres_1_sg: "~- like établir";
    stem verb_pres_1_pl: "~v- like passer";
    stem verb_: "~ve- like passer";
    stem verb_past_1_sg: "~v- like établir";
    stem verb: "~vir- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~vir";
    ),
    // Fuir: 3 words (fuir, enfuir, refuir). Like Établir, except in 6 cells: impf_2 sg, subj_1 pl, subj_3 sg, subj_3 pl, imperative nous, imperative vous.
    conjugation!("fuir", 3, "~ir", like Établir;
    stem verb_pres_1_pl: "~y- like passer";
    stem verb_: "~ie- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: _, derived, derived;
    ),
    // Rire: 3 words (rire, sourire, bruire). Like Fuir with `` after each pattern (`e` after r), except in 8 cells: pres_1 pl, pres_2 pl, impf_1 sg, impf_1 pl, impf_3 sg, impf_3 pl, ….
    conjugation!("rire", 3, "~ire", like Fuir with "", "e" after "r";
    pres_1: _, "~ions";
    pres_2: _, "~iez";
    impf_1: "~iais", "~iions";
    impf_3: "~iait", "~iaient";
    subj_2: _, "~iiez";
    participle: "~iant", _;
    ),
    // Poursuivre: 3 words (suivre, poursuivre, ensuivre). Like Servir, except in 1 cell: infinitive.
    conjugation!("poursuivre", 3, "~vre", like Servir;
    stem verb: "~vr- like passer";
    infinitive: "~vre";
    ),
    // Croire: 3 words (croire, recroire, mécroire). Like Pourvoir with `` after each pattern (`e` after r).
    conjugation!("croire", 3, "~oire", like Pourvoir with "", "e" after "r";
    ),
    // Rompre: 3 words (rompre, interrompre, corrompre). Like Rendre, except in 1 cell: imperative tu.
    conjugation!("rompre", 3, "~re", like Rendre;
    stem verb_pres_1_sg: "~- like établir";
    imperative: derived, _, _;
    ),
    // Bouillir: 3 words (bouillir, rebouillir, débouillir).
    conjugation!("bouillir", 3, "~illir";
    stem verb_pres_1_sg: "~- like établir";
    stem verb_pres_1_pl: "~ill- like passer";
    stem verb_: "~ille- like passer";
    stem verb_past_1_sg: "~ill- like établir";
    stem verb: "~illir- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~illir";
    ),
    // Luire: 3 words (luire, reluire, traluire). Like Confire, except in 12 cells: past_1 sg, past_1 pl, past_2 sg, past_2 pl, past_3 pl, subj_impf_1 sg, ….
    conjugation!("luire", 3, "~ire", like Confire;
    past_1: "~is|~isis", "~îmes|~isîmes";
    past_2: "~is|~isis", "~îtes|~isîtes";
    past_3: _, "~irent|~isirent";
    subj_impf_1: "~isisse", "~isissions";
    subj_impf_2: "~isisses", "~isissiez";
    subj_impf_3: "~isît", "~isissent";
    participle: _, "~i";
    ),
    // Haïr: 1 word (haïr).
    conjugation!("haïr", 1, "~ïr";
    stem verb_pres_1_sg: "~i- like établir";
    stem verb_pres_1_pl: "~ïss- like passer";
    stem verb_: "~ïsse- like passer";
    stem verb_past_1_sg: "~ï- like ouïr";
    stem verb: "~ïr- like passer";
    impf_2: derived, _;
    subj_1: _, derived;
    subj_3: derived, derived;
    imperative: derived, derived, derived;
    infinitive: "~ïr";
    ),
    // Arguër: 1 word (arguër).
    conjugation!("arguër", 1, "~uër";
    stem verb_pres_1_sg: "~uë- like passer";
    stem verb_: "~uë- like passer";
    stem verb_past_1_sg: "~- like arguër";
    stem verb: "~uër- like passer";
    pres_1: _, "~üons";
    pres_2: _, "~uëz";
    impf_1: "~üais", "~uïons|~üions";
    impf_2: _, "~uïez|~üiez";
    impf_3: "~üait", "~üaient";
    subj_3: derived, derived;
    imperative: derived, _, _;
    infinitive: "~uër";
    participle: "~üant|~uänt", _;
    ),
];
