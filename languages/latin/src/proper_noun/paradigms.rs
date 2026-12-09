//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~us`, `fūsus`: the stem and `us`). A stem in two pieces (`~e~`, `maeander`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~sˇ`: `phȳcūs`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~a- like flāndria\"`: the slot's cells are `flāndria`'s table's patterns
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
/// `proper_noun_locative` (sg, pl)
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
     $(proper_noun_locative: $c12:tt, $c13:tt;)?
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

/// What a declension adds after each pattern of the one it is like (`with "", "um" after "~"`: ``, or `um`
/// where that pattern ends in `~`).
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
    /// Like `fūsus`: 2,538 words.
    Fūsus,
    /// Like `flāndria`: 2,038 words.
    Flāndria,
    /// Like `limburgum`: 757 words.
    Limburgum,
    /// Like `lūcifer`: 476 words.
    Lūcifer,
    /// Like `hērōdēs`: 362 words.
    Hērōdēs,
    /// Like `sīnae`: 345 words.
    Sīnae,
    /// Like `arsinoē`: 268 words.
    Arsinoē,
    /// Like `petra`: 242 words.
    Petra,
    /// Like `hippō`: 213 words.
    Hippō,
    /// Like `alcō`: 187 words.
    Alcō,
    /// Like `celticī`: 185 words.
    Celticī,
    /// Like `hylās`: 153 words.
    Hylās,
    /// Like `dūbris`: 130 words.
    Dūbris,
    /// Like `maeandros`: 103 words.
    Maeandros,
    /// Like `petropolis`: 100 words.
    Petropolis,
    /// Like `moeris`: 93 words.
    Moeris,
    /// Like `acoetēs`: 72 words.
    Acoetēs,
    /// Like `bacēnis`: 62 words.
    Bacēnis,
    /// Like `asa`: 58 words.
    Asa,
    /// Like `alpēs`: 33 words.
    Alpēs,
    /// Like `phoenīx`: 26 words.
    Phoenīx,
    /// Like `mārs`: 25 words.
    Mārs,
    /// Like `maeander`: 22 words.
    Maeander,
    /// Like `anthemūs`: 21 words.
    Anthemūs,
    /// Like `iāpyx`: 15 words.
    Iāpyx,
    /// Like `ānser`: 15 words.
    Ānser,
    /// Like `memor`: 14 words.
    Memor,
    /// Like `nepe`: 14 words.
    Nepe,
    /// Like `iāsōn`: 14 words.
    Iāsōn,
    /// Like `agōnālia`: 13 words.
    Agōnālia,
    /// Like `phȳcūs`: 13 words.
    Phȳcūs,
    /// Like `eurymedōn`: 12 words.
    Eurymedōn,
    /// Like `clīō`: 11 words.
    Clīō,
    /// Like `tȳdeus`: 11 words.
    Tȳdeus,
    /// Like `rēgion`: 11 words.
    Rēgion,
    /// Like `nephelēis`: 11 words.
    Nephelēis,
    /// Like `aegilōps`: 10 words.
    Aegilōps,
    /// Like `pān`: 8 words.
    Pān,
    /// Like `leptis`: 8 words.
    Leptis,
    /// Like `virgō`: 8 words.
    Virgō,
    /// Like `dryās`: 8 words.
    Dryās,
    /// Like `denter`: 7 words.
    Denter,
    /// Like `andrēās`: 7 words.
    Andrēās,
    /// Like `iosūe`: 7 words.
    Iosūe,
    /// Like `crētes`: 6 words.
    Crētes,
    /// Like `ācis`: 6 words.
    Ācis,
    /// Like `casius`: 6 words.
    Casius,
    /// Like `arīōn`: 5 words.
    Arīōn,
    /// Like `suēl`: 5 words.
    Suēl,
    /// Like `āsōpis`: 5 words.
    Āsōpis,
    /// Like `mōsēs`: 4 words.
    Mōsēs,
    /// Like `perseus`: 4 words.
    Perseus,
    /// Like `leōn`: 4 words.
    Leōn,
    /// Like `capys`: 4 words.
    Capys,
    /// Like `caudex`: 4 words.
    Caudex,
    /// Like `octōber`: 3 words.
    Octōber,
    /// Like `sōcratēs`: 3 words.
    Sōcratēs,
    /// Like `erindēs`: 3 words.
    Erindēs,
    /// Like `chalcis`: 3 words.
    Chalcis,
    /// Like `salamīs`: 3 words.
    Salamīs,
    /// Like `portus`: 3 words.
    Portus,
    /// Like `typhōeus`: 3 words.
    Typhōeus,
    /// Like `phaethon`: 2 words.
    Phaethon,
    /// Like `proerna`: 2 words.
    Proerna,
    /// Like `vercingetorix`: 1 word.
    Vercingetorix,
    /// Like `cepheus`: 1 word.
    Cepheus,
    /// Like `quīnquātrūs`: 1 word.
    Quīnquātrūs,
    /// Like `semeias`: 1 word.
    Semeias,
    /// Like `iadera`: 1 word.
    Iadera,
    /// Like `aeneis`: 1 word.
    Aeneis,
    /// Like `aveia`: 1 word.
    Aveia,
    /// Like `poeaessa`: 1 word.
    Poeaessa,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 72] = [
        Declension::Fūsus,
        Declension::Flāndria,
        Declension::Limburgum,
        Declension::Lūcifer,
        Declension::Hērōdēs,
        Declension::Sīnae,
        Declension::Arsinoē,
        Declension::Petra,
        Declension::Hippō,
        Declension::Alcō,
        Declension::Celticī,
        Declension::Hylās,
        Declension::Dūbris,
        Declension::Maeandros,
        Declension::Petropolis,
        Declension::Moeris,
        Declension::Acoetēs,
        Declension::Bacēnis,
        Declension::Asa,
        Declension::Alpēs,
        Declension::Phoenīx,
        Declension::Mārs,
        Declension::Maeander,
        Declension::Anthemūs,
        Declension::Iāpyx,
        Declension::Ānser,
        Declension::Memor,
        Declension::Nepe,
        Declension::Iāsōn,
        Declension::Agōnālia,
        Declension::Phȳcūs,
        Declension::Eurymedōn,
        Declension::Clīō,
        Declension::Tȳdeus,
        Declension::Rēgion,
        Declension::Nephelēis,
        Declension::Aegilōps,
        Declension::Pān,
        Declension::Leptis,
        Declension::Virgō,
        Declension::Dryās,
        Declension::Denter,
        Declension::Andrēās,
        Declension::Iosūe,
        Declension::Crētes,
        Declension::Ācis,
        Declension::Casius,
        Declension::Arīōn,
        Declension::Suēl,
        Declension::Āsōpis,
        Declension::Mōsēs,
        Declension::Perseus,
        Declension::Leōn,
        Declension::Capys,
        Declension::Caudex,
        Declension::Octōber,
        Declension::Sōcratēs,
        Declension::Erindēs,
        Declension::Chalcis,
        Declension::Salamīs,
        Declension::Portus,
        Declension::Typhōeus,
        Declension::Phaethon,
        Declension::Proerna,
        Declension::Vercingetorix,
        Declension::Cepheus,
        Declension::Quīnquātrūs,
        Declension::Semeias,
        Declension::Iadera,
        Declension::Aeneis,
        Declension::Aveia,
        Declension::Poeaessa,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 72] = [
    // Fūsus: 2,538 words (cyprus, ēpīrus, chrīstus, servius, mārcus, capricornus).
    declension!("fūsus", 2538, "~us";
    nom: "~us", "~ī";
    gen_: "~ī", "~ōrum";
    dat: "~ō", "~īs";
    acc: "~um", "~ōs";
    abl: "~ō", _;
    voc: "~e", _;
    proper_noun_locative: "~ī", _;
    ),
    // Flāndria: 2,038 words (estonia, libya, austria, andorra, albānia, armenia).
    declension!("flāndria", 2038, "~a";
    stem lemma: "~a- like flāndria";
    nom: _, "~ae";
    gen_: "~ae", "~ārum";
    dat: "~ae", "~īs";
    acc: "~am", "~ās";
    abl: "~ā", _;
    proper_noun_locative: "~ae", _;
    ),
    // Limburgum: 757 words (belgium, latium, londinium, tarentum, ēlysium, bārium). Like Lūcifer with `` after each pattern (`um` after ~), except in 3 cells: nom pl, acc pl, proper_noun_locative sg.
    declension!("limburgum", 757, "~um", [gender: Neuter], like Lūcifer with "", "um" after "~";
    nom: _, "~a";
    acc: _, "~a";
    proper_noun_locative: "~ī", _;
    ),
    // Lūcifer: 476 words (venus, beelzebul, lūcifer, oedipūs, tēthȳs, darī). Like Fūsus, except in 1 cell: proper_noun_locative sg.
    declension!("lūcifer", 476, "~", [gender: Masculine], like Fūsus;
    stem lemma: "~- like flāndria";
    proper_noun_locative: derived, _;
    ),
    // Hērōdēs: 362 words (achillēs, euphrātēs, ulixēs, druidēs, arēs, hippocratēs).
    declension!("hērōdēs", 362, "~ēs", [gender: Masculine];
    stem lemma: "~ēs- like flāndria";
    stem gen_sg: "~- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
    ),
    // Sīnae: 345 words (syrācūsae, athēnae, thēbae, celtae, drysidae, druidae). Like Flāndria, except in 7 cells: nom sg, gen sg, dat sg, acc sg, abl sg, voc sg, ….
    declension!("sīnae", 345, "~ae", like Flāndria;
    nom: "~ae", _;
    gen_: derived, _;
    dat: derived, _;
    acc: derived, _;
    abl: derived, _;
    voc: derived, _;
    proper_noun_locative: derived, _;
    ),
    // Arsinoē: 268 words (eurōpē, crētē, mytilēnē, nīnevē, xanthippē, phoenīcē). Like Flāndria, except in 4 cells: gen sg, acc sg, abl sg, proper_noun_locative sg.
    declension!("arsinoē", 268, "~ē", [gender: Feminine], like Flāndria;
    stem lemma: "~ē- like flāndria";
    gen_: "~ēs", _;
    acc: "~ēn", _;
    abl: "~ē", _;
    proper_noun_locative: "~ēs", _;
    ),
    // Petra: 242 words (uganda, sōmālia, abdēra, lemūria, casērta, ruanda). Like Flāndria, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("petra", 242, "~a", like Flāndria;
    nom: _, "~a";
    gen_: _, "~ōrum";
    acc: _, "~a";
    ),
    // Hippō: 213 words (saskatchewan, ontariō, charōn, simōn, dēō, dracō).
    declension!("hippō", 213, "~";
    stem lemma: "~- like flāndria";
    gen_: "~nis", _;
    dat: "~nī", _;
    acc: "~nem", _;
    abl: "~ne", _;
    proper_noun_locative: "~nī|~ne", _;
    ),
    // Alcō: 187 words (jūpiter, zeus, kaesō, pharaō, scorpiō, plūtō). Like Hippō, except in 3 cells: abl pl, voc pl, proper_noun_locative sg.
    declension!("alcō", 187, "~", like Hippō;
    stem gen_sg: "~n- like alcō";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: derived, _;
    ),
    // Celticī: 185 words (delphī, padī, pompeiī, quādī, rēmī, geōrgī). Like Sīnae, except in 4 cells: nom sg, nom pl, gen pl, acc pl.
    declension!("celticī", 185, "~ī", [gender: Masculine], like Sīnae;
    nom: "~ī", "~ī";
    gen_: _, "~ōrum";
    acc: _, "~ōs";
    ),
    // Hylās: 153 words (thōmās, aenēās, mattathiās, esdrās, anās, jūdās). Like Flāndria, except in 1 cell: acc sg.
    declension!("hylās", 153, "~ās", [gender: Masculine], like Flāndria;
    stem lemma: "~ā- like hylās";
    acc: "~ān", _;
    ),
    // Dūbris: 130 words (fēlis, canis, piscis, polāris, adalheidis, vectis). Like Hērōdēs, except in 4 cells: nom pl, gen pl, dat pl, acc pl.
    declension!("dūbris", 130, "~is", like Hērōdēs;
    stem lemma: "~is- like flāndria";
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    acc: _, derived;
    ),
    // Maeandros: 103 words (lesbos, andros, dēlos, chios, samos, chaos). Like Fūsus, except in 2 cells: nom sg, acc sg.
    declension!("maeandros", 103, "~os", like Fūsus;
    nom: "~os", _;
    acc: "~on", _;
    ),
    // Petropolis: 100 words (charybdis, nemesis, osīris, alexis, hēliopolis, decapolis). Like Dūbris, except in 4 cells: acc sg, abl sg, voc sg, proper_noun_locative sg.
    declension!("petropolis", 100, "~is", like Dūbris;
    acc: "~im|~in", _;
    abl: "~ī", _;
    voc: "~is|~ī", _;
    proper_noun_locative: "~ī", _;
    ),
    // Moeris: 93 words (paris, hellas, phōcis, ātlantis, argolis, adōnis).
    declension!("moeris", 93, "~s";
    stem lemma: "~s- like flāndria";
    stem gen_sg: "~d- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
    ),
    // Acoetēs: 72 words (hermēs, alcīdēs, manassēs, lēvītēs, maimōnidēs, boōtēs). Like Arsinoē, except in 2 cells: gen sg, proper_noun_locative sg.
    declension!("acoetēs", 72, "~ēs", [gender: Masculine], like Arsinoē;
    stem lemma: "~ē- like hylās";
    gen_: "~ae", _;
    proper_noun_locative: derived, _;
    ),
    // Bacēnis: 62 words (genesis, īris, quīntīlis, aprīlis, sardīs, jovis). Like Hērōdēs, except in 1 cell: proper_noun_locative sg.
    declension!("bacēnis", 62, "~is", like Hērōdēs;
    stem lemma: "~is- like flāndria";
    proper_noun_locative: derived, _;
    ),
    // Asa: 58 words (isrāēl, michāēl, dāniēl, aarōn, ādām, dāvīd). Like Hippō, except in 5 cells: gen sg, dat sg, acc sg, abl sg, proper_noun_locative sg.
    declension!("asa", 58, "~", like Hippō;
    gen_: "~", _;
    dat: "~", _;
    acc: "~", _;
    abl: "~", _;
    proper_noun_locative: "~", _;
    ),
    // Alpēs: 33 words (alpēs, piscēs, andēs, quirītēs, larēs, sardēs). Like Sīnae, except in 5 cells: nom sg, nom pl, gen pl, dat pl, acc pl.
    declension!("alpēs", 33, "~ēs", like Sīnae;
    nom: "~ēs", "~ēs";
    gen_: _, "~ium";
    dat: _, "~ibus";
    acc: _, "~ēs|~īs";
    ),
    // Phoenīx: 26 words (ajāx, phoenīx, pollūx, fēlīx, bellātrīx, beātrīx).
    declension!("phoenīx", 26, "~x";
    stem lemma: "~x- like flāndria";
    stem gen_sg: "~c- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
    ),
    // Mārs: 25 words (chrīstiānitās, dīs, mārs, agnes, tagēs, māvors).
    declension!("mārs", 25, "~s";
    stem lemma: "~s- like flāndria";
    stem gen_sg: "~t- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
    ),
    // Maeander: 22 words (niger, alexander, āfer, cancer, leander, alander).
    declension!("maeander", 22, "~e~", [gender: Masculine];
    stem lemma: "~e~- like flāndria";
    nom: _, "~~ī";
    gen_: "~~ī", "~~ōrum";
    dat: "~~ō", "~~īs";
    acc: "~~um", "~~ōs";
    abl: "~~ō", _;
    ),
    // Anthemūs: 21 words (abas, mimās, rhamnūs, trapezūs, cerasūs, oenūs).
    declension!("anthemūs", 21, "~s";
    stem lemma: "~s- like flāndria";
    stem gen_sg: "~nt- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
    ),
    // Iāpyx: 15 words (styx, albiorīx, sȳrinx, tancorīx, mēninx, dumnorīx).
    declension!("iāpyx", 15, "~x";
    stem lemma: "~x- like flāndria";
    stem gen_sg: "~g- like alcō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Ānser: 15 words (babylōn, piōn, solōn, caesar, diōn, zabūlōn). Like Bacēnis.
    declension!("ānser", 15, "~", like Bacēnis;
    stem lemma: "~- like flāndria";
    ),
    // Memor: 14 words (amor, pictor, nīcānor, cursor, mārcipor, ōlīpor).
    declension!("memor", 14, "~o~", [gender: Masculine];
    stem lemma: "~o~- like flāndria";
    stem gen_sg: "~ō~- like alcō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Nepe: 14 words (bibracte, zeugma, carpentoracte, nepete, praeneste, teāte). Like Asa, except in 4 cells: gen sg, dat sg, abl sg, proper_noun_locative sg.
    declension!("nepe", 14, "~", [gender: Neuter], like Asa;
    gen_: "~tis", _;
    dat: "~tī", _;
    abl: "~te", _;
    proper_noun_locative: "~tī|~te", _;
    ),
    // Iāsōn: 14 words (stentōr, philēmōn, lacedaemōn, iāsōn, lycāōn, anthēdōn).
    declension!("iāsōn", 14, "~ō~";
    stem lemma: "~ō~- like flāndria";
    stem gen_sg: "~o~- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
    ),
    // Agōnālia: 13 words (sāturnālia, lupercālia, cereālia, flōrālia, neptūnālia, lārentālia). Like Sīnae, except in 5 cells: nom sg, nom pl, gen pl, dat pl, acc pl.
    declension!("agōnālia", 13, "~a", [gender: Neuter], like Sīnae;
    nom: "~a", "~a";
    gen_: _, "~um";
    dat: _, "~bus";
    acc: _, "~a";
    ),
    // Phȳcūs: 13 words (clēmēns, hiericūs, valēns, ūfēns, daphnūs, elaeūs). Like Mārs with `ˇ` after each pattern.
    declension!("phȳcūs", 13, "~sˇ", like Mārs with "ˇ";
    ),
    // Eurymedōn: 12 words (acherōn, anacreōn, bryazōn, lāocoōn, helissōn, tīmoleōn).
    declension!("eurymedōn", 12, "~ō~";
    stem lemma: "~ō~- like flāndria";
    stem gen_sg: "~o~t- like eurymedōn";
    ),
    // Clīō: 11 words (sapphō, argō, calypsō, callistō, themistō, dīdō). Like Hippō, except in 5 cells: gen sg, dat sg, acc sg, abl sg, proper_noun_locative sg.
    declension!("clīō", 11, "~ō", [gender: Feminine], like Hippō;
    stem lemma: "~ō- like flāndria";
    gen_: "~ūs", _;
    dat: "~ō", _;
    acc: "~ō", _;
    abl: "~ō", _;
    proper_noun_locative: "~ō", _;
    ),
    // Tȳdeus: 11 words (promētheus, epimētheus, thēseus, oeneus, enīpeus, īdomeneus). Like Clīō, except in 3 cells: gen sg, acc sg, proper_noun_locative sg.
    declension!("tȳdeus", 11, "~us", [gender: Masculine], like Clīō;
    stem lemma: "~u- like hylās";
    gen_: "~ī|~os", _;
    acc: "~um|~a", _;
    proper_noun_locative: derived, _;
    ),
    // Rēgion: 11 words (panthēon, rēgion, bȳzantion, pergamon, lilybaeon, choerogylion). Like Clīō, except in 3 cells: gen sg, acc sg, proper_noun_locative sg.
    declension!("rēgion", 11, "~on", [gender: Neuter], like Clīō;
    stem lemma: "~on- like flāndria";
    gen_: "~ī", _;
    acc: "~on", _;
    proper_noun_locative: "~ī", _;
    ),
    // Nephelēis: 11 words (persis, atthis, britannis, boebēis, lāis, thēbais). Like Moeris, except in 3 cells: abl pl, voc pl, proper_noun_locative sg.
    declension!("nephelēis", 11, "~s", [gender: Feminine], like Moeris;
    stem lemma: "~- like nephelēis";
    stem gen_sg: "~d- like nephelēis";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: derived, _;
    ),
    // Aegilōps: 10 words (ops, aegilōps, aethiops, mīnōs, cheops, cotys). Like Ānser with `` after each pattern (`s` after ~).
    declension!("aegilōps", 10, "~s", [gender: Masculine], like Ānser with "", "s" after "~";
    ),
    // Pān: 8 words (pān, tītān, platōn, amphitryōn, haganōn, phaedōn). Like Ānser, except in 2 cells: abl pl, voc pl.
    declension!("pān", 8, "~", [gender: Masculine], like Ānser;
    stem gen_sg: "~- like nephelēis";
    abl: _, derived;
    voc: _, derived;
    ),
    // Leptis: 8 words (anūbis, baetis, naucratis, būbastis, leptis, caralis). Like Suēl with `` after each pattern (`is` after ~), except in 1 cell: acc sg.
    declension!("leptis", 8, "~is", like Suēl with "", "is" after "~";
    acc: "~im", _;
    ),
    // Virgō: 8 words (carthāgō, apollō, cupīdō, virgō, karthāgō, kartāgō).
    declension!("virgō", 8, "~ō";
    stem lemma: "~ō- like flāndria";
    stem gen_sg: "~in- like alcō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Dryās: 8 words (ātlās, dryās, aphās, dipsās, glīsās, prās). Like Hippō.
    declension!("dryās", 8, "~ās", like Hippō;
    stem lemma: "~ās- like flāndria";
    stem gen_sg: "~ant- like eurymedōn";
    ),
    // Denter: 7 words (september, sōsipater, denter, falacer, ōdoacer, diēspiter).
    declension!("denter", 7, "~e~", [gender: Masculine];
    stem lemma: "~e~- like flāndria";
    stem gen_sg: "~~- like alcō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Andrēās: 7 words (andrēās, cycladās, lādās, achillās, phōcās, scīpiadās). Like Hylās, except in 2 cells: acc sg, proper_noun_locative sg.
    declension!("andrēās", 7, "~ās", [gender: Masculine], like Hylās;
    acc: "~am|~ān", _;
    proper_noun_locative: derived, _;
    ),
    // Iosūe: 7 words (goliath, nabūchodonosor, argos, vitomir, iosūe, soloe).
    declension!("iosūe", 7, "~o~";
    stem lemma: "~o~- like flāndria";
    stem gen_sg: "~o~- like iosūe";
    abl: _, derived;
    voc: _, derived;
    ),
    // Crētes: 6 words (cyclades, orcades, crētes, cēphēnes, minyēides, telchīnes). Like Alpēs, except in 4 cells: nom sg, nom pl, gen pl, acc pl.
    declension!("crētes", 6, "~es", like Alpēs;
    nom: "~es", "~es";
    gen_: _, "~um";
    acc: _, "~as";
    ),
    // Ācis: 6 words (jēsūs, daphnis, ācis, thybris, dicaeopolis, ātȳs). Like Hippō, except in 5 cells: gen sg, dat sg, acc sg, abl sg, proper_noun_locative sg.
    declension!("ācis", 6, "~s", [gender: Masculine], like Hippō;
    stem lemma: "~- like hylās";
    gen_: "~dis", _;
    dat: "~dī", _;
    acc: "~n", _;
    abl: "~de", _;
    proper_noun_locative: derived, _;
    ),
    // Casius: 6 words (masius, vitrasius, casius, orībasius, penius, erpenius). Like Hippō, except in 7 cells: nom sg, gen sg, dat sg, acc sg, abl sg, voc sg, ….
    declension!("casius", 6, "~ius", [gender: Masculine], like Hippō;
    nom: "~ius", _;
    gen_: "~iī|~ī", _;
    dat: "~iō", _;
    acc: "~ium", _;
    abl: "~iō", _;
    voc: "~ī", _;
    proper_noun_locative: "~iī", _;
    ),
    // Arīōn: 5 words (agamemnōn, sargōn, arīōn, alāzōn, actaeōn). Like Eurymedōn, except in 5 cells: gen sg, dat sg, acc sg, abl sg, proper_noun_locative sg.
    declension!("arīōn", 5, "~ō~", [gender: Masculine], like Eurymedōn;
    gen_: "~o~is", _;
    dat: "~o~ī", _;
    acc: "~o~a", _;
    abl: "~o~e", _;
    proper_noun_locative: derived, _;
    ),
    // Suēl: 5 words (suēl, tībur, elaver, succhabar, anxur). Like Dūbris, except in 1 cell: acc sg.
    declension!("suēl", 5, "~", [gender: Neuter], like Dūbris;
    stem lemma: "~- like flāndria";
    acc: "~", _;
    ),
    // Āsōpis: 5 words (thȳnias, daulis, achāis, āsōpis, bīsaltis). Like Ācis, except in 2 cells: acc sg, proper_noun_locative sg.
    declension!("āsōpis", 5, "~s", [gender: Feminine], like Ācis;
    stem lemma: "~- like nephelēis";
    acc: "~da", _;
    proper_noun_locative: "~dī", _;
    ),
    // Mōsēs: 4 words (mōsēs, mōȳsēs, mōīsēs, moesēs). Like Dūbris, except in 4 cells: gen sg, acc sg, abl sg, proper_noun_locative sg.
    declension!("mōsēs", 4, "~ēs", [gender: Masculine], like Dūbris;
    stem lemma: "~ē- like nephelēis";
    gen_: "~ī|~ēī|~is|~eōs", _;
    acc: "~ēn|~em", _;
    abl: "~e|~ī", _;
    proper_noun_locative: derived, _;
    ),
    // Perseus: 4 words (perseus, prōteus, aegeus, caphāreus). Like Tȳdeus, except in 3 cells: gen sg, acc sg, voc sg.
    declension!("perseus", 4, "~us", [gender: Masculine], like Tȳdeus;
    gen_: "~os|~ī", _;
    acc: "~a|~um", _;
    voc: derived, _;
    ),
    // Leōn: 4 words (leōn, xenophōn, ctēsiphōn, cleophōn). Like Nepe.
    declension!("leōn", 4, "~", like Nepe;
    stem gen_sg: "~t- like eurymedōn";
    ),
    // Capys: 4 words (nephthys, halys, nechōs, capys). Like Ācis, except in 3 cells: gen sg, dat sg, abl sg.
    declension!("capys", 4, "~s", like Ācis;
    stem lemma: "~- like nephelēis";
    gen_: "~os", _;
    dat: "~ī", _;
    abl: "~e", _;
    ),
    // Caudex: 4 words (belex, idex, vindex, caudex). Like Tȳdeus.
    declension!("caudex", 4, "~ex", [gender: Masculine], like Tȳdeus;
    stem lemma: "~ex- like flāndria";
    stem gen_sg: "~ic- like caudex";
    ),
    // Octōber: 3 words (december, octōber, november). Like Denter, except in 5 cells: nom pl, gen pl, dat pl, acc pl, abl sg.
    declension!("octōber", 3, "~e~", [gender: Masculine], like Denter;
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    acc: _, derived;
    abl: "~~ī", _;
    ),
    // Sōcratēs: 3 words (sōcratēs, alcibiadēs, pammenēs). Like Mōsēs, except in 4 cells: gen sg, acc sg, abl sg, voc sg.
    declension!("sōcratēs", 3, "~ēs", [gender: Masculine], like Mōsēs;
    gen_: "~is|~ī", _;
    acc: "~em|~ēn", _;
    abl: "~e", _;
    voc: "~ē", _;
    ),
    // Erindēs: 3 words (miltiadēs, erindēs, pylaemenēs). Like Suēl with `` after each pattern (`ēs` after ~), except in 2 cells: acc sg, proper_noun_locative sg.
    declension!("erindēs", 3, "~ēs", [gender: Masculine], like Suēl with "", "ēs" after "~";
    acc: "~ēn", _;
    proper_noun_locative: derived, _;
    ),
    // Chalcis: 3 words (memphis, chalcis, propontis). Like Āsōpis, except in 3 cells: gen sg, acc sg, proper_noun_locative sg.
    declension!("chalcis", 3, "~s", [gender: Feminine], like Āsōpis;
    gen_: "~dos|~dis", _;
    acc: "~da|~dem", _;
    proper_noun_locative: "~dī|~de", _;
    ),
    // Salamīs: 3 words (salamīs, eleusīs, trāchīs). Like Hippō with `` after each pattern (`s` after ~).
    declension!("salamīs", 3, "~s", [gender: Feminine], like Hippō with "", "s" after "~";
    ),
    // Portus: 3 words (portus, sancus, delphīnātus). Like Clīō, except in 4 cells: dat sg, acc sg, abl sg, proper_noun_locative sg.
    declension!("portus", 3, "~us", [gender: Masculine], like Clīō;
    stem lemma: "~us- like flāndria";
    dat: "~uī", _;
    acc: "~um", _;
    abl: "~ū", _;
    proper_noun_locative: "~ū", _;
    ),
    // Typhōeus: 3 words (pēleus, stadieus, typhōeus). Like Suēl with `` after each pattern (`us` after ~), except in 3 cells: gen sg, acc sg, proper_noun_locative sg.
    declension!("typhōeus", 3, "~us", [gender: Masculine], like Suēl with "", "us" after "~";
    gen_: "~ōs", _;
    acc: "~a", _;
    proper_noun_locative: derived, _;
    ),
    // Phaethon: 2 words (phaethon, phaeton).
    declension!("phaethon", 2, "~e~o~";
    stem lemma: "~ë~ō~- like flāndria";
    stem gen_sg: "~ë~o~t- like phaethon";
    ),
    // Proerna: 2 words (proerna, prinoessa). Like Eurymedōn.
    declension!("proerna", 2, "~e~a", like Eurymedōn;
    stem lemma: "~ë~a- like flāndria";
    stem gen_sg: "~ë~- like proerna";
    ),
    // Vercingetorix: 1 word (vercingetorix). Like Arīōn.
    declension!("vercingetorix", 1, "~o~ix", like Arīōn;
    stem lemma: "~ŏ~īx- like flāndria";
    stem gen_sg: "~ŏ~ĭg- like caudex";
    ),
    // Cepheus: 1 word (cepheus). Like Arīōn, except in 6 cells: nom sg, gen sg, dat sg, acc sg, abl sg, voc sg.
    declension!("cepheus", 1, "~e~us", like Arīōn;
    nom: "~e~us", _;
    gen_: "~ē~ī", _;
    dat: "~ē~ō", _;
    acc: "~ē~um", _;
    abl: "~ē~ō", _;
    voc: "~ē~u|~ē~e", _;
    ),
    // Quīnquātrūs: 1 word (quīnquātrūs). Like Sīnae, except in 5 cells: nom sg, nom pl, gen pl, dat pl, acc pl.
    declension!("quīnquātrūs", 1, "~ūs", like Sīnae;
    nom: "~ūs", "~ūs";
    gen_: _, "~uum";
    dat: _, "~ibus|~ubus";
    acc: _, "~ūs";
    ),
    // Semeias: 1 word (semeias). Like Tȳdeus, except in 4 cells: gen sg, dat sg, acc sg, abl sg.
    declension!("semeias", 1, "~ias", like Tȳdeus;
    stem lemma: "~ïā- like hylās";
    gen_: "~ïae", _;
    dat: "~ïae", _;
    acc: "~ïān|~ïam", _;
    abl: "~ïā", _;
    ),
    // Iadera: 1 word (iadera). Like Hippō, except in 7 cells: nom sg, gen sg, dat sg, acc sg, abl sg, voc sg, ….
    declension!("iadera", 1, "ia~a", like Hippō;
    nom: "ĭā~a", _;
    gen_: "ĭā~ae", _;
    dat: "ĭā~ae", _;
    acc: "ĭā~am", _;
    abl: "ĭā~ā", _;
    voc: "ĭā~a", _;
    proper_noun_locative: "ĭā~ae", _;
    ),
    // Aeneis: 1 word (aeneis). Like Tȳdeus, except in 4 cells: gen sg, dat sg, acc sg, abl sg.
    declension!("aeneis", 1, "~eis", like Tȳdeus;
    stem lemma: "~ēï- like nephelēis";
    gen_: "~ēïdos|~ēïdis", _;
    dat: "~ēïdī", _;
    acc: "~ēïda|~ēïdem", _;
    abl: "~ēïde", _;
    ),
    // Aveia: 1 word (aveia). Like Hippō.
    declension!("aveia", 1, "~eia", like Hippō;
    stem lemma: "~ēïa- like flāndria";
    stem gen_sg: "~ēï- like proerna";
    ),
    // Poeaessa: 1 word (poeaessa). Like Eurymedōn.
    declension!("poeaessa", 1, "~ae~a", like Eurymedōn;
    stem lemma: "~āë~a- like flāndria";
    stem gen_sg: "~āë~- like proerna";
    ),
];
