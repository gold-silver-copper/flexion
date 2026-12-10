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
    /// Like `fūsus`: 2,412 words.
    Fūsus,
    /// Like `flāndria`: 1,923 words.
    Flāndria,
    /// Like `limburgum`: 714 words.
    Limburgum,
    /// Like `lūcifer`: 458 words.
    Lūcifer,
    /// Like `hērōdēs`: 350 words.
    Hērōdēs,
    /// Like `sīnae`: 330 words.
    Sīnae,
    /// Like `arsinoē`: 253 words.
    Arsinoē,
    /// Like `petra`: 245 words.
    Petra,
    /// Like `hippō`: 207 words.
    Hippō,
    /// Like `alcō`: 174 words.
    Alcō,
    /// Like `celticī`: 166 words.
    Celticī,
    /// Like `hylās`: 149 words.
    Hylās,
    /// Like `hispalis`: 116 words.
    Hispalis,
    /// Like `maeandros`: 100 words.
    Maeandros,
    /// Like `petropolis`: 94 words.
    Petropolis,
    /// Like `acoetēs`: 71 words.
    Acoetēs,
    /// Like `bacēnis`: 62 words.
    Bacēnis,
    /// Like `moeris`: 53 words.
    Moeris,
    /// Like `asa`: 53 words.
    Asa,
    /// Like `ptolemāis`: 37 words.
    Ptolemāis,
    /// Like `alpēs`: 32 words.
    Alpēs,
    /// Like `phoenīx`: 26 words.
    Phoenīx,
    /// Like `mārs`: 24 words.
    Mārs,
    /// Like `maeander`: 20 words.
    Maeander,
    /// Like `anthemūs`: 20 words.
    Anthemūs,
    /// Like `ānser`: 15 words.
    Ānser,
    /// Like `memor`: 14 words.
    Memor,
    /// Like `iāsōn`: 14 words.
    Iāsōn,
    /// Like `cingetorīx`: 13 words.
    Cingetorīx,
    /// Like `phȳcūs`: 13 words.
    Phȳcūs,
    /// Like `eurymedōn`: 12 words.
    Eurymedōn,
    /// Like `nepe`: 12 words.
    Nepe,
    /// Like `agōnālia`: 11 words.
    Agōnālia,
    /// Like `rēgion`: 11 words.
    Rēgion,
    /// Like `nephelēis`: 11 words.
    Nephelēis,
    /// Like `clīō`: 10 words.
    Clīō,
    /// Like `tȳdeus`: 10 words.
    Tȳdeus,
    /// Like `aegilōps`: 10 words.
    Aegilōps,
    /// Like `pān`: 8 words.
    Pān,
    /// Like `virgō`: 8 words.
    Virgō,
    /// Like `denter`: 7 words.
    Denter,
    /// Like `andrēās`: 7 words.
    Andrēās,
    /// Like `iosūe`: 7 words.
    Iosūe,
    /// Like `prās`: 7 words.
    Prās,
    /// Like `casius`: 7 words.
    Casius,
    /// Like `crētes`: 6 words.
    Crētes,
    /// Like `leptis`: 6 words.
    Leptis,
    /// Like `ācis`: 6 words.
    Ācis,
    /// Like `āsōpis`: 5 words.
    Āsōpis,
    /// Like `perseus`: 4 words.
    Perseus,
    /// Like `arīōn`: 4 words.
    Arīōn,
    /// Like `suēl`: 4 words.
    Suēl,
    /// Like `capys`: 4 words.
    Capys,
    /// Like `caudex`: 4 words.
    Caudex,
    /// Like `octōber`: 3 words.
    Octōber,
    /// Like `mōsēs`: 3 words.
    Mōsēs,
    /// Like `erindēs`: 3 words.
    Erindēs,
    /// Like `chalcis`: 3 words.
    Chalcis,
    /// Like `leōn`: 3 words.
    Leōn,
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
        Declension::Hispalis,
        Declension::Maeandros,
        Declension::Petropolis,
        Declension::Acoetēs,
        Declension::Bacēnis,
        Declension::Moeris,
        Declension::Asa,
        Declension::Ptolemāis,
        Declension::Alpēs,
        Declension::Phoenīx,
        Declension::Mārs,
        Declension::Maeander,
        Declension::Anthemūs,
        Declension::Ānser,
        Declension::Memor,
        Declension::Iāsōn,
        Declension::Cingetorīx,
        Declension::Phȳcūs,
        Declension::Eurymedōn,
        Declension::Nepe,
        Declension::Agōnālia,
        Declension::Rēgion,
        Declension::Nephelēis,
        Declension::Clīō,
        Declension::Tȳdeus,
        Declension::Aegilōps,
        Declension::Pān,
        Declension::Virgō,
        Declension::Denter,
        Declension::Andrēās,
        Declension::Iosūe,
        Declension::Prās,
        Declension::Casius,
        Declension::Crētes,
        Declension::Leptis,
        Declension::Ācis,
        Declension::Āsōpis,
        Declension::Perseus,
        Declension::Arīōn,
        Declension::Suēl,
        Declension::Capys,
        Declension::Caudex,
        Declension::Octōber,
        Declension::Mōsēs,
        Declension::Erindēs,
        Declension::Chalcis,
        Declension::Leōn,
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
    // Fūsus: 2,412 words (cyprus, ēpīrus, chrīstus, servius, mārcus, capricornus).
    declension!("fūsus", 2412, "~us";
    nom: "~us", "~ī";
    gen_: "~ī", "~ōrum";
    dat: "~ō", "~īs";
    acc: "~um", "~ōs";
    abl: "~ō", _;
    voc: "~e", _;
    proper_noun_locative: "~ī", _;
    ),
    // Flāndria: 1,923 words (estonia, libya, austria, andorra, albānia, armenia).
    declension!("flāndria", 1923, "~a";
    stem lemma: "~a- like flāndria";
    nom: _, "~ae";
    gen_: "~ae", "~ārum";
    dat: "~ae", "~īs";
    acc: "~am", "~ās";
    abl: "~ā", _;
    proper_noun_locative: "~ae", _;
    ),
    // Limburgum: 714 words (belgium, latium, londinium, tarentum, bārium, datum). Like Lūcifer with `` after each pattern (`um` after ~), except in 3 cells: nom pl, acc pl, proper_noun_locative sg.
    declension!("limburgum", 714, "~um", [gender: Neuter], like Lūcifer with "", "um" after "~";
    nom: _, "~a";
    acc: _, "~a";
    proper_noun_locative: "~ī", _;
    ),
    // Lūcifer: 458 words (venus, beelzebul, lūcifer, oedipūs, tēthȳs, darī). Like Fūsus, except in 1 cell: proper_noun_locative sg.
    declension!("lūcifer", 458, "~", [gender: Masculine], like Fūsus;
    stem lemma: "~- like flāndria";
    proper_noun_locative: derived, _;
    ),
    // Hērōdēs: 350 words (achillēs, euphrātēs, sōcratēs, ulixēs, druidēs, arēs).
    declension!("hērōdēs", 350, "~ēs";
    stem lemma: "~ēs- like flāndria";
    stem gen_sg: "~- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
    ),
    // Sīnae: 330 words (syrācūsae, athēnae, thēbae, celtae, drysidae, druidae). Like Flāndria, except in 7 cells: nom sg, gen sg, dat sg, acc sg, abl sg, voc sg, ….
    declension!("sīnae", 330, "~ae", like Flāndria;
    nom: "~ae", _;
    gen_: derived, _;
    dat: derived, _;
    acc: derived, _;
    abl: derived, _;
    voc: derived, _;
    proper_noun_locative: derived, _;
    ),
    // Arsinoē: 253 words (eurōpē, crētē, mytilēnē, xanthippē, phoenīcē, persephonē). Like Flāndria, except in 4 cells: gen sg, acc sg, abl sg, proper_noun_locative sg.
    declension!("arsinoē", 253, "~ē", [gender: Feminine], like Flāndria;
    stem lemma: "~ē- like flāndria";
    gen_: "~ēs", _;
    acc: "~ēn", _;
    abl: "~ē", _;
    proper_noun_locative: "~ēs", _;
    ),
    // Petra: 245 words (uganda, sōmālia, abdēra, lemūria, casērta, ruanda). Like Flāndria, except in 3 cells: nom pl, gen pl, acc pl.
    declension!("petra", 245, "~a", like Flāndria;
    nom: _, "~a";
    gen_: _, "~ōrum";
    acc: _, "~a";
    ),
    // Hippō: 207 words (ontariō, charōn, simōn, dēō, dracō, marathōn).
    declension!("hippō", 207, "~";
    stem lemma: "~- like flāndria";
    stem gen_sg: "~n- like hippō";
    ),
    // Alcō: 174 words (jūpiter, zeus, kaesō, pharaō, scorpiō, plūtō). Like Hippō, except in 3 cells: abl pl, voc pl, proper_noun_locative sg.
    declension!("alcō", 174, "~", like Hippō;
    stem gen_sg: "~n- like alcō";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: derived, _;
    ),
    // Celticī: 166 words (delphī, padī, pompeiī, quādī, geōrgī, philippī). Like Sīnae, except in 4 cells: nom sg, nom pl, gen pl, acc pl.
    declension!("celticī", 166, "~ī", [gender: Masculine], like Sīnae;
    nom: "~ī", "~ī";
    gen_: _, "~ōrum";
    acc: _, "~ōs";
    ),
    // Hylās: 149 words (aenēās, mattathiās, esdrās, anās, jūdās, lūcās). Like Flāndria, except in 1 cell: acc sg.
    declension!("hylās", 149, "~ās", [gender: Masculine], like Flāndria;
    stem lemma: "~ā- like hylās";
    acc: "~ān", _;
    ),
    // Hispalis: 116 words (fēlis, canis, piscis, adalheidis, vectis, anterastilis). Like Hērōdēs, except in 4 cells: nom pl, gen pl, dat pl, acc pl.
    declension!("hispalis", 116, "~is", like Hērōdēs;
    stem lemma: "~is- like flāndria";
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    acc: _, derived;
    ),
    // Maeandros: 100 words (lesbos, andros, dēlos, chios, samos, chaos). Like Fūsus, except in 2 cells: nom sg, acc sg.
    declension!("maeandros", 100, "~os", like Fūsus;
    nom: "~os", _;
    acc: "~on", _;
    ),
    // Petropolis: 94 words (charybdis, nemesis, osīris, hēliopolis, decapolis, megalopolis). Like Hispalis, except in 4 cells: acc sg, abl sg, voc sg, proper_noun_locative sg.
    declension!("petropolis", 94, "~is", like Hispalis;
    acc: "~im|~in", _;
    abl: "~ī", _;
    voc: "~is|~ī", _;
    proper_noun_locative: "~ī", _;
    ),
    // Acoetēs: 71 words (hermēs, alcīdēs, manassēs, lēvītēs, maimōnidēs, boōtēs). Like Arsinoē, except in 2 cells: gen sg, proper_noun_locative sg.
    declension!("acoetēs", 71, "~ēs", [gender: Masculine], like Arsinoē;
    stem lemma: "~ē- like hylās";
    gen_: "~ae", _;
    proper_noun_locative: derived, _;
    ),
    // Bacēnis: 62 words (genesis, īris, quīntīlis, aprīlis, sardīs, jovis). Like Hērōdēs, except in 1 cell: proper_noun_locative sg.
    declension!("bacēnis", 62, "~is", like Hērōdēs;
    stem lemma: "~is- like flāndria";
    proper_noun_locative: derived, _;
    ),
    // Moeris: 53 words (paris, hellas, phōcis, ātlantis, argolis, adōnis).
    declension!("moeris", 53, "~s";
    stem lemma: "~s- like flāndria";
    stem gen_sg: "~d- like alcō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Asa: 53 words (isrāēl, michāēl, dāniēl, aarōn, ādām, dāvīd). Like Hippō.
    declension!("asa", 53, "~", like Hippō;
    stem gen_sg: "~- like alī";
    ),
    // Ptolemāis: 37 words (artemis, laus, tiberias, aulis, ēlis, ptolemāis). Like Moeris, except in 4 cells: nom pl, gen pl, dat pl, acc pl.
    declension!("ptolemāis", 37, "~s", like Moeris;
    stem gen_sg: "~d- like hippō";
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    acc: _, derived;
    ),
    // Alpēs: 32 words (alpēs, piscēs, andēs, quirītēs, larēs, sardēs). Like Sīnae, except in 5 cells: nom sg, nom pl, gen pl, dat pl, acc pl.
    declension!("alpēs", 32, "~ēs", like Sīnae;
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
    // Mārs: 24 words (chrīstiānitās, dīs, mārs, agnes, tagēs, māvors).
    declension!("mārs", 24, "~s";
    stem lemma: "~s- like flāndria";
    stem gen_sg: "~t- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
    ),
    // Maeander: 20 words (niger, alexander, āfer, cancer, leander, alander).
    declension!("maeander", 20, "~e~", [gender: Masculine];
    stem lemma: "~e~- like flāndria";
    nom: _, "~~ī";
    gen_: "~~ī", "~~ōrum";
    dat: "~~ō", "~~īs";
    acc: "~~um", "~~ōs";
    abl: "~~ō", _;
    ),
    // Anthemūs: 20 words (abas, mimās, rhamnūs, trapezūs, cerasūs, oenūs).
    declension!("anthemūs", 20, "~s";
    stem lemma: "~s- like flāndria";
    stem gen_sg: "~nt- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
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
    // Iāsōn: 14 words (stentōr, philēmōn, lacedaemōn, iāsōn, lycāōn, anthēdōn).
    declension!("iāsōn", 14, "~ō~";
    stem lemma: "~ō~- like flāndria";
    stem gen_sg: "~o~- like hērōdēs";
    abl: _, derived;
    voc: _, derived;
    proper_noun_locative: _, derived;
    ),
    // Cingetorīx: 13 words (albiorīx, sȳrinx, tancorīx, mēninx, dumnorīx, ambiorīx).
    declension!("cingetorīx", 13, "~x";
    stem lemma: "~x- like flāndria";
    stem gen_sg: "~g- like alcō";
    abl: _, derived;
    voc: _, derived;
    ),
    // Phȳcūs: 13 words (clēmēns, hiericūs, valēns, ūfēns, daphnūs, elaeūs). Like Mārs with `ˇ` after each pattern.
    declension!("phȳcūs", 13, "~sˇ", like Mārs with "ˇ";
    ),
    // Eurymedōn: 12 words (acherōn, anacreōn, bryazōn, lāocoōn, helissōn, tīmoleōn).
    declension!("eurymedōn", 12, "~ō~";
    stem lemma: "~ō~- like flāndria";
    stem gen_sg: "~o~t- like eurymedōn";
    ),
    // Nepe: 12 words (bibracte, zeugma, carpentoracte, nepete, praeneste, teāte). Like Asa, except in 4 cells: gen sg, dat sg, abl sg, proper_noun_locative sg.
    declension!("nepe", 12, "~", [gender: Neuter], like Asa;
    gen_: "~tis", _;
    dat: "~tī", _;
    abl: "~te", _;
    proper_noun_locative: "~tī|~te", _;
    ),
    // Agōnālia: 11 words (sāturnālia, lupercālia, flōrālia, neptūnālia, lārentālia, agōnālia). Like Sīnae, except in 5 cells: nom sg, nom pl, gen pl, dat pl, acc pl.
    declension!("agōnālia", 11, "~a", [gender: Neuter], like Sīnae;
    nom: "~a", "~a";
    gen_: _, "~um";
    dat: _, "~bus";
    acc: _, "~a";
    ),
    // Rēgion: 11 words (panthēon, rēgion, bȳzantion, pergamon, lilybaeon, choerogylion). Like Maeandros, except in 4 cells: nom pl, gen pl, dat pl, acc pl.
    declension!("rēgion", 11, "~on", [gender: Neuter], like Maeandros;
    stem lemma: "~on- like flāndria";
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    acc: _, derived;
    ),
    // Nephelēis: 11 words (persis, atthis, britannis, boebēis, lāis, thēbais). Like Moeris, except in 2 cells: abl pl, voc pl.
    declension!("nephelēis", 11, "~s", [gender: Feminine], like Moeris;
    stem lemma: "~- like nephelēis";
    stem gen_sg: "~d- like nephelēis";
    abl: _, derived;
    voc: _, derived;
    ),
    // Clīō: 10 words (argō, calypsō, callistō, themistō, dīdō, enȳō). Like Rēgion, except in 3 cells: gen sg, acc sg, proper_noun_locative sg.
    declension!("clīō", 10, "~ō", [gender: Feminine], like Rēgion;
    stem lemma: "~ō- like flāndria";
    gen_: "~ūs", _;
    acc: "~ō", _;
    proper_noun_locative: "~ō", _;
    ),
    // Tȳdeus: 10 words (promētheus, epimētheus, thēseus, oeneus, enīpeus, īdomeneus). Like Rēgion, except in 3 cells: gen sg, acc sg, proper_noun_locative sg.
    declension!("tȳdeus", 10, "~us", [gender: Masculine], like Rēgion;
    stem lemma: "~u- like hylās";
    gen_: "~ī|~os", _;
    acc: "~um|~a", _;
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
    // Virgō: 8 words (carthāgō, apollō, cupīdō, virgō, karthāgō, kartāgō).
    declension!("virgō", 8, "~ō";
    stem lemma: "~ō- like flāndria";
    stem gen_sg: "~in- like alcō";
    abl: _, derived;
    voc: _, derived;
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
    // Prās: 7 words (ātlās, aphās, dipsās, glīsās, prās, athamās). Like Hippō.
    declension!("prās", 7, "~ās", like Hippō;
    stem lemma: "~ās- like flāndria";
    stem gen_sg: "~ant- like eurymedōn";
    ),
    // Casius: 7 words (masius, vespasius, vitrasius, casius, orībasius, penius). Like Hippō, except in 7 cells: nom sg, gen sg, dat sg, acc sg, abl sg, voc sg, ….
    declension!("casius", 7, "~ius", [gender: Masculine], like Hippō;
    nom: "~ius", _;
    gen_: "~iī|~ī", _;
    dat: "~iō", _;
    acc: "~ium", _;
    abl: "~iō", _;
    voc: "~ī", _;
    proper_noun_locative: "~iī", _;
    ),
    // Crētes: 6 words (cyclades, orcades, crētes, cēphēnes, minyēides, telchīnes). Like Alpēs, except in 4 cells: nom sg, nom pl, gen pl, acc pl.
    declension!("crētes", 6, "~es", like Alpēs;
    nom: "~es", "~es";
    gen_: _, "~um";
    acc: _, "~as";
    ),
    // Leptis: 6 words (anūbis, baetis, naucratis, būbastis, leptis, acinasis). Like Suēl with `` after each pattern (`is` after ~), except in 2 cells: acc sg, proper_noun_locative sg.
    declension!("leptis", 6, "~is", like Suēl with "", "is" after "~";
    acc: "~im", _;
    proper_noun_locative: "~ī", _;
    ),
    // Ācis: 6 words (jēsūs, daphnis, ācis, thybris, dicaeopolis, ātȳs). Like Ptolemāis, except in 3 cells: acc sg, voc sg, proper_noun_locative sg.
    declension!("ācis", 6, "~s", [gender: Masculine], like Ptolemāis;
    acc: "~n", _;
    voc: "~", _;
    proper_noun_locative: derived, _;
    ),
    // Āsōpis: 5 words (thȳnias, daulis, achāis, āsōpis, bīsaltis). Like Ptolemāis, except in 2 cells: acc sg, proper_noun_locative sg.
    declension!("āsōpis", 5, "~s", [gender: Feminine], like Ptolemāis;
    stem lemma: "~- like nephelēis";
    acc: "~da", _;
    proper_noun_locative: "~dī", _;
    ),
    // Perseus: 4 words (perseus, prōteus, aegeus, caphāreus). Like Tȳdeus, except in 3 cells: gen sg, acc sg, voc sg.
    declension!("perseus", 4, "~us", [gender: Masculine], like Tȳdeus;
    gen_: "~os|~ī", _;
    acc: "~a|~um", _;
    voc: derived, _;
    ),
    // Arīōn: 4 words (agamemnōn, sargōn, arīōn, actaeōn). Like Eurymedōn, except in 5 cells: gen sg, dat sg, acc sg, abl sg, proper_noun_locative sg.
    declension!("arīōn", 4, "~ō~", [gender: Masculine], like Eurymedōn;
    gen_: "~o~is", _;
    dat: "~o~ī", _;
    acc: "~o~a", _;
    abl: "~o~e", _;
    proper_noun_locative: derived, _;
    ),
    // Suēl: 4 words (suēl, tībur, succhabar, anxur). Like Hispalis, except in 1 cell: acc sg.
    declension!("suēl", 4, "~", [gender: Neuter], like Hispalis;
    stem lemma: "~- like flāndria";
    acc: "~", _;
    ),
    // Capys: 4 words (nephthys, halys, nechōs, capys). Like Ācis.
    declension!("capys", 4, "~s", like Ācis;
    stem lemma: "~- like nephelēis";
    stem gen_sg: "~- like capys";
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
    // Mōsēs: 3 words (mōsēs, mōīsēs, moesēs). Like Capys, except in 3 cells: gen sg, acc sg, abl sg.
    declension!("mōsēs", 3, "~ēs", [gender: Masculine], like Capys;
    stem lemma: "~ē- like nephelēis";
    gen_: "~ī|~ēī|~is|~eōs", _;
    acc: "~ēn|~em", _;
    abl: "~e|~ī", _;
    ),
    // Erindēs: 3 words (miltiadēs, erindēs, pylaemenēs). Like Suēl with `` after each pattern (`ēs` after ~), except in 2 cells: acc sg, proper_noun_locative sg.
    declension!("erindēs", 3, "~ēs", [gender: Masculine], like Suēl with "", "ēs" after "~";
    acc: "~ēn", _;
    proper_noun_locative: derived, _;
    ),
    // Chalcis: 3 words (memphis, chalcis, propontis). Like Ptolemāis, except in 2 cells: gen sg, acc sg.
    declension!("chalcis", 3, "~s", [gender: Feminine], like Ptolemāis;
    stem lemma: "~- like nephelēis";
    gen_: "~dos|~dis", _;
    acc: "~da|~dem", _;
    ),
    // Leōn: 3 words (leōn, ctēsiphōn, cleophōn). Like Nepe.
    declension!("leōn", 3, "~", like Nepe;
    stem gen_sg: "~t- like eurymedōn";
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
