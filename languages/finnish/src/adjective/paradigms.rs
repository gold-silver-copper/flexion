//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~nen`, `tasainen`: the stem and `nen`). A stem in two pieces (`~~n`, `laiton`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `%`
//! is the first letter of the stem piece after it (reduplication: `~nnes%ä~~`, of
//! `yhdestoista`), as the copy laws in `laws.rs` change it. A capital (`A`, `O`, `V`)
//! is a class letter: a harmony law in `laws.rs` writes it, by the
//! letter before it. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ˇ`: `varattu`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem adjective_nom_pl: \"~s- like tasainen\"`: the slot's cells are `tasainen`'s table's patterns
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
/// `comparative`
/// `superlative`
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem adjective_nom_sg: $s0:tt;)?
     $(stem adjective_nom_pl: $s1:tt;)?
     $(stem adjective_pl: $s2:tt;)?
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
     $(comparative: $c28:tt;)?
     $(superlative: $c29:tt;)?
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
            )),
            stems: ::std::borrow::Cow::Borrowed(concat!(
                $(flexion::cell!($s0),)? "\t",
                $(flexion::cell!($s1),)? "\t",
                $(flexion::cell!($s2),)? "\t",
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
    /// Like `tasainen`: 8,076 words.
    Tasainen,
    /// Like `kansainvälinen`: 2,769 words.
    Kansainvälinen,
    /// Like `laiton`: 931 words.
    Laiton,
    /// Like `matala`: 778 words.
    Matala,
    /// Like `kummempi`: 456 words.
    Kummempi,
    /// Like `terävä`: 396 words.
    Terävä,
    /// Like `varattu`: 366 words.
    Varattu,
    /// Like `arin`: 317 words.
    Arin,
    /// Like `rikas`: 264 words.
    Rikas,
    /// Like `huono`: 216 words.
    Huono,
    /// Like `laimea`: 167 words.
    Laimea,
    /// Like `pehmeä`: 162 words.
    Pehmeä,
    /// Like `sammunut`: 153 words.
    Sammunut,
    /// Like `paljas`: 143 words.
    Paljas,
    /// Like `abstrakti`: 134 words.
    Abstrakti,
    /// Like `ylin`: 121 words.
    Ylin,
    /// Like `selvä`: 93 words.
    Selvä,
    /// Like `kuiva`: 87 words.
    Kuiva,
    /// Like `violetti`: 83 words.
    Violetti,
    /// Like `räjähtänyt`: 79 words.
    Räjähtänyt,
    /// Like `alvari`: 60 words.
    Alvari,
    /// Like `villi`: 59 words.
    Villi,
    /// Like `vahva`: 50 words.
    Vahva,
    /// Like `vapaa`: 47 words.
    Vapaa,
    /// Like `tanakka`: 39 words.
    Tanakka,
    /// Like `tiukka`: 37 words.
    Tiukka,
    /// Like `mykkä`: 36 words.
    Mykkä,
    /// Like `valmis`: 28 words.
    Valmis,
    /// Like `nätti`: 19 words.
    Nätti,
    /// Like `sähäkkä`: 19 words.
    Sähäkkä,
    /// Like `kahes`: 18 words.
    Kahes,
    /// Like `suuri`: 16 words.
    Suuri,
    /// Like `heikko`: 13 words.
    Heikko,
    /// Like `hatara`: 12 words.
    Hatara,
    /// Like `raitis`: 11 words.
    Raitis,
    /// Like `voipa`: 11 words.
    Voipa,
    /// Like `tuore`: 11 words.
    Tuore,
    /// Like `tyven`: 10 words.
    Tyven,
    /// Like `kavokki`: 9 words.
    Kavokki,
    /// Like `kevyt`: 8 words.
    Kevyt,
    /// Like `puhdas`: 8 words.
    Puhdas,
    /// Like `lämmin`: 8 words.
    Lämmin,
    /// Like `hopeoitu`: 8 words.
    Hopeoitu,
    /// Like `haurea`: 8 words.
    Haurea,
    /// Like `autio`: 8 words.
    Autio,
    /// Like `tiivis`: 7 words.
    Tiivis,
    /// Like `kiva`: 7 words.
    Kiva,
    /// Like `epis`: 7 words.
    Epis,
    /// Like `minunlaiseni`: 7 words.
    Minunlaiseni,
    /// Like `yhdestoista`: 6 words.
    Yhdestoista,
    /// Like `edelläkäypä`: 6 words.
    Edelläkäypä,
    /// Like `täysi`: 6 words.
    Täysi,
    /// Like `joltinenkin`: 6 words.
    Joltinenkin,
    /// Like `diskreetti`: 5 words.
    Diskreetti,
    /// Like `veiterä`: 5 words.
    Veiterä,
    /// Like `kahdeskymmenes`: 5 words.
    Kahdeskymmenes,
    /// Like `terve`: 4 words.
    Terve,
    /// Like `ohut`: 4 words.
    Ohut,
    /// Like `mätä`: 4 words.
    Mätä,
    /// Like `kahdestoista`: 4 words.
    Kahdestoista,
    /// Like `avoin`: 4 words.
    Avoin,
    /// Like `neljäskymmenes`: 4 words.
    Neljäskymmenes,
    /// Like `kuukka`: 4 words.
    Kuukka,
    /// Like `kahdessadas`: 4 words.
    Kahdessadas,
    /// Like `akuutti`: 3 words.
    Akuutti,
    /// Like `orpo`: 3 words.
    Orpo,
    /// Like `taaja`: 3 words.
    Taaja,
    /// Like `rento`: 3 words.
    Rento,
    /// Like `alaston`: 3 words.
    Alaston,
    /// Like `ehta`: 3 words.
    Ehta,
    /// Like `vähäläntä`: 3 words.
    Vähäläntä,
    /// Like `neljässadas`: 3 words.
    Neljässadas,
    /// Like `vihanta`: 3 words.
    Vihanta,
    /// Like `vänkyrä`: 3 words.
    Vänkyrä,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 74] = [
        Declension::Tasainen,
        Declension::Kansainvälinen,
        Declension::Laiton,
        Declension::Matala,
        Declension::Kummempi,
        Declension::Terävä,
        Declension::Varattu,
        Declension::Arin,
        Declension::Rikas,
        Declension::Huono,
        Declension::Laimea,
        Declension::Pehmeä,
        Declension::Sammunut,
        Declension::Paljas,
        Declension::Abstrakti,
        Declension::Ylin,
        Declension::Selvä,
        Declension::Kuiva,
        Declension::Violetti,
        Declension::Räjähtänyt,
        Declension::Alvari,
        Declension::Villi,
        Declension::Vahva,
        Declension::Vapaa,
        Declension::Tanakka,
        Declension::Tiukka,
        Declension::Mykkä,
        Declension::Valmis,
        Declension::Nätti,
        Declension::Sähäkkä,
        Declension::Kahes,
        Declension::Suuri,
        Declension::Heikko,
        Declension::Hatara,
        Declension::Raitis,
        Declension::Voipa,
        Declension::Tuore,
        Declension::Tyven,
        Declension::Kavokki,
        Declension::Kevyt,
        Declension::Puhdas,
        Declension::Lämmin,
        Declension::Hopeoitu,
        Declension::Haurea,
        Declension::Autio,
        Declension::Tiivis,
        Declension::Kiva,
        Declension::Epis,
        Declension::Minunlaiseni,
        Declension::Yhdestoista,
        Declension::Edelläkäypä,
        Declension::Täysi,
        Declension::Joltinenkin,
        Declension::Diskreetti,
        Declension::Veiterä,
        Declension::Kahdeskymmenes,
        Declension::Terve,
        Declension::Ohut,
        Declension::Mätä,
        Declension::Kahdestoista,
        Declension::Avoin,
        Declension::Neljäskymmenes,
        Declension::Kuukka,
        Declension::Kahdessadas,
        Declension::Akuutti,
        Declension::Orpo,
        Declension::Taaja,
        Declension::Rento,
        Declension::Alaston,
        Declension::Ehta,
        Declension::Vähäläntä,
        Declension::Neljässadas,
        Declension::Vihanta,
        Declension::Vänkyrä,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 74] = [
    // Tasainen: 8,076 words (suomalainen, valkoinen, punainen, keltainen, iloinen, surullinen).
    declension!("tasainen", 8076, "~nen";
    stem adjective_nom_pl: "~s- like tasainen";
    stem adjective_pl: "~s- like tasainen";
    nom: "~nen", _;
    superlative: derived;
    ),
    // Kansainvälinen: 2,769 words (sininen, ensimmäinen, yksinäinen, täydellinen, öinen, inhimillinen). Like Tasainen, except in 14 cells: par sg, par pl, ine sg, ine pl, ela sg, ela pl, ….
    declension!("kansainvälinen", 2769, "~nen", like Tasainen;
    par: "~stä", "~siä";
    ine: "~sessä", "~sissä";
    ela: "~sestä", "~sistä";
    ade: "~sellä", "~sillä";
    abl: "~seltä", "~siltä";
    ess: "~senä", "~sinä";
    abe: "~settä", "~sittä";
    ),
    // Laiton: 931 words (peloton, kuolematon, ääretön, suunnaton, nimetön, uskomaton).
    declension!("laiton", 931, "~~n";
    stem adjective_pl: "~t~mi- like laiton";
    nom: "~~n", "~t~mAt";
    gen_: "~t~mAn", _;
    par: "~~ntA", "~t~miA";
    ine: "~t~mAssA", "~t~missA";
    ela: "~t~mAstA", "~t~mistA";
    ill: "~t~mAAn", _;
    ade: "~t~mAllA", "~t~millA";
    abl: "~t~mAltA", "~t~miltA";
    all: "~t~mAlle", "~t~mille";
    ess: "~t~mAnA", "~t~minA";
    tra: "~t~mAksi", "~t~miksi";
    abe: "~t~mAttA", "~t~mittA";
    ins: _, "~t~min";
    comparative: "~t~mAmpi";
    ),
    // Matala: 778 words (painava, lihava, matala, avara, kamala, ankara).
    declension!("matala", 778, "~a";
    stem adjective_nom_pl: "~- like matala";
    stem adjective_pl: "~i- like laiton";
    nom: "~a", _;
    superlative: derived;
    ),
    // Kummempi: 456 words (vanhempi, rannempi, enempi, helpompi, alempi, ylempi).
    declension!("kummempi", 456, "~pi";
    stem adjective_nom_pl: "~- like kummempi";
    stem adjective_pl: "~pi- like laiton";
    nom: "~pi", _;
    ),
    // Terävä: 396 words (pitkä, hyvä, terävä, säälittävä, vedenpitävä, läpinäkyvä). Like Matala, except in 14 cells: nom sg, nom pl, gen sg, par sg, ine sg, ela sg, ….
    declension!("terävä", 396, "~ä", like Matala;
    nom: "~ä", "~ät";
    gen_: "~än", _;
    par: "~äA", _;
    ine: "~ässA", _;
    ela: "~ästA", _;
    ill: "~äAn", _;
    ade: "~ällA", _;
    abl: "~ältA", _;
    all: "~älle", _;
    ess: "~änA", _;
    tra: "~äksi", _;
    abe: "~ättA", _;
    comparative: "~ämpi";
    ),
    // Varattu: 366 words (rutto, matta, poppa, loppu, aito, helppo). Like Huono with `ˇ` after each pattern.
    declension!("varattu", 366, "~ˇ", like Huono with "ˇ";
    ),
    // Arin: 317 words (arin, voisin, usein, takaisin, vanhin, ihanin).
    declension!("arin", 317, "~n";
    stem adjective_nom_pl: "~- like arin";
    stem adjective_pl: "~- like arin";
    nom: "~n", _;
    ),
    // Rikas: 264 words (sees, voimakas, rikas, tehokas, kirkas, mehukas).
    declension!("rikas", 264, "~~s";
    stem adjective_pl: "~k~i- like rikas";
    nom: "~~s", "~k~At";
    gen_: "~k~An", _;
    par: "~~stA", "~k~itA";
    ine: "~k~AssA", "~k~issA";
    ela: "~k~AstA", "~k~istA";
    ill: "~k~Aseen", _;
    ade: "~k~AllA", "~k~illA";
    abl: "~k~AltA", "~k~iltA";
    all: "~k~Alle", "~k~ille";
    ess: "~k~AnA", "~k~inA";
    tra: "~k~Aksi", "~k~iksi";
    abe: "~k~AttA", "~k~ittA";
    ins: _, "~k~in";
    comparative: "~k~Ampi";
    ),
    // Huono: 216 words (beige, indigo, iso, huono, vino, ufo).
    declension!("huono", 216, "~";
    stem adjective_nom_pl: "~- like huono";
    stem adjective_pl: "~- like huono";
    nom: "~", _;
    superlative: derived;
    ),
    // Laimea: 167 words (valkea, vaalea, korkea, nopea, kostea, kolea). Like Matala, except in 2 cells: par sg, par pl.
    declension!("laimea", 167, "~a", like Matala;
    stem adjective_pl: "~i- like laimea";
    par: "~aA|~atA", "~itA";
    ),
    // Pehmeä: 162 words (leveä, vihreä, pyöreä, pehmeä, kirpeä, tärkeä). Like Terävä, except in 8 cells: par sg, par pl, ine pl, ela pl, ade pl, abl pl, ….
    declension!("pehmeä", 162, "~ä", like Terävä;
    stem adjective_pl: "~i- like laimea";
    par: "~äA|~ätA", "~itä";
    ine: _, "~issä";
    ela: _, "~istä";
    ade: _, "~illä";
    abl: _, "~iltä";
    ess: _, "~inä";
    abe: _, "~ittä";
    ),
    // Sammunut: 153 words (vittuuntunut, masentunut, kuollut, oppinut, kulunut, kadonnut).
    declension!("sammunut", 153, "~ut";
    stem adjective_nom_pl: "~- like sammunut";
    stem adjective_pl: "~ei- like laimea";
    nom: "~ut", _;
    superlative: derived;
    ),
    // Paljas: 143 words (raskas, sairas, viisas, vanhurskas, kuolemansairas, kohtelias). Like Laimea, except in 3 cells: nom sg, ill pl, superlative.
    declension!("paljas", 143, "~s", like Laimea;
    stem adjective_nom_pl: "~- like paljas";
    nom: "~s", _;
    ill: _, "~isVin";
    superlative: derived;
    ),
    // Abstrakti: 134 words (khaki, syaani, radikaali, oranssi, turski, lokaali).
    declension!("abstrakti", 134, "~i";
    stem adjective_nom_pl: "~- like abstrakti";
    stem adjective_pl: "~- like abstrakti";
    nom: "~i", _;
    superlative: derived;
    ),
    // Ylin: 121 words (pisin, herein, villein, väärin, täysin, söpöin).
    declension!("ylin", 121, "~n";
    stem adjective_nom_pl: "~- like ylin";
    stem adjective_pl: "~- like arin";
    nom: "~n", _;
    ),
    // Selvä: 93 words (köyhä, kylmä, väärä, tyhmä, pyhä, syvä). Like Terävä, except in 1 cell: comparative.
    declension!("selvä", 93, "~ä", like Terävä;
    comparative: "~empi";
    ),
    // Kuiva: 87 words (musta, ruma, kuuma, kuiva, soma, kova). Like Matala, except in 1 cell: comparative.
    declension!("kuiva", 87, "~a", like Matala;
    comparative: "~empi";
    ),
    // Violetti: 83 words (violetti, mahti, akuutti, ultravioletti, elegantti, ekvivalentti). Like Abstrakti with `ˇ` after each pattern.
    declension!("violetti", 83, "~iˇ", like Abstrakti with "ˇ";
    ),
    // Räjähtänyt: 79 words (eristäytynyt, kyrpiintynyt, kyllästynyt, alikehittynyt, hävinnyt, ärsyyntynyt). Like Sammunut, except in 2 cells: nom sg, par sg.
    declension!("räjähtänyt", 79, "~yt", like Sammunut;
    nom: "~yt", _;
    par: "~yttA", _;
    ),
    // Alvari: 60 words (versaali, abnormaali, normaali, humaani, globaali, neutraali). Like Abstrakti, except in 2 cells: gen pl, par pl.
    declension!("alvari", 60, "~i", like Abstrakti;
    gen_: _, "~ien|~eiden|~eitten";
    par: _, "~eitA|~ejA";
    ),
    // Villi: 59 words (vissi, eri, villi, riski, läski, rigidi). Like Abstrakti, except in 14 cells: par sg, par pl, ine sg, ine pl, ela sg, ela pl, ….
    declension!("villi", 59, "~i", like Abstrakti;
    par: "~iä", "~ejä";
    ine: "~issä", "~eissä";
    ela: "~istä", "~eistä";
    ade: "~illä", "~eillä";
    abl: "~iltä", "~eiltä";
    ess: "~inä", "~einä";
    abe: "~ittä", "~eittä";
    ),
    // Vahva: 50 words (vanha, vahva, hauska, laiha, paha, ikivanha). Like Kuiva, except in 11 cells: par pl, ine pl, ela pl, ade pl, abl pl, all pl, ….
    declension!("vahva", 50, "~a", like Kuiva;
    stem adjective_pl: "~o- like huono";
    par: _, "~ojA";
    ine: _, "~oissA";
    ela: _, "~oistA";
    ade: _, "~oillA";
    abl: _, "~oiltA";
    all: _, "~oille";
    ess: _, "~oinA";
    tra: _, "~oiksi";
    abe: _, "~oittA";
    ins: _, "~oin";
    superlative: "~in";
    ),
    // Vapaa: 47 words (vapaa, harmaa, vakaa, epävakaa, vajaa, tummanharmaa). Like Laimea, except in 3 cells: par sg, ill sg, ill pl.
    declension!("vapaa", 47, "~a", like Laimea;
    par: "~atA", _;
    ill: "~aseVn", "~isVin";
    ),
    // Tanakka: 39 words (terhakka, hailakka, navakka, lupsakka, solakka, tanakka).
    declension!("tanakka", 39, "~ka";
    stem adjective_nom_pl: "~- like tanakka";
    nom: "~ka", _;
    gen_: _, "~Oiden|~Oitten|~kojen";
    ill: _, "~Oihin|~kOihin";
    com: _, "~kOine";
    ),
    // Tiukka: 37 words (tarkka, vaka, arka, raaka, liika, sanatarkka). Like Vahva, except in 6 cells: nom sg, par sg, par pl, ill sg, ess sg, ess pl.
    declension!("tiukka", 37, "~ka", like Vahva;
    stem adjective_pl: "~ko- like huono";
    nom: "~ka", _;
    par: "~kaA", "~kojA";
    ill: "~kaAn", _;
    ess: "~kanA", "~koinA";
    ),
    // Mykkä: 36 words (märkä, läpimärkä, jyrkkä, jäykkä, synkkä, mykkä). Like Pehmeä, except in 7 cells: nom sg, par sg, par pl, ill sg, ess sg, ess pl, ….
    declension!("mykkä", 36, "~kä", like Pehmeä;
    stem adjective_pl: "~ki- like laiton";
    nom: "~kä", _;
    par: "~käA", "~kiä";
    ill: "~käAn", _;
    ess: "~känA", "~kinä";
    comparative: "~empi";
    ),
    // Valmis: 28 words (kaunis, kallis, aulis, valmis, patavalmis, kullankallis).
    declension!("valmis", 28, "~~s";
    nom: "~~s", "~~it";
    gen_: "~~in", "~~iden";
    par: "~~stA", "~~itA";
    ine: "~~issA", "~~issA";
    ela: "~~istA", "~~istA";
    ill: "~~iseen", "~~isiin";
    ade: "~~illA", "~~illA";
    abl: "~~iltA", "~~iltA";
    all: "~~ille", "~~ille";
    ess: "~~inA", "~~inA";
    tra: "~~iksi", "~~iksi";
    abe: "~~ittA", "~~ittA";
    ins: _, "~~in";
    com: _, "~~ine";
    comparative: "~~impi";
    superlative: "~e~n";
    ),
    // Nätti: 19 words (nätti, ekstrovertti, resistentti, introvertti, diskreetti, inertti). Like Villi with `ˇ` after each pattern.
    declension!("nätti", 19, "~iˇ", like Villi with "ˇ";
    ),
    // Sähäkkä: 19 words (ärhäkkä, tömäkkä, jämäkkä, räväkkä, sähäkkä, möräkkä). Like Tanakka, except in 7 cells: nom sg, gen pl, par sg, par pl, ill sg, ess sg, ….
    declension!("sähäkkä", 19, "~kä", like Tanakka;
    nom: "~kä", _;
    gen_: _, "~Oiden|~Oitten|~köjen";
    par: "~käA", "~OitA|~köjA";
    ill: "~käAn", _;
    ess: "~känA", _;
    superlative: "~in";
    ),
    // Kahes: 18 words (viides, yhdeksäs, kymmenes, kuudes, kahdeksas, neljäs).
    declension!("kahes", 18, "~s";
    stem adjective_nom_pl: "~- like kahes";
    stem adjective_pl: "~nsi- like laiton";
    nom: "~s", _;
    ),
    // Suuri: 16 words (nuori, pieni, suuri, puoli, tyyni, pienenpieni). Like Selvä, except in 13 cells: nom sg, nom pl, gen sg, par sg, ine sg, ela sg, ….
    declension!("suuri", 16, "~i", like Selvä;
    stem adjective_pl: "~- like tasainen";
    nom: "~i", "~et";
    gen_: "~en", _;
    par: "~tA", _;
    ine: "~essA", _;
    ela: "~estA", _;
    ill: "~eVn", _;
    ade: "~ellA", _;
    abl: "~eltA", _;
    all: "~elle", _;
    ess: "~enA", _;
    tra: "~eksi", _;
    abe: "~ettA", _;
    ),
    // Heikko: 13 words (heikko, välkky, säikky, tykky, kökkö, sähköheikko).
    declension!("heikko", 13, "~k~";
    stem adjective_pl: "~k~- like huono";
    nom: "~k~", "~~t";
    gen_: "~~n", _;
    par: "~k~A", "~k~jA";
    ine: "~~ssA", "~~issA";
    ela: "~~stA", "~~istA";
    ill: "~k~Vn", _;
    ade: "~~llA", "~~illA";
    abl: "~~ltA", "~~iltA";
    all: "~~lle", "~~ille";
    ess: "~k~nA", "~k~inA";
    tra: "~~ksi", "~~iksi";
    abe: "~~ttA", "~~ittA";
    ins: _, "~~in";
    comparative: "~~mpi";
    ),
    // Hatara: 12 words (hatara, kihara, itara, hutera, sikkara, tomera). Like Matala, except in 11 cells: par pl, ine pl, ela pl, ade pl, abl pl, all pl, ….
    declension!("hatara", 12, "~a", like Matala;
    stem adjective_pl: "~- like hatara";
    par: _, "~iA|~OitA";
    ine: _, "~OissA|~issA";
    ela: _, "~OistA|~istA";
    ade: _, "~OillA|~illA";
    abl: _, "~OiltA|~iltA";
    all: _, "~Oille|~ille";
    ess: _, "~OinA|~inA";
    tra: _, "~Oiksi|~iksi";
    abe: _, "~OittA|~ittA";
    ins: _, "~Oin|~in";
    superlative: "~in";
    ),
    // Raitis: 11 words (raitis, rietas, riskialtis, raivoraitis, vaikutusaltis, onnettomuusaltis).
    declension!("raitis", 11, "~~s";
    stem adjective_pl: "~t~i- like rikas";
    nom: "~~s", "~t~it";
    gen_: "~t~in", _;
    par: "~~stA", "~t~itA";
    ine: "~t~issA", "~t~issA";
    ela: "~t~istA", "~t~istA";
    ill: "~t~iseen", _;
    ade: "~t~illA", "~t~illA";
    abl: "~t~iltA", "~t~iltA";
    all: "~t~ille", "~t~ille";
    ess: "~t~ina", "~t~inA";
    tra: "~t~iksi", "~t~iksi";
    abe: "~t~ittA", "~t~ittA";
    ins: _, "~t~in";
    comparative: "~t~impi";
    superlative: "~te~n";
    ),
    // Voipa: 11 words (halpa, kaikkivoipa, hyvinvoipa, hyvänsuopa, hupa, aikaansaapa).
    declension!("voipa", 11, "~pa";
    stem adjective_nom_pl: "~- like voipa";
    stem adjective_pl: "~pi- like laiton";
    nom: "~pa", _;
    superlative: derived;
    ),
    // Tuore: 11 words (perkele, tuore, ahne, kade, tiine, rahanahne). Like Laimea, except in 14 cells: nom sg, nom pl, gen sg, par sg, ine sg, ela sg, ….
    declension!("tuore", 11, "~", like Laimea;
    nom: "~", "~Vt";
    gen_: "~Vn", _;
    par: "~ttA", _;
    ine: "~VssA", _;
    ela: "~VstA", _;
    ill: "~eseen", _;
    ade: "~VllA", _;
    abl: "~VltA", _;
    all: "~Vlle", _;
    ess: "~VnA", _;
    tra: "~Vksi", _;
    abe: "~VttA", _;
    comparative: "~Vmpi";
    ),
    // Tyven: 10 words (halal, chic, haram, tyven, kokopitkä, peilityven). Like Tuore, except in 4 cells: par sg, par pl, ill sg, comparative.
    declension!("tyven", 10, "~", like Tuore;
    stem adjective_pl: "~- like tyven";
    par: "~tA", "~iA";
    ill: "~VVn", _;
    comparative: derived;
    ),
    // Kavokki: 9 words (pinkki, antiikki, uniikki, opaakki, ubiikki, feikki). Like Abstrakti, except in 6 cells: nom sg, par sg, par pl, ill sg, ess sg, ess pl.
    declension!("kavokki", 9, "~ki", like Abstrakti;
    stem adjective_pl: "~k- like abstrakti";
    nom: "~ki", _;
    par: "~kiA", "~kejA";
    ill: "~kiVn", _;
    ess: "~kinA", "~keinA";
    ),
    // Kevyt: 8 words (kevyt, lyhyt, ehyt, pehmyt, ultrakevyt, ultralyhyt). Like Suuri, except in 2 cells: nom sg, superlative.
    declension!("kevyt", 8, "~t", like Suuri;
    stem adjective_nom_pl: "~- like kevyt";
    stem adjective_pl: "~i- like laimea";
    nom: "~t", _;
    superlative: derived;
    ),
    // Puhdas: 8 words (hidas, puhdas, ahdas, epäpuhdas, putipuhdas, tyylipuhdas). Like Paljas with `ˇ` after each pattern.
    declension!("puhdas", 8, "~sˇ", like Paljas with "ˇ";
    ),
    // Lämmin: 8 words (lämmin, uunilämmin, käyttölämmin, lypsylämmin, talvilämmin, tasalämmin). Like Alaston with `ˇ` after each pattern.
    declension!("lämmin", 8, "~nˇ", like Alaston with "ˇ";
    ),
    // Hopeoitu: 8 words (mieto, outo, laiminlyöty, suoti, leuto, uppo-outo).
    declension!("hopeoitu", 8, "~t~";
    stem adjective_pl: "~t~- like huono";
    nom: "~t~", "~d~t";
    gen_: "~d~n", _;
    par: "~t~A", "~t~jA";
    ine: "~d~ssA", "~d~issA";
    ela: "~d~stA", "~d~istA";
    ill: "~t~Vn", _;
    ade: "~d~llA", "~d~illA";
    abl: "~d~ltA", "~d~iltA";
    all: "~d~lle", "~d~ille";
    ess: "~t~nA", "~t~inA";
    tra: "~d~ksi", "~d~iksi";
    abe: "~d~ttA", "~d~ittA";
    ins: _, "~d~in";
    comparative: "~d~mpi";
    ),
    // Haurea: 8 words (purppura, sikkura, kikkara, kompura, kampura, kintsana). Like Hatara, except in 10 cells: par pl, ine pl, ela pl, ade pl, abl pl, all pl, ….
    declension!("haurea", 8, "~a", like Hatara;
    stem adjective_pl: "~Oi- like pro";
    par: _, "~OitA";
    ine: _, "~OissA";
    ela: _, "~OistA";
    ade: _, "~OillA";
    abl: _, "~OiltA";
    all: _, "~Oille";
    ess: _, "~OinA";
    tra: _, "~Oiksi";
    abe: _, "~OittA";
    ins: _, "~Oin";
    ),
    // Autio: 8 words (pro, tax-free, okei, autio, gurmee, mainio). Like Huono, except in 2 cells: par sg, par pl.
    declension!("autio", 8, "~", like Huono;
    stem adjective_pl: "~i- like pro";
    par: "~tA", "~itA";
    ),
    // Tiivis: 7 words (tiivis, tyyris, ilmatiivis, vesitiivis, kaasutiivis, pölytiivis). Like Valmis, except in 14 cells: par sg, par pl, ine sg, ine pl, ela sg, ela pl, ….
    declension!("tiivis", 7, "~~s", like Valmis;
    stem adjective_pl: "~~i- like rikas";
    par: "~~stä", "~~itä";
    ine: "~~issä", "~~issä";
    ela: "~~istä", "~~istä";
    ade: "~~illä", "~~illä";
    abl: "~~iltä", "~~iltä";
    ess: "~~inä", "~~inä";
    abe: "~~ittä", "~~ittä";
    ),
    // Kiva: 7 words (kiva, risa, lila, nasta, liila, vinha). Like Vahva, except in 2 cells: comparative, superlative.
    declension!("kiva", 7, "~a", like Vahva;
    comparative: "~empi|~ampi";
    superlative: "~oin|~in";
    ),
    // Epis: 7 words (epis, veres, symppis, liikkis, gimis, neuroepätyypillisyys).
    declension!("epis", 7, "~~";
    nom: "~~", "~k~et";
    gen_: "~k~en", "~~ten|~k~ien";
    par: "~~tA", "~k~iA";
    ine: "~k~essA", "~k~issA";
    ela: "~k~estA", "~k~istA";
    ill: "~k~een", "~k~iin";
    ade: "~k~ellA", "~k~illA";
    abl: "~k~eltA", "~k~iltA";
    all: "~k~elle", "~k~ille";
    ess: "~k~enA", "~k~inA";
    tra: "~k~eksi", "~k~iksi";
    abe: "~k~ettA", "~k~ittA";
    ins: _, "~k~in";
    com: _, "~k~ine";
    comparative: "~k~empi";
    ),
    // Minunlaiseni: 7 words (minunlaiseni, sinunlaisesi, teidänlaisenne, meidänlaisemme, hänenlaisensa, heidänlaisensa).
    declension!("minunlaiseni", 7, "~e~";
    nom: "~e~", "~e~";
    gen_: "~e~", "~te~|~ie~";
    par: "~ta~", "~ia~";
    ine: "~essa~", "~issa~";
    ela: "~esta~", "~ista~";
    ill: "~ee~", "~ii~";
    ade: "~ella~", "~illa~";
    abl: "~elta~", "~ilta~";
    all: "~elle~", "~ille~";
    ess: "~ena~", "~ina~";
    tra: "~ekse~", "~ikse~";
    abe: "~etta~", "~itta~";
    com: _, "~ine~";
    ),
    // Yhdestoista: 6 words (yhdestoista, neljästoista, viidestoista, seitsemästoista, yhdeksästoista, viidesneljättä).
    declension!("yhdestoista", 6, "~s~~";
    nom: "~s~~", "~nnet~~";
    gen_: "~nnen~~", "~nsien~~";
    par: "~~tät~", "~nsiä~~";
    ine: "~nnessä~~", "~nsissä~~";
    ela: "~nnes%ä~~", "~nsis%ä~~";
    ill: "~nteen~~", "~nsiin~~";
    ade: "~nnellä~~", "~nsillä~~";
    abl: "~nnel%ä~~", "~nsil%ä~~";
    all: "~nnelle~~", "~nsille~~";
    ess: "~ntenä~~", "~nsinä~~";
    tra: "~nneksi~~", "~nsiksi~~";
    abe: "~nnet%ä~~", "~nsit%ä~~";
    ins: _, "~nsin~~";
    com: _, "~nsine~~";
    ),
    // Edelläkäypä: 6 words (järkeenkäypä, päällekäypä, sydämeenkäypä, edelläkäypä, laatuunkäypä, syvällekäypä). Like Voipa, except in 5 cells: nom sg, par sg, ill sg, ess sg, comparative.
    declension!("edelläkäypä", 6, "~pä", like Voipa;
    nom: "~pä", _;
    par: "~päA", _;
    ill: "~päAn", _;
    ess: "~pänA", _;
    comparative: "~vAmpi";
    ),
    // Täysi: 6 words (täysi, tosi, epätosi, upouusi, täpötäysi, kurakäsi). Like Tasainen, except in 14 cells: nom sg, nom pl, gen sg, par sg, ine sg, ela sg, ….
    declension!("täysi", 6, "~si", like Tasainen;
    stem adjective_pl: "~si- like laiton";
    nom: "~si", "~det";
    gen_: "~den", _;
    par: "~ttA", _;
    ine: "~dessA", _;
    ela: "~destA", _;
    ill: "~teVn", _;
    ade: "~dellA", _;
    abl: "~deltA", _;
    all: "~delle", _;
    ess: "~tenA", _;
    tra: "~deksi", _;
    abe: "~dettA", _;
    comparative: "~dempi";
    ),
    // Joltinenkin: 6 words (ensimmäinenkolmatta, toinenkolmatta, kulloinenkin, joltinenkin, jommoinenkin, kumpainenkin).
    declension!("joltinenkin", 6, "~nen~";
    nom: "~nen~", "~set~";
    gen_: "~sen~", "~sten~|~sien~";
    par: "~sta~", "~sia~";
    ine: "~sessa~", "~sissa~";
    ela: "~sesta~", "~sista~";
    ill: "~seen~", "~siin~";
    ade: "~sella~", "~silla~";
    abl: "~selta~", "~silta~";
    all: "~selle~", "~sille~";
    ess: "~sena~", "~sina~";
    tra: "~seksi~", "~siksi~";
    abe: "~setta~", "~sitta~";
    ins: _, "~sin~";
    com: _, "~sine~";
    ),
    // Diskreetti: 5 words (kiltti, definiitti, indefiniitti, negatiividefiniitti, positiividefiniitti). Like Villi, except in 6 cells: nom sg, par sg, par pl, ill sg, ess sg, ess pl.
    declension!("diskreetti", 5, "~ti", like Villi;
    stem adjective_pl: "~t- like abstrakti";
    nom: "~ti", _;
    par: "~tiä", "~tejä";
    ill: "~tiVn", _;
    ess: "~tinä", "~teinä";
    ),
    // Veiterä: 5 words (säkkärä, lättänä, kiverä, veiterä, kähärä). Like Terävä, except in 11 cells: par pl, ine pl, ela pl, ade pl, abl pl, all pl, ….
    declension!("veiterä", 5, "~ä", like Terävä;
    stem adjective_pl: "~- like hatara";
    par: _, "~iA|~OitA";
    ine: _, "~OissA|~issA";
    ela: _, "~OistA|~istA";
    ade: _, "~OillA|~illA";
    abl: _, "~OiltA|~iltA";
    all: _, "~Oille|~ille";
    ess: _, "~OinA|~inA";
    tra: _, "~Oiksi|~iksi";
    abe: _, "~OittA|~ittA";
    ins: _, "~Oin|~in";
    superlative: "~in";
    ),
    // Kahdeskymmenes: 5 words (kahdeskymmenes, kolmaskymmenes, kahdeksaskymmenes, kuudeskymmenes, viidestuhannes).
    declension!("kahdeskymmenes", 5, "~s~s";
    nom: "~s~s", "~nnet~nnet";
    gen_: "~nnen~nnen", "~nsien~nsien";
    par: "~tta~ttä", "~nsia~nsiä";
    ine: "~nnessa~nnessä", "~nsissa~nsissä";
    ela: "~nnesta~nnestä", "~nsista~nsistä";
    ill: "~nteen~nteen", "~nsiin~nsiin";
    ade: "~nnella~nnellä", "~nsilla~nsillä";
    abl: "~nnelta~nneltä", "~nsilta~nsiltä";
    all: "~nnelle~nnelle", "~nsille~nsille";
    ess: "~ntena~ntenä", "~nsina~nsinä";
    tra: "~nneksi~nneksi", "~nsiksi~nsiksi";
    abe: "~nnetta~nnettä", "~nsitta~nsittä";
    ins: _, "~nsin~nsin";
    com: _, "~nsine~nsine";
    ),
    // Terve: 4 words (terve, handsfree, epäterve, perusterve). Like Pehmeä, except in 14 cells: nom sg, nom pl, gen sg, par sg, ine sg, ela sg, ….
    declension!("terve", 4, "~", like Pehmeä;
    nom: "~", "~Vt";
    gen_: "~Vn", _;
    par: "~ttä", _;
    ine: "~Vssä", _;
    ela: "~Vstä", _;
    ill: "~eseen", _;
    ade: "~Vllä", _;
    abl: "~Vltä", _;
    all: "~Vlle", _;
    ess: "~Vnä", _;
    tra: "~Vksi", _;
    abe: "~Vttä", _;
    comparative: "~Vmpi";
    ),
    // Ohut: 4 words (ohut, ainut, seitinohut, paperinohut).
    declension!("ohut", 4, "~ut";
    stem adjective_nom_pl: "~u- like kevyt";
    nom: "~ut", _;
    gen_: _, "~uiden";
    ill: _, "~uisVin";
    com: _, "~uine";
    superlative: derived;
    ),
    // Mätä: 4 words (mätä, puolimätä, tyvimätä, läpimätä).
    declension!("mätä", 4, "~tä";
    stem adjective_nom_pl: "~- like mätä";
    stem adjective_pl: "~ti- like laiton";
    nom: "~tä", _;
    superlative: derived;
    ),
    // Kahdestoista: 4 words (kahdestoista, kolmastoista, kuudestoista, kahdeksastoista). Like Yhdestoista, except in 14 cells: par sg, par pl, ine sg, ine pl, ela sg, ela pl, ….
    declension!("kahdestoista", 4, "~s~~", like Yhdestoista;
    par: "~~tat~", "~nsia~~";
    ine: "~nnessa~~", "~nsissa~~";
    ela: "~nnesta~~", "~nsista~~";
    ade: "~nnella~~", "~nsilla~~";
    abl: "~nnelta~~", "~nsilta~~";
    ess: "~ntena~~", "~nsina~~";
    abe: "~nnetta~~", "~nsitta~~";
    ),
    // Avoin: 4 words (avoin, valtoin, irtain, puoliavoin).
    declension!("avoin", 4, "~n";
    stem adjective_nom_pl: "~- like avoin";
    nom: "~n", _;
    gen_: _, "~mVen|~nten";
    ill: _, "~mVin";
    com: _, "~mine";
    superlative: derived;
    ),
    // Neljäskymmenes: 4 words (yhdeksäskymmenes, neljäskymmenes, seitsemäskymmenes, viideskymmenes). Like Kahdeskymmenes, except in 14 cells: par sg, par pl, ine sg, ine pl, ela sg, ela pl, ….
    declension!("neljäskymmenes", 4, "~s~s", like Kahdeskymmenes;
    par: "~ttä~ttä", "~nsiä~nsiä";
    ine: "~nnessä~nnessä", "~nsissä~nsissä";
    ela: "~nnestä~nnestä", "~nsistä~nsistä";
    ade: "~nnellä~nnellä", "~nsillä~nsillä";
    abl: "~nneltä~nneltä", "~nsiltä~nsiltä";
    ess: "~ntenä~ntenä", "~nsinä~nsinä";
    abe: "~nnettä~nnettä", "~nsittä~nsittä";
    ),
    // Kuukka: 4 words (tasasoukka, soukka, kuukka, erikoishoikka). Like Paljas, except in 7 cells: nom sg, par sg, par pl, ill sg, ess sg, ess pl, ….
    declension!("kuukka", 4, "~ka", like Paljas;
    stem adjective_pl: "~ki- like laiton";
    nom: "~ka", _;
    par: "~kaA", "~kiA";
    ill: "~kaAn", _;
    ess: "~kanA", "~kinA";
    comparative: "~empi";
    ),
    // Kahdessadas: 4 words (kolmassadas, kahdessadas, kuudessadas, kahdeksassadas).
    declension!("kahdessadas", 4, "~~s~s";
    nom: "~~s~s", "~nnet~~nnet";
    gen_: "~nnen~~nnen", "~nsien~~nsien";
    par: "~tta~~tta", "~nsia~~nsia";
    ine: "~nnessa~~nnessa", "~nsissa~~nsissa";
    ela: "~nnesta~~nnesta", "~nsista~~nsista";
    ill: "~nteen~~nteen", "~nsiin~~nsiin";
    ade: "~nnella~~nnella", "~nsilla~~nsilla";
    abl: "~nnelta~~nnelta", "~nsilta~~nsilta";
    all: "~nnelle~~nnelle", "~nsille~~nsille";
    ess: "~ntena~~ntena", "~nsina~~nsina";
    tra: "~nneksi~~nneksi", "~nsiksi~~nsiksi";
    abe: "~nnetta~~nnetta", "~nsitta~~nsitta";
    ins: _, "~nsin~~nsin";
    com: _, "~nsine~~nsine";
    ),
    // Akuutti: 3 words (kuitti, suupaltti, efferentti). Like Abstrakti, except in 6 cells: nom sg, par sg, par pl, ill sg, ess sg, ess pl.
    declension!("akuutti", 3, "~ti", like Abstrakti;
    stem adjective_pl: "~t- like abstrakti";
    nom: "~ti", _;
    par: "~tiA", "~tejA";
    ill: "~tiVn", _;
    ess: "~tinA", "~teinA";
    ),
    // Orpo: 3 words (orpo, epäkelpo, kelpo).
    declension!("orpo", 3, "~p~";
    stem adjective_pl: "~p~- like huono";
    nom: "~p~", "~v~t";
    gen_: "~v~n", _;
    par: "~p~A", "~p~jA";
    ine: "~v~ssa", "~v~issa";
    ela: "~v~sta", "~v~ista";
    ill: "~p~Vn", _;
    ade: "~v~lla", "~v~illa";
    abl: "~v~lta", "~v~ilta";
    all: "~v~lle", "~v~ille";
    ess: "~p~nA", "~p~inA";
    tra: "~v~ksi", "~v~iksi";
    abe: "~v~tta", "~v~itta";
    ins: _, "~v~in";
    comparative: "~v~mpi";
    ),
    // Taaja: 3 words (sekunda, taaja, moittiva). Like Vahva, except in 1 cell: comparative.
    declension!("taaja", 3, "~a", like Vahva;
    comparative: "~ampi";
    ),
    // Rento: 3 words (rento, hento, kokoonpantu).
    declension!("rento", 3, "~t~";
    stem adjective_pl: "~t~- like huono";
    nom: "~t~", "~n~t";
    gen_: "~n~n", _;
    par: "~t~A", "~t~jA";
    ine: "~n~ssa", "~n~issa";
    ela: "~n~sta", "~n~ista";
    ill: "~t~Vn", _;
    ade: "~n~lla", "~n~illa";
    abl: "~n~lta", "~n~ilta";
    all: "~n~lle", "~n~ille";
    ess: "~t~nA", "~t~inA";
    tra: "~n~ksi", "~n~iksi";
    abe: "~n~tta", "~n~itta";
    ins: _, "~n~in";
    comparative: "~n~mpi";
    ),
    // Alaston: 3 words (alaston, ilkialaston, puolialaston). Like Kummempi, except in 7 cells: nom sg, par sg, par pl, ill sg, ess sg, ess pl, ….
    declension!("alaston", 3, "~n", like Kummempi;
    stem adjective_pl: "~mi- like laiton";
    nom: "~n", _;
    par: "~ntA", "~miA";
    ill: "~mAAn", _;
    ess: "~mAnA", "~minA";
    comparative: "~mAmpi";
    ),
    // Ehta: 3 words (ehta, kaita, saita).
    declension!("ehta", 3, "~ta";
    stem adjective_nom_pl: "~- like ehta";
    stem adjective_pl: "~to- like huono";
    nom: "~ta", _;
    ),
    // Vähäläntä: 3 words (lyhyenläntä, vähänläntä, vähäläntä).
    declension!("vähäläntä", 3, "~tä";
    stem adjective_nom_pl: "~- like vähäläntä";
    stem adjective_pl: "~ti- like laiton";
    nom: "~tä", _;
    superlative: derived;
    ),
    // Neljässadas: 3 words (seitsemässadas, neljässadas, viidessadas). Like Kahdessadas, except in 14 cells: par sg, par pl, ine sg, ine pl, ela sg, ela pl, ….
    declension!("neljässadas", 3, "~~s~s", like Kahdessadas;
    par: "~ttä~~tta", "~nsiä~~nsia";
    ine: "~nnes%ä~~nnessa", "~nsis%ä~~nsissa";
    ela: "~nnestä~~nnesta", "~nsistä~~nsista";
    ade: "~nnellä~~nnella", "~nsillä~~nsilla";
    abl: "~nneltä~~nnelta", "~nsiltä~~nsilta";
    ess: "~ntenä~~ntena", "~nsinä~~nsina";
    abe: "~nnettä~~nnetta", "~nsittä~~nsitta";
    ),
    // Vihanta: 3 words (ikivihanta, vihanta, kesävihanta).
    declension!("vihanta", 3, "~ta";
    stem adjective_nom_pl: "~- like vihanta";
    nom: "~ta", _;
    gen_: _, "~tien|~tojen";
    ill: _, "~tiin|~tOihin";
    com: _, "~tine|~toine";
    ),
    // Vänkyrä: 3 words (känttyrä, vänkyrä, viheriä). Like Veiterä, except in 10 cells: par pl, ine pl, ela pl, ade pl, abl pl, all pl, ….
    declension!("vänkyrä", 3, "~ä", like Veiterä;
    stem adjective_pl: "~Oi- like pro";
    par: _, "~OitA";
    ine: _, "~OissA";
    ela: _, "~OistA";
    ade: _, "~OillA";
    abl: _, "~OiltA";
    all: _, "~Oille";
    ess: _, "~OinA";
    tra: _, "~Oiksi";
    abe: _, "~OittA";
    ins: _, "~Oin";
    ),
];
