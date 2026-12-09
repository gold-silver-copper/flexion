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
     $(stem adjective: $s2:tt;)?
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
    /// Like `tasainen`: 8,513 words.
    Tasainen,
    /// Like `kansainvälinen`: 2,921 words.
    Kansainvälinen,
    /// Like `laiton`: 979 words.
    Laiton,
    /// Like `matala`: 810 words.
    Matala,
    /// Like `kummempi`: 482 words.
    Kummempi,
    /// Like `terävä`: 419 words.
    Terävä,
    /// Like `varattu`: 393 words.
    Varattu,
    /// Like `arin`: 336 words.
    Arin,
    /// Like `rikas`: 276 words.
    Rikas,
    /// Like `huono`: 230 words.
    Huono,
    /// Like `oikea`: 178 words.
    Oikea,
    /// Like `pehmeä`: 167 words.
    Pehmeä,
    /// Like `sammunut`: 162 words.
    Sammunut,
    /// Like `paljas`: 146 words.
    Paljas,
    /// Like `abstrakti`: 144 words.
    Abstrakti,
    /// Like `ylin`: 123 words.
    Ylin,
    /// Like `selvä`: 96 words.
    Selvä,
    /// Like `kuiva`: 96 words.
    Kuiva,
    /// Like `violetti`: 89 words.
    Violetti,
    /// Like `räjähtänyt`: 85 words.
    Räjähtänyt,
    /// Like `alvari`: 63 words.
    Alvari,
    /// Like `villi`: 62 words.
    Villi,
    /// Like `vahva`: 56 words.
    Vahva,
    /// Like `vapaa`: 49 words.
    Vapaa,
    /// Like `tanakka`: 39 words.
    Tanakka,
    /// Like `tiukka`: 38 words.
    Tiukka,
    /// Like `mykkä`: 38 words.
    Mykkä,
    /// Like `valmis`: 29 words.
    Valmis,
    /// Like `nätti`: 22 words.
    Nätti,
    /// Like `kahes`: 19 words.
    Kahes,
    /// Like `sähäkkä`: 19 words.
    Sähäkkä,
    /// Like `suuri`: 17 words.
    Suuri,
    /// Like `tuore`: 17 words.
    Tuore,
    /// Like `heikko`: 16 words.
    Heikko,
    /// Like `altis`: 13 words.
    Altis,
    /// Like `hatara`: 12 words.
    Hatara,
    /// Like `voipa`: 11 words.
    Voipa,
    /// Like `kevyt`: 9 words.
    Kevyt,
    /// Like `puhdas`: 9 words.
    Puhdas,
    /// Like `kavokki`: 9 words.
    Kavokki,
    /// Like `autio`: 9 words.
    Autio,
    /// Like `tiivis`: 8 words.
    Tiivis,
    /// Like `tosi`: 8 words.
    Tosi,
    /// Like `lämmin`: 8 words.
    Lämmin,
    /// Like `hopeoitu`: 8 words.
    Hopeoitu,
    /// Like `epis`: 8 words.
    Epis,
    /// Like `haurea`: 8 words.
    Haurea,
    /// Like `käypä`: 7 words.
    Käypä,
    /// Like `kiva`: 7 words.
    Kiva,
    /// Like `minunlaiseni`: 7 words.
    Minunlaiseni,
    /// Like `yhdestoista`: 6 words.
    Yhdestoista,
    /// Like `veiterä`: 6 words.
    Veiterä,
    /// Like `joltinenkin`: 6 words.
    Joltinenkin,
    /// Like `diskreetti`: 5 words.
    Diskreetti,
    /// Like `mätä`: 5 words.
    Mätä,
    /// Like `hoikka`: 5 words.
    Hoikka,
    /// Like `kahdeskymmenes`: 5 words.
    Kahdeskymmenes,
    /// Like `ohut`: 4 words.
    Ohut,
    /// Like `kahdestoista`: 4 words.
    Kahdestoista,
    /// Like `avoin`: 4 words.
    Avoin,
    /// Like `neljäskymmenes`: 4 words.
    Neljäskymmenes,
    /// Like `neljässadas`: 4 words.
    Neljässadas,
    /// Like `vihanta`: 4 words.
    Vihanta,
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
    /// Like `reipas`: 3 words.
    Reipas,
    /// Like `vähäläntä`: 3 words.
    Vähäläntä,
    /// Like `vänkyrä`: 3 words.
    Vänkyrä,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 73] = [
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
        Declension::Oikea,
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
        Declension::Kahes,
        Declension::Sähäkkä,
        Declension::Suuri,
        Declension::Tuore,
        Declension::Heikko,
        Declension::Altis,
        Declension::Hatara,
        Declension::Voipa,
        Declension::Kevyt,
        Declension::Puhdas,
        Declension::Kavokki,
        Declension::Autio,
        Declension::Tiivis,
        Declension::Tosi,
        Declension::Lämmin,
        Declension::Hopeoitu,
        Declension::Epis,
        Declension::Haurea,
        Declension::Käypä,
        Declension::Kiva,
        Declension::Minunlaiseni,
        Declension::Yhdestoista,
        Declension::Veiterä,
        Declension::Joltinenkin,
        Declension::Diskreetti,
        Declension::Mätä,
        Declension::Hoikka,
        Declension::Kahdeskymmenes,
        Declension::Ohut,
        Declension::Kahdestoista,
        Declension::Avoin,
        Declension::Neljäskymmenes,
        Declension::Neljässadas,
        Declension::Vihanta,
        Declension::Kahdessadas,
        Declension::Akuutti,
        Declension::Orpo,
        Declension::Taaja,
        Declension::Rento,
        Declension::Alaston,
        Declension::Ehta,
        Declension::Reipas,
        Declension::Vähäläntä,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 73] = [
    // Tasainen: 8,513 words (suomalainen, valkoinen, punainen, keltainen, graafinen, iloinen).
    declension!("tasainen", 8513, "~nen";
    stem adjective_nom_pl: "~s- like tasainen";
    stem adjective: "~s- like tasainen";
    nom: "~nen", _;
    superlative: derived;
    ),
    // Kansainvälinen: 2,921 words (sininen, ensimmäinen, yksinäinen, täydellinen, öinen, alkuperäinen). Like Tasainen, except in 5 cells: par sg, par pl, ess sg, ess pl, superlative.
    declension!("kansainvälinen", 2921, "~nen", like Tasainen;
    stem adjective_nom_pl: "~s- like kansainvälinen";
    par: "~stä", "~siä";
    ess: "~senä", "~sinä";
    superlative: derived;
    ),
    // Laiton: 979 words (peloton, kuolematon, ääretön, suunnaton, nimetön, uskomaton).
    declension!("laiton", 979, "~~n";
    stem adjective_nom_pl: "~t~m- like laiton";
    nom: "~~n", _;
    gen_: _, "~t~mien";
    par: "~~ntA", "~t~miA";
    ill: "~t~mAAn", "~t~miin";
    ess: "~t~mAnA", "~t~minA";
    com: _, "~t~mine";
    superlative: derived;
    ),
    // Matala: 810 words (painava, lihava, matala, avara, kamala, ankara).
    declension!("matala", 810, "~a";
    stem adjective_nom_pl: "~- like matala";
    stem adjective: "~- like matala";
    nom: "~a", _;
    superlative: derived;
    ),
    // Kummempi: 482 words (vanhempi, vasempi, rannempi, enempi, helpompi, alempi).
    declension!("kummempi", 482, "~pi";
    stem adjective_nom_pl: "~m- like kummempi";
    stem adjective: "~p- like kummempi";
    nom: "~pi", _;
    ),
    // Terävä: 419 words (pitkä, hyvä, terävä, säälittävä, vedenpitävä, läpinäkyvä). Like Matala, except in 11 cells: nom sg, nom pl, gen sg, ine sg, ela sg, ade sg, ….
    declension!("terävä", 419, "~ä", like Matala;
    stem adjective: "~- like hyvä";
    nom: "~ä", "~ät";
    gen_: "~än", _;
    ine: "~ässA", _;
    ela: "~ästA", _;
    ade: "~ällA", _;
    abl: "~ältA", _;
    all: "~älle", _;
    tra: "~äksi", _;
    abe: "~ättA", _;
    comparative: "~ämpi";
    ),
    // Varattu: 393 words (halal, rutto, matta, poppa, loppu, haram). Like Huono with `ˇ` after each pattern.
    declension!("varattu", 393, "~ˇ", like Huono with "ˇ";
    ),
    // Arin: 336 words (vasen, arin, oikein, voisin, usein, takaisin).
    declension!("arin", 336, "~n";
    stem adjective_nom_pl: "~mm- like kummempi";
    nom: "~n", _;
    gen_: _, "~mpVen|~nten";
    par: "~ntA", "~mpVA";
    ill: "~mpAAn", "~mpVin";
    ess: "~mpAnA", "~mpinA";
    com: _, "~mpine";
    ),
    // Rikas: 276 words (sees, voimakas, rikas, tehokas, kirkas, mehukas).
    declension!("rikas", 276, "~~s";
    stem adjective_nom_pl: "~k~- like laiton";
    nom: "~~s", _;
    gen_: _, "~k~iden|~k~itten";
    par: "~~stA", "~k~itA";
    ill: "~k~Aseen", "~k~isiin";
    ess: "~k~AnA", "~k~inA";
    com: _, "~k~ine";
    superlative: derived;
    ),
    // Huono: 230 words (beige, indigo, iso, paksu, huono, vino).
    declension!("huono", 230, "~";
    stem adjective_nom_pl: "~- like huono";
    stem adjective: "~- like huono";
    nom: "~", _;
    superlative: derived;
    ),
    // Oikea: 178 words (valkea, ruskea, vaalea, kapea, korkea, nopea). Like Matala, except in 4 cells: gen pl, par sg, par pl, ill pl.
    declension!("oikea", 178, "~a", like Matala;
    gen_: _, "~iden|~itten";
    par: "~aA|~atA", "~itA";
    ill: _, "~isVin|~ihin";
    ),
    // Pehmeä: 167 words (leveä, vihreä, pyöreä, pehmeä, kirpeä, tärkeä). Like Terävä, except in 10 cells: gen pl, par sg, par pl, ine pl, ela pl, ill pl, ….
    declension!("pehmeä", 167, "~ä", like Terävä;
    gen_: _, "~iden|~itten";
    par: "~äA|~ätA", "~itä";
    ine: _, "~issä";
    ela: _, "~istä";
    ill: _, "~isVin|~ihin";
    ade: _, "~illä";
    abl: _, "~iltä";
    ess: _, "~inä";
    abe: _, "~ittä";
    ),
    // Sammunut: 162 words (vittuuntunut, masentunut, kuollut, oppinut, kulunut, kadonnut).
    declension!("sammunut", 162, "~ut";
    stem adjective_nom_pl: "~e- like sammunut";
    nom: "~ut", _;
    gen_: _, "~eiden|~eitten";
    par: "~uttA", "~eitA";
    ill: "~eeseen", "~eisVin|~eihin";
    ess: "~eVnA", "~einA";
    com: _, "~eine";
    superlative: derived;
    ),
    // Paljas: 146 words (raskas, sairas, viisas, vanhurskas, kuolemansairas, kohtelias). Like Oikea, except in 2 cells: nom sg, superlative.
    declension!("paljas", 146, "~s", like Oikea;
    stem adjective_nom_pl: "~- like laiton";
    stem adjective: "~- like paljas";
    nom: "~s", _;
    superlative: derived;
    ),
    // Abstrakti: 144 words (khaki, syaani, radikaali, oranssi, turski, lokaali).
    declension!("abstrakti", 144, "~i";
    stem adjective_nom_pl: "~- like abstrakti";
    stem adjective: "~- like abstrakti";
    nom: "~i", _;
    superlative: derived;
    ),
    // Ylin: 123 words (pisin, herein, villein, väärin, täysin, söpöin).
    declension!("ylin", 123, "~n";
    stem adjective_nom_pl: "~mm- like ylin";
    nom: "~n", _;
    gen_: _, "~mpVen|~nten";
    par: "~ntä", "~mpVä";
    ill: "~mpäAn", "~mpVin";
    ess: "~mpänA", "~mpinä";
    com: _, "~mpine";
    ),
    // Selvä: 96 words (köyhä, kylmä, väärä, tyhmä, pyhä, syvä). Like Terävä, except in 1 cell: comparative.
    declension!("selvä", 96, "~ä", like Terävä;
    comparative: "~empi";
    ),
    // Kuiva: 96 words (musta, ruma, kuuma, kuiva, soma, kova). Like Matala, except in 1 cell: comparative.
    declension!("kuiva", 96, "~a", like Matala;
    comparative: "~empi";
    ),
    // Violetti: 89 words (violetti, mahti, akuutti, ultravioletti, elegantti, ekvivalentti). Like Abstrakti with `ˇ` after each pattern.
    declension!("violetti", 89, "~iˇ", like Abstrakti with "ˇ";
    ),
    // Räjähtänyt: 85 words (eristäytynyt, kyrpiintynyt, kyllästynyt, alikehittynyt, hävinnyt, ärsyyntynyt). Like Sammunut, except in 2 cells: nom sg, par sg.
    declension!("räjähtänyt", 85, "~yt", like Sammunut;
    nom: "~yt", _;
    par: "~yttA", _;
    ),
    // Alvari: 63 words (versaali, abnormaali, normaali, humaani, globaali, neutraali). Like Abstrakti, except in 2 cells: gen pl, par pl.
    declension!("alvari", 63, "~i", like Abstrakti;
    gen_: _, "~ien|~eiden|~eitten";
    par: _, "~eitA|~ejA";
    ),
    // Villi: 62 words (vissi, eri, villi, riski, läski, rigidi). Like Abstrakti, except in 10 cells: ine sg, ine pl, ela sg, ela pl, ade sg, ade pl, ….
    declension!("villi", 62, "~i", like Abstrakti;
    stem adjective: "~- like villi";
    ine: "~issä", "~eissä";
    ela: "~istä", "~eistä";
    ade: "~illä", "~eillä";
    abl: "~iltä", "~eiltä";
    abe: "~ittä", "~eittä";
    ),
    // Vahva: 56 words (vanha, vahva, hauska, laiha, paha, ikivanha). Like Kuiva.
    declension!("vahva", 56, "~a", like Kuiva;
    stem adjective_nom_pl: "~- like vahva";
    stem adjective: "~- like vahva";
    ),
    // Vapaa: 49 words (vapaa, harmaa, vakaa, epävakaa, vajaa, tummanharmaa). Like Oikea, except in 3 cells: par sg, ill sg, ill pl.
    declension!("vapaa", 49, "~a", like Oikea;
    par: "~atA", _;
    ill: "~aseVn", "~isVin";
    ),
    // Tanakka: 39 words (terhakka, hailakka, navakka, lupsakka, solakka, tanakka).
    declension!("tanakka", 39, "~ka";
    stem adjective_nom_pl: "~- like tanakka";
    nom: "~ka", _;
    gen_: _, "~Oiden|~Oitten|~kojen";
    par: "~kaA", "~OitA|~kojA";
    ill: "~kaAn", "~Oihin|~kOihin";
    ess: "~kanA", "~kOinA";
    com: _, "~kOine";
    ),
    // Tiukka: 38 words (tarkka, vaka, arka, raaka, liika, sanatarkka). Like Vahva, except in 1 cell: nom sg.
    declension!("tiukka", 38, "~ka", like Vahva;
    stem adjective: "~k- like vahva";
    nom: "~ka", _;
    ),
    // Mykkä: 38 words (märkä, läpimärkä, jyrkkä, jäykkä, synkkä, mykkä). Like Pehmeä, except in 2 cells: nom sg, comparative.
    declension!("mykkä", 38, "~kä", like Pehmeä;
    stem adjective: "~k- like mykkä";
    nom: "~kä", _;
    comparative: "~empi";
    ),
    // Valmis: 29 words (kaunis, kallis, aulis, valmis, patavalmis, kullankallis).
    declension!("valmis", 29, "~~s";
    stem adjective: "~~- like valmis";
    nom: "~~s", "~~it";
    gen_: "~~in", _;
    ine: "~~issA", "~~issA";
    ela: "~~istA", "~~istA";
    ade: "~~illA", "~~illA";
    abl: "~~iltA", "~~iltA";
    all: "~~ille", "~~ille";
    tra: "~~iksi", "~~iksi";
    abe: "~~ittA", "~~ittA";
    ins: _, "~~in";
    comparative: "~~impi";
    superlative: "~e~n";
    ),
    // Nätti: 22 words (nätti, ekstrovertti, resistentti, introvertti, diskreetti, inertti). Like Villi with `ˇ` after each pattern.
    declension!("nätti", 22, "~iˇ", like Villi with "ˇ";
    ),
    // Kahes: 19 words (viides, yhdeksäs, kymmenes, kuudes, seitsemäs, kahdeksas).
    declension!("kahes", 19, "~s";
    stem adjective_nom_pl: "~n- like kahes";
    nom: "~s", _;
    gen_: _, "~nsien";
    par: "~ttA", "~nsiA";
    ill: "~nteVn", "~nsiin";
    ess: "~ntenA", "~nsinA";
    com: _, "~nsine";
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
    // Suuri: 17 words (nuori, pieni, suuri, puoli, tyyni, pienenpieni). Like Selvä, except in 6 cells: nom sg, gen pl, par sg, ill sg, ess sg, superlative.
    declension!("suuri", 17, "~i", like Selvä;
    stem adjective_nom_pl: "~- like tasainen";
    nom: "~i", _;
    gen_: _, "~ten|~ien";
    par: "~tA", _;
    ill: "~eVn", _;
    ess: "~enA", _;
    superlative: derived;
    ),
    // Tuore: 17 words (terve, chic, perkele, tuore, ahne, kade). Like Oikea, except in 5 cells: nom sg, par sg, ill sg, ess sg, superlative.
    declension!("tuore", 17, "~", like Oikea;
    stem adjective_nom_pl: "~- like sammunut";
    nom: "~", _;
    par: "~ttA", _;
    ill: "~eseen", _;
    ess: "~VnA", _;
    superlative: derived;
    ),
    // Heikko: 16 words (heikko, välkky, kolkko, säikky, tykky, kökkö).
    declension!("heikko", 16, "~k~";
    stem adjective_nom_pl: "~~- like huono";
    stem adjective: "~k~- like huono";
    nom: "~k~", _;
    superlative: derived;
    ),
    // Altis: 13 words (raitis, altis, rietas, riskialtis, raivoraitis, vaikutusaltis).
    declension!("altis", 13, "~~s";
    nom: "~~s", "~t~it";
    gen_: "~t~in", "~t~iden|~t~itten";
    par: "~~stA", "~t~itA";
    ine: "~t~issA", "~t~issA";
    ela: "~t~istA", "~t~istA";
    ill: "~t~iseen", "~t~isiin";
    ade: "~t~illA", "~t~illA";
    abl: "~t~iltA", "~t~iltA";
    all: "~t~ille", "~t~ille";
    ess: "~t~ina", "~t~inA";
    tra: "~t~iksi", "~t~iksi";
    abe: "~t~ittA", "~t~ittA";
    ins: _, "~t~in";
    com: _, "~t~ine";
    comparative: "~t~impi";
    superlative: "~te~n";
    ),
    // Hatara: 12 words (hatara, kihara, itara, hutera, sikkara, tomera). Like Matala, except in 14 cells: gen pl, par pl, ine pl, ela pl, ill pl, ade pl, ….
    declension!("hatara", 12, "~a", like Matala;
    gen_: _, "~ien|~Oiden|~Oitten";
    par: _, "~iA|~OitA";
    ine: _, "~OissA|~issA";
    ela: _, "~OistA|~istA";
    ill: _, "~iin|~Oihin";
    ade: _, "~OillA|~illA";
    abl: _, "~OiltA|~iltA";
    all: _, "~Oille|~ille";
    ess: _, "~OinA|~inA";
    tra: _, "~Oiksi|~iksi";
    abe: _, "~OittA|~ittA";
    ins: _, "~Oin|~in";
    com: _, "~Oine|~ine";
    superlative: "~in";
    ),
    // Voipa: 11 words (halpa, kaikkivoipa, hyvinvoipa, hyvänsuopa, hupa, aikaansaapa).
    declension!("voipa", 11, "~pa";
    stem adjective_nom_pl: "~v- like voipa";
    stem adjective: "~p- like matala";
    nom: "~pa", _;
    superlative: derived;
    ),
    // Kevyt: 9 words (kevyt, lyhyt, ehyt, pehmyt, höyhenenkevyt, ultrakevyt). Like Suuri, except in 5 cells: nom sg, gen pl, par sg, par pl, ill pl.
    declension!("kevyt", 9, "~t", like Suuri;
    nom: "~t", _;
    gen_: _, "~iden|~itten";
    par: "~ttA", "~itA";
    ill: _, "~isVin|~ihin";
    ),
    // Puhdas: 9 words (hidas, puhdas, ahdas, epäpuhdas, putipuhdas, tyylipuhdas). Like Paljas with `ˇ` after each pattern.
    declension!("puhdas", 9, "~sˇ", like Paljas with "ˇ";
    ),
    // Kavokki: 9 words (pinkki, antiikki, uniikki, opaakki, ubiikki, feikki). Like Abstrakti, except in 1 cell: nom sg.
    declension!("kavokki", 9, "~ki", like Abstrakti;
    stem adjective: "~k- like abstrakti";
    nom: "~ki", _;
    ),
    // Autio: 9 words (pro, tax-free, handsfree, okei, autio, gurmee). Like Huono, except in 3 cells: gen pl, par sg, par pl.
    declension!("autio", 9, "~", like Huono;
    gen_: _, "~iden|~itten";
    par: "~tA", "~itA";
    ),
    // Tiivis: 8 words (tiivis, tyyris, ilmatiivis, vesitiivis, kaasutiivis, äänitiivis). Like Valmis, except in 14 cells: par sg, par pl, ine sg, ine pl, ela sg, ela pl, ….
    declension!("tiivis", 8, "~~s", like Valmis;
    par: "~~stä", "~~itä";
    ine: "~~issä", "~~issä";
    ela: "~~istä", "~~istä";
    ade: "~~illä", "~~illä";
    abl: "~~iltä", "~~iltä";
    ess: "~~inä", "~~inä";
    abe: "~~ittä", "~~ittä";
    ),
    // Tosi: 8 words (uusi, täysi, tosi, epätosi, upouusi, täpötäysi). Like Tasainen, except in 15 cells: nom sg, nom pl, gen sg, gen pl, par sg, ine sg, ….
    declension!("tosi", 8, "~si", like Tasainen;
    nom: "~si", "~det";
    gen_: "~den", "~sien";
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
    // Lämmin: 8 words (lämmin, uunilämmin, käyttölämmin, lypsylämmin, talvilämmin, tasalämmin). Like Alaston with `ˇ` after each pattern.
    declension!("lämmin", 8, "~nˇ", like Alaston with "ˇ";
    ),
    // Hopeoitu: 8 words (mieto, outo, laiminlyöty, suoti, leuto, uppo-outo).
    declension!("hopeoitu", 8, "~t~";
    stem adjective_nom_pl: "~d~- like huono";
    stem adjective: "~t~- like huono";
    nom: "~t~", _;
    superlative: derived;
    ),
    // Epis: 8 words (epis, veres, mustis, symppis, liikkis, gimis).
    declension!("epis", 8, "~~";
    stem adjective_nom_pl: "~k~- like kansainvälinen";
    nom: "~~", _;
    gen_: _, "~~ten|~k~ien";
    par: "~~tä", "~k~iä";
    ill: "~k~een", "~k~iin";
    ess: "~k~enä", "~k~inä";
    com: _, "~k~ine";
    superlative: derived;
    ),
    // Haurea: 8 words (purppura, sikkura, kikkara, kompura, kampura, kintsana). Like Hatara, except in 13 cells: gen pl, par pl, ine pl, ela pl, ill pl, ade pl, ….
    declension!("haurea", 8, "~a", like Hatara;
    gen_: _, "~Oiden|~Oitten";
    par: _, "~OitA";
    ine: _, "~OissA";
    ela: _, "~OistA";
    ill: _, "~Oihin";
    ade: _, "~OillA";
    abl: _, "~OiltA";
    all: _, "~Oille";
    ess: _, "~OinA";
    tra: _, "~Oiksi";
    abe: _, "~OittA";
    ins: _, "~Oin";
    com: _, "~Oine";
    ),
    // Käypä: 7 words (käypä, järkeenkäypä, päällekäypä, sydämeenkäypä, edelläkäypä, laatuunkäypä). Like Voipa, except in 1 cell: nom sg.
    declension!("käypä", 7, "~pä", like Voipa;
    stem adjective: "~p- like hyvä";
    nom: "~pä", _;
    ),
    // Kiva: 7 words (kiva, risa, lila, nasta, liila, vinha). Like Vahva, except in 2 cells: comparative, superlative.
    declension!("kiva", 7, "~a", like Vahva;
    comparative: "~empi|~ampi";
    superlative: "~oin|~in";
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
    // Veiterä: 6 words (säkkärä, lättänä, kiverä, veiterä, kähärä, niverä). Like Terävä, except in 14 cells: gen pl, par pl, ine pl, ela pl, ill pl, ade pl, ….
    declension!("veiterä", 6, "~ä", like Terävä;
    gen_: _, "~ien|~Oiden|~Oitten";
    par: _, "~iA|~OitA";
    ine: _, "~OissA|~issA";
    ela: _, "~OistA|~istA";
    ill: _, "~iin|~Oihin";
    ade: _, "~OillA|~illA";
    abl: _, "~OiltA|~iltA";
    all: _, "~Oille|~ille";
    ess: _, "~OinA|~inA";
    tra: _, "~Oiksi|~iksi";
    abe: _, "~OittA|~ittA";
    ins: _, "~Oin|~in";
    com: _, "~Oine|~ine";
    superlative: "~in";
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
    // Diskreetti: 5 words (kiltti, definiitti, indefiniitti, negatiividefiniitti, positiividefiniitti). Like Villi, except in 1 cell: nom sg.
    declension!("diskreetti", 5, "~ti", like Villi;
    stem adjective: "~t- like villi";
    nom: "~ti", _;
    ),
    // Mätä: 5 words (mätä, märkämätä, puolimätä, tyvimätä, läpimätä).
    declension!("mätä", 5, "~tä";
    stem adjective_nom_pl: "~d- like voipa";
    stem adjective: "~t- like hyvä";
    nom: "~tä", _;
    superlative: derived;
    ),
    // Hoikka: 5 words (hoikka, tasasoukka, soukka, kuukka, erikoishoikka). Like Paljas, except in 2 cells: nom sg, superlative.
    declension!("hoikka", 5, "~ka", like Paljas;
    stem adjective_nom_pl: "~- like voipa";
    stem adjective: "~k- like matala";
    nom: "~ka", _;
    superlative: derived;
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
    // Ohut: 4 words (ohut, ainut, seitinohut, paperinohut).
    declension!("ohut", 4, "~ut";
    stem adjective_nom_pl: "~u- like tasainen";
    stem adjective: "~u- like ohut";
    nom: "~ut", _;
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
    stem adjective_nom_pl: "~m- like tasainen";
    nom: "~n", _;
    gen_: _, "~mVen|~nten";
    par: "~ntA", "~mVA";
    ill: "~meVn", "~mVin";
    ess: "~menA", "~minA";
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
    // Neljässadas: 4 words (yhdeksässadas, seitsemässadas, neljässadas, viidessadas).
    declension!("neljässadas", 4, "~~s~s";
    nom: "~~s~s", "~nnet~~nnet";
    gen_: "~nnen~~nnen", "~nsien~~nsien";
    par: "~ttä~~tta", "~nsiä~~nsia";
    ine: "~nnes%ä~~nnessa", "~nsis%ä~~nsissa";
    ela: "~nnestä~~nnesta", "~nsistä~~nsista";
    ill: "~nteen~~nteen", "~nsiin~~nsiin";
    ade: "~nnellä~~nnella", "~nsillä~~nsilla";
    abl: "~nneltä~~nnelta", "~nsiltä~~nsilta";
    all: "~nnelle~~nnelle", "~nsille~~nsille";
    ess: "~ntenä~~ntena", "~nsinä~~nsina";
    tra: "~nneksi~~nneksi", "~nsiksi~~nsiksi";
    abe: "~nnettä~~nnetta", "~nsittä~~nsitta";
    ins: _, "~nsin~~nsin";
    com: _, "~nsine~~nsine";
    ),
    // Vihanta: 4 words (ikivihanta, vihanta, ainavihanta, kesävihanta).
    declension!("vihanta", 4, "~ta";
    stem adjective_nom_pl: "~n- like vihanta";
    stem adjective: "~t- like vihanta";
    nom: "~ta", _;
    ),
    // Kahdessadas: 4 words (kolmassadas, kahdessadas, kuudessadas, kahdeksassadas). Like Neljässadas, except in 14 cells: par sg, par pl, ine sg, ine pl, ela sg, ela pl, ….
    declension!("kahdessadas", 4, "~~s~s", like Neljässadas;
    par: "~tta~~tta", "~nsia~~nsia";
    ine: "~nnessa~~nnessa", "~nsissa~~nsissa";
    ela: "~nnesta~~nnesta", "~nsista~~nsista";
    ade: "~nnella~~nnella", "~nsilla~~nsilla";
    abl: "~nnelta~~nnelta", "~nsilta~~nsilta";
    ess: "~ntena~~ntena", "~nsina~~nsina";
    abe: "~nnetta~~nnetta", "~nsitta~~nsitta";
    ),
    // Akuutti: 3 words (kuitti, suupaltti, efferentti). Like Abstrakti, except in 1 cell: nom sg.
    declension!("akuutti", 3, "~ti", like Abstrakti;
    stem adjective: "~t- like abstrakti";
    nom: "~ti", _;
    ),
    // Orpo: 3 words (orpo, epäkelpo, kelpo).
    declension!("orpo", 3, "~p~";
    stem adjective_nom_pl: "~v~- like rento";
    stem adjective: "~p~- like huono";
    nom: "~p~", _;
    superlative: derived;
    ),
    // Taaja: 3 words (sekunda, taaja, moittiva). Like Vahva, except in 1 cell: comparative.
    declension!("taaja", 3, "~a", like Vahva;
    comparative: "~ampi";
    ),
    // Rento: 3 words (rento, hento, kokoonpantu).
    declension!("rento", 3, "~t~";
    stem adjective_nom_pl: "~n~- like rento";
    stem adjective: "~t~- like huono";
    nom: "~t~", _;
    superlative: derived;
    ),
    // Alaston: 3 words (alaston, ilkialaston, puolialaston). Like Kummempi, except in 10 cells: nom sg, gen pl, par sg, par pl, ill sg, ill pl, ….
    declension!("alaston", 3, "~n", like Kummempi;
    stem adjective_nom_pl: "~m- like laiton";
    nom: "~n", _;
    gen_: _, "~mien";
    par: "~ntA", "~miA";
    ill: "~mAAn", "~miin";
    ess: "~mAnA", "~minA";
    com: _, "~mine";
    superlative: derived;
    ),
    // Ehta: 3 words (ehta, kaita, saita).
    declension!("ehta", 3, "~ta";
    stem adjective_nom_pl: "~d- like ehta";
    stem adjective: "~t- like vahva";
    nom: "~ta", _;
    ),
    // Reipas: 3 words (reipas, valpas, vilpas).
    declension!("reipas", 3, "~~s";
    stem adjective_nom_pl: "~p~- like reipas";
    nom: "~~s", _;
    gen_: _, "~p~iden|~p~itten";
    par: "~~stA", "~p~ita";
    ill: "~p~aseen", "~p~isiin";
    ess: "~p~ana", "~p~inA";
    com: _, "~p~ine";
    superlative: derived;
    ),
    // Vähäläntä: 3 words (lyhyenläntä, vähänläntä, vähäläntä).
    declension!("vähäläntä", 3, "~tä";
    stem adjective_nom_pl: "~n- like voipa";
    stem adjective: "~t- like hyvä";
    nom: "~tä", _;
    superlative: derived;
    ),
    // Vänkyrä: 3 words (känttyrä, vänkyrä, viheriä). Like Veiterä, except in 13 cells: gen pl, par pl, ine pl, ela pl, ill pl, ade pl, ….
    declension!("vänkyrä", 3, "~ä", like Veiterä;
    gen_: _, "~Oiden|~Oitten";
    par: _, "~OitA";
    ine: _, "~OissA";
    ela: _, "~OistA";
    ill: _, "~Oihin";
    ade: _, "~OillA";
    abl: _, "~OiltA";
    all: _, "~Oille";
    ess: _, "~OinA";
    tra: _, "~Oiksi";
    abe: _, "~OittA";
    ins: _, "~Oin";
    com: _, "~Oine";
    ),
];
