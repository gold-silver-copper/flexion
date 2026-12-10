//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~y`, `body`: the stem and `y`). A stem in two pieces (`~a~`, `man`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first.

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `noun` (sg, pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem sg: $s0:tt;)?
     $(stem pl: $s1:tt;)?
     $(noun: $c0:tt, $c1:tt;)?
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

/// What a declension adds after each pattern of the one it is like (`with "es", "y" after "~"`: `es`, or `y`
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

/// A view: per cell (in the cells' order), the cell of the declension it is
/// like that it reads (`pl_as_sg`: one value read as another).
const PL_AS_SG: [u16; 2] = [0, 0];

/// A view: per cell (in the cells' order), the cell of the declension it is
/// like that it reads (`sg_as_pl`: one value read as another).
const SG_AS_PL: [u16; 2] = [1, 1];

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `line`: 188,117 words.
    Line,
    /// Like `body`: 11,578 words.
    Body,
    /// Like `wash`: 7,176 words.
    Wash,
    /// Like `silverfish`: 2,498 words.
    Silverfish,
    /// Like `man`: 1,624 words.
    Man,
    /// Like `synthesis`: 1,579 words.
    Synthesis,
    /// Like `medium`: 1,382 words.
    Medium,
    /// Like `focus`: 766 words.
    Focus,
    /// Like `aura`: 509 words.
    Aura,
    /// Like `lexicon`: 420 words.
    Lexicon,
    /// Like `glans`: 194 words.
    Glans,
    /// Like `omphalos`: 166 words.
    Omphalos,
    /// Like `matrix`: 146 words.
    Matrix,
    /// Like `stigma`: 111 words.
    Stigma,
    /// Like `leaf`: 91 words.
    Leaf,
    /// Like `tasto`: 89 words.
    Tasto,
    /// Like `madrich`: 75 words.
    Madrich,
    /// Like `life`: 71 words.
    Life,
    /// Like `foot`: 46 words.
    Foot,
    /// Like `apex`: 37 words.
    Apex,
    /// Like `child`: 33 words.
    Child,
    /// Like `blin`: 33 words.
    Blin,
    /// Like `tekufah`: 33 words.
    Tekufah,
    /// Like `mouse`: 32 words.
    Mouse,
    /// Like `mage`: 27 words.
    Mage,
    /// Like `metazoan`: 26 words.
    Metazoan,
    /// Like `abendmusik`: 25 words.
    Abendmusik,
    /// Like `eros`: 24 words.
    Eros,
    /// Like `jynx`: 24 words.
    Jynx,
    /// Like `person`: 23 words.
    Person,
    /// Like `lira`: 20 words.
    Lira,
    /// Like `wiz`: 20 words.
    Wiz,
    /// Like `alumna`: 19 words.
    Alumna,
    /// Like `tableau`: 17 words.
    Tableau,
    /// Like `schutzstaffel`: 16 words.
    Schutzstaffel,
    /// Like `vas`: 16 words.
    Vas,
    /// Like `genus`: 15 words.
    Genus,
    /// Like `bitumen`: 14 words.
    Bitumen,
    /// Like `pedale`: 14 words.
    Pedale,
    /// Like `umbo`: 13 words.
    Umbo,
    /// Like `bes`: 12 words.
    Bes,
    /// Like `pocketful`: 12 words.
    Pocketful,
    /// Like `mitzva`: 11 words.
    Mitzva,
    /// Like `money`: 10 words.
    Money,
    /// Like `toxotes`: 10 words.
    Toxotes,
    /// Like `stirps`: 10 words.
    Stirps,
    /// Like `ordo`: 10 words.
    Ordo,
    /// Like `intaglio`: 7 words.
    Intaglio,
    /// Like `kotlet`: 7 words.
    Kotlet,
    /// Like `asclepiades`: 6 words.
    Asclepiades,
    /// Like `kore`: 6 words.
    Kore,
    /// Like `kylix`: 6 words.
    Kylix,
    /// Like `melamed`: 6 words.
    Melamed,
    /// Like `notzri`: 5 words.
    Notzri,
    /// Like `speso`: 5 words.
    Speso,
    /// Like `formans`: 5 words.
    Formans,
    /// Like `perek`: 5 words.
    Perek,
    /// Like `vraka`: 5 words.
    Vraka,
    /// Like `krouzek`: 5 words.
    Krouzek,
    /// Like `corpus`: 4 words.
    Corpus,
    /// Like `fondaco`: 4 words.
    Fondaco,
    /// Like `fomes`: 4 words.
    Fomes,
    /// Like `menorah`: 4 words.
    Menorah,
    /// Like `ceras`: 4 words.
    Ceras,
    /// Like `vomitus`: 4 words.
    Vomitus,
    /// Like `raphe`: 4 words.
    Raphe,
    /// Like `stira`: 4 words.
    Stira,
    /// Like `tripus`: 4 words.
    Tripus,
    /// Like `silrada`: 4 words.
    Silrada,
    /// Like `chous`: 4 words.
    Chous,
    /// Like `wunderkind`: 3 words.
    Wunderkind,
    /// Like `rebetiko`: 3 words.
    Rebetiko,
    /// Like `krone`: 3 words.
    Krone,
    /// Like `muhajir`: 3 words.
    Muhajir,
    /// Like `heemraad`: 3 words.
    Heemraad,
    /// Like `apikoros`: 3 words.
    Apikoros,
    /// Like `dars`: 3 words.
    Dars,
    /// Like `mosotho`: 3 words.
    Mosotho,
    /// Like `colstaff`: 3 words.
    Colstaff,
    /// Like `oliebol`: 3 words.
    Oliebol,
    /// Like `seacatch`: 3 words.
    Seacatch,
    /// Like `valenok`: 3 words.
    Valenok,
    /// Like `forefemur`: 3 words.
    Forefemur,
    /// Like `ibhaca`: 3 words.
    Ibhaca,
    /// Like `gadol`: 3 words.
    Gadol,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 85] = [
        Declension::Line,
        Declension::Body,
        Declension::Wash,
        Declension::Silverfish,
        Declension::Man,
        Declension::Synthesis,
        Declension::Medium,
        Declension::Focus,
        Declension::Aura,
        Declension::Lexicon,
        Declension::Glans,
        Declension::Omphalos,
        Declension::Matrix,
        Declension::Stigma,
        Declension::Leaf,
        Declension::Tasto,
        Declension::Madrich,
        Declension::Life,
        Declension::Foot,
        Declension::Apex,
        Declension::Child,
        Declension::Blin,
        Declension::Tekufah,
        Declension::Mouse,
        Declension::Mage,
        Declension::Metazoan,
        Declension::Abendmusik,
        Declension::Eros,
        Declension::Jynx,
        Declension::Person,
        Declension::Lira,
        Declension::Wiz,
        Declension::Alumna,
        Declension::Tableau,
        Declension::Schutzstaffel,
        Declension::Vas,
        Declension::Genus,
        Declension::Bitumen,
        Declension::Pedale,
        Declension::Umbo,
        Declension::Bes,
        Declension::Pocketful,
        Declension::Mitzva,
        Declension::Money,
        Declension::Toxotes,
        Declension::Stirps,
        Declension::Ordo,
        Declension::Intaglio,
        Declension::Kotlet,
        Declension::Asclepiades,
        Declension::Kore,
        Declension::Kylix,
        Declension::Melamed,
        Declension::Notzri,
        Declension::Speso,
        Declension::Formans,
        Declension::Perek,
        Declension::Vraka,
        Declension::Krouzek,
        Declension::Corpus,
        Declension::Fondaco,
        Declension::Fomes,
        Declension::Menorah,
        Declension::Ceras,
        Declension::Vomitus,
        Declension::Raphe,
        Declension::Stira,
        Declension::Tripus,
        Declension::Silrada,
        Declension::Chous,
        Declension::Wunderkind,
        Declension::Rebetiko,
        Declension::Krone,
        Declension::Muhajir,
        Declension::Heemraad,
        Declension::Apikoros,
        Declension::Dars,
        Declension::Mosotho,
        Declension::Colstaff,
        Declension::Oliebol,
        Declension::Seacatch,
        Declension::Valenok,
        Declension::Forefemur,
        Declension::Ibhaca,
        Declension::Gadol,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 85] = [
    // Line: 188,117 words (free, portmanteau, encyclopaedia, cat, word, livre).
    declension!("line", 188117, "~";
    noun: "~", "~s";
    ),
    // Body: 11,578 words (dictionary, lexicography, etymology, abbacy, abditory, abecedary). Like Blin with `es` after each pattern (`y` after ~).
    declension!("body", 11578, "~y", like Blin with "es", "y" after "~";
    ),
    // Wash: 7,176 words (march, abbess, abjectness, ableness, abortiveness, abraxas). Like Line, except in 1 cell: noun pl.
    declension!("wash", 7176, "~", like Line;
    noun: _, "~es";
    ),
    // Silverfish: 2,498 words (semantics, craft, abatis, abatvoix, english, bpd). Like Line.
    declension!("silverfish", 2498, "~", like Line as PL_AS_SG;
    ),
    // Man: 1,624 words (chairman, man, woman, englishman, hammerman, businessman). Like Aura with `a~` after each pattern (`~` after e).
    declension!("man", 1624, "~a~", like Aura with "a~", "~" after "e";
    ),
    // Synthesis: 1,579 words (abiogenesis, gnosis, acidosis, analysis, basis, crisis). Like Aura with `i~` after each pattern (`~` after e).
    declension!("synthesis", 1579, "~i~", like Aura with "i~", "~" after "e";
    ),
    // Medium: 1,382 words (abomasum, millennium, credendum, haustorium, corrigendum, phylum). Like Vas with `` after each pattern (`um` after ~).
    declension!("medium", 1382, "~um", like Vas with "", "um" after "~";
    ),
    // Focus: 766 words (thesaurus, abaciscus, abaculus, abacus, acarus, stylus). Like Blin with `` after each pattern (`us` after ~).
    declension!("focus", 766, "~us", like Blin with "", "us" after "~";
    ),
    // Aura: 509 words (fabella, pupa, vertebra, abolla, familia, larva). Like Line, except in 1 cell: noun pl.
    declension!("aura", 509, "~", like Line;
    noun: _, "~e";
    ),
    // Lexicon: 420 words (hexahedron, tetrahedron, pyramidion, eidolon, polyhedron, lexicon). Like Vas with `` after each pattern (`on` after ~).
    declension!("lexicon", 420, "~on", like Vas with "", "on" after "~";
    ),
    // Glans: 194 words (absis, pyramis, pes, apoapsis, periapsis, enteritis).
    declension!("glans", 194, "~~";
    noun: "~~", "~de~";
    ),
    // Omphalos: 166 words (mythos, ouroboros, temenos, dromos, kourotrophos, psogos). Like Blin with `` after each pattern (`s` after ~).
    declension!("omphalos", 166, "~s", like Blin with "", "s" after "~";
    ),
    // Matrix: 146 words (hallux, generatrix, matrix, appendix, calx, faux).
    declension!("matrix", 146, "~x";
    noun: "~x", "~ces";
    ),
    // Stigma: 111 words (smegma, schema, stigma, lymphoma, stoma, problema). Like Line, except in 1 cell: noun pl.
    declension!("stigma", 111, "~", like Line;
    noun: _, "~ta";
    ),
    // Leaf: 91 words (aardwolf, wolf, self, calf, elf, half).
    declension!("leaf", 91, "~f";
    noun: "~f", "~ves";
    ),
    // Tasto: 89 words (glissando, zucchino, gelato, corno, spaghetto, graffito). Like Blin with `` after each pattern (`o` after ~).
    declension!("tasto", 89, "~o", like Blin with "", "o" after "~";
    ),
    // Madrich: 75 words (ars, kibbutz, hassid, minyan, zuz, gaon). Like Line, except in 1 cell: noun pl.
    declension!("madrich", 75, "~", like Line;
    noun: _, "~im";
    ),
    // Life: 71 words (wife, life, knife, alewife, jackknife, housewife).
    declension!("life", 71, "~f~";
    noun: "~f~", "~v~s";
    ),
    // Foot: 46 words (tooth, foot, goose, tenderfoot, bucktooth, leadfoot). Like Aura with `e~` after each pattern (`oo~` after ~).
    declension!("foot", 46, "~oo~", like Aura with "e~", "oo~" after "~";
    ),
    // Apex: 37 words (apex, pollex, vertex, pontifex, vortex, codex). Like Blin with `c~s` after each pattern (`~x` after ~).
    declension!("apex", 37, "~~x", like Blin with "c~s", "~x" after "~";
    ),
    // Child: 33 words (child, grandchild, lovechild, godchild, stepchild, schoolchild). Like Line, except in 1 cell: noun pl.
    declension!("child", 33, "~", like Line;
    noun: _, "~ren";
    ),
    // Blin: 33 words (sent, triumvir, garda, kroon, hetaira, apella). Like Line, except in 1 cell: noun pl.
    declension!("blin", 33, "~", like Line;
    noun: _, "~i";
    ),
    // Tekufah: 33 words (tzedakah, matzah, massebah, sufganiyah, petuhah, petuchah).
    declension!("tekufah", 33, "~ah";
    noun: "~ah", "~ot";
    ),
    // Mouse: 32 words (mouse, dormouse, louse, woodlouse, titmouse, flittermouse). Like Blin with `c~` after each pattern (`ous~` after ~).
    declension!("mouse", 32, "~ous~", like Blin with "c~", "ous~" after "~";
    ),
    // Mage: 27 words (dilettante, duce, mage, genie, zampone, cognoscente). Like Blin with `` after each pattern (`e` after ~).
    declension!("mage", 27, "~e", like Blin with "", "e" after "~";
    ),
    // Metazoan: 26 words (bryozoan, metazoan, micrometazoan, cubozoan, hydrozoan, anthozoan).
    declension!("metazoan", 26, "~n";
    noun: "~n", "~|~ns";
    ),
    // Abendmusik: 25 words (ox, ahlspiess, ubermensch, luftmensch, frau, herr). Like Line, except in 1 cell: noun pl.
    declension!("abendmusik", 25, "~", like Line;
    noun: _, "~en";
    ),
    // Eros: 24 words (pons, dens, eros, gens, paries, veritas). Like Glans, except in 1 cell: noun pl.
    declension!("eros", 24, "~~", like Glans;
    noun: _, "~te~";
    ),
    // Jynx: 24 words (larynx, pharynx, coccyx, meninx, salpinx, grex). Like Matrix, except in 1 cell: noun pl.
    declension!("jynx", 24, "~x", like Matrix;
    noun: _, "~ges";
    ),
    // Person: 23 words (person, conperson, floorperson, linesperson, catperson, flyperson).
    declension!("person", 23, "~rs~n";
    noun: "~rs~n", "~~ple";
    ),
    // Lira: 20 words (lira, zucchina, libbra, frottola, farinata, fiamma). Like Aura with `` after each pattern (`a` after ~).
    declension!("lira", 20, "~a", like Aura with "", "a" after "~";
    ),
    // Wiz: 20 words (lez, fez, spaz, schnoz, whiz, prez). Like Line, except in 1 cell: noun pl.
    declension!("wiz", 20, "~", like Line;
    noun: _, "~zes";
    ),
    // Alumna: 19 words (suka, alumna, sastruga, squadrista, capicola, sinta). Like Blin with `` after each pattern (`a` after ~).
    declension!("alumna", 19, "~a", like Blin with "", "a" after "~";
    ),
    // Tableau: 17 words (beau, tableau, adieu, gateau, milieu, bateau). Like Line, except in 1 cell: noun pl.
    declension!("tableau", 17, "~", like Line;
    noun: _, "~x|~s";
    ),
    // Schutzstaffel: 16 words (ee, pease, frikadelle, kartoffel, ursprache, kanone). Like Line, except in 1 cell: noun pl.
    declension!("schutzstaffel", 16, "~", like Line;
    noun: _, "~n";
    ),
    // Vas: 16 words (cornu, genu, vas, lev, geas, koulouri). Like Line, except in 1 cell: noun pl.
    declension!("vas", 16, "~", like Line;
    noun: _, "~a";
    ),
    // Genus: 15 words (genus, vulnus, latus, ulcus, viscus, subgenus). Like Aura with `ra` after each pattern (`us` after ~).
    declension!("genus", 15, "~us", like Aura with "ra", "us" after "~";
    ),
    // Bitumen: 14 words (nomen, rumen, numen, bitumen, foramen, binomen). Like Man, except in 1 cell: noun pl.
    declension!("bitumen", 14, "~e~", like Man as SG_AS_PL;
    noun: _, "~i~a";
    ),
    // Pedale: 14 words (quale, centrale, insigne, memorabile, marginale, radiale). Like Blin with `a` after each pattern (`e` after ~).
    declension!("pedale", 14, "~e", like Blin with "a", "e" after "~";
    ),
    // Umbo: 13 words (umbo, confessio, comedo, regio, divisio, pernio). Like Line, except in 1 cell: noun pl.
    declension!("umbo", 13, "~", like Line;
    noun: _, "~nes";
    ),
    // Bes: 12 words (es, dis, bes, lis, tas, dorcas). Like Line, except in 1 cell: noun pl.
    declension!("bes", 12, "~", like Line;
    noun: _, "~ses";
    ),
    // Pocketful: 12 words (passerby, pocketful, tubful, courtmartial, swagful, courtful). Like Line with `~` after each pattern.
    declension!("pocketful", 12, "~~", like Line with "~";
    ),
    // Mitzva: 11 words (mitzva, tzedaka, halacha, moshava, matza, sefira). Like Tekufah, except in 1 cell: noun sg.
    declension!("mitzva", 11, "~a", like Tekufah;
    noun: "~a", _;
    ),
    // Money: 10 words (money, covey, fogey, jarvey, cartooney, orangey).
    declension!("money", 10, "~~y";
    noun: "~~y", "~i~s|~~ys";
    ),
    // Toxotes: 10 words (erastes, toxotes, agonothetes, metretes, protostates, myroblytes). Like Wash, except in 1 cell: noun pl.
    declension!("toxotes", 10, "~es", like Wash as SG_AS_PL;
    noun: _, "~ai";
    ),
    // Stirps: 10 words (polis, erinys, stirps, prytanis, panegyris, nyctalops). Like Aura with `~` after each pattern.
    declension!("stirps", 10, "~~", like Aura with "~";
    ),
    // Ordo: 10 words (ordo, imago, cardo, propago, suffrago, margo). Like Blin with `nes` after each pattern (`o` after ~).
    declension!("ordo", 10, "~o", like Blin with "nes", "o" after "~";
    ),
    // Intaglio: 7 words (intaglio, finocchio, passaggio, libeccio, fenochio, fenocchio). Like Silverfish, except in 1 cell: noun sg.
    declension!("intaglio", 7, "~o", like Silverfish;
    noun: "~o", _;
    ),
    // Kotlet: 7 words (kotlet, kabanos, varenyk, nalysnyk, nalesnyk, syrnyk). Like Line, except in 1 cell: noun pl.
    declension!("kotlet", 7, "~", like Line;
    noun: _, "~y";
    ),
    // Asclepiades: 6 words (hermes, cerastes, psaltes, asclepiades, protopsaltis, mystes). Like Man, except in 1 cell: noun sg.
    declension!("asclepiades", 6, "~~s", like Man as PL_AS_SG;
    noun: "~~s", _;
    ),
    // Kore: 6 words (kore, arche, spithame, hekte, oinokhoe, drakhme). Like Vas with `e` after each pattern (`i` after a).
    declension!("kore", 6, "~e", like Vas with "e", "i" after "a";
    ),
    // Kylix: 6 words (phylax, kylix, somatophylax, nomophylax, larnax, khoinix). Like Matrix, except in 1 cell: noun pl.
    declension!("kylix", 6, "~x", like Matrix;
    noun: _, "~kes";
    ),
    // Melamed: 6 words (kofer, melamed, shomer, poseq, misnaged, mitnaged). Like Bitumen, except in 1 cell: noun pl.
    declension!("melamed", 6, "~e~", like Bitumen;
    noun: _, "~~im";
    ),
    // Notzri: 5 words (ashkenazi, illui, losse, ashkephardi, notzri). Like Line, except in 1 cell: noun pl.
    declension!("notzri", 5, "~", like Line;
    noun: _, "~m";
    ),
    // Speso: 5 words (stelo, speso, denaskulo, spesmilo, esperantido). Like Line, except in 1 cell: noun pl.
    declension!("speso", 5, "~", like Line;
    noun: _, "~j";
    ),
    // Formans: 5 words (definiens, explanans, accidens, explicans, formans). Like Omphalos, except in 1 cell: noun pl.
    declension!("formans", 5, "~s", like Omphalos;
    noun: _, "~tia";
    ),
    // Perek: 5 words (sefer, perek, pesher, pereq, shoresh). Like Vas with `e~` after each pattern (`~im` after a).
    declension!("perek", 5, "~e~", like Vas with "e~", "~im" after "a";
    ),
    // Vraka: 5 words (mantinada, xueta, vraka, archontia, flaouna). Like Wash with `` after each pattern (`a` after ~).
    declension!("vraka", 5, "~a", like Wash with "", "a" after "~";
    ),
    // Krouzek: 5 words (chervonets, tchervonets, strelets, popovets, krouzek). Like Bitumen, except in 1 cell: noun pl.
    declension!("krouzek", 5, "~e~", like Bitumen;
    noun: _, "~~y";
    ),
    // Corpus: 4 words (corpus, pectus, subcorpus, metacorpus). Like Focus, except in 1 cell: noun pl.
    declension!("corpus", 4, "~us", like Focus;
    noun: _, "~ora";
    ),
    // Fondaco: 4 words (arco, fondaco, attacco, intrico). Like Tasto, except in 1 cell: noun pl.
    declension!("fondaco", 4, "~o", like Tasto;
    noun: _, "~hi";
    ),
    // Fomes: 4 words (eques, stipes, termes, fomes). Like Blin with `t~` after each pattern (`~` after ~).
    declension!("fomes", 4, "~~", like Blin with "t~", "~" after "~";
    ),
    // Menorah: 4 words (menorah, sephirah, neginah, sefirah). Like Mitzva with `h` after each pattern.
    declension!("menorah", 4, "~ah", like Mitzva with "h";
    ),
    // Ceras: 4 words (teras, ceras, hemiteras, orthoceras). Like Stigma with `` after each pattern (`s` after ~).
    declension!("ceras", 4, "~s", like Stigma with "", "s" after "~";
    ),
    // Vomitus: 4 words (vomitus, generalissimus, pangasius, systylius). Like Vas with `` after each pattern (`us` after ~).
    declension!("vomitus", 4, "~us", like Vas with "", "us" after "~";
    ),
    // Raphe: 4 words (agape, raphe, parabole, scolopale). Like Vas with `~` after each pattern.
    declension!("raphe", 4, "~~", like Vas with "~";
    ),
    // Stira: 4 words (stira, brocha, drasha, tefila). Like Lira, except in 1 cell: noun pl.
    declension!("stira", 4, "~a", like Lira;
    noun: _, "~os";
    ),
    // Tripus: 4 words (pleiopus, pleopus, tripus, lagopus).
    declension!("tripus", 4, "~u~";
    noun: "~u~", "~ode~";
    ),
    // Silrada: 4 words (barma, kotleta, zmijovka, silrada). Like Kotlet with `` after each pattern (`a` after ~).
    declension!("silrada", 4, "~a", like Kotlet with "", "a" after "~";
    ),
    // Chous: 4 words (medimnus, chous, gemmun, khous). Like Aura with `u~` after each pattern (`~` after e).
    declension!("chous", 4, "~u~", like Aura with "u~", "~" after "e";
    ),
    // Wunderkind: 3 words (lied, wunderkind, tagelied). Like Line, except in 1 cell: noun pl.
    declension!("wunderkind", 3, "~", like Line;
    noun: _, "~er";
    ),
    // Rebetiko: 3 words (braccio, rebetiko, filakto). Like Vas with `` after each pattern (`o` after ~).
    declension!("rebetiko", 3, "~o", like Vas with "", "o" after "~";
    ),
    // Krone: 3 words (krone, tengwa, kransekage). Like Line, except in 1 cell: noun pl.
    declension!("krone", 3, "~", like Line;
    noun: _, "~r";
    ),
    // Muhajir: 3 words (muhajir, mujahid, mujahed). Like Line, except in 1 cell: noun pl.
    declension!("muhajir", 3, "~", like Line;
    noun: _, "~een";
    ),
    // Heemraad: 3 words (raad, heemraad, reaal). Like Man, except in 1 cell: noun pl.
    declension!("heemraad", 3, "~a~", like Man;
    noun: _, "~~en|~a~s";
    ),
    // Apikoros: 3 words (apikoros, poritz, epikoros). Like Intaglio with `~` after each pattern (`~im` after ~).
    declension!("apikoros", 3, "~o~", like Intaglio with "~", "~im" after "~";
    ),
    // Dars: 3 words (fals, hadd, dars).
    declension!("dars", 3, "~a~~";
    noun: "~a~~", "~u~u~";
    ),
    // Mosotho: 3 words (mosotho, motswana, mosarwa).
    declension!("mosotho", 3, "mo~";
    noun: "mo~", "ba~";
    ),
    // Colstaff: 3 words (bookstaff, colstaff, colestaff). Like Leaf with `` after each pattern (`f` after f).
    declension!("colstaff", 3, "~ff", like Leaf with "", "f" after "f";
    ),
    // Oliebol: 3 words (oliebol, bitterbal, frikandel). Like Line, except in 1 cell: noun pl.
    declension!("oliebol", 3, "~", like Line;
    noun: _, "~len";
    ),
    // Seacatch: 3 words (holluschick, seecatch, seacatch). Like Line, except in 1 cell: noun pl.
    declension!("seacatch", 3, "~", like Line;
    noun: _, "~ie";
    ),
    // Valenok: 3 words (pirozhok, valenok, piroshok). Like Intaglio with `~` after each pattern (`~i` after ~).
    declension!("valenok", 3, "~o~", like Intaglio with "~", "~i" after "~";
    ),
    // Forefemur: 3 words (forefemur, mesofemur, metafemur). Like Tripus, except in 1 cell: noun pl.
    declension!("forefemur", 3, "~u~", like Tripus;
    noun: _, "~o~a";
    ),
    // Ibhaca: 3 words (igqirha, itongo, ibhaca).
    declension!("ibhaca", 3, "i~";
    noun: "i~", "ama~";
    ),
    // Gadol: 3 words (naphil, gadol, saraph). Like Aura with `a~` after each pattern (`~im` after e).
    declension!("gadol", 3, "~a~", like Aura with "a~", "~im" after "e";
    ),
];
